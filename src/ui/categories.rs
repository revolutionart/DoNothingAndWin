use super::*;
impl Workspace {
    fn category_is_empty(&self, category: &str) -> bool {
        // Hidden projects still belong to their category.
        !self
            .prefs
            .project_category_assignments
            .values()
            .any(|value| value == category)
    }
    fn rename_category(&mut self, old: &str, new: &str) {
        rename_category(&mut self.prefs, old, new);
        if self.category_filter.as_deref() == Some(old) {
            self.category_filter = Some(new.to_owned());
        }
        self.persist();
    }
    fn remove_empty_category(&mut self, category: &str) {
        if !self.category_is_empty(category) {
            return;
        }
        self.prefs
            .project_categories
            .retain(|value| value != category);
        if self.category_filter.as_deref() == Some(category) {
            self.category_filter = None;
            self.project_scroll = 0.;
        }
        self.persist();
    }
    pub(super) fn project_category_menu(&mut self, ui: &mut Ui, path: &str) {
        menu::submenu(ui, "Categories", |ui| {
            let current = self
                .prefs
                .project_category_assignments
                .get(path)
                .cloned()
                .unwrap_or_default();
            for category in self.prefs.project_categories.clone() {
                if buttons::selectable(ui, current == category, &category)
                    .clone()
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    self.prefs
                        .project_category_assignments
                        .insert(path.into(), category);
                    self.persist();
                    ui.close();
                }
            }
            if !self.prefs.project_categories.is_empty() {
                ui.separator();
            }
            if ui
                .add(buttons::secondary_button("Add"))
                .clone()
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                self.category_name.clear();
                self.category_add_project = Some(path.to_owned());
                ui.close();
            }
            if !current.is_empty()
                && ui
                    .add(buttons::secondary_button("Remove from category"))
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
            {
                self.prefs.project_category_assignments.remove(path);
                self.persist();
                ui.close();
            }
        });
    }
    /// `renaming` is the category that may keep its own name.
    fn valid_category_name(&self, name: &str, renaming: Option<&str>) -> bool {
        !name.is_empty()
            && ![
                "all projects",
                "pinned",
                "none",
                "default",
                "none / default",
            ]
            .contains(&name.to_lowercase().as_str())
            && !self
                .prefs
                .project_categories
                .iter()
                .any(|s| Some(s.as_str()) != renaming && s.eq_ignore_ascii_case(name))
    }
    fn add_project_category_dialog(&mut self, ctx: &Context, path: &str) {
        let mut open = true;
        let mut added = false;
        dialog::show(
            ctx,
            &self.theme.clone(),
            "add-project-category",
            "Add category",
            "Create a category and add this project to it.",
            &mut open,
            |ui| {
                let input = ui.add(
                    field::text(&self.theme, &mut self.category_name, ui.available_width())
                        .hint("Category name")
                        .limit(40),
                );
                let name = self.category_name.trim().to_owned();
                let valid = self.valid_category_name(&name, None);
                let enter = input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if dialog::footer(ui, &self.theme, "Add", valid, false) || (valid && enter) {
                    self.prefs.project_categories.push(name.clone());
                    self.prefs
                        .project_category_assignments
                        .insert(path.to_owned(), name);
                    self.persist();
                    added = true;
                }
            },
        );
        if !open || added {
            self.category_add_project = None;
            self.category_name.clear();
        }
    }
    pub(super) fn category_tabs(&mut self, ui: &mut Ui, c: &Canvas, y: f32) {
        let rect = c.rect([271., y, c.width - 303., FILTER_ROW_HEIGHT]);
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.horizontal(|ui| {
                let tab_width = ui.available_width().max(150.);
                ui.allocate_ui_with_layout(
                    vec2(tab_width, FILTER_ROW_HEIGHT),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        AppScrollArea::horizontal(&self.theme)
                            .id_salt("project-category-tabs")
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if buttons::tab(ui, &self.theme,
                                            !self.pinned_only && self.category_filter.is_none(),
                                            "All projects", 0.,
                                        )
                                        .clone()
                                        .on_hover_cursor(CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        self.pinned_only = false;
                                        self.category_filter = None;
                                        self.project_scroll = 0.;
                                    }
                                    if buttons::tab(ui, &self.theme,
                                            self.pinned_only,
                                            format!(
                                                "Pinned ({})",
                                                self.projects
                                                    .iter()
                                                    .filter(|p| p.pinned
                                                        && self.project_visible(&p.path))
                                                    .count()
                                            ), 0.,
                                        )
                                        .clone()
                                        .on_hover_cursor(CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        self.pinned_only = true;
                                        self.category_filter = None;
                                        self.project_scroll = 0.;
                                    }
                                    if !self.prefs.project_categories.is_empty() {
                                        let categories: Vec<_> = self
                                            .prefs
                                            .project_categories
                                            .iter()
                                            .map(|s| (s.clone(), s.clone()))
                                            .collect();
                                        for (key, label) in categories {
                                            let count = self
                                                .projects
                                                .iter()
                                                .filter(|p| self.project_visible(&p.path))
                                                .filter(|p| {
                                                    self.prefs
                                                        .project_category_assignments
                                                        .get(&p.path)
                                                        .map(String::as_str)
                                                        .unwrap_or("")
                                                        == key
                                                })
                                                .count();
                                            let tab = buttons::tab(ui, &self.theme,
                                                    self.category_filter.as_ref() == Some(&key),
                                                    format!("{label} ({count})"), 0.,
                                                )
                                                .clone()
                                                .on_hover_cursor(CursorIcon::PointingHand);
                                            let empty = self.category_is_empty(&key);
                                            menu::context(&self.theme, &tab).show(|ui| {
                                                if ui.add_enabled(empty, buttons::secondary_button("Remove category"))
                                                    .on_disabled_hover_text("Move all projects out of this category first, including hidden projects.")
                                                    .on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                                    self.remove_empty_category(&key);
                                                    ui.close();
                                                }
                                            });
                                            if tab.on_hover_text("Right-click to remove an empty category.").clicked()
                                            {
                                                self.pinned_only = false;
                                                self.category_filter = Some(key);
                                                self.project_scroll = 0.;
                                            }
                                        }
                                    }
                                });
                            });
                    },
                );
            });
        });
    }
    pub(super) fn category_dialog(&mut self, ctx: &Context) {
        if let Some(path) = self.category_add_project.clone() {
            self.add_project_category_dialog(ctx, &path);
            return;
        }
        if !self.category_manager {
            return;
        }
        let mut open = true;
        dialog::show(
            ctx,
            &self.theme.clone(),
            "project-categories",
            "Project categories",
            "Organize projects without moving their files.",
            &mut open,
            |ui| {
                let theme = self.theme.clone();
                let typed = self.category_name.trim().to_owned();
                let old = self.category_renaming.clone();
                let mut name = std::mem::take(&mut self.category_name);
                let mut renaming = old.clone();
                let action = names::Names {
                    noun: "category",
                    heading: "Categories",
                    names: &self.prefs.project_categories,
                    empty: "No categories yet. Create one above, then use a project's menu to move it.",
                    note: "Only empty categories can be deleted. Hidden projects still count.",
                    message: None,
                    valid: self.valid_category_name(&typed, old.as_deref()),
                }
                .show(ui, &theme, &mut name, &mut renaming, |category| {
                    (!self.category_is_empty(category)).then_some(
                        "Move all projects out of this category first, including hidden projects.",
                    )
                });
                self.category_name = name;
                self.category_renaming = renaming;
                match action {
                    Some(names::Action::Save) => {
                        if let Some(old) = old {
                            self.rename_category(&old, &typed);
                        } else {
                            self.prefs.project_categories.push(typed);
                            self.persist();
                        }
                        self.category_renaming = None;
                        self.category_name.clear();
                    }
                    Some(names::Action::Delete(category)) => {
                        self.remove_empty_category(&category);
                        if self.category_renaming.as_ref() == Some(&category) {
                            self.category_renaming = None;
                            self.category_name.clear();
                        }
                    }
                    None => {}
                }
            },
        );
        self.category_manager = open;
        if !open {
            self.category_renaming = None;
            self.category_name.clear();
        }
    }
}

/// Renames a category in place, together with the projects assigned to it.
fn rename_category(prefs: &mut Preferences, old: &str, new: &str) {
    for name in prefs
        .project_categories
        .iter_mut()
        .chain(prefs.project_category_assignments.values_mut())
        .filter(|name| name.as_str() == old)
    {
        *name = new.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renaming_a_category_keeps_its_place_and_its_projects() {
        let mut prefs = Preferences {
            project_categories: vec!["Games".into(), "Tests".into()],
            ..Default::default()
        };
        let assigned = &mut prefs.project_category_assignments;
        assigned.insert("a".into(), "Games".into());
        assigned.insert("b".into(), "Tests".into());
        rename_category(&mut prefs, "Games", "Released");
        assert_eq!(prefs.project_categories, ["Released", "Tests"]);
        assert_eq!(prefs.project_category_assignments["a"], "Released");
        assert_eq!(prefs.project_category_assignments["b"], "Tests");
    }
}
