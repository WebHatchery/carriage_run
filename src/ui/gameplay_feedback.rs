//! Mission feedback that is intentionally separate from the dense HUD module.

use super::upgrade_visuals::{draw_panel_with_fill, GOLD, GOLD_SOFT, INK, PANEL};
use super::{touch_boost_rect, touch_brake_rect, touch_steer_left_rect, touch_steer_right_rect};
use crate::state::{Enemy, MissionRun};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::draw_text_centered_in_box;
use macroquad_toolkit::ui::draw_ui_text_ex;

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

pub(super) fn draw_boss_and_breakout(run: &MissionRun) {
    if let Some((name, phase, ratio)) = run.boss_status() {
        let rect = Rect::new(390.0, 101.0, 500.0, 42.0);
        draw_panel_with_fill(rect, Color::new(0.20, 0.045, 0.04, 0.94), true);
        draw_ui_text_ex(
            &format!("{} · {}", name, phase),
            rect.x + 14.0,
            rect.y + 18.0,
            macroquad_toolkit::prelude::TextStyle::new(14.0, GOLD).params(),
        );
        draw_rectangle(rect.x + 14.0, rect.y + 25.0, rect.w - 28.0, 8.0, PANEL);
        draw_rectangle(
            rect.x + 14.0,
            rect.y + 25.0,
            (rect.w - 28.0) * ratio,
            8.0,
            Color::new(0.86, 0.18, 0.16, 1.0),
        );
    }
    if let Some((progress, active)) = run.breakout_status() {
        let rect = Rect::new(
            364.0,
            if run.boss_status().is_some() {
                151.0
            } else {
                101.0
            },
            552.0,
            34.0,
        );
        draw_panel_with_fill(rect, Color::new(0.20, 0.12, 0.04, 0.92), active);
        draw_ui_text_ex(
            if active {
                ACTIVE_BREAKOUT_INSTRUCTION
            } else {
                "Prisoner security"
            },
            rect.x + 14.0,
            rect.y + 22.0,
            macroquad_toolkit::prelude::TextStyle::new(14.0, GOLD).params(),
        );
        draw_rectangle(rect.x + 260.0, rect.y + 12.0, 270.0, 9.0, PANEL);
        draw_rectangle(
            rect.x + 260.0,
            rect.y + 12.0,
            270.0 * progress,
            9.0,
            if active { GOLD } else { GOLD_SOFT },
        );
    }
}

pub(super) fn draw_offscreen_threat_pips(enemies: &[Enemy]) {
    for enemy in enemies.iter().filter(|enemy| enemy.is_active()) {
        let outside = enemy.pos.x < 250.0
            || enemy.pos.x > 1030.0
            || enemy.pos.y < 112.0
            || enemy.pos.y > 590.0;
        if !outside {
            continue;
        }
        let x = enemy.pos.x.clamp(264.0, 1016.0);
        let y = enemy.pos.y.clamp(118.0, 586.0);
        draw_circle(x, y, 7.0, Color::new(0.88, 0.28, 0.20, 0.96));
        draw_circle_lines(x, y, 10.0, 1.0, GOLD_SOFT);
        draw_triangle(
            vec2(x, y - 14.0),
            vec2(x - 5.0, y - 5.0),
            vec2(x + 5.0, y - 5.0),
            Color::new(0.96, 0.56, 0.26, 0.96),
        );
    }
}
