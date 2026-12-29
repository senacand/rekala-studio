// SPDX-License-Identifier: MPL-2.0
//! Each cue owns its audio clock and telemetry. A dropped cue cancels both
//! playback and outstanding decoding, including seeks within the same edit.
use super::*;
mod driver;
use driver::{Clock, OutputQueue};
#[cfg(debug_assertions)]
mod probe;
use crossbeam_channel::{Receiver, Sender, bounded};
#[cfg(debug_assertions)]
pub(super) use probe::run as test_device;
use rekala_studio::audio::{self, Mixer, Sound};

#[derive(Clone)]
struct Cursor {
    epoch: u64,
    p: Arc<Project>,
    root: PathBuf,
    id: String,
    start: i32,
    end: i32,
    clock: Arc<Clock>,
    levels: Sender<Peak>,
    finished: Sender<Option<String>>,
}

#[derive(Clone, Copy)]
struct Peak {
    t: i32,
    pair: [f32; 2],
}
impl Peak {
    fn value(self) -> f32 {
        self.pair[0].max(self.pair[1])
    }
}

struct Run {
    cursor: Cursor,
    local: i32,
    last: i32,
    observed: Instant,
    ticks: i32,
    cadence: Option<(Instant, i32)>,
    completion: Receiver<Option<String>>,
    retry: Option<Instant>,
    peaks: Receiver<Peak>,
    pending: Option<Peak>,
    held: Option<Peak>,
}

impl Run {
    fn new(e: &Editor) -> Option<Self> {
        let (id, start) = audio::playback_origin(&e.project, &e.focus);
        let sc = e.project.source(&id)?;
        if !sc.layers.iter().any(|l| audio::has_audio(&e.project, l)) {
            return None;
        }
        let local = e.focus.time;
        let limit = e.focus.play_range(e.active()?)[1] + 1;
        let end = sc.ticks.min(start.saturating_add(limit.saturating_sub(local)));
        if start >= end {
            return None;
        }
        let (levels, peaks) = bounded(48);
        let (finished, completion) = bounded(1);
        let cursor = Cursor {
            levels,
            finished,
            epoch: e.epoch,
            p: e.project.clone(),
            root: e.root.clone(),
            id,
            start,
            end,
            clock: Default::default(),
        };
        Some(Self {
            cursor,
            local,
            last: local,
            observed: Instant::now(),
            ticks: 0,
            completion,
            peaks,
            pending: None,
            held: None,
            retry: None,
            cadence: None,
        })
    }
    fn matches(&self, e: &Editor, id: &str, t: i32) -> bool {
        self.cursor.epoch == e.epoch
            && self.cursor.id == id
            && (!self.cursor.clock.active() || e.focus.time == self.last)
            && t < self.cursor.end
            && (t - self.cursor.start == e.focus.time - self.local)
            && self.retry.is_none_or(|when| Instant::now() < when)
    }

    fn now(&mut self, e: &Editor) -> Option<i32> {
        if e.epoch != self.cursor.epoch || self.last != e.focus.time || !self.cursor.clock.active() {
            return None;
        }
        let n = self.cursor.clock.elapsed();
        if n != self.ticks {
            self.ticks = n;
            self.observed = Instant::now();
        }
        if self.observed.elapsed() > Duration::from_secs(1) {
            // Let the transport run while a slow read finishes. Never play
            // these samples late. Re-cue at the current time as soon as the
            // worker releases this run, reusing the freshly decoded page.
            self.cursor.clock.retire();
            return None;
        }
        Some(self.local.saturating_add(n))
    }

    fn poll(&mut self, e: &mut Editor, t: i32) -> Option<String> {
        self.last = e.focus.time;
        self.cursor.clock.volume(e.volume);
        if let Ok(error) = self.completion.try_recv() {
            let delay = if error.is_some() {
                Duration::from_secs(3)
            } else {
                Duration::ZERO
            };
            self.retry = Some(Instant::now() + delay);
            e.meters = serde_json::Value::Null;
            return error;
        }
        if !self.cursor.clock.active() {
            e.meters = serde_json::Value::Null;
            return None;
        }
        // Meters describe the mix before monitor gain, but only for ticks
        // the output callback actually consumed. Decoded lookahead is private.
        let accepted = self.cursor.start.saturating_add(self.cursor.clock.elapsed());
        while let Some(peak) = self.pending.take().or_else(|| self.peaks.try_recv().ok()) {
            if peak.t > t || peak.t >= accepted {
                self.pending = Some(peak);
                break;
            }
            let db = |v: f32| 20. * v.max(0.001).log10();
            let top = self.held.filter(|l| l.value() > peak.value()).unwrap_or(peak);
            self.held = Some(top);
            e.meters = serde_json::json!({
                "leftDbfs": db(peak.pair[0]), "rightDbfs": db(peak.pair[1]),
                "heldDbfs": db(top.value()), "peakFrame": top.t,
                "over": top.value() > 1., "playing": true
            });
        }
        None
    }
}
impl Drop for Run {
    fn drop(&mut self) {
        self.cursor.clock.stop();
    }
}

mod strip;
mod waves;
pub(super) struct Soundtrack {
    output: OutputQueue,
    run: Option<Run>,
    silent: Option<(u64, String)>,
    reported: Option<String>,
    waves: waves::Waves,
    strips: strip::Strips,
}
impl Soundtrack {
    pub fn new(ctx: &egui::Context) -> Result<Self> {
        Ok(Self {
            output: OutputQueue::start()?,
            run: None,
            silent: None,
            reported: None,
            waves: waves::Waves::new(ctx)?,
            strips: Default::default(),
        })
    }
    pub fn has_device_clock(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.cursor.clock.active())
    }
    pub fn now(&mut self, e: &Editor) -> Option<i32> {
        let run = self.run.as_mut()?;
        if run.last != e.focus.time {
            // A direct seek always takes precedence over both clocks.
            self.run = None;
            return Some(e.focus.time);
        }
        let accepted = run.now(e)?;
        if run.ticks == 0 {
            return Some(accepted);
        }
        // The device consumes samples in batches. Present a steady 60 Hz
        // sequence between callbacks, never ahead of accepted audio and
        // at most two ticks behind the buffer the driver has accepted.
        // Aim one tick into that buffer, away from either edge. Re-lock after a stall.
        let (anchor, tick) = *run.cadence.get_or_insert((Instant::now(), accepted));
        let predicted = tick
            .saturating_add((anchor.elapsed().as_secs_f64() * 60.).round() as i32)
            .saturating_sub(1);
        if (predicted + 1 - accepted).abs() > 2 {
            run.cadence = Some((Instant::now(), accepted));
        }
        run.last = predicted.clamp(accepted - 2, accepted).max(run.last);
        Some(run.last)
    }

    pub fn update(&mut self, e: &mut Editor) -> Option<String> {
        self.waves.collect(e);
        if !e.focus.playing || !e.is_open() {
            self.halt();
            e.meters = serde_json::Value::Null;
            return None;
        }
        let (source, t) = audio::playback_origin(&e.project, &e.focus);
        if self.run.as_ref().is_none_or(|r| !r.matches(e, &source, t))
            && self
                .silent
                .as_ref()
                .is_none_or(|(epoch, id)| *epoch != e.epoch || id != &source)
        {
            e.meters = serde_json::Value::Null;
            self.run = Run::new(e);
            if let Some(run) = &self.run {
                self.silent = None;
                run.cursor.clock.volume(e.volume);
                self.output.cue(&run.cursor);
            } else {
                self.silent = Some((e.epoch, source));
            }
        }
        let run = self.run.as_mut()?;
        if run.ticks > 0 && run.cursor.clock.active() {
            self.reported = None;
        }
        let error = run.poll(e, t)?;
        if self.reported.as_ref() == Some(&error) {
            return None;
        }
        self.reported = Some(error.clone());
        Some(format!("{error}. Retrying audio playback…"))
    }

    pub fn halt(&mut self) {
        self.reported = None;
        self.silent = None;
        self.run = None;
    }
    pub fn clear_media(&mut self) {
        self.waves.clear();
        self.strips = Default::default();
        self.silent = None;
    }
}

#[cfg(test)]
mod tests;
