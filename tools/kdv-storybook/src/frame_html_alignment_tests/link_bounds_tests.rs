use super::*;
use crate::mouse::StorybookHostActionHits;
use katana_ui_core::render_model::UiTextSpanAction;

const RED_SHIFT: u32 = 16;
const CHANNEL_MASK: u32 = 0xff;
const GREEN_SHIFT: u32 = 8;
const MIN_LINK_BLUE: i32 = 90;
const RED_MARGIN: i32 = 20;
const GREEN_MARGIN: i32 = 5;

pub(super) fn count_link_blue_pixels(canvas: &Canvas, band: TextBand) -> usize {
    link_blue_bounds(canvas, band)
        .map(|bounds| bounds.count)
        .unwrap_or(0)
}

pub(super) fn language_link(
    sample: &RenderedHtmlFixture,
    preview: PreviewBounds,
    bands: &[TextBand],
) -> Result<(TextBand, LinkBlueBounds), String> {
    /* WHY: 先頭の青い画素はタイトルの絵文字にも含まれる。画面上のリンクの
     * 操作位置から行を決定し、中央揃えと青い画素の量はその行全体で検査する。 */
    let hit = StorybookHostActionHits::hits(&sample.scene, sample.canvas.width())
        .into_iter()
        .find(|hit| {
            matches!(
                hit.action.text_span_action(),
                Some(UiTextSpanAction::OpenLink { target }) if target == "sample.ja.md"
            )
        })
        .ok_or("language link action missing")?;
    let (x, y) = hit.center_point();
    let x = preview.x + x as usize;
    let y = preview.y + y as usize;
    let band = bands
        .iter()
        .copied()
        .find(|band| (band.min_y()..=band.max_y).contains(&y))
        .ok_or_else(|| format!("language link at ({x}, {y}) outside text bands: {bands:?}"))?;
    let blue = link_blue_bounds(&sample.canvas, band)
        .ok_or_else(|| format!("missing blue pixels on language link row: {band:?}"))?;
    assert!(
        (blue.min_x..=blue.max_x).contains(&x),
        "link center {x} outside {blue:?}"
    );
    Ok((band, blue))
}

fn link_blue_bounds(canvas: &Canvas, band: TextBand) -> Option<LinkBlueBounds> {
    let mut bounds: Option<LinkBlueBounds> = None;
    let mut count = 0usize;
    for y in band.min_y()..=band.max_y {
        for x in band.min_x()..=band.max_x {
            let pixel = canvas.pixels()[y * canvas.width() + x];
            if is_link_blue_pixel(pixel) {
                count += 1;
                bounds = Some(updated_link_blue_bounds(bounds, x, count));
            }
        }
    }
    bounds
}

fn updated_link_blue_bounds(
    bounds: Option<LinkBlueBounds>,
    x: usize,
    count: usize,
) -> LinkBlueBounds {
    match bounds {
        Some(current) => LinkBlueBounds {
            min_x: current.min_x.min(x),
            max_x: current.max_x.max(x),
            count,
        },
        None => LinkBlueBounds {
            min_x: x,
            max_x: x,
            count,
        },
    }
}

pub(super) fn is_link_blue_pixel(pixel: u32) -> bool {
    let red = ((pixel >> RED_SHIFT) & CHANNEL_MASK) as i32;
    let green = ((pixel >> GREEN_SHIFT) & CHANNEL_MASK) as i32;
    let blue = (pixel & CHANNEL_MASK) as i32;
    blue > MIN_LINK_BLUE && blue > red + RED_MARGIN && blue > green + GREEN_MARGIN
}
impl LinkBlueBounds {
    pub(super) fn width(self) -> usize {
        self.max_x - self.min_x + 1
    }
}
