use super::*;

// All action buttons share these metrics in both egui layouts and painted cards.
pub(super) const HORIZONTAL_PADDING: f32 = 14.;

/// Every button has three looks: its default fill, a lighter hover fill and a darker
/// pressed fill. Text and icons keep their default color in all three.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ButtonState {
    Default,
    Hover,
    Pressed,
}
pub(super) fn state(response: &Response) -> ButtonState {
    if !response.enabled() {
        ButtonState::Default
    } else if response.is_pointer_button_down_on() {
        ButtonState::Pressed
    } else if response.hovered() {
        ButtonState::Hover
    } else {
        ButtonState::Default
    }
}
impl ButtonState {
    pub(super) fn fill(self, base: [u8; 3]) -> [u8; 3] {
        self.fill_with(base, hover_fill(base))
    }
    /// For colors with their own hover color in the theme.
    pub(super) fn fill_with(self, base: [u8; 3], hover: [u8; 3]) -> [u8; 3] {
        match self {
            Self::Default => base,
            Self::Hover => hover,
            Self::Pressed => pressed_fill(base),
        }
    }
    /// For buttons that show no fill until hovered, such as icons and sidebar entries.
    pub(super) fn ghost(self, surface: [u8; 3]) -> Color32 {
        match self {
            Self::Default => Color32::TRANSPARENT,
            _ => color(self.fill(surface)),
        }
    }
}
/// Keyboard focus is an outline, so it cannot be mistaken for a hovered or pressed button.
fn focus_ring(ui: &Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(1.),
            BUTTON_RADIUS,
            Stroke::new(1.5, ui.visuals().selection.bg_fill),
            StrokeKind::Outside,
        );
    }
}

/// Shared update-action palette for Library and engine cards.
pub(super) fn update_colors(theme: &Theme, state: ButtonState) -> ([u8; 3], [u8; 3]) {
    (
        state.fill(theme.warning),
        if theme.dark {
            [0, 0, 0]
        } else {
            [255, 255, 255]
        },
    )
}

const CHECKBOX_SIZE: f32 = 18.;
const CHECKBOX_RADIUS: u8 = 3;

pub(super) struct AppCheckbox<'a> {
    checked: &'a mut bool,
    label: String,
    theme: &'a Theme,
}

pub(super) fn checkbox<'a>(
    checked: &'a mut bool,
    label: impl Into<String>,
    theme: &'a Theme,
) -> AppCheckbox<'a> {
    AppCheckbox {
        checked,
        label: label.into(),
        theme,
    }
}

impl Widget for AppCheckbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let gap = if self.label.is_empty() { 0. } else { 8. };
        let text: WidgetText = RichText::new(&self.label)
            .font(FontId::proportional(COMPACT_BUTTON_FONT_SIZE))
            .color(color(self.theme.text))
            .into();
        let galley = centered_galley(
            ui,
            text.into_galley(
                ui,
                Some(egui::TextWrapMode::Wrap),
                (ui.available_width() - CHECKBOX_SIZE - gap).max(0.),
                TextStyle::Button,
            ),
        );
        let size = vec2(
            CHECKBOX_SIZE + gap + galley.size().x,
            CHECKBOX_SIZE
                .max(galley.size().y)
                .max(COMPACT_BUTTON_HEIGHT),
        );
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
        if response.clicked() {
            *self.checked = !*self.checked;
            response.mark_changed();
        }
        response.widget_info(|| {
            WidgetInfo::selected(
                WidgetType::Checkbox,
                ui.is_enabled(),
                *self.checked,
                &self.label,
            )
        });
        if ui.is_rect_visible(rect) {
            let indicator = Rect::from_center_size(
                pos2(rect.left() + CHECKBOX_SIZE / 2., rect.center().y),
                Vec2::splat(CHECKBOX_SIZE),
            );
            let highlighted = response.hovered() || response.is_pointer_button_down_on();
            let fill = color(if *self.checked {
                if highlighted {
                    self.theme.accent_hover
                } else {
                    self.theme.accent
                }
            } else {
                self.theme.card
            });
            let border = if *self.checked {
                fill
            } else {
                color(if highlighted || response.has_focus() {
                    self.theme.accent
                } else {
                    self.theme
                        .dialog_colors()
                        .map_or(self.theme.border, |d| d.muted)
                })
            };
            ui.painter().rect(
                indicator,
                CornerRadius::same(CHECKBOX_RADIUS),
                fill,
                Stroke::new(1., border),
                StrokeKind::Inside,
            );
            if *self.checked {
                ui.painter().add(Shape::line(
                    vec![
                        indicator.min + vec2(4., 9.),
                        indicator.min + vec2(8., 13.),
                        indicator.min + vec2(14., 5.),
                    ],
                    Stroke::new(2., color(self.theme.on_accent)),
                ));
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    indicator.expand(2.),
                    CornerRadius::same(CHECKBOX_RADIUS + 1),
                    Stroke::new(1., color(self.theme.accent)),
                    StrokeKind::Outside,
                );
            }
            // Labels remain on the page surface and never inherit indicator colors.
            ui.painter().galley(
                pos2(
                    indicator.right() + gap,
                    rect.center().y - galley.size().y / 2.,
                ),
                galley,
                color(self.theme.text),
            );
        }
        response
    }
}

/// A tab or filter: an outlined pill, solid accent when selected. `width` is a minimum.
pub(super) fn tab(
    ui: &mut Ui,
    theme: &Theme,
    selected: bool,
    label: impl Into<String>,
    width: f32,
) -> Response {
    let label = label.into();
    let font = FontId::proportional(COMPACT_BUTTON_FONT_SIZE);
    let text = ui
        .painter()
        .layout_no_wrap(label.clone(), font, Color32::PLACEHOLDER);
    let text = centered_galley(ui, text);
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            (text.size().x + 2. * HORIZONTAL_PADDING).max(width),
            COMPACT_BUTTON_HEIGHT,
        ),
        Sense::click(),
    );
    let state = state(&response);
    let (fill, outline) = if selected {
        let fill = state.fill_with(theme.accent, theme.accent_hover);
        (color(fill), fill)
    } else {
        field::pill_colors(theme, state)
    };
    ui.painter().rect(
        rect,
        rect.height() / 2.,
        fill,
        Stroke::new(
            1.,
            color(if response.has_focus() {
                theme.accent_hover
            } else {
                outline
            }),
        ),
        StrokeKind::Inside,
    );
    ui.painter().galley(
        rect.center() - text.size() / 2.,
        text,
        color(if selected {
            theme.on_accent
        } else {
            theme.text
        }),
    );
    response.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            &label,
        )
    });
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// One choice of a few that are all in view. Use a dropdown for longer lists.
pub(super) fn tab_value<T: PartialEq>(
    ui: &mut Ui,
    theme: &Theme,
    current: &mut T,
    value: T,
    label: &str,
) {
    if tab(ui, theme, *current == value, label, 0.).clicked() {
        *current = value;
    }
}

pub(super) const SWITCH_SIZE: Vec2 = vec2(40., 20.);
/// Paint an on/off switch. The caller owns the interaction, since a whole card may toggle it.
pub(super) fn paint_switch(
    ui: &Ui,
    theme: &Theme,
    rect: Rect,
    on: bool,
    enabled: bool,
    hovered: bool,
) {
    let track = color(if on && hovered {
        theme.accent_hover
    } else if on {
        theme.accent
    } else if theme.dialog_colors().is_some() {
        theme.button
    } else {
        theme.subtle
    });
    let opacity = if enabled { 1. } else { 0.5 };
    let radius = rect.height() / 2.;
    ui.painter()
        .rect_filled(rect, radius, track.gamma_multiply(opacity));
    let x = if on {
        rect.right() - radius
    } else {
        rect.left() + radius
    };
    ui.painter().circle_filled(
        pos2(x, rect.center().y),
        radius - 2.,
        Color32::WHITE.gamma_multiply(opacity),
    );
}

pub(super) fn compact_style(ui: &mut Ui) {
    ui.spacing_mut().button_padding = vec2(HORIZONTAL_PADDING, 5.);
    ui.spacing_mut().interact_size.y = COMPACT_BUTTON_HEIGHT;
    ui.style_mut().override_font_id = Some(FontId::proportional(COMPACT_BUTTON_FONT_SIZE));
}

/// Align the font's capital height, keeping one baseline for every label.
/// Centering each word's full mesh pulls labels containing g/j/p upward.
pub(super) fn centered_galley(
    ui: &Ui,
    mut galley: std::sync::Arc<egui::Galley>,
) -> std::sync::Arc<egui::Galley> {
    if galley.rows.len() == 1 && !galley.job.sections.is_empty() {
        let font = galley.job.sections[0].format.font_id.clone();
        let reference = ui
            .painter()
            .layout_no_wrap("H".into(), font, Color32::WHITE);
        // Empty text still needs the offset, since it places the cursor of a text field.
        let baseline_delta = galley.rows[0]
            .glyphs
            .first()
            .map_or(0., |glyph| glyph.pos.y - reference.rows[0].glyphs[0].pos.y);
        // Keep glyph vertices on their rasterized pixel grid. An even-pixel
        // layout height also keeps centered origins on that grid instead of
        // letting half-pixel ties move a label down on some toolbar rows.
        let offset = -(reference.mesh_bounds.top() + baseline_delta);
        let ppp = ui.painter().pixels_per_point();
        let cap_height = (reference.mesh_bounds.height() * ppp / 2.).ceil() * 2. / ppp;
        let galley = std::sync::Arc::make_mut(&mut galley);
        galley.rows[0].pos.y += offset;
        galley.mesh_bounds = galley.mesh_bounds.translate(vec2(0., offset));
        galley.rect.max.y = galley.rect.min.y + cap_height;
    }
    galley
}
/// A row in a menu or dropdown list. A selected row keeps its accent fill through hover and press.
pub(super) fn selectable(ui: &mut Ui, selected: bool, text: impl Into<WidgetText>) -> Response {
    let fill = ui.visuals().selection.bg_fill;
    if selected {
        let [r, g, b, _] = fill.to_array();
        let state = ui
            .ctx()
            .read_response(ui.next_auto_id())
            .map_or(ButtonState::Default, |response| state(&response));
        ui.visuals_mut().selection.bg_fill = color(state.fill([r, g, b]));
    }
    let response = ui.selectable_label(selected, text.into());
    ui.visuals_mut().selection.bg_fill = fill;
    response
}
pub(super) fn selectable_value<T: PartialEq>(
    ui: &mut Ui,
    current: &mut T,
    selected: T,
    label: impl Into<WidgetText>,
) -> Response {
    let text = centered_galley(
        ui,
        label.into().into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Button,
        ),
    );
    let mut response = selectable(ui, *current == selected, text);
    if response.clicked() && *current != selected {
        *current = selected;
        response.mark_changed();
    }
    response
}
pub(super) struct SecondaryButton {
    label: WidgetText,
    width: f32,
}
impl SecondaryButton {
    pub(super) fn min_size(mut self, size: Vec2) -> Self {
        self.width = size.x;
        self
    }
}
impl Widget for SecondaryButton {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            compact_style(ui);
            // Menu rows have no resting fill and keep the regular weight.
            if ui.visuals().widgets.inactive.weak_bg_fill != Color32::TRANSPARENT {
                ui.style_mut().override_font_id = Some(primary_font(1.));
            }
            let text = centered_galley(
                ui,
                self.label.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Button,
                ),
            );
            let button = Button::new(text)
                .min_size(vec2(self.width, COMPACT_BUTTON_HEIGHT))
                .corner_radius(BUTTON_RADIUS);
            let response = ui.add(button);
            focus_ring(ui, &response);
            response
        })
        .inner
    }
}
pub(super) fn secondary_button(label: impl Into<WidgetText>) -> SecondaryButton {
    SecondaryButton {
        label: label.into(),
        width: 0.,
    }
}
/// Large navigation links share button typography, icon centering and theme states.
pub(super) fn link_card(
    ui: &mut Ui,
    theme: &Theme,
    size: Vec2,
    icon: Icon,
    label: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let tint = theme.text;
    ui.painter().rect_filled(
        rect,
        CARD_RADIUS,
        color(state(&response).fill(theme.tile())),
    );
    let text = ui
        .painter()
        .layout_no_wrap(label.into(), primary_font(1.), color(tint));
    let text = centered_galley(ui, text);
    let icon_size = 32.;
    let gap = 12.;
    let top = rect.center().y - (icon_size + gap + text.size().y) / 2.;
    downloads::draw_icon(
        ui,
        theme,
        icon,
        Rect::from_center_size(
            pos2(rect.center().x, top + icon_size / 2.),
            Vec2::splat(icon_size),
        ),
        tint,
    );
    ui.painter().galley(
        pos2(rect.center().x - text.size().x / 2., top + icon_size + gap),
        text,
        color(tint),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Link, true, label));
    response.on_hover_cursor(CursorIcon::PointingHand)
}
pub(super) fn primary_font(scale: f32) -> FontId {
    FontId::new(
        COMPACT_BUTTON_FONT_SIZE * scale,
        FontFamily::Name("semibold".into()),
    )
}
pub(super) fn primary_fill(theme: &Theme, response: &Response) -> Color32 {
    color(if !response.enabled() {
        theme.button
    } else {
        state(response).fill_with(theme.accent, theme.accent_hover)
    })
}

/// A filled, borderless button: the primary action, a destructive action or Cancel.
pub(super) struct PrimaryButton<'a> {
    label: String,
    theme: &'a Theme,
    width: f32,
    fill: [u8; 3],
    hover: [u8; 3],
    text: [u8; 3],
}
impl PrimaryButton<'_> {
    pub(super) fn min_size(mut self, size: Vec2) -> Self {
        self.width = size.x;
        self
    }
}
impl Widget for PrimaryButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            // Dialogs and pages may have larger body text and control spacing.
            // Explicit metrics keep primary actions independent of that context.
            ui.spacing_mut().button_padding = vec2(HORIZONTAL_PADDING, 5.);
            ui.spacing_mut().interact_size.y = COMPACT_BUTTON_HEIGHT;
            let ui_is_enabled = ui.is_enabled();
            let widgets = &mut ui.visuals_mut().widgets;
            for widget in [&mut widgets.inactive, &mut widgets.noninteractive] {
                widget.bg_fill = color(if ui_is_enabled {
                    self.fill
                } else {
                    self.theme.button
                });
                widget.weak_bg_fill = widget.bg_fill;
            }
            for (widget, fill) in [
                (&mut widgets.hovered, self.hover),
                (&mut widgets.active, pressed_fill(self.fill)),
            ] {
                widget.bg_fill = color(fill);
                widget.weak_bg_fill = widget.bg_fill;
            }
            let text: WidgetText = RichText::new(self.label)
                .font(primary_font(1.))
                .color(color(if ui_is_enabled {
                    self.text
                } else {
                    self.theme.disabled_text()
                }))
                .into();
            let text = centered_galley(
                ui,
                text.into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextStyle::Button,
                ),
            );
            let response = ui.add(
                Button::new(text)
                    .min_size(vec2(self.width, COMPACT_BUTTON_HEIGHT))
                    .corner_radius(BUTTON_RADIUS)
                    .stroke(Stroke::NONE),
            );
            focus_ring(ui, &response);
            response
        })
        .inner
    }
}
pub(super) fn primary_button(label: impl Into<String>, theme: &Theme) -> PrimaryButton<'_> {
    PrimaryButton {
        label: label.into(),
        theme,
        width: 0.,
        fill: theme.accent,
        hover: theme.accent_hover,
        text: theme.on_accent,
    }
}
/// Confirms an action that removes or replaces files.
pub(super) fn danger_button(label: impl Into<String>, theme: &Theme) -> PrimaryButton<'_> {
    PrimaryButton {
        fill: theme.danger,
        hover: theme.danger_hover,
        text: [0, 0, 0],
        ..primary_button(label, theme)
    }
}
pub(super) fn cancel_button(theme: &Theme) -> PrimaryButton<'_> {
    neutral_button("Cancel", theme)
}
/// Filled gray counterpart to the primary and danger buttons.
pub(super) fn neutral_button(label: impl Into<String>, theme: &Theme) -> PrimaryButton<'_> {
    let fill = theme.control();
    PrimaryButton {
        fill,
        hover: hover_fill(fill),
        text: theme.text,
        ..primary_button(label, theme)
    }
}

/// Square card action: solid red for removal, gray otherwise.
pub(super) fn icon_action(
    ui: &mut Ui,
    theme: &Theme,
    rect: Rect,
    icon: Icon,
    danger: bool,
    label: &str,
) -> Response {
    const ICON_SIZE: f32 = 18.;
    let (button, tint) = if danger {
        (danger_button("", theme), [0, 0, 0])
    } else {
        (neutral_button("", theme), theme.text)
    };
    let response = ui
        .scope(|ui| ui.put(rect, button))
        .inner
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, response.enabled(), label)
    });
    Canvas {
        origin: rect.min,
        width: rect.width(),
        height: rect.height(),
        sx: 1.,
        sy: 1.,
        theme: theme.clone(),
    }
    .icon(
        ui,
        icon,
        (rect.width() - ICON_SIZE) / 2.,
        (rect.height() - ICON_SIZE) / 2.,
        ICON_SIZE,
        tint,
    );
    response.on_hover_text(label)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(in crate::ui) fn context() -> Context {
        let ctx = Context::default();
        let mut fonts = FontDefinitions::default();
        fonts.families.insert(
            FontFamily::Name("semibold".into()),
            fonts.families[&FontFamily::Proportional].clone(),
        );
        for (name, path) in [
            ("segoe", "C:/Windows/Fonts/segoeui.ttf"),
            ("semibold", "C:/Windows/Fonts/seguisb.ttf"),
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert(name.into(), FontData::from_owned(bytes).into());
                if name == "segoe" {
                    fonts
                        .families
                        .get_mut(&FontFamily::Proportional)
                        .unwrap()
                        .insert(0, name.into());
                } else {
                    fonts
                        .families
                        .insert(FontFamily::Name(name.into()), vec![name.into()]);
                }
            }
        }
        ctx.set_fonts(fonts);
        ctx
    }

    // Measure the capital glyph, not descenders or the nominal line box.
    fn capital_center(text: &egui::epaint::TextShape) -> f32 {
        let row = &text.galley.rows[0];
        let first = row.glyphs[0].first_vertex as usize;
        let vertices = &row.visuals.mesh.vertices[first..first + 4];
        let top = vertices
            .iter()
            .map(|v| v.pos.y)
            .fold(f32::INFINITY, f32::min);
        let bottom = vertices
            .iter()
            .map(|v| v.pos.y)
            .fold(f32::NEG_INFINITY, f32::max);
        text.pos.y + row.pos.y + (top + bottom) / 2.
    }

    #[test]
    fn pictured_icon_buttons_align_capitals_and_icon_bounds_at_each_scale() {
        // Include both toolbar rows and the native 125% display scale.
        for (scale, top) in [(1., 40.), (1., 109.6), (1.25, 40.), (1.5, 40.)] {
            for (label, icon) in [
                ("Find projects", Icon::Search),
                ("Import project", Icon::Upload),
                ("Install engine", Icon::Plus),
            ] {
                let ctx = context();
                ctx.set_pixels_per_point(1.25);
                let center = (top + 16.) * scale;
                let output = ctx.run(RawInput::default(), |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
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
                            "pictured-button",
                            button_slot([80., top, 180., 32.]),
                            label,
                            Some(icon),
                            false,
                        );
                    });
                });
                let text = output
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        Shape::Text(t) if t.galley.text() == label => Some(t),
                        _ => None,
                    })
                    .unwrap();
                assert!(
                    (capital_center(text) - center).abs() <= 0.8 * scale,
                    "{label} capitals are not centered at {scale}"
                );
                let mut bounds = Rect::NOTHING;
                for s in &output.shapes {
                    if matches!(
                        s.shape,
                        Shape::Circle(_) | Shape::LineSegment { .. } | Shape::Path(_)
                    ) {
                        bounds |= s.shape.visual_bounding_rect();
                    }
                }
                assert!(
                    (bounds.center().y - center).abs() <= 0.8 * scale,
                    "{label} icon is not centered at {scale}"
                );
            }
        }
    }

    #[test]
    fn option_rows_keep_selection_and_changed_semantics() {
        let ctx = context();
        let mut value = 1;
        let mut rect = Rect::NOTHING;
        for frame in 0..5 {
            let mut input = RawInput::default();
            if frame > 0 {
                input.events.push(Event::PointerMoved(rect.center()));
                input.events.push(Event::PointerButton {
                    pos: rect.center(),
                    button: PointerButton::Primary,
                    pressed: frame % 2 == 1,
                    modifiers: Modifiers::NONE,
                });
            }
            let mut changed = false;
            let output = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    menu::style(ui.style_mut(), &Theme::dark());
                    let response = selectable_value(ui, &mut value, 2, "Largest first");
                    rect = response.rect;
                    changed = response.changed();
                });
            });
            assert_eq!(changed, frame == 2);
            assert_eq!(value, if frame < 2 { 1 } else { 2 });
            let text = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == "Largest first" => Some(t),
                    _ => None,
                })
                .unwrap();
            assert!((capital_center(text) - rect.center().y).abs() <= 0.75);
        }
    }

    #[test]
    fn toolbar_controls_align_capitals_without_recentering_descenders() {
        for theme in [Theme::dark(), Theme::light()] {
            for body_size in [14., 16., 20.] {
                let ctx = context();
                theme.apply(&ctx);
                let mut dropdown = Rect::NOTHING;
                let mut button = Rect::NOTHING;
                let mut primary = Rect::NOTHING;
                let mut checkbox_rect = Rect::NOTHING;
                let mut show_hidden = false;
                let mut text = String::new();
                let output = ctx.run(RawInput::default(), |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        ui.style_mut().override_font_id = Some(FontId::proportional(body_size));
                        ui.spacing_mut().button_padding = vec2(18., 12.);
                        ui.spacing_mut().interact_size.y = 48.;
                        ui.horizontal(|ui| {
                            field::search(ui, &mut text, "Search cache…", 280., &theme);
                            dropdown = AppComboBox::new(&theme, "shared-metrics")
                                .selected_text("Largest first")
                                .show_ui(ui, |_| {})
                                .response
                                .rect;
                            button = ui.add(secondary_button("Find projects")).rect;
                            primary = ui.add(primary_button("Import project", &theme)).rect;
                            checkbox_rect = ui
                                .add(checkbox(&mut show_hidden, "Show hidden (2)", &theme))
                                .rect;
                        });
                    });
                });
                let search = output
                    .shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        Shape::Rect(r) if (r.rect.width() - 280.).abs() < 0.01 => Some(r.rect),
                        _ => None,
                    })
                    .expect("search frame");
                assert_eq!(search.height(), dropdown.height());
                assert_eq!(search.top(), dropdown.top());
                assert_eq!(search.bottom(), dropdown.bottom());
                assert_eq!(checkbox_rect.height(), dropdown.height());
                for (label, rect) in [
                    ("Largest first", dropdown),
                    ("Find projects", button),
                    ("Import project", primary),
                    ("Show hidden (2)", checkbox_rect),
                ] {
                    let text = output
                        .shapes
                        .iter()
                        .find_map(|s| match &s.shape {
                            Shape::Text(t) if t.galley.text() == label => Some(t),
                            _ => None,
                        })
                        .unwrap();
                    assert_eq!(
                        text.galley.job.sections[0].format.font_id.size,
                        COMPACT_BUTTON_FONT_SIZE
                    );
                    let visible_center = capital_center(text);
                    assert!(
                        (visible_center - rect.center().y).abs() <= 0.75,
                        "{label} glyph center {visible_center} vs control center {}",
                        rect.center().y
                    );
                }
            }
        }
    }

    #[test]
    fn checkbox_labels_keep_surface_text_color_when_hovered_and_pressed() {
        for theme in [Theme::dark(), Theme::light()] {
            for initial in [false, true] {
                let ctx = context();
                theme.apply(&ctx);
                let mut checked = initial;
                let mut bounds = Rect::NOTHING;
                for frame in 0..4 {
                    let mut input = RawInput::default();
                    if frame > 0 {
                        input.events.push(Event::PointerMoved(bounds.center()));
                    }
                    if frame >= 2 {
                        input.events.push(Event::PointerButton {
                            pos: bounds.center(),
                            button: PointerButton::Primary,
                            pressed: frame == 2,
                            modifiers: Modifiers::NONE,
                        });
                    }
                    let output = ctx.run(input, |ctx| {
                        CentralPanel::default().show(ctx, |ui| {
                            let response =
                                ui.add(checkbox(&mut checked, "Show hidden (11)", &theme));
                            bounds = response.rect;
                            if frame > 0 {
                                assert!(response.hovered());
                            }
                            if frame == 2 {
                                assert!(response.is_pointer_button_down_on());
                            }
                        });
                    });
                    let indicator = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            Shape::Rect(shape) if shape.rect.size() == Vec2::splat(18.) => {
                                Some(shape)
                            }
                            _ => None,
                        })
                        .expect("larger checkbox indicator rendered");
                    assert_eq!(indicator.corner_radius, CornerRadius::same(3));
                    assert_eq!(
                        indicator.fill,
                        color(if checked {
                            if frame > 0 {
                                theme.accent_hover
                            } else {
                                theme.accent
                            }
                        } else {
                            theme.card
                        })
                    );
                    if checked {
                        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                            Shape::Path(path) if path.points.len() == 3 && path.stroke.color == egui::epaint::ColorMode::Solid(color(theme.on_accent)))));
                    }
                    let text = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            Shape::Text(text) if text.galley.text() == "Show hidden (11)" => {
                                Some(text)
                            }
                            _ => None,
                        })
                        .expect("checkbox label rendered");
                    let section_color = text.galley.job.sections[0].format.color;
                    let actual = text.override_text_color.unwrap_or(
                        if section_color == Color32::PLACEHOLDER {
                            text.fallback_color
                        } else {
                            section_color
                        },
                    );
                    assert_eq!(
                        actual,
                        color(theme.text),
                        "label must contrast with the surface on frame {frame}"
                    );
                }
                assert_eq!(checked, !initial, "click must still toggle the checkbox");
            }
        }
    }

    #[test]
    fn primary_metrics_ignore_page_and_dialog_body_styles() {
        for (body_font, padding, control_height) in
            [(14., 5., 32.), (16., 9., 40.), (20., 12., 48.)]
        {
            let ctx = context();
            let theme = Theme::dark();
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.style_mut().override_font_id = Some(FontId::proportional(body_font));
                    ui.spacing_mut().button_padding = Vec2::splat(padding);
                    ui.spacing_mut().interact_size.y = control_height;
                    let response = ui.add(primary_button("Install to engine", &theme));
                    assert_eq!(response.rect.height(), 32.);
                    assert_eq!(ui.spacing().interact_size.y, control_height);
                    assert_eq!(ui.spacing().button_padding, Vec2::splat(padding));
                });
            });
            let text = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Text(text) => Some(text),
                    _ => None,
                })
                .expect("primary label rendered");
            assert_eq!(text.galley.job.sections[0].format.font_id, primary_font(1.));
        }
    }

    #[test]
    fn secondary_metrics_ignore_page_and_dialog_body_styles() {
        for (body_font, padding, control_height) in
            [(14., 5., 32.), (16., 9., 40.), (20., 12., 48.)]
        {
            let ctx = context();
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.style_mut().override_font_id = Some(FontId::proportional(body_font));
                    ui.spacing_mut().button_padding = Vec2::splat(padding);
                    ui.spacing_mut().interact_size.y = control_height;
                    let response = ui.add(secondary_button("Browse").min_size(vec2(100., 40.)));
                    assert_eq!(response.rect.height(), 32.);
                    assert_eq!(ui.spacing().interact_size.y, control_height);
                    assert_eq!(ui.spacing().button_padding, Vec2::splat(padding));
                });
            });
            let text = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Text(text) => Some(text),
                    _ => None,
                })
                .expect("secondary label rendered");
            assert_eq!(
                text.galley.job.sections[0].format.font_id.size,
                COMPACT_BUTTON_FONT_SIZE
            );
        }
    }

    #[test]
    fn primary_hover_and_disabled_states_survive_dialog_styling() {
        let ctx = context();
        let theme = Theme::dark();
        let mut rect = Rect::NOTHING;
        for frame in 0..3 {
            let mut input = RawInput::default();
            if frame > 0 {
                input.events.push(Event::PointerMoved(rect.center()));
            }
            let enabled = frame < 2;
            let output = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    *ui.visuals_mut() = theme.visuals();
                    let response = ui.add_enabled(enabled, primary_button("Install", &theme));
                    rect = response.rect;
                    assert!(!response.clicked());
                    assert_eq!(response.enabled(), enabled);
                });
            });
            if frame < 2 {
                let expected = color(if frame == 1 {
                    theme.accent_hover
                } else {
                    theme.accent
                });
                assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                    Shape::Rect(r) if r.rect == rect && r.fill == expected)));
            }
        }
    }

    #[test]
    fn every_shared_button_has_three_looks_and_one_text_color() {
        for theme in [Theme::dark(), Theme::light(), Theme::dark().dialog_theme()] {
            for kind in 0..8 {
                let ctx = context();
                let mut rect = Rect::NOTHING;
                let mut looks = Vec::new();
                for frame in 0..6 {
                    let mut input = RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(500., 300.))),
                        ..Default::default()
                    };
                    if frame >= 2 {
                        input.events.push(Event::PointerMoved(rect.center()));
                    }
                    if frame == 4 {
                        input.events.push(Event::PointerButton {
                            pos: rect.center(),
                            button: PointerButton::Primary,
                            pressed: true,
                            modifiers: Modifiers::NONE,
                        });
                    }
                    let output = ctx.run(input, |ctx| {
                        CentralPanel::default().show(ctx, |ui| {
                            *ui.visuals_mut() = theme.visuals();
                            rect = match kind {
                                0 => ui.add(primary_button("Label", &theme)),
                                1 => ui.add(danger_button("Label", &theme)),
                                2 => ui.add(neutral_button("Label", &theme)),
                                3 => ui.add(secondary_button("Label")),
                                4 => tab(ui, &theme, false, "Label", 0.),
                                5 => tab(ui, &theme, true, "Label", 0.),
                                6 => {
                                    menu::style(ui.style_mut(), &theme);
                                    selectable(ui, false, "Label")
                                }
                                _ => {
                                    menu::style(ui.style_mut(), &theme);
                                    selectable(ui, true, "Label")
                                }
                            }
                            .rect;
                        });
                    });
                    if frame % 2 == 1 {
                        let fill = output.shapes.iter().find_map(|shape| match &shape.shape {
                            Shape::Rect(r) if r.rect == rect => Some(r.fill),
                            _ => None,
                        });
                        let text = output.shapes.iter().find_map(|shape| match &shape.shape {
                            Shape::Text(t) => Some(
                                t.override_text_color
                                    .or(Some(t.galley.job.sections[0].format.color)
                                        .filter(|c| *c != Color32::PLACEHOLDER))
                                    .unwrap_or(t.fallback_color),
                            ),
                            _ => None,
                        });
                        looks.push((fill.unwrap_or_default(), text.unwrap()));
                    }
                }
                let [normal, hover, pressed] = looks[..] else {
                    panic!("three looks")
                };
                assert!(
                    normal.0 != hover.0 && hover.0 != pressed.0 && normal.0 != pressed.0,
                    "button {kind}: {looks:?}"
                );
                assert!(normal.1 == hover.1 && hover.1 == pressed.1, "text {kind}");
            }
        }
    }

    #[test]
    fn tabs_dropdowns_and_fields_are_outlined_pills() {
        for theme in [Theme::dark(), Theme::light(), Theme::dark().dialog_theme()] {
            let ctx = context();
            let mut bounds = Vec::new();
            let (mut name, mut filter, mut number) = (String::new(), String::new(), 5);
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.label("Frame");
                    let top = ui.cursor().top();
                    tab(ui, &theme, false, "Assets", 0.);
                    AppComboBox::new(&theme, "combo")
                        .selected_text("All versions")
                        .show_ui(ui, |_| {});
                    ui.add(field::text(&theme, &mut name, 200.));
                    field::search(ui, &mut filter, "Search", 200., &theme);
                    field::number(ui, &theme, &mut number, 1..=10);
                    bounds = vec![top, ui.cursor().top()];
                });
            });
            let pills: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    Shape::Rect(r) if r.rect.top() >= bounds[0] && !r.stroke.is_empty() => Some(r),
                    _ => None,
                })
                .collect();
            assert_eq!(pills.len(), 5);
            for pill in pills {
                assert_eq!(pill.stroke.color, color(field::pill_outline(&theme)));
                assert_eq!(pill.fill, Color32::TRANSPARENT);
                assert!(f32::from(pill.corner_radius.nw) >= pill.rect.height() / 2. - 0.5);
            }
        }
    }

    #[test]
    fn page_buttons_are_solid_gray_without_an_outline() {
        for theme in [Theme::dark(), Theme::light()] {
            let ctx = context();
            let mut bounds = Vec::new();
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    *ui.visuals_mut() = theme.visuals();
                    let canvas = Canvas {
                        origin: Pos2::ZERO,
                        width: 600.,
                        height: 400.,
                        sx: 1.,
                        sy: 1.,
                        theme: theme.clone(),
                    };
                    let slot = button_slot([200., 200., 32., 32.]);
                    let icon = canvas.icon_button_response(ui, "icon", slot, Icon::Reset, false);
                    bounds = vec![
                        icon.rect,
                        ui.add(secondary_button("Browse")).rect,
                        vault_cache::dots(ui, &theme).rect,
                    ];
                });
            });
            for bound in bounds {
                let paints: Vec<_> = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        Shape::Rect(r) if r.rect.center().distance(bound.center()) < 0.6 => Some(r),
                        _ => None,
                    })
                    .collect();
                assert!(paints.iter().any(|r| r.fill == color(theme.control())));
                assert!(paints.iter().all(|r| r.stroke.is_empty()));
            }
        }
    }

    #[test]
    fn cards_have_no_border_and_brighten_on_hover() {
        for theme in [Theme::dark(), Theme::light(), Theme::dark().dialog_theme()] {
            for (hovered, update, outlines) in
                [(false, false, 0), (true, false, 0), (false, true, 1)]
            {
                let rect = Rect::from_min_size(pos2(20., 20.), vec2(200., 100.));
                let output = context().run(RawInput::default(), |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        paint_card(ui, &theme, rect, CARD_RADIUS, hovered, update);
                    });
                });
                let cards: Vec<_> = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        Shape::Rect(r) if r.rect == rect => Some(r),
                        _ => None,
                    })
                    .collect();
                assert_eq!(cards[0].fill == color(theme.tile()), !hovered);
                assert_eq!(
                    cards.iter().filter(|r| !r.stroke.is_empty()).count(),
                    outlines
                );
            }
        }
    }

    #[test]
    fn danger_and_cancel_buttons_are_borderless_and_lighten_on_hover() {
        let theme = Theme::dark().dialog_theme();
        for (danger, fill, hover, text) in [
            (
                true,
                Color32::from_rgb(255, 63, 86),
                Color32::from_rgb(255, 97, 115),
                Color32::BLACK,
            ),
            (
                false,
                Color32::from_rgb(65, 65, 69),
                color(hover_fill([65, 65, 69])),
                color(theme.text),
            ),
        ] {
            let ctx = context();
            let mut rect = Rect::NOTHING;
            for (pointer, expected) in [(false, fill), (true, hover), (true, hover)] {
                let mut input = RawInput::default();
                if pointer {
                    input.events.push(Event::PointerMoved(rect.center()));
                }
                let output = ctx.run(input, |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        *ui.visuals_mut() = theme.visuals();
                        rect = ui
                            .add(if danger {
                                danger_button("Remove plugin", &theme)
                            } else {
                                cancel_button(&theme)
                            })
                            .rect;
                    });
                });
                assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                    Shape::Rect(r) if r.rect == rect && r.fill == expected
                        && r.stroke.is_empty())));
                assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                    Shape::Text(t) if t.galley.job.sections[0].format.color == text)));
            }
        }
    }

    #[test]
    fn painted_primary_buttons_match_layout_buttons_with_or_without_icons() {
        for icon in [None, Some(Icon::Book)] {
            let ctx = context();
            let theme = Theme::dark();
            let output = ctx.run(RawInput::default(), |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let canvas = Canvas {
                        origin: Pos2::ZERO,
                        width: 600.,
                        height: 400.,
                        sx: 1.,
                        sy: 1.,
                        theme: theme.clone(),
                    };
                    canvas.button(
                        ui,
                        "primary",
                        button_slot([40., 40., 180., 40.]),
                        "Install",
                        icon,
                        true,
                    );
                });
            });
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                Shape::Rect(r) if r.fill == color(theme.accent) && (r.rect.height() - 32.).abs() < 0.01)));
            let text = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Text(text) => Some(text),
                    _ => None,
                })
                .expect("painted label rendered");
            assert_eq!(text.galley.job.sections[0].format.font_id, primary_font(1.));
        }
    }
}
