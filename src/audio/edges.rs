// SPDX-License-Identifier: MPL-2.0
//! Resolve drops once, independently of picture cuts. Never pair two clips
//! automatically when a third sound would be an equally valid neighbour.
use super::*;
use crate::timeline::Cut;

fn ordered(a: &Layer, b: &Layer) -> bool {
    a.id != b.id && a.start <= b.start && a.end() <= b.end() && a.end() >= b.start
}
pub fn audible(p: &Project, l: &Layer) -> bool {
    l.audio() && !l.locked && has_audio(p, l) && (l.kind != "scene" || p.audible_source(&l.source, 0))
}
fn pair(left: &Layer, right: &Layer) -> Cut {
    let m = settings(left);
    let same = s(m, "next") == right.id;
    Cut {
        outgoing: left.id.clone(),
        incoming: right.id.clone(),
        align: if same { int(m, "align", 0) } else { 0 },
        ..Default::default()
    }
}
pub fn target(
    p: &Project,
    sc: &Source,
    l: &Layer,
    tick: i32,
    selected: &[String],
    single: bool,
) -> Option<Cut> {
    if !audible(p, l) {
        return None;
    }
    let head = tick < l.start + l.length / 2;
    let both = |q: &Layer| if head { pair(q, l) } else { pair(l, q) };
    if !single {
        if selected.len() == 2
            && selected.contains(&l.id)
            && let Some(q) = selected
                .iter()
                .find(|id| **id != l.id)
                .and_then(|id| sc.layer(id))
                .filter(|q| audible(p, q))
        {
            if ordered(q, l) {
                return Some(pair(q, l));
            }
            if ordered(l, q) {
                return Some(pair(l, q));
            }
        }
        let mut near = None;
        let mut ambiguous = false;
        let retain = int(settings(l), if head { "fadeIn" } else { "fadeOut" }, 0) > 0;
        for other in &sc.layers {
            let (a, b) = if head {
                (other.as_ref(), l)
            } else {
                (l, other.as_ref())
            };
            if !ordered(a, b) {
                continue;
            }
            if s(settings(a), "next") == b.id {
                return audible(p, other).then(|| both(other));
            }
            if retain
                || ambiguous
                || (l.kind == "audio") != (other.kind == "audio")
                || a.start == b.start
                || a.end() == b.end()
                || a.end() - b.start > 120.min(a.length.min(b.length) / 2)
                || !audible(p, other)
            {
                continue;
            }
            if near.is_some() {
                ambiguous = true;
                continue;
            }
            near = Some(other.as_ref());
        }
        if !ambiguous && let Some(other) = near {
            return Some(both(other));
        }
    }
    Some(Cut {
        incoming: if head { l.id.clone() } else { String::new() },
        outgoing: if head { String::new() } else { l.id.clone() },
        ..Default::default()
    })
}
pub fn name(sc: &Source, edge: &Cut) -> String {
    let a = sc.layer(&edge.outgoing);
    let b = sc.layer(&edge.incoming);
    match (a, b) {
        (Some(a), Some(b)) => format!("{}  →  {}", a.name, b.name),
        (Some(a), None) => format!("Fade out   {}", a.name),
        (None, Some(b)) => format!("Fade in   {}", b.name),
        _ => "Drag to an audio edge".into(),
    }
}
pub fn limit(sc: &Source, edge: &Cut) -> i32 {
    [&edge.incoming, &edge.outgoing]
        .into_iter()
        .filter_map(|id| sc.layer(id))
        .map(|r| r.length)
        .min()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;
    #[test]
    fn gallery_pairs_neighbours_without_moving_clips() -> Result<()> {
        let lib = Catalog::load()?;
        let mut p = Project::blank("Sound");
        let sid = p.add_source(&lib, "Shot", false, 210)?;
        let mut left = lib.create("audio", "First", 100)?;
        left.length = 100;
        let mut right = lib.create("audio", "Second", 110)?;
        right.start = 100;
        right.length = 110;
        let (a, b) = (left.id.clone(), right.id.clone());
        let sc = p.source_mut(&sid)?;
        sc.insert(left);
        sc.insert(right);
        let get = |p: &Project, id: &str, tick, single| -> Result<Cut> {
            let sc = p.source(&sid).context("Scene")?;
            target(p, sc, sc.layer(id).context("Layer")?, tick, &[], single).context("Target")
        };
        assert_eq!(get(&p, &a, 99, false)?.incoming, b);
        assert_eq!(get(&p, &b, 100, false)?.outgoing, a);
        assert!(get(&p, &b, 100, true)?.outgoing.is_empty());
        let mut duplicate = lib.create("audio", "Third", 110)?;
        duplicate.start = 100;
        duplicate.length = 110;
        p.source_mut(&sid)?.insert(duplicate);
        assert!(get(&p, &a, 96, false)?.incoming.is_empty());
        p.sound_transition(
            &sid,
            &a,
            &b,
            crate::clips::Fade {
                kind: "power",
                ticks: 24,
                align: -1,
                overlap: false,
            },
        )?;
        let cut = get(&p, &a, 99, false)?;
        assert_eq!(cut.incoming, b);
        assert_eq!(cut.align, -1);
        assert!(p.cuts().is_empty());
        assert_eq!(
            p.source(&sid).and_then(|sc| sc.layer(&b)).map(|l| l.start),
            Some(100)
        );
        Ok(())
    }
}
