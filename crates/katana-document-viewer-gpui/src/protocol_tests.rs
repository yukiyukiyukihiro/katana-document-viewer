use super::{Cell, FrameHeader, PreviewCommand, Reply, SheetHeader, SurfaceHeader, WireFormat};
use std::io::ErrorKind;

const SHEET_WIDTH: u32 = 300;
const SHEET_HEIGHT: u32 = 200;

#[test]
fn framed_commands_preserve_the_order_and_detect_clean_eof() {
    let mut bytes = Vec::new();
    let first = PreviewCommand::Select { row: 4, column: 3 };
    let second = PreviewCommand::Previous;
    WireFormat::write(&mut bytes, &first).unwrap();
    WireFormat::write(&mut bytes, &second).unwrap();
    let mut reader = bytes.as_slice();
    assert_eq!(
        WireFormat::read::<PreviewCommand>(&mut reader).unwrap(),
        Some(first)
    );
    assert_eq!(
        WireFormat::read::<PreviewCommand>(&mut reader).unwrap(),
        Some(second)
    );
    assert_eq!(
        WireFormat::read::<PreviewCommand>(&mut reader).unwrap(),
        None
    );
}

#[test]
fn worker_replies_preserve_the_visible_cell_and_its_position() {
    let frame = Reply::Frame(sheet_frame());
    let mut bytes = Vec::new();
    WireFormat::write(&mut bytes, &frame).unwrap();
    let Some(Reply::Frame(frame)) = WireFormat::read(&mut bytes.as_slice()).unwrap() else {
        panic!("expected a frame reply");
    };
    let SurfaceHeader::Sheet(sheet) = frame.surface else {
        panic!("expected a sheet frame");
    };
    assert_eq!(
        (frame.index, frame.count, frame.label.as_str()),
        (1, 2, "Sheet 2")
    );
    let cell = &sheet.cells[0];
    assert_eq!((cell.row, cell.column, cell.x, cell.y), (1, 2, 80, 40));
    assert_eq!((cell.active, cell.text.as_str()), (true, "Selected"));
}

fn sheet_frame() -> FrameHeader {
    FrameHeader {
        index: 1,
        count: 2,
        label: "Sheet 2".into(),
        diagnostics: Vec::new(),
        surface: SurfaceHeader::Sheet(SheetHeader {
            viewport_width: SHEET_WIDTH,
            viewport_height: SHEET_HEIGHT,
            scroll_x: 0,
            scroll_y: 0,
            total_width: SHEET_WIDTH,
            total_height: SHEET_HEIGHT,
            cells: vec![Cell {
                row: 1,
                column: 2,
                x: 80,
                y: 40,
                width: 40,
                height: 20,
                text: "Selected".into(),
                selected: true,
                active: true,
            }],
        }),
    }
}

#[test]
fn rejects_oversize_and_incomplete_headers_before_decoding() {
    let error =
        WireFormat::read::<PreviewCommand>(&mut u32::MAX.to_le_bytes().as_slice()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    let error = WireFormat::read::<PreviewCommand>(&mut (&[2, 0, 0, 0, b'{'][..])).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
}

#[test]
fn verifies_page_dimensions_before_allocating_pixels() {
    assert_eq!(
        WireFormat::page_byte_count(1024, 768).unwrap(),
        1024 * 768 * 4
    );
    assert_eq!(
        WireFormat::page_byte_count(0, 1).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        WireFormat::page_byte_count(u32::MAX, 2).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(
        WireFormat::page_byte_count(8192, 8192).unwrap_err().kind(),
        ErrorKind::InvalidData
    );
}
