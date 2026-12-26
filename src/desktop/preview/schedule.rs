// SPDX-License-Identifier: MPL-2.0
//! Preview planning. The playhead takes priority, then a contiguous run ahead.
//! Background work is bounded so a seek can interrupt it between frames.
use super::*;

const MAX_BATCH: i32 = 8;
const PLAYBACK_AHEAD: i32 = 72;
const IDLE_AHEAD: i32 = 42;
const IDLE_AFTER: Duration = Duration::from_millis(625);

/// Disk and GPU caches are independent. Each budget limits how many NEW
/// frames we can add. Existing disk frames in the range cost nothing.
fn manual_end(start: i32, end: i32, disk: &BTreeSet<i32>, capacity: usize) -> Option<i32> {
    let mut remaining = capacity.saturating_sub(disk.len());
    let mut until = None;
    for tick in start..=end {
        if !disk.contains(&tick) {
            if remaining == 0 {
                break;
            }
            remaining -= 1;
        }
        until = Some(tick);
    }
    until
}

/// Find the first contiguous gap, independent of the worker's completion order.
pub(super) fn first_missing<T>(slots: &BTreeMap<i32, T>, start: i32, stop: i32) -> i32 {
    let mut next = start;
    if start < stop {
        for (&tick, _) in slots.range(start..stop) {
            if tick != next {
                break;
            }
            next += 1;
        }
    }
    next
}

fn batch_end(first: i32, end: i32, contains: impl Fn(i32) -> bool) -> i32 {
    let mut last = first;
    let stop = end.min(first.saturating_add(MAX_BATCH - 1));
    while last < stop && !contains(last + 1) {
        last += 1;
    }
    last
}

impl Target {
    fn covers(&self, key: &Signature, tick: i32, missing: i32, playing: bool) -> bool {
        self.key == *key
            && ((self.tick..=self.last).contains(&missing)
                || (playing && self.last < tick && tick - self.last <= 3))
    }
}

impl Preview {
    pub(super) fn start_manual(&mut self, e: &Editor, scene: &Source, key: &Signature, monitor: Monitor<'_>) {
        if !self.warm || self.start.is_some() {
            return;
        }
        let t = e.focus.time;
        let end = e.focus.play_range(scene)[1];
        let end = if end >= t { end } else { scene.ticks - 1 };
        let spill = if key.canvas(monitor) {
            storage::capacity(self.disk_gib, key.bytes()).unwrap_or(0)
        } else {
            0
        };
        self.until = if spill > 0 {
            manual_end(t, end, &self.disk, spill as usize)
        } else {
            Some(end.min(t + self.capacity as i32 - 1))
        };
        // A full disk cache is a completed range. Asking the worker to
        // write one more frame would discard its still-valid spool.
        if self.until.is_none() {
            self.warm = false;
            self.suppressed = true;
            return;
        }
        self.start = Some(t);
        self.next_storage = t;
    }

    fn horizon(&self, e: &Editor, scene: &Source, key: &Signature, monitor: Monitor<'_>) -> i32 {
        let t = e.focus.time;
        if self.warm {
            return self.until.unwrap_or(t);
        }
        let idle = self.idle && !self.suppressed && !e.focus.playing && key.canvas(monitor);
        let elapsed = self.waiting.elapsed();
        if idle && elapsed < IDLE_AFTER {
            self.ctx.request_repaint_after(IDLE_AFTER.saturating_sub(elapsed));
        }
        let ahead = if e.in_gesture() {
            0
        } else if e.focus.playing && self.rolling {
            PLAYBACK_AHEAD
        } else if idle && elapsed >= IDLE_AFTER {
            IDLE_AHEAD
        } else {
            0
        };
        (t + ahead.min(self.capacity as i32 - 1)).min(scene.ticks - 1)
    }

    pub(super) fn schedule(
        &mut self,
        e: &Editor,
        scene: &Source,
        key: Signature,
        monitor: Monitor<'_>,
        mut missing: i32,
    ) -> Result<()> {
        let t = e.focus.time;
        let end = self.horizon(e, scene, &key, monitor);
        let spill = self.warm
            && self.disk_gib > 0
            && key.canvas(monitor)
            && missing > t
            && storage::capacity(self.disk_gib, key.bytes()).is_some_and(|n| n > 0);
        if spill {
            // Include the currently displayed texture and already cached GPU frames.
            // Rebuild on the worker so the UI never waits for texture readback.
            missing = self.next_storage;
            while missing <= end && self.disk.contains(&missing) {
                missing += 1;
            }
            self.next_storage = missing;
        }
        if missing > end || self.failed == Some(missing) {
            if self.warm {
                self.warm = false;
                self.suppressed = true;
            }
            return Ok(());
        }
        if self
            .inflight
            .as_ref()
            .is_some_and(|r| r.covers(&key, t, missing, e.focus.playing))
        {
            return Ok(());
        }
        let (last, budget) = if spill {
            (
                batch_end(missing, end, |n| self.disk.contains(&n)),
                u64::from(self.disk_gib) << 30,
            )
        } else {
            (
                batch_end(missing, end.min(t + self.capacity as i32 - 1), |n| {
                    self.slots.contains_key(&n)
                }),
                0,
            )
        };
        self.request(e, key, missing, last, budget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contiguous_read_ahead_stops_at_gaps_and_restarts_as_the_playhead_moves() {
        let slots = [4, 1, 0, 2, 6]
            .into_iter()
            .map(|t| (t, ()))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(first_missing(&slots, 0, 7), 3);
        assert_eq!(first_missing(&slots, 0, 2), 2);
        assert_eq!(first_missing(&slots, 4, 7), 5);
        assert_eq!(first_missing(&slots, 12, 7), 12);
        assert_eq!(batch_end(3, 50, |x| slots.contains_key(&x)), 3);
        assert_eq!(batch_end(7, 50, |_| false), 14);
        assert_eq!(batch_end(50, 50, |_| false), 50);
    }
    #[test]
    fn spill_respects_full_partial_and_already_rendered_ranges() {
        let disk = BTreeSet::from([0, 2, 3, 4]);
        assert_eq!(manual_end(1, 80, &disk, 4), None);
        assert_eq!(manual_end(2, 80, &disk, 4), Some(4));
        assert_eq!(manual_end(1, 80, &disk, 6), Some(5));
        assert_eq!(manual_end(1, 3, &disk, 8), Some(3));
        assert_eq!(manual_end(3, 3, &disk, 0), Some(3));
        assert_eq!(manual_end(1, 2, &disk, 0), None);
    }
}
