//! Zed v1.33.0用のホスト側サンプル。

use anyhow::Result;
use gpui::{
    App, AppContext, Context, Entity, EntityId, EventEmitter, FocusHandle, Focusable, Global,
    Render, SharedString, Task, Window,
};
use katana_document_viewer_gpui::{DocumentPreview, PreviewWorker};
use project::{Project, ProjectEntryId, ProjectPath};
use workspace::{
    Pane,
    item::{Item, ItemBufferKind, ProjectItem},
};

pub(crate) struct PreviewConfiguration(PreviewWorker);

impl Global for PreviewConfiguration {}

impl PreviewConfiguration {
    pub(crate) fn register(cx: &mut App, worker: PreviewWorker) {
        cx.set_global(Self(worker));
        workspace::register_project_item::<PreviewTab>(cx);
    }
}

struct PreviewDocument {
    path: ProjectPath,
    entry: Option<ProjectEntryId>,
    title: SharedString,
    view: Entity<DocumentPreview>,
}

impl project::ProjectItem for PreviewDocument {
    fn try_open(
        project: &Entity<Project>,
        path: &ProjectPath,
        cx: &mut App,
    ) -> Option<Task<Result<Entity<Self>>>> {
        let project = project.read(cx);
        if !project.is_local() {
            return None;
        }
        let file = project.absolute_path(path, cx)?;
        let extension = file.extension()?.to_str()?.to_ascii_lowercase();
        if !matches!(extension.as_str(), "pdf" | "docx" | "pptx" | "xlsx") {
            return None;
        }
        let title = SharedString::from(file.file_name()?.to_string_lossy().into_owned());
        let entry = project.entry_for_path(path, cx).map(|entry| entry.id);
        let path = path.clone();
        let worker = cx.global::<PreviewConfiguration>().0.clone();
        let view = cx.new(|cx| DocumentPreview::new(worker, file.to_path_buf(), cx));
        let item = cx.new(|_| Self {
            path,
            entry,
            title,
            view,
        });
        Some(Task::ready(Ok(item)))
    }

    fn entry_id(&self, _: &App) -> Option<ProjectEntryId> {
        self.entry
    }

    fn project_path(&self, _: &App) -> Option<ProjectPath> {
        Some(self.path.clone())
    }

    fn is_dirty(&self) -> bool {
        false
    }
}

struct PreviewTab {
    document: Entity<PreviewDocument>,
}

impl EventEmitter<()> for PreviewTab {}

impl Focusable for PreviewTab {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.document.read(cx).view.read(cx).focus_handle(cx)
    }
}

impl Render for PreviewTab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        self.document.read(cx).view.clone()
    }
}

impl Item for PreviewTab {
    type Event = ();

    fn tab_content_text(&self, _: usize, cx: &App) -> SharedString {
        self.document.read(cx).title.clone()
    }

    fn for_each_project_item(
        &self,
        cx: &App,
        visit: &mut dyn FnMut(EntityId, &dyn project::ProjectItem),
    ) {
        visit(self.document.entity_id(), self.document.read(cx));
    }

    fn buffer_kind(&self, _: &App) -> ItemBufferKind {
        ItemBufferKind::Singleton
    }
}

impl ProjectItem for PreviewTab {
    type Item = PreviewDocument;

    fn for_project_item(
        _: Entity<Project>,
        _: Option<&Pane>,
        document: Entity<PreviewDocument>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Self {
        Self { document }
    }
}
