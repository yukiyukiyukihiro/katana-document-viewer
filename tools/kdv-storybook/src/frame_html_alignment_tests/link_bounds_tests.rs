use super::*;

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

pub(super) fn link_blue_bounds(canvas: &Canvas, band: TextBand) -> Option<LinkBlueBounds> {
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
