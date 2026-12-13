//! The winding road, its roadside terrain, and wheel dust.

use super::sprites::draw_world;
use super::LOGICAL_WIDTH;
use crate::state::{
    road_center_at_y, road_left_at_y, road_right_at_y, MissionRun, PLAY_BOTTOM, PLAY_TOP,
    ROAD_WIDTH,
};
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;

// Cover the follow offset plus eight pixels of impact shake.
const ROAD_BLEED: f32 = 8.0;
const ROAD_TOP: f32 = PLAY_TOP - ROAD_BLEED - 6.0;
const ROAD_BOTTOM: f32 = PLAY_BOTTOM + ROAD_BLEED + 30.0;

pub(super) fn draw_road(assets: &AssetManager, run: &MissionRun, route_motion_enabled: bool) {
    let palette = road_palette(run);
    let terrain = if route_motion_enabled {
        run.terrain_scroll
    } else {
        0.0
    };

    draw_rectangle(
        -ROAD_BLEED,
        ROAD_TOP,
        LOGICAL_WIDTH + ROAD_BLEED * 2.0,
        ROAD_BOTTOM - ROAD_TOP,
        palette.ground,
    );
    draw_rectangle(
        -ROAD_BLEED,
        ROAD_TOP,
        LOGICAL_WIDTH + ROAD_BLEED * 2.0,
        ROAD_BOTTOM - ROAD_TOP,
        palette.shadow,
    );
    let distance = run.terrain_scroll;
    draw_winding_road_band(distance, ROAD_WIDTH * 0.5 + 54.0, palette.road_edge);
    draw_winding_road_band(distance, ROAD_WIDTH * 0.5, palette.road);
    draw_winding_road_band(distance, ROAD_WIDTH * 0.5 - 10.0, palette.road_highlight);
    draw_winding_road_edges(
        distance,
        ROAD_WIDTH * 0.5,
        4.0,
        Color::new(0.30, 0.24, 0.16, 1.0),
    );
    draw_winding_road_edges(
        distance,
        ROAD_WIDTH * 0.5 + 36.0,
        12.0,
        Color::new(0.08, 0.08, 0.05, 0.28),
    );

    let mut y = ROAD_TOP - 104.0 + terrain.rem_euclid(104.0);
    while y < ROAD_BOTTOM {
        let end = y + 48.0;
        draw_line(
            road_center_at_y(y, distance),
            y,
            road_center_at_y(end, distance),
            end,
            8.0,
            palette.lane,
        );
        y += 104.0;
    }

    let play_h = ROAD_BOTTOM - ROAD_TOP + 120.0;
    let start = ROAD_TOP - 60.0;

    // Keep each stand rooted beside the same stretch of road as it scrolls.
    // Offset the two banks so their canopies don't form matching rows.
    for side in [-1.0, 1.0] {
        for i in 0..16 {
            let seed = i + if side > 0.0 { 17 } else { 0 };
            let y = start + (terrain + seed as f32 * 89.0).rem_euclid(play_h);
            let verge = if route_motion_enabled {
                road_center_at_y(y, distance) + side * (ROAD_WIDTH * 0.5 + 54.0)
            } else {
                // Keep stationary foliage outside even the widest bends.
                LOGICAL_WIDTH * 0.5 + side * (ROAD_WIDTH * 0.5 + 140.0)
            };
            let width = if side < 0.0 {
                verge
            } else {
                LOGICAL_WIDTH - verge
            };
            let depth = 0.15 + (seed * 3 % 17) as f32 * 0.05;
            let x = verge + side * (36.0 + (width - 36.0) * depth);
            draw_roadside(assets, vec2(x, y), seed, palette.foliage);
        }
    }

    for i in 0..26 {
        let y = start + ((i as f32 * 49.0 + terrain).rem_euclid(play_h));
        let left = road_left_at_y(y, distance) + 54.0;
        let right = road_right_at_y(y, distance) - 54.0;
        let x = left + (((i * 83) % 590) as f32 / 590.0) * (right - left);
        draw_road_pebble(vec2(x, y), 0.7 + (i % 3) as f32 * 0.22);
    }

    let finish_alpha = (run.progress_ratio() - 0.86).max(0.0) / 0.14;
    if finish_alpha > 0.0 {
        let y = PLAY_TOP + 22.0;
        draw_line(
            road_left_at_y(y, distance),
            y,
            road_right_at_y(y, distance),
            y,
            16.0,
            Color::new(0.92, 0.86, 0.55, finish_alpha.min(1.0)),
        );
    }
}

#[derive(Clone, Copy)]
struct RoadPalette {
    ground: Color,
    foliage: Color,
    shadow: Color,
    road_edge: Color,
    road: Color,
    road_highlight: Color,
    lane: Color,
}

fn road_palette(run: &MissionRun) -> RoadPalette {
    let mut palette = match run.biome.as_str() {
        "ashen_march" => RoadPalette {
            foliage: Color::new(0.82, 0.49, 0.32, 0.84),
            ground: Color::new(0.24, 0.10, 0.06, 1.0),
            shadow: Color::new(0.12, 0.04, 0.03, 0.26),
            road_edge: Color::new(0.18, 0.10, 0.08, 1.0),
            road: Color::new(0.34, 0.24, 0.20, 1.0),
            road_highlight: Color::new(0.62, 0.32, 0.20, 0.30),
            lane: Color::new(0.96, 0.60, 0.30, 0.68),
        },
        "moonlit_frontier" => RoadPalette {
            foliage: Color::new(0.38, 0.55, 0.92, 0.84),
            ground: Color::new(0.06, 0.11, 0.24, 1.0),
            shadow: Color::new(0.02, 0.04, 0.12, 0.24),
            road_edge: Color::new(0.12, 0.16, 0.26, 1.0),
            road: Color::new(0.27, 0.29, 0.39, 1.0),
            road_highlight: Color::new(0.46, 0.62, 0.82, 0.28),
            lane: Color::new(0.72, 0.82, 1.0, 0.66),
        },
        _ => RoadPalette {
            foliage: Color::new(0.61, 0.78, 0.62, 0.84),
            ground: Color::new(0.07, 0.24, 0.13, 1.0),
            shadow: Color::new(0.05, 0.12, 0.08, 0.18),
            road_edge: Color::new(0.16, 0.12, 0.08, 1.0),
            road: Color::new(0.43, 0.32, 0.19, 1.0),
            road_highlight: Color::new(0.54, 0.41, 0.24, 0.28),
            lane: Color::new(0.76, 0.66, 0.42, 0.62),
        },
    };
    if run
        .hazard_palette
        .iter()
        .any(|hazard| hazard == "night_stretch")
    {
        palette.foliage.r *= 0.65;
        palette.foliage.g *= 0.70;
        palette.ground = Color::new(
            palette.ground.r * 0.62,
            palette.ground.g * 0.62,
            (palette.ground.b + 0.08).min(1.0),
            palette.ground.a,
        );
        palette.lane = Color::new(
            (palette.lane.r + 0.10).min(1.0),
            (palette.lane.g + 0.12).min(1.0),
            1.0,
            palette.lane.a,
        );
    }
    palette
}

pub(super) fn draw_wheel_dust(run: &MissionRun) {
    let intensity = run.speed_ratio();
    if intensity <= 0.05 {
        return;
    }
    let rect = run.carriage.rect();
    let scroll = run.terrain_scroll;
    let tint = if run.is_slowed() {
        Color::new(0.34, 0.24, 0.14, 1.0)
    } else {
        Color::new(0.60, 0.52, 0.38, 1.0)
    };
    for &wheel_x in &[rect.x + 12.0, rect.right() - 12.0] {
        for i in 0..4 {
            let phase = (scroll * 0.9 + i as f32 * 15.0).rem_euclid(46.0) / 46.0;
            let y = rect.bottom() - 8.0 + phase * 40.0;
            let alpha = (1.0 - phase) * 0.30 * intensity;
            let radius = 3.5 + phase * 7.0;
            draw_circle(
                wheel_x + (i as f32 - 1.5) * 3.5,
                y,
                radius,
                Color::new(tint.r, tint.g, tint.b, alpha),
            );
        }
    }
}

fn draw_winding_road_band(distance: f32, half_width: f32, color: Color) {
    let mut y = ROAD_TOP;
    while y < ROAD_BOTTOM {
        let next_y = (y + 20.0).min(ROAD_BOTTOM);
        let top = road_center_at_y(y, distance);
        let bottom = road_center_at_y(next_y, distance);
        draw_road_segment(top, bottom, y, next_y, half_width, color);
        y = next_y;
    }
}

fn draw_road_segment(top: f32, bottom: f32, y: f32, next_y: f32, half_width: f32, color: Color) {
    let tl = vec2(top - half_width, y);
    let tr = vec2(top + half_width, y);
    let bl = vec2(bottom - half_width, next_y);
    let br = vec2(bottom + half_width, next_y);
    draw_triangle(tl, tr, bl, color);
    draw_triangle(tr, br, bl, color);
}

fn draw_winding_road_edges(distance: f32, half_width: f32, thickness: f32, color: Color) {
    let mut y = ROAD_TOP;
    while y < ROAD_BOTTOM {
        let next_y = (y + 18.0).min(ROAD_BOTTOM);
        let top = road_center_at_y(y, distance);
        let bottom = road_center_at_y(next_y, distance);
        draw_line(
            top - half_width,
            y,
            bottom - half_width,
            next_y,
            thickness,
            color,
        );
        draw_line(
            top + half_width,
            y,
            bottom + half_width,
            next_y,
            thickness,
            color,
        );
        y = next_y;
    }
}

fn draw_roadside(assets: &AssetManager, pos: Vec2, seed: usize, tint: Color) {
    let scale = 0.78 + (seed * 7 % 9) as f32 * 0.055;
    let (id, size) = if seed.is_multiple_of(2) {
        ("tree", vec2(78.0, 72.0) * scale)
    } else {
        ("bush", vec2(52.0, 39.0) * scale)
    };

    // Overlapping, faint leaf textures break up the flat soil around the roots.
    let cover = Color { a: 0.16, ..tint };
    let spread = if seed.is_multiple_of(3) { -1.0 } else { 1.0 };
    draw_world(
        assets,
        "bush",
        pos + vec2(12.0 * spread, 5.0),
        size * 1.65,
        cover,
    );
    draw_world(
        assets,
        "bush",
        pos + vec2(-18.0 * spread, 16.0),
        size * 1.2,
        cover,
    );

    // Use the canopy outline for a cast shadow and a tighter contact shadow.
    let shadow = Color::new(0.02, 0.04, 0.03, 0.29);
    draw_world(
        assets,
        id,
        pos + size * vec2(0.10, 0.17),
        size * 1.06,
        shadow,
    );
    draw_world(assets, id, pos + size * vec2(0.02, 0.08), size, shadow);
    draw_world(assets, id, pos, size, tint);
}

fn draw_road_pebble(pos: Vec2, scale: f32) {
    let color = Color::new(0.36, 0.29, 0.18, 0.62);
    draw_circle(pos.x, pos.y, 3.0 * scale, color);
    draw_circle(
        pos.x + 11.0 * scale,
        pos.y + 5.0 * scale,
        2.2 * scale,
        Color::new(0.31, 0.24, 0.15, 0.50),
    );
}
