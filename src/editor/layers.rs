// SPDX-License-Identifier: MPL-2.0
//! Create sources, artwork, media placements and effects as undoable edits.
use super::*;
impl Editor {
    pub fn add_source(&mut self, title: &str, set: bool, length: i32) -> Result<String> {
        self.edit(if set { "Create Set" } else { "Create Scene" }, |p, f, c| {
            let id = p.add_source(c, title, set, length)?;
            f.source = id.clone();
            f.time = 0;
            f.range = None;
            f.parents.clear();
            f.select(vec![]);
            f.workspace = if set { Workspace::World } else { Workspace::Canvas };
            Ok(id)
        })
    }
    pub fn start_scene(&mut self, title: &str, length: Option<i32>) -> Result<String> {
        self.edit("New scene", |p, f, _| {
            let id = p.claim_starter(title, length, [0, 0])?;
            crate::composition::open_focus(f, &id, false);
            if let Some(output) = p.source(&id).and_then(Source::output) {
                f.select(vec![output.id.clone()]);
            }
            Ok(id)
        })
    }
    pub fn create_scene(
        &mut self,
        title: &str,
        length: i32,
        size: [u32; 2],
        from: Option<(&str, i32)>,
    ) -> Result<String> {
        self.edit(
            if from.is_some() {
                "Make vertical short"
            } else {
                "New Scene"
            },
            |p, f, c| {
                if from.is_none() && crate::documents::pristine(p) {
                    let id = p.claim_starter(title, Some(length), size)?;
                    crate::composition::open_focus(f, &id, false);
                    return Ok(id);
                }
                let (id, layer) = p.new_scene(c, title, length, size, from)?;
                crate::composition::open_focus(f, &id, false);
                if let Some(key) = layer {
                    f.select(vec![key]);
                }
                Ok(id)
            },
        )
    }
    pub fn add(&mut self, kind: &str, name: &str, asset: &str, source: &str, tick: i32) -> Result<String> {
        self.add_placed(kind, name, asset, source, tick, false)
    }
    pub fn insert_footage(&mut self, asset: &str, at: Option<i32>) -> Result<String> {
        self.edit(
            if at.is_none() {
                "Append video"
            } else {
                "Add video at playhead"
            },
            |p, f, c| {
                let sc = p.source(&f.source).context("Open a Scene")?;
                let mut l = p.create_layer(c, sc, "video", "", asset, "")?;
                let empty = crate::documents::pristine(p);
                if sc.is_set && !l.world() {
                    l.place(true)?;
                }
                l.start = at.unwrap_or_else(|| sc.sequence_end()).max(0);
                let end = l.end();
                let id = l.id.clone();
                let start = l.start;
                f.workspace = if l.world() {
                    Workspace::World
                } else {
                    Workspace::Canvas
                };
                let sc = p.source_mut(&f.source)?;
                if empty {
                    sc.resize(end)?;
                } else {
                    sc.extend_for(end)?;
                }
                sc.insert_picture(l);
                f.time = start;
                f.select(vec![id.clone()]);
                Ok(id)
            },
        )
    }
    pub fn add_sound(&mut self, id: &str, at: i32) -> Result<String> {
        self.edit("Add audio clip", |p, f, lib| {
            let clip = p.place_sound(
                lib,
                &f.source,
                id,
                crate::clips::AudioPlacement {
                    start: at,
                    offset: 0,
                    length: 0,
                    stream: 0,
                },
            )?;
            f.select(vec![clip.clone()]);
            Ok(clip)
        })
    }
    pub fn place_asset(&mut self, id: &str, tick: i32, plane: bool) -> Result<String> {
        let asset = self.project.asset(id).context("Asset not found")?;
        let kind = s(asset, "kind").to_string();
        ensure!(
            matches!(kind.as_str(), "video" | "image" | "audio" | "model" | "script"),
            "Select a media asset or Scripted Object"
        );
        self.add_placed(&kind, "", id, "", tick, plane)
    }

    /// Apply to selected text, or create an editable title in the active Scene or Set.
    pub fn apply_font(&mut self, id: &str) -> Result<()> {
        self.edit("Apply font", |p, f, lib| {
            let asset = p.asset(id).context("Font not found")?.clone();
            if !p
                .source(&f.source)
                .and_then(|sc| sc.layer(f.primary()))
                .is_some_and(|l| l.kind == "text")
            {
                let sc = p.source(&f.source).context("Open a Scene")?;
                let mut l = p.create_layer(lib, sc, "text", "", "", "")?;
                if sc.is_set && !l.world() {
                    l.place(true)?;
                }
                l.start = f.time.clamp(0, sc.ticks.saturating_sub(1));
                l.length = sc.ticks - l.start;
                f.select(vec![l.id.clone()]);
                p.source_mut(&f.source)?.insert(l);
            }
            let row = p.source_mut(&f.source)?.layer_mut(f.primary())?;

            row.set_face(Some(&asset), "")
        })
    }
    fn add_placed(
        &mut self,
        kind: &str,
        name: &str,
        asset: &str,
        source: &str,
        tick: i32,
        plane: bool,
    ) -> Result<String> {
        self.edit("Add object", |p, f, c| {
            let sc = p.source(&f.source).context("Missing Scene")?;
            let mut layer = p.create_layer(c, sc, kind, name, asset, source)?;
            if plane && !layer.world() {
                layer.place(true)?;
            }
            if matches!(kind, "scene" | "audio" | "video") {
                layer.start = tick.max(0);
                // Placing footage in an existing shot respects its out point.
                // The append and timeline actions can explicitly extend the shot.
                if kind == "video" && !crate::documents::pristine(p) && layer.start < sc.ticks {
                    layer.length = layer.length.min(sc.ticks - layer.start);
                }
            } else if tick > 0 && !matches!(kind, "camera" | "output") {
                layer.start = tick;
                layer.length = (sc.ticks - tick).max(1);
            }
            let id = layer.id.clone();
            let extend = layer.end();
            if layer.world() && layer.kind != "camera" {
                f.workspace = Workspace::World;
            } else if layer.canvas() {
                f.workspace = Workspace::Canvas
            }
            let scene = p.source_mut(&f.source)?;
            if extend > scene.ticks {
                scene.resize(extend)?;
            }
            scene.insert(layer);
            f.select(vec![id.clone()]);
            Ok(id)
        })
    }
    pub fn add_effect(&mut self, owner: &str, code: &str) -> Result<String> {
        self.edit("Add effect", |p, f, lib| {
            let sc = p.source(&f.source).context("Choose a Scene")?;
            ensure!(!sc.is_set, "Select a Scene to add an effect");
            let target = if owner.is_empty() {
                sc.output()
            } else {
                sc.layer(owner)
            }
            .context("Select an effect target")?;
            ensure!(!target.locked, "Unlock the target before adding an effect");
            ensure!(
                target.receives_fx(),
                "Select a canvas object, camera or Scene Output"
            );
            let mut fx = p.effect_layer(lib, code, &target.id, sc.ticks)?;
            fx.set(
                "order",
                0,
                sc.layers
                    .iter()
                    .filter(|l| l.effect() && sc.effect_owner(l, f.time) == target.id)
                    .count() as f64,
            )?;
            if fx.beat_effect() {
                let grid = sc.beats();
                if grid.bpm > 0. {
                    fx.set("origin", f.time, f64::from(grid.closest(f.time)))?;
                    fx.set("bpm", f.time, grid.bpm)?;
                }
            }
            let id = fx.id.clone();
            p.source_mut(&f.source)?.layers.push(Arc::new(fx));
            f.select(vec![id.clone()]);
            Ok(id)
        })
    }
}
