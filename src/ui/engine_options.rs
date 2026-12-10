use super::*;
use engine_workspace::{
    engine_components::{self, Stamp, Summary},
    installer::Plan,
    maintenance,
    storage::Retry,
};

#[derive(Default)]
pub(super) struct Options {
    path: String,
    stamp: Stamp,
    receiver: Option<Receiver<Result<(Stamp, Summary), String>>>,
    summary: Option<Summary>,
    selected: Vec<String>,
    fresh_install: bool,
    disk: u64,
    download: u64,
    error: String,
    search: String,
    filter: Filter,
}
#[derive(Clone, Copy, Default, PartialEq)]
enum Filter {
    #[default]
    All,
    Installed,
    NotInstalled,
}
struct Module {
    title: &'static str,
    description: &'static str,
    requires: Option<&'static str>,
    /// Projects may use content that comes with this module.
    used_by_projects: bool,
}
const fn plain(title: &'static str, description: &'static str) -> Module {
    Module {
        title,
        description,
        requires: None,
        used_by_projects: false,
    }
}
const fn content(title: &'static str, description: &'static str) -> Module {
    Module {
        used_by_projects: true,
        ..plain(title, description)
    }
}
const fn needs_ios(title: &'static str, description: &'static str) -> Module {
    Module {
        requires: Some(IOS),
        ..plain(title, description)
    }
}
const CORE: &str = "";
const IOS: &str = "platform_IOS";
/// Modules in display order. The dialog shows only those an engine version includes.
const MODULES: &[(&str, Module)] = &[
    (
        CORE,
        plain(
            "Core components",
            "The Unreal Editor and everything it needs to run.",
        ),
    ),
    (
        "templates",
        content(
            "Templates and feature packs",
            "Starting points and sample content for new projects.",
        ),
    ),
    (
        "starter_content",
        content(
            "Starter content",
            "Sample meshes, materials and effects to add to your projects.",
        ),
    ),
    (
        "engine_source",
        plain(
            "Engine source",
            "Engine .cpp files for browsing and debugging, not rebuilding.",
        ),
    ),
    (
        "metahuman_content",
        content(
            "MetaHuman Creator core data",
            "Core data needed by the MetaHuman Creator plugin.",
        ),
    ),
    (
        "editor_symbols",
        plain(
            "Editor symbols for debugging",
            "Symbols for debugging C++ projects and crash reports.",
        ),
    ),
    (
        "platform_Android",
        plain(
            "Android",
            "Binaries for packaging projects for Android devices.",
        ),
    ),
    (
        IOS,
        plain(
            "iOS",
            "Binaries for packaging projects for iPhone and iPad.",
        ),
    ),
    (
        "platform_Linux",
        plain(
            "Linux",
            "Binaries for packaging projects for Linux computers and servers.",
        ),
    ),
    (
        "platform_TVOS",
        needs_ios("tvOS", "Binaries for packaging projects for Apple TV."),
    ),
    (
        "platform_VOS",
        needs_ios(
            "visionOS",
            "Binaries for packaging projects for Apple Vision Pro.",
        ),
    ),
    (
        "platform_WinARM64",
        plain(
            "Windows Arm64",
            "Binaries for packaging projects for Windows on Arm.",
        ),
    ),
];
fn module(tag: &str) -> Option<&'static Module> {
    MODULES.iter().find(|(t, _)| *t == tag).map(|(_, m)| m)
}
fn title(tag: &str) -> &str {
    module(tag).map_or(tag, |m| m.title)
}
fn size(bytes: u64) -> String {
    if bytes == 0 {
        "0 B".into()
    } else if bytes < 1_000_000_000 {
        format!("{:.2} MB", bytes as f64 / 1_000_000.)
    } else {
        format!("{:.2} GB", bytes as f64 / 1_000_000_000.)
    }
}
impl Options {
    pub(super) fn from_install_plan(plan: &Plan) -> Self {
        let mut options = Self {
            fresh_install: true,
            ..Self::default()
        };
        options.show(Summary::new(plan));
        options
    }
    fn show(&mut self, summary: Summary) {
        self.selected = summary.selected.clone();
        self.summary = Some(summary);
        self.totals();
    }
    fn totals(&mut self) {
        let Some(summary) = &self.summary else {
            return;
        };
        self.disk = summary.disk(&self.selected);
        self.download = summary.download(
            &self.selected,
            (!self.fresh_install).then_some(summary.selected.as_slice()),
        );
    }
    /// Turn a module on or off together with the modules that depend on it.
    fn toggle(&mut self, tag: &str) {
        if self.selected(tag) {
            self.selected
                .retain(|t| t != tag && module(t).and_then(|m| m.requires) != Some(tag));
        } else {
            let required = module(tag).and_then(|m| m.requires);
            for tag in [Some(tag), required].into_iter().flatten() {
                if !self.selected(tag) {
                    self.selected.push(tag.into());
                }
            }
        }
        self.totals();
    }
    fn selected(&self, tag: &str) -> bool {
        tag == CORE || self.selected.iter().any(|t| t == tag)
    }
    fn installed(&self, tag: &str) -> bool {
        !self.fresh_install
            && (tag == CORE
                || self
                    .summary
                    .as_ref()
                    .is_some_and(|s| s.selected.iter().any(|t| t == tag)))
    }
    fn may_break_projects(&self, tag: &str) -> bool {
        self.installed(tag)
            && !self.selected(tag)
            && module(tag).is_some_and(|m| m.used_by_projects)
    }
    /// Modules this engine includes that match the search and filter.
    fn visible(&self) -> Vec<String> {
        let Some(summary) = &self.summary else {
            return vec![];
        };
        let known = MODULES
            .iter()
            .map(|(tag, _)| *tag)
            .filter(|tag| *tag == CORE || summary.tags.iter().any(|t| t == tag));
        let other = summary
            .tags
            .iter()
            .map(String::as_str)
            .filter(|tag| module(tag).is_none());
        let search = self.search.trim().to_lowercase();
        known
            .chain(other)
            .filter(|tag| match self.filter {
                Filter::All => true,
                Filter::Installed => self.installed(tag),
                Filter::NotInstalled => !self.installed(tag),
            })
            .filter(|tag| {
                title(tag).to_lowercase().contains(&search)
                    || module(tag).is_some_and(|m| m.description.to_lowercase().contains(&search))
            })
            .map(str::to_owned)
            .collect()
    }
    fn disk_change(&self) -> String {
        let before = self
            .summary
            .as_ref()
            .map_or(0, |summary| summary.disk(&summary.selected));
        if self.fresh_install {
            format!("Required storage: {}", size(self.disk))
        } else if self.disk > before {
            format!("Adds {} to disk", size(self.disk - before))
        } else if self.disk < before {
            format!("Frees {} on disk", size(before - self.disk))
        } else {
            "No change to disk usage".into()
        }
    }
    /// Render-only state for the layout probe: one module removed and two added.
    pub(super) fn preview_changes(&mut self) {
        if self.summary.is_some() && !self.changed() {
            self.toggle("templates");
            self.toggle("platform_TVOS");
        }
    }
    fn changed(&self) -> bool {
        self.summary.as_ref().is_some_and(|summary| {
            summary.selected.iter().any(|t| !self.selected.contains(t))
                || self.selected.iter().any(|t| !summary.selected.contains(t))
        })
    }
}
const CARD_PADDING: f32 = 16.;
const CARD_GAP: f32 = 8.;
/// Room for the size and switch beside a title.
const CARD_CONTROLS: f32 = 130.;

/// One module as a wide row: title, size and switch above its description.
/// Returns whether the user toggled it.
fn module_card(ui: &mut Ui, theme: &Theme, options: &Options, tag: &str) -> bool {
    let enabled = tag != CORE;
    let on = options.selected(tag);
    let width = ui.available_width().floor();
    let inner = width - 2. * CARD_PADDING;
    let text = |text: &str, font: FontId, tint: [u8; 3], line: f32, width: f32| {
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = width;
        job.append(
            text,
            0.,
            egui::TextFormat {
                font_id: font,
                color: color(tint),
                line_height: Some(line),
                ..Default::default()
            },
        );
        ui.painter().layout_job(job)
    };
    let heading = text(
        title(tag),
        FontId::new(16., FontFamily::Name("semibold".into())),
        theme.text,
        20.,
        inner - CARD_CONTROLS,
    );
    let description = text(
        module(tag).map_or("Optional files for this engine version.", |m| m.description),
        FontId::proportional(14.),
        theme.muted,
        20.,
        inner,
    );
    let warning = options.may_break_projects(tag);
    let text_bottom = CARD_PADDING + heading.size().y + 6. + description.size().y;
    let height = text_bottom + if warning { 26. } else { 0. } + CARD_PADDING;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height.ceil()), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, on, title(tag)));
    let highlighted = enabled && response.hovered();
    paint_card(ui, theme, rect, CARD_RADIUS, highlighted, false);
    let painter = ui.painter();
    if enabled && response.has_focus() {
        let focus = Stroke::new(1., color(theme.accent));
        painter.rect_stroke(rect, CARD_RADIUS, focus, StrokeKind::Inside);
    }
    let at = rect.min + Vec2::splat(CARD_PADDING);
    let title_center = at.y + 10.;
    let note = |at: Pos2, text: &str, tint: [u8; 3]| {
        painter.text(
            at,
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(13.),
            color(tint),
        );
    };
    let requirement = if enabled {
        module(tag)
            .and_then(|m| m.requires)
            .map(|required| format!("Requires {}", title(required)))
    } else {
        Some("Required".into())
    };
    if let Some(requirement) = requirement {
        note(
            pos2(at.x + heading.size().x + 10., title_center + 1.),
            &requirement,
            theme.muted,
        );
    }
    let description_at = at + vec2(0., heading.size().y + 6.);
    painter.galley(at, heading, color(theme.text));
    painter.galley(description_at, description, color(theme.muted));
    if warning {
        let y = rect.top() + text_bottom + 16.;
        let icon = Rect::from_center_size(pos2(at.x + 7., y), vec2(13., 11.));
        painter.add(Shape::convex_polygon(
            vec![icon.center_top(), icon.right_bottom(), icon.left_bottom()],
            color(theme.warning),
            Stroke::new(1.5, color(theme.warning)),
        ));
        let mark = Stroke::new(1.5, color(theme.card));
        let x = icon.center().x;
        for (top, bottom) in [(4., 7.5), (8.8, 10.3)] {
            painter.line_segment(
                [pos2(x, icon.top() + top), pos2(x, icon.top() + bottom)],
                mark,
            );
        }
        note(pos2(at.x + 20., y), "May break projects", theme.warning);
    }
    let switch = Rect::from_min_size(
        pos2(rect.right() - CARD_PADDING - buttons::SWITCH_SIZE.x, at.y),
        buttons::SWITCH_SIZE,
    );
    buttons::paint_switch(ui, theme, switch, on, enabled, highlighted);
    let bytes = options.summary.as_ref().map_or(0, |summary| {
        if enabled {
            summary.size(tag)
        } else {
            summary.core_size()
        }
    });
    painter.text(
        pos2(switch.left() - 12., title_center),
        Align2::RIGHT_CENTER,
        size(bytes),
        FontId::proportional(14.),
        color(theme.muted),
    );
    enabled && response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// A titled list of module cards. Returns the module the user toggled.
fn module_list(
    ui: &mut Ui,
    theme: &Theme,
    options: &Options,
    heading: &str,
    tags: &[String],
) -> Option<String> {
    ui.spacing_mut().item_spacing.y = CARD_GAP;
    ui.label(
        RichText::new(heading)
            .font(FontId::new(18., FontFamily::Name("semibold".into())))
            .color(color(theme.text)),
    );
    if tags.is_empty() {
        ui.label(
            RichText::new("No matching modules.")
                .size(14.)
                .color(color(theme.muted)),
        );
    }
    let mut toggled = None;
    for tag in tags {
        if module_card(ui, theme, options, tag) {
            toggled = Some(tag.clone());
        }
    }
    toggled
}

/// Search, filters and the module lists above a fixed summary. Returns true to apply.
fn modules_view(
    ui: &mut Ui,
    theme: &Theme,
    options: &mut Options,
    action: &str,
    enabled: bool,
) -> bool {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        // A new installation has nothing installed to filter by.
        if !options.fresh_install {
            for (filter, label) in [
                (Filter::All, "All"),
                (Filter::Installed, "Installed"),
                (Filter::NotInstalled, "Not installed"),
            ] {
                if buttons::tab(ui, theme, options.filter == filter, label, 0.).clicked() {
                    options.filter = filter;
                }
            }
            ui.add_space(8.);
        }
        let width = ui.available_width();
        field::search(ui, &mut options.search, "Search modules", width, theme);
    });
    let mut toggled = None;
    // Keep the summary and action in view; only the cards scroll.
    let height = (ui.ctx().content_rect().height() - 340.).clamp(180., 560.);
    AppScrollArea::vertical(theme)
        .id_salt("engine-modules")
        .max_height(height)
        .auto_shrink([false, false])
        .inner_margin(scrollbar::GRID_MARGIN)
        .show(ui, |ui| {
            let (platforms, components): (Vec<_>, Vec<_>) = options
                .visible()
                .into_iter()
                .partition(|tag| tag.starts_with("platform_"));
            let lists = [
                ("Engine components", components),
                ("Target platforms", platforms),
            ];
            if ui.available_width() >= 700. {
                ui.spacing_mut().item_spacing.x = 16.;
                ui.columns(2, |columns| {
                    for (ui, (heading, tags)) in columns.iter_mut().zip(&lists) {
                        toggled = toggled
                            .take()
                            .or(module_list(ui, theme, options, heading, tags));
                    }
                });
            } else {
                for (heading, tags) in &lists {
                    toggled = toggled
                        .take()
                        .or(module_list(ui, theme, options, heading, tags));
                }
            }
        });
    if let Some(tag) = toggled {
        options.toggle(&tag);
    }
    ui.separator();
    let warning = MODULES
        .iter()
        .any(|(tag, _)| options.may_break_projects(tag));
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 40.),
        Layout::right_to_left(Align::Center),
        |ui| {
            let apply = ui
                .add_enabled(
                    enabled && (options.fresh_install || options.changed()),
                    primary_button(action, theme).min_size(vec2(120., COMPACT_BUTTON_HEIGHT)),
                )
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked();
            let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
            let line = |at: Pos2, align: Align2, text: &str, tint: [u8; 3]| {
                ui.painter()
                    .text(at, align, text, FontId::proportional(13.), color(tint));
            };
            let disk = options.disk_change();
            let right = rect.right_center();
            if options.download > 0 {
                let download = format!("Download size: {}", size(options.download));
                line(
                    right - vec2(0., 10.),
                    Align2::RIGHT_CENTER,
                    &download,
                    theme.muted,
                );
                line(
                    right + vec2(0., 10.),
                    Align2::RIGHT_CENTER,
                    &disk,
                    theme.muted,
                );
            } else {
                line(right, Align2::RIGHT_CENTER, &disk, theme.muted);
            }
            if warning {
                line(
                    rect.left_center(),
                    Align2::LEFT_CENTER,
                    "Removing this may break existing projects",
                    theme.warning,
                );
            }
            apply
        },
    )
    .inner
}
impl Workspace {
    pub(super) fn install_component_dialog(&mut self, ctx: &Context) {
        let Some(options) = self.transfer.component_options.as_mut() else {
            return;
        };
        let mut open = true;
        let mut apply = false;
        dialog::show_with_icon(
            ctx,
            &self.theme.clone(),
            "install-component-options",
            "Installation options",
            "Choose engine components and target platforms.",
            &mut open,
            None,
            |ui| apply = modules_view(ui, &self.theme, options, "Apply", true),
        );
        if apply {
            if let (Some(plan), Some(options)) = (
                self.transfer.operation.plan_mut(),
                &self.transfer.component_options,
            ) {
                plan.selected = options.selected.clone();
            }
        }
        if apply || !open {
            self.transfer.component_options = None;
        }
    }
    pub(super) fn engine_options_dialog(&mut self, ctx: &Context) {
        let Some(engine) = self.engine_options.clone() else {
            return;
        };
        let stamp = Stamp::read(Path::new(&engine.path));
        if self.options.path != engine.path
            || (self.options.receiver.is_none() && self.options.stamp != stamp)
        {
            self.options = Options {
                path: engine.path.clone(),
                stamp: stamp.clone(),
                ..Default::default()
            };
            if self.demo {
                self.options.error =
                    "Component options require an installed engine's Epic manifest.".into();
            } else if let Some(summary) =
                self.workspace_cache.component_summary(&engine.path, &stamp)
            {
                self.options.show(summary);
            } else {
                let (tx, rx) = mpsc::channel();
                self.options.receiver = Some(rx);
                let engine = engine.clone();
                let session = storage::load_session();
                let snapshot = self.snapshot.clone();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(engine_components::load(
                        &engine,
                        session.as_ref(),
                        &snapshot,
                    ));
                    ctx.request_repaint();
                });
            }
        }
        if let Some(result) = self
            .options
            .receiver
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.options.receiver = None;
            match result {
                Ok((stamp, summary)) => {
                    self.workspace_cache.remember_components(
                        engine.path.clone(),
                        stamp.clone(),
                        summary.clone(),
                    );
                    self.options.stamp = stamp;
                    self.options.show(summary);
                }
                Err(e) => self.options.error = e,
            }
        }
        let mut open = true;
        let mut apply = false;
        let busy = self.transfer.busy() || self.plugin_work.mutating;
        dialog::show_with_icon(
            ctx,
            &self.theme.clone(),
            "engine-options",
            &format!("Engine options - UE {}", engine.version),
            "Choose components and target platforms for this installation.",
            &mut open,
            None,
            |ui| {
                if self.options.receiver.is_some() {
                    ui.horizontal(|ui| {
                        ui.add(loading::spinner(&self.theme));
                        ui.label("Loading installed engine components...");
                    });
                }
                if !self.options.error.is_empty() {
                    ui.label(RichText::new(&self.options.error).color(color(self.theme.warning)));
                }
                if self.options.summary.is_some() {
                    apply = modules_view(ui, &self.theme, &mut self.options, "Modify", !busy);
                }
            },
        );
        if !open {
            self.engine_options = None;
            // Discard unapplied changes; the sizes stay ready for the next time.
            if let Some(summary) = &self.options.summary {
                self.options.selected = summary.selected.clone();
            }
            self.options.search.clear();
            self.options.filter = Filter::All;
            self.options.totals();
        }
        if apply {
            let selected = self.options.selected.clone();
            if self.start_component_change(engine, selected, ctx) {
                self.engine_options = None;
                self.options = Options::default();
            }
        }
    }

    /// Apply `selected` to `engine`. The worker reads the installed manifest first.
    pub(super) fn start_component_change(
        &mut self,
        engine: Installation,
        selected: Vec<String>,
        ctx: &Context,
    ) -> bool {
        if self.transfer.busy() || self.plugin_work.mutating {
            self.notify("Another engine operation is running.");
            return false;
        }
        self.transfer = transfers::Transfers {
            state: "Applying engine component changes".into(),
            retry: Some(Retry::Components {
                path: engine.path.clone(),
                selected: selected.clone(),
            }),
            ..Default::default()
        };
        let Some(worker) = self.transfer.operation.maintain(
            engine_workspace::engine_operation::Kind::Components,
            engine.clone(),
        ) else {
            return false;
        };
        let (tx, control, progress) = (worker.events, worker.control, worker.progress);
        progress.lock().unwrap().phase = "Loading the installed build manifest".into();
        self.page = Page::Downloads;
        let session = storage::load_session();
        let snapshot = self.snapshot.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result =
                maintenance::prepare(&engine, session.as_ref(), &snapshot).and_then(|original| {
                    maintenance::change_components(&original, selected, &control, progress)
                });
            let _ = tx.send(transfers::Event::Maintained(engine, false, result));
            ctx.request_repaint();
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_workspace::buildpatch::{File, Manifest, Part};

    fn options(tags: &[&str], selected: &[&str]) -> Options {
        let files = std::iter::once(None)
            .chain(tags.iter().map(Some))
            .map(|tag| File {
                tags: tag.iter().map(|t| t.to_string()).collect(),
                parts: vec![Part {
                    size: 5_000_000,
                    ..Default::default()
                }],
                ..Default::default()
            })
            .collect();
        let mut options = Options::default();
        options.show(Summary::new(&Plan {
            manifest: Manifest {
                files,
                ..Default::default()
            },
            bases: vec![],
            target: Default::default(),
            tags: vec![],
            selected: selected.iter().map(|t| t.to_string()).collect(),
        }));
        options
    }

    #[test]
    fn apple_platforms_bring_ios_and_leave_with_it() {
        for tag in ["platform_TVOS", "platform_VOS"] {
            let mut options = options(&[IOS, "platform_TVOS", "platform_VOS"], &[]);
            options.toggle(tag);
            assert!(options.selected(tag) && options.selected(IOS));
            assert_eq!(options.disk_change(), "Adds 10.00 MB to disk");
            options.toggle(IOS);
            assert!(!options.changed());
            assert_eq!(options.disk_change(), "No change to disk usage");
        }
    }

    #[test]
    fn warning_is_only_for_removing_installed_project_content() {
        let mut options = options(
            &["templates", "metahuman_content", IOS],
            &["templates", IOS],
        );
        assert!(!options.may_break_projects("templates"));
        assert!(!options.may_break_projects("metahuman_content"));
        options.toggle("templates");
        options.toggle(IOS);
        assert!(options.may_break_projects("templates"));
        assert!(!options.may_break_projects(IOS));
        assert_eq!(options.disk_change(), "Frees 10.00 MB on disk");
    }

    #[test]
    fn modules_are_described_and_filtered() {
        let descriptions: std::collections::HashSet<_> =
            MODULES.iter().map(|(_, m)| m.description).collect();
        assert_eq!(descriptions.len(), MODULES.len());
        let mut options = options(&["templates", IOS, "future_module"], &["templates"]);
        assert_eq!(options.visible(), [CORE, "templates", IOS, "future_module"]);
        options.filter = Filter::Installed;
        assert_eq!(options.visible(), [CORE, "templates"]);
        options.filter = Filter::NotInstalled;
        assert_eq!(options.visible(), [IOS, "future_module"]);
        options.search = "IPHONE".into();
        assert_eq!(options.visible(), [IOS]);
    }
}
