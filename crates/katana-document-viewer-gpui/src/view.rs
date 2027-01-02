use crate::client::{PendingFrame, PreviewBackend, PreviewClient, PreviewWorker};
use crate::frame::{PreviewFrame, Surface};
use crate::protocol::PreviewCommand;
use gpui::{App, Context, FocusHandle, Focusable};
use std::{io, path::PathBuf};

#[path = "view/render.rs"]
mod render;

/// 読み取り専用の文書ビュー。ファイル選別とタブの作成はホストが行う。
pub struct DocumentPreview {
    backend: PreviewBackend,
    client: Option<PreviewClient>,
    focus: FocusHandle,
    generation: u64,
    frame: Option<PreviewFrame>,
    error: Option<String>,
    busy: bool,
    viewport: Option<(u32, u32)>,
}

impl DocumentPreview {
    /// 独立したタブで文書を開く。描画とワーカー起動は別スレッドで行う。
    pub fn new(worker: PreviewWorker, document: PathBuf, cx: &mut Context<Self>) -> Self {
        Self::with_backend(PreviewBackend::Process(worker), document, cx)
    }

    #[cfg(feature = "worker")]
    #[doc(hidden)]
    pub fn new_linked_for_comparison(
        workers: PathBuf,
        document: PathBuf,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::with_backend(PreviewBackend::Direct(workers), document, cx)
    }

    fn with_backend(backend: PreviewBackend, document: PathBuf, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            backend,
            client: None,
            focus: cx.focus_handle(),
            generation: 0,
            frame: None,
            error: None,
            busy: false,
            viewport: None,
        };
        view.open(document, cx);
        view
    }

    /// タブに別の文書を割り当て、進行中だった読み込みを取り消す。
    pub fn open(&mut self, document: PathBuf, cx: &mut Context<Self>) {
        self.generation = self.generation.wrapping_add(1);
        self.client.take();
        self.frame = None;
        self.error = None;
        self.viewport = None;
        self.busy = false;
        match PreviewClient::open(self.backend.clone(), document) {
            Ok((client, pending)) => {
                self.client = Some(client);
                self.await_frame(pending, cx);
            }
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
            }
        }
    }

    /// タブ表示に使える現在の位置とラベル。位置は0始まり。
    #[must_use]
    pub fn active_item(&self) -> Option<(usize, usize, &str)> {
        self.frame
            .as_ref()
            .map(|frame| (frame.index, frame.count, frame.label.as_str()))
    }

    /// 表示中のシートのアクティブセル。行と列は0始まり。
    #[must_use]
    pub fn active_cell(&self) -> Option<(usize, usize, &str)> {
        let Surface::Sheet(sheet) = &self.frame.as_ref()?.surface else {
            return None;
        };
        sheet
            .cells
            .iter()
            .find(|cell| cell.active)
            .map(|cell| (cell.row, cell.column, cell.text.as_str()))
    }

    /// ホストが伝えられる最新の読み込み・操作エラー。
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// フレームの取得や再描画を待っている間は真を返す。
    #[must_use]
    pub const fn is_loading(&self) -> bool {
        self.busy
    }

    fn dispatch(&mut self, command: PreviewCommand, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(client) = &self.client else {
            return;
        };
        match client.request(command) {
            Ok(pending) => self.await_frame(pending, cx),
            Err(error) => {
                self.show_error(error);
                cx.notify();
            }
        }
    }

    fn resize(&mut self, width: u32, height: u32, cx: &mut Context<Self>) {
        if self.busy || self.frame.is_none() || self.viewport == Some((width, height)) {
            return;
        }
        self.viewport = Some((width, height));
        self.dispatch(PreviewCommand::Resize { width, height }, cx);
    }

    fn await_frame(&mut self, pending: PendingFrame, cx: &mut Context<Self>) {
        self.busy = true;
        cx.notify();
        let generation = self.generation;
        cx.spawn(async move |view, cx| {
            let result = pending.await.unwrap_or_else(|_| {
                Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "preview worker stopped",
                ))
            });
            let _ = view.update(cx, |view, cx| {
                if view.generation == generation {
                    view.busy = false;
                    match result {
                        Ok(frame) => {
                            view.error = None;
                            view.frame = Some(frame);
                        }
                        Err(error) => view.show_error(error),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn show_error(&mut self, error: io::Error) {
        if matches!(
            error.kind(),
            io::ErrorKind::BrokenPipe | io::ErrorKind::UnexpectedEof | io::ErrorKind::InvalidData
        ) {
            self.client.take();
        }
        self.error = Some(error.to_string());
    }
}

impl Focusable for DocumentPreview {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
