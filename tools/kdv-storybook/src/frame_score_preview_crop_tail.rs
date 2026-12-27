use super::PreviewCrop;

const RIGHT_EDGE_WIDTH: usize = 16;
const RGBA_BYTES: usize = 4;
const SCROLLBAR_GREY: u8 = 142;

pub(super) fn right_edge_scrollbar_pixels(crop: &PreviewCrop) -> usize {
    let left = crop.width.saturating_sub(RIGHT_EDGE_WIDTH);
    let mut count = 0;
    for y in 0..crop.height {
        for x in left..crop.width {
            let index = (y * crop.width + x) * RGBA_BYTES;
            if crop.rgba[index] == SCROLLBAR_GREY
                && crop.rgba[index + 1] == SCROLLBAR_GREY
                && crop.rgba[index + 2] == SCROLLBAR_GREY
            {
                count += 1;
            }
        }
    }
    count
}
pub(super) fn logical_extent(physical_extent: u32, content_scale: u32) -> u32 {
    let scale = u64::from(content_scale.max(1));
    ((u64::from(physical_extent) * 100).div_ceil(scale) as u32).max(1)
}
