// SPDX-License-Identifier: MPL-2.0
//! Select two pictures from the same continuous shot. The decoder resamples
//! video to 60 ticks a second. A repeated tick is not another camera exposure.
use super::{Layer, Project, Source, View, int, n};

const MAX_GAP: i32 = 12;

#[derive(Clone, Copy, Debug)]
pub(super) struct Reference {
    pub tick: i32,
    /// Elapsed timeline ticks between the actual source pictures. This can
    /// be fractional, e.g. one picture every 2.5 ticks for a 24 fps clip.
    pub elapsed: f32,
}

#[derive(Clone, Copy)]
struct Clock {
    now: i32,
    other: i32,
    speed: f64,
    depth: usize,
}

#[derive(Default)]
struct Scan {
    // Select the slowest visible cadence. Prefer the closest distinct
    // picture if rounding would otherwise skip one or repeat the current one.
    period: f64,
    pictures: i64,
    mixed: bool,
    scenes: usize,
}

// The inverse of fps=60:round=near. A frame whose timestamp lands exactly
// halfway between two ticks starts on the later tick.
fn picture(tick: i32, fps: f64, time_base: f64) -> i64 {
    // A container may quantize timestamps before the 60 Hz conversion.
    // For 24 fps in a millisecond clock, 208.33 ms becomes 208 ms (tick
    // 12, not 13). Work backwards through both nearest-round operations.
    let boundary = (f64::from(tick) + 0.5) / 60.;
    let cutoff = if (1e-12..=1. / fps).contains(&time_base) {
        ((boundary / time_base - 1e-8).ceil() - 0.5) * time_base
    } else {
        boundary
    };
    ((cutoff * fps - 1e-8).ceil() as i64 - 1).max(0)
}

impl Scan {
    fn footage(&mut self, p: &Project, row: &Layer, clock: Clock) -> Option<()> {
        let Some(asset) = p.asset(&row.asset) else {
            return Some(());
        };
        let duration = int(asset, "frames", row.length).max(1);
        let a = row.video_tick(clock.now, duration);
        let b = row.video_tick(clock.other, duration);
        let hold = |t| row.f("holdFrame", t, -1.).round() >= 0.;
        if hold(clock.now) || hold(clock.other) {
            return (hold(clock.now) && hold(clock.other) && a == b).then_some(());
        }
        if row.repeat && wrapped(row, clock, duration) {
            return None;
        }
        let fps = n(asset, "sourceFps", 60.).clamp(0., 1000.);
        let base = n(asset, "sourceTimeBase", 0.);
        let speed = row.retimed(f64::from(clock.now)).1.abs() * clock.speed;
        if !(fps > 0. && speed > 0.) {
            return Some(());
        }
        let period = (60. / (fps * speed)).clamp(1., f64::from(MAX_GAP));
        self.mixed |= self.period > 0. && (period - self.period).abs() > 0.01;
        if period > self.period {
            self.period = period;
            self.pictures = (picture(a, fps, base) - picture(b, fps, base)).abs();
        }
        Some(())
    }

    fn scene(&mut self, p: &Project, sc: &Source, clock: Clock, world_only: bool) -> Option<()> {
        // Match the compositor's traversal budget even for cyclic input.
        self.scenes += 1;
        if self.scenes > 512 || clock.depth >= 32 {
            return None;
        }
        for layer in &sc.layers {
            if world_only && !layer.world() {
                continue;
            }
            if !matches!(layer.kind.as_str(), "video" | "scene" | "set" | "camera" | "feed") {
                continue;
            }
            if layer.visible(clock.now) != layer.visible(clock.other) {
                return None;
            }
            if layer.visible(clock.now) {
                self.layer(p, layer, clock)?;
            }
        }
        Some(())
    }

    fn layer(&mut self, p: &Project, row: &Layer, clock: Clock) -> Option<()> {
        match row.kind.as_str() {
            "video" => self.footage(p, row, clock),
            "scene" | "set" => {
                let inner = p.source(&row.source)?;
                if (row.repeat || row.kind == "set") && wrapped(row, clock, inner.ticks) {
                    return None;
                }
                let next = Clock {
                    depth: clock.depth + 1,
                    now: row.time(clock.now, inner.ticks),
                    other: row.time(clock.other, inner.ticks),
                    speed: clock.speed * row.retimed(f64::from(clock.now)).1.abs(),
                };
                self.scene(p, inner, next, false)
            }
            _ => Some(()),
        }
    }
}

fn wrapped(row: &Layer, clock: Clock, span: i32) -> bool {
    let cycle = |t| (row.layer_time(t) / f64::from(span.max(1))).floor();
    cycle(clock.now) != cycle(clock.other)
}

/// Choose one reference. A longer search never crosses an off key, a
/// visibility boundary, or a loop, even when both endpoints look alike.
pub(super) fn reference(v: &View<'_>, row: &Layer, effect: &Layer, future: bool) -> Option<Reference> {
    let mut result = None;
    let mut best = f64::INFINITY;
    for gap in 1..=MAX_GAP {
        let tick = v.tick.checked_add(if future { gap } else { -gap })?;
        if !(0..v.source.ticks).contains(&tick)
            || !effect.visible(tick)
            || !row.visible(tick)
            || v.source.effect_owner(effect, tick) != row.id
        {
            break;
        }
        let clock = Clock {
            now: v.tick,
            other: tick,
            speed: 1.,
            depth: 0,
        };
        let mut scan = Scan::default();
        let continuity = match row.kind.as_str() {
            "output" => scan.scene(v.project, v.source, clock, false),
            "camera" | "feed" => scan.scene(v.project, v.source, clock, true),
            _ => scan.layer(v.project, row, clock),
        };
        if continuity.is_none() {
            break;
        }
        let period = scan.period.max(1.);
        let score = (f64::from(gap) - period).abs() + period * (scan.pictures - 1).abs() as f64;
        if score < best {
            best = score;
            let elapsed = if !scan.mixed && scan.pictures == 1 {
                period
            } else {
                f64::from(gap)
            };
            result = Some(Reference {
                tick,
                elapsed: elapsed as f32,
            });
        }
        if f64::from(gap) >= period.ceil() {
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_centres_match_round_to_nearest_decoder() {
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6, 7].map(|t| picture(t, 24., 0.)),
            [0, 0, 0, 1, 1, 2, 2, 2]
        );
        assert_eq!(
            [0, 1, 2, 3, 4, 5].map(|t| picture(t, 30., 0.)),
            [0, 0, 1, 1, 2, 2]
        );
        assert_eq!(picture(1001, 30_000. / 1001., 0.), 500);
        assert_eq!(picture(12, 24., 0.), 4);
        assert_eq!(picture(12, 24., 0.001), 5);
    }
}
