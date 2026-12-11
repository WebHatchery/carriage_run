//! Campaign difficulty and runtime preference intents.

use super::Game;
use crate::settings::VolumeGroup;
use crate::state::{GameSession, Screen};
use crate::ui::UiAction;

impl Game {
    pub(super) fn apply_settings_action(&mut self, action: &UiAction) -> bool {
        match action {
            UiAction::ToggleSetting(id) => {
                if self.session.toggle_setting(id) {
                    self.notifications.info(format!(
                        "{} {}",
                        setting_label(id),
                        setting_value(&self.session, id)
                    ));
                    self.save_campaign_options();
                }
            }
            UiAction::SetDifficulty(id) => {
                if self.session.set_difficulty(id) {
                    self.notifications.info(format!(
                        "Difficulty: {}",
                        self.session.campaign.difficulty_preset.label()
                    ));
                    self.save_campaign_options();
                }
            }
            UiAction::ToggleRuntimeSetting(id) => self.toggle_runtime_setting(id),
            UiAction::CycleRuntimeSetting(id) => self.cycle_runtime_setting(id),
            UiAction::AdjustVolume(group, step) => {
                let display = &mut self.settings.display;
                let volume = match group {
                    VolumeGroup::Master => &mut display.master_volume,
                    VolumeGroup::Music => &mut display.music_volume,
                    VolumeGroup::Effects => &mut display.sfx_volume,
                };
                *volume = (*volume + f32::from(*step) * 0.05).clamp(0.0, 1.0);
                self.save_runtime_settings();
            }
            _ => return false,
        }
        true
    }

    fn save_campaign_options(&mut self) {
        if self.session.settings_origin() == Some(Screen::Title) && !self.save_exists {
            return;
        }
        if let Err(err) = self.write_save() {
            self.notifications
                .warning(format!("Settings save failed: {err}"));
        }
    }

    fn toggle_runtime_setting(&mut self, id: &str) {
        match id {
            "fullscreen" => {
                self.settings.display.toggle_fullscreen();
                self.settings.apply_resolution();
            }
            "screen_shake" => {
                self.settings.display.screen_shake = !self.settings.display.screen_shake
            }
            "reduced_motion" => {
                self.settings.display.reduced_motion = !self.settings.display.reduced_motion
            }
            "mute_background" => {
                self.settings.display.mute_when_unfocused =
                    !self.settings.display.mute_when_unfocused
            }
            "vsync" => self.settings.vsync = !self.settings.vsync,
            "colorblind_safe" => self.settings.colorblind_safe = !self.settings.colorblind_safe,
            "drag_toggle" => {
                self.settings.drag_preference = match self.settings.drag_preference {
                    crate::settings::DragPreference::Hold => {
                        crate::settings::DragPreference::Toggle
                    }
                    crate::settings::DragPreference::Toggle => {
                        crate::settings::DragPreference::Hold
                    }
                }
            }
            _ => {}
        }
        self.settings.apply();
        self.save_runtime_settings();
    }

    fn cycle_runtime_setting(&mut self, id: &str) {
        match id {
            "resolution" => {
                self.settings.resolution = match self.settings.resolution.as_str() {
                    "960x540" => "1280x720",
                    "1280x720" => "1600x900",
                    "1600x900" => "1920x1080",
                    _ => "960x540",
                }
                .to_owned();
            }
            "fps" => {
                self.settings.fps_cap = match self.settings.fps_cap {
                    30 => 60,
                    60 => 120,
                    120 => 240,
                    _ => 30,
                };
            }
            "text_size" => {
                self.settings.text_size = if self.settings.text_size >= 1.5 {
                    0.8
                } else {
                    self.settings.text_size + 0.2
                };
            }
            "steering" => {
                let left = self.settings.bindings.steer_left == "A";
                let _ = self
                    .settings
                    .bindings
                    .set("steer_left", if left { "Left" } else { "A" });
                let _ = self
                    .settings
                    .bindings
                    .set("steer_right", if left { "Right" } else { "D" });
            }
            "recovery" => {
                let repair = if self.settings.bindings.repair == "R" {
                    "F"
                } else {
                    "R"
                };
                let save = if self.settings.bindings.save == "S" {
                    "F5"
                } else {
                    "S"
                };
                let load = if self.settings.bindings.load == "L" {
                    "F9"
                } else {
                    "L"
                };
                let _ = self.settings.bindings.set("repair", repair);
                let _ = self.settings.bindings.set("save", save);
                let _ = self.settings.bindings.set("load", load);
            }
            "language" => {
                self.settings.language = match self.settings.language.as_str() {
                    "en" => "de",
                    "de" => "fr",
                    _ => "en",
                }
                .to_owned();
                self.localizer
                    .set_language(crate::localization::Language::from_id(
                        &self.settings.language,
                    ));
            }
            _ => {}
        }
        self.settings.sanitize();
        if id == "resolution" {
            self.settings.apply_resolution();
        } else {
            self.settings.apply();
        }
        self.save_runtime_settings();
    }

    fn save_runtime_settings(&mut self) {
        if let Err(err) = self.settings.save(&self.data.config.game_name) {
            self.notifications
                .warning(format!("Preferences save failed: {err}"));
        }
    }
}

fn setting_label(id: &str) -> &'static str {
    match id {
        "route_motion" => "Route motion",
        "alerts" => "Route alerts",
        "auto_save" => "Autosave",
        "generous_timers" => "Generous timers",
        "slower_waves" => "Slower waves",
        "sturdy_carriage" => "Sturdy carriage",
        _ => "Setting",
    }
}

fn setting_value(session: &GameSession, id: &str) -> &'static str {
    let enabled = match id {
        "route_motion" => session.campaign.route_motion_enabled,
        "alerts" => session.campaign.alerts_enabled,
        "auto_save" => session.campaign.auto_save_enabled,
        "generous_timers" => session.campaign.generous_timers,
        "slower_waves" => session.campaign.slower_waves,
        "sturdy_carriage" => session.campaign.sturdy_carriage,
        _ => false,
    };
    if enabled {
        "on"
    } else {
        "off"
    }
}
