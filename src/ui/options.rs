//! The shared Options screen and its tab navigation.

use super::management::draw_gameplay_options;
use super::settings_aux::{draw_audio_preferences, draw_runtime_preferences, draw_save_management};
use super::upgrade_visuals::{draw_panel, GOLD, GOLD_SOFT, INK, MUTED, PANEL, PANEL_ALT};
use super::widgets::{draw_menu_backdrop, draw_notice, virtual_button};
use super::{UiAction, UiContext};
use crate::state::Screen;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::{ButtonTone, TextStyle};
use macroquad_toolkit::ui::{draw_ui_text_ex, tab_bar_styled_at, TabOrientation, TabStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsTab {
    Gameplay,
    Display,
    Audio,
    SaveSlots,
}

pub(super) fn draw_options(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let has_save_slots = !matches!(
        ctx.session.settings_origin(),
        Some(Screen::Title | Screen::Paused)
    );
    let tabs = [
        OptionsTab::Gameplay,
        OptionsTab::Display,
        OptionsTab::Audio,
        OptionsTab::SaveSlots,
    ];
    let labels = ["Gameplay", "Display & Controls", "Audio", "Save Slots"];
    let count = if has_save_slots {
        tabs.len()
    } else {
        tabs.len() - 1
    };
    let active = tabs[..count]
        .iter()
        .position(|tab| *tab == ctx.options_tab)
        .unwrap_or(0);
    let panel = Rect::new(192.0, 144.0, 896.0, 550.0);
    let style = TabStyle {
        active_fill: PANEL_ALT,
        hover_fill: Color::new(0.12, 0.17, 0.14, 0.98),
        inactive_fill: PANEL,
        border: Some((1.0, GOLD_SOFT)),
        active_accent: Some((3.0, GOLD)),
        text_size: 22.0,
        active_text: INK,
        inactive_text: MUTED,
        text_pad: 10.0,
    };

    draw_menu_backdrop(ctx.assets);
    draw_ui_text_ex(
        &ctx.localization.display("menu.settings"),
        panel.x,
        69.0,
        TextStyle::new(42.0, INK).params(),
    );
    draw_panel(panel, true);
    if let Some(index) = tab_bar_styled_at(
        Rect::new(
            panel.x,
            86.0,
            panel.w * count as f32 / tabs.len() as f32,
            48.0,
        ),
        &labels[..count],
        active,
        TabOrientation::Horizontal,
        &style,
        mouse,
    ) {
        actions.push(UiAction::SelectOptionsTab(tabs[index]));
    }

    let body = Rect::new(panel.x + 24.0, panel.y + 24.0, panel.w - 48.0, 440.0);
    match tabs[active] {
        OptionsTab::Gameplay => draw_gameplay_options(ctx, mouse, actions, body),
        OptionsTab::Display => draw_runtime_preferences(ctx, mouse, actions, body),
        OptionsTab::Audio => draw_audio_preferences(ctx, mouse, actions, body),
        OptionsTab::SaveSlots => draw_save_management(ctx, mouse, actions, body),
    }

    let footer = panel.bottom() - 62.0;
    if virtual_button(
        Rect::new(body.x, footer, 164.0, 46.0),
        "Back",
        true,
        ButtonTone::Primary,
        mouse,
    ) {
        actions.push(UiAction::CloseSettings);
    }
    if let Some(notice) = ctx.notice {
        draw_notice(
            notice,
            Rect::new(body.x + 188.0, footer + 6.0, body.w - 188.0, 40.0),
        );
    }
}
