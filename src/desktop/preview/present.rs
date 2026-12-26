// SPDX-License-Identifier: MPL-2.0
//! A worker response is either an exact cache entry, a transient motion
//! sample for this drag, or stale. Only exact responses populate the cache.
use super::*;

pub(super) struct MotionFrame {
    key: Signature,
    frame: Rendered,
    world: Option<Arc<Source>>,
}

/// Keep frames in [playhead, playhead + capacity) in preference to older
/// frames or far-future work. Never evict the current picture for a late job.
fn retain_window<T>(slots: &mut BTreeMap<i32, T>, t: i32, cap: usize) {
    while slots.len() > cap {
        if slots.first_key_value().is_some_and(|(&tick, _)| tick < t) {
            slots.pop_first();
        } else {
            slots.pop_last();
        }
    }
}

impl Preview {
    fn worker_stopped(&mut self, t: i32) {
        let message = self
            .terminated
            .get_or_init(|| "GPU preview stopped. Try Reload preview.".to_string());
        if self.fault.as_ref() != Some(message) {
            self.fault = Some(message.clone());
        }
        self.warm = false;
        self.current = false;
        self.inflight = None;
        self.failed = Some(t);
    }
    fn record_load(&mut self, response: &Output, e: &Editor, canvas: bool) {
        self.elapsed = response.elapsed.as_secs_f32() * 1000.;
        if (response.playing || e.in_gesture())
            && !self.warm
            && canvas
            && e.quality == super::super::MonitorQuality::Auto
        {
            self.pressure = if self.elapsed > 22. {
                (self.pressure + 3).min(12)
            } else {
                self.pressure.saturating_sub(1)
            };
            if self.pressure >= 10 {
                self.reduced = true;
            }
        }
    }

    fn accept(&mut self, response: Output, t: i32) {
        let tick = response.tick;
        if response.disk {
            self.disk.insert(tick);
        }
        if response.playing && tick > t {
            self.prepared += 1;
        }
        if response.loaded {
            self.hits += 1;
        }
        if let Some(reason) = response.storage_error {
            self.disk.clear();
            self.warm = false;
            self.fault = Some(format!("Disk preview unavailable · {reason}"));
        }
        match response.answer {
            Ok(frame) => {
                if response.disk && tick >= t + self.capacity as i32 {
                    return;
                }
                self.slots.entry(tick).or_insert_with(|| Slot {
                    world: response.world,
                    frame: Arc::new(frame),
                });
                retain_window(&mut self.slots, t, self.capacity);
            }
            Err(msg) => {
                self.failed = Some(tick);
                self.warm = false;
                self.fault = Some(msg);
            }
        }
    }

    pub(super) fn receive(
        &mut self,
        e: &Editor,
        key: &Signature,
        monitor: Monitor<'_>,
    ) -> Option<MotionFrame> {
        let mut intermediate = None;
        let t = e.focus.time;
        loop {
            let response = match self.result.try_recv() {
                Ok(x) => x,
                Err(crossbeam_channel::TryRecvError::Empty) => break,
                Err(crossbeam_channel::TryRecvError::Disconnected) => {
                    self.worker_stopped(t);
                    return None;
                }
            };
            self.counts = response.counts;
            let exact = response.key == *key;
            if !exact && (self.current || response.tick != t || !response.key.follows_motion(key, e)) {
                continue;
            }
            if self.inflight.as_ref().is_some_and(|x| {
                x.key == response.key
                    && (x.last == response.tick
                        || response.answer.is_err()
                        || response.storage_error.is_some())
            }) {
                self.inflight = None;
            }
            self.record_load(&response, e, key.canvas(monitor));
            if exact {
                self.accept(response, t);
            } else if let Ok(frame) = response.answer {
                intermediate = Some(MotionFrame {
                    key: response.key,
                    frame,
                    world: response.world,
                });
            }
        }
        intermediate
    }

    pub(super) fn present(
        &mut self,
        e: &Editor,
        key: &Signature,
        available: bool,
        review: Option<Arc<Rendered>>,
        intermediate: Option<MotionFrame>,
    ) {
        let t = e.focus.time;
        let was_reviewing = self.reviewing;
        self.reviewing = review.is_some();
        if let Some(rendered) = review {
            self.show(t, rendered, key, None);
            return;
        }
        if was_reviewing {
            self.current = false;
        }
        if available || e.focus.playing || !self.current || self.tick.is_none() {
            // A sample between two drag positions never reports an exact hit.
            if let Some((&time, slot)) = self.slots.range(..=t).next_back() {
                self.show(time, slot.frame.clone(), key, slot.world.clone());
            } else if let Some(motion) = intermediate {
                self.show(t, Arc::new(motion.frame), &motion.key, motion.world);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_keeps_current_and_near_future_even_if_jobs_arrive_out_of_order() {
        let mut slots = BTreeMap::new();
        for tick in [22, 20, 19, 21, 44, 16, 18, 23] {
            slots.insert(tick, ());
            retain_window(&mut slots, 20, 3);
        }
        assert_eq!(slots.keys().copied().collect::<Vec<_>>(), [20, 21, 22]);
        slots.insert(23, ());
        retain_window(&mut slots, 21, 3);
        assert_eq!(slots.keys().copied().collect::<Vec<_>>(), [21, 22, 23]);
    }
}
