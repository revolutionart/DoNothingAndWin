//! Engine cards while an install, update, verification or removal is running.
use super::*;
use engine_workspace::{engine_operation::Kind, installer::Progress};

/// What the running operation does now, with the progress of the current step.
pub(super) fn status(kind: Kind, progress: &Progress) -> String {
    let action = match kind {
        Kind::Install => match progress.step {
            2 => "Downloading",
            3 => "Installing",
            _ => "Preparing",
        },
        Kind::Update => "Updating",
        Kind::Verify => "Verifying",
        Kind::Remove => "Removing",
        Kind::Components => "Changing components",
    };
    match progress.fraction() {
        Some(fraction) => format!("{action} {:.0}%", fraction * 100.),
        None => action.to_owned(),
    }
}

/// A slim progress bar across the width of `ui`. It moves back and forth when the
/// progress is not known.
pub(super) fn bar(ui: &mut Ui, theme: &Theme, fraction: Option<f32>) {
    let width = ui.available_width();
    match fraction {
        Some(fraction) => {
            ui.visuals_mut().extreme_bg_color = color(theme.border);
            ui.add(
                ProgressBar::new(fraction)
                    .desired_width(width)
                    .desired_height(5.),
            );
        }
        None => indeterminate_progress(ui, width, 5., theme.accent, theme.border),
    }
}

impl Workspace {
    /// The running operation on an installed engine, if it is this one.
    pub(super) fn engine_operation(&self, path: &str) -> Option<(Kind, Progress)> {
        let operation = &self.transfer.operation;
        (operation.transferring() && operation.engine().is_some_and(|engine| engine.path == path))
            .then(|| (operation.kind(), operation.progress()))
    }
    /// The running installation or update to a release.
    pub(super) fn release_operation(&self, app: &str) -> Option<(Kind, Progress)> {
        let operation = &self.transfer.operation;
        (operation.transferring()
            && matches!(operation.kind(), Kind::Install | Kind::Update)
            && self.transfer.release.as_ref().is_some_and(|r| r.app == app))
        .then(|| (operation.kind(), operation.progress()))
    }
    /// Takes the place of the divider on an engine card, with the step above its right end.
    pub(super) fn engine_card_progress(
        &self,
        ui: &mut Ui,
        c: &Canvas,
        [x, y, w, _]: [f32; 4],
        progress: &Progress,
    ) {
        if progress.step > 0 && progress.steps > 0 {
            c.text(
                ui,
                x + w - 12.,
                y + 75.,
                &format!("Step {} of {}", progress.step, progress.steps),
                13.,
                false,
                self.theme.subtle,
                Align2::RIGHT_CENTER,
            );
        }
        let rect = c.rect([x + 12., y + 95.5, w - 24., 5.]);
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.spacing_mut().interact_size.y = 0.;
            bar(ui, &self.theme, progress.fraction());
        });
        ui.interact(
            rect.expand2(vec2(0., 6.)),
            Id::new(("engine-card-progress", rect.min.x as i32, rect.min.y as i32)),
            Sense::hover(),
        )
        .on_hover_text(progress.heading());
        ui.ctx().request_repaint_after(Duration::from_millis(150));
    }
    /// The card of an engine that is being installed, or whose installation stopped.
    /// Returns false when this card has no installation to show.
    pub(super) fn installing_engine_card(
        &mut self,
        ui: &mut Ui,
        c: &Canvas,
        index: usize,
        r: [f32; 4],
    ) -> bool {
        let app = self.prefs.pending_engines[index].clone();
        let running = self.transfer.operation.transferring();
        if !self.transfer.is_install_for(&app) || !(running || self.transfer.operation.halted()) {
            return false;
        }
        let Some(release) = self.transfer.release.clone() else {
            return false;
        };
        let t = self.theme.clone();
        let [x, y, w, _] = r;
        let hovered = ui.is_enabled() && ui.rect_contains_pointer(c.rect(r));
        paint_card(ui, &t, c.rect(r), CARD_RADIUS * c.scale(), hovered, false);
        let number = release
            .version
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| app.trim_start_matches("UE_").to_owned());
        let label = release.version_label();
        let preview = label
            .strip_prefix(&number)
            .map(str::trim)
            .filter(|_| release.preview);
        self.engine_heading(ui, c, r, &number, preview, &label);
        let tx = x + ENGINE_CARD_TEXT;
        let stopping = self.transfer.operation.stop_requested();
        let progress = self.transfer.operation.progress();
        let (text, tint) = match (running, stopping) {
            (true, true) => ("Stopping".to_owned(), t.warning),
            (true, false) => (status(Kind::Install, &progress), t.accent),
            (false, true) => ("Stopped".to_owned(), t.warning),
            (false, false) => ("Installation failed".to_owned(), t.warning),
        };
        c.circle(ui, tx + 7., y + 75., 7., tint);
        c.text(
            ui,
            tx + 27.,
            y + 75.,
            &text,
            14.,
            false,
            t.muted,
            Align2::LEFT_CENTER,
        );
        if running {
            self.engine_card_progress(ui, c, r, &progress);
        } else {
            c.line(ui, [x + 12., y + 98.], [x + w - 12., y + 98.], t.border);
            ui.interact(
                c.rect([tx, y + 63., w - ENGINE_CARD_TEXT - 12., 24.]),
                Id::new(("pending-engine-state", index)),
                Sense::hover(),
            )
            .on_hover_text(&self.transfer.state);
        }
        let action_y = y + 107.;
        if c.outline_button(
            ui,
            ("pending-engine-details", index),
            [x + 12., action_y],
            "Details",
            Icon::Download,
            None,
        )
        .on_hover_text("Show this installation in Downloads")
        .clicked()
        {
            self.page = Page::Downloads;
        }
        let menu_rect = [x + w - 44., action_y, 32., 32.];
        let action = button_slot([menu_rect[0] - 84., action_y, 78., 32.]);
        if !running {
            if c.button(
                ui,
                ("pending-engine-resume", index),
                action,
                "Resume",
                None,
                true,
            ) {
                self.transfer.modal = true;
            }
        } else if !stopping
            && self.transfer.operation.can_stop()
            && c.button(
                ui,
                ("pending-engine-stop", index),
                action,
                "Stop",
                None,
                false,
            )
        {
            self.transfer.operation.stop();
        }
        let menu = engine_card_menu(ui, c, menu_rect, ("pending-engine-menu", index));
        self.pending_engine_menu(&menu, index, &app);
        true
    }
    /// Explicit render-only fixture. Step 0 downloads an engine, 1 prepares it, 2 has
    /// stopped and 3 updates the first installed engine instead.
    pub(super) fn preview_engine_install(&mut self, step: usize) {
        let app = "UE_5.5";
        let Some(release) = self.snapshot.releases.iter().find(|r| r.app == app) else {
            return;
        };
        self.transfer.release = Some(release.clone());
        self.transfer.state = format!("Installing Unreal Engine {}", release.version_label());
        self.prefs.pending_engines = vec![app.into()];
        let mut progress = Progress {
            step: if step == 1 { 1 } else { 2 },
            steps: 3,
            phase: "Downloading and verifying chunks".into(),
            ..Default::default()
        };
        if step != 1 {
            (progress.completed, progress.total) = (2_300, 10_000);
        }
        let operation = &mut self.transfer.operation;
        if step == 3 {
            operation.preview(Kind::Update, self.engines.first().cloned(), progress);
        } else if step == 2 {
            operation.preview_halted();
        } else {
            operation.preview(Kind::Install, None, progress);
        }
    }
    /// The menu of a card for an engine that is not installed. True when the card was removed.
    pub(super) fn pending_engine_menu(
        &mut self,
        button: &Response,
        index: usize,
        app: &str,
    ) -> bool {
        let active_install = self.transfer.busy() && self.transfer.is_install_for(app);
        let mut remove = false;
        menu::button(&self.theme, button).show(|ui| {
            if ui
                .add_enabled(!active_install, buttons::secondary_button("Remove"))
                .on_disabled_hover_text("Stop this engine installation before removing it.")
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                remove = true;
                ui.close();
            }
        });
        if remove {
            self.prefs.pending_engines.remove(index);
            self.transfer.dismiss_install_for(app);
            self.persist();
        }
        remove
    }
}

/// The three dots button in the bottom right corner of an engine card.
pub(super) fn engine_card_menu(
    ui: &mut Ui,
    c: &Canvas,
    rect: [f32; 4],
    id: impl std::hash::Hash,
) -> Response {
    let response = ui
        .interact(c.rect(rect), Id::new(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let fill = buttons::state(&response).fill(c.theme.control());
    c.fill(ui, rect, fill, BUTTON_RADIUS);
    let [x, y] = [rect[0] + 8., rect[1] + 8.];
    c.icon(ui, Icon::Dots, x, y, 16., c.theme.text);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_names_the_current_step_and_its_progress() {
        let mut progress = Progress::default();
        assert_eq!(status(Kind::Install, &progress), "Preparing");
        progress.step = 2;
        progress.completed = 23;
        progress.total = 100;
        assert_eq!(status(Kind::Install, &progress), "Downloading 23%");
        progress.step = 3;
        assert_eq!(status(Kind::Install, &progress), "Installing 23%");
        assert_eq!(status(Kind::Update, &progress), "Updating 23%");
        assert_eq!(status(Kind::Verify, &progress), "Verifying 23%");
    }
}
