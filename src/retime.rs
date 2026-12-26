// SPDX-License-Identifier: MPL-2.0
//! Rate curves integrate actual speed. A trim shifts the phase without
//! re-fitting the curve, so both sides of a cut keep their original frames.
use crate::model::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
pub const SPEEDS: &[(&str, &str, &[f64])] = &[
    ("steady", "Steady", &[0., 1., 1., 1.]),
    ("rush", "Rush in", &[0., 2.6, 0.34, 0.48, 0.7, 0.85, 1., 1.]),
    ("exit", "Fast exit", &[0., 1., 0.32, 0.85, 0.68, 0.5, 1., 2.8]),
    ("valley", "Slow center", &[0., 1.7, 0.4, 0.35, 0.6, 0.35, 1., 1.7]),
    (
        "accent",
        "Accent",
        &[0., 0.64, 0.32, 0.56, 0.5, 3., 0.68, 0.56, 1., 0.64],
    ),
    (
        "float",
        "Float",
        &[0., 1., 0.25, 0.28, 0.72, 0.28, 0.9, 2.8, 1., 1.],
    ),
    (
        "swing",
        "Swing",
        &[0., 1., 0.2, 2., 0.46, 0.24, 0.78, 1.55, 1., 1.],
    ),
    (
        "double",
        "Double hit",
        &[0., 0.5, 0.23, 2.65, 0.36, 0.3, 0.61, 0.3, 0.76, 2.65, 1., 0.5],
    ),
    (
        "pulse",
        "Four beats",
        &[
            0., 0.32, 0.125, 1.8, 0.25, 0.32, 0.375, 1.8, 0.5, 0.32, 0.625, 1.8, 0.75, 0.32, 0.875, 1.8, 1.,
            0.32,
        ],
    ),
    ("brake", "Brake", &[0., 1.6, 0.46, 1.5, 0.8, 0.18, 1., 0.18]),
    ("build", "Build up", &[0., 0.2, 0.24, 0.22, 0.75, 1.65, 1., 1.8]),
];
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ramp {
    #[serde(alias = "mode")]
    pub name: String,
    pub span: f64,
    pub phase: f64,
    pub points: Vec<f64>,
}
/// Instantaneous relative speed for the preview graph. This is the
/// derivative of the smoothstep integral used by the source clock.
pub fn weight(points: &[f64], time: f64) -> f64 {
    for q in points.windows(4).step_by(2) {
        if time <= q[2] && q[2] > q[0] {
            let u = ((time - q[0]) / (q[2] - q[0])).clamp(0., 1.);
            return q[1] + (q[3] - q[1]) * u * u * (3. - 2. * u);
        }
    }
    points.last().copied().unwrap_or(1.)
}
pub fn average(points: &[f64]) -> f64 {
    points
        .windows(4)
        .step_by(2)
        .map(|q| (q[2] - q[0]) * (q[1] + q[3]) * 0.5)
        .sum::<f64>()
}
impl Ramp {
    pub fn from_document(v: &Value, length: i32) -> Result<Self> {
        if v.is_null() {
            return Ok(Self::default());
        }
        let name = v
            .as_str()
            .or_else(|| v.get("mode").and_then(Value::as_str))
            .unwrap_or("custom");
        if name == "steady" && arr(v, "points").is_empty() {
            return Ok(Self::default());
        }
        let points = if name == "custom" {
            arr(v, "points")
                .iter()
                .map(|x| x.as_f64().context("Use time and weight pairs"))
                .collect::<Result<Vec<_>>>()?
        } else {
            SPEEDS
                .iter()
                .find(|r| r.0 == name)
                .context("Unknown speed preset")?
                .2
                .to_vec()
        };
        let out = Self {
            name: name.into(),
            span: n(v, "span", (length - 1).max(1) as f64),
            phase: n(v, "phase", 0.),
            points,
        };
        out.check(1.)?;
        Ok(out)
    }
    pub fn check(&self, speed: f64) -> Result<()> {
        if self.points.is_empty() {
            return Ok(());
        }
        ensure!(
            (0.001..1e10).contains(&self.span)
                && self.phase.abs() < 1e10
                && self.points.len().is_multiple_of(2)
                && (4..=32).contains(&self.points.len()),
            "Use 2 to 16 speed points"
        );
        let mut prev = -1.;
        let sum = average(&self.points);
        for pt in self.points.as_chunks::<2>().0 {
            let [time, weight] = [pt[0], pt[1]];
            ensure!(
                (0.05..=8.).contains(&weight) && time - prev >= 0.000999,
                "Use ascending times and weights from 0.05 to 8"
            );
            if prev < 0. {
                ensure!(time == 0., "First speed point must be at 0");
            }
            prev = time;
        }
        ensure!(prev == 1., "Last speed point must be at 1");
        ensure!(
            self.points
                .iter()
                .skip(1)
                .step_by(2)
                .all(|v| (0.04999..=8.0001).contains(&(v * speed.abs() / sum))),
            "Resulting speed must stay within 0.05× and 8×"
        );
        Ok(())
    }
    fn area(&self, t: f64) -> f64 {
        if t <= 0. || t >= self.span || self.points.is_empty() {
            return t;
        }
        let mut total = 0.;
        let mut part = 0.;
        let x = t / self.span;
        for q in self.points.windows(4).step_by(2) {
            let (s, a, b, d) = (q[0], q[1], q[3], q[2] - q[0]);
            if d <= 0. {
                return t;
            }
            let u = ((x - s) / d).clamp(0., 1.);
            total += d * (a + b) * 0.5;
            part += d * u * (a + (b - a) * u * u * (1. - 0.5 * u));
        }
        if total > 0. { self.span * part / total } else { t }
    }
    pub fn advance(&self, dt: f64) -> f64 {
        self.area(self.phase + dt) - self.area(self.phase)
    }
    pub fn flip(&mut self, length: i32) {
        self.phase = self.span - self.phase - f64::from(length - 1);
        self.points = self
            .points
            .as_chunks::<2>()
            .0
            .iter()
            .rev()
            .flat_map(|p| [1. - p[0], p[1]])
            .collect();
        self.name = "custom".into();
    }
}
impl Layer {
    pub fn ramp(&self) -> Option<Ramp> {
        let value = self.meta.get("movie")?.get("ramp")?;
        if arr(value, "points").is_empty() {
            return None;
        }
        let v: Ramp = serde_json::from_value(value.clone()).ok()?;
        v.check(self.speed).ok().map(|()| v)
    }
    pub fn put_ramp(&mut self, ramp: Ramp) -> Result<()> {
        ensure!(
            matches!(&*self.kind, "video" | "audio"),
            "Select an audio or video clip"
        );
        ramp.check(self.speed)?;
        let meta = self.meta_mut();
        if !meta["movie"].is_object() {
            meta["movie"] = json!({});
        }
        meta["movie"]["ramp"] = json!(ramp);
        Ok(())
    }
    pub fn retimed(&self, tick: f64) -> (f64, f64) {
        let dt = tick - f64::from(self.start);
        if let Some(ramp) = self.ramp() {
            let pos = ramp.advance(dt);
            (
                self.offset + self.speed * pos,
                self.speed * (ramp.advance(dt + 1.) - pos),
            )
        } else {
            (self.offset + self.speed * dt, self.speed)
        }
    }
    /// Constant rate at the same source interval. The first sample of a
    /// reversed slow clip can fall between two ticks, e.g. 119.5 at -0.5x.
    pub fn constant_timing(&self, speed: f64) -> Result<(i32, f64)> {
        ensure!(
            (0.05..=8.).contains(&speed.abs()),
            "Choose a speed from 0.05 to 8×"
        );
        let other = self.layer_time(self.end() - 1);
        let span = (self.offset - other).abs() + self.speed.abs();
        let n = (span / speed.abs()).round().max(1.);
        ensure!(n <= f64::from(crate::animation::MAX_TICKS), "Clip too long");
        let first = self.offset.min(other);
        let offset = if speed < 0. {
            first + (n - 1.) * speed.abs()
        } else {
            first
        };
        Ok((n as i32, if offset.abs() < 1e-8 { 0. } else { offset }))
    }
    /// Source ticks per timeline tick across the section which is still in use.
    /// A trim may have left only the slow part of a longer ramp.
    pub fn curve_speed(&self) -> f64 {
        if self.length < 2 || self.ramp().is_none() {
            self.speed
        } else {
            (self.layer_time(self.end() - 1) - self.offset) / f64::from(self.length - 1)
        }
    }
    /// Stretch the existing ramp rather than replacing it with a constant
    /// rate. Preserve the source clock when a ramp has already been trimmed.
    pub fn stretch_speed(&mut self, speed: f64, span: i32) -> Result<()> {
        ensure!(
            (0.05..=8.).contains(&speed.abs()),
            "Choose a speed from 0.05 to 8×"
        );
        ensure!(span > 0 && self.length > 0, "Select a nonempty clip");
        let mut edited = self.clone();
        let n = if self.ramp().is_some() {
            if speed.signum() != edited.speed.signum() {
                edited.reverse()?;
            }
            let factor = (edited.speed / speed).abs();
            let mut ramp = edited.ramp().context("Invalid speed ramp")?;
            ramp.phase *= factor;
            ramp.span *= factor;
            edited.speed = speed;
            edited.put_ramp(ramp)?;
            (f64::from(edited.length) * factor).round_ties_even().max(1.) as i32
        } else {
            // Anchor at the low end of the original source interval. Holding
            // the last sample fixed would drop ticks on each reverse stretch.
            let (count, offset) = self.constant_timing(speed)?;
            edited.speed = speed;
            edited.offset = offset;
            count
        };
        if edited.repeat {
            edited.offset = edited.offset.rem_euclid(f64::from(span));
        }
        if edited.offset.abs() < 1e-8 {
            edited.offset = 0.;
        }
        let maximum = crate::animation::MAX_TICKS
            .saturating_sub(edited.start)
            .min(crate::animation::MAX_TICKS);
        let mut high = n.min(maximum);
        let mut low = 0;
        // A reversed slow clip may run out of source just before its last
        // sample. Speed is monotonic even when a curve changes direction.
        if !edited.repeat {
            while low < high {
                let mid = low + (high - low + 1) / 2;
                let value = edited.layer_time(edited.start.saturating_add(mid - 1));
                if value >= -1e-7 && value < f64::from(span) {
                    low = mid;
                } else {
                    high = mid - 1;
                }
            }
        }
        ensure!(high > 0, "The clip has no source frames at this speed");
        edited.length = high;
        *self = edited;
        Ok(())
    }
    pub fn reverse(&mut self) -> Result<()> {
        self.editable()?;
        ensure!(matches!(&*self.kind, "video" | "audio"), "Choose audio or video");
        self.offset = self.layer_time(self.end() - 1);
        self.speed = -self.speed;
        if let Some(mut curve) = self.ramp() {
            curve.flip(self.length);
            self.put_ramp(curve)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::Edge;
    #[test]
    fn speed_stretch_preserves_trimmed_curve() -> Result<()> {
        for (id, _, _) in SPEEDS {
            let mut clip = Layer {
                kind: "video".into(),
                length: 181,
                speed: 1.,
                offset: 5.,
                ..Default::default()
            };
            clip.put_ramp(Ramp::from_document(&json!(id), 181)?)?;
            clip.trim(Edge::Left, 24)?;
            clip.trim(Edge::Right, 113)?;
            let base = clip.clone();
            clip.stretch_speed(0.5, 210)?;
            assert_eq!(clip.length, base.length * 2);
            for i in 0..base.length {
                assert!((base.layer_time(24 + i) - clip.layer_time(24 + 2 * i)).abs() < 1e-7);
            }
            assert!(
                (base.offset + base.curve_speed() * f64::from(base.length - 1)
                    - base.layer_time(base.end() - 1))
                .abs()
                    < 1e-7
            );
            clip.stretch_speed(1., 210)?;
            assert_eq!(base.length, clip.length);
            clip.stretch_speed(-1., 210)?;
            for i in 0..base.length {
                assert!((base.layer_time(24 + i) - clip.layer_time(clip.end() - 1 - i)).abs() < 1e-7);
            }
        }
        Ok(())
    }
    #[test]
    fn speed_ramp_survives_cut_and_flip() -> Result<()> {
        for (id, _, _) in SPEEDS {
            let mut clip = Layer {
                kind: "video".into(),
                length: 91,
                speed: 1.,
                ..Default::default()
            };
            clip.put_ramp(Ramp::from_document(&json!(id), 91)?)?;
            let base = clip.clone();
            assert_eq!(base.layer_time(90), 90.);
            clip.trim(Edge::Left, 32)?;
            for t in 32..=90 {
                assert!((clip.layer_time(t) - base.layer_time(t)).abs() < 1e-8);
            }
            clip.reverse()?;
            for t in 32..=90 {
                assert!((clip.layer_time(t) - base.layer_time(122 - t)).abs() < 1e-8);
            }
        }
        Ok(())
    }
}
