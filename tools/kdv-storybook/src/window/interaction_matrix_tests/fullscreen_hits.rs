use super::*;

const RESIZED_WIDTH: usize = WINDOW_WIDTH + 280;
const RESIZED_HEIGHT: usize = WINDOW_HEIGHT - 120;
const STALE_DOCUMENT_SCROLL: f32 = 420.0;
use crate::mouse::mouse_test_support::MouseFixture;

#[test]
fn storybook_window_diagram_fullscreen_close_hit_follows_katana_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(MouseFixture::sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;

    assert_fullscreen_close_dispatch(&mut storybook, &scene)?;
    Ok(())
}

#[test]
fn storybook_window_diagram_fullscreen_resize_refreshes_scene_before_control_hit()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(MouseFixture::sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);

    assert_resized_fullscreen_close(&mut storybook)?;
    Ok(())
}

#[test]
fn storybook_window_diagram_fullscreen_backdrop_click_closes_like_katana_input_blocker()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(MouseFixture::sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;

    storybook.scroll_y = 0.0;
    let backdrop_hit = assert_fullscreen_backdrop_hit_uses_katana_contract(&scene)?;
    let (document_x, document_y) = backdrop_hit.center_point();
    let (canvas_x, canvas_y) = fullscreen_canvas_point_for_document_point(document_x, document_y);

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(canvas_x, canvas_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    assert_eq!(
        2,
        storybook.host_events.len(),
        "fullscreen open and backdrop close must be propagated host events"
    );
    assert!(!only_diagram_viewport(&storybook)?.fullscreen_open);
    Ok(())
}

#[test]
fn storybook_window_diagram_fullscreen_controls_ignore_stale_document_scroll()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(MouseFixture::sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;

    assert_stale_scroll_zoom(&mut storybook, &scene)?;

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing after zoom"))?;
    assert_stale_scroll_close(&mut storybook, &scene)?;
    Ok(())
}

fn assert_fullscreen_close_dispatch(
    storybook: &mut super::super::StorybookWindow,
    scene: &crate::preview::PreviewScene,
) -> Result<(), Box<dyn std::error::Error>> {
    storybook.scroll_y = 0.0;
    let close_hit = assert_fullscreen_close_hit_uses_katana_contract(scene)?;
    let (x, y) = fullscreen_canvas_point_for_document_point(
        close_hit.center_point().0,
        close_hit.center_point().1,
    );
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    let pointer = StorybookPointer::new(x, y, StorybookMouseButton::Left);
    assert!(matches!(
        StorybookMouse::command_for_click(
            scene,
            storybook.scroll_y,
            pointer,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        ),
        Some(ViewerCommand::Diagram(_))
    ));
    assert!(storybook.apply_canvas_click(pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    assert_eq!(2, storybook.host_events.len());
    assert!(!only_diagram_viewport(storybook)?.fullscreen_open);
    Ok(())
}

fn assert_resized_fullscreen_close(
    storybook: &mut super::super::StorybookWindow,
) -> Result<(), Box<dyn std::error::Error>> {
    let changed = storybook.update_frame_size(RESIZED_WIDTH, RESIZED_HEIGHT);
    assert!(changed);
    assert!(storybook.refresh_scene_before_input_if_needed(
        changed,
        RESIZED_WIDTH,
        RESIZED_HEIGHT
    )?);
    let scene = storybook
        .scene
        .clone()
        .ok_or("resized fullscreen scene missing")?;
    let hit = assert_fullscreen_close_hit_uses_katana_contract_for_size(&scene, RESIZED_WIDTH)?;
    let (x, y) =
        fullscreen_canvas_point_for_document_point(hit.center_point().0, hit.center_point().1);
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(x, y, RESIZED_WIDTH, RESIZED_HEIGHT)
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        RESIZED_WIDTH,
        RESIZED_HEIGHT
    )?);
    assert!(!only_diagram_viewport(storybook)?.fullscreen_open);
    Ok(())
}

fn assert_stale_scroll_zoom(
    storybook: &mut super::super::StorybookWindow,
    scene: &crate::preview::PreviewScene,
) -> Result<(), Box<dyn std::error::Error>> {
    storybook.scroll_y = STALE_DOCUMENT_SCROLL;
    let hit = pointer_for_internal_diagram_action_in_viewport(scene, "zoom-in")?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(hit.x, hit.y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(hit.x, hit.y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert!(only_diagram_viewport(storybook)?.zoom > 1.0);
    Ok(())
}

fn assert_stale_scroll_close(
    storybook: &mut super::super::StorybookWindow,
    scene: &crate::preview::PreviewScene,
) -> Result<(), Box<dyn std::error::Error>> {
    storybook.scroll_y = STALE_DOCUMENT_SCROLL;
    let hit = pointer_for_fullscreen_close_in_viewport(scene)?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(hit.x, hit.y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(hit.x, hit.y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert!(!only_diagram_viewport(storybook)?.fullscreen_open);
    Ok(())
}
