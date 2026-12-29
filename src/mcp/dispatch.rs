// SPDX-License-Identifier: MPL-2.0
//! The transport has checked the revision, source and timestamps by this point.
//! Domain modules perform validation and call the same editor as the desktop.
use super::*;

impl Session {
    pub(super) fn process(
        &mut self,
        operation: Operation,
        e: &mut Editor,
        args: &Value,
        gpu: &Gpu,
        job: &mut Job,
    ) -> Result<Value> {
        use Operation::*;
        let op = operation.name();
        let id = group(e, args).to_owned();
        let t = int(args, "frame", e.focus.time);
        let action = s(args, "action");
        let mode = s(args, "mode");
        let mut result = json!({"group":id,"scene":e.focus.source});

        match operation {
            ImportPackage | ExportPackage | PackageStatus | CancelPackage => {
                ensure!(
                    !self.imports.active() || matches!(operation, PackageStatus | CancelPackage),
                    "Wait for the current asset import"
                );
                return self.packages.handle(e, args);
            }
            ListPacks => return Ok(e.lib.packs(args)),
            ApplyPackItem => {
                ensure!(t == e.focus.time, "The playhead moved. Read get_context first.");
                let request = crate::packs::Request::from(args);
                let group = e.apply_pack(&request)?;
                return Ok(json!({"group":group,"scene":e.focus.source}));
            }
            TrackVideo => return self.tracker.handle(e, args),
            ApplyMotion if crate::tracking::Method::parse(s(args, "kind")).is_ok() => {
                ensure!(
                    t == e.focus.time,
                    "Playhead moved. Inspect the current frame before applying motion"
                );
                return self.tracker.handle(e, args);
            }
            ImportTimeline | ImportComposition => {
                let path = resolve(&e.root, s(args, "path"))?;
                result["group"] = json!(e.import_composition(&path, operation == ImportTimeline)?);
                result["scene"] = json!(e.focus.source);
            }
            EditPin => {
                ensure!(
                    action != "add" || args["frame"].as_i64() == Some(i64::from(e.focus.time)),
                    "Read the current frame before pinning"
                );
                result["group"] = json!(e.mark(action, &id, s(args, "content"), None)?);
            }

            PreviewCache => self.view = Some(ViewChange::Cache(view::preview_cache(e, args)?)),
            NavigateTimeline => self.view = Some(ViewChange::Timeline(view::timeline(e, args)?)),
            OpenView => view::open(e, args, t)?,
            SetEditorView => self.view = Some(ViewChange::Editor(view::navigate(e, args, t)?)),
            EditPuppet => commands::puppet(e, args, &id, t, &mut result)?,
            GetContext => {
                self.imports.poll(e);
                let mut info = context::snapshot(e, mode != "brief", gpu)?;
                self.imports.report(&mut info);
                return Ok(info);
            }
            InspectMaterials => return materials::inspect(e, args),
            EditMaterial => return self.edit_material(e, args),
            ProjectInfo => return Ok(e.details()),
            SetProjectFormat | SetFraming => return scenes::format(e, args),
            EditSceneSource | EditScene => return scenes::source(e, args),
            EditSceneLayer => return scenes::layer(e, args),
            EditObject | EditFolder | CopyObjects | DeleteObjects | PlaceLayer | TransformObjects
            | ArrangeLayer | MoveRow | SetLayer => {
                return objects::edit(e, args);
            }
            AnalyzeAudio | ListBeats => return self.analysis.scan(e, args),
            EditBeats => return self.analysis.markers(e, args),
            EditAudio if action == "level" => return self.analysis.level(e, args),
            ListCaptions | EditCaptions | ExportCaptions | ImportCaptions => {
                return subtitles::handle(e, args);
            }
            ListAudio => return sound::list(e, args),
            EditAudio | EditVideo | SetSoundtrack | SetAudioTransition => {
                return sound::edit(e, args);
            }
            EditClips => return scenes::clips(e, args),
            ReviewAudio | ReviewScene | ReviewSet => return self.reviews.review(e, args, gpu),
            ReadProject | ReadScene => return self.read_document(e, args, operation == ReadProject),
            ExportDocument => return self.export_document(e, args),
            ComposeProject | ProposeScene | ApplyScene => return self.compose(e, args, op),
            ProposeKeys | ProposeText | ApplyDraft => return self.draft(e, args),
            SceneOverview => return overview::digest(e, args),
            ListScenes => return overview::scenes(e),
            ListSceneSources => return Ok(overview::sources(&e.project)),
            ListLayers => {
                result["layers"] = json!(
                    e.scene()?
                        .layers
                        .iter()
                        .map(|r| describe(r, t))
                        .collect::<Vec<_>>()
                )
            }
            ListProperties | ListChannels | ListControls | ReadControl => {
                return tracks::read(e, args, op);
            }
            FindControls => return overview::find(e, args),
            EditTrack => return tracks::track(e, args),
            EditKeys => return tracks::keys(e, args),
            ListInstances => return tracks::instances(e, args),
            InspectControl | FrameSelection => {
                let r = tracks::reveal(e, args)?;
                self.view = Some(if operation == InspectControl {
                    ViewChange::InspectControl
                } else {
                    ViewChange::FrameSelection
                });
                return Ok(r);
            }
            ListAssets | ImportAsset | CreateScript | EditAsset | CancelImport => {
                ensure!(
                    !self.packages.active() || matches!(operation, ListAssets | CancelImport),
                    "Wait for the package transfer to finish"
                );
                return library::handle(&mut self.imports, e, args);
            }
            ListTransitions | SetTransition | SetLayerTransition | ListFonts | ListTextStyles
            | SetMaterial | SetFont | ApplyMotion | ApplyGrade | EditTextStyle => {
                return design::handle(e, args);
            }
            ListCurves => {
                result["curves"] = json!(curve_list());
                result["speeds"] = json!(
                    crate::retime::SPEEDS
                        .iter()
                        .map(|v| json!({"id":v.0,"name":v.1,"title":v.1,"points":v.2}))
                        .collect::<Vec<_>>()
                );
            }
            ListEffects => return design::effects(e, args),
            History => match action {
                "undo" => e.undo()?,
                "redo" => e.redo()?,
                _ => bail!("Use undo or redo"),
            },
            SaveProject => e.save()?,
            OpenScene => {
                scope::Scope::open(e, s(args, "scene"))?;
                result["scene"] = json!(e.focus.source);
            }

            SelectObjects => {
                let mut ids = vec![];
                for value in arr(args, "members") {
                    let k = value.as_str().context("Group ID required")?;
                    active_group(e.scene()?, k)?;
                    ids.push(k.into())
                }
                e.seek(t);
                e.focus.select(ids);
            }
            SetEditorTheme => e.theme_light = mode == "light",
            SetPreviewVolume => e.set_volume((n(args, "value", 25.) / 100.) as f32),

            SetPreview => commands::preview(e, args)?,
            SetVisibility => e.edit("Visibility", |p, f, _| {
                p.source_mut(&f.source)?.visible_key(&id, t, action == "on")
            })?,
            CreateObject => {
                result["group"] = json!(e.add(s(args, "kind"), s(args, "name"), "", "", 0)?);
            }
            AddEffect => {
                result["group"] = json!(e.add_effect(&id, s(args, "content"))?);
            }
            AddCameraFeed => {
                result["group"] = json!(e.add("feed", "", "", &id, 0)?);
            }
            AddArtwork => {
                let kind = s(args, "kind");
                let content = s(args, "content");
                result["group"] = json!(e.add(
                    kind,
                    if kind == "text" { content } else { "" },
                    if kind == "image" { content } else { "" },
                    "",
                    0
                )?);
            }
            RemoveEffect | RemoveCameraFeed | RemoveArtwork => e.edit("Remove layer", |p, f, _| {
                p.source_mut(&f.source)?.remove_layers(&[id])?;
                p.resync_cuts();
                Ok(())
            })?,

            EditLayerRange => commands::range(e, args, id, t, &mut result)?,
            JobStatus => return delivery::status(job.status()),
            RenderRange | PreviewFrame => return delivery::start(e, gpu, job, args),
            CaptureWorkspace => {
                ensure!(!e.focus.playing, "Pause playback before capturing the workspace");
                let q = scope::Scope::current(e)?;
                result["frame"] = json!(q.origin.saturating_add(e.focus.time));
                result["sceneFrame"] = json!(e.focus.time);
                result["placement"] = json!(q.path);
                result["capture"] = json!(true);
            }
        }
        Ok(result)
    }
}
