use super::super::KucNodeFactory;
use super::super::media_fixture::*;
use super::super::media_frame_tests_support::find_image_surface;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{ArtifactId, ViewerImageSurface, ViewerInteractionConfig, ViewerRect};
use katana_ui_core::render_model::{UiDimension, UiVisualRole};

const ROW_WIDTH: f32 = 860.0;
const SURFACE_WIDTH: u32 = 640;
const SURFACE_HEIGHT: u32 = 890;
const DISPLAY_WIDTH: f32 = 320.0;
const DISPLAY_HEIGHT: f32 = 445.0;
const CONTENT_SCALE: u32 = 200;
const STATE_ROW_HEIGHT: f32 = 267.0;
const STATE_SURFACE_WIDTH: u32 = 1162;
const STATE_SURFACE_HEIGHT: u32 = 574;
const STATE_DISPLAY_WIDTH: f32 = 538.0;

#[test]
fn viewer_row_height_does_not_expand_diagram_image_container() {
    let row = diagram_row_with_height(487.0);
    let image = find_image_surface(&row).kuc_expect("diagram image surface");

    assert_eq!(
        UiDimension::Px(487),
        row.props().common.height,
        "viewer row keeps KDV layout height for scroll/anchor spacing"
    );
    assert_eq!(
        UiDimension::Px(445),
        image.props().common.height,
        "image container must stay at the KatanA media height and not include trailing viewer row gap"
    );
}

#[test]
fn viewer_row_height_expands_to_unclipped_diagram_media_frame() {
    let row = diagram_row_with_height(412.0);

    assert_eq!(
        UiDimension::Px(445),
        row.props().common.height,
        "a native-size diagram media frame must not overlap the following viewer row"
    );
}

fn diagram_row_with_height(height: f32) -> katana_ui_core::render_model::UiNode {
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
        width: ROW_WIDTH,
        height,
    };
    let media = factory.image_surface_node(
        &node,
        &ArtifactId("artifact".to_string()),
        image_surface_for_row(),
    );
    factory.node_with_viewer_height(factory.media_with_controls(&node, media), &node)
}

fn image_surface_for_row() -> ViewerImageSurface {
    ViewerImageSurface {
        fingerprint: "katana-flowchart".to_string(),
        width: SURFACE_WIDTH,
        height: SURFACE_HEIGHT,
        display_width: DISPLAY_WIDTH,
        display_height: DISPLAY_HEIGHT,
        content_scale: CONTENT_SCALE,
        rgba: [0, 0, 0, OPAQUE_ALPHA].repeat(SURFACE_WIDTH as usize * SURFACE_HEIGHT as usize),
    }
}

#[test]
fn diagram_media_row_wrapper_uses_full_katana_row_width_even_without_extra_height() {
    let row = state_diagram_row();
    let image = find_image_surface(&row).kuc_expect("diagram image surface");

    assert_eq!(
        UiDimension::Px(KATANA_VIEWER_ROW_MAX_WIDTH as u16),
        row.props().common.width,
        "KatanA diagram rows allocate the full available width even when the image height exactly matches the row height"
    );
    assert_eq!(
        UiVisualRole::MediaFrame,
        row.props().visual_role,
        "the full-width row owns the media frame background"
    );
    assert_eq!(
        UiDimension::Auto,
        image.props().common.width,
        "the full-width row must not upscale the image body"
    );
}

fn state_diagram_row() -> katana_ui_core::render_model::UiNode {
    let factory = KucNodeFactory::new(&[], KATANA_VIEWER_ROW_MAX_WIDTH).interaction(
        ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        },
    );
    let mut node = diagram_node();
    node.rect = ViewerRect {
        x: 0.0,
        y: 0.0,
        width: KATANA_VIEWER_ROW_MAX_WIDTH as f32,
        height: STATE_ROW_HEIGHT,
    };
    let surface = ViewerImageSurface {
        fingerprint: "katana-state".to_string(),
        width: STATE_SURFACE_WIDTH,
        height: STATE_SURFACE_HEIGHT,
        display_width: STATE_DISPLAY_WIDTH,
        display_height: STATE_ROW_HEIGHT,
        content_scale: CONTENT_SCALE,
        rgba: [0, 0, 0, OPAQUE_ALPHA]
            .repeat(STATE_SURFACE_WIDTH as usize * STATE_SURFACE_HEIGHT as usize),
    };
    let media = factory.image_surface_node(&node, &ArtifactId("artifact".to_string()), surface);
    factory.node_with_viewer_height(factory.media_with_controls(&node, media), &node)
}
