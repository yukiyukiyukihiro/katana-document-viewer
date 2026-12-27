use super::*;
pub(super) struct PendingFrameTimings {
    pub(super) elapsed: Duration,
    pub(super) update: Duration,
    pub(super) render: Duration,
    pub(super) sidebar: Duration,
    pub(super) preview: Duration,
}

pub(super) fn measure_pending_frame(
    storybook: &mut StorybookWindow,
) -> Result<PendingFrameTimings, Box<dyn std::error::Error>> {
    let started = Instant::now();
    storybook.update_scene_for_refresh(DIAGRAM_FRAME_WIDTH, DIAGRAM_FRAME_HEIGHT)?;
    let update = started.elapsed();
    let request = frame_render_request(storybook, DIAGRAM_FRAME_WIDTH, DIAGRAM_FRAME_HEIGHT);
    let sidebar_started = Instant::now();
    let sidebar_tree = StorybookFrameRenderer::render_sidebar(&request);
    let sidebar = sidebar_started.elapsed();
    let _ = StorybookFrameRenderer::render_with_sidebar(request, &sidebar_tree);
    let elapsed = started.elapsed();
    let render = elapsed.saturating_sub(update);
    Ok(PendingFrameTimings {
        elapsed,
        update,
        render,
        sidebar,
        preview: render.saturating_sub(sidebar),
    })
}
