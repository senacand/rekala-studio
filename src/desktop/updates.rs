// SPDX-License-Identifier: MPL-2.0
//! Desktop-only policy. A background check can offer or stage an update.
//! Only the restart button in this dialog may start final verification.
mod panel;

use super::*;
use rekala_studio::updates::{CURRENT, Job, Outcome, Prepared, Task, Verified};

pub(super) const HEIGHT: f32 = 280.;
const DAY: Duration = Duration::from_secs(86_400);

#[derive(Clone, Copy, Default, Debug, Hash, Serialize, Deserialize, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Download,
    Notify,
    Manual,
}

impl Mode {
    /// The two copies share local preferences. Applying an unrelated change
    /// from a ZIP must not switch off downloads for the installed editor.
    pub(super) fn display(self, portable: bool) -> Self {
        if portable && self == Self::Download {
            Self::Notify
        } else {
            self
        }
    }

    pub(super) fn choose(&mut self, portable: bool, choice: Self) {
        if choice != self.display(portable) {
            *self = choice;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Checking,
    Downloading,
    Preparing,
}

struct Running {
    job: Job,
    step: Step,
    cancelled: bool,
}

pub(super) struct Updates {
    background: bool,
    installed: bool,
    next: Instant,
    failures: u32,
    active: Option<Running>,
    offered: Option<Verified>,
    ready: bool,
    warning: Option<String>,
    pending_download: bool,
}

impl Updates {
    pub(super) fn new(background: bool) -> Self {
        Self {
            background,
            installed: rekala_studio::updates::installed(),
            next: Instant::now() + Duration::from_secs(10),
            failures: 0,
            active: None,
            offered: None,
            ready: false,
            warning: None,
            pending_download: false,
        }
    }

    pub(super) fn portable(&self) -> bool {
        !self.installed
    }

    fn start(&mut self, task: Task) {
        if self.active.is_some() {
            return;
        }
        let step = match task {
            Task::Check { .. } => Step::Checking,
            Task::Download(_) => Step::Downloading,
            Task::Prepare(_) => Step::Preparing,
        };
        self.pending_download = false;
        self.warning = None;
        match Job::start(task) {
            Ok(job) => {
                self.active = Some(Running {
                    job,
                    step,
                    cancelled: false,
                })
            }
            Err(e) => self.retry(e.to_string()),
        }
    }

    fn retry(&mut self, message: String) {
        self.warning = Some(message);
        let seconds = (900_u64 << self.failures.min(5)).min(6 * 3600);
        self.next = Instant::now() + Duration::from_secs(seconds);
        self.failures = self.failures.saturating_add(1);
    }

    fn cancel(&mut self) {
        if let Some(task) = &mut self.active {
            task.cancelled = true;
            task.job.cancel();
        }
        self.pending_download = false;
        self.next = Instant::now() + DAY;
    }

    fn step(&self) -> Option<Step> {
        self.active.as_ref().map(|a| a.step)
    }

    fn poll(&mut self, ctx: &egui::Context, mode: Mode) -> Option<Prepared> {
        let done = self.active.as_ref()?.job.poll()?;
        let task = self.active.take()?;
        self.finish(ctx, mode, task.step, task.cancelled, done)
    }

    fn finish(
        &mut self,
        ctx: &egui::Context,
        mode: Mode,
        step: Step,
        cancelled: bool,
        done: Result<Outcome>,
    ) -> Option<Prepared> {
        // Polling happens after the toolbar and dialog are drawn so a last-moment
        // cancel wins. Paint the result once before the idle timer takes over.
        ctx.request_repaint();
        if cancelled {
            return None;
        }
        match done {
            Ok(Outcome::Checked(check)) => {
                self.offered = check.latest;
                self.ready = check.ready;
                if let Some(message) = check.warning {
                    self.retry(message);
                } else {
                    self.next = Instant::now() + check.refresh;
                    self.pending_download =
                        mode == Mode::Download && self.installed && !self.ready && self.offered.is_some();
                    if !self.pending_download {
                        self.failures = 0;
                    }
                }
            }
            Ok(Outcome::Downloaded) => {
                self.ready = true;
                self.failures = 0;
            }
            Ok(Outcome::Prepared(file)) => return Some(file),
            Err(error) => {
                if step == Step::Preparing {
                    self.ready = false;
                }
                self.retry(error.to_string());
            }
        }
        None
    }

    fn schedule(&mut self, ctx: &egui::Context, mode: Mode, idle: impl FnOnce() -> bool) {
        if self.active.is_some() {
            ctx.request_repaint_after(Duration::from_millis(125));
            return;
        }
        if (!self.background || mode == Mode::Manual) && !self.pending_download {
            return;
        }
        let until = self.next.saturating_duration_since(Instant::now());
        if !self.pending_download && !until.is_zero() {
            ctx.request_repaint_after(until);
        } else if !idle() {
            ctx.request_repaint_after(Duration::from_secs(5));
        } else {
            if self.pending_download
                && let Some(update) = &self.offered
            {
                self.start(Task::Download(update.clone()));
            } else {
                self.start(Task::Check { force: false });
            }
            ctx.request_repaint();
        }
    }
}

impl App {
    pub(super) fn set_update_mode(&mut self, mode: Mode) {
        if mode == self.prefs.updates {
            return;
        }
        self.prefs.updates = mode;
        if mode == Mode::Manual || self.updates.step() == Some(Step::Downloading) {
            self.updates.cancel();
        }
        self.updates.pending_download = false;
        self.updates.next = Instant::now();
    }

    pub(super) fn show_updates(&mut self, check: bool) {
        if self.isolated {
            return;
        }
        if check && self.updates.active.is_none() {
            self.updates.start(Task::Check { force: true });
        }
        self.dialogs.push(Dialog::Updates);
    }

    fn update_blocker(&self) -> Option<&'static str> {
        if self.e.dirty() {
            Some("Save your changes before restarting.")
        } else if self.job.status().running {
            Some("Finish your export before restarting.")
        } else if self.e.focus.playing {
            Some("Pause playback before restarting.")
        } else if self.connection.session.imports.active()
            || self.connection.session.packages.active()
            || self.shaders.busy()
            || self.capture.is_some()
        {
            Some("Wait until the current task finishes.")
        } else if self.e.proposal.is_some() {
            Some("Finish reviewing the proposed edit before restarting.")
        } else {
            None
        }
    }

    pub(super) fn poll_updates(&mut self, ctx: &egui::Context) {
        if self.isolated || self.quit {
            return;
        }
        let reviewing = matches!(self.dialogs.as_slice(), [Dialog::Updates]);
        if self.updates.step() == Some(Step::Preparing)
            && (!reviewing || ctx.input(|i| i.key_pressed(Key::Escape) || i.viewport().close_requested()))
        {
            self.updates.cancel();
        }
        if let Some(file) = self.updates.poll(ctx, self.prefs.updates) {
            // A bridge edit, new export or dialog can appear during hashing.
            if reviewing && self.update_blocker().is_none() {
                match file.launch() {
                    Ok(()) => {
                        self.dialogs.clear();
                        self.quit = true;
                    }
                    Err(e) => self.updates.warning = Some(e.to_string()),
                }
            }
            return;
        }
        let idle = || {
            !self.e.focus.playing
                && !self.job.status().running
                && !self.connection.session.imports.active()
                && !self.connection.session.packages.active()
        };
        self.updates.schedule(ctx, self.prefs.updates, idle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_preferences_do_not_overwrite_automatic_installs() {
        let mut mode = Mode::Download;
        assert_eq!(mode.display(true), Mode::Notify);
        mode.choose(true, Mode::Notify);
        assert_eq!(mode.display(false), Mode::Download);
        mode.choose(true, Mode::Manual);
        assert_eq!(mode, Mode::Manual);
        mode.choose(false, Mode::Notify);
        assert_eq!(mode, Mode::Notify);
    }

    #[test]
    fn completed_download_refreshes_an_idle_window() -> Result<()> {
        let ctx = egui::Context::default();
        let mut updates = Updates::new(true);
        updates.next = Instant::now() + DAY;
        // Drain egui's startup frames. No input will wake up this window.
        for _ in 0..3 {
            ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        }
        let mut frame = ctx.run_ui(Default::default(), |ui| {
            updates.finish(
                ui.ctx(),
                Mode::Download,
                Step::Downloading,
                false,
                Ok(Outcome::Downloaded),
            );
            updates.schedule(ui.ctx(), Mode::Download, || true);
        });
        frame.textures_delta.clear();
        let root = frame
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .context("Missing window")?;
        assert!(updates.ready);
        assert!(root.repaint_delay.is_zero(), "The toolbar still says Downloading");
        Ok(())
    }

    #[test]
    fn no_automatic_work_when_manual_or_when_the_editor_is_busy() {
        let ctx = egui::Context::default();
        let mut updates = Updates::new(true);
        updates.next = Instant::now();
        updates.schedule(&ctx, Mode::Manual, || true);
        assert!(updates.active.is_none());
        updates.schedule(&ctx, Mode::Download, || false);
        assert!(updates.active.is_none());
        updates.cancel();
        updates.schedule(&ctx, Mode::Download, || true);
        assert!(updates.active.is_none());
    }
}
