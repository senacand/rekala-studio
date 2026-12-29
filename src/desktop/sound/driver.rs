// SPDX-License-Identifier: MPL-2.0
//! Output clock. Only samples accepted by the audio backend advance playback.
//! Mixing, decoding and meter computation stay on the producer thread.
use super::*;
use rodio::cpal::{self, traits::DeviceTrait, traits::HostTrait};
use std::sync::atomic::{AtomicU32, AtomicUsize};

#[derive(Default)]
pub(super) struct Clock {
    samples: AtomicUsize,
    gain: AtomicU32,
    stopped: AtomicBool,
    late: AtomicBool,
    pub rate: AtomicU32,
    #[cfg(debug_assertions)]
    pub tap: Option<Arc<[AtomicU32]>>,
}
impl Clock {
    pub fn volume(&self, gain: f32) {
        self.gain.store(gain.to_bits(), Ordering::Relaxed);
    }
    pub fn elapsed(&self) -> i32 {
        (self.samples.load(Ordering::Acquire) / (audio::TICK * 2)) as i32
    }
    pub fn active(&self) -> bool {
        !self.stopped.load(Ordering::Acquire) && !self.late.load(Ordering::Acquire)
    }
    pub fn retire(&self) {
        self.late.store(true, Ordering::Release);
    }
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
    }
}
struct Block {
    pcm: Vec<[f32; 2]>,
    index: usize,
    base: usize,
    clock: Arc<Clock>,
    gain: f32,
}
impl Block {
    fn new(pcm: Vec<[f32; 2]>, first: usize, clock: Arc<Clock>) -> Self {
        Self {
            pcm,
            index: 0,
            base: first,
            clock,
            gain: 0.,
        }
    }
}
impl Iterator for Block {
    type Item = f32;
    fn next(&mut self) -> Option<Self::Item> {
        let channel = self.index % 2;
        let sample = self.pcm.get(self.index / 2)?[channel];
        if channel == 0 {
            if !self.clock.active() {
                return None;
            }
            self.gain = f32::from_bits(self.clock.gain.load(Ordering::Relaxed));
        }
        let position = self.base + self.index;
        self.index += 1;
        let value = sample * self.gain;
        #[cfg(debug_assertions)]
        if let Some(tap) = &self.clock.tap {
            // A diagnostic tap is always silent, even after its buffer is full.
            if let Some(v) = tap.get(position) {
                v.store(value.to_bits(), Ordering::Relaxed);
            }
            if channel == 1 {
                self.clock.samples.store(position + 1, Ordering::Release);
            }
            return Some(0.);
        }
        if channel == 1 {
            self.clock.samples.store(position + 1, Ordering::Release);
        }
        Some(value)
    }
}
impl rodio::Source for Block {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn sample_rate(&self) -> u32 {
        audio::HZ
    }
    fn channels(&self) -> u16 {
        2
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(self.pcm.len() as f64 / audio::HZ as f64))
    }
}

/// Only the latest cue matters. Pausing drops its Run and signals the clock,
/// without placing a shutdown sentinel in the worker's mailbox.
pub(super) struct OutputQueue {
    send: Sender<Cursor>,
    replace: Receiver<Cursor>,
}
impl OutputQueue {
    pub fn start() -> Result<Self> {
        let (send, receive) = bounded(1);
        let replace = receive.clone();
        std::thread::Builder::new()
            .name("Audio playback".into())
            .spawn(move || worker(receive))?;
        Ok(Self { send, replace })
    }

    pub fn cue(&self, cursor: &Cursor) {
        if let Err(err) = self.send.try_send(cursor.clone()) {
            let _ = self.replace.try_recv();
            let _ = self.send.try_send(err.into_inner());
        }
    }
}

struct Device {
    _stream: rodio::OutputStream,
    handle: rodio::OutputStreamHandle,
    rate: u32,
}
impl Device {
    fn open() -> Result<Self> {
        let output = cpal::default_host()
            .default_output_device()
            .context("No default playback device")?;
        let rate = output.default_output_config()?.sample_rate().0;
        let (stream, handle) =
            rodio::OutputStream::try_from_device(&output).context("Audio output unavailable")?;
        Ok(Self {
            _stream: stream,
            handle,
            rate,
        })
    }
}

/// Keep the OS stream and decoded pages warm across quick pause/seek cycles.
/// A fresh sink isolates each cue. After a longer pause release the device,
/// so the next Play uses the current default endpoint.
fn worker(receive: Receiver<Cursor>) {
    while let Ok(first) = receive.recv() {
        let mut device = None;
        let mut mixer = Mixer::default();
        let mut epoch = first.epoch;
        let mut project = Arc::downgrade(&first.p);
        let mut at = first;
        loop {
            if !at.clock.stopped.load(Ordering::Acquire) {
                if epoch != at.epoch || !project.ptr_eq(&Arc::downgrade(&at.p)) {
                    mixer = Mixer::default();
                    epoch = at.epoch;
                    project = Arc::downgrade(&at.p);
                }
                let result = play(&mut device, &mut mixer, &at);
                if !at.clock.stopped.load(Ordering::Acquire) {
                    // A stalled stream may belong to a removed device. Reopen
                    // it on retry, preserving successful decoding work.
                    at.clock.retire();
                    device = None;
                    let _ = at.finished.try_send(result.err().map(|e| e.to_string()));
                }
            }
            drop(at);
            let Ok(next) = receive.recv_timeout(Duration::from_secs(8)) else {
                break;
            };
            at = next;
        }
    }
}

fn play(device: &mut Option<Device>, mix: &mut Mixer, at: &Cursor) -> Result<()> {
    let device = match device {
        Some(current) => current,
        None => device.insert(Device::open()?),
    };
    at.clock.rate.store(device.rate, Ordering::Release);
    let sink = rodio::Sink::try_new(&device.handle)?;
    let mut next = at.start;
    while at.clock.active() {
        if next >= at.end || sink.len() >= 4 {
            std::thread::sleep(Duration::from_millis(4));
            continue;
        }
        let block = Sound::new(&at.p, &at.root, &at.id, next, (at.end - next).min(5));
        let pcm = mix.mix_until(&block, &|| at.clock.stopped.load(Ordering::Acquire))?;
        if !at.clock.active() {
            break;
        }
        let base = usize::try_from(next - at.start)?
            .checked_mul(audio::TICK * 2)
            .context("Audio time overflow")?;
        for (i, tick) in pcm.chunks(audio::TICK).enumerate() {
            let pair = tick
                .iter()
                .fold([0f32; 2], |v, k| [v[0].max(k[0].abs()), v[1].max(k[1].abs())]);
            let _ = at.levels.try_send(Peak {
                t: next + i as i32,
                pair,
            });
        }
        next += block.length;
        sink.append(Block::new(pcm, base, at.clock.clone()));
    }
    sink.stop();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_require_both_channels() {
        let clock = Arc::new(Clock::default());
        clock.volume(0.5);
        let mut block = Block::new(vec![[0.5, -1.]; audio::TICK + 1], 0, clock.clone());
        assert_eq!(block.next(), Some(0.25));
        clock.volume(0.);
        assert_eq!(block.next(), Some(-0.5));
        assert_eq!(
            block.by_ref().take(audio::TICK * 2 - 3).count(),
            audio::TICK * 2 - 3
        );
        assert_eq!(clock.elapsed(), 0);
        assert_eq!(block.next(), Some(0.));
        assert_eq!(clock.elapsed(), 1);
        clock.stop();
        assert_eq!(block.next(), None);
    }
}
