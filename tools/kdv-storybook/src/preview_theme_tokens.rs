pub(super) fn assert_table_tokens(snapshot: &katana_ui_core::theme::ThemeSnapshot) {
    assert_eq!(
        Some([243, 243, 243, 255]),
        snapshot.color("table-header-background")
    );
    assert_eq!(
        Some([255, 255, 255, 255]),
        snapshot.color("table-even-row-background")
    );
    assert_eq!(Some([220, 220, 220, 255]), snapshot.color("border"));
    assert_eq!(
        Some([220, 220, 220, 255]),
        snapshot.color("document-rule-border")
    );
}

pub(super) fn assert_annotation_tokens(snapshot: &katana_ui_core::theme::ThemeSnapshot) {
    assert_eq!(Some([36, 36, 36, 255]), snapshot.color("preview-text"));
    assert_eq!(
        Some([246, 248, 250, 255]),
        snapshot.color("inline-code-background")
    );
    assert_eq!(Some([0, 120, 212, 255]), snapshot.color("alert-note"));
    assert_eq!(Some([64, 160, 43, 255]), snapshot.color("alert-tip"));
    assert_eq!(Some([130, 80, 223, 255]), snapshot.color("alert-important"));
    assert_eq!(Some([223, 142, 29, 255]), snapshot.color("alert-warning"));
    assert_eq!(Some([210, 15, 57, 255]), snapshot.color("alert-caution"));
}
