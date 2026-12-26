// SPDX-License-Identifier: MPL-2.0
//! Route a pointer event once. Active tools get first refusal, then picking,
//! selection and finally continuation of the captured drag.
use super::transform::change_2d;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Space {
    Canvas,
    World,
    Surface,
}

/// A surface is edited like a canvas while a 3D object is isolated. The viewer
/// camera stays put and the mouse wheel must not alter the shot behind it.
struct Pointer {
    response: egui::Response,
    space: Space,
    view: Rect,
    target: Rect,
    mods: egui::Modifiers,
    pos: Pos2,
    hit: Pos2,
    scroll: Vec2,
    delta: Vec2,
}

impl Pointer {
    fn read(ui: &Ui, view: Rect, target: Rect, workspace: Workspace, canvas: &mut Canvas) -> Self {
        let response = region(ui, view, "workspace", Sense::click_and_drag());
        let (mods, pos, orig, scroll, delta) = ui.input(|i| {
            (
                i.modifiers,
                i.pointer.interact_pos().unwrap_or_default(),
                i.pointer.press_origin(),
                i.smooth_scroll_delta,
                i.pointer.delta(),
            )
        });

        let space = match workspace {
            Workspace::World if !canvas.pin_layer.is_empty() || !canvas.cropping.is_empty() => Space::Surface,
            Workspace::World => Space::World,
            _ => Space::Canvas,
        };
        let hit = if response.drag_started() {
            canvas.drag_origin = orig;
            orig.unwrap_or(pos)
        } else {
            pos
        };
        Self {
            response,
            space,
            view,
            target,
            mods,
            pos,
            hit,
            scroll,
            delta,
        }
    }
    fn invoked(&self) -> bool {
        self.response.clicked()
            || self.response.secondary_clicked()
            || self.response.drag_started_by(PointerButton::Primary)
    }
    fn cursor(&self, mode: Option<&Drag>) -> Option<CursorIcon> {
        match mode? {
            Drag::Corner(i, item)
            | Drag::Crop(crop::Gesture {
                control: Control::Resize(i),
                item,
                ..
            }) => {
                let pts = control_points(item, self.target);
                Some(selection::resize_cursor(pts[*i] - pts[(*i + 4) % 8]))
            }
            Drag::Spin(_) => Some(CursorIcon::Grab),
            Drag::Body | Drag::Reframe(..) | Drag::Crop(..) => {
                Some(object_cursor(self.response.dragged_by(PointerButton::Primary)))
            }
            _ => None,
        }
    }
}

impl App {
    pub(super) fn viewer_input(
        &mut self,
        ui: &Ui,
        view: Rect,
        r: Rect,
        sc: &Source,
        overlay: &world::Overlay<'_>,
    ) {
        let event = Pointer::read(ui, view, r, self.e.focus.workspace, &mut self.canvas);
        let response = &event.response;
        let world = event.space == Space::World;
        let local = event.hit;
        if world && self.canvas.drag.is_none() {
            if overlay.monitor.is_some_and(|pip| pip.contains(local)) {
                return;
            }
            if let Some(name) = overlay.tooltip(local) {
                response.clone().on_hover_text(name);
            }
        }

        let invoked = event.invoked();
        let drop = response.dnd_hover_payload::<DropItem>().is_some();
        if world && !drop && self.start_bone(&event, &overlay.handles) {
            return;
        }
        let (choices, special) = if world && (invoked || drop) {
            self.world_hit(r, local, overlay)
        } else if !world && (invoked || drop || response.hovered()) {
            self.canvas_hit(
                r,
                view,
                local,
                event.mods,
                response.drag_started(),
                !invoked && !drop,
            )
        } else {
            (vec![], None)
        };
        if drop {
            border(ui.painter(), view, self.kit.colors.teal);
            if ui.input(|i| i.pointer.any_released()) {
                self.accept_drop(ui.ctx(), choices.first().map(String::as_str), None)
            }
            return;
        }

        if event.space == Space::Canvas
            && self.pick_marker(ui, response, r, event.pos)
            && (invoked || response.dragged_by(PointerButton::Primary))
        {
            return;
        }
        if !world && self.pin_input(ui, &event) {
            return;
        }
        if response.hovered() {
            if let Some(cursor) = event.cursor(special.as_ref()) {
                ui.ctx().set_cursor_icon(cursor)
            }
            self.scroll_view(ui, &event);
        }
        let pos = event.pos;
        let surface = event.space == Space::Surface;
        if world && view.contains(pos) && ui.input(|i| i.pointer.secondary_down()) {
            self.fly(ui);
        }
        if !surface && response.drag_started_by(PointerButton::Middle) {
            self.canvas.drag = Some(if world { Drag::Truck } else { Drag::Pan });
        }
        if response.drag_started_by(PointerButton::Secondary) && world {
            self.canvas.drag = Some(Drag::Look);
        }
        if surface && invoked && !self.canvas.cropping.is_empty() {
            if response.secondary_clicked() {
                self.show_menu(
                    "Crop source",
                    pos,
                    vec![
                        Entry::new(Icon::Reset, "Reset crop", Action::Arrange("uncrop")),
                        Entry::new(Icon::Check, "Done", Action::Crop),
                    ],
                );
                return;
            }
            if !matches!(special, Some(Drag::Crop(..))) {
                return;
            }
        }
        if !self.canvas.cropping.is_empty()
            && (response.clicked() || response.drag_started_by(PointerButton::Primary))
            && !matches!(special, Some(Drag::Crop(..)))
        {
            self.canvas.cropping.clear();
        }

        if invoked {
            self.press_object(sc, &event, &choices, special);
        }
        self.advance_drag(ui, sc, &event);
    }

    fn start_bone(&mut self, event: &Pointer, handles: &[Gizmo]) -> bool {
        let response = &event.response;
        let local = event.hit;
        if self.pose_index().is_some()
            && !event.mods.alt
            && (response.clicked() || response.drag_started_by(PointerButton::Primary))
            && let Some(index) = self.nearest_bone(event.target, local)
            && self.pose_index() != Some(index)
            && !handles.first().is_some_and(|g| g.close_to_pivot(local))
        {
            if self.preview.valid(&self.e) {
                self.choose_bone(index, self.canvas.mode, true);
                if response.drag_started_by(PointerButton::Primary)
                    && let Some(joint) = self.pose_joint()
                {
                    let g = Gizmo::bone_plane(self.e.focus.inspect, joint);
                    self.canvas.drag = Some(Drag::World(g));
                    self.e.begin_gesture("Move bone");
                }
            } else {
                self.notify("Waiting for the current pose", false);
            }

            return true;
        }
        false
    }

    fn pin_input(&mut self, ui: &Ui, event: &Pointer) -> bool {
        let response = &event.response;
        let (local, pos, r) = (event.hit, event.pos, event.target);
        if self.e.focus.primary() == self.canvas.pin_layer
            && !self.canvas.pin_layer.is_empty()
            && let Some(item) = self.preview.frame().and_then(|frame| {
                frame
                    .items
                    .iter()
                    .rev()
                    .find(|v| v.id == self.canvas.pin_layer && !v.locked)
            })
        {
            let near = self
                .handles_for(item, r)
                .into_iter()
                .filter(|(_, _, p)| p.distance(local) < 13.)
                .min_by(|a, b| a.2.distance(local).total_cmp(&b.2.distance(local)));
            if response.hovered() {
                ui.ctx().set_cursor_icon(if near.is_some() {
                    CursorIcon::Grab
                } else {
                    CursorIcon::Crosshair
                });
            }
            if event.invoked() {
                if let Some((id, _, point)) = near {
                    self.canvas.pin = id.clone();
                    self.e.focus.channel = format!("pin_{id}_x");
                    self.e.focus.keys.clear();
                    if response.secondary_clicked() {
                        self.pose_menu(pos);
                    } else if response.drag_started() {
                        self.tracks.expanded.insert(item.id.clone());
                        self.e.begin_gesture("Pose puppet");
                        self.canvas.drag = Some(Drag::Pin(id, item.clone(), point));
                    }
                } else if response.clicked()
                    && item.contains(to_unit(r, pos))
                    && let Some(uv) = item.uv(to_unit(r, pos))
                {
                    let result = self.e.edit("Add pin", |p, f, _| {
                        let row = p.source_mut(&f.source)?.layer_mut(&item.id)?;
                        let id = row.change_pin("add", "", "", Some(uv.as_dvec2().to_array()), f.time)?;
                        if let Some(placed) = item.unproject(to_unit(r, pos))
                            && placed.distance(uv) > 0.001
                        {
                            row.change_pin("key", &id, "", Some(placed.as_dvec2().to_array()), f.time)?;
                        }
                        f.channel = format!("pin_{id}_x");
                        Ok(id)
                    });
                    match result {
                        Ok(id) => self.canvas.pin = id,
                        Err(err) => self.notify(&err.to_string(), true),
                    }
                } else if response.secondary_clicked() {
                    self.pose_menu(pos);
                }

                return true;
            }
        }
        false
    }

    fn scroll_view(&mut self, ui: &Ui, event: &Pointer) {
        let (scroll, r, pos) = (event.scroll, event.target, event.pos);
        if event.space == Space::Surface || scroll.y == 0. {
            return;
        }
        if event.space == Space::World {
            let lens = &mut self.e.focus.inspect;
            let distance = lens.eye.distance(lens.target);
            lens.eye =
                lens.target - lens.forward() * (distance * (-scroll.y * 0.004).exp()).clamp(0.05, 800.);
        } else if self.framing_item(r, pos).is_some() {
            let dy = ui.input(|i| {
                i.events
                    .iter()
                    .filter_map(|event| match event {
                        egui::Event::MouseWheel { unit, delta, .. } => {
                            Some(if matches!(unit, egui::MouseWheelUnit::Line) {
                                delta.y * 40.
                            } else {
                                delta.y
                            })
                        }
                        _ => None,
                    })
                    .sum::<f32>()
            });
            if dy.abs() > 0.001 {
                let result = self.zoom_source(r, pos, dy);
                self.finish(result);
            }
        } else {
            self.canvas.zoom_at(r, pos, (scroll.y * 0.004).exp());
        }
    }

    fn press_object(&mut self, sc: &Source, event: &Pointer, choices: &[String], mut special: Option<Drag>) {
        let response = &event.response;
        let (world, mods, local, pos, r) = (
            event.space == Space::World,
            event.mods,
            event.hit,
            event.pos,
            event.target,
        );
        let drag = response.drag_started();
        let sheet = world && special.is_none() && self.preview.frame().is_some_and(|v| v.sheet.is_some());
        let preserve = drag
            || response.secondary_clicked()
            || mods.shift
            || mods.command
            || sheet && response.double_clicked();

        let chosen = self.canvas.choose(
            choices,
            &self.e.focus.selected,
            local,
            preserve,
            special.is_none(),
        );
        if world && drag && mods.alt {
            self.canvas.drag = Some(Drag::Orbit)
        } else if let Some(id) = chosen {
            let selected = self.e.focus.selected.contains(&id);
            if (!selected || !preserve || response.clicked() && (mods.shift || mods.command))
                && special.is_none()
            {
                self.e.focus.click(&id, mods.shift || mods.command, false, sc);
            }
            if response.clicked() {
                self.canvas.last = Some((local, Instant::now(), id.clone()));
            }
            let on_sheet = sheet
                && self
                    .preview
                    .frame()
                    .is_some_and(|f| f.items.iter().any(|v| v.id == id));
            if response.secondary_clicked() {
                self.pick_menu(pos, choices);
            } else if on_sheet && response.double_clicked() {
                self.action(Action::Canvas);
                self.canvas.home();
            } else if drag {
                if on_sheet && sc.layer(&id).is_some_and(|l| !l.world()) {
                    return;
                }
                if world && special.is_none() && self.pose_index().is_some() {
                    return;
                }
                if world && special.is_none() {
                    special = Some(Drag::World(Gizmo::surface(
                        self.e.focus.inspect,
                        sc.layer(&id),
                        self.e.focus.time,
                    )))
                }
                self.canvas.drag = special.or(Some(Drag::Body));
                self.canvas.snap = if matches!(self.canvas.drag, Some(Drag::Body)) {
                    self.preview.frame().and_then(|frame| {
                        guides::Snap::begin(&frame.items, &self.e.focus.selected, r, &self.e.guides)
                    })
                } else {
                    None
                };
                self.e.begin_gesture("Transform objects");
            } else if response.double_clicked() && sc.layer(&id).is_some_and(|l| l.kind == "text") {
                self.action(Action::ChangeText)
            }
        } else if response.secondary_clicked() {
            self.viewer_menu(pos)
        } else if drag {
            self.canvas.drag = Some(Drag::Box(
                local,
                if mods.shift {
                    self.e.focus.selected.clone()
                } else {
                    vec![]
                },
            ))
        } else if !mods.shift && !mods.command {
            self.e.focus.select(vec![]);
            self.canvas.last = None;
        }
    }

    fn advance_drag(&mut self, ui: &Ui, sc: &Source, event: &Pointer) {
        let response = &event.response;
        let (world, view, r, mods, pos, delta) = (
            event.space == Space::World,
            event.view,
            event.target,
            event.mods,
            event.pos,
            event.delta,
        );
        // The release can carry a final movement. egui clears the press
        // origin on that event, so keep our own until the edit is committed.
        let released = response.drag_stopped_by(PointerButton::Primary)
            && self.e.in_gesture()
            && self.canvas.drag_origin.is_some()
            && response.interact_pointer_pos().is_some();
        let moving = response.dragged() || released;
        if response.dragged_by(PointerButton::Primary) && matches!(self.canvas.drag, Some(Drag::Body)) {
            ui.ctx().set_cursor_icon(object_cursor(true));
        }
        if moving && let Some(Drag::Crop(crop)) = &mut self.canvas.drag {
            crop.advance(r, pos, mods.shift);
        }
        if moving && let Some(Drag::Spin(turn)) = &mut self.canvas.drag {
            turn.update(pos, self.tracks.snap, mods.alt);
        }
        if moving && let Some(mode) = self.canvas.drag.as_ref() {
            let mut total = response
                .total_drag_delta()
                .or_else(|| self.canvas.drag_origin.map(|origin| pos - origin))
                .unwrap_or_default();
            if matches!(mode, Drag::Body)
                && let Some(snap) = self.canvas.snap.as_mut()
            {
                total = snap.apply(total, self.tracks.snap, mods);
                snap.paint(&ui.painter().with_clip_rect(view.intersect(r)), r);
            }
            let res = match mode {
                Drag::Box(pt, members) => {
                    let mut ids = members.clone();
                    let area = Rect::from_two_pos(*pt, pos);
                    border(ui.painter(), area, self.kit.colors.teal);
                    fill(ui.painter(), area, self.kit.colors.edge.gamma_multiply(0.11));
                    if world {
                        for l in &sc.layers {
                            if l.world()
                                && !l.locked
                                && self
                                    .e
                                    .focus
                                    .inspect
                                    .project(r.aspect_ratio(), l.xyz(self.e.focus.time))
                                    .is_some_and(|q| area.contains(to_screen(r, q)))
                                && !ids.contains(&l.id)
                            {
                                ids.push(l.id.clone())
                            }
                        }
                    } else if let Some(frame) = self.preview.frame() {
                        for item in &frame.items {
                            if !item.locked
                                && !ids.contains(&item.id)
                                && item.corners().iter().any(|x| area.contains(to_screen(r, *x)))
                            {
                                ids.push(item.id.clone());
                            }
                        }
                    }
                    self.e.focus.select(ids);
                    Ok(())
                }
                Drag::Pan => {
                    self.canvas.set_view(
                        self.canvas.zoom,
                        self.canvas.pan - delta / r.size().max(Vec2::splat(1.)),
                    );
                    Ok(())
                }
                Drag::Truck | Drag::Orbit | Drag::Look => {
                    world::navigate(&mut self.e.focus.inspect, r, delta, mode);
                    Ok(())
                }
                Drag::World(g) => world::transform(&mut self.e, r, g, total, mods.command),
                _ => self.e.gesture(|p, f| change_2d(p, f, mode, r, total, pos, mods)),
            };
            if let Err(e) = res {
                self.notify(&e.to_string(), true)
            }
        }
        if response.drag_stopped() || !ui.input(|i| i.pointer.any_down()) {
            self.canvas.cancel_drag();
        }
    }
}

impl Canvas {
    /// A drag, modifier or right click addresses the already selected object,
    /// even when a previous click cycled behind another layer.
    fn choose(
        &self,
        choices: &[String],
        selected: &[String],
        point: Pos2,
        preserve: bool,
        cycle: bool,
    ) -> Option<String> {
        if preserve && let Some(id) = choices.iter().find(|id| selected.contains(id)) {
            return Some(id.clone());
        }
        if cycle
            && let Some((last, time, previous)) = &self.last
            && last.distance(point) < 5.
            && time.elapsed() < Duration::from_millis(950)
            && let Some(i) = choices.iter().position(|item| item == previous)
        {
            return choices.get(i + 1).or_else(|| choices.first()).cloned();
        }
        choices.first().cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_and_drag_keep_the_cycled_target() {
        let point = pos2(120., 135.);
        let mut canvas = Canvas {
            last: Some((point, Instant::now(), "front".into())),
            ..Canvas::default()
        };
        let choices = vec!["front".into(), "behind".into()];
        let selected = vec!["behind".into()];
        assert_eq!(
            canvas.choose(&choices, &[], point, false, true).as_deref(),
            Some("behind")
        );
        canvas.last = Some((point, Instant::now(), "behind".into()));
        assert_eq!(
            canvas.choose(&choices, &selected, point, true, true).as_deref(),
            Some("behind")
        );
        assert_eq!(
            canvas.choose(&choices, &selected, point, false, true).as_deref(),
            Some("front")
        );
        assert_eq!(canvas.choose(&[], &selected, point, true, true), None);
    }
}
