use super::*;

/// Shared application dialog treatment. Native file pickers and Epic's hosted sign-in
/// remain owned by Windows and Epic respectively.
pub(super) fn show(
    ctx: &Context,
    theme: &Theme,
    id: &str,
    title: &str,
    subtitle: &str,
    open: &mut bool,
    body: impl FnOnce(&mut Ui),
) {
    show_with_icon(ctx, theme, id, title, subtitle, open, None, body);
}

pub(super) fn show_with_icon(
    ctx: &Context,
    theme: &Theme,
    id: &str,
    title: &str,
    subtitle: &str,
    open: &mut bool,
    icon: Option<TextureId>,
    body: impl FnOnce(&mut Ui),
) {
    let preferred_width: f32 = if id == "engine-options" || id == "install-component-options" {
        940.
    } else {
        680.
    };
    let width = preferred_width.min((ctx.content_rect().width() - 96.).max(280.));
    let mut close = false;
    let response = Modal::new(Id::new(id))
        .backdrop_color(Color32::from_black_alpha(175))
        .frame(
            Frame::new()
                .fill(color(theme.sidebar))
                .corner_radius(7.)
                .inner_margin(24)
                .shadow(shadow()),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.set_max_height((ctx.content_rect().height() - 96.).max(240.));
            ui.style_mut().override_font_id = Some(FontId::proportional(16.));
            ui.spacing_mut().item_spacing = vec2(12., 12.);
            ui.spacing_mut().button_padding = vec2(18., 9.);
            ui.spacing_mut().interact_size.y = 40.;
            ui.spacing_mut().text_edit_width = width;
            let visuals = ui.visuals_mut();
            *visuals = theme.visuals();
            for widget in [
                &mut visuals.widgets.inactive,
                &mut visuals.widgets.hovered,
                &mut visuals.widgets.active,
            ] {
                widget.corner_radius = CornerRadius::same(6);
                widget.expansion = 0.;
            }
            let start = ui.cursor().min;
            let subtitle_text = ui.painter().layout(
                subtitle.to_owned(),
                FontId::proportional(16.),
                color(theme.muted),
                width - 100.,
            );
            // A subtitle of several lines pushes the body down.
            let height = (45. + subtitle_text.size().y + 12.).max(76.);
            let (header, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            if let Some(icon) = icon {
                ui.painter().image(
                    icon,
                    Rect::from_min_size(start + vec2(0., 6.), vec2(48., 48.)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    color(theme.logo),
                );
            } else if [
                "library-folders",
                "project-categories",
                "add-project-category",
            ]
            .contains(&id)
            {
                downloads::draw_icon(
                    ui,
                    theme,
                    Icon::Folder,
                    Rect::from_min_size(start + vec2(2., 4.), Vec2::splat(38.)),
                    theme.text,
                );
            } else if title == "Install to engine" || title == "Download plugin" {
                let p = start + vec2(6., 14.);
                ui.painter().rect_filled(
                    Rect::from_min_size(p, vec2(25., 25.)),
                    3.,
                    color(theme.text),
                );
                ui.painter()
                    .circle_filled(p + vec2(12., -2.), 6., color(theme.text));
                ui.painter()
                    .circle_filled(p + vec2(27., 12.), 6., color(theme.text));
                ui.painter()
                    .circle_filled(p + vec2(-1., 12.), 5., color(theme.panel));
                ui.painter()
                    .circle_filled(p + vec2(12., 26.), 5., color(theme.panel));
            } else {
                let icon = Rect::from_min_size(start + vec2(3., 9.), vec2(28., 29.));
                ui.painter().rect_stroke(
                    icon,
                    3.,
                    Stroke::new(2., color(theme.text)),
                    StrokeKind::Inside,
                );
                ui.painter()
                    .rect_filled(icon.translate(vec2(7., 7.)), 3., color(theme.panel));
                ui.painter().rect_stroke(
                    icon.translate(vec2(7., 7.)),
                    3.,
                    Stroke::new(2., color(theme.text)),
                    StrokeKind::Inside,
                );
            }
            ui.painter().text(
                start + vec2(62., 22.),
                Align2::LEFT_CENTER,
                title,
                FontId::new(26., FontFamily::Name("semibold".into())),
                color(theme.text),
            );
            ui.painter()
                .galley(start + vec2(62., 45.), subtitle_text, color(theme.muted));
            let x = Rect::from_center_size(
                pos2(header.right() - 14., header.top() + 14.),
                Vec2::splat(CLOSE_SIZE),
            );
            close = close_button(ui, theme, x, Id::new((id, "close"))).clicked();
            // Scroll areas round their content to pixels and can report a slightly
            // wider layout. Keep that width out of the centered modal's measurement.
            let bounds = ui.available_rect_before_wrap();
            let mut body_ui = ui.new_child(UiBuilder::new().max_rect(bounds));
            body_ui.shrink_clip_rect(Rect::from_x_y_ranges(
                // Room for controls whose edge rounds to the next pixel.
                bounds.x_range().expand(2.),
                ui.clip_rect().y_range(),
            ));
            AppScrollArea::vertical(theme)
                .id_salt((id, "body"))
                .max_height((ctx.content_rect().height() - 200.).max(160.))
                .auto_shrink([false, true])
                .show(&mut body_ui, body);
            ui.advance_cursor_after_rect(Rect::from_min_size(
                bounds.min,
                vec2(bounds.width(), body_ui.min_size().y),
            ));
        });
    if close || response.should_close() {
        *open = false;
    }
}

pub(super) fn shadow() -> Shadow {
    Shadow {
        offset: [0, 10],
        blur: 30,
        spread: 0,
        color: Color32::from_black_alpha(90),
    }
}
/// Outlined puzzle piece, in the line style of the other dialog icons.
pub(super) fn puzzle_icon(ui: &Ui, origin: Pos2, theme: &Theme) {
    let arc = |x: f32, y: f32, from: f32, to: f32| {
        (0..=16).map(move |step| {
            let angle = (from + (to - from) * step as f32 / 16.).to_radians();
            origin + vec2(x, y) + 4.6 * vec2(angle.cos(), angle.sin())
        })
    };
    let corner = |x: f32, y: f32| std::iter::once(origin + vec2(x, y));
    // Tabs on the top and left edges, and a socket in the bottom edge.
    let points = arc(20., 7., 139.4, 400.6)
        .chain(corner(32., 10.))
        .chain(corner(32., 34.))
        .chain(arc(20., 31., 40.6, -220.6))
        .chain(corner(8., 34.))
        .chain(arc(5., 22., 49.4, 310.6))
        .chain(corner(8., 10.))
        .collect();
    ui.painter().add(Shape::closed_line(
        points,
        Stroke::new(2., color(theme.text)),
    ));
}

pub(super) const CLOSE_SIZE: f32 = 32.;
/// The close button of every dialog, with a rounded background while hovered.
pub(super) fn close_button(ui: &Ui, theme: &Theme, rect: Rect, id: Id) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), "Close"));
    hover_help(&response, "Close");
    let fill = match buttons::state(&response) {
        buttons::ButtonState::Default if response.has_focus() => buttons::ButtonState::Hover,
        state => state,
    };
    if fill != buttons::ButtonState::Default {
        let hover = theme.control();
        ui.painter().rect_filled(
            rect,
            BUTTON_RADIUS,
            color(fill.fill_with(theme.panel, hover)),
        );
    }
    let stroke = Stroke::new(2., color(theme.muted));
    let icon = Rect::from_center_size(rect.center(), Vec2::splat(16.));
    ui.painter()
        .line_segment([icon.left_top(), icon.right_bottom()], stroke);
    ui.painter()
        .line_segment([icon.right_top(), icon.left_bottom()], stroke);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub(super) fn hover_help(response: &Response, text: impl Into<WidgetText>) {
    const DELAY: f32 = 0.2;
    if response.hovered() {
        let elapsed = response.ctx.input(|i| i.pointer.time_since_last_movement());
        if elapsed >= DELAY {
            response.clone().on_hover_text(text);
        } else {
            response.ctx.request_repaint_after_secs(DELAY - elapsed);
        }
    }
}

pub(super) fn footer(ui: &mut Ui, theme: &Theme, label: &str, enabled: bool, danger: bool) -> bool {
    ui.add_space(8.);
    ui.separator();
    ui.add_space(4.);
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), COMPACT_BUTTON_HEIGHT),
        Layout::right_to_left(Align::Center),
        |ui| {
            let button = if danger {
                buttons::danger_button(label, theme)
            } else {
                primary_button(label, theme)
            };
            let action = ui
                .add_enabled(enabled, button.min_size(vec2(150., COMPACT_BUTTON_HEIGHT)))
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked();
            let cancel =
                ui.add(buttons::cancel_button(theme).min_size(vec2(120., COMPACT_BUTTON_HEIGHT)));
            if cancel.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                ui.close();
            }
            action
        },
    )
    .inner
}

pub(super) fn info(ui: &mut Ui, theme: &Theme, label: &str, value: &str) {
    card_frame(theme).inner_margin(16).show(ui, |ui| {
        ui.set_width((ui.available_width() - 2.).max(100.));
        ui.label(RichText::new(label).color(color(theme.muted)));
        ui.add(
            Label::new(
                RichText::new(display_path(value).replace('/', "\\"))
                    .monospace()
                    .size(14.),
            )
            .wrap(),
        );
    });
}

pub(super) fn folder(ui: &mut Ui, theme: &Theme, value: &mut String) {
    ui.horizontal(|ui| {
        path_input(ui, theme, value, ui.available_width() - 112.);
        if ui
            .add_sized(
                [100., COMPACT_BUTTON_HEIGHT],
                buttons::secondary_button("Browse"),
            )
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            if let Some(path) = rfd::FileDialog::new().set_directory(&*value).pick_folder() {
                *value = path.to_string_lossy().into_owned();
            }
        }
    });
}

// Keep canonical paths for filesystem operations; remove Windows device syntax only in UI.
pub(super) fn display_path(value: &str) -> String {
    if let Some(unc) = value.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", unc)
    } else {
        value.strip_prefix(r"\\?\").unwrap_or(value).to_owned()
    }
}

pub(super) fn path_input(ui: &mut Ui, theme: &Theme, value: &mut String, width: f32) -> Response {
    let mut display = display_path(value);
    let response = ui.add(field::text(theme, &mut display, width));
    if response.changed() {
        *value = display;
    }
    response
}

#[cfg(test)]
mod tests {
    use super::display_path;

    #[test]
    fn centered_dialog_stays_still_at_fractional_dpi() {
        use super::*;

        let ctx = Context::default();
        let mut fonts = FontDefinitions::default();
        fonts.families.insert(
            FontFamily::Name("semibold".into()),
            fonts.families[&FontFamily::Proportional].clone(),
        );
        ctx.set_fonts(fonts);
        let size = vec2(1255., 1124.) / 1.25;
        let theme = Theme::dark();
        let mut settled = None;
        for frame in 0..24 {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events: vec![Event::PointerMoved(pos2(480. + frame as f32, 400.))],
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(1.25);
            let output = ctx.run(input, |ctx| {
                let mut open = true;
                show(
                    ctx,
                    &theme,
                    "dialog-stability",
                    "Add to project",
                    "",
                    &mut open,
                    |ui| {
                        AppScrollArea::vertical(&theme)
                            .max_height(300.)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                let width = (ui.available_width() - 24.) / 3.;
                                for _ in 0..3 {
                                    ui.horizontal(|ui| {
                                        for _ in 0..3 {
                                            ui.allocate_exact_size(
                                                vec2(width, 150.),
                                                Sense::hover(),
                                            );
                                        }
                                    });
                                }
                            });
                    },
                );
                assert!(open);
            });
            if frame >= 8 {
                let title = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        Shape::Text(text) if text.galley.text() == "Add to project" => {
                            Some(text.pos)
                        }
                        _ => None,
                    })
                    .expect("dialog title");
                assert_eq!(*settled.get_or_insert(title), title, "frame {frame}");
            }
        }
    }

    #[test]
    fn close_button_shows_a_background_only_while_hovered() {
        use super::*;

        let theme = Theme::dark().dialog_theme();
        let rect = Rect::from_min_size(pos2(20., 20.), Vec2::splat(CLOSE_SIZE));
        for (pointer, expected) in [(pos2(200., 200.), false), (rect.center(), true)] {
            let ctx = Context::default();
            let mut painted = false;
            for _ in 0..3 {
                let output = ctx.run(
                    RawInput {
                        events: vec![Event::PointerMoved(pointer)],
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().show(ctx, |ui| {
                            close_button(ui, &theme, rect, Id::new("close"));
                        });
                    },
                );
                painted = output.shapes.iter().any(|shape| {
                    matches!(&shape.shape, Shape::Rect(r)
                        if r.rect == rect && r.fill == Color32::from_rgb(65, 65, 69))
                });
            }
            assert_eq!(painted, expected);
        }
    }

    #[test]
    fn hover_help_waits_for_the_pointer_to_stop() {
        use super::*;

        let ctx = Context::default();
        ctx.style_mut(|style| {
            style.interaction.tooltip_delay = 0.;
            style.interaction.show_tooltips_only_when_still = false;
        });
        let path = "C:/Projects/Example/Example.uproject";
        let mut tooltip_seen = false;
        for frame in 0..48 {
            let events = if frame < 24 {
                vec![Event::PointerMoved(pos2(30. + frame as f32, 45.))]
            } else {
                Vec::new()
            };
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 600.))),
                    events,
                    time: Some(frame as f64 / 60.),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        let (_, response) =
                            ui.allocate_exact_size(vec2(200., 100.), Sense::click());
                        hover_help(&response, path);
                    });
                },
            );
            let shown = output.shapes.iter().any(
                |shape| matches!(&shape.shape, Shape::Text(text) if text.galley.text() == path),
            );
            assert!(
                !shown || frame >= 24,
                "tooltip appeared while the pointer was moving"
            );
            tooltip_seen |= shown;
        }
        assert!(
            tooltip_seen,
            "tooltip should appear after the pointer stops"
        );
    }

    #[test]
    fn display_windows_paths_without_device_prefix() {
        assert_eq!(
            display_path(r"\\?\C:\Projects\Example"),
            r"C:\Projects\Example"
        );
        assert_eq!(
            display_path(r"\\?\UNC\server\share\Example"),
            r"\\server\share\Example"
        );
        assert_eq!(display_path(r"F:\Unreal Projects"), r"F:\Unreal Projects");
    }
}
