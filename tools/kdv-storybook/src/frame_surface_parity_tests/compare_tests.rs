use super::*;
use crate::frame::test_modules::frame_surface_similarity::SurfaceParityReport;

#[path = "compare_debug.rs"]
mod debug;

impl SurfaceParitySupport {
    pub(super) fn assert_fixtures(fixtures: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(value) = std::env::var_os("KDV_STORYBOOK_SURFACE_PARITY_FIXTURE") {
            let selected = value.to_str().ok_or("invalid UTF-8 in fixture selection")?;
            for fixture in selected
                .split(',')
                .map(str::trim)
                .filter(|it| !it.is_empty())
            {
                Self::assert_fixture(fixture)?;
            }
            return Ok(());
        }
        for fixture in fixtures {
            Self::assert_fixture(fixture)?;
        }
        Ok(())
    }

    pub(super) fn assert_fixture(fixture: &str) -> Result<(), Box<dyn std::error::Error>> {
        let analysis = analyze_fixture(fixture)?;
        if analysis.report.score >= MINIMUM_SURFACE_SCORE {
            return Ok(());
        }
        let details = fixture_debug_details(fixture, &analysis);
        assert!(analysis.report.score >= MINIMUM_SURFACE_SCORE, "{details}");
        Ok(())
    }
}

struct FixtureAnalysis {
    rendered: RenderedSurfaceFixture,
    preview: Vec<u8>,
    report: SurfaceParityReport,
}

fn analyze_fixture(fixture: &str) -> Result<FixtureAnalysis, Box<dyn std::error::Error>> {
    let rendered = SurfaceParitySupport::render_fixture(fixture, false)?;
    let surface = rendered
        .scene
        .surface
        .as_ref()
        .ok_or("loaded preview scene did not expose export surface")?;
    let preview = SurfaceParitySupport::preview_rgba(&rendered.canvas, surface.height);
    let report = SurfaceParityScorer::report(
        &surface.rgba,
        &preview,
        surface.width as usize,
        surface.height as usize,
    );
    write_surface_dump(
        fixture,
        &surface.rgba,
        &preview,
        surface.width as usize,
        surface.height as usize,
    )?;
    Ok(FixtureAnalysis {
        rendered,
        preview,
        report,
    })
}

fn write_surface_dump(
    fixture: &str,
    reference: &[u8],
    preview: &[u8],
    width: usize,
    height: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(directory) = std::env::var_os("KDV_STORYBOOK_SURFACE_DUMP_DIR") {
        SurfaceDump::write_pair(
            std::path::Path::new(&directory),
            fixture,
            SurfaceDumpImage::new(reference, width, height),
            SurfaceDumpImage::new(preview, width, height),
        )?;
    }
    Ok(())
}

fn fixture_debug_details(fixture: &str, analysis: &FixtureAnalysis) -> String {
    let Some(surface) = analysis.rendered.scene.surface.as_ref() else {
        return format!("{fixture} storybook surface analysis lost its export surface");
    };
    let reference_bounds = SurfaceParitySupport::content_bounds(
        &surface.rgba,
        surface.width as usize,
        surface.height as usize,
    );
    let bounds = fixture_bounds_debug(
        analysis,
        &surface.rgba,
        surface.width as usize,
        surface.height as usize,
        reference_bounds,
    );
    let edge = fixture_edge_debug(
        &analysis.preview,
        surface.width as usize,
        surface.height as usize,
        reference_bounds,
    );
    let targets = fixture_target_debug(&analysis.rendered, analysis, reference_bounds);
    let score = fixture_score_debug(fixture, analysis, surface.height);
    format!("{score} {bounds} {edge} {targets}")
}

fn fixture_score_debug(fixture: &str, analysis: &FixtureAnalysis, surface_height: u32) -> String {
    format!(
        "{fixture} storybook surface score {}/{} average={} content={} row={} row_ref_to_preview={} row_preview_to_ref={} surface_height={} content_height={}",
        analysis.report.score,
        MINIMUM_SURFACE_SCORE,
        analysis.report.average_score,
        analysis.report.content_score,
        analysis.report.row_score,
        analysis.report.reference_to_candidate_row_score,
        analysis.report.candidate_to_reference_row_score,
        surface_height,
        analysis.rendered.scene.content_height
    )
}

fn fixture_bounds_debug(
    analysis: &FixtureAnalysis,
    reference: &[u8],
    width: usize,
    height: usize,
    reference_bounds: Option<ContentBounds>,
) -> String {
    let preview_bounds =
        SurfaceParitySupport::content_bounds(analysis.preview.as_slice(), width, height);
    let reference_first = SurfaceParitySupport::first_content_sample(reference, width, height);
    let preview_first =
        SurfaceParitySupport::first_content_sample(&analysis.preview, width, height);
    format!(
        "reference={reference_bounds:?} preview={preview_bounds:?} reference_first={reference_first:?} preview_first={preview_first:?}"
    )
}

fn fixture_edge_debug(
    preview: &[u8],
    surface_width: usize,
    surface_height: usize,
    reference_bounds: Option<ContentBounds>,
) -> String {
    let preview_right =
        SurfaceParitySupport::first_content_on_right_edge(preview, surface_width, surface_height);
    let preview_bottom =
        SurfaceParitySupport::first_content_on_bottom_edge(preview, surface_width, surface_height);
    let preview_after_reference_bottom = SurfaceParitySupport::first_content_after_y(
        preview,
        surface_width,
        surface_height,
        reference_bounds.map_or(0, |bounds| bounds.max_y.saturating_add(1)),
    );
    format!(
        "preview_right={preview_right:?} preview_bottom={preview_bottom:?} preview_after_reference_bottom={preview_after_reference_bottom:?}"
    )
}

fn fixture_target_debug(
    rendered: &RenderedSurfaceFixture,
    analysis: &FixtureAnalysis,
    reference_bounds: Option<ContentBounds>,
) -> String {
    let Some(surface) = rendered.scene.surface.as_ref() else {
        return "analysis surface missing".to_owned();
    };
    let positions = debug::fixture_target_positions(
        rendered,
        &analysis.preview,
        surface.width as usize,
        surface.height as usize,
        reference_bounds,
    );
    let nodes = debug::fixture_node_roles(rendered, analysis);
    format!("{positions} {nodes}")
}
