//! The bar at the top of Projects, Library and Storage. It is filled like a card and holds what
//! the page shows on the left and its filters on the right, with the tabs below it.
use super::*;

/// Space around the controls in the bar.
pub(super) const PADDING: Vec2 = vec2(16., 10.);
/// Space between the controls at the right.
pub(super) const CONTROL_GAP: f32 = 8.;
const SEARCH_WIDTH: [f32; 2] = [140., 258.];

/// Height of the bar. `wrap` adds a second row of controls.
pub(super) fn height(wrap: bool) -> f32 {
    let second = if wrap {
        FILTER_ROW_HEIGHT + FILTER_ROW_GAP
    } else {
        0.
    };
    FILTER_ROW_HEIGHT + second + 2. * PADDING.y
}

pub(super) struct PageBar {
    pub left: Ui,
    pub right: Ui,
    /// The search field takes the space the other controls leave.
    pub search_width: f32,
}

/// Paints the bar at the cursor and moves the cursor below it. `left` is the width of what goes
/// at the left, and `controls` that of everything at the right except the search field, gaps
/// included. The right side moves to a second row when both do not fit.
pub(super) fn show(ui: &mut Ui, theme: &Theme, left: f32, controls: f32) -> PageBar {
    let outer = ui.available_rect_before_wrap();
    let inner = outer.width() - 2. * PADDING.x;
    let free = inner - left - PADDING.x - controls;
    let wrap = free < SEARCH_WIDTH[0];
    let available = if wrap { inner - controls } else { free };
    let search_width = available.clamp(SEARCH_WIDTH[0], SEARCH_WIDTH[1]);
    let bar = Rect::from_min_size(outer.min, vec2(outer.width(), height(wrap)));
    paint_card(ui, theme, bar, CARD_RADIUS, false, false);
    let first = Rect::from_min_size(bar.min + PADDING, vec2(inner, FILTER_ROW_HEIGHT));
    let mut second = first;
    if wrap {
        second = first.translate(vec2(0., FILTER_ROW_HEIGHT + FILTER_ROW_GAP));
    }
    second.min.x = second.max.x - search_width - controls;
    let row = |ui: &mut Ui, rect, gap| {
        let layout = Layout::left_to_right(Align::Center);
        let mut ui = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
        buttons::compact_style(&mut ui);
        ui.spacing_mut().item_spacing = vec2(gap, CONTROL_GAP);
        ui
    };
    let (left, right) = (row(ui, first, 12.), row(ui, second, CONTROL_GAP));
    // The tabs start at the same height on every page, whatever spacing the page uses.
    let spacing = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, FILTER_ROW_GAP);
    ui.advance_cursor_after_rect(bar);
    ui.spacing_mut().item_spacing.y = spacing;
    PageBar {
        left,
        right,
        search_width,
    }
}

/// The title of a bar, with its capitals centered like the labels of the controls next to it.
pub(super) fn title(ui: &Ui, theme: &Theme, text: String) -> std::sync::Arc<egui::Galley> {
    let font = FontId::new(23., FontFamily::Name("semibold".into()));
    let galley = ui.painter().layout_no_wrap(text, font, color(theme.text));
    buttons::centered_galley(ui, galley)
}
/// A short muted remark in the bar, on the same line as the title.
pub(super) fn note(ui: &Ui, theme: &Theme, text: &str) -> std::sync::Arc<egui::Galley> {
    let font = FontId::proportional(COMPACT_BUTTON_FONT_SIZE);
    let tint = color(theme.muted);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, tint);
    buttons::centered_galley(ui, galley)
}
/// Adds a `title` or `note` to the bar.
pub(super) fn add_text(ui: &mut Ui, title: std::sync::Arc<egui::Galley>) -> Response {
    let size = vec2(title.size().x, COMPACT_BUTTON_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let origin = pos2(rect.left(), rect.center().y - title.size().y / 2.);
    ui.painter().galley(origin, title, Color32::PLACEHOLDER);
    response
}
