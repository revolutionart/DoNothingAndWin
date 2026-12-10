use super::*;
use engine_workspace::discovery;

// Opt-in render regression probe. Uses the real native window and renderer;
// never starts transfers or writes workspace preferences.
pub(super) struct LayoutProbe {
    directory: std::path::PathBuf,
    step: usize,
    phase: u8,
    deadline: Instant,
    activity: bool,
    engine_activity: bool,
    engine_update: bool,
    plugin_backups: bool,
    plugin_design: bool,
    project_finder: bool,
    library_organization: bool,
    plugin_install: bool,
    library_queue: bool,
    pub(super) project_menu: bool,
    empty_projects: bool,
    page: Option<Page>,
}
const CASES: &[(f32, f32, bool)] = &[
    (1000., 680., false),
    (1200., 800., false),
    (1400., 900., false),
    (1586., 992., false),
    (1920., 1080., false),
    (1000., 680., true),
    (1200., 800., true),
    (1400., 900., true),
    (1586., 992., true),
    (1920., 1080., true),
];
/// `--pointer=x,y` keeps the pointer at a point of the window, to render hover looks.
pub(super) fn pointer() -> Option<Pos2> {
    std::env::args().find_map(|arg| {
        let (x, y) = arg.strip_prefix("--pointer=")?.split_once(',')?;
        Some(pos2(x.parse().ok()?, y.parse().ok()?))
    })
}
impl LayoutProbe {
    pub(super) fn from_args() -> Option<Self> {
        let directory = std::env::args().find_map(|a| {
            a.strip_prefix("--layout-probe=")
                .map(std::path::PathBuf::from)
        })?;
        std::fs::create_dir_all(&directory).expect("create layout probe directory");
        Some(Self {
            directory,
            step: 0,
            phase: 0,
            deadline: Instant::now(),
            activity: std::env::args().any(|a| a == "--plugin-activity-preview"),
            engine_activity: std::env::args().any(|a| a == "--engine-activity-preview"),
            engine_update: std::env::args().any(|a| a == "--engine-update-preview"),
            plugin_backups: std::env::args().any(|a| a == "--plugin-backups-preview"),
            plugin_design: std::env::args().any(|a| a == "--plugin-design-preview"),
            project_finder: std::env::args().any(|a| a == "--project-finder-preview"),
            plugin_install: std::env::args().any(|a| {
                a == "--plugin-install-preview"
                    || a == "--queued-install-preview"
                    || a == "--queued-asset-preview"
                    || a == "--plugin-download-preview"
            }),
            library_queue: std::env::args().any(|a| {
                matches!(
                    a.as_str(),
                    "--library-queue-preview"
                        | "--queued-install-preview"
                        | "--queued-asset-preview"
                )
            }),
            project_menu: std::env::args().any(|a| a == "--project-menu-preview"),
            library_organization: std::env::args().any(|a| a == "--library-organization-preview"),
            empty_projects: std::env::args().any(|a| a == "--empty-projects-preview"),
            page: std::env::args().find_map(|a| match a.as_str() {
                "--settings-preview" => Some(Page::Settings),
                "--library-organization-preview"
                | "--plugin-install-preview"
                | "--plugin-download-preview"
                | "--queued-install-preview"
                | "--queued-asset-preview"
                | "--create-project-preview"
                | "--asset-overwrite-preview"
                | "--asset-failure-preview" => Some(Page::Library),
                "--page-preview=downloads" | "--library-queue-preview" => Some(Page::Downloads),
                "--page-preview=library" => Some(Page::Library),
                "--page-preview=free-offers" => Some(Page::FreeOffers),
                "--page-preview=vault-cache" => Some(Page::VaultCache),
                "--page-preview=engines" => Some(Page::Engines),
                "--page-preview=projects" | "--project-menu-preview" => Some(Page::Projects),
                "--page-preview=workspace" => Some(Page::Workspace),
                _ => None,
            }),
        })
    }
}
impl Workspace {
    pub(super) fn run_layout_probe(&mut self, ctx: &Context) {
        let Some(mut probe) = self.layout_probe.take() else {
            return;
        };
        if probe.step
            >= if probe.page.is_some()
                || std::env::args().any(|arg| arg == "--startup-view-preview")
            {
                5
            } else {
                CASES.len()
            }
        {
            if probe.library_queue
                || std::env::args().any(|a| a == "--plugin-download-activity-preview")
                || std::env::args().any(|a| {
                    a == "--plugin-install-progress-preview"
                        || a == "--plugin-install-streaming-preview"
                })
            {
                self.finish_library_preview();
            }
            self.plugin_work.mutating = false;
            self.transfer.operation = Default::default();
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        let (width, height, plugins) = CASES[probe.step];
        let create_project = std::env::args().any(|a| a == "--create-project-preview");
        if probe.phase == 0 {
            if create_project {
                self.preview_create_project();
            }
            if std::env::args().any(|a| a == "--engine-preview-notice") {
                if std::env::args().any(|a| a == "--engine-preview-dismissed") {
                    self.prefs.dismissed_engine_previews.insert("5.9".into());
                }
                self.snapshot.releases.retain(|r| r.app != "UE_5.9");
                self.snapshot.releases.insert(
                    0,
                    Release {
                        preview_label: None,
                        app: "UE_5.9".into(),
                        catalog_id: String::new(),
                        channel: "Live".into(),
                        platform: "Windows".into(),
                        version: EngineVersion::parse("5.9.0"),
                        build: Some("5.9.0-60351404+++UE5+Release-5.9-Windows".into()),
                        preview: true,
                    },
                );
                if std::env::args().any(|a| a == "--engine-preview-card") {
                    self.add_engine_draft("UE_5.9");
                }
            }
            if std::env::args().any(|a| {
                a == "--plugin-install-progress-preview"
                    || a == "--plugin-install-streaming-preview"
            }) {
                self.preview_install_progress(
                    std::env::args().any(|a| a == "--plugin-install-streaming-preview"),
                );
            }
            if std::env::args().any(|arg| arg == "--multi-cache-preview") {
                self.prefs.vault_cache_paths =
                    vec!["E:/Epic Vault Cache".into(), "F:/Studio/Vault Cache".into()];
                self.prefs.ask_vault_cache = true;
                if probe.page == Some(Page::Downloads) {
                    self.downloads.settings = true;
                }
            }
            if std::env::args().any(|arg| arg == "--sidebar-update-preview") {
                self.launcher_updates.available = Some(engine_workspace::launcher_update::Update {
                    version: "Preview".into(),
                    release_url: String::new(),
                    download_url: String::new(),
                    size: 0,
                    sha256: None,
                });
            }
            if std::env::args().any(|arg| arg == "--scan-results-preview") {
                self.scan.summary = "Scan complete: 21 projects; 2155 folders searched; 1 inaccessible folder; 1 linked folder skipped.".into();
                self.scan.skipped_folders = vec![
                    discovery::SkippedFolder {
                        path: "D:/Unreal Projects/Shared Studio/Restricted project archive".into(),
                        reason: "Could not read folder: Access is denied. (os error 5)".into(),
                        linked: false,
                    },
                    discovery::SkippedFolder {
                        path: "D:/Unreal Projects/Linked projects".into(),
                        reason: "Folder link or reparse point was not followed.".into(),
                        linked: true,
                    },
                ];
            }
            if probe.activity || probe.engine_activity || probe.engine_update {
                self.plugin_work.mutating = false;
                self.plugin_work.progress = None;
                self.transfer.operation = Default::default();
            }
            ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(30., 30.)));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(width, height)));
            self.plugin_engine = None;
            self.project_scroll = 0.;
            if std::env::args().any(|a| a == "--project-categories-preview") {
                self.prefs.project_categories = vec!["Games".into(), "Client work".into()];
                let project = self.projects.first().map(|p| p.path.clone());
                self.prefs
                    .project_category_assignments
                    .insert(project.unwrap_or_default(), "Games".into());
                self.category_manager = true;
                // The last sizes show a rename.
                self.category_renaming = (probe.step >= 2).then(|| "Client work".into());
                self.category_name = self.category_renaming.clone().unwrap_or_default();
            }
            if std::env::args().any(|a| a == "--plugin-updates-preview") {
                // Render-only: the first engine has one update, the second has twelve.
                for (engine, count) in self.engines.iter().zip([1, 12]) {
                    let rows = (0..count)
                        .map(|n| engine_workspace::plugins::Checked {
                            plugin: engine_workspace::plugins::Plugin {
                                name: format!("Example plugin {}", n + 1),
                                version: "1.0".into(),
                                number: 1,
                                descriptor: format!("example-{n}.uplugin").into(),
                                catalog_id: None,
                            },
                            available_version: Some("1.1".into()),
                            update: Some(engine_workspace::plugins::Update {
                                version: "1.1".into(),
                                number: 2,
                                manifest: Default::default(),
                                bases: vec![],
                                prefix: Default::default(),
                            }),
                            status: "Update available".into(),
                        })
                        .collect();
                    self.library
                        .catalogue
                        .checked(engine.path.clone(), Instant::now(), rows);
                }
            }
            if plugins && !self.engines.is_empty() {
                self.show_plugins((self.engines.len() - 1).min(1));
                if probe.plugin_design {
                    // Render-only comparison states. No package is fetched or installed.
                    let rows = self
                        .plugins
                        .iter()
                        .enumerate()
                        .map(|(index, plugin)| engine_workspace::plugins::Checked {
                            plugin: plugin.clone(),
                            available_version: Some(if index == 0 {
                                "2.85".into()
                            } else {
                                plugin.version.clone()
                            }),
                            update: (index == 0).then(|| engine_workspace::plugins::Update {
                                version: "2.85".into(),
                                number: 285,
                                manifest: Default::default(),
                                bases: vec![],
                                prefix: Default::default(),
                            }),
                            status: if index == 1 {
                                "Managed by its publisher".into()
                            } else {
                                "Up to date".into()
                            },
                        })
                        .collect();
                    if let Some(i) = self.plugin_engine {
                        self.library.catalogue.checked(
                            self.engines[i].path.clone(),
                            Instant::now(),
                            rows,
                        );
                    }
                    self.plugin_work.status = "Design preview".into();
                    if std::env::args().any(|a| a == "--plugin-remove-preview") {
                        self.plugin_work.preview_remove(
                            &self.engines[(self.engines.len() - 1).min(1)],
                            self.plugins.first(),
                        );
                    }
                    if std::env::args().any(|a| a == "--plugin-check-preview") {
                        self.plugin_work.preview_check(self.plugins.len());
                    }
                }
            }
            if probe.activity {
                self.plugin_work.preview_activity();
                if !plugins {
                    self.page = Page::Downloads;
                }
            }
            if probe.engine_activity && !plugins {
                self.page = Page::Downloads;
                self.transfer.activity = Default::default();
                let now = Instant::now();
                let mut totals = [0; 3];
                for i in 0..120 {
                    totals[0] += 12_500_000 + (i % 9) * 400_000;
                    totals[1] += if i % 13 == 0 { 6_000_000 } else { 0 };
                    totals[2] += 22_000_000 + (i % 5) * 800_000;
                    self.transfer.activity.sample_totals(
                        "engine",
                        totals,
                        now - Duration::from_millis((120 - i) * 500),
                    );
                }
                self.transfer.operation.preview(
                    engine_workspace::engine_operation::Kind::Install,
                    None,
                    engine_workspace::installer::Progress {
                        phase: "Downloading and verifying chunks".into(),
                        completed: 760_000_000,
                        total: 13_910_000_000,
                        package_bytes: 13_910_000_000,
                        network: totals[0],
                        read: totals[1],
                        written: totals[2],
                        files_total: 50_000,
                        ..Default::default()
                    },
                );
            }
            if probe.engine_update {
                self.page = Page::Downloads;
                self.transfer.state =
                    "Updating Unreal Engine 5.9.0 Preview 2 to 5.9.0 Preview 3".into();
                let mut p = engine_workspace::installer::Progress {
                    network: 5_540_000_000,
                    steps: engine_workspace::engine_update::STEPS,
                    ..Default::default()
                };
                match probe.step {
                    0 => {
                        p.step = 2;
                        p.phase = "Downloading and verifying chunks".into();
                        p.downloading = true;
                        p.completed = 2_880_000_000;
                        p.total = 7_620_000_000;
                        p.network = 2_880_000_000;
                        p.files = 257_545;
                        p.files_total = 281_267;
                    }
                    1 => {
                        p.step = 4;
                        p.phase = "Final verification of updated engine files".into();
                        p.completed = 18_000_000_000;
                        p.total = 30_020_000_000;
                        p.files = 125_030;
                        p.files_total = 209_441;
                        p.detail = "Engine/Binaries/Win64/UnrealEditor-Renderer.dll".into();
                    }
                    2 => {
                        p.step = 5;
                        p.phase = "Checking prepared update files".into();
                        p.files = 98_210;
                        p.files_total = 281_267;
                        p.detail = "Engine/Source/Runtime/Core/Private/Misc/App.cpp".into();
                    }
                    3 => {
                        p.step = 6;
                        p.phase = "Preserving installed plugins and custom files".into();
                        p.detail = "210030 files checked • Engine/Plugins/Marketplace/PCGEx/Binaries/Win64/UnrealEditor-PCGExtendedToolkit.dll".into();
                    }
                    4 => {
                        p.step = 7;
                        p.committed = true;
                        p.phase = "Registering updated engine with Epic Games Launcher".into();
                    }
                    _ => {
                        p.step = 8;
                        p.committed = true;
                        p.phase = "Removing previous engine backup".into();
                    }
                }
                self.transfer.operation.preview(
                    engine_workspace::engine_operation::Kind::Update,
                    self.engines.first().cloned(),
                    p,
                );
            }
            if probe.library_organization {
                self.preview_library_organization(probe.step);
            }
            if std::env::args().any(|arg| arg == "--asset-overwrite-preview") {
                self.preview_asset_overwrite();
            }
            if std::env::args().any(|arg| arg == "--asset-failure-preview") {
                self.show_toast(
                    "Installation failed: Unable to write to the project folder.",
                    true,
                );
            }
            if probe.plugin_install {
                self.preview_plugin_install();
                if std::env::args().any(|a| a == "--plugin-download-preview") {
                    self.preview_plugin_download();
                }
            }
            if probe.plugin_backups {
                self.preview_plugin_backups(probe.step);
            }
            if probe.library_queue {
                self.preview_library_queue();
                if std::env::args().any(|a| a == "--queued-asset-preview") {
                    self.preview_queued_asset();
                }
            }
            if probe.project_menu {
                self.demo = true;
                self.projects = vec![Project {
                    name: "Sample Project".into(),
                    path: "C:/Preview/SampleProject/SampleProject.uproject".into(),
                    description: String::new(),
                    engine: "5.8".into(),
                    pinned: false,
                    last_opened: 0,
                    artwork: None,
                }];
                self.search.clear();
                self.filter = "All versions".into();
                self.pinned_only = false;
                self.category_filter = None;
                self.list_view = false;
            }
            if std::env::args().any(|a| a == "--storage-backups-preview") {
                self.vault.show_backups();
            }
            if std::env::args().any(|a| a == "--empty-preview") {
                let search = "nothing matches this".to_owned();
                // The larger sizes show the updates tab without a search.
                if probe.step >= 2 {
                    self.library.filter = library::AVAILABLE_UPDATES_FILTER;
                } else {
                    self.library.search = search.clone();
                }
                self.vault.search = search.clone();
                self.search = search;
            }
            if let Some(page) = probe.page {
                self.page = page;
                self.list_view = std::env::args().any(|a| a == "--project-list-preview");
            }
            if probe.page == Some(Page::FreeOffers) {
                self.preview_free_offers(ctx);
            }
            if probe.page == Some(Page::VaultCache) {
                self.preview_vault_cache();
            }
            if std::env::args().any(|a| a == "--plugin-download-activity-preview") {
                self.preview_plugin_download_activity(probe.step > 0);
            }
            if std::env::args().any(|a| a == "--project-backup-preview") {
                self.preview_project_backup(probe.step % 2 == 1);
            }
            if probe.empty_projects {
                self.projects.clear();
            }
            if probe.project_finder {
                self.project_finder.preview();
            }
            if std::env::args().any(|a| a == "--engine-options-preview") {
                // Reads the first installed engine; nothing is changed without Apply.
                self.engine_options = self.engines.first().cloned();
            }
            if std::env::args().any(|a| a == "--engine-install-preview") {
                self.preview_engine_install(probe.step);
            }
            if std::env::args().any(|a| a == "--cache-health-preview") {
                self.preview_cache_health();
            }
            probe.phase = 1;
            probe.deadline = Instant::now() + Duration::from_millis(700);
        } else if probe.phase == 1 && Instant::now() >= probe.deadline {
            if std::env::args().any(|a| a == "--engine-options-changed") {
                self.options.preview_changes();
            }
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            probe.phase = 2;
        } else if probe.phase == 2 {
            let screenshot = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(image) = screenshot {
                let name = format!(
                    "{}-{}x{}",
                    match probe.page {
                        Some(Page::Settings) => "settings",
                        Some(Page::Downloads) => "downloads",
                        Some(Page::Library) => "library",
                        Some(Page::FreeOffers) => "free-offers",
                        Some(Page::VaultCache) => "vault-cache",
                        Some(Page::Engines) => "engines",
                        Some(Page::Projects) => "projects",
                        _ =>
                            if plugins {
                                "plugins"
                            } else {
                                "workspace"
                            },
                    },
                    width,
                    height
                );
                let pixels: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                image::save_buffer(
                    probe.directory.join(format!("{name}.png")),
                    &pixels,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                )
                .expect("save probe screenshot");
                std::fs::write(
                    probe.directory.join(format!("{name}.txt")),
                    format!(
                        "Requested: {width}x{height}\nActual logical client: {:?}\n",
                        ctx.content_rect().size()
                    ),
                )
                .expect("save probe dimensions");
                probe.step += 1;
                probe.phase = 0;
            }
        }
        if probe.plugin_install {
            self.with_dialog_theme(|app| app.library_install_dialog(ctx));
        }
        if create_project {
            self.with_dialog_theme(|app| app.library_create_dialog(ctx));
        }
        self.layout_probe = Some(probe);
        ctx.request_repaint_after(Duration::from_millis(40));
    }
}
