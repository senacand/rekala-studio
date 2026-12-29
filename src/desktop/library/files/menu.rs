// SPDX-License-Identifier: MPL-2.0
//! Context menus for one or more entries in the project library.
use super::*;

impl Card<'_> {
    pub(super) fn show_menu(&self, app: &mut App, list: &Listing<'_>, at: Pos2) {
        let (id, name) = (self.id, self.name);
        let (groups, sources, doc, links) = (&list.groups, list.sources, list.doc, &list.links);
        if !app.browser.tree.selected(id) {
            app.browser.tree.choose(id, &list.visible, egui::Modifiers::NONE);
            app.browser.selected = id.into();
        }
        let chosen = app.browser.tree.members(id);
        if chosen.len() > 1 {
            let mut rows = Vec::new();
            tree::selection_actions(&mut rows, id, &chosen, groups);
            let count = chosen.len();
            rows.push(
                Entry::new(Icon::Export, "Export package…", Edit::Export(chosen).action())
                    .info("Export", "Include selected items and their dependencies"),
            );
            app.show_menu(&format!("{count} selected"), at, rows);
            return;
        }

        let mut rows = Vec::new();
        if sources {
            self.source_actions(app, doc, &mut rows);
        } else if let Some(asset) = doc.asset(id) {
            self.asset_actions(app, doc, asset, &mut rows);
        }
        rows.push(Entry::new(
            Icon::Edit,
            "Rename…",
            Edit::RenameItem(id.into()).action(),
        ));
        tree::selection_actions(&mut rows, id, &chosen, groups);
        if sources {
            rows.push(Entry::new(
                Icon::Copy,
                "Duplicate",
                Edit::DuplicateSource(id.into()).action(),
            ));
            if doc.source("main").is_none_or(|sc| sc.id != id) && !links.contains_key(id) {
                rows.push(Entry::new(
                    Icon::Trash,
                    if app.browser.tab == Tab::Sets {
                        "Delete unused Set"
                    } else {
                        "Delete unused scene"
                    },
                    Edit::AskRemoveSource(id.into()).action(),
                ));
            }
        }
        rows.push(Entry::new(
            Icon::Export,
            "Export package…",
            Action::ExportPackage(id.into()),
        ));
        app.show_menu(name, at, rows);
    }

    fn source_actions(&self, app: &App, doc: &Project, rows: &mut Vec<Entry>) {
        let id = self.id;
        rows.push(Entry::new(
            Icon::Enter,
            "Open on its own",
            Action::OpenSource(id.into()),
        ));
        rows.push(Entry::new(Icon::Plus, "Add at playhead", self.action.clone()));
        if app.browser.tab == Tab::Scenes {
            rows.push(Entry::new(
                Icon::Portrait,
                "Make vertical short…",
                Action::MakeShort(id.into()),
            ));
        }
        if app.browser.tab == Tab::Scenes {
            for link in doc.scene_placements(id) {
                let view = link.scope;
                rows.push(
                    Entry::new(
                        Icon::Clips,
                        &format!("Open in {} · {}", link.parents, timecode(view.first)),
                        Action::OpenPlacement(view.path),
                    )
                    .help("Open with parent audio"),
                );
            }
        } else {
            for owner in &doc.sources {
                for l in &owner.layers {
                    if l.source == id && l.kind == "set" {
                        rows.push(Entry::new(
                            Icon::Link,
                            &format!("Open in {} · {}", owner.name, timecode(l.start)),
                            Action::AddToSource(owner.id.clone(), l.id.clone()),
                        ));
                    }
                }
            }
        }
    }
    fn asset_actions(&self, app: &App, doc: &Project, asset: &Value, rows: &mut Vec<Entry>) {
        let id = self.id;
        let kind = s(asset, "kind");
        if kind != "material" {
            let placement = Placement::for_editor(asset, &app.e);
            for choice in std::iter::once(placement.primary).chain(placement.secondary) {
                // Menu captions can spell out the destination, including the time.
                let name = match &choice.action {
                    Action::Asset(_, AssetAction::Append) => "Append video",
                    Action::Asset(_, AssetAction::AtPlayhead | AssetAction::Place) => "Add at playhead",
                    Action::Asset(_, AssetAction::Plane) => "Place on a 3D plane",
                    _ => choice.title,
                };
                rows.push(Entry::new(choice.icon, name, choice.action).enabled(placement.enabled));
            }
        } else {
            rows.push(Entry::new(
                Icon::Sphere,
                "Edit material",
                inspector::surfaces::Op::Open(id.into()).action(),
            ));
            if app
                .e
                .current()
                .is_some_and(|l| l.material_target() && l.kind != "output")
            {
                rows.push(Entry::new(Icon::Link, "Assign to slot…", self.action.clone()));
            }
            rows.push(Entry::new(
                Icon::Copy,
                "Duplicate material",
                inspector::surfaces::Op::Duplicate(id.into()).action(),
            ));
        }
        // Images already offer a plane. A Set always uses world placement.
        let scene = app.e.active().is_some_and(|s| !s.is_set);
        if scene && (kind == "video" || s(asset, "scriptType") == "2d") {
            rows.push(Entry::new(
                Icon::World,
                "Place on a 3D plane",
                Action::Asset(id.into(), AssetAction::Plane),
            ));
        }

        if media::recoverable(asset) {
            rows.push(
                Entry::new(
                    Icon::Link,
                    if kind == "video" {
                        "Relink or replace video…"
                    } else {
                        "Relink or replace file…"
                    },
                    Action::Asset(id.into(), AssetAction::Relink),
                )
                .info("Media", "Locate the original or review a replacement"),
            );
            if media::links::external(asset) {
                rows.push(
                    Entry::new(
                        Icon::Copy,
                        "Collect into project",
                        Action::Asset(id.into(), AssetAction::Collect),
                    )
                    .info("Media", "Copy this video into the project folder"),
                );
            }
        }
        if kind == "video" && scene {
            video_entries(rows, id, asset);
        }
        if scripts::has_source(asset) {
            rows.push(Entry::new(
                Icon::Script,
                "Open code",
                Action::Asset(id.into(), AssetAction::ViewCode),
            ));
            rows.push(
                Entry::new(
                    Icon::Edit,
                    "Open in editor",
                    Action::Asset(id.into(), AssetAction::EditCode),
                )
                .info("Source", "Edit the project file in an external text editor"),
            );
        }
        if rekala_studio::extensions::scripted(asset) {
            rows.push(Entry::new(
                Icon::Locked,
                "Python permissions…",
                Action::Asset(id.into(), AssetAction::Permissions),
            ));
        }
        if matches!(s(asset, "kind"), "image" | "video" | "model") {
            rows.push(Entry::new(
                Icon::Picture,
                "Refresh thumbnail",
                Action::Asset(id.into(), AssetAction::Thumbnail),
            ));
        }
        rows.push(
            Entry::new(
                Icon::Open,
                "Show file",
                Action::Asset(id.into(), AssetAction::Reveal),
            )
            .info("Media", "Reveal in Explorer"),
        );
        if s(asset, "kind") != "material" {
            rows.push(
                Entry::new(
                    Icon::Refresh,
                    "Reload",
                    Action::Asset(id.into(), AssetAction::Reload),
                )
                .info("Media", "Read from disk"),
            );
        }
        if doc.uses(id) == 0 {
            rows.push(
                Entry::new(
                    Icon::Trash,
                    "Remove from library",
                    Action::Asset(id.into(), AssetAction::Remove),
                )
                .info("Remove", "Source stays on disk"),
            );
        }
    }
}

fn video_entries(rows: &mut Vec<Entry>, id: &str, asset: &Value) {
    let n = rekala_studio::clips::streams(asset);
    for stream in 0..n {
        let title = if n == 1 {
            "Add audio only".into()
        } else {
            let track = arr(asset, "streams").get(stream).map_or("", |v| s(v, "title"));
            format!(
                "Add audio only   ·   {}",
                if track.trim().is_empty() {
                    format!("Stream {}", stream + 1)
                } else {
                    format!("{}  {track}", stream + 1)
                }
            )
        };
        rows.push(Entry::new(
            Icon::Music,
            &title,
            Action::AddSoundOnly(id.into(), stream),
        ));
    }
}
