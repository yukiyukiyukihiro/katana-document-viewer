use super::super::KucNodeFactory;
use super::super::media_fixture::*;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{ArtifactId, ViewerImageSurface, ViewerInteractionConfig, ViewerRect};
use katana_ui_core::render_model::UiDimension;

const FULLSCREEN_WIDTH: u32 = 640;
const FULLSCREEN_HEIGHT: u32 = 600;
const DEFAULT_ROW_HEIGHT: f32 = 267.0;
const EXPORT_WIDTH: u32 = 860;
const EXPORT_HEIGHT: u32 = 65;
const TALL_ROW_WIDTH: f32 = 860.0;
const TALL_ROW_HEIGHT: f32 = 487.0;

#[test]
fn fullscreen_diagram_row_wrapper_preserves_viewport_height() {
    let row = fullscreen_diagram_row();

    assert_eq!(
        UiDimension::Px(640),
        row.props().common.width,
        "fullscreen diagram row must use the current viewer width instead of the document max media width"
    );
    assert_eq!(
        UiDimension::Px(600),
        row.props().common.height,
        "fullscreen diagram row must keep the viewport-height media frame instead of reverting to the document node height"
    );
}

fn fullscreen_diagram_row() -> katana_ui_core::render_model::UiNode {
    let mut viewports = viewport_states();
    viewports
        .get_mut("diagram")
        .kuc_expect("diagram viewport fixture")
        .fullscreen_open = true;
    let factory = KucNodeFactory::new(&[], KATANA_VIEWER_ROW_MAX_WIDTH)
        .interaction(ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: true,
            code_controls_enabled: false,
        })
        .diagram_viewports(&viewports)
        .fullscreen_viewport_size(FULLSCREEN_WIDTH, FULLSCREEN_HEIGHT);
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: KATANA_VIEWER_ROW_MAX_WIDTH as f32,
        height: DEFAULT_ROW_HEIGHT,
    };
    let media =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());
    factory.node_with_viewer_height(factory.media_with_controls(&node, media), &node)
}

#[test]
fn export_surface_diagram_row_wrapper_preserves_export_frame_height() {
    let row = export_diagram_row();

    assert_eq!(
        UiDimension::Px(101),
        row.props().common.height,
        "export surface diagram rows must advance by the KUC export frame height so following content does not overlap the media bottom margin"
    );
}

fn export_diagram_row() -> katana_ui_core::render_model::UiNode {
    let factory = KucNodeFactory::new(&[], DIAGRAM_MEDIA_MAX_WIDTH)
        .export_surface(true)
        .interaction(ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        });
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: EXPORT_WIDTH as f32,
        height: EXPORT_HEIGHT as f32,
    };
    let surface = ViewerImageSurface {
        fingerprint: "export-graph".to_string(),
        width: EXPORT_WIDTH,
        height: EXPORT_HEIGHT,
        display_width: EXPORT_WIDTH as f32,
        display_height: EXPORT_HEIGHT as f32,
        content_scale: 100,
        rgba: [0, 0, 0, OPAQUE_ALPHA].repeat(EXPORT_WIDTH as usize * EXPORT_HEIGHT as usize),
    };
    let media = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);
    factory.node_with_viewer_height(factory.media_with_controls(&node, media), &node)
}

#[test]
fn diagram_media_row_wrapper_preserves_katana_image_origin_for_tall_viewer_row() {
    let row = tall_diagram_row();
    let media_child = row.children().first().kuc_expect("media row child");

    assert_eq!(
        UiDimension::Px(0),
        media_child.props().common.margin.top,
        "KatanA preview pins full-size diagram media to the row origin instead of adding a synthetic top inset"
    );
}

fn tall_diagram_row() -> katana_ui_core::render_model::UiNode {
    let factory =
        KucNodeFactory::new(&[], DIAGRAM_MEDIA_MAX_WIDTH).interaction(ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        });
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: TALL_ROW_WIDTH,
        height: TALL_ROW_HEIGHT,
    };
    let media =
        factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), image_surface());
    factory.node_with_viewer_height(factory.media_with_controls(&node, media), &node)
}
