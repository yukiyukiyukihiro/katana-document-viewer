#[path = "frame_score_visual_reference.rs"]
mod reference;
#[path = "frame_score_visual_support.rs"]
mod support;

use super::frame_surface_dump::{SurfaceDump, SurfaceDumpImage};
use super::frame_surface_similarity::SurfaceParityScorer;
use std::path::Path;

use reference::ReferenceSurface;
use support::{StorybookSurface, assert_no_overlay_controls};
const VISUAL_SCORE_THRESHOLD: u8 = 95;
const SURFACE_WIDTH: usize = 1280;
const PREVIEW_HEIGHT: f32 = 20_000.0;
const KATANA_REFERENCE_PREVIEW_FONT_SIZE: u16 = 24;
const KATANA_EXPORT_PNG_REFERENCE: &str = super::reference_platform::REFERENCES.export;

#[test]
fn storybook_score_visual_uses_katana_export_png_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = ReferenceSurface::load(KATANA_EXPORT_PNG_REFERENCE)?;
    reference.assert_readable_foreground();
    let candidate = StorybookSurface::render_native_export("katana/sample.md")?;
    let report = compare_export(&reference, &candidate);
    println!(
        "export score={} reference={}x{} candidate={}x{}",
        report.score, reference.width, reference.height, candidate.width, candidate.height
    );
    save_export_pair(&reference, &candidate)?;

    assert!(
        report.score >= VISUAL_SCORE_THRESHOLD,
        "storybook visual_score is {}/{}; average={} content={} dimension={} row={} ref_to_candidate_row={} candidate_to_reference_row={} loss_bands={:?} reference={}x{} candidate={}x{}",
        report.score,
        VISUAL_SCORE_THRESHOLD,
        report.average_score,
        report.content_score,
        report.dimension_score,
        report.row_score,
        report.reference_to_candidate_row_score,
        report.candidate_to_reference_row_score,
        report.reference_row_loss_bands,
        reference.width,
        reference.height,
        candidate.width,
        candidate.height
    );
    Ok(())
}

fn compare_export(
    reference: &ReferenceSurface,
    candidate: &StorybookSurface,
) -> super::frame_surface_similarity::SurfaceParityReport {
    SurfaceParityScorer::report_with_dimensions(
        &reference.rgba,
        &candidate.rgba,
        reference.width as usize,
        reference.height as usize,
        candidate.width as usize,
        candidate.height as usize,
    )
}

fn save_export_pair(
    reference: &ReferenceSurface,
    candidate: &StorybookSurface,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(directory) = std::env::var_os("KDV_STORYBOOK_SCORE_DUMP_DIR") {
        SurfaceDump::write_pair(
            Path::new(&directory),
            "katana/sample.md",
            SurfaceDumpImage::new(
                &reference.rgba,
                reference.width as usize,
                reference.height as usize,
            ),
            SurfaceDumpImage::new(
                &candidate.rgba,
                candidate.width as usize,
                candidate.height as usize,
            ),
        )?;
    }
    Ok(())
}

#[test]
fn storybook_score_export_surface_excludes_overlay_controls()
-> Result<(), Box<dyn std::error::Error>> {
    let diagrams = StorybookSurface::render_scene("katana/sample_diagrams.md")?;
    assert_no_overlay_controls(diagrams.tree.root(), "katana/sample_diagrams.md");

    let code_blocks = StorybookSurface::render_scene("katana/sample_basic.md")?;
    assert_no_overlay_controls(code_blocks.tree.root(), "katana/sample_basic.md");
    Ok(())
}
