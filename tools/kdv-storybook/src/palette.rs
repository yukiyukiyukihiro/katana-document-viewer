const DARK_BACKGROUND: u32 = 0x1e1e1e;
const LIGHT_BACKGROUND: u32 = 0xf7f7f7;
const DARK_SIDEBAR: u32 = 0x191919;
const WHITE: u32 = 0xffffff;
const DARK_HEADER: u32 = 0x202020;
const LIGHT_HEADER: u32 = 0xececec;
const DARK_TEXT: u32 = 0xe7e7e7;
const LIGHT_TEXT: u32 = 0x202020;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorybookPalette {
    dark: bool,
}

impl StorybookPalette {
    pub fn new(dark: bool) -> Self {
        Self { dark }
    }

    pub fn background(self) -> u32 {
        self.pick(DARK_BACKGROUND, LIGHT_BACKGROUND)
    }

    pub fn sidebar_background(self) -> u32 {
        self.pick(DARK_SIDEBAR, WHITE)
    }

    pub fn header(self) -> u32 {
        self.pick(DARK_HEADER, LIGHT_HEADER)
    }

    pub fn preview_background(self) -> u32 {
        self.pick(DARK_BACKGROUND, WHITE)
    }

    pub fn text(self) -> u32 {
        self.pick(DARK_TEXT, LIGHT_TEXT)
    }

    fn pick(self, dark: u32, light: u32) -> u32 {
        if self.dark { dark } else { light }
    }
}
