// SPDX-License-Identifier: MPL-2.0
//! File inspection happens off the UI thread. Metadata joins the live document in
//! one edit after every file has passed inspection. Project files remain owned by the artist.
use crate::{editor::Editor, extensions, media, model::*};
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

struct Pending {
    progress: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    root: PathBuf,
    project: String,
    rx: mpsc::Receiver<Result<Vec<Value>>>,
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
}
impl Imports {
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
    }
    pub fn start(&mut self, e: &Editor, paths: Vec<PathBuf>) -> Result<String> {
        ensure!(e.is_open() && !paths.is_empty(), "Choose files to import");
        ensure!(self.job.is_none(), "A media import is in progress");
        ensure!(paths.len() <= 1000, "Import at most 1,000 assets at once");
        let (tx, rx) = mpsc::channel();
        let root = e.root.clone();
        let progress = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let job = Pending {
            root: root.clone(),
            project: e.project.id.clone(),
            progress: progress.clone(),
            stop: stop.clone(),
            rx,
        };
        std::thread::Builder::new()
            .name("Media library".into())
            .spawn(move || {
                let work = || -> Result<Vec<Value>> {
                    let mut files = vec![];
                    for (i, path) in paths.iter().enumerate() {
                        let asset = media::import_with(path, &root, &|done| {
                            ensure!(!stop.load(Ordering::Relaxed), "Import cancelled");
                            progress.store(((i * 100 + done) / paths.len()).min(99), Ordering::Relaxed);
                            Ok(())
                        })
                        .with_context(|| format!("Import {}", path.display()))?;
                        files.push(asset);
                    }
                    Ok(files)
                };
                let _ = tx.send(work());
            })?;
        self.job = Some(job);
        self.ticket = uid("import");
        self.ids.clear();
        self.failure.clear();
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
        let Some(job) = &self.job else { return false };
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
            Ok(x) => x,
        };
        let root = job.root.clone();
        self.job = None;
        match result.and_then(|files| {
            e.edit("Import media", |p, _, _| {
                let mut files = files;
                files.sort_by_key(|file| s(file, "kind") == "material");
                files.into_iter().map(|file| p.register(file, &root)).collect()
            })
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
        let path = resolve(root, s(old, "path"))?;
        let mut updated = media::analyze(&path)?;
        ensure!(
            s(old, "kind") == s(&updated, "kind") && s(old, "scriptType") == s(&updated, "scriptType"),
            "The file type changed. Import it separately."
        );
        if s(old, "kind") == "model" && self.uses(id) > 0 {
            self.check_reloaded_model(id, &updated)?;
            ensure!(
                old["joints"] == updated["joints"] && old["morphs"] == updated["morphs"],
                "The rig structure changed. Import the changed model separately to keep existing animation."
            );
        }
        updated["hash"] = json!(media::digest(&path)?);
        for key in ["name", "path", "id", "folder"] {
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
