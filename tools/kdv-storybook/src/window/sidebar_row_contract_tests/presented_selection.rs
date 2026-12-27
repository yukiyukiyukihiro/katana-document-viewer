use super::*;
use crate::layout::FrameLayout;

const PRESENTED_SELECTION_CANDIDATE_LIMIT: usize = 12;
const PRESENTED_SELECTION_REQUIRED_ROWS: usize = 3;
const PRESENTED_SELECTION_ROW_X_INSET: f32 = 24.0;
const PRESENTED_SELECTION_ROW_PADDING: usize = 8;
type PixelPoint = (f32, f32);

#[test]
fn scrolled_file_tree_hover_then_click_matrix_selects_visible_files()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    storybook.sidebar_scroll.tree_y = TreeView::row_height().saturating_mul(4);
    let target_ids = visible_fixture_ids(&storybook, 3)?;

    assert!(
        target_ids.len() >= 3,
        "scrolled FileTree must expose multiple visible file actions: {target_ids:?}"
    );
    for target_id in target_ids {
        assert_visible_file_row(&mut storybook, &target_id)?;
    }
    Ok(())
}

#[test]
fn presented_file_tree_selection_pixels_click_the_same_rows_at_retina_scale()
-> Result<(), Box<dyn std::error::Error>> {
    assert_presented_selection_pixels_click_same_rows(2.0, WINDOW_WIDTH, WINDOW_HEIGHT, 0)
}

#[test]
fn presented_file_tree_selection_pixels_click_the_same_rows_after_resize_and_scroll()
-> Result<(), Box<dyn std::error::Error>> {
    assert_presented_selection_pixels_click_same_rows(
        2.0,
        WINDOW_WIDTH + 377,
        WINDOW_HEIGHT + 211,
        TreeView::row_height().saturating_mul(3),
    )
}

fn assert_presented_selection_pixels_click_same_rows(
    scale: f32,
    width: usize,
    height: usize,
    tree_scroll_y: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let catalog = storybook_with_catalog()?.catalog.clone();
    let candidate_indices = (0..catalog.fixtures.len())
        .take(PRESENTED_SELECTION_CANDIDATE_LIMIT)
        .collect::<Vec<_>>();
    let mut checked = 0;

    for target_index in candidate_indices {
        let target_id = catalog.fixtures[target_index].label.clone();
        if click_presented_row(
            &target_id,
            target_index,
            tree_scroll_y,
            scale,
            width,
            height,
        )? {
            checked += 1;
        }
        if checked == PRESENTED_SELECTION_REQUIRED_ROWS {
            break;
        }
    }

    assert_eq!(
        PRESENTED_SELECTION_REQUIRED_ROWS, checked,
        "three visible FileTree rows must be independently checked"
    );
    Ok(())
}

fn assert_visible_file_row(
    storybook: &mut StorybookWindow,
    target_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let (x, y) = file_tree_item_canvas_point(storybook, target_id)?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(
        x,
        y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        Some(target_id),
        storybook.file_tree_state.hovered_item_id(),
        "hover must resolve to the same KUC FileTree item before click"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert_eq!(
        target_id, storybook.catalog.fixtures[storybook.selected_index].label,
        "click must select the same fixture returned by KUC host action"
    );
    assert_eq!("select-file", storybook.last_command_label);
    Ok(())
}

fn click_presented_row(
    target_id: &str,
    target_index: usize,
    tree_scroll_y: u32,
    scale: f32,
    width: usize,
    height: usize,
) -> Result<bool, Box<dyn std::error::Error>> {
    let Some((x, y)) = presented_row_point(target_index, tree_scroll_y, scale, width, height)?
    else {
        return Ok(false);
    };
    let mut clicked = storybook_with_catalog()?;
    clicked.sidebar_scroll.tree_y = tree_scroll_y;
    if clicked.catalog.fixtures[clicked.selected_index].label == target_id {
        clicked.selected_index = (target_index + 1) % clicked.catalog.fixtures.len();
    }
    assert!(
        clicked.update_sidebar_tree_hover_for_canvas_point(x, y, width, height),
        "presented FileTree selection pixel must hover a row: target={target_id} point=({x},{y})"
    );
    assert_eq!(
        Some(target_id),
        clicked.file_tree_state.hovered_item_id(),
        "presented FileTree selection pixel must hover the same item"
    );
    assert!(clicked.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        width,
        height
    )?);
    assert_eq!(
        target_id, clicked.catalog.fixtures[clicked.selected_index].label,
        "presented FileTree selection pixel must click the same item"
    );
    Ok(true)
}

fn presented_row_point(
    target_index: usize,
    tree_scroll_y: u32,
    scale: f32,
    width: usize,
    height: usize,
) -> Result<Option<PixelPoint>, Box<dyn std::error::Error>> {
    let mut rendered = storybook_with_catalog()?;
    rendered.selected_index = target_index;
    rendered.sidebar_scroll.tree_y = tree_scroll_y;
    let scaled = rendered.render_canvas_scaled(width, height, scale);
    let presented = StorybookPresentation::present_frame_for_window(
        &scaled,
        width,
        height,
        scaled.pixels().first().copied().unwrap_or_default(),
    );
    Ok(selected_row_pixel_center(&presented, height))
}

fn selected_row_pixel_center(
    canvas: &crate::canvas::Canvas,
    window_height: usize,
) -> Option<(f32, f32)> {
    let top = SIDEBAR_CONTENT_INSET;
    let bottom = SIDEBAR_CONTENT_INSET + FrameLayout::sidebar_content_height(window_height) / 2;
    let row_width =
        FrameLayout::sidebar_content_width().saturating_sub(PRESENTED_SELECTION_ROW_PADDING);
    let selected_y = (top..bottom.min(canvas.height())).find(|y| {
        (FrameLayout::sidebar_content_x()
            ..(FrameLayout::sidebar_content_x() + row_width).min(canvas.width()))
            .filter(|x| canvas.pixels()[y * canvas.width() + x] == SIDEBAR_TREE_SELECTION)
            .count()
            >= row_width.saturating_sub(2)
    })?;
    let row_height = TreeView::row_height() as usize;
    Some((
        FrameLayout::sidebar_content_x() as f32 + PRESENTED_SELECTION_ROW_X_INSET,
        selected_y.saturating_add(row_height / 2) as f32,
    ))
}
