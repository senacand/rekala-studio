// SPDX-License-Identifier: MPL-2.0
//! Compose menu entries for both the header and the command finder.
use super::*;

impl App {
    pub(in crate::desktop) fn list(&self, heading: Heading) -> Vec<Entry> {
        let mut rows = match heading {
            Heading::File => self.file_entries(),
            Heading::Edit => self.edit_entries(),
            Heading::Add => self.flat_add_entries(),
            Heading::Timeline => self.timeline_entries(),
            Heading::View => self.view_entries(),
            Heading::Help => self.help_entries(),
        };
        for row in &mut rows {
            self.describe(heading, row);
        }
        rows
    }
    fn file_entries(&self) -> Vec<Entry> {
        use Action::*;
        let mut rows = vec![];
        let mut add = |icon, title: &str, action| rows.push(Entry::new(icon, title, action));

        add(Icon::NewFile, "New project…", New);
        add(Icon::Open, "Open project…", Open);
        add(Icon::Save, "Save", Save);
        if self.recovery.has_previous() {
            add(Icon::Undo, "Recover unsaved edits…", RecoverEdits);
        }
        add(Icon::CloseFile, "Close project", Close);
        add(Icon::Import, "Import media…", Import);
        if self.e.project.assets.iter().any(|a| media::recoverable(a)) {
            add(Icon::Link, "Media issues…", RelinkMissing);
        }
        if self.e.project.assets.iter().any(|a| media::links::external(a)) {
            add(Icon::Copy, "Collect linked videos…", CollectVideos);
        }
        add(Icon::Import, "Import package…", ImportPackage);
        add(Icon::NewScene, "Import scenes…", ImportComposition);
        add(Icon::Type, "Import subtitles…", ImportCaptions);
        add(Icon::Music, "Add audio…", AudioMenu);
        add(Icon::Volume, "Audio transitions", AudioTransitions);
        add(Icon::Sliders, "Project settings…", InspectProject);
        if self
            .e
            .project
            .assets
            .iter()
            .any(|a| rekala_studio::extensions::scripted(a))
        {
            add(Icon::Script, "Review Python scripts…", ReviewScripts);
        }
        if self.shaders.available
            && self
                .e
                .project
                .assets
                .iter()
                .any(|a| rekala_studio::media::formats::LOOK.matches(s(a, "path")))
        {
            add(Icon::Refresh, "Rebuild Rekala Looks", RebuildLooks);
        }
        add(Icon::Open, "Show project folder", OpenFolder);
        add(Icon::Sliders, "Preferences…", Prefs);
        add(Icon::Snapshot, "Save frame as PNG", Image);
        add(Icon::Export, "Export video…", Export);
        add(Icon::Export, "Export package…", ExportPackage(String::new()));
        add(Icon::Note, "Export captions…", SaveCaptions);

        rows
    }
    fn edit_entries(&self) -> Vec<Entry> {
        use Action::*;
        let f = &self.e.focus;
        let mut rows = vec![];
        let mut add = |icon, title: &str, action| rows.push(Entry::new(icon, title, action));

        add(Icon::Undo, "Undo", Undo);
        add(Icon::Redo, "Redo", Redo);
        if let Some((_, q)) = &self.e.proposal {
            let title = match s(&q.report, "proposalScope") {
                "set" => "Review Set proposal…",
                "scene" => "Review Scene proposal…",
                "draft" => "Review draft…",
                _ => "Review project proposal…",
            };
            add(Icon::Mcp, title, ReviewProposal);
        }
        let keys = !f.keys.is_empty();
        let current = self.e.current();
        if keys {
            add(Icon::Copy, "Copy keys", Copy);
            add(Icon::Trim, "Cut keys", Cut);
            add(Icon::Copy, "Duplicate keys", Duplicate);
        }
        if !self.e.clipboard.keys.is_empty() {
            add(Icon::Key, "Paste keys", Paste);
        }
        if !self.e.clipboard.layers.is_empty() {
            add(Icon::Copy, "Paste objects", Paste);
            add(Icon::Clock, "Paste at original time", PasteOriginal);
        }
        if !keys && let Some(l) = current {
            if l.kind != "output" && !l.effect() {
                add(Icon::Copy, "Copy", Copy);
                add(Icon::Trim, "Cut", Cut);
                add(Icon::Edit, "Rename…", EditName);
                add(Icon::Copy, "Duplicate", Duplicate);
            }
            add(Icon::More, "Selection actions", SelectionActions);
        }
        if keys || current.is_some_and(|l| l.kind != "output") {
            add(
                Icon::Trash,
                if keys { "Delete keys" } else { "Delete selection" },
                Delete,
            );
        }
        if !f.selected.is_empty() {
            add(Icon::FolderPlus, "Group in folder…", Group);
        }
        add(Icon::Search, "Find in timeline…", Find);
        add(Icon::Search, "Find media…", FindMedia);
        add(Icon::Search, "Find scenes and commands…", Commands);

        rows
    }
    fn timeline_entries(&self) -> Vec<Entry> {
        use Action::*;
        let f = &self.e.focus;
        let mut rows = vec![];
        let mut add = |icon, title: &str, action| rows.push(Entry::new(icon, title, action));

        use crate::desktop::timing::Command as Time;
        let set = self.e.active().is_some_and(|sc| sc.is_set);
        if !f.parents.is_empty() {
            add(Icon::Back, if set { "Back" } else { "Back to parent" }, Back);
        }
        let selected = self.e.current();
        if let Some(l) = selected {
            if l.kind == "set" {
                add(Icon::World, "Edit Set", Enter);
            }
            if l.kind == "scene" {
                add(Icon::Layers, "Open scene", Enter);
            }
        }
        add(
            if self.tracks.scissors {
                Icon::Check
            } else {
                Icon::Split
            },
            "Scissors",
            Scissors,
        );
        if selected.is_some_and(|l| l.has_clip() && !l.locked) {
            rows.extend(playhead::playhead_entries(
                self.playhead_edits(),
                f.selected.len() > 1,
            ));
        }
        let mut add = |icon, title: &str, action| rows.push(Entry::new(icon, title, action));
        if !set {
            add(Icon::Split, "Split all clips at playhead", Timing(Time::SplitAll));
        }
        if self
            .e
            .active()
            .is_some_and(|sc| sc.layers.iter().filter(|l| l.picture_clip()).nth(1).is_some())
        {
            add(Icon::Clips, "Close gaps between clips", Timing(Time::CloseGaps));
        }
        add(
            if set { Icon::World } else { Icon::Clips },
            if set { "Set settings" } else { "Scene settings" },
            SceneOptions,
        );
        if !set {
            add(
                if self.preview.warm { Icon::Stop } else { Icon::Play },
                if self.preview.warm {
                    "Stop pre-render"
                } else {
                    "Pre-render from playhead"
                },
                PreRender,
            );
        }
        add(Icon::Clock, "Go to time…", Timing(Time::Jump));
        add(
            if f.looping { Icon::Check } else { Icon::Loop },
            "Loop playback",
            Timing(Time::Loop),
        );
        add(
            if self.tracks.snap {
                Icon::Check
            } else {
                Icon::Magnet
            },
            "Snapping",
            Timing(Time::Snap),
        );
        add(Icon::In, "Mark in", Range(true));
        add(Icon::Out, "Mark out", Range(false));
        add(Icon::Reset, "Clear in and out", ResetRange);
        add(Icon::Music, "Beat markers…", Timing(Time::Beats));
        add(Icon::Pin, "Pin this frame", Marker(NoteAction::Pin));
        add(Icon::Note, "Review pins…", Timing(Time::Notes));
        for mode in [PropertyView::Animated, PropertyView::Modified] {
            let title = mode.title();
            let on = self.tracks.mode == mode;
            add(
                if on { Icon::Check } else { Icon::Key },
                title,
                Timing(Time::ToggleProperties(mode)),
            );
        }
        add(Icon::FitTime, "Fit timeline", Timing(Time::Fit));
        add(Icon::Sliders, "Timeline settings…", TimelineSettings);

        rows
    }
    fn view_entries(&self) -> Vec<Entry> {
        use Action::*;
        let f = &self.e.focus;
        let mut rows = vec![];
        let mut add = |icon, title: &str, action| rows.push(Entry::new(icon, title, action));

        add(
            if f.workspace == Workspace::World {
                Icon::Check
            } else {
                Icon::World
            },
            "3D scene",
            World,
        );
        let set = self.e.active().is_some_and(|sc| sc.is_set);
        if !set {
            add(
                if f.workspace == Workspace::Canvas {
                    Icon::Check
                } else {
                    Icon::Canvas
                },
                "2D canvas",
                Canvas,
            );
            add(
                if f.workspace.previewing() {
                    Icon::Check
                } else {
                    Icon::Shot
                },
                "Clean preview",
                Clean,
            );
        }
        add(Icon::Sliders, "Preview quality…", Quality);
        add(
            if self.e.live { Icon::Check } else { Icon::Sparkles },
            "Live preview",
            ToggleLive,
        );
        add(Icon::Refresh, "Reload preview", Reload);
        let camera = self
            .e
            .active()
            .is_some_and(|sc| sc.layers.iter().any(|r| r.kind == "camera"));
        if camera {
            add(Icon::Shot, "View from camera", CameraView);
        }
        if f.workspace == Workspace::World {
            add(Icon::Home, "Reset view", Home);
            if let Some(lamp) = self.e.current().filter(|l| l.light()) {
                add(
                    Icon::Aim,
                    if lamp.point_light(f.time) {
                        "Spot at…"
                    } else {
                        "Aim at…"
                    },
                    AimMenu,
                );
            } else if camera {
                add(Icon::Match, "Align camera to view", Align);
            }
            if !set {
                add(
                    if self.preview.canvas_plane {
                        Icon::Check
                    } else {
                        Icon::Plane
                    },
                    "Show 2D plane",
                    CanvasPlane,
                );
            }
            add(
                if self.preview.edit_grid {
                    Icon::Check
                } else {
                    Icon::Guides
                },
                "Ground grid",
                GroundGrid,
            );
        } else if !set {
            add(Icon::Fit, "Fit canvas", Home);
            add(
                if self.e.guides.is_empty() {
                    Icon::Guides
                } else {
                    Icon::Check
                },
                "Show guides",
                ToggleGuides,
            );
            add(Icon::Guides, "Choose guide…", GuideMenu);
        }
        add(
            if self.panels.maximized {
                Icon::Restore
            } else {
                Icon::Expand
            },
            if self.panels.maximized {
                "Restore panels"
            } else {
                "Maximize viewer"
            },
            Maximize,
        );
        add(Icon::Layers, "Object tree", Browse(crate::desktop::Tab::Layers));
        add(
            if self.panels.library {
                Icon::Check
            } else {
                Icon::Assets
            },
            "Library",
            ToggleLeft,
        );
        add(
            if self.panels.inspector {
                Icon::Check
            } else {
                Icon::Sliders
            },
            "Inspector",
            ToggleRight,
        );
        add(Icon::Restore, "Reset workspace layout", ResetLayout);
        add(Icon::Volume, "Preview volume…", PreviewVolume);
        add(
            if !self.e.theme_light {
                Icon::Check
            } else {
                Icon::Moon
            },
            "Dark theme",
            Theme(false),
        );
        add(
            if self.e.theme_light {
                Icon::Check
            } else {
                Icon::Sun
            },
            "Light theme",
            Theme(true),
        );

        rows
    }
    fn help_entries(&self) -> Vec<Entry> {
        use Action::*;
        let mut rows = vec![];
        let mut add = |icon, title: &str, action| rows.push(Entry::new(icon, title, action));

        if self.last_error.is_some() {
            add(Icon::Warn, "Last error…", LastError);
        }
        add(Icon::Help, "Documentation", Manual);
        if self.e.is_open() {
            add(Icon::NewScene, "Add Daybreak example", Daybreak);
        }
        add(Icon::Search, "Find scenes and commands…", Commands);
        add(Icon::Help, "Keyboard shortcuts…", Help);
        add(Icon::Mcp, "MCP settings…", Connect);
        #[cfg(windows)]
        add(Icon::Refresh, "Check for updates…", Updates);
        add(Icon::Info, "About Rekala Studio…", About);

        rows
    }
}
