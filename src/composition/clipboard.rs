// SPDX-License-Identifier: MPL-2.0
//! Snapshot of selected rows, with the routing table they were copied from.
//! Resolve scene-local slots by identity on paste. A slot number alone can
//! identify a different camera or effect target in the destination.
use super::*;

fn slots(sc: &Source, field: &str) -> Vec<String> {
    arr(&sc.meta, field)
        .iter()
        .map(|v| v.as_str().unwrap_or_default().to_owned())
        .collect()
}
fn assignments<'a>(l: &'a Layer, k: &str, table: &'a [String]) -> BTreeSet<&'a str> {
    if k == "scope" && !l.owner.is_empty() {
        return BTreeSet::from([l.owner.as_str()]);
    }
    let mut ids = BTreeSet::new();
    if k == "source" && !l.source.is_empty() && l.prop(k).is_none_or(|p| p.track.keys.is_empty()) {
        ids.insert(l.source.as_str());
        return ids;
    }
    if let Some(p) = l.prop(k) {
        for val in p
            .track
            .keys
            .iter()
            .map(|a| a.value)
            .chain(p.track.keys.is_empty().then_some(p.track.initial))
        {
            if let Some(id) = table.get(val.round() as usize).filter(|s| !s.is_empty()) {
                ids.insert(id.as_str());
            }
        }
    }
    ids
}
fn timed(l: &Layer, duration: i32) -> bool {
    !l.effect()
        && (matches!(l.kind.as_str(), "video" | "audio" | "scene") || l.start != 0 || l.length != duration)
}
fn rebind(l: &mut Layer, field: &str, from: &[String], to: &[String], map: &Names) -> Result<()> {
    let direct = match field {
        "scope" => l.owner.as_str(),
        "source" => l.source.as_str(),
        _ => "",
    };
    let Some(prop) = l.props.get_mut(field) else {
        return Ok(());
    };
    let track = &mut prop.track;
    let remapped = |old: f64| -> Result<f64> {
        if field == "inCamera" && old.round() == 0. {
            return Ok(0.);
        }
        let id = from
            .get(old.round() as usize)
            .context("Missing route in the copied Scene")?;
        let target = map.get(id).unwrap_or(id);
        Ok(to
            .iter()
            .position(|id| id == target)
            .context("Paste also needs the connected camera or effect target")? as f64)
    };
    for key in &mut track.keys {
        key.value = remapped(key.value)?;
    }
    track.initial = if let Some(key) = track.keys.first() {
        key.value
    } else if !direct.is_empty() {
        to.iter()
            .position(|id| id == direct)
            .context("Layer is unavailable as a target")? as f64
    } else {
        remapped(track.initial)?
    };
    prop.max = prop.max.max(to.len().saturating_sub(1) as f64);
    Ok(())
}

impl Project {
    pub fn copy_rows(&self, source: &str, ids: &[String]) -> Result<Clipboard> {
        let mut sc = self.source(source).context("Open the source Scene")?.clone();
        sc.bind_order();
        let mut all = BTreeSet::from_iter(sc.related(ids, false)?);
        ensure!(
            ids.iter()
                .all(|id| sc.layer(id).is_some_and(|l| l.kind != "output" && !l.effect())),
            "Select layers rather than Scene Output or an effect"
        );
        let feeds = slots(&sc, "feeds");
        let targets = slots(&sc, "targets");
        let mut dependencies = BTreeSet::new();
        for id in all.clone() {
            let l = sc.layer(&id).context("Missing selected layer")?;
            let field = if l.kind == "feed" { "source" } else { "inCamera" };
            for camera in assignments(l, field, &feeds) {
                if sc.layer(camera).is_some_and(|l| l.kind == "camera") && all.insert(camera.into()) {
                    dependencies.insert(camera.to_owned());
                }
            }
        }
        for l in sc.layers.iter().filter(|l| l.effect()) {
            let owners = assignments(l, "scope", &targets);
            if !owners.iter().any(|x| all.contains(*x)) {
                continue;
            }
            ensure!(
                owners.iter().all(|x| all.contains(*x)),
                "Include every layer using the animated effect {}",
                l.name
            );
            if owners.iter().all(|id| dependencies.contains(*id)) {
                dependencies.insert(l.id.clone());
            }
            all.insert(l.id.clone());
        }
        let layers = sc
            .layers
            .iter()
            .filter(|l| all.contains(&l.id))
            .cloned()
            .collect();
        let cuts = self
            .cuts()
            .into_iter()
            .filter(|c| {
                [&c.outgoing, &c.incoming]
                    .iter()
                    .all(|k| k.is_empty() || all.contains(*k))
            })
            .collect();
        Ok(Clipboard {
            source: sc.id.clone(),
            layers,
            cuts,
            keys: vec![],
            selected: ids.to_vec(),
            duration: sc.ticks,
            dependencies,
            feeds,
            targets,
        })
    }
    pub fn paste_rows(
        &mut self,
        sid: &str,
        clip: &Clipboard,
        at: Option<i32>,
        rename: bool,
    ) -> Result<Names> {
        ensure!(!clip.layers.is_empty(), "Copy objects first");
        let sc = self.source_mut(sid)?;
        let reuse = sid == clip.source && clip.dependencies.iter().all(|id| sc.layer(id).is_some());
        let originals = clip
            .layers
            .iter()
            .filter(|r| !reuse || !clip.dependencies.contains(&r.id))
            .collect::<Vec<_>>();
        ensure!(
            !sc.is_set
                || originals
                    .iter()
                    .all(|r| crate::construct::kinds::accepts_placement(true, &r.kind)),
            "A Set can only contain 3D objects and artwork placed in 3D"
        );
        let map = originals
            .iter()
            .map(|row| (row.id.clone(), uid(if row.effect() { "fx" } else { "obj" })))
            .collect::<Names>();
        let shifts = originals
            .iter()
            .filter(|l| timed(l, clip.duration))
            .map(|l| l.id.as_str())
            .collect::<BTreeSet<_>>();
        let base = originals
            .iter()
            .filter(|l| shifts.contains(l.id.as_str()))
            .map(|l| l.start)
            .min();
        let delta = base.zip(at).map_or(0, |(base, time)| time.saturating_sub(base));
        let mut rows = vec![];
        let mut edge = sc.ticks;
        let limit = if b(&sc.meta, "autoDuration") {
            MAX_TICKS
        } else {
            sc.ticks
        };
        for row in &originals {
            let mut layer = row.as_ref().clone();
            remap_layer(&mut layer, &map);
            layer.folder.clear();
            layer.locked = false;
            if rename {
                layer.name = format!("{} copy", layer.name);
            }
            if layer.meta.get("mix").is_some_and(|m| m.is_object()) {
                let mix = audio::mix_mut(&mut layer);
                mix["guide"] = json!(false);
                if !map.contains_key(s(audio::settings(row), "next")) {
                    mix["next"] = json!("");
                    mix["duration"] = json!(0);
                }
            }
            if shifts.contains(row.id.as_str()) {
                if delta != 0 {
                    layer.shift(delta)?;
                }
                ensure!(
                    layer.start >= 0 && layer.end() <= limit,
                    "The copied selection does not fit. Move the playhead or extend this Scene."
                );
            } else {
                layer.length = sc.ticks;
                if delta != 0
                    && row.effect()
                    && assignments(row, "scope", &clip.targets)
                        .iter()
                        .any(|id| shifts.contains(id))
                {
                    for prop in layer.props.values_mut() {
                        for key in &mut prop.track.keys {
                            key.frame = key.frame.checked_add(delta).context("Key outside the timeline")?;
                        }
                    }
                }
            }
            if !matches!(layer.kind.as_str(), "audio" | "video") {
                ensure!(
                    layer.props.values().all(|p| p
                        .track
                        .keys
                        .iter()
                        .all(|k| k.frame >= 0 && k.frame < limit)),
                    "A copied keyframe falls outside the destination Scene"
                );
            }
            if sc.is_set && layer.canvas() {
                layer.place(true)?;
            }
            edge = edge.max(layer.end());
            rows.push(Arc::new(layer));
        }
        sc.bind_order();
        let pos = usize::from(sc.layers.first().is_some_and(|x| x.kind == "output"));
        let count = rows.len();
        sc.layers.splice(pos..pos, rows);
        sc.extend_for(edge)?;
        sc.bind_order();
        let feeds = slots(sc, "feeds");
        let targets = slots(sc, "targets");
        for r in sc.layers.iter_mut().skip(pos).take(count) {
            let l = Arc::make_mut(r);
            if l.effect() {
                rebind(l, "scope", &clip.targets, &targets, &map)?;
            } else if l.kind == "feed" {
                rebind(l, "source", &clip.feeds, &feeds, &map)?;
            } else if !sc.is_set {
                rebind(l, "inCamera", &clip.feeds, &feeds, &map)?;
            }
        }
        sc.camera_choices();
        for c in &clip.cuts {
            if [&c.outgoing, &c.incoming]
                .iter()
                .any(|k| !k.is_empty() && !map.contains_key(*k))
            {
                continue;
            }
            let mut cut = c.clone();
            remap_cut(&mut cut, &map);
            self.add_transition(sid, cut, c.ticks())?;
        }
        Ok(map)
    }
}
