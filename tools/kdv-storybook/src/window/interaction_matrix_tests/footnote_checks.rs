use super::*;
use crate::layout::FrameLayout;
use crate::mouse::mouse_test_support::MouseFixture;

pub(super) fn assert_sample_footnote_click(
    storybook: &mut super::super::StorybookWindow,
    scene: &PreviewScene,
    label: &str,
    target_anchor: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let (hit, target) = prepare_footnote_click(storybook, scene, label, target_anchor)?;

    let (document_x, document_y) =
        StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, storybook.scroll_y)
            .document_point(hit.pointer.x, hit.pointer.y)
            .ok_or_else(|| std::io::Error::other("footnote pointer outside preview area"))?;
    assert_footnote_pointer(storybook, &hit, target_anchor, document_x, document_y);
    assert!(
        storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?,
        "KUC hit center click must dispatch for {label} -> {target_anchor}"
    );

    assert_footnote_target_visible(storybook, &target, label, target_anchor);
    Ok(())
}

fn assert_footnote_pointer(
    storybook: &super::super::StorybookWindow,
    hit: &crate::mouse::mouse_test_support::PointerHit,
    target_anchor: &str,
    document_x: f32,
    document_y: f32,
) {
    assert!(hit.pointer.x.is_finite() && hit.pointer.y.is_finite());
    assert!(target_anchor.starts_with('#'));
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        ),
        "KUC hit center at document=({document_x:.1},{document_y:.1})"
    );
}

fn prepare_footnote_click(
    storybook: &mut super::super::StorybookWindow,
    scene: &PreviewScene,
    label: &str,
    target_anchor: &str,
) -> Result<
    (
        crate::mouse::mouse_test_support::PointerHit,
        katana_document_viewer::ViewerTarget,
    ),
    Box<dyn std::error::Error>,
> {
    let hit = MouseFixture::pointer_for_link(scene, label, target_anchor)?;
    let target = scene
        .target_for_internal_anchor(target_anchor)
        .ok_or_else(|| std::io::Error::other(format!("missing target: {target_anchor}")))?
        .clone();
    storybook.scroll_y = hit.scroll_y;
    storybook.frame_cache = None;
    storybook.document_interaction_surface_cache = None;
    Ok((hit, target))
}

fn assert_footnote_target_visible(
    storybook: &super::super::StorybookWindow,
    target: &katana_document_viewer::ViewerTarget,
    label: &str,
    target_anchor: &str,
) {
    assert_eq!("toc", storybook.last_command_label);
    let visible_bottom =
        storybook.scroll_y + FrameLayout::preview_viewport_height(WINDOW_HEIGHT) as f32;
    assert!(
        storybook.scroll_y <= target.rect.y && target.rect.y < visible_bottom,
        "footnote click must bring target into view: label={label} target={target_anchor} scroll={} target_y={} visible_bottom={visible_bottom}",
        storybook.scroll_y,
        target.rect.y
    );
}
