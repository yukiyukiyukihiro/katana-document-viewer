use super::super::KucNodeFactory;
use super::super::media_fixture::*;
use super::surface_tests::find_image_surface;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{
    ArtifactBytes, ArtifactDiagnostics, ArtifactFactory, ArtifactFormat, ArtifactId, DocumentId,
    SourceRevision,
};

const DARK_BACKGROUND: [u8; 4] = [30, 30, 30, 255];
const RGBA_COMPONENTS: usize = 4;

pub(super) fn retina_diagram_image_node() -> katana_ui_core::render_model::UiNode {
    image_for_svg("diagram-svg", br##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect x="0" y="0" width="40" height="20" fill="#222222"/><path d="M2 18 L38 2" stroke="#ffffff" stroke-width="1"/></svg>"##)
}

pub(super) fn odd_width_diagram_image_node() -> katana_ui_core::render_model::UiNode {
    image_for_svg("diagram-odd-width-svg", br##"<svg xmlns="http://www.w3.org/2000/svg" width="41" height="20"><path d="M1 19 L40 1" stroke="#ffffff" stroke-width="1"/></svg>"##)
}

pub(super) fn transparent_diagram_image_node()
-> ([u8; RGBA_COMPONENTS], katana_ui_core::render_model::UiNode) {
    let image = image_for_svg_with_background("diagram-transparent-svg", br##"<svg xmlns="http://www.w3.org/2000/svg" width="2" height="1"><rect x="1" width="1" height="1" fill="#d4d4d4"/></svg>"##);
    (DARK_BACKGROUND, image)
}

fn image_for_svg(id: &str, svg: &[u8]) -> katana_ui_core::render_model::UiNode {
    let artifact = ArtifactFactory::image_asset_with_id(
        ArtifactId(id.to_string()),
        ArtifactFormat::Svg,
        DocumentId("document".to_string()),
        SourceRevision("rev".to_string()),
        ArtifactBytes {
            bytes: svg.to_vec(),
        },
        "test",
        ArtifactDiagnostics {
            entries: Vec::new(),
        },
    );
    let mut node = diagram_node();
    node.artifact_id = Some(ArtifactId(id.to_string()));
    let artifacts = [artifact];
    let factory = KucNodeFactory::new(&artifacts, STORYBOOK_MEDIA_MAX_WIDTH);
    let ui_node = factory.media_node(&node);
    find_image_surface(&ui_node)
        .kuc_expect("diagram image surface missing")
        .clone()
}

fn image_for_svg_with_background(id: &str, svg: &[u8]) -> katana_ui_core::render_model::UiNode {
    let artifact = ArtifactFactory::image_asset_with_id(
        ArtifactId(id.to_string()),
        ArtifactFormat::Svg,
        DocumentId("document".to_string()),
        SourceRevision("rev".to_string()),
        ArtifactBytes {
            bytes: svg.to_vec(),
        },
        "test",
        ArtifactDiagnostics {
            entries: Vec::new(),
        },
    );
    let mut node = diagram_node();
    node.artifact_id = Some(ArtifactId(id.to_string()));
    let artifacts = [artifact];
    let factory = KucNodeFactory::new(&artifacts, STORYBOOK_MEDIA_MAX_WIDTH)
        .viewer_background(Some(DARK_BACKGROUND));
    let ui_node = factory.media_node(&node);
    find_image_surface(&ui_node)
        .kuc_expect("diagram image surface missing")
        .clone()
}
