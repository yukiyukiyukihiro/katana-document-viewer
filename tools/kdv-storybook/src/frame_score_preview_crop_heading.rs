use super::{LocalDiagramBbox, LocalDiagramMetrics, PreviewCrop};

const DARK_FILL_LUMA: u8 = 40;
const SCAN_FRACTION: usize = 3;
const MIN_GLYPH_LUMA: u8 = 70;
const MIDTONE_LOW: u8 = 85;
const MIDTONE_HIGH: u8 = 190;
const MIN_EDGE_DELTA: u8 = 24;

impl LocalDiagramBbox {
    pub(super) fn collect(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::collect_impl(crop, y_range, min_x_limit, 1)
    }

    pub(super) fn collect_with_min_row_pixels(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
        min_row_pixels: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::collect_impl(crop, y_range, min_x_limit, min_row_pixels)
    }

    pub(super) fn collect_impl(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
        min_row_pixels: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut min_x = usize::MAX;
        let mut min_y = usize::MAX;
        let mut max_x = 0usize;
        let mut max_y = 0usize;
        let mut pixels = 0usize;
        for y in y_range {
            let Some((row_pixels, row_min_x, row_max_x)) = scan_diagram_row(crop, y, min_x_limit)
            else {
                continue;
            };
            if row_pixels < min_row_pixels {
                continue;
            }
            pixels += row_pixels;
            min_x = min_x.min(row_min_x);
            min_y = min_y.min(y);
            max_x = max_x.max(row_max_x);
            max_y = max_y.max(y);
        }
        diagram_bbox(min_x, max_x, min_y, max_y, pixels)
    }

    pub(super) fn center_x_twice(&self) -> usize {
        self.min_x + self.max_x
    }
}

fn diagram_bbox(
    min_x: usize,
    max_x: usize,
    min_y: usize,
    max_y: usize,
    pixels: usize,
) -> Result<LocalDiagramBbox, Box<dyn std::error::Error>> {
    if pixels == 0 {
        return Err("expected diagram pixels in bbox window".into());
    }
    Ok(LocalDiagramBbox {
        min_x,
        max_x,
        min_y,
        max_y,
        width: max_x - min_x + 1,
        height: max_y - min_y + 1,
    })
}

fn scan_diagram_row(
    crop: &PreviewCrop,
    y: usize,
    min_x_limit: usize,
) -> Option<(usize, usize, usize)> {
    let mut row_pixels = 0usize;
    let mut row_min_x = usize::MAX;
    let mut row_max_x = 0usize;
    for x in min_x_limit..crop.width {
        /* WHY: 暗色の図形塗りは輝度45前後で、背景30から分離できる。 */
        if crop.brightness(x, y) <= DARK_FILL_LUMA {
            continue;
        }
        row_pixels += 1;
        row_min_x = row_min_x.min(x);
        row_max_x = row_max_x.max(x);
    }
    (row_pixels > 0).then_some((row_pixels, row_min_x, row_max_x))
}
impl LocalDiagramMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let scan_top = crop.height / SCAN_FRACTION;
        let (foreground_pixels, edge_pixels, mid_tone_pixels, min_x, min_y, max_x, max_y) =
            scan_diagram_metrics(crop, scan_top);

        if foreground_pixels == 0 {
            return Err("expected diagram foreground pixels in sample diagrams crop".into());
        }
        Ok(Self {
            foreground_pixels,
            edge_pixels,
            mid_tone_pixels,
            bbox_width: max_x - min_x + 1,
            bbox_height: max_y - min_y + 1,
        })
    }
}

fn scan_diagram_metrics(
    crop: &PreviewCrop,
    scan_top: usize,
) -> (usize, usize, usize, usize, usize, usize, usize) {
    let mut values = (0, 0, 0, usize::MAX, usize::MAX, 0, 0);
    for y in scan_top..crop.height {
        for x in 0..crop.width {
            let brightness = crop.brightness(x, y);
            if brightness <= MIN_GLYPH_LUMA {
                continue;
            }
            values.0 += 1;
            values.3 = values.3.min(x);
            values.4 = values.4.min(y);
            values.5 = values.5.max(x);
            values.6 = values.6.max(y);
            if (MIDTONE_LOW..=MIDTONE_HIGH).contains(&brightness) {
                values.2 += 1;
            }
            let horizontal_edge = x + 1 < crop.width
                && brightness.abs_diff(crop.brightness(x + 1, y)) >= MIN_EDGE_DELTA;
            let vertical_edge = y + 1 < crop.height
                && brightness.abs_diff(crop.brightness(x, y + 1)) >= MIN_EDGE_DELTA;
            if horizontal_edge || vertical_edge {
                values.1 += 1;
            }
        }
    }
    values
}
