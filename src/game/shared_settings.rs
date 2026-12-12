//! The full-window shared display and runtime preferences for Carriage Run.

use super::Game;
use crate::localization::{Language, Localizer};
use crate::settings::{DragPreference, RuntimeSettings};
use macroquad::prelude::{screen_width, Color};
use macroquad_toolkit::menu::{self, MenuEvent, PauseAction};
use macroquad_toolkit::settings::{
    GameSettings, MenuStyle, SettingsChoice, SettingsExtension, SettingsFeatures, SettingsSection,
    SettingsTab,
};

const RESOLUTION: &str = "window_resolution";
const VSYNC: &str = "carriage_vsync";
const FPS: &str = "carriage_fps";
const TEXT_SIZE: &str = "carriage_text_size";
const COLORBLIND: &str = "carriage_colorblind";
const LANGUAGE: &str = "carriage_language";
const DRAG: &str = "carriage_drag";
const STEERING: &str = "carriage_steering";
const RECOVERY_KEYS: &str = "carriage_recovery_keys";

const RESOLUTIONS: [&str; 4] = ["960x540", "1280x720", "1600x900", "1920x1080"];
const FPS_CAPS: [&str; 4] = ["30", "60", "120", "240"];
const TEXT_SIZES: [f32; 7] = [0.8, 1.0, 1.2, 1.4, 1.6, 1.8, 2.0];
const LANGUAGE_IDS: [&str; 3] = ["en", "de", "fr"];

pub(super) fn install(game_name: &str, settings: &RuntimeSettings) -> GameSettings {
    menu::install_with_defaults(
        game_name,
        SettingsFeatures {
            audio: true,
            fullscreen: true,
            effects: true,
            ..Default::default()
        },
        settings.display.clone(),
    )
}

pub(super) fn install_game_page() {
    menu::set_settings_page(PauseAction {
        id: "campaign_options",
        label: "Campaign Options",
    });
}

pub(super) fn style() {
    macroquad_toolkit::settings::set_menu_style(MenuStyle {
        background: Color::new(0.025, 0.038, 0.034, 1.0),
        card: Color::new(0.055, 0.066, 0.056, 0.98),
        control: Color::new(0.075, 0.086, 0.072, 1.0),
        control_hover: Color::new(0.11, 0.17, 0.12, 1.0),
        edge: Color::new(0.78, 0.56, 0.25, 0.72),
        accent: Color::new(0.92, 0.66, 0.24, 1.0),
        text: Color::new(0.98, 0.91, 0.70, 1.0),
        heading_font: None,
        body_font: None,
    });
}

pub(super) fn publish(settings: &RuntimeSettings, localizer: &Localizer) {
    let choice =
        |key: &str, label: &str, options: Vec<String>, value: usize, default| SettingsChoice {
            key: key.to_owned(),
            label: localizer.display(label),
            options,
            value,
            default,
        };
    let on_off = || {
        vec![
            localizer.display("settings.off"),
            localizer.display("settings.on"),
        ]
    };
    let language_index = LANGUAGE_IDS
        .iter()
        .position(|id| *id == settings.language)
        .unwrap_or(0);
    let resolution_index = RESOLUTIONS
        .iter()
        .position(|value| *value == settings.resolution)
        .unwrap_or(3);
    let fps_index = FPS_CAPS
        .iter()
        .position(|value| value.parse::<u32>().ok() == Some(settings.fps_cap))
        .unwrap_or(1);
    let text_index = TEXT_SIZES
        .iter()
        .position(|value| (*value - settings.text_size).abs() < 0.01)
        .unwrap_or(1);
    let language_options = vec![
        localizer.display("settings.language_english"),
        localizer.display("settings.language_german"),
        localizer.display("settings.language_french"),
    ];
    // At narrow window sizes the shared settings grid gives a resolution row
    // four compact buttons. Use familiar 16:9 height labels there so they fit;
    // the selected index still maps to the exact width×height value below.
    let resolution_options = if screen_width() < 1120.0 {
        ["540p", "720p", "900p", "1080p"]
            .into_iter()
            .map(str::to_owned)
            .collect()
    } else {
        RESOLUTIONS
            .iter()
            .map(|value| (*value).to_owned())
            .collect()
    };
    let compact = screen_width() < 1120.0;
    let text_size_options = if compact {
        ["80", "100", "120", "140", "160", "180", "200"]
            .into_iter()
            .map(str::to_owned)
            .collect()
    } else {
        TEXT_SIZES
            .iter()
            .map(|value| format!("{:.0}%", value * 100.0))
            .collect()
    };
    let mut general = Vec::new();
    if !cfg!(target_arch = "wasm32") {
        general.push(SettingsSection {
            title: localizer.display("settings.window"),
            choices: vec![choice(
                RESOLUTION,
                "settings.resolution",
                resolution_options,
                resolution_index,
                3,
            )],
        });
    }
    let display = SettingsSection {
        title: localizer.display("settings.display"),
        choices: vec![
            choice(
                VSYNC,
                "settings.vsync",
                on_off(),
                usize::from(settings.vsync),
                1,
            ),
            choice(
                FPS,
                "settings.fps_cap",
                FPS_CAPS.iter().map(|value| (*value).to_owned()).collect(),
                fps_index,
                1,
            ),
            choice(
                TEXT_SIZE,
                if compact {
                    "settings.text_size_percent"
                } else {
                    "settings.text_size"
                },
                text_size_options,
                text_index,
                1,
            ),
            choice(
                COLORBLIND,
                "settings.colorblind",
                on_off(),
                usize::from(settings.colorblind_safe),
                0,
            ),
            choice(
                LANGUAGE,
                "settings.language",
                language_options,
                language_index,
                0,
            ),
        ],
    };
    let controls = SettingsSection {
        title: localizer.display("settings.controls"),
        choices: vec![
            choice(
                DRAG,
                "settings.drag_mode",
                vec![
                    localizer.display("settings.drag_hold"),
                    localizer.display("settings.drag_toggle"),
                ],
                usize::from(settings.drag_preference == DragPreference::Toggle),
                0,
            ),
            choice(
                STEERING,
                "settings.steering",
                vec![
                    localizer.display("settings.steering_wasd"),
                    localizer.display("settings.steering_arrows"),
                ],
                usize::from(settings.bindings.steer_left != "A"),
                0,
            ),
            choice(
                RECOVERY_KEYS,
                "settings.recovery_keys",
                vec![
                    localizer.display("settings.recovery_default"),
                    localizer.display("settings.recovery_alternate"),
                ],
                usize::from(settings.bindings.repair == "F"),
                0,
            ),
        ],
    };
    menu::set_settings_extension(SettingsExtension {
        general,
        tabs: vec![SettingsTab {
            label: localizer.display("settings.display_controls"),
            set_all: None,
            sections: vec![display, controls],
        }],
    });
}

impl Game {
    pub(super) fn handle_menu_event(&mut self, event: MenuEvent) {
        match event {
            MenuEvent::SettingsApplied(display) => self.adopt_shared_settings(display),
            MenuEvent::ExitToMenu => self.events.push(crate::ui::UiAction::ReturnTitle),
            MenuEvent::Action("campaign_options") => {
                self.settings_detail_return = true;
                self.options_tab = crate::ui::OptionsTab::Gameplay;
                self.session.open_settings();
            }
            MenuEvent::Action(_) => {}
        }
    }

    fn adopt_shared_settings(&mut self, display: GameSettings) {
        self.settings.display = display;
        if let Some(index) = menu::settings_choice(RESOLUTION) {
            if let Some(resolution) = RESOLUTIONS.get(index) {
                self.settings.resolution = (*resolution).to_owned();
            }
        }
        if let Some(index) = menu::settings_choice(VSYNC) {
            self.settings.vsync = index == 1;
        }
        if let Some(index) = menu::settings_choice(FPS) {
            self.settings.fps_cap = FPS_CAPS
                .get(index)
                .and_then(|value| value.parse().ok())
                .unwrap_or(60);
        }
        if let Some(index) = menu::settings_choice(TEXT_SIZE) {
            self.settings.text_size = *TEXT_SIZES.get(index).unwrap_or(&1.0);
        }
        if let Some(index) = menu::settings_choice(COLORBLIND) {
            self.settings.colorblind_safe = index == 1;
        }
        if let Some(index) = menu::settings_choice(LANGUAGE) {
            self.settings.language = LANGUAGE_IDS.get(index).unwrap_or(&"en").to_string();
        }
        if let Some(index) = menu::settings_choice(DRAG) {
            self.settings.drag_preference = if index == 1 {
                DragPreference::Toggle
            } else {
                DragPreference::Hold
            };
        }
        if let Some(index) = menu::settings_choice(STEERING) {
            let (left, right) = if index == 1 {
                ("Left", "Right")
            } else {
                ("A", "D")
            };
            self.settings.bindings.set("steer_left", left);
            self.settings.bindings.set("steer_right", right);
        }
        if let Some(index) = menu::settings_choice(RECOVERY_KEYS) {
            let (repair, save, load) = if index == 1 {
                ("F", "F5", "F9")
            } else {
                ("R", "S", "L")
            };
            self.settings.bindings.set("repair", repair);
            self.settings.bindings.set("save", save);
            self.settings.bindings.set("load", load);
        }
        self.settings.sanitize();
        self.settings.apply();
        self.settings.apply_resolution();
        self.localizer
            .set_language(Language::from_id(&self.settings.language));
        self.audio.apply_settings(&self.settings);
        if let Err(error) = self.settings.save(&self.data.config.game_name) {
            self.notifications
                .warning(format!("Preferences save failed: {error}"));
        }
        publish(&self.settings, &self.localizer);
    }
}
