//! High-level game loop, state transitions, and toolkit integration.

mod action_expedition;
mod action_navigation;
mod action_settings;
mod actions;
mod capture;
mod diagnostics;
mod input;
mod persistence;
#[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
pub mod playback;
mod shared_settings;

use crate::audio::GameAudio;
use crate::data::GameData;
use crate::lifecycle::WindowActivity;
use crate::localization::{font_fallbacks, Language, Localizer};
use crate::settings::RuntimeSettings;
use crate::state::{GameSession, Screen};
use crate::ui::{self, UiAction, UiContext};
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::events::EventBus;
use macroquad_toolkit::input::{GamepadInput, MenuCursor};
use macroquad_toolkit::notifications::NotificationManager;
use macroquad_toolkit::persistence::AutoSaveManager;
use macroquad_toolkit::prelude::{begin_virtual_ui_frame, dark, end_virtual_ui_frame};
use macroquad_toolkit::ui::HoverTooltip;
use std::cell::RefCell;

pub fn recording() -> bool {
    cfg!(all(feature = "playback", not(target_arch = "wasm32")))
        && macroquad_toolkit::capture::env_string("CARRIAGE_PLAYBACK").is_some()
}

pub struct Game {
    data: GameData,
    session: GameSession,
    assets: AssetManager,
    notifications: NotificationManager,
    events: EventBus<UiAction>,
    save_exists: bool,
    save_slots: Vec<String>,
    gamepad: GamepadInput,
    menu_cursor: MenuCursor,
    options_tab: ui::OptionsTab,
    settings_detail_return: bool,
    controller_connected: bool,
    window_activity: WindowActivity,
    input_enabled: bool,
    exit_requested: bool,
    pub(crate) settings: RuntimeSettings,
    audio: GameAudio,
    localizer: Localizer,
    autosave: AutoSaveManager,
    save_dirty: bool,
    startup_error: Option<String>,
    tooltip: RefCell<HoverTooltip>,
}

impl Game {
    pub fn analytics_run_state(&self) -> macroquad_toolkit::analytics::RunState {
        use macroquad_toolkit::analytics::RunState;
        match self.session.screen {
            Screen::Playing => RunState::Playing { mode: "mission" },
            Screen::Paused => RunState::Paused,
            Screen::Settings if self.session.settings_origin() == Some(Screen::Paused) => {
                RunState::Paused
            }
            Screen::Results | Screen::DemoEnd => {
                self.session
                    .result
                    .as_ref()
                    .map_or(RunState::Outside, |report| RunState::Finished {
                        outcome: if report.success { "won" } else { "lost" },
                        wave: None,
                    })
            }
            _ => RunState::Outside,
        }
    }

    pub async fn new() -> Self {
        let (data, startup_error) = match GameData::load() {
            Ok(data) => (data, None),
            Err(err) => (GameData::recovery(&err), Some(err)),
        };

        #[cfg(all(feature = "playback", not(target_arch = "wasm32")))]
        let data = playback::isolate(data);

        // Surface mission-data typos immediately in dev/CI builds; release keeps
        // the tolerant spawn-time fallback rather than crashing a player.
        let startup_error = validate_startup_data(&data, startup_error);

        let mut assets = AssetManager::new();
        let placeholder = Image::gen_image_color(16, 16, Color::new(0.8, 0.2, 0.5, 1.0));
        assets.set_placeholder_texture_direct(Texture2D::from_image(&placeholder));
        let loaded_assets = assets.load_texture_configs(&data.texture_manifest).await;
        shared_settings::style();

        let mut notifications = NotificationManager::new();
        let show_startup_diagnostics = !recording() && diagnostics::startup_diagnostics_enabled();
        if show_startup_diagnostics {
            notifications.info(format!(
                "Carriage Run ready; {} manifest textures loaded",
                loaded_assets
            ));
        }

        let mut settings = RuntimeSettings::load(&data.config.game_name);
        let capture = macroquad_toolkit::capture::capture_requested("CARRIAGE");
        settings.display = shared_settings::install(&data.config.game_name, &settings);
        shared_settings::install_game_page();
        #[cfg(not(target_arch = "wasm32"))]
        if !capture {
            set_fullscreen(settings.display.fullscreen);
        }
        if capture {
            set_fullscreen(false);
        }
        settings.apply();
        if !recording() {
            settings.apply_resolution();
        }
        let mut localizer = Localizer::load(Language::from_id(&settings.language))
            .unwrap_or_else(|_| Localizer::english());
        let locale = localizer.language();
        let layout_warnings = localizer.layout_warnings();
        let _ = localizer.text("menu.new_campaign");
        let missing_keys = localizer.missing_keys().count();
        if show_startup_diagnostics {
            notifications.info(format!(
                "Language {} ready; {} fallback font(s)",
                locale.id(),
                font_fallbacks(locale).len()
            ));
            if !layout_warnings.is_empty() {
                notifications.warning(format!(
                    "{} localized string(s) may need a wider layout",
                    layout_warnings.len()
                ));
            }
            if missing_keys > 0 {
                notifications.warning(format!("{} localization key(s) missing", missing_keys));
            }
        }
        let mut session = GameSession::new(&data.config, data.first_mission_id());
        session.sync_chassis(&data);
        let mut audio = GameAudio::new();
        audio.load_generated().await;
        let mut game = Self {
            data,
            session,
            assets,
            notifications,
            events: EventBus::new(),
            save_exists: false,
            save_slots: Vec::new(),
            gamepad: GamepadInput::new(),
            menu_cursor: MenuCursor::new(ui::session_menu_items(false).len()),
            options_tab: ui::OptionsTab::Gameplay,
            settings_detail_return: false,
            controller_connected: false,
            window_activity: WindowActivity::new(),
            input_enabled: true,
            exit_requested: false,
            settings,
            audio,
            localizer,
            autosave: AutoSaveManager::new(30.0),
            save_dirty: false,
            startup_error,
            tooltip: RefCell::new(HoverTooltip::new()),
        };
        if game.startup_error.is_some() {
            return game;
        }
        game.audio.apply_settings(&game.settings);
        shared_settings::publish(&game.settings, &game.localizer);
        game.restore_title_campaign();
        game
    }

    pub fn handle_menu(&mut self, event: macroquad_toolkit::menu::MenuEvent) {
        self.handle_menu_event(event);
    }

    pub fn update(&mut self, dt: f32) {
        macroquad_toolkit::menu::set_in_game(self.session.screen != Screen::Title);
        self.notifications.update(dt);
        if self.startup_error.is_some() {
            return;
        }
        let pad = self.gamepad.capture();
        let activity = self.window_activity.poll(self.controls_are_neutral(pad));
        self.input_enabled = activity.input_enabled;
        if activity.focus_lost
            && self.session.screen == Screen::Playing
            && !macroquad_toolkit::capture::capture_requested("CARRIAGE")
        {
            self.pause_play();
            self.notifications
                .info("Window focus lost — game paused. Tap RESUME when ready.");
        }
        if pad.connected != self.controller_connected {
            if pad.connected {
                self.notifications.info("Controller connected");
            } else {
                self.pause_play();
                self.notifications
                    .warning("Controller disconnected — reconnect it or use the visible controls.");
            }
        }
        self.controller_connected = pad.connected;
        self.audio.set_screen(self.session.screen);
        self.audio.apply_settings(&self.settings);
        self.audio
            .set_page_focused(activity.focused, &self.settings);
        if !self.input_enabled {
            self.events.drain().for_each(drop);
            return;
        }
        self.handle_global_keys();
        self.apply_pending_actions();
        if self.save_dirty && self.session.campaign.auto_save_enabled {
            if let Ok(true) = self.autosave.update(dt, true, || Ok(())) {
                if let Err(err) = self.write_save() {
                    self.notifications
                        .warning(format!("Autosave failed: {}", err));
                }
            }
        } else {
            self.autosave.reset_timer();
        }

        self.handle_gamepad(pad);
        let input = self.capture_mission_input(pad);

        let report = self.session.update_play(&self.data, dt, input);
        self.audio
            .observe_mission(self.session.mission.as_ref(), dt, &self.settings);
        if let Some(report) = report {
            if report.success {
                self.notifications.success(format!(
                    "{} complete: {} gold",
                    report.mission_name, report.reward
                ));
            } else {
                self.notifications.warning(report.reason.clone());
            }
            self.auto_save();
            self.audio.combat(
                if report.success {
                    crate::audio::AudioCue::Victory
                } else {
                    crate::audio::AudioCue::Defeat
                },
                1.0,
                &self.settings,
            );
        }
    }

    pub fn draw(&mut self) {
        clear_background(dark::BACKGROUND);

        if let Some(error) = &self.startup_error {
            let virtual_ui = begin_virtual_ui_frame(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
            if ui::draw_recovery_screen(&self.assets, error, virtual_ui.mouse_position())
                && self.input_enabled
            {
                self.exit_requested = true;
            }
            end_virtual_ui_frame();
            return;
        }

        let virtual_ui = begin_virtual_ui_frame(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
        let ctx = UiContext {
            data: &self.data,
            session: &self.session,
            assets: &self.assets,
            save_exists: self.save_exists,
            ui: &virtual_ui,
            settings: &self.settings,
            localization: &self.localizer,
            save_slots: &self.save_slots,
            active_save_slot: &self.session.campaign.active_save_slot,
            tooltip: &self.tooltip,
            notice: self.notifications.get_notifications().last(),
            menu_selection: self.menu_cursor.index(),
            options_tab: self.options_tab,
        };

        let actions = ui::draw_game_ui(ctx);
        end_virtual_ui_frame();
        if self.session.pending_confirm.is_some() || self.session.camp_menu_open {
            self.tooltip.borrow_mut().dismiss();
        } else {
            self.tooltip.borrow_mut().draw(
                &macroquad_toolkit::ui::TooltipStyle::default(),
                None,
                get_time(),
            );
        }

        if self.input_enabled {
            for action in actions {
                self.events.push(action);
            }
        }
    }

    fn apply_pending_actions(&mut self) {
        let actions: Vec<UiAction> = self.events.drain().collect();
        for action in actions {
            self.apply_action(action);
        }
    }

    fn pause_play(&mut self) {
        if self.session.screen == Screen::Playing {
            self.menu_cursor = MenuCursor::new(ui::session_menu_items(false).len());
            self.session.pause_play();
        }
    }

    fn open_camp_menu(&mut self) {
        self.menu_cursor = MenuCursor::new(ui::session_menu_items(true).len());
        self.session.camp_menu_open = true;
    }

    pub fn request_exit(&mut self) {
        self.exit_requested = true;
    }

    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    pub fn shutdown(&mut self) -> Result<(), String> {
        self.flush_for_shutdown()
    }
}

#[cfg(debug_assertions)]
fn validate_startup_data(data: &GameData, mut startup_error: Option<String>) -> Option<String> {
    let missions = data.missions_ordered();
    if startup_error.is_none() {
        for result in [
            crate::state::validate_mission_content(&missions),
            crate::state::validate_mission_reachability(&missions),
            crate::state::validate_campaign_metadata(&missions),
        ] {
            if let Err(err) = result {
                startup_error = Some(err);
                break;
            }
        }
    }
    startup_error
}

#[cfg(not(debug_assertions))]
fn validate_startup_data(_data: &GameData, startup_error: Option<String>) -> Option<String> {
    startup_error
}
