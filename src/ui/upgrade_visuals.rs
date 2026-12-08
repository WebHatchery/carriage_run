//! Decorative drawing helpers for the carriage upgrade screen.

use super::sprites::{draw_character, draw_world};
use crate::state::CarriageEquipment;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::prelude::*;

pub(super) const GOLD: Color = Color::new(0.92, 0.66, 0.24, 1.0);
pub(super) const GOLD_SOFT: Color = Color::new(0.78, 0.56, 0.25, 0.72);
pub(super) const PANEL: Color = Color::new(0.055, 0.066, 0.056, 0.96);
pub(super) const PANEL_ALT: Color = Color::new(0.075, 0.086, 0.072, 0.97);
pub(super) const INK: Color = Color::new(0.98, 0.91, 0.70, 1.0);
pub(super) const MUTED: Color = Color::new(0.72, 0.78, 0.68, 1.0);

/// The game crest: a wagon wheel on the dark shield panel. Scales to the rect
/// so it reads the same on the routes header, the top-nav, and the title.
pub(super) fn draw_crest(rect: Rect) {
    let center = rect.center();
    let radius = rect.w.min(rect.h) * 0.34;

    // Tyre, wooden felloe, hollow centre, gold spokes and hub.
    draw_circle(
        center.x,
        center.y,
        radius + 3.0,
        Color::new(0.20, 0.13, 0.07, 1.0),
    );
    draw_circle(
        center.x,
        center.y,
        radius,
        Color::new(0.48, 0.32, 0.16, 1.0),
    );
    draw_circle(
        center.x,
        center.y,
        radius - 4.0,
        Color::new(0.08, 0.12, 0.10, 1.0),
    );
    for i in 0..6 {
        let angle = i as f32 * std::f32::consts::TAU / 6.0;
        draw_line(
            center.x,
            center.y,
            center.x + angle.cos() * (radius - 2.0),
            center.y + angle.sin() * (radius - 2.0),
            2.0,
            GOLD_SOFT,
        );
    }
    draw_circle(center.x, center.y, radius * 0.26, GOLD);
    draw_circle_lines(center.x, center.y, radius + 3.0, 1.5, GOLD_SOFT);
}

pub(super) fn gold_button(rect: Rect, label: &str, enabled: bool, mouse: Vec2) -> bool {
    let hovered = enabled && rect.contains_point(mouse);
    draw_surface(
        rect,
        &SurfaceStyle::new(if !enabled {
            Color::new(0.11, 0.12, 0.10, 0.78)
        } else if hovered {
            Color::new(0.08, 0.25, 0.13, 0.96)
        } else {
            Color::new(0.06, 0.18, 0.10, 0.96)
        })
        .with_border(
            1.0,
            if enabled {
                GOLD
            } else {
                Color::new(0.40, 0.34, 0.22, 0.65)
            },
        ),
    );
    draw_coin_stack(vec2(rect.x + 28.0, rect.y + rect.h * 0.5 + 1.0), 0.42);
    draw_text_centered_in_box(
        label,
        rect.x + 44.0,
        rect.y + 6.0,
        rect.w - 54.0,
        rect.h - 12.0,
        15.0,
        if enabled { INK } else { MUTED },
    );
    hovered && is_mouse_button_released(MouseButton::Left)
}

pub(super) fn small_close(rect: Rect, mouse: Vec2) -> bool {
    let hovered = rect.contains_point(mouse);
    draw_surface(
        rect,
        &SurfaceStyle::new(if hovered {
            Color::new(0.22, 0.13, 0.10, 1.0)
        } else {
            Color::new(0.12, 0.10, 0.08, 1.0)
        })
        .with_border(1.0, GOLD_SOFT),
    );
    draw_line(
        rect.x + 6.0,
        rect.y + 6.0,
        rect.right() - 6.0,
        rect.bottom() - 6.0,
        2.0,
        INK,
    );
    draw_line(
        rect.right() - 6.0,
        rect.y + 6.0,
        rect.x + 6.0,
        rect.bottom() + -6.0,
        2.0,
        INK,
    );
    hovered && is_mouse_button_released(MouseButton::Left)
}

pub(super) fn draw_section_title(label: &str, y: f32) {
    draw_line(304.0, y, 502.0, y, 1.0, GOLD_SOFT);
    draw_line(778.0, y, 976.0, y, 1.0, GOLD_SOFT);
    draw_text_centered_in_box(label, 510.0, y - 15.0, 260.0, 26.0, 22.0, GOLD);
}

pub(super) fn draw_section_label(label: &str, x: f32, y: f32, width: f32) {
    let line_width = (width * 0.2).min(120.0);
    let gap = 8.0;
    draw_line(x, y, x + line_width, y, 1.0, GOLD_SOFT);
    draw_line(x + width - line_width, y, x + width, y, 1.0, GOLD_SOFT);
    draw_text_centered_in_box(
        label,
        x + line_width + gap,
        y - 15.0,
        width - (line_width + gap) * 2.0,
        26.0,
        18.0,
        GOLD,
    );
}

pub(super) fn draw_panel(rect: Rect, strong: bool) {
    draw_panel_with_fill(
        rect,
        if strong {
            Color::new(0.08, 0.12, 0.10, 0.98)
        } else {
            PANEL
        },
        strong,
    );
}

pub(super) fn draw_panel_with_fill(rect: Rect, fill: Color, strong: bool) {
    let border = if strong {
        with_alpha(GOLD, 0.70)
    } else {
        with_alpha(MUTED, 0.24)
    };
    draw_surface(rect, &SurfaceStyle::new(fill).with_border(1.0, border));
}

pub(super) fn draw_upgrade_icon(assets: &AssetManager, id: &str, pos: Vec2, scale: f32) {
    if id == "mounted_archer" || id == "guard_training" {
        draw_character(
            assets,
            if id == "mounted_archer" {
                "archer"
            } else {
                "swordsman"
            },
            pos,
            vec2(72.0 * scale, 72.0 * scale),
            WHITE,
        );
    } else {
        draw_world(assets, id, pos, vec2(66.0 * scale, 58.0 * scale), WHITE);
    }
}

pub(super) fn draw_equipment_icon(
    assets: &AssetManager,
    equipment: CarriageEquipment,
    pos: Vec2,
    scale: f32,
) {
    draw_world(
        assets,
        equipment.id(),
        pos,
        vec2(62.0 * scale, 56.0 * scale),
        WHITE,
    );
}

/* Retired procedural upgrade artwork (replaced by `world_atlas`).
fn draw_spikes_icon(pos: Vec2, scale: f32) {
    let hub = Color::new(0.22, 0.14, 0.08, 1.0);
    let spike = Color::new(0.82, 0.84, 0.80, 1.0);
    draw_circle(pos.x, pos.y, 10.0 * scale, hub);
    draw_circle_lines(pos.x, pos.y, 10.0 * scale, 2.0 * scale, spike);
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;
        let (sin, cos) = angle.sin_cos();
        let base = vec2(pos.x + cos * 10.0 * scale, pos.y + sin * 10.0 * scale);
        let tip = vec2(pos.x + cos * 19.0 * scale, pos.y + sin * 19.0 * scale);
        let side = vec2(-sin, cos) * 3.0 * scale;
        draw_triangle(base + side, base - side, tip, spike);
    }
}

fn draw_lantern_icon(pos: Vec2, scale: f32) {
    let frame = Color::new(0.30, 0.24, 0.14, 1.0);
    let glass = Color::new(1.0, 0.86, 0.42, 0.92);
    draw_line(
        pos.x,
        pos.y - 18.0 * scale,
        pos.x,
        pos.y - 12.0 * scale,
        2.0 * scale,
        frame,
    );
    draw_rectangle(
        pos.x - 9.0 * scale,
        pos.y - 12.0 * scale,
        18.0 * scale,
        6.0 * scale,
        frame,
    );
    draw_circle(pos.x, pos.y + 2.0 * scale, 11.0 * scale, glass);
    draw_circle(
        pos.x,
        pos.y + 2.0 * scale,
        5.0 * scale,
        Color::new(1.0, 0.97, 0.8, 1.0),
    );
    draw_rectangle(
        pos.x - 11.0 * scale,
        pos.y + 12.0 * scale,
        22.0 * scale,
        5.0 * scale,
        frame,
    );
}

*/
fn draw_coin_stack(pos: Vec2, scale: f32) {
    let w = 24.0 * scale;
    let h = 7.0 * scale;
    for i in 0..4 {
        let y = pos.y + (3 - i) as f32 * h * 0.62;
        draw_ellipse(
            pos.x,
            y,
            w * 0.5,
            h * 0.55,
            0.0,
            Color::new(0.96, 0.70, 0.18, 1.0),
        );
        draw_ellipse_lines(
            pos.x,
            y,
            w * 0.5,
            h * 0.55,
            0.0,
            1.5 * scale,
            Color::new(0.40, 0.25, 0.06, 1.0),
        );
    }
}
