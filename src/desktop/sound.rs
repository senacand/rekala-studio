// SPDX-License-Identifier: MPL-2.0
use super::*;
mod driver;
use driver::{Clock, play};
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
}
struct Run {
    cursor: Cursor,
    local: i32,
    last: i32,
    observed: Instant,
    ticks: i32,
    wall_only: bool,
    cadence: Option<(Instant, i32)>,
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
        let cursor = Cursor {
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
            wall_only: false,
            cadence: None,
        })
    }
    fn matches(&self, e: &Editor, id: &str, t: i32) -> bool {
        self.cursor.epoch == e.epoch
            && self.cursor.id == id
            && (self.wall_only || e.focus.time == self.last)
            && t < self.cursor.end
            && (t - self.cursor.start == e.focus.time - self.local)
    }
    fn now(&mut self, e: &Editor) -> Option<i32> {
        if self.wall_only || e.epoch != self.cursor.epoch || self.last != e.focus.time {
            return None;
        }
        let n = self.cursor.clock.elapsed();
        if n != self.ticks {
            self.ticks = n;
            self.observed = Instant::now();
        }
        if self.observed.elapsed() > Duration::from_secs(1)
            || self.cursor.clock.stopped.load(Ordering::Acquire)
        {
            self.wall_only = true;
            self.cursor.clock.stop();
            return None;
        }
        Some(self.local.saturating_add(n))
    }
}
impl Drop for Run {
    fn drop(&mut self) {
        self.cursor.clock.stop();
    }
}
#[derive(Clone, Copy)]
struct Peak {
    epoch: u64,
    t: i32,
    pair: [f32; 2],
}
mod strip;
mod waves;
pub(super) struct Soundtrack {
    send: Sender<Option<Cursor>>,
    replace: Receiver<Option<Cursor>>,
    error: Receiver<String>,
    run: Option<Run>,
    silent: Option<(u64, String)>,
    waves: waves::Waves,
    strips: strip::Strips,
    levels: Receiver<Peak>,
    pending: std::collections::VecDeque<Peak>,
    held: Option<Peak>,
}
impl Soundtrack {
    pub fn new(ctx: &egui::Context) -> Result<Self> {
        let (levels_tx, levels) = bounded(48);
        let (send, receive) = bounded::<Option<Cursor>>(1);
        let replace = receive.clone();
        let (tx, error) = bounded(2);
        std::thread::Builder::new()
            .name("Audio playback".into())
            .spawn(move || {
                while let Ok(Some(first)) = receive.recv() {
                    let active = first.clock.clone();
                    if let Err(e) = play(&receive, first, &levels_tx) {
                        active.stop();
                        let _ = tx.try_send(e.to_string());
                    }
                }
            })?;
        Ok(Self {
            send,
            replace,
            error,
            run: None,
            silent: None,
            waves: waves::Waves::new(ctx)?,
            strips: Default::default(),
            levels,
            pending: Default::default(),
            held: None,
        })
    }
    pub fn has_device_clock(&self) -> bool {
        self.run.as_ref().is_some_and(|r| !r.wall_only)
    }
    pub fn now(&mut self, e: &Editor) -> Option<i32> {
        let run = self.run.as_mut()?;
        if run.last != e.focus.time && !run.wall_only {
            // Preserve a manual seek until update can cue the decoder there.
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
    fn send(&self, request: Option<Cursor>) {
        if let Err(err) = self.send.try_send(request) {
            let _ = self.replace.try_recv();
            let _ = self.send.try_send(err.into_inner());
        }
    }
    pub fn update(&mut self, e: &mut Editor) -> Option<String> {
        self.waves.collect(e);
        let playing = e.focus.playing && e.is_open();
        let (source, t) = audio::playback_origin(&e.project, &e.focus);
        let restart = playing
            && self.run.as_ref().is_none_or(|r| !r.matches(e, &source, t))
            && self
                .silent
                .as_ref()
                .is_none_or(|(epoch, id)| *epoch != e.epoch || id != &source);
        if !playing || restart {
            self.held = None;
            self.pending.clear();
            e.meters = serde_json::Value::Null;
            for _ in self.levels.try_iter() {}
            self.silent = None;
            if self.run.take().is_some() {
                self.send(None);
            }
            if playing {
                self.run = Run::new(e);
                if let Some(run) = &self.run {
                    run.cursor.clock.volume(e.volume);
                    self.send(Some(run.cursor.clone()));
                } else {
                    self.silent = Some((e.epoch, source));
                }
            }
        }
        if let Some(run) = &mut self.run {
            run.last = e.focus.time;
            run.cursor.clock.volume(e.volume);
            for p in self.levels.try_iter() {
                if self.pending.back().is_some_and(|last| p.t <= last.t) {
                    self.pending.clear();
                }
                self.pending.push_back(p);
            }
            while self
                .pending
                .front()
                .is_some_and(|l| l.epoch != e.epoch || l.t <= t)
            {
                let Some(p) = self.pending.pop_front() else { break };
                if p.epoch != e.epoch {
                    continue;
                }
                let val = |l: Peak| l.pair[0].max(l.pair[1]);
                let db = |v: f32| 20. * v.max(0.001).log10();
                let top = self
                    .held
                    .filter(|l| l.epoch == p.epoch && val(*l) > val(p))
                    .unwrap_or(p);
                self.held = Some(top);
                e.meters = serde_json::json!({"leftDbfs":db(p.pair[0]),"rightDbfs":db(p.pair[1]),"heldDbfs":db(val(top)),"peakFrame":top.t,"over":val(top)>1.,"playing":true});
            }
        }
        self.error.try_recv().ok()
    }
    pub fn halt(&mut self) {
        self.held = None;
        self.pending.clear();
        self.silent = None;
        self.run = None;
        self.send(None);
    }
    pub fn clear_media(&mut self) {
        self.waves.clear();
        self.strips = Default::default();
        self.silent = None;
    }
}
