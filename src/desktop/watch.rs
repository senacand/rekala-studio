// SPDX-License-Identifier: MPL-2.0
//! Watch imported files off the UI and render threads. Replacing a file is a
//! dependency change, not an editor transaction or an implicit script approval.
use super::*;
use crossbeam_channel::{Receiver, Sender, bounded};
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::SystemTime,
};

#[derive(Clone)]
struct Scan {
    generation: u64,
    root: PathBuf,
    project: Arc<Project>,
}
type Stamp = Option<(SystemTime, u64, Option<SystemTime>)>;
struct Report {
    generation: u64,
    opened: bool,
    root: PathBuf,
    project: String,
    issues: HashMap<String, (media::MediaState, String)>,
    refresh: bool,
    revoked: Vec<String>,
}
pub(super) struct Watch {
    generation: u64,
    offer_review: bool,
    pub version: u64,
    submit: Sender<Scan>,
    changed: Receiver<Report>,
    issues: HashMap<String, (media::MediaState, String)>,
    project: String,
    revoked: Vec<String>,
    last: Option<Instant>,
    last_version: Option<(PathBuf, u64, usize)>,
}
impl Watch {
    pub fn new(ctx: &egui::Context) -> Result<Self> {
        let (submit, jobs) = bounded::<Scan>(1);
        let (events, changed) = bounded(2);
        // An old, multi-gigabyte project copy can require a full checksum once.
        // That read must not delay a disconnected-drive warning or script revocation.
        let (verify, pending) = bounded::<Scan>(1);
        let finished = Arc::new(AtomicU64::new(u64::MAX));
        let completed = finished.clone();
        std::thread::Builder::new()
            .name("Verify managed footage".into())
            .spawn(move || {
                while let Ok(scan) = pending.recv() {
                    for asset in &scan.project.assets {
                        let _ = scan.project.verify_managed(&scan.root, asset);
                    }
                    completed.store(scan.generation, Ordering::Release);
                }
            })?;
        let handle = ctx.clone();
        std::thread::Builder::new()
            .name("Media file changes".to_string())
            .spawn(move || {
                let mut previous = HashMap::<String, (PathBuf, Stamp)>::new();
                let mut prior_issues = HashMap::new();
                let mut project = String::new();
                let mut root = PathBuf::new();
                let mut generation = None;
                let mut checking_open = false;
                let mut verify_pending = false;
                while let Ok(job) = jobs.recv() {
                    let checked = finished.load(Ordering::Acquire) == job.generation;
                    let opened =
                        generation != Some(job.generation) || root != job.root || project != job.project.id;
                    generation = Some(job.generation);
                    if opened {
                        checking_open = true;
                        root.clone_from(&job.root);
                        project = job.project.id.clone();
                        previous.clear();
                        prior_issues.clear();
                    }
                    let mut files = HashMap::new();
                    let mut issues = HashMap::new();
                    let mut refresh = false;
                    let mut revoked = Vec::new();
                    for asset in &job.project.assets {
                        let id = s(asset, "id");
                        let path = job.project.asset_location(&root, asset).unwrap_or_default();
                        let stamp = path
                            .metadata()
                            .ok()
                            .and_then(|m| Some((m.modified().ok()?, m.len(), m.created().ok())));
                        let item = (path, stamp);
                        refresh |= previous.get(id).is_some_and(|old| *old != item);
                        let status = job.project.media_state(&root, asset);
                        if status != media::MediaState::Ready {
                            let location = job
                                .project
                                .expected_file(&root, asset)
                                .map(|p| pretty_path(&p))
                                .unwrap_or_else(|_| media::links::file_label(asset).to_owned());
                            issues.insert(id.to_owned(), (status, location));
                        }
                        if status != media::MediaState::Ready
                            && job.project.grants.withdraw_changed(&root, asset)
                        {
                            revoked.push(
                                s(asset, "path")
                                    .rsplit(['/', '\\'])
                                    .next()
                                    .unwrap_or(id)
                                    .to_owned(),
                            );
                        }
                        files.insert(id.to_owned(), item);
                    }
                    verify_pending |= opened || previous != files;
                    if verify_pending && verify.try_send(job.clone()).is_ok() {
                        verify_pending = false;
                    }
                    // Show one review on open, including changes found by the
                    // slower digest pass. Later changes update the header only.
                    let offer = checking_open && !issues.is_empty();
                    if offer || checked {
                        checking_open = false;
                    }
                    refresh |= prior_issues != issues || !revoked.is_empty();
                    if opened || refresh {
                        let report = Report {
                            generation: job.generation,
                            opened: offer,
                            root: root.clone(),
                            project: project.clone(),
                            issues: issues.clone(),
                            refresh,
                            revoked,
                        };
                        if events.send(report).is_err() {
                            break;
                        }
                        handle.request_repaint();
                    }
                    previous = files;
                    prior_issues = issues;
                }
            })?;
        Ok(Self {
            generation: 0,
            offer_review: false,
            version: 0,
            submit,
            changed,
            issues: HashMap::new(),
            project: String::new(),
            revoked: Vec::new(),
            last: None,
            last_version: None,
        })
    }
    pub fn opened(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.issues.clear();
        self.offer_review = false;
        self.last_version = None;
    }
    pub fn count(&self) -> usize {
        self.issues.len()
    }
    pub fn rescan(&mut self) {
        self.last_version = None;
    }
    pub fn offer_review(&mut self) -> bool {
        std::mem::take(&mut self.offer_review) && !self.issues.is_empty()
    }
    pub fn state(&self, id: &str) -> media::MediaState {
        self.issues
            .get(id)
            .map_or(media::MediaState::Ready, |(state, _)| *state)
    }
    pub fn issue(&self, id: &str) -> Option<&(media::MediaState, String)> {
        self.issues.get(id)
    }
    pub fn script_notice(&self) -> Option<String> {
        match self.revoked.as_slice() {
            [] => None,
            [one] => Some(format!(
                "Python disabled for {one} · Reload and review in Scripts"
            )),
            files => Some(format!(
                "{} Python files changed · Reload and review in Scripts",
                files.len()
            )),
        }
    }
    pub fn message(&self) -> &'static str {
        if self
            .issues
            .values()
            .any(|(v, _)| *v == media::MediaState::Changed)
        {
            "File changed · Open Media issues"
        } else if !self.issues.is_empty() {
            "Missing media · Open Media issues"
        } else {
            "Media updated on disk"
        }
    }
    pub fn changed(&mut self, e: &Editor) -> bool {
        if self.project != e.project.id
            || self
                .last_version
                .as_ref()
                .is_some_and(|(path, _, _)| path != &e.root)
        {
            self.opened();
            self.project = e.project.id.clone();
        }
        if (self.last_version.as_ref().is_none_or(|(path, rev, count)| {
            path != &e.root || *rev != e.revision || *count != e.project.assets.len()
        }) || self
            .last
            .is_none_or(|at| at.elapsed() >= Duration::from_millis(540)))
            && self
                .submit
                .try_send(Scan {
                    generation: self.generation,
                    root: e.root.clone(),
                    project: e.project.clone(),
                })
                .is_ok()
        {
            self.last_version = Some((e.root.clone(), e.revision, e.project.assets.len()));
            self.last = Some(Instant::now());
        }
        let mut refresh = false;
        self.revoked.clear();
        for report in self.changed.try_iter() {
            if report.generation == self.generation && report.root == e.root && report.project == e.project.id
            {
                self.offer_review |= report.opened && !report.issues.is_empty();
                self.revoked.extend(report.revoked);
                self.issues = report.issues;
                self.version = self.version.wrapping_add(1);
                refresh |= report.refresh;
            }
        }
        refresh
    }
}
