// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{
    documents::{self, Outcome},
    link::session_id,
};
use std::fs;
pub(super) fn pending(e: &Editor) -> Option<&(String, Proposal)> {
    e.proposal.as_ref().filter(|(_, p)| p.revision == e.revision)
}
pub(super) fn take<'a>(e: &'a Editor, args: &Value) -> Result<Option<&'a Proposal>> {
    let token = s(args, "proposal");
    if token.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        &pending(e)
            .filter(|(t, _)| t == token)
            .context("Proposal changed or expired. Read the current state again")?
            .1,
    ))
}
fn response_path(root: &Path, kind: &str) -> Result<(PathBuf, String)> {
    let folder = root.join("Scene Edits");
    if !folder.exists() {
        fs::create_dir(&folder)?;
    }
    ensure!(
        !folder.is_symlink() && folder.canonicalize()?.parent() == Some(root.canonicalize()?.as_path()),
        "Use a local Scene Edits folder"
    );
    let name = format!("Scene Edits/{kind}-{}.json", session_id());
    Ok((root.join(&name), name))
}
fn put(root: &Path, kind: &str, data: &Value) -> Result<String> {
    let (path, name) = response_path(root, kind)?;
    let mut file = std::fs::File::options().write(true).create_new(true).open(path)?;
    serde_json::to_writer(&mut file, data)?;
    Ok(name)
}
fn as_files(root: &Path, v: &mut Value) -> Result<()> {
    let Some(m) = v.as_object_mut() else {
        bail!("Invalid read")
    };
    let doc = m.remove("document").context("Missing document")?;
    m.insert("path".into(), json!(put(root, "document", &doc)?));
    let mut meta = json!({});
    if let Some(data) = m.remove("notes") {
        meta["notes"] = data;
    }
    // Keep the source and media lists available to callers that read the
    // document by path. Large lists are still accessible via metadataPath.
    for k in ["index", "assets"] {
        if let Some(data) = m.get(k) {
            meta[k] = data.clone();
        }
    }
    if serde_json::to_vec(&m)?.len() > 128 * 1024 {
        m.remove("index");
        m.remove("assets");
    }
    m.insert("metadataPath".into(), json!(put(root, "info", &meta)?));
    Ok(())
}
fn parse(root: &Path, a: &Value) -> Result<Value> {
    if let Some(v) = a.get("document") {
        return Ok(v.clone());
    }
    let path = s(a, "path");
    let content = s(a, "content");
    ensure!(
        path.is_empty() != content.is_empty(),
        "Supply either a JSON document or a path"
    );
    if !content.is_empty() {
        return documents::strict::parse(content.as_bytes()).context("Invalid JSON document");
    }
    let f = resolve(root, path)?;
    ensure!(
        f.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")),
        "Choose a JSON file"
    );
    use std::io::Read;
    let mut bytes = vec![];
    fs::File::open(f)?
        .take(documents::MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= documents::MAX_BYTES,
        "Keep each document under 16 MiB"
    );
    documents::strict::parse(&bytes).context("Invalid JSON document")
}
fn samples(sc: &Source, changes: &[Value]) -> Vec<i32> {
    let mut list = vec![0, sc.ticks / 2, sc.ticks - 1];
    let mut changed = changes
        .iter()
        .filter_map(|c| sc.layer(s(c, "group")))
        .filter(|l| l.kind != "output")
        .collect::<Vec<_>>();
    changed.sort_by_key(|l| l.length);
    for l in changed {
        for tick in [l.start, l.end() - 1] {
            if (0..sc.ticks).contains(&tick) && !list.contains(&tick) && list.len() < 12 {
                list.push(tick);
            }
        }
        if list.len() >= 12 {
            break;
        }
    }
    for l in sc.layers.iter().filter(|l| l.kind == "scene").take(4) {
        let v = l.start;
        if list.len() <= 10 && v > 0 && v < sc.ticks {
            list.push(v - 1);
            list.push(v);
        }
    }
    list.sort_unstable();
    list.dedup();
    list
}
impl Editor {
    pub fn finish_proposal(&mut self, token: &str, commit: bool) -> Result<Value> {
        let (_, prior) = pending(self)
            .filter(|(id, _)| id == token)
            .context("Proposal expired")?
            .clone();
        if !commit {
            self.proposal = None;
            self.epoch = self.epoch.wrapping_add(1);
            return Ok(json!({"discarded":true,"action":"discard"}));
        }
        let mut focus = self.focus.clone();
        if prior.project.source(&focus.source).is_none() || documents::pristine(&self.project) {
            focus = prior.focus;
        }
        focus.repair(&prior.project);
        focus.playing = false;
        self.replace(&prior.label, prior.project, focus)?;
        self.proposal = None;
        let mut report = prior.report;
        report["action"] = json!("apply");
        report["undoSteps"] = json!(1);
        report["applied"] = json!(true);
        report["revision"] = json!(self.revision);
        if let Some(m) = report.as_object_mut() {
            m.remove("proposal");
        }
        if let Some(m) = report["review"].as_object_mut() {
            m.remove("proposal");
            m.insert("revision".into(), json!(self.revision));
        }
        self.note = format!("Applied · {}", prior.label);
        Ok(report)
    }
    pub fn shown_project(&self) -> &Arc<Project> {
        pending(self)
            .filter(|(_, p)| b(&p.report, "showDraft"))
            .map_or(&self.project, |(_, p)| &p.project)
    }
}
impl Session {
    pub(super) fn base(&mut self, e: &Editor, scope: &str, proposal: &str) -> String {
        let entry = self
            .base
            .get_or_insert_with(|| (e.project.id.clone(), e.revision, session_id()));
        if entry.0 != e.project.id || entry.1 != e.revision {
            *entry = (e.project.id.clone(), e.revision, session_id());
        }
        format!(
            "{}/{scope}",
            if proposal.is_empty() {
                entry.2.as_str()
            } else {
                proposal
            }
        )
    }
    /// Inline reads cannot create files, even if the request bypasses the stdio schema.
    pub(super) fn read_document(&mut self, e: &Editor, a: &Value, whole: bool) -> Result<Value> {
        ensure!(
            a.get("file").is_none(),
            "Use export_document to write a JSON copy"
        );
        let data = self.document(e, a, whole)?;
        ensure!(
            serde_json::to_vec(&data)?.len() < 3_950_000,
            "Response is large. Use export_document or filter by group"
        );
        Ok(data)
    }
    /// Creating files is a guarded operation, including for a staged proposal.
    pub(super) fn export_document(&mut self, e: &Editor, a: &Value) -> Result<Value> {
        let whole = match s(a, "scope") {
            "project" => true,
            "scene" => false,
            _ => bail!("Choose scope=project or scope=scene"),
        };
        ensure!(
            a.get("kind").is_none(),
            "Use read_project to inspect a layer type"
        );
        ensure!(
            !whole || (a.get("source").is_none() && a.get("group").is_none()),
            "Choose scope=scene to export a source or layer"
        );
        let mut data = self.document(e, a, whole)?;
        as_files(&e.root, &mut data)?;
        Ok(data)
    }
    fn document(&mut self, e: &Editor, a: &Value, whole: bool) -> Result<Value> {
        let prior = take(e, a)?;
        let p = prior.map_or(e.project.as_ref(), |p| p.project.as_ref());
        let token = s(a, "proposal");
        let mode = s(a, "mode");
        let mut data = if whole {
            ensure!(
                prior.is_none_or(|q| s(&q.report, "proposalScope") == "project"),
                "Use read_scene for a single source proposal"
            );
            if !s(a, "kind").is_empty() {
                return documents::schema(p, &e.lib, a);
            }
            documents::read_project(p, &self.base(e, "project", token), mode)?
        } else {
            let source = if !s(a, "source").is_empty() {
                s(a, "source")
            } else if let Some(q) = prior {
                s(&q.report, "source")
            } else {
                ""
            };
            let source = if source.is_empty() {
                super::scope::Scope::current(e)?.path
            } else {
                source.into()
            };
            let source = source.as_str();
            let src = if source == "new" {
                "new".into()
            } else {
                super::scope::Scope::resolve(p, source)?.source
            };
            ensure!(
                prior.is_none_or(
                    |q| s(&q.report, "proposalScope") == "project" || s(&q.report, "source") == src
                ),
                "Use the proposed source"
            );
            let mut data = documents::read_scene(p, &src, &self.base(e, &src, token), mode, s(a, "group"))?;
            let uses = p
                .sources
                .iter()
                .flat_map(|sc| sc.layers.iter())
                .filter(|l| l.source == src && matches!(l.kind.as_str(), "scene" | "set"))
                .count();
            data["uses"] = json!(uses);
            if src != "new" {
                let q = super::scope::Scope::resolve(p, source)?;
                if !q.layers.is_empty() {
                    data["placement"] = json!({"id":q.path,"path":q.path,"first":q.first,"last":q.last,"clock":q.clock,"sourceIn":q.local(q.first)});
                }
            }
            if src == "new" {
                data["document"]["duration"] = json!(300);
                data["document"]["name"] = json!("Scene");
            }
            data
        };
        if !token.is_empty() {
            data["proposal"] = json!(token);
        } else if let Some((id, _)) = pending(e) {
            data["pending"] = json!(id);
        }
        Ok(data)
    }
    pub(super) fn compose(&mut self, e: &mut Editor, a: &Value, op: &str) -> Result<Value> {
        let whole = op == "compose_project";
        let preview = op == "propose_scene" || s(a, "action") == "preview";
        let action = s(a, "action");
        ensure!(
            !whole || matches!(action, "preview" | "apply" | "discard"),
            "Invalid project edit action"
        );
        let token = s(a, "proposal");
        let prior = take(e, a)?;
        ensure!(
            pending(e).is_none() || prior.is_some(),
            "A proposal is pending. Read it with its proposal ID first"
        );
        if let Some(q) = prior {
            let scope = s(&q.report, "proposalScope");
            ensure!(
                if whole {
                    scope == "project"
                } else {
                    matches!(scope, "scene" | "set")
                },
                "Finish a project proposal with compose_project or a source proposal with apply_scene"
            );
        }
        if op == "apply_scene" || whole && ["path", "document", "content"].iter().all(|k| a.get(k).is_none())
        {
            ensure!(
                matches!(action, "apply" | "discard" | "") && !token.is_empty(),
                "Specify action and proposal"
            );
            return e.finish_proposal(token, action != "discard");
        }
        ensure!(action != "discard", "Discard only takes a proposal and revision");
        let doc = parse(&e.root, a)?;
        let src = if whole { "project" } else { s(&doc, "source") };
        let basis = self.base(e, src, token);
        ensure!(
            s(&doc, "base") == basis,
            "Stale base. This document was read from another revision, proposal or source. Read again"
        );
        let p = prior.map_or(&e.project, |q| &q.project);
        let mut outcome = documents::apply(p, &e.lib, &e.root, &doc, whole)?;
        if outcome.project == *p {
            let mut reply = prior.map(|q| q.report.clone()).unwrap_or_else(|| json!({}));
            reply["unchanged"] = json!(true);
            if !preview && prior.is_some() {
                return e.finish_proposal(token, true);
            }
            return Ok(reply);
        }
        if e.project == outcome.project {
            e.proposal = None;
            return Ok(json!({"reverted":true}));
        }
        if prior.is_some() {
            outcome.changes = documents::differences(&e.project, &outcome.project);
        }
        self.submit(e, a, outcome, whole, preview, false)
    }
    fn submit(
        &mut self,
        e: &mut Editor,
        a: &Value,
        outcome: Outcome,
        whole: bool,
        preview: bool,
        draft: bool,
    ) -> Result<Value> {
        let sc = outcome
            .project
            .source(&outcome.review)
            .context("Add a Scene or Set before previewing")?;
        let label = if s(a, "title").is_empty() {
            if whole { "Edit project" } else { "Edit scene" }
        } else {
            s(a, "title")
        };
        ensure!(
            label.chars().count() <= 120 && !label.chars().any(char::is_control),
            "Use a short proposal title"
        );
        let rev = e.revision;
        let scope = if draft {
            "draft"
        } else if whole {
            "project"
        } else if sc.is_set {
            "set"
        } else {
            "scene"
        };
        let review_tool = if sc.is_set { "review_set" } else { "review_scene" };
        let tool = if whole {
            "compose_project"
        } else if draft {
            "apply_draft"
        } else {
            "apply_scene"
        };
        let mut focus = e.focus.clone();
        if documents::pristine(&e.project) || outcome.project.source(&focus.source).is_none() {
            focus = Focus {
                source: outcome.project.source("main").unwrap_or(sc).id.clone(),
                ..Default::default()
            };
        }
        focus.repair(&outcome.project);
        focus.playing = false;
        let set_count = outcome.project.sources.iter().filter(|src| src.is_set).count();
        let mut report = json!({"sets":set_count,"scenes":outcome.project.sources.len()-set_count,"applied":!preview,"undoSteps":if preview{0}else{1},"action":if preview{"preview"}else{"apply"},"revision":rev,"proposalScope":scope,
            "title":label,"source":sc.id,"isSet":sc.is_set,"main":outcome.project.source("main").map(|x|&x.id),
            "created":outcome.created,"changeCount":outcome.changes.len(),"changes":outcome.changes.len(),"diff":outcome.changes.iter().take(80).collect::<Vec<_>>(),
            "reviewTool":review_tool,"review":{"source":sc.id,"revision":rev,"frames":samples(sc,&outcome.changes)},"finishTool":tool});
        if serde_json::to_vec(&report)?.len() > 2_800_000 {
            report["created"] = json!({"omitted":true});
            report["diff"] = json!([]);
        }
        if preview {
            let token = session_id();
            report["proposal"] = json!(token);
            report["review"]["proposal"] = json!(token);
            if draft {
                report["showDraft"] = json!(false);
            }
            e.proposal = Some((
                token,
                Proposal {
                    revision: rev,
                    project: outcome.project,
                    focus,
                    report: report.clone(),
                    label: label.to_string(),
                },
            ));
            e.note = format!("Ready to review · {label}");
        } else {
            e.replace(label, outcome.project, focus)?;
            e.proposal = None;
            report["applied"] = json!(true);
            report["revision"] = json!(e.revision);
            report["review"]["revision"] = json!(e.revision);
            e.note = format!("Applied · {label}");
        }
        Ok(report)
    }
    pub(super) fn draft(&mut self, e: &mut Editor, a: &Value) -> Result<Value> {
        if s(a, "op") == "apply_draft" {
            let token = pending(e)
                .filter(|(_, p)| s(&p.report, "proposalScope") == "draft")
                .context("No pending draft")?
                .0
                .clone();
            return match s(a, "action") {
                "keep" | "discard" => e.finish_proposal(&token, s(a, "action") == "keep"),
                "show" | "original" => {
                    let (_, proposal) = e.proposal.as_mut().context("No draft")?;
                    proposal.report["showDraft"] = json!(s(a, "action") == "show");
                    e.epoch = e.epoch.wrapping_add(1);
                    Ok(json!({"hasDraft":true,"showDraft":b(&proposal.report,"showDraft")}))
                }
                _ => bail!("Unknown draft action"),
            };
        }
        ensure!(pending(e).is_none(), "Resolve the pending proposal first");
        let mut p = e.project.as_ref().clone();
        let sc = p.source_mut(&e.focus.source)?;
        if s(a, "op") == "propose_text" {
            let (g, k) = s(a, "channel").split_once('.').context("Use group.channel")?;
            sc.layer_mut(g)?.set_text(k, s(a, "content"))?;
        } else {
            for row in arr(a, "keys") {
                let (g, k) = s(row, "channel").split_once('.').context("Use group.channel")?;
                let t = int(row, "frame", -1);
                ensure!(t >= 0 && t < sc.ticks, "Key outside this scene");
                sc.layer_mut(g)?
                    .prop_mut(k)?
                    .set(t, n(row, "value", f64::NAN), true)?;
            }
        }
        sc.update_links(e.scene()?)?;
        let id = sc.id.clone();
        p.validate()?;
        if p == *e.project {
            return Ok(json!({"unchanged":true}));
        }
        let outcome = Outcome {
            changes: documents::differences(&e.project, &p),
            project: Arc::new(p),
            review: id.clone(),
            scopes: vec![id],
            created: json!({}),
        };
        self.submit(e, a, outcome, false, true, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_exports_create_document_files() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.create(temp.path(), "Test")?;
        let mut session = Session::default();
        let edit_dir = e.root.join("Scene Edits");
        let opts = json!({"mode":"full"});
        assert!(Operation::ExportDocument.requires_context());
        for whole in [true, false] {
            let read = session.read_document(&e, &opts, whole)?;
            assert_eq!(session.read_document(&e, &opts, whole)?, read);
            assert!(session.read_document(&e, &json!({"file":true}), whole).is_err());
        }
        assert!(
            session
                .export_document(&e, &json!({"scope":"project","source":"main"}))
                .is_err()
        );
        assert!(!edit_dir.exists());
        for (scope, whole) in [("project", true), ("scene", false)] {
            let read = session.read_document(&e, &opts, whole)?;
            let export = session.export_document(&e, &json!({"scope":scope,"mode":"full"}))?;
            for key in ["path", "metadataPath"] {
                let path = e.root.join(s(&export, key));
                assert_eq!(path.parent(), Some(edit_dir.as_path()));
                let data: Value = serde_json::from_slice(&fs::read(path)?)?;
                if key == "path" {
                    assert_eq!(data, read["document"]);
                } else {
                    assert_eq!(data["notes"], read["notes"]);
                }
            }
        }
        assert_eq!(fs::read_dir(edit_dir)?.count(), 4);
        assert!(!e.dirty());
        Ok(())
    }
}
