//! Mission loadout screen.

use super::upgrade_visuals::{
    draw_panel, draw_panel_with_fill, draw_section_label, GOLD as UI_GOLD, INK, MUTED, PANEL_ALT,
};
use super::widgets::{draw_menu_backdrop, draw_top_nav, virtual_button};
use super::{UiAction, UiContext};
use crate::state::{CarriageEquipment, GuardKind};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

pub(super) fn draw_loadout(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_menu_backdrop(ctx.assets);
    draw_top_nav(ctx, "Loadout", mouse, actions);

    let mission = ctx
        .data
        .missions
        .get(&ctx.session.campaign.selected_mission_id)
        .or_else(|| ctx.data.missions_ordered().first().copied());
    let Some(mission) = mission else {
        return;
    };

    draw_mission_summary(ctx, mission, Rect::new(80.0, 112.0, 1120.0, 112.0));
    draw_guard_group(ctx, false, 80.0, mouse, actions);
    draw_guard_group(ctx, true, 654.0, mouse, actions);

    if let Some((limit, boost_needed)) = timing_advisory(ctx, mission) {
        draw_badge(
            Rect::new(80.0, 642.0, 506.0, 42.0),
            &if boost_needed {
                format!("{limit:.0}s deadline · hold Boost on clear roads")
            } else {
                format!("{limit:.0}s deadline · cruise has safe headroom")
            },
            if boost_needed {
                Color::new(0.20, 0.12, 0.10, 1.0)
            } else {
                Color::new(0.10, 0.18, 0.12, 1.0)
            },
            INK,
        );
    }

    if virtual_button(
        Rect::new(700.0, 642.0, 154.0, 42.0),
        "Back",
        true,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::OpenMap);
    }
    if !crate::release_mode::is_demo()
        && virtual_button(
            Rect::new(872.0, 642.0, 154.0, 42.0),
            "Expedition",
            true,
            ButtonTone::Primary,
            mouse,
        )
    {
        actions.push(UiAction::OpenOutfitter);
    }
    if virtual_button(
        Rect::new(1044.0, 642.0, 154.0, 42.0),
        "Start Route",
        ctx.session.campaign.is_mission_unlocked(mission),
        ButtonTone::Positive,
        mouse,
    ) {
        actions.push(UiAction::BeginMission);
    }
}

fn draw_mission_summary(ctx: &UiContext<'_>, mission: &crate::data::MissionDef, rect: Rect) {
    let route_choice = ctx.session.campaign.selected_route_choice(mission);
    let route_name = route_choice
        .map(|choice| choice.name.as_str())
        .unwrap_or(mission.route.as_str());
    let (enemy_mix, hazard_mix) = loadout_mixes(ctx, mission);

    draw_panel(rect, false);
    draw_section_label("Mission Brief", rect.x + 22.0, rect.y + 18.0, 200.0);
    draw_text_block(
        &mission.name,
        rect.x + 22.0,
        rect.y + 23.0,
        218.0,
        27.0,
        22.0,
        2.0,
        INK,
    );
    draw_badge(
        Rect::new(rect.x + 22.0, rect.y + 50.0, 134.0, 25.0),
        &display_name(&mission.mission_type),
        Color::new(0.12, 0.16, 0.16, 1.0),
        MUTED,
    );
    draw_badge(
        Rect::new(rect.x + 22.0, rect.y + 79.0, 134.0, 25.0),
        route_name,
        Color::new(0.12, 0.16, 0.16, 1.0),
        MUTED,
    );
    draw_text_block(
        &mission.objective,
        rect.x + 256.0,
        rect.y + 12.0,
        360.0,
        49.0,
        16.0,
        3.0,
        MUTED,
    );
    if !mission.intro_text.is_empty() {
        // Courier-log flavor: a warm parchment tone sets it apart from the
        // mechanical objective above without adding another panel.
        const COURIER_LOG: Color = Color::new(0.82, 0.71, 0.49, 0.92);
        draw_text_block(
            &mission.intro_text,
            rect.x + 256.0,
            rect.y + 64.0,
            360.0,
            38.0,
            14.0,
            3.0,
            COURIER_LOG,
        );
    }
    draw_brief_mix(
        Rect::new(rect.x + 640.0, rect.y + 10.0, 195.0, 92.0),
        "Threats",
        &enemy_mix,
    );
    draw_brief_mix(
        Rect::new(rect.x + 856.0, rect.y + 10.0, 195.0, 92.0),
        "Hazards",
        &hazard_mix,
    );
}

fn timing_advisory(ctx: &UiContext<'_>, mission: &crate::data::MissionDef) -> Option<(f32, bool)> {
    let route_choice = ctx.session.campaign.selected_route_choice(mission);
    mission
        .time_limit
        .map(|limit| {
            let base = route_choice
                .map(|choice| limit + choice.time_limit_delta)
                .unwrap_or(limit)
                .max(30.0);
            base + if ctx.session.campaign.generous_timers {
                crate::state::GENEROUS_TIMER_BONUS
            } else {
                0.0
            }
        })
        .map(|limit| {
            let distance = route_choice
                .map(|choice| mission.distance + choice.distance_delta)
                .unwrap_or(mission.distance)
                .max(420.0);
            let base_speed = if mission.mission_type == "siege_supply_run" {
                15.2
            } else {
                18.3
            };
            let wheel_bonus = if ctx
                .session
                .campaign
                .is_equipment_equipped(CarriageEquipment::ReinforcedWheels)
            {
                ctx.session.campaign.wheel_level as f32 * 1.5
            } else {
                0.0
            };
            let cruise = (base_speed + wheel_bonus)
                * ctx.session.campaign.chassis_speed_mult
                * ctx.session.campaign.frame_speed_mult;
            let boost_needed = distance / limit > cruise * 0.82;
            (limit, boost_needed)
        })
}

fn loadout_mixes(
    ctx: &UiContext<'_>,
    mission: &crate::data::MissionDef,
) -> (Vec<String>, Vec<String>) {
    let mut enemies = mission.enemy_mix.clone();
    let mut hazards = mission.hazard_mix.clone();
    if let Some(choice) = ctx.session.campaign.selected_route_choice(mission) {
        enemies.extend(choice.enemy_add.iter().cloned());
        hazards.extend(choice.hazard_add.iter().cloned());
    }
    (enemies, hazards)
}

fn draw_brief_mix(rect: Rect, title: &str, values: &[String]) {
    draw_ui_text_ex(
        title,
        rect.x,
        rect.y + 15.0,
        TextStyle::new(15.0, UI_GOLD).params(),
    );
    let text = values
        .iter()
        .map(|value| display_name(value))
        .collect::<Vec<_>>()
        .join(", ");
    draw_text_block(
        &text,
        rect.x,
        rect.y + 20.0,
        rect.w,
        rect.h - 20.0,
        14.0,
        2.0,
        MUTED,
    );
}

fn draw_guard_group(
    ctx: &UiContext<'_>,
    ranged: bool,
    x: f32,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let width = 546.0;
    let camp = &ctx.session.campaign;
    draw_section_label(
        if ranged {
            "Mounted escort"
        } else {
            "Melee escort"
        },
        x,
        254.0,
        width,
    );
    let selected = if ranged {
        &camp.selected_ranged_ids
    } else {
        &camp.selected_guard_ids
    };
    let count = visible_slot_count(ctx, ranged);
    let slot_w = (width - 10.0 * (count - 1) as f32) / count as f32;
    for slot in 0..count {
        let rect = Rect::new(x + slot as f32 * (slot_w + 10.0), 276.0, slot_w, 66.0);
        let kind = selected.get(slot).map(|id| GuardKind::from_id(id));
        draw_panel_with_fill(rect, PANEL_ALT, kind.is_some());
        draw_ui_text_ex(
            &format!("Slot {}", slot + 1),
            rect.x + 12.0,
            rect.y + 22.0,
            TextStyle::new(15.0, MUTED).params(),
        );
        draw_text_block(
            kind.map_or("Empty", GuardKind::label),
            rect.x + 12.0,
            rect.y + 32.0,
            rect.w - 24.0,
            30.0,
            19.0,
            1.0,
            INK,
        );
        if kind.is_some()
            && virtual_button(
                Rect::new(rect.right() - 68.0, rect.y + 3.0, 64.0, 29.0),
                "Clear",
                true,
                ButtonTone::Muted,
                mouse,
            )
        {
            actions.push(if ranged {
                UiAction::ClearRangedSlot(slot)
            } else {
                UiAction::ClearGuardSlot(slot)
            });
        }
    }

    let kinds = if ranged {
        GuardKind::ranged_all()
    } else {
        GuardKind::melee_all()
    };
    for (index, kind) in kinds
        .into_iter()
        .filter(|kind| camp.is_guard_hired(*kind))
        .enumerate()
    {
        let rect = Rect::new(x, 362.0 + index as f32 * 85.0, width, 77.0);
        draw_panel(rect, false);
        let available = camp.is_guard_available(kind);
        super::sprites::draw_character(
            ctx.assets,
            kind.id(),
            vec2(x + 40.0, rect.center().y),
            vec2(64.0, 64.0),
            WHITE,
        );
        draw_ui_text_ex(
            kind.label(),
            x + 84.0,
            rect.y + 27.0,
            TextStyle::new(21.0, INK).params(),
        );
        let detail = if available {
            kind.ability_summary(camp.guard_star_level(kind)).to_owned()
        } else {
            format!(
                "Recovering · {} missions",
                camp.guard_recovery_missions(kind)
            )
        };
        let buttons_x = rect.right() - 16.0 - count as f32 * 42.0;
        draw_text_block(
            &detail,
            x + 84.0,
            rect.y + 36.0,
            buttons_x - x - 98.0,
            34.0,
            15.0,
            2.0,
            MUTED,
        );
        draw_ui_text_ex(
            "Assign slot",
            buttons_x,
            rect.y + 20.0,
            TextStyle::new(14.0, MUTED).params(),
        );
        for slot in 0..count {
            let equipped = selected.get(slot).is_some_and(|id| id == kind.id());
            if virtual_button(
                Rect::new(buttons_x + slot as f32 * 42.0, rect.y + 28.0, 38.0, 38.0),
                &(slot + 1).to_string(),
                available,
                if equipped {
                    ButtonTone::Positive
                } else {
                    ButtonTone::Secondary
                },
                mouse,
            ) {
                actions.push(if ranged {
                    UiAction::AssignRangedSlot(slot, kind.id().to_owned())
                } else {
                    UiAction::AssignGuardSlot(slot, kind.id().to_owned())
                });
            }
        }
    }
}

fn visible_slot_count(ctx: &UiContext<'_>, ranged: bool) -> usize {
    let campaign = &ctx.session.campaign;
    let unlocked_slots = if ranged {
        campaign.ranged_slot_count()
    } else {
        campaign.guard_slot_count()
    };
    let purchased = if ranged {
        GuardKind::ranged_all()
            .iter()
            .filter(|kind| campaign.is_guard_hired(**kind))
            .count()
    } else {
        GuardKind::melee_all()
            .iter()
            .filter(|kind| campaign.is_guard_hired(**kind))
            .count()
    };

    purchased.clamp(1, unlocked_slots)
}
