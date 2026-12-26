// SPDX-License-Identifier: MPL-2.0
//! Title wrapping, alignment inputs and reveal order in font-relative units.
//! A unit is an entire cluster, word or line, even when it spans several glyphs.
use super::{
    Fonts, Key,
    faces::{FaceData, Run},
};
use anyhow::{Result, ensure};
use std::sync::Arc;

pub(super) struct Glyph {
    pub face: Arc<FaceData>,
    pub id: u16,
    pub x: f32,
    pub y: f32,
    pub line: usize,
    pub unit: usize,
}

pub(super) struct Layout {
    pub glyphs: Vec<Glyph>,
    pub widths: Vec<f32>,
    pub units: usize,
    pub leading: f32,
}
impl Fonts {
    pub(super) fn layout(&mut self, key: &Key) -> Result<Layout> {
        let word = key
            .word
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\t', "    ");
        ensure!(
            word.chars().count() <= 16384,
            "Split very long text across layers"
        );
        let mut widths = vec![];
        let mut glyphs = vec![];
        let mut unit = 0usize;
        let leading = (key.leading as f32 / 1000.).clamp(0.3, 5.);
        let mut in_word = false;
        for line in word.split('\n') {
            let mut pen = 0f32;
            let mut rest = line;
            while let Some(c) = rest.chars().next() {
                let face = self.face(key, c)?;
                let Run {
                    span,
                    rest: tail,
                    scale,
                    glyphs: out,
                } = face.shape_prefix(rest, key.weight)?;
                rest = tail;
                let mut cluster = None;
                for (info, pos) in out.glyph_infos().iter().zip(out.glyph_positions()) {
                    let adv = pos.x_advance as f32 * scale + key.tracking as f32 / 1000.;
                    if key.wrap > 0 && pen > 0. && pen + adv > key.wrap as f32 / 100. {
                        widths.push(pen);
                        pen = 0.;
                    }
                    let char = span
                        .get(info.cluster as usize..)
                        .and_then(|s| s.chars().next())
                        .unwrap_or(' ');
                    let next = !char.is_whitespace() && char != '\u{200b}';
                    if next && cluster != Some(info.cluster) {
                        if key.unit == 1 {
                            if !in_word {
                                unit += 1
                            }
                        } else if key.unit == 2 {
                            unit = widths.len() + 1
                        } else {
                            unit += 1
                        }
                    }
                    cluster = Some(info.cluster);
                    in_word = next;
                    if next {
                        glyphs.push(Glyph {
                            face: face.clone(),
                            id: u16::try_from(info.glyph_id)?,
                            x: pen + pos.x_offset as f32 * scale,
                            y: widths.len() as f32 * leading - pos.y_offset as f32 * scale,
                            line: widths.len(),
                            unit,
                        });
                    }
                    pen += adv;
                }
            }
            in_word = false;
            widths.push(pen.max(0.));
        }

        Ok(Layout {
            glyphs,
            widths,
            units: unit,
            leading,
        })
    }
}
