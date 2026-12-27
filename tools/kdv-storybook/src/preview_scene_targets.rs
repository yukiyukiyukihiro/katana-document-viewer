use super::PreviewScene;
use super::{
    ArtifactId, BTreeMap, UiTree, UiTreeHitRect, UiTreeNodeHit, UiTreeRenderArea, ViewerNodeKind,
    ViewerNodePlan, ViewerRect, ViewerTarget,
};
use katana_ui_core_storybook::UiTreeSurfaceHost;

const MIN_DIAGRAM_HEIGHT: f32 = 96.0;

impl PreviewScene {
    pub fn viewer_targets(
        plan: &ViewerNodePlan,
        tree: &UiTree,
        host: &UiTreeSurfaceHost,
        width: f32,
        height: f32,
    ) -> Result<Vec<ViewerTarget>, String> {
        let rendered_hits = rendered_node_hits(tree, host, width, height);
        let rendered_rects = rendered_node_rects(&rendered_hits);
        let semantic_rects = rendered_semantic_rects(&rendered_hits);
        let mut targets = plan
            .nodes
            .iter()
            .map(|node| ViewerTarget {
                node_id: node.node_id.clone(),
                source: node.source.clone(),
                artifact_id: node
                    .artifact_id
                    .clone()
                    .unwrap_or_else(|| ArtifactId(format!("node:{}", node.node_id.0))),
                rect: semantic_rects
                    .get(node.node_id.0.as_str())
                    .or_else(|| rendered_rects.get(node.node_id.0.as_str()))
                    .copied()
                    .unwrap_or(node.rect),
            })
            .collect::<Vec<_>>();
        append_semantic_alias_targets(&mut targets, &rendered_hits);
        Ok(targets)
    }

    pub fn scroll_redraw_sensitive_rects(
        plan: &ViewerNodePlan,
        targets: &[ViewerTarget],
    ) -> Vec<ViewerRect> {
        let rendered_rects = targets
            .iter()
            .map(|target| (target.node_id.0.as_str(), target.rect))
            .collect::<BTreeMap<_, _>>();
        plan.nodes
            .iter()
            .filter(|node| sensitive_scroll_redraw_kind(&node.kind, node.rect.height))
            .map(|node| {
                rendered_rects
                    .get(node.node_id.0.as_str())
                    .copied()
                    .unwrap_or(node.rect)
            })
            .collect()
    }
}

pub(super) fn sensitive_scroll_redraw_kind(kind: &ViewerNodeKind, height: f32) -> bool {
    matches!(kind, ViewerNodeKind::Table)
        || (matches!(
            kind,
            ViewerNodeKind::Paragraph
                | ViewerNodeKind::List
                | ViewerNodeKind::Html { .. }
                | ViewerNodeKind::Alert { .. }
        ) && height >= MIN_DIAGRAM_HEIGHT)
}

impl PreviewScene {
    pub(crate) fn scroll_redraw_diagram_boundary_rects(
        plan: &ViewerNodePlan,
        targets: &[ViewerTarget],
    ) -> Vec<ViewerRect> {
        plan.nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| matches!(node.kind, ViewerNodeKind::Diagram { .. }))
            .filter_map(|(index, _)| {
                let diagram = targets.get(index)?.rect;
                let boundary = targets[..index]
                    .iter()
                    .rev()
                    .find(|target| target.rect.height > 0.0 && target.rect.y <= diagram.y)
                    .map_or(diagram, |target| target.rect);
                Some(ViewerRect {
                    x: diagram.x,
                    y: boundary.y,
                    width: diagram.width,
                    height: (diagram.y + diagram.height - boundary.y).max(diagram.height),
                })
            })
            .collect()
    }
}

pub(super) fn scroll_redraw_band_y_for_diagram_boundaries(
    boundaries: &[ViewerRect],
    current_scroll_y: f32,
    viewport_height: usize,
    default_band_y: usize,
) -> usize {
    let current_scroll_y = current_scroll_y.round().max(0.0);
    let band_top = current_scroll_y + default_band_y as f32;
    let band_bottom = current_scroll_y + viewport_height as f32;
    boundaries
        .iter()
        .filter(|rect| rect.y < band_bottom && rect.y + rect.height > band_top)
        .filter_map(|rect| {
            let local_y = rect.y - current_scroll_y;
            (local_y >= 0.0 && local_y.is_finite()).then_some(local_y.floor() as usize)
        })
        .fold(default_band_y, usize::min)
}

#[path = "preview_scene_target_geometry.rs"]
mod geometry;
use geometry::{
    append_semantic_alias_targets, rendered_node_hits, rendered_node_rects, rendered_semantic_rects,
};
