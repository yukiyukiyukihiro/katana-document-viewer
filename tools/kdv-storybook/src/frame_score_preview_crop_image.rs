use super::resample::box_resize_rgba;
use super::{BlueBounds, Canvas, ContentBand, PreviewCrop, UiNode};

const RGBA_STRIDE: u32 = 4;
const ALPHA_INDEX: usize = 3;
const MIN_ALPHA: u8 = 16;
const MIN_INTENSITY: u16 = 130;
const RGBA_BYTES: usize = 4;
const RED_SHIFT: u32 = 16;
const CHANNEL_MASK: u32 = 0xff;
const GREEN_SHIFT: u32 = 8;
const TOP_FRACTION: usize = 3;
const NEAR_WHITE: u8 = 235;
const GREY_SPREAD: u8 = 4;
const PALE_GREY: u8 = 210;
const WHITE: usize = 255usize;
const BADGE_CONTRAST: usize = 24;
const BACKGROUND_CONTRAST: usize = 18;
const MIN_LINK_BLUE: i16 = 90;
const RED_MARGIN: i16 = 20;
const GREEN_MARGIN: i16 = 5;
const DARK_FOREGROUND: u8 = 54;

pub(super) fn image_surface_foreground_bbox(node: &UiNode) -> Option<(u32, u32, u32, u32, usize)> {
    let image = &node.props().image_surface;
    let mut left = image.width;
    let mut top = image.height;
    let mut right = 0;
    let mut bottom = 0;
    let mut count = 0;
    for y in 0..image.height {
        for x in 0..image.width {
            let index = ((y * image.width + x) * RGBA_STRIDE) as usize;
            let red = image.rgba[index];
            let green = image.rgba[index + 1];
            let blue = image.rgba[index + 2];
            let alpha = image.rgba[index + ALPHA_INDEX];
            if alpha > MIN_ALPHA
                && u16::from(red) + u16::from(green) + u16::from(blue) > MIN_INTENSITY
            {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x);
                bottom = bottom.max(y);
                count += 1;
            }
        }
    }
    (count > 0).then_some((left, top, right, bottom, count))
}
pub(super) fn canvas_to_logical_rgba(canvas: &Canvas, width: usize, height: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(canvas.width() * canvas.height() * RGBA_BYTES);
    for color in canvas.pixels() {
        rgba.push(((color >> RED_SHIFT) & CHANNEL_MASK) as u8);
        rgba.push(((color >> GREEN_SHIFT) & CHANNEL_MASK) as u8);
        rgba.push((color & CHANNEL_MASK) as u8);
        rgba.push(u8::MAX);
    }
    let Some(image) =
        image::RgbaImage::from_raw(canvas.width() as u32, canvas.height() as u32, rgba)
    else {
        return vec![0xff; width * height * 4];
    };
    box_resize_rgba(&image, width as u32, height as u32)
}
pub(super) fn content_bands(crop: &PreviewCrop) -> Vec<ContentBand> {
    content_bands_by(crop, is_text_like_pixel)
}
pub(super) fn dark_content_bands(crop: &PreviewCrop) -> Vec<ContentBand> {
    content_bands_by(crop, is_dark_foreground_pixel)
}
pub(super) fn content_bands_by(
    crop: &PreviewCrop,
    pixel_filter: fn(&PreviewCrop, usize, usize) -> bool,
) -> Vec<ContentBand> {
    let mut bands = Vec::new();
    let mut current: Option<ContentBand> = None;
    for y in 0..crop.height {
        let mut row = ContentBand::new(y);
        for x in 0..crop.width {
            if pixel_filter(crop, x, y) {
                row.observe(x);
            }
        }
        let Some(row) = row.valid() else {
            continue;
        };
        match &mut current {
            Some(band) if row.min_y <= band.max_y + 2 => band.merge(row),
            Some(_) => {
                if let Some(band) = current.replace(row) {
                    bands.push(band);
                }
            }
            None => current = Some(row),
        }
    }
    if let Some(band) = current {
        bands.push(band);
    }
    bands
}
pub(super) fn link_blue_bounds(crop: &PreviewCrop) -> Option<BlueBounds> {
    let mut bounds: Option<BlueBounds> = None;
    let mut count = 0usize;
    for y in 0..(crop.height / TOP_FRACTION) {
        for x in 0..crop.width {
            if !is_link_blue_pixel(crop, x, y) {
                continue;
            }
            count += 1;
            bounds = Some(match bounds {
                Some(current) => BlueBounds {
                    min_x: current.min_x.min(x),
                    max_x: current.max_x.max(x),
                    count,
                },
                None => BlueBounds {
                    min_x: x,
                    max_x: x,
                    count,
                },
            });
        }
    }
    bounds
}
pub(super) fn is_text_like_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let min_channel = red.min(green).min(blue);
    let max_channel = red.max(green).max(blue);
    min_channel < NEAR_WHITE
        && !(max_channel - min_channel <= GREY_SPREAD && min_channel > PALE_GREY)
}
pub(super) fn is_badge_foreground_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let distance_from_white = WHITE - red as usize + WHITE - green as usize + WHITE - blue as usize;
    distance_from_white > BADGE_CONTRAST
}
pub(super) fn is_non_background_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let distance_from_white = WHITE - red as usize + WHITE - green as usize + WHITE - blue as usize;
    distance_from_white > BACKGROUND_CONTRAST
}
pub(super) fn is_link_blue_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let red = red as i16;
    let green = green as i16;
    let blue = blue as i16;
    blue > MIN_LINK_BLUE && blue > red + RED_MARGIN && blue > green + GREEN_MARGIN
}
pub(super) fn is_dark_foreground_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    crop.brightness(x, y) > DARK_FOREGROUND
}
