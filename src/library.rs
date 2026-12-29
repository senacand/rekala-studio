// SPDX-License-Identifier: MPL-2.0
//! File inspection happens off the UI thread. Metadata joins the live document in
//! one edit after every file has passed inspection. Project files remain owned by the artist.
pub use crate::media::changes::{FileDetails, Replacement};
use crate::{
    editor::Editor,
    extensions,
    media::{
        self,
        changes::{Batch, Origin, Request},
    },
    model::*,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
};

enum Message {
    Review(Box<Replacement>),
    Finished(Result<Batch>),
}
struct Pending {
    progress: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    root: PathBuf,
    project: String,
    rx: mpsc::Receiver<Message>,
    waiting: Option<Box<Replacement>>,
    approve: mpsc::Sender<()>,
    #[cfg(feature = "mcp")]
    agent: bool,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
#[derive(Default)]
pub struct Imports {
    job: Option<Pending>,
    pub ticket: String,
    pub state: String,
    pub ids: Vec<String>,
    pub failure: String,
    pub operation: String,
    pub unmatched: usize,
    completed: bool,
}
impl Imports {
    /// A context poll and the window share the queue. Report completion to the
    /// window exactly once regardless of which caller received it first.
    pub fn take_completed(&mut self) -> bool {
        std::mem::take(&mut self.completed)
    }
    pub fn active(&self) -> bool {
        self.job.is_some()
    }
    pub fn percent(&self) -> usize {
        self.job
            .as_ref()
            .map_or(if self.state == "done" { 100 } else { 0 }, |j| {
                j.progress.load(Ordering::Relaxed)
            })
    }
    pub fn report(&self, ctx: &mut Value) {
        ctx["importTicket"] = json!(self.ticket);
        ctx["importState"] = json!(if self.state.is_empty() {
            "idle"
        } else {
            &self.state
        });
        ctx["importPercent"] = json!(self.percent());
        ctx["importResult"] = json!(self.ids.first().map_or("", String::as_str));
        ctx["importFailure"] = json!(self.failure);
        ctx["importResults"] = json!(self.ids);
        ctx["importUnmatched"] = json!(self.unmatched);
        if let Some(review) = self.review() {
            ctx["replacement"] = json!(review);
        }
    }
    pub fn start(&mut self, e: &Editor, paths: Vec<PathBuf>) -> Result<String> {
        self.import(e, paths, e.video_import)
    }
    #[cfg(feature = "mcp")]
    pub(crate) fn project_import(
        &mut self,
        e: &Editor,
        path: PathBuf,
        mode: media::VideoImport,
    ) -> Result<String> {
        self.launch_from(e, Request::Import(vec![path], mode), Origin::Project)
    }
    pub fn import(&mut self, e: &Editor, paths: Vec<PathBuf>, mode: media::VideoImport) -> Result<String> {
        ensure!(!paths.is_empty(), "Choose files to import");
        ensure!(paths.len() <= 1000, "Import at most 1,000 assets at once");
        self.launch(e, Request::Import(paths, mode))
    }
    pub fn relink(&mut self, e: &Editor, id: &str, path: PathBuf) -> Result<String> {
        self.launch(e, Request::Relink { id: id.into(), path })
    }
    pub fn find_missing(&mut self, e: &Editor, folder: PathBuf) -> Result<String> {
        self.launch(e, Request::FindMissing(folder))
    }
    #[cfg(feature = "mcp")]
    pub(crate) fn agent_find_missing(&mut self, e: &Editor, folder: PathBuf) -> Result<String> {
        self.launch_from(e, Request::FindMissing(folder), Origin::Project)
    }
    pub fn collect(&mut self, e: &Editor, id: Option<&str>) -> Result<String> {
        self.launch(e, Request::Collect(id.map(str::to_owned)))
    }
    /// A client may only approve a replacement it staged through the
    /// project-confined adapter. A pending file-picker decision stays local.
    #[cfg(feature = "mcp")]
    pub(crate) fn agent_relink(&mut self, e: &Editor, id: &str, path: Option<PathBuf>) -> Result<String> {
        let (origin, path) = if let Some(path) = path {
            (Origin::Project, path)
        } else {
            let asset = e.project.asset(id).context("Select a video")?;
            ensure!(s(asset, "kind") == "video", "Select a video");
            (Origin::Registered, e.project.asset_location(&e.root, asset)?)
        };
        self.launch_from(e, Request::Relink { id: id.into(), path }, origin)
    }
    #[cfg(feature = "mcp")]
    pub(crate) fn agent_confirm(&mut self, ticket: &str, id: &str) -> Result<()> {
        ensure!(
            self.job.as_ref().is_some_and(|j| j.agent) && self.review().is_some_and(|r| r.asset == id),
            "Review this replacement in the editor"
        );
        self.confirm(ticket)
    }
    pub fn review(&self) -> Option<&Replacement> {
        self.job.as_ref()?.waiting.as_deref()
    }
    pub fn confirm(&mut self, ticket: &str) -> Result<()> {
        ensure!(
            ticket == self.ticket && self.review().is_some(),
            "Review this replacement first"
        );
        let job = self.job.as_mut().context("No pending replacement")?;
        job.approve.send(()).context("Replacement review has expired")?;
        job.waiting = None;
        self.state = "working".into();
        Ok(())
    }
    fn launch(&mut self, e: &Editor, request: Request) -> Result<String> {
        self.launch_from(e, request, Origin::Picker)
    }
    fn launch_from(&mut self, e: &Editor, request: Request, origin: Origin) -> Result<String> {
        ensure!(e.is_open(), "Open a project");
        ensure!(self.job.is_none(), "A media transfer is in progress");
        let project = e.project.clone();
        let operation = match &request {
            Request::Collect(_) => "Collecting",
            Request::FindMissing(_) => "Finding files",
            Request::Relink { .. } => "Checking file",
            Request::Import(..) => "Importing",
        };
        let (tx, rx) = mpsc::channel();
        let (approve, decision) = mpsc::channel();
        let root = e.root.clone();
        let progress = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let job = Pending {
            root: root.clone(),
            project: e.project.id.clone(),
            progress: progress.clone(),
            stop: stop.clone(),
            waiting: None,
            approve,
            #[cfg(feature = "mcp")]
            agent: !matches!(origin, Origin::Picker),
            rx,
        };
        std::thread::Builder::new()
            .name("Media library".into())
            .spawn(move || {
                let review = |change: &Replacement| -> Result<()> {
                    tx.send(Message::Review(Box::new(change.clone())))
                        .map_err(|_| anyhow::anyhow!("Transfer cancelled"))?;
                    decision.recv().context("Review cancelled")
                };
                let result = request.run(&project, &root, origin, &review, &|done| {
                    ensure!(!stop.load(Ordering::Relaxed), "Transfer cancelled");
                    progress.store(done.min(99), Ordering::Relaxed);
                    Ok(())
                });
                let _ = tx.send(Message::Finished(result));
            })?;
        self.job = Some(job);
        self.ticket = uid("import");
        self.ids.clear();
        self.failure.clear();
        self.operation = operation.into();
        self.unmatched = 0;
        self.completed = false;
        self.state = "working".into();
        Ok(self.ticket.clone())
    }
    pub fn cancel(&mut self, ticket: &str) -> Result<()> {
        ensure!(
            ticket == self.ticket && self.job.is_some(),
            "No active import with that ticket"
        );
        self.job = None;
        self.state = "cancelled".into();
        Ok(())
    }
    pub fn poll(&mut self, e: &mut Editor) -> bool {
        let Some(job) = &mut self.job else { return false };
        if job.root != e.root || job.project != e.project.id {
            *self = Self::default();
            return false;
        }
        if e.in_gesture() || e.proposal.is_some() {
            return false;
        }
        let result = match job.rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => Err(anyhow::anyhow!("The media reader stopped unexpectedly")),
            Ok(Message::Review(review)) => {
                job.waiting = Some(review);
                self.state = "confirm".into();
                return false;
            }
            Ok(Message::Finished(result)) => result,
        };
        let root = job.root.clone();
        self.job = None;
        self.completed = true;
        match result.and_then(|batch| {
            self.operation = batch.title.into();
            self.unmatched = batch.unmatched;
            e.edit(batch.title, |p, _, _| batch.apply(p, &root))
        }) {
            Ok(ids) => {
                self.ids = ids;
                self.state = "done".into();
            }
            Err(err) => {
                self.failure = format!("{err:#}");
                self.state = "failed".into();
            }
        }
        true
    }
}

impl Layer {
    pub fn media_ids(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.asset.as_str())
            .chain(["lookId", "fontId", "lutId", "maskId", "textureAsset"].map(|k| s(&self.meta, k)))
            .chain(crate::surface::layer_refs(self))
            .filter(|id| !id.is_empty())
    }
    fn refresh_parameters(&mut self, asset: &Value, material: bool) -> Result<()> {
        let prefix = if material { "material_" } else { "param_" };
        let specs = arr(asset, "parameters");
        let keep =
            |k: &String| !k.starts_with(prefix) || specs.iter().any(|v| s(v, "id") == &k[prefix.len()..]);
        for (key, p) in &self.props {
            if !key.starts_with(prefix) {
                continue;
            }
            if let Some(spec) = specs.iter().find(|v| s(v, "id") == &key[prefix.len()..]) {
                ensure!(
                    p.kind == s(spec, "kind"),
                    "Keep the type of {} or give the new control a different ID",
                    p.label
                );
                if p.kind != "text" {
                    let fits =
                        |v: f64| v >= n(spec, "min", p.min) - 1e-6 && v <= n(spec, "max", p.max) + 1e-6;
                    ensure!(
                        fits(p.track.initial) && p.track.keys.iter().all(|k| fits(k.value)),
                        "The new range for {} would clip existing values",
                        p.label
                    );
                }
            } else {
                let used = !p.track.keys.is_empty()
                    || p.track.locked
                    || (p.track.initial - n(&p.meta, "start", 0.)).abs() > 1e-8
                    || p.kind == "text" && p.track.text != s(&p.meta, "text");
                ensure!(
                    !used,
                    "Keep the edited control {} or reset it before reloading",
                    p.label
                );
            }
        }
        self.order.retain(keep);
        self.props.retain(|k, _| keep(k));
        for p in specs {
            let key = format!("{prefix}{}", s(p, "id"));
            let track = self
                .prop(&key)
                .filter(|v| v.kind == s(p, "kind"))
                .map(|v| v.track.clone());
            self.add_control(&key, p, track);
        }
        Ok(())
    }
}
impl Project {
    pub fn uses(&self, id: &str) -> usize {
        self.sources
            .iter()
            .flat_map(|x| &x.layers)
            .filter(|l| l.media_ids().any(|a| a == id))
            .count()
            + self
                .assets
                .iter()
                .filter(|a| s(a, "kind") == "material" && crate::surface::asset_refs(a).any(|k| k == id))
                .count()
            + arr(&self.seq, "layerCuts")
                .iter()
                .filter(|r| s(r, "assetId") == id)
                .count()
    }
    pub fn forget(&mut self, id: &str) -> Result<()> {
        ensure!(self.asset(id).is_some(), "Asset not found");
        ensure!(self.uses(id) == 0, "Remove all uses of this asset first");
        self.assets.retain(|x| s(x, "id") != id);
        Ok(())
    }
    pub fn reload(&mut self, root: &Path, id: &str) -> Result<()> {
        let old = self.asset(id).context("Asset not found")?;
        ensure!(
            s(old, "kind") != "material",
            "Edit the material in the Inspector. Use Import to add a changed .rekalamat as a new material."
        );
        if s(old, "kind") == "video" {
            self.asset_file(root, old)?;
            return Ok(());
        }
        let path = resolve(root, s(old, "path"))?;
        let mut updated = media::analyze(&path)?;
        updated["hash"] = json!(media::digest(&path)?);
        updated["path"] = old["path"].clone();
        self.replace_library_file(id, updated)
    }

    /// Reload and recovery preserve the same layer, rig, shader and animation constraints.
    pub(crate) fn replace_library_file(&mut self, id: &str, mut updated: Value) -> Result<()> {
        let old = self.asset(id).context("Asset not found")?;
        ensure!(
            s(old, "kind") == s(&updated, "kind")
                && s(old, "scriptType") == s(&updated, "scriptType")
                && extensions::scripted(old) == extensions::scripted(&updated),
            "The file type changed. Import it separately."
        );
        if s(old, "kind") == "model" && self.uses(id) > 0 {
            self.check_reloaded_model(id, &updated)?;
            ensure!(
                old["joints"] == updated["joints"] && old["morphs"] == updated["morphs"],
                "The rig structure changed. Import the changed model separately to keep existing animation."
            );
        }
        for key in ["name", "id", "folder"] {
            if let Some(v) = old.get(key) {
                updated[key] = v.clone();
            }
        }
        let mut candidate = self.clone();
        if s(old, "kind") == "script" {
            for sc in &mut candidate.sources {
                if !sc.layers.iter().any(|l| l.media_ids().any(|a| a == id)) {
                    continue;
                }
                for l in &mut Arc::make_mut(sc).layers {
                    if l.asset == id {
                        Arc::make_mut(l).refresh_parameters(&updated, false)?;
                    }
                    if s(&l.meta, "lookId") == id {
                        Arc::make_mut(l).refresh_parameters(&updated, true)?;
                    }
                }
            }
        }
        *candidate
            .assets
            .iter_mut()
            .find(|x| s(x, "id") == id)
            .context("Asset missing")? = Arc::new(updated);
        if s(old, "scriptType") == "surface" && b(old, "gpu") {
            candidate.refresh_surface_schema(self, id)?;
        }
        *self = candidate;
        Ok(())
    }
    pub fn create_script(&mut self, root: &Path, kind: &str, title: &str) -> Result<String> {
        ensure!(
            valid_name(title) && slug(title) == title,
            "Choose a valid file name"
        );
        let bytes = fs::read(extensions::template(kind)?)?;
        self.create_source(root, title, "Scripts", "py", &bytes)
    }
    pub fn create_look(&mut self, root: &Path, kind: &str, title: &str) -> Result<String> {
        ensure!(
            valid_name(title) && slug(title) == title,
            "Choose a valid file name"
        );
        let text = crate::material::portable::template(kind)?;
        self.create_source(root, title, "Looks", "rekalalook", text.as_bytes())
    }
    fn create_source(
        &mut self,
        root: &Path,
        title: &str,
        dir: &str,
        ext: &str,
        bytes: &[u8],
    ) -> Result<String> {
        use std::io::Write;
        let folder = root.join("Assets").join(dir);
        media::ensure_folder(root, &folder)?;
        let rel = format!("Assets/{dir}/{title}.{ext}");
        ensure!(
            !self
                .assets
                .iter()
                .any(|a| s(a, "path").eq_ignore_ascii_case(&rel)),
            "Choose an unused file name"
        );
        let path = folder.join(format!("{title}.{ext}"));
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .context("Choose an unused file name")?;
        out.write_all(bytes)?;
        out.sync_all()?;
        drop(out);
        let mut info = media::analyze(&path)?;
        info["hash"] = json!(media::digest(&path)?);
        info["path"] = json!(rel);
        let id = s(&info, "id").to_owned();
        self.assets.push(Arc::new(info));
        Ok(id)
    }
}
impl Editor {
    pub fn forget_asset(&mut self, id: &str) -> Result<()> {
        self.edit("Forget asset", |p, _, _| p.forget(id))
    }
    pub fn reload_asset(&mut self, id: &str) -> Result<()> {
        let root = self.root.clone();
        self.edit("Reload asset", |p, _, _| p.reload(&root, id))
    }
}
