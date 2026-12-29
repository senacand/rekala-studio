// SPDX-License-Identifier: MPL-2.0
//! Stream frames directly from the renderer. A blocked OS pipe cannot poll
//! cancellation, so a scoped monitor owns the child while we write. Dropping
//! the child closes the pipe and lets the render worker return normally.
use super::{DIAGNOSTICS, Running, bounded_read};
use anyhow::{Context, Result, bail, ensure};
use crossbeam_channel::{RecvTimeoutError, bounded};
use parking_lot::Mutex;
use std::{
    io::{self, Write},
    process::{ChildStdin, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const POLL: Duration = Duration::from_millis(50);
const WRITE_LIMIT: Duration = Duration::from_secs(60);
// FFmpeg may rewrite the entire file to move its index to the front.
const FINALIZE_LIMIT: Duration = Duration::from_secs(15 * 60);

pub(crate) struct EncoderPipe<'a> {
    input: ChildStdin,
    started: &'a Mutex<Option<Instant>>,
}
impl Write for EncoderPipe<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        *self.started.lock() = Some(Instant::now());
        let result = self.input.write(data);
        *self.started.lock() = None;
        result
    }
    fn flush(&mut self) -> io::Result<()> {
        self.input.flush()
    }
}

pub(crate) fn encode(
    cmd: &mut Command,
    cancelled: impl Fn() -> bool + Sync,
    frames: impl FnOnce(&mut EncoderPipe<'_>) -> Result<()>,
) -> Result<()> {
    ensure!(!cancelled(), "Cancelled");
    let mut job = Running(
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to launch the encoder")?,
    );
    let input = job.0.stdin.take().context("Video pipe unavailable")?;
    let errors = job.0.stderr.take().context("Missing encoder diagnostics")?;
    let report = thread::Builder::new()
        .name("Encoder diagnostics".into())
        .spawn(move || bounded_read(errors, DIAGNOSTICS))?;

    let started = Mutex::new(None);
    let (mut job, written) = thread::scope(|scope| -> Result<_> {
        let (end, done) = bounded::<()>(0);
        let started = &started;
        let stop = &cancelled;
        let monitor = thread::Builder::new()
            .name("Encoder monitor".into())
            .spawn_scoped(scope, move || -> Result<_> {
                while matches!(done.recv_timeout(POLL), Err(RecvTimeoutError::Timeout)) {
                    ensure!(!stop(), "Cancelled");
                    // Only time writes. Slow rendering and time between frames
                    // say nothing about whether the encoder is responding.
                    ensure!(
                        started.lock().is_none_or(|t: Instant| t.elapsed() < WRITE_LIMIT),
                        "Encoder stopped receiving frames"
                    );
                }
                Ok(job)
            })?;
        let result = frames(&mut EncoderPipe { input, started });
        drop(end);
        let job = monitor
            .join()
            .map_err(|_| anyhow::anyhow!("Encoder monitor stopped"))??;
        Ok((job, result))
    })?;

    let start = Instant::now();
    let status = loop {
        ensure!(!cancelled(), "Cancelled");
        if let Some(code) = job.0.try_wait()? {
            break Some(code);
        }
        if written.is_err() {
            break None;
        }
        ensure!(
            start.elapsed() < FINALIZE_LIMIT,
            "Encoder timed out while finishing the file"
        );
        thread::sleep(POLL);
    };
    drop(job);
    let diagnostics = report
        .join()
        .map_err(|_| anyhow::anyhow!("Lost encoder diagnostics"))??;
    // An input error can close the pipe before the encoder has seen a frame.
    // Preserve the actionable file and frame, ahead of any resulting stderr.
    if written.as_ref().is_err_and(|e| !e.is::<io::Error>()) {
        return written;
    }
    if !diagnostics.is_empty() && !status.is_some_and(|s| s.success()) {
        bail!(
            "Encoder error. {}",
            String::from_utf8_lossy(&diagnostics)
                .chars()
                .take(1500)
                .collect::<String>()
        );
    }
    written?;
    ensure!(
        status.is_some_and(|s| s.success()),
        "The encoder closed unexpectedly"
    );
    Ok(())
}
