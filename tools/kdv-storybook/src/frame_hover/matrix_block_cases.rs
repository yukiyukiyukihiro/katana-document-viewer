use super::canvas_support::{
    foreground_ink_retention_ratio, preview_diff_bounds, preview_hover_diff_by_expected_rect,
    scene_target_preview_bounds,
};
use super::scene_support::{HoverHitIndex, render, visible_node_hit_containing_with_index};
use crate::preview::PreviewScene;

const HOVER_CASE_COUNT: usize = 7;

pub(super) struct HoverMatrixCase {
    label: &'static str,
    needle: &'static str,
}

pub(super) fn hover_cases() -> [HoverMatrixCase; HOVER_CASE_COUNT] {
    [
        case(
            "paragraph",
            "This fixture exercises core Markdown rendering",
        ),
        case("list", "Nested item 2-1"),
        case("task", "Pending task"),
        case("code", "println!(\"Hello, KatanA!\");"),
        case("table", "Markdown"),
        case("blockquote", "This is a blockquote."),
        case(
            "alert",
            "Highlights information that users should take into account",
        ),
    ]
}

const fn case(label: &'static str, needle: &'static str) -> HoverMatrixCase {
    HoverMatrixCase { label, needle }
}

pub(super) fn assert_hover_case(
    path: &str,
    scene: &PreviewScene,
    hit_index: &HoverHitIndex,
    case: HoverMatrixCase,
) -> Result<(), Box<dyn std::error::Error>> {
    let (hit, scroll_y) = visible_node_hit_containing_with_index(scene, hit_index, case.needle)?;
    let normal = render(path, scene, None, scroll_y);
    let hovered = render(path, scene, Some(hit.node_id.as_str()), scroll_y);
    let target_bounds = scene_target_preview_bounds(scene, &hit, scroll_y, &normal);
    let (inside, outside) = preview_hover_diff_by_expected_rect(&normal, &hovered, target_bounds);
    let diff_bounds = preview_diff_bounds(&normal, &hovered);
    if inside == 0 && case.label == "blockquote" {
        assert_blockquote_retention(&normal, &hovered, target_bounds, &hit, diff_bounds);
        return Ok(());
    }
    assert_hover_diff(
        case.label,
        (inside, outside),
        target_bounds,
        &hit,
        diff_bounds,
        scroll_y,
        scene,
    );
    Ok(())
}

fn assert_blockquote_retention(
    normal: &crate::canvas::Canvas,
    hovered: &crate::canvas::Canvas,
    target_bounds: (usize, usize, usize, usize),
    hit: &katana_ui_core_storybook::UiTreeNodeHit,
    diff_bounds: Option<(usize, usize, usize, usize)>,
) {
    let retention = foreground_ink_retention_ratio(normal, hovered, target_bounds);
    assert!(
        retention >= 90,
        "blockquote hover obscured content: retention={retention} node_id={} hit={:?} bounds={target_bounds:?} diff={diff_bounds:?}",
        hit.node_id.as_str(),
        hit.rect
    );
}

fn assert_hover_diff(
    label: &str,
    (inside, outside): (usize, usize),
    target_bounds: (usize, usize, usize, usize),
    hit: &katana_ui_core_storybook::UiTreeNodeHit,
    diff_bounds: Option<(usize, usize, usize, usize)>,
    scroll_y: f32,
    scene: &PreviewScene,
) {
    assert!(
        inside > 0,
        "hover case={label} produced no diff inside target row node_id={} hit={:?} bounds={target_bounds:?} diff={diff_bounds:?}",
        hit.node_id.as_str(),
        hit.rect
    );
    assert_eq!(
        0,
        outside,
        "hover case={label} changed pixels outside target row outside={outside} bounds={target_bounds:?} hit={:?} diff={diff_bounds:?} scroll={scroll_y} scene_target={:?}",
        hit.rect,
        scene
            .target_for_node_id(hit.node_id.as_str())
            .map(|target| target.rect)
    );
}
