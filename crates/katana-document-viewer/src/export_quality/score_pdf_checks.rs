use crate::export_quality::markdown_link_source::MarkdownLinkSource;
use crate::export_quality::surface_equivalence::PdfVisualContent;
use crate::export_quality::types::{ExportQualityCheck, check as make_check};

const PDF_METADATA_CHECK_POINTS: u16 = 15;
const PDF_IMAGE_CONTENT_CHECK_POINTS: u16 = 20;
const PDF_CHECK_COUNT: usize = 6;
type PdfCheckSpec = (&'static str, bool, u16);

pub(super) fn check(bytes: &[u8], source_markdown: &str, text: &str) -> Vec<ExportQualityCheck> {
    check_specs(bytes, source_markdown, text)
        .into_iter()
        .map(|(name, passed, points)| make_check(name, passed, true, points))
        .collect()
}

fn check_specs(bytes: &[u8], source_markdown: &str, text: &str) -> [PdfCheckSpec; PDF_CHECK_COUNT] {
    let link_annotation_is_optional = !requires_link_annotation(source_markdown);
    let has_header = bytes.starts_with(b"%PDF-1.4");
    let embeds_page_image = text.contains("/Subtype /Image");
    let has_page_tree = text.contains("/Type /Pages") && text.contains("/Type /Page");
    let keeps_link_annotations = link_annotation_is_optional || text.contains("/Subtype /Link");
    let has_visible_content = PdfVisualContent::has_visible_content(bytes);
    [
        metadata_check("pdf is non-empty", !bytes.is_empty()),
        metadata_check("pdf has header", has_header),
        image_check("pdf embeds page image", embeds_page_image),
        metadata_check("pdf has page tree", has_page_tree),
        metadata_check("pdf keeps link annotations", keeps_link_annotations),
        image_check(
            "pdf image stream is not visually blank",
            has_visible_content,
        ),
    ]
}

fn metadata_check(name: &'static str, passed: bool) -> PdfCheckSpec {
    (name, passed, PDF_METADATA_CHECK_POINTS)
}

fn image_check(name: &'static str, passed: bool) -> PdfCheckSpec {
    (name, passed, PDF_IMAGE_CONTENT_CHECK_POINTS)
}

fn requires_link_annotation(source_markdown: &str) -> bool {
    MarkdownLinkSource::contains_markdown_link(source_markdown)
        || source_contains_html_anchor(source_markdown)
}

fn source_contains_html_anchor(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    let mut rest = lower.as_str();
    while let Some(anchor_start) = rest.find("<a") {
        let after_anchor = &rest[anchor_start + 2..];
        let Some(tag_end) = after_anchor.find('>') else {
            return false;
        };
        let tag = &after_anchor[..tag_end];
        if tag.starts_with(char::is_whitespace) && tag_has_href_attribute(tag) {
            return true;
        }
        rest = &after_anchor[tag_end..];
    }
    false
}

fn tag_has_href_attribute(tag: &str) -> bool {
    let mut rest = tag;
    while let Some(href_start) = rest.find("href") {
        let before = href_start
            .checked_sub(1)
            .and_then(|index| rest.as_bytes().get(index))
            .copied();
        let after = rest[href_start + "href".len()..].trim_start();
        if before.is_some_and(|value| value.is_ascii_whitespace()) && after.starts_with('=') {
            return true;
        }
        rest = &rest[href_start + "href".len()..];
    }
    false
}
