const RGBA_BYTES: usize = 4;
fn axis_weights(index: u64, source: u64, target: u64) -> impl Iterator<Item = (u32, u64)> {
    let start = index * source;
    let end = start + source;
    (start / target..end.div_ceil(target)).map(move |pixel| {
        let left = pixel * target;
        let weight = (left + target).min(end) - left.max(start);
        (pixel as u32, weight)
    })
}

fn box_sample(
    image: &image::RgbaImage,
    x: u64,
    y: u64,
    width: u64,
    height: u64,
) -> [u8; RGBA_BYTES] {
    let src_w = u64::from(image.width());
    let src_h = u64::from(image.height());
    let area = src_w * src_h;
    let mut channels = [0_u64; RGBA_BYTES];
    for (row, vertical) in axis_weights(y, src_h, height) {
        for (col, horizontal) in axis_weights(x, src_w, width) {
            let weight = vertical * horizontal;
            for (sum, channel) in channels.iter_mut().zip(image.get_pixel(col, row).0) {
                *sum += u64::from(channel) * weight;
            }
        }
    }
    channels.map(|sum| ((sum + area / 2) / area) as u8)
}
pub(super) fn box_resize_rgba(image: &image::RgbaImage, width: u32, height: u32) -> Vec<u8> {
    /* WHY: KatanA canonical crop と同じ Box 縮小を、外部ツールなしで全OSに再現する。 */
    let target_width = u64::from(width);
    let target_height = u64::from(height);
    let mut output = Vec::with_capacity(width as usize * height as usize * RGBA_BYTES);

    for target_y in 0..target_height {
        for target_x in 0..target_width {
            output.extend(box_sample(
                image,
                target_x,
                target_y,
                target_width,
                target_height,
            ));
        }
    }
    output
}
