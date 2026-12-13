//! Mission instruments and controls, above and below the playable road.

use super::gameplay_feedback::{
    draw_offscreen_threat_pips, draw_touch_controls, first_route_lesson,
    ACTIVE_BREAKOUT_INSTRUCTION,
};
use super::gameplay_hud_art::draw_round_icon;
use super::upgrade_visuals::{GOLD, GOLD_SOFT, INK, MUTED, PANEL};
use super::widgets::{hover_tooltip, virtual_button};
use super::{UiAction, UiContext, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use crate::state::{MissionRun, PLAY_BOTTOM, PLAY_TOP};
use macroquad::prelude::*;
use macroquad_toolkit::notifications::NotificationType;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;
use std::borrow::Cow;

const GREEN: Color = Color::new(0.43, 0.74, 0.53, 1.0);
const BLUE: Color = Color::new(0.49, 0.72, 0.87, 1.0);

pub(super) fn draw_gameplay_hud(
    ctx: &UiContext<'_>,
    run: &MissionRun,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    offset: Vec2,
) {
    draw_rectangle(0.0, 0.0, LOGICAL_WIDTH, PLAY_TOP, PANEL);
    draw_line(0.0, PLAY_TOP, LOGICAL_WIDTH, PLAY_TOP, 2.0, GOLD_SOFT);
    for (x, icon, label, value, max, color, explanation) in [
        (
            16.0,
            "carriage",
            "Carriage",
            run.carriage.health,
            run.carriage.max_health,
            GREEN,
            "Hull health: impacts at zero end the route",
        ),
        (
            240.0,
            "cargo",
            "Cargo",
            run.carriage.cargo,
            run.carriage.max_cargo,
            GOLD,
            "Cargo integrity: protect the delivery to keep the reward",
        ),
    ] {
        draw_round_icon(vec2(x + 28.0, 43.0), icon);
        draw_instrument(x + 66.0, 138.0, label, value / max.max(1.0), color);
        hover_tooltip(
            ctx,
            icon,
            explanation,
            Rect::new(x, 10.0, 205.0, 66.0),
            mouse,
        );
    }
    let special = run.mission_kind.label().zip(run.special_ratio());
    draw_instrument(
        477.0,
        if special.is_some() { 222.0 } else { 406.0 },
        &run.mission_name,
        run.progress_ratio(),
        GREEN,
    );
    if let Some((label, ratio)) = special {
        let color = if run.breakout_in_progress() {
            GOLD
        } else {
            BLUE
        };
        draw_instrument(732.0, 151.0, label, ratio, color);
        if let Some(mult) = run.ride_smoothness_multiplier() {
            label_at(&format!("Smooth ×{mult:.2}"), 732.0, 76.0, 14.0, BLUE);
        }
    }
    if let Some((name, phase, ratio)) = run.boss_status() {
        draw_text_block(
            &format!("{name} · {phase}"),
            477.0,
            61.0,
            244.0,
            20.0,
            14.0,
            0.0,
            GOLD,
        );
        bar(
            477.0,
            82.0,
            222.0,
            5.0,
            ratio,
            Color::new(0.86, 0.18, 0.16, 1.0),
        );
    }
    let (time, color) = timer_label(run);
    label_at(
        if run.time_limit.is_some() {
            "Time left"
        } else {
            "Elapsed"
        },
        923.0,
        32.0,
        14.0,
        MUTED,
    );
    label_at(&time, 923.0, 60.0, 26.0, color);
    for (rect, label, enabled, action) in [
        (
            Rect::new(1020.0, 36.0, 112.0, 48.0),
            "Repair",
            run.repair_available(),
            UiAction::UseRepair,
        ),
        (
            Rect::new(1146.0, 36.0, 112.0, 48.0),
            "Pause",
            true,
            UiAction::PauseGame,
        ),
    ] {
        if virtual_button(rect, label, enabled, ButtonTone::Secondary, mouse) {
            actions.push(action);
        }
    }

    if let Some(journey) = &ctx.session.journey {
        label_at(
            &format!("Leg {}  ·  {}g banked", journey.leg, journey.banked_gold),
            16.0,
            82.0,
            14.0,
            INK,
        );
    }
    if run.is_in_night_stretch() {
        label_at("Night stretch", 240.0, 82.0, 14.0, BLUE);
    }
    draw_offscreen_threat_pips(run, offset);
    draw_deck(ctx, run, mouse);
}

fn label_at(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_ui_text_ex(text, x, y, TextStyle::new(size, color).params());
}

fn bar(x: f32, y: f32, w: f32, h: f32, ratio: f32, color: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.20, 0.23, 0.20, 1.0));
    draw_rectangle(x, y, w * ratio.clamp(0.0, 1.0), h, color);
}

fn draw_instrument(x: f32, w: f32, label: &str, ratio: f32, color: Color) {
    label_at(label, x, 37.0, 20.0, INK);
    bar(x, 51.0, w - 49.0, 6.0, ratio, color);
    draw_text_right(
        &format!("{:.0}%", 100.0 * ratio),
        x + w,
        59.0,
        TextStyle::new(15.0, color),
    );
}

fn draw_deck(ctx: &UiContext<'_>, run: &MissionRun, mouse: Vec2) {
    draw_rectangle(
        0.0,
        PLAY_BOTTOM,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT - PLAY_BOTTOM,
        PANEL,
    );
    draw_line(0.0, PLAY_BOTTOM, LOGICAL_WIDTH, PLAY_BOTTOM, 2.0, GOLD_SOFT);
    draw_touch_controls(run, mouse, ctx.settings.colorblind_safe);
    let (state, color) = if run.is_slowed() {
        ("Slowed", GOLD)
    } else if run.is_boosted() {
        ("Boosting", GREEN)
    } else if run.is_braking() {
        ("Braking", BLUE)
    } else {
        ("Cruising", MUTED)
    };
    label_at(state, 226.0, 639.0, 16.0, color);
    label_at(
        &format!("{:.0} mph", run.speed_readout()),
        226.0,
        671.0,
        25.0,
        INK,
    );
    bar(226.0, 686.0, 104.0, 4.0, run.speed_ratio(), color);

    let (instruction, color) = mission_instruction(ctx, run);
    draw_text_block(&instruction, 364.0, 614.0, 638.0, 43.0, 18.0, 2.0, color);
    for (i, guard) in run.guards.iter().enumerate() {
        let x = 366.0 + i as f32 * 106.0;
        super::sprites::draw_character(
            ctx.assets,
            guard.kind.id(),
            vec2(x + 16.0, 683.0),
            vec2(34.0, 34.0),
            WHITE,
        );
        label_at(
            if guard.is_active() {
                guard.stance_label()
            } else {
                "Down"
            },
            x + 37.0,
            682.0,
            14.0,
            MUTED,
        );
        bar(
            x + 37.0,
            690.0,
            53.0,
            4.0,
            guard.health / guard.max_health.max(1.0),
            GREEN,
        );
    }
}

fn mission_instruction<'a>(ctx: &UiContext<'a>, run: &'a MissionRun) -> (Cow<'a, str>, Color) {
    if run.breakout_in_progress() {
        return (ACTIVE_BREAKOUT_INSTRUCTION.into(), GOLD);
    }
    if let Some(wave) = run.wave_telegraph() {
        return (format!("Wave {wave} incoming").into(), GOLD);
    }
    if let Some(notice) = ctx
        .notice
        .filter(|notice| notice.notification_type != NotificationType::Info)
    {
        return (
            notice.message.as_str().into(),
            notice.notification_type.color(),
        );
    }
    if ctx.session.campaign.alerts_enabled && run.alert.timer > 0.0 {
        return (run.alert.text.as_str().into(), INK);
    }
    let objective = ctx
        .data
        .missions
        .get(&run.mission_id)
        .map_or("Reach the end of the road safely.", |mission| {
            mission.objective.as_str()
        });
    let instruction = first_route_lesson(run)
        .or_else(|| ctx.notice.map(|notice| notice.message.as_str()))
        .unwrap_or(objective);
    (instruction.into(), INK)
}

fn timer_label(run: &MissionRun) -> (String, Color) {
    let seconds = if let Some(limit) = run.time_limit {
        (limit - run.elapsed).max(0.0)
    } else {
        run.elapsed
    };
    let color = if run.time_limit.is_some() && seconds <= 12.0 {
        Color::new(1.0, 0.45, 0.32, 1.0)
    } else {
        INK
    };
    (format_mmss(seconds), color)
}
