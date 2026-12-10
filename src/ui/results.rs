//! Mission results breakdown and reward explanation.

use super::mission_map;
use super::upgrade_visuals::{draw_panel, GOLD as UI_GOLD, GOLD_SOFT, INK, MUTED};
use super::widgets::{draw_menu_backdrop, star_label, virtual_button};
use super::{UiAction, UiContext};
use crate::state::MissionReport;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

pub(super) fn draw_results(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_menu_backdrop(ctx.assets);
    let Some(result) = &ctx.session.result else {
        mission_map::draw_mission_map(ctx, mouse, actions);
        return;
    };

    let panel = Rect::new(220.0, 65.0, 840.0, 590.0);
    draw_panel(panel, true);
    draw_results_header(ctx, result, panel);
    draw_bonus(ctx, result, panel);
    draw_results_stats(result, panel);
    draw_results_footer(ctx, result, panel);

    let button_y = panel.bottom() - 54.0;
    for (offset, label, tone, action) in [
        (-238.0, "Map", ButtonTone::Primary, UiAction::OpenMap),
        (
            -68.0,
            "Retry",
            ButtonTone::Secondary,
            UiAction::RetryMission,
        ),
        (
            102.0,
            "Upgrades",
            ButtonTone::Positive,
            UiAction::OpenUpgrades,
        ),
    ] {
        let rect = Rect::new(panel.center().x + offset, button_y, 136.0, 40.0);
        if virtual_button(rect, label, true, tone, mouse) {
            actions.push(action);
        }
    }
}

fn draw_results_header(ctx: &UiContext<'_>, result: &MissionReport, panel: Rect) {
    let is_campaign_finale = result.success && result.mission_id == "kings_end";
    draw_text_centered_in_box(
        if is_campaign_finale {
            "The King's Road Is Open"
        } else if result.success {
            "Route Complete"
        } else {
            "Route Failed"
        },
        panel.x + 30.0,
        panel.y + 18.0,
        panel.w - 60.0,
        49.0,
        36.0,
        INK,
    );
    draw_text_centered_in_box(
        &result.mission_name,
        panel.x + 30.0,
        panel.y + 67.0,
        panel.w - 60.0,
        34.0,
        22.0,
        MUTED,
    );
    if is_campaign_finale {
        draw_text_centered_in_box(
            "The charter is complete. Every road now leads home.",
            panel.x + 36.0,
            panel.y + 102.0,
            panel.w - 72.0,
            24.0,
            16.0,
            UI_GOLD,
        );
    }
    draw_text_centered_in_box(
        &star_label(result.stars),
        panel.x + 30.0,
        panel.y + 126.0,
        panel.w - 60.0,
        28.0,
        26.0,
        UI_GOLD,
    );
    draw_text_centered_in_box(
        &ctx.localization.display("results.stars"),
        panel.x + 56.0,
        panel.y + 156.0,
        panel.w - 112.0,
        24.0,
        12.0,
        MUTED,
    );
}

fn draw_bonus(ctx: &UiContext<'_>, result: &MissionReport, panel: Rect) {
    if let Some(met) = result.bonus_met {
        let bonus_text = ctx
            .data
            .missions
            .get(&result.mission_id)
            .map(|mission| mission.bonus_objective.as_str())
            .unwrap_or("");
        let row_y = panel.y + 186.0;
        draw_ui_text_ex(
            "Bonus",
            panel.x + 52.0,
            row_y + 22.0,
            TextStyle::new(16.0, UI_GOLD).params(),
        );
        draw_text_block_ex(
            bonus_text,
            panel.x + 152.0,
            row_y,
            panel.w - 318.0,
            30.0,
            TextStyle::new(14.0, MUTED),
            10.0,
        );
        let (badge_text, badge_bg, badge_fg) = if met {
            (
                "Met",
                Color::new(0.08, 0.22, 0.12, 1.0),
                Color::new(0.64, 0.92, 0.68, 1.0),
            )
        } else {
            (
                "Missed",
                Color::new(0.24, 0.09, 0.08, 1.0),
                Color::new(0.96, 0.66, 0.60, 1.0),
            )
        };
        draw_badge(
            Rect::new(panel.right() - 148.0, row_y, 96.0, 28.0),
            badge_text,
            badge_bg,
            badge_fg,
        );
    }
    let y = panel.y + 221.0;
    draw_line(panel.x + 52.0, y, panel.right() - 52.0, y, 1.0, GOLD_SOFT);
}

fn draw_results_stats(result: &MissionReport, panel: Rect) {
    let entries_x = panel.x + 52.0;
    let entries_w = panel.w - 104.0;
    draw_result_pair(
        Rect::new(entries_x, panel.y + 231.0, entries_w, 32.0),
        "Outcome",
        &result.reason,
        116.0,
    );

    let gap = 36.0;
    let width = (entries_w - gap) * 0.5;
    for (x, label_width, rows) in [
        (entries_x, 184.0, payout_stats(result)),
        (entries_x + width + gap, 102.0, escort_stats(result)),
    ] {
        for (row, (label, value)) in rows.iter().enumerate() {
            let y = panel.y + 273.0 + row as f32 * 31.0;
            draw_result_pair(Rect::new(x, y, width, 27.0), label, value, label_width);
        }
    }
}

fn draw_result_pair(rect: Rect, label: &str, value: &str, label_width: f32) {
    draw_text_block_ex(
        label,
        rect.x,
        rect.y,
        label_width,
        rect.h,
        TextStyle::new(17.0, MUTED),
        9.0,
    );
    let offset = label_width + 12.0;
    draw_text_block_ex(
        value,
        rect.x + offset,
        rect.y,
        rect.w - offset,
        rect.h,
        TextStyle::new(17.0, INK),
        9.0,
    );
}

fn payout_stats(result: &MissionReport) -> Vec<(&'static str, String)> {
    let mut stats = vec![
        ("Route", result.route_name.clone()),
        ("Score", result.score.to_string()),
        (
            "Contract + Performance",
            format!(
                "{} gold",
                result.reward - result.reward_breakdown.bonus_objective
            ),
        ),
        (
            "Bonus Objective",
            format!("+{} gold", result.reward_breakdown.bonus_objective),
        ),
    ];
    if result.gold_penalty > 0 {
        stats.push(("Losses", format!("-{} gold", result.gold_penalty)));
    }
    stats.push(("Total Reward", format!("{} gold", result.reward)));
    stats
}

fn escort_stats(result: &MissionReport) -> Vec<(&str, String)> {
    let mut stats = vec![
        (
            "Carriage",
            format!("{:.0}%", result.carriage_health_ratio * 100.0),
        ),
        ("Cargo", format!("{:.0}%", result.cargo_ratio * 100.0)),
    ];
    if let (Some(label), Some(ratio)) = (&result.special_label, result.special_ratio) {
        stats.push((label, format!("{:.0}%", ratio * 100.0)));
    }
    stats.push(("Threats", result.enemies_defeated.to_string()));
    stats.push((
        "Seen",
        format!(
            "{} threats / {} hazards",
            result.enemies_encountered, result.hazards_encountered
        ),
    ));
    let time_value = result
        .time_limit
        .map(|limit| format!("{:.0}s / {:.0}s", result.elapsed, limit))
        .unwrap_or_else(|| format!("{:.0}s", result.elapsed));
    stats.push(("Time", time_value));
    stats
}

fn draw_results_footer(ctx: &UiContext<'_>, result: &MissionReport, panel: Rect) {
    draw_text_centered_in_box(
        &ctx.localization.display("results.reward"),
        panel.x + 52.0,
        panel.bottom() - 123.0,
        panel.w - 104.0,
        24.0,
        12.0,
        MUTED,
    );

    if result.success {
        if let Some(outro) = ctx
            .data
            .missions
            .get(&result.mission_id)
            .map(|mission| mission.outro_text.as_str())
            .filter(|outro| !outro.is_empty())
        {
            const COURIER_LOG: Color = Color::new(0.82, 0.71, 0.49, 0.92);
            draw_text_centered_in_box(
                outro,
                panel.x + 52.0,
                panel.bottom() - 96.0,
                panel.w - 104.0,
                34.0,
                15.0,
                COURIER_LOG,
            );
        }
    }
}
