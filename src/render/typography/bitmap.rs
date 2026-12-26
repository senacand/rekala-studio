// SPDX-License-Identifier: MPL-2.0
//! MVF1: a single, self-contained BMFont page. Repeated IDs are alternate drawings.
use super::{
    Key, Mask,
    atlas::{Batch, Controls, Instance},
};
use anyhow::{Context, Result, ensure};
use image::{Rgba, RgbaImage};
use std::{collections::HashMap, path::Path};
#[derive(Clone, Copy, Default)]
struct Glyph {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    dx: f32,
    dy: f32,
    advance: f32,
}
pub(super) struct Bitmap {
    data: RgbaImage,
    chars: HashMap<u32, Vec<Glyph>>,
    pairs: HashMap<(u32, u32), f32>,
    em: f32,
    fill: usize,
    stroke: Option<usize>,
    pen: Option<usize>,
}
impl Bitmap {
    pub fn read(path: &Path) -> Result<Self> {
        ensure!(
            path.metadata()?.len() <= 68 * 1024 * 1024,
            "Oversized bitmap font"
        );
        let bytes = std::fs::read(path)?;
        ensure!(bytes.starts_with(b"MVF1"), "Unknown bitmap font");
        let n = u32::from_le_bytes(bytes.get(4..8).context("Missing MVF1 length")?.try_into()?) as usize;
        ensure!(n <= 4 * 1024 * 1024 && bytes.len() > n + 8, "Invalid font length");
        let lines = std::str::from_utf8(&bytes[8..8 + n])?.trim_start_matches('\u{feff}');
        let image = &bytes[8 + n..];
        let (w, h) = image::ImageReader::with_format(std::io::Cursor::new(image), image::ImageFormat::Png)
            .into_dimensions()?;
        ensure!(
            w > 0 && h > 0 && w.max(h) <= 8192 && u64::from(w) * u64::from(h) <= 32 * 1024 * 1024,
            "Invalid bitmap font page"
        );
        let mut font = Self {
            data: image::load_from_memory_with_format(image, image::ImageFormat::Png)?.to_rgba8(),
            chars: HashMap::new(),
            pairs: HashMap::new(),
            em: 0.,
            fill: 3,
            stroke: None,
            pen: None,
        };
        for line in lines.lines() {
            let mut fields = line.split_whitespace();
            let kind = fields.next();
            let fields = fields
                .filter_map(|t| t.split_once('='))
                .collect::<HashMap<_, _>>();
            let val = |key: &str| -> Result<f32> {
                let v = fields
                    .get(key)
                    .with_context(|| format!("Missing BMFont field {key}"))?
                    .parse::<f32>()?;
                ensure!(v.abs() <= 65536., "Invalid font metric");
                Ok(v)
            };
            let id = |key: &str| -> Result<u32> {
                Ok(fields.get(key).context("Missing glyph field")?.parse::<u32>()?)
            };
            match kind {
                Some("common") => {
                    ensure!(
                        id("scaleW")? == w && id("scaleH")? == h && id("pages")? == 1,
                        "Wrong bitmap font page"
                    );
                    font.em = val("lineHeight")?;
                    for (index, field) in ["redChnl", "greenChnl", "blueChnl", "alphaChnl"]
                        .into_iter()
                        .enumerate()
                    {
                        match id(field).ok() {
                            Some(0) => font.fill = index,
                            Some(1 | 2) => font.stroke = Some(index),
                            _ => (),
                        }
                    }
                    font.stroke = font.stroke.filter(|&edge| edge != font.fill);
                    let pen = fields
                        .get("penChannel")
                        .map(|v| v.parse::<i32>())
                        .transpose()?
                        .unwrap_or(-1);
                    ensure!(
                        (-1..=3).contains(&pen)
                            && pen != font.fill as i32
                            && font.stroke.is_none_or(|e| pen != e as i32),
                        "Use a spare channel for the lettering order"
                    );
                    font.pen = usize::try_from(pen).ok();
                }
                Some("char") => {
                    let g = Glyph {
                        x: id("x")?,
                        y: id("y")?,
                        w: id("width")?,
                        h: id("height")?,
                        dx: val("xoffset")?,
                        dy: val("yoffset")?,
                        advance: val("xadvance")?,
                    };
                    ensure!(
                        g.x.saturating_add(g.w) <= w && g.y.saturating_add(g.h) <= h,
                        "Glyph outside atlas"
                    );
                    font.chars.entry(id("id")?).or_default().push(g);
                }
                Some("kerning") => {
                    font.pairs.insert((id("first")?, id("second")?), val("amount")?);
                }
                _ => {}
            }
        }
        ensure!(
            font.em >= 1. && font.em <= 8192. && !font.chars.is_empty(),
            "Invalid bitmap font"
        );
        Ok(font)
    }
    fn glyph(&self, c: u32, index: usize) -> Glyph {
        if c == 32 && !self.chars.contains_key(&c) {
            return Glyph {
                advance: self.em * 0.35,
                ..Default::default()
            };
        }
        let variants = self
            .chars
            .get(&c)
            .or_else(|| self.chars.get(&63))
            .or_else(|| self.chars.get(&0));
        if let Some(items) = variants
            && let Some(g) = items.get(index % items.len().max(1))
        {
            return *g;
        }
        Glyph {
            advance: self.em * 0.35,
            ..Default::default()
        }
    }
    pub(super) fn page(&self) -> &RgbaImage {
        &self.data
    }
    pub(super) fn layout(&self, key: &Key, ctrl: Controls) -> Result<Batch> {
        let label = key.word.replace("\r\n", "\n").replace(['\r', '|'], "\n");
        ensure!(
            label.chars().count() <= 4096,
            "Split long bitmap text into more layers"
        );
        let mut widths = Vec::new();
        let mut rows = Vec::new();
        let mut units = 0;
        let leading = (key.leading as f32 / 1000.).clamp(0.2, 5.);
        let em = self.em;
        let read_pen = self.pen.filter(|_| key.unit == 0);
        let shake = key.wander as f32 / 1000.;
        for (line, word) in label.split('\n').enumerate() {
            let count = word
                .chars()
                .filter(|&c| c != '\u{200b}')
                .map(char::len_utf16)
                .sum::<usize>();
            let mut pen = 0.;
            let mut prev = None;
            let mut start = true;
            let mut index = 0;
            for c in word.chars() {
                if c == '\u{200b}' {
                    start = true;
                    continue;
                }
                if !c.is_whitespace() {
                    if key.unit == 2 {
                        units = line + 1
                    } else if key.unit != 1 || start {
                        units += 1;
                    }
                }
                start = c.is_whitespace();
                let id = u32::from(c);
                let g = self.glyph(id, key.seed.unsigned_abs() as usize + index + count);
                if let Some(prior) = prev {
                    pen += self.pairs.get(&(prior, id)).copied().unwrap_or(0.)
                        + key.tracking as f32 / 1000. * em;
                }
                rows.push((g, line, pen + g.dx + 0.5 * g.w as f32, index, units));
                prev = Some(id);
                pen += g.advance;
                index += 1;
            }
            widths.push(pen.max(0.01));
        }
        let lines = widths.len().max(1) as f32;
        let max = widths.iter().copied().fold(0.01, f32::max);
        let radius = max * 0.5;
        let half_height = 0.5 * em * (1. + (lines - 1.) * leading);
        let mut ex = radius;
        let mut ey = half_height;
        let mut entries = Vec::with_capacity(rows.len());
        let n = rows.len().max(1) as f32;
        let total = units.max(1) as f32;
        let lit = (ctrl.highlight * total).round() as usize;
        let tail = (ctrl.soft * n).max(0.0001);
        let w = self.data.width() as f32;
        let h = self.data.height() as f32;
        for (i, (g, line, at, index, which)) in rows.into_iter().enumerate() {
            let half = widths[line] * 0.5;
            let dx = at - half;
            let unit = (dx / half).clamp(-1., 1.);
            let phase = index as f32 * 5.93 + key.seed as f32 * 1.9 + (index as f32 * 2.33).sin() * 4.6;
            let angle = (ctrl.arc * em * 2. * unit / half).atan() + shake * 0.09 * (phase * 1.736).sin();
            let (sin, cos) = angle.sin_cos();
            let along = if key.unit == 0 {
                (i as f32 + 0.5) / n
            } else {
                (which as f32 - 0.5) / total
            };
            let coverage = if ctrl.soft < 0.0001 {
                f32::from(ctrl.reveal >= along)
            } else {
                let v = ((ctrl.reveal - along * (1. - ctrl.soft)) / ctrl.soft).clamp(0., 1.);
                v * v * (3. - 2. * v)
            };
            let offset = g.dy + g.h as f32 * 0.5 - em * 0.5;
            let x = dx + (key.align.clamp(0, 2) as f32 - 1.) * (radius - half) - sin * offset;
            let mut y = (line as f32 * leading + 0.5) * em - half_height
                + offset * cos
                + em * (ctrl.arc * (unit * unit - 0.24) + shake * 0.05 * phase.sin());
            if read_pen.is_none() {
                y += (1. - coverage) * 0.05 * em;
            }
            let gw = g.w as f32;
            let gh = g.h as f32;
            let axes = [cos * gw, sin * gw, -sin * gh, cos * gh];
            ex = ex.max(x.abs() + 0.5 * (axes[0].abs() + axes[2].abs()));
            ey = ey.max(y.abs() + 0.5 * (axes[1].abs() + axes[3].abs()));
            if g.w == 0 || g.h == 0 || units == 0 {
                continue;
            }
            let mask = if read_pen.is_some() {
                ctrl.reveal * (n + tail) - i as f32
            } else {
                coverage
            };
            let highlight = which > 0 && which <= lit && (!ctrl.single || which == lit);
            entries.push(Instance {
                center: [x, y, mask, tail],
                axes,
                uv: [g.x as f32 / w, g.y as f32 / h, gw / w, gh / h],
                ink: [
                    self.fill as f32,
                    self.stroke.unwrap_or(self.fill) as f32,
                    read_pen.map_or(-1., |ch| ch as f32),
                    f32::from(highlight),
                ],
            });
        }
        ex += 1.;
        ey += 1.;
        ensure!(ex.is_finite() && ey.is_finite(), "Invalid bitmap font bounds");
        for glyph in &mut entries {
            glyph.center[0] /= ex;
            glyph.center[1] /= ey;
            glyph.axes[0] /= ex;
            glyph.axes[1] /= ey;
            glyph.axes[2] /= ex;
            glyph.axes[3] /= ey;
        }
        Ok(Batch {
            entries,
            nominal: [max, half_height * 2.],
            drawn: [ex * 2., ey * 2.],
            em,
            lines,
            units: total,
            printed: self.stroke.is_some(),
        })
    }
    pub fn render(&self, key: &Key) -> Result<Mask> {
        let label = key.word.replace("\r\n", "\n").replace(['\r', '|'], "\n");
        ensure!(
            label.chars().count() <= 4096,
            "Split long bitmap text into more layers"
        );
        let mut widths = vec![];
        let mut layout = vec![];
        let mut units = 0;
        let leading = (key.leading as f32 / 1000.).clamp(0.2, 5.);
        let em = self.em;
        for (line, word) in label.split('\n').enumerate() {
            let count = word.chars().filter(|&c| c != '\u{200b}').count();
            let mut pos = 0.;
            let mut previous = None;
            let mut start = true;
            let mut index = 0;
            for c in word.chars() {
                if c == '\u{200b}' {
                    start = true;
                    continue;
                }
                if !c.is_whitespace() {
                    if key.unit == 2 {
                        units = line + 1
                    } else if key.unit != 1 || start {
                        units += 1;
                    }
                }
                start = c.is_whitespace();
                let id = u32::from(c);
                let g = self.glyph(id, key.seed.unsigned_abs() as usize + index + count);
                if let Some(prev) = previous {
                    pos +=
                        self.pairs.get(&(prev, id)).copied().unwrap_or(0.) + key.tracking as f32 / 1000. * em
                }
                previous = Some(id);
                let phase = index as f32 * 5.93 + key.seed as f32 * 1.9 + (index as f32 * 2.33).sin() * 4.6;
                let dy = phase.sin() * 0.05 * em * key.wander as f32 / 1000.;
                layout.push((g, line, pos + g.dx, line as f32 * leading * em + g.dy + dy, units));
                pos += g.advance;
                index += 1;
            }
            widths.push(pos.max(1.));
        }
        let lines = 1. + widths.len().saturating_sub(1) as f32 * leading;
        let max = widths.iter().copied().fold(1., f32::max);
        let mut half = [0.5 * max, 0.5 * lines * em];
        for (g, line, x, y, _) in &mut layout {
            *x += 0.5 * (max - widths[*line]) * key.align.clamp(0, 2) as f32 - 0.5 * max;
            *y -= 0.5 * lines * em;
            half[0] = half[0].max(x.abs()).max((*x + g.w as f32).abs());
            half[1] = half[1].max(y.abs()).max((*y + g.h as f32).abs());
        }
        let w = (half[0].ceil() + 1.) as u32 * 2;
        let h = (half[1].ceil() + 1.) as u32 * 2;
        ensure!(
            w.max(h) <= 8192 && u64::from(w) * u64::from(h) <= 25_000_000,
            "Bitmap text surface too large"
        );
        let mut data = RgbaImage::new(w, h);
        let count = layout.len().max(1) as f32;
        for (ordinal, (g, _, left, top, unit)) in layout.into_iter().enumerate() {
            let x0 = (left + w as f32 * 0.5).round() as u32;
            let y0 = (top + h as f32 * 0.5).round() as u32;
            for y in 0..g.h {
                for x in 0..g.w {
                    let raw = self.data.get_pixel(g.x + x, g.y + y).0;
                    let a = raw[self.fill];
                    let edge = self.stroke.map_or(0, |i| raw[i]);
                    let opacity = a.max(edge);
                    if opacity == 0 {
                        continue;
                    }
                    let Some(p) = data.get_pixel_mut_checked(x0 + x, y0 + y) else {
                        continue;
                    };
                    let u = if key.unit == 0 {
                        (ordinal as f32 + self.pen.map_or(0.5, |i| raw[i] as f32 / 255.)) / count
                    } else {
                        (unit as f32 - 0.5) / units.max(1) as f32
                    };
                    if opacity >= p.0[3] {
                        *p = Rgba([
                            a.max(p[0]),
                            (u * opacity as f32).round() as u8,
                            edge.max(p[2]),
                            opacity,
                        ]);
                    }
                }
            }
        }
        Ok(Mask {
            data,
            lines,
            em,
            units: units.max(1) as f32,
            bounds: Some([max, lines * em]),
        })
    }
}
