use super::*;
use crate::mouse::mouse_test_support::MouseFixture;

#[test]
fn storybook_window_document_diagram_trackpad_zoom_uses_kuc_media_hit()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = MouseFixture::sample_diagram_controls_scene()?;
    let hit = pointer_for_first_diagram_body(&scene)?;

    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    assert!(storybook.apply_document_diagram_trackpad_zoom_at(
        Some((hit.pointer.x, hit.pointer.y)),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        1.2,
    ));
    let zoomed = only_diagram_viewport(&storybook)?;
    assert!(zoomed.zoom > DiagramViewportState::default().zoom);
    assert!(!zoomed.fullscreen_open);
    Ok(())
}

#[test]
fn storybook_window_fullscreen_diagram_overlay_controls_dispatch_from_kuc_hits()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(MouseFixture::sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let fullscreen_scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen overlay scene missing"))?;

    for action in fullscreen_diagram_overlay_actions() {
        storybook.scene = Some(fullscreen_scene.clone());
        reset_only_diagram_viewport_for_fullscreen_overlay(&mut storybook)?;
        click_diagram_control_from_current_scene(&mut storybook, action)?;
        assert_diagram_fullscreen_overlay_dispatch(action, &storybook)?;
        assert!(
            storybook.asset_job.is_none(),
            "fullscreen overlay control must not restart asset work: {action}"
        );
    }
    Ok(())
}

#[test]
fn storybook_window_diagram_controls_survive_continuous_kuc_hit_sequence_without_asset_reload()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let base_scene = MouseFixture::sample_diagram_controls_scene()?;
    storybook.scene = Some(base_scene.clone());

    assert_fullscreen_sequence(&mut storybook)?;
    assert_diagram_control_sequence(&mut storybook, &base_scene)?;
    Ok(())
}

fn assert_fullscreen_sequence(
    storybook: &mut super::super::StorybookWindow,
) -> Result<(), Box<dyn std::error::Error>> {
    click_diagram_control_from_current_scene(storybook, "fullscreen")?;
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    assert_eq!(1, storybook.host_events.len());
    assert!(only_diagram_viewport(storybook)?.fullscreen_open);
    assert!(
        storybook.asset_job.is_none(),
        "diagram controls must update loaded scene state without starting asset work"
    );
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let fullscreen_scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;
    storybook.scene = Some(fullscreen_scene);
    click_diagram_control_from_current_scene(storybook, "fullscreen")?;
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    assert_eq!(
        2,
        storybook.host_events.len(),
        "fullscreen close must propagate, internal controls must not"
    );
    assert!(!only_diagram_viewport(storybook)?.fullscreen_open);
    assert!(
        storybook.asset_job.is_none(),
        "fullscreen overlay controls must not start asset work"
    );
    Ok(())
}

fn assert_diagram_control_sequence(
    storybook: &mut super::super::StorybookWindow,
    base_scene: &crate::preview::PreviewScene,
) -> Result<(), Box<dyn std::error::Error>> {
    for (action, assertion) in ["zoom-in", "pan-right", "pan-down", "trackpad-help"]
        .into_iter()
        .zip(["zoom", "pan_x", "pan_y", "help"])
    {
        assert_one_diagram_control(storybook, base_scene, action, assertion)?;
    }
    storybook.scene = Some(base_scene.clone());
    click_diagram_control_from_current_scene(storybook, "reset-view")?;
    assert_eq!(
        DiagramViewportState::default(),
        only_diagram_viewport(storybook)?
    );
    assert_eq!(2, storybook.host_events.len());
    assert!(
        storybook.asset_job.is_none(),
        "reset-view must not restart asset work"
    );
    Ok(())
}

fn assert_one_diagram_control(
    storybook: &mut super::super::StorybookWindow,
    base_scene: &crate::preview::PreviewScene,
    action: &str,
    assertion: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    storybook.scene = Some(base_scene.clone());
    click_diagram_control_from_current_scene(storybook, action)?;
    let viewport = only_diagram_viewport(storybook)?;
    assert!(
        storybook.asset_job.is_none(),
        "diagram controls must not restart asset work: {action}"
    );
    match assertion {
        "zoom" => assert!(
            viewport.zoom > DiagramViewportState::default().zoom,
            "zoom-in must increase diagram zoom"
        ),
        "pan_x" => assert!(
            viewport.pan.x > DiagramViewportState::default().pan.x,
            "pan-right must increase diagram pan x"
        ),
        "pan_y" => assert!(
            viewport.pan.y > DiagramViewportState::default().pan.y,
            "pan-down must increase diagram pan y"
        ),
        "help" => assert!(viewport.help_requested, "trackpad-help must request help"),
        _ => unreachable!(),
    }
    Ok(())
}
