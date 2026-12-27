use super::*;
use crate::layout::FrameLayout;

#[test]
fn storybook_window_settings_toggle_click_uses_kuc_action_target_edges()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let target = settings_field_target(&storybook, StorybookSettingsField::Dark)?;
    let half_width = target.center_x - target.left;
    let y = SIDEBAR_CONTENT_INSET as f32 + target.center_y;
    let left = FrameLayout::sidebar_content_x() as f32 + target.left + 1.0;
    let right = FrameLayout::sidebar_content_x() as f32 + target.center_x + half_width - 1.0;

    click_toggle_edge(&mut storybook, left, y)?;
    assert!(!storybook.dark);
    click_toggle_edge(&mut storybook, right, y)?;
    assert!(storybook.dark);
    Ok(())
}

#[test]
fn storybook_window_settings_toggle_edge_hover_and_click_use_kuc_action_target()
-> Result<(), Box<dyn std::error::Error>> {
    for edge in [ToggleEdge::Left, ToggleEdge::Right] {
        let mut storybook = storybook_with_catalog()?;
        storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
        let (x, y) = settings_toggle_edge_point(&storybook, edge)?;

        assert_toggle_edge_hover_and_click(&mut storybook, x, y, edge)?;
    }
    Ok(())
}

fn click_toggle_edge(
    storybook: &mut super::super::StorybookWindow,
    x: f32,
    y: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    Ok(())
}

fn assert_toggle_edge_hover_and_click(
    storybook: &mut super::super::StorybookWindow,
    x: f32,
    y: f32,
    edge: ToggleEdge,
) -> Result<(), Box<dyn std::error::Error>> {
    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_sidebar_settings_hover_for_canvas_point(
        x,
        y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        color_count(&hovered, KUC_DARK_HOVER_BORDER) > color_count(&normal, KUC_DARK_HOVER_BORDER)
    );
    click_toggle_edge(storybook, x, y)?;
    assert!(
        !storybook.dark,
        "toggle edge {edge:?} must toggle dark setting"
    );
    Ok(())
}
