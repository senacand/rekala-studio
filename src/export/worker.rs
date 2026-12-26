// SPDX-License-Identifier: MPL-2.0
//! Keep one worker warm for consecutive MCP frame requests on the same
//! immutable document. A rendezvous has no backlog. A frame that arrives as
//! the worker is retiring starts a fresh worker instead of getting lost.
use super::*;
use crossbeam_channel::{Sender, bounded};
use std::{sync::Weak, thread, time::Duration};

#[derive(Clone)]
pub(super) struct Session {
    owner: Weak<Project>,
    root: PathBuf,
    device: wgpu::Device,
    tx: Sender<Box<Task>>,
}

pub(super) struct Task {
    pub job: Job,
    pub doc: Arc<Project>,
    pub root: PathBuf,
    pub gpu: Gpu,
    pub spec: Spec,
}

impl Session {
    fn accepts(&self, task: &Task) -> bool {
        self.root == task.root
            && self.device == task.gpu.device
            && Weak::ptr_eq(&self.owner, &Arc::downgrade(&task.doc))
    }

    pub fn submit(last: Option<&Self>, task: Task, consecutive: bool) -> Result<Option<Self>> {
        if !consecutive {
            thread::Builder::new()
                .name("Video export".into())
                .spawn(move || {
                    task.complete(&mut None);
                })?;
            return Ok(None);
        }
        let mut task = Box::new(task);
        if let Some(session) = last.filter(|s| s.accepts(&task)) {
            match session.tx.send_timeout(task, Duration::from_millis(2)) {
                Ok(()) => return Ok(Some(session.clone())),
                Err(e) => task = e.into_inner(),
            }
        }
        let (tx, rx) = bounded(0);
        let session = Self {
            owner: Arc::downgrade(&task.doc),
            root: task.root.clone(),
            device: task.gpu.device.clone(),
            tx,
        };
        thread::Builder::new()
            .name("MCP frame preview".into())
            .spawn(move || {
                let mut cache = None;
                loop {
                    if !task.complete(&mut cache) {
                        break;
                    }
                    // No document, callback or GPU asset should stay alive just
                    // because the client might eventually ask for another image.
                    drop(task);
                    let Ok(next) = rx.recv_timeout(Duration::from_secs(5)) else {
                        break;
                    };
                    task = next;
                }
            })?;
        Ok(Some(session))
    }
}

impl Task {
    fn complete(&self, cache: &mut Option<Renderer>) -> bool {
        let start = Instant::now();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.job.run(&self.doc, &self.root, &self.gpu, &self.spec, cache)
        }))
        .map_err(|_| anyhow::anyhow!("A renderer exception interrupted export. The previous file is intact."))
        .and_then(|r| r);
        let mut state = self.job.state.lock();
        state.running = false;
        state.seconds = start.elapsed().as_secs_f64();
        let ok = result.is_ok();
        state.phase = match result {
            Ok(()) => "Complete",
            Err(_) if self.job.cancelled() => "Cancelled",
            Err(e) => {
                state.error = format!("{e:#}");
                "Failed"
            }
        }
        .into();
        ok
    }
}
