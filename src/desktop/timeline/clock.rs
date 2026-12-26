// SPDX-License-Identifier: MPL-2.0
//! Map the visible ruler to project time. Keep the playhead and text readable
//! when a label, a review marker and an animation key share the same frame.
use super::*;

fn spacing(ppf: f32) -> i32 {
    [
        1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200, 14400, 36000, 72000, 216000,
    ]
    .into_iter()
    .find(|n| *n as f32 * ppf > 88.)
    .unwrap_or(216000)
}
fn first_tick(left: i32, origin: i32, step: i32) -> i32 {
    let offset = left.saturating_add(origin).rem_euclid(step);
    left.saturating_add((step - offset) % step)
}

#[derive(Default)]
pub(super) struct Hand {
    gaps: Vec<(f32, f32)>,
}
impl Hand {
    pub fn protect(&mut self, y: f32, half: f32) {
        self.gaps.push((y - half - 1., y + half + 1.));
    }
    pub fn draw(&self, p: &Painter, r: Rect, at: f32, end: f32, c: Palette) {
        if at < r.left() - 0.5 || at > r.right() {
            return;
        }
        let x = at.round();
        let y = r.top() + 7.;
        let stroke = |a: f32, b: f32| {
            if b <= a {
                return;
            }
            fill(p, rect(x - 2., a, 4., b - a), c.base);
            fill(p, rect(x - 1., a, 2., b - a), c.playhead);
        };
        let mut top = y;
        for &(a, b) in &self.gaps {
            stroke(top, a.min(end));
            top = top.max(b);
        }
        stroke(top, end);
        draw_diamond(p, pos2(x, y), 8., c.base, true);
        draw_diamond(p, pos2(x, y), 6.4, c.playhead, true);
    }
}

pub(super) fn ticks(app: &App, p: &Painter, r: Rect, sc: &Source, axis: Axis) {
    let c = app.kit.colors;
    let step = spacing(axis.ppf);
    let origin = timeline_origin(&app.e);
    let start = first_tick(axis.time(r.left()), origin, step);
    let end = axis.time(r.right()).min(sc.ticks - 1);
    let head = axis.x(app.e.focus.time);
    let mut obstacles = vec![head];
    if let Ok(scope) = rekala_studio::scope::Scope::current(&app.e) {
        obstacles.extend(
            app.e
                .marks()
                .iter()
                .map(|m| axis.x(scope.local(int(m, "frame", 0))))
                .filter(|&x| x >= r.left() && x <= r.right()),
        );
    }
    obstacles.sort_by(f32::total_cmp);
    for t in (start..=end).step_by(step as usize) {
        let x = axis.x(t);
        let mut at = x + 5.;
        let code = timecode(t.saturating_add(origin));
        let value = if step < 60 {
            &code
        } else {
            code.get(..code.len().saturating_sub(3)).unwrap_or(&code)
        };
        let w = measure(p, value, 12.) + 3.;
        let limit = (x + step as f32 * axis.ppf - 2.).min(r.right() - 1.);
        for &m in obstacles
            .iter()
            .skip(obstacles.partition_point(|&x| x + 10. < at))
        {
            if m - 5. > at + w {
                break;
            }
            at = m + 11.;
        }
        if at + w <= limit {
            label(p, rect(at, r.top() + 2., w, 26.), value, 12., c.secondary);
        }
        vline(p, rect(x, r.top() + 21., 1., 10.), x, c.weak);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visible_clock_stays_aligned_to_parent() {
        assert_eq!(spacing(1.4), 120);
        assert_eq!(spacing(1.5), 60);
        assert_eq!(first_tick(0, 74, 120), 46);
        assert_eq!(first_tick(164, 74, 120), 166);
        assert_eq!(first_tick(166, 74, 120), 166);
        assert_eq!(first_tick(0, -9, 120), 9);
    }
}
