//! Routes screen and mission selection layout.

use super::mission_map_art::{draw_lock, draw_mini_icon, draw_mission_thumbnail, draw_reward};
use super::upgrade_visuals::{draw_panel_with_fill, GOLD as UI_GOLD, INK, MUTED};
use super::widgets::{draw_menu_backdrop, draw_top_nav, hover_tooltip, virtual_button};
use super::{UiAction, UiContext, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use crate::data::{MissionDef, RouteChoiceDef};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::grouped;
use std::borrow::Cow;

const CARD_WIDTH: f32 = 280.0;
const CARD_HEIGHT: f32 = 104.0;
const LOCK_SIZE: f32 = 64.0;
const CARD_GAP: f32 = 16.0;
const GRID_LEFT: f32 = 44.0;

pub(super) fn draw_mission_map(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_menu_backdrop(ctx.assets);
    draw_top_nav(ctx, "Routes", mouse, actions);

    let missions = ctx.data.missions_ordered();
    let campaign = &ctx.session.campaign;
    let visible: Vec<&MissionDef> = missions
        .iter()
        .copied()
        .filter(|mission| {
            campaign.is_mission_unlocked(mission) || campaign.is_mission_near_unlock(mission)
        })
        .collect();
    const PAGE_SIZE: usize = 8;
    let pages = visible.len().div_ceil(PAGE_SIZE);
    let selected_index = visible
        .iter()
        .position(|mission| mission.id == campaign.selected_mission_id)
        .unwrap_or(0);
    let page = ctx
        .session
        .route_page
        .unwrap_or(selected_index / PAGE_SIZE)
        .min(pages.saturating_sub(1));
    if pages > 1 {
        draw_page_navigation(page, pages, mouse, actions);
    }

    let mut x = GRID_LEFT;
    let mut y = 114.0;
    for mission in visible.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE) {
        let unlocked = campaign.is_mission_unlocked(mission);
        let width = if unlocked { CARD_WIDTH } else { LOCK_SIZE };
        if x + width > LOGICAL_WIDTH - GRID_LEFT {
            x = GRID_LEFT;
            y += CARD_HEIGHT + CARD_GAP;
        }

        if unlocked {
            let rect = Rect::new(x, y, width, CARD_HEIGHT);
            if draw_mission_card(ctx, mission, rect, mouse) {
                actions.push(UiAction::SelectMission(mission.id.clone()));
            }
        } else {
            let rect = Rect::new(x, y + (CARD_HEIGHT - LOCK_SIZE) * 0.5, width, LOCK_SIZE);
            if draw_locked_card(ctx, mission, rect, mouse) {
                actions.push(UiAction::InspectLockedRoute(mission.id.clone()));
            }
        }
        x += width + CARD_GAP;
    }

    let selected = ctx
        .data
        .missions
        .get(&campaign.selected_mission_id)
        .or_else(|| missions.first().copied());
    if let Some(mission) = selected {
        draw_selected_route(ctx, mission, mouse, actions);
    }
}

fn draw_page_navigation(page: usize, pages: usize, mouse: Vec2, actions: &mut Vec<UiAction>) {
    if virtual_button(
        Rect::new(448.0, 360.0, 124.0, 44.0),
        "Previous",
        page > 0,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::BrowseRoutes(page - 1));
    }
    draw_text_centered_in_box(
        &format!("{} / {pages}", page + 1),
        584.0,
        360.0,
        112.0,
        44.0,
        18.0,
        INK,
    );
    if virtual_button(
        Rect::new(708.0, 360.0, 124.0, 44.0),
        "Next",
        page + 1 < pages,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::BrowseRoutes(page + 1));
    }
}

fn draw_mission_card(ctx: &UiContext<'_>, mission: &MissionDef, rect: Rect, mouse: Vec2) -> bool {
    let selected = ctx.session.campaign.selected_mission_id == mission.id;
    let hovered = rect.contains_point(mouse);
    let fill = if selected {
        Color::new(0.070, 0.120, 0.085, 0.98)
    } else if hovered {
        Color::new(0.090, 0.105, 0.078, 0.98)
    } else {
        Color::new(0.046, 0.056, 0.050, 0.96)
    };
    draw_panel_with_fill(rect, fill, selected);
    if selected {
        draw_rectangle(rect.x, rect.y + 4.0, 3.0, rect.h - 8.0, UI_GOLD);
    }

    draw_mission_thumbnail(
        ctx.assets,
        Rect::new(rect.x + 12.0, rect.y + 12.0, 76.0, rect.h - 24.0),
        mission,
    );
    draw_text_centered_in_box(
        &mission.name,
        rect.x + 98.0,
        rect.y + 10.0,
        rect.w - 110.0,
        rect.h - 20.0,
        21.0,
        INK,
    );
    hovered && is_mouse_button_released(MouseButton::Left)
}

fn draw_locked_card(ctx: &UiContext<'_>, mission: &MissionDef, rect: Rect, mouse: Vec2) -> bool {
    let hovered = rect.contains_point(mouse);
    draw_panel_with_fill(rect, Color::new(0.040, 0.048, 0.043, 0.96), hovered);
    draw_lock(rect.center(), if hovered { UI_GOLD } else { MUTED });
    if hovered {
        hover_tooltip(
            ctx,
            &mission.id,
            &ctx.session.campaign.mission_unlock_label(mission),
            rect,
            mouse,
        );
    }
    hovered && is_mouse_button_released(MouseButton::Left)
}

fn draw_selected_route(
    ctx: &UiContext<'_>,
    mission: &MissionDef,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let layout = selected_route_layout(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    let selected = ctx.session.campaign.selected_route_choice(mission);
    let distance = mission.distance + selected.map_or(0.0, |choice| choice.distance_delta);
    let distance = format!("{} m", grouped(distance.max(420.0).round() as i64));
    draw_panel_with_fill(layout.panel, Color::new(0.035, 0.050, 0.044, 0.98), true);

    let objective_distance = selected.is_none().then_some(distance.as_str());
    draw_route_briefing(ctx, mission, layout.briefing, objective_distance);
    let mut conditions = layout.conditions;
    if let Some(choice) = selected {
        draw_route_choices(
            ctx,
            mission,
            choice,
            &distance,
            layout.route_choices,
            mouse,
            actions,
        );
    } else {
        conditions.x = layout.route_choices.x;
    }

    let (enemies, hazards) = effective_mixes(mission, selected);
    draw_road_conditions(ctx, conditions, &enemies, &hazards);

    let reward = mission.base_reward + selected.map_or(0, |choice| choice.reward_delta);
    draw_reward(
        Rect::new(layout.cta.x, layout.cta.y - 42.0, layout.cta.w, 32.0),
        reward.max(0),
    );
    let unlocked = ctx.session.campaign.is_mission_unlocked(mission);
    if virtual_button(
        layout.cta,
        "Continue",
        unlocked,
        ButtonTone::Positive,
        mouse,
    ) {
        actions.push(UiAction::OpenLoadout);
    }
    if !unlocked {
        draw_text_centered_in_box(
            &ctx.session.campaign.mission_unlock_label(mission),
            layout.cta.x,
            layout.cta.bottom() + 8.0,
            layout.cta.w,
            54.0,
            13.0,
            MUTED,
        );
    }
}

struct SelectedRouteLayout {
    panel: Rect,
    briefing: Rect,
    route_choices: Rect,
    conditions: Rect,
    cta: Rect,
}

fn selected_route_layout(screen_w: f32, screen_h: f32) -> SelectedRouteLayout {
    let panel = Rect::new(
        GRID_LEFT,
        screen_h - 264.0,
        screen_w - GRID_LEFT * 2.0,
        232.0,
    );
    let content_y = panel.y + 24.0;
    let briefing_x = panel.x + 24.0;
    let route_x = panel.x + panel.w * 0.283;
    let conditions_x = panel.x + panel.w * 0.574;
    let cta = Rect::new(panel.right() - 164.0, panel.y + 100.0, 140.0, 54.0);
    SelectedRouteLayout {
        panel,
        briefing: Rect::new(briefing_x, content_y, route_x - briefing_x - 28.0, 184.0),
        route_choices: Rect::new(route_x, content_y, conditions_x - route_x - 28.0, 184.0),
        conditions: Rect::new(conditions_x, content_y, cta.x - conditions_x - 22.0, 184.0),
        cta,
    }
}

fn draw_route_briefing(
    ctx: &UiContext<'_>,
    mission: &MissionDef,
    rect: Rect,
    distance: Option<&str>,
) {
    let (objective, bonus) = if mission.id == "muddy_road" {
        (
            Cow::Owned(ctx.localization.display("routes.muddy_road.objective")),
            Cow::Owned(ctx.localization.display("routes.muddy_road.bonus")),
        )
    } else {
        (
            Cow::Borrowed(mission.objective.as_str()),
            Cow::Borrowed(mission.bonus_objective.as_str()),
        )
    };
    draw_text_block_ex(
        &mission.name,
        rect.x,
        rect.y,
        rect.w,
        58.0,
        TextStyle::new(28.0, INK),
        14.0,
    );
    draw_text_block_ex(
        &objective,
        rect.x,
        rect.y + 66.0,
        rect.w,
        56.0,
        TextStyle::new(18.0, INK).with_line_gap(2.0),
        11.0,
    );
    draw_text_block_ex(
        &format!("Bonus: {bonus}"),
        rect.x,
        rect.y + 126.0,
        rect.w,
        37.0,
        TextStyle::new(15.0, MUTED).with_line_gap(1.0),
        10.0,
    );
    if let Some(distance) = distance {
        draw_text_block_ex(
            distance,
            rect.x,
            rect.y + 168.0,
            rect.w,
            26.0,
            TextStyle::new(16.0, UI_GOLD),
            12.0,
        );
    }
}

fn draw_route_choices(
    ctx: &UiContext<'_>,
    mission: &MissionDef,
    selected: &RouteChoiceDef,
    distance: &str,
    rect: Rect,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let choices = &mission.route_choices;
    let mut summary_y = rect.y + 67.0;
    if choices.len() > 2 {
        let index = choices
            .iter()
            .position(|choice| choice.id == selected.id)
            .unwrap_or(0);
        draw_choice_carousel(choices, index, rect, mouse, actions);
        summary_y += 27.0;
    } else {
        let gap = 8.0;
        let width = (rect.w - gap * (choices.len() - 1) as f32) / choices.len() as f32;
        for (index, choice) in choices.iter().enumerate() {
            let button = Rect::new(rect.x + index as f32 * (width + gap), rect.y, width, 54.0);
            if draw_route_choice_button(button, choice, choice.id == selected.id, mouse) {
                actions.push(UiAction::SelectRouteChoice(choice.id.clone()));
            }
        }
    }

    let description = if mission.id == "muddy_road" && selected.id == "wagon_track" {
        Cow::Owned(ctx.localization.display("routes.muddy_road.wagon_track"))
    } else {
        Cow::Borrowed(selected.description.as_str())
    };
    draw_text_block_ex(
        &description,
        rect.x,
        summary_y,
        rect.w,
        54.0,
        TextStyle::new(17.0, MUTED).with_line_gap(2.0),
        10.0,
    );
    let stats = match route_pressure(mission, selected) {
        Some(pressure) => format!("{distance}  ·  {pressure}"),
        None => distance.to_owned(),
    };
    draw_text_block_ex(
        &stats,
        rect.x,
        summary_y + 60.0,
        rect.w,
        40.0,
        TextStyle::new(16.0, UI_GOLD),
        11.0,
    );
}

fn draw_choice_carousel(
    choices: &[RouteChoiceDef],
    index: usize,
    rect: Rect,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let previous = Rect::new(rect.x, rect.y, 64.0, 54.0);
    let next = Rect::new(rect.right() - 64.0, rect.y, 64.0, 54.0);
    let current = Rect::new(previous.right() + 6.0, rect.y, rect.w - 140.0, 54.0);
    if virtual_button(previous, "Prev", index > 0, ButtonTone::Secondary, mouse) {
        actions.push(UiAction::SelectRouteChoice(choices[index - 1].id.clone()));
    }
    draw_route_choice_button(current, &choices[index], true, mouse);
    if virtual_button(
        next,
        "Next",
        index + 1 < choices.len(),
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::SelectRouteChoice(choices[index + 1].id.clone()));
    }

    draw_text_centered_in_box(
        &format!("{} / {}", index + 1, choices.len()),
        current.x,
        current.bottom() + 5.0,
        current.w,
        30.0,
        14.0,
        MUTED,
    );
}

fn draw_route_choice_button(
    rect: Rect,
    choice: &RouteChoiceDef,
    selected: bool,
    mouse: Vec2,
) -> bool {
    let hovered = rect.contains_point(mouse);
    let fill = if selected {
        Color::new(0.060, 0.160, 0.090, 0.96)
    } else if hovered {
        Color::new(0.105, 0.095, 0.066, 0.96)
    } else {
        Color::new(0.050, 0.052, 0.046, 0.92)
    };
    draw_panel_with_fill(rect, fill, selected);
    draw_text_centered_in_box(
        &choice.name,
        rect.x + 8.0,
        rect.y + 2.0,
        rect.w - 16.0,
        rect.h - 4.0,
        17.0,
        INK,
    );
    hovered && is_mouse_button_released(MouseButton::Left)
}

fn route_pressure(mission: &MissionDef, selected: &RouteChoiceDef) -> Option<&'static str> {
    let rating = |choice: &RouteChoiceDef| (mission.difficulty + choice.difficulty_delta).max(0.6);
    let current = rating(selected);
    let (has_lighter, has_heavier) =
        mission
            .route_choices
            .iter()
            .fold((false, false), |(has_lighter, has_heavier), choice| {
                let other = rating(choice);
                (
                    has_lighter || other < current,
                    has_heavier || other > current,
                )
            });
    match (has_lighter, has_heavier) {
        (false, true) => Some("Lower enemy pressure"),
        (true, false) => Some("Higher enemy pressure"),
        (true, true) => Some("Moderate enemy pressure"),
        (false, false) => None,
    }
}

fn draw_road_conditions(ctx: &UiContext<'_>, rect: Rect, enemies: &[&str], hazards: &[&str]) {
    draw_text_block_ex(
        "Road Conditions",
        rect.x,
        rect.y,
        rect.w,
        34.0,
        TextStyle::new(18.0, UI_GOLD),
        12.0,
    );

    let width = (rect.w - 10.0) * 0.5;
    let left = Rect::new(rect.x, rect.y + 39.0, width, rect.h - 39.0);
    let hazard_column = if enemies.is_empty() {
        left
    } else {
        Rect::new(left.right() + 10.0, left.y, width, left.h)
    };
    draw_condition_list(ctx, left, enemies, false);
    draw_condition_list(ctx, hazard_column, hazards, true);
}

fn draw_condition_list(ctx: &UiContext<'_>, rect: Rect, values: &[&str], hazard: bool) {
    const LIMIT: usize = 4;
    for (index, value) in values.iter().take(LIMIT).enumerate() {
        let bounds = Rect::new(rect.x, rect.y + index as f32 * 35.0, rect.w, 35.0);
        let overflow = index == LIMIT - 1 && values.len() > LIMIT;
        let (label, label_x) = if overflow {
            (format!("+{} more", values.len() - index), bounds.x)
        } else {
            draw_mini_icon(
                ctx.assets,
                vec2(bounds.x + 15.0, bounds.y + 18.0),
                value,
                hazard,
            );
            (display_name(value), bounds.x + 35.0)
        };
        draw_text_block_ex(
            &label,
            label_x,
            bounds.y + 2.0,
            bounds.right() - label_x,
            bounds.h - 4.0,
            TextStyle::new(15.0, INK).with_line_gap(1.0),
            10.0,
        );
    }
}

fn effective_mixes<'a>(
    mission: &'a MissionDef,
    choice: Option<&'a RouteChoiceDef>,
) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut enemies, mut hazards) = (Vec::new(), Vec::new());
    for id in mission
        .enemy_mix
        .iter()
        .chain(choice.into_iter().flat_map(|route| &route.enemy_add))
    {
        if !enemies.contains(&id.as_str()) {
            enemies.push(id.as_str());
        }
    }
    for id in mission
        .hazard_mix
        .iter()
        .chain(choice.into_iter().flat_map(|route| &route.hazard_add))
    {
        if !hazards.contains(&id.as_str()) {
            hazards.push(id.as_str());
        }
    }
    (enemies, hazards)
}

#[cfg(test)]
mod tests;
