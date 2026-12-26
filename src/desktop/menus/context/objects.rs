// SPDX-License-Identifier: MPL-2.0
//! Compose the selection menu in display order. Groups that depend on a
//! particular kind of layer live alongside that layer's tools.
use super::*;
use Action::*;

impl App {
    pub(super) fn object_entries(&self, l: &Layer) -> Vec<Entry> {
        let t = self.e.focus.time;
        let many = self.e.focus.selected.len() > 1;
        let camera = l.kind == "camera";
        let set = self.e.active().is_some_and(|s| s.is_set);
        if l.effect() {
            return effect_entries(l, t);
        }
        let mut rows = vec![];
        if !self.e.clipboard.layers.is_empty() {
            rows.push(Entry::new(Icon::Copy, "Paste objects", Paste));
        }
        if l.kind == "output" {
            output_entries(&mut rows, l, set, t);
            return rows;
        }
        if camera && !many {
            rows.push(Entry::new(Icon::Shot, "View from camera", CameraView));
        }
        if l.locked {
            rows.push(Entry::new(Icon::Unlocked, "Unlock", Lock));
            if l.kind != "audio" {
                rows.push(Entry::new(Icon::Match, "Frame selection", FrameSelection));
            }
            return rows;
        }

        if !many {
            self.source_choices(&mut rows, l)
        }
        if self.e.active().is_some_and(|s| {
            self.e.focus.selected.iter().all(|id| {
                s.layer(id)
                    .is_some_and(|r| r.world() && r.kind != "camera" && !r.effect())
            })
        }) {
            rows.push(Entry::new(
                Icon::World,
                "Create Set from selection…",
                Extract(true),
            ));
        }
        if !set {
            rows.push(Entry::new(
                Icon::Clips,
                "Create scene from selection…",
                Extract(false),
            ));
        }
        if many && let Some(link) = self.link_selected_entry() {
            rows.push(link);
        }

        let edits = self.playhead_edits();
        if !many {
            self.timing_choices(&mut rows, l, edits);
        }
        rows.extend(playhead_entries(edits, many).into_iter().filter(|r| r.enabled));
        self.edit_choices(&mut rows, l, many);
        self.layout_choices(&mut rows, l, many, set);
        let mut order = vec![
            Entry::new(Icon::Up, "Move up", LayerOrder(-1)),
            Entry::new(Icon::Down, "Move down", LayerOrder(1)),
            Entry::new(Icon::FolderPlus, "Group in folder", Group),
        ];
        if !l.folder.is_empty() {
            order.push(Entry::new(Icon::Open, "Remove from folder", Ungroup));
        }
        rows.push(nested(Icon::Layers, "Layer order", order));
        rows.push(Entry::new(
            Icon::Trash,
            if many { "Delete selection" } else { "Delete object" },
            Delete,
        ));
        rows
    }

    fn source_choices(&self, rows: &mut Vec<Entry>, l: &Layer) {
        let t = self.e.focus.time;
        if matches!(l.kind.as_str(), "scene" | "set") {
            rows.push(Entry::new(
                Icon::Enter,
                if l.kind == "set" { "Edit Set" } else { "Open scene" },
                Enter,
            ));
            rows.push(Entry::new(Icon::Copy, "Make independent", Independent));
        }
        if l.can_display() {
            let choices = self.screen_options(l);
            if !choices.is_empty() {
                rows.push(nested(Icon::Layers, "Scene texture", choices));
            }
        }
        if l.kind == "camera"
            && let Some(p) = l.prop("backgroundMode")
        {
            let mut choices = vec![];
            for (i, text) in ["Scene", "Transparent", "Solid"].iter().enumerate() {
                choices.push(Entry::new(
                    if p.at(t).round() == i as f64 {
                        Icon::Check
                    } else {
                        Icon::Layers
                    },
                    text,
                    SetNumber(l.id.clone(), "backgroundMode".into(), i as f64),
                ));
            }
            rows.push(nested(Icon::Layers, "Background", choices));
        }
    }

    fn timing_choices(&self, rows: &mut Vec<Entry>, l: &Layer, edits: PlayheadEdits) {
        let entries = self.clip_entries();
        let tools = entries.timing;
        let sound = entries.audio;
        if !tools.is_empty() {
            rows.push(nested(Icon::Clock, "Clip tools", tools));
        } else if l.kind != "audio" {
            let mut commands = vec![Entry::new(Icon::Clock, "Timing…", Object(Item::Timing)).info(
                "Time",
                format!("{} → {}    ·    {} frames", l.start, l.end() - 1, l.length),
            )];
            if !l.displays_scene()
                && self
                    .e
                    .active()
                    .is_some_and(|s| l.start != 0 || l.length != s.ticks)
            {
                commands.push(
                    Entry::new(Icon::Reset, "Use whole scene", Object(Item::Whole))
                        .help("Include future Scene extensions"),
                );
            }

            commands.extend(
                playhead_entries(edits, false)
                    .into_iter()
                    .filter(|r| r.enabled && matches!(r.action, Trim(_))),
            );
            rows.push(nested(Icon::Trim, "Layer timing", commands));
        }
        if !sound.is_empty() {
            rows.push(nested(Icon::Music, "Audio", sound));
        }
        if l.canvas() {
            rows.push(Entry::new(
                Icon::Transition,
                "Transitions…",
                Object(Item::Transitions),
            ));
        }
        if l.kind == "video" && l.canvas() && !l.world() {
            rows.push(Entry::new(Icon::Aim, "Track motion…", TrackVideo));
        }
    }

    fn edit_choices(&self, rows: &mut Vec<Entry>, l: &Layer, many: bool) {
        let t = self.e.focus.time;
        rows.push(Entry::new(Icon::Copy, "Copy", Copy));
        rows.push(Entry::new(Icon::Trim, "Cut", Cut));
        if !many {
            rows.push(Entry::new(Icon::Edit, "Rename", EditName));
        }
        rows.push(Entry::new(Icon::Copy, "Duplicate", Duplicate));
        if !many
            && l.kind == "model"
            && l.prop("j0rx").is_some()
            && self.e.focus.workspace == Workspace::World
        {
            rows.push(Entry::new(
                Icon::Puppet,
                if self.pose_index().is_some() {
                    "Return to whole model"
                } else {
                    "Pose bones"
                },
                Pose,
            ));
        }
        if l.kind != "audio" {
            rows.push(Entry::new(Icon::Match, "Frame selection", FrameSelection));
        }
        rows.push(Entry::new(Icon::Locked, "Lock", Lock));
        if l.prop(l.visibility()).is_some() {
            rows.push(
                Entry::new(
                    Icon::Shot,
                    if l.v(l.visibility(), t, 1.) > 0.5 {
                        "Hide"
                    } else {
                        "Show"
                    },
                    ToggleVisibility,
                )
                .help("Toggle at playhead"),
            );
        }
        if !many && !l.asset.is_empty() {
            rows.push(Entry::new(Icon::Assets, "Show in library", Object(Item::Library)));
            rows.push(Entry::new(Icon::Open, "Show in folder", Reveal));
        }
        if !many && l.kind == "text" {
            rows.push(Entry::new(Icon::Edit, "Edit text…", ChangeText));
            rows.push(Entry::new(Icon::Type, "Font family…", Object(Item::Family)));
            rows.push(nested(Icon::Music, "Word timing", self.word_entries(l)));
        }
        if l.kind == "camera" && !many {
            rows.push(Entry::new(Icon::Feed, "Add feed", AddFeed(l.id.clone())));
        }
    }

    fn layout_choices(&self, rows: &mut Vec<Entry>, l: &Layer, many: bool, set: bool) {
        let camera = l.kind == "camera";
        let t = self.e.focus.time;
        if l.canvas() {
            rows.push(Entry::new(Icon::Layout, "Arrange…", Arrange("menu")));
            if !many && l.kind == "text" {
                rows.push(Entry::new(Icon::Circle, "Style…", Object(Item::Style)));
            }
            if !camera {
                rows.push(Entry::new(Icon::Key, "Motion…", Object(Item::Motion)));
            }
            if !many {
                if l.pin_target() {
                    rows.push(Entry::new(Icon::Puppet, "Puppet pins", Puppet("toggle")));
                }
                let bounds = if camera {
                    ["outClipLeft", "outClipTop", "outClipRight", "outClipBottom"]
                } else {
                    ["clipLeft", "clipTop", "clipRight", "clipBottom"]
                };
                if bounds.iter().all(|k| l.prop(k).is_some()) {
                    rows.push(Entry::new(Icon::Crop, "Crop", Crop));
                    if bounds
                        .iter()
                        .zip([0., 0., 1., 1.])
                        .any(|(k, x)| l.v(k, t, x) != x)
                    {
                        rows.push(Entry::new(Icon::Reset, "Reset crop", Arrange("uncrop")));
                    }
                }
                if !camera && l.prop("afterLayer").is_some() {
                    rows.push(Entry::new(Icon::Canvas, "Place behind…", Object(Item::Behind)));
                }
            }
        }
        if !many && l.surface_crop() {
            rows.push(Entry::new(Icon::Crop, "Crop source…", Crop));
            rows.push(Entry::new(Icon::Reset, "Reset crop", Arrange("uncrop")));
        }
        if !many && l.world() && l.pin_target() {
            rows.push(Entry::new(Icon::Puppet, "Puppet pins", Puppet("toggle")));
        }
        if !many && !set && l.can_place() {
            rows.push(Entry::new(
                if l.world() { Icon::Canvas } else { Icon::Plane },
                if l.world() {
                    "Move to 2D canvas"
                } else {
                    "Place in 3D"
                },
                SetPlacement(!l.world()),
            ));
        }
        if l.receives_fx() && !many {
            rows.push(Entry::new(Icon::Sparkles, "Add effect", Effects));
        }
    }
    pub(in crate::desktop) fn screen_options(&self, l: &Layer) -> Vec<Entry> {
        let mut rows = vec![];
        let p = &self.e.project;
        let omit = p.ancestors(&self.e.focus.source);
        if l.displays_scene() {
            if let Some(child) = p.source(&l.source) {
                rows.push(Entry::new(
                    Icon::Layers,
                    &format!("Open {}", child.name),
                    Action::Enter,
                ));
            }
            rows.push(
                Entry::new(
                    Icon::Unlink,
                    "Remove scene texture",
                    Action::SceneTexture(l.id.clone(), None),
                )
                .help("Restore the original material and duration"),
            );
        }
        for scene in p
            .sources
            .iter()
            .filter(|src| !src.is_set && !omit.contains(src.id.as_str()))
        {
            let [w, h] = scene.dimensions(p);
            rows.push(
                Entry::new(
                    if l.source == scene.id {
                        Icon::Check
                    } else {
                        Icon::Layers
                    },
                    &scene.name,
                    Action::SceneTexture(l.id.clone(), Some(scene.id.clone())),
                )
                .info("Source", format!("{w} × {h}   ·   {}", timecode(scene.ticks))),
            );
        }
        rows
    }
    fn word_entries(&self, l: &Layer) -> Vec<Entry> {
        let now = self.e.focus.time;
        let count = l.word_count();
        let mut options = Vec::new();
        let available = self.e.active().map_or(0, |s| {
            s.beats()
                .ticks
                .into_iter()
                .filter(|&t| t >= now && t < l.end())
                .take(count)
                .count()
        });
        let valid =
            now >= l.start && now < l.end() - 1 && count > 0 && count <= (l.end() - now).max(0) as usize;
        for (code, name) in [
            ("wordKaraoke", "Karaoke"),
            ("wordFocus", "Current word"),
            ("wordReveal", "Reveal words"),
        ] {
            for beats in [false, true] {
                let (title, hint) = if beats {
                    (
                        format!("{name} on beats"),
                        format!("{available} of {count} markers available"),
                    )
                } else {
                    (
                        format!("{name} evenly"),
                        format!("{count} stops from the playhead"),
                    )
                };
                let mut row = Entry::new(
                    if beats { Icon::Music } else { Icon::Key },
                    &title,
                    Action::Object(Item::Words(code, beats)),
                )
                .help(&hint);
                row.enabled = valid && (!beats || available == count);
                options.push(row)
            }
        }
        options.push(Entry::new(
            Icon::Music,
            "Open beat markers…",
            Action::Timing(Time::Beats),
        ));
        options
    }
}

fn output_entries(rows: &mut Vec<Entry>, l: &Layer, set: bool, t: i32) {
    rows.push(Entry::new(
        Icon::Sliders,
        if set { "Set settings" } else { "Scene settings" },
        SceneOptions,
    ));
    if !set
        && !l.locked
        && let Some(p) = l.prop("backgroundAlpha").filter(|p| !p.track.locked)
    {
        let clear = p.at(t) <= 0.;
        rows.push(Entry::new(
            Icon::Layers,
            if clear {
                "Use opaque background"
            } else {
                "Make background transparent"
            },
            SetNumber(
                l.id.clone(),
                "backgroundAlpha".into(),
                if clear { 1. } else { 0. },
            ),
        ));
    }
    rows.push(Entry::new(Icon::Plus, "Add object", AddMenu("all")));
    if !set {
        rows.push(Entry::new(Icon::Sparkles, "Add effect", Effects));
    }
}
fn effect_entries(l: &Layer, t: i32) -> Vec<Entry> {
    if l.locked {
        return vec![Entry::new(Icon::Unlocked, "Unlock", Lock)];
    }
    vec![
        Entry::new(
            Icon::Sparkles,
            if l.v("enabled", t, 1.) > 0.5 {
                "Bypass"
            } else {
                "Enable"
            },
            ToggleVisibility,
        ),
        Entry::new(Icon::Trash, "Remove effect", RemoveFx(l.id.clone())),
    ]
}
