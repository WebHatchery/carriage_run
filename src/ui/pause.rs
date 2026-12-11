//! Paused route controls over a stationary view of the road.

use super::gameplay;
use super::upgrade_visuals::{draw_panel, GOLD, INK};
use super::widgets::{draw_notice, virtual_button};
use super::{UiAction, UiContext, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{draw_text_centered_in_box, ButtonTone};

pub(crate) const PAUSE_ITEMS: [(&str, UiAction, ButtonTone); 5] = [
    ("Resume", UiAction::ResumeGame, ButtonTone::Positive),
    ("Options", UiAction::OpenSettings, ButtonTone::Secondary),
    ("Save Game", UiAction::Save, ButtonTone::Secondary),
    ("Return to Title", UiAction::ReturnTitle, ButtonTone::Muted),
    ("Exit Game", UiAction::ExitGame, ButtonTone::Muted),
];

pub(super) fn draw_pause(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    // The road remains visible, but the pause panel owns all input.
    gameplay::draw_gameplay(ctx, vec2(-1.0, -1.0), &mut Vec::new());
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.60),
    );

    let panel = Rect::new(440.0, 140.0, 400.0, 440.0);
    draw_panel(panel, true);
    draw_text_centered_in_box("Paused", panel.x, panel.y + 16.0, panel.w, 48.0, 34.0, INK);
    for (index, (label, action, tone)) in PAUSE_ITEMS.iter().enumerate() {
        let rect = Rect::new(
            panel.x + 32.0,
            panel.y + 78.0 + 60.0 * index as f32,
            336.0,
            48.0,
        );
        if virtual_button(rect, label, true, *tone, mouse) {
            actions.push(action.clone());
        }
        if ctx.pause_selection == index {
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, GOLD);
        }
    }
    if let Some(notice) = ctx.notice {
        draw_notice(
            notice,
            Rect::new(panel.x + 32.0, panel.bottom() - 56.0, panel.w - 64.0, 40.0),
        );
    }
}
