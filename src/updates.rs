// SPDX-License-Identifier: MPL-2.0
//! Windows stable updates. No editor document, bridge, or CLI can schedule
//! an install. The desktop owns consent and receives an already verified,
//! locked installer after the user's explicit restart request.
mod cache;
mod feed;
mod install;
mod transfer;

use anyhow::{Context, Result, ensure};
use crossbeam_channel::{Receiver, TryRecvError, bounded};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::Duration;

pub use feed::Verified;
pub use install::{Prepared, installed};
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

pub struct Check {
    pub latest: Option<Verified>,
    pub ready: bool,
    pub refresh: Duration,
    pub warning: Option<String>,
}

pub enum Task {
    Check { force: bool },
    Download(Verified),
    Prepare(Verified),
}

pub enum Outcome {
    Checked(Check),
    Downloaded,
    Prepared(Prepared),
}

#[derive(Default)]
struct Progress {
    bytes: AtomicU64,
    stop: AtomicBool,
}

impl Progress {
    fn cancel(&self) {
        self.stop.store(true, Ordering::Release);
    }
    fn check(&self) -> Result<()> {
        ensure!(!self.stop.load(Ordering::Acquire), "Cancelled");
        Ok(())
    }
    fn set(&self, n: u64) {
        self.bytes.store(n, Ordering::Relaxed);
    }
}

pub struct Job {
    progress: Arc<Progress>,
    result: Receiver<Result<Outcome>>,
}

impl Job {
    pub fn start(task: Task) -> Result<Self> {
        let (tx, result) = bounded(1);
        let progress = Arc::new(Progress::default());
        let signal = progress.clone();
        std::thread::Builder::new()
            .name("rekala-update".into())
            .spawn(move || {
                let work = || {
                    signal.check()?;
                    let local = cache::Cache::local()?;
                    match task {
                        Task::Check { force } => Ok(Outcome::Checked(local.check(force, &signal)?)),
                        Task::Download(release) => {
                            local.download(&release, &signal)?;
                            Ok(Outcome::Downloaded)
                        }
                        Task::Prepare(release) => Ok(Outcome::Prepared(local.prepare(&release, &signal)?)),
                    }
                };
                let _ = tx.send(work());
            })
            .context("Could not start the update check")?;
        Ok(Self { progress, result })
    }
    pub fn cancel(&self) {
        self.progress.cancel();
    }
    pub fn bytes(&self) -> u64 {
        self.progress.bytes.load(Ordering::Relaxed)
    }
    pub fn poll(&self) -> Option<Result<Outcome>> {
        match self.result.try_recv() {
            Ok(value) => Some(value),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(anyhow::anyhow!("The update check stopped"))),
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}
