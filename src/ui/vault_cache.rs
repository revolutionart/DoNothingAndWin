use super::*;
use engine_workspace::vault_cache::{self, Entry, Inventory};
use std::path::PathBuf;

enum Event {
    Progress(String),
    Finished(Result<Inventory, String>),
}
#[derive(Default)]
pub(super) struct Vault {
    roots: Vec<String>,
    root_filter: String,
    inventory: Option<Inventory>,
    rx: Option<Receiver<Event>>,
    error: Option<String>,
    progress: String,
    pub(super) search: String,
    sort_name: bool,
    confirm: Option<Entry>,
    remove_rx: Option<Receiver<Result<(), String>>>,
    visible: bool,
    chunk_info: bool,
    backups: BackupOverview,
}
/// Plugin backup totals per engine for the Backups tab. Each engine's own
/// Plugin backups dialog does the keeping, restoring and deleting.
#[derive(Default)]
struct BackupOverview {
    shown: bool,
    rows: Vec<(Installation, usize, u64)>,
    rx: Option<Receiver<Vec<(Installation, usize, u64)>>>,
    /// A dialog was open last frame; its changes need a fresh count when it closes.
    managing: bool,
    loaded: bool,
}
impl BackupOverview {
    fn reading(&self) -> bool {
        self.rx.is_some() && self.rows.is_empty()
    }
}
fn size(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.2} GB", bytes as f64 / 1e9)
    } else if bytes >= 1_000_000 {
        format!("{:.1} MB", bytes as f64 / 1e6)
    } else if bytes >= 1000 {
        format!("{:.1} KB", bytes as f64 / 1000.)
    } else {
        format!("{bytes} B")
    }
}
pub(super) fn dots(ui: &mut Ui, theme: &Theme) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(32., 32.), Sense::click());
    ui.painter().rect_filled(
        rect,
        BUTTON_RADIUS,
        color(buttons::state(&response).fill(theme.control())),
    );
    downloads::draw_icon(
        ui,
        theme,
        Icon::Dots,
        Rect::from_center_size(rect.center(), vec2(16., 16.)),
        theme.text,
    );
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("More options")
}
impl Vault {
    pub(super) fn show_backups(&mut self) {
        self.backups.shown = true;
    }
    pub(super) fn preview_entries(&self) -> Vec<Entry> {
        self.inventory
            .as_ref()
            .map(|i| i.entries.clone())
            .unwrap_or_default()
    }
    pub(super) fn removing(&self) -> bool {
        self.remove_rx.is_some() || self.rx.is_some()
    }
}
impl Workspace {
    pub(super) fn preview_vault_cache(&mut self) {
        self.demo = true;
        self.vault.roots = self.prefs.vault_cache_roots();
        if std::env::args().any(|a| a == "--search-filled-preview") {
            self.vault.search = "PCG".into();
        }
        self.vault.inventory = Some(Inventory {
            entries: [
                ("Shared download chunks", 31_405_000_000u64),
                ("PCGEx", 497_000_000),
                ("City Sample", 105_400_000_000),
                ("Assets Cleaner", 24_500_000),
                ("Unknown package", 2_500_000_000),
            ]
            .into_iter()
            .enumerate()
            .map(|(index, (name, bytes))| Entry {
                root: PathBuf::from(&self.vault.roots[index % self.vault.roots.len()]),
                path: Path::new(&self.vault.roots[index % self.vault.roots.len()]).join(name),
                title: name.into(),
                bytes,
                identities: vec![],
                removable: true,
                incomplete: false,
            })
            .collect(),
            warnings: vec![],
        });
    }
    fn scan_vault_cache(&mut self, ctx: &Context) {
        if self.vault.rx.is_some() || self.vault.remove_rx.is_some() {
            return;
        }
        self.vault.roots = self.prefs.vault_cache_roots();
        self.vault.error = None;
        self.vault.progress = "Reading cache folders…".into();
        let roots: Vec<_> = self.vault.roots.iter().map(PathBuf::from).collect();
        let (tx, rx) = mpsc::channel();
        self.vault.rx = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut last = Instant::now();
            let result = vault_cache::scan_roots(&roots, |path| {
                if last.elapsed() >= Duration::from_millis(150) {
                    let _ = tx.send(Event::Progress(path.to_string_lossy().into_owned()));
                    ctx.request_repaint();
                    last = Instant::now();
                }
            });
            let _ = tx.send(Event::Finished(result));
            ctx.request_repaint();
        });
    }
    pub(super) fn poll_vault_cache(&mut self, ctx: &Context) {
        let entering = self.page == Page::VaultCache && !self.vault.visible;
        self.vault.visible = self.page == Page::VaultCache;
        let mut finished = false;
        loop {
            let event = match self.vault.rx.as_ref().map(|rx| rx.try_recv()) {
                Some(Ok(event)) => event,
                Some(Err(mpsc::TryRecvError::Disconnected)) => {
                    if !finished {
                        self.vault.error =
                            Some("Cache scan stopped. Use Refresh cache to try again.".into());
                    }
                    finished = true;
                    break;
                }
                _ => break,
            };
            match event {
                Event::Progress(p) => self.vault.progress = p,
                Event::Finished(result) => {
                    finished = true;
                    if self.vault.roots == self.prefs.vault_cache_roots() {
                        match result {
                            Ok(inv) => {
                                self.vault.inventory = Some(inv);
                                self.vault.error = None;
                            }
                            Err(e) => self.vault.error = Some(e),
                        }
                    }
                }
            }
        }
        if finished {
            self.vault.rx = None;
        }
        if let Some(result) = self
            .vault
            .remove_rx
            .as_ref()
            .and_then(|rx| match rx.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(
                    "Cache removal stopped. Refresh to check remaining files.".into(),
                )),
                _ => None,
            })
        {
            self.vault.remove_rx = None;
            if let Some(entry) = &self.vault.confirm {
                self.cache_health.forget(&entry.path);
            }
            self.vault.confirm = None;
            match result {
                Ok(()) => self.notify(
                    "Cached files removed. Installed engines, plugins and projects are unchanged.",
                ),
                Err(e) => self.notify(e),
            }
            self.vault.inventory = None;
            self.scan_vault_cache(ctx);
        }
        if self.vault.roots != self.prefs.vault_cache_roots() && self.vault.remove_rx.is_none() {
            self.vault.inventory = None;
            self.vault.confirm = None;
            self.vault.error = None;
            if self.vault.rx.is_none() {
                self.vault.roots = self.prefs.vault_cache_roots();
            }
        }
        if self.page == Page::VaultCache
            && (self.vault.inventory.is_none() || entering)
            && self.vault.rx.is_none()
            && self.vault.error.is_none()
            && !self.demo
        {
            self.scan_vault_cache(ctx);
        }
    }
    fn load_backup_overview(&mut self, ctx: &Context) {
        let overview = &mut self.vault.backups;
        if overview.rx.is_some() || self.demo {
            overview.loaded = true;
            return;
        }
        let (tx, rx) = mpsc::channel();
        overview.rx = Some(rx);
        let (engines, ctx) = (self.engines.clone(), ctx.clone());
        std::thread::spawn(move || {
            let rows = engines
                .into_iter()
                .map(|engine| {
                    let saved =
                        engine_workspace::plugins::backups::list(&engine).unwrap_or_default();
                    let bytes = saved.iter().map(|backup| backup.bytes).sum();
                    (engine, saved.len(), bytes)
                })
                .collect();
            let _ = tx.send(rows);
            ctx.request_repaint();
        });
    }
    fn refresh_backup_overview(&mut self, ctx: &Context) {
        let managing = self.plugin_work.managing_backups();
        let closed = self.vault.backups.managing && !managing;
        self.vault.backups.managing = managing;
        if !self.vault.backups.loaded || closed {
            self.load_backup_overview(ctx);
        }
        if let Some(rows) = self
            .vault
            .backups
            .rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.vault.backups.rows = rows;
            self.vault.backups.rx = None;
            self.vault.backups.loaded = true;
        }
    }
    /// The size of the cache and its menu at the left, the filters at the right.
    fn cache_bar(&mut self, ui: &mut Ui, theme: &Theme, cache_roots: &[String], scanning: bool) {
        let total = self
            .vault
            .inventory
            .as_ref()
            .map(|i| i.entries.iter().map(|e| e.bytes).sum())
            .unwrap_or(0);
        let count = self
            .vault
            .inventory
            .as_ref()
            .map(|i| i.entries.iter().filter(|e| !e.is_metadata()).count())
            .unwrap_or(0);

        let title = if self.vault.inventory.is_none() && self.vault.rx.is_some() {
            "Calculating cache size…".into()
        } else {
            format!("{} in {count} items", size(total))
        };
        let title = page_bar::title(ui, theme, title);
        let left = title.size().x + 12. + 32. + if scanning { 12. + 24. } else { 0. };
        let sort_width = 160.;
        let location_width = 240.;
        let mut controls = page_bar::CONTROL_GAP + sort_width;
        if cache_roots.len() > 1 {
            controls += location_width + page_bar::CONTROL_GAP;
        }
        let mut bar = page_bar::show(ui, theme, left, controls);
        {
            let ui = &mut bar.left;
            page_bar::add_text(ui, title);
            let menu = dots(ui, theme);
            if std::env::args().any(|a| a == "--cache-health-menu-preview") {
                Popup::open_id(ui.ctx(), menu.id.with("popup"));
            }
            menu::button(theme, &menu).show(|ui| {
                if ui
                    .add_enabled(!scanning, buttons::secondary_button("Refresh cache"))
                    .clicked()
                {
                    self.scan_vault_cache(ui.ctx());
                    ui.close();
                }
                if ui
                    .add(buttons::secondary_button("Verify cache now"))
                    .clicked()
                {
                    self.start_cache_verification(
                        engine_workspace::vault_health::Selection::All,
                        false,
                        ui.ctx(),
                    );
                    ui.close();
                }
                if self.cache_health.busy()
                    && ui
                        .add(buttons::secondary_button("Stop verification"))
                        .clicked()
                {
                    self.cache_health.cancel();
                    ui.close();
                }
                menu::submenu(ui, "Show cache folder", |ui| {
                    for root in cache_roots {
                        if ui
                            .add(buttons::secondary_button(dialog::display_path(root)))
                            .clicked()
                        {
                            if let Err(error) = platform::open_external(root) {
                                self.notify(error);
                            }
                            ui.close();
                        }
                    }
                });
                if ui
                    .add(buttons::secondary_button("Download settings"))
                    .clicked()
                {
                    self.page = Page::Downloads;
                    self.downloads.settings = true;
                    ui.close();
                }
            });
            if scanning {
                ui.add(loading::spinner(theme))
                    .on_hover_text(format!("Scanning cache… {}", self.vault.progress));
            }
        }
        let ui = &mut bar.right;
        if cache_roots.len() > 1 {
            AppComboBox::new(theme, "vault-location")
                .bounded_width(location_width)
                .selected_text(if self.vault.root_filter.is_empty() {
                    "All cache locations".into()
                } else {
                    dialog::display_path(&self.vault.root_filter)
                })
                .show_ui(ui, |ui| {
                    buttons::selectable_value(
                        ui,
                        &mut self.vault.root_filter,
                        String::new(),
                        "All cache locations",
                    );
                    for root in cache_roots {
                        buttons::selectable_value(
                            ui,
                            &mut self.vault.root_filter,
                            root.clone(),
                            dialog::display_path(root),
                        );
                    }
                });
        }
        field::search(
            ui,
            &mut self.vault.search,
            "Search cache…",
            bar.search_width,
            theme,
        );
        let combo = AppComboBox::new(theme, "vault-sort")
            .selected_text(if self.vault.sort_name {
                "Name A-Z"
            } else {
                "Largest first"
            })
            .width(sort_width)
            .show_ui(ui, |ui| {
                buttons::selectable_value(ui, &mut self.vault.sort_name, false, "Largest first");
                buttons::selectable_value(ui, &mut self.vault.sort_name, true, "Name A-Z");
            });
        if self.layout_probe.is_some() && std::env::args().any(|a| a == "--control-menu-preview") {
            Popup::open_id(ui.ctx(), combo.response.id.with("popup"));
        }
    }
    fn backup_bar(&mut self, ui: &mut Ui, theme: &Theme) {
        self.refresh_backup_overview(ui.ctx());
        let backups = &self.vault.backups;
        let total: u64 = backups.rows.iter().map(|row| row.2).sum();
        let count: usize = backups.rows.iter().map(|row| row.1).sum();
        let title = if backups.reading() {
            "Reading plugin backups…".to_owned()
        } else {
            format!(
                "{} in {count} plugin backup{}",
                size(total),
                if count == 1 { "" } else { "s" }
            )
        };
        let title = page_bar::title(ui, theme, title);
        let mut bar = page_bar::show(ui, theme, title.size().x, 0.);
        page_bar::add_text(&mut bar.left, title);
        let note = page_bar::note(ui, theme, "Saved before each plugin update");
        bar.left
            .with_layout(Layout::right_to_left(Align::Center), |ui| {
                page_bar::add_text(ui, note)
            })
            .inner
            .on_hover_text("Before a plugin update, the launcher saves the installed version inside the engine folder so you can restore it. Backups are deleted after the retention period unless you keep them.");
    }
    fn backup_overview(&mut self, ui: &mut Ui, theme: &Theme) {
        let busy = self.vault_busy();
        let mut open = None;
        if self.vault.backups.rows.is_empty() {
            if self.vault.backups.reading() {
                return;
            }
            empty::page(
                ui,
                theme,
                "No installed engines",
                "Plugin backups appear here for each installed engine.",
            );
            return;
        }
        AppScrollArea::vertical(theme)
            .id_salt("storage-backups")
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (engine, count, bytes) in &self.vault.backups.rows {
                    card_frame(theme).inner_margin(14.).show(ui, |ui| {
                        ui.set_width((ui.available_width() - 2.).max(200.));
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!("Unreal Engine {}", engine.version))
                                        .strong()
                                        .color(color(theme.text)),
                                );
                                ui.label(
                                    RichText::new(if *count == 0 {
                                        "No plugin backups".to_owned()
                                    } else {
                                        format!(
                                            "{count} plugin backup{} • {}",
                                            if *count == 1 { "" } else { "s" },
                                            size(*bytes)
                                        )
                                    })
                                    .color(color(theme.muted)),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !busy && *count > 0,
                                        buttons::secondary_button("Manage backups"),
                                    )
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text(
                                        "Keep, restore or delete the plugin backups of this engine",
                                    )
                                    .clicked()
                                {
                                    open = Some(engine.clone());
                                }
                            });
                        });
                    });
                }
            });
        if let Some(engine) = open {
            self.open_plugin_backups(engine, ui.ctx().clone());
        }
    }
    fn vault_busy(&self) -> bool {
        self.transfer.busy()
            || self.plugin_work.busy()
            || self.library_work_pending()
            || self.launcher_updates.blocks_work()
    }
    pub(super) fn vault_cache_page(&mut self, ui: &mut Ui, c: &Canvas) {
        let theme = self.theme.clone();
        let cache_roots = self.prefs.vault_cache_roots();
        if !self.vault.root_filter.is_empty() && !cache_roots.contains(&self.vault.root_filter) {
            self.vault.root_filter.clear();
        }
        let scanning = self.vault.rx.is_some()
            || (self.layout_probe.is_some() && std::env::args().any(|a| a == "--loading-preview"));
        let top = PageHeaderLayout::new().divider_y + FILTER_ROW_GAP;
        let rect = c.rect([
            downloads::PAGE_CONTENT_LEFT,
            top,
            c.width - downloads::PAGE_CONTENT_RIGHT_MARGIN,
            (c.height - top - 52.).max(160.),
        ]);
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            downloads::page_content_style(ui);
            ui.set_width(ui.available_width());
            let shown = self.vault.backups.shown;
            if shown {
                self.backup_bar(ui, &theme);
            } else {
                self.cache_bar(ui, &theme, &cache_roots, scanning);
            }
            if let Some(index) =
                downloads::page_tabs(ui, &theme, &[("Vault Cache", !shown), ("Backups", shown)])
                && (index == 1) != shown
            {
                self.vault.backups.shown = index == 1;
                // Counts may have changed while the other tab was open.
                self.vault.backups.loaded = false;
            }
            ui.spacing_mut().item_spacing = vec2(16., 12.);
            ui.spacing_mut().button_padding = vec2(14., 8.);
            if shown {
                self.backup_overview(ui, &theme);
                return;
            }
            if let Some(error) = &self.vault.error {
                ui.colored_label(color(theme.warning), error);
            }
            let warnings = self
                .vault
                .inventory
                .as_ref()
                .map(|i| i.warnings.clone())
                .unwrap_or_default();
            if !warnings.is_empty() {
                ui.collapsing(
                    format!(
                        "{} inaccessible paths skipped — sizes may be incomplete",
                        warnings.len()
                    ),
                    |ui| {
                        AppScrollArea::vertical(&theme)
                            .max_height(120.)
                            .id_salt("vault-warnings")
                            .show(ui, |ui| {
                                for warning in &warnings {
                                    ui.label(warning);
                                }
                            });
                    },
                );
            }
            let items = self.library.cache_items();
            let mut entries: Vec<_> = self
                .vault
                .inventory
                .as_ref()
                .into_iter()
                .flat_map(|i| &i.entries)
                .filter(|e| !e.is_metadata())
                .map(|e| {
                    let item = vault_cache::match_item(e, items).cloned();
                    let title = item
                        .as_ref()
                        .map(|i| i.title.clone())
                        .unwrap_or_else(|| e.title.clone());
                    (e.clone(), item, title)
                })
                .collect();
            let search = self.vault.search.to_lowercase();
            entries.retain(|(e, _, title)| {
                (self.vault.root_filter.is_empty()
                    || engine_workspace::discovery::path_key(&e.root)
                        == engine_workspace::discovery::path_key(Path::new(
                            &self.vault.root_filter,
                        )))
                    && (title.to_lowercase().contains(&search)
                        || e.path.to_string_lossy().to_lowercase().contains(&search))
            });
            if self.vault.sort_name {
                entries.sort_by_cached_key(|(_, _, title)| title.to_lowercase());
            } else {
                entries.sort_by(|(a, _, _), (b, _, _)| {
                    b.bytes.cmp(&a.bytes).then(a.title.cmp(&b.title))
                });
            }
            if entries.is_empty() {
                if self.vault.rx.is_none() && self.vault.error.is_none() {
                    let (title, detail) = if search.is_empty() {
                        (
                            "No cached downloads",
                            "Fab and engine downloads kept in this folder appear here.",
                        )
                    } else {
                        (
                            "No matching downloads",
                            "Try another search or cache folder.",
                        )
                    };
                    empty::page(ui, &theme, title, detail);
                }
                return;
            }
            AppScrollArea::vertical(&theme)
                .id_salt("vault-cards")
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let columns = ((ui.available_width() + 16.) / 286.).floor().max(1.) as usize;
                    let width = ((ui.available_width() - 16. * (columns - 1) as f32)
                        / columns as f32)
                        .min(360.);
                    for row in entries.chunks(columns) {
                        ui.horizontal_top(|ui| {
                            for (entry, item, title) in row {
                                self.vault_card(ui, &theme, entry, item.as_ref(), title, width);
                            }
                        });
                    }
                });
        });
        self.with_dialog_theme(|app| app.vault_remove_dialog(ui.ctx()));
        if self.vault.chunk_info {
            let theme = theme.dialog_theme();
            let mut open = true;
            dialog::show(
                ui.ctx(),
                &theme,
                "shared-chunks-info",
                "Shared download chunks",
                "Reusable download data saved by this launcher.",
                &mut open,
                |ui| {
                    ui.label("These are verified pieces of downloaded files. The launcher reuses them when installing, updating or repairing engines, plugins and assets, reducing repeat downloads.");
                    ui.label(
                        RichText::new(
                            "Safe to remove when no downloads or installations are running.",
                        )
                        .strong(),
                    );
                    ui.label("Removing these chunks frees disk space. It keeps your installed engines, plugins, projects and separately saved plugin downloads. Future operations may need to download the missing data again and require an internet connection.");
                    ui.label("Cache removal is disabled while this launcher has active or queued transfers.");
                },
            );
            self.vault.chunk_info = open;
        }
    }
    fn vault_card(
        &mut self,
        ui: &mut Ui,
        theme: &Theme,
        entry: &Entry,
        item: Option<&engine_workspace::fab::Item>,
        title: &str,
        width: f32,
    ) {
        ui.push_id(&entry.path, |ui| {
            ui.allocate_ui_with_layout(vec2(width, 0.), Layout::top_down(Align::Min), |ui| {
                let response = ui.interact(
                    Rect::from_min_size(ui.cursor().min, vec2(width, (width - 2.) * 0.54 + 124.)),
                    ui.id().with("context"),
                    Sense::click(),
                );
                hover_card(ui, theme, |ui| {
                    ui.set_width(width - 2.);
                    let (picture, _) = ui
                        .allocate_exact_size(vec2(width - 2., (width - 2.) * 0.54), Sense::hover());
                    let key = item.map(|i| format!("fab:{}", i.key()));
                    if let Some(item) = item {
                        if let Some(url) = item.thumbnail() {
                            self.queue_library_thumbnail(key.clone().unwrap(), url, ui.ctx());
                        }
                    }
                    if let Some(tex) = key.as_ref().and_then(|k| self.textures.get(k)) {
                        paint_thumbnail(
                            ui,
                            tex,
                            picture,
                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                            thumbnail_top_corners(CARD_RADIUS - 1.),
                        );
                    } else {
                        ui.painter().rect_filled(
                            picture,
                            thumbnail_top_corners(CARD_RADIUS - 1.),
                            color(theme.selection),
                        );
                        downloads::draw_icon(
                            ui,
                            theme,
                            Icon::Database,
                            Rect::from_center_size(
                                picture.center()
                                    - if entry.title == "Shared download chunks" {
                                        vec2(0., 24.)
                                    } else {
                                        Vec2::ZERO
                                    },
                                vec2(40., 40.),
                            ),
                            theme.muted,
                        );
                        if entry.title == "Shared download chunks" {
                            ui.painter().text(
                                picture.center() + vec2(0., 16.),
                                Align2::CENTER_CENTER,
                                "Reusable download data",
                                FontId::proportional(14.),
                                color(theme.text),
                            );
                            ui.painter().text(
                                picture.center() + vec2(0., 39.),
                                Align2::CENTER_CENTER,
                                "Safe to remove when idle",
                                FontId::proportional(13.),
                                color(theme.muted),
                            );
                        }
                    }
                    Frame::new().inner_margin(10).show(ui, |ui| {
                        ui.set_width(width - 22.);
                        ui.set_min_height(64.);
                        ui.add(
                            Label::new(RichText::new(title).color(color(theme.text))).truncate(),
                        )
                        .on_hover_text(title);
                        self.cache_entry_health(ui, &entry.path);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{}{}",
                                    size(entry.bytes),
                                    if entry.incomplete { " (partial)" } else { "" }
                                ))
                                .color(color(theme.muted)),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let menu = dots(ui, theme);
                                if std::env::args()
                                    .any(|a| a == "--cache-health-entry-menu-preview")
                                    && title == "PCGEx"
                                {
                                    Popup::open_id(ui.ctx(), menu.id.with("popup"));
                                }
                                menu::button(theme, &menu)
                                    .show(|ui| self.vault_entry_menu(ui, entry, item));
                            });
                        });
                    });
                });
                menu::context(theme, &response).show(|ui| self.vault_entry_menu(ui, entry, item));
                response.on_hover_text(entry.path.display().to_string());
            });
        });
    }
    fn vault_entry_menu(
        &mut self,
        ui: &mut Ui,
        entry: &Entry,
        item: Option<&engine_workspace::fab::Item>,
    ) {
        if ui
            .add(buttons::secondary_button("Verify cached files"))
            .clicked()
        {
            self.start_cache_verification(
                engine_workspace::vault_health::Selection::Entry(entry.path.clone()),
                false,
                ui.ctx(),
            );
            ui.close();
        }
        if entry.title == "Shared download chunks"
            && ui
                .add(buttons::secondary_button("About shared download chunks"))
                .clicked()
        {
            self.vault.chunk_info = true;
            ui.close();
        }
        if ui
            .add(buttons::secondary_button("Show in folder"))
            .clicked()
        {
            let folder = if entry.path.is_file() {
                entry.path.parent().unwrap_or(&entry.path)
            } else {
                &entry.path
            };
            if let Err(e) = platform::open_external(&folder.to_string_lossy()) {
                self.notify(e);
            }
            ui.close();
        }
        if let Some(item) = item {
            if ui
                .add(buttons::secondary_button("Open in Library"))
                .clicked()
            {
                self.open_cached_library_item(item);
                ui.close();
            }
        }
        ui.separator();
        if ui.add_enabled(entry.removable && !self.vault_busy() && !self.demo && self.vault.rx.is_none(),buttons::secondary_button("Remove cached files")).on_disabled_hover_text("Wait for transfers and cache scanning to finish. Shared metadata and inaccessible entries cannot be removed here.").clicked() {
            self.vault.confirm=Some(entry.clone()); ui.close();
        }
    }
    fn vault_remove_dialog(&mut self, ctx: &Context) {
        let Some(entry) = self.vault.confirm.clone() else {
            return;
        };
        let mut open = true;
        let mut remove = false;
        let theme = self.theme.clone();
        dialog::show(
            ctx,
            &theme,
            "remove-vault-cache",
            "Remove cached files",
            &format!("{} - {}", entry.title, size(entry.bytes)),
            &mut open,
            |ui| {
                dialog::info(
                    ui,
                    &theme,
                    "Cache location",
                    &entry.path.display().to_string(),
                );
                ui.label("Installed projects, engines and plugins are kept. Future installs may need to download these files again.");
                if entry.title == "Shared download chunks" {
                    ui.label("Safe to remove while transfers are idle. These reusable pieces of downloaded files help avoid repeat downloads. Removing them keeps installed content and separately saved plugin downloads, but future installs, updates or repairs may need to download the data again.");
                }
                if self.vault.remove_rx.is_some() {
                    ui.horizontal(|ui| {
                        ui.add(loading::spinner(&theme));
                        ui.label("Removing cached files…");
                    });
                } else {
                    remove = dialog::footer(ui, &theme, "Remove", !self.vault_busy(), true);
                }
            },
        );
        if remove
            && self.prefs.vault_cache_roots().iter().any(|root| {
                engine_workspace::discovery::path_key(Path::new(root))
                    == engine_workspace::discovery::path_key(&entry.root)
            })
        {
            self.cache_health.cancel();
            self.cache_health.forget(&entry.path);
            let root = entry.root.clone();
            let (tx, rx) = mpsc::channel();
            self.vault.remove_rx = Some(rx);
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(vault_cache::remove(&root, &entry));
                ctx.request_repaint();
            });
        }
        if !open && self.vault.remove_rx.is_none() {
            self.vault.confirm = None;
        }
    }
}
