use super::{
    content_bands, content_bands_by, dark_content_bands, is_badge_foreground_pixel,
    link_blue_bounds, wide_horizontal_band,
};

const BADGE_TOP: usize = 700;
const BADGE_BOTTOM: usize = 1_450;
const MIN_BADGE_HEIGHT: usize = 18;
const MAX_BADGE_WIDTH: usize = 360;
const BADGE_LEFT: usize = 400;
const BADGE_RIGHT: usize = 860;
const FILL_DENOMINATOR: usize = 4;
const FILL_NUMERATOR: usize = 3;
const RULE_TOP: usize = 170;
const RULE_BOTTOM: usize = 220;
const WIDTH_NUMERATOR: usize = 3;
const WIDTH_DENOMINATOR: usize = 4;
const MAX_RULE_GAP: usize = 95;
const MIN_HEADING_WIDTH: usize = 600;
const MIN_HEADING_HEIGHT: usize = 12;

pub(super) struct PreviewCrop {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) rgba: Vec<u8>,
}
pub(super) struct PreviewCropRender {
    pub(super) crop: PreviewCrop,
    pub(super) rendered_logical_width: usize,
    pub(super) rendered_logical_height: usize,
    pub(super) rendered_physical_width: usize,
    pub(super) rendered_physical_height: usize,
    pub(super) crop_physical_width: usize,
    pub(super) crop_physical_height: usize,
}
#[derive(Debug)]
pub(super) struct LocalTextMetrics {
    pub(super) title_width: usize,
    pub(super) title_height: usize,
    pub(super) title_min_y: usize,
    pub(super) body_first_width: usize,
    pub(super) body_first_height: usize,
    pub(super) body_first_min_y: usize,
    pub(super) body_second_min_y: usize,
    pub(super) body_second_max_y: usize,
    pub(super) link_blue_count: usize,
    pub(super) link_blue_width: usize,
}
impl LocalTextMetrics {
    pub(super) fn title_to_body_gap(&self) -> usize {
        self.body_first_min_y.saturating_sub(self.title_min_y)
    }
}
#[derive(Debug)]
pub(super) struct LocalBadgeMetrics {
    pub(super) rows: Vec<ContentBand>,
}
#[derive(Debug)]
pub(super) struct LocalRuleHeadingMetrics {
    pub(super) rule: ContentBand,
    pub(super) heading: ContentBand,
}
pub(super) fn within_percent(
    candidate: usize,
    reference: usize,
    min_percent: usize,
    max_percent: usize,
) -> bool {
    let lower = reference.saturating_mul(min_percent) / 100;
    let upper = reference.saturating_mul(max_percent).div_ceil(100);
    candidate >= lower && candidate <= upper
}
impl LocalBadgeMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        /* WHY: 塗りつぶされた badge と、同じ幅の見出し文字を区別する。 */
        let rows = content_bands_by(crop, is_badge_foreground_pixel)
            .into_iter()
            .filter(|band| {
                band.min_y >= BADGE_TOP
                    && band.max_y <= BADGE_BOTTOM
                    && band.height() >= MIN_BADGE_HEIGHT
                    && band.width() >= band.height()
                    && band.width() <= MAX_BADGE_WIDTH
                    && band.min_x >= BADGE_LEFT
                    && band.max_x <= BADGE_RIGHT
                    && band.pixels * FILL_DENOMINATOR
                        >= band.width() * band.height() * FILL_NUMERATOR
            })
            .collect::<Vec<_>>();
        if rows.len() < 2 {
            return Err(format!("expected at least two badge rows: {rows:?}").into());
        }
        Ok(Self { rows })
    }
}
impl LocalRuleHeadingMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let rule = wide_horizontal_band(
            crop,
            RULE_TOP..RULE_BOTTOM,
            crop.width * WIDTH_NUMERATOR / WIDTH_DENOMINATOR,
        )
        .ok_or("expected top horizontal rule band")?;
        let heading = content_bands(crop)
            .into_iter()
            .find(|band| band.min_y > rule.max_y)
            .filter(|band| {
                band.min_y - rule.max_y <= MAX_RULE_GAP
                    && band.width() >= MIN_HEADING_WIDTH
                    && band.height() >= MIN_HEADING_HEIGHT
            })
            .ok_or("expected heading after top horizontal rule")?;
        Ok(Self { rule, heading })
    }
}
pub(super) fn sample_badge_targets(
    scene: &crate::preview::PreviewScene,
) -> Vec<&katana_document_viewer::ViewerTarget> {
    scene
        .targets
        .iter()
        .filter(|target| target.source.raw.text.contains("img.shields.io/badge"))
        .collect()
}
impl LocalTextMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let bands = content_bands(crop);
        Self::from_bands(crop, bands)
    }

    pub(super) fn collect_dark(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let bands = dark_content_bands(crop);
        Self::from_bands(crop, bands)
    }

    pub(super) fn from_bands(
        crop: &PreviewCrop,
        bands: Vec<ContentBand>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let [title, body_first, body_second, ..] = bands.as_slice() else {
            return Err(format!("expected title and wrapped body bands: {bands:?}").into());
        };
        if !(title.max_y < body_first.min_y && body_first.max_y < body_second.min_y) {
            return Err(format!(
                "expected title and wrapped body bands in vertical order: {bands:?}"
            )
            .into());
        }
        let link_blue = link_blue_bounds(crop)
            .ok_or_else(|| format!("expected language link blue pixels: {bands:?}"))?;
        Ok(Self {
            title_width: title.width(),
            title_height: title.height(),
            title_min_y: title.min_y,
            body_first_width: body_first.width(),
            body_first_height: body_first.height(),
            body_first_min_y: body_first.min_y,
            body_second_min_y: body_second.min_y,
            body_second_max_y: body_second.max_y,
            link_blue_count: link_blue.count,
            link_blue_width: link_blue.width(),
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct ContentBand {
    pub(super) min_x: usize,
    pub(super) max_x: usize,
    pub(super) min_y: usize,
    pub(super) max_y: usize,
    pub(super) pixels: usize,
}
