use super::*;
use engine_workspace::plugins::{self, Checked, Plugin, Update, UpdateControl};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
mod backups_ui;
enum Event {
    CheckRow(String, Instant, Checked),
    Updated(String, Instant, Plugin),
    Checked(String, Instant, Result<Vec<Checked>, String>),
    Finished(String, Result<String, String>),
}
#[derive(Default)]
pub(super) struct PluginWork {
    rx: Option<Receiver<Event>>,
    pub mutating: bool,
    pub status: String,
    check_done: usize,
    check_total: usize,
    pub progress: Option<Arc<Mutex<PluginProgress>>>,
    update_control: Option<UpdateControl>,
    operation: String,
    updating: std::collections::HashSet<(String, PathBuf)>,
    activity: super::plugin_activity::Activity,
    pub icons_loaded: std::collections::HashSet<String>,
    confirm: Option<(Installation, Plugin)>,
    backups: Option<backups_ui::Manager>,
}
#[derive(Clone, Default)]
pub(super) struct PluginProgress {
    pub title: String,
    pub icon_key: String,
    pub state: plugins::UpdateProgress,
}
impl PluginWork {
    pub(super) fn busy(&self) -> bool {
        self.rx.is_some() || self.mutating
    }
    /// The Plugin backups dialog of an engine is open.
    pub(super) fn managing_backups(&self) -> bool {
        self.backups.is_some()
    }
    // Render-only pending check; no network request or installation is started.
    pub(super) fn preview_check(&mut self, count: usize) {
        let (_, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.check_done = 0;
        self.check_total = count;
        self.status = "Checking plugin updates…".into();
    }
    // Render-only removal prompt. Nothing is removed without a click.
    pub(super) fn preview_remove(&mut self, engine: &Installation, plugin: Option<&Plugin>) {
        self.confirm = plugin.map(|plugin| (engine.clone(), plugin.clone()));
    }
    pub(super) fn is_updating(&self, engine: &str, plugin: &Plugin) -> bool {
        self.updating
            .contains(&(engine.to_owned(), plugin.descriptor.clone()))
    }
    // Explicit render-probe fixture. Never starts a transfer or changes installed files.
    pub(super) fn preview_activity(&mut self) {
        let now = Instant::now();
        let mut state = plugins::UpdateProgress {
            phase: "Preparing and verifying files",
            total: 8_139_000_000,
            package_bytes: Some(1_480_000_000),
            files_total: 10627,
            ..Default::default()
        };
        let title = "Preview: PCGEx 0.75.6 → 0.76.1 • UE 5.6.1";
        self.activity = Default::default();
        for i in 0..=120 {
            state.downloaded += if i < 90 { 12_000_000 } else { 0 };
            state.read += 2_000_000;
            state.written += 30_000_000 + (i % 13) * 1_000_000;
            self.activity
                .sample(title, &state, now - Duration::from_millis((120 - i) * 500));
        }
        state.prepared = 3_900_000_000;
        state.files_done = 3179;
        self.status = state.phase.into();
        self.mutating = true;
        self.update_control = Some(UpdateControl::default());
        self.progress = Some(Arc::new(Mutex::new(PluginProgress {
            title: title.into(),
            icon_key: String::new(),
            state,
        })));
    }
    pub fn snapshot(&self) -> Option<PluginProgress> {
        self.progress.as_ref().map(|p| p.lock().unwrap().clone())
    }
    pub fn fraction(&self) -> Option<f32> {
        self.snapshot().and_then(|p| p.state.fraction())
    }
    pub fn show_progress(
        &self,
        ui: &mut Ui,
        theme: &Theme,
        textures: &HashMap<String, TextureHandle>,
    ) {
        if let Some(p) = self.snapshot() {
            self.activity.show(ui, theme, &p, textures);
            if let Some(control) = &self.update_control {
                let label = if control.stopping() {
                    "Stopping…"
                } else {
                    "Stop transfer"
                };
                if ui
                    .add_enabled(control.can_stop(), buttons::secondary_button(label))
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    control.stop();
                }
            }
        } else {
            indeterminate_progress(ui, ui.available_width(), 8., theme.accent, theme.border);
        }
    }
}

impl Workspace {
    pub(super) fn check_plugins(&mut self, ctx: Context) {
        self.start_plugin_check(ctx, false);
    }
    fn start_plugin_check(&mut self, ctx: Context, force: bool) {
        if self.plugin_work.busy() || self.demo {
            return;
        }
        let Some(index) = self.plugin_engine else {
            return;
        };
        let engine = self.engines[index].clone();
        let Some(session) = self.session.clone() else {
            self.plugin_work.status = "Connect Epic to check updates".into();
            return;
        };
        let (tx, rx) = mpsc::channel();
        self.plugin_work.rx = Some(rx);
        self.plugin_work.check_done = 0;
        self.plugin_work.check_total = self.plugins.len();
        self.plugin_work.status = "Checking compatible plugin builds…".into();
        let started = Instant::now();
        let wait_for_library_builds = self.prefs.wait_for_library_plugin_builds;
        std::thread::spawn(move || {
            let result = plugins::check_cached_with_progress(
                &engine,
                &session,
                force,
                wait_for_library_builds,
                |row| {
                    let _ = tx.send(Event::CheckRow(engine.path.clone(), started, row.clone()));
                    ctx.request_repaint();
                },
            );
            let _ = tx.send(Event::Checked(engine.path, started, result));
            ctx.request_repaint();
        });
    }
    pub(super) fn poll_plugins(&mut self, ctx: &Context) {
        self.poll_plugin_backups(ctx);
        if self.plugin_work.mutating {
            if let Some(p) = self.plugin_work.snapshot() {
                self.plugin_work.status = p.state.phase.into();
                self.plugin_work
                    .activity
                    .sample(&p.title, &p.state, Instant::now());
            }
        }
        let event = self
            .plugin_work
            .rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if self.plugin_work.rx.is_some() && !crate::window_frame::is_backgrounded() {
            ctx.request_repaint_after(Duration::from_millis(150));
        }
        if let Some(event) = event {
            if !matches!(&event, Event::Updated(..) | Event::CheckRow(..)) {
                self.plugin_work.rx = None;
                self.plugin_work.mutating = false;
                self.plugin_work.progress = None;
                self.plugin_work.update_control = None;
                self.plugin_work.updating.clear();
            }
            match event {
                Event::CheckRow(path, started, row) => {
                    self.library.catalogue.checked_row(path, started, row);
                    self.plugin_work.check_done += 1;
                    ctx.request_repaint();
                }
                Event::Updated(path, completed, plugin) => {
                    self.plugin_work
                        .updating
                        .remove(&(path.clone(), plugin.descriptor.clone()));
                    self.library
                        .catalogue
                        .installed(path.clone(), completed, plugin.clone());
                    if self
                        .plugin_engine
                        .is_some_and(|i| self.engines[i].path == path)
                    {
                        if let Some(local) = self
                            .plugins
                            .iter_mut()
                            .find(|p| p.descriptor == plugin.descriptor)
                        {
                            *local = plugin;
                        }
                    }
                    ctx.request_repaint();
                }
                Event::Checked(path, started, result) => {
                    if let Ok(items) = &result {
                        self.library
                            .catalogue
                            .checked(path.clone(), started, items.clone());
                    }
                    if self
                        .plugin_engine
                        .is_some_and(|i| self.engines[i].path == path)
                    {
                        match result {
                            Ok(items) => {
                                self.plugin_work.status = plugins::check_summary(&items);
                            }
                            Err(e) => self.plugin_work.status = e,
                        }
                    } else if self.plugin_engine.is_some() {
                        // A different engine was selected while the previous check ran.
                        self.check_plugins(ctx.clone());
                    }
                }
                Event::Finished(path, result) => {
                    let version = self
                        .engines
                        .iter()
                        .find(|e| e.path == path)
                        .map(|e| e.version.clone())
                        .unwrap_or_default();
                    self.record_activity(self.plugin_work.operation.clone(), version, &result);
                    self.plugin_counts.remove(&path);
                    self.workspace_cache.invalidate();
                    let message = result.unwrap_or_else(|e| {
                        if e.starts_with("Stopped.") {
                            e
                        } else {
                            format!("Plugin operation failed: {e}")
                        }
                    });
                    self.notify(message.clone());
                    self.plugin_work.status = message;
                    if let Some(i) = self.plugin_engine {
                        self.show_plugins(i);
                        self.check_plugins(ctx.clone());
                    }
                }
            }
        }
    }
    pub(super) fn run_plugin_updates(&mut self, items: Vec<(Plugin, Update)>, ctx: Context) {
        let Some(i) = self.plugin_engine else {
            return;
        };
        self.start_plugin_updates(self.engines[i].clone(), items, ctx);
    }
    pub(super) fn start_plugin_updates(
        &mut self,
        engine: Installation,
        items: Vec<(Plugin, Update)>,
        ctx: Context,
    ) -> bool {
        if self.plugin_work.busy()
            || self.transfer.busy()
            || self.library_work_pending()
            || self.launcher_updates.blocks_work()
            || self.demo
            || items.is_empty()
        {
            return false;
        }
        let (tx, rx) = mpsc::channel();
        self.plugin_work.rx = Some(rx);
        self.plugin_work.mutating = true;
        let count = items.len();
        self.plugin_work.updating = items
            .iter()
            .map(|(plugin, _)| (engine.path.clone(), plugin.descriptor.clone()))
            .collect();
        self.plugin_work.operation = format!(
            "Update {}",
            items
                .iter()
                .map(|(p, _)| p.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
        self.plugin_work.status = "Preparing plugin update…".into();
        let progress = Arc::new(Mutex::new(PluginProgress {
            title: format!("{} • UE {}", self.plugin_work.operation, engine.version),
            icon_key: String::new(),
            state: plugins::UpdateProgress {
                phase: "Preparing plugin update…",
                ..Default::default()
            },
        }));
        self.plugin_work.activity = Default::default();
        self.plugin_work.progress = Some(progress.clone());
        let control = UpdateControl::default();
        self.plugin_work.update_control = Some(control.clone());
        std::thread::spawn(move || {
            let result = (|| {
                let mut messages = vec![];
                for (index, (p, u)) in items.into_iter().enumerate() {
                    let title = format!(
                        "{} {} → {} • UE {} • Plugin {} of {}",
                        p.name,
                        plugins::display_version(&p.version),
                        plugins::display_version(&u.version),
                        engine.version,
                        index + 1,
                        count
                    );
                    match plugins::update_plugin_controlled(&engine, &p, &u, &control, |state| {
                        *progress.lock().unwrap() = PluginProgress {
                            title: title.clone(),
                            icon_key: p.descriptor.to_string_lossy().into_owned(),
                            state,
                        };
                        crate::window_frame::progress_repaint(&ctx);
                    }) {
                        Ok(m) => {
                            let mut installed = p.clone();
                            installed.version = u.version.clone();
                            installed.number = u.number;
                            let _ = tx.send(Event::Updated(
                                engine.path.clone(),
                                Instant::now(),
                                installed,
                            ));
                            ctx.request_repaint();
                            messages.push(m);
                        }
                        Err(e) => {
                            if e.starts_with("Stopped.") {
                                return Err(if messages.is_empty() {
                                    e
                                } else {
                                    format!("{e} Completed {} plugin updates.", messages.len())
                                });
                            }
                            return Err(format!(
                                "{}; completed {} updates before stopping",
                                e,
                                messages.len()
                            ));
                        }
                    }
                }
                Ok(messages.join("\n"))
            })();
            let _ = tx.send(Event::Finished(engine.path, result));
            ctx.request_repaint();
        });
        true
    }
    pub(super) fn plugin_confirmation(&mut self, ctx: &Context) {
        let Some((engine, plugin)) = self.plugin_work.confirm.clone() else {
            return;
        };
        let mut open = true;
        let mut yes = false;
        dialog::show(
            ctx,
            &self.theme.clone(),
            "remove-plugin",
            "Remove plugin",
            &format!("{} from Unreal Engine {}", plugin.name, engine.version),
            &mut open,
            |ui| {
                dialog::info(
                    ui,
                    &self.theme,
                    "Plugin folder",
                    &plugin.descriptor.parent().unwrap().display().to_string(),
                );
                ui.label("This folder will be deleted. Projects that use the plugin will need it installed again.");
                yes = dialog::footer(
                    ui,
                    &self.theme,
                    "Remove",
                    self.plugin_work.rx.is_none() && !self.transfer.busy(),
                    true,
                );
            },
        );
        if yes {
            self.plugin_work.confirm = None;
            let (tx, rx) = mpsc::channel();
            self.plugin_work.rx = Some(rx);
            self.plugin_work.mutating = true;
            self.plugin_work.status = format!("Removing {}…", plugin.name);
            self.plugin_work.operation = self.plugin_work.status.clone();
            self.plugin_work.progress = None;
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let result = plugins::remove_plugin(&engine, &plugin);
                let _ = tx.send(Event::Finished(engine.path, result));
                ctx.request_repaint();
            });
        } else if !open {
            self.plugin_work.confirm = None;
        }
    }
    pub(super) fn plugin_dialog(&mut self, ctx: &Context) {
        if self.plugin_work.backups.is_some() {
            self.plugin_backups_dialog(ctx);
            return;
        }
        let Some(index) = self.plugin_engine.filter(|i| *i < self.engines.len()) else {
            return;
        };
        let t = self.theme.clone();
        let engine = self.engines[index].clone();
        let checked = self.library.catalogue.rows(&engine.path).to_vec();
        for p in &self.plugins {
            let key = p.descriptor.to_string_lossy().into_owned();
            if self.plugin_work.icons_loaded.insert(key.clone()) {
                if let Ok(img) =
                    image::open(p.descriptor.parent().unwrap().join("Resources/Icon128.png"))
                {
                    let rgba = img.to_rgba8();
                    self.textures.insert(
                        key.clone(),
                        ctx.load_texture(
                            key,
                            ColorImage::from_rgba_unmultiplied(
                                [rgba.width() as usize, rgba.height() as usize],
                                &rgba,
                            ),
                            TextureOptions::LINEAR,
                        ),
                    );
                }
            }
        }
        let width = 1180f32.min(ctx.content_rect().width() - 96.);
        let busy = self.plugin_work.mutating || self.transfer.busy();
        let updates: Vec<_> = checked
            .iter()
            .filter_map(|i| i.update.clone().map(|u| (i.plugin.clone(), u)))
            .collect();
        let mut close = false;
        let mut next = index;
        let response = Modal::new(Id::new("engine-plugins-dialog"))
            .backdrop_color(Color32::from_black_alpha(175))
            .frame(
                Frame::new()
                    .fill(color(t.sidebar))
                    .corner_radius(7.)
                    .inner_margin(24)
                    .shadow(dialog::shadow()),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                *ui.visuals_mut() = t.visuals();
                ui.spacing_mut().item_spacing =
                    vec2(12., if self.plugin_work.mutating { 8. } else { 12. });
                ui.spacing_mut().button_padding = vec2(12., 5.);
                ui.spacing_mut().interact_size.y = COMPACT_BUTTON_HEIGHT;
                ui.style_mut().override_font_id = Some(FontId::proportional(16.));
                let (header, _) = ui.allocate_exact_size(vec2(width, 68.), Sense::hover());
                let center = header.top() + 20.;
                dialog::puzzle_icon(ui, header.min + vec2(2., 3.), &t);
                let title = ui.painter().layout_no_wrap(
                    "Engine plugins".into(),
                    FontId::new(26., FontFamily::Name("semibold".into())),
                    color(t.text),
                );
                let title = buttons::centered_galley(ui, title);
                let title_right = header.left() + 62. + title.size().x;
                ui.painter().galley(
                    pos2(header.left() + 62., center - title.size().y / 2.),
                    title,
                    color(t.text),
                );
                ui.painter().text(
                    pos2(header.left() + 62., header.top() + 54.),
                    Align2::LEFT_CENTER,
                    format!(
                        "Manage plugins installed for Unreal Engine {}.",
                        engine.version
                    ),
                    FontId::proportional(16.),
                    color(t.muted),
                );
                // One centered row for the version list and the header actions.
                let mut controls = ui.new_child(
                    UiBuilder::new()
                        .max_rect(Rect::from_min_max(
                            pos2(title_right + 16., center - COMPACT_BUTTON_HEIGHT / 2.),
                            pos2(header.right(), center + COMPACT_BUTTON_HEIGHT / 2.),
                        ))
                        .layout(Layout::left_to_right(Align::Center)),
                );
                controls.add_enabled_ui(!self.plugin_work.mutating, |ui| {
                    AppComboBox::new(&self.theme, "plugin-dialog-engine")
                        .selected_text(format!("UE {}", engine.version))
                        .width(130.)
                        .show_ui(ui, |ui| {
                            for (i, e) in self.engines.iter().enumerate() {
                                buttons::selectable_value(
                                    ui,
                                    &mut next,
                                    i,
                                    format!("UE {}", e.version),
                                );
                            }
                        });
                });
                controls.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::splat(dialog::CLOSE_SIZE), Sense::hover());
                    close |= dialog::close_button(ui, &t, rect, Id::new("engine-plugins-close"))
                        .clicked();
                    if ui
                        .add_enabled(
                            !busy && self.plugin_work.rx.is_none(),
                            buttons::neutral_button("Plugin backups", &t),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.open_plugin_backups(engine.clone(), ctx.clone());
                    }
                    if !updates.is_empty()
                        && ui
                            .add_enabled(
                                !busy && self.plugin_work.rx.is_none(),
                                primary_button(format!("Update all ({})", updates.len()), &t),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                    {
                        self.run_plugin_updates(updates.clone(), ctx.clone());
                    }
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.;
                    for (flag, label) in [
                        (false, format!("Installed ({})", self.plugins.len())),
                        (
                            true,
                            format!(
                                "Updates ({})",
                                checked.iter().filter(|row| row.has_update()).count()
                            ),
                        ),
                    ] {
                        let selected = self.plugin_updates_only == flag;
                        if buttons::tab(ui, &t, selected, label, 0.).clicked() {
                            self.plugin_updates_only = flag;
                        }
                    }
                    ui.add_space(8.);
                    ui.spacing_mut().item_spacing.x = 12.;
                    let search_width = ui.available_width() - 150. - 174. - 2. * 12.;
                    field::search(
                        ui,
                        &mut self.plugin_search,
                        "Search plugins...",
                        search_width.max(150.),
                        &t,
                    );
                    if ui
                        .add_enabled(
                            !busy && self.plugin_work.rx.is_none(),
                            buttons::neutral_button("↻  Check updates", &t)
                                .min_size(vec2(150., COMPACT_BUTTON_HEIGHT)),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.start_plugin_check(ctx.clone(), true);
                    }
                    if ui
                        .add(
                            primary_button("+  Install from Fab", &t)
                                .min_size(vec2(174., COMPACT_BUTTON_HEIGHT)),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.page = Page::Library;
                        self.library.filter = 2;
                        close = true;
                    }
                });
                let search = self.plugin_search.to_lowercase();
                let rows: Vec<_> = self
                    .plugins
                    .iter()
                    .map(|p| {
                        let checked = checked
                            .iter()
                            .find(|i| i.plugin.descriptor == p.descriptor)
                            .cloned();
                        (p.clone(), checked)
                    })
                    .filter(|(p, checked)| {
                        p.name.to_lowercase().contains(&search)
                            && (!self.plugin_updates_only
                                || checked.as_ref().is_some_and(|c| c.has_update()))
                    })
                    .collect();
                let (reserved, minimum) = if self.plugin_work.mutating {
                    (540., 58.)
                } else {
                    (340., 120.)
                };
                let list_area = AppScrollArea::vertical(&t)
                    .id_salt("plugin-dialog-list")
                    .max_height((ctx.content_rect().height() - reserved).clamp(minimum, 560.))
                    .auto_shrink([false, true])
                    .inner_margin(scrollbar::GRID_MARGIN)
                    .show(ui, |ui| {
                        // Keep room for the spinner and wrapped status even with no rows.
                        ui.set_min_height(minimum);
                        ui.spacing_mut().item_spacing.y = PLUGIN_CARD_GAP;
                        let column = (ui.available_width() - 16.) / 2.;
                        let mut pair = Rect::NOTHING;
                        // Versions share one column on every card, just past the longest one.
                        let version_width = |label: &str, version: &str| {
                            let text = format!("{label}{}", plugins::display_version(version));
                            ui.painter()
                                .layout_no_wrap(text, FontId::proportional(14.), Color32::WHITE)
                                .size()
                                .x
                                .ceil()
                        };
                        let installed_width = rows
                            .iter()
                            .map(|(p, _)| version_width("Installed: ", &p.version))
                            .fold(0., f32::max);
                        let available_width = rows
                            .iter()
                            .filter_map(|(_, c)| c.as_ref()?.available_version.as_deref())
                            .map(|version| version_width("Available: ", version))
                            .fold(0., f32::max);
                        // Card padding and the three action buttons, with their gaps.
                        let version_space =
                            column - 32. - 2. * (COMPACT_BUTTON_HEIGHT + 8.) - 84. - 8.;
                        let stack = installed_width + VERSION_GAP + available_width > version_space;
                        for (index, (p, checked)) in rows.iter().enumerate() {
                            // Allocate each pair of cards once; card and button layouts must
                            // not move the list cursor or change the next pair's bounds.
                            if index % 2 == 0 {
                                pair = ui
                                    .allocate_exact_size(
                                        vec2(ui.available_width(), PLUGIN_CARD_HEIGHT),
                                        Sense::hover(),
                                    )
                                    .0;
                            }
                            let card = Rect::from_min_size(
                                pair.min + vec2((index % 2) as f32 * (column + 16.), 0.),
                                vec2(column, PLUGIN_CARD_HEIGHT),
                            );
                            let mut card_ui = ui.new_child(
                                UiBuilder::new()
                                    .id_salt(("plugin-card", &p.descriptor))
                                    .max_rect(card)
                                    .layout(Layout::left_to_right(Align::Center)),
                            );
                            // Apply the disabled appearance once to the entire card,
                            // including custom-painted icons, text and status dots.
                            if busy || self.plugin_work.rx.is_some() {
                                card_ui.disable();
                            }
                            let ui = &mut card_ui;
                            let hovered = ui.is_enabled() && ui.rect_contains_pointer(card);
                            let has_update = checked.as_ref().is_some_and(|c| c.has_update());
                            paint_card(ui, &t, card, CARD_RADIUS, hovered, has_update);
                            let inner = card.shrink2(vec2(16., 12.));
                            let image_rect = Rect::from_min_size(inner.min, Vec2::splat(40.));
                            // Plugin icons are often white on transparent.
                            ui.painter()
                                .rect_filled(image_rect, 5., Color32::from_rgb(24, 24, 27));
                            let key = p.descriptor.to_string_lossy().into_owned();
                            if let Some(tex) = self.textures.get(&key) {
                                ui.painter().image(
                                    tex.id(),
                                    image_rect,
                                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                    Color32::WHITE,
                                );
                            } else {
                                ui.painter().text(
                                    image_rect.center(),
                                    Align2::CENTER_CENTER,
                                    "P",
                                    FontId::proportional(18.),
                                    Color32::LIGHT_GRAY,
                                );
                            }
                            let detail = checked
                                .as_ref()
                                .map(|i| i.status_detail())
                                .unwrap_or("Not checked");
                            let status = checked
                                .as_ref()
                                .map(|item| item.status_label())
                                .unwrap_or("Not checked");
                            let col = if has_update {
                                t.warning
                            } else if matches!(status, "Up to date" | "Installed newer") {
                                t.success
                            } else {
                                t.muted
                            };
                            let status_width = ui
                                .painter()
                                .layout_no_wrap(
                                    status.into(),
                                    FontId::proportional(14.),
                                    color(col),
                                )
                                .size()
                                .x
                                .ceil()
                                + 1.;
                            let status_rect = Rect::from_min_max(
                                pos2(inner.right() - status_width, image_rect.top()),
                                pos2(inner.right(), image_rect.bottom()),
                            );
                            ui.painter().circle_filled(
                                pos2(status_rect.left() - 10., status_rect.center().y + 1.),
                                4.,
                                color(col),
                            );
                            plugin_cell(
                                ui,
                                status_rect,
                                RichText::new(status).size(14.).color(color(col)),
                                detail,
                            );
                            plugin_cell(
                                ui,
                                Rect::from_min_max(
                                    pos2(image_rect.right() + 14., image_rect.top()),
                                    pos2(status_rect.left() - 26., image_rect.bottom()),
                                ),
                                RichText::new(&p.name)
                                    .font(FontId::new(16., FontFamily::Name("semibold".into())))
                                    .color(color(t.text)),
                                &p.name,
                            );
                            let divider = image_rect.bottom() + 10.;
                            ui.painter().hline(
                                inner.x_range(),
                                divider,
                                Stroke::new(1., color(t.outline())),
                            );

                            let buttons_top = inner.bottom() - COMPACT_BUTTON_HEIGHT;
                            let folder_rect = Rect::from_min_size(
                                pos2(inner.right() - COMPACT_BUTTON_HEIGHT, buttons_top),
                                Vec2::splat(COMPACT_BUTTON_HEIGHT),
                            );
                            let remove_rect = Rect::from_min_size(
                                pos2(folder_rect.left() - 8. - COMPACT_BUTTON_HEIGHT, buttons_top),
                                Vec2::splat(COMPACT_BUTTON_HEIGHT),
                            );
                            let update_rect = Rect::from_min_size(
                                pos2(remove_rect.left() - 8. - 84., buttons_top),
                                vec2(84., COMPACT_BUTTON_HEIGHT),
                            );
                            let update = checked.as_ref().and_then(|i| i.update.clone());
                            let versions = Rect::from_min_max(
                                pos2(inner.left(), buttons_top),
                                pos2(
                                    if update.is_some() {
                                        update_rect.left()
                                    } else {
                                        remove_rect.left()
                                    } - 8.,
                                    inner.bottom(),
                                ),
                            );
                            let available = checked
                                .as_ref()
                                .and_then(|c| c.available_version.as_deref())
                                .unwrap_or("\u{2014}");
                            // Narrow columns stack the versions, so an Update button still fits.
                            let (installed_rect, available_rect, size) = if stack {
                                let (top, bottom) = versions.split_top_bottom_at_fraction(0.5);
                                (top, bottom, 13.)
                            } else {
                                let (left, right) = versions
                                    .split_left_right_at_x(versions.left() + installed_width);
                                (left, right.with_min_x(right.left() + VERSION_GAP), 14.)
                            };
                            for (rect, label, version) in [
                                (installed_rect, "Installed: ", p.version.as_str()),
                                (available_rect, "Available: ", available),
                            ] {
                                let mut job = egui::text::LayoutJob::default();
                                for (text, tint) in [
                                    (label.to_owned(), t.muted),
                                    (plugins::display_version(version).to_string(), t.text),
                                ] {
                                    job.append(
                                        &text,
                                        0.,
                                        egui::TextFormat::simple(
                                            FontId::proportional(size),
                                            color(tint),
                                        ),
                                    );
                                }
                                plugin_cell(ui, rect, job, version);
                            }
                            if let Some(update) = update {
                                let response = ui
                                    .scope(|ui| ui.put(update_rect, primary_button("Update", &t)))
                                    .inner
                                    .on_hover_cursor(CursorIcon::PointingHand);
                                if response.clicked() {
                                    self.run_plugin_updates(vec![(p.clone(), update)], ctx.clone());
                                }
                            }
                            let folder = ui
                                .add_enabled_ui(!self.demo || !ui.is_enabled(), |ui| {
                                    buttons::icon_action(
                                        ui,
                                        &t,
                                        folder_rect,
                                        Icon::Folder,
                                        false,
                                        "Open installed plugin folder",
                                    )
                                })
                                .inner;
                            if folder.clicked() {
                                if let Some(path) = p.descriptor.parent() {
                                    if let Err(error) =
                                        platform::open_external(&path.to_string_lossy())
                                    {
                                        self.notify(error);
                                    }
                                }
                            }
                            let remove = buttons::icon_action(
                                ui,
                                &t,
                                remove_rect,
                                Icon::Trash,
                                true,
                                &format!("Remove {}", p.name),
                            );
                            if remove.clicked() {
                                self.plugin_work.confirm = Some((engine.clone(), p.clone()));
                            }
                        }
                        if rows.is_empty() {
                            let (title, detail) = if self.plugins.is_empty() {
                                (
                                    "No plugins installed",
                                    "Plugins you install separately for this engine appear here.",
                                )
                            } else {
                                ("No matching plugins", "Try another search or tab.")
                            };
                            empty::list(ui, &t, title, detail);
                        }
                    });
                if self.plugin_work.mutating {
                    // egui returns the viewport before auto-shrink. Match the actual
                    // reserved height so the overlay cannot cover the status/footer.
                    let rect = Rect::from_min_size(
                        list_area.inner_rect.min,
                        vec2(
                            list_area.inner_rect.width(),
                            list_area.inner_rect.height().min(list_area.content_size.y),
                        ),
                    );
                    ui.painter()
                        .rect_filled(rect, 0., Color32::from_black_alpha(175));
                    let center = rect.center();
                    // Overlay widgets must never reposition the parent cursor, which
                    // already sits below the scroll area for the count and footer.
                    let mut overlay = ui.new_child(UiBuilder::new().max_rect(rect));
                    overlay.set_clip_rect(rect.intersect(ui.clip_rect()));
                    overlay.put(
                        Rect::from_center_size(center - vec2(0., 12.), vec2(32., 32.)),
                        loading::spinner(&t),
                    );
                    overlay.put(
                        Rect::from_min_max(
                            pos2(rect.left() + 16., center.y + 12.),
                            rect.max - vec2(16., 8.),
                        ),
                        Label::new(
                            RichText::new(&self.plugin_work.status)
                                .size(15.)
                                .color(Color32::WHITE),
                        )
                        .wrap(),
                    );
                    ctx.request_repaint();
                }
                if self.plugin_work.mutating {
                    self.plugin_work.show_progress(ui, &t, &self.textures);
                }
                ui.separator();
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 40.),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        close |= ui
                            .add(
                                primary_button("Done", &t)
                                    .min_size(vec2(120., COMPACT_BUTTON_HEIGHT)),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked();
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            let status = if self.plugin_work.mutating {
                                String::new()
                            } else if self.plugin_work.rx.is_some() {
                                ui.add(loading::spinner(&t));
                                format!(
                                    "Checking plugin updates: {} of {} checked…",
                                    self.plugin_work.check_done, self.plugin_work.check_total
                                )
                            } else {
                                self.plugin_work.status.clone()
                            };
                            if !status.is_empty() {
                                ui.add(
                                    Label::new(
                                        RichText::new(status).size(14.).color(color(t.text)),
                                    )
                                    .truncate(),
                                );
                                let (line, _) =
                                    ui.allocate_exact_size(vec2(1., 16.), Sense::hover());
                                ui.painter().rect_filled(line, 0., color(t.subtle));
                            }
                            ui.add(
                                Label::new(
                                    RichText::new(format!(
                                        "Updates shown here support Unreal Engine {}.",
                                        engine.version
                                    ))
                                    .size(14.)
                                    .color(color(t.muted)),
                                )
                                .truncate(),
                            );
                        });
                    },
                );
            });
        if next != index {
            self.show_plugins(next);
            self.check_plugins(ctx.clone());
        }
        if close || (response.should_close() && self.plugin_work.confirm.is_none()) {
            self.plugin_engine = None;
        }
    }
}

const PLUGIN_CARD_HEIGHT: f32 = 117.;
const PLUGIN_CARD_GAP: f32 = 12.;
const VERSION_GAP: f32 = 24.;

fn plugin_cell(ui: &mut Ui, rect: Rect, text: impl Into<WidgetText>, tooltip: &str) {
    let mut cell_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    cell_ui.set_width(rect.width());
    cell_ui
        .add(Label::new(text).truncate())
        .on_hover_text(tooltip);
}
