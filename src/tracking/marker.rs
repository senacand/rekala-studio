// SPDX-License-Identifier: MPL-2.0
//! A fixed-size reference patch with a slowly adapting correlation template.
//! All coordinates are in the top-down decoder image, before any canvas transform.
use super::Sample;
use anyhow::{Result, ensure};
use glam::{IVec2, Vec2};

pub struct Marker {
    dims: IVec2,
    radius: i32,
    p: IVec2,
    velocity: Vec2,
    luma: Vec<u8>,
    patch: Vec<(usize, f32, f32)>,
    energy: f64,
}
impl Marker {
    pub fn start(dims: [u32; 2], uv: Vec2, size: f32, pixels: &[u8]) -> Result<Self> {
        let dims = IVec2::from_array(dims.map(|v| v as i32));
        ensure!(
            dims.min_element() >= 12 && dims.max_element() <= 480,
            "Video size is outside the tracking range"
        );
        let p = (uv * dims.as_vec2()).as_ivec2();
        let radius = ((dims.min_element() as f32 * size * 0.5).round() as i32).clamp(4, 40);
        let mut m = Self {
            dims,
            radius,
            p,
            velocity: Vec2::ZERO,
            luma: vec![0; (dims.x * dims.y) as usize],
            patch: vec![],
            energy: 0.,
        };
        ensure!(
            m.index(p).is_some(),
            "Keep the whole tracking square inside the picture"
        );
        let step = 1.max((radius + 6) / 8);
        let n = radius / step;
        for y in -n..=n {
            for x in -n..=n {
                let offset = (y * step + radius) * dims.x + x * step + radius;
                m.patch.push((offset as usize, 0., 0.));
            }
        }
        m.update(pixels)?;
        ensure!(m.capture(true), "Choose a corner or a detail with more contrast");
        Ok(m)
    }
    fn index(&self, p: IVec2) -> Option<usize> {
        if p.min_element() < self.radius || (self.dims - p).min_element() <= self.radius {
            return None;
        }
        Some(((p.y - self.radius) * self.dims.x + p.x - self.radius) as usize)
    }
    fn update(&mut self, pixels: &[u8]) -> Result<()> {
        ensure!(
            pixels.len() == self.luma.len() * 4,
            "The video frame size changed during tracking"
        );
        for (lum, color) in self.luma.iter_mut().zip(pixels.as_chunks::<4>().0) {
            let w = u32::from(color[0]) * 54 + u32::from(color[1]) * 183 + u32::from(color[2]) * 19;
            *lum = ((w * u32::from(color[3]) / 255) >> 8) as u8;
        }
        Ok(())
    }
    fn capture(&mut self, first: bool) -> bool {
        let Some(base) = self.index(self.p) else {
            return false;
        };
        let count = self.patch.len() as f64;
        let mut sum = 0.;
        let mut sum_sq = 0.;
        for (offset, _, _) in &self.patch {
            let v = f64::from(self.luma[base + offset]);
            sum += v;
            sum_sq += v * v;
        }
        let mean = sum / count;
        let dev = (sum_sq / count - mean * mean).max(0.).sqrt();
        if dev < 4. {
            return false;
        }
        self.energy = 0.;
        for (offset, initial, weight) in &mut self.patch {
            let z = ((f64::from(self.luma[base + *offset]) - mean) / dev) as f32;
            if first {
                *initial = z;
                *weight = z;
            } else {
                *weight = *weight * 0.67 + z * 0.28 + *initial * 0.05;
            }
            self.energy += f64::from(*weight * *weight);
        }
        self.energy > 1e-9
    }
    fn score(&self, p: IVec2) -> f32 {
        let Some(base) = self.index(p) else { return -2. };
        let mut dot = 0.;
        let mut sum = 0u32;
        let mut sum_sq = 0u32;
        for &(offset, _, weight) in &self.patch {
            let v = u32::from(self.luma[base + offset]);
            sum += v;
            sum_sq += v * v;
            dot += f64::from(weight) * f64::from(v);
        }
        let n = self.patch.len() as f64;
        let variance = f64::from(sum_sq) - f64::from(sum).powi(2) / n;
        if variance < n * 9. {
            -1.
        } else {
            (dot / (variance * self.energy).sqrt()) as f32
        }
    }
    fn sub_pixel(&self, p: IVec2, dir: IVec2, peak: f32) -> f32 {
        let lo = self.score(p - dir);
        let hi = self.score(p + dir);
        let slope = lo + hi - 2. * peak;
        if slope >= -0.0005 || lo < -1. || hi < -1. {
            0.
        } else {
            (0.5 * (lo - hi) / slope).clamp(-0.5, 0.5)
        }
    }
    pub fn first(&self) -> Sample {
        Sample {
            uv: (self.p.as_vec2() + 0.5) / self.dims.as_vec2(),
            confidence: 1.,
        }
    }
    pub fn follow(&mut self, pixels: &[u8]) -> Result<Option<Sample>> {
        self.update(pixels)?;
        let origin = self.p + self.velocity.round().as_ivec2();
        let mut best = (-2., -2., self.p);
        let check = |best: &mut (f32, f32, IVec2), p: IVec2| {
            let confidence = self.score(p);
            let preference = confidence - 0.000095 * (p - origin).length_squared() as f32;
            if preference > best.0 {
                *best = (preference, confidence, p);
            }
        };
        check(&mut best, self.p);
        check(&mut best, origin);
        let reach = (self.dims.x / 20 + self.dims.y / 35).clamp(12, 36);
        for j in (-reach..=reach).step_by(2) {
            for i in (-reach..=reach).step_by(2) {
                check(&mut best, origin + IVec2::new(i, j));
            }
        }
        let near = best.2;
        for j in -2..=2 {
            for i in -2..=2 {
                check(&mut best, near + IVec2::new(i, j));
            }
        }
        let (_, peak, p) = best;
        if peak < 0.58 {
            return Ok(None);
        }
        let sub = Vec2::new(
            self.sub_pixel(p, IVec2::X, peak),
            self.sub_pixel(p, IVec2::Y, peak),
        );
        self.velocity = self.velocity * 0.35 + (p - self.p).as_vec2() * 0.65;
        self.p = p;
        if !self.capture(false) {
            return Ok(None);
        }
        Ok(Some(Sample {
            uv: (p.as_vec2() + sub + 0.5) / self.dims.as_vec2(),
            confidence: peak.min(1.),
        }))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_a_bright_corner_and_stops_before_the_cut() -> Result<()> {
        fn frame(x: usize) -> Vec<u8> {
            let mut rgba = vec![32; 160 * 100 * 4];
            for row in 26..42 {
                for col in x..x + 18 {
                    let i = (row * 160 + col) * 4;
                    rgba[i..i + 4].copy_from_slice(&[255, 231, 200, 255]);
                }
            }
            rgba
        }
        let mut m = Marker::start([160, 100], Vec2::new(0.25, 0.26), 0.16, &frame(40))?;
        for x in [41, 43, 48, 48, 48, 61, 65, 62] {
            let sample = m
                .follow(&frame(x))?
                .ok_or_else(|| anyhow::anyhow!("Missed {x}"))?;
            assert!((sample.uv.x * 160. - x as f32 - 0.5).abs() < 0.8);
            assert!((sample.uv.y * 100. - 26.5).abs() < 0.8);
        }
        assert!(m.follow(&vec![255; 160 * 100 * 4])?.is_none());
        Ok(())
    }
}
