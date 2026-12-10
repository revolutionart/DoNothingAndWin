//! The outlined pill shared by tabs, filters, dropdowns and text fields. Solid rectangles
//! are actions, so the two are easy to tell apart.
//!
//! Every text field is drawn by `TextField`, which fixes its height, font and centering.
//! Callers choose only the width, hint and length limit.
use super::*;
use std::sync::Arc;

/// Fill and outline of an unselected pill. Hovering fills it with the gray of its outline.
pub(super) fn pill_colors(theme: &Theme, state: buttons::ButtonState) -> (Color32, [u8; 3]) {
    let gray = state.fill_with(theme.control(), theme.control());
    match state {
        buttons::ButtonState::Default => (Color32::TRANSPARENT, pill_outline(theme)),
        _ => (color(gray), gray),
    }
}
/// The button gray, or the stronger border color where that gray is too faint for a line.
pub(super) fn pill_outline(theme: &Theme) -> [u8; 3] {
    if theme.dark {
        theme.control()
    } else {
        theme.border
    }
}

/// A one-line text field.
pub(super) fn text<'a>(theme: &'a Theme, value: &'a mut String, width: f32) -> TextField<'a> {
    TextField {
        theme,
        value,
        width,
        hint: "",
        limit: usize::MAX,
        search: false,
    }
}
/// A text field with a search icon and a button that clears it.
pub(super) fn search(
    ui: &mut Ui,
    value: &mut String,
    hint: &str,
    width: f32,
    theme: &Theme,
) -> Response {
    ui.add(TextField {
        search: true,
        ..text(theme, value, width).hint(hint)
    })
}
/// A text field for a number. The value changes when the field is left or Enter is pressed.
pub(super) fn number<N: egui::emath::Numeric>(
    ui: &mut Ui,
    theme: &Theme,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
) -> Response {
    let id = ui.next_auto_id().with("number");
    let typed = ui.data(|data| data.get_temp::<String>(id));
    let mut entry = typed.unwrap_or_else(|| value.to_f64().to_string());
    let mut response = ui.add(text(theme, &mut entry, 80.).limit(8));
    if response.has_focus() {
        ui.data_mut(|data| data.insert_temp(id, entry));
        return response;
    }
    ui.data_mut(|data| data.remove::<String>(id));
    if response.lost_focus()
        && let Ok(number) = entry.trim().replace(',', ".").parse::<f64>()
        && number.is_finite()
    {
        let number = number.clamp(range.start().to_f64(), range.end().to_f64());
        *value = N::from_f64(if N::INTEGRAL { number.round() } else { number });
        response.mark_changed();
    }
    response
}

pub(super) struct TextField<'a> {
    theme: &'a Theme,
    value: &'a mut String,
    width: f32,
    hint: &'a str,
    limit: usize,
    search: bool,
}
impl<'a> TextField<'a> {
    pub(super) fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }
    pub(super) fn limit(mut self, characters: usize) -> Self {
        self.limit = characters;
        self
    }
}
impl Widget for TextField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = self.theme;
        let (rect, slot) =
            ui.allocate_exact_size(vec2(self.width, COMPACT_BUTTON_HEIGHT), Sense::click());
        let rect = rect.round_to_pixels(ui.painter().pixels_per_point());
        let clearable = self.search && !self.value.is_empty();
        let left = if self.search { 34. } else { 16. };
        let right: f32 = if clearable { 32. } else { 14. };
        let font = FontId::proportional(COMPACT_BUTTON_FONT_SIZE);
        // The same centering as button labels, for the hint and for typed text.
        let line = |ui: &Ui, text: &str, tint: [u8; 3]| -> Arc<egui::Galley> {
            let galley = ui
                .painter()
                .layout_no_wrap(text.to_owned(), font.clone(), color(tint));
            buttons::centered_galley(ui, galley)
        };
        let hint = line(ui, self.hint, theme.muted);
        let mut layouter =
            |ui: &Ui, text: &dyn egui::TextBuffer, _width: f32| line(ui, text.as_str(), theme.text);
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
        let mut response = child.put(
            Rect::from_min_max(
                rect.min + vec2(left, 0.),
                rect.max - vec2(right.min(self.width - left), 0.),
            ),
            TextEdit::singleline(self.value)
                .id(slot.id.with("input"))
                .hint_text(hint)
                .font(font.clone())
                .layouter(&mut layouter)
                .char_limit(self.limit)
                .vertical_align(Align::Center)
                .margin(Vec2::ZERO)
                .frame(false),
        );
        // The rounded ends belong to the field too.
        if slot.on_hover_cursor(CursorIcon::Text).clicked() {
            response.request_focus();
        }
        ui.painter().rect_stroke(
            rect,
            rect.height() / 2.,
            Stroke::new(
                1.,
                color(if response.has_focus() {
                    theme.accent
                } else {
                    pill_outline(theme)
                }),
            ),
            StrokeKind::Inside,
        );
        if self.search {
            let icon =
                Rect::from_center_size(pos2(rect.left() + 20., rect.center().y), Vec2::splat(16.));
            downloads::draw_icon(ui, theme, Icon::Search, icon, theme.muted);
        }
        if clearable && clear_button(ui, theme, rect, response.id) {
            self.value.clear();
            response.mark_changed();
            response.request_focus();
        }
        response
    }
}
fn clear_button(ui: &mut Ui, theme: &Theme, field: Rect, id: Id) -> bool {
    let rect = Rect::from_center_size(
        pos2(field.right() - 16., field.center().y),
        Vec2::splat(26.),
    );
    let clear = ui
        .interact(rect, id.with("clear"), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Clear search");
    clear.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), "Clear search"));
    let center = rect.center();
    ui.painter().circle_filled(
        center,
        rect.height() / 2.,
        buttons::state(&clear).ghost(theme.control()),
    );
    for y in [-4., 4.] {
        ui.painter().line_segment(
            [center - vec2(4., y), center + vec2(4., y)],
            Stroke::new(1.5, color(theme.muted)),
        );
    }
    clear.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Distance from the middle of the capitals to the middle of the field, in points.
    fn off_center(shape: &egui::epaint::TextShape, field: Rect) -> f32 {
        let glyph = shape.galley.rows[0].glyphs[0];
        let top = shape.pos.y + shape.galley.rows[0].pos.y + glyph.pos.y + glyph.uv_rect.offset.y;
        top + glyph.uv_rect.size.y / 2. - field.center().y
    }

    #[test]
    fn every_field_has_one_height_and_centered_text_in_any_dialog() {
        for scale in [1., 1.25, 1.5, 2.] {
            for body in [14., 16., 20.] {
                for search_field in [false, true] {
                    for content in ["", "Hello", "Hgjpqy"] {
                        let ctx = buttons::tests::context();
                        ctx.set_pixels_per_point(scale);
                        let mut field = Rect::NOTHING;
                        let mut output = Default::default();
                        for _ in 0..2 {
                            output = ctx.run(RawInput::default(), |ctx| {
                                CentralPanel::default().show(ctx, |ui| {
                                    ui.style_mut().override_font_id =
                                        Some(FontId::proportional(body));
                                    ui.spacing_mut().interact_size.y = 48.;
                                    let top = ui.cursor().top();
                                    let mut value = content.to_owned();
                                    let theme = Theme::dark();
                                    let response = if search_field {
                                        search(ui, &mut value, "Hint", 200., &theme)
                                    } else {
                                        ui.add(text(&theme, &mut value, 200.).hint("Hint"))
                                    };
                                    field = response.rect;
                                    field.min.y = top;
                                    field.max.y = top + COMPACT_BUTTON_HEIGHT;
                                });
                            });
                        }
                        let shown = if content.is_empty() { "Hint" } else { content };
                        let label = output
                            .shapes
                            .iter()
                            .find_map(|shape| match &shape.shape {
                                Shape::Text(t) if t.galley.text() == shown => Some(t),
                                _ => None,
                            })
                            .expect("field text");
                        assert_eq!(label.galley.job.sections[0].format.font_id.size, 14.);
                        let off = off_center(label, field.round_to_pixels(scale));
                        assert!(off.abs() * scale <= 0.75, "{shown} at {scale}: {off}");
                    }
                }
            }
        }
    }

    #[test]
    fn numbers_apply_when_the_field_is_left_and_stay_in_range() {
        let ctx = buttons::tests::context();
        let mut minutes = 15_u64;
        let mut rect = Rect::NOTHING;
        for frame in 0..6 {
            let mut input = RawInput::default();
            match frame {
                1 | 2 => {
                    input.events.push(Event::PointerMoved(rect.center()));
                    input.events.push(Event::PointerButton {
                        pos: rect.center(),
                        button: PointerButton::Primary,
                        pressed: frame == 1,
                        modifiers: Modifiers::NONE,
                    });
                }
                3 => input.events.push(Event::Text("999".into())),
                4 => input.events.push(Event::Key {
                    key: Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }),
                _ => {}
            }
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    rect = number(ui, &Theme::dark(), &mut minutes, 5..=1440).rect;
                });
            });
            assert_eq!(minutes, if frame < 4 { 15 } else { 1440 }, "frame {frame}");
        }
    }
}
