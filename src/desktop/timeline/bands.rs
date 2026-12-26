// SPDX-License-Identifier: MPL-2.0
//! A clip span and its visibility are two different things. Keep off/faded
//! sections of the span editable, including single-tick visibility flashes.
use super::*;
use std::sync::Weak;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    On,
    Off,
    Faded,
}

#[derive(Debug, PartialEq)]
struct Run {
    start: i32,
    end: i32,
    state: State,
}

fn intervals(l: &Layer) -> Vec<Run> {
    let start = l.start;
    let end = l.end();
    if start >= end {
        return Vec::new();
    }
    let alpha = if l.prop("outOpacity").is_some() {
        "outOpacity"
    } else {
        "opacity"
    };
    let state = |t| {
        if !l.visible(t) {
            State::Off
        } else if l.v(alpha, t, 1.) <= 0.01 {
            State::Faded
        } else {
            State::On
        }
    };
    let mut changes = BTreeSet::new();
    for key in [l.visibility(), alpha] {
        if let Some(prop) = l.prop(key) {
            for k in prop
                .track
                .keys
                .iter()
                .filter(|k| k.frame >= start && k.frame < end)
            {
                for at in [k.frame - 1, k.frame, k.frame + 1] {
                    if at > start && at < end {
                        changes.insert(at);
                    }
                }
            }
        }
    }
    // Switches hold. Only opacity needs sampling between keyframes.
    if l.prop(alpha).is_some_and(|p| p.track.keys.len() > 1) {
        let step = (l.length / 2500).max(1) as usize;
        changes.extend((start..end).step_by(step));
    }
    let mut first = start;
    let mut current = state(start);
    let mut runs = vec![];
    for at in changes {
        let next = state(at);
        if current != next {
            runs.push(Run {
                start: first,
                end: at,
                state: current,
            });
            first = at;
            current = next;
        }
    }
    runs.push(Run {
        start: first,
        end,
        state: current,
    });
    runs
}

#[derive(Default)]
pub(super) struct Visibility {
    layers: HashMap<String, (Weak<Layer>, Vec<Run>)>,
}
impl Visibility {
    fn spans(&mut self, l: &Arc<Layer>) -> &[Run] {
        if self.layers.len() > 1024 {
            self.layers.clear();
        }
        let row = self.layers.entry(l.id.clone()).or_default();
        if row.0.as_ptr() != Arc::as_ptr(l) {
            row.0 = Arc::downgrade(l);
            row.1 = intervals(l);
        }
        &row.1
    }
    pub fn paint(&mut self, p: &Painter, r: Rect, axis: Axis, l: &Arc<Layer>, tone: Color, c: Palette) {
        let runs = self.spans(l);
        let left = axis.time(axis.r.left() - 1.);
        let right = axis.time(axis.r.right() + 1.);
        for run in runs
            .iter()
            .skip(runs.partition_point(|v| v.end <= left))
            .take_while(|v| v.start <= right)
        {
            let (ink, opacity) = match run.state {
                State::Off => (c.line, 0.17),
                State::On => (tone, 0.28),
                State::Faded => (c.amber, 0.19),
            };
            let face = axis.span(r, run.start, run.end);
            fill(p, face, c.base.lerp_to_gamma(ink, opacity));
            if run.state != State::Off {
                fill(
                    p,
                    area(face, 0., 0., face.width(), 1.5),
                    c.base.lerp_to_gamma(ink, 0.70),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn off_on_off_remains_visible_on_long_sources() -> Result<()> {
        let catalog = Catalog::load()?;
        let mut clip = Arc::new(catalog.create("text", "A", 125_000)?);
        let mut cache = Visibility::default();
        assert_eq!(cache.spans(&clip).len(), 1);
        let field = clip.visibility();
        let l = Arc::make_mut(&mut clip);
        for (tick, v) in [(0, 0.), (78261, 1.), (78262, 0.)] {
            l.prop_mut(field)?.set(tick, v, true)?;
        }
        let runs = cache.spans(&clip);
        assert_eq!(runs.len(), 3);
        assert_eq!(
            runs[1],
            Run {
                start: 78261,
                end: 78262,
                state: State::On
            }
        );
        Arc::make_mut(&mut clip).prop_mut("opacity")?.set(0, 0., false)?;
        assert_eq!(cache.spans(&clip)[1].state, State::Faded);
        Ok(())
    }
}
