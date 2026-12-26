// SPDX-License-Identifier: MPL-2.0
use super::archive::{self, Progress};
use super::*;
use crate::{editor::Editor, media};
use std::{
    path::PathBuf,
    sync::{atomic::Ordering, mpsc},
};
use tempfile::NamedTempFile;

enum Complete {
    Export {
        stage: NamedTempFile,
        path: PathBuf,
        bytes: u64,
    },
    Import(Box<archive::Import>),
}
struct Running {
    id: String,
    revision: u64,
    root: PathBuf,
    import: bool,
    recv: mpsc::Receiver<Result<Complete>>,
    control: Arc<Progress>,
}
impl Drop for Running {
    fn drop(&mut self) {
        self.control.cancel.store(true, Ordering::Release);
    }
}
#[derive(Default)]
pub struct Transfers {
    job: Option<Running>,
    pub ticket: String,
    pub result: Value,
}
impl Transfers {
    pub fn active(&self) -> bool {
        self.job.is_some()
    }
    pub fn percent(&self) -> usize {
        self.job.as_ref().map_or_else(
            || int(&self.result, "progress", 0) as usize,
            |j| j.control.pct.load(Ordering::Acquire),
        )
    }
    pub fn importing(&self) -> bool {
        self.job.as_ref().is_some_and(|v| v.import)
    }
    pub fn cancel(&mut self, ticket: &str) -> Result<()> {
        ensure!(
            self.active() && self.ticket == ticket,
            "Use the current transfer ticket"
        );
        self.job = None;
        self.result = json!({"ticket":ticket,"state":"cancelled"});
        Ok(())
    }
    fn start(
        &mut self,
        e: &Editor,
        import: bool,
        work: impl FnOnce(&Progress) -> Result<Complete> + Send + 'static,
    ) -> Result<Value> {
        ensure!(
            e.is_open() && !e.in_gesture() && e.proposal.is_none() && !self.active(),
            "Finish the current edit or transfer first"
        );
        ensure!(
            !e.focus.playing,
            "Pause playback before starting a package transfer"
        );
        let (send, recv) = mpsc::sync_channel(1);
        let control = Arc::new(Progress::new());
        let signal = control.clone();
        std::thread::Builder::new()
            .name("package".into())
            .spawn(move || {
                let _ = send.send(work(&signal));
            })?;
        self.ticket = uid("transfer");
        self.job = Some(Running {
            id: e.project.id.clone(),
            root: e.root.clone(),
            revision: e.revision,
            recv,
            control,
            import,
        });
        self.result = json!({"ticket":self.ticket,"state":"working","progress":0});
        Ok(self.result.clone())
    }
    pub fn launch_export(&mut self, e: &Editor, bundle: Bundle, path: PathBuf) -> Result<Value> {
        ensure!(
            path.extension()
                .is_some_and(|v| v.eq_ignore_ascii_case("rekalapackage")),
            "Use the .rekalapackage extension"
        );
        ensure!(
            !path.exists(),
            "A package with this name already exists. Choose another filename."
        );
        let root = e.root.clone();
        let bytes = bundle.bytes();
        self.start(e, false, move |signal| {
            let stage = archive::write_archive(bundle, &root, &path, signal)?;
            Ok(Complete::Export { stage, path, bytes })
        })
    }
    pub fn launch_import(&mut self, e: &Editor, index: archive::Index, path: PathBuf) -> Result<Value> {
        let root = e.root.clone();
        let doc = e.project.clone();
        self.start(e, true, move |signal| {
            Ok(Complete::Import(Box::new(archive::read_archive(
                index, &path, &doc, &root, signal,
            )?)))
        })
    }
    fn complete(e: &mut Editor, job: &Running, done: Complete) -> Result<Value> {
        match done {
            Complete::Import(import) => {
                ensure!(
                    e.revision == job.revision,
                    "The project changed during the import. Inspect the package again."
                );
                merge::commit(e, *import)
            }
            Complete::Export { stage, path, bytes } => {
                let rel = path
                    .strip_prefix(&e.root)
                    .ok()
                    .map(|p| p.to_string_lossy().replace('\\', "/"));
                stage.persist_noclobber(&path).map_err(|err| err.error)?;
                Ok(json!({"path":rel,"bytes":bytes,"undoSteps":0}))
            }
        }
    }
    pub fn poll(&mut self, e: &mut Editor) -> bool {
        let Some(job) = &self.job else { return false };
        if !e.is_open() || job.id != e.project.id || job.root != e.root {
            *self = Self::default();
            return false;
        }
        self.result["progress"] = json!(self.percent());
        if job.import && (e.in_gesture() || e.proposal.is_some() || e.focus.playing) {
            self.result["state"] = json!("waiting");
            return false;
        }
        self.result["state"] = json!("working");
        let result = match job.recv.try_recv() {
            Ok(done) => done.and_then(|finished| Self::complete(e, job, finished)),
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(anyhow::anyhow!("The package worker stopped unexpectedly"))
            }
        };
        self.job = None;
        self.result = match result {
            Ok(mut info) => {
                info["state"] = json!("done");
                info["progress"] = json!(100);
                info
            }
            Err(err) => json!({"state":"failed","error":format!("{err:#}")}),
        };
        self.result["ticket"] = json!(self.ticket);
        true
    }
    pub fn handle(&mut self, e: &mut Editor, v: &Value) -> Result<Value> {
        let op = s(v, "op");
        let action = s(v, "action");
        if matches!(op, "package_status" | "cancel_package") {
            let ticket = s(v, "ticket");
            ensure!(
                !ticket.is_empty() && ticket == self.ticket,
                "Use the latest package ticket"
            );
            if op == "cancel_package" {
                self.cancel(ticket)?;
            } else {
                self.poll(e);
            }
            ensure!(
                s(&self.result, "state") != "failed",
                "{}",
                s(&self.result, "error")
            );
            return Ok(self.result.clone());
        }
        ensure!(!self.active(), "Finish or cancel the current package transfer");
        let choice = Choice::read(v, "sources", "assets")?;
        if op == "export_package" {
            let item = Bundle::from_project(&e.project, &e.root, &choice, &e.lib)?;
            if action == "inspect" {
                return Ok(json!({"contents":item.summary()}));
            }
            ensure!(action == "export", "Use inspect or export");
            let name = package_name(s(v, "name"))?;
            let dest = e.root.join("Exports");
            media::ensure_folder(&e.root, &dest)?;
            self.launch_export(e, item, dest.join(name))
        } else {
            ensure!(op == "import_package", "Unknown package operation");
            let path = resolve(&e.root, s(v, "path"))?;
            let index = inspect(&path, &choice, &e.lib)?;
            ensure!(
                s(v, "digest").is_empty() || s(v, "digest").eq_ignore_ascii_case(&index.digest),
                "The package changed since inspection"
            );
            if action == "inspect" {
                return Ok(json!({"digest":index.digest,"contents":index.bundle.summary()}));
            }
            ensure!(action == "import", "Use inspect or import");
            self.launch_import(e, index, path)
        }
    }
}
