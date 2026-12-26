// SPDX-License-Identifier: MPL-2.0
//! A missing callback is recoverable in the editor. Delivery must not silently
//! leave it out. Limit the check to layers used by this export, including Sets,
//! live displays, nested placements, instance effects and scripted transitions.
use super::*;
use crate::extensions;
use std::collections::BTreeSet;

pub(super) fn validate(doc: &Project, root: &Path, spec: &Spec) -> Result<()> {
    ranges(doc, root, &spec.scene, [(spec.first, spec.last)])
}

pub(crate) fn ranges(
    doc: &Project,
    root: &Path,
    source: &str,
    requested: impl IntoIterator<Item = (i32, i32)>,
) -> Result<()> {
    if !doc.assets.iter().any(|a| extensions::scripted(a)) {
        return Ok(());
    }
    let mut visited = BTreeSet::new();
    let mut checked = BTreeSet::new();
    let mut regions = requested
        .into_iter()
        .map(|(first, last)| (source.to_owned(), first, last))
        .collect::<Vec<_>>();
    let mut check = |id: &str| -> Result<()> {
        if id.is_empty() || checked.contains(id) {
            return Ok(());
        }
        if let Some(a) = doc.asset(id).filter(|a| extensions::scripted(a)) {
            extensions::check(doc, root, a).with_context(|| {
                format!(
                    "Enable the Python script {} in Scripts to render this range",
                    s(a, "name")
                )
            })?;
            checked.insert(id.to_owned());
        }
        Ok(())
    };
    let cuts = doc.cuts();
    while let Some((id, from, to)) = regions.pop() {
        if from > to || !visited.insert((id.clone(), from, to)) {
            continue;
        }
        ensure!(visited.len() <= 50000, "Too many unique nested ranges to export");
        let sc = doc.source(&id).context("Missing export source")?;
        for c in cuts
            .iter()
            .filter(|c| !c.asset_id.is_empty() && c.first <= to && c.last >= from)
        {
            if sc.layer(&c.incoming).is_some() || sc.layer(&c.outgoing).is_some() {
                check(&c.asset_id)?;
            }
        }
        for l in &sc.layers {
            let a = l.start.max(from);
            let z = (l.end() - 1).min(to);
            if z < a {
                continue;
            }
            let keyed = l.prop(l.visibility()).is_some_and(|c| {
                c.track
                    .keys
                    .iter()
                    .any(|k| k.frame > a && k.frame <= z && k.value >= 0.5)
            });
            if !keyed && !l.visible(a) && !l.visible(z) {
                continue;
            }
            check(&l.asset)?;
            let mapped = b(&l.meta, "sceneTexture");
            if !mapped && !matches!(l.kind.as_str(), "scene" | "set") {
                continue;
            }
            let child = doc.source(&l.source).context("Missing nested source")?;
            let (lo, hi) = if mapped {
                let (_, span) = l.scene_interval();
                if span.is_empty() || z < span.start || a >= span.end {
                    continue;
                }
                (l.input_tick(a.max(span.start)), l.input_tick(z.min(span.end - 1)))
            } else {
                (a, z)
            };
            let phase = l.v("phase", lo, 0.) as i32;
            let left = l.layer_time(lo).floor() as i64 + i64::from(phase);
            let right = l.layer_time(hi).floor() as i64 + i64::from(phase);
            let length = i64::from(child.ticks.max(1));
            let first = left.min(right);
            let last = left.max(right);
            let mut include = |a: i64, z: i64| regions.push((child.id.clone(), a as i32, z as i32));
            if l.prop("phase").is_some_and(|p| !p.track.keys.is_empty()) || last - first >= length {
                include(0, length - 1);
            } else if l.repeat || child.is_set {
                let start = first.rem_euclid(length);
                let end = last.rem_euclid(length);
                if end < start {
                    include(start, length - 1);
                    include(0, end);
                } else {
                    include(start, end);
                }
            } else {
                include(first.clamp(0, length - 1), last.clamp(0, length - 1));
            }
        }
    }
    Ok(())
}
