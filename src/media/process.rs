// SPDX-License-Identifier: MPL-2.0
//! Lifetime of external media jobs. Every early return (timeout, cancellation,
//! bad metadata or a dropped stream) stops and reaps the child. A paused
//! decoder has no deadline until another read is actually requested.
mod output;
use anyhow::{Context, Result, ensure};
use crossbeam_channel::{Receiver, Sender, bounded};
pub(crate) use output::encode;
use std::{
    io::{self, Read},
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

const POLL: Duration = Duration::from_millis(10);
const STALL: Duration = Duration::from_secs(20);
const DIAGNOSTICS: usize = 64 * 1024;

struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn bounded_read(input: impl Read, limit: usize) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    input
        .take(limit.saturating_add(1) as u64)
        .read_to_end(&mut data)?;
    ensure!(
        data.len() <= limit,
        "Media tool exceeded its {limit} byte output limit"
    );
    Ok(data)
}

/// Drain both pipes concurrently. The caller owns cancellation checks and the
/// maximum response size (e.g. one exact PCM page or the metadata budget).
pub(crate) fn capture(
    cmd: &mut Command,
    limit: usize,
    timeout: Duration,
    poll: impl Fn() -> Result<()>,
) -> Result<Output> {
    poll()?;
    let mut job = Running(
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Could not start the media tool")?,
    );
    let stdout = job.0.stdout.take().context("Missing media output")?;
    let stderr = job.0.stderr.take().context("Missing media diagnostics")?;
    let (tx, rx) = bounded(2);
    let err = tx.clone();
    thread::Builder::new()
        .name("Media output".into())
        .spawn(move || {
            let _ = tx.send((false, bounded_read(stdout, limit)));
        })?;
    thread::Builder::new()
        .name("Media diagnostics".into())
        .spawn(move || {
            let _ = err.send((true, bounded_read(stderr, DIAGNOSTICS)));
        })?;
    let deadline = Instant::now() + timeout;
    let (mut data, mut errors) = (None, None);
    loop {
        poll()?;
        let left = deadline.saturating_duration_since(Instant::now());
        ensure!(
            !left.is_zero(),
            "Media tool timed out after {} seconds",
            timeout.as_secs_f32()
        );
        if data.is_some() && errors.is_some() {
            if let Some(status) = job.0.try_wait()? {
                return Ok(Output {
                    status,
                    stdout: data.context("Missing output")?,
                    stderr: errors.context("Missing diagnostics")?,
                });
            }
            thread::sleep(left.min(POLL));
        } else {
            match rx.recv_timeout(left.min(POLL)) {
                Ok((true, result)) => errors = Some(result?),
                Ok((false, result)) => data = Some(result?),
                Err(crossbeam_channel::RecvTimeoutError::Timeout) => (),
                Err(e) => return Err(e).context("Lost the media reader"),
            }
        }
    }
}

type Block = (Vec<u8>, usize);

/// One caller-owned buffer travels to the pipe reader and back. This keeps
/// frame memory bounded and lets video, filmstrip and waveform jobs share
/// the same timeout policy without copying pixels or using platform FFI.
pub struct DecoderPipe {
    job: Option<Running>,
    buffers: Sender<Vec<u8>>,
    ready: Receiver<io::Result<Block>>,
}
impl DecoderPipe {
    pub fn open(cmd: &mut Command) -> Result<Self> {
        let mut job = Running(
            cmd.stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .context("Could not open the decoder")?,
        );
        let mut output = job.0.stdout.take().context("Missing decoder output")?;
        let (buffers, requested) = bounded(1);
        let (frames, ready) = bounded(1);
        thread::Builder::new().name("Media pipe".into()).spawn(move || {
            while let Ok(buffer) = requested.recv() {
                if frames.send(block(&mut output, buffer)).is_err() {
                    break;
                }
            }
        })?;
        Ok(Self {
            job: Some(job),
            buffers,
            ready,
        })
    }
    pub fn read_exact(&mut self, buf: &mut Vec<u8>) -> Result<()> {
        let count = self.read_block(buf)?;
        ensure!(count == buf.len(), "The decoder ended before the next frame");
        Ok(())
    }
    pub(crate) fn read_block(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        ensure!(self.job.is_some(), "Decoder is closed");
        let result = self.request(buf);
        if result.is_err() {
            // A late reply must never be consumed as the next video frame.
            self.job.take();
        }
        result
    }
    fn request(&mut self, buf: &mut Vec<u8>) -> Result<usize> {
        self.buffers
            .send_timeout(std::mem::take(buf), STALL)
            .map_err(|_| anyhow::anyhow!("The decoder stopped accepting requests"))?;
        let (buffer, len) = self
            .ready
            .recv_timeout(STALL)
            .context("The decoder stopped responding")??;
        *buf = buffer;
        Ok(len)
    }
}

fn block(mut input: impl Read, mut buffer: Vec<u8>) -> io::Result<Block> {
    let mut count = 0;
    while count < buffer.len() {
        match input.read(&mut buffer[count..]) {
            Ok(0) => break,
            Ok(n) => count += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok((buffer, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_and_diagnostics_are_bounded() -> Result<()> {
        assert_eq!(bounded_read(&b"data"[..], 4)?, b"data");
        assert!(bounded_read(&b"extra"[..], 4).is_err());
        assert!(bounded_read(&b"x"[..], 0).is_err());
        Ok(())
    }
    #[test]
    fn pcm_tail_reuses_the_buffer_and_ignores_its_old_contents() -> Result<()> {
        let data = vec![0; 8];
        let pointer = data.as_ptr();
        let (buf, n) = block(&b"abc"[..], data)?;
        assert_eq!(n, 3);
        assert_eq!(buf.as_ptr(), pointer);
        assert_eq!(&buf[..n], b"abc");
        let (_, n) = block(io::empty(), buf)?;
        assert_eq!(n, 0);
        Ok(())
    }
    fn slow_command() -> Result<Command> {
        let mut cmd = crate::media::ffmpeg()?;
        cmd.args([
            "-re",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=48000",
            "-t",
            "5",
            "-f",
            "null",
            "-",
        ]);
        Ok(cmd)
    }

    #[test]
    #[ignore = "uses the distribution FFmpeg"]
    fn timeout_and_cancellation_return_before_a_long_job_finishes() -> Result<()> {
        let attempts = std::cell::Cell::new(0u32);
        let cancel = || {
            attempts.set(attempts.get() + 1);
            ensure!(attempts.get() < 4, "Stop requested");
            Ok(())
        };
        let started = Instant::now();
        let interrupted = capture(&mut slow_command()?, 0, Duration::from_secs(4), cancel);
        ensure!(interrupted.is_err_and(|e| e.to_string().contains("Stop requested")));
        let timeout = capture(&mut slow_command()?, 0, Duration::from_millis(50), || Ok(()));
        ensure!(timeout.is_err_and(|e| e.to_string().contains("timed out")));
        ensure!(started.elapsed() < Duration::from_secs(4), "Child kept running");
        Ok(())
    }

    #[test]
    #[ignore = "uses the distribution FFmpeg"]
    fn export_cancellation_works_during_a_blocked_write_and_finalization() -> Result<()> {
        use std::io::Write;
        for write in [true, false] {
            let started = Instant::now();
            let stopped = encode(
                &mut slow_command()?,
                || started.elapsed() > Duration::from_millis(120),
                |input| {
                    if write {
                        input.write_all(&vec![0; 2 * 1024 * 1024])?;
                    }
                    Ok(())
                },
            );
            ensure!(stopped.is_err_and(|e| e.to_string().contains("Cancelled")));
            ensure!(
                started.elapsed() < Duration::from_secs(4),
                "The encoder kept running"
            );
        }
        Ok(())
    }
}
