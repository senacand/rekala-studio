// SPDX-License-Identifier: MPL-2.0
//! Allocate a horizontal row from the items themselves. Cumulative boundaries
//! keep adjacent cells aligned on fractional widths without a parallel list of offsets.
use super::{Rect, rect};

pub fn segments<'a, T: Copy>(
    bounds: Rect,
    items: &'a [T],
    gap: f32,
    weight: impl Fn(T) -> f32 + 'a,
) -> impl Iterator<Item = (T, Rect)> + 'a {
    let total: f32 = items.iter().map(|&item| weight(item).max(0.)).sum();
    let stride = (bounds.width() + gap) / total.max(f32::EPSILON);
    let mut units = 0.;
    items.iter().copied().map(move |item| {
        let x = units * stride;
        units += weight(item).max(0.);
        let next = units * stride;
        (
            item,
            rect(bounds.left() + x, bounds.top(), next - x - gap, bounds.height()),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distribution_survives_a_new_tab_and_fractional_widths() {
        for weights in [&[1u8, 2][..], &[1, 2, 3][..], &[1][..]] {
            let bounds = rect(11., 26., 259.25, 36.);
            let mut edge = bounds.left();
            for (_, cell) in segments(bounds, weights, 3., f32::from) {
                assert!((cell.left() - edge).abs() < 0.001);
                edge = cell.right() + 3.;
            }
            assert!((edge - bounds.right() - 3.).abs() < 0.001);
        }
    }
}
