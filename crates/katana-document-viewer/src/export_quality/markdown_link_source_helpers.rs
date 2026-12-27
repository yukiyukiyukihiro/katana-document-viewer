pub(super) fn normalize_label(label: &str) -> String {
    let words = label.split_whitespace().collect::<Vec<_>>();
    words.join(" ").to_ascii_lowercase()
}
