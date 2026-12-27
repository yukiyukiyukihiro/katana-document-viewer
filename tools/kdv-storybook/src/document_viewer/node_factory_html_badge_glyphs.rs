pub(super) fn shields_text_width(text: &str) -> u32 {
    let width = text.chars().map(shields_glyph_width).sum::<f32>().floor() as u32;
    if width.is_multiple_of(2) {
        width.saturating_add(1)
    } else {
        width
    }
}

fn shields_glyph_width(character: char) -> f32 {
    if character == ' ' {
        return GLYPH_3_87;
    }
    if character.is_ascii_punctuation() {
        return shields_punctuation_width(character);
    }
    if character.is_ascii_uppercase() {
        return shields_uppercase_width(character);
    }
    if character.is_ascii_lowercase() {
        return shields_lowercase_width(character);
    }
    if character.is_ascii_digit() {
        return GLYPH_6_99;
    }
    GLYPH_10_7
}

fn shields_punctuation_width(character: char) -> f32 {
    match character {
        ' ' => GLYPH_3_87,
        '!' => GLYPH_4_33,
        '"' => GLYPH_5_05,
        '#' => GLYPH_9,
        '$' => GLYPH_6_99,
        '%' => GLYPH_11_84,
        '&' => GLYPH_7_99,
        '\'' => GLYPH_2_95,
        '(' | ')' | '[' | '\\' | ']' | '{' | '|' | '}' => GLYPH_5,
        '*' => GLYPH_6_99,
        '+' | '<' | '=' | '>' | '^' | '~' => GLYPH_9,
        ',' | '.' => GLYPH_4,
        '-' => GLYPH_5,
        '/' => GLYPH_5,
        ':' | ';' => GLYPH_5,
        '?' => GLYPH_6,
        '@' => GLYPH_11,
        '_' | '`' => GLYPH_6_99,
        _ => GLYPH_10_7,
    }
}

fn shields_uppercase_width(character: char) -> f32 {
    match character {
        'A' | 'S' => GLYPH_7_52,
        'B' | 'X' => GLYPH_7_54,
        'C' => GLYPH_7_68,
        'D' => GLYPH_8_48,
        'E' => GLYPH_6_96,
        'F' => GLYPH_6_32,
        'G' => GLYPH_8_53,
        'H' => GLYPH_8_27,
        'I' => GLYPH_4_63,
        'J' => GLYPH_5,
        'K' => GLYPH_7_62,
        'L' => GLYPH_6_12,
        'M' => GLYPH_9_27,
        'N' => GLYPH_8_23,
        'O' | 'Q' => GLYPH_8_66,
        'P' => GLYPH_6_63,
        'R' => GLYPH_7_65,
        'T' => GLYPH_6_78,
        'U' => GLYPH_8_05,
        'V' => GLYPH_7_52,
        'W' => GLYPH_10_88,
        'Y' => GLYPH_6_77,
        'Z' => GLYPH_7_54,
        _ => GLYPH_10_7,
    }
}

fn shields_lowercase_width(character: char) -> f32 {
    match character {
        'a' => GLYPH_6_61,
        'b' | 'd' | 'g' | 'p' | 'q' => GLYPH_6_85,
        'c' | 's' => GLYPH_5_73,
        'e' => GLYPH_6_55,
        'f' => GLYPH_3_87,
        'h' | 'n' | 'u' => GLYPH_6_96,
        'i' | 'l' => GLYPH_3_02,
        'j' => GLYPH_3_79,
        'k' | 'v' | 'x' | 'y' => GLYPH_6_51,
        'm' => GLYPH_10_7,
        'o' => GLYPH_6_68,
        'r' => GLYPH_4_69,
        't' => GLYPH_4_33,
        'w' => GLYPH_9,
        'z' => GLYPH_5_78,
        _ => GLYPH_10_7,
    }
}
const GLYPH_3_87: f32 = 3.87;
const GLYPH_4_33: f32 = 4.33;
const GLYPH_5_05: f32 = 5.05;
const GLYPH_9: f32 = 9.0;
const GLYPH_6_99: f32 = 6.99;
const GLYPH_11_84: f32 = 11.84;
const GLYPH_7_99: f32 = 7.99;
const GLYPH_2_95: f32 = 2.95;
const GLYPH_5: f32 = 5.0;
const GLYPH_4: f32 = 4.0;
const GLYPH_6: f32 = 6.0;
const GLYPH_11: f32 = 11.0;
const GLYPH_7_52: f32 = 7.52;
const GLYPH_7_54: f32 = 7.54;
const GLYPH_7_68: f32 = 7.68;
const GLYPH_8_48: f32 = 8.48;
const GLYPH_6_96: f32 = 6.96;
const GLYPH_6_32: f32 = 6.32;
const GLYPH_8_53: f32 = 8.53;
const GLYPH_8_27: f32 = 8.27;
const GLYPH_4_63: f32 = 4.63;
const GLYPH_7_62: f32 = 7.62;
const GLYPH_6_12: f32 = 6.12;
const GLYPH_9_27: f32 = 9.27;
const GLYPH_8_23: f32 = 8.23;
const GLYPH_8_66: f32 = 8.66;
const GLYPH_6_63: f32 = 6.63;
const GLYPH_7_65: f32 = 7.65;
const GLYPH_6_78: f32 = 6.78;
const GLYPH_8_05: f32 = 8.05;
const GLYPH_10_88: f32 = 10.88;
const GLYPH_6_77: f32 = 6.77;
const GLYPH_6_85: f32 = 6.85;
const GLYPH_6_61: f32 = 6.61;
const GLYPH_5_73: f32 = 5.73;
const GLYPH_6_55: f32 = 6.55;
const GLYPH_3_02: f32 = 3.02;
const GLYPH_3_79: f32 = 3.79;
const GLYPH_6_51: f32 = 6.51;
const GLYPH_10_7: f32 = 10.7;
const GLYPH_6_68: f32 = 6.68;
const GLYPH_4_69: f32 = 4.69;
const GLYPH_5_78: f32 = 5.78;
