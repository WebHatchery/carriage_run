//! Generated carriage sprite and equipment overlays.

use super::sprites::{draw_world, draw_world_rotated};
use crate::state::{CarriageDamageState, MissionRun};
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;

pub(super) fn draw_carriage(assets: &AssetManager, run: &MissionRun, motion: bool) {
    let visual = run.carriage_visual;
    let _ = (visual.armor_level, visual.ranged_slots);
    let id = match visual.chassis_slots {
        0..=2 => "scout_cart",
        3 => "merchant_wagon",
        _ => "heavy_wagon",
    };
    let damage_tint = match run.carriage.damage_state() {
        CarriageDamageState::Pristine => WHITE,
        CarriageDamageState::Worn => Color::new(0.96, 0.88, 0.72, 1.0),
        CarriageDamageState::Damaged => Color::new(0.94, 0.66, 0.52, 1.0),
        CarriageDamageState::Critical => Color::new(1.0, 0.42, 0.36, 1.0),
    };
    let livery = run.carriage_visual.livery_tint;
    let livery_tint = Color::new(livery[0], livery[1], livery[2], 1.0);
    let tint = if run.carriage.hit_flash.finished() {
        Color::new(
            damage_tint.r * livery_tint.r,
            damage_tint.g * livery_tint.g,
            damage_tint.b * livery_tint.b,
            1.0,
        )
    } else {
        Color::new(1.0, 0.66, 0.58, 1.0)
    };
    // The atlas hitch points left. Turn it up the road, then follow the bend
    // and the driver's steering without rotating mounted guards or badges.
    let mut angle = std::f32::consts::FRAC_PI_2;
    let mut carriage_pos = run.carriage.pos;
    if motion {
        let center = |y| crate::state::road_center_at_y(y, run.terrain_scroll);
        let y = carriage_pos.y;
        let bend = (center(y - 48.0) - center(y)) / 48.0;
        let steering = ((run.carriage.target_x - carriage_pos.x) * 0.003).clamp(-0.16, 0.16);
        angle += bend * 0.55 + steering;
        carriage_pos.y += (run.terrain_scroll / 16.0).sin() * 2.0;
    }
    draw_world_rotated(assets, id, carriage_pos, vec2(134.0, 116.0), tint, angle);
    let mut x = run.carriage.pos.x - 48.0;
    for (active, upgrade) in [
        (visual.iron_plating, "carriage_armor"),
        (visual.reinforced_wheels, "reinforced_wheels"),
        (visual.cargo_straps, "cargo_straps"),
        (visual.repair_kit, "repair_kit"),
        (visual.spiked_hubs, "spiked_hubs"),
        (visual.warding_lantern, "warding_lantern"),
    ] {
        if active {
            draw_world(
                assets,
                upgrade,
                vec2(x, carriage_pos.y + 48.0),
                vec2(26.0, 26.0),
                WHITE,
            );
            x += 19.0;
        }
    }
}
