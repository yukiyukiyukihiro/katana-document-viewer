use crate::protocol::PreviewCommand;
use katana_document_viewer::{
    BinaryDocumentSource, DocumentGridCommand, DocumentGridCoordinate, DocumentGridSurfaceFrame,
    DocumentSession, DocumentSessionCommand, DocumentSessionConfig, DocumentSessionError,
    DocumentSurfaceCommand, DocumentViewerCommand, DocumentViewport, OfficeDocumentFormat,
    OfficeDocumentSource, OfficePreflightLimits, OfficeWorkerCancellation, OfficeWorkerConfig,
    PdfViewerLimits, ViewerSource, ViewerSourceIdentity,
};
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

const INITIAL_VIEWPORT: DocumentViewport = DocumentViewport::new(1024, 768);

#[derive(Clone, Copy)]
pub(super) struct GridPosition {
    active_cell: Option<DocumentGridCoordinate>,
    x: u32,
    y: u32,
}

impl From<&DocumentGridSurfaceFrame> for GridPosition {
    fn from(grid: &DocumentGridSurfaceFrame) -> Self {
        Self {
            active_cell: grid.active_cell,
            x: grid.scroll_x(),
            y: grid.scroll_y(),
        }
    }
}

pub(super) fn open(
    path: &Path,
    workers: &Path,
    cancellation: &OfficeWorkerCancellation,
) -> io::Result<DocumentSession> {
    let source = source(path)?;
    match source {
        ViewerSource::Pdf(_) => {
            DocumentSession::open(source, DocumentSessionConfig::new(INITIAL_VIEWPORT))
        }
        ViewerSource::Office(source) => {
            let executable =
                workers.join(format!("kdv-office-worker{}", std::env::consts::EXE_SUFFIX));
            DocumentSession::open_office_with_cancellation(
                source,
                OfficeWorkerConfig::new(executable),
                INITIAL_VIEWPORT,
                cancellation,
            )
        }
    }
    .map_err(io::Error::other)
}

fn source(path: &Path) -> io::Result<ViewerSource> {
    let kind = InputKind::from_path(path)?;
    let (identity, bytes) = read_document(path, kind.byte_limit())?;
    Ok(match kind {
        InputKind::Pdf => ViewerSource::Pdf(BinaryDocumentSource::new(
            identity,
            "application/pdf",
            bytes,
        )),
        InputKind::Office(format, suffix) => ViewerSource::Office(OfficeDocumentSource::new(
            identity,
            format,
            format!("application/vnd.openxmlformats-officedocument.{suffix}"),
            bytes,
        )),
    })
}

fn read_document(path: &Path, limit: u64) -> io::Result<(ViewerSourceIdentity, Vec<u8>)> {
    if !path.metadata()?.is_file() {
        return Err(invalid_file(limit));
    }
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err(invalid_file(limit));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(invalid_file(limit));
    }
    let identity = ViewerSourceIdentity::new(
        path.to_string_lossy(),
        format!("{:?}:{}", metadata.modified()?, bytes.len()),
    );
    Ok((identity, bytes))
}

enum InputKind {
    Pdf,
    Office(OfficeDocumentFormat, &'static str),
}

impl InputKind {
    fn from_path(path: &Path) -> io::Result<Self> {
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match extension.as_str() {
            "pdf" => Ok(Self::Pdf),
            "docx" => Ok(Self::Office(
                OfficeDocumentFormat::Docx,
                "wordprocessingml.document",
            )),
            "pptx" => Ok(Self::Office(
                OfficeDocumentFormat::Pptx,
                "presentationml.presentation",
            )),
            "xlsx" => Ok(Self::Office(
                OfficeDocumentFormat::Xlsx,
                "spreadsheetml.sheet",
            )),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported document extension",
            )),
        }
    }

    fn byte_limit(&self) -> u64 {
        match self {
            Self::Pdf => PdfViewerLimits::strict().max_source_bytes as u64,
            Self::Office(..) => OfficePreflightLimits::strict().max_source_bytes,
        }
    }
}

fn invalid_file(limit: u64) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("expected a regular document file of up to {limit} bytes"),
    )
}

pub(super) fn apply(
    document: &mut DocumentSession,
    command: PreviewCommand,
    position: Option<GridPosition>,
) -> Result<(), DocumentSessionError> {
    document.apply(session_command(command))?;
    if matches!(command, PreviewCommand::Resize { .. })
        && let Some(position) = position
    {
        /* WHY: 選択の復元で表示位置が動く場合も、最後にスクロールを戻して新しい領域へ収める。 */
        if let Some(DocumentGridCoordinate { row, column }) = position.active_cell {
            document.apply(session_command(PreviewCommand::Select { row, column }))?;
        }
        document.apply(session_command(PreviewCommand::Scroll {
            x: position.x,
            y: position.y,
        }))?;
    }
    Ok(())
}

fn session_command(command: PreviewCommand) -> DocumentSessionCommand {
    use DocumentSessionCommand::{Surface, Viewer};
    use DocumentSurfaceCommand::{Grid, Resize};

    match command {
        PreviewCommand::Previous => Viewer(DocumentViewerCommand::Previous),
        PreviewCommand::Next => Viewer(DocumentViewerCommand::Next),
        PreviewCommand::Select { row, column } => Surface(Grid(DocumentGridCommand::Select {
            row,
            column,
            extend: false,
        })),
        PreviewCommand::Resize { width, height } => {
            Surface(Resize(DocumentViewport::new(width, height)))
        }
        PreviewCommand::Scroll { x, y } => Surface(Grid(DocumentGridCommand::ScrollTo { x, y })),
    }
}
