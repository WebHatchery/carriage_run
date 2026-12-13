//! Keyboard, gamepad, and touch input translation for the game shell.

use super::Game;
use crate::state::{ConfirmPrompt, MissionInput, Screen};
use crate::ui::{self, UiAction};
use macroquad::prelude::*;
use macroquad_toolkit::input::{menu_nav_vertical, GamepadFrame};
use macroquad_toolkit::ui::virtual_mouse_position;

impl Game {
    pub(super) fn capture_mission_input(&self, pad: GamepadFrame) -> MissionInput {
        let mouse = virtual_mouse_position(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
        let touch_down = is_mouse_button_down(MouseButton::Left);
        let touch_control_pressed =
            is_mouse_button_pressed(MouseButton::Left) && ui::touch_controls_contain(mouse);
        let motion =
            self.session.campaign.route_motion_enabled && !self.settings.display.reduced_motion;
        let offset = self
            .session
            .mission
            .as_ref()
            .map_or(Vec2::ZERO, |run| run.world_offset(motion));
        let mut play_rect = ui::play_rect();
        play_rect.x -= offset.x;
        play_rect.y -= offset.y;
        MissionInput {
            mouse: mouse - offset,
            // A driving control press must not start a guard drag.
            pressed: is_mouse_button_pressed(MouseButton::Left) && !touch_control_pressed,
            down: touch_down,
            released: is_mouse_button_released(MouseButton::Left),
            repair_pressed: is_key_pressed(self.settings.bindings.key("repair")),
            play_rect,
            steer_left: is_key_down(self.settings.bindings.key("steer_left"))
                || is_key_down(KeyCode::Left)
                || pad.held_left
                || (touch_down && ui::touch_steer_left_rect().contains(mouse)),
            steer_right: is_key_down(self.settings.bindings.key("steer_right"))
                || is_key_down(KeyCode::Right)
                || pad.held_right
                || (touch_down && ui::touch_steer_right_rect().contains(mouse)),
            boost: is_key_down(self.settings.bindings.key("boost"))
                || is_key_down(KeyCode::Up)
                || pad.held_up
                || (touch_down && ui::touch_boost_rect().contains(mouse)),
            brake: is_key_down(self.settings.bindings.key("brake"))
                || is_key_down(KeyCode::Down)
                || pad.held_down
                || (touch_down && ui::touch_brake_rect().contains(mouse)),
        }
    }

    pub(super) fn controls_are_neutral(&self, pad: GamepadFrame) -> bool {
        let bound_keys = [
            "steer_left",
            "steer_right",
            "boost",
            "brake",
            "repair",
            "save",
            "load",
        ];
        let keyboard_active = bound_keys
            .into_iter()
            .any(|action| is_key_down(self.settings.bindings.key(action)))
            || [KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down]
                .into_iter()
                .any(is_key_down);
        let controller_active = pad.confirm
            || pad.cancel
            || pad.secondary
            || pad.tertiary
            || pad.menu
            || pad.next
            || pad.previous
            || pad.up
            || pad.down
            || pad.left
            || pad.right
            || pad.held_up
            || pad.held_down
            || pad.held_left
            || pad.held_right;
        !is_mouse_button_down(MouseButton::Left) && !keyboard_active && !controller_active
    }

    pub(super) fn handle_global_keys(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            let game_owns_escape = self.session.pending_confirm.is_some()
                || self.session.camp_menu_open
                || matches!(
                    self.session.screen,
                    Screen::Playing | Screen::Paused | Screen::Settings
                );
            if game_owns_escape && !macroquad_toolkit::menu::take_escape() {
                return;
            }
            if self.session.pending_confirm.is_some() {
                self.events.push(UiAction::DismissConfirm);
                return;
            }
            if self.session.camp_menu_open {
                self.events.push(UiAction::CloseCampMenu);
                return;
            }
            match self.session.screen {
                Screen::Playing => self.events.push(UiAction::PauseGame),
                Screen::Paused => self.events.push(UiAction::ResumeGame),
                Screen::Settings => self.events.push(UiAction::CloseSettings),
                _ => {}
            }
            return;
        }
        if self.session.camp_menu_open || self.session.screen == Screen::Paused {
            self.navigate_session_menu(menu_nav_vertical());
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                self.choose_session_menu_item();
            }
            return;
        }
        if matches!(
            self.session.settings_origin(),
            Some(Screen::Title | Screen::Paused)
        ) {
            return;
        }
        if is_key_pressed(self.settings.bindings.key("save")) {
            self.events.push(UiAction::Save);
        }
        if is_key_pressed(self.settings.bindings.key("load")) {
            self.events.push(UiAction::Load);
        }
    }

    pub(super) fn handle_gamepad(&mut self, pad: GamepadFrame) {
        if !pad.connected {
            return;
        }
        if self.session.pending_confirm.is_some() {
            if pad.cancel {
                self.events.push(UiAction::DismissConfirm);
            } else if pad.confirm {
                match self.session.pending_confirm.clone() {
                    Some(ConfirmPrompt::NewCampaign) => self.events.push(UiAction::NewCampaign),
                    Some(ConfirmPrompt::ReplayDemo) => self.events.push(UiAction::ReplayDemo),
                    Some(ConfirmPrompt::BuyChassis(id)) => {
                        self.events.push(UiAction::ConfirmBuyChassis(id))
                    }
                    Some(ConfirmPrompt::AbandonExpedition) => {
                        self.events.push(UiAction::AbandonExpedition)
                    }
                    None => {}
                }
            }
            return;
        }
        if self.session.camp_menu_open {
            self.handle_camp_menu_gamepad(pad);
            return;
        }

        if pad.menu {
            match self.session.screen {
                Screen::Playing => self.events.push(UiAction::PauseGame),
                Screen::Paused => self.events.push(UiAction::ResumeGame),
                Screen::Settings => self.events.push(UiAction::CloseSettings),
                _ => self.events.push(UiAction::OpenSettings),
            }
            return;
        }
        if pad.cancel {
            match self.session.screen {
                Screen::Playing => self.events.push(UiAction::PauseGame),
                Screen::Paused => self.events.push(UiAction::ResumeGame),
                Screen::Results => self.events.push(UiAction::OpenMap),
                Screen::DemoEnd => self.events.push(UiAction::ReturnTitle),
                Screen::Settings => self.events.push(UiAction::CloseSettings),
                Screen::Loadout
                | Screen::Shop
                | Screen::Carriages
                | Screen::Guards
                | Screen::Upgrades => self.events.push(UiAction::OpenMap),
                Screen::Outfitter => self.events.push(UiAction::OpenLoadout),
                Screen::Records => self.events.push(UiAction::OpenOutfitter),
                Screen::MissionMap | Screen::Codex | Screen::Cosmetics | Screen::Credits => {
                    self.events.push(UiAction::ReturnTitle)
                }
                Screen::Journey | Screen::Title => {}
            }
            return;
        }
        if self.session.screen == Screen::Paused {
            self.navigate_session_menu(i32::from(pad.down) - i32::from(pad.up));
        }
        if pad.secondary && self.session.screen == Screen::Playing {
            if let Some(run) = &mut self.session.mission {
                run.cycle_first_guard_order();
                self.notifications
                    .info("Controller order: first guard stance cycled");
            }
            return;
        }
        if !pad.confirm {
            return;
        }
        match self.session.screen {
            Screen::Title => self.events.push(if self.save_exists {
                UiAction::ContinueCampaign
            } else {
                UiAction::RequestNewCampaign
            }),
            Screen::MissionMap => self.events.push(UiAction::OpenLoadout),
            Screen::Loadout => self.events.push(UiAction::BeginMission),
            Screen::Results => self.events.push(UiAction::OpenMap),
            Screen::DemoEnd => self.events.push(UiAction::RequestDemoReplay),
            Screen::Paused => self.choose_session_menu_item(),
            Screen::Settings => self.events.push(UiAction::CloseSettings),
            Screen::Outfitter => self.events.push(UiAction::OpenLoadout),
            Screen::Records => self.events.push(UiAction::OpenOutfitter),
            Screen::Codex | Screen::Cosmetics | Screen::Credits => {
                self.events.push(UiAction::ReturnTitle)
            }
            Screen::Playing
            | Screen::Shop
            | Screen::Carriages
            | Screen::Guards
            | Screen::Upgrades
            | Screen::Journey => {}
        }
    }

    fn handle_camp_menu_gamepad(&mut self, pad: GamepadFrame) {
        if pad.cancel || pad.menu {
            self.events.push(UiAction::CloseCampMenu);
        } else {
            self.navigate_session_menu(i32::from(pad.down) - i32::from(pad.up));
            if pad.confirm {
                self.choose_session_menu_item();
            }
        }
    }

    fn selected_menu_action(&self) -> &UiAction {
        &ui::session_menu_items(self.session.camp_menu_open)[self.menu_cursor.index()].1
    }

    fn navigate_session_menu(&mut self, delta: i32) {
        self.menu_cursor.navigate(delta);
        if !self.save_exists && *self.selected_menu_action() == UiAction::Load {
            self.menu_cursor.navigate(delta);
        }
    }

    fn choose_session_menu_item(&mut self) {
        let action = self.selected_menu_action().clone();
        if self.save_exists || action != UiAction::Load {
            self.events.push(action);
        }
    }
}
