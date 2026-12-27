use super::*;
use crate::layout::FrameLayout;

#[test]
fn scaled_sidebar_file_tree_selection_uses_physical_sidebar_width() {
    let fixtures = [fixture("katana/drawio/basic/05-edge-variants.drawio")];
    let canvas = render_scaled_sidebar(&fixtures, FRAME_WIDTH, FRAME_HEIGHT);

    let expected = (FrameLayout::sidebar_content_width().saturating_sub(8)) * 2;
    let selected_row_pixels = max_physical_sidebar_row_pixel_count(
        &canvas,
        SIDEBAR_SELECTION,
        SIDEBAR_CONTENT_INSET * 2,
        SIDEBAR_SPLIT_Y * 2,
    );

    assert!(
        selected_row_pixels >= expected,
        "scaled FileTree row must be filled across the physical sidebar: {selected_row_pixels}"
    );
}

#[test]
fn presented_scaled_sidebar_file_tree_selection_keeps_logical_row_width() {
    let fixtures = [fixture("katana/drawio/basic/05-edge-variants.drawio")];
    let scaled = render_scaled_sidebar(&fixtures, 2048, 1496);
    let presented = StorybookPresentation::present_frame_for_window(&scaled, 2048, 1496, 0);

    let expected = FrameLayout::sidebar_content_width().saturating_sub(8);
    let selected_row_pixels = max_row_pixel_count(
        &presented,
        SIDEBAR_SELECTION,
        SIDEBAR_CONTENT_INSET,
        SIDEBAR_SPLIT_Y,
    );

    assert!(
        selected_row_pixels >= expected,
        "presented scaled FileTree row must not collapse to a half-width sidebar: {selected_row_pixels}"
    );
}

fn render_scaled_sidebar(fixtures: &[StorybookFixture], width: usize, height: usize) -> Canvas {
    StorybookFrameRenderer::render_scaled(
        FrameRenderRequest {
            width,
            height,
            fixtures,
            selected_index: 0,
            scene: None,
            scroll_y: 0.0,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &Default::default(),
            dark: true,
            interaction: &ViewerInteractionConfig::default(),
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        },
        2.0,
    )
}
