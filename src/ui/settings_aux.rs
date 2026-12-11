//! Save-slot, display, controls, and audio tabs for Options.

use super::upgrade_visuals::{draw_panel_with_fill, draw_section_label, GOLD, INK, PANEL_ALT};
use super::widgets::virtual_button;
use super::{UiAction, UiContext};
use crate::settings::{DragPreference, VolumeGroup};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

pub(super) const STEERING_BINDING_LABEL: &str = "Steer (LEFT / RIGHT)";
pub(super) const RECOVERY_BINDING_LABEL: &str = "REPAIR / Save / Load";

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

pub(super) fn draw_runtime_preferences(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    panel: Rect,
) {
    let half = (panel.w - 16.0) * 0.5;
    let display_column = Rect::new(panel.x, panel.y, half, panel.h);
    let controls_column = Rect::new(panel.right() - half, panel.y, half, panel.h);
    draw_display_preferences(ctx, display_column, mouse, actions);
    draw_controls_and_effects(ctx, controls_column, mouse, actions);
}

fn draw_display_preferences(
    ctx: &UiContext<'_>,
    panel: Rect,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let settings = ctx.settings;
    let localizer = ctx.localization;
    let resolution = if cfg!(target_arch = "wasm32") {
        let (width, height) = macroquad::miniquad::window::screen_size();
        Preference::ReadOnly(format!("{width:.0}×{height:.0}"))
    } else {
        Preference::Cycle(settings.resolution.clone())
    };

    draw_preference_column(
        "Display",
        panel,
        &[
            (
                "fullscreen",
                &localizer.display("settings.fullscreen"),
                Preference::Toggle(settings.display.fullscreen),
            ),
            (
                "resolution",
                &localizer.display("settings.resolution"),
                resolution,
            ),
            (
                "vsync",
                &localizer.display("settings.vsync"),
                Preference::Toggle(settings.vsync),
            ),
            (
                "fps",
                &localizer.display("settings.fps_cap"),
                Preference::Cycle(settings.fps_cap.to_string()),
            ),
            (
                "text_size",
                &localizer.display("settings.text_size"),
                Preference::Cycle(format!("{:.1}x", settings.text_size)),
            ),
            (
                "colorblind_safe",
                &localizer.display("settings.colorblind"),
                Preference::Toggle(settings.colorblind_safe),
            ),
            (
                "language",
                "Language",
                Preference::Cycle(settings.language.clone()),
            ),
        ],
        mouse,
        actions,
    );
}

fn draw_controls_and_effects(
    ctx: &UiContext<'_>,
    panel: Rect,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    let settings = ctx.settings;
    let localizer = ctx.localization;
    draw_preference_column(
        "Controls & Effects",
        panel,
        &[
            (
                "steering",
                STEERING_BINDING_LABEL,
                Preference::Cycle(format!(
                    "{} / {}",
                    settings.bindings.steer_left, settings.bindings.steer_right
                )),
            ),
            (
                "recovery",
                RECOVERY_BINDING_LABEL,
                Preference::Cycle(format!(
                    "{} / {} / {}",
                    settings.bindings.repair, settings.bindings.save, settings.bindings.load
                )),
            ),
            (
                "drag_toggle",
                &localizer.display("settings.drag_mode"),
                Preference::Toggle(settings.drag_preference == DragPreference::Toggle),
            ),
            (
                "screen_shake",
                "Screen Shake",
                Preference::Toggle(settings.display.screen_shake),
            ),
            (
                "reduced_motion",
                &localizer.display("settings.reduced_motion"),
                Preference::Toggle(settings.display.reduced_motion),
            ),
        ],
        mouse,
        actions,
    );
    if ctx.controller_connected {
        draw_ui_text_ex(
            "Controller   A: confirm   B: back   X: guard stance",
            panel.x,
            panel.y + 330.0,
            TextStyle::new(15.0, INK).params(),
        );
    }
}

enum Preference {
    Toggle(bool),
    Cycle(String),
    ReadOnly(String),
}

fn draw_preference_column(
    title: &str,
    panel: Rect,
    preferences: &[(&str, &str, Preference)],
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_section_label(title, panel.x, panel.y + 16.0, panel.w);
    for (index, (id, label, value)) in preferences.iter().enumerate() {
        let row = Rect::new(panel.x, panel.y + 38.0 + index as f32 * 54.0, panel.w, 50.0);
        draw_preference_row(row, id, label, value, mouse, actions);
    }
}

fn draw_preference_row(
    rect: Rect,
    id: &str,
    label: &str,
    value: &Preference,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_panel_with_fill(rect, PANEL_ALT, false);
    let control = Rect::new(rect.right() - 144.0, rect.y + 4.0, 136.0, rect.h - 8.0);
    draw_text_block_ex(
        label,
        rect.x + 14.0,
        rect.y + 7.0,
        control.x - rect.x - 24.0,
        rect.h - 10.0,
        TextStyle::new(18.0, INK),
        11.0,
    );
    let (label, tone) = match value {
        Preference::Toggle(true) => ("On", ButtonTone::Positive),
        Preference::Toggle(false) => ("Off", ButtonTone::Secondary),
        Preference::Cycle(label) => (label.as_str(), ButtonTone::Secondary),
        Preference::ReadOnly(label) => {
            draw_text_centered_in_box(label, control.x, control.y, control.w, control.h, 18.0, INK);
            return;
        }
    };
    if virtual_button(control, label, true, tone, mouse) {
        actions.push(match value {
            Preference::Toggle(_) => UiAction::ToggleRuntimeSetting(id.to_owned()),
            _ => UiAction::CycleRuntimeSetting(id.to_owned()),
        });
    }
}

pub(super) fn draw_audio_preferences(
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
    panel: Rect,
) {
    let display = &ctx.settings.display;
    let volumes = [
        ("Master Volume", VolumeGroup::Master, display.master_volume),
        ("Music Volume", VolumeGroup::Music, display.music_volume),
        ("Sound Effects", VolumeGroup::Effects, display.sfx_volume),
    ];
    for (index, (label, group, volume)) in volumes.into_iter().enumerate() {
        let rect = Rect::new(panel.x, panel.y + index as f32 * 60.0, panel.w, 52.0);
        draw_panel_with_fill(rect, PANEL_ALT, false);
        draw_ui_text_ex(
            label,
            rect.x + 14.0,
            rect.y + 34.0,
            TextStyle::new(20.0, INK).params(),
        );
        let minus = Rect::new(rect.right() - 220.0, rect.y + 4.0, 60.0, 44.0);
        let plus = Rect::new(rect.right() - 68.0, rect.y + 4.0, 60.0, 44.0);
        if virtual_button(minus, "−", volume > 0.0, ButtonTone::Secondary, mouse) {
            actions.push(UiAction::AdjustVolume(group, -1));
        }
        draw_text_centered_in_box(
            &format!("{:.0}%", volume * 100.0),
            minus.right(),
            minus.y,
            plus.x - minus.right(),
            minus.h,
            20.0,
            INK,
        );
        if virtual_button(plus, "+", volume < 1.0, ButtonTone::Secondary, mouse) {
            actions.push(UiAction::AdjustVolume(group, 1));
        }
    }
    draw_preference_row(
        Rect::new(panel.x, panel.y + 180.0, panel.w, 52.0),
        "mute_background",
        "Mute in Background",
        &Preference::Toggle(display.mute_when_unfocused),
        mouse,
        actions,
    );
}
