// SPDX-License-Identifier: MPL-2.0
//! Native desktop regression tests. Debug builds inject input only into
//! this eframe window and always use a newly created, isolated project.
use super::*;
mod arm;
mod canvas;
mod collection;
mod delivery;
mod footage;
mod gallery;
mod guide;
mod interaction;
mod joins;
mod linked;
mod mix;
mod motion;
mod pins;
mod project;
mod recovery;
mod review;
mod settings;
mod stage;
mod surfaces;
mod titles;
mod tracks;
use egui::{Event, Modifiers};
use std::collections::VecDeque;
#[derive(Debug)]
struct ClipDrop(PathBuf);
impl egui::DroppedFile for ClipDrop {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> std::result::Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

type Check = fn(&mut Exercise, &mut App, &'static str) -> Result<()>;

fn simple(k: egui::Key) -> Step {
    Step::Key(k, Modifiers::NONE)
}
fn cmd(k: egui::Key) -> Step {
    Step::Key(k, ctrl())
}

fn viewer_ready(qa: &mut Exercise, app: &mut App, label: &'static str) -> Result<()> {
    if app.preview.valid(&app.e) {
        ensure!(
            app.preview.presented_epoch == Some(app.e.epoch),
            "Final image is stale"
        );
    } else {
        ensure!(
            qa.wait_time() < Duration::from_secs(15),
            "Preview timeout: {:?}",
            app.preview.fault
        );
        qa.queue.push_front(Step::Run(label, viewer_ready));
    }

    Ok(())
}

enum Step {
    DropClip,
    Key(Key, Modifiers),
    KeyUp(Key, Modifiers),
    Text(&'static str),
    Press(f32, f32, bool),
    ShiftPress(f32, f32, bool),
    AltPress(f32, f32, bool),
    Right(f32, f32, bool),
    Close,
    Wait,
    Gate(&'static str),
    Fault,
    Shot(&'static str),
    Expect(&'static str),
    Checkpoint,
    Keys,
    /// A label and a direct callback into the scenario that owns the step.
    Run(&'static str, Check),
    Sample(f32, f32),
    Move(f32, f32),
    ShiftMove(f32, f32),
    Wheel(f32, f32, f32, f32, Modifiers),
}
fn ctrl() -> Modifiers {
    Modifiers {
        ctrl: true,
        command: true,
        ..Modifiers::default()
    }
}
fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..ctrl()
    }
}
pub(super) struct Exercise {
    root: PathBuf,
    queue: VecDeque<Step>,
    wait: u8,
    complete: bool,
    input: Option<Step>,
    counter: usize,
    progress: interaction::Progress,
    polling: Option<(&'static str, Instant)>,
}
impl Exercise {
    /// Native dialogs and the WM_CLOSE notification are driven by a separate
    /// process. Only send local widget interactions through the normal event loop.
    pub fn window(root: &Path, case: &str) -> Self {
        use Step::*;
        let mut queue = VecDeque::new();
        let key = |k| Key(k, Modifiers::NONE);

        let click = |x, y| [Move(x, y), Press(x, y, true), Press(x, y, false), Wait];
        if case == "resize" {
            queue.extend([
                Gate("compact-width"),
                Shot("compact-width-tab"),
                Gate("compact-height"),
                Shot("compact-height-tab"),
                Gate("normal-size"),
                Shot("normal-size-tab"),
            ]);
        } else if case == "folders" {
            queue.extend([Run("window folders", project::check), cmd(egui::Key::N), Wait]);
            queue.extend(click(935., 450.));
            queue.extend([Run("picked folder", project::check)]);
            queue.extend(click(935., 450.));
            queue.extend([
                Run("picked folder", project::check),
                key(egui::Key::Escape),
                Wait,
                Run("return to folder", project::check),
                cmd(egui::Key::O),
                Wait,
                Run("opened native folder", project::check),
            ]);
        } else {
            if case == "clean" {
                queue.push_back(Gate("close-clean"));
            } else {
                queue.extend([
                    Run("window edit", project::check),
                    Gate("close-1"),
                    Wait,
                    Expect("unsaved"),
                    Shot("close"),
                    key(egui::Key::Escape),
                    Wait,
                    Expect("cancelled"),
                    Gate("close-2"),
                    Wait,
                    Expect("unsaved"),
                ]);
                if case == "discard" {
                    queue.extend(click(541., 490.));
                    queue.extend([
                        Run("discard blocked", project::check),
                        Gate("close-3"),
                        Wait,
                        Expect("unsaved"),
                    ]);
                    queue.extend(click(541., 490.));
                } else {
                    queue.extend(click(884., 490.));
                }
            }
            // Only the normal window lifecycle should terminate these cases.
            queue.push_back(Gate("closed"));
        }
        Self::script(root, queue)
    }

    pub fn begin(root: &Path, film: bool, layout: bool) -> Self {
        let mut queue = VecDeque::new();
        if film && std::env::var_os("REKALA_STUDIO_TEST_LINKS").is_some() {
            linked::exercise(&mut queue);
        } else if !layout {
            project::lifecycle(&mut queue);
            if film {
                footage::edit(&mut queue);
                mix::streams(&mut queue);
                joins::transitions(&mut queue);
                mix::nested(&mut queue);
                titles::captions(&mut queue);
                gallery::grade(&mut queue);
                stage::rig(&mut queue);
                tracks::tree(&mut queue);
                settings::dialogs(&mut queue);
                linked::exercise(&mut queue);
            }
        } else if std::env::var_os("REKALA_STUDIO_TEST_MOTION").is_some() {
            motion::input(&mut queue);
        } else if std::env::var_os("REKALA_STUDIO_TEST_INTERACTION").is_some() {
            queue.extend(interaction::input());
        } else if std::env::var_os("REKALA_STUDIO_TEST_SURFACES").is_some() {
            queue.extend(surfaces::input());
        } else if std::env::var_os("REKALA_STUDIO_TEST_PINS").is_some() {
            queue.extend(pins::input());
        } else {
            project::first_clip(&mut queue);
            settings::workspace(&mut queue);
            canvas::transforms(&mut queue);
            canvas::text(&mut queue);
            tracks::filter(&mut queue);
            canvas::picker(&mut queue);
            delivery::export(&mut queue);
            review::proposal(&mut queue);
            gallery::shelves(&mut queue);
            canvas::crop(&mut queue);
            collection::scenes(&mut queue);
            collection::packages(&mut queue);
            review::scripts(&mut queue);
            settings::notes(&mut queue);
            canvas::stacking(&mut queue);
            stage::objects(&mut queue);
            guide::effects(&mut queue);
        }
        Self::script(root, queue)
    }

    /// Send a key-up event after each ordinary key press. The raw input hook
    /// delivers one event per frame to the same widgets as interactive use.
    fn script(root: &Path, queue: VecDeque<Step>) -> Self {
        use Step::{Key, KeyUp};
        let mut steps = VecDeque::new();
        for step in queue {
            if let Key(k, m) = step {
                steps.extend([Key(k, m), KeyUp(k, m)]);
            } else {
                steps.push_back(step);
            }
        }
        Self {
            root: root.into(),
            queue: steps,
            wait: 6,
            complete: false,
            input: None,
            counter: 0,
            progress: Default::default(),
            polling: None,
        }
    }
    pub fn raw(&mut self, input: &mut egui::RawInput) {
        input.focused = true;
        input.events.push(Event::ModifiersChanged(Modifiers::NONE));
        if let Some(v) = input.viewports.get_mut(&input.viewport_id) {
            v.focused = Some(true);
        }
        let Some(step) = self.input.take() else { return };
        match step {
            Step::Key(key, modifiers) | Step::KeyUp(key, modifiers) => {
                let pressed = matches!(step, Step::Key(..));
                input.events.push(Event::ModifiersChanged(modifiers));
                input.events.push(Event::Key {
                    key,
                    physical_key: Some(key),
                    pressed,
                    repeat: false,
                    modifiers,
                });
            }
            Step::Text(s) => input.events.push(Event::Text(s.to_string())),
            Step::Wheel(x, y, dx, dy, modifiers) => {
                input.events.push(Event::PointerMoved(pos2(x, y)));
                input.events.push(Event::MouseWheel {
                    delta: vec2(dx, dy),
                    unit: egui::MouseWheelUnit::Line,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers,
                });
            }
            Step::ShiftMove(x, y) => {
                input.events.push(Event::ModifiersChanged(Modifiers::SHIFT));
                input.events.push(Event::PointerMoved(pos2(x, y)));
            }
            Step::Move(x, y) => input.events.push(Event::PointerMoved(pos2(x, y))),
            Step::Press(x, y, pressed)
            | Step::Right(x, y, pressed)
            | Step::ShiftPress(x, y, pressed)
            | Step::AltPress(x, y, pressed) => {
                let pos = pos2(x, y);
                let modifiers = Modifiers {
                    shift: matches!(step, Step::ShiftPress(..)),
                    alt: matches!(step, Step::AltPress(..)),
                    ..Modifiers::NONE
                };
                input.events.push(Event::ModifiersChanged(modifiers));
                input.events.push(Event::PointerMoved(pos));
                input.events.push(Event::PointerButton {
                    pos,
                    button: if matches!(step, Step::Right(..)) {
                        PointerButton::Secondary
                    } else {
                        PointerButton::Primary
                    },
                    pressed,
                    modifiers,
                });
            }
            Step::DropClip => {
                input
                    .dropped_files
                    .push(Arc::new(ClipDrop(self.root.join("source.mp4"))));
            }
            Step::Close => {
                if let Some(v) = input.viewports.get_mut(&input.viewport_id) {
                    v.events.push(egui::ViewportEvent::Close);
                }
            }
            _ => {}
        }
    }
    // A fast monitor can issue hundreds of polls while an asynchronous
    // operation runs. Give each operation its own wall-clock budget.
    fn wait_time(&self) -> Duration {
        self.polling.map_or(Duration::ZERO, |(_, since)| since.elapsed())
    }
    fn panel(&mut self, app: &mut App, ctx: &egui::Context) -> Result<()> {
        let Some(step) = self.queue.pop_front() else {
            std::fs::write(
                self.root.join("passed.txt"),
                format!("{} desktop steps completed", self.counter),
            )?;
            self.complete = true;
            app.quit = true;
            return Ok(());
        };
        let phase = match &step {
            Step::Run(label, _) | Step::Gate(label) => Some(*label),
            _ => None,
        };
        if phase != self.polling.map(|(label, _)| label) {
            self.polling = phase.map(|label| (label, Instant::now()));
        }
        self.counter += 1;
        self.wait = 2;
        match step {
            Step::Gate(marker) => {
                ensure!(
                    self.wait_time() < Duration::from_secs(15),
                    "Timed out waiting for the native window"
                );
                ensure!(marker != "closed" || app.quit, "The close dialog is still open");
                let p = self.root.join(marker);
                if !p.exists() {
                    std::fs::write(&p, b"ready")?;
                }
                let waiting = match marker {
                    "compact-width" => app.browser.tab != Tab::Scripts,
                    "compact-height" => app.browser.tab != Tab::Text,
                    "normal-size" => app.browser.tab != Tab::Sets,
                    _ => {
                        marker == "closed"
                            || !matches!(app.dialogs.last(), Some(Dialog::Confirm(Pending::Quit)))
                    }
                };
                if waiting {
                    self.queue.push_front(Step::Gate(marker));
                }
            }
            Step::Expect(label) => self.expect(app, ctx, label)?,
            Step::Shot(name) => {
                app.launch.shot = Some(self.root.join(format!("{name}.png")));
            }
            Step::Run(label, check) => {
                check(self, app, label).with_context(|| format!("Step {} ({label})", self.counter))?;
            }
            Step::Keys => {
                let id = app.e.focus.primary().to_owned();
                app.e.toggle(&id, "x")?;
                app.e.seek(220);
                app.e.toggle(&id, "x")?;
                app.e.seek(145);
                app.e.save()?;
            }
            Step::Fault => {
                app.e.begin_gesture("Interrupted drag");
                app.e.gesture(|p, f| {
                    p.source_mut(&f.source)?
                        .layer_mut(f.primary())?
                        .set("x", f.time, 0.98)
                })?;
                app.inject_error = true;
            }
            Step::Sample(x, y) => {
                self.progress.observe(app);
                self.input = Some(Step::Move(x, y));
                self.wait = 0;
                ctx.request_repaint();
            }
            Step::Checkpoint => app.recovery.checkpoint(&app.e)?,
            Step::Wait => {}
            _ => self.input = Some(step),
        }
        Ok(())
    }
    fn expect(&self, app: &App, ctx: &egui::Context, label: &str) -> Result<()> {
        let ok = match label {
            "choice menu open" => rekala_ui::popup_open(ctx),
            "choice menu closed" => !rekala_ui::popup_open(ctx),
            "canvas object cursor" | "timeline object cursor" => {
                ctx.output(|o| o.cursor_icon == CursorIcon::Default)
            }
            "canvas corner cursor" => ctx.output(|o| o.cursor_icon == CursorIcon::ResizeNwSe),
            "timeline edge cursor" => ctx.output(|o| o.cursor_icon == CursorIcon::ResizeHorizontal),
            "preview open" => {
                app.e.focus.workspace.previewing()
                    && app.e.focus.workspace.editing() == Workspace::Canvas
                    && !app.panels.maximized
            }
            "preview point" => app.e.active_mark().is_some_and(|m| {
                (n(m, "x", 0.) - 0.448).abs() < 0.01 && (n(m, "y", 0.) - 0.444).abs() < 0.01
            }),
            "unpin" => app.e.active_mark().is_none() && app.e.focus.workspace.previewing(),
            "guide dropdown" => app.menu.as_ref().is_some_and(|m| m.title == "Canvas guides"),
            "vertical overlay" => app.e.guides == "TikTok",
            "remember guide" => app.e.guides.is_empty() && app.e.last_guide == "TikTok",
            "canvas scale" => app.e.current().is_some_and(|l| {
                (1.44..1.56).contains(&l.v("scale", 0, 1.))
                    && l.v("x", 0, 0.).abs() < 1e-5
                    && l.v("y", 0, 0.).abs() < 1e-5
                    && l.prop("scale").is_some_and(|p| p.track.keys.is_empty())
            }),
            "canvas rotation" => app
                .e
                .current()
                .is_some_and(|l| (88.0..92.0).contains(&l.v("rz", 0, 0.).abs())),
            "canvas framed" => app.canvas.zoom > 1.5 && app.canvas.zoom <= 8.,
            "canvas home" => app.canvas.zoom == 1. && app.canvas.pan == Vec2::ZERO,
            "canvas zoom options" => app.menu.as_ref().is_some_and(|m| {
                m.title == "Canvas zoom"
                    && ["Fit canvas", "Zoom in", "Zoom out", "800%"]
                        .iter()
                        .all(|name| m.rows.iter().any(|e| e.name == *name))
            }),
            "canvas 800" => app.canvas.zoom == 8.,
            "canvas untouched" => {
                app.e
                    .current()
                    .is_some_and(|l| l.v("rz", 0, 0.) == 0. && l.v("scale", 0, 1.) == 1.)
                    && !app.e.dirty()
            }
            "paused view" => !app.e.live,
            "resumed view" => app.e.live && app.e.focus.workspace == Workspace::Canvas,
            "preview canvas" => {
                app.e.focus.workspace == Workspace::Canvas
                    && app.e.current().is_some_and(|l| l.kind == "text")
            }
            "file" => app
                .menu
                .as_ref()
                .is_some_and(|m| m.heading == Some(Heading::File)),
            "edit" => app
                .menu
                .as_ref()
                .is_some_and(|m| m.heading == Some(Heading::Edit)),
            "no menu" => app.menu.is_none(),
            "title" => app.e.current().is_some_and(|l| l.kind == "text"),
            "multiline" => app.e.current().is_some_and(|l| l.caption() == "Summer\nDrive"),
            "jump" => matches!(app.dialogs.last(), Some(Dialog::Jump(..))),
            "time" => app.e.focus.time == 130,
            "beat" => app.e.scene()?.beats().ticks == [130],
            "beat source" => matches!(app.dialogs.last(), Some(Dialog::SoundPicker(_))),
            "beats dialog" => matches!(app.dialogs.last(), Some(Dialog::Beats(_))),
            "added" => app.e.current().is_some_and(|l| l.kind == "solid") && app.e.dirty(),
            "interrupted" => {
                app.incident.is_some()
                    && app.e.dirty()
                    && !app.e.in_gesture()
                    && app.recovery.path().is_some_and(Path::exists)
            }
            "last error" => {
                matches!(app.dialogs.last(),Some(Dialog::ErrorDetails(message,_)) if message.contains("viewport gesture"))
            }
            "returned" => {
                app.incident.is_none()
                    && app.e.dirty()
                    && app
                        .e
                        .current()
                        .is_some_and(|l| l.kind == "solid" && l.v("x", app.e.focus.time, 1.) < 0.8)
            }
            "unsaved" => matches!(app.dialogs.last(), Some(Dialog::Confirm(Pending::Quit))),
            "cancelled" => {
                app.dialogs.is_empty()
                    && !app.quit
                    && app.e.dirty()
                    && app.recovery.path().is_some_and(Path::exists)
            }
            "undo" | "saved" => !app.e.dirty() && app.recovery.path().is_some_and(|p| !p.exists()),
            "redo" => app.e.dirty(),
            "easing" => {
                matches!(app.dialogs.last(), Some(Dialog::Curve(_)))
                    && app
                        .e
                        .current()
                        .and_then(|l| l.prop("x"))
                        .is_some_and(|p| p.track.curve == "linear")
            }
            "escape easing" => app.dialogs.is_empty() && !app.e.dirty(),
            "applied" => {
                app.dialogs.is_empty()
                    && app.e.dirty()
                    && app
                        .e
                        .current()
                        .and_then(|l| l.prop("x"))
                        .and_then(|p| p.track.keys.first())
                        .and_then(|v| animation::handles(&v.ease))
                        .is_some_and(|[x, y, ..]| x < 0.2 && y > 0.6)
            }
            "undo curve" => {
                !app.e.dirty()
                    && app
                        .e
                        .current()
                        .and_then(|l| l.prop("x"))
                        .and_then(|p| p.track.keys.first())
                        .is_some_and(|v| v.ease.is_empty())
            }
            "track filter" => app
                .menu
                .as_ref()
                .is_some_and(|m| m.rows.len() > 8 && m.title == "Filter timeline"),
            "find track" => app.tracks.query == "First line",
            "animated mode" => {
                app.tracks.mode.code() == "animated" && app.e.current().is_some_and(|l| l.kind == "text")
            }
            "compact mode" => app.tracks.mode.code() == "compact",
            "context" => app.menu.as_ref().is_some_and(|m| {
                m.title == "First line"
                    && m.rows.iter().any(|r| r.name == "Word timing")
                    && m.rows.iter().any(|r| r.name == "Font family…")
            }),
            "closed" => !app.e.is_open(),
            _ => false,
        };
        if !ok {
            bail!(
                "Step {} ({label}) · menu {:?}, dialogs {}, frame {}, dirty {}, active text {:?}, error {:?}, focus {:?}",
                self.counter,
                app.menu.as_ref().map(|m| (&m.title, &m.query)),
                app.dialogs.len(),
                app.e.focus.time,
                app.e.dirty(),
                app.e.current().map(|l| (l.kind.clone(), l.caption().to_owned())),
                app.alert,
                ctx.memory(|m| m.focused())
            );
        }
        Ok(())
    }
    pub fn drive(&mut self, app: &mut App, ctx: &egui::Context) {
        if self.complete {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(10));
        if self.wait > 0 || app.capture.is_some() || app.launch.shot.is_some() || self.input.is_some() {
            self.wait = self.wait.saturating_sub(1);
            return;
        }
        if let Err(e) = self.panel(app, ctx) {
            eprintln!("{e:#}");
            let _ = std::fs::write(self.root.join("failed.txt"), format!("{e:#}"));
            self.complete = true;
            app.launch.shot = Some(self.root.join("failed.png"));
            app.launch.exit_after = true;
        }
    }
}
