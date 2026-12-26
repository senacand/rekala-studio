// SPDX-License-Identifier: MPL-2.0
//! Placement and interaction rules shared by context menus and dropdowns.
use super::*;

pub(super) const ROW: f32 = 29.;
pub(super) const FIRST_ROW: f32 = 39.;
const GAP: f32 = 2.;
const MARGIN: f32 = 7.;

/// Take a fresh reading when opening a menu. The registry is read-only here.
pub(super) fn hover_delay() -> Duration {
    #[cfg(windows)]
    if let Ok(delay) = windows_registry::CURRENT_USER
        .open(r"Control Panel\Desktop")
        .and_then(|key| key.get_string("MenuShowDelay"))
        && let Ok(ms) = delay.trim().parse::<u32>()
    {
        return Duration::from_millis(u64::from(ms));
    }
    Duration::from_millis(400)
}

/// A dropdown must leave its button clickable, including near the bottom
/// edge where simply flipping around the click would cover the control.
pub(super) fn avoid_button(r: Rect, button: Rect, bounds: Rect) -> Rect {
    if !r.intersects(button.expand(1.)) {
        return r;
    }
    let safe = bounds.shrink(MARGIN);
    [
        pos2(r.left(), button.bottom() + GAP),
        pos2(r.left(), button.top() - r.height() - GAP),
        pos2(button.right() + GAP, r.top()),
        pos2(button.left() - r.width() - GAP, r.top()),
    ]
    .into_iter()
    .map(|origin| Rect::from_min_size(origin, r.size()))
    .find(|candidate| safe.contains_rect(*candidate))
    .unwrap_or(r)
}

/// The pointer can be over a sibling while still headed for the open child.
/// Measure from the last point on the trigger, not the last mouse event:
/// small changes of direction on a diagonal should not swap menus.
struct Aim {
    origin: Pos2,
    progress: f32,
    advanced: Instant,
}

const PAUSE: Duration = Duration::from_millis(220);

impl Aim {
    fn remaining(&mut self, point: Pos2, child: Rect, now: Instant) -> Option<Duration> {
        let edge = self.origin.x.clamp(child.left(), child.right()) - self.origin.x;
        let travel = (point.x - self.origin.x) * edge.signum();
        if travel <= 0. || travel >= edge.abs() || travel + 2. < self.progress {
            return None;
        }
        let fraction = travel / edge.abs();
        let project = |y: f32| self.origin.y + (y - self.origin.y) * fraction;
        if !(project(child.top() - 5.)..=project(child.bottom() + 5.)).contains(&point.y) {
            return None;
        }
        // Count only forward progress. A steady pointer, small tremors and
        // movement straight down the rows must not pin the child indefinitely.
        if travel >= self.progress + 1. {
            self.progress = travel;
            self.advanced = now;
        }
        let remaining = PAUSE.saturating_sub(now.duration_since(self.advanced));
        (!remaining.is_zero()).then_some(remaining)
    }
}

#[derive(Default)]
pub(super) struct Hover {
    aim: Option<Aim>,
    dwell: Option<(usize, Instant)>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Intent {
    Idle,
    Crossing(Duration),
    Select { row: usize, elapsed: Duration },
}

impl Hover {
    pub fn trigger(&mut self, origin: Pos2, now: Instant) {
        self.aim = Some(Aim {
            origin,
            progress: 0.,
            advanced: now,
        });
        self.dwell = None;
    }

    /// Selection is immediate. Only opening a new branch uses the system
    /// delay. Each visible menu owns its own triangle and dwell timer.
    pub fn update(
        &mut self,
        point: Pos2,
        moved: bool,
        row: Option<usize>,
        child: Option<(usize, Rect)>,
        now: Instant,
    ) -> Intent {
        if let Some((trigger, _)) = child
            && row == Some(trigger)
        {
            self.trigger(point, now);
            return Intent::Idle;
        }
        self.dwell = match (row, self.dwell) {
            (Some(i), Some((prev, start))) if i == prev => Some((i, start)),
            (Some(i), _) if moved => Some((i, now)),
            _ => None,
        };
        if let Some((_, bounds)) = child
            && let Some(aim) = &mut self.aim
            && let Some(wait) = aim.remaining(point, bounds, now)
        {
            return Intent::Crossing(wait);
        }
        self.aim = None;
        match self.dwell {
            Some((row, start)) => Intent::Select {
                row,
                elapsed: now.duration_since(start),
            },
            None => Intent::Idle,
        }
    }
}

impl Action {
    /// Only actions that construct another menu may run on hover. Actions
    /// which change a document or present a picker always require activation.
    pub(super) fn is_branch(&self) -> bool {
        matches!(
            self,
            Self::More(..)
                | Self::AddMenu("2D" | "3D")
                | Self::Object(context::Item::Transitions | context::Item::ChooseBoundary(..))
                | Self::SelectionActions
                | Self::SceneOptions
                | Self::TimelineSettings
                | Self::GuideMenu
                | Self::AimMenu
                | Self::Add(kinds::FEED)
                | Self::Filters
                | Self::Quality
                | Self::Arrange("menu")
        )
    }
}

impl Menu {
    pub(super) fn root(&self) -> &Self {
        self.parents.first().unwrap_or(self)
    }

    pub(super) fn row_top(&self, r: Rect) -> f32 {
        r.top() + FIRST_ROW + ROW * self.selected.saturating_sub(self.first) as f32
    }
}

impl App {
    /// Dismissal happens on pointer-down, but the underlying button fires on
    /// release. Match by widget ID, not by a menu title or a clamped position.
    pub(in crate::desktop) fn menu_button_clicked_again(&mut self, ctx: &egui::Context) -> bool {
        let (pressed, released, down) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.primary_down(),
            )
        });
        if pressed {
            self.menu_press = self.menu.as_ref().and_then(|m| m.root().opener);
        }
        if down {
            return false;
        }
        let prior = self.menu_press.take();
        released && prior.is_some() && ctx.interaction_snapshot(|i| i.clicked == prior)
    }
}

/// Keep the first command level with its parent row, leaving room for the
/// search field above it. If both sides are blocked, retain back navigation.
pub(super) fn adjacent(bounds: Rect, parents: &[Rect], row_top: f32, size: Vec2) -> Option<Rect> {
    let parent = parents.last()?;
    let safe = bounds.shrink(MARGIN);
    let y = (row_top - FIRST_ROW).clamp(safe.top(), (safe.bottom() - size.y).max(safe.top()));
    [parent.right() + GAP, parent.left() - size.x - GAP]
        .into_iter()
        .map(|left| Rect::from_min_size(pos2(left, y), size))
        .find(|panel| safe.contains_rect(*panel) && !parents.iter().any(|p| p.intersects(*panel)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_path_survives_turns_but_never_traps_a_stationary_pointer() {
        let now = Instant::now();
        for sign in [1.0_f32, -1.] {
            let child = rect(if sign > 0. { 660. } else { 300. - 342. }, 105., 342., 390.);
            let branch = Some((1, child));
            let mut hover = Hover::default();
            let at = |x: f32, y: f32| pos2(480. + x * sign, 175. + y);
            let ms = |millis| now + Duration::from_millis(millis);
            hover.trigger(at(0., 0.), now);
            assert_eq!(
                hover.update(at(70., 40.), true, Some(2), branch, ms(60)),
                Intent::Crossing(PAUSE)
            );
            // A near-vertical sample is inside the original triangle even
            // when its instantaneous direction would point outside it.
            assert_eq!(
                hover.update(at(72., 100.), true, Some(4), branch, ms(180)),
                Intent::Crossing(PAUSE)
            );
            assert!(matches!(
                hover.update(at(72., 101.), true, Some(4), branch, ms(300)),
                Intent::Crossing(_)
            ));
            assert_eq!(
                hover.update(at(72., 101.), false, Some(4), branch, ms(180) + PAUSE),
                Intent::Select {
                    row: 4,
                    elapsed: PAUSE
                }
            );
        }
    }

    #[test]
    fn the_parent_takes_over_immediately_when_moving_away_or_along_rows() {
        let now = Instant::now();
        let child = Some((2, rect(660., 105., 342., 390.)));
        let mut hover = Hover::default();
        let selected = Intent::Select {
            row: 3,
            elapsed: Duration::ZERO,
        };
        for to in [
            pos2(480., 205.),
            pos2(465., 205.),
            pos2(489., 205.),
            pos2(530., 121.),
        ] {
            hover.trigger(pos2(480., 175.), now);
            assert_eq!(hover.update(to, true, Some(3), child, now), selected);
        }
        hover.trigger(pos2(480., 175.), now);
        assert!(matches!(
            hover.update(pos2(590., 256.), true, Some(5), child, now),
            Intent::Crossing(_)
        ));
        // Reverse inside the triangle before reaching the child.
        assert_eq!(
            hover.update(pos2(565., 205.), true, Some(3), child, now),
            selected
        );
        // After entering a child, returning to its parent must not reuse the old triangle.
        hover.trigger(pos2(480., 175.), now);
        assert_eq!(
            hover.update(pos2(680., 256.), true, None, child, now),
            Intent::Idle
        );
        assert_eq!(
            hover.update(pos2(565., 205.), true, Some(3), child, now),
            selected
        );
    }

    #[test]
    fn switching_branches_keeps_the_new_rows_dwell_after_closing_the_old_child() {
        let now = Instant::now();
        let mut hover = Hover::default();
        let child = Some((2, rect(660., 105., 342., 390.)));
        let from = pos2(480., 175.);
        let to = pos2(480., 209.);
        assert_eq!(hover.update(from, false, Some(2), child, now), Intent::Idle);
        assert_eq!(
            hover.update(to, true, Some(3), child, now),
            Intent::Select {
                row: 3,
                elapsed: Duration::ZERO
            }
        );
        let delay = Duration::from_millis(400);
        assert_eq!(
            hover.update(to, false, Some(3), None, now + delay),
            Intent::Select {
                row: 3,
                elapsed: delay
            }
        );
        // Restoring a menu with the keyboard must not arm hover.
        assert_eq!(
            Hover::default().update(to, false, Some(3), None, now),
            Intent::Idle
        );
    }

    #[test]
    fn side_and_anchor_follow_the_visible_row() -> Result<()> {
        let bounds = rect(0., 0., 1248., 710.);
        let child = vec2(342., 300.);
        let place = |x, y| adjacent(bounds, &[rect(x, 50., 342., 500.)], y, child);
        let right = place(180., 202.).context("right")?;
        assert_eq!(right.left(), 524.);
        assert_eq!(right.top() + FIRST_ROW, 202.);
        let left = place(870., 690.).context("left")?;
        assert_eq!(left.right(), 868.);
        assert_eq!(left.bottom(), 703.);
        assert!(adjacent(rect(0., 0., 600., 710.), &[rect(8., 10., 342., 310.)], 65., child).is_none());
        let first = rect(220., 46., 342., 400.);
        let second = rect(564., 60., 342., 420.);
        assert!(adjacent(bounds, &[first, second], 105., child).is_none());
        Ok(())
    }
}
