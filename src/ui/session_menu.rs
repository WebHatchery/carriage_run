//! Camp and pause menu actions over the current screen.

use super::gameplay;
use super::upgrade_visuals::{draw_panel, GOLD, INK, MUTED};
use super::widgets::{draw_notice, virtual_button};
use super::{UiAction, UiContext, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{draw_text_centered_in_box, ButtonTone};

const PAUSE_ITEMS: [(&str, UiAction, ButtonTone); 5] = [
    ("Resume", UiAction::ResumeGame, ButtonTone::Positive),
    ("Options", UiAction::OpenSettings, ButtonTone::Secondary),
    ("Save Game", UiAction::Save, ButtonTone::Secondary),
    ("Return to Title", UiAction::ReturnTitle, ButtonTone::Muted),
    ("Exit Game", UiAction::ExitGame, ButtonTone::Muted),
];

const CAMP_ITEMS: [(&str, UiAction, ButtonTone); 5] = [
    ("Back", UiAction::CloseCampMenu, ButtonTone::Positive),
    ("Save Game", UiAction::Save, ButtonTone::Secondary),
    ("Load Game", UiAction::Load, ButtonTone::Secondary),
    ("Return to Title", UiAction::ReturnTitle, ButtonTone::Muted),
    ("Exit Game", UiAction::ExitGame, ButtonTone::Muted),
];

pub(crate) fn session_menu_items(in_camp: bool) -> &'static [(&'static str, UiAction, ButtonTone)] {
    if in_camp {
        &CAMP_ITEMS
    } else {
        &PAUSE_ITEMS
    }
}

pub(super) fn draw_pause(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    // The road remains visible, but the pause panel owns all input.
    gameplay::draw_gameplay(ctx, vec2(-1.0, -1.0), &mut Vec::new());
    draw_session_menu(ctx, mouse, actions);
}

pub(super) fn draw_session_menu(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let in_camp = ctx.session.camp_menu_open;
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.60),
    );

    let panel = Rect::new(440.0, 140.0, 400.0, 440.0);
    draw_panel(panel, true);
    let title = if in_camp { "Camp Menu" } else { "Paused" };
    draw_text_centered_in_box(title, panel.x, panel.y + 16.0, panel.w, 48.0, 34.0, INK);
    for (index, (label, action, tone)) in session_menu_items(in_camp).iter().enumerate() {
        let rect = Rect::new(
            panel.x + 32.0,
            panel.y + 78.0 + 60.0 * index as f32,
            336.0,
            48.0,
        );
        let enabled = *action != UiAction::Load || ctx.save_exists;
        if virtual_button(rect, label, enabled, *tone, mouse) {
            actions.push(action.clone());
        }
        if enabled && ctx.menu_selection == index {
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, GOLD);
        }
    }
    if let Some(notice) = ctx.notice {
        draw_notice(
            notice,
            Rect::new(panel.x + 32.0, panel.bottom() - 56.0, panel.w - 64.0, 40.0),
        );
    } else if in_camp && !ctx.save_exists {
        draw_text_centered_in_box(
            "No saved campaign to load",
            panel.x + 32.0,
            panel.bottom() - 56.0,
            panel.w - 64.0,
            40.0,
            16.0,
            MUTED,
        );
    }
}
