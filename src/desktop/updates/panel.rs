// SPDX-License-Identifier: MPL-2.0
//! The badge never opens a modal by itself. Checks and downloads can keep
//! running after dismissal. Closing a restart request always withdraws it.
use super::*;
use crate::desktop::sheet::Form;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Intent {
    Check,
    Cancel,
    Download,
    Portable,
    Restart,
    Notes,
    Close,
}

struct View<'a> {
    step: Option<Step>,
    cancelled: bool,
    installed: bool,
    version: Option<&'a str>,
    size: u64,
    bytes: u64,
    ready: bool,
    manual: bool,
    blocker: Option<&'a str>,
    warning: Option<&'a str>,
}

impl View<'_> {
    fn heading(&self) -> String {
        if self.cancelled {
            return "Cancelling…".to_owned();
        }
        match self.step {
            Some(Step::Checking) => "Checking for updates…".to_owned(),
            Some(Step::Preparing) => "Verifying the installer…".to_owned(),
            Some(Step::Downloading) => {
                format!("Downloading Rekala Studio {}", self.version.unwrap_or_default())
            }
            None => match self.version {
                Some(v) if self.ready => format!("Rekala Studio {v} is ready to install"),
                Some(v) => format!("Rekala Studio {v} is available"),
                None if self.warning.is_some() => "Couldn’t check for updates".to_owned(),
                None => "Rekala Studio is up to date".to_owned(),
            },
        }
    }

    fn footer(&self) -> (Intent, &'static str, bool) {
        let (action, label) = match self.step {
            Some(Step::Checking | Step::Preparing) => (Intent::Cancel, "Cancel"),
            Some(Step::Downloading) => (Intent::Cancel, "Cancel download"),
            None if self.version.is_none() && self.warning.is_some() => (Intent::Check, "Try again"),
            None if self.version.is_none() => (Intent::Close, "Done"),
            None if !self.installed => (Intent::Portable, "Download ZIP"),
            None if self.ready => (Intent::Restart, "Restart and update"),
            None => (Intent::Download, "Download update"),
        };
        (
            action,
            label,
            !self.cancelled && (action != Intent::Restart || self.blocker.is_none()),
        )
    }

    fn detail(&self) -> String {
        if self.cancelled {
            return "You can close this window.".to_owned();
        }
        match self.step {
            Some(Step::Checking) => "Looking for the latest stable Windows release.".into(),
            Some(Step::Downloading) => format!(
                "{:.1} of {:.1} MB",
                self.bytes as f64 / 1e6,
                self.size as f64 / 1e6
            ),
            Some(Step::Preparing) => "Rekala Studio will close after verification.".into(),
            None if self.ready => self
                .blocker
                .unwrap_or("Rekala Studio will close and reopen after setup.")
                .into(),
            None if self.version.is_none() && self.warning.is_some() => {
                "Check again when you’re ready.".into()
            }
            None if self.version.is_none() && self.manual => {
                "Manual checks only. Change this in File → Preferences.".into()
            }
            None if self.version.is_none() => {
                "Daily checks are on. Change this in File → Preferences.".into()
            }
            None if !self.installed => "Portable copy. Extract the new ZIP into a separate folder.".into(),
            None => format!(
                "{:.1} MB download. You can keep editing while it downloads.",
                self.size as f64 / 1e6
            ),
        }
    }

    fn draw(&self, ui: &mut Ui, kit: &Kit, close: &mut bool) -> Option<Intent> {
        let f = Form::new(ui, kit, vec2(560., HEIGHT), "App updates", Icon::Refresh, close);
        let c = f.c;
        let w = 512.;
        f.text(0., 75., w, &self.heading(), 18., c.ink);
        let current = format!("Current version   {CURRENT}");
        f.text(0., 105., w, &current, 13., c.secondary);
        let blocked = self.ready && self.blocker.is_some() && self.step.is_none();
        f.note(
            ui,
            f.at(0., 143., w, 23.),
            &self.detail(),
            if blocked { c.amber } else { c.ink },
        );
        if let Some(warning) = self.warning {
            f.note(ui, f.at(0., 171., w, 23.), warning, c.amber);
        } else if matches!(self.step, Some(Step::Downloading | Step::Preparing)) {
            let percent = 100 * self.bytes.min(self.size) / self.size.max(1);
            f.progress(f.at(0., 180., w, 6.), percent as i32);
        }
        f.rule(HEIGHT - 69.);
        let button = |x, width, spec| kit.button(ui, f.at(x, HEIGHT - 52., width, 34.), spec).clicked();
        if self.version.is_some()
            && self.step != Some(Step::Preparing)
            && button(
                0.,
                134.,
                Button::new("notes", "What’s new")
                    .icon(Icon::Open)
                    .hint("Open release notes in your browser"),
            )
        {
            return Some(Intent::Notes);
        }
        let (intent, label, enabled) = self.footer();
        let later = match self.step {
            Some(Step::Downloading | Step::Checking) => Some("Hide"),
            None if self.version.is_some() => Some("Later"),
            _ => None,
        };
        if let Some(later) = later
            && button(225., 96., Button::new("later", later))
        {
            *close = true;
        }
        let primary = Button::new("update-action", label).enabled(enabled);
        let primary = if intent == Intent::Cancel {
            primary
        } else {
            primary.primary()
        };
        if button(329., 183., primary) && !*close && enabled {
            return Some(intent);
        }
        None
    }
}

impl App {
    pub(in crate::desktop) fn update_badge(&mut self, ui: &Ui, left: f32, right: &mut f32, y: f32) {
        let Some(offer) = &self.updates.offered else {
            return;
        };
        let space = *right - left;
        if space < 80. {
            return;
        }
        let (title, hint) = match self.updates.step() {
            Some(Step::Downloading) => ("Downloading", "View download progress"),
            _ if self.updates.ready => ("Update ready", "Restart and update when you’re ready"),
            _ => ("Update", "View the available Windows update"),
        };
        let title = if space >= 240. { title } else { "" };
        let width = if title.is_empty() {
            34.
        } else {
            measure(ui.painter(), title, 12.) + 40.
        };
        let tip = format!("Rekala Studio {} · {hint}", offer.version());
        let badge = Button::new("update-status", title)
            .compact()
            .icon(Icon::Refresh)
            .hint(&tip);
        let badge = if matches!(self.updates.step(), Some(Step::Downloading)) {
            badge.status(true)
        } else {
            badge.notification()
        };
        if self
            .kit
            .button(ui, rect(*right - width, y, width, 32.), badge)
            .clicked()
        {
            self.show_updates(false);
        }
        *right -= width + 6.;
    }

    pub(in crate::desktop) fn update_panel(&mut self, ui: &mut Ui, close: &mut bool) -> Result<()> {
        let state = &self.updates;
        let task = state.active.as_ref();
        let offer = state.offered.as_ref();
        let view = View {
            step: state.step(),
            cancelled: task.is_some_and(|t| t.cancelled),
            installed: state.installed,
            version: offer.map(Verified::version),
            size: offer.map_or(0, |r| r.installer().size),
            bytes: task.map_or(0, |t| t.job.bytes()),
            ready: state.ready,
            manual: self.prefs.updates == Mode::Manual,
            blocker: self.update_blocker(),
            warning: state.warning.as_deref(),
        };
        let action = view.draw(ui, &self.kit, close);
        if *close && view.step == Some(Step::Preparing) {
            self.updates.cancel();
            return Ok(());
        }
        match (action, offer) {
            (Some(Intent::Check), _) => self.updates.start(Task::Check { force: true }),
            (Some(Intent::Download), Some(v)) => self.updates.start(Task::Download(v.clone())),
            (Some(Intent::Restart), Some(v)) if view.blocker.is_none() => {
                self.updates.start(Task::Prepare(v.clone()));
            }
            (Some(Intent::Notes), Some(v)) => actions::open_website(v.notes())?,
            (Some(Intent::Portable), Some(v)) => actions::open_website(&v.portable().url)?,
            (Some(Intent::Cancel), _) => {
                self.updates.cancel();
                *close = true;
            }
            (Some(Intent::Close), _) => *close = true,
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restart_only_for_verified_installed_updates_when_idle() {
        let mut view = View {
            step: None,
            cancelled: false,
            installed: false,
            version: Some("1.2.3"),
            size: 123,
            bytes: 0,
            ready: false,
            manual: false,
            blocker: None,
            warning: None,
        };
        assert_eq!(view.footer().0, Intent::Portable);
        view.installed = true;
        assert_eq!(view.footer().0, Intent::Download);
        view.ready = true;
        view.blocker = Some("Unsaved edits");
        assert!(!view.footer().2);
        view.blocker = None;
        assert_eq!(view.footer(), (Intent::Restart, "Restart and update", true));
        view.step = Some(Step::Preparing);
        assert_eq!(view.footer().0, Intent::Cancel);
    }
}
