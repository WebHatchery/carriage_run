//! Navigation and confirmation intents from the UI.

use super::Game;
use crate::state::Screen;
use crate::ui::UiAction;

impl Game {
    pub(super) fn apply_navigation_action(&mut self, action: &UiAction) -> bool {
        match action {
            UiAction::RequestNewCampaign => {
                // Only overwrite an existing save behind a confirmation prompt.
                if self.session.request_new_campaign(self.save_exists) {
                    self.start_new_campaign();
                }
            }
            UiAction::NewCampaign => {
                self.session.cancel_confirm();
                self.start_new_campaign();
            }
            UiAction::RequestDemoReplay => self.session.request_demo_replay(),
            UiAction::ReplayDemo => {
                self.session.cancel_confirm();
                self.start_new_campaign();
            }
            UiAction::DismissConfirm => self.session.cancel_confirm(),
            UiAction::ConfirmBuyChassis(id) => {
                self.session.cancel_confirm();
                if self.session.buy_chassis(&self.data, id) {
                    self.notifications.success("Chassis purchased");
                    self.auto_save();
                }
            }
            UiAction::RequestAbandonExpedition => self.session.request_abandon_expedition(),
            UiAction::AbandonExpedition => {
                if self.session.abandon_expedition() {
                    self.notifications
                        .info("Expedition abandoned; campaign gold is safe");
                    self.auto_save();
                }
            }
            UiAction::ContinueCampaign => {
                if self.save_exists {
                    self.load_game();
                } else {
                    self.notifications.warning("No saved campaign");
                }
            }
            UiAction::InspectLockedRoute(id) => {
                let campaign = &self.session.campaign;
                if let Some(mission) = self.data.missions.get(id) {
                    if campaign.is_mission_near_unlock(mission) {
                        self.notifications
                            .info(campaign.mission_unlock_label(mission));
                    }
                }
            }
            UiAction::BrowseRoutes(page) => self.session.route_page = Some(*page),
            UiAction::OpenMap => self.session.open_map(),
            UiAction::OpenLoadout => self.session.open_loadout(),
            UiAction::OpenShop => self.session.open_shop(),
            UiAction::OpenCarriages => self.session.open_carriages(),
            UiAction::OpenGuards => self.session.open_guards(),
            UiAction::OpenUpgrades => self.session.open_upgrades(),
            UiAction::OpenSettings => {
                if self.session.screen != Screen::Settings {
                    super::shared_settings::publish(&self.settings, &self.localizer);
                    macroquad_toolkit::menu::open_settings();
                }
            }
            UiAction::CloseSettings => {
                self.session.close_settings();
                if self.settings_detail_return {
                    self.settings_detail_return = false;
                    macroquad_toolkit::menu::return_to_settings();
                }
            }
            UiAction::SelectOptionsTab(tab) => self.options_tab = *tab,
            UiAction::OpenCodex => self.session.open_codex(),
            UiAction::OpenCosmetics => self.session.open_cosmetics(),
            UiAction::OpenCredits => self.session.open_credits(),
            UiAction::OpenOutfitter => self.session.open_outfitter(),
            UiAction::OpenRecords => self.session.open_records(),
            UiAction::SetCodexTab(tab) => self.session.set_codex_tab(*tab),
            UiAction::OpenCampMenu => self.open_camp_menu(),
            UiAction::CloseCampMenu => self.session.camp_menu_open = false,
            UiAction::ReturnTitle => {
                if self.session.camp_menu_open {
                    if let Err(error) = self.flush_for_shutdown() {
                        self.notifications.warning(format!("Save failed: {error}"));
                        return true;
                    }
                }
                self.session.return_title();
            }
            UiAction::PauseGame => self.pause_play(),
            UiAction::ResumeGame => self.session.resume_play(),
            UiAction::ExitGame => {
                // Natively this raises the quit request handled by the main
                // loop's final save; a browser page leaves, so save first.
                #[cfg(target_arch = "wasm32")]
                if let Err(error) = self.shutdown() {
                    eprintln!("Carriage Run final save failed: {error}");
                }
                macroquad_toolkit::menu::quit_game();
            }
            _ => return false,
        }
        true
    }
}
