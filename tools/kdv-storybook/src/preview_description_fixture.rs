use super::*;
pub(super) fn description_scene() -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>>
{
    const NATIVE_FONT_SIZE: u16 = 14;
    const NATIVE_VIEWPORT_WIDTH: f32 = 1187.0;
    const NATIVE_VIEWPORT_HEIGHT: f32 = 2225.0;
    let fixture = StorybookFixture {
        label: "katana/sample.md".to_string(),
        path: fixture_path("assets/fixtures/katana/sample.md"),
    };
    let scene = PreviewBuilder::default().build_with_typography(
        &fixture,
        ViewerViewport {
            width: NATIVE_VIEWPORT_WIDTH,
            height: NATIVE_VIEWPORT_HEIGHT,
        },
        false,
        ViewerTypographyConfig {
            preview_font_size: NATIVE_FONT_SIZE,
        },
    )?;
    Ok(scene)
}

pub(super) fn description_nodes(
    scene: &crate::preview::PreviewScene,
) -> Result<
    (
        &katana_document_viewer::ViewerTarget,
        &katana_ui_core::render_model::UiNode,
    ),
    Box<dyn std::error::Error>,
> {
    let target = scene
        .targets
        .iter()
        .find(|target| {
            target
                .source
                .raw
                .text
                .starts_with("This document is a comprehensive sample")
        })
        .ok_or("sample top description target missing")?;
    let rendered = node_with_id(scene.tree.root(), target.node_id.0.as_str())
        .ok_or("sample top description rendered node missing")?;
    Ok((target, rendered))
}
