use super::*;

#[test]
fn continue_button_stays_inside_published_embed_panel() {
    assert_continue_is_in_panel(selected_route_layout(1200.0, 675.0), 1200.0);
}

#[test]
fn continue_button_stays_inside_standard_panel() {
    assert_continue_is_in_panel(selected_route_layout(1280.0, 720.0), 1280.0);
}

#[test]
fn fullscreen_rendering_uses_the_logical_canvas() {
    let layout = selected_route_layout(LOGICAL_WIDTH, LOGICAL_HEIGHT);
    assert_eq!(layout.panel.right(), 1236.0);
    assert!(layout.briefing.right() < layout.route_choices.x);
    assert!(layout.route_choices.right() < layout.conditions.x);
}

fn assert_continue_is_in_panel(layout: SelectedRouteLayout, screen_w: f32) {
    assert!(layout.panel.x >= 0.0);
    assert!(layout.panel.right() <= screen_w);
    assert!(layout.cta.x > layout.conditions.right());
    assert!(layout.cta.x >= layout.panel.x);
    assert!(layout.cta.right() <= layout.panel.right());
    assert!(layout.cta.bottom() <= layout.panel.bottom());
}
