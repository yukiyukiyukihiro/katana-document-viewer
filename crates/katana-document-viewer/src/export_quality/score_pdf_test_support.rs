use flate2::Compression;
use flate2::write::ZlibEncoder;
use std::io::{Result, Write};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 480;
const RGB_CHANNEL_COUNT: u32 = 3;
const TEXT_MARK_TOP: u32 = 80;
const TEXT_MARK_BOTTOM: u32 = 96;
const TEXT_MARK_LEFT: u32 = 72;
const TEXT_MARK_RIGHT: u32 = 260;
const DARK_PIXEL_CHANNEL: u8 = 24;

pub(super) fn draw_text_like_marks(rgb: &mut [u8]) {
    for y in TEXT_MARK_TOP..TEXT_MARK_BOTTOM {
        for x in TEXT_MARK_LEFT..TEXT_MARK_RIGHT {
            let offset = ((y * WIDTH + x) * RGB_CHANNEL_COUNT) as usize;
            rgb[offset..offset + RGB_CHANNEL_COUNT as usize]
                .copy_from_slice(&[DARK_PIXEL_CHANNEL; RGB_CHANNEL_COUNT as usize]);
        }
    }
}

pub(super) fn draw_single_dot(rgb: &mut [u8]) {
    let offset = ((TEXT_MARK_TOP * WIDTH + TEXT_MARK_LEFT) * RGB_CHANNEL_COUNT) as usize;
    rgb[offset..offset + RGB_CHANNEL_COUNT as usize]
        .copy_from_slice(&[DARK_PIXEL_CHANNEL; RGB_CHANNEL_COUNT as usize]);
}

pub(super) fn pdf_rgb_len() -> usize {
    (WIDTH * HEIGHT * RGB_CHANNEL_COUNT) as usize
}

pub(super) fn pdf_with_rgb(rgb: &[u8]) -> Result<Vec<u8>> {
    let compressed = zlib_bytes(rgb)?;
    let mut bytes = format!(
        "%PDF-1.4\n1 0 obj\n<< /Type /Pages >>\nendobj\n2 0 obj\n<< /Type /Page >>\nendobj\n5 0 obj\n<< /Type /XObject /Subtype /Image /Width {WIDTH} /Height {HEIGHT} /Filter /FlateDecode >>\nstream\n"
    )
    .into_bytes();
    bytes.extend_from_slice(&compressed);
    bytes.extend_from_slice(b"\nendstream\nendobj\n");
    Ok(bytes)
}

fn zlib_bytes(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes)?;
    encoder.finish()
}
