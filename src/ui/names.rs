//! The manager for a list of names the user makes up: library folders and project categories.
use super::*;

pub(super) struct Names<'a> {
    /// What one entry is, such as "folder".
    pub noun: &'a str,
    pub heading: &'a str,
    pub names: &'a [String],
    /// Shown instead of the list when there are no names.
    pub empty: &'a str,
    /// What deleting an entry does.
    pub note: &'a str,
    /// Something to say about the typed name, such as why it was refused.
    pub message: Option<&'a str>,
    /// Whether the typed name can be saved.
    pub valid: bool,
}
pub(super) enum Action {
    Save,
    Delete(String),
}

const ROW_HEIGHT: f32 = 52.;

impl Names<'_> {
    /// `name` is the typed text. `renaming` holds the entry being renamed, if any.
    pub(super) fn show(
        self,
        ui: &mut Ui,
        theme: &Theme,
        name: &mut String,
        renaming: &mut Option<String>,
        locked: impl Fn(&str) -> Option<&'static str>,
    ) -> Option<Action> {
        buttons::compact_style(ui);
        ui.add_space(4.);
        let mut action = None;
        if self.name_row(ui, theme, name, renaming) {
            action = Some(Action::Save);
        }
        if let Some(message) = self.message {
            ui.colored_label(color(theme.warning), message);
        }
        ui.add_space(8.);
        ui.label(
            RichText::new(self.heading)
                .font(FontId::new(16., FontFamily::Name("semibold".into())))
                .color(color(theme.text)),
        );
        if self.names.is_empty() {
            ui.label(RichText::new(self.empty).color(color(theme.muted)));
        }
        AppScrollArea::vertical(theme)
            .id_salt(("names", self.heading))
            .max_height(280.)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.;
                for entry in self.names {
                    if let Some(chosen) = self.row(ui, theme, entry, name, renaming, &locked) {
                        action = Some(chosen);
                    }
                }
            });
        ui.add_space(4.);
        ui.horizontal(|ui| {
            let (icon, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
            let stroke = Stroke::new(1.5, color(theme.muted));
            let center = icon.center();
            ui.painter().circle_stroke(center, 8., stroke);
            ui.painter()
                .line_segment([center - vec2(0., 0.5), center + vec2(0., 4.)], stroke);
            ui.painter()
                .circle_filled(center - vec2(0., 3.5), 1.1, stroke.color);
            ui.add(Label::new(RichText::new(self.note).color(color(theme.muted))).wrap());
        });
        action
    }

    /// The field and its buttons. Returns true to save the typed name.
    fn name_row(
        &self,
        ui: &mut Ui,
        theme: &Theme,
        name: &mut String,
        renaming: &mut Option<String>,
    ) -> bool {
        let button = vec2(140., COMPACT_BUTTON_HEIGHT);
        let mut save = false;
        ui.horizontal(|ui| {
            let buttons = if renaming.is_some() { 2. } else { 1. };
            let reserved = buttons * (button.x + ui.spacing().item_spacing.x);
            let width = (ui.available_width() - reserved).max(100.);
            let (hint, label) = if renaming.is_some() {
                (format!("Rename {}", self.noun), "Save name".to_owned())
            } else {
                (
                    format!("New {} name", self.noun),
                    format!("+ Create {}", self.noun),
                )
            };
            let input = ui.add(field::text(theme, name, width).hint(&hint).limit(40));
            if ui.data_mut(|data| data.remove_temp::<bool>(focus_id(self.heading)).is_some()) {
                input.request_focus();
            }
            let enter = input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let button_ui = buttons::primary_button(label, theme).min_size(button);
            save = ui.add_enabled(self.valid, button_ui).clicked() || (self.valid && enter);
            if renaming.is_some()
                && ui
                    .add(buttons::cancel_button(theme).min_size(button))
                    .clicked()
            {
                *renaming = None;
                name.clear();
            }
        });
        save
    }

    fn row(
        &self,
        ui: &mut Ui,
        theme: &Theme,
        entry: &str,
        name: &mut String,
        renaming: &mut Option<String>,
        locked: &impl Fn(&str) -> Option<&'static str>,
    ) -> Option<Action> {
        let (card, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
        let editing = renaming.as_deref() == Some(entry);
        paint_card(ui, theme, card, CARD_RADIUS, false, false);
        if editing {
            ui.painter().rect_stroke(
                card,
                CARD_RADIUS,
                Stroke::new(1., color(theme.accent)),
                StrokeKind::Inside,
            );
        }
        let square = |right: f32| {
            Rect::from_center_size(
                pos2(card.right() - right - 16., card.center().y),
                Vec2::splat(COMPACT_BUTTON_HEIGHT),
            )
        };
        let (delete, rename) = (square(10.), square(50.));
        let icon =
            Rect::from_center_size(pos2(card.left() + 26., card.center().y), Vec2::splat(20.));
        downloads::draw_icon(ui, theme, Icon::Folder, icon, theme.muted);
        let label = Rect::from_min_max(
            pos2(card.left() + 50., card.top()),
            pos2(rename.left() - 12., card.bottom()),
        );
        let text = ui.painter().layout_no_wrap(
            entry.to_owned(),
            buttons::primary_font(1.),
            color(theme.text),
        );
        let text = buttons::centered_galley(ui, text);
        ui.painter().with_clip_rect(label).galley(
            pos2(label.left(), label.center().y - text.size().y / 2.),
            text,
            color(theme.text),
        );
        ui.interact(label, ui.id().with(("name", entry)), Sense::hover())
            .on_hover_text(entry);
        if buttons::icon_action(
            ui,
            theme,
            rename,
            Icon::Pencil,
            false,
            &format!("Rename {entry}"),
        )
        .clicked()
        {
            *renaming = Some(entry.to_owned());
            *name = entry.to_owned();
            ui.data_mut(|data| data.insert_temp(focus_id(self.heading), true));
        }
        let reason = locked(entry);
        // Not `add_enabled_ui`, which would add another gap below the row.
        let mut delete_ui = ui.new_child(UiBuilder::new().max_rect(delete));
        if reason.is_some() {
            delete_ui.disable();
        }
        let tip = format!("Delete {entry}");
        let delete = buttons::icon_action(&mut delete_ui, theme, delete, Icon::Trash, true, &tip)
            .on_disabled_hover_text(reason.unwrap_or_default());
        delete.clicked().then(|| Action::Delete(entry.to_owned()))
    }
}
fn focus_id(heading: &str) -> Id {
    Id::new(("names-focus", heading))
}
