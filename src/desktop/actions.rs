// SPDX-License-Identifier: MPL-2.0
//! Central, exhaustive desktop router. Resolve the active selection at dispatch
//! time. Core edits are transactions on Editor, and these modules own UI flow.
use super::*;
mod assets;
mod media;
mod playback;
mod project;
mod selection;
mod sources;
mod views;
pub(super) use project::open_folder;

impl App {
    pub(super) fn dispatch(&mut self, a: Action) -> Result<()> {
        use Action::*;
        let time = self.e.focus.time;
        let origin = self.panels.menu_anchor();
        if matches!(
            &a,
            Select(_) | InspectProject | Browse(_) | AddFx(_) | AddTransition(_)
        ) {
            self.fields.asset = None;
        }
        match a {
            // Routing
            More(name, rows) => self.show_menu(&name, origin, rows),
            At(t, action) => {
                self.e.seek(t);
                self.dispatch(*action)?;
            }
            Object(op) => self.context_action(op)?,
            Organize(op) => self.lib_action(*op)?,
            AddMenu(kind) => self.add_chooser(kind, origin),

            // Project and files
            New => self.pending(Pending::New)?,
            Open => self.choose_project()?,
            OpenPath(path) => self.pending(Pending::Open(path))?,
            Close => self.pending(Pending::Close)?,
            Exit => self.pending(Pending::Quit)?,
            RecoverEdits => self.dialogs.push(Dialog::Recover),
            Save => self.save_project()?,
            NewScript => self.dialogs.push(Dialog::Script(String::new(), "2d", true)),
            ImportFont => self.pick_font()?,
            Import => self.choose_media()?,
            RelinkMissing => {
                self.e.focus.playing = false;
                self.dialogs.push(Dialog::MediaIssues(Default::default()));
            }
            CollectVideos => self.dialogs.push(Dialog::CollectVideos),
            ExportPackage(target) => self.show_package(None, &target)?,
            ImportPackage => self.pick_package()?,
            ImportComposition => self.pick_composition()?,
            ImportCaptions => self.import_captions(),
            Subtitle(task) => self.caption_action(task)?,
            SaveCaptions => self.ask_save_captions()?,
            RebuildLooks => self.prepare_looks(true)?,
            ReviewScripts => self
                .dialogs
                .push(Dialog::Scripts(scripts::Access::new(&self.e, ""))),
            ImportPath(paths) => self.import_files(paths)?,
            InspectProject => self.inspect_project(),
            Export | Image => self.start_export(matches!(a, Image))?,
            OpenFolder => open_folder(&self.e.root, None)?,
            Reveal => self.reveal_asset()?,

            // Selection and properties
            Undo => self.e.undo()?,
            Redo => self.e.redo()?,
            Copy => self.e.copy()?,
            Cut => self.e.cut_selection()?,
            Paste => self.e.paste(false)?,
            PasteOriginal => self.e.paste_original()?,
            Duplicate => self.e.duplicate_selection()?,
            Delete => self.delete_selection()?,
            Property(action) => self.property_command(action)?,
            PinChannel => self.pin_channel(),
            TrackVideo => self.begin_tracking()?,
            PickPin(pin) => self.select_pin(&pin)?,
            Puppet(what) => self.pose_action(what)?,
            RemoveKeys => self.e.remove_channel_keys()?,
            SelectAll => self.e.select_unlocked()?,
            Lock => self.e.toggle_layer_lock()?,
            ToggleVisibility => self.e.toggle_layer_visibility()?,
            ToggleKey => self.toggle_property_key()?,
            LayerOrder(dir) => self.e.reorder_selection(dir)?,
            Curves => self.edit_curve()?,
            SetCaption(text) => {
                let id = self.e.focus.primary().to_owned();
                self.e.type_text(&id, "text", &text)?;
            }
            ChangeText => self.edit_caption()?,
            EditName => self.rename_selection()?,
            Select(k) => self.select_layer(k),
            SetNumber(layer, key, value) => self.e.set_value(&layer, &key, value, false)?,

            // Sources and folders
            Extract(set) => self.ask_extract(set),
            Independent => self.e.make_independent()?,
            Group => self
                .dialogs
                .push(Dialog::Name(Naming::Group, "New folder".into())),
            RenameGroup(id) => self.rename_layer_group(id)?,
            MoveToGroup(id) => self.move_to_group(id)?,
            Ungroup => self.e.ungroup_selection()?,
            NewSource(true) => self.new_set_dialog(),
            NewSource(false) | AppendScene if self.at_overview() => self
                .dialogs
                .push(Dialog::First("Main scene".into(), "Auto".into())),
            AppendScene => self.append_scene_dialog(),
            NewSource(false) | IndependentScene => self.new_scene_dialog(),
            BrowseSource(sid) => self.browse_source(sid)?,
            MakeShort(sid) => self.ask_short(sid)?,
            OpenSource(sid) => self.open_at(&sid, None)?,
            OpenUse(target, property) => self.open_use(&target, property)?,
            OpenPlacement(path) => self.open_placement(path)?,
            PlaceSource(sid) => self.place_source(sid)?,
            AddToSource(parent, l) => self.open_child(parent, l)?,
            Enter => self.enter_selection()?,
            Back => self.parent_source()?,
            RenameSource => self
                .dialogs
                .push(Dialog::Name(Naming::Source, self.e.scene()?.name.clone())),
            Duration => self
                .dialogs
                .push(Dialog::Duration(dialogs::prompt::seconds(self.e.scene()?.ticks))),
            Fit => self.e.fit_duration()?,
            Settings | SceneSettings => self.format_dialog(matches!(a, SceneSettings))?,

            // Layer creation, layout and effects
            SceneTexture(layer, child) => self.e.set_scene_texture(layer, child)?,
            Add(kinds::FEED) => self.choose_feed_camera(origin)?,
            Add(kind) => self.add_layer(kind)?,
            AddFeed(cam) => {
                self.e.add("feed", "", "", &cam, time)?;
            }
            Crop => self.toggle_crop()?,
            Composite(owner, camera, anchor, level) => self.e.place_behind(owner, camera, anchor, level)?,
            Arrange("menu") => self.arrange_menu(origin),
            Arrange(command) => self.e.arrange_selection(command)?,
            Grade(target, preset) => self.e.apply_grade(target, preset)?,
            Material(target, code) => self.change_material(&target, &code, false)?,
            TargetFx(layer, code) => {
                self.e.add_effect(&layer, &code)?;
            }
            AddFx(code) => self.e.add_effect_to_selection(code)?,
            RemoveFx(key) => self.e.remove_effect(key)?,
            SetPlacement(world) => self.e.place_selection(world)?,
            SetMotion(code) => self.e.animate_selection(code)?,

            // Transport and timeline
            Marker(op) => self.review_note(op)?,
            Play => self.toggle_play(),
            Start | End => self.seek_boundary(matches!(a, End))?,
            Clip(op) => self.clip_action(op)?,
            Timing(op) => self.time_action(op, origin)?,
            TimelineSettings => self.show_menu("Timeline settings", origin, self.time_settings()),
            Split => self.e.split_selection()?,
            Trim(edge) => self.e.trim_selection(edge)?,
            Scissors => self.tracks.scissors = !self.tracks.scissors,
            Range(start) => self.set_range_edge(start)?,
            ResetRange => self.e.focus.range = None,
            SceneRange => self.set_scene_range()?,
            GoToRange(start) => self.jump_to_range(start, origin)?,
            PreRender => self.toggle_pre_render(),
            AddTransition(code) => self.apply_visual_transition(code, None)?,
            EditJoin(request) => self.edit_join(*request)?,
            RemoveCut => self.remove_join()?,
            Find => self.search_tracks(),
            Filters => self.track_filters(origin),
            CollapseTracks => self.tracks.collapse(),
            Filter(g) => self.tracks.filter_by(g),

            // Viewer
            ToggleLeft => self.panels.library = !self.panels.library,
            ToggleRight => self.panels.inspector = !self.panels.inspector,
            Maximize => self.panels.maximized = !self.panels.maximized,
            Clean => self.toggle_clean()?,
            ToggleLive => self.toggle_live(),
            Reload => {
                self.e.live = true;
                self.refresh_media();
            }
            ResetLayout => self.reset_layout(),
            CameraView => self.e.inspect_camera()?,
            ToggleGuides => self.toggle_guides(),
            Guide(g) => self.set_guide(g),
            GuideMenu => self.show_menu("Canvas guides", origin, viewer::guide_menu(&self.e.last_guide)),
            Theme(v) => self.e.theme_light = v,
            World => {
                self.e.focus.workspace = Workspace::World;
            }
            Canvas => self.show_canvas()?,
            CanvasPlane => self.toggle_canvas_plane()?,
            GroundGrid => self.preview.edit_grid = !self.preview.edit_grid,
            Home => self.viewer_home()?,
            Zoom(v) => self.viewer_zoom(v),
            AimMenu => self.light_menu(origin)?,
            AimAt(id, target) => self.aim_light(id, target)?,
            Align => self.e.align_camera()?,
            SetQuality(v) => self.e.quality = v,
            Quality => self.preview_quality_menu(origin),
            PreviewCache(cmd) => self.cache_action(cmd),
            Pose => self.toggle_pose(),
            FrameSelection => self.frame_selection(),
            SetTool(tool) => self.select_transform(tool),

            // Library and media
            Asset(a, op) => self.asset_action(&a, op)?,
            Surface(op) => self.surface_action(*op)?,
            AddSoundOnly(asset, stream) => self.add_sound_only(asset, stream)?,
            FindMedia => self.search_media(),
            AddAssetKind(kind) => self.asset_chooser(kind),
            Collection(key) => self.open_collection(key),
            ShowPacks => self.browse_packs(),
            MusicGuide => self.music_guide_menu(),
            PinGuide(clip, pin) => self.e.edit("Music guide", |p, _, _| {
                p.source_mut("main")?.mix_flag(&clip, "guide", pin)
            })?,
            ShowGuide(clip) => self.show_music_guide(clip)?,
            ChooseGuide(asset, fit) => self.e.edit("Set music guide", |p, _, lib| {
                p.set_soundtrack(lib, &asset, fit).map(|_| ())
            })?,
            AudioMenu => self.audio_chooser(origin),
            AudioTransitions => self.audio_transitions(),
            PlaceAudio => self.pick_audio()?,
            Effects => self.browse_effects(),
            SoundCurve(curve) => self.apply_sound_curve(curve, None)?,
            Category(name) => self.choose_category(name),
            Pack(code) => self.use_pack(&code)?,
            Browse(t) => self.browse_tab(t),
            SetStyle(code) => self.apply_style(&code, false)?,
            NewStyledText(code) => self.apply_style(&code, true)?,
            StyleName(code, rename) => self.manage_style(code, rename)?,
            SetFont(name) => self.e.set_typeface(None, &name)?,
            ProjectFont(asset) => self.e.set_typeface(Some(&asset), "")?,

            // Application and dialogs
            ReviewProposal => self
                .dialogs
                .push(Dialog::Review(Box::new(dialogs::proposal::Review::open(self)?))),
            #[cfg(windows)]
            Updates => self.show_updates(true),
            About => self.dialogs.push(Dialog::About(false)),
            Prefs => self
                .dialogs
                .push(Dialog::Preferences(dialogs::settings::Settings::new(self))),
            MediaSettings => self
                .dialogs
                .push(Dialog::Media(dialogs::settings::Playback::new(self))),
            Connect => self.connection_settings()?,
            Help => self.dialogs.push(Dialog::Shortcuts(self.shortcut_list())),
            Daybreak => self.open_example()?,
            LastError => self.show_last_error()?,
            PreviewVolume => self.dialogs.push(Dialog::Name(
                Naming::Volume,
                format!("{:.0}", self.e.volume * 100.),
            )),
            SelectionActions => self.object_menu(origin),
            SceneOptions => self.scene_options(origin),
            Manual => self.open_manual()?,
            Commands => self.command_finder(),
        }
        Ok(())
    }
}
