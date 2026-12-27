use super::super::mouse_accordion::StorybookMouseAccordion;
use super::super::mouse_host_action::StorybookHostActionRouter;
use super::super::mouse_test_support::{WINDOW_HEIGHT, WINDOW_WIDTH};
use super::super::{DocumentPoint, StorybookMouse, StorybookMouseButton, StorybookPointer};
use super::support::{CanvasPointer, hit_for_accordion, hit_for_link_label};
use crate::layout::StorybookPreviewArea;
use crate::mouse::mouse_test_support::MouseFixture;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::ViewerCommand;
use katana_ui_core::render_model::UiTextSpanAction;
use katana_ui_core_storybook::{UiTreeHostActionHit, UiTreeRenderArea};

#[test]
fn viewport_router_uses_render_scroll_delta_when_tree_has_root_scroll_offset()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = MouseFixture::sample_basic_scene()?;
    let hit = hit_for_link_label(&scene, "Normal link")?;
    let (_, document_y) = hit.center_point();
    let root_offset = (document_y - 120.0).round().max(1.0) as u32;
    let mut scrolled_scene = scene.clone();
    scrolled_scene.tree = scrolled_scene.tree.with_scroll_area_offset_y(root_offset);
    let scroll_y = root_offset as f32;
    let expected = expected_link(&scrolled_scene, root_offset)?;
    let expected_label = expected.action.label.clone();
    let (document_x, document_y) = expected.center_point();
    let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, scroll_y);
    let (canvas_x, canvas_y) = area.canvas_point_for_document_point(document_x, document_y);
    let (point_x, point_y) = area
        .document_point(canvas_x, canvas_y)
        .ok_or_else(|| std::io::Error::other("KUC hit center outside preview area"))?;
    let point = DocumentPoint {
        x: point_x,
        y: point_y,
    };
    assert_scrolled_router(&scrolled_scene, scroll_y, point, &expected_label)?;
    assert_scrolled_click(&scrolled_scene, scroll_y, canvas_x, canvas_y)
}

#[path = "mouse_scrolled_checks.rs"]
mod checks;
use checks::{assert_scrolled_click, assert_scrolled_router, expected_link};
#[test]
fn accordion_hit_rect_center_click_resolves_toggle() -> Result<(), Box<dyn std::error::Error>> {
    let scene = MouseFixture::sample_basic_scene()?;
    let hit = hit_for_accordion(&scene)?;
    let pointer = CanvasPointer::from_hit_rect_center(&hit);
    let toggle = StorybookMouseAccordion::toggle_for_click(
        &scene,
        pointer.scroll_y,
        pointer.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing accordion toggle at KUC hit rect center"))?;
    assert!(!toggle.node_id().trim().is_empty());
    Ok(())
}

#[test]
fn accordion_click_accepts_kuc_viewport_surface_hit() -> Result<(), Box<dyn std::error::Error>> {
    let scene = MouseFixture::sample_basic_scene()?;
    let hit = hit_for_accordion(&scene)?;
    let (_, document_y) = hit.center_point();
    let scroll_y = (document_y - 120.0).max(0.0);
    let hit = visible_viewport_action_hit(&scene, scroll_y, |hit| {
        matches!(
            hit.action.text_span_action(),
            Some(UiTextSpanAction::ToggleAccordion { .. })
        )
    })?;
    let pointer = CanvasPointer::from_hit_rect_center_with_scroll(&hit, scroll_y);
    let toggle = StorybookMouseAccordion::toggle_for_click(
        &scene,
        pointer.scroll_y,
        pointer.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| {
        std::io::Error::other("missing accordion toggle for root-offset KUC viewport hit")
    })?;
    assert!(!toggle.node_id().trim().is_empty());
    Ok(())
}

fn visible_viewport_action_hit(
    scene: &crate::preview::PreviewScene,
    scroll_y: f32,
    predicate: impl Fn(&UiTreeHostActionHit) -> bool,
) -> Result<UiTreeHostActionHit, Box<dyn std::error::Error>> {
    let (host, area, tree_offset) = viewport_context(scene, scroll_y);
    let (hits, _) = host.viewport_interaction_hits(scene.tree.root(), area);
    let hit_count = hits.len();
    let matching_count = hits.iter().filter(|hit| predicate(hit)).count();
    hits.into_iter()
        .filter(|hit| predicate(hit))
        .find_map(|mut hit| {
            hit.rect.y = hit.rect.y.saturating_add(
                super::super::DocumentPoint::effective_scroll_y(scene, scroll_y)
                    .round()
                    .max(0.0) as usize,
            );
            (hit.rect.width > 0 && hit.rect.height > 0).then_some(hit)
        })
        .ok_or_else(|| {
            let document_clipped_hits = host.viewport_host_action_hits(scene.tree.root(), area);
            let document_clipped_matching_count = document_clipped_hits
                .iter()
                .filter(|hit| predicate(hit))
                .count();
            std::io::Error::other(format!(
                "missing visible KUC viewport action hit: hits={hit_count}, matching={matching_count}, document_clipped_hits={}, document_clipped_matching={document_clipped_matching_count}, scroll_y={scroll_y}, tree_offset={tree_offset}, content_height={}",
                document_clipped_hits.len(),
                scene.content_height
            ))
            .into()
        })
}

fn viewport_context(
    scene: &crate::preview::PreviewScene,
    scroll_y: f32,
) -> (
    katana_ui_core_storybook::UiTreeSurfaceHost,
    UiTreeRenderArea,
    f32,
) {
    let tree_offset = scene.tree.root().props().scroll_area.offset_y as f32;
    let host = KucThemeBridge::document_host_with_typography(
        scene.theme.clone(),
        scene.document_typography,
    );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: crate::layout::FrameLayout::preview_content_width(WINDOW_WIDTH),
        height: crate::layout::FrameLayout::preview_viewport_height(WINDOW_HEIGHT),
        scroll_y: (scroll_y - tree_offset).max(0.0),
    };
    (host, area, tree_offset)
}
