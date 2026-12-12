//! Campaign difficulty and runtime preference intents.

use super::Game;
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
            _ => return false,
        }
        true
    }

    pub(super) fn save_campaign_options(&mut self) {
        if (self.session.screen == Screen::Title
            || self.session.settings_origin() == Some(Screen::Title))
            && !self.save_exists
        {
            return;
        }
        if let Err(err) = self.write_save() {
            self.notifications
                .warning(format!("Settings save failed: {err}"));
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
