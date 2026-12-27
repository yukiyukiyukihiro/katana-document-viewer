use super::HtmlStyleProperties;

const OPAQUE_ALPHA: u8 = 255;
const MID_COLOR_CHANNEL: u8 = 128;
const RGBA_CHANNEL_COUNT: usize = 4;

const NAMED_COLORS: &[(&str, [u8; RGBA_CHANNEL_COUNT])] = &[
    ("black", [0, 0, 0, OPAQUE_ALPHA]),
    ("white", [OPAQUE_ALPHA; RGBA_CHANNEL_COUNT]),
    ("red", [OPAQUE_ALPHA, 0, 0, OPAQUE_ALPHA]),
    ("green", [0, MID_COLOR_CHANNEL, 0, OPAQUE_ALPHA]),
    ("blue", [0, 0, OPAQUE_ALPHA, OPAQUE_ALPHA]),
    (
        "gray",
        [
            MID_COLOR_CHANNEL,
            MID_COLOR_CHANNEL,
            MID_COLOR_CHANNEL,
            OPAQUE_ALPHA,
        ],
    ),
    (
        "grey",
        [
            MID_COLOR_CHANNEL,
            MID_COLOR_CHANNEL,
            MID_COLOR_CHANNEL,
            OPAQUE_ALPHA,
        ],
    ),
];

pub(super) fn assert_named_colors() {
    for &(name, expected) in NAMED_COLORS {
        assert_eq!(
            Some(expected),
            HtmlStyleProperties::from_fragment(&format!(r#"<span style="color: {name}">x</span>"#))
                .color_rgba
        );
    }
}

#[test]
fn rgb_and_hex_colors_reject_invalid_channels() {
    for channel in ["not-a-number", "256"] {
        let html = format!("<span style=\"color: rgb(1, {channel}, 3)\">x</span>");
        assert_eq!(None, HtmlStyleProperties::from_fragment(&html).color_rgba);
    }
    let valid = r#"<span style="color: #aabbcc">x</span>"#;
    assert_eq!(
        Some([170, 187, 204, 255]),
        HtmlStyleProperties::from_fragment(valid).color_rgba
    );
    for value in ["#gg0000", "#00gg00", "#0000gg"] {
        let html = format!("<span style=\"color: {value}\">x</span>");
        assert_eq!(None, HtmlStyleProperties::from_fragment(&html).color_rgba);
    }
}
