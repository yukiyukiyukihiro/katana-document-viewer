use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};

#[cfg(any(feature = "gpui", feature = "worker"))]
pub(crate) const WORKER_MODE: &str = "--stdio-v1";
const MAX_HEADER_BYTES: usize = 16 * 1024 * 1024;
const MAX_PAGE_BYTES: u32 = 64 * 1024 * 1024;
const PREFIX_BYTES: usize = std::mem::size_of::<u32>();
pub(crate) const RGBA_CHANNELS: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "action")]
pub(crate) enum PreviewCommand {
    Previous,
    Next,
    Select { row: usize, column: usize },
    Resize { width: u32, height: u32 },
    Scroll { x: u32, y: u32 },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "status", content = "result")]
pub(crate) enum Reply {
    Frame(FrameHeader),
    Failed(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct FrameHeader {
    pub index: usize,
    pub count: usize,
    pub label: String,
    pub diagnostics: Vec<String>,
    pub surface: SurfaceHeader,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum SurfaceHeader {
    Page(PageHeader),
    Sheet(SheetHeader),
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct PageHeader {
    pub width: u32,
    pub height: u32,
    pub display_width_milli: u32,
    pub display_height_milli: u32,
    pub accessibility_label: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SheetHeader {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub scroll_x: u32,
    pub scroll_y: u32,
    pub total_width: u32,
    pub total_height: u32,
    pub cells: Vec<Cell>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Cell {
    pub row: usize,
    pub column: usize,
    pub bounds: CellBounds,
    pub clipped_bounds: CellBounds,
    pub text: String,
    pub wrap_text: bool,
    pub selected: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CellBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

pub(crate) struct WireFormat;

impl WireFormat {
    pub(crate) fn read<T: for<'de> Deserialize<'de>>(
        reader: &mut impl Read,
    ) -> io::Result<Option<T>> {
        let mut prefix = [0; PREFIX_BYTES];
        match reader.read_exact(&mut prefix[..1]) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(error) => return Err(error),
        }
        reader.read_exact(&mut prefix[1..])?;
        let size = u32::from_le_bytes(prefix) as usize;
        if !(1..=MAX_HEADER_BYTES).contains(&size) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid preview header size",
            ));
        }
        let mut header = vec![0; size];
        reader.read_exact(&mut header)?;
        serde_json::from_slice(&header)
            .map(Some)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    }

    pub(crate) fn write(writer: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
        let bytes = serde_json::to_vec(value).map_err(io::Error::other)?;
        if bytes.len() > MAX_HEADER_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "preview header exceeds its limit",
            ));
        }
        writer.write_all(&(bytes.len() as u32).to_le_bytes())?;
        writer.write_all(&bytes)
    }

    pub(crate) fn page_byte_count(width: u32, height: u32) -> io::Result<usize> {
        width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(RGBA_CHANNELS))
            .filter(|bytes| (1..=MAX_PAGE_BYTES).contains(bytes))
            .map(|bytes| bytes as usize)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid preview image dimensions",
                )
            })
    }
}

#[cfg(test)]
#[path = "protocol_tests.rs"]
mod tests;
