use super::{
    KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, KucThemeBridge,
};
use crate::preview::PreviewScene;
use katana_document_viewer::ViewerTarget;

const LINUX_TITLE_HEIGHT: f32 = 31.0;
const WINDOWS_TITLE_HEIGHT: f32 = 34.0;
const MACOS_TITLE_HEIGHT: f32 = 32.0;

pub(super) fn assert_heading_hover_geometry(
    scene: &PreviewScene,
    heading: &ViewerTarget,
    paragraph: &ViewerTarget,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(0.0, heading.rect.x);
    assert_eq!(platform_title_height(), heading.rect.height);
    let hovered = scene
        .tree
        .with_hover_surface_for_node_id(Some(&heading.node_id.0.as_str().into()));
    let hits = KucThemeBridge::document_host_with_typography(
        scene.theme.clone(),
        scene.document_typography,
    )
    .document_node_hits(
        hovered.root(),
        katana_ui_core_storybook::UiTreeRenderArea {
            x: 0,
            y: 0,
            width: KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
            height: KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
            scroll_y: 0.0,
        },
    );
    let paragraph_hit = hits
        .iter()
        .find(|hit| {
            hit.semantic_node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == paragraph.node_id.0)
        })
        .ok_or("hover must retain the paragraph hit")?;
    assert_eq!(paragraph.rect.y as usize, paragraph_hit.rect.y);
    Ok(())
}

fn platform_title_height() -> f32 {
    if cfg!(target_os = "linux") {
        LINUX_TITLE_HEIGHT
    } else if cfg!(target_os = "windows") {
        WINDOWS_TITLE_HEIGHT
    } else {
        MACOS_TITLE_HEIGHT
    }
}
