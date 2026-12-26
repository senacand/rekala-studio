// SPDX-License-Identifier: MPL-2.0
//! Use the same row coordinates to draw and pick a clip, even when scrolled.
use super::*;

impl Target {
    pub(super) fn layer_id(&self) -> Option<&str> {
        match self {
            Self::Section(g) => Some(&g.id),
            Self::Object(id) | Self::Channel(id, _) => Some(id),
            Self::Group(_) => None,
        }
    }
}

impl Row {
    pub(super) fn lane(&self, body: Rect) -> Rect {
        rect(body.left(), self.r.top(), body.width(), self.r.height())
    }

    pub(super) fn marker_y(&self, layer: &Layer) -> f32 {
        if matches!(self.kind, Target::Object(_)) && layer.has_clip() {
            self.r.bottom() - 7.
        } else {
            self.r.center().y - 0.5
        }
    }

    pub(super) fn at(rows: &[Row], pos: Pos2) -> Option<&Row> {
        rows.iter().find(|row| row.r.contains(pos))
    }
}

impl Axis {
    // Limit the inward handle area so even a narrow clip has a draggable middle.
    // Outside the clip, keep a few extra points to acquire the edge.
    fn trim_edge(self, layer: &Layer, x: f32) -> Option<Edge> {
        if layer.locked || !layer.has_clip() {
            return None;
        }
        let left = self.x(layer.start);
        let right = self.x(layer.end());
        let grip = 5.5_f32.min((right - left) * 0.3);
        if (left - 3.0..=left + grip).contains(&x) {
            Some(Edge::Left)
        } else if (right - grip..=right + 3.0).contains(&x) {
            Some(Edge::Right)
        } else {
            None
        }
    }
}

pub(super) struct Hit<'a> {
    pub row: Option<&'a Row>,
    pub layer: Option<&'a Layer>,
    pub keys: BTreeSet<KeyRef>,
    pub cut: Option<joins::Hit>,
    pub trim: Option<Edge>,
}

impl<'a> Lanes<'a> {
    pub(super) fn hit(self, project: &Project, time: i32, pos: Pos2, scissors: bool) -> Hit<'a> {
        let Lanes { rows, sc, a, cuts } = self;
        let row = Row::at(rows, pos);
        let target = row.and_then(|r| r.kind.layer_id()).and_then(|id| sc.layer(id));
        let object = target.filter(|_| row.is_some_and(|r| matches!(r.kind, Target::Object(_))));
        let layer = object.filter(|l| (a.x(l.start) - 3.0..=a.x(l.end()) + 3.0).contains(&pos.x));
        let cut = if !scissors
            && let (Some(r), Some(l)) = (row, object)
            && !l.locked
            && l.has_clip()
        {
            joins::hit(project, sc, l, r.r, a, cuts, pos)
        } else {
            None
        };
        let trim = layer.and_then(|l| a.trim_edge(l, pos.x));
        let keys = if cut.is_some() || trim.is_some() {
            BTreeSet::new()
        } else if let Some(r) = row {
            r.pick_keys(target, sc, time, a, pos)
        } else {
            BTreeSet::new()
        };
        Hit {
            row,
            layer,
            keys,
            cut,
            trim,
        }
    }
}

impl Hit<'_> {
    pub(super) fn cursor(&self, scissors: bool) -> CursorIcon {
        if scissors {
            CursorIcon::Crosshair
        } else if self.trim.is_some() || self.cut.is_some() {
            CursorIcon::ResizeHorizontal
        } else if self.layer.is_some_and(|l| !l.locked && l.has_clip()) {
            object_cursor(false)
        } else if !self.keys.is_empty() {
            CursorIcon::Grab
        } else {
            CursorIcon::Default
        }
    }
}

impl Row {
    fn pick_keys(
        &self,
        target: Option<&Layer>,
        sc: &Source,
        time: i32,
        a: Axis,
        pos: Pos2,
    ) -> BTreeSet<KeyRef> {
        // A summary diamond selects all keys on the same frame in this group.
        if (self.r.center().y - pos.y).abs() < 7. && self.kind.summary() {
            return marks::nearest(
                self.kind.summary_keys(sc, time, a, pos.x - 5., pos.x + 5.),
                a.time(pos.x),
            );
        }
        // Leave the upper portion of a dense clip free for dragging.
        let margin = if matches!(self.kind, Target::Object(_)) {
            4.5
        } else {
            7.
        };
        if let Some(l) = target
            && !l.locked
            && (self.marker_y(l) - pos.y).abs() < margin
        {
            self.kind.near(l, a, pos.x)
        } else {
            BTreeSet::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ruler() -> Axis {
        Axis {
            r: rect(120., 10., 350., 110.),
            start: 10.,
            ppf: 2.,
        }
    }

    fn object(id: &str, kind: &str, locked: bool) -> Layer {
        Layer {
            id: id.to_owned(),
            kind: kind.to_owned(),
            locked,
            start: 25,
            length: 30,
            ..Default::default()
        }
    }

    #[test]
    fn handles_do_not_take_over_the_clip_body() {
        let a = ruler();
        let mut clip = object("a", "text", false);
        for length in [1, 2, 3, 5, 13, 24, 200] {
            clip.length = length;
            let (left, right) = (a.x(clip.start), a.x(clip.end()));
            assert_eq!(a.trim_edge(&clip, left), Some(Edge::Left));
            assert_eq!(a.trim_edge(&clip, right), Some(Edge::Right));
            assert_eq!(a.trim_edge(&clip, (left + right) / 2.), None);
        }
        for layer in [
            object("a", "text", true),
            object("b", "effect", false),
            object("c", "output", false),
        ] {
            assert_eq!(a.trim_edge(&layer, a.x(layer.start)), None);
            assert_eq!(a.trim_edge(&layer, a.x(layer.end())), None);
        }
    }

    #[test]
    fn hover_and_press_share_priority_near_keys_and_edges() -> Result<()> {
        let project = Project::blank("Test");
        let mut clip = object("layer", "text", false);
        clip.add_prop("x", "Position", 0., -1., 1., "number");
        for tick in [25, 40] {
            clip.prop_mut("x")?.set(tick, 1., true)?
        }
        let sc = Source {
            layers: vec![Arc::new(clip)],
            ..Default::default()
        };
        let rows = [Row {
            r: rect(120., 20., 350., 40.),
            depth: 0,
            kind: Target::Object("layer".into()),
        }];
        let a = ruler();
        let lanes = Lanes {
            a,
            sc: &sc,
            rows: &rows,
            cuts: &[],
        };
        let pick = |t, y| lanes.hit(&project, 0, pos2(a.x(t), y), false);
        let trim = pick(25, 53.);
        assert_eq!(trim.cursor(false), CursorIcon::ResizeHorizontal);
        assert_eq!(trim.trim, Some(Edge::Left));
        assert!(trim.keys.is_empty());
        let key = pick(40, 53.);
        assert_eq!(key.keys.len(), 1);
        assert_eq!(key.cursor(false), CursorIcon::Default);
        let body = pick(40, 35.);
        assert!(body.keys.is_empty());
        assert_eq!(body.cursor(false), CursorIcon::Default);
        assert_eq!(body.cursor(true), CursorIcon::Crosshair);
        Ok(())
    }

    #[test]
    fn box_shrinks_to_the_original_selection_and_skips_locked_objects() {
        let a = ruler();
        let sc = Source {
            layers: vec![
                Arc::new(object("text", "text", false)),
                Arc::new(object("lock", "image", true)),
            ],
            ..Default::default()
        };
        let rows = [
            Row {
                r: rect(120., 20., 350., 40.),
                depth: 0,
                kind: Target::Object("text".into()),
            },
            Row {
                r: rect(120., 60., 350., 40.),
                depth: 0,
                kind: Target::Object("lock".into()),
            },
        ];
        let lanes = Lanes {
            a,
            sc: &sc,
            rows: &rows,
            cuts: &[],
        };
        let mut focus = Focus::default();
        focus.select(vec!["start".into()]);
        let marquee = selection::Marquee::begin(a.r.min, &focus, true);
        marquee.update(&mut focus, lanes, a.r);
        assert_eq!(focus.selected, ["start", "text"]);
        marquee.update(&mut focus, lanes, rect(120., 10., 20., 20.));
        assert_eq!(focus.selected, ["start"]);
    }
}
