use super::{SettingsControl, SettingsControlOption, SettingsField};
pub(super) fn toggle_field(id: &str, label: &str, checked: bool) -> SettingsField {
    SettingsField::new(id, label, SettingsControl::Toggle { checked })
}

pub(super) fn readonly_number(id: &str, label: &str, value: i64) -> SettingsField {
    SettingsField::new(
        id,
        label,
        SettingsControl::Number {
            value,
            min: 0,
            max: i64::MAX,
        },
    )
}

pub(super) fn readonly_text(id: &str, label: &str, value: impl Into<String>) -> SettingsField {
    SettingsField::new(
        id,
        label,
        SettingsControl::Input {
            value: value.into(),
        },
    )
}

pub(super) fn theme_options() -> Vec<SettingsControlOption> {
    vec![
        SettingsControlOption::new("dark", "Dark"),
        SettingsControlOption::new("light", "Light"),
    ]
}

pub(super) fn mode_options() -> Vec<SettingsControlOption> {
    vec![
        SettingsControlOption::new("document", "Document"),
        SettingsControlOption::new("slideshow", "Slideshow"),
    ]
}

pub(super) fn preview_font_options() -> Vec<SettingsControlOption> {
    vec![
        SettingsControlOption::new("14", "14"),
        SettingsControlOption::new("16", "16"),
        SettingsControlOption::new("18", "18"),
        SettingsControlOption::new("20", "20"),
        SettingsControlOption::new("22", "22"),
        SettingsControlOption::new("24", "24"),
    ]
}

pub(super) fn theme_label(dark: bool) -> &'static str {
    if dark { "dark" } else { "light" }
}
