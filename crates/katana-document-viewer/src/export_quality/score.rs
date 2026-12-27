use crate::export_quality::html_score::HtmlQualityScore;
use crate::export_quality::image_score::ImageQualityScore;
use crate::export_quality::surface_equivalence::{
    SurfaceEquivalenceGate, SurfaceEquivalenceReport,
};
use crate::export_quality::types::{
    ExportFormatQualityScore, ExportQualityArtifacts, ExportQualityReport, TOTAL_SCORE_MAX,
};
use crate::forge::ExportFormat;

#[path = "score_pdf_checks.rs"]
mod pdf_checks;

pub struct ExportQualityGate;

impl ExportQualityGate {
    pub fn evaluate(artifacts: &ExportQualityArtifacts<'_>) -> ExportQualityReport {
        let format_scores = Self::format_scores(artifacts);
        let surface_report = artifacts
            .surface_equivalence
            .map(|surface| SurfaceEquivalenceGate::evaluate(&surface));
        let fatal_failures = Self::fatal_failures(&format_scores, &surface_report);
        let warnings = Self::warnings(&format_scores, &surface_report);
        let total_score = format_scores.iter().map(|score| score.score).sum();
        ExportQualityReport {
            total_score,
            max_score: TOTAL_SCORE_MAX,
            format_scores,
            fatal_failures,
            warnings,
        }
    }

    fn format_scores(artifacts: &ExportQualityArtifacts<'_>) -> Vec<ExportFormatQualityScore> {
        vec![
            Self::score_html(artifacts.html, artifacts.source_markdown),
            Self::score_pdf(artifacts.pdf, artifacts.source_markdown),
            Self::score_png(artifacts.png),
            Self::score_jpeg(artifacts.jpeg),
        ]
    }

    fn fatal_failures(
        format_scores: &[ExportFormatQualityScore],
        surface_report: &Option<SurfaceEquivalenceReport>,
    ) -> Vec<String> {
        let mut fatal_failures = format_scores
            .iter()
            .flat_map(|score| score.fatal_failures())
            .collect::<Vec<_>>();
        if let Some(surface) = surface_report
            && !surface.is_pass()
        {
            fatal_failures.extend(
                surface
                    .failures
                    .iter()
                    .map(|failure| format!("Surface: {failure}")),
            );
        }
        fatal_failures
    }

    fn warnings(
        format_scores: &[ExportFormatQualityScore],
        surface_report: &Option<SurfaceEquivalenceReport>,
    ) -> Vec<String> {
        let mut warnings = format_scores
            .iter()
            .filter(|score| !score.is_pass())
            .map(|score| format!("{:?} quality score is {}/100", score.format, score.score))
            .collect::<Vec<_>>();
        if let Some(surface) = surface_report
            && !surface.is_pass()
        {
            warnings.push(format!(
                "surface equivalence score is {}/100",
                surface.minimum_score
            ));
        }
        warnings
    }

    fn score_html(bytes: &[u8], source_markdown: &str) -> ExportFormatQualityScore {
        HtmlQualityScore::score(bytes, source_markdown)
    }

    fn score_pdf(bytes: &[u8], source_markdown: &str) -> ExportFormatQualityScore {
        let text = String::from_utf8_lossy(bytes);
        ExportFormatQualityScore::new(
            ExportFormat::Pdf,
            pdf_checks::check(bytes, source_markdown, &text),
        )
    }

    fn score_png(bytes: &[u8]) -> ExportFormatQualityScore {
        let decoded = ImageQualityScore::decode_dimensions(bytes);
        Self::score_image(ExportFormat::Png, bytes, decoded, b"\x89PNG\r\n\x1a\n")
    }

    fn score_jpeg(bytes: &[u8]) -> ExportFormatQualityScore {
        let decoded = ImageQualityScore::decode_dimensions(bytes);
        Self::score_image(ExportFormat::Jpeg, bytes, decoded, b"\xff\xd8\xff")
    }

    fn score_image(
        format: ExportFormat,
        bytes: &[u8],
        decoded: Result<(u32, u32), image::ImageError>,
        signature: &[u8],
    ) -> ExportFormatQualityScore {
        ImageQualityScore::score(format, bytes, decoded, signature)
    }
}

#[cfg(test)]
#[path = "score_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "score_pdf_test_support.rs"]
mod score_pdf_test_support;

#[cfg(test)]
#[path = "score_pdf_tests.rs"]
mod pdf_tests;

#[cfg(test)]
#[path = "score_pdf_markdown_link_tests.rs"]
mod pdf_markdown_link_tests;
