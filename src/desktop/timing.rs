// SPDX-License-Identifier: MPL-2.0
//! Timeline commands and beat editing. The inspector and the assistant use
//! independent scan jobs, with shared revision and placement checks.
use super::*;
use rekala_studio::{analysis::Analyzer, scope::Scope};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Command {
    WheelMap(timeline::navigation::Wheel),
    FollowTime(timeline::navigation::Follow),
    Center,
    ZoomBy(f32),
    ResetHeight,
    Jump,
    SplitAll,
    CloseGaps,
    ClearProjectSolos,
    Loop,
    Snap,
    Fit,
    LeftCut,
    RightCut,
    Notes,
    Beats,
    ToggleBeat,
    RemoveBeat(i32),
    AlignHit,
    CreateHits,
    PreviousBeat,
    NextBeat,
    Properties(PropertyView),
    ToggleProperties(PropertyView),
    ClearPins,
}

pub(super) struct BeatEdit {
    analyzer: Analyzer,
    mode: u8,
    rate: f64,
    align: i32,
    element: String,
    first: i32,
    last: i32,
    origin: i32,
    response: Value,
    issue: String,
}
impl BeatEdit {
    fn new(e: &Editor) -> Result<Self> {
        let grid = e.scene()?.beats();
        let q = Scope::current(e)?;
        let [a, b] = e.focus.play_range(e.scene()?);
        let first = q.first.max(a + q.origin);
        let last = q.last.min(b + q.origin);
        ensure!(last >= first, "The selection lies outside this placement");
        Ok(Self {
            analyzer: Default::default(),
            mode: if last - first < 119 { 1 } else { 0 },
            rate: if grid.bpm > 0. { grid.bpm } else { 120. },
            align: if grid.ticks.is_empty() {
                (e.focus.time + q.origin).clamp(first, last) - q.origin
            } else {
                grid.anchor.clamp(first - q.origin, last - q.origin)
            },
            element: String::new(),
            first,
            last,
            origin: q.origin,
            response: Value::Null,
            issue: String::new(),
        })
    }
    fn poll(&mut self, e: &Editor) {
        let request = json!({"op":"list_beats","action":"detect","group":self.element,"first":self.first,"last":self.last,
            "reviewId":s(&self.response,"reviewId"),"limit":512});
        match self.analyzer.scan(e, &request) {
            Ok(value) => {
                self.issue.clear();
                self.response = value;
            }
            Err(error) => {
                self.response = Value::Null;
                self.issue = error.to_string();
            }
        }
    }
    pub fn choose(&mut self, id: String) {
        if self.element == id {
            return;
        }
        self.element = id;
        self.response = Value::Null;
        self.issue.clear();
        self.analyzer = Default::default();
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        e: &Editor,
        close: &mut bool,
        sub: &mut Option<Dialog>,
    ) -> bool {
        let f = sheet::Form::new(ui, kit, vec2(612., 430.), "Beat markers", Icon::Music, close);
        let c = f.c;
        let Some(sc) = e.active() else {
            *close = true;
            return false;
        };
        let grid = sc.beats();
        let occupied = grid
            .ticks
            .iter()
            .filter(|v| **v + self.origin >= self.first && **v + self.origin <= self.last)
            .count();
        let first = self.first - self.origin;
        let last = self.last - self.origin;
        let region = format!(
            "{} – {}    ·    {occupied} {}",
            timecode(first),
            timecode(last),
            if occupied == 1 { "marker" } else { "markers" }
        );
        f.text(0., 73., 564., &region, 14., c.secondary);
        let mut page = if self.mode == 3 { 0 } else { self.mode };
        if f.kit.segmented(
            ui,
            f.at(0., 110., 564., 33.),
            "mode",
            &[(0, "Detect from audio"), (1, "Set tempo"), (2, "Clear markers")],
            &mut page,
        ) {
            self.mode = page;
        }
        if self.mode == 2 {
            f.text(
                0.,
                169.,
                564.,
                "Remove beat markers in this range. Animation keys stay in place.",
                14.,
                c.ink,
            );
            return f.finish(ui, "", c.secondary, "Clear markers", occupied > 0, close);
        }
        if self.mode == 1 {
            f.tag(170., "Tempo");
            f.kit.number(
                ui,
                f.at(138., 167., 202., 32.),
                &mut self.rate,
                NumberField::new("rate", 20.0..=320.)
                    .speed(0.1)
                    .suffix(" BPM")
                    .decimals(4),
            );
            f.tag(221., "Beat at");
            f.kit.number(
                ui,
                f.at(138., 218., 202., 32.),
                &mut self.align,
                NumberField::new("align", first..=last).suffix(" f").decimals(4),
            );
            if f.kit
                .button(
                    ui,
                    f.at(350., 218., 134., 32.),
                    Button::new("playhead", "Use playhead"),
                )
                .clicked()
            {
                self.align = e.focus.time.clamp(first, last);
            }
            f.text(
                0.,
                277.,
                564.,
                &format!("A beat will land at {}.", timecode(self.align)),
                14.,
                c.ink,
            );
            f.text(
                0.,
                304.,
                564.,
                "The grid replaces beat markers in this range.",
                13.,
                c.secondary,
            );
            return f.footer(ui, "", c.secondary, "Create beat grid", close);
        }
        if last - first < 119 {
            f.text(
                0.,
                176.,
                564.,
                "Select at least two seconds of audio to detect beats.",
                14.,
                c.amber,
            );
            return f.finish(ui, "", c.secondary, "Place markers", false, close);
        }
        f.tag(171., "Audio");
        let name = sc.layer(&self.element).map_or("Full mix", |l| &l.name);
        if f.kit
            .dropdown(
                ui,
                f.at(92., 167., 344., 34.),
                Dropdown::new("source", name).field(Icon::Music),
            )
            .clicked()
        {
            let mut rows = vec![sheet::Choice::new(
                "Full mix",
                "All audible layers",
                Icon::Music,
                self.element.is_empty(),
                String::new(),
            )];
            rows.extend(
                sc.layers
                    .iter()
                    .filter(|l| rekala_studio::audio::has_audio(&e.project, l))
                    .map(|l| {
                        sheet::Choice::new(
                            &l.name,
                            format!("{} – {}", timecode(l.start), timecode(l.end() - 1)),
                            Icon::Music,
                            self.element == l.id,
                            l.id.clone(),
                        )
                    }),
            );
            *sub = Some(Dialog::SoundPicker(sheet::List::new("Analyze beats", rows)));
        }
        let busy = s(&self.response, "state") == "analyzing";
        if kit
            .button(
                ui,
                f.at(444., 167., 120., 34.),
                Button::new("analyze", "Analyze").enabled(!busy),
            )
            .clicked()
        {
            self.response = Value::Null;
            self.poll(e);
        }
        if s(&self.response, "state") == "analyzing" {
            self.poll(e);
            ui.ctx().request_repaint_after(Duration::from_millis(70));
            let percent = int(&self.response, "progress", 0);
            f.text(
                0.,
                229.,
                564.,
                &format!("Analyzing audio   {percent}%"),
                14.,
                c.secondary,
            );
            f.progress(f.at(0., 268., 564., 4.), percent);
        } else if !self.issue.is_empty() {
            f.note(ui, f.at(0., 229., 564., 32.), &self.issue, c.amber);
        } else if s(&self.response, "state") != "done" {
            f.text(
                0.,
                226.,
                564.,
                "Analyze the audio to estimate its tempo and find individual beats.",
                14.,
                c.secondary,
            );
        }
        let ready = s(&self.response, "state") == "done";
        let count = int(&self.response, "count", 0);
        if ready {
            let bpm = n(&self.response, "bpm", 0.);
            f.text(
                0.,
                224.,
                564.,
                &format!("Estimated tempo    {bpm:.2} BPM"),
                14.,
                c.ink,
            );
            let hits = format!("Follow {count} detected hits");
            f.kit.segmented(
                ui,
                f.at(0., 265., 564., 32.),
                "markers",
                &[(0, hits.as_str()), (3, "Evenly spaced beats")],
                &mut self.mode,
            );
            f.text(
                0.,
                313.,
                564.,
                "Only markers in this range will change.",
                13.,
                c.secondary,
            );
        }
        f.finish(
            ui,
            "",
            c.secondary,
            "Place markers",
            ready && (count > 0 || self.mode == 3),
            close,
        )
    }
    pub fn apply(&mut self, e: &mut Editor) -> Result<()> {
        let mode = match self.mode {
            0 => "hits",
            1 => "grid",
            2 => "clear",
            _ => "estimate",
        };
        let request = json!({"action":mode,"reviewId":s(&self.response,"reviewId"),"bpm":self.rate,
            "frame":self.align+self.origin,"first":self.first,"last":self.last});
        self.analyzer.markers(e, &request)?;
        Ok(())
    }
}

impl App {
    pub(super) fn beat_header(&mut self, ui: &mut Ui, r: Rect, sc: &Source, l: &Layer) {
        let button = area(r, 0., 0., r.width() - 36., 26.);
        let key = area(r, r.width() - 32., 0., 32., 26.);

        if self
            .kit
            .button(
                ui,
                button,
                Button::new("timing", "Beat timing")
                    .icon(Icon::Music)
                    .hint("Set tempo, detect audio accents or generate Hit keys")
                    .enabled(!l.locked)
                    .compact(),
            )
            .clicked()
        {
            let rows = self.beat_actions(sc);
            self.show_menu(&l.name, button.left_bottom(), rows);
        }
        if self
            .kit
            .button(
                ui,
                key,
                Button::new("first-hit", "")
                    .icon(Icon::Key)
                    .hint("Line up the first hit with the playhead")
                    .enabled(!l.locked),
            )
            .clicked()
        {
            self.action(Action::Timing(Command::AlignHit));
        }
    }
    pub(super) fn beat_actions(&self, sc: &Source) -> Vec<Entry> {
        let at = self
            .e
            .focus
            .time
            .saturating_add(super::timeline::timeline_origin(&self.e));
        let mut entries = vec![
            Entry::new(Icon::Key, "Align to playhead", Action::Timing(Command::AlignHit))
                .info("Timing", timecode(at)),
        ];
        let n = sc
            .beats()
            .ticks
            .iter()
            .filter(|&&t| (0..sc.ticks).contains(&t))
            .count();
        if n > 0 {
            entries.push(
                Entry::new(Icon::Key, "Create Hit keys…", Action::Timing(Command::CreateHits))
                    .info("Timing", format!("{n} beat markers in this scene")),
            );
        }
        entries.push(
            Entry::new(Icon::Music, "Beat markers…", Action::Timing(Command::Beats))
                .info("Timeline", "Analyze the mix or set a tempo"),
        );
        entries
    }
    pub(super) fn time_action(&mut self, op: Command, origin: Pos2) -> Result<()> {
        use Command::*;
        let t = self.e.focus.time;
        match op {
            Jump => {
                self.e.focus.playing = false;
                self.dialogs.push(Dialog::Jump(
                    timecode(t + super::timeline::timeline_origin(&self.e)),
                    true,
                ));
            }
            ClearProjectSolos => self.e.edit("Clear project solos", |p, _, _| p.clear_solos())?,
            Loop => self.e.focus.looping = !self.e.focus.looping,
            Snap => self.tracks.snap = !self.tracks.snap,
            WheelMap(wheel) => self.tracks.set_navigation(timeline::navigation::Settings {
                wheel,
                ..self.tracks.navigation()
            }),
            FollowTime(follow) => self.tracks.set_navigation(timeline::navigation::Settings {
                follow,
                ..self.tracks.navigation()
            }),
            Center => self.tracks.center(self.e.scene()?.ticks as f32, t),
            ZoomBy(factor) => self.tracks.zoom_clock(self.e.scene()?.ticks as f32, t, factor),
            ResetHeight => self.prefs.sizes.reset_timeline(),
            Fit => self.tracks.navigate(TrackView::Fit, self.e.scene()?.ticks),
            ClearPins => self.tracks.navigate(TrackView::ClearPins, self.e.scene()?.ticks),
            ToggleProperties(mode) | Properties(mode) => {
                let mode = if matches!(op, ToggleProperties(_)) && self.tracks.mode == mode {
                    PropertyView::Compact
                } else {
                    mode
                };
                self.tracks
                    .navigate(TrackView::Properties(mode), self.e.scene()?.ticks);
                if mode != PropertyView::Compact {
                    self.tracks.expanded.extend(self.e.focus.selected.iter().cloned());
                }
            }
            SplitAll => self.e.edit("Split all at playhead", |p, f, _| {
                let members = p.source(&f.source).context("Open a Scene")?.split_candidates(t);
                let ids = p.split(&f.source, &members, t)?;
                f.select(ids);
                Ok(())
            })?,
            CloseGaps => self.e.edit("Close gaps", |p, f, _| {
                p.edit_sequence(&f.source, rekala_studio::timeline::SequenceEdit::CloseGaps)
            })?,
            LeftCut | RightCut | PreviousBeat | NextBeat => {
                let sc = self.e.scene()?;
                let mut points = if matches!(op, LeftCut | RightCut) {
                    sc.layers
                        .iter()
                        .filter(|l| l.has_clip())
                        .flat_map(|l| [l.start, l.end()])
                        .chain([0, sc.ticks - 1])
                        .collect::<Vec<_>>()
                } else {
                    sc.beats().ticks
                };
                points.sort_unstable();
                let key = if matches!(op, LeftCut | PreviousBeat) {
                    points.into_iter().rev().find(|x| *x < t)
                } else {
                    points.into_iter().find(|x| *x > t)
                };
                if let Some(frame) = key {
                    self.jump_to(frame);
                }
            }
            Beats => {
                self.e.focus.playing = false;
                self.dialogs
                    .push(Dialog::Beats(Box::new(BeatEdit::new(&self.e)?)));
            }
            AlignHit => {
                self.e.edit("Align beat effect", |p, f, _| {
                    p.source_mut(&f.source)?.animate_beats(f.primary(), Some(t))
                })?;
            }
            CreateHits => {
                let sc = self.e.scene()?;
                let layer = self.e.current().context("Select a beat effect")?;
                ensure!(
                    layer.beat_effect() && !layer.locked,
                    "Select an unlocked beat effect"
                );
                let n = sc
                    .beats()
                    .ticks
                    .iter()
                    .filter(|&&t| (0..sc.ticks).contains(&t))
                    .count();
                ensure!(n > 0, "Add beat markers first");
                self.dialogs
                    .push(Dialog::BeatKeys(layer.id.clone(), self.e.revision, n));
            }
            RemoveBeat(at) => self.e.edit("Remove beat", |p, f, _| {
                let sc = p.source_mut(&f.source)?;
                let mut grid = sc.beats();
                grid.replace(at, at, vec![])?;
                sc.put_beats(grid)
            })?,
            ToggleBeat => self.e.edit("Toggle beat", |p, f, _| {
                let sc = p.source_mut(&f.source)?;
                let mut g = sc.beats();
                let input = if g.ticks.binary_search(&t).is_ok() {
                    vec![]
                } else {
                    vec![t]
                };
                g.replace(t, t, input)?;
                sc.put_beats(g)
            })?,
            Notes => {
                let scope = Scope::current(&self.e)?;
                let at = timecode(self.e.focus.time.saturating_add(scope.origin));
                let mut items = vec![
                    Entry::new(Icon::Pin, "Pin this frame", Action::Marker(NoteAction::Pin))
                        .info("Review", &at),
                    Entry::new(Icon::Note, "Pin with a note…", Action::Marker(NoteAction::Add))
                        .info("Review", at),
                ];
                let mut marks = self.e.marks();
                if let Some(active) = marks
                    .iter()
                    .find(|m| s(m, "id") == self.e.focus.active_mark)
                    .or_else(|| self.e.active_mark())
                {
                    let id = s(active, "id");
                    let at = timecode(int(active, "frame", 0));
                    items.push(
                        Entry::new(
                            Icon::Edit,
                            "Edit note…",
                            Action::Marker(NoteAction::Rename(id.into())),
                        )
                        .info("Selected", &at),
                    );
                    items.push(
                        Entry::new(
                            Icon::Check,
                            "Resolve pin",
                            Action::Marker(NoteAction::Resolve(id.into())),
                        )
                        .info("Selected", at),
                    );
                }
                marks.sort_by_key(|m| int(m, "frame", 0));
                for (i, mark) in marks.iter().enumerate() {
                    let txt = s(mark, "note");
                    let title = if txt.trim().is_empty() {
                        format!("Pin {}", i + 1)
                    } else {
                        txt.to_string()
                    };
                    let at = timecode(int(mark, "frame", 0));
                    let selected = self
                        .e
                        .active()
                        .and_then(|sc| sc.layer(s(mark, "selection")))
                        .map(|l| l.name.as_str())
                        .unwrap_or("");
                    items.push(
                        Entry::new(
                            Icon::Pin,
                            &format!("{at}   {title}"),
                            Action::Marker(NoteAction::Jump(s(mark, "id").into())),
                        )
                        .info("Pins", selected),
                    );
                }
                self.show_menu("Review pins", origin, items);
            }
        }
        Ok(())
    }
    pub(super) fn jump_to(&mut self, t: i32) {
        self.e.focus.playing = false;
        self.e.seek(t);
        if let Some(sc) = self.e.active() {
            self.tracks.reveal(self.e.focus.time, sc.ticks);
        }
    }
    pub(super) fn time_settings(&self) -> Vec<Entry> {
        use Command::*;
        let mut items = vec![];
        let mut choice = |label: &str, active: bool, op: Command| {
            items.push(Entry::new(
                if active { Icon::Check } else { Icon::Blank },
                label,
                Action::Timing(op),
            ))
        };
        choice("Snap to edits and beats", self.tracks.snap, Snap);
        choice("Loop playback", self.e.focus.looping, Loop);
        let nav = self.tracks.navigation();
        use timeline::navigation::{Follow, Wheel};
        for (mode, title) in [
            (Wheel::Context, "Wheel · Tracks and time"),
            (Wheel::Horizontal, "Wheel · Pan horizontally"),
            (Wheel::Zoom, "Wheel · Zoom at pointer"),
        ] {
            choice(title, mode == nav.wheel, WheelMap(mode));
        }
        for (mode, title) in [
            (Follow::Page, "Playback · Page scroll"),
            (Follow::Continuous, "Playback · Smooth scroll"),
            (Follow::Off, "Playback · No auto-scroll"),
        ] {
            choice(title, mode == nav.follow, FollowTime(mode));
        }
        for mode in PropertyView::ALL {
            choice(mode.title(), self.tracks.mode == mode, Properties(mode));
        }
        items.push(Entry::new(Icon::FitTime, "Fit timeline", Action::Timing(Fit)));
        items.push(Entry::new(Icon::Aim, "Center playhead", Action::Timing(Center)));
        items.push(Entry::new(
            Icon::Restore,
            "Reset height",
            Action::Timing(ResetHeight),
        ));
        items.push(Entry::new(Icon::Clock, "Beat markers…", Action::Timing(Beats)));
        items.push(Entry::new(Icon::Clock, "Scene duration…", Action::Duration));
        items
    }
}

pub(super) fn parse_position(v: &str) -> Result<i32> {
    let v = v.trim();
    ensure!(!v.is_empty(), "Enter a timecode or a frame number");
    if v.contains(':') {
        let fields = v
            .split(':')
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;
        ensure!(
            fields.len() == 3 && fields[1] < 60 && fields[2] < 60,
            "Use minutes, seconds and frames (mm:ss:ff)"
        );
        let time = i64::from(fields[0]) * 3600 + i64::from(fields[1]) * 60 + i64::from(fields[2]);
        ensure!(
            time <= i64::from(animation::MAX_TICKS),
            "Time is outside the timeline"
        );
        return Ok(i32::try_from(time)?);
    }
    if v == "0" || v == "0s" || v == "0f" {
        return Ok(0);
    }
    parse_duration(v)
}
