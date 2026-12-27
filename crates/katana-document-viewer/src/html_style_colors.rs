pub(super) const BOLD_FONT_WEIGHT_THRESHOLD: u16 = 600;

const RGBA_CHANNEL_COUNT: usize = 4;
const RGB_CHANNEL_COUNT: usize = 3;
const RED_CHANNEL_INDEX: usize = 0;
const GREEN_CHANNEL_INDEX: usize = 1;
const BLUE_CHANNEL_INDEX: usize = 2;
const ALPHA_CHANNEL_INDEX: usize = 3;
const OPAQUE_ALPHA: u8 = 255;
const MID_COLOR_CHANNEL: u8 = 128;
const HEX_RADIX: u32 = 16;
const SHORT_HEX_DIGITS: usize = 3;
const FULL_HEX_DIGITS: usize = 6;
const HEX_DIGITS_PER_CHANNEL: usize = 2;
const GREEN_HEX_START: usize = HEX_DIGITS_PER_CHANNEL;
const BLUE_HEX_START: usize = HEX_DIGITS_PER_CHANNEL * 2;
const HEX_PAIR_BASE: u8 = 17;

pub(super) type Rgba = [u8; RGBA_CHANNEL_COUNT];

pub(super) fn parse_color(value: &str) -> Option<Rgba> {
    let trimmed = value.trim();
    parse_hex_color(trimmed)
        .or_else(|| parse_rgb_color(trimmed))
        .or_else(|| named_color(trimmed))
}

fn parse_hex_color(value: &str) -> Option<Rgba> {
    let hex = value.strip_prefix('#')?;
    match hex.len() {
        SHORT_HEX_DIGITS => Some(rgba(
            hex_pair(hex.as_bytes()[0] as char)?,
            hex_pair(hex.as_bytes()[1] as char)?,
            hex_pair(hex.as_bytes()[2] as char)?,
        )),
        FULL_HEX_DIGITS => Some(rgba(
            u8::from_str_radix(&hex[0..HEX_DIGITS_PER_CHANNEL], HEX_RADIX).ok()?,
            u8::from_str_radix(
                &hex[GREEN_HEX_START..GREEN_HEX_START + HEX_DIGITS_PER_CHANNEL],
                HEX_RADIX,
            )
            .ok()?,
            u8::from_str_radix(&hex[BLUE_HEX_START..FULL_HEX_DIGITS], HEX_RADIX).ok()?,
        )),
        _ => None,
    }
}

fn hex_pair(character: char) -> Option<u8> {
    let value = character.to_digit(HEX_RADIX)? as u8;
    Some(value * HEX_PAIR_BASE)
}

fn parse_rgb_color(value: &str) -> Option<Rgba> {
    let body = value
        .strip_prefix("rgb(")
        .and_then(|value| value.strip_suffix(')'))?;
    let channels = body
        .split(',')
        .map(|part| part.trim().parse::<u8>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| tracing::debug!(%error, "invalid RGB channel"))
        .ok()?;
    if channels.len() != RGB_CHANNEL_COUNT {
        return None;
    }
    Some(rgba(
        channels[RED_CHANNEL_INDEX],
        channels[GREEN_CHANNEL_INDEX],
        channels[BLUE_CHANNEL_INDEX],
    ))
}

fn named_color(value: &str) -> Option<Rgba> {
    Some(match value {
        "black" => rgba(0, 0, 0),
        "white" => rgba(OPAQUE_ALPHA, OPAQUE_ALPHA, OPAQUE_ALPHA),
        "red" => rgba(OPAQUE_ALPHA, 0, 0),
        "green" => rgba(0, MID_COLOR_CHANNEL, 0),
        "blue" => rgba(0, 0, OPAQUE_ALPHA),
        "gray" | "grey" => rgba(MID_COLOR_CHANNEL, MID_COLOR_CHANNEL, MID_COLOR_CHANNEL),
        _ => return None,
    })
}

fn rgba(red: u8, green: u8, blue: u8) -> Rgba {
    let mut color = [0; RGBA_CHANNEL_COUNT];
    color[RED_CHANNEL_INDEX] = red;
    color[GREEN_CHANNEL_INDEX] = green;
    color[BLUE_CHANNEL_INDEX] = blue;
    color[ALPHA_CHANNEL_INDEX] = OPAQUE_ALPHA;
    color
}
