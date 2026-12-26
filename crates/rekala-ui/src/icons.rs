// SPDX-License-Identifier: MPL-2.0
//! Two prefiltered sizes and a high-resolution tile for each icon.
use super::*;
include!(concat!(env!("OUT_DIR"), "/icons.rs"));

use crate::grid::*;
const LARGE_INK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icons.alpha"));
const SMALL_INK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icons-native.alpha"));

impl Icon {
    pub const fn is_empty(self) -> bool {
        matches!(self, Self::Blank)
    }
}

pub(super) fn atlas_bytes(native: bool) -> (&'static [u8], usize) {
    if native {
        (SMALL_INK, COLS * SMALL)
    } else {
        (LARGE_INK, COLS * LARGE)
    }
}

impl Kit {
    pub fn icon(&self, p: &Painter, center: Pos2, id: Icon, sz: f32, tint: Color) {
        if id.is_empty() {
            return;
        }
        let dst = rect(
            (center.x - sz / 2.).round_ties_even(),
            (center.y - sz / 2.).round_ties_even(),
            sz,
            sz,
        );
        let ink = usize::from(if self.is_light() {
            tint.g() < 210
        } else {
            tint.g() < 72
        });
        let i = id as usize;
        let (texture, index, tile, pad, size) = if p.pixels_per_point() <= 1.1 && sz <= SIZES[1] as f32 {
            let n = usize::from(sz == SIZES[1] as f32);
            (
                &self.native[ink],
                i * SIZES.len() + n,
                SMALL,
                PAD,
                SIZES[n] as f32,
            )
        } else {
            (&self.atlas[ink], i, LARGE, 0, LARGE as f32)
        };
        let [w, h] = texture.size().map(|v| v as f32);
        let uv = rect(
            ((index % COLS) * tile + pad) as f32 / w,
            ((index / COLS) * tile + pad) as f32 / h,
            size / w,
            size / h,
        );
        p.image(texture.id(), dst, uv, tint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_icon_has_ink_in_all_three_sizes() {
        for (alpha, tile, copies) in [(LARGE_INK, LARGE, 1), (SMALL_INK, SMALL, SIZES.len())] {
            let stride = COLS * tile;
            let count = Icon::ALL.len() * copies;
            assert_eq!(alpha.len(), count.div_ceil(COLS) * tile * stride);
            for (i, &icon) in Icon::ALL.iter().enumerate() {
                assert_eq!(i, icon as usize);
                for n in 0..copies {
                    let cell = i * copies + n;
                    let left = cell % COLS * tile;
                    let top = cell / COLS * tile;
                    let visible = (top..top + tile).any(|y| {
                        let start = y * stride + left;
                        alpha[start..start + tile].iter().any(|a| *a > 0)
                    });
                    assert!(visible, "No ink for {icon:?}, sheet {tile} variant {n}");
                }
            }
        }
    }
}
