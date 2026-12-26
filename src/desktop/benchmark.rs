// SPDX-License-Identifier: MPL-2.0
//! Run the real viewer, mixer and transport, without changing the project.
use super::*;
#[derive(Default)]
pub(super) struct Benchmark {
    start: Option<Instant>,
    ticks: BTreeSet<i32>,
    targets: BTreeSet<i32>,
    lag: Vec<i32>,
    max_ahead: i32,
    warming: bool,
    first_beyond: Option<i32>,
    resize_step: u32,
    measured_sizes: BTreeSet<[u32; 2]>,
}
impl App {
    pub(super) fn benchmark(&mut self, ctx: &egui::Context) {
        let max = self.launch.benchmark;
        if max == 0 || self.quit {
            return;
        }
        ctx.request_repaint();
        if self.ui_start.elapsed() > Duration::from_secs(42) {
            eprintln!("Preview timed out · {:?}", self.preview.fault);
            self.quit = true;
            return;
        }
        let Some(start) = self.perf.start else {
            self.e.volume = 0.;
            if self.preview.valid(&self.e) && self.ui_start.elapsed() > Duration::from_millis(650) {
                if self.launch.warm_ticks > 0 {
                    if !self.perf.warming {
                        let end = self.e.focus.time.saturating_add(self.launch.warm_ticks - 1);
                        self.e.focus.range = Some([self.e.focus.time, end]);
                        self.preview.manage(CacheAction::Budget(CacheBudget::GpuOnly));
                        self.preview.manage(CacheAction::Start);
                        self.perf.warming = true;
                        return;
                    }
                    if self.preview.warm {
                        return;
                    }
                    self.e.focus.range = None;
                }
                self.perf.start = Some(Instant::now());
                self.toggle_play();
            }
            return;
        };
        if self.launch.stress_resize {
            let step = (start.elapsed().as_secs_f32() * 16.) as u32;
            if step != self.perf.resize_step {
                let x = 1136. + (step * 71 % 493) as f32;
                let y = 700. + (step * 37 % 262) as f32;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(x, y)));
                self.perf.resize_step = step;
            }
            let size = ctx.input(|i| i.content_rect().size());
            self.perf.measured_sizes.insert([size.x as u32, size.y as u32]);
        }
        if self.launch.warm_ticks > 0
            && self.perf.first_beyond.is_none()
            && self
                .preview
                .cached()
                .any(|t| t >= self.launch.frame + self.launch.warm_ticks)
        {
            self.perf.first_beyond = Some(self.e.focus.time - self.launch.frame);
        }
        self.perf.targets.insert(self.e.focus.time);
        if let Some(t) = self.preview.tick {
            self.perf.ticks.insert(t);
            self.perf.lag.push((self.e.focus.time - t).max(0));
            self.perf.max_ahead = self.perf.max_ahead.max(self.preview.ahead);
        }
        if start.elapsed().as_secs_f64() >= f64::from(max) / 60. {
            let mut out = serde_json::json!({});
            self.preview.report(&mut out, &self.e, 0);
            self.perf.lag.sort();
            eprintln!(
                "Profile ticks={} shown={} ui={} medianLag={:?} p95Lag={:?} maxAhead={} prepared={} range={} lastMs={} fault={:?}",
                max,
                self.perf.ticks.len(),
                self.perf.lag.len(),
                self.perf.lag.get(self.perf.lag.len() / 2),
                self.perf.lag.get(self.perf.lag.len() * 95 / 100),
                self.perf.max_ahead,
                out["preparedDuringPlayback"],
                out["gpuRanges"],
                self.preview.elapsed,
                self.preview.fault
            );
            eprintln!(
                "PROFILE device={} hardware={} starts={} fallbacks={}",
                self.preview.name,
                out["hardwareDecode"],
                out["hardwareDecoderOpens"],
                out["softwareFallbacks"]
            );
            eprintln!(
                "PROFILE shadowPasses={} shadowHits={}",
                out["shadowPasses"], out["shadowCacheHits"]
            );
            eprintln!(
                "PROFILE targetTicks={} first={:?} last={:?} deviceClock={}",
                self.perf.targets.len(),
                self.perf.targets.first(),
                self.perf.targets.last(),
                self.sound.has_device_clock()
            );
            let report = format!(
                "PROFILE rolling prepared={} aheadPeak={} warmTicks={} firstBeyond={}\nPROFILE ticks={} shown={} medianLag={:?} p95Lag={:?} sizes={} decoderStarts={} monitor={}x{}\nPROFILE DONE",
                out["preparedDuringPlayback"],
                self.perf.max_ahead,
                self.launch.warm_ticks,
                self.perf.first_beyond.unwrap_or(-1),
                max,
                self.perf.ticks.len(),
                self.perf.lag.get(self.perf.lag.len() / 2),
                self.perf.lag.get(self.perf.lag.len() * 95 / 100),
                self.perf.measured_sizes.len(),
                out["videoOpens"],
                out["previewWidth"],
                out["previewHeight"]
            );
            eprintln!("{report}");
            if let Some(path) = &self.launch.profile_log
                && let Ok(mut log) = std::fs::OpenOptions::new().append(true).open(path)
            {
                use std::io::Write;
                let _ = writeln!(log, "{report}");
            }
            self.e.focus.playing = false;
            self.quit = true;
        }
    }
}
