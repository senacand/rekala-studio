// SPDX-License-Identifier: MPL-2.0
//! Action metadata shared by the main menu, Add picker and command finder.
use super::*;

impl Entry {
    pub(in crate::desktop) fn info(mut self, group: &'static str, hint: impl Into<String>) -> Self {
        self.group = group;
        self.detail = hint.into();
        self
    }
    pub(super) fn hint(&self) -> &str {
        if !self.detail.is_empty() {
            &self.detail
        } else {
            &self.name
        }
    }
}
fn library_names(p: &Project) -> HashMap<String, String> {
    let folders = p.collections("");
    let by_id: HashMap<_, _> = folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut names = HashMap::new();
    for folder in folders
        .iter()
        .filter(|f| matches!(f.area.as_str(), "scenes" | "sets"))
    {
        let mut chain = vec![folder.name.as_str()];
        let mut parent = folder.parent.as_str();
        while let Some(next) = by_id.get(parent) {
            if chain.len() >= 32 {
                break;
            }
            chain.push(&next.name);
            parent = &next.parent;
        }
        chain.reverse();
        let name = chain.join(" / ");
        for key in &folder.members {
            names.insert(key.clone(), name.clone());
        }
    }
    names
}

fn scene_entries(p: &Project) -> Vec<Entry> {
    if rekala_studio::documents::pristine(p) {
        return vec![];
    }
    let folders = library_names(p);
    let folder = |id: &str| folders.get(id).map_or("", String::as_str);
    let mut standalone = HashSet::new();
    let mut rows = vec![];
    for link in p.navigable_scenes() {
        let sc = link.scene;
        let view = link.scope;
        let (icon, description, act) = if view.layers.is_empty() {
            standalone.insert(sc.id.as_str());
            let label = if p.source("main").is_some_and(|s| s.id == sc.id) {
                "Main scene"
            } else {
                "Open on its own"
            };
            let hint = if folder(&sc.id).is_empty() {
                label.into()
            } else {
                format!("{label}   ·   {}", folder(&sc.id))
            };
            (Icon::Layers, hint, Action::OpenSource(sc.id.clone()))
        } else {
            (
                Icon::Clips,
                format!("{}   ·   {}", timecode(view.first), link.parents),
                Action::OpenPlacement(view.path),
            )
        };
        let mut entry = Entry::new(icon, &sc.name, act).info("Scene", description);
        entry.keywords = format!(
            "open scene {} {} {} {}",
            link.label,
            folder(&sc.id),
            entry.detail,
            if view.layers.is_empty() {
                ""
            } else {
                "parent audio"
            }
        )
        .to_lowercase();
        rows.push(entry);
    }
    for sc in p.sources.iter().filter(|s| !standalone.contains(s.id.as_str())) {
        let (icon, kind, hint) = if sc.is_set {
            (Icon::World, "Set", "Edit 3D Set")
        } else {
            (Icon::Layers, "Scene", "Open on its own")
        };
        let mut entry = Entry::new(icon, &sc.name, Action::OpenSource(sc.id.clone())).info(kind, hint);
        entry.keywords = format!("open {kind} {} {hint}", folder(&sc.id)).to_lowercase();
        rows.push(entry);
    }
    rows
}

impl App {
    /// Settings and the folder also appear in File. The command finder
    /// includes the remaining project commands without duplicates.
    pub(super) fn project_entries(&self) -> Vec<Entry> {
        let mut rows = vec![
            Entry::new(Icon::Sliders, "Project settings…", Action::Settings),
            Entry::new(Icon::Music, "Music guide…", Action::MusicGuide),
            Entry::new(Icon::Info, "Show project in Inspector", Action::InspectProject),
            Entry::new(Icon::Open, "Show project folder", Action::OpenFolder),
        ];
        for row in &mut rows {
            self.describe(Heading::File, row);
        }
        rows
    }
    pub(super) fn describe(&self, heading: Heading, row: &mut Entry) {
        use super::super::timing::Command as Time;
        use Action::*;
        let set = self.e.active().is_some_and(|sc| sc.is_set);
        let picked = !self.e.focus.primary().is_empty();
        let (group, description, enabled) = match &row.action {
            New => ("File", "Create a project folder", true),
            Open => ("File", "Open a Rekala Studio project", true),
            Save => (
                "File",
                if self.e.dirty() {
                    "Save changes to disk"
                } else {
                    "Project is up to date"
                },
                true,
            ),
            Close => ("File", "Return to Start and keep Rekala Studio open", true),
            Import => ("Media", "Images, video, audio, fonts and models", true),
            CollectVideos => ("Media", "Copy linked videos into the project folder", true),
            RelinkMissing => ("Media", "Relink missing files and review replacements", true),
            ImportPackage => ("Media", "Bring Scenes, Sets and assets into this project", true),
            ImportComposition => ("Media", "Append an editable .rekalascene file", true),
            ImportCaptions => ("Media", "SRT, WebVTT or timed LRC as text layers", !set),
            AudioMenu => ("Media", "Place music or sound at the playhead", !set),
            AudioTransitions => ("Media", "Fades and crossfades", !set),
            Settings => ("Project", "Aspect ratio, resolution and frame rate", true),
            InspectProject => ("Project", "View project details alongside the viewer", true),
            MusicGuide => ("Project", "Choose the audio to hear while editing scenes", true),
            OpenFolder => ("Project", "Open the project folder", true),
            ReviewScripts => ("Project", "Manage Python access for this session", true),
            RebuildLooks => ("Project", "Prepare project shaders again", true),
            Prefs => (
                "Application",
                "Acceleration, number drags, appearance and MCP indicator",
                true,
            ),
            Image => (
                "Output",
                "Full resolution at the playhead",
                !set && !self.at_overview(),
            ),
            Export => (
                "Output",
                "Choose a scene, range and encoding",
                !self.at_overview() && self.e.project.sources.iter().any(|v| !v.is_set),
            ),
            ExportPackage(_) => (
                "Output",
                "Share editable sources and media in a .rekalapackage",
                true,
            ),
            SaveCaptions => ("Output", "SRT, WebVTT or timed LRC", !set),
            Undo => ("History", "Undo the last change", self.e.can_undo()),
            Redo => ("History", "Restore the last change", self.e.can_redo()),
            Cut | Copy | Duplicate | Paste if row.name.ends_with(" keys") => {
                ("Keys", "Keep timing relative to the first key", true)
            }
            Delete => (
                "Remove",
                "Remove selection",
                picked || !self.e.focus.keys.is_empty(),
            ),
            Cut | Copy | Duplicate | Lock | EditName | SelectionActions => ("Layer", "", picked),
            Paste | PasteOriginal => ("Layer", "Paste into this scene", true),
            Find => ("Organize", "Filter objects and properties", true),
            FindMedia => ("Find", "Search the project library", true),
            Commands if heading == Heading::Edit => ("Find", "Open a scene or run a command", true),
            PreviewVolume => ("Audio", "Listening only", true),
            Daybreak => (
                "Learn",
                "Add a six-second animation made from editable layers",
                true,
            ),
            LastError => ("Help", "Show the most recent error in this session", true),
            Group | Ungroup => ("Organize", "Keep objects together in the timeline", picked),
            AppendScene => (
                "Scene",
                "Add a linked clip after the last scene or video",
                !self.at_overview() && self.e.scene().is_ok_and(|sc| !sc.is_set),
            ),
            NewSource(true) => ("3D", "A reusable environment with a looping timeline", true),
            NewSource(false) | IndependentScene => ("Scene", "Open a separate timeline", true),
            Add(kind) => super::add::details(*kind, self.e.active()),
            Back | Enter | SceneOptions => (
                if set { "Set" } else { "Scene" },
                "Open the scene or change its settings",
                true,
            ),
            Scissors => ("Edit", "Click the clip at the point to cut", true),
            Split => ("Edit", "Cut selected layers at the playhead", picked),
            Trim(Edge::Left) => ("Edit", "Keep the current frame and everything after", picked),
            Trim(Edge::Right) => ("Edit", "Keep through the current frame", picked),
            Timing(Time::SplitAll) => (
                "Edit",
                "Unlocked 2D, video and audio clips",
                !set && self
                    .e
                    .active()
                    .is_some_and(|sc| !sc.split_candidates(self.e.focus.time).is_empty()),
            ),
            Timing(Time::CloseGaps) => (
                "Edit",
                "Arrange non-overlapping video and scene clips in time order",
                !set,
            ),
            PreRender => ("Playback", "Cache frames from the playhead", true),
            Timing(Time::Jump) => ("Playback", "Enter a time or frame number", true),
            Timing(Time::Loop) => ("Playback", "Repeat the playback range", true),
            Timing(Time::Snap) => ("Playback", "Hold Alt to bypass", true),
            Range(true) => ("Range", "Start the playback range here", true),
            Range(false) => ("Range", "End the playback range here", true),
            ResetRange => ("Range", "Restore full duration", true),
            Timing(Time::Beats) => ("Timing", "Find and adjust beat markers", true),
            Marker(NoteAction::Pin) => ("Review", "Mark this frame immediately", true),
            Marker(NoteAction::Add) => ("Review", "Add a note at the playhead", true),
            Timing(Time::Notes) => ("Review", "Go to or resolve a note", true),
            Timing(Time::Properties(_) | Time::ToggleProperties(_)) => {
                ("View", "Filter timeline properties", true)
            }
            Timing(Time::Fit) => ("View", "Show the entire sequence", true),
            TimelineSettings => ("View", "Navigation, zoom and scrolling", true),
            ToggleKey | Curves | RemoveKeys => ("Keys", "", true),
            World => ("Viewer", "Edit the world and cameras", true),
            Canvas => ("Viewer", "Edit the final composition", !set),
            Clean => ("Viewer", "Toggle handles and guides", !set),
            Quality | SetQuality(_) => ("Viewer", "Set the preview resolution", true),
            MediaSettings => ("Viewer", "Configure video decoding and the preview cache", true),
            ToggleLive => ("Viewer", "Toggle live rendering", true),
            Reload => ("Viewer", "Refresh media, effects and project scripts", true),
            CameraView => ("3D", "Move the editor to the shot camera", !set),
            AimMenu => {
                let can_aim = self.e.current().is_some_and(|lamp| {
                    lamp.light()
                        && !lamp.locked
                        && self.e.active().is_some_and(|sc| {
                            sc.layers
                                .iter()
                                .any(|l| l.aim_target_for(&lamp.id, self.e.focus.time))
                        })
                });
                ("3D", "Aim the selected light at a 3D object", can_aim)
            }
            Align => ("3D", "Update the shot camera from the editor", !set),
            CanvasPlane => ("3D", "Display canvas layers in 3D", !set),
            GroundGrid => ("3D", "Show the ground grid", true),
            Home if self.e.focus.workspace == Workspace::World => ("3D", "Return to the initial view", true),
            Home => ("Canvas", "Reset zoom and pan", true),
            Maximize => ("Layout", "Focus on the viewer", true),
            Browse(Tab::Layers) => ("Layout", "Find and organize objects in this scene", true),
            ToggleLeft => ("Layout", "Show or hide the project library", true),
            ToggleRight => ("Layout", "Show or hide the inspector", true),
            ResetLayout => ("Layout", "Restore the default panel sizes", true),
            Theme(_) => ("Appearance", "Use this theme on this computer", true),
            ToggleGuides => ("Canvas", "Show composition guides", !set),
            GuideMenu => ("Canvas", "Composition grids and social safe areas", !set),
            Manual => ("Help", "Open rekala.app/docs in your browser", true),
            Commands => ("Help", "Open a scene or run a command", true),
            Help => ("Help", "Search by action or key", true),
            Connect => ("Connect", "Manage the local MCP connection", self.e.is_open()),
            #[cfg(windows)]
            Updates => ("Updates", "Check for a stable Windows release", true),
            About => ("About", "Version and third-party notices", true),
            _ => (heading.title(), "", true),
        };
        row.group = group;
        row.detail = description.into();
        row.enabled &= enabled && (self.e.is_open() || row.action.without_project());
    }
    pub(super) fn add_heading(&self) -> Vec<Entry> {
        use Action::*;
        let new_set = Entry::new(Icon::World, "New 3D Set…", NewSource(true))
            .info("3D", "A reusable environment with a looping timeline");
        if self.at_overview() {
            return vec![
                Entry::new(Icon::NewScene, "New scene…", NewSource(false))
                    .info("Scene", "Start an empty timeline"),
                new_set,
            ];
        }
        let mut rows = vec![
            new_set,
            Entry::new(Icon::NewScene, "New scene…", NewSource(false))
                .info("Scene", "Open a separate timeline"),
        ];
        let mut groups = HashSet::new();
        for item in self.add_entries("all") {
            match item.group {
                "Asset" => {}
                "2D" | "3D" if groups.insert(item.group) => {
                    let (icon, label) = if item.group == "2D" {
                        (Icon::Canvas, "2D layer")
                    } else {
                        (Icon::World, "3D object")
                    };
                    rows.push(Entry::new(icon, label, AddMenu(item.group)).info(
                        "Create",
                        format!(
                            "Add to {}",
                            self.e.active().map_or("Scene", |sc| sc.name.as_str())
                        ),
                    ));
                }
                "2D" | "3D" => {}
                _ => rows.push(item),
            }
        }
        rows.push(
            Entry::new(Icon::Plus, "All objects…", AddMenu("all"))
                .info("Other", "Search all types and project assets"),
        );
        rows
    }
    pub(in crate::desktop) fn command_finder(&mut self) {
        let mut rows = scene_entries(&self.e.project);
        for &heading in Heading::ALL {
            rows.extend(
                self.list(heading)
                    .into_iter()
                    .filter(|row| row.enabled && !matches!(row.action, Action::Commands)),
            );
        }
        if self.e.is_open() {
            use Action::*;
            rows.extend(
                self.project_entries()
                    .into_iter()
                    .filter(|row| row.enabled && !matches!(row.action, Settings | OpenFolder)),
            );
            for (icon, name, act) in [
                (Icon::Clock, "Scene duration…", Duration),
                (Icon::FitTime, "Fit to content", Fit),
                (Icon::Play, "Play or pause", Play),
                (Icon::Key, "Toggle keyframe", ToggleKey),
                (Icon::Sliders, "Keyframe easing…", Curves),
                (Icon::Trash, "Remove all keyframes", RemoveKeys),
                (
                    Icon::Key,
                    "Toggle beat at playhead",
                    Timing(super::super::timing::Command::ToggleBeat),
                ),
                (Icon::Check, "Select all", SelectAll),
                (Icon::Locked, "Lock or unlock", Lock),
                (Icon::Open, "Remove from folder", Ungroup),
                (Icon::Volume, "Media settings…", MediaSettings),
                (Icon::Filter, "Filter timeline…", Filters),
            ] {
                let mut item = Entry::new(icon, name, act);
                self.describe(Heading::Timeline, &mut item);
                if item.enabled {
                    rows.push(item);
                }
            }
        }
        if self.e.current().is_some_and(|l| l.beat_effect() && !l.locked)
            && let Some(sc) = self.e.active()
        {
            rows.extend(
                self.beat_actions(sc)
                    .into_iter()
                    .filter(|v| !matches!(v.action, Action::Timing(super::super::timing::Command::Beats))),
            );
        }
        let clip = self.clip_entries();
        rows.extend(clip.timing);
        for entry in clip.audio {
            if let Action::More(_, options) = &entry.action {
                rows.extend(options.iter().cloned());
            }
            rows.push(entry);
        }
        if self.e.is_open() && !self.at_overview() {
            rows.push(
                Entry::new(Icon::Plus, "All objects…", Action::AddMenu("all"))
                    .info("Add", "Search objects, effects and assets"),
            );
        }
        rows.push(
            Entry::new(Icon::Close, "Exit", Action::Exit)
                .badge("Alt + F4")
                .info("File", "Close Rekala Studio"),
        );
        self.show_menu("Find scenes and commands", Pos2::ZERO, rows);
        if let Some(m) = &mut self.menu {
            m.presentation = Presentation::Commands;
        }
    }
    pub(in crate::desktop) fn audio_chooser(&mut self, origin: Pos2) {
        let mut rows = vec![
            Entry::new(Icon::Import, "Import audio…", Action::PlaceAudio)
                .info("Audio", "Place a new clip at the playhead"),
        ];
        for a in self.e.project.assets.iter().filter(|a| s(a, "kind") == "audio") {
            rows.push(
                Entry::new(
                    Icon::Music,
                    s(a, "name"),
                    Action::Asset(s(a, "id").into(), AssetAction::Place),
                )
                .info("Audio", timecode(int(a, "frames", 0))),
            );
        }
        rows.push(
            Entry::new(Icon::Volume, "Audio transitions", Action::AudioTransitions)
                .info("Audio", "Fades and crossfades"),
        );
        self.show_menu("Add audio", origin, rows);
        if let Some(m) = &mut self.menu {
            m.presentation = Presentation::Picker;
        }
    }
    pub(in crate::desktop) fn import_sound(&mut self, file: PathBuf) -> Result<()> {
        ensure!(
            !self.connection.session.packages.active(),
            "Wait for the package transfer to finish"
        );
        let ticket = self.connection.session.imports.start(&self.e, vec![file])?;
        self.browser.place_sound = Some((ticket, self.e.focus.source.clone(), self.e.focus.time));
        Ok(())
    }
}
