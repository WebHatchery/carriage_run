//! Save-slot management and campaign preferences.

use super::upgrade_visuals::{draw_section_label, GOLD, INK};
use super::widgets::virtual_button;
use super::{UiAction, UiContext};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

pub(super) fn draw_save_management(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    panel: Rect,
) {
    if crate::release_mode::is_demo() {
        draw_demo_save_notice(panel);
    } else {
        draw_save_slots(ctx, panel, mouse, actions);
    }
    for (index, (label, action, enabled)) in [
        ("Save", UiAction::Save, true),
        ("Load", UiAction::Load, ctx.save_exists),
    ]
    .into_iter()
    .enumerate()
    {
        if virtual_button(
            Rect::new(
                panel.right() - 264.0 + index as f32 * 136.0,
                panel.y + 38.0,
                128.0,
                44.0,
            ),
            label,
            enabled,
            ButtonTone::Secondary,
            mouse,
        ) {
            actions.push(action);
        }
    }
}

fn draw_demo_save_notice(panel: Rect) {
    draw_section_label("Demo Save", panel.x + 18.0, panel.y + 22.0, panel.w - 36.0);
    draw_text_block(
        "This demo autosaves to its own isolated campaign. It never lists, overwrites, migrates, or quarantines saves from the full game.",
        panel.x + 24.0,
        panel.y + 108.0,
        panel.w - 48.0,
        96.0,
        17.0,
        4.0,
        INK,
    );
    draw_ui_text_ex(
        "Progress transfer remains unpromised.",
        panel.x + 24.0,
        panel.y + 225.0,
        TextStyle::new(15.0, GOLD).params(),
    );
}

fn draw_save_slots(ctx: &UiContext<'_>, panel: Rect, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_ui_text_ex(
        &format!("Active: {}", ctx.active_save_slot),
        panel.x + 20.0,
        panel.y + 55.0,
        TextStyle::new(15.0, GOLD).params(),
    );
    let slot_width = (panel.w - 44.0) / 3.0;
    for (index, slot) in ctx.save_slots.iter().take(3).enumerate() {
        let active = slot == ctx.active_save_slot;
        if virtual_button(
            Rect::new(
                panel.x + 18.0 + index as f32 * (slot_width + 4.0),
                panel.y + 100.0,
                slot_width,
                48.0,
            ),
            slot,
            !active,
            if active {
                ButtonTone::Positive
            } else {
                ButtonTone::Secondary
            },
            mouse,
        ) {
            actions.push(UiAction::SelectSaveSlot(slot.clone()));
        }
    }
    let next = if ctx.save_slots.iter().any(|slot| slot == "slot_2") {
        "slot_3"
    } else {
        "slot_2"
    };
    let slots = [
        (
            "Create",
            true,
            ButtonTone::Positive,
            UiAction::CreateSaveSlot(next.to_owned()),
        ),
        (
            "Rename",
            true,
            ButtonTone::Secondary,
            UiAction::RenameSaveSlot("archive".to_owned()),
        ),
        (
            "Delete",
            ctx.save_slots.len() > 1,
            ButtonTone::Danger,
            UiAction::DeleteSaveSlot,
        ),
    ];
    for (index, (label, enabled, tone, action)) in slots.into_iter().enumerate() {
        if virtual_button(
            Rect::new(
                panel.x + 18.0 + index as f32 * (slot_width + 4.0),
                panel.y + 168.0,
                slot_width,
                48.0,
            ),
            label,
            enabled,
            tone,
            mouse,
        ) {
            actions.push(action);
        }
    }
}
