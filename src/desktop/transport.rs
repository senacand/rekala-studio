// SPDX-License-Identifier: MPL-2.0
//! Anchor the playhead to the audio device. Fall back to elapsed time
//! from the last accepted tick when the device stops reporting progress.
use super::*;

#[derive(Default)]
pub(super) struct Clock {
    anchor: Option<(Instant, i32)>,
}

impl Clock {
    pub(super) fn reset(&mut self) {
        self.anchor = None;
    }

    fn advance(&mut self, now: Instant, audio: Option<i32>, focus: &mut Focus, [start, end]: [i32; 2]) {
        let mut tick = if let Some(t) = audio {
            self.anchor = Some((now, t));
            t
        } else {
            let (since, at) = *self.anchor.get_or_insert((now, focus.time));
            at.saturating_add((now.saturating_duration_since(since).as_secs_f64() * 60.).floor() as i32)
        };
        if tick > end {
            if focus.looping {
                tick = start + (tick - start).rem_euclid(end - start + 1);
                self.anchor = Some((now, tick));
            } else {
                focus.playing = false;
                tick = end;
                self.reset();
            }
        }
        focus.time = tick.clamp(start, end);
    }
}

impl App {
    pub(super) fn advance(&mut self, ctx: &egui::Context) {
        if self.e.focus.playing
            && let Some(sc) = self.e.active()
        {
            let range = self.e.focus.play_range(sc);
            let audio = self.sound.now(&self.e);
            self.transport
                .advance(Instant::now(), audio, &mut self.e.focus, range);
            ctx.request_repaint_after(Duration::from_millis(4));
        } else {
            self.transport.reset();
        }
    }

    pub(super) fn toggle_play(&mut self) {
        if let Some(sc) = self.e.active() {
            let [start, end] = self.e.focus.play_range(sc);
            if !self.e.focus.playing && !(start..end).contains(&self.e.focus.time) {
                self.e.seek(start);
            }
            self.e.focus.playing = !self.e.focus.playing;
            self.transport.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_fallback_loop_and_stop_share_an_inclusive_clock() {
        let mut focus = Focus {
            time: 22,
            playing: true,
            ..Default::default()
        };
        let start = Instant::now();
        let mut clock = Clock::default();
        clock.advance(start, Some(25), &mut focus, [20, 30]);
        assert_eq!(focus.time, 25);
        clock.advance(start + Duration::from_millis(67), None, &mut focus, [20, 30]);
        assert_eq!(focus.time, 29);
        clock.advance(start + Duration::from_millis(117), None, &mut focus, [20, 30]);
        assert_eq!(focus.time, 21);
        clock.advance(start + Duration::from_millis(155), None, &mut focus, [20, 30]);
        assert_eq!(focus.time, 23);
        clock.advance(start + Duration::from_millis(230), None, &mut focus, [23, 23]);
        assert_eq!(focus.time, 23);
        assert!(focus.playing);
        focus.looping = false;
        clock.advance(start + Duration::from_millis(310), Some(31), &mut focus, [20, 30]);
        assert_eq!(focus.time, 30);
        assert!(!focus.playing);
    }
}
