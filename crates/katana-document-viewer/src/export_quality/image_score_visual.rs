use crate::export_quality::visual_content_stats::RgbVisualContentStats;

const VISIBLE_ALPHA_MIN: u8 = 8;
const RGBA_CHANNEL_COUNT: usize = 4;
const RED_CHANNEL_INDEX: usize = 0;
const GREEN_CHANNEL_INDEX: usize = 1;
const BLUE_CHANNEL_INDEX: usize = 2;
const ALPHA_CHANNEL_INDEX: usize = 3;

pub(super) struct ImageVisualContent;

impl ImageVisualContent {
    pub(super) fn has_visible_content(bytes: &[u8]) -> bool {
        image::load_from_memory(bytes).is_ok_and(|image| {
            let rgba = image.to_rgba8();
            Self::stats_from_image(&rgba).has_visible_content()
        })
    }

    fn stats_from_image(image: &image::RgbaImage) -> RgbVisualContentStats {
        let mut stats = RgbVisualContentStats::empty();
        for pixel in image.pixels() {
            Self::observe_visible_pixel(&mut stats, pixel.0);
        }
        stats
    }

    fn observe_visible_pixel(stats: &mut RgbVisualContentStats, pixel: [u8; RGBA_CHANNEL_COUNT]) {
        if pixel[ALPHA_CHANNEL_INDEX] <= VISIBLE_ALPHA_MIN {
            return;
        }
        stats.observe([
            pixel[RED_CHANNEL_INDEX],
            pixel[GREEN_CHANNEL_INDEX],
            pixel[BLUE_CHANNEL_INDEX],
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_image_bytes_has_no_visible_content() {
        assert!(!ImageVisualContent::has_visible_content(b"not-a-png"));
    }

    #[test]
    fn transparent_pixels_are_ignored_for_visible_content() {
        let mut stats = RgbVisualContentStats::empty();
        ImageVisualContent::observe_visible_pixel(&mut stats, [0, 0, 0, 0]);

        assert!(!stats.has_visible_content());
    }
}
