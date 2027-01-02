use crate::protocol::{
    Cell, CellBounds, FrameHeader, PageHeader, SheetHeader, SurfaceHeader, WireFormat,
};
use katana_document_viewer::{
    DocumentFrame, DocumentGridCell, DocumentGridSurfaceFrame, DocumentRect, DocumentSurfaceFrame,
};
use std::io;

pub(super) fn project(frame: &DocumentFrame) -> io::Result<(FrameHeader, &[u8])> {
    let (surface, pixels) = project_surface(&frame.surface)?;
    let index = frame.state.active_index;
    Ok((
        FrameHeader {
            index,
            count: frame.state.item_count,
            label: frame
                .surface
                .item_labels()
                .get(index)
                .cloned()
                .unwrap_or_default(),
            diagnostics: frame
                .diagnostics
                .iter()
                .filter(|item| item.feature.is_none())
                .map(|item| item.message.clone())
                .collect(),
            surface,
        },
        pixels,
    ))
}

fn project_surface(frame: &DocumentSurfaceFrame) -> io::Result<(SurfaceHeader, &[u8])> {
    if let Some(page) = frame.page() {
        if WireFormat::page_byte_count(page.width, page.height)? != page.rgba.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid KDV page frame",
            ));
        }
        let header = PageHeader {
            width: page.width,
            height: page.height,
            display_width_milli: page.display_width_milli,
            display_height_milli: page.display_height_milli,
            accessibility_label: page.accessibility_label.clone(),
        };
        return Ok((SurfaceHeader::Page(header), page.rgba.as_slice()));
    }
    let grid = frame.grid().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "KDV returned no page or sheet")
    })?;
    Ok((project_grid(grid), &[]))
}

fn project_grid(grid: &DocumentGridSurfaceFrame) -> SurfaceHeader {
    SurfaceHeader::Sheet(SheetHeader {
        viewport_width: grid.viewport.width,
        viewport_height: grid.viewport.height,
        scroll_x: grid.viewport.scroll_x,
        scroll_y: grid.viewport.scroll_y,
        total_width: grid.total_width,
        total_height: grid.total_height,
        cells: grid.cells.iter().map(project_cell).collect(),
    })
}

fn project_cell(cell: &DocumentGridCell) -> Cell {
    Cell {
        row: cell.coordinate.row,
        column: cell.coordinate.column,
        bounds: cell.bounds.into(),
        clipped_bounds: cell.clipped_bounds.into(),
        text: cell.text.clone(),
        wrap_text: cell.appearance.wrap_text,
        selected: cell.selected,
        active: cell.active,
    }
}

impl From<DocumentRect> for CellBounds {
    fn from(rect: DocumentRect) -> Self {
        Self {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
        }
    }
}
