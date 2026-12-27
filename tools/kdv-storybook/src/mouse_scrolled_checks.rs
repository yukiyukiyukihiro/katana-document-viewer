use super::{
    DocumentPoint, KucThemeBridge, StorybookHostActionRouter, StorybookMouse, StorybookMouseButton,
    StorybookPointer, UiTreeHostActionHit, UiTreeRenderArea, ViewerCommand, WINDOW_HEIGHT,
    WINDOW_WIDTH,
};
pub(super) fn expected_link(
    scrolled_scene: &crate::preview::PreviewScene,
    root_offset: u32,
) -> Result<UiTreeHostActionHit, std::io::Error> {
    let (raw_hits, _) = KucThemeBridge::document_host_with_typography(
        scrolled_scene.theme.clone(),
        scrolled_scene.document_typography,
    )
    .viewport_interaction_hits(
        scrolled_scene.tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: crate::layout::FrameLayout::preview_content_width(WINDOW_WIDTH),
            height: crate::layout::FrameLayout::preview_viewport_height(WINDOW_HEIGHT),
            scroll_y: 0.0,
        },
    );
    let expected = raw_hits
        .into_iter()
        .filter(|hit| hit.action.text_span_action().is_some() && hit.action.label == "Normal link")
        .find_map(|mut hit| {
            hit.rect.y = hit.rect.y.saturating_add(root_offset as usize);
            (hit.rect.width > 0 && hit.rect.height > 0).then_some(hit)
        })
        .ok_or_else(|| std::io::Error::other("missing visible KUC text action hit"))?;
    Ok(expected)
}

pub(super) fn assert_scrolled_router(
    scrolled_scene: &crate::preview::PreviewScene,
    scroll_y: f32,
    point: DocumentPoint,
    expected_label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let router = StorybookHostActionRouter::for_window_with_scroll(
        scrolled_scene,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        scroll_y,
    );
    let resolved = router
        .resolved_hits_at(point)
        .find(|resolved| resolved.hit().action.label == expected_label)
        .ok_or_else(|| {
            std::io::Error::other(
                "visible KUC text action hit must survive root scroll offset without double scroll",
            )
        })?;
    assert_eq!(expected_label, resolved.hit().action.label);
    Ok(())
}

pub(super) fn assert_scrolled_click(
    scrolled_scene: &crate::preview::PreviewScene,
    scroll_y: f32,
    canvas_x: f32,
    canvas_y: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let command = StorybookMouse::command_for_click(
        scrolled_scene,
        scroll_y,
        StorybookPointer::new(canvas_x, canvas_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing command for root-offset text action hit"))?;
    assert!(matches!(
        command,
        ViewerCommand::Link(_) | ViewerCommand::ScrollToHeading(_)
    ));
    Ok(())
}
