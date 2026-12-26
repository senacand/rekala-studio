// SPDX-License-Identifier: MPL-2.0
//! Marquee selection is relative to the original selection each frame.
use super::*;

#[derive(Default)]
pub(super) struct Marquee {
    pub start: Pos2,
    objects: Vec<String>,
    keys: BTreeSet<KeyRef>,
}
impl Marquee {
    pub(super) fn begin(start: Pos2, focus: &Focus, extend: bool) -> Self {
        if extend {
            Self {
                start,
                objects: focus.selected.clone(),
                keys: focus.keys.clone(),
            }
        } else {
            Self {
                start,
                ..Default::default()
            }
        }
    }

    pub(super) fn update(&self, focus: &mut Focus, lanes: Lanes<'_>, area: Rect) {
        let Lanes { sc, rows, a, .. } = lanes;
        let mut chosen = self.objects.clone();
        let mut sel = self.keys.clone();
        for item in rows.iter().filter(|x| x.r.intersects(area)) {
            if let Target::Object(id) = &item.kind {
                if let Some(l) = sc.layer(id)
                    && l.has_clip()
                    && !l.locked
                    && a.span(item.r, l.start, l.end()).intersects(area)
                    && !chosen.contains(id)
                {
                    chosen.push(id.clone());
                }
            } else if (area.top()..=area.bottom()).contains(&item.r.center().y) {
                if item.kind.summary() {
                    sel.extend(
                        item.kind
                            .summary_keys(sc, focus.time, a, area.left(), area.right()),
                    );
                } else if let Some(l) = item.kind.layer_id().and_then(|k| sc.layer(k))
                    && !l.locked
                {
                    sel.extend(item.kind.in_range(l, a, area.left(), area.right()));
                }
            }
        }
        focus.select(chosen);
        if let Some(k) = sel.first() {
            focus.channel = k.property.clone();
            focus.selected = vec![k.layer.clone()];
        }
        focus.keys = sel;
    }
}
