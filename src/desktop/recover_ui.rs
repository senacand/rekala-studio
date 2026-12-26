// SPDX-License-Identifier: MPL-2.0
//! Recovery surface independent of the viewer, script engine and media library.
//! Normal editing errors remain Results. Contain unwinds at the frame boundary
//! so an unfinished pointer gesture can be reverted without replaying commands.
use super::*;

pub(super) struct Incident {
    pub(super) details: String,
    status: String,
    rolled_back: bool,
    failed: bool,
    expanded: bool,
    copied: bool,
}

fn guard(task: impl FnOnce()) -> std::result::Result<(), String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(task)).map_err(|reason| {
        let text = reason
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| reason.downcast_ref::<&str>().copied())
            .unwrap_or("The editor stopped processing this frame.");
        text.chars().take(6000).collect()
    })
}

impl App {
    pub(super) fn guarded_ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if self.incident.is_some() {
            self.recovery_ui(&ctx);
            return;
        }
        let attempt = guard(|| {
            #[cfg(debug_assertions)]
            if std::mem::take(&mut self.inject_error) {
                std::panic::resume_unwind(Box::new(String::from("Test failure in a viewport gesture")))
            }
            self.view(ui, ui.max_rect())
        });
        let Err(details) = attempt else { return };
        if self.e.dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        let rolled_back = self.e.in_gesture();
        self.e.cancel_gesture();
        self.e.focus.playing = false;
        self.transport.reset();
        self.sound.halt();
        let mut incident = Incident {
            details,
            status: String::new(),
            rolled_back,
            failed: false,
            expanded: false,
            copied: false,
        };
        if self.e.dirty() && !self.recovery.has_previous() {
            let mut result = Ok(());
            let outcome = guard(|| {
                result = self.recovery.checkpoint(&self.e);
            });
            match outcome.and_then(|_| result.map_err(|e| format!("{e:#}"))) {
                Ok(()) => incident.status = "A recovery copy is available in your project folder.".into(),
                Err(msg) => {
                    incident.status = format!("Could not write recovery. {msg}");
                    incident.failed = true;
                }
            }
        }
        eprintln!("Editor interrupted · {}", incident.details);
        self.last_error = Some(incident.details.clone());
        self.incident = Some(incident);
        ctx.request_repaint();
    }
    fn recovery_ui(&mut self, ctx: &egui::Context) {
        let Some(mut problem) = self.incident.take() else {
            return;
        };
        let cancel_close = ctx.input(|i| i.viewport().close_requested()) && self.e.dirty();
        if cancel_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        let mut resume = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut save = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::S)) && self.e.is_open();
        let mut undo = false;
        let mut leave = false;
        let c = self.kit.colors;
        let height = if problem.expanded { 446. } else { 300. };
        let id = egui::Id::unique(("recover editor", problem.expanded));
        self.kit.modal(id, 0., ModalStyle::Dialog).show(ctx, |ui| {
            let f = sheet::Form::new(
                ui,
                &self.kit,
                vec2(616., height),
                "Editing paused",
                Icon::Warn,
                &mut resume,
            );
            if self.e.is_open() {
                f.text(
                    0.,
                    74.,
                    568.,
                    "Rekala Studio ran into a problem. Your project is still open.",
                    15.,
                    c.ink,
                );
                let guidance = if problem.rolled_back {
                    "The unfinished drag was cancelled. You can save or keep editing."
                } else {
                    "You can save your current work or return to the editor."
                };
                f.text(0., 104., 568., guidance, 14., c.secondary);
            } else {
                f.text(
                    0.,
                    74.,
                    568.,
                    "Rekala Studio ran into a problem opening this view.",
                    15.,
                    c.ink,
                );
            }
            if cancel_close {
                f.note(
                    ui,
                    f.at(0., 133., 568., 26.),
                    "Save your changes here, or continue and use File → Close project.",
                    c.accent,
                );
            } else if !problem.status.is_empty() {
                f.note(
                    ui,
                    f.at(0., 133., 568., 26.),
                    &problem.status,
                    if problem.failed { c.red } else { c.secondary },
                );
            }
            let arrow = if problem.expanded { Icon::Down } else { Icon::Right };
            let toggle = self
                .kit
                .button(
                    ui,
                    f.at(0., 177., 161., 32.),
                    Button::new("details", "Technical details")
                        .icon(arrow)
                        .hint("Show or hide the error")
                        .flat(),
                )
                .clicked();
            let copy = if problem.copied { "Copied" } else { "Copy details" };
            if self
                .kit
                .button(
                    ui,
                    f.at(437., 177., 131., 32.),
                    Button::new("copy", copy)
                        .icon(Icon::Copy)
                        .hint("Copy the error message"),
                )
                .clicked()
            {
                ctx.copy_text(problem.details.clone());
                problem.copied = true;
            }
            if problem.expanded {
                fill(&f.p, f.at(0., 220., 568., 137.), c.field);
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(f.at(9., 229., 550., 119.)),
                    |ui| {
                        rekala_ui::scroll_body("error details")
                            .max_height(119.)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&problem.details).monospace().color(c.ink),
                                    )
                                    .wrap()
                                    .selectable(true),
                                );
                            });
                    },
                );
            }
            if toggle {
                problem.expanded = !problem.expanded;
            }
            f.rule(height - 69.);
            let y = height - 53.;
            if self.e.is_open() {
                save |= self
                    .kit
                    .button(
                        ui,
                        f.at(0., y, 120., 34.),
                        Button::new("save", "Save project")
                            .icon(Icon::Save)
                            .hint("Save these changes"),
                    )
                    .clicked();
                if self.e.can_undo() {
                    undo = f
                        .kit
                        .button(
                            ui,
                            f.at(128., y, 119., 34.),
                            Button::new("undo", "Undo last edit"),
                        )
                        .clicked();
                }
            }
            if !self.e.dirty() {
                leave = f
                    .kit
                    .button(ui, f.at(287., y, 121., 34.), Button::new("quit", "Close window"))
                    .clicked();
            }
            resume |= self
                .kit
                .button(
                    ui,
                    f.at(416., y, 152., 34.),
                    Button::new("continue", "Continue editing")
                        .hint("Return to the editor")
                        .primary(),
                )
                .clicked();
        });
        if save || undo {
            let mut op = Ok(());
            let action = guard(|| {
                op = if save {
                    self.e.save().and_then(|()| self.recovery.discard())
                } else {
                    self.e.undo()
                };
            });
            match action.and_then(|_| op.map_err(|e| format!("{e:#}"))) {
                Ok(()) => {
                    problem.status = if save {
                        "Project saved."
                    } else {
                        "Undid the last edit."
                    }
                    .into();
                    problem.failed = false;
                }
                Err(message) => {
                    problem.failed = true;
                    problem.status = message;
                }
            }
        }
        if leave && !self.e.dirty() {
            self.quit = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if resume {
            self.menu = None;
            self.dialogs.clear();
            self.e.focus.repair(&self.e.project);
            self.tracks = Default::default();
            self.canvas = Default::default();
            self.fields = Default::default();
            self.browser = Default::default();
            self.tracking = Default::default();
            self.preview.invalidate_media();
            self.shot = None;
            self.e.focus.workspace = self.e.focus.workspace.editing();
            self.panels.maximized = false;
            if self.recovery.has_previous() {
                self.dialogs.push(Dialog::Recover)
            }
            ctx.request_repaint();
        } else {
            self.incident = Some(problem);
            self.capture(ctx);
        }
    }
}
