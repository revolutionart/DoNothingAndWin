//! The one look and behavior of everything that pops up: dropdown lists, "..." menus,
//! right-click menus and submenus. Pages supply rows; they never set frames or colors.
use super::*;

/// A menu opened by clicking `button`.
pub(super) fn button<'a>(theme: &Theme, button: &Response) -> Menu<'a> {
    Menu {
        popup: Popup::menu(button),
        theme: theme.clone(),
    }
}
/// A menu opened by right-clicking `target`.
pub(super) fn context<'a>(theme: &Theme, target: &Response) -> Menu<'a> {
    Menu {
        popup: Popup::context_menu(target),
        theme: theme.clone(),
    }
}
/// A row that opens another menu beside it. Call it inside a menu, whose look it inherits.
pub(super) fn submenu(ui: &mut Ui, label: &str, rows: impl FnOnce(&mut Ui)) {
    let style = ui.style().clone();
    ui.menu_button(label, |ui| {
        ui.set_style(style);
        rows(ui);
    });
}

pub(super) struct Menu<'a> {
    popup: Popup<'a>,
    theme: Theme,
}
impl<'a> Menu<'a> {
    pub(super) fn id(mut self, id: Id) -> Self {
        self.popup = self.popup.id(id);
        self
    }
    pub(super) fn open(mut self, open: bool) -> Self {
        self.popup = self.popup.open(open);
        self
    }
    pub(super) fn anchor(mut self, rect: Rect, align: RectAlign) -> Self {
        self.popup = self.popup.anchor(rect).align(align);
        self
    }
    pub(super) fn width(mut self, width: f32) -> Self {
        self.popup = self.popup.width(width);
        self
    }
    pub(super) fn show<R>(self, rows: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let theme = self.theme;
        let mut look = Style::default();
        style(&mut look, &theme);
        self.popup
            .frame(Frame::popup(&look))
            .show(|ui| {
                style(ui.style_mut(), &theme);
                rows(ui)
            })
            .map(|shown| shown.inner)
    }
}

/// Colors and spacing of a popup and its rows, on pages and in dialogs alike.
pub(super) fn style(style: &mut Style, theme: &Theme) {
    let theme = &theme.dialog_theme();
    style.override_font_id = Some(FontId::proportional(COMPACT_BUTTON_FONT_SIZE));
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.button_padding = vec2(buttons::HORIZONTAL_PADDING, 5.);
    style.spacing.item_spacing = vec2(8., 4.);
    style.spacing.interact_size.y = 32.;
    style.visuals = theme.visuals();
    style.visuals.button_frame = true;
    style.visuals.window_fill = color(theme.card);
    style.visuals.window_stroke = Stroke::NONE;
    let widgets = &mut style.visuals.widgets;
    // Only the selected row is blue. A hovered row is the gray of a button.
    let hover = theme.control();
    for (widget, fill) in [
        (&mut widgets.inactive, Color32::TRANSPARENT),
        (&mut widgets.hovered, color(hover)),
        (&mut widgets.active, color(pressed_fill(hover))),
        (&mut widgets.open, color(hover)),
    ] {
        widget.weak_bg_fill = fill;
        widget.bg_fill = fill;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popups_have_no_border_and_rows_hover_gray() {
        for theme in [Theme::dark(), Theme::light(), Theme::dark().dialog_theme()] {
            let mut look = Style::default();
            style(&mut look, &theme);
            assert_eq!(Frame::popup(&look).stroke, Stroke::NONE);
            assert_eq!(Frame::menu(&look).stroke, Stroke::NONE);
            let hover = look.visuals.widgets.hovered.weak_bg_fill;
            assert_eq!(hover, color(theme.dialog_theme().control()));
            assert_ne!(hover, look.visuals.window_fill);
            assert_ne!(hover, color(theme.accent));
            assert_eq!(look.visuals.widgets.open.weak_bg_fill, hover);
        }
    }

    /// Building one of these anywhere else is how menus and fields end up looking different.
    #[test]
    fn pages_use_the_shared_menus_dropdowns_and_fields() {
        fn check(folder: &Path, problems: &mut Vec<String>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    check(&path, problems);
                    continue;
                }
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                for (raw, owner, shared) in [
                    ("Popup::menu(", "menu.rs", "menu::button"),
                    ("Popup::context_menu(", "menu.rs", "menu::context"),
                    (".menu_button(", "menu.rs", "menu::submenu"),
                    ("egui::ComboBox", "", "AppComboBox"),
                    ("TextEdit::", "field.rs", "field::text or field::search"),
                    ("DragValue::", "", "field::number"),
                ] {
                    if name != owner && name != "menu.rs" && text.contains(raw) {
                        problems.push(format!("{}: use {shared}, not {raw}", path.display()));
                    }
                }
            }
        }
        let mut problems = vec![];
        check(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut problems,
        );
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }
}
