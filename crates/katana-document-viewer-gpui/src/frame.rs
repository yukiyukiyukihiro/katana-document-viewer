use crate::protocol::{
    FrameHeader, PageHeader, RGBA_CHANNELS, Reply, SheetHeader, SurfaceHeader, WireFormat,
};
use gpui::{Pixels, RenderImage, px};
use std::{
    io::{self, Read},
    sync::Arc,
};

pub(crate) struct PreviewFrame {
    pub index: usize,
    pub count: usize,
    pub label: String,
    pub diagnostics: Vec<String>,
    pub surface: Surface,
}

pub(crate) enum Surface {
    Page(Page),
    Sheet(SheetHeader),
}

pub(crate) struct Page {
    pub image: Arc<RenderImage>,
    pub width: Pixels,
    pub height: Pixels,
    pub label: String,
}

const MILLI_PER_PIXEL: f32 = 1000.;

impl PreviewFrame {
    pub(crate) fn read(reader: &mut impl Read) -> io::Result<io::Result<Self>> {
        match WireFormat::read(reader)? {
            Some(Reply::Frame(frame)) => Self::from_header(frame, reader).map(Ok),
            Some(Reply::Failed(message)) => Ok(Err(io::Error::other(message))),
            None => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "preview worker exited without a frame",
            )),
        }
    }

    fn from_header(frame: FrameHeader, reader: &mut impl Read) -> io::Result<Self> {
        if frame.index >= frame.count {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "preview frame index is outside the document",
            ));
        }
        let surface = match frame.surface {
            SurfaceHeader::Page(page) => Surface::Page(Page::read(page, reader)?),
            SurfaceHeader::Sheet(sheet) => Surface::Sheet(sheet),
        };
        Ok(Self {
            index: frame.index,
            count: frame.count,
            label: frame.label,
            diagnostics: frame.diagnostics,
            surface,
        })
    }
}

impl Page {
    fn read(page: PageHeader, reader: &mut impl Read) -> io::Result<Self> {
        let mut pixels = vec![0; WireFormat::page_byte_count(page.width, page.height)?];
        reader.read_exact(&mut pixels)?;
        let (complete_pixels, _) = pixels.as_chunks_mut::<{ RGBA_CHANNELS as usize }>();
        for pixel in complete_pixels {
            pixel.swap(0, 2);
        }
        let image =
            image::RgbaImage::from_raw(page.width, page.height, pixels).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "invalid preview pixel buffer")
            })?;
        Ok(Self {
            image: Arc::new(RenderImage::new(vec![image::Frame::new(image)])),
            width: px(page.display_width_milli as f32 / MILLI_PER_PIXEL),
            height: px(page.display_height_milli as f32 / MILLI_PER_PIXEL),
            label: page.accessibility_label,
        })
    }
}
