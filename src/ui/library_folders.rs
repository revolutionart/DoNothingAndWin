use super::*;
use engine_workspace::library_organization::{FolderFilter, Organization};

#[derive(Default)]
pub(super) struct FolderView {
    pub filter: FolderFilter,
    pub show_hidden: bool,
    manager: bool,
    name: String,
    renaming: Option<String>,
    add_item: Option<String>,
    error: Option<String>,
}

const FOLDER_WIDTH: f32 = 210.;
const TOOLBAR_GAP: f32 = 12.;
const MANAGE_FOLDERS: &str = "Manage folders";

/// "Folder", with its capital centered like the labels of the controls next to it.
fn folder_label(ui: &Ui, theme: &Theme) -> std::sync::Arc<egui::Galley> {
    let font = FontId::proportional(COMPACT_BUTTON_FONT_SIZE);
    let tint = color(theme.text);
    let label = ui.painter().layout_no_wrap("Folder".to_owned(), font, tint);
    buttons::centered_galley(ui, label)
}

impl Workspace {
    pub(super) fn library_organization(&self) -> Organization {
        self.session
            .as_ref()
            .and_then(|session| self.prefs.library_organization.get(&session.account_id))
            .cloned()
            .unwrap_or_default()
    }

    fn change_library_organization(
        &mut self,
        change: impl FnOnce(&mut Organization) -> Result<(), String>,
    ) -> Result<(), String> {
        let account = &self
            .session
            .as_ref()
            .ok_or("Connect your Epic account first.")?
            .account_id;
        change(
            self.prefs
                .library_organization
                .entry(account.clone())
                .or_default(),
        )?;
        self.persist();
        Ok(())
    }

    /// The width `library_folder_toolbar` takes.
    pub(super) fn library_folder_toolbar_width(&self, ui: &Ui) -> f32 {
        let label = folder_label(ui, &self.theme).size().x;
        let font = buttons::primary_font(1.);
        let text = MANAGE_FOLDERS.to_owned();
        let button = ui.painter().layout_no_wrap(text, font, Color32::WHITE);
        let button = button.size().x + 2. * buttons::HORIZONTAL_PADDING;
        label + FOLDER_WIDTH + button + 2. * TOOLBAR_GAP
    }

    pub(super) fn library_folder_toolbar(&mut self, ui: &mut Ui, keys: &[String]) {
        let org = self.library_organization();
        let show_hidden = self.library.organization.show_hidden;
        let count = |filter: &FolderFilter| {
            keys.iter()
                .filter(|key| org.matches(key, filter, show_hidden))
                .count()
        };
        let selected = match &self.library.organization.filter {
            FolderFilter::All => "All items",
            FolderFilter::Unfiled => "Unfiled",
            FolderFilter::Folder(name) => name,
        }
        .to_owned();
        buttons::compact_style(ui);
        ui.spacing_mut().item_spacing.x = TOOLBAR_GAP;
        let label = folder_label(ui, &self.theme);
        let (rect, _) =
            ui.allocate_exact_size(vec2(label.size().x, COMPACT_BUTTON_HEIGHT), Sense::hover());
        let origin = pos2(rect.left(), rect.center().y - label.size().y / 2.);
        ui.painter().galley(origin, label, color(self.theme.text));
        AppComboBox::new(&self.theme, "library-folder-filter")
            .bounded_width(FOLDER_WIDTH)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                buttons::selectable_value(
                    ui,
                    &mut self.library.organization.filter,
                    FolderFilter::All,
                    format!("All items ({})", count(&FolderFilter::All)),
                );
                buttons::selectable_value(
                    ui,
                    &mut self.library.organization.filter,
                    FolderFilter::Unfiled,
                    format!("Unfiled ({})", count(&FolderFilter::Unfiled)),
                );
                for name in org.folders() {
                    let filter = FolderFilter::Folder(name.clone());
                    let label = format!("{name} ({})", count(&filter));
                    buttons::selectable_value(
                        ui,
                        &mut self.library.organization.filter,
                        filter,
                        label,
                    );
                }
            });
        if ui.add(buttons::secondary_button(MANAGE_FOLDERS)).clicked() {
            self.library.organization.manager = true;
            self.library.organization.add_item = None;
            self.library.organization.renaming = None;
            self.library.organization.name.clear();
            self.library.organization.error = None;
        }
    }

    /// Switches the Library between its normal items and the hidden ones.
    pub(super) fn hidden_items_button(&mut self, ui: &mut Ui, keys: &[String]) {
        let org = self.library_organization();
        let hidden = keys.iter().filter(|key| org.is_hidden(key)).count();
        let theme = &self.theme;
        let shown = &mut self.library.organization.show_hidden;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::splat(COMPACT_BUTTON_HEIGHT), Sense::click());
        if response.clicked() {
            *shown = !*shown;
        }
        let state = buttons::state(&response);
        let (fill, outline, tint) = if *shown {
            let fill = state.fill_with(theme.accent, theme.accent_hover);
            (color(fill), fill, theme.on_accent)
        } else {
            let (fill, outline) = field::pill_colors(theme, state);
            (fill, outline, theme.danger)
        };
        let outline = if response.has_focus() {
            theme.accent_hover
        } else {
            outline
        };
        ui.painter().circle(
            rect.center(),
            rect.width() / 2. - 0.5,
            fill,
            Stroke::new(1., color(outline)),
        );
        let behind = if fill == Color32::TRANSPARENT {
            color(theme.background)
        } else {
            fill
        };
        paint_eye(ui, rect.center(), !*shown, color(tint), behind);
        let label = if *shown {
            format!("Showing {hidden} hidden. Click to go back to your Library.")
        } else {
            format!("Show hidden ({hidden})")
        };
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *shown, "Show hidden")
        });
        response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(label);
    }

    pub(super) fn library_item_menu(
        &mut self,
        ui: &mut Ui,
        picture: Rect,
        thumbnail: &Response,
        item: &engine_workspace::fab::Item,
        org: &Organization,
        show_controls: bool,
    ) {
        let key = item.key();
        let hidden = org.is_hidden(&key);
        menu::context(&self.theme, thumbnail).show(|ui| {
            self.library_item_options(ui, &key, org);
        });
        if !show_controls {
            return;
        }
        let folder_rect = Rect::from_center_size(
            pos2(picture.right() - 20., picture.top() + 88.),
            Vec2::splat(28.),
        );
        let response = folder_button(ui, folder_rect, ui.id().with((&key, "folder")), &self.theme);
        menu::button(&self.theme, &response)
            .id(ui.id().with((&key, "folder-menu")))
            .show(|ui| {
                ui.label("Move to folder");
                ui.separator();
                self.library_folder_destinations(ui, &key, org);
            });
        let eye_rect = Rect::from_center_size(
            pos2(picture.right() - 20., picture.top() + 54.),
            Vec2::splat(28.),
        );
        let eye = visibility_button(
            ui,
            eye_rect,
            ui.id().with((&key, "visibility")),
            hidden,
            &self.theme,
        );
        if eye.clicked() {
            if let Err(error) = self.change_library_organization(|org| {
                org.set_hidden(&key, !hidden);
                Ok(())
            }) {
                self.notify(error);
            }
        }
    }

    pub(super) fn library_item_options(&mut self, ui: &mut Ui, key: &str, org: &Organization) {
        ui.label(format!("Folder: {}", org.folder(key).unwrap_or("Unfiled")));
        ui.separator();
        if ui
            .add(buttons::secondary_button("Verify cached files"))
            .clicked()
        {
            if let Some(item) = self
                .library
                .cache_items()
                .iter()
                .find(|item| item.key() == key)
                .cloned()
            {
                self.start_cache_verification(
                    engine_workspace::vault_health::Selection::Item(item),
                    false,
                    ui.ctx(),
                );
            }
            ui.close();
        }
        menu::submenu(ui, "Move to folder", |ui| {
            self.library_folder_destinations(ui, key, org);
        });
    }

    fn library_folder_destinations(&mut self, ui: &mut Ui, key: &str, org: &Organization) {
        let mut destination = None;
        if buttons::selectable(ui, org.folder(key).is_none(), "Unfiled").clicked() {
            destination = Some(None);
        }
        for folder in org.folders() {
            if buttons::selectable(ui, org.folder(key) == Some(folder.as_str()), folder).clicked() {
                destination = Some(Some(folder.clone()));
            }
        }
        if let Some(folder) = destination {
            if let Err(error) =
                self.change_library_organization(|org| org.move_item(key, folder.as_deref()))
            {
                self.notify(error);
            }
            ui.close();
        }
        ui.separator();
        if ui.add(buttons::secondary_button("New folder…")).clicked() {
            self.library.organization.manager = true;
            self.library.organization.add_item = Some(key.to_owned());
            self.library.organization.name.clear();
            self.library.organization.renaming = None;
            self.library.organization.error = None;
            ui.close();
        }
    }

    pub(super) fn library_folder_dialog(&mut self, ctx: &Context) {
        if !self.library.organization.manager {
            return;
        }
        let mut open = true;
        let theme = self.theme.clone();
        dialog::show(
            ctx,
            &theme,
            "library-folders",
            "Library folders",
            "Organize your Fab library without moving files.\nFolders are saved for this Epic account on this PC.",
            &mut open,
            |ui| {
                let before = self.library.organization.renaming.clone();
                let renaming = before.clone();
                let name = self.library.organization.name.trim().to_owned();
                let org = self.library_organization();
                let view = &mut self.library.organization;
                let message = view.error.clone().or_else(|| {
                    view.add_item
                        .is_some()
                        .then(|| "The selected item will be moved into the new folder.".into())
                });
                let action = names::Names {
                    noun: "folder",
                    heading: "Folders",
                    names: org.folders(),
                    empty: "No folders yet. Create one above, then use an item's menu to move it.",
                    note: "Deleting a folder returns its items to Unfiled. Hidden items stay hidden.",
                    message: message.as_deref(),
                    valid: !name.is_empty(),
                }
                .show(ui, &theme, &mut view.name, &mut view.renaming, |_| None);
                if view.renaming != before {
                    view.add_item = None;
                    view.error = None;
                }
                match action {
                    Some(names::Action::Save) => {
                        let add_item = self.library.organization.add_item.clone();
                        let mut saved_name = String::new();
                        let result = self.change_library_organization(|org| {
                            saved_name = if let Some(old) = &renaming {
                                org.rename_folder(old, &name)?
                            } else {
                                org.create_folder(&name)?
                            };
                            if let Some(key) = &add_item {
                                org.move_item(key, Some(&saved_name))?;
                            }
                            Ok(())
                        });
                        match result {
                            Ok(()) => {
                                if renaming.as_ref().is_some_and(|old| {
                                    self.library.organization.filter
                                        == FolderFilter::Folder(old.clone())
                                }) || add_item.is_some()
                                {
                                    self.library.organization.filter =
                                        FolderFilter::Folder(saved_name);
                                }
                                self.library.organization.name.clear();
                                self.library.organization.renaming = None;
                                self.library.organization.add_item = None;
                                self.library.organization.error = None;
                            }
                            Err(error) => self.library.organization.error = Some(error),
                        }
                    }
                    Some(names::Action::Delete(folder)) => {
                        match self.change_library_organization(|org| {
                            org.delete_folder(&folder);
                            Ok(())
                        }) {
                            Ok(()) => {
                                let view = &mut self.library.organization;
                                if view.filter == FolderFilter::Folder(folder.clone()) {
                                    view.filter = FolderFilter::Unfiled;
                                }
                                if view.renaming.as_ref() == Some(&folder) {
                                    view.renaming = None;
                                    view.name.clear();
                                }
                            }
                            Err(error) => self.library.organization.error = Some(error),
                        }
                    }
                    None => {}
                }
            },
        );
        self.library.organization.manager = open;
    }
}

impl FolderView {
    pub(super) fn preview(&mut self, step: usize) {
        self.show_hidden = step >= 3;
        self.manager = step == 4;
    }
}

/// `behind` is the color under the eye. It separates the eye from the line that crosses it.
fn paint_eye(ui: &Ui, center: Pos2, crossed: bool, tint: Color32, behind: Color32) {
    let painter = ui.painter();
    for direction in [-1., 1.] {
        painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
            [
                center + vec2(-9., 0.),
                center + vec2(-4., direction * 8.),
                center + vec2(4., direction * 8.),
                center + vec2(9., 0.),
            ],
            false,
            Color32::TRANSPARENT,
            Stroke::new(1.6, tint),
        ));
    }
    painter.circle_filled(center, 2.8, tint);
    if crossed {
        let slash = [center + vec2(-8., 9.), center + vec2(8., -9.)];
        painter.line_segment(slash, Stroke::new(4.5, behind));
        painter.line_segment(slash, Stroke::new(1.8, tint));
    }
}

/// Visibility is a direct action; its icon shows the current state.
fn visibility_button(ui: &mut Ui, rect: Rect, id: Id, hidden: bool, theme: &Theme) -> Response {
    let label = if hidden {
        "Show in Library"
    } else {
        "Hide from Library"
    };
    let (response, fill, tint) = thumbnail_circle_button(ui, rect, id, label, theme);
    paint_eye(ui, rect.center(), hidden, tint, fill);
    response.on_hover_text(label)
}

fn thumbnail_circle_button(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    label: &str,
    theme: &Theme,
) -> (Response, Color32, Color32) {
    let response = ui
        .interact(rect, id, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    let fill = color(buttons::state(&response).fill(theme.control()));
    let tint = color(theme.text);
    let painter = ui.painter();
    painter.circle_filled(rect.center(), 14., fill);
    if response.has_focus() {
        painter.circle_stroke(rect.center(), 15., Stroke::new(1.5, color(theme.accent)));
    }
    (response, fill, tint)
}

fn folder_button(ui: &mut Ui, rect: Rect, id: Id, theme: &Theme) -> Response {
    let (response, _, tint) = thumbnail_circle_button(ui, rect, id, "Move to folder", theme);
    let center = rect.center();
    let points = [
        (-8., -6.),
        (-2., -6.),
        (1., -3.),
        (8., -3.),
        (8., 6.),
        (-8., 6.),
    ]
    .into_iter()
    .map(|(x, y)| center + vec2(x, y))
    .collect();
    ui.painter()
        .add(Shape::closed_line(points, Stroke::new(1.6, tint)));
    response.on_hover_text("Move to folder")
}
