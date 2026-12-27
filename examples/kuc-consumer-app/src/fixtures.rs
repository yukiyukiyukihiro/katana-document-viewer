use katana_ui_core::layout::{Column, Length, Row, ScrollArea, ScrollAxis, ScrollbarVisibility};
use katana_ui_core::render_model::{UiIconProps, UiSvgPaintPolicy};
use katana_ui_core::widget::atoms::{Button, Input, Text, TextArea};
use katana_ui_core::widget::molecules::{
    ChoiceItem, CloseableTab, CloseableTabGroup, CloseableTabStrip, ComboBox, SearchBox, SelectBox,
    SelectionList, Toolbar,
};

const NAV_WIDTH: u32 = 220;
const NAV_HEIGHT: u32 = 480;
const CONTENT_HEIGHT: u32 = 960;
const PANEL_GAP: f32 = 8.0;
const CONTROL_GAP: f32 = 6.0;

const SEARCH_SVG: &str =
    "<svg viewBox=\"0 0 16 16\"><circle cx=\"7\" cy=\"7\" r=\"4\"/><path d=\"M10 10l4 4\"/></svg>";
const CLOSE_SVG: &str = "<svg viewBox=\"0 0 16 16\"><path d=\"M4 4l8 8M12 4l-8 8\"/></svg>";
const DOC_SVG: &str = "<svg viewBox=\"0 0 16 16\"><path d=\"M4 2h7l2 2v10H4z\"/></svg>";

pub(super) struct ConsumerFixtures;
impl ConsumerFixtures {
    pub(super) fn search_input() -> Input {
        Input::new("Search")
            .placeholder("Search files")
            .leading_icon_slot("Search icon", search_icon())
            .trailing_svg_icon_button("Clear", CLOSE_SVG, "consumer.search.clear")
    }

    pub(super) fn quick_search_box() -> SearchBox {
        SearchBox::new("Quick search")
            .placeholder("Search symbols")
            .value("main")
            .clear_action("Clear")
            .submit_on_enter(true)
    }

    pub(super) fn workspace_select() -> SelectBox {
        SelectBox::new("Workspace")
            .placeholder("Workspace")
            .item(ChoiceItem::new("source", "Source"))
            .item(ChoiceItem::new("tests", "Tests"))
            .item(ChoiceItem::new("docs", "Docs"))
            .selected_index(0)
    }

    pub(super) fn symbol_combo() -> ComboBox {
        ComboBox::new("Symbol")
            .placeholder("Symbol")
            .item(ChoiceItem::new("main", "main"))
            .item(ChoiceItem::new("render", "render"))
            .item(ChoiceItem::new("tests", "tests"))
            .input_value("ma")
            .free_input(true)
    }

    pub(super) fn notes_area() -> TextArea {
        TextArea::new("Notes")
            .placeholder("Write notes")
            .value("first line")
            .resize_enabled(true)
            .vertical_scroll_enabled(true)
            .vertical_scrollbar_visible(true)
    }

    pub(super) fn workspace_tabs() -> CloseableTabStrip {
        CloseableTabStrip::new("Documents")
            .group(CloseableTabGroup::new("source", "Source"))
            .tab(
                CloseableTab::new("home", "Home")
                    .pinned(true)
                    .svg_icon(Self::doc_icon()),
            )
            .tab(
                CloseableTab::new("editor", "Editor")
                    .group_id("source")
                    .svg_icon(Self::doc_icon()),
            )
            .active_tab_id("editor")
    }

    pub(super) fn navigation_list() -> SelectionList {
        SelectionList::new("Navigation")
            .item(ChoiceItem::new("home", "Home"))
            .item(ChoiceItem::new("editor", "Editor"))
            .item(ChoiceItem::new("settings", "Settings"))
            .selected_index(0)
    }

    pub(super) fn navigation_scroll() -> ScrollArea {
        ScrollArea::new()
            .axis(ScrollAxis::Vertical)
            .viewport(NAV_WIDTH, NAV_HEIGHT)
            .content_extent(NAV_WIDTH, CONTENT_HEIGHT)
            .scrollbar_visibility(ScrollbarVisibility::Auto)
    }

    pub(super) fn main_panel(
        tabs: CloseableTabStrip,
        search: Input,
        quick_search: SearchBox,
        workspace_select: SelectBox,
        symbol_combo: ComboBox,
        notes: TextArea,
    ) -> Column {
        Column::new()
            .gap(Length::px(PANEL_GAP))
            .child(tabs)
            .child(
                Toolbar::new("Document toolbar")
                    .child(search)
                    .child(quick_search)
                    .child(workspace_select)
                    .child(symbol_combo)
                    .child(Button::new("Run"))
                    .child(Button::new("Save")),
            )
            .child(
                Row::new()
                    .gap(Length::px(CONTROL_GAP))
                    .child(Text::new("Status: ready")),
            )
            .child(notes)
    }

    pub(super) fn doc_icon() -> UiIconProps {
        UiIconProps::new(DOC_SVG)
            .role("document")
            .paint_policy(UiSvgPaintPolicy::CurrentColor)
    }
}
fn search_icon() -> UiIconProps {
    UiIconProps::new(SEARCH_SVG)
        .role("search")
        .paint_policy(UiSvgPaintPolicy::CurrentColor)
}
