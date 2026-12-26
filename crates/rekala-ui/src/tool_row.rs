// SPDX-License-Identifier: MPL-2.0
//! Measure a horizontal run of editor controls in logical pixels. Reserve the
//! trailing actions first when the middle group can shrink. Only the free
//! interval can be allocated, even in a temporarily collapsed panel.
use super::*;

#[derive(Debug, Clone, Copy)]
pub struct ToolRow {
    free: Rect,
}
impl ToolRow {
    pub fn new(bounds: Rect) -> Self {
        Self {
            free: Rect::from_min_size(bounds.min, bounds.size().max(Vec2::ZERO)),
        }
    }
    pub fn remaining(&self) -> f32 {
        self.free.width()
    }

    /// Allocate a button and its following gap. Width excludes the gap.
    pub fn take(&mut self, width: f32, gap: f32) -> Rect {
        let mut slot = self.free;
        slot.max.x = (slot.min.x + width.max(0.)).min(self.free.right());
        self.free.min.x = (slot.right() + gap.max(0.)).min(self.free.right());
        slot
    }
    pub fn tail(&mut self, width: f32, gap: f32) -> Rect {
        let mut slot = self.free;
        slot.min.x = (slot.max.x - width.max(0.)).max(self.free.left());
        self.free.max.x = (slot.left() - gap.max(0.)).max(self.free.left());
        slot
    }
    pub fn divider(&mut self, ui: &Ui, ink: Color, padding: f32) {
        self.take(padding, 0.);
        let line = self.take(1., padding);
        fill(ui.painter(), line.shrink2(vec2(0., 6.)), ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reserve_tail_without_overlapping_the_middle() {
        for w in [0., 12., 55., 78., 191., 401.5] {
            let outer = rect(312., 104., w, 30.);
            let mut row = ToolRow::new(outer);
            let last = row.tail(80., 2.);
            let first = row.take(90., 4.);
            let middle = row.take(140., 2.);
            assert_eq!(first.left(), outer.left());
            assert_eq!(last.right(), outer.right());
            assert!(middle.left() >= first.right() && middle.right() <= last.left());
            assert!(row.remaining() >= 0. && middle.width() >= 0.);
        }
    }
}
