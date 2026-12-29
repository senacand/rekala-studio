// SPDX-License-Identifier: MPL-2.0
//! Add and the command finder use the same typed layer choices. Keep the
//! reference and asset pickers separate from objects we can create directly.
use super::*;
use kinds::{Family, Kind};

const DRAW: &[Kind] = &[kinds::TEXT, kinds::SOLID, kinds::ELLIPSE];
const LIGHTS: &[Kind] = &[kinds::DIRECTIONAL, kinds::POINT, kinds::SPOT];
const MESHES: &[Kind] = &[
    kinds::CUBE,
    kinds::SPHERE,
    kinds::CYLINDER,
    kinds::PLANE,
    kinds::FLOOR,
];

fn section(kind: Kind, set: bool) -> &'static str {
    match kind.family {
        Family::Artwork | Family::CameraFeed | Family::Video if !set => "2D",
        Family::Audio => "Audio",
        _ => "3D",
    }
}
fn description(kind: Kind) -> &'static str {
    match kind {
        kinds::TEXT => "Title or lyrics",
        kinds::SOLID => "Solid background or rectangle",
        kinds::ELLIPSE => "Circle or oval",
        kinds::CAMERA => "Frame a shot",
        kinds::FEED => "Show an existing camera again",
        kinds::DIRECTIONAL => "Light the whole scene",
        kinds::POINT => "Local color and falloff",
        kinds::SPOT => "Aim a cone of light with adjustable falloff",
        kinds::PLANE => "Flat surface with no thickness or texture",
        kinds::FLOOR => "A solid floor with thickness",
        _ => "Primitive mesh",
    }
}

pub(super) fn details(kind: Kind, sc: Option<&Source>) -> (&'static str, &'static str, bool) {
    let set = sc.is_some_and(|s| s.is_set);
    let allow = (!set || kind.can_place_in_set())
        && (kind != kinds::FEED
            || sc.is_some_and(|source| source.layers.iter().any(|l| l.kind == kinds::CAMERA.id)));
    let hint = if set && kind.family == Family::Artwork {
        "Place on a 3D plane"
    } else {
        description(kind)
    };
    (section(kind, set), hint, allow)
}

fn direct_choices(set: bool) -> impl Iterator<Item = Kind> {
    DRAW.iter()
        .copied()
        .chain([kinds::CAMERA, kinds::FEED])
        .chain(MESHES.iter().copied())
        .chain(LIGHTS.iter().copied())
        .filter(move |kind| !set || kind.can_place_in_set())
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::desktop) enum AssetPicker {
    Set,
    Model,
    Video,
    Image,
    ImagePlane,
}

struct Choices<'a> {
    group: &'a str,
    set: bool,
    rows: Vec<Entry>,
}
impl Choices<'_> {
    fn offer(&mut self, section: &'static str, icon: Icon, title: &str, note: &str, action: Action) {
        let plane = self.set && section == "2D";
        let section = if plane { "3D" } else { section };
        if self.group == "all" || self.group == section {
            let hint = if plane {
                format!("3D plane · {note}")
            } else {
                note.to_owned()
            };
            self.rows
                .push(Entry::new(icon, title, action).info(section, hint));
        }
    }
    fn add(&mut self, kind: Kind, action: Action, note: &str) {
        if !self.set || kind.can_place_in_set() {
            self.offer(
                section(kind, false),
                kind_symbol(kind.id),
                kind.title,
                note,
                action,
            );
        }
    }
}

impl App {
    pub(super) fn flat_add_entries(&self) -> Vec<Entry> {
        use Action::*;
        let mut rows = vec![
            Entry::new(Icon::NewScene, "New Scene…", NewSource(false)),
            Entry::new(Icon::World, "New Set…", NewSource(true)),
        ];
        let set = self.e.active().is_some_and(|sc| sc.is_set);
        for kind in direct_choices(set) {
            rows.push(Entry::new(kind_symbol(kind.id), kind.title, Add(kind)));
        }
        rows.extend([
            Entry::new(Icon::Assets, "Media…", Import),
            Entry::new(Icon::Sparkles, "Effects and transitions", Effects),
            Entry::new(Icon::Script, "Scripted Object…", Browse(Tab::Scripts)),
        ]);
        rows
    }

    pub(super) fn add_entries(&self, group: &str) -> Vec<Entry> {
        use Action::*;
        let all = group == "all";
        let set = self.e.active().is_some_and(|sc| sc.is_set);
        let mut choices = Choices {
            group,
            set,
            rows: vec![],
        };
        choices.add(
            kinds::SET,
            AddAssetKind(AssetPicker::Set),
            "Place a linked collection of objects and lights",
        );
        choices.add(kinds::CAMERA, Add(kinds::CAMERA), description(kinds::CAMERA));
        choices.add(kinds::MODEL, AddAssetKind(AssetPicker::Model), "FBX, GLB or VRM");
        choices.offer(
            "Library",
            Icon::Assets,
            "Studio packs",
            "3D props, text styles, looks and cuts",
            ShowPacks,
        );
        choices.add(kinds::TEXT, Add(kinds::TEXT), description(kinds::TEXT));
        choices.add(kinds::AUDIO, AudioMenu, "Music, voice or sound effect");
        choices.add(
            kinds::VIDEO,
            AddAssetKind(AssetPicker::Video),
            "MP4, MOV, WebM, GIF and more",
        );
        choices.add(
            kinds::IMAGE,
            AddAssetKind(AssetPicker::Image),
            "PNG, JPEG or WebP",
        );
        for &kind in DRAW.iter().filter(|&&k| k != kinds::TEXT) {
            choices.add(kind, Add(kind), description(kind));
        }
        choices.offer(
            "3D",
            Icon::Plane,
            "Image plane",
            "Place an image in 3D",
            AddAssetKind(AssetPicker::ImagePlane),
        );
        for &kind in LIGHTS.iter().chain(MESHES) {
            choices.add(kind, Add(kind), description(kind));
        }
        choices.offer(
            "Script",
            Icon::Script,
            "Scripted Object",
            "Place or create a Python source",
            Browse(Tab::Scripts),
        );
        if !set {
            choices.offer(
                "Effect",
                Icon::Sparkles,
                "Add effect",
                "Browse the effect library",
                Effects,
            );
            if let Some(sc) = self.e.active() {
                for l in sc.layers.iter().filter(|l| l.kind == kinds::CAMERA.id) {
                    choices.offer(
                        "2D",
                        Icon::Feed,
                        kinds::FEED.title,
                        &l.name,
                        AddFeed(l.id.clone()),
                    );
                }
            }
        }
        if all {
            for a in &self.e.project.assets {
                let Some(kind) = kinds::find(s(a, "kind")) else {
                    continue;
                };
                if matches!(kind, kinds::VIDEO | kinds::IMAGE | kinds::MODEL | kinds::SCRIPT) {
                    choices.rows.push(
                        Entry::new(
                            kind_symbol(kind.id),
                            s(a, "name"),
                            Asset(s(a, "id").into(), AssetAction::Place),
                        )
                        .info("Asset", kind.title),
                    );
                }
            }
        }
        choices.rows
    }
    pub(in crate::desktop) fn add_chooser(&mut self, group: &str, origin: Pos2) {
        let all = group == "all";
        let items = self.add_entries(group);
        let title = if all {
            format!(
                "Add to {}",
                self.e.active().map_or("Scene", |sc| sc.name.as_str())
            )
        } else if group == "2D" {
            "2D layer".into()
        } else {
            "3D object".into()
        };
        self.show_menu(&title, origin, items);
        if all && let Some(m) = &mut self.menu {
            m.presentation = Presentation::Add;
        }
    }

    pub(in crate::desktop) fn asset_chooser(&mut self, picker: AssetPicker) {
        let (title, kind) = match picker {
            AssetPicker::Set => ("Place a Set", kinds::SET),
            AssetPicker::Model => ("Add a model", kinds::MODEL),
            AssetPicker::Video => ("Add a video", kinds::VIDEO),
            AssetPicker::ImagePlane => ("Add an image plane", kinds::IMAGE),
            AssetPicker::Image => ("Add an image", kinds::IMAGE),
        };
        let mut rows = vec![];
        if picker == AssetPicker::Set {
            for source in self
                .e
                .project
                .sources
                .iter()
                .filter(|s| s.is_set && s.id != self.e.focus.source)
            {
                rows.push(
                    Entry::new(Icon::World, &source.name, Action::PlaceSource(source.id.clone()))
                        .info("Set", timecode(source.ticks)),
                );
            }
            rows.push(
                Entry::new(Icon::NewScene, "New 3D Set…", Action::NewSource(true))
                    .info("Create", "Build a reusable 3D environment"),
            );
        } else {
            let icon = if picker == AssetPicker::ImagePlane {
                Icon::Plane
            } else {
                kind_symbol(kind.id)
            };
            for a in self.e.project.assets.iter().filter(|v| s(v, "kind") == kind.id) {
                let id = s(a, "id").to_string();
                let action = if picker == AssetPicker::ImagePlane {
                    Action::Asset(id, AssetAction::Plane)
                } else {
                    Action::Asset(id, AssetAction::Place)
                };
                rows.push(Entry::new(icon, s(a, "name"), action).info("Asset", media::links::file_label(a)));
            }
            rows.push(
                Entry::new(Icon::Import, "Import media…", Action::Import)
                    .info("Library", "Add files to this project"),
            );
        }
        self.show_menu(title, Pos2::ZERO, rows);
        if let Some(m) = &mut self.menu {
            m.presentation = Presentation::Picker;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quick_adds_use_real_layers_and_respect_set_placement() {
        let all = direct_choices(false).collect::<Vec<_>>();
        let set = direct_choices(true).collect::<Vec<_>>();
        for kind in &all {
            assert_eq!(kinds::find(kind.id), Some(*kind));
            assert_eq!(set.contains(kind), kind.can_place_in_set());
            assert_eq!(section(*kind, true), "3D");
        }
        assert_eq!(all.iter().map(|k| k.id).collect::<HashSet<_>>().len(), all.len());
        assert!(!details(kinds::FEED, None).2);
        assert_eq!(section(kinds::TEXT, false), "2D");
        assert_eq!(section(kinds::TEXT, true), "3D");
    }
}
