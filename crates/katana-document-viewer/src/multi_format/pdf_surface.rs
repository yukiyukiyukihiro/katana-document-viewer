use super::{PdfDocumentArtifact, PdfPageRenderRequest, PdfViewerError};
use crate::ViewerImageSurface;
use image::ImageFormat;

const RGB_CHANNELS: usize = 3;
const MAX_CHANNEL_VALUE: u16 = 255;
const ROUNDING_OFFSET: u16 = 127;

pub(crate) struct PdfSurfaceDecoder;

impl PdfSurfaceDecoder {
    pub(crate) fn decode(
        artifact: &PdfDocumentArtifact,
        request: PdfPageRenderRequest,
        png: &[u8],
    ) -> Result<ViewerImageSurface, PdfViewerError> {
        let mut rgba = image::load_from_memory_with_format(png, ImageFormat::Png)
            .map_err(|_| PdfViewerError::RenderDecode)?
            .into_rgba8();
        for pixel in rgba.pixels_mut() {
            flatten_pixel(pixel.0.as_mut_slice());
        }
        Ok(ViewerImageSurface {
            fingerprint: format!(
                "pdf:{}:{}:{}",
                artifact.identity.revision,
                request.page_index,
                request.scale.to_bits()
            ),
            width: rgba.width(),
            height: rgba.height(),
            display_width: rgba.width() as f32,
            display_height: rgba.height() as f32,
            content_scale: 100,
            rgba: rgba.into_raw(),
        })
    }
}

fn flatten_pixel(pixel: &mut [u8]) {
    let alpha = u16::from(pixel[RGB_CHANNELS]);
    for channel in &mut pixel[..RGB_CHANNELS] {
        let value = u16::from(*channel);
        *channel =
            ((value * alpha + MAX_CHANNEL_VALUE * (MAX_CHANNEL_VALUE - alpha) + ROUNDING_OFFSET)
                / MAX_CHANNEL_VALUE) as u8;
    }
    pixel[RGB_CHANNELS] = MAX_CHANNEL_VALUE as u8;
}
