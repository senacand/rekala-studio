// SPDX-License-Identifier: MPL-2.0
//! Port of Rekala Studio's BeatSpectrum, BeatDetector and BeatGrid.
//! Keep just 120 spectral changes per second. Each 48 kHz PCM block is
//! downsampled, and the left and right channels share one complex FFT.
use crate::{
    animation::{Key, MAX_TICKS},
    audio::Pair,
    model::*,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{collections::BTreeSet, f64::consts::TAU, sync::Arc};

const N: usize = 512;
const HALF: usize = N / 2;
pub struct Spectrum {
    queue: [[f64; 2]; N],
    weights: [f64; N],
    roots: [[f64; 2]; HALF],
    previous: [f64; HALF + 1],
    position: usize,
    until: usize,
    skip: bool,
    filter: [f64; 2],
    curve: Vec<f64>,
}
impl Default for Spectrum {
    fn default() -> Self {
        Self {
            queue: [[0.; 2]; N],
            weights: std::array::from_fn(|i| 0.5 - 0.5 * (TAU * i as f64 / (N - 1) as f64).cos()),
            roots: std::array::from_fn(|i| {
                let a = TAU * i as f64 / N as f64;
                [a.cos(), -a.sin()]
            }),
            previous: [0.; HALF + 1],
            position: 0,
            until: HALF,
            skip: true,
            filter: [0.; 2],
            curve: vec![],
        }
    }
}
impl Spectrum {
    fn flux(&mut self) -> f64 {
        let mut data: [[f64; 2]; N] = std::array::from_fn(|i: usize| {
            let rev = i.reverse_bits() >> (usize::BITS - N.trailing_zeros());
            self.queue[(self.position + rev) % N].map(|v| v * self.weights[rev])
        });
        let mut w = 1;
        while w < N {
            for part in data.chunks_exact_mut(w * 2) {
                let (lo, hi) = part.split_at_mut(w);
                for (j, (x, y)) in lo.iter_mut().zip(hi).enumerate() {
                    let [c, s] = self.roots[j * (HALF / w)];
                    let (a, b) = (y[0] * c - y[1] * s, y[0] * s + y[1] * c);
                    *y = [x[0] - a, x[1] - b];
                    x[0] += a;
                    x[1] += b;
                }
            }
            w *= 2;
        }
        let mut delta = 0.;
        for (i, p) in self.previous.iter_mut().enumerate() {
            let [a, b] = data[i];
            let [c, d] = data[(N - i) % N];
            let level = (4. * ((a + c).hypot(b - d) + (b + d).hypot(a - c))).ln_1p();
            delta += (level - *p).max(0.);
            *p = level;
        }
        delta
    }
    pub fn append(&mut self, pcm: &[Pair]) {
        for block in pcm.as_chunks::<4>().0 {
            let mut sum = [0.; 2];
            for pair in block {
                for k in 0..2 {
                    self.filter[k] += 0.48 * (f64::from(pair[k]) - self.filter[k]);
                    sum[k] += self.filter[k] * 0.25;
                }
            }
            self.queue[self.position] = sum;
            self.position = (self.position + 1) % N;
            self.until -= 1;
            if self.until == 0 {
                let flux = self.flux();
                self.until = 100;
                if self.skip {
                    self.skip = false;
                } else {
                    self.curve.push(flux);
                }
            }
        }
    }
    pub fn finish(mut self, start: i32, length: i32) -> Result<Detection> {
        ensure!((120..=72000).contains(&length), "Select 2 seconds to 20 minutes");
        let n = length as usize * 2;
        self.append(&[[0.; 2]; 1600]);
        ensure!(self.curve.len() >= n, "Incomplete audio");
        self.curve.truncate(n);
        let mut sums = Vec::with_capacity(n + 1);
        sums.push(0.);
        for v in &self.curve {
            sums.push(sums.last().copied().unwrap_or(0.) + v);
        }
        let mut score = self.curve;
        for (i, s) in score.iter_mut().enumerate() {
            let a = i.saturating_sub(30);
            let b = (i + 30).min(n);
            *s = (*s - (sums[b] - sums[a]) / (b - a) as f64).max(0.);
        }
        let mut sorted = score.clone();
        sorted.sort_unstable_by(f64::total_cmp);
        let cap = (sorted[n - 1] * 0.12).max(sorted[((n - 1) as f64 * 0.995) as usize]);
        for v in &mut score {
            *v = v.min(cap);
        }
        let mut peaks = Vec::<usize>::new();
        for (i, x) in score.iter().copied().enumerate() {
            if x < 0.16f64.max(cap * 0.12) || i > 0 && x <= score[i - 1] || i + 1 < n && x < score[i + 1] {
                continue;
            }
            if let Some(last) = peaks.last_mut()
                && i - *last < 13
            {
                if score[*last] < x {
                    *last = i;
                }
            } else {
                peaks.push(i);
            }
        }
        ensure!(
            peaks.len() >= 3,
            "Too few distinct beats. Try a longer section or enter a tempo."
        );
        let repeats = (n / 120).saturating_sub(1).clamp(1, 8);
        let mut corr = vec![0.; 120 * repeats + 2];
        for (i, &x) in score.iter().enumerate() {
            if x == 0. {
                continue;
            }
            for (a, &b) in corr.iter_mut().skip(1).zip(&score[i + 1..]) {
                *a += b * x;
            }
        }
        let mut tempo = 120.;
        let mut best = -1.;
        for tenth in 600..=2000 {
            let lag = 72000. / f64::from(tenth);
            let prior = (lag / 60.).ln();
            let merit = (1..=repeats)
                .map(|k| {
                    let pos = lag * k as f64;
                    let i = pos as usize;
                    corr[i] + (corr[i + 1] - corr[i]) * pos.fract()
                })
                .sum::<f64>()
                * (-0.33 * prior * prior).exp();
            if merit > best {
                best = merit;
                tempo = f64::from(tenth) / 10.;
            }
        }
        let mass = peaks.iter().map(|&i| score[i]).sum::<f64>();
        let mut max = -1.;
        let mut origin = start;
        for (count, step) in [(30, 0.02), (12, 0.002)] {
            let center = tempo;
            for k in -count..=count {
                let bpm = center + f64::from(k) * step;
                if !(60.0..=200.).contains(&bpm) {
                    continue;
                }
                let span = 7200. / bpm;
                let m = span.round() as usize;
                let mut bins = [0.; 120];
                for &i in &peaks {
                    let phase = ((i + 2) as f64 / span).fract() * (m as f64);
                    bins[phase.round() as usize % m] += score[i];
                }
                for j in 0..m {
                    let merit = (0..7usize)
                        .map(|b| bins[(j + m + b - 3) % m] * (4 - b.abs_diff(3)) as f64 * 0.25)
                        .sum::<f64>();
                    if merit > max {
                        max = merit;
                        tempo = bpm;
                        origin = start + (j as f64 * span / m as f64 * 0.5).round() as i32;
                    }
                }
            }
        }
        let residual = (tempo.round() - tempo).abs();
        if residual < 0.1 && f64::from(length) * residual / tempo <= 0.45 {
            tempo = tempo.round();
        }
        if f64::from(origin - start) * tempo >= 3600. - 0.5 * tempo {
            origin = start;
        }
        Ok(Detection {
            bpm: (tempo * 1000.).round() / 1000.,
            origin,
            alignment: (max / mass).clamp(0., 1.),
            hits: peaks
                .into_iter()
                .map(|i| start + ((i + 3) / 2).min(length as usize - 1) as i32)
                .collect(),
        })
    }
}
pub struct Detection {
    pub bpm: f64,
    pub origin: i32,
    pub alignment: f64,
    pub hits: Vec<i32>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[serde(default)]
pub struct BeatGrid {
    pub ticks: Vec<i32>,
    pub anchor: i32,
    pub bpm: f64,
}
impl BeatGrid {
    pub fn closest(&self, frame: i32) -> i32 {
        let i = self.ticks.partition_point(|t| *t < frame);
        match (
            i.checked_sub(1).and_then(|n| self.ticks.get(n)),
            self.ticks.get(i),
        ) {
            (Some(left), Some(right)) if left.abs_diff(frame) <= right.abs_diff(frame) => *left,
            (_, Some(t)) | (Some(t), None) => *t,
            _ => frame,
        }
    }
    pub fn even(a: i32, b: i32, tempo: f64, anchor: i32) -> Result<Vec<i32>> {
        ensure!(
            (20.0..=320.).contains(&tempo) && a >= 0 && a <= b && b < MAX_TICKS,
            "Use 20 to 320 BPM and a valid range"
        );
        let step = 3600. / tempo;
        let base = f64::from(anchor);
        let mut i = ((f64::from(a) - base) / step).floor() as i64;
        let mut times = vec![];
        loop {
            let frame = (base + step * i as f64).round() as i32;
            if frame > b {
                break;
            }
            if frame >= a {
                times.push(frame);
            }
            ensure!(
                times.len() <= 32768,
                "A scene can have at most 32,768 beat markers"
            );
            i += 1;
        }
        Ok(times)
    }
    pub fn replace(&mut self, first: i32, last: i32, input: Vec<i32>) -> Result<()> {
        ensure!(
            first >= 0
                && last >= first
                && last < MAX_TICKS
                && input.iter().all(|v| (first..=last).contains(v)),
            "Choose markers within the selected range"
        );
        let ticks = self
            .ticks
            .iter()
            .filter(|t| **t < first || **t > last)
            .copied()
            .chain(input)
            .collect::<BTreeSet<_>>();
        ensure!(ticks.len() <= 32768, "Too many markers");
        self.ticks = ticks.into_iter().collect();
        if self.ticks.is_empty() {
            self.anchor = 0;
            self.bpm = 0.;
        }
        Ok(())
    }
}
impl Layer {
    pub fn beat_effect(&self) -> bool {
        self.effect()
            && ["origin", "timing", "hit", "decay", "bpm"]
                .iter()
                .all(|k| self.prop(k).is_some())
    }
}
impl Source {
    /// Seek into the ordered grid without cloning all beat metadata during a drag.
    pub fn beats_from(&self, from: i32) -> impl Iterator<Item = i32> + '_ {
        let ticks = self
            .meta
            .get("beatGrid")
            .or_else(|| self.meta.get("beats"))
            .map_or(&[][..], |grid| arr(grid, "ticks"));
        let first = ticks.partition_point(|v| v.as_i64().is_some_and(|n| n < i64::from(from)));
        ticks
            .iter()
            .skip(first)
            .filter_map(|v| i32::try_from(v.as_i64()?).ok())
    }
    pub fn beats(&self) -> BeatGrid {
        self.meta
            .get("beatGrid")
            .or_else(|| self.meta.get("beats"))
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default()
    }
    pub fn put_beats(&mut self, g: BeatGrid) -> Result<()> {
        ensure!(
            g.ticks.len() <= 32768
                && (g.bpm == 0. || (20.0..=320.).contains(&g.bpm))
                && (0..MAX_TICKS).contains(&g.anchor)
                && g.ticks.windows(2).all(|w| w[0] < w[1])
                && g.ticks.iter().all(|t| (0..MAX_TICKS).contains(t)),
            "Check beat positions and tempo"
        );
        let m = Arc::make_mut(&mut self.meta);
        m["beatGrid"] = json!(g);
        if let Some(map) = m.as_object_mut() {
            map.remove("beats");
        }
        Ok(())
    }
    pub fn animate_beats(&mut self, id: &str, align: Option<i32>) -> Result<()> {
        let grid = self.beats();
        let duration = self.ticks;
        let fx = self.layer_mut(id)?;
        fx.editable()?;
        ensure!(fx.beat_effect(), "Choose a beat effect");
        if let Some(frame) = align {
            ensure!((0..duration).contains(&frame), "Choose a frame in this scene");
            // Aligning preserves a single hit and independently keyed BPM.
            // Leave keyframe mode only when the origin would otherwise be ignored.
            let keyed = fx.v("timing", frame, 0.) > 1.5;
            if keyed {
                ensure!(!fx.prop_mut("timing")?.track.locked, "Unlock timing");
            }
            fx.set("origin", frame, f64::from(frame))?;
            if keyed {
                fx.set("timing", frame, 0.)?;
            }
            return Ok(());
        }
        ensure!(!fx.prop_mut("timing")?.track.locked, "Unlock timing");
        ensure!(!fx.prop_mut("hit")?.track.locked, "Unlock Hit");
        let mut beats = grid
            .ticks
            .into_iter()
            .filter(|t| (0..duration).contains(t))
            .peekable();
        let first = *beats
            .peek()
            .ok_or_else(|| anyhow::anyhow!("Add beat markers first"))?;
        let mut keys = Vec::new();
        let mut push = |frame: i32, value: f64, ease: &str| {
            let mut key = Key::new(frame, value);
            key.ease = ease.to_owned();
            keys.push(key);
        };
        if first > 0 {
            push(0, 0., "hold");
        }
        let mut direction = 1.;
        while let Some(t) = beats.next() {
            // Release is a fraction of the gap. Evaluate the effect at
            // each marker, so a hand-timed rhythm and a keyed release work too.
            let gap = beats.peek().map_or_else(
                || (3600. / fx.v("bpm", t, 120.).max(20.)).round_ties_even() as i32,
                |next| *next - t,
            );
            let release = (f64::from(gap) * fx.v("decay", t, 0.5)).round_ties_even() as i32;
            push(t, direction, "easeOut");
            direction = -direction;
            if gap > 1 && t < duration - 1 {
                push((t + release.clamp(1, gap - 1)).min(duration - 1), 0., "hold");
            }
        }
        let rate = fx.prop_mut("timing")?;
        rate.track.keys.clear();
        rate.track.initial = 2.;
        let hit = fx.prop_mut("hit")?;
        hit.track.curve = "linear".into();
        hit.track.initial = 0.;
        hit.track.keys = keys;
        Ok(())
    }
}
pub fn envelope(
    power: &[f64],
    start: i32,
    threshold: f64,
    amount: f64,
    attack: i32,
    release: i32,
) -> Result<(usize, Vec<Key>)> {
    ensure!(
        !power.is_empty()
            && (1..=300).contains(&attack)
            && (1..=300).contains(&release)
            && (-80.0..=0.).contains(&threshold)
            && (1.0..=60.).contains(&amount),
        "Check the ducking settings"
    );
    let open = 10f64.powf(threshold * 0.1);
    let close = open * 10f64.powf(-0.4);
    let hang = (release / 2).clamp(3, 12);
    let mut tail = -1;
    let mut regions = 0;
    let mut depth = vec![];
    for (i, &value) in power.iter().enumerate() {
        let t = i as i32;
        let live = tail >= t - 1 && tail >= 0;
        if value >= if live { close } else { open } {
            if !live {
                regions += 1;
            }
            tail = t + hang;
        }
        depth.push(if t <= tail { 1f64 } else { 0. });
    }
    ensure!(
        regions > 0,
        "No sound reached the trigger level. Try a lower threshold."
    );
    for i in (1..depth.len()).rev() {
        depth[i - 1] = depth[i - 1].max(depth[i] - 1. / f64::from(attack));
    }
    for i in 1..depth.len() {
        depth[i] = depth[i].max(depth[i - 1] - 1. / f64::from(release));
    }
    let keys = depth
        .iter()
        .enumerate()
        .filter(|(i, _)| {
            *i == 0 || *i + 1 == depth.len() || (depth[i - 1] + depth[i + 1] - 2. * depth[*i]).abs() > 1e-7
        })
        .map(|(i, v)| Key::new(start + i as i32, -v * amount))
        .collect();
    Ok((regions, keys))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverted_clicks() -> Result<()> {
        let mut rhythm = Spectrum::default();
        for frame in 0..720 {
            let mut data = [[0f32; 2]; 800];
            if frame % 30 == 6 {
                for (i, s) in data.iter_mut().take(400).enumerate() {
                    let h = ((i as f32) * 0.13).sin();
                    *s = [h, -h];
                }
            }
            rhythm.append(&data);
        }
        let d = rhythm.finish(0, 720)?;
        assert!((d.bpm - 120.).abs() < 0.2);
        assert_eq!(d.hits.len(), 24);
        assert!((d.origin - 6).abs() <= 2);
        assert!(d.alignment > 0.8);
        let span = BeatGrid::even(0, 3600, 132., 0)?;
        assert_eq!(span.last(), Some(&3600));
        Ok(())
    }
    #[test]
    fn hit_keys_follow_the_grid_without_erasing_manual_tempo() -> Result<()> {
        use anyhow::Context;
        let mut project = Project::blank("Timing");
        let catalog = Catalog::load()?;
        let sid = project.add_source(&catalog, "Test", false, 120)?;
        let sc = project.source_mut(&sid)?;
        let mut fx = catalog.effect("jjBass", &sc.output().context("Scene Output")?.id, 120)?;
        let id = fx.id.clone();
        fx.set("timing", 0, 1.)?;
        fx.set("bpm", 0, 150.)?;
        fx.set("decay", 0, 0.5)?;
        sc.insert(fx);
        let grid = BeatGrid {
            bpm: 120.,
            anchor: 7,
            ticks: vec![7, 27, 57, 58, 119],
        };
        assert_eq!(grid.closest(17), 7);
        assert_eq!(grid.closest(55), 57);
        sc.put_beats(grid)?;
        sc.animate_beats(&id, Some(23))?;
        let fx = sc.layer(&id).context("effect")?;
        assert_eq!(fx.v("timing", 23, 0.), 1.);
        assert_eq!(fx.v("bpm", 23, 0.), 150.);
        assert_eq!(fx.v("origin", 23, 0.), 23.);
        sc.animate_beats(&id, None)?;
        let fx = sc.layer(&id).context("effect")?;
        let keys = &fx.prop("hit").context("hit")?.track.keys;
        let points = keys.iter().map(|k| (k.frame, k.value)).collect::<Vec<_>>();
        assert_eq!(
            points,
            [
                (0, 0.),
                (7, 1.),
                (17, 0.),
                (27, -1.),
                (42, 0.),
                (57, 1.),
                (58, -1.),
                (88, 0.),
                (119, 1.)
            ]
        );
        assert_eq!(fx.v("hit", 26, 1.), 0.);
        assert_eq!(fx.v("timing", 20, 0.), 2.);
        assert!(
            keys.iter()
                .all(|k| k.ease == if k.value == 0. { "hold" } else { "easeOut" })
        );
        Ok(())
    }
    #[test]
    fn anticipates_and_releases() -> Result<()> {
        let mut power = [0.; 120];
        power[15..35].fill(0.35);
        let (count, keys) = envelope(&power, 4, -30., 15., 10, 20)?;
        assert_eq!(count, 1);
        assert_eq!(keys.get(1).map(|k| k.frame), Some(9));
        assert!(keys.iter().any(|k| k.frame == 19 && k.value == -15.));
        assert_eq!(keys.last().map(|k| k.value), Some(0.));
        Ok(())
    }
}
