// SPDX-License-Identifier: MPL-2.0
//! Watch imported files off the UI and render threads. Replacing a file is a
//! dependency change, not an editor transaction or an implicit script approval.
use super::*;
use crossbeam_channel::{Receiver, Sender, bounded};
use std::time::SystemTime;

struct Scan {
    root: PathBuf,
    project: Arc<Project>,
}
type Stamp = Option<(SystemTime, u64)>;
pub(super) struct Watch {
    submit: Sender<Scan>,
    changed: Receiver<PathBuf>,
    last: Option<Instant>,
    last_version: Option<(PathBuf, u64, usize)>,
}
impl Watch {
    pub fn new(ctx: &egui::Context) -> Result<Self> {
        let (submit, jobs) = bounded::<Scan>(1);
        let (events, changed) = bounded(2);
        let handle = ctx.clone();
        std::thread::Builder::new()
            .name("Media file changes".to_string())
            .spawn(move || {
                let mut previous = HashMap::<PathBuf, Stamp>::new();
                let mut root = PathBuf::new();
                while let Ok(job) = jobs.recv() {
                    if root != job.root {
                        root = job.root;
                        previous.clear();
                    }
                    let mut files = HashMap::new();
                    let mut reload = false;
                    for asset in &job.project.assets {
                        let path = s(asset, "path");
                        let Ok(key) = relative(path) else { continue };
                        let stamp = resolve(&root, path)
                            .ok()
                            .and_then(|p| p.metadata().ok())
                            .and_then(|m| Some((m.modified().ok()?, m.len())));
                        reload |= previous.get(&key).is_some_and(|old| *old != stamp);
                        files.insert(key, stamp);
                    }
                    previous = files;
                    if reload {
                        let _ = events.try_send(root.clone());
                        handle.request_repaint();
                    }
                }
            })?;
        Ok(Self {
            submit,
            changed,
            last: None,
            last_version: None,
        })
    }
    pub fn changed(&mut self, e: &Editor) -> bool {
        if (self.last_version.as_ref().is_none_or(|(path, rev, count)| {
            path != &e.root || *rev != e.revision || *count != e.project.assets.len()
        }) || self
            .last
            .is_none_or(|at| at.elapsed() >= Duration::from_millis(540)))
            && self
                .submit
                .try_send(Scan {
                    root: e.root.clone(),
                    project: e.project.clone(),
                })
                .is_ok()
        {
            self.last_version = Some((e.root.clone(), e.revision, e.project.assets.len()));
            self.last = Some(Instant::now());
        }
        self.changed.try_iter().any(|root| root == e.root)
    }
}
