// SPDX-License-Identifier: MPL-2.0
//! In-app proposal review uses the same sampling and renderer as review_scene
//! and review_set. No review file, persistent project state or JPEG is needed.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Comparison {
    worker: Option<JoinHandle<Result<RgbImage>>>,
    cancel: Arc<AtomicBool>,
    pub paired: bool,
    pub frames: usize,
}
impl Comparison {
    pub fn start(e: &Editor, token: &str, gpu: Gpu) -> Result<Self> {
        let (_, draft) = proposals::pending(e)
            .filter(|(id, _)| id == token)
            .context("Proposal expired")?;
        let doc = draft.project.clone();
        let scope = Scope::resolve(&doc, s(&draft.report, "source"))?;
        let scene = doc.source(&scope.source).context("Missing draft scene")?;
        let set = scene.is_set;
        let args = draft.report["review"].clone();
        let sampling = Sampling::new(&doc, Some(&e.project), scene, &scope, &args, draft.focus.time)?;
        let frames = sampling.frames.len();
        let paired = e.project.source(&scope.source).is_some_and(|original| {
            original.is_set == set
                && original.dimensions(&e.project) == scene.dimensions(&doc)
                && sampling.frames.iter().all(|&f| (0..original.ticks).contains(&f))
        });
        let plan = Plan {
            doc,
            scope,
            root: e.root.clone(),
            args,
            compare: paired.then(|| e.project.clone()),
            baseline: None,
            revision: e.revision,
            sampling: Some(sampling),
            guide: Guide::OFF,
            draft_name: draft.label.clone(),
            take: if paired { "compare" } else { "draft" },
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let guard = cancel.clone();
        let worker = std::thread::Builder::new()
            .name("Review proposed changes".into())
            .spawn(move || {
                let (_, picture) = plan.render_grid(gpu, set, Some(&guard))?;
                picture.context("No preview frames are available")
            })?;
        Ok(Self {
            worker: Some(worker),
            cancel,
            paired,
            frames,
        })
    }
    pub fn poll(&mut self) -> Option<Result<RgbImage>> {
        if !self.worker.as_ref()?.is_finished() {
            return None;
        }
        Some(
            self.worker
                .take()?
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("The comparison renderer stopped unexpectedly"))),
        )
    }
}
impl Drop for Comparison {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
