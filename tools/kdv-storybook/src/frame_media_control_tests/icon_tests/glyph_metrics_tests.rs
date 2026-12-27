use super::*;

const ICON_BRIGHTNESS: u8 = 150;
const RED_SHIFT: u32 = 16;
const CHANNEL_MASK: u32 = 0xff;
const GREEN_SHIFT: u32 = 8;
const RGB_COMPONENTS: u16 = 3;
const MIN_EDGE_DELTA: u8 = 18;

pub(super) fn assert_icon_glyph_shape(
    canvas: &Canvas,
    command: &str,
    (left, top, right, bottom): (usize, usize, usize, usize),
) {
    let scan = centered_scan_rect(left, top, right, bottom);
    let metrics = IconGlyphMetrics::from_canvas(canvas, scan);
    let scan_area = scan.width() * scan.height();
    let max_filled = scan_area * MAX_FILLED_RATIO_PERCENT / 100;

    assert!(
        metrics.icon_pixels >= MIN_ICON_PIXELS,
        "diagram control icon must be visible: command={command} metrics={metrics:?} scan={scan:?}"
    );
    assert!(
        metrics.icon_pixels <= max_filled,
        "diagram control icon must stay a glyph, not a filled square block: command={command} metrics={metrics:?} scan={scan:?} max_filled={max_filled}"
    );
    assert!(
        metrics.edge_pixels >= MIN_EDGE_PIXELS,
        "diagram control icon must keep SVG edge detail: command={command} metrics={metrics:?} scan={scan:?}"
    );
}

pub(super) fn centered_scan_rect(left: usize, top: usize, right: usize, bottom: usize) -> ScanRect {
    let width = right.saturating_sub(left);
    let height = bottom.saturating_sub(top);
    let scan_width = width.min(ICON_SCAN_SIZE);
    let scan_height = height.min(ICON_SCAN_SIZE);
    ScanRect {
        left: left + width.saturating_sub(scan_width) / 2,
        top: top + height.saturating_sub(scan_height) / 2,
        right: left + width.saturating_sub(scan_width) / 2 + scan_width,
        bottom: top + height.saturating_sub(scan_height) / 2 + scan_height,
    }
}

pub(super) fn is_icon_pixel(brightness: u8) -> bool {
    brightness >= ICON_BRIGHTNESS
}

pub(super) fn brightness_delta(left: u8, right: u32) -> u8 {
    left.abs_diff(brightness(right))
}

pub(super) fn brightness(pixel: u32) -> u8 {
    let red = ((pixel >> RED_SHIFT) & CHANNEL_MASK) as u16;
    let green = ((pixel >> GREEN_SHIFT) & CHANNEL_MASK) as u16;
    let blue = (pixel & CHANNEL_MASK) as u16;
    ((red + green + blue) / RGB_COMPONENTS) as u8
}
impl ScanRect {
    pub(super) fn width(self) -> usize {
        self.right.saturating_sub(self.left)
    }

    pub(super) fn height(self) -> usize {
        self.bottom.saturating_sub(self.top)
    }
}
impl IconGlyphMetrics {
    pub(super) fn from_canvas(canvas: &Canvas, rect: ScanRect) -> Self {
        let mut icon_pixels = 0usize;
        let mut edge_pixels = 0usize;
        for y in rect.top..rect.bottom.min(canvas.height()) {
            for x in rect.left..rect.right.min(canvas.width()) {
                let brightness = brightness(canvas.pixels()[y * canvas.width() + x]);
                if !is_icon_pixel(brightness) {
                    continue;
                }
                icon_pixels += 1;
                let horizontal_edge = x + 1 < rect.right.min(canvas.width())
                    && brightness_delta(brightness, canvas.pixels()[y * canvas.width() + x + 1])
                        >= MIN_EDGE_DELTA;
                let vertical_edge = y + 1 < rect.bottom.min(canvas.height())
                    && brightness_delta(brightness, canvas.pixels()[(y + 1) * canvas.width() + x])
                        >= MIN_EDGE_DELTA;
                edge_pixels += usize::from(horizontal_edge || vertical_edge);
            }
        }
        Self {
            icon_pixels,
            edge_pixels,
        }
    }
}
