// SPDX-License-Identifier: MPL-2.0
//! Live selection details for tools that observe the editor without modifying it.
//! Keep project-wide walks out of the brief get_context path.
use super::{scope::Scope, tracks::summary, *};
use crate::{audio, timeline::Cut};

pub(super) fn describe_focus(e: &Editor, sc: &Source, q: &Scope, extra: &mut Value) {
    let t = e.focus.time;
    let now = q.origin.saturating_add(t);
    let doc = &e.project;
    let root = doc.source(&q.clock).unwrap_or(sc);
    let range = e.focus.range;
    let (a, z) = range.map_or((0, root.ticks - 1), |[a, z]| {
        (a.saturating_add(q.origin), z.saturating_add(q.origin))
    });
    let out = extra;
    let layer = e.current();
    let field = layer.and_then(|r| r.prop(&e.focus.channel));
    let domain = field.map_or("", |field| s(&field.meta, "domain"));
    let template = layer.map_or("", |r| s(&r.meta, "template"));
    let camera = layer.filter(|l| l.kind == "camera").or_else(|| {
        sc.layers
            .iter()
            .find(|l| l.kind == "camera" && l.visible(t))
            .map(AsRef::as_ref)
    });
    let guide = audio::guide(doc, &e.focus).and_then(|(l, _)| doc.asset(&l.asset));
    let mut audio_clips = 0usize;
    let mut solos = 0usize;
    let clip = s(&sc.meta, "id");
    let mut uses = usize::from(!clip.is_empty() && clip != sc.id);
    for source in &doc.sources {
        for l in &source.layers {
            audio_clips += usize::from(l.kind == "audio");
            solos += usize::from(b(audio::settings(l), "solo"));
            if matches!(l.kind.as_str(), "scene" | "set") && l.source == sc.id {
                uses += 1;
            }
        }
    }
    out["librarySize"] = json!(doc.assets.len());
    out["audio"] = json!(guide.map_or("", |a| s(a, "path")));
    out["audioClips"] = json!(audio_clips);
    out["soloCount"] = json!(solos);
    out["hasTransition"] = json!(false);
    out["activeTransition"] = json!(Cut::empty());
    out["nearestEdge"] = json!(
        sc.joins()
            .iter()
            .position(|cut| sc.boundary(cut).is_ok_and(|v| v.abs_diff(t) <= 1))
            .map_or(-1, |n| n as i64)
    );
    out["windowStart"] = json!(q.first);
    out["windowEnd"] = json!(q.last);
    out["inFrame"] = json!(a);
    out["outFrame"] = json!(z);
    out["placements"] = json!(uses);
    let offset = int(&doc.meta, "offset", 0);
    out["offset"] = json!(offset);
    out["sourceFrames"] = json!(sc.ticks);
    out["sourceFrame"] = json!(now.saturating_add(offset));
    out["independentTimeline"] = json!(doc.source("main").is_some_and(|main| main.id != q.clock));
    out["followsProject"] = json!(!sc.is_set && sc.width == 0);
    out["instanceCount"] = json!(layer.map_or(0, |l| summary::template_count(doc, l)));
    out["instanceRoot"] = json!(e.focus.primary());
    out["instanceTemplate"] = json!(template);
    out["parts"] = json!(layer.map_or(&[][..], summary::part_ids));
    out["effects"] = json!(
        sc.effect_stack(e.focus.primary(), t)
            .iter()
            .map(|fx| &fx.id)
            .collect::<Vec<_>>()
    );
    out["sourceCamera"] = json!(
        layer
            .filter(|l| l.kind == "feed")
            .and_then(|l| sc.camera_for(l, t))
            .unwrap_or_default()
    );
    out["artKind"] = json!(layer.map_or("", |l| s(&l.meta, "artKind")));
    out["artSource"] = json!(layer.map_or("", |l| if l.kind == "text" {
        l.caption()
    } else if l.canvas() {
        &l.source
    } else {
        ""
    }));
    out["keyCount"] = json!(e.focus.keys.len());
    out["propertyKeyCount"] = json!(field.map_or(0, |p| p.track.keys.len()));
    out["domain"] = json!(if domain.is_empty() {
        layer.map_or("", |l| l.space.as_str())
    } else {
        domain
    });
    out["shotCamera"] = json!(camera.map_or("_editor", |c| &c.id));
    out["screenOnly"] = json!(e.focus.workspace == Workspace::World && sc.layers.iter().all(|l| !l.world()));
    out["selectedProperties"] = json!(
        e.focus
            .keys
            .iter()
            .map(|v| format!("{}.{}", v.layer, v.property))
            .collect::<std::collections::BTreeSet<_>>()
    );
    let active = e.active_mark().cloned();
    out["hasActiveMark"] = json!(active.is_some());
    out["activeMark"] = active.unwrap_or_else(
        || json!({"id":"","selection":"","note":"","timeline":"","frame":0,"revision":0,"x":-1.,"y":-1.}),
    );
    for k in [
        "sceneProposal",
        "proposalScope",
        "proposalReviewTool",
        "draftName",
    ] {
        if out.get(k).is_none() {
            out[k] = json!("");
        }
    }
}
