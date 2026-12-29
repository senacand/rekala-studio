// SPDX-License-Identifier: MPL-2.0
//! Submit the active draft. Errors leave the original dialog in place for
//! correction. Only the flow controller may dismiss it or run a continuation.
use super::*;

impl App {
    pub(super) fn submit_dialog(&mut self, d: &mut Dialog, ctx: &egui::Context) -> Result<bool> {
        match d {
            Dialog::Recover => {
                let confirmed = self.recovery.conflict();
                if !self.recovery.restore_version(&mut self.e, confirmed)? {
                    return Ok(false);
                }
                self.e.note = "Recovered edits · Review before saving".into();
            }
            Dialog::Music(sheet) => {
                sheet.start(&self.e)?;
                ctx.request_repaint();
                return Ok(false);
            }
            Dialog::Clip(sheet) => sheet.apply(&mut self.e)?,
            Dialog::Beats(edit) => edit.apply(&mut self.e)?,
            Dialog::Captions(sheet) => {
                if !sheet.save(&mut self.e)? {
                    return Ok(false);
                }
            }
            Dialog::Package(sheet) => {
                self.submit_package(sheet)?;
                if !sheet.started {
                    return Ok(false);
                }
            }
            _ => self.commit(d)?,
        }
        Ok(true)
    }
    fn name_item(&mut self, purpose: &Naming, name: &str) -> Result<()> {
        match purpose {
            Naming::LibraryNew(..) | Naming::LibraryFolder(..) | Naming::LibraryItem(..) => {
                self.library_rename(purpose, name)?
            }
            Naming::Extract(set) => self.e.edit("Create from selection", |p, f, c| {
                let world = !set
                    && f.selected
                        .iter()
                        .any(|id| p.find(id).is_some_and(|(_, l)| l.world()));
                let (_, key) = p.extract(c, &f.source, &f.selected, name, *set, world)?;
                f.select(vec![key]);
                Ok(())
            })?,
            Naming::Pin => self.e.edit("Rename pin", |p, f, _| {
                p.source_mut(&f.source)?.layer_mut(f.primary())?.change_pin(
                    "rename",
                    &self.canvas.pin,
                    name,
                    None,
                    f.time,
                )?;
                Ok(())
            })?,
            Naming::FadeLength(sound) => {
                let span = parse_duration(name)?;
                if *sound {
                    self.browser.fade_ticks = span;
                } else {
                    self.browser.transition_ticks = span;
                }
            }
            Naming::Caption => self.dispatch(Action::SetCaption(name.to_owned()))?,
            Naming::Group => self.e.edit("Group", |p, f, _| {
                p.source_mut(&f.source)?.group(&f.selected, name)?;
                Ok(())
            })?,
            Naming::Layer => self.e.edit("Rename layer", |p, f, _| {
                ensure!(valid_name(name), "Enter a layer name");
                p.source_mut(&f.source)?.layer_mut(f.primary())?.name = name.to_owned();
                Ok(())
            })?,
            Naming::Volume => {
                let level = name
                    .trim()
                    .trim_end_matches('%')
                    .parse::<f32>()
                    .context("Enter a volume from 0 to 100")?;
                ensure!((0.0..=100.0).contains(&level), "Enter a volume from 0 to 100");
                self.e.set_volume(level / 100.);
            }
            Naming::Material(target) => self.create_material(name.trim(), target.as_ref())?,
            Naming::Source => self.e.edit("Rename", |p, f, _| {
                ensure!(valid_name(name), "Enter a name");
                p.source_mut(&f.source)?.name = name.to_owned();
                Ok(())
            })?,
            Naming::StyleName(id) => self
                .e
                .edit("Rename style", |p, _, _| p.change_style(id, Some(name.trim())))?,
            Naming::Style => self.e.edit("Save text style", |p, f, _| {
                let style = p
                    .source(&f.source)
                    .and_then(|s| s.layer(f.primary()))
                    .context("Select text")?
                    .capture_style(f.time, name)?;
                p.save_style(style);
                Ok(())
            })?,
        }
        Ok(())
    }
    fn commit(&mut self, d: &Dialog) -> Result<()> {
        match d {
            Dialog::SubtitleEdit(edit) => edit.apply(&mut self.e)?,
            Dialog::Palette(draft) => draft.apply(&mut self.e)?,
            Dialog::Curve(edit) => edit.apply(&mut self.e)?,
            Dialog::ReplacePack(code, target) => {
                self.change_material(target, code, true)?;
            }
            Dialog::SourceCode(path, _) => scripts::launch_editor(&mut self.e, path)?,
            Dialog::RemoveStyle(id) => self.e.edit("Remove style", |p, _, _| p.change_style(id, None))?,
            Dialog::LayerTime(id, _, start, duration, source_in) => {
                let start: i32 = start.trim().parse()?;
                let length: i32 = duration.trim().parse()?;
                let source_in = source_in.as_ref().map(|x| x.trim().parse::<i32>()).transpose()?;
                self.e.edit("Layer timing", |p, f, _| {
                    if let Some(source_in) = source_in {
                        let child = p
                            .source(&f.source)
                            .and_then(|s| s.layer(id))
                            .filter(|l| l.displays_scene())
                            .context("No Scene texture on this layer")?
                            .source
                            .clone();
                        p.scene_texture(
                            &f.source,
                            id,
                            Some(&child),
                            rekala_studio::screens::ScreenTime {
                                start,
                                length,
                                source_in,
                            },
                        )?;
                        p.resync_cuts();
                        Ok(())
                    } else {
                        p.edit_timing(
                            &f.source,
                            std::slice::from_ref(id),
                            TimingEdit::Span { start, length },
                        )
                    }
                })?;
            }
            Dialog::BeatKeys(id, revision, count) => {
                ensure!(
                    *revision == self.e.revision,
                    "Beat markers or effects changed. Open Beat timing again."
                );
                self.e.edit("Create Hit keys", |p, f, _| {
                    p.source_mut(&f.source)?.animate_beats(id, None)?;
                    f.keys.clear();
                    Ok(())
                })?;
                self.tracks.expanded.insert(id.clone());
                self.notify(&format!("Created Hit keys for {count} beats"), false);
            }
            Dialog::ResetProperty(id, key, _) => self.e.edit("Reset animation", |p, f, _| {
                p.source_mut(&f.source)?.layer_mut(id)?.reset_property(key)?;
                f.keys.clear();
                Ok(())
            })?,
            Dialog::RemoveLibrary(area, id, _, folder) => {
                let cmd = if *folder {
                    ensure!(self.library_name() == *area, "The active library changed");
                    library::tree::Edit::Remove(id.clone())
                } else {
                    library::tree::Edit::RemoveSource(id.clone())
                };
                self.lib_action(cmd)?;
            }
            Dialog::RemovePins(id) => {
                ensure!(
                    self.canvas.pin_layer == *id && self.e.focus.primary() == id,
                    "Select the original layer to remove its pins"
                );
                self.pose_action("clear")?;
            }
            Dialog::ReplaceFile(ticket, _) => self.connection.session.imports.confirm(ticket)?,
            Dialog::CollectVideos => self.collect_videos(None)?,
            Dialog::RemoveFile(id) => {
                self.e.forget_asset(id)?;
                self.browser.selected.clear();
                self.fields.asset = None;
            }
            Dialog::Confirm(next) => {
                self.e.save()?;
                self.continue_with(next.clone())?;
            }
            Dialog::New(create) => {
                let (file, _) =
                    rekala_studio::project_io::project_new(&create.parent, create.name.trim(), &self.e.lib)?;
                self.e.open_guarded(&file, || self.recovery.discard())?;
                self.prefs.projects = create.parent.clone();
                self.switched();
            }

            Dialog::Name(purpose, name) => self.name_item(purpose, name)?,
            Dialog::Jump(value, _) => {
                let frame = timing::parse_position(value)?.saturating_sub(timeline::timeline_origin(&self.e));
                ensure!(
                    (0..self.e.scene()?.ticks).contains(&frame),
                    "Enter a time within this Scene"
                );
                self.jump_to(frame);
            }
            Dialog::Duration(v) => self.e.edit("Change duration", |p, f, _| {
                p.set_duration(&f.source, parse_duration(v)?, false)
            })?,
            Dialog::Append(name, length) => {
                let ticks = parse_duration(length)?;
                self.e.edit("Append scene", |p, f, c| {
                    let id = p.append_scene(c, f, name.trim(), ticks, [0, 0])?;
                    f.time = p
                        .source(&f.source)
                        .and_then(|sc| sc.layer(&id))
                        .context("Missing linked scene")?
                        .start;
                    Ok(())
                })?;
                self.tracks.reset();
            }
            Dialog::First(name, duration) => {
                let length = if duration.trim().eq_ignore_ascii_case("auto") {
                    None
                } else {
                    Some(parse_duration(duration)?)
                };
                self.e.start_scene(name, length)?;
                self.tracks.reset();
                self.canvas.home();
            }
            Dialog::Source(set, name, length, size) => {
                if *set {
                    self.e.add_source(name, true, parse_duration(length)?)?;
                } else {
                    self.e.create_scene(name, parse_duration(length)?, *size, None)?;
                    if matches!(self.dialogs.last(), Some(Dialog::SceneShape(_))) {
                        self.dialogs.pop();
                    }
                }
                self.tracks.reset();
                self.canvas.home();
            }
            Dialog::Short(id, name, offset, length) => {
                self.e.create_scene(
                    name,
                    parse_duration(length)?,
                    [1080, 1920],
                    Some((id, dialogs::prompt::start(offset)?)),
                )?;
                self.tracks.reset();
                self.canvas.home();
                self.notify("Linked short · Double-click to open the original", false);
            }
            Dialog::Format(spec) => spec.apply(&mut self.e)?,
            Dialog::Preferences(draft) => draft.apply(self),
            Dialog::Media(draft) => draft.apply(self),
            Dialog::Marker(id, note) => {
                self.e
                    .mark(if id.is_empty() { "add" } else { "rename" }, id, note, None)?;
            }
            Dialog::Scripts(sheet) => self.update_permissions(sheet)?,
            Dialog::Script(label, kind, gpu) => {
                let root = self.e.root.clone();
                let id = if *gpu {
                    self.e.edit("Create Rekala Look", |p, _, _| {
                        p.create_look(&root, kind, label.trim())
                    })?
                } else {
                    self.e.edit("Create Scripted Object", |p, _, _| {
                        p.create_script(&root, kind, label.trim())
                    })?
                };
                self.panels.library = true;
                self.browser.tab = Tab::Scripts;
                self.browser.query.clear();
                self.browser.selected = id;
            }
            Dialog::Review(review) => {
                self.e.finish_proposal(&review.token, true)?;
            }
            Dialog::Export(o) => {
                if let Some(approval) = Replacement::inspect(&o.file)? {
                    self.dialogs.push(Dialog::Export(o.clone()));
                    self.dialogs.push(Dialog::Overwrite(o.clone(), approval));
                } else {
                    self.begin_export(o, None)?;
                }
            }
            Dialog::Overwrite(o, approval) => {
                self.begin_export(o, Some(approval.clone()))?;
                if matches!(self.dialogs.last(), Some(Dialog::Export(_))) {
                    self.dialogs.pop();
                }
            }

            #[cfg(windows)]
            Dialog::Updates => bail!("Updates do not change the project"),
            Dialog::Recover
            | Dialog::Music(_)
            | Dialog::Clip(_)
            | Dialog::Beats(_)
            | Dialog::Captions(_)
            | Dialog::Package(_)
            | Dialog::SoundPicker(_)
            | Dialog::SceneShape(_)
            | Dialog::SourceOptions(_)
            | Dialog::Fonts(_)
            | Dialog::About(_)
            | Dialog::MediaIssues(_)
            | Dialog::ErrorDetails(..)
            | Dialog::Shortcuts(_)
            | Dialog::Mcp(_)
            | Dialog::Done(_)
            | Dialog::ChooseFile(_) => bail!("{} does not have an Apply action", d.title()),
        }
        Ok(())
    }
}
