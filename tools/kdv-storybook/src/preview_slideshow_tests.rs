use super::PreviewBuilder;
use crate::catalog::StorybookFixture;
use crate::preview_interaction_command_support::CommandFixture;

use katana_document_viewer::{ViewerInteractionConfig, ViewerMode, ViewerViewport};
use std::path::PathBuf;

#[test]
fn preview_build_with_slideshow_mode_reaches_scene_state() -> Result<(), Box<dyn std::error::Error>>
{
    let scene = PreviewBuilder::default().build_with_mode(
        &StorybookFixture {
            label: "katana/sample.md".to_string(),
            path: fixture_path("assets/fixtures/katana/sample.md"),
        },
        ViewerViewport {
            width: 800.0,
            height: 360.0,
        },
        true,
        ViewerInteractionConfig::default(),
        ViewerMode::Slideshow,
    )?;

    assert_eq!(ViewerMode::Slideshow, scene.mode);
    assert!(scene.slideshow_max_page > 0);
    assert_eq!(0, scene.slideshow_current_page);
    assert!(scene.content_height > 360.0);
    Ok(())
}

#[test]
fn slideshow_mode_hides_code_copy_controls_like_katana() -> Result<(), Box<dyn std::error::Error>> {
    let render = render_code_controls;
    let document = render(ViewerMode::Document)?;
    let slideshow = render(ViewerMode::Slideshow)?;

    assert!(
        CommandFixture::collect_code_actions(document.tree.root())
            .iter()
            .any(|value| value == "copy-code"),
        "document mode must keep code copy controls"
    );
    assert!(
        CommandFixture::collect_code_actions(slideshow.tree.root()).is_empty(),
        "slideshow mode must hide code copy controls"
    );
    Ok(())
}

fn render_code_controls(
    mode: ViewerMode,
) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
    const CODE_WIDTH: f32 = 800.0;
    const CODE_HEIGHT: f32 = 360.0;
    let interaction = ViewerInteractionConfig {
        code_controls_enabled: true,
        ..ViewerInteractionConfig::default()
    };
    let fixture = StorybookFixture {
        label: "katana/sample_basic.md".to_string(),
        path: fixture_path("assets/fixtures/katana/sample_basic.md"),
    };
    let viewport = ViewerViewport {
        width: CODE_WIDTH,
        height: CODE_HEIGHT,
    };
    PreviewBuilder::default().build_with_mode(&fixture, viewport, true, interaction, mode)
}

fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../{path}"))
}
