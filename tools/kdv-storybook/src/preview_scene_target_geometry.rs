use super::{
    BTreeMap, UiTree, UiTreeHitRect, UiTreeNodeHit, UiTreeRenderArea, UiTreeSurfaceHost,
    ViewerRect, ViewerTarget,
};
pub(super) fn rendered_node_hits(
    tree: &UiTree,
    host: &UiTreeSurfaceHost,
    width: f32,
    height: f32,
) -> Vec<UiTreeNodeHit> {
    host.document_node_hits(
        tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: width.ceil().max(1.0) as usize,
            height: height.ceil().max(1.0) as usize,
            scroll_y: 0.0,
        },
    )
}

pub(super) fn rendered_node_rects(hits: &[UiTreeNodeHit]) -> BTreeMap<String, ViewerRect> {
    hits.iter()
        .map(|hit| (hit.node_id.as_str().to_string(), viewer_rect(hit.rect)))
        .collect()
}

pub(super) fn rendered_semantic_rects(hits: &[UiTreeNodeHit]) -> BTreeMap<String, ViewerRect> {
    let mut rects = BTreeMap::<String, ViewerRect>::new();
    for hit in hits {
        let Some(semantic_node_id) = &hit.semantic_node_id else {
            continue;
        };
        let rect = viewer_rect(hit.rect);
        rects
            .entry(semantic_node_id.as_str().to_string())
            .and_modify(|current| *current = union_rect(*current, rect))
            .or_insert(rect);
    }
    rects
}

pub(super) fn append_semantic_alias_targets(
    targets: &mut Vec<ViewerTarget>,
    hits: &[UiTreeNodeHit],
) {
    let mut by_node_id = targets
        .iter()
        .cloned()
        .map(|target| (target.node_id.0.clone(), target))
        .collect::<BTreeMap<_, _>>();
    for hit in hits {
        let Some(semantic_node_id) = &hit.semantic_node_id else {
            continue;
        };
        let semantic_node_id = semantic_node_id.as_str();
        let hit_node_id = hit.node_id.as_str();
        if semantic_node_id == hit_node_id || by_node_id.contains_key(hit_node_id) {
            continue;
        }
        let Some(source_target) = by_node_id.get(semantic_node_id) else {
            continue;
        };
        let mut target = source_target.clone();
        target.node_id.0 = hit_node_id.to_string();
        target.rect = viewer_rect(hit.rect);
        by_node_id.insert(hit_node_id.to_string(), target.clone());
        targets.push(target);
    }
}

fn viewer_rect(rect: UiTreeHitRect) -> ViewerRect {
    ViewerRect {
        x: rect.x as f32,
        y: rect.y as f32,
        width: rect.width as f32,
        height: rect.height as f32,
    }
}

fn union_rect(left: ViewerRect, right: ViewerRect) -> ViewerRect {
    let min_x = left.x.min(right.x);
    let min_y = left.y.min(right.y);
    let max_x = (left.x + left.width).max(right.x + right.width);
    let max_y = (left.y + left.height).max(right.y + right.height);
    ViewerRect {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    }
}
