// SPDX-License-Identifier: MPL-2.0
//! In a video row, the effect above the centre line and the fade in the
//! waveform have separate hit regions. Identity uses both endpoints so
//! changing a fade can never target a different cut after an undo.
use super::*;
mod menu;
use crate::desktop::clips::Command;
pub(in crate::desktop) use menu::JoinEdit;
use rekala_studio::audio::{self, settings};

#[derive(Clone, Debug, PartialEq)]
pub(in crate::desktop) struct Handle {
    scene: String,
    from: String,
    to: String,
    sound: bool,
}
#[derive(Clone)]
pub(super) struct Hit {
    pub key: Handle,
    pub length: i32,
    edge: Edge,
    gain: i32,
}
fn audio_spans(p: &Project, sc: &Source, l: &Layer) -> Vec<Cut> {
    if !l.audio() || !audio::has_audio(p, l) {
        return Vec::new();
    }
    let mut spans = Vec::new();
    let m = settings(l);
    for (incoming, attr, name) in [(true, "fadeIn", "inCurve"), (false, "fadeOut", "outCurve")] {
        let size = int(m, attr, 0).min(l.length);
        if size <= 0 {
            continue;
        }
        let start = if incoming { l.start } else { l.end() - size };
        spans.push(Cut {
            outgoing: if incoming { String::new() } else { l.id.clone() },
            incoming: if incoming { l.id.clone() } else { String::new() },
            kind: s(m, name).into(),
            first: start,
            last: start + size - 1,
            ..Default::default()
        });
    }
    if !s(m, "next").is_empty()
        && let Some(to) = sc.layer(s(m, "next"))
        && let Some(join) = audio::Join::between(p, l, to)
    {
        spans.push(Cut {
            outgoing: l.id.clone(),
            incoming: to.id.clone(),
            kind: join.curve,
            first: join.start,
            last: join.end - 1,
            align: int(m, "align", 0),
            ..Default::default()
        });
    }
    spans
}
impl Handle {
    pub(in crate::desktop) fn is_sound(&self) -> bool {
        self.sound
    }
    pub(super) fn from_cut(sc: &Source, cut: &Cut, sound: bool) -> Self {
        Self {
            scene: sc.id.clone(),
            from: cut.outgoing.clone(),
            to: cut.incoming.clone(),
            sound,
        }
    }
    fn matches(&self, cut: &Cut) -> bool {
        cut.outgoing == self.from && cut.incoming == self.to
    }
    fn locate(&self, p: &Project) -> Option<Cut> {
        let sc = p.source(&self.scene)?;
        if self.sound {
            let l = sc.layer(if self.from.is_empty() {
                &self.to
            } else {
                &self.from
            })?;
            audio_spans(p, sc, l).into_iter().find(|cut| self.matches(cut))
        } else {
            p.cuts().into_iter().find(|cut| self.matches(cut))
        }
    }
    fn paired(&self) -> bool {
        !self.from.is_empty() && !self.to.is_empty()
    }
    fn change(&self, p: &mut Project, lib: &Catalog, mut cut: Cut, ticks: i32) -> Result<()> {
        ensure!(self.locate(p).is_some(), "This transition has changed");
        if self.sound {
            p.sound_transition(
                &self.scene,
                &self.from,
                &self.to,
                rekala_studio::clips::Fade {
                    kind: &cut.kind,
                    ticks,
                    align: cut.align,
                    overlap: false,
                },
            )
        } else {
            cut.outgoing.clone_from(&self.from);
            cut.incoming.clone_from(&self.to);
            p.transition(&self.scene, lib, cut, ticks)?;
            Ok(())
        }
    }
    fn caption(&self, cut: &Cut, e: &Editor) -> String {
        if self.sound {
            let label = audio::CURVES
                .iter()
                .find(|t| t.0 == cut.kind)
                .map_or("Fade", |t| t.1);
            return if self.paired() {
                label.to_owned()
            } else if self.from.is_empty() {
                "Fade in".into()
            } else {
                "Fade out".into()
            };
        }
        if cut.kind == "script" {
            return e
                .project
                .asset(&cut.asset_id)
                .map_or("Custom transition", |v| s(v, "name"))
                .to_owned();
        }
        e.lib
            .entry("transitions", &cut.kind)
            .map_or("Transition", |v| s(v, "name"))
            .to_owned()
    }
}
impl Hit {
    pub fn resize(&self, p: &mut Project, lib: &Catalog, delta: i32) -> Result<()> {
        let cut = self.key.locate(p).context("Transition not found")?;
        let sign = if self.edge == Edge::Right { 1 } else { -1 };
        let len = self
            .length
            .saturating_add(delta.saturating_mul(self.gain * sign))
            .clamp(
                if self.key.sound { 1 } else { 2 },
                if self.key.sound {
                    animation::MAX_TICKS
                } else {
                    3600
                },
            );
        self.key.change(p, lib, cut, len)
    }
}
fn block(track: Rect, a: Axis, cut: &Cut, l: &Layer, sound: bool) -> Rect {
    let h = if sound {
        (track.height() * 0.3).clamp(12., 22.)
    } else if l.audio() {
        (track.height() * 0.35).clamp(12., 20.)
    } else {
        track.height() - 6.
    };
    rect(
        a.x(cut.first),
        if sound {
            track.bottom() - 2. - h
        } else {
            track.top() + 3.
        },
        ((cut.last + 1 - cut.first) as f32 * a.ppf).max(3.),
        h,
    )
}
pub(super) fn hit(
    p: &Project,
    sc: &Source,
    l: &Layer,
    track: Rect,
    a: Axis,
    visual: &[Cut],
    pos: Pos2,
) -> Option<Hit> {
    let audio = audio_spans(p, sc, l);
    for (sound, cuts) in [(true, audio.as_slice()), (false, visual)] {
        for cut in cuts.iter().rev().filter(|k| k.includes(&l.id)) {
            let r = block(track, a, cut, l, sound);
            if !r.expand(1.).contains(pos) {
                continue;
            }
            let key = Handle::from_cut(sc, cut, sound);
            let edge = if key.from.is_empty() {
                Edge::Right
            } else if key.to.is_empty() || cut.align < 0 {
                Edge::Left
            } else if cut.align > 0 || pos.x >= r.center().x {
                Edge::Right
            } else {
                Edge::Left
            };
            let gain = if key.paired() && cut.align == 0 { 2 } else { 1 };
            return Some(Hit {
                key,
                edge,
                length: cut.ticks(),
                gain,
            });
        }
    }
    None
}
impl App {
    pub(super) fn joins(&self, p: &Painter, sc: &Source, l: &Layer, track: Rect, a: Axis, visual: &[Cut]) {
        let c = self.kit.colors;
        let audio = audio_spans(&self.e.project, sc, l);
        for (sound, cuts) in [(false, visual), (true, audio.as_slice())] {
            for cut in cuts.iter().filter(|cut| cut.includes(&l.id)) {
                let r = block(track, a, cut, l, sound);
                if !r.intersects(a.r) {
                    continue;
                }
                let key = Handle::from_cut(sc, cut, sound);
                let active = self.tracks.selected_cut.as_ref() == Some(&key);
                let tint = if sound { c.green } else { c.violet };
                let brush = if active { c.accent } else { tint };
                let base = c.base.lerp_to_gamma(tint, if active { 0.32 } else { 0.21 });
                fill(p, r, base);
                border(p, r, brush);
                if sound {
                    let g = r.shrink2(vec2(1., 2.));
                    for dir in [true, false] {
                        if dir && key.to.is_empty() || !dir && key.from.is_empty() {
                            continue;
                        }
                        let points = (0..=24)
                            .map(|i| {
                                let x = i as f32 / 24.;
                                let y = audio::rise(&cut.kind, if dir { x } else { 1. - x });
                                pos2(g.left() + x * g.width(), g.bottom() - y * g.height())
                            })
                            .collect();
                        p.add(egui::Shape::line(points, Stroke::new(1., brush)));
                    }
                } else {
                    line(p, r.left_bottom(), r.right_top(), brush);
                    line(p, r.left_top(), r.right_bottom(), brush);
                }
                let text = format!("{}  {}f", key.caption(cut, &self.e), cut.ticks());
                let w = measure(p, &text, 10.5) + 8.;
                if r.width() > w + 12. && r.height() >= 12. {
                    let title = Rect::from_center_size(r.center(), vec2(w, r.height() - 2.));
                    fill(p, title, base);
                    center(p, title, &text, 10.5, c.ink);
                }
                if r.width() > 6. {
                    if !key.from.is_empty() {
                        vline(p, r, r.left() + 1.5, brush);
                    }
                    if !key.to.is_empty() {
                        vline(p, r, r.right() - 1.5, brush);
                    }
                }
            }
        }
    }
    pub(in crate::desktop) fn active_join(&self) -> Option<(Handle, Cut)> {
        self.tracks.active_join(&self.e)
    }
    pub(in crate::desktop) fn remove_join(&mut self) -> Result<()> {
        let (key, mut cut) = self.active_join().context("Select a transition")?;
        cut.kind = "cut".to_owned();
        self.e
            .edit("Remove transition", |p, _, lib| key.change(p, lib, cut, 0))?;
        self.tracks.selected_cut = None;
        Ok(())
    }
    pub(in crate::desktop) fn inspect_join(&mut self, ui: &mut Ui, r: Rect, key: Handle, mut cut: Cut) {
        let c = self.kit.colors;
        let p = ui.painter();
        let sc = self.e.active();
        let title = if key.sound { "Audio fade" } else { "Transition" };
        label(p, area(r, 14., 0., r.width() - 60., 42.), title, 16., c.ink);
        if self
            .kit
            .button(
                ui,
                area(r, r.width() - 40., 5., 30., 30.),
                Button::icon_only("close-transition", Icon::Close, "Deselect"),
            )
            .clicked()
        {
            self.tracks.selected_cut = None;
            return;
        }
        let desc = |id: &str| sc.and_then(|sc| sc.layer(id)).map_or("Edge", |l| l.name.as_str());
        let route = format!("{}  →  {}", desc(&key.from), desc(&key.to));
        let body = area(r, 12., 53., r.width() - 24., r.height() - 57.);
        let orig_length = sc.map_or_else(|| cut.ticks(), |sc| key.duration(sc, &cut));
        let mut length = orig_length;
        let focus = self.tracks.focus_duration.take().as_ref() == Some(&key);
        let original = cut.clone();
        let mut remove = false;
        let mut detail = false;
        ScrollPanel::new(("transition", &key.from, &key.to, key.sound), body).show(ui, |ui| {
            ui.label(ellipsis(ui.painter(), &route, 13., ui.available_width()))
                .on_hover_text(&route);
            ui.add_space(6.);
            let name = key.caption(&cut, &self.e);
            let field = Dropdown::new(("join kind", &key.from, &key.to, key.sound), &name);
            let current = cut.kind.as_str();
            let next = if key.sound {
                let modes = audio::CURVES
                    .iter()
                    .copied()
                    .filter(|(code, _)| *code != "dip" || key.paired());
                self.kit.select(ui, field, current, modes)
            } else {
                let presets = self
                    .e
                    .lib
                    .all("transitions")
                    .iter()
                    .map(|v| (s(v, "id"), s(v, "name")));
                self.kit.select(ui, field, current, presets)
            };
            if let Some(kind) = next {
                cut.kind = kind.to_owned();
                if !key.sound {
                    cut.asset_id.clear();
                    cut.settings.clear();
                }
            }
            ui.add_space(6.);
            let id = ui.make_persistent_id((
                "join duration",
                &key.from,
                &key.to,
                key.sound,
                self.e.epoch,
                self.e.revision,
            ));
            let mut frames = ui.data(|d| d.get_temp::<i32>(id)).unwrap_or(length);
            let row = full_row(ui, metrics::CONTROL_HEIGHT);
            let mut cells = ToolRow::new(row);
            label(
                ui.painter(),
                cells.take(67., 4.),
                "Duration",
                metrics::BODY,
                c.ink,
            );
            let edit = self.kit.number(
                ui,
                cells.take(96., 6.),
                &mut frames,
                NumberField::new(
                    "duration",
                    if key.sound {
                        1..=animation::MAX_TICKS
                    } else {
                        2..=3600
                    },
                )
                .speed(0.4)
                .suffix(" f"),
            );
            if focus {
                edit.request_focus();
            }
            if edit.changed() {
                ui.data_mut(|d| d.insert_temp(id, frames));
            }
            if edit.drag_stopped()
                || edit.lost_focus()
                || edit.changed() && !edit.dragged() && !edit.has_focus()
            {
                ui.data_mut(|d| d.remove::<i32>(id));
                length = frames;
            }
            label(
                ui.painter(),
                cells.take(cells.remaining(), 0.),
                &format!("{:.2} s", frames as f64 / 60.),
                metrics::COMPACT,
                c.secondary,
            );
            if key.sound && cut.ticks() != orig_length {
                ui.weak(format!("{} f of audio available", cut.ticks()));
            }
            if key.paired() {
                let bounds = ui
                    .allocate_exact_size(
                        vec2(ui.available_width(), metrics::CONTROL_HEIGHT),
                        Sense::hover(),
                    )
                    .0;
                self.kit.segmented(
                    ui,
                    bounds,
                    "alignment",
                    &[(-1, "End at cut"), (0, "Center"), (1, "Start at cut")],
                    &mut cut.align,
                );
            }
            if key.sound {
                if self
                    .kit
                    .add_button(ui, Button::new("edit-fade", "Edit fade…"))
                    .clicked()
                {
                    detail = true;
                }
            } else {
                self.kit
                    .add_checkbox(ui, "smooth", "Ease in and out", &mut cut.smooth);
                if cut.kind == "script"
                    && let Some(asset) = self.e.project.asset(&cut.asset_id)
                {
                    for (index, (v, spec)) in
                        cut.settings.iter_mut().zip(arr(asset, "parameters")).enumerate()
                    {
                        let mut val = n(v, "value", 0.);
                        let min = n(spec, "min", -1e6);
                        let max = n(spec, "max", 1e6);
                        if min > max {
                            continue;
                        }
                        let row = full_row(ui, metrics::CONTROL_HEIGHT);
                        let (head, cell) = field_columns(row, 0.52);
                        let title = s(spec, "label");
                        label(
                            ui.painter(),
                            head,
                            &ellipsis(ui.painter(), title, metrics::BODY, head.width()),
                            metrics::BODY,
                            c.secondary,
                        );
                        if self
                            .kit
                            .number(
                                ui,
                                cell,
                                &mut val,
                                NumberField::new(("transition-parameter", &cut.asset_id, index), min..=max)
                                    .speed(n(spec, "step", 0.01)),
                            )
                            .changed()
                        {
                            v["value"] = serde_json::json!(val);
                        }
                    }
                }
            }
            ui.add_space(12.);
            remove = self
                .kit
                .add_button(ui, Button::new("remove-transition", "Remove transition"))
                .clicked();
        });
        if remove {
            self.action(Action::RemoveCut);
        } else if detail {
            let op = self.fade_settings(&key, None);
            self.finish(op);
        } else if cut != original || length != orig_length {
            let op = self
                .e
                .edit("Edit transition", |p, _, lib| key.change(p, lib, cut, length));
            self.finish(op);
        }
    }
}

impl Tracks {
    pub(in crate::desktop) fn active_join(&self, e: &Editor) -> Option<(Handle, Cut)> {
        let k = self.selected_cut.as_ref()?;
        if !e.focus.selected.is_empty() || !e.focus.keys.is_empty() || k.scene != e.focus.source {
            return None;
        }
        k.locate(&e.project).map(|c| (k.clone(), c))
    }
}
