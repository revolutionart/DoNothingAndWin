use super::*;
use engine_workspace::engine_update::{self, InstalledBuild};

/// A small label in the corner of an engine card, placed by its top right point.
fn card_badge(
    ui: &Ui,
    c: &Canvas,
    [right, top]: [f32; 2],
    label: &str,
    text: Color32,
    fill: Color32,
) {
    let font = FontId::proportional(14. * c.scale());
    let label = ui.painter().layout_no_wrap(label.to_owned(), font, text);
    let width = label.size().x / c.scale() + 24.;
    let rect = c.rect([right - width, top, width, 26.]);
    ui.painter().rect_filled(rect, 5. * c.scale(), fill);
    ui.painter()
        .galley(rect.center() - label.size() / 2., label, text);
}
/// The plugin button on an engine card. It names the updates instead when there are any.
fn plugin_button_label(updates: usize) -> String {
    match updates {
        0 => "Plugins".into(),
        1 => "1 plugin update".into(),
        count => format!("{count} plugin updates"),
    }
}
impl Workspace {
    pub(super) fn engine_preview(&self) -> Option<&Release> {
        self.snapshot
            .releases
            .iter()
            .filter(|r| {
                r.preview
                    && r.platform == "Windows"
                    && !self.release_is_installed(r)
                    && (!super::transfers::preview_branch_installed(r, &self.engines)
                        || self.preview_update_target(r).is_some())
            })
            .filter_map(|r| EngineVersion::parse(&r.app).map(|version| (r, version)))
            .max_by(|(_, left), (_, right)| left.cmp(right))
            .map(|(release, _)| release)
    }

    pub(super) fn preview_update_target(&self, release: &Release) -> Option<Installation> {
        self.engines
            .iter()
            .filter(|engine| {
                self.workspace_cache.engines.get(&engine.path) == Some(&true)
                    && engine_update::validate_release(
                        engine,
                        self.workspace_cache.engine_builds.get(&engine.path),
                        release,
                    )
                    .is_ok()
            })
            .min_by_key(|engine| engine.path != self.prefs.default_engine)
            .cloned()
    }

    /// A release that replaces an installed preview in its own folder: a newer
    /// preview, or the final release of the same version.
    pub(super) fn updates_installed_preview(&self, release: &Release) -> bool {
        self.preview_update_target(release).is_some_and(|engine| {
            release.preview
                || self
                    .workspace_cache
                    .engine_builds
                    .get(&engine.path)
                    .is_some_and(|build| build.preview)
        })
    }

    pub(super) fn has_engine_updates(&self) -> bool {
        engine_updates_available(
            &self.engines,
            &self.snapshot.releases,
            &self.workspace_cache.engine_builds,
            |engine| {
                if self.demo {
                    Some(true)
                } else {
                    self.workspace_cache.engines.get(&engine.path).copied()
                }
            },
        )
    }

    pub(super) fn show_plugins(&mut self, i: usize) {
        if self.plugin_work.mutating {
            return;
        }
        let checked = self.library.catalogue.rows(&self.engines[i].path);
        self.plugin_work.status = if checked.is_empty() {
            "Check for updates for this engine version".into()
        } else {
            engine_workspace::plugins::check_summary(checked)
        };
        self.plugin_engine = Some(i);
        self.plugin_search.clear();
        self.plugin_updates_only = false;
        self.plugins = if self.demo {
            Vec::new()
        } else {
            engine_workspace::plugins::installed(Path::new(&self.engines[i].path))
        };
        // Never show an old comparison against a newly edited/replaced descriptor.
        self.library
            .catalogue
            .retain_installed(&self.engines[i].path, &self.plugins);
        if !self.demo {
            self.workspace_cache.invalidate();
            self.plugin_counts
                .insert(self.engines[i].path.clone(), self.plugins.len());
        }
    }
    pub(super) fn engine_card(&mut self, ui: &mut Ui, c: &Canvas, i: usize, r: [f32; 4]) {
        let engine = self.engines[i].clone();
        let installed = self.workspace_cache.engines.get(&engine.path).copied();
        let (status, update) = engine_card_status(
            if self.demo { Some(true) } else { installed },
            &engine,
            self.workspace_cache.engine_builds.get(&engine.path),
            &self.snapshot.releases,
        );
        let update_version = update.map(Release::version_label);
        let update_release = update.cloned();
        let status = update_version
            .as_ref()
            .map(|version| {
                if update.is_some_and(|release| release.preview) {
                    format!("{version} available")
                } else {
                    format!("Update available - UE{version}")
                }
            })
            .unwrap_or_else(|| status.to_owned());
        let active = self.engine_operation(&engine.path);
        let status = match &active {
            Some((kind, progress)) => engine_activity::status(*kind, progress),
            None => status,
        };
        let [x, y, w, _] = r;
        let status_y = y + 75.;
        let selected = if self.prefs.default_engine.is_empty() {
            i == 0
        } else {
            engine.path == self.prefs.default_engine
        };
        let card_response = engine_order::drag_response(ui, c.rect(r), &engine.path);
        let drop_target = card_response
            .dnd_hover_payload::<engine_order::EngineCardDrag>()
            .is_some_and(|drag| drag.path != engine.path);
        if let Some(drag) = card_response.dnd_release_payload::<engine_order::EngineCardDrag>() {
            if engine_order::move_card(
                &self.engines,
                &mut self.prefs.engine_card_order,
                &drag.path,
                &engine.path,
            ) {
                self.persist();
                ui.ctx().request_repaint();
            }
        }
        let t = self.theme.clone();
        let has_update = update_version.is_some();
        let hovered = ui.is_enabled() && ui.rect_contains_pointer(c.rect(r));
        // The card brightens on hover, which also marks the card as movable.
        paint_card(
            ui,
            &t,
            c.rect(r),
            CARD_RADIUS * c.scale(),
            hovered,
            has_update,
        );
        if selected && self.prefs.show_default_engine_border {
            // The blue bottom edge marks the default engine. It follows the rounded corners.
            let card = c.rect(r);
            let edge = card.with_min_y(card.bottom() - 5. * c.scale());
            ui.painter().with_clip_rect(edge).rect_filled(
                card,
                CARD_RADIUS * c.scale(),
                color(t.accent),
            );
        }
        if drop_target {
            ui.painter().rect_stroke(
                c.rect(r),
                CARD_RADIUS * c.scale(),
                Stroke::new(3. * c.scale(), color(t.accent_hover)),
                StrokeKind::Inside,
            );
        }
        let v = EngineVersion::parse(&engine.version)
            .map(|v| v.to_string())
            .unwrap_or(engine.version.clone());
        let preview = self
            .workspace_cache
            .engine_builds
            .get(&engine.path)
            .and_then(|build| {
                engine_preview::installed_preview_label(&build.id, &self.snapshot.releases)
                    .or_else(|| build.preview.then(|| "Preview".to_owned()))
            });
        let custom = EngineVersion::parse(&engine.association).is_none()
            && self
                .engines
                .iter()
                .any(|other| other.version == engine.version && other.path != engine.path);
        let qualifier = preview
            .clone()
            .or_else(|| custom.then(|| "Custom".to_owned()));
        let tx = x + ENGINE_CARD_TEXT;
        let (version_rect, version_label) =
            self.engine_heading(ui, c, r, &v, preview.as_deref(), &v);
        let version_painter = ui.painter().with_clip_rect(version_rect);
        if let (None, Some(label)) = (&preview, &qualifier) {
            version_painter.text(
                pos2(
                    version_label.right() + 7. * c.scale(),
                    version_label.center().y,
                ),
                Align2::LEFT_CENTER,
                label,
                buttons::primary_font(c.scale()),
                color(t.muted),
            );
        }
        ui.interact(
            version_rect,
            Id::new(("engine-version-tip", i)),
            Sense::hover(),
        )
        .on_hover_text(format!(
            "{v}{}{}\n{}",
            qualifier
                .map(|label| format!(" {label}"))
                .unwrap_or_default(),
            if selected { " - default engine" } else { "" },
            engine.path
        ));
        if let Some(label) = &preview {
            let tint = color(t.warning);
            card_badge(
                ui,
                c,
                [x + w - 12., y + 12.],
                label,
                tint,
                tint.gamma_multiply(0.18),
            );
        }
        let status_color = if active.is_some() {
            t.accent
        } else if update_version.is_some() {
            t.warning
        } else if self.demo || installed == Some(true) {
            t.success
        } else if installed == Some(false) {
            t.warning
        } else {
            t.muted
        };
        c.circle(ui, tx + 7., status_y, 7., status_color);
        let status_width = ui
            .painter()
            .layout_no_wrap(
                status.clone(),
                FontId::proportional(14. * c.scale()),
                color(t.muted),
            )
            .size()
            .x
            / c.scale();
        let mut status_text_color = t.muted;
        if let Some(version) = update_version.as_ref().filter(|_| active.is_none()) {
            let response = ui
                .interact(
                    c.rect([tx + 24., status_y - 14., status_width + 6., 28.]),
                    Id::new(("engine-update", &engine.path)),
                    Sense::click(),
                )
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(format!(
                    "Unreal Engine {version} is available. View engine releases."
                ));
            status_text_color = if response.hovered() {
                t.text
            } else {
                t.warning
            };
            if response.clicked() {
                self.page = Page::Engines;
            }
        }
        c.text(
            ui,
            tx + 27.,
            status_y,
            &status,
            14.,
            false,
            status_text_color,
            Align2::LEFT_CENTER,
        );
        // The actions sit in their own row under a divider.
        let action_y = y + 107.;
        match &active {
            Some((_, progress)) => self.engine_card_progress(ui, c, r, progress),
            None => c.line(ui, [x + 12., y + 98.], [x + w - 12., y + 98.], t.border),
        }
        let plugin_updates: Vec<_> = self
            .library
            .catalogue
            .rows(&engine.path)
            .iter()
            .filter(|row| row.has_update())
            .map(|row| row.plugin.name.clone())
            .collect();
        let has_plugin_updates = !plugin_updates.is_empty();
        let menu_rect = [x + w - 44., action_y, 32., 32.];
        let launch_rect = [menu_rect[0] - 84., action_y, 78., 32.];
        let installed_plugins = if self.demo {
            Some([8, 5, 3][i % 3])
        } else {
            self.plugin_counts.get(&engine.path).copied()
        };
        let mut tip = match installed_plugins {
            Some(1) => "1 plugin installed".to_owned(),
            Some(count) => format!("{count} plugins installed"),
            None => "Manage plugins".to_owned(),
        };
        if has_plugin_updates {
            tip += &format!("\nUpdates available:\n{}", plugin_updates.join("\n"));
        }
        let response = c
            .outline_button(
                ui,
                ("manage", i),
                [x + 12., action_y],
                &plugin_button_label(plugin_updates.len()),
                Icon::Puzzle,
                has_plugin_updates.then_some(t.warning),
            )
            .on_hover_text(tip);
        if response
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.show_plugins(i);
            self.plugin_updates_only = self
                .library
                .catalogue
                .rows(&engine.path)
                .iter()
                .any(|row| row.has_update());
            self.check_plugins(ui.ctx().clone());
        }
        let action_clicked = if active.is_some() {
            // The engine cannot start while its files change.
            if c.button(
                ui,
                ("engine-details", i),
                button_slot(launch_rect),
                "Details",
                None,
                false,
            ) {
                self.page = Page::Downloads;
            }
            false
        } else if update_release.is_some() {
            c.update_button(ui, ("update-engine", i), button_slot(launch_rect))
        } else {
            c.button(
                ui,
                ("launch", i),
                button_slot(launch_rect),
                "Launch",
                None,
                selected,
            )
        };
        if action_clicked {
            if let Some(release) = update_release {
                self.start_engine_update(engine.clone(), release, ui.ctx().clone());
            } else {
                self.launch_engine(i);
            }
        }
        let response =
            engine_activity::engine_card_menu(ui, c, menu_rect, ("engine-actions", &engine.path));
        menu::button(&self.theme, &response).show(|ui| self.engine_actions_menu(ui, i));
        menu::context(&self.theme, &card_response).show(|ui| self.engine_actions_menu(ui, i));
    }
    /// Artwork and version at the top of an engine card. Returns where the version may draw
    /// and where its text ended up.
    pub(super) fn engine_heading(
        &mut self,
        ui: &Ui,
        c: &Canvas,
        [x, y, w, _]: [f32; 4],
        version: &str,
        preview: Option<&str>,
        label: &str,
    ) -> (Rect, Rect) {
        self.engine_art(
            ui,
            c.rect([x + 12., y + 12., ENGINE_ART, ENGINE_ART]),
            version,
            preview,
        );
        let tx = x + ENGINE_CARD_TEXT;
        c.text(
            ui,
            tx,
            y + 22.,
            "Unreal Engine",
            14.,
            false,
            self.theme.muted,
            Align2::LEFT_CENTER,
        );
        let area = c.rect([tx, y + 31., x + w - 16. - tx, 32.]);
        let text = ui.painter().with_clip_rect(area).text(
            c.point(tx, y + 47.),
            Align2::LEFT_CENTER,
            label,
            FontId::new(24. * c.scale(), FontFamily::Name("semibold".into())),
            color(self.theme.text),
        );
        (area, text)
    }
    /// Epic's picture of a version, else our own, else a plain tile.
    fn engine_art(&mut self, ui: &Ui, rect: Rect, version: &str, preview: Option<&str>) {
        let corners = CornerRadius::same(8);
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
        if self.engine_art_loading() {
            ui.painter()
                .rect_filled(rect, corners, color(self.theme.control()));
            return;
        }
        let mut numbers = version.split('.').map(str::parse::<u64>);
        if let (Some(Ok(major)), Some(Ok(minor))) = (numbers.next(), numbers.next())
            && let Some(texture) = engine_workspace::engine_art::names(major, minor, preview)
                .iter()
                .find_map(|name| self.textures.get(&workspace_cache::engine_art_key(name)))
        {
            paint_thumbnail(ui, texture, rect, uv, corners);
            return;
        }
        let short = version.split('.').take(2).collect::<Vec<_>>().join(".");
        let key = format!("engine-art-own:{short}");
        if !self.textures.contains_key(&key)
            && let Some(image) = engine_workspace::engine_art::picture(&short)
        {
            let image = workspace_cache::color_image(&image);
            let texture = ui.ctx().load_texture(&key, image, TextureOptions::LINEAR);
            self.textures.insert(key.clone(), texture);
        }
        if let Some(texture) = self.textures.get(&key) {
            paint_thumbnail(ui, texture, rect, uv, corners);
            return;
        }
        let texture = self
            .textures
            .entry("engine-art-plain".to_owned())
            .or_insert_with(|| {
                let pixels = (0..64)
                    .map(|x| {
                        Color32::from_rgb(7, 52, 138).lerp_to_gamma(Color32::BLACK, x as f32 / 48.)
                    })
                    .collect();
                let image = ColorImage::new([64, 1], pixels);
                ui.ctx()
                    .load_texture("engine-art-plain", image, TextureOptions::LINEAR)
            });
        paint_thumbnail(ui, texture, rect, uv, corners);
        let size = rect.width();
        for (text, y, scale) in [(short, 0.46, 0.34), ("UNREAL ENGINE".to_owned(), 0.72, 0.1)] {
            ui.painter().text(
                pos2(rect.center().x, rect.top() + size * y),
                Align2::CENTER_CENTER,
                text,
                FontId::new(size * scale, FontFamily::Name("semibold".into())),
                Color32::WHITE,
            );
        }
    }
    fn engine_actions_menu(&mut self, ui: &mut Ui, i: usize) {
        let engine = self.engines[i].clone();
        ui.set_min_width(174.);
        if ui
            .add(buttons::secondary_button("Options"))
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.engine_options = Some(engine.clone());
            ui.close();
        }
        if ui
            .add(buttons::secondary_button("Set as default"))
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.prefs.default_engine = engine.path.clone();
            self.launch_path = Some(engine.path.clone());
            self.persist();
            ui.close();
        }
        if ui
            .add_enabled(!self.demo, buttons::secondary_button("Create Shortcut"))
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            match platform::create_engine_shortcut(&engine) {
                Ok(path) => self.notify(format!("Desktop shortcut created: {}", path.display())),
                Err(e) => self.notify(e),
            }
            ui.close();
        }
        if ui
            .add_enabled(!self.demo, buttons::secondary_button("Show in Folder"))
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            if let Err(e) = platform::open_external(&engine.path) {
                self.notify(e);
            }
            ui.close();
        }
        if ui
            .add(buttons::secondary_button("Manage Plugins"))
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.show_plugins(i);
            self.check_plugins(ui.ctx().clone());
            ui.close();
        }
        ui.separator();
        if ui
            .add_enabled(
                !self.demo && !self.transfer.busy() && !self.plugin_work.mutating,
                buttons::secondary_button("Remove"),
            )
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.engine_remove = Some(engine.clone());
            ui.close();
        }
        if ui
            .add_enabled(
                !self.demo && !self.transfer.busy() && !self.plugin_work.mutating,
                buttons::secondary_button("Verify"),
            )
            .clone()
            .on_hover_cursor(CursorIcon::PointingHand)
            .clicked()
        {
            self.start_maintenance(engine.clone(), false, ui.ctx().clone());
            ui.close();
        }
    }
    pub(super) fn library_page(&mut self, ui: &mut Ui, c: &Canvas) {
        if !self.demo {
            self.real_library_page(ui, c);
            return;
        }
        let area = c.rect([266., 109., c.width - 292., c.height - 159.]);
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            AppScrollArea::vertical(&self.theme)
                .id_salt("library-scroll")
                .show(ui, |ui| {
                    let local = Canvas {
                        origin: ui.cursor().min - vec2(266., 109.),
                        width: c.width - 12.,
                        height: c.height,
                        sx: 1.,
                        sy: 1.,
                        theme: c.theme.clone(),
                    };
                    let rows = 3_usize.div_ceil(card_columns(local.width - 320., 291., 12.));
                    let height = (110. + rows as f32 * 234.).max(area.height());
                    self.library_section(ui, &local, [266., 109., local.width - 292., height]);
                    ui.allocate_space(vec2(area.width() - 16., height));
                });
        });
    }
    fn library_section(&mut self, ui: &mut Ui, c: &Canvas, r: [f32; 4]) {
        let [x, y, w, _] = r;
        let t = self.theme.clone();
        c.panel(ui, r);
        c.icon(ui, Icon::Chip, x + 17., y + 15., 25., t.text);
        c.text(
            ui,
            x + 59.,
            y + 28.,
            "Library",
            20.,
            true,
            t.text,
            Align2::LEFT_CENTER,
        );
        c.text(
            ui,
            x + 133.,
            y + 28.,
            "Your assets and projects from Fab",
            14.,
            false,
            t.muted,
            Align2::LEFT_CENTER,
        );
        if c.button(
            ui,
            "fab-library",
            [x + w - 110., y + 13., 95., 35.],
            "View all  →",
            None,
            false,
        ) {
            let _ = platform::open_external("https://www.fab.com/library");
        }
        for (j, label) in ["All", "Assets", "Projects", "Plugins"].iter().enumerate() {
            if c.pill(
                ui,
                &format!("librarytab{j}"),
                button_slot([
                    x + 17. + j as f32 * 82.,
                    y + 52.,
                    76.,
                    COMPACT_BUTTON_HEIGHT,
                ]),
                label,
                j == 0,
            ) {
                self.notify("Fab account library integration is not connected in this build.");
            }
        }
        if !self.demo {
            c.text(
                ui,
                x + 25.,
                y + 123.,
                "Connect your developer library",
                22.,
                true,
                t.text,
                Align2::LEFT_CENTER,
            );
            c.text(ui,x+25.,y+162.,"Fab library synchronization is not implemented yet. Your installed plugins are available under Manage plugins.",14.,false,t.muted,Align2::LEFT_CENTER);
            if c.button(
                ui,
                "browsefab",
                [x + 25., y + 198., 195., 40.],
                "Open Fab library",
                Some(Icon::Book),
                true,
            ) {
                let _ = platform::open_external("https://www.fab.com/library");
            }
            return;
        }
        let cardw = 291.;
        let columns = card_columns(w - 28., cardw, 12.);
        for (i, (title, description, art, action, kind)) in [
            (
                "Forest Environment",
                "High-quality forests, foliage and natural assets.",
                "library-forest",
                "Add to project",
                "Asset",
            ),
            (
                "Archviz Starter",
                "Complete archviz project with assets and lighting.",
                "library-archviz",
                "Create project",
                "Project",
            ),
            (
                "Terrain Tools",
                "Advanced terrain creation and editing tools.",
                "library-terrain",
                "Install to engine",
                "Plugin",
            ),
        ]
        .iter()
        .enumerate()
        {
            let cx = x + 14. + (i % columns) as f32 * (cardw + 12.);
            let cy = y + 91. + (i / columns) as f32 * 234.;
            c.card(ui, [cx, cy, cardw, 222.], false);
            if let Some(tex) = self.textures.get(*art) {
                c.image(
                    ui,
                    tex,
                    [cx + 1., cy + 1., cardw - 2., 120.],
                    [255, 255, 255],
                );
            }
            c.text(
                ui,
                cx + 13.,
                cy + 139.,
                title,
                16.,
                true,
                t.text,
                Align2::LEFT_CENTER,
            );
            c.text(
                ui,
                cx + 13.,
                cy + 160.,
                description,
                12.,
                false,
                t.muted,
                Align2::LEFT_CENTER,
            );
            c.text(
                ui,
                cx + 14.,
                cy + 197.,
                "From Fab",
                12.,
                false,
                t.muted,
                Align2::LEFT_CENTER,
            );
            c.fill(ui, [cx + cardw - 86., cy + 7., 78., 27.], t.tile(), 4.);
            c.text(
                ui,
                cx + cardw - 47.,
                cy + 20.,
                kind,
                13.,
                true,
                t.text,
                Align2::CENTER_CENTER,
            );
            if c.button(
                ui,
                ("sampleasset", i),
                [cx + cardw - 176., cy + 178., 162., 36.],
                action,
                None,
                true,
            ) {
                self.notify("Sample library item. Open Fab to manage your real assets.");
            }
        }
    }
}

fn engine_updates_available(
    engines: &[Installation],
    releases: &[Release],
    builds: &HashMap<String, InstalledBuild>,
    ready: impl Fn(&Installation) -> Option<bool>,
) -> bool {
    engines.iter().any(|engine| {
        engine_card_status(ready(engine), engine, builds.get(&engine.path), releases)
            .1
            .is_some_and(|release| {
                // The sidebar describes available releases, like the Engines table.
                // A retained older copy can still offer its own Update action without
                // announcing a release that is already installed in this branch.
                !engines.iter().any(|other| {
                    if ready(other) != Some(true) {
                        return false;
                    }
                    let build = builds.get(&other.path);
                    if release.preview {
                        return build
                            .is_some_and(|build| Some(&build.id) == release.build.as_ref());
                    }
                    !build.is_some_and(|build| build.preview)
                        && EngineVersion::parse(&other.version)
                            .zip(release.version.as_ref())
                            .is_some_and(|(installed, available)| {
                                installed.major == available.major
                                    && installed.minor == available.minor
                                    && installed >= *available
                            })
                })
            })
    })
}

// Shared by the engine cards, sidebar badge and regression tests.
fn engine_card_status<'a>(
    installed: Option<bool>,
    engine: &Installation,
    build: Option<&InstalledBuild>,
    releases: &'a [Release],
) -> (&'static str, Option<&'a Release>) {
    match installed {
        None => return ("Checking…", None),
        Some(false) => return ("Needs repair", None),
        Some(true) => {}
    }
    let update = releases
        .iter()
        .filter(|release| engine_update::validate_release(engine, build, release).is_ok())
        .max_by_key(|release| (&release.version, !release.preview));
    if update.is_some() {
        ("Update available", update)
    } else {
        ("Installed", None)
    }
}

#[cfg(test)]
mod engine_card_tests {
    use super::*;

    #[test]
    fn plugin_button_counts_available_updates() {
        assert_eq!(plugin_button_label(0), "Plugins");
        assert_eq!(plugin_button_label(1), "1 plugin update");
        assert_eq!(plugin_button_label(12), "12 plugin updates");
    }

    #[test]
    fn installed_preview_card_offers_update_until_exact_build_is_installed() {
        let engine = Installation {
            version: "5.9.0".into(),
            path: "UE_5.9".into(),
            association: "5.9".into(),
        };
        let release = Release {
            preview_label: None,
            app: "UE_5.9".into(),
            platform: "Windows".into(),
            channel: "Live".into(),
            preview: true,
            build: Some("5.9.0-60738873+++UE5+Release-5.9-Windows".into()),
            version: EngineVersion::parse("5.9.0"),
            catalog_id: String::new(),
        };
        let mut builds = HashMap::from([(
            engine.path.clone(),
            InstalledBuild {
                id: "5.9.0-60351404+++UE5+Release-5.9-Windows".into(),
                preview: true,
            },
        )]);
        let releases = [release.clone()];
        let engines = [engine.clone()];
        assert_eq!(
            engine_card_status(Some(true), &engine, builds.get(&engine.path), &releases).1,
            Some(&release)
        );
        assert!(engine_updates_available(
            &engines,
            &releases,
            &builds,
            |_| Some(true)
        ));
        builds.get_mut(&engine.path).unwrap().id = release.build.unwrap();
        assert!(
            engine_card_status(Some(true), &engine, builds.get(&engine.path), &releases)
                .1
                .is_none()
        );
        assert!(!engine_updates_available(
            &engines,
            &releases,
            &builds,
            |_| Some(true)
        ));
    }

    #[test]
    fn engine_badge_clears_after_update_with_an_older_copy_retained() {
        let mut engines = vec![Installation {
            version: "5.8.3".into(),
            path: "F:/Engines/UE_5.8".into(),
            association: "5.8".into(),
        }];
        let releases = vec![Release {
            preview_label: None,
            app: "UE_5.8".into(),
            catalog_id: "engine-58".into(),
            platform: "Windows".into(),
            preview: false,
            channel: "Live".into(),
            build: Some("5.8.4-58902052+++UE5+Release-5.8-Windows".into()),
            version: EngineVersion::parse("5.8.4"),
        }];
        assert!(engine_updates_available(
            &engines,
            &releases,
            &HashMap::new(),
            |_| Some(true)
        ));
        engines.push(Installation {
            path: "F:/Engines/UE_5.8-5.8.3-Workspace".into(),
            association: "{CUSTOM-GUID}".into(),
            ..engines[0].clone()
        });
        engines[0].version = "5.8.4".into();
        assert!(
            !engine_updates_available(&engines, &releases, &HashMap::new(), |_| Some(true)),
            "The engine release is installed; retaining an older copy must not keep its sidebar alert lit"
        );
        assert!(
            engine_card_status(Some(true), &engines[1], None, &releases)
                .1
                .is_some()
        );
        // A broken newer installation must not suppress an actionable update.
        assert!(engine_updates_available(
            &engines,
            &releases,
            &HashMap::new(),
            |engine| { Some(engine.path != engines[0].path) }
        ));
        engines[0].version = "5.8.5".into();
        assert!(!engine_updates_available(
            &engines,
            &releases,
            &HashMap::new(),
            |_| Some(true)
        ));
        // Updating one branch must not clear the alert for another branch.
        engines.push(Installation {
            version: "5.7.3".into(),
            path: "F:/Engines/UE_5.7".into(),
            association: "5.7".into(),
        });
        let mut releases = releases;
        releases.push(Release {
            app: "UE_5.7".into(),
            version: EngineVersion::parse("5.7.4"),
            build: Some("5.7.4-build".into()),
            ..releases[0].clone()
        });
        assert!(engine_updates_available(
            &engines,
            &releases,
            &HashMap::new(),
            |_| Some(true)
        ));
        engines[2].version = "5.7.4".into();
        assert!(!engine_updates_available(
            &engines,
            &releases,
            &HashMap::new(),
            |_| Some(true)
        ));
    }

    #[test]
    fn workspace_card_only_offers_newer_compatible_resolved_live_releases() {
        let engine = Installation {
            version: "5.8.3".into(),
            path: "engine".into(),
            association: "5.8".into(),
        };
        let release = Release {
            preview_label: None,
            app: "UE_5.8".into(),
            catalog_id: "engine-58".into(),
            platform: "Windows".into(),
            preview: false,
            channel: "Live".into(),
            build: Some("5.8.4-58902052+++UE5+Release-5.8-Windows".into()),
            version: EngineVersion::parse("5.8.4"),
        };
        assert_eq!(
            engine_card_status(None, &engine, None, &[release.clone()]).0,
            "Checking…"
        );
        assert_eq!(
            engine_card_status(Some(false), &engine, None, &[release.clone()]).0,
            "Needs repair"
        );
        let updated = Installation {
            version: "5.8.4".into(),
            ..engine.clone()
        };
        assert_eq!(
            engine_card_status(Some(true), &updated, None, &[release.clone()]).0,
            "Installed"
        );
        for invalid in [
            Release {
                version: EngineVersion::parse("5.8.2"),
                ..release.clone()
            },
            Release {
                app: "UE_5.9".into(),
                version: EngineVersion::parse("5.9.0"),
                ..release.clone()
            },
            Release {
                build: None,
                ..release.clone()
            },
            Release {
                channel: "Preview".into(),
                ..release.clone()
            },
            Release {
                platform: "Mac".into(),
                ..release.clone()
            },
        ] {
            assert_eq!(
                engine_card_status(Some(true), &engine, None, &[invalid]).0,
                "Installed"
            );
        }
        assert_eq!(
            engine_card_status(Some(true), &engine, None, &[]).0,
            "Installed"
        );
    }

    #[test]
    fn workspace_card_reports_hotfix_already_detected_in_releases() {
        let engine = Installation {
            version: "5.8.3".into(),
            path: "F:/Engines/UE_5.8".into(),
            association: "5.8".into(),
        };
        let releases = vec![Release {
            preview_label: None,
            app: "UE_5.8".into(),
            catalog_id: "engine-58".into(),
            platform: "Windows".into(),
            preview: false,
            channel: "Live".into(),
            build: Some("5.8.4-58902052+++UE5+Release-5.8-Windows".into()),
            version: EngineVersion::parse("5.8.4"),
        }];
        let (label, update) = engine_card_status(Some(true), &engine, None, &releases);
        assert_eq!(label, "Update available");
        assert_eq!(
            update.unwrap().version.as_ref().unwrap().to_string(),
            "5.8.4"
        );
    }
}
