use super::*;
use crate::mouse::mouse_test_support::MouseFixture;

#[test]
fn storybook_window_task_click_rebuilds_scene_with_external_state_override()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let source_before = std::fs::read_to_string(&storybook.catalog.fixtures[0].path)?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .as_ref()
        .ok_or_else(|| std::io::Error::other("initial scene missing"))?
        .clone();
    let task = MouseFixture::pointer_for_task(&scene, "[ ]")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = task.scroll_y;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    let state_id = task_state_id_from_click(&storybook, &task)?;

    assert!(storybook.apply_canvas_click(task.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert_task_click_result(&mut storybook, &state_id, &source_before, &before)?;
    Ok(())
}

#[test]
fn storybook_window_task_context_menu_selects_marker_through_external_state()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let task = MouseFixture::pointer_for_task(&scene, "[ ]")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = task.scroll_y;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    let right_click =
        StorybookPointer::new(task.pointer.x, task.pointer.y, StorybookMouseButton::Right);
    assert!(storybook.apply_canvas_click(right_click, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task-context", storybook.last_command_label);

    select_task_marker(&mut storybook, "[-]", ViewerTaskState::Blocked)?;

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let task_hit_point = (
        task.pointer.x.round() as usize,
        task.pointer.y.round() as usize,
    );
    assert!(
        pixel_diff_count_in_radius(&before, &after, task_hit_point.0, task_hit_point.1, 12) > 16,
        "context menu marker selection must change local checkbox pixels through external state override"
    );
    Ok(())
}

#[test]
fn storybook_window_task_context_menu_selects_every_marker_through_external_state()
-> Result<(), Box<dyn std::error::Error>> {
    for (marker, expected) in [
        ("[ ]", ViewerTaskState::Empty),
        ("[x]", ViewerTaskState::Done),
        ("[/]", ViewerTaskState::Progress),
        ("[-]", ViewerTaskState::Blocked),
    ] {
        assert_task_marker_selection(marker, expected)?;
    }
    Ok(())
}

#[test]
fn storybook_window_task_context_menu_updates_only_right_clicked_row()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let task = MouseFixture::pointer_for_task(&scene, "[/]")?;
    let before_values = task_state_values(scene.tree.root());
    storybook.scene = Some(scene);
    storybook.scroll_y = task.scroll_y;

    let right_click =
        StorybookPointer::new(task.pointer.x, task.pointer.y, StorybookMouseButton::Right);
    assert!(storybook.apply_canvas_click(right_click, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task-context", storybook.last_command_label);

    let state_id = select_task_marker(&mut storybook, "[-]", ViewerTaskState::Blocked)?;
    assert_eq!(
        Some("[/]"),
        before_values.get(state_id.as_str()).map(String::as_str),
        "context menu action must target the right-clicked progress task row"
    );

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert_only_clicked_task_changed(&storybook, &before_values, &state_id)?;
    Ok(())
}

fn assert_task_click_result(
    storybook: &mut super::super::StorybookWindow,
    state_id: &str,
    source_before: &str,
    before: &crate::canvas::Canvas,
) -> Result<(), Box<dyn std::error::Error>> {
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!("[x]", node_value_for_state(scene.tree.root(), state_id)?);
    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let source_after = std::fs::read_to_string(&storybook.catalog.fixtures[0].path)?;
    assert_eq!(source_before, source_after);
    assert!(pixel_diff_count(before, &after) > 64);
    Ok(())
}

fn assert_only_clicked_task_changed(
    storybook: &super::super::StorybookWindow,
    before_values: &std::collections::BTreeMap<String, String>,
    state_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    let after_values = task_state_values(scene.tree.root());
    for (id, before) in before_values {
        let after = after_values
            .get(id.as_str())
            .ok_or_else(|| std::io::Error::other(format!("missing task state {id}")))?;
        if id == state_id {
            assert_eq!("[-]", after, "right-clicked task row must change");
        } else {
            assert_eq!(before, after, "non-target task row must not change: {id}");
        }
    }
    Ok(())
}

fn task_state_id_from_click(
    storybook: &super::super::StorybookWindow,
    task: &crate::mouse::mouse_test_support::PointerHit,
) -> Result<String, Box<dyn std::error::Error>> {
    let command = StorybookMouse::command_for_click(
        storybook.scene.as_ref().ok_or("scene missing")?,
        task.scroll_y,
        task.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing task command from click"))?;
    let katana_document_viewer::ViewerCommand::Task(command) = command else {
        return Err(std::io::Error::other("expected task command from click").into());
    };
    let target = command.task_target.ok_or("task target missing")?;
    assert_ne!(target.state_id, command.target.artifact_id.0);
    Ok(target.state_id)
}

fn select_task_marker(
    storybook: &mut super::super::StorybookWindow,
    marker: &str,
    expected: ViewerTaskState,
) -> Result<String, Box<dyn std::error::Error>> {
    let pointer = storybook
        .task_context_menu
        .as_ref()
        .and_then(|menu| menu.test_pointer_for_marker(marker))
        .ok_or_else(|| std::io::Error::other(format!("missing context item {marker}")))?;
    assert!(storybook.apply_canvas_click(pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task", storybook.last_command_label);
    Ok(only_task_override(storybook, expected)?)
}

fn assert_task_marker_selection(
    marker: &str,
    expected: ViewerTaskState,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let task = MouseFixture::pointer_for_task(&scene, "[ ]")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = task.scroll_y;
    let right_click =
        StorybookPointer::new(task.pointer.x, task.pointer.y, StorybookMouseButton::Right);
    assert!(storybook.apply_canvas_click(right_click, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task-context", storybook.last_command_label);
    let state_id = select_task_marker(&mut storybook, marker, expected)?;
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(
        expected.marker(),
        node_value_for_state(scene.tree.root(), state_id.as_str())?
    );
    Ok(())
}
