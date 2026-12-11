//! Shared UI widgets and menu backdrop drawing.

use super::upgrade_visuals::{
    draw_crest, draw_panel_with_fill, GOLD as UI_GOLD, INK, MUTED, PANEL, PANEL_ALT,
};
use super::{UiAction, UiContext, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use crate::state::Screen;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::notifications::{Notification, NotificationType};
use macroquad_toolkit::prelude::*;

pub(super) fn draw_top_nav(
    ctx: &UiContext<'_>,
    title: &str,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let screen = ctx.session.screen;
    let campaign = &ctx.session.campaign;
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        88.0,
        Color::new(0.045, 0.076, 0.067, 0.98),
    );
    draw_line(
        36.0,
        87.0,
        LOGICAL_WIDTH - 36.0,
        87.0,
        1.0,
        with_alpha(UI_GOLD, 0.4),
    );
    draw_crest(Rect::new(42.0, 16.0, 56.0, 56.0));
    draw_text_block_ex(
        title,
        115.0,
        13.0,
        310.0,
        42.0,
        TextStyle::new(32.0, INK),
        16.0,
    );
    let detail = if screen == Screen::MissionMap {
        let records = campaign
            .records
            .values()
            .filter(|record| record.completions > 0);
        let (cleared, stars) = records.fold((0, 0u32), |(n, stars), r| {
            (n + 1, stars + u32::from(r.best_stars))
        });
        format!(
            "{cleared}/{} cleared  ·  {stars} stars",
            ctx.data.missions_ordered().len()
        )
    } else {
        format!("Campaign rank {}", campaign.campaign_rank)
    };
    draw_text_block(&detail, 116.0, 55.0, 210.0, 24.0, 15.0, 0.0, MUTED);
    draw_text_right(
        &format!("{} gold", campaign.gold),
        544.0,
        42.0,
        TextStyle::new(22.0, UI_GOLD),
    );
    if let Some(notice) = ctx.notice {
        draw_notice(notice, Rect::new(337.0, 48.0, 207.0, 33.0));
    }
    let nav = [
        (
            "Routes",
            UiAction::OpenMap,
            matches!(screen, Screen::MissionMap | Screen::Loadout),
        ),
        (
            "Shop",
            UiAction::OpenShop,
            matches!(screen, Screen::Shop | Screen::Carriages | Screen::Cosmetics),
        ),
        ("Guards", UiAction::OpenGuards, screen == Screen::Guards),
        (
            "Upgrades",
            UiAction::OpenUpgrades,
            screen == Screen::Upgrades,
        ),
        ("Options", UiAction::OpenSettings, false),
    ];
    for (i, (label, action, active)) in nav.into_iter().enumerate() {
        let tab = Rect::new(570.0 + i as f32 * 109.0, 16.0, 102.0, 56.0);
        let hovered = tab.contains_point(mouse);
        if active || hovered {
            draw_rectangle(
                tab.x,
                tab.y,
                tab.w,
                tab.h,
                with_alpha(MUTED, if active { 0.13 } else { 0.07 }),
            );
        }
        if active {
            draw_rectangle(tab.x, tab.bottom() - 3.0, tab.w, 3.0, UI_GOLD);
        }
        draw_text_centered_in_box(
            label,
            tab.x,
            tab.y,
            tab.w,
            tab.h,
            19.0,
            if active { INK } else { MUTED },
        );
        if hovered && is_mouse_button_released(MouseButton::Left) {
            actions.push(action);
        }
    }
    draw_camp_menu_button(mouse, actions);
}

pub(super) fn draw_camp_menu_button(mouse: Vec2, actions: &mut Vec<UiAction>) {
    if virtual_button(
        Rect::new(1130.0, 16.0, 110.0, 56.0),
        "Menu",
        true,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::OpenCampMenu);
    }
}

pub(super) fn draw_notice(notice: &Notification, rect: Rect) {
    let color = if notice.notification_type == NotificationType::Info {
        MUTED
    } else {
        notice.notification_type.color()
    };
    draw_text_block_ex(
        &notice.message,
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        TextStyle::new(14.0, with_alpha(color, notice.opacity())).with_line_gap(1.0),
        9.0,
    );
}

pub(super) fn draw_menu_backdrop(assets: &AssetManager) {
    let base = Color::new(0.039, 0.068, 0.058, 1.0);
    draw_rectangle(0.0, 0.0, LOGICAL_WIDTH, LOGICAL_HEIGHT, base);
    if let Some(art) = assets.get_texture("title_screen") {
        // The lower part of the title painting holds the convoy, below the lettering.
        let height = art.height() * 0.57;
        let width = height * LOGICAL_WIDTH / LOGICAL_HEIGHT;
        let source = Rect::new(art.width() - width, art.height() - height, width, height);
        draw_texture_ex(
            art,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                source: Some(source),
                dest_size: Some(vec2(LOGICAL_WIDTH, LOGICAL_HEIGHT)),
                ..Default::default()
            },
        );
        draw_rectangle(
            0.0,
            0.0,
            LOGICAL_WIDTH,
            LOGICAL_HEIGHT,
            with_alpha(base, 0.84),
        );
    }
}

pub(super) fn virtual_button(
    rect: Rect,
    text: &str,
    enabled: bool,
    tone: ButtonTone,
    mouse: Vec2,
) -> bool {
    let style = ButtonStyle::from_tone(tone);
    let hovered = enabled && rect.contains_point(mouse);
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let activated = hovered && is_mouse_button_released(MouseButton::Left);
    let fill = if !enabled {
        with_alpha(PANEL, 0.58)
    } else if pressed {
        style.pressed
    } else if hovered {
        match tone {
            ButtonTone::Positive => Color::new(0.17, 0.37, 0.27, 1.0),
            ButtonTone::Primary => Color::new(0.12, 0.16, 0.12, 0.98),
            ButtonTone::Muted => Color::new(0.11, 0.10, 0.09, 0.98),
            ButtonTone::Danger => Color::new(0.34, 0.10, 0.09, 0.98),
            _ => Color::new(PANEL_ALT.r + 0.03, PANEL_ALT.g + 0.03, PANEL_ALT.b, 0.98),
        }
    } else if matches!(tone, ButtonTone::Positive) {
        Color::new(0.12, 0.29, 0.21, 1.0)
    } else if matches!(tone, ButtonTone::Primary) {
        Color::new(0.12, 0.19, 0.16, 1.0)
    } else if matches!(tone, ButtonTone::Danger) {
        Color::new(0.26, 0.08, 0.07, 0.96)
    } else {
        PANEL
    };
    draw_panel_with_fill(rect, fill, hovered || matches!(tone, ButtonTone::Positive));
    if !enabled {
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::new(0.0, 0.0, 0.0, 0.28),
        );
    }
    draw_text_centered_in_box_ex(
        text,
        rect.x + 8.0,
        rect.y + if pressed { 2.0 } else { 0.0 },
        rect.w - 16.0,
        rect.h,
        TextStyle::new(
            17.0,
            if enabled {
                if matches!(tone, ButtonTone::Muted) {
                    MUTED
                } else {
                    INK
                }
            } else {
                with_alpha(style.text_color, 0.42)
            },
        ),
    );
    activated
}

pub(super) fn hover_tooltip(ctx: &UiContext<'_>, id: &str, text: &str, rect: Rect, mouse: Vec2) {
    if rect.contains_point(mouse) {
        ctx.tooltip.borrow_mut().hover(
            id,
            text,
            ctx.ui.ui_to_screen(vec2(rect.x, rect.bottom())),
            macroquad::time::get_time(),
        );
    }
}

pub(super) fn star_label(stars: u8) -> String {
    match stars {
        0 => "No Stars".to_owned(),
        1 => "*".to_owned(),
        2 => "**".to_owned(),
        _ => "***".to_owned(),
    }
}
