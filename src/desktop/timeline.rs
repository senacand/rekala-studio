// SPDX-License-Identifier: MPL-2.0
use super::*;
mod bands;
mod clock;
mod geometry;
mod gestures;
mod header;
mod joins;
mod paint;
mod selection;
pub(super) use joins::JoinEdit;
mod marks;
pub(super) mod navigation;
mod sections;
use sections::LaneSection;
mod media_drop;
mod sound_drop;
mod transition_drop;
mod transport;
use gestures::Drag;

/// Immutable row and clip layout for a single UI pass.
#[derive(Clone, Copy)]
struct Lanes<'a> {
    rows: &'a [Row],
    sc: &'a Source,
    a: Axis,
    cuts: &'a [Cut],
}

#[derive(Clone)]
enum Target {
    Section(sections::Section),
    Object(String),
    Channel(String, String),
    Group(String),
}
#[derive(Clone)]
struct Row {
    r: Rect,
    depth: usize,
    kind: Target,
}
#[derive(Clone, Copy)]
struct Axis {
    r: Rect,
    start: f32,
    ppf: f32,
}
/// Pointer and row geometry shared by the audio and picture drop previews.
#[derive(Clone, Copy)]
struct DropPoint<'a> {
    a: Axis,
    rows: &'a [Row],
    sc: &'a Source,
    id: Option<&'a str>,
    at: Pos2,
}
const SNAP_DISTANCE: f32 = 6.5;

impl Axis {
    fn fractional_tick(self, x: f32) -> f64 {
        f64::from(x - self.r.left()) / f64::from(self.ppf) + f64::from(self.start)
    }
    fn scrub(self, e: &mut Editor, x: f32, magnet: bool) {
        let scale = f64::from(self.ppf);
        let at = self.fractional_tick(x);
        let radius = if magnet {
            f64::from(SNAP_DISTANCE) / scale
        } else {
            0.
        };
        e.scrub(at, radius);
    }
    fn x(self, t: i32) -> f32 {
        self.r.left() + (t as f32 - self.start) * self.ppf
    }
    fn time(self, x: f32) -> i32 {
        ((x - self.r.left()) / self.ppf + self.start)
            .round()
            .clamp(0., animation::MAX_TICKS as f32) as i32
    }
    fn span(self, r: Rect, lo: i32, hi: i32) -> Rect {
        rect(
            self.x(lo),
            r.top() + 2.,
            (hi.saturating_sub(lo) as f32 * self.ppf).max(1.),
            r.height() - 4.,
        )
    }
}
pub(super) fn timeline_origin(e: &Editor) -> i32 {
    rekala_studio::scope::Scope::current(e).map_or(0, |scope| scope.origin)
}
pub(super) struct Tracks {
    nav: navigation::Navigation,
    marks: marks::Cache,
    bands: bands::Visibility,
    reveal_row: Option<(String, String)>,
    last_selected: String,
    inspected: Option<String>,
    pub last_reveal: Option<Instant>,
    pub pinned: HashSet<String>,
    pub mode: PropertyView,
    pub scissors: bool,
    pub expanded: HashSet<String>,
    disclosures: DisclosureState<LaneSection>,
    pub filter: TrackFilter,
    pub find: bool,
    focus_search: bool,
    pub(super) query: String,
    pub snap: bool,
    zoom: f32,
    x: f32,
    y: f32,
    drag: Option<Drag>,
    selected_cut: Option<joins::Handle>,
    focus_duration: Option<joins::Handle>,
    last: String,
}
impl Default for Tracks {
    fn default() -> Self {
        Self {
            nav: Default::default(),
            marks: Default::default(),
            bands: Default::default(),
            reveal_row: None,
            last_selected: String::new(),
            inspected: None,
            last_reveal: None,
            pinned: HashSet::new(),
            mode: PropertyView::Compact,
            scissors: false,
            expanded: Default::default(),
            disclosures: Default::default(),
            filter: TrackFilter::All,
            find: false,
            focus_search: false,
            query: String::new(),
            snap: true,
            zoom: 1.,
            x: 0.,
            y: 0.,
            drag: None,
            selected_cut: None,
            focus_duration: None,
            last: String::new(),
        }
    }
}
impl Tracks {
    pub fn reset(&mut self) {
        self.set_navigation(self.navigation());
        self.marks = Default::default();
        self.bands = Default::default();
        self.reveal_row = None;
        self.last_selected.clear();
        self.x = 0.;
        self.y = 0.;
        self.zoom = 1.;
        self.find = false;
        self.focus_search = false;
        self.query.clear();
        self.filter = TrackFilter::All;
        self.drag = None;
        self.selected_cut = None;
    }
    pub(super) fn stop_search(&mut self) {
        self.query.clear();
        self.find = false;
        self.focus_search = false;
        self.y = 0.;
    }
    pub(super) fn start_search(&mut self) {
        self.find = true;
        self.focus_search = true;
    }
    pub(super) fn filter_by(&mut self, criteria: TrackFilter) {
        self.filter = criteria;
        self.y = 0.;
        self.scissors = false;
    }
    pub(super) fn collapse(&mut self) {
        self.expanded.clear();
        self.disclosures.clear();
        self.query.clear();
        self.find = false;
        self.focus_search = false;
        self.inspected = None;
        self.y = 0.;
        self.reveal_row = None;
    }
    pub fn navigate(&mut self, view: TrackView, duration: i32) {
        match view {
            TrackView::Fit => {
                self.zoom = 1.;
                self.x = 0.;
            }
            TrackView::Range { first, last } => {
                self.x = first as f32;
                self.zoom = duration.max(1) as f32 / (last as f32 - self.x + 1.).max(1.);
            }
            TrackView::Filter(filter) => self.filter_by(filter),
            TrackView::Pin { channel, enabled } => {
                if enabled {
                    if let Some((id, _)) = channel.split_once('.') {
                        self.expanded.insert(id.into());
                    }
                    self.pinned.insert(channel);
                } else {
                    self.pinned.remove(&channel);
                }
            }
            TrackView::ClearPins => {
                self.pinned.clear();
                self.inspected = None;
            }
            TrackView::Properties(mode) => {
                self.inspected = None;
                self.mode = mode;
            }
        }
    }
    pub fn reveal(&mut self, t: i32, duration: i32) {
        let visible = duration as f32 / self.zoom;
        if (t as f32) < self.x || t as f32 >= self.x + visible {
            self.x = t as f32 - visible * 0.4;
        }
    }
    pub fn report(&self, data: &mut serde_json::Value, ticks: i32, origin: i32) {
        use serde_json::json;
        data["timelineFirst"] = json!(self.x.round() as i32 + origin);
        data["timelineLast"] =
            json!(((self.x + ticks as f32 / self.zoom).ceil() as i32 - 1).min(ticks - 1) + origin);
        data["propertyView"] = json!(self.mode.code());
        data["trackFilter"] = json!(self.filter.label());
        data["trackMode"] = json!(if self.filter == TrackFilter::All {
            "All"
        } else {
            self.filter.label()
        });
        data["pinnedProperties"] = json!(self.pinned);
    }
    fn zoom_at(&mut self, factor: f32, anchor: f32, duration: f32) {
        let visible = duration / self.zoom;
        self.zoom = (self.zoom * factor).clamp(1., (duration / 7.).max(1.));
        self.x += (visible - duration / self.zoom) * anchor;
    }
    fn expand(&mut self, key: &str) {
        if !self.expanded.remove(key) {
            self.expanded.insert(key.into());
        }
    }
    fn build(&self, r: Rect, doc: &Project, sc: &Source, f: &Focus) -> (Vec<Row>, f32) {
        let mut rows = vec![];
        let mut y = r.top() - self.y;
        let mut push = |kind, depth, h| {
            rows.push(Row {
                kind,
                r: rect(r.left(), y, r.width(), h),
                depth,
            });
            y += h;
        };
        let query = self.query.to_lowercase();
        let mut seen = HashSet::new();
        let visible = |l: &Layer| match self.filter {
            TrackFilter::World => l.world(),
            TrackFilter::Canvas => l.canvas(),
            TrackFilter::Audio => rekala_studio::audio::show_mix(doc, sc, l),
            TrackFilter::Selection => f.selected.contains(&l.id),
            TrackFilter::All => true,
        };
        let show = |l: &Layer| {
            visible(l)
                && (query.is_empty()
                    || l.name.to_lowercase().contains(&query)
                    || l.props.values().any(|p| p.label.to_lowercase().contains(&query)))
        };
        for layer in &sc.layers {
            if layer.effect() || sc.is_set && layer.kind == "output" {
                continue;
            }
            let group = sc
                .folders
                .iter()
                .find(|folder| folder.members.contains(&layer.id));
            let depth = usize::from(group.is_some());
            if let Some(g) = group {
                if seen.insert(&g.id) && g.members.iter().any(|k| sc.layer(k).is_some_and(show)) {
                    push(Target::Group(g.id.clone()), 0, 25.);
                }
                if !self.expanded.contains(&g.id) && query.is_empty() {
                    continue;
                }
            }
            if !show(layer) {
                continue;
            }
            let height = if matches!(layer.kind.as_str(), "audio" | "scene" | "video") {
                50.
            } else {
                25.
            };
            push(Target::Object(layer.id.clone()), depth, height);
            if self.expanded.contains(&layer.id) || !query.is_empty() {
                let mix = rekala_studio::audio::show_mix(doc, sc, layer);
                self.properties(layer, mix, depth, &query, &mut push);
            }
            if self.expanded.contains(&layer.id) || !query.is_empty() {
                let effects = sc.effect_stack(&layer.id, f.time);
                if !effects.is_empty() {
                    let kind = LaneSection::Effects;
                    let grouped = effects.len() > 2 && query.is_empty() && !self.mode.narrowed();
                    let open = !grouped || self.disclosures.open(&layer.id, kind, false);
                    if grouped {
                        push(
                            Target::Section(sections::Section {
                                id: layer.id.clone(),
                                title: format!("Effects   ·   {}", effects.len()),
                                kind,
                                open,
                                channels: vec![],
                            }),
                            depth + 1,
                            25.,
                        );
                    }
                    if open {
                        let sub = depth + 1 + usize::from(grouped);
                        for fx in effects {
                            push(Target::Object(fx.id.clone()), sub, 25.);
                            self.properties(fx, false, sub, &query, &mut push);
                        }
                    }
                }
            }
        }
        (rows, y - r.top() + self.y)
    }
}
impl App {
    pub(super) fn timeline(&mut self, ui: &mut Ui, r: Rect) {
        let doc = self.e.project.clone();
        let Some(sc) = doc.source(&self.e.focus.source) else {
            return;
        };
        let c = self.kit.colors;
        let pp = ui.painter().clone();
        let p = &pp;
        if !self.e.focus.selected.is_empty() || self.active_join().is_none() {
            self.tracks.selected_cut = None;
        }
        if self.tracks.last != sc.id {
            let pending = self
                .tracks
                .reveal_row
                .take()
                .filter(|(id, k)| sc.layer(id).is_some_and(|l| l.prop(k).is_some()));
            self.tracks.reset();
            self.tracks.last = sc.id.clone();
            self.tracks.reveal_row = pending;
            self.tracks.expanded.extend(
                sc.folders
                    .iter()
                    .filter(|g| g.extra.get("collapsed").and_then(serde_json::Value::as_bool) != Some(true))
                    .map(|g| g.id.clone()),
            );
        }
        let w = r.width();
        let head = self.prefs.sizes.track_header(ui, r, 48.);
        let bar = area(r, 0., 0., w, 49.);
        fill(p, r, c.base);
        fill(p, bar, c.bar);
        fill(p, area(r, 0., -1., w, 1.), c.line);
        fill(p, area(r, 0., 48., w, 34.), c.theme(0xf5f6f8, 0x16181c));
        fill(p, area(r, 0., 82., w, 1.), c.panel);
        fill(p, area(bar, w / 2. - 30., 0., 60., 3.), c.line);
        self.transport_bar(ui, bar, sc);
        let controls = area(r, 0., 48., head, 34.);
        self.track_controls(ui, controls);
        let ruler = area(r, head, 48., w - head - 23., 34.);
        let guide = rekala_studio::audio::guide(&doc, &self.e.focus)
            .filter(|(l, _)| sc.layer(&l.id).is_none() && r.height() > 186.);
        // Use whole row slots for both painting and scroll limits. Only a
        // scrolled list has partial rows. The pinned waveform can use the
        // remaining space between the last track and the footer.
        let reserve = if guide.is_some() { 155. } else { 110. };
        let slots = ((r.height() - reserve) / 25.).floor().max(1.);
        let names = area(r, 0., 83., head, slots * 25.);
        let guide_height = if guide.is_some() {
            (r.bottom() - 25. - names.bottom() - 1.).clamp(0., 60.)
        } else {
            0.
        };
        fill(p, names, c.panel);
        let body = rect(ruler.left(), names.top(), ruler.width(), names.height());
        let panel = rect(r.left(), body.top(), w - 14., body.height());
        let foot = area(r, 0., r.height() - 24., w, 24.);
        fill(p, foot, c.panel);
        let duration = sc.ticks.max(1) as f32;
        let pos = ui.input(|i| i.pointer.hover_pos()).unwrap_or(r.min);
        let active = self.e.focus.primary();
        let selected_changed = self.tracks.last_selected != active;
        if selected_changed {
            self.tracks.last_selected = active.to_owned();
            let owner = sc
                .layer(active)
                .filter(|r| r.effect())
                .map(|r| sc.effect_owner(r, self.e.focus.time));
            if let Some(id) = owner {
                self.tracks.expanded.insert(id.to_string());
                self.tracks.disclosures.set(id, LaneSection::Effects, true);
            }
            if let Some(group) = sc
                .folders
                .iter()
                .find(|g| g.members.iter().any(|k| k == owner.unwrap_or(active)))
            {
                self.tracks.expanded.insert(group.id.clone());
            }
        }
        let (mut rows, height) = self.tracks.build(panel, &doc, sc, &self.e.focus);
        let wanted = self.tracks.reveal_row.take();
        if self.tracks.drag.is_none()
            && (wanted.is_some() || selected_changed && !active.is_empty())
            && let Some(row) = rows.iter().find(|row| match (&row.kind, &wanted) {
                (Target::Channel(id, k), Some((layer, key))) => id == layer && key == k,
                (Target::Object(id), None) => id == active,
                _ => false,
            })
        {
            // The selected row lands 42% down the visible tracks. Include only full
            // track slots, as the audio guide occupies a separate fixed lane.
            let offset = if row.r.top() < panel.top() || row.r.bottom() > panel.top() + slots * 25. {
                row.r.top() - panel.top() - (slots * 0.42).floor() * 25.
            } else {
                0.
            };
            if offset.abs() > 0.5 {
                let desired = self.tracks.y + offset;
                // Programmatic reveals land on whole rows. The wheel remains continuous.
                let scroll = rows
                    .iter()
                    .map(|r| r.r.top() - panel.top() + self.tracks.y)
                    .min_by(|a, b| (a - desired).abs().total_cmp(&(b - desired).abs()))
                    .unwrap_or(desired);
                self.tracks.y = scroll.clamp(0., (height - panel.height()).max(0.));
                rows = self.tracks.build(panel, &doc, sc, &self.e.focus).0;
            }
        }
        let max_y = (height - panel.height()).max(0.);
        let before_scroll = self.tracks.y;
        if self.dialogs.is_empty() && self.menu.is_none() {
            self.tracks
                .wheel_input(ui, r, body, self.e.focus.time, self.e.focus.playing, duration);
        }
        self.tracks.y = self.tracks.y.clamp(0., max_y);
        if self.tracks.y != before_scroll {
            for row in &mut rows {
                row.r = row.r.translate(vec2(0., before_scroll - self.tracks.y));
            }
        }
        let count = duration / self.tracks.zoom;
        let axis = Axis {
            r: body,
            start: self.tracks.x,
            ppf: body.width() / count,
        };
        self.ruler(ui, ruler, sc, axis);
        vline(p, names, names.right(), c.line);
        let mut header_ui = ui.new_child(egui::UiBuilder::new().max_rect(names));
        header_ui.set_clip_rect(names);
        let mut screen = ui.new_child(egui::UiBuilder::new().max_rect(body));
        screen.set_clip_rect(body);
        let clips = doc.cuts();
        let mut hand = clock::Hand::default();
        for row in &rows {
            if row.r.bottom() < panel.top() || row.r.top() > panel.bottom() {
                continue;
            }
            self.track_header(&mut header_ui, row, sc, names);
            self.draw_clip(&mut screen, row, sc, axis, &clips, &mut hand);
        }
        self.track_gestures(&screen, axis, &rows, sc, &clips);
        if max_y > 0. {
            let track = rect(body.right() + 3., body.top() + 2., 8., body.height() - 4.);
            let hh = (track.height() * body.height() / height).max(25.);
            let grip = area(
                track,
                0.,
                (track.height() - hh) * self.tracks.y / max_y,
                track.width(),
                hh,
            );
            fill(p, track, c.bar);
            fill(p, grip, c.weak);
            let d = region(ui, track, "channel scroll", Sense::click_and_drag());
            if d.dragged() {
                self.tracks.y += d.drag_delta().y * max_y / (track.height() - hh).max(1.)
            } else if d.clicked() {
                self.tracks.y = max_y * (pos.y - track.top() - hh / 2.) / (track.height() - hh).max(1.)
            }
        }
        if let Some((music, origin)) = guide {
            let title = rect(names.left(), body.bottom() + 1., names.width(), guide_height);
            let lane = rect(body.left(), body.bottom() + 1., body.width(), guide_height);
            fill(p, title, c.panel);
            fill(p, lane, c.base);
            self.kit.icon(
                p,
                area(title, 42., 0., 18., guide_height).center(),
                Icon::Pin,
                15.,
                c.ink,
            );
            label(
                p,
                area(title, 64., 0., title.width() - 69., guide_height),
                "Main guide",
                12.,
                c.ink,
            );
            let inspect = click(ui, title, "parent_guide")
                .on_hover_text(format!("{}  ·  Open parent Scene", music.name));
            let guide_axis = Axis {
                r: lane,
                start: axis.start + origin as f32,
                ..axis
            };
            let clip = guide_axis.span(lane, music.start, music.end());
            let visible = clip.intersect(lane);
            let q = p.with_clip_rect(lane);
            if visible.is_positive() {
                fill(&q, visible, c.audio_bed);
                self.waveform(&q, clip, guide_axis, music);
            }
            if inspect.clicked() {
                let action = (|| -> Result<()> {
                    while self.e.scene()?.layer(&music.id).is_none() && !self.e.focus.parents.is_empty() {
                        self.e.back()?;
                    }
                    self.e.focus.select(vec![music.id.clone()]);
                    Ok(())
                })();
                self.finish(action);
            }
            let read = region(ui, lane, "scrub guide", Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::PointingHand);
            self.scrub_timeline(ui, axis, &read);
        }
        hand.draw(
            p,
            ruler,
            axis.x(self.e.focus.time),
            body.bottom() + if guide.is_some() { 1. + guide_height } else { 0. },
            c,
        );
        let hor = rect(body.left(), foot.top() + 5., body.width(), 14.);
        self.tracks
            .rail(ui, hor, self.e.focus.time, duration, self.e.focus.playing, c);
        self.kit.icon(
            p,
            pos2(foot.left() + 15., foot.center().y),
            Icon::Sliders,
            14.,
            c.secondary,
        );
        label(
            p,
            area(foot, 28., 0., head - 30., 24.),
            "Timeline settings",
            11.5,
            c.secondary,
        );
        if click(ui, area(foot, 0., 0., head, 24.), "time options").clicked() {
            self.show_menu("Timeline settings", pos2(5., foot.top()), self.time_settings());
        }
    }
    fn ruler(&mut self, ui: &Ui, r: Rect, sc: &Source, axis: Axis) {
        let c = self.kit.colors;
        let p = ui.painter().with_clip_rect(r);
        fill(&p, r, c.theme(0xf5f6f8, 0x16181c));
        clock::ticks(self, &p, r, sc, axis);
        let [lo, hi] = self.e.focus.play_range(sc);
        fill(
            &p,
            rect(axis.x(lo), r.bottom() - 3., axis.x(hi + 1) - axis.x(lo), 2.),
            c.edge,
        );
        for [first, last] in self.preview.disk_ranges() {
            fill(
                &p,
                rect(
                    axis.x(first),
                    r.bottom() - 8.,
                    (axis.x(last + 1) - axis.x(first)).max(1.),
                    4.,
                ),
                c.teal,
            );
        }
        for tick in self.preview.cached() {
            fill(
                &p,
                rect(axis.x(tick), r.bottom() - 8., axis.ppf.max(1.), 4.),
                c.green,
            );
        }
        let mut marked = None;
        let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|p| r.contains(*p));
        let beat_y = r.bottom() - 11.;
        {
            let from = axis.time(r.left()).saturating_sub(1);
            let mut prior = r.left() - 6.;
            for frame in sc.beats_from(from) {
                let x = axis.x(frame);
                if x > r.right() {
                    break;
                }
                if x - prior < 3. {
                    continue;
                }
                prior = x;
                let center = pos2(x, beat_y);
                if let Some(pt) = pointer {
                    let dist = pt.distance_sq(center);
                    if dist <= 16. && marked.is_none_or(|(_, d)| dist < d) {
                        marked = Some((frame, dist));
                    }
                }
                draw_diamond(&p, center, 1.8, c.amber, true);
            }
        }
        let head = region(ui, r, "ruler", Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        let mut note = None;
        if let Ok(scope) = rekala_studio::scope::Scope::current(&self.e) {
            for (tick, mark) in self.e.timeline_marks(&scope) {
                let x = axis.x(tick);
                if x < r.left() || x > r.right() {
                    continue;
                }
                let at = pos2(
                    x,
                    r.top()
                        + if (x - axis.x(self.e.focus.time)).abs() < 13. {
                            20.
                        } else {
                            9.
                        },
                );
                draw_diamond(&p, at, 6., rgb(0xffcb62), true);
                let id = s(mark, "id");
                let hit = region(
                    ui,
                    Rect::from_center_size(at, Vec2::splat(15.)),
                    ("marker", id),
                    Sense::click(),
                )
                .on_hover_text(s(mark, "note"));
                if hit.clicked() || hit.secondary_clicked() {
                    note = Some((id.to_owned(), at, hit));
                    break;
                }
            }
        }
        if let Some((id, at, hit)) = note {
            if hit.double_clicked() {
                self.action(Action::Marker(NoteAction::Rename(id)));
            } else if hit.clicked() {
                self.action(Action::Marker(NoteAction::Jump(id)));
            } else {
                self.show_menu(
                    "Review note",
                    at,
                    vec![
                        Entry::new(
                            Icon::Edit,
                            "Edit note…",
                            Action::Marker(NoteAction::Rename(id.clone())),
                        ),
                        Entry::new(
                            Icon::Check,
                            "Resolve pin",
                            Action::Marker(NoteAction::Resolve(id)),
                        ),
                    ],
                );
            }
            return;
        }
        if let Some((tick, _)) = marked
            && head.hovered()
            && !head.dragged()
        {
            if head.clicked() {
                if ui.input(|i| i.modifiers.alt) {
                    self.action(Action::Timing(super::timing::Command::RemoveBeat(tick)));
                } else {
                    self.e.focus.playing = false;
                    self.e.seek(tick);
                }
                return;
            }
            if head.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()) {
                return;
            }
            if !head.secondary_clicked() {
                head.clone().on_hover_text(format!(
                    "Beat {} · Alt-click to remove",
                    timecode(tick + timeline_origin(&self.e))
                ));
            }
        }
        self.scrub_timeline(ui, axis, &head);
        if head.secondary_clicked() {
            self.range_menu(head.interact_pointer_pos().unwrap_or_else(|| r.center()));
        }
    }
    fn scrub_timeline(&mut self, ui: &Ui, axis: Axis, response: &Response) {
        if (response.clicked()
            || response.dragged_by(PointerButton::Primary)
            || response.drag_stopped_by(PointerButton::Primary)
            || response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()))
            && let Some(pt) = response.interact_pointer_pos()
        {
            axis.scrub(
                &mut self.e,
                pt.x,
                self.tracks.snap && !ui.input(|i| i.modifiers.alt),
            );
        }
    }
    pub(super) fn track_filters(&mut self, origin: Pos2) {
        use super::timing::Command;
        let mut items = Vec::new();
        for (id, name, icon, hint) in [
            (
                TrackFilter::All,
                "Show all layers",
                Icon::Layers,
                "Full layer stack",
            ),
            (
                TrackFilter::World,
                "Show 3D only",
                Icon::World,
                "Objects in the 3D world",
            ),
            (
                TrackFilter::Canvas,
                "Show 2D only",
                Icon::Canvas,
                "Layers in front-to-back order",
            ),
            (
                TrackFilter::Audio,
                "Show audio only",
                Icon::Music,
                "Audio clips and attached sound",
            ),
        ] {
            items.push(
                Entry::new(
                    if self.tracks.filter == id {
                        Icon::Check
                    } else {
                        icon
                    },
                    name,
                    Action::Filter(id),
                )
                .info("Filter", hint),
            );
        }
        for id in PropertyView::ALL {
            let name = id.title();
            items.push(Entry::new(
                if self.tracks.mode == id {
                    Icon::Check
                } else {
                    Icon::Key
                },
                name,
                Action::Timing(Command::Properties(id)),
            ));
        }
        if self.e.current().is_some() {
            items.push(Entry::new(
                if self.tracks.filter == TrackFilter::Selection {
                    Icon::Check
                } else {
                    Icon::Filter
                },
                "Selected object only",
                Action::Filter(TrackFilter::Selection),
            ));
        }
        if !self.tracks.pinned.is_empty() {
            items.push(
                Entry::new(
                    Icon::Pin,
                    "Clear property pins",
                    Action::Timing(Command::ClearPins),
                )
                .info("Properties", "Unpin all properties in this window"),
            );
        }
        items.push(Entry::new(Icon::Search, "Find in tracks…", Action::Find));
        items.push(Entry::new(Icon::Layers, "Collapse all", Action::CollapseTracks));
        self.show_menu("Filter timeline", origin, items);
    }
    fn track_controls(&mut self, ui: &mut Ui, r: Rect) {
        let w = r.width();
        if self.tracks.find {
            let res = text_box(
                ui,
                area(r, 6., 2., w - 42., 28.),
                "find tracks",
                &mut self.tracks.query,
                "Find in tracks",
            );
            if std::mem::take(&mut self.tracks.focus_search) {
                res.request_focus();
            }
            if res.gained_focus() || res.changed() {
                self.tracks.y = 0.;
            }
            if self
                .kit
                .button(
                    ui,
                    area(r, w - 32., 1., 28., 30.),
                    Button::icon_only("clear-query", Icon::Close, "Close search"),
                )
                .clicked()
                || ui.input(|i| i.key_pressed(Key::Escape))
            {
                self.tracks.stop_search();
            }
            return;
        }
        let add = area(r, 7., 3., 52., 27.);
        if self
            .kit
            .button(
                ui,
                add,
                Button::new("add-layer", "Add")
                    .icon(Icon::Plus)
                    .hint(keyboard::tip(&Action::AddMenu("all")))
                    .flat()
                    .compact(),
            )
            .clicked()
        {
            self.add_chooser("all", add.left_bottom());
        }
        if self
            .kit
            .button(
                ui,
                area(r, 62., 3., 30., 27.),
                Button::icon_only("folder", Icon::FolderPlus, keyboard::tip(&Action::Group)),
            )
            .clicked()
        {
            self.action(Action::Group)
        }
        let name = match self.tracks.mode {
            PropertyView::Animated => "Animated",
            PropertyView::Modified => "Modified",
            PropertyView::Compact | PropertyView::Grouped => match self.tracks.filter {
                TrackFilter::Audio => "Filter · Audio",
                TrackFilter::Canvas => "Filter · 2D",
                TrackFilter::World => "Filter · 3D",
                TrackFilter::Selection => "Selected",
                TrackFilter::All => "Filter",
            },
        };
        let filtered = self.tracks.mode != PropertyView::Compact || self.tracks.filter != TrackFilter::All;
        let fw = if name == "Filter · Audio" {
            117.
        } else if filtered {
            98.
        } else {
            77.
        };
        let filter = area(r, w - fw - 9., 3., fw, 27.);
        if self
            .kit
            .button(
                ui,
                filter,
                Button::new("filter", name)
                    .icon(Icon::Filter)
                    .hint("Filter by 2D, 3D, audio or animation")
                    .flat()
                    .selected(filtered)
                    .compact(),
            )
            .clicked()
        {
            self.track_filters(filter.left_bottom());
        }
        if w - fw - 9. >= 125.
            && self
                .kit
                .button(
                    ui,
                    area(r, w - fw - 40., 3., 30., 27.),
                    Button::icon_only("search", Icon::Search, keyboard::tip(&Action::Find)),
                )
                .clicked()
        {
            self.action(Action::Find)
        }
        let animated = self.tracks.mode == PropertyView::Animated;
        if w - fw - 9. >= 156.
            && self
                .kit
                .button(
                    ui,
                    area(r, w - fw - 71., 3., 30., 27.),
                    Button::icon_only("keys", Icon::Key, keyboard::reveal_tip()).selected(animated),
                )
                .clicked()
        {
            self.action(Action::Timing(super::timing::Command::ToggleProperties(
                PropertyView::Animated,
            )));
        }
    }
}

#[cfg(test)]
mod scrub_tests {
    use super::*;

    #[test]
    fn scrub_uses_screen_distance_in_both_directions_and_respects_bypass() -> Result<()> {
        let mut e = Editor::empty(Arc::new(Catalog::load()?));
        e.file = Some("test.rekala".into());
        e.add_source("Scrub", false, 600)?;
        e.seek(240);
        e.mark("add", "", "Note", None)?;
        let revision = e.revision;
        for scale in [0.25, 1., 4., 10.] {
            let axis = Axis {
                r: rect(125., 0., 1100., 34.),
                start: 200.,
                ppf: scale,
            };
            for sign in [-1., 1.] {
                let x = axis.x(240) + sign * 6.;
                e.focus.playing = true;
                axis.scrub(&mut e, x, true);
                assert_eq!(e.focus.time, 240);
                assert!(!e.focus.playing);
                axis.scrub(&mut e, x, false);
                assert_eq!(e.focus.time, axis.time(x));
                let out = axis.x(240) + sign * 7.;
                axis.scrub(&mut e, out, true);
                assert_eq!(e.focus.time, axis.time(out));
            }
        }
        assert_eq!(e.revision, revision);
        Ok(())
    }
}
