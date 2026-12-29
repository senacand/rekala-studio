// SPDX-License-Identifier: MPL-2.0
//! Timeline input runs in three phases. Resolve the initial target, capture
//! a gesture, then update that gesture even if the pointer leaves the lane.
use super::*;
use crate::desktop::library::DropItem;
use selection::Marquee;

pub(super) enum Drag {
    Clips(Option<Edge>),
    Keys(bool),
    Box(Marquee),
    Cut(joins::Hit),
}

impl Drag {
    pub(super) fn edits_time(&self) -> bool {
        !matches!(self, Self::Box(_))
    }

    fn cursor(&self) -> CursorIcon {
        match self {
            Self::Clips(Some(_)) | Self::Cut(_) => CursorIcon::ResizeHorizontal,
            Self::Clips(None) | Self::Keys(_) => object_cursor(true),
            Self::Box(_) => CursorIcon::Default,
        }
    }
}

impl App {
    pub(super) fn track_gestures(&mut self, ui: &Ui, a: Axis, rows: &[Row], sc: &Source, cuts: &[Cut]) {
        let res = region(ui, a.r, "time content", Sense::click_and_drag());
        let (point, mods, start, primary, release) = ui.input(|i| {
            (
                i.pointer.interact_pos().unwrap_or_default(),
                i.modifiers,
                i.pointer.press_origin(),
                i.pointer.primary_down(),
                i.pointer.any_released(),
            )
        });

        let lanes = Lanes { a, rows, sc, cuts };
        if let Some(item) = res.dnd_hover_payload::<DropItem>() {
            self.track_drop(ui, lanes, point, &item, release);
            return;
        }
        if !res.hovered()
            && !res.dragged()
            && !res.clicked()
            && !res.secondary_clicked()
            && self.tracks.drag.is_none()
        {
            return;
        }
        let pos = start.filter(|_| res.dragged()).unwrap_or(point);

        let dragging = res.drag_started_by(PointerButton::Primary);
        if !primary {
            self.tracks.drag = None;
        }
        if self.tracks.drag.is_none() {
            let hit = lanes.hit(&self.e.project, self.e.focus.time, pos, self.tracks.scissors);
            if res.hovered() || res.dragged() {
                ui.ctx().set_cursor_icon(hit.cursor(self.tracks.scissors));
            }
            if res.clicked() || dragging || res.secondary_clicked() {
                self.press_lane(&res, lanes, hit, pos, point, mods);
            }
        }
        if primary && self.tracks.drag.is_some() {
            self.update_lane_drag(ui, &res, lanes, pos, point, mods);
        }
    }

    fn track_drop(&mut self, ui: &Ui, lanes: Lanes<'_>, point: Pos2, item: &DropItem, release: bool) {
        let Lanes { a, rows, sc, cuts } = lanes;
        let id = Row::at(rows, point).and_then(|r| r.kind.layer_id());
        let target = DropPoint {
            a,
            rows,
            sc,
            id,
            at: point,
        };
        if self.preview_sound_drop(ui, item, target) {
            return;
        }
        if self.preview_cut_drop(ui, cuts, item, target) {
            return;
        }
        let time = match &item.action {
            Action::Asset(id, AssetAction::Place) => Some(self.preview_media_drop(ui, target, id)),
            Action::PlaceSource(_) | Action::SetMotion(_) => Some(a.time(point.x)),
            _ => None,
        };
        if !matches!(item.action, Action::Asset(_, AssetAction::Place)) {
            vline(ui.painter(), a.r, point.x, self.kit.colors.teal);
        }
        if release {
            self.accept_drop(ui.ctx(), id, time)
        }
    }

    fn press_lane(
        &mut self,
        res: &Response,
        lanes: Lanes<'_>,
        hit: geometry::Hit<'_>,
        pos: Pos2,
        point: Pos2,
        mods: egui::Modifiers,
    ) {
        let Lanes { a, sc, .. } = lanes;
        let geometry::Hit {
            row,
            layer,
            keys: hits,
            cut,
            trim,
        } = hit;
        let on_join = cut.is_some();
        let key = hits.first();
        let dragging = res.drag_started_by(PointerButton::Primary);
        if dragging {
            self.tracks.nav.begin_motion(a, sc.ticks);
        }
        let extended = mods.command || mods.shift;
        self.tracks.selected_cut = None;
        if let Some(item) = cut {
            self.e.focus.select(vec![]);
            self.tracks.selected_cut = Some(item.key.clone());
            self.fields.project = None;
            self.fields.asset = None;
            if res.secondary_clicked() {
                self.show_join_menu(point);
            }
            if dragging {
                self.e.begin_gesture("Resize transition");
                self.tracks.drag = Some(Drag::Cut(item));
            }
        } else if let Some(l) = layer
            && l.has_clip()
            && !l.locked
            && self.tracks.scissors
            && res.clicked()
        {
            self.e.seek(a.time(pos.x));
            if !self.e.focus.selected.contains(&l.id) {
                self.e.focus.select(vec![l.id.clone()])
            }
            self.action(Action::Split)
        } else if let Some(k) = key {
            if !hits.is_subset(&self.e.focus.keys) {
                if !extended {
                    self.e.focus.keys.clear();
                }
                self.e.focus.keys.extend(hits.iter().cloned());
            } else if res.clicked() && extended {
                self.e.focus.keys.retain(|k| !hits.contains(k));
            }
            self.e.focus.channel = k.property.clone();
            self.e.focus.selected = vec![k.layer.clone()];
            if res.clicked() && !extended {
                self.e.seek(k.time);
            }
            if dragging {
                self.e.begin_gesture("Move keys");
                self.tracks.drag = Some(Drag::Keys(mods.alt));
            }
            if res.secondary_clicked() {
                self.selected_keys_menu(point, k.time)
            }
        } else if let Some(l) = layer {
            let selected = self.e.focus.selected.contains(&l.id);
            if res.clicked() || !selected {
                self.e.focus.click(&l.id, mods.command, mods.shift, sc);
            }
            if res.secondary_clicked() {
                self.object_menu(point)
            }
            if dragging && !l.locked && l.has_clip() {
                self.e.focus.keys.clear();
                self.e.focus.channel.clear();
                self.e.begin_gesture(if trim.is_some() {
                    "Trim clips"
                } else {
                    "Move clips"
                });
                self.tracks.drag = Some(Drag::Clips(trim));
            }
        } else if dragging {
            self.tracks.drag = Some(Drag::Box(Marquee::begin(pos, &self.e.focus, extended)));
        } else if res.secondary_clicked() {
            if let Some(Target::Channel(id, k)) = row.map(|r| &r.kind) {
                self.e.focus.select(vec![id.clone()]);
                self.e.focus.channel = k.to_owned();
                self.property_menu(point);
            } else {
                self.timeline_menu(point, Some(a.time(point.x)));
            }
        } else if !extended {
            self.e.focus.select(vec![]);
        }
        if !on_join
            && res.double_clicked()
            && let Some(l) = layer
        {
            if matches!(l.kind.as_str(), "scene" | "set") {
                self.action(Action::Enter);
            } else if l.kind == "text" {
                self.action(Action::ChangeText);
            } else {
                self.tracks.expand(&l.id);
            }
        }
    }

    fn update_lane_drag(
        &mut self,
        ui: &Ui,
        res: &Response,
        lanes: Lanes<'_>,
        pos: Pos2,
        point: Pos2,
        mods: egui::Modifiers,
    ) {
        let Lanes { a, rows, .. } = lanes;
        let raw = if self.tracks.drag.as_ref().is_some_and(Drag::edits_time) {
            self.tracks
                .drag_frames(ui, a, point.x, res.total_drag_delta().unwrap_or_default().x)
        } else {
            0
        };

        let Some(drag) = &self.tracks.drag else { return };
        ui.ctx().set_cursor_icon(drag.cursor());
        let op = match drag {
            Drag::Box(marquee) => {
                let area = Rect::from_two_pos(marquee.start, point);
                let c = self.kit.colors;
                fill(ui.painter(), area, c.edge.gamma_multiply(0.13));
                border(ui.painter(), area, c.edge);

                marquee.update(&mut self.e.focus, lanes, area);
                Ok(())
            }
            Drag::Keys(copy) => self.e.drag_keys(raw, *copy),
            Drag::Cut(item) => {
                let lib = self.e.lib.clone();
                self.e.gesture(|p, _| item.resize(p, &lib, raw))
            }
            Drag::Clips(edge) => {
                use rekala_studio::timeline::{ClipDrag, Snap};
                let snap = self.tracks.snap && !mods.alt;
                let before = if edge.is_none() && (point.y - pos.y).abs() > 16. {
                    rows.iter()
                        .find(|r| matches!(r.kind, Target::Object(_)) && r.r.contains(point))
                        .and_then(|row| row.kind.layer_id())
                } else {
                    None
                };
                self.e.gesture(|p, f| {
                    p.drag_clips(
                        &f.source,
                        &f.selected,
                        ClipDrag {
                            edge: *edge,
                            delta: raw,
                            before,
                            snap: snap.then_some(Snap {
                                playhead: f.time,
                                threshold: SNAP_DISTANCE / a.ppf,
                            }),
                        },
                    )
                })
            }
        };
        if let Err(err) = op {
            self.notify(&err.to_string(), true)
        }
    }
}
