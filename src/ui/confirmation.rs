//! Destructive-action confirmations and expedition return accounting.

use super::upgrade_visuals::{draw_panel, draw_section_label, MUTED};
use super::widgets::virtual_button;
use super::{UiAction, UiContext, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use crate::state::{ConfirmPrompt, Journey};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_text_centered;

/// Modal confirmation overlay for a staged destructive action.
pub(super) fn draw_confirm_dialog(
    prompt: ConfirmPrompt,
    ctx: &UiContext<'_>,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    // Fixed-size lines avoid fractional font sizes that can thrash the shared
    // font atlas while a modal is drawn.
    let (title, body, safe_label, safe_action, confirm_label, confirm_action, height) = match prompt
    {
        ConfirmPrompt::NewCampaign => (
            "Start New Campaign?",
            vec![
                "This overwrites your saved campaign.".to_owned(),
                "Progress on the current charter is lost for good.".to_owned(),
            ],
            "Keep Save",
            UiAction::DismissConfirm,
            "Overwrite Save",
            UiAction::NewCampaign,
            250.0,
        ),
        ConfirmPrompt::ReplayDemo => (
            "Replay the Demo?",
            vec![
                "This resets progress in the separate demo save.".to_owned(),
                "Your full-game saves are never changed.".to_owned(),
            ],
            "Keep Save",
            UiAction::DismissConfirm,
            "Reset Demo",
            UiAction::ReplayDemo,
            250.0,
        ),
        ConfirmPrompt::BuyChassis(id) => (
            "Buy this chassis?",
            vec![
                "This purchase spends campaign gold.".to_owned(),
                "You can switch between owned chassis later.".to_owned(),
            ],
            "Keep Save",
            UiAction::DismissConfirm,
            "Buy Chassis",
            UiAction::ConfirmBuyChassis(id),
            250.0,
        ),
        ConfirmPrompt::AbandonExpedition => (
            "Abandon Expedition?",
            abandonment_details(ctx),
            "Bank & Return",
            UiAction::JourneyBank,
            "Abandon Run",
            UiAction::AbandonExpedition,
            320.0,
        ),
    };

    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.0, 0.0, 0.0, 0.62),
    );

    let dialog = Rect::new(
        (LOGICAL_WIDTH - 480.0) * 0.5,
        (LOGICAL_HEIGHT - height) * 0.5,
        480.0,
        height,
    );
    draw_panel(dialog, true);
    draw_section_label(title, dialog.x + 30.0, dialog.y + 26.0, dialog.w - 60.0);
    let center_x = dialog.x + dialog.w * 0.5;
    let mut line_y = dialog.y + if height > 250.0 { 90.0 } else { 96.0 };
    for line in body {
        draw_text_centered(&line, center_x, line_y, TextStyle::new(16.0, MUTED));
        line_y += 26.0;
    }

    let button_y = dialog.bottom() - 66.0;
    let button_w = (dialog.w - 60.0 - 20.0) * 0.5;
    if virtual_button(
        Rect::new(dialog.x + 30.0, button_y, button_w, 44.0),
        safe_label,
        true,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(safe_action);
    }
    if virtual_button(
        Rect::new(dialog.x + 30.0 + button_w + 20.0, button_y, button_w, 44.0),
        confirm_label,
        true,
        ButtonTone::Danger,
        mouse,
    ) {
        actions.push(confirm_action);
    }
}

fn abandonment_details(ctx: &UiContext<'_>) -> Vec<String> {
    let Some(journey) = ctx.session.journey.as_ref() else {
        return vec![
            "Unbanked expedition gold and progress will be lost.".to_owned(),
            "Your campaign gold remains safe.".to_owned(),
        ];
    };
    let stake_cost = ctx
        .data
        .stakes
        .get(&ctx.session.campaign.selected_stake_id)
        .map_or(0, |stake| stake.cost);
    let stake_detail = if stake_cost == 0 {
        "No entry stake was paid.".to_owned()
    } else {
        format!("The {}-gold entry stake is already spent.", stake_cost)
    };
    let tokens = journey.legs_cleared as i64
        + if journey.won {
            Journey::EXPEDITION_WIN_TOKENS
        } else {
            0
        };

    vec![
        format!(
            "Bank now keeps {} gold and {} expedition tokens.",
            journey.banked_gold, tokens
        ),
        format!(
            "Abandoning forfeits {} gold and {} tokens.",
            journey.banked_gold, tokens
        ),
        stake_detail,
        format!(
            "Your {} campaign gold remains safe.",
            ctx.session.campaign.gold
        ),
    ]
}
