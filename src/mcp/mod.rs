// SPDX-License-Identifier: MPL-2.0
//! Shared operation handler for the stdio adapter and deterministic integration tests.
pub use crate::analysis;
mod commands;
mod context;
mod delivery;
mod dispatch;
mod operations;
use operations::Operation;
mod design;
mod library;
mod materials;
mod objects;
mod overview;
mod proposals;
mod review;
mod scenes;
pub mod scope;
mod sound;
mod subtitles;
mod tracks;
mod view;
mod workspace;
pub use crate::link::review_dir;
pub use crate::viewport::input_pose;
use crate::{animation::*, editor::*, export::Job, gpu::Gpu, model::*};
use anyhow::{Context, Result, bail, ensure};
pub use review::Comparison;
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
pub use view::{EditorView, ViewChange};

#[derive(Default)]
pub struct Session {
    pub packages: crate::packages::Transfers,
    pub tracker: crate::tracking::Tracker,
    pub imports: crate::library::Imports,
    pub analysis: analysis::Analyzer,
    reviews: review::Reviews,
    base: Option<(String, u64, String)>,
    context: Option<(String, u64, Instant)>,
    pub view: Option<ViewChange>,
}

pub fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{rest}");
    }
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned()
}
fn members(a: &Value) -> Result<Vec<String>> {
    let ids = arr(a, "members")
        .iter()
        .map(|v| {
            v.as_str()
                .filter(|s| !s.is_empty())
                .map(String::from)
                .context("Use object IDs")
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        !ids.is_empty() && ids.iter().collect::<std::collections::BTreeSet<_>>().len() == ids.len(),
        "Choose one or more distinct objects"
    );
    Ok(ids)
}
fn group<'a>(e: &'a Editor, args: &'a Value) -> &'a str {
    let g = s(args, "group");
    if g.is_empty() { e.focus.primary() } else { g }
}
fn active_group<'a>(sc: &'a Source, id: &str) -> Result<&'a Layer> {
    sc.layer(id).context("Select a group in the current Scene")
}
pub fn describe(x: &Layer, t: i32) -> Value {
    json!({"id":x.id,"group":x.id,"name":x.name,"kind":x.kind,"space":x.space,"first":x.start,"last":x.end()-1,
        "visible":x.visible(t),"locked":x.locked,"asset":x.asset,"source":x.source,"artSource":if x.kind=="text"{x.caption()}else{&x.source},"artKind":s(&x.meta,"artKind"),"sceneTexture":b(&x.meta,"sceneTexture"),"sceneIn":x.offset,"setSource":if x.kind=="set"{x.source.as_str()}else{""},"folder":x.folder,"channels":x.props.len()})
}
fn property(l: &Layer, k: &str, v: &Property, t: i32, full: bool) -> Value {
    let mut a = json!({"id":format!("{}.{}",l.id,k),"channel":format!("{}.{}",l.id,k),"property":k,"label":v.label,"kind":v.kind,
        "value":v.at(t),"animated":!v.track.keys.is_empty(),"count":v.track.keys.len(),
        "curve":v.track.curve,"locked":v.track.locked,"min":v.min,"max":v.max,"step":v.step});
    if v.kind == "text" {
        a["content"] = json!(v.track.text.clone());
    }
    if !v.choices().is_empty() {
        a["choices"] = json!(v.choices());
        a["options"] = a["choices"].clone();
    }
    a["domain"] = json!(match l.kind.as_str() {
        "camera" if matches!(k, "enabled" | "backgroundMode") => "shared",
        "camera" if k.starts_with("out") => "output",
        "camera" => "camera",
        "feed" | "output" => "output",
        _ if l.canvas() && !l.world() => "screen",
        _ if !l.space.is_empty() => l.space.as_str(),
        _ => "shared",
    });
    if full {
        a["keys"] = json!(v.track.keys);
        a["initial"] = json!(v.track.initial)
    }
    a
}
impl Session {
    pub fn call(&mut self, e: &mut Editor, args: &Value, gpu: &Gpu, job: &mut Job) -> Result<Value> {
        ensure!(e.is_open(), "Open a project first");
        let operation = Operation::parse(s(args, "op"))?;
        let protected = operation.requires_context();
        if let Some(rev) = args.get("revision") {
            ensure!(
                rev.as_u64() == Some(e.revision),
                "Revision changed. Reread before continuing"
            );
        }
        if let Some(scope) = args.get("scene").and_then(Value::as_str)
            && !scope.is_empty()
            && !matches!(operation, Operation::OpenScene | Operation::EditScene)
        {
            ensure!(
                scope == e.focus.source || scope == scope::Scope::current(e)?.path,
                "Active source changed. Inspect the current scene first"
            );
        }
        if protected {
            ensure!(
                args["revision"].as_u64() == Some(e.revision),
                "Stale revision. Read get_context and inspect changes before retrying."
            );
            ensure!(
                self.context
                    .as_ref()
                    .is_some_and(|(id, rev, t)| id == &e.project.id
                        && *rev == e.revision
                        && t.elapsed() < Duration::from_secs(120)),
                "Read get_context before changing a project"
            );
            ensure!(!e.in_gesture(), "A drag is in progress");
        }
        // Committing an independent edit invalidates a pending proposal,
        // regardless of whether the edit came from MCP or the desktop.
        // The proposal tools guard against replacing someone else's pending plan.
        let before = e.revision;
        let local = scope::Scope::current(e)?.localize(operation.clock(), args)?;
        let mut v = self.process(operation, e, local.as_ref(), gpu, job)?;
        if operation == Operation::GetContext {
            self.context = Some((e.project.id.clone(), e.revision, Instant::now()));
        } else if protected {
            self.context = None;
        }
        ensure!(v.is_object(), "Invalid response for {}", operation.name());
        v["ok"] = json!(true);
        if v.get("revision").is_none() {
            v["revision"] = json!(e.revision);
        }
        v["changed"] = json!(before != e.revision);
        Ok(v)
    }
}
