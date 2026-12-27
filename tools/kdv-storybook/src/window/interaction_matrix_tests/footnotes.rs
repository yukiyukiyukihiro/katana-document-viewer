use super::*;
use crate::layout::FrameLayout;
use crate::mouse::mouse_test_support::MouseFixture;

#[test]
fn storybook_window_footnote_reference_click_jumps_to_definition()
-> Result<(), Box<dyn std::error::Error>> {
    assert_footnote_link_click("[1]", "#fn-1", "footnote click")
}

#[test]
fn storybook_window_footnote_backlink_click_jumps_to_reference()
-> Result<(), Box<dyn std::error::Error>> {
    assert_footnote_link_click("↩", "#fnref-1", "footnote backlink")
}

fn assert_footnote_link_click(
    label: &str,
    anchor: &str,
    description: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = MouseFixture::sample_basic_scene()?;
    let hit = MouseFixture::pointer_for_link(&scene, label, anchor)?;
    let target = scene
        .target_for_internal_anchor(anchor)
        .ok_or_else(|| std::io::Error::other(format!("missing {description} target")))?
        .clone();
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        )
    );
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("toc", storybook.last_command_label);
    assert_target_is_visible(&storybook, target.rect.y, description);
    Ok(())
}

fn assert_target_is_visible(
    storybook: &super::super::StorybookWindow,
    target_y: f32,
    description: &str,
) {
    let visible_bottom =
        storybook.scroll_y + FrameLayout::preview_viewport_height(WINDOW_HEIGHT) as f32;
    assert!(storybook.scroll_y <= target_y);
    assert!(
        target_y < visible_bottom,
        "{description} must bring target into view: scroll={} target={} visible_bottom={visible_bottom}",
        storybook.scroll_y,
        target_y
    );
}

#[test]
fn storybook_window_sample_footnote_reference_click_jumps_after_loaded_assets()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample.md")?;
    storybook.update_scene_loaded(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .as_ref()
        .ok_or_else(|| std::io::Error::other("sample scene missing after loaded assets"))?
        .clone();
    assert!(
        scene.loaded_asset_count > 0 || scene.failed_asset_count > 0,
        "sample.md must exercise the loaded-asset coordinate path"
    );
    assert_sample_footnote_click(&mut storybook, &scene, "[1]", "#fn-1")?;
    assert_sample_footnote_click(&mut storybook, &scene, "↩", "#fnref-1")?;
    Ok(())
}

#[test]
fn storybook_window_sample_footnote_reference_click_uses_kuc_hit_rect_without_loaded_assets()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample.md")?;
    let scene = sample_scene()?;
    storybook.scene = Some(scene.clone());

    assert_sample_footnote_click(&mut storybook, &scene, "[1]", "#fn-1")?;
    assert_sample_footnote_click(&mut storybook, &scene, "↩", "#fnref-1")?;
    Ok(())
}
