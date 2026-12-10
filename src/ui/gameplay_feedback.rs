//! Mission feedback that is intentionally separate from the dense HUD module.

use super::upgrade_visuals::{draw_panel_with_fill, GOLD_SOFT, INK};
use super::{touch_boost_rect, touch_brake_rect, touch_steer_left_rect, touch_steer_right_rect};
use crate::state::MissionRun;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::draw_text_centered_in_box;

#[cfg(test)]
mod tests;

pub(super) const FIRST_ROUTE_LESSONS: [&str; 7] = [
    "Tap LEFT or RIGHT to keep the wagon on the road.",
    "A WAVE INCOMING warning gives you time to prepare.",
    "Drag a guard on the road to issue a move order.",
    "Tap a guard to switch between Roam and Hold.",
    "Drag a ranged guard onto a gold wagon slot to mount them.",
    "Tap BRAKE to steady rough hazards and protect cargo.",
    "Hold BOOST when the road is clear to reach the marker faster.",
];
pub(super) const ACTIVE_BREAKOUT_INSTRUCTION: &str = "BREAKOUT — Tap BRAKE or a guard";

pub(super) fn draw_touch_controls(run: &MissionRun, mouse: Vec2, colorblind_safe: bool) {
    let palette = crate::settings::colorblind_palette(colorblind_safe);
    let active_color = Color::new(palette[3].0, palette[3].1, palette[3].2, 1.0);
    for (rect, label, active) in [
        (touch_steer_left_rect(), "LEFT", false),
        (touch_steer_right_rect(), "RIGHT", false),
        (touch_brake_rect(), "BRAKE", run.is_braking()),
        (touch_boost_rect(), "BOOST", run.is_boosted()),
    ] {
        let held = active || (rect.contains(mouse) && is_mouse_button_down(MouseButton::Left));
        draw_panel_with_fill(
            rect,
            if held {
                Color::new(0.12, 0.24, 0.19, 1.0)
            } else {
                super::upgrade_visuals::PANEL_ALT
            },
            held,
        );
        draw_text_centered_in_box(
            label,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            18.0,
            if held { active_color } else { INK },
        );
    }
}

pub(super) fn first_route_lesson(run: &MissionRun) -> Option<&'static str> {
    if run.mission_id != "muddy_road" || run.elapsed > 24.0 {
        return None;
    }
    let index = ((run.elapsed / 3.2) as usize).min(FIRST_ROUTE_LESSONS.len() - 1);
    Some(FIRST_ROUTE_LESSONS[index])
}

pub(super) fn draw_offscreen_threat_pips(run: &MissionRun) {
    let play = super::play_rect();
    let inset = vec2(14.0, 14.0);
    let shake = run.screen_shake_offset();
    for enemy in run.enemies.iter().filter(|enemy| enemy.is_active()) {
        let position = enemy.pos + shake;
        if play.contains(position) {
            continue;
        }
        let center = position.clamp(play.point() + inset, play.point() + play.size() - inset);
        let toward = (position - center).normalize();
        let cross = vec2(-toward.y, toward.x);
        draw_circle(center.x, center.y, 7.0, Color::new(0.88, 0.28, 0.20, 0.96));
        draw_circle_lines(center.x, center.y, 10.0, 1.0, GOLD_SOFT);
        draw_triangle(
            center + toward * 14.0,
            center + toward * 5.0 + cross * 5.0,
            center + toward * 5.0 - cross * 5.0,
            Color::new(0.96, 0.56, 0.26, 0.96),
        );
    }
}
