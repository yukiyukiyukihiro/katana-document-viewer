use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::frame_pixel_guard::StorybookFramePixelGuard;
use crate::frame_preview_pixels::FramePreviewPixels;
use crate::preview::{PreviewBuilder, PreviewScene};
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::KdvThemeSnapshot;
use katana_document_viewer::{ViewerInteractionConfig, ViewerViewport};
use katana_ui_core::render_model::{UiNode, UiNodeKind};
use std::path::PathBuf;

const FRAME_GUTTER: usize = 96;
const RED_SHIFT: u32 = 16;
const GREEN_SHIFT: u32 = 8;

const FRAME_WIDTH: usize = 1280;
const FRAME_HEIGHT: usize = 12000;
const PREVIEW_WIDTH: f32 = 900.0;
const PREVIEW_HEIGHT: f32 = 11800.0;

struct FrameFeatureTestSupport;

impl FrameFeatureTestSupport {
    fn render_fixture_with_scene(
        path: &str,
    ) -> Result<RenderedFixture, Box<dyn std::error::Error>> {
        let fixture = Self::fixture(path);
        let scene = PreviewBuilder::default().build(
            &fixture,
            ViewerViewport {
                width: PREVIEW_WIDTH,
                height: PREVIEW_HEIGHT,
            },
            true,
            ViewerInteractionConfig::default(),
        )?;
        let height = Self::frame_height(&scene);
        let canvas = Self::render_scene(&fixture, &scene, height);
        Ok(RenderedFixture { canvas, scene })
    }

    fn render_scene(fixture: &StorybookFixture, scene: &PreviewScene, height: usize) -> Canvas {
        StorybookFrameRenderer::render(FrameRenderRequest {
            width: FRAME_WIDTH,
            height,
            fixtures: std::slice::from_ref(fixture),
            selected_index: 0,
            scene: Some(scene),
            scroll_y: 0.0,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &Default::default(),
            dark: true,
            interaction: &ViewerInteractionConfig::default(),
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        })
    }

    fn preview_content_pixel_count(canvas: &Canvas) -> usize {
        StorybookFramePixelGuard::preview_content_pixel_count(canvas, true)
    }

    fn first_image_surface(node: &UiNode) -> Option<&UiNode> {
        if node.kind() == UiNodeKind::ImageSurface {
            return Some(node);
        }
        node.children().iter().find_map(Self::first_image_surface)
    }

    fn frame_height(scene: &PreviewScene) -> usize {
        scene
            .surface
            .as_ref()
            .map(|surface| surface.height as usize + crate::layout::HEADER_HEIGHT + FRAME_GUTTER)
            .unwrap_or(FRAME_HEIGHT)
            .max(FRAME_HEIGHT)
    }

    fn direct_visual_fixtures() -> &'static [&'static str] {
        &[
            "direct/kdv-icon.bmp",
            "direct/kdv-icon.gif",
            "direct/kdv-icon.jpeg",
            "direct/kdv-icon.jpg",
            "direct/kdv-icon.png",
            "direct/kdv-icon.svg",
            "direct/kdv-icon.webp",
            "direct/sample.drawio",
            "direct/sample.drowio",
            "direct/sample.mermaid",
            "direct/sample.mmd",
            "direct/sample.plantuml",
            "direct/sample.puml",
        ]
    }

    fn feature_pixel_cases(
        table_row_color: u32,
        alert_warning_color: u32,
        border_color: u32,
        quote_background_color: u32,
        footnote_background_color: u32,
    ) -> Vec<FrameFeaturePixelCase> {
        vec![
            Self::feature_case(
                "katana/sample_basic.md",
                vec![
                    border_color,
                    table_row_color,
                    alert_warning_color,
                    quote_background_color,
                    footnote_background_color,
                ],
                1024,
                0,
            ),
            Self::feature_case("direct/html-alignment.html", vec![table_row_color], 256, 0),
            Self::feature_case("katana/sample_diagrams.md", vec![], 1024, 3),
            Self::feature_case("direct/sample.md", vec![], 512, 1),
            Self::feature_case("direct/kdv-icon.png", vec![], 256, 1),
        ]
    }

    fn feature_case(
        fixture: &'static str,
        required_colors: Vec<u32>,
        minimum_preview_pixels: usize,
        minimum_image_surfaces: usize,
    ) -> FrameFeaturePixelCase {
        FrameFeaturePixelCase {
            fixture,
            required_colors,
            minimum_preview_pixels,
            minimum_image_surfaces,
        }
    }

    fn dark_theme_rgb(name: &str) -> Result<u32, Box<dyn std::error::Error>> {
        let theme = KucThemeBridge::from_kdv(&KdvThemeSnapshot::katana_dark())?;
        let rgba = theme
            .color(name)
            .ok_or_else(|| format!("missing KUC theme color token: {name}"))?;
        Ok(((rgba[0] as u32) << RED_SHIFT) | ((rgba[1] as u32) << GREEN_SHIFT) | rgba[2] as u32)
    }

    fn fixture(path: &str) -> StorybookFixture {
        StorybookFixture {
            label: path.to_string(),
            path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../assets/fixtures/{path}")),
        }
    }
}

struct RenderedFixture {
    canvas: Canvas,
    scene: PreviewScene,
}

struct FrameFeaturePixelCase {
    fixture: &'static str,
    required_colors: Vec<u32>,
    minimum_preview_pixels: usize,
    minimum_image_surfaces: usize,
}

#[path = "frame_tests/features_tests.rs"]
mod features;
