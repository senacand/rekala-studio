// SPDX-License-Identifier: MPL-2.0
//! A visible span is a single filtered image. Transport and hover redraws
//! reuse the image. Only the source, time mapping, zoom and colours affect it.
use super::*;
use rekala_studio::retime::Ramp;
use std::{collections::VecDeque, ops::Range};

const BLOCK: usize = 64;
const HEIGHT: usize = 48;
const MAX_WIDTH: usize = 4096;
const MAX_COLUMNS: usize = 16 * MAX_WIDTH;

// Built on the decoding thread. Keep 100-sample detail even for a long edit.
// The second level accelerates range maxima when the whole track fits on screen.
#[derive(Default)]
pub(super) struct Index {
    peaks: Vec<u8>,
    blocks: Vec<u8>,
}
impl From<Vec<f32>> for Index {
    fn from(raw: Vec<f32>) -> Self {
        let peaks: Vec<_> = raw
            .into_iter()
            .map(|v| (255. * v.sqrt()).round_ties_even() as u8)
            .collect();
        let blocks = peaks.chunks(BLOCK).map(maximum).collect();
        Self { peaks, blocks }
    }
}

fn maximum(values: &[u8]) -> u8 {
    values.iter().copied().max().unwrap_or_default()
}
impl Index {
    pub(super) fn bytes(&self) -> usize {
        self.peaks.capacity() + self.blocks.capacity()
    }
    fn range(&self, start: f64, end: f64) -> u8 {
        let n = self.peaks.len();
        if n == 0 {
            return 0;
        }
        let parts = audio::WAVE_PARTS as f64;
        let a = ((start * parts).floor() as usize).min(n - 1);
        let b = ((end * parts).ceil() as usize).clamp(a + 1, n);
        let left = a.div_ceil(BLOCK);
        let right = b / BLOCK;
        if left >= right {
            return maximum(&self.peaks[a..b]);
        }
        maximum(&self.peaks[a..left * BLOCK])
            .max(maximum(&self.blocks[left..right]))
            .max(maximum(&self.peaks[right * BLOCK..b]))
    }
    fn at(&self, a: f64, b: f64, period: f64) -> u8 {
        let (a, b) = (a.min(b), a.max(b));
        if period <= 0. {
            return self.range(a, b);
        }
        let span = b - a;
        if span >= period {
            return self.range(0., period);
        }
        let a = a.rem_euclid(period);
        let b = a + span;
        if b > period {
            self.range(a, period).max(self.range(0., b - period))
        } else {
            self.range(a, b)
        }
    }
}

#[derive(PartialEq)]
struct View {
    generation: u64,
    width: usize,
    first: f64,
    step: f64,
    offset: f64,
    speed: f64,
    period: f64,
    ramp: Option<Ramp>,
    bed: Color,
    tint: Color,
}
impl View {
    fn position(&self, x: usize) -> f64 {
        let elapsed = self.first + self.step * x as f64;
        self.offset
            + self.speed * self.ramp.as_ref().map_or(elapsed, |r| r.advance(elapsed))
            + if self.speed < 0. { 1. } else { 0. }
    }
    fn image(&self, data: &Index) -> egui::ColorImage {
        // Unity does this blend in linear light. Bake it into the strip so
        // egui's framebuffer encoding won't change the contour in either theme.
        let bed = egui::Rgba::from(self.bed);
        let ink = egui::Rgba::from(self.tint);
        let table: [Color; 256] = std::array::from_fn(|i| {
            let t = i as f32 / 255.;
            Color::from(bed * (1. - t) + ink * t)
        });
        let mut image = egui::ColorImage::filled([self.width, HEIGHT], self.bed);
        let mut a = self.position(0);
        for x in 0..self.width {
            let b = self.position(x + 1);
            let h = data.at(a, b, self.period) as f32 * (HEIGHT / 2 - 1) as f32 / 255.;
            a = b;
            for i in 0..h.ceil() as usize {
                let soft = (h - i as f32).clamp(0., 1.);
                let core = (0.65 * h - i as f32).clamp(0., 1.);
                let col = table[((0.68 * soft + 0.32 * core) * 255.) as u8 as usize];
                image.pixels[(HEIGHT / 2 - 1 - i) * self.width + x] = col;
                image.pixels[(HEIGHT / 2 + i) * self.width + x] = col;
            }
        }
        image
    }
}

#[derive(Default)]
pub(super) struct Strips {
    images: VecDeque<(View, egui::TextureHandle)>,
    columns: usize,
}
impl Strips {
    fn texture(&mut self, ctx: &egui::Context, key: View, data: &Index) -> egui::TextureId {
        if let Some(i) = self.images.iter().position(|(k, _)| *k == key)
            && let Some(entry) = self.images.remove(i)
        {
            let id = entry.1.id();
            self.images.push_front(entry);
            return id;
        }
        while self.columns + key.width > MAX_COLUMNS || self.images.len() >= 128 {
            let Some((k, _)) = self.images.pop_back() else {
                break;
            };
            self.columns = self.columns.saturating_sub(k.width);
        }
        let image = ctx.load_texture("Audio peaks", key.image(data), egui::TextureOptions::LINEAR);
        let id = image.id();
        self.columns += key.width;
        self.images.push_front((key, image));
        id
    }
}
impl Soundtrack {
    pub(in crate::desktop) fn paint_wave(
        &mut self,
        e: &Editor,
        l: &Layer,
        p: &Painter,
        r: Rect,
        t: Range<f64>,
        c: Palette,
    ) {
        if r.width() <= 1. || r.height() < 1. || t.end <= t.start {
            return;
        }
        let Some((generation, data)) = self.waves.get(e, l) else {
            return;
        };
        if data.peaks.is_empty() {
            return;
        }
        let width = ((r.width() * p.ctx().pixels_per_point()).ceil() as usize).clamp(1, MAX_WIDTH);
        let period = if l.repeat {
            let n = e
                .project
                .asset(&l.asset)
                .map(|x| int(x, "frames", 0))
                .or_else(|| e.project.source(&l.source).map(|sc| sc.ticks))
                .unwrap_or_default();
            if n > 0 {
                f64::from(n)
            } else {
                data.peaks.len() as f64 / audio::WAVE_PARTS as f64
            }
        } else {
            0.
        };
        let tint = if l.v("mute", e.focus.time, 0.) > 0.5 {
            c.audio_bed.lerp_to_gamma(c.secondary, 0.68)
        } else {
            c.audio_wave
        };
        let key = View {
            generation,
            width,
            first: t.start,
            step: (t.end - t.start) / width as f64,
            offset: l.offset,
            speed: l.speed,
            period,
            ramp: l.ramp(),
            bed: c.audio_bed,
            tint,
        };
        let id = self.strips.texture(p.ctx(), key, data);
        p.image(id, r, Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)), Color::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> View {
        View {
            generation: 1,
            width: 4,
            first: 0.,
            step: 1.,
            offset: 0.,
            speed: 1.,
            period: 0.,
            ramp: None,
            bed: Color::BLACK,
            tint: Color::WHITE,
        }
    }
    #[test]
    fn overview_matches_individual_peaks_including_partial_blocks() {
        let index = Index::from((0..1777).map(|i| ((i * 7) % 91) as f32 / 90.).collect::<Vec<_>>());
        for start in 0..160 {
            for end in (start + 1..=index.peaks.len()).step_by(5) {
                assert_eq!(
                    index.range(start as f64 / 8., end as f64 / 8.),
                    maximum(&index.peaks[start..end])
                );
            }
        }
        assert_eq!(Index::default().range(0., 1.), 0);
    }
    #[test]
    fn waveform_trim_reverse_loop_and_retime_follow_source_intervals() {
        let mut raw = vec![0.; 32];
        raw[1] = 1.;
        raw[16] = 0.25;
        let peaks = Index::from(raw);
        let mut v = view();
        let row = |v: &View| {
            std::array::from_fn::<_, 4, _>(|x| peaks.at(v.position(x), v.position(x + 1), v.period))
        };
        assert_eq!(row(&v), [255, 0, 128, 0]);
        v.offset = 3.;
        v.speed = -1.;
        assert_eq!(row(&v), [0, 128, 0, 255]);
        v.period = 4.;
        v.first = 2.;
        assert_eq!(row(&v), [0, 255, 0, 128]);
        v.offset = 0.;
        v.speed = 2.;
        assert_eq!(row(&v), [255, 128, 255, 128]);
        assert_eq!(peaks.at(3.5, 4.5, 4.), 255);
        assert_eq!(peaks.at(4.5, 3.5, 4.), 255);
        assert_eq!(peaks.at(1.25, 9.25, 4.), 255);
        // Normalized speed curves keep the duration, moving the middle pulse earlier.
        v.speed = 1.;
        v.first = 0.;
        v.ramp = Some(Ramp {
            span: 4.,
            points: vec![0., 1.9, 1., 0.1],
            ..Default::default()
        });
        assert_eq!(row(&v), [255, 128, 0, 0]);
    }
    #[test]
    fn preview_strip_is_symmetric_and_reuses_texture_until_changed() -> Result<()> {
        let ctx = egui::Context::default();
        let mut strips = Strips::default();
        let peaks = Index::from(vec![0.25; 32]);
        let im = view().image(&peaks);
        let mut rows = im.pixels.as_chunks::<4>().0.iter();
        assert!(rows.clone().eq(rows.clone().rev()));
        assert!(
            rows.next()
                .is_some_and(|edge| edge.iter().all(|v| *v == Color::BLACK))
        );
        assert!(im.pixels.contains(&Color::WHITE));
        assert!(im.pixels.iter().any(|v| *v != Color::WHITE && *v != Color::BLACK));
        let a = strips.texture(&ctx, view(), &peaks);
        assert_eq!(a, strips.texture(&ctx, view(), &peaks));
        assert_ne!(a, strips.texture(&ctx, View { first: 1., ..view() }, &peaks));
        assert_ne!(
            a,
            strips.texture(
                &ctx,
                View {
                    generation: 2,
                    ..view()
                },
                &peaks
            )
        );
        for i in 2..160 {
            strips.texture(
                &ctx,
                View {
                    generation: i,
                    ..view()
                },
                &peaks,
            );
        }
        ensure!(
            strips.images.len() <= 128 && strips.columns <= MAX_COLUMNS,
            "Strip budget"
        );
        Ok(())
    }
}
