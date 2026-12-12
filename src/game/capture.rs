//! Scene seeding for the headless screenshot harness (see `run_capture`).

use super::Game;
use crate::data::MissionDef;
use crate::localization::Language;
use crate::state::GameSession;
use crate::state::{
    CodexTab, ConfirmPrompt, ExpeditionRunSummary, Journey, MissionInput, MissionRecord,
    MissionReport, MissionRun, Screen,
};
use crate::ui::OptionsTab;
use macroquad::prelude::vec2;

#[cfg(test)]
mod tests;

pub struct CaptureBaseline {
    muddy_road: Option<MissionDef>,
    startup_error: Option<String>,
    language: Language,
}

impl Game {
    pub fn capture_baseline(&self) -> CaptureBaseline {
        CaptureBaseline {
            muddy_road: self.data.missions.get("muddy_road").cloned(),
            startup_error: self.startup_error.clone(),
            language: self.localizer.language(),
        }
    }

    /// Seed a specific scene for the screenshot harness.
    pub fn begin_capture_scene(&mut self, scene: &str, baseline: &CaptureBaseline) {
        macroquad_toolkit::menu::close();
        self.options_tab = OptionsTab::Gameplay;
        self.events.drain().for_each(drop);
        self.notifications = macroquad_toolkit::notifications::NotificationManager::new();
        *self.tooltip.get_mut() = macroquad_toolkit::ui::HoverTooltip::new();
        self.startup_error.clone_from(&baseline.startup_error);
        if self.startup_error.is_some() {
            return;
        }
        self.session = GameSession::new(&self.data.config, self.data.first_mission_id());
        self.session.sync_chassis(&self.data);
        self.save_dirty = false;
        if let Some(mission) = &baseline.muddy_road {
            self.data
                .missions
                .insert(mission.id.clone(), mission.clone());
        }
        let (scene, language) = localized_scene(scene);
        let text_size = if scene == "results_large" {
            1.6
        } else {
            self.settings.text_size
        };
        macroquad_toolkit::ui::set_ui_text_scale(text_size * self.settings.display.ui_text_scale);
        let language = language.unwrap_or(baseline.language);
        self.localizer.set_language(language);
        self.settings.language = language.id().to_owned();
        match scene {
            "map_three_routes"
            | "map_three_routes_last"
            | "map_three_routes_small"
            | "map_three_routes_last_small" => {
                if let Some(mut mission) = self.data.missions.get("muddy_road").cloned() {
                    mission
                        .route_choices
                        .retain(|route| route.id != "capture_marsh_crossing");
                    if let Some(mut route) = mission.route_choices.last().cloned() {
                        route.id = "capture_marsh_crossing".to_owned();
                        route.name = "Marsh Crossing".to_owned();
                        route.description = "A third route through the marsh.".to_owned();
                        mission.route_choices.push(route);
                        if scene == "map_three_routes_last"
                            || scene == "map_three_routes_last_small"
                        {
                            self.session
                                .campaign
                                .select_route_choice(&mission, "capture_marsh_crossing");
                        }
                    }
                    self.data.missions.insert(mission.id.clone(), mission);
                }
                self.session.select_mission("muddy_road");
                self.session.open_map();
            }
            "map_start" => self.session.open_map(),
            "map_late" => {
                for mission in self.data.missions_ordered() {
                    self.session.campaign.records.insert(
                        mission.id.clone(),
                        MissionRecord {
                            best_stars: 3,
                            best_score: 540,
                            best_reward: 150,
                            completions: 1,
                        },
                    );
                }
                self.session.campaign.refresh_campaign_rank();
                self.session.select_mission("kings_end");
                self.session.open_map();
            }
            "map" => {
                // Seed enough cleared routes to show a mix of open and locked cards.
                let cleared = if crate::release_mode::is_demo() {
                    vec![("muddy_road", 3)]
                } else {
                    vec![
                        ("muddy_road", 3),
                        ("bandit_bend", 2),
                        ("courier_deadline", 3),
                    ]
                };
                for (id, stars) in cleared {
                    self.session.campaign.records.insert(
                        id.to_owned(),
                        MissionRecord {
                            best_stars: stars,
                            best_score: 540,
                            best_reward: 150,
                            completions: 1,
                        },
                    );
                }
                self.session.campaign.refresh_campaign_rank();
                self.session.open_map();
            }
            "loadout" | "loadout_full" => {
                self.session.campaign.campaign_rank = 4;
                self.session.campaign.chassis_id = "heavy_wagon".to_owned();
                self.session.campaign.owned_chassis_ids = vec!["heavy_wagon".to_owned()];
                self.session.campaign.carriage_frame_id = "hauler".to_owned();
                self.session.campaign.refresh_chassis_stats(&self.data);
                self.session.campaign.refresh_frame_stats(&self.data);
                if scene == "loadout_full" {
                    self.session.campaign.archer_level = 3;
                    self.session.campaign.hired_guard_ids = crate::state::GuardKind::all()
                        .into_iter()
                        .map(|kind| kind.id().to_owned())
                        .collect();
                }
                if let Some(mission) = self.data.missions.get("siege_supply") {
                    for id in mission
                        .prerequisite_missions
                        .iter()
                        .chain(&mission.unlock_any_missions)
                    {
                        self.session.campaign.records.insert(
                            id.clone(),
                            MissionRecord {
                                best_stars: 2,
                                best_score: 480,
                                best_reward: 120,
                                completions: 1,
                            },
                        );
                    }
                }
                self.session.select_mission("siege_supply");
                self.session.open_loadout();
            }
            "upgrades" => self.session.open_upgrades(),
            "carriages" | "confirm_chassis" => {
                self.session.open_carriages();
                if scene == "confirm_chassis" {
                    self.session.campaign.gold = 400;
                    self.session.request_buy_chassis(&self.data, "heavy_wagon");
                }
            }
            "guards" => {
                self.session
                    .campaign
                    .guard_stars
                    .insert("swordsman".to_owned(), 3);
                // Seed an injured guard so the infirmary UI is visible.
                self.session
                    .campaign
                    .guard_recovery
                    .insert("swordsman".to_owned(), 2);
                self.session.open_guards();
            }
            "title" => self.session.return_title(),
            "shop" => {
                // Give some gold so the provisions Buy button is enabled.
                self.session.campaign.gold = 300;
                self.session.campaign.reinforced_kits = 2;
                self.session.open_shop();
            }
            "settings" => {
                super::shared_settings::publish(&self.settings, &self.localizer);
                macroquad_toolkit::menu::open_settings();
            }
            "settings_controls" => {
                super::shared_settings::publish(&self.settings, &self.localizer);
                macroquad_toolkit::menu::open_settings_tab(1);
            }
            "camp_menu" => {
                self.session.open_loadout();
                self.open_camp_menu();
            }
            "codex" => self.session.open_codex(),
            "codexguards" => {
                self.session.open_codex();
                self.session.set_codex_tab(CodexTab::Guards);
            }
            "codexhazards" => {
                self.session.open_codex();
                self.session.set_codex_tab(CodexTab::Hazards);
            }
            "cosmetics" => self.session.open_cosmetics(),
            "pause" | "mission_settings" => {
                self.seed_capture_mission("bandit_bend", 0);
                self.pause_play();
                if scene == "mission_settings" {
                    super::shared_settings::publish(&self.settings, &self.localizer);
                    macroquad_toolkit::menu::open_settings();
                }
            }
            "shared_pause" => {
                self.seed_capture_mission("bandit_bend", 0);
                macroquad_toolkit::menu::open();
            }
            "shared_settings" | "options_audio" | "options_display" => {
                super::shared_settings::publish(&self.settings, &self.localizer);
                macroquad_toolkit::menu::open_settings();
            }
            "options_saves" => {
                self.session.open_map();
                self.session.open_settings();
                self.options_tab = OptionsTab::SaveSlots;
            }
            "credits" => self.session.open_credits(),
            "recovery" => {
                self.startup_error = Some(
                    "Installed mission data is missing or unreadable. No save was changed."
                        .to_owned(),
                );
            }
            "results" | "results_large" => {
                // A completed mission with a special meter (most stat rows) so
                // the results layout is exercised at its fullest.
                self.session.result = Some(MissionReport {
                    mission_id: "medicine_run".to_owned(),
                    mission_name: "Medicine Run".to_owned(),
                    route_name: "Dry Ridge".to_owned(),
                    success: true,
                    reason: "Delivered before the medicine spoiled".to_owned(),
                    stars: 2,
                    score: 742,
                    reward: 225,
                    reward_breakdown: crate::state::RewardBreakdown {
                        contract: 140,
                        stars: 64,
                        bonus_objective: 21,
                        ..crate::state::RewardBreakdown::default()
                    },
                    gold_penalty: 0,
                    elapsed: 63.0,
                    time_limit: Some(86.0),
                    carriage_health_ratio: 0.71,
                    cargo_ratio: 0.88,
                    special_label: Some("Potency".to_owned()),
                    special_ratio: Some(0.79),
                    enemies_defeated: 11,
                    enemies_encountered: 14,
                    hazards_encountered: 6,
                    injured_guard_ids: Vec::new(),
                    bonus_met: Some(true),
                });
                self.session.screen = Screen::Results;
            }
            "demo_end" | "confirm_replay" => {
                if scene == "confirm_replay" {
                    self.session.pending_confirm = Some(ConfirmPrompt::ReplayDemo);
                }
                self.session.screen = Screen::DemoEnd;
            }
            "prisoner_gameplay" => self.seed_capture_mission("prisoner_wagon", 0),
            "prisoner_breakout" => self.seed_capture_mission_at("prisoner_wagon", 0, 370),
            "boss_gameplay" => {
                self.seed_capture_mission("kings_end", 0);
            }
            "expedition_gameplay" => {
                self.seed_capture_mission("bandit_bend", 0);
                self.session.journey = Some(mid_run_journey());
            }
            "bandit_gameplay" => self.seed_capture_mission("bandit_bend", 0),
            "courier_gameplay" => self.seed_capture_mission("courier_deadline", 1),
            "bonebridge_gameplay" => self.seed_capture_mission("bonebridge_pass", 0),
            "bonebridge_crypt_gameplay" => self.seed_capture_mission("bonebridge_pass", 1),
            "confirm" => {
                // Title screen with the New Campaign overwrite prompt staged.
                self.session.return_title();
                self.session.pending_confirm = Some(ConfirmPrompt::NewCampaign);
            }
            "journey" | "confirm_abandon" | "journey_loss" => {
                // Seed a mid-run expedition hub with a bespoke branch to choose.
                let journey = Journey {
                    last_reward: 66,
                    relics: vec!["ghost_wheels".to_owned(), "merchants_ledger".to_owned()],
                    ..mid_run_journey()
                };
                let legs = journey.generate_leg_options(&self.data);
                self.session.journey = Some(Journey {
                    pending_legs: Some(legs),
                    ..journey
                });
                if scene == "confirm_abandon" {
                    self.session.request_abandon_expedition();
                } else if scene == "journey_loss" {
                    if let Some(journey) = self.session.journey.as_mut() {
                        journey.alive = false;
                        journey.payout = journey.banked_gold / 2;
                    }
                }
                self.session.screen = Screen::Journey;
            }
            "journey_reward" => {
                // Seed the post-leg reward-choice screen (with a relic on offer).
                let journey = mid_run_journey();
                let choices = journey.leg_reward_choices(&self.data);
                self.session.journey = Some(Journey {
                    pending_rewards: Some(choices),
                    ..journey
                });
                self.session.screen = Screen::Journey;
            }
            "journey_event" => {
                // Seed the between-legs vignette (run-event) decision screen.
                let journey = mid_run_journey();
                let event = journey.next_run_event(&self.data);
                self.session.journey = Some(Journey {
                    banked_gold: 0,
                    pending_event: event,
                    ..journey
                });
                self.session.screen = Screen::Journey;
            }
            "outfitter" => {
                // Seed the pre-expedition Outfitter with tokens and one unlock.
                self.session.campaign.expedition_tokens = 14;
                self.session
                    .campaign
                    .expedition_unlocks
                    .push("greased_axles".to_owned());
                self.session
                    .campaign
                    .selected_starting_relic_ids
                    .push("greased_axles".to_owned());
                self.session.open_outfitter();
            }
            "records" => {
                // Seed the Records screen with lifetime stats and run history.
                let records = &mut self.session.campaign.expedition_records;
                records.runs_started = 12;
                records.wins = 3;
                records.best_legs = 8;
                records.best_banked = 742;
                records.total_legs = 47;
                records.history = vec![
                    ExpeditionRunSummary {
                        seed_code: "1A2B3C4D".to_owned(),
                        seeded: true,
                        legs_cleared: 8,
                        banked: 742,
                        won: true,
                    },
                    ExpeditionRunSummary {
                        seed_code: "00000000".to_owned(),
                        seeded: false,
                        legs_cleared: 5,
                        banked: 318,
                        won: false,
                    },
                    ExpeditionRunSummary {
                        seed_code: "00000000".to_owned(),
                        seeded: false,
                        legs_cleared: 3,
                        banked: 210,
                        won: false,
                    },
                ];
                self.session.open_records();
            }
            "journey_win" => {
                // Seed the expedition-victory summary screen.
                self.session.journey = Some(Journey {
                    leg: Journey::EXPEDITION_LENGTH,
                    banked_gold: 640,
                    carriage_health_ratio: 0.44,
                    last_mission_name: "Ashford Gate".to_owned(),
                    payout: Journey::completion_bonus(),
                    relics: vec!["ghost_wheels".to_owned(), "spiked_ram".to_owned()],
                    won: true,
                    legs_cleared: Journey::EXPEDITION_LENGTH,
                    seed: 0x1A2B3C4D,
                    seeded: true,
                    ..mid_run_journey()
                });
                self.session.screen = Screen::Journey;
            }
            "princess" => {
                // Drop straight into the princess "drive clean" mission so the
                // HUD smoothness multiplier is visible (bypasses unlock gates).
                if let Some(mission) = self.data.missions.get("princess_road") {
                    self.session.mission = Some(MissionRun::new(mission, &self.session.campaign));
                    self.session.screen = Screen::Playing;
                } else {
                    self.session.open_map();
                }
            }
            _ => {
                self.session.select_mission("muddy_road");
                if !self.session.start_selected_mission(&self.data) {
                    self.session.open_map();
                }
            }
        }
    }

    fn seed_capture_mission(&mut self, mission_id: &str, route_index: usize) {
        self.seed_capture_mission_at(mission_id, route_index, 480);
    }

    fn seed_capture_mission_at(&mut self, mission_id: &str, route_index: usize, frames: u32) {
        let Some(mission) = self.data.missions.get(mission_id) else {
            self.session.open_map();
            return;
        };
        if let Some(route) = mission.route_choices.get(route_index) {
            self.session
                .campaign
                .select_route_choice(mission, &route.id);
        }
        let mut run = MissionRun::new(mission, &self.session.campaign);
        let input = MissionInput {
            mouse: vec2(640.0, 520.0),
            pressed: false,
            down: false,
            released: false,
            repair_pressed: false,
            play_rect: crate::ui::play_rect(),
            steer_left: false,
            steer_right: false,
            boost: true,
            brake: false,
        };
        for _ in 0..frames {
            run.handle_input(input);
            if run.update(mission, 1.0 / 60.0).is_some() {
                break;
            }
        }
        self.session.mission = Some(run);
        self.session.screen = Screen::Playing;
    }
}

fn localized_scene(scene: &str) -> (&str, Option<Language>) {
    for language in Language::ALL {
        if let Some(base) = scene.strip_suffix(&format!("_{}", language.id())) {
            return (base, Some(language));
        }
    }
    (scene, None)
}

/// A partway-through expedition: two legs cleared, carriage worn down, gold
/// banked. Scenes override the fields their screen actually shows.
fn mid_run_journey() -> Journey {
    Journey {
        leg: 3,
        banked_gold: 148,
        carriage_health_ratio: 0.52,
        alive: true,
        last_reward: 0,
        last_mission_name: "Bandit Bend".to_owned(),
        payout: 0,
        pending_rewards: None,
        relics: Vec::new(),
        pending_legs: None,
        current_leg: None,
        pending_event: None,
        last_event_result: None,
        won: false,
        legs_cleared: 2,
        seed: 0,
        seeded: false,
        stake_mult: 1.0,
    }
}
