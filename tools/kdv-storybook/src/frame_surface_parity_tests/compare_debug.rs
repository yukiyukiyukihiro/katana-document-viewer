use super::*;

pub(super) fn fixture_target_positions(
    rendered: &RenderedSurfaceFixture,
    preview: &[u8],
    width: usize,
    height: usize,
    reference_bounds: Option<ContentBounds>,
) -> String {
    let preview_right = SurfaceParitySupport::first_content_on_right_edge(preview, width, height);
    let preview_bottom = SurfaceParitySupport::first_content_on_bottom_edge(preview, width, height);
    let after = SurfaceParitySupport::first_content_after_y(
        preview,
        width,
        height,
        reference_bounds.map_or(0, |bounds| bounds.max_y.saturating_add(1)),
    );
    let right_target =
        preview_right.and_then(|sample| SurfaceParitySupport::target_at(&rendered.scene, sample.y));
    let bottom_target = preview_bottom
        .and_then(|sample| SurfaceParitySupport::target_at(&rendered.scene, sample.y));
    let after_target =
        after.and_then(|sample| SurfaceParitySupport::target_at(&rendered.scene, sample.y));
    let right_node = right_target
        .as_ref()
        .and_then(|target| SurfaceParitySupport::ui_node_sample(&rendered.scene, &target.node_id));
    let last_target = SurfaceParitySupport::last_target(&rendered.scene);
    format!(
        "right_target={right_target:?} bottom_target={bottom_target:?} after_reference_target={after_target:?} last_target={last_target:?} right_node={right_node:?}"
    )
}

pub(super) fn fixture_node_roles(
    rendered: &RenderedSurfaceFixture,
    analysis: &FixtureAnalysis,
) -> String {
    let code_nodes = SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "code");
    let table_nodes = SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "table");
    let accordion_nodes = SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "html-accordion");
    let accordion_body_nodes =
        SurfaceParitySupport::ui_nodes_by_role(&rendered.scene, "html-accordion-body");
    let row_loss_targets = SurfaceParitySupport::row_loss_targets(
        &rendered.scene,
        &analysis.report.reference_row_loss_bands,
    );
    let table_row_theme = rendered.scene.theme.color("table-row-background");
    let table_header_theme = rendered.scene.theme.color("table-header-background");
    format!(
        "row_loss_targets={row_loss_targets:?} table_row_theme={table_row_theme:?} table_header_theme={table_header_theme:?} code_nodes={code_nodes:?} table_nodes={table_nodes:?} accordion_nodes={accordion_nodes:?} accordion_body_nodes={accordion_body_nodes:?}"
    )
}
