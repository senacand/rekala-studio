// SPDX-License-Identifier: MPL-2.0
//! Material preparation is independent of the timeline and document history.
use super::*;
use crossbeam_channel::{Receiver, TryRecvError, bounded};
use rekala_studio::material::legacy;

#[derive(Default)]
pub(super) struct Preparation {
    job: Option<Receiver<Result<usize>>>,
    pub available: bool,
    root: PathBuf,
    fingerprint: u64,
    revision: u64,
    forced: bool,
}

impl Preparation {
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
}
impl App {
    pub(super) fn prepare_looks(&mut self, force: bool) -> Result<()> {
        if !self.e.is_open() {
            self.shaders = Preparation::default();
            return Ok(());
        }
        if self.shaders.busy() {
            ensure!(!force, "Rekala Looks are already being prepared");
            return Ok(());
        }
        let assets = &self.e.project.assets;
        let mut h = std::hash::DefaultHasher::new();
        use std::hash::{Hash, Hasher};
        let mut n = 0;
        for a in assets.iter().filter(|a| legacy::supported(a)) {
            s(a, "path").hash(&mut h);
            s(a, "hash").hash(&mut h);
            n += 1;
        }
        let hash = h.finish();
        let current = &mut self.shaders;
        current.revision = self.e.revision;
        if !force && current.root == self.e.root && current.fingerprint == hash {
            return Ok(());
        }
        current.root = self.e.root.clone();
        current.fingerprint = hash;
        if n == 0 {
            current.available = false;
            return Ok(());
        }
        let folder = self.e.root.clone();
        let project = self.e.project.clone();
        current.forced = force;
        current.available = folder.join("Source/Materials").is_dir();
        if !current.available && !force {
            return Ok(());
        }
        let (tx, rx) = bounded(1);
        std::thread::Builder::new()
            .name("Prepare Rekala Looks".into())
            .spawn(move || {
                let _ = tx.send(legacy::prepare(&folder, &project, force));
            })?;
        current.job = Some(rx);
        Ok(())
    }
    pub(super) fn check_looks(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.shaders.job {
            let result = match job.try_recv() {
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(28));
                    return;
                }
                Err(TryRecvError::Disconnected) => Err(anyhow::anyhow!(
                    "Rekala Look preparation stopped. Choose File > Rebuild Rekala Looks to retry."
                )),
                Ok(msg) => msg,
            };
            self.shaders.job = None;
            if self.shaders.root != self.e.root {
                return;
            }
            if !matches!(result, Ok(0)) {
                self.e.epoch = self.e.epoch.wrapping_add(1);
                self.job.forget_frame();
                self.preview.invalidate_media();
                if let Some(shot) = self.shot.as_mut() {
                    shot.invalidate_media();
                }
                self.tiles.invalidate_media();
            }
            match result {
                Err(e) => self.notify(&format!("{e:#}"), true),
                Ok(0) if !self.shaders.forced => (),
                Ok(0) => self.notify("All Rekala Looks are ready", false),
                Ok(1) => self.notify("Prepared 1 Rekala Look", false),
                Ok(n) => self.notify(&format!("Prepared {n} Rekala Looks"), false),
            }
        }
        if self.e.is_open() && (self.shaders.revision != self.e.revision || self.shaders.root != self.e.root)
        {
            let res = self.prepare_looks(false);
            self.finish(res);
        }
    }
}
