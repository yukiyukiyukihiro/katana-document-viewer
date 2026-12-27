use crate::preview::PreviewScene;
use crate::sidebar_settings_state::StorybookSettingsState;
use crate::sidebar_settings_stats::SidebarSceneStats;

use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig};
use katana_ui_core::molecule::{
    SettingsControl, SettingsControlOption, SettingsField, SettingsList, SettingsListDensity,
    SettingsSection,
};

pub(crate) struct SettingsPanel;

impl SettingsPanel {
    pub(crate) fn settings_list(
        scene: Option<&PreviewScene>,
        dark: bool,
        interaction: &ViewerInteractionConfig,
        typography: ViewerTypographyConfig,
        settings_state: &StorybookSettingsState,
        width: usize,
        height: usize,
    ) -> SettingsList {
        let stats = SidebarSceneStats::scene_stats(scene);
        let mut list = SettingsList::new("KDV settings")
            .density(SettingsListDensity::Compact)
            .section(Self::display(&stats, dark, typography, width, height))
            .section(Self::interaction(interaction))
            .section(Self::state(stats, settings_state));
        settings_state.apply_to_list(&mut list);
        list
    }
    fn selection(
        id: &str,
        label: &str,
        options: Vec<SettingsControlOption>,
        selected: String,
    ) -> SettingsField {
        SettingsField::new(id, label, SettingsControl::Select { options, selected })
    }
    fn display(
        stats: &SidebarSceneStats,
        dark: bool,
        typography: ViewerTypographyConfig,
        width: usize,
        height: usize,
    ) -> SettingsSection {
        SettingsSection::new("display", "Display")
            .collapsible(true)
            .field(toggle_field("dark", "Dark", dark))
            .field(Self::selection(
                "theme",
                "Theme",
                theme_options(),
                theme_label(dark).to_string(),
            ))
            .field(Self::selection(
                "mode",
                "Mode",
                mode_options(),
                SidebarSceneStats::mode_label(&stats.mode).to_string(),
            ))
            .field(Self::selection(
                "preview-font-size",
                "Preview font",
                preview_font_options(),
                typography.preview_font_size.to_string(),
            ))
            .field(readonly_text(
                "viewport",
                "Viewport",
                format!("{width}x{height}"),
            ))
    }
    fn interaction(interaction: &ViewerInteractionConfig) -> SettingsSection {
        let entries = [
            (
                "hover",
                "Hover highlight",
                interaction.hover_highlight_enabled,
            ),
            ("selection", "Selection", interaction.selection_enabled),
            (
                "image-controls",
                "Image controls",
                interaction.image_controls_enabled,
            ),
            (
                "diagram-controls",
                "Diagram controls",
                interaction.diagram_controls_enabled,
            ),
            (
                "code-controls",
                "Code controls",
                interaction.code_controls_enabled,
            ),
        ];
        entries.into_iter().fold(
            SettingsSection::new("interaction", "Interaction").collapsible(true),
            |section, (id, label, checked)| section.field(toggle_field(id, label, checked)),
        )
    }
    fn state(stats: SidebarSceneStats, settings_state: &StorybookSettingsState) -> SettingsSection {
        let section = SettingsSection::new("state", "State")
            .collapsible(true)
            .field(readonly_text(
                "slide",
                "Slide",
                SidebarSceneStats::slide_label(&stats),
            ))
            .field(readonly_number(
                "scene-font",
                "Scene font",
                stats.scene_font,
            ))
            .field(readonly_number("nodes", "Nodes", stats.nodes))
            .field(readonly_number("loaded", "Loaded assets", stats.loaded))
            .field(readonly_number("failed", "Failed assets", stats.failed))
            .field(readonly_number("images", "Image surfaces", stats.images))
            .field(readonly_number(
                "task-changes",
                "Task changes",
                settings_state.task_change_count() as i64,
            ));
        Self::task_fields(section, settings_state).field(readonly_text(
            "surface",
            "Surface",
            stats.surface_label,
        ))
    }
    fn task_fields(section: SettingsSection, state: &StorybookSettingsState) -> SettingsSection {
        let rows = Self::last_task(state)
            .into_iter()
            .chain(Self::task_history(state));
        rows.fold(section, |section, (id, label, value)| {
            section.field(readonly_text(id, label, value))
        })
    }
}
#[path = "sidebar_settings_fields.rs"]
mod fields;
use fields::{
    mode_options, preview_font_options, readonly_number, readonly_text, theme_label, theme_options,
    toggle_field,
};

impl SettingsPanel {
    fn last_task(state: &StorybookSettingsState) -> Vec<(&'static str, &'static str, String)> {
        vec![
            (
                "last-task-change",
                "Last task",
                state.last_task_change_label(),
            ),
            (
                "last-task-target",
                "Changed target",
                state.last_task_target_label(),
            ),
            (
                "last-task-span",
                "Changed span",
                state.last_task_span_label(),
            ),
        ]
    }
}
impl SettingsPanel {
    fn task_history(state: &StorybookSettingsState) -> Vec<(&'static str, &'static str, String)> {
        vec![
            (
                "last-task-location",
                "Changed location",
                state.last_task_location_label(),
            ),
            (
                "task-location-history",
                "Changed history",
                state.recent_task_location_history_label(),
            ),
            (
                "last-task-source",
                "Task source",
                state.last_task_source_label(),
            ),
        ]
    }
}
