use super::*;
use egui::scroll_area::ScrollAreaOutput;

pub(super) const WIDTH: f32 = 10.;
pub(super) const MIN_THUMB: f32 = 40.;
pub(super) const MARGIN: f32 = 2.;
pub(super) const GRID_MARGIN: f32 = 10.;
pub(super) const GRID_ALLOCATED_WIDTH: f32 = WIDTH + MARGIN + GRID_MARGIN;

/// One scrollbar treatment for pages, nested lists and dialogs. Content retains
/// its own visuals, so scrollbar hover colors never leak into buttons or labels.
pub(super) struct AppScrollArea {
    area: egui::ScrollArea,
    theme: Theme,
    inner_margin: f32,
}
impl AppScrollArea {
    pub fn vertical(theme: &Theme) -> Self {
        Self {
            area: egui::ScrollArea::vertical(),
            inner_margin: MARGIN,
            theme: theme.clone(),
        }
    }
    pub fn horizontal(theme: &Theme) -> Self {
        Self {
            area: egui::ScrollArea::horizontal(),
            inner_margin: MARGIN,
            theme: theme.clone(),
        }
    }
    pub fn inner_margin(mut self, margin: f32) -> Self {
        self.inner_margin = margin;
        self
    }
    pub fn id_salt(mut self, id: impl std::hash::Hash) -> Self {
        self.area = self.area.id_salt(id);
        self
    }
    pub fn max_height(mut self, height: f32) -> Self {
        self.area = self.area.max_height(height);
        self
    }
    pub fn auto_shrink(mut self, shrink: [bool; 2]) -> Self {
        self.area = self.area.auto_shrink(shrink);
        self
    }
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
        ui.scope(|ui| {
            let content = ui.visuals().clone();
            apply(ui, &self.theme);
            ui.spacing_mut().scroll.bar_inner_margin = self.inner_margin;
            self.area.show(ui, |ui| {
                *ui.visuals_mut() = content;
                body(ui)
            })
        })
        .inner
    }
    pub fn show_rows<R>(
        self,
        ui: &mut Ui,
        height: f32,
        count: usize,
        body: impl FnOnce(&mut Ui, std::ops::Range<usize>) -> R,
    ) -> ScrollAreaOutput<R> {
        ui.scope(|ui| {
            let content = ui.visuals().clone();
            apply(ui, &self.theme);
            ui.spacing_mut().scroll.bar_inner_margin = self.inner_margin;
            self.area.show_rows(ui, height, count, |ui, range| {
                *ui.visuals_mut() = content;
                body(ui, range)
            })
        })
        .inner
    }
}
fn apply(ui: &mut Ui, theme: &Theme) {
    apply_style(ui.style_mut(), theme);
}
fn apply_style(style: &mut egui::Style, theme: &Theme) {
    let scroll = &mut style.spacing.scroll;
    scroll.floating = false;
    scroll.foreground_color = false;
    scroll.bar_width = WIDTH;
    scroll.handle_min_length = MIN_THUMB;
    scroll.bar_inner_margin = MARGIN;
    scroll.bar_outer_margin = MARGIN;
    let visuals = &mut style.visuals;
    visuals.extreme_bg_color = color(theme.card);
    visuals.widgets.inactive.bg_fill = color(theme.muted);
    visuals.widgets.hovered.bg_fill = color(theme.text);
    visuals.widgets.active.bg_fill = color(theme.text);
    if let Some(dialog) = theme.dialog_colors() {
        visuals.extreme_bg_color = color(dialog.panel);
        visuals.widgets.inactive.bg_fill = color(dialog.outline);
        visuals.widgets.hovered.bg_fill = color(dialog.muted);
        visuals.widgets.active.bg_fill = color(dialog.muted);
    }
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
    ] {
        widget.corner_radius = CornerRadius::same(4);
    }
}

/// The dropdown of the launcher: an outlined pill that opens a shared menu.
pub(super) struct AppComboBox {
    selected_text: WidgetText,
    theme: Theme,
    width: f32,
    truncate: bool,
    id_salt: Id,
    preview_open: bool,
}
impl AppComboBox {
    pub fn new(theme: &Theme, id: impl std::hash::Hash) -> Self {
        Self {
            selected_text: WidgetText::default(),
            theme: theme.clone(),
            width: 100.,
            truncate: false,
            id_salt: Id::new(&id),
            preview_open: false,
        }
    }
    /// The least width. A longer label makes the dropdown wider.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// The exact width. A longer label is cut off.
    pub fn bounded_width(mut self, width: f32) -> Self {
        self.width = width;
        self.truncate = true;
        self
    }
    pub fn preview_open(mut self, open: bool) -> Self {
        self.preview_open = open;
        self
    }
    pub fn selected_text(mut self, text: impl Into<WidgetText>) -> Self {
        self.selected_text = text.into();
        self
    }
    pub fn show_ui<R>(
        self,
        ui: &mut Ui,
        rows: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>> {
        const ARROW: Vec2 = vec2(10., 6.);
        const GAP: f32 = 10.;
        let theme = self.theme;
        let chrome = 2. * buttons::HORIZONTAL_PADDING + GAP + ARROW.x;
        let name = self.selected_text.text().to_owned();
        // The label keeps its size whatever font the page or dialog around it uses.
        let mut style = ui.style().as_ref().clone();
        style.override_font_id = Some(FontId::proportional(COMPACT_BUTTON_FONT_SIZE));
        let label = self.selected_text.into_galley_impl(
            ui.ctx(),
            &style,
            if self.truncate {
                egui::text::TextWrapping::truncate_at_width((self.width - chrome).max(40.))
            } else {
                egui::text::TextWrapping::no_max_width()
            },
            FontId::proportional(COMPACT_BUTTON_FONT_SIZE).into(),
            Align::Center,
        );
        let label = buttons::centered_galley(ui, label);
        let id = ui.make_persistent_id(self.id_salt);
        let (_, rect) = ui.allocate_space(vec2(
            self.width.max(label.size().x + chrome),
            COMPACT_BUTTON_HEIGHT,
        ));
        let response = ui
            .interact(rect, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| {
            let mut info = WidgetInfo::new(WidgetType::ComboBox);
            info.enabled = ui.is_enabled();
            info.current_text_value = Some(name.clone());
            info
        });
        let popup = Popup::default_response_id(&response);
        if self.preview_open {
            Popup::open_id(ui.ctx(), popup);
        }
        let state = if Popup::is_id_open(ui.ctx(), popup) {
            buttons::ButtonState::Hover
        } else {
            buttons::state(&response)
        };
        let (fill, outline) = field::pill_colors(&theme, state);
        ui.painter().rect(
            rect,
            rect.height() / 2.,
            fill,
            Stroke::new(
                1.,
                color(if response.has_focus() {
                    theme.accent
                } else {
                    outline
                }),
            ),
            StrokeKind::Inside,
        );
        let left = rect.left() + buttons::HORIZONTAL_PADDING;
        ui.painter().galley(
            pos2(left, rect.center().y - label.size().y / 2.),
            label,
            color(theme.text),
        );
        let arrow = Rect::from_center_size(
            pos2(
                rect.right() - buttons::HORIZONTAL_PADDING - ARROW.x / 2.,
                rect.center().y,
            ),
            ARROW,
        );
        ui.painter().add(Shape::convex_polygon(
            vec![arrow.left_top(), arrow.right_top(), arrow.center_bottom()],
            color(theme.text),
            Stroke::NONE,
        ));
        let height = (ui.ctx().content_rect().height() / 2.).min(320.);
        let inner = menu::button(&theme, &response)
            .width(rect.width())
            .show(|ui| {
                ui.set_min_width(ui.available_width());
                let mut list = AppScrollArea::vertical(&theme.dialog_theme()).max_height(height);
                // A popup remembers its size. Without this, a list that gains rows would keep
                // its old height and scroll instead of growing.
                list.area = list.area.min_scrolled_height(height);
                list.show(ui, |ui| {
                    ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
                    rows(ui)
                })
                .inner
            });
        InnerResponse { inner, response }
    }
}

pub(super) fn thumb_length(track: f32, visible: f32, content: f32) -> f32 {
    (track * visible / content.max(1.))
        .max(MIN_THUMB)
        .min(track)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_cache_paths_truncate_inside_compact_dropdown_bounds() {
        for theme in [Theme::dark(), Theme::light()] {
            let ctx = Context::default();
            theme.apply(&ctx);
            let mut rect = Rect::NOTHING;
            let path = format!("F:/Studio/{}/Vault Cache", "Long shared folder/".repeat(12));
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.style_mut().override_font_id = Some(FontId::proportional(22.));
                    rect = AppComboBox::new(&theme, "long-cache")
                        .bounded_width(240.)
                        .selected_text(&path)
                        .show_ui(ui, |_| {})
                        .response
                        .rect;
                });
            });
            assert!(rect.width() <= 242. && rect.height() == COMPACT_BUTTON_HEIGHT);
            let text = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Text(t) if t.galley.text() == path => Some(t),
                    _ => None,
                })
                .unwrap();
            assert!(text.galley.elided);
            assert!(text.pos.x + text.galley.size().x < rect.right() - 16.);
        }
    }
    #[test]
    fn dropdowns_keep_launcher_colors_when_windows_uses_the_other_theme() {
        for theme in [Theme::dark(), Theme::light()] {
            let ctx = Context::default();
            theme.apply(&ctx);
            for system_theme in [egui::Theme::Light, egui::Theme::Dark] {
                let mut bounds = Rect::NOTHING;
                let output = ctx.run(
                    RawInput {
                        system_theme: Some(system_theme),
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().show(ctx, |ui| {
                            bounds = AppComboBox::new(&theme, "project-filter-colors")
                                .selected_text("All versions")
                                .show_ui(ui, |_| {})
                                .response
                                .rect;
                        });
                    },
                );
                let outline = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        Shape::Rect(rect) if rect.rect == bounds => Some(rect.stroke.color),
                        _ => None,
                    })
                    .expect("dropdown outline rendered");
                assert_eq!(
                    outline,
                    color(field::pill_outline(&theme)),
                    "launcher {} on Windows {system_theme:?}",
                    theme.name
                );
            }
        }
    }
    #[test]
    fn dropdown_buttons_keep_compact_metrics_in_larger_layouts() {
        for scale in [1., 1.25, 1.5] {
            for height in [32., 40., 48.] {
                let ctx = buttons::tests::context();
                let mut bounds = Rect::NOTHING;
                let output = ctx.run(RawInput::default(), |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        ui.style_mut().override_font_id = Some(FontId::proportional(14. * scale));
                        ui.spacing_mut().button_padding = vec2(10., 5.) * scale;
                        ui.spacing_mut().interact_size.y = height * scale;
                        let canvas = Canvas {
                            origin: Pos2::ZERO,
                            width: 600.,
                            height: 400.,
                            sx: scale,
                            sy: scale,
                            theme: Theme::dark(),
                        };
                        canvas.button(
                            ui,
                            "neighbor-button",
                            button_slot([300., 10., 180., height]),
                            "Manage categories",
                            None,
                            false,
                        );
                        bounds = AppComboBox::new(&Theme::dark(), "alignment-test")
                            .width(200. * scale)
                            .selected_text("Recently opened")
                            .show_ui(ui, |_| {})
                            .response
                            .rect;
                        assert_eq!(ui.spacing().button_padding, vec2(10., 5.) * scale);
                    });
                });
                assert_eq!(bounds.height(), COMPACT_BUTTON_HEIGHT);
                let text_center = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        Shape::Text(text) if text.galley.text() == "Recently opened" => {
                            Some(text.pos.y + text.galley.size().y / 2.)
                        }
                        _ => None,
                    })
                    .expect("dropdown label rendered");
                let button_text_center = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        Shape::Text(text) if text.galley.text() == "Manage categories" => {
                            Some(text.pos.y + text.galley.size().y / 2.)
                        }
                        _ => None,
                    })
                    .expect("neighbor button label rendered");
                let button_center = (10. + height / 2.) * scale;
                assert!(
                    ((button_text_center - button_center) - (text_center - bounds.center().y))
                        .abs()
                        <= 1.,
                    "buttons and dropdowns must use the same vertical text alignment"
                );
                assert!(
                    (text_center - bounds.center().y).abs() <= 1.,
                    "label center {text_center} must match button center {} at scale {scale}",
                    bounds.center().y
                );
            }
        }
    }
    #[test]
    fn open_lists_grow_when_rows_are_added() {
        let ctx = buttons::tests::context();
        let mut lowest_visible = true;
        for frame in 0..12 {
            let rows = if frame < 6 { 2 } else { 7 };
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600., 800.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        AppComboBox::new(&Theme::dark(), "growing")
                            .width(200.)
                            .preview_open(true)
                            .show_ui(ui, |ui| {
                                for row in 0..rows {
                                    let _ = buttons::selectable(ui, false, format!("Row {row}"));
                                }
                            });
                    });
                },
            );
            let last = format!("Row {}", rows - 1);
            lowest_visible = output.shapes.iter().any(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.text() == last => {
                    shape.clip_rect.contains(t.pos + t.galley.size())
                }
                _ => false,
            });
        }
        assert!(lowest_visible, "the list kept its old height");
    }
    #[test]
    fn dropdown_thumb_keeps_width_and_theme_colors_on_hover_and_drag() {
        for theme in [Theme::dark(), Theme::light()] {
            let ctx = Context::default();
            ctx.set_visuals(theme.visuals());
            ctx.style_mut(|s| s.animation_time = 0.);
            let mut thumb = None;
            for frame in 0..6 {
                let mut input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600., 400.))),
                    ..Default::default()
                };
                if frame >= 3 {
                    let rect: Rect = thumb.expect("popup thumb visible before hover");
                    input.events.push(Event::PointerMoved(rect.center()));
                    if frame == 4 {
                        input.events.push(Event::PointerButton {
                            pos: rect.center(),
                            button: PointerButton::Primary,
                            pressed: true,
                            modifiers: Modifiers::NONE,
                        });
                    }
                }
                let output = ctx.run(input, |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        let response = AppComboBox::new(&theme, "test-scroll-combo")
                            .width(160.)
                            .selected_text("Engine")
                            .show_ui(ui, |ui| {
                                assert_eq!(
                                    ui.visuals().widgets.hovered.fg_stroke.color,
                                    color(theme.dialog_theme().text)
                                );
                                for row in 0..200 {
                                    let _ = ui.selectable_label(false, format!("Engine {row}"));
                                }
                            })
                            .response;
                        if frame == 0 {
                            egui::Popup::open_id(ctx, response.id.with("popup"));
                        }
                    });
                });
                let (rest, hover) = theme
                    .dialog_theme()
                    .dialog_colors()
                    .map_or((theme.muted, theme.text), |d| (d.outline, d.muted));
                let expected = color(if frame >= 3 { hover } else { rest });
                let found = output.shapes.iter().find_map(|s| match &s.shape {
                    Shape::Rect(r)
                        if r.fill == expected
                            && (r.rect.width() - WIDTH).abs() < 0.1
                            && (r.rect.height() - MIN_THUMB).abs() < 0.1 =>
                    {
                        Some(r.rect)
                    }
                    _ => None,
                });
                if frame >= 2 {
                    assert!(
                        found.is_some(),
                        "stable 10px/40px themed thumb in frame {frame}"
                    );
                }
                if found.is_some() {
                    thumb = found;
                }
            }
        }
    }
    #[test]
    fn ten_thousand_rows_remain_grabbable_without_changing_content_visuals() {
        let ctx = Context::default();
        let theme = Theme::dark();
        ctx.set_visuals(theme.visuals());
        ctx.style_mut(|s| s.animation_time = 0.);
        let mut found_thumb = false;
        for _ in 0..2 {
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600., 400.))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        let original = ui.visuals().widgets.hovered.fg_stroke.color;
                        let mut area = AppScrollArea::vertical(&theme);
                        area.area = area.area.scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                        );
                        area.show_rows(ui, 32., 10_000, |ui, range| {
                            assert_eq!(ui.visuals().widgets.hovered.fg_stroke.color, original);
                            assert!(range.len() < 30, "large lists must stay virtualized");
                            for row in range {
                                ui.label(format!("Item {row}"));
                            }
                        });
                        assert_eq!(ui.visuals().widgets.hovered.fg_stroke.color, original);
                    });
                },
            );
            found_thumb |= output.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::epaint::Shape::Rect(r) if r.fill == color(theme.muted) && (r.rect.width()-WIDTH).abs()<0.1 && (r.rect.height()-MIN_THUMB).abs()<0.1)
            });
        }
        assert!(
            found_thumb,
            "10,000-item scrollbar should render a 40px thumb"
        );
        assert_eq!(thumb_length(400., 400., 10_000. * 32.), MIN_THUMB);
        assert_eq!(thumb_length(25., 25., 10_000.), 25.);
    }
}
