// SPDX-License-Identifier: MPL-2.0
//! The shared host maps an individual panel's interaction to one decision.
//! The controller applies the decision after the modal has finished drawing.
use super::*;

impl App {
    pub(super) fn dialog_body(&mut self, ui: &mut Ui, d: &mut Dialog, was_open: bool) -> Result<Decision> {
        let ctx = ui.ctx().clone();
        // An open dropdown owns Enter and Escape. Its host stays visible.
        let dialog_keys = was_open && !rekala_ui::popup_open(&ctx) && !rekala_ui::dragging_slider(&ctx);
        let mut close = dialog_keys && ctx.input(|i| i.key_pressed(Key::Escape));
        let mut commit = false;
        let mut child = None;
        let enter = dialog_keys && ctx.input(|i| i.key_pressed(Key::Enter));
        match d {
            Dialog::MediaIssues(sheet) => {
                self.draw_media_issues(sheet, ui, &mut close);
            }
            Dialog::SoundPicker(list) => {
                if let Some(value) = list.panel(ui, &self.kit, &mut close)
                    && !close
                {
                    match self.dialogs.last_mut() {
                        Some(Dialog::Beats(t)) => t.choose(value),
                        Some(Dialog::Clip(t)) => t.choose(value),
                        _ => {
                            return Ok(Decision::DismissError(anyhow::anyhow!(
                                "The audio dialog has been closed"
                            )));
                        }
                    }
                    close = true;
                }
            }
            Dialog::SubtitleEdit(edit) => {
                commit = edit.panel(ui, &self.kit, &mut close, !was_open);
            }
            Dialog::Captions(draft) => {
                commit = draft.panel(ui, &self.kit, &self.e, &mut close);
            }
            Dialog::Beats(t) => {
                commit = t.panel(ui, &self.kit, &self.e, &mut close, &mut child);
            }
            Dialog::Clip(t) => match t.panel(ui, &self.kit, &self.e, &mut close, &mut child) {
                Ok(ok) => commit = ok,

                Err(e) => return Ok(Decision::DismissError(e)),
            },
            Dialog::Curve(edit) => {
                commit = edit.panel(ui, &self.kit, &mut close, was_open);
            }
            Dialog::Scripts(sheet) => {
                commit = sheet.panel(ui, self, &mut close, &mut child);
            }
            Dialog::SourceCode(name, text) => {
                commit = sources::source(ui, &self.kit, name, text, &mut close);
            }
            Dialog::Script(label, kind, gpu) => {
                commit = sources::create(ui, &self.kit, label, kind, gpu, &mut close, was_open);
            }
            Dialog::Recover => match sources::recover(ui, self, &mut close) {
                sources::Recovery::Restore => commit = true,
                sources::Recovery::KeepSaved => {
                    let path = self.recovery.archive()?;
                    self.e.note = format!("Recovery backup · {}", pretty_path(&path));
                    close = true;
                }
                sources::Recovery::None => {}
            },
            Dialog::Review(review) => {
                commit = review.panel(ui, self, &mut close)?;
            }
            Dialog::Package(sheet) => {
                commit = sheet.panel(ui, &self.kit, &self.e, &mut close);
            }
            Dialog::Shortcuts(list) => {
                list.draw(
                    ui,
                    &self.kit,
                    &mut close,
                    "Search by task or key",
                    "Press Esc to close",
                    |_, _, _| false,
                );
            }
            Dialog::Mcp(list) => {
                return self.draw_mcp_list(ui, list, close);
            }
            Dialog::SceneShape(list) => {
                if let Some(size) = list.panel(ui, &self.kit, &mut close) {
                    child = Some(Dialog::Source(
                        false,
                        format!(
                            "Scene {:02}",
                            self.e.project.sources.iter().filter(|sc| !sc.is_set).count()
                                + usize::from(!self.at_overview())
                        ),
                        "5".into(),
                        size,
                    ));
                }
            }
            Dialog::Fonts(list) => {
                let selected = self.draw_fonts(ui, list, &mut close);
                if !close && let Some(action) = selected {
                    return Ok(Decision::Select(action));
                }
            }
            Dialog::SourceOptions(list) => {
                if let Some(action) = list.panel(ui, &self.kit, &mut close)
                    && !close
                {
                    return Ok(Decision::Select(action));
                }
            }
            Dialog::Palette(draft) => {
                commit = draft.panel(ui, self, &mut close, was_open);
            }
            Dialog::Name(Naming::Caption, value) => {
                commit = caption::panel(ui, &self.kit, value, !was_open, &mut close);
            }
            Dialog::Format(spec) => {
                commit = spec.panel(ui, &self.kit, &mut close, enter);
            }
            Dialog::Preferences(draft) => {
                commit = draft.panel(ui, &self.kit, &mut close) || enter;
            }
            Dialog::Media(draft) => {
                commit = draft.panel(ui, &self.kit, &self.preview.name, &mut close) || enter;
            }
            Dialog::Done(job) => {
                output::completed(ui, &self.kit, job, &mut close)?;
                close |= enter;
            }
            Dialog::ErrorDetails(message, copied) => {
                settings::error_details(ui, &self.kit, message, copied, &mut close);
                close |= enter;
            }
            #[cfg(windows)]
            Dialog::Updates => self.update_panel(ui, &mut close)?,
            Dialog::About(copied) => {
                settings::about(ui, &self.kit, copied, &mut close)?;
                close |= enter;
            }
            Dialog::Export(o) => {
                o.panel(
                    ui,
                    &self.kit,
                    &self.e,
                    &self.preview.name,
                    &mut close,
                    &mut commit,
                )?;
            }
            Dialog::LayerTime(..)
            | Dialog::BeatKeys(..)
            | Dialog::ResetProperty(..)
            | Dialog::Music(..)
            | Dialog::RemoveLibrary(..)
            | Dialog::ReplaceFile(..)
            | Dialog::CollectVideos
            | Dialog::RemoveFile(_)
            | Dialog::RemovePins(_)
            | Dialog::RemoveStyle(_)
            | Dialog::Marker(..)
            | Dialog::ReplacePack(..)
            | Dialog::Confirm(_)
            | Dialog::First(..)
            | Dialog::Source(..)
            | Dialog::Append(..)
            | Dialog::Short(..)
            | Dialog::Name(..)
            | Dialog::Jump(..)
            | Dialog::Duration(_)
            | Dialog::Overwrite(..) => {
                let height = d.prompt_height().context("Missing dialog height")?;
                match prompt::draw(ui, d, self, height, was_open) {
                    prompt::Choice::NoChange => (),
                    prompt::Choice::Cancel => close = true,
                    prompt::Choice::Discard(next) if !close => return Ok(Decision::Continue(next)),
                    prompt::Choice::Discard(_) => (),
                    prompt::Choice::Accept => commit = true,
                }
            }
            Dialog::New(create) => create.panel(ui, &self.kit, &mut close, &mut commit),
            Dialog::ChooseFile(picker) => {
                if let Some(file) = picker.panel(ui, &self.kit, &mut close)
                    && !close
                {
                    return Ok(Decision::Continue(Pending::Open(file)));
                }
            }
        }
        Ok(if close {
            Decision::Close
        } else if let Some(next) = child {
            Decision::Push(Box::new(next))
        } else if commit {
            Decision::Apply
        } else {
            Decision::Stay
        })
    }

    fn draw_mcp_list(
        &mut self,
        ui: &mut Ui,
        list: &mut sheet::List<connect::LinkAction>,
        mut close: bool,
    ) -> Result<Decision> {
        let status = if self.connection.connected {
            "Connected"
        } else if self.connection.link.is_some() {
            "Ready for a local client"
        } else {
            "Local access is off"
        };
        if let Some(a) = list.draw(
            ui,
            &self.kit,
            &mut close,
            "Copy settings for your MCP client",
            status,
            |_, _, _| false,
        ) && !close
        {
            self.link_action(ui.ctx(), a)?;
            if matches!(a, connect::LinkAction::Connect) {
                *list = self.link_menu();
            } else {
                close = true;
            }
        }
        Ok(if close { Decision::Close } else { Decision::Stay })
    }
    fn draw_fonts(
        &mut self,
        ui: &mut Ui,
        list: &mut sheet::List<Action>,
        close: &mut bool,
    ) -> Option<Action> {
        let c = self.kit.colors;
        list.draw(
            ui,
            &self.kit,
            close,
            "Find a font",
            "Device fonts stay on this computer. Import a font to include it in the project.",
            |p, r, a| {
                let (file, family) = match a {
                    Action::ProjectFont(id) => (id.as_str(), ""),
                    Action::SetFont(name) => (
                        "",
                        if name.is_empty() {
                            rekala_studio::appearance::DEFAULT_FACE
                        } else {
                            name.as_str()
                        },
                    ),
                    _ => {
                        label(
                            p,
                            area(r, 338., 0., 205., 42.),
                            "TTF, OTF or bitmap font",
                            13.,
                            c.secondary,
                        );
                        return true;
                    }
                };
                let sample = area(r, 343., 11., r.width() - 365., 20.);
                if let Some(t) = self.tiles.font(&self.e, file, family) {
                    let dst = fit_inside(sample, t.aspect_ratio());
                    p.image(
                        t.id(),
                        dst.translate(vec2(sample.left() - dst.left(), 0.)),
                        rect(0., 0., 1., 1.),
                        c.ink,
                    );
                }
                true
            },
        )
    }
}
