use super::*;

#[test]
fn rendered_file_tree_row_center_selects_same_file() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    let selected = storybook.catalog.fixtures[storybook.selected_index]
        .label
        .clone();
    let row = visible_tree_row(&storybook, UiTreeNodeKind::File, Some(&selected))?;

    assert_row_center_selects_file(&mut storybook, &row)?;
    Ok(())
}

fn assert_row_center_selects_file(
    storybook: &mut super::super::super::StorybookWindow,
    row: &RenderedTreeRow,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(tree_row_x(), row.center_y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(
        tree_row_x(),
        row.center_y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        Some(row.id.as_str()),
        storybook.file_tree_state.hovered_item_id()
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(tree_row_x(), row.center_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert_eq!(
        row.id,
        storybook.catalog.fixtures[storybook.selected_index].label
    );
    assert_eq!("select-file", storybook.last_command_label);
    Ok(())
}

#[test]
fn rendered_file_tree_row_center_toggles_same_directory_after_scroll()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    storybook.sidebar_scroll.tree_y = TreeView::row_height();
    let row = visible_tree_row(&storybook, UiTreeNodeKind::Directory, None)?;

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(tree_row_x(), row.center_y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(
        tree_row_x(),
        row.center_y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        Some(row.id.as_str()),
        storybook.file_tree_state.hovered_item_id()
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(tree_row_x(), row.center_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(storybook.file_tree_state.is_collapsed(&row.id));
    assert_eq!("toggle-directory", storybook.last_command_label);
    Ok(())
}

#[test]
fn rendered_file_tree_directory_hover_paints_kuc_row_background()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    let row = visible_tree_row(&storybook, UiTreeNodeKind::Directory, None)?;

    assert_directory_hover(&mut storybook, &row);
    Ok(())
}

fn assert_directory_hover(
    storybook: &mut super::super::super::StorybookWindow,
    row: &RenderedTreeRow,
) {
    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(tree_row_x(), row.center_y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(
        tree_row_x(),
        row.center_y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    assert_eq!(
        Some(row.id.as_str()),
        storybook.file_tree_state.hovered_item_id()
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        color_count(&hovered, SIDEBAR_TREE_HOVER_BACKGROUND)
            > color_count(&normal, SIDEBAR_TREE_HOVER_BACKGROUND)
    );
    assert!(pixel_diff_count(&normal, &hovered) > 64);
}

#[test]
fn rendered_file_tree_directory_click_collapses_visible_rows_and_pixels()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    let row = visible_tree_row(&storybook, UiTreeNodeKind::Directory, None)?;
    let before_visible_rows = visible_tree_node_count(&storybook)?;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(tree_row_x(), row.center_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(storybook.file_tree_state.is_collapsed(&row.id));
    assert_eq!("toggle-directory", storybook.last_command_label);

    let after_visible_rows = visible_tree_node_count(&storybook)?;
    assert!(
        after_visible_rows < before_visible_rows,
        "collapsing directory must reduce visible KUC TreeView rows: before={before_visible_rows} after={after_visible_rows}"
    );
    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(
        pixel_diff_count(&before, &after) > 64,
        "directory collapse must visibly change rendered sidebar pixels"
    );
    Ok(())
}
