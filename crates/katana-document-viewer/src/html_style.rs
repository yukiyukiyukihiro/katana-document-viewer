#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct HtmlStyleProperties {
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) underline: bool,
    pub(crate) strikethrough: bool,
    pub(crate) highlight: bool,
    pub(crate) inline_code: bool,
    pub(crate) color_rgba: Option<colors::Rgba>,
    pub(crate) bold_override: Option<bool>,
    pub(crate) italic_override: Option<bool>,
    pub(crate) underline_override: Option<bool>,
    pub(crate) strikethrough_override: Option<bool>,
}

pub(crate) struct HtmlStyle;

impl HtmlStyle {
    pub(crate) fn image_width(value: String) -> Option<u32> {
        match value.parse() {
            Ok(width) => Some(width),
            Err(error) => {
                tracing::debug!(%error,"invalid HTML image width");
                None
            }
        }
    }

    pub(crate) fn is_block_element(name: &str) -> bool {
        tags::is_block_element(name)
    }
}

impl HtmlStyleProperties {
    pub(crate) fn from_fragment(fragment: &str) -> Self {
        let mut properties = Self::from_tag_names(fragment);
        for style in attributes::style_values(fragment) {
            properties.apply_declarations(&style);
        }
        properties
    }

    fn from_tag_names(fragment: &str) -> Self {
        let lower = fragment.to_ascii_lowercase();
        Self {
            bold: tags::contains_opening_tag(&lower, "strong")
                || tags::contains_opening_tag(&lower, "b"),
            italic: tags::contains_opening_tag(&lower, "em")
                || tags::contains_opening_tag(&lower, "i"),
            underline: tags::contains_opening_tag(&lower, "u"),
            strikethrough: tags::contains_opening_tag(&lower, "s")
                || tags::contains_opening_tag(&lower, "del"),
            highlight: tags::contains_opening_tag(&lower, "mark"),
            inline_code: tags::contains_opening_tag(&lower, "code"),
            color_rgba: None,
            bold_override: None,
            italic_override: None,
            underline_override: None,
            strikethrough_override: None,
        }
    }

    fn apply_declarations(&mut self, declarations: &str) {
        for declaration in declarations.split(';') {
            let Some((name, value)) = declaration.split_once(':') else {
                continue;
            };
            self.apply_declaration(name.trim(), value.trim());
        }
    }

    fn apply_declaration(&mut self, name: &str, value: &str) {
        let name = name.to_ascii_lowercase();
        let value = value.to_ascii_lowercase();
        match name.as_str() {
            "color" => self.color_rgba = colors::parse_color(&value),
            "font-weight" if font_weight_is_valid(&value) => {
                self.bold_override = Some(font_weight_is_bold(&value));
            }
            "font-style" if value == "italic" => {
                self.italic = true;
                self.italic_override = Some(true);
            }
            "font-style" if value == "normal" => self.italic_override = Some(false),
            "text-decoration" => {
                self.underline_override = Some(value.contains("underline"));
                self.strikethrough_override = Some(value.contains("line-through"));
            }
            "background" | "background-color" if value != "transparent" => self.highlight = true,
            "font-family" if value.contains("monospace") => self.inline_code = true,
            _ => {}
        }
    }
}

fn font_weight_is_bold(value: &str) -> bool {
    if value == "bold" {
        return true;
    }
    value
        .parse::<u16>()
        .is_ok_and(|weight| weight >= colors::BOLD_FONT_WEIGHT_THRESHOLD)
}

fn font_weight_is_valid(value: &str) -> bool {
    value == "normal" || value == "bold" || value.parse::<u16>().is_ok()
}

#[path = "html_style_attributes.rs"]
mod attributes;
#[path = "html_style_colors.rs"]
mod colors;
#[path = "html_style_tags.rs"]
mod tags;
#[cfg(test)]
#[path = "html_style_tests.rs"]
mod tests;
