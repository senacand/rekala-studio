// SPDX-License-Identifier: MPL-2.0
use super::*;
use rekala_studio::{analysis::Analyzer, scope::Scope};

pub(super) struct Measure {
    scan: Analyzer,
    duck: bool,
    trigger: String,
    target: f64,
    amount: f64,
    threshold: f64,
    attack: i32,
    release: i32,
    report: Value,
    issue: String,
    replace: bool,
    first: i32,
    last: i32,
}
impl Measure {
    pub fn new(e: &Editor, l: &Layer, duck: bool) -> Result<Self> {
        let q = Scope::current(e)?;
        let [start, end] = e.focus.play_range(e.scene()?);
        let first = (q.origin + l.start.max(start)).max(q.first);
        let last = (q.origin + (l.end() - 1).min(end)).min(q.last);
        ensure!(last >= first, "Choose a range that includes this clip.");
        let mut trigger = String::new();
        if duck {
            trigger = e
                .scene()?
                .layers
                .iter()
                .filter(|r| {
                    r.id != l.id
                        && r.audio()
                        && r.start + q.origin <= last
                        && r.end() + q.origin > first
                        && audio::has_audio(&e.project, r)
                })
                .min_by_key(|r| !e.focus.selected.contains(&r.id))
                .map(|l| l.id.clone())
                .context("Add a second, overlapping sound to trigger ducking.")?;
        }
        Ok(Self {
            scan: Default::default(),
            duck,
            trigger,
            target: -1.,
            amount: 12.,
            threshold: -36.,
            attack: 9,
            release: 24,
            report: Value::Null,
            issue: String::new(),
            replace: false,
            first,
            last,
        })
    }
    pub fn title(&self) -> &'static str {
        if self.duck {
            "Auto ducking"
        } else {
            "Normalize peak"
        }
    }
    fn sample(&mut self, e: &Editor, l: &Layer) {
        let request = json!({"op":"analyze_audio","group":l.id,"first":self.first,"last":self.last,"source":self.trigger,
            "targetDb":self.target,"attack":self.attack,"release":self.release,"thresholdDb":self.threshold,"depthDb":self.amount,
            "action":if self.duck{"duck"}else{"peak"},"reviewId":s(&self.report,"reviewId")});
        match self.scan.scan(e, &request) {
            Ok(data) => {
                self.issue.clear();
                self.report = data;
            }
            Err(error) => {
                self.issue = error.to_string();
                self.report = Value::Null;
            }
        }
    }
    pub fn height(&self) -> f32 {
        if self.duck { 509. } else { 395. }
    }
    pub fn choose(&mut self, id: String) {
        if self.trigger != id {
            self.trigger = id;
            self.invalidate();
        }
    }
    fn invalidate(&mut self) {
        self.scan = Default::default();
        self.report = Value::Null;
        self.replace = false;
        self.issue.clear();
    }
    pub fn panel(
        &mut self,
        ui: &mut Ui,
        kit: &Kit,
        e: &Editor,
        l: &Layer,
        close: &mut bool,
        sub: &mut Option<Dialog>,
    ) -> bool {
        use crate::desktop::sheet::{Choice, Form, List};
        let Some(sc) = e.active() else {
            *close = true;
            return false;
        };
        let Ok(q) = Scope::current(e) else {
            *close = true;
            return false;
        };
        let f = Form::new(
            ui,
            kit,
            vec2(610., self.height()),
            self.title(),
            Icon::Music,
            close,
        );
        let c = f.c;
        let mut changed = false;
        f.text(0., 70., 562., &l.name, 15., c.ink);
        f.text(
            0.,
            94.,
            562.,
            &format!(
                "{} – {}",
                timecode(self.first - q.origin),
                timecode(self.last - q.origin)
            ),
            13.,
            c.secondary,
        );
        if self.duck {
            let name = sc
                .layer(&self.trigger)
                .map_or("Select audio", |l| l.name.as_str());
            f.text(0., 143., 168., "Lower volume during", 14., c.ink);
            if f.kit
                .dropdown(
                    ui,
                    f.at(177., 139., 385., 34.),
                    Dropdown::new("choose-audio", name).field(Icon::Music),
                )
                .clicked()
            {
                let rows = sc
                    .layers
                    .iter()
                    .filter(|r| {
                        r.id != l.id
                            && r.audio()
                            && r.start + q.origin <= self.last
                            && r.end() + q.origin > self.first
                            && audio::has_audio(&e.project, r)
                    })
                    .map(|r| {
                        Choice::new(
                            &r.name,
                            format!("{} – {}", timecode(r.start), timecode(r.end() - 1)),
                            Icon::Music,
                            r.id == self.trigger,
                            r.id.clone(),
                        )
                    })
                    .collect();
                *sub = Some(Dialog::SoundPicker(List::new("Trigger audio", rows)));
            }
            for (left, label) in [(0., "Threshold"), (292., "Reduce by")] {
                f.text(left, 199., 113., label, 14., c.ink);
            }
            for (left, label) in [(0., "Attack"), (292., "Release")] {
                f.text(left, 246., 113., label, 14., c.ink);
            }
            changed |= f
                .kit
                .number(
                    ui,
                    f.at(106., 196., 161., 32.),
                    &mut self.threshold,
                    NumberField::new("threshold", -80.0..=0.)
                        .speed(0.1)
                        .suffix(" dB")
                        .decimals(4),
                )
                .changed();
            changed |= f
                .kit
                .number(
                    ui,
                    f.at(399., 196., 163., 32.),
                    &mut self.amount,
                    NumberField::new("amount", 1.0..=60.)
                        .speed(0.1)
                        .suffix(" dB")
                        .decimals(4),
                )
                .changed();
            changed |= f
                .kit
                .number(
                    ui,
                    f.at(106., 243., 161., 32.),
                    &mut self.attack,
                    NumberField::new("attack", 1..=300).suffix(" f").decimals(4),
                )
                .changed();
            changed |= f
                .kit
                .number(
                    ui,
                    f.at(399., 243., 163., 32.),
                    &mut self.release,
                    NumberField::new("release", 1..=300).suffix(" f").decimals(4),
                )
                .changed();
        } else {
            f.tag(141., "Target peak");
            changed |= f
                .kit
                .number(
                    ui,
                    f.at(167., 138., 184., 32.),
                    &mut self.target,
                    NumberField::new("target", -60.0..=0.)
                        .speed(0.1)
                        .suffix(" dBFS")
                        .decimals(4),
                )
                .changed();
        }
        if changed {
            self.invalidate();
        }
        let y = self.height() - 196.;
        f.rule(y - 10.);
        if s(&self.report, "state") == "analyzing" {
            self.sample(e, l);
            ui.ctx().request_repaint_after(Duration::from_millis(65));
        }
        let running = s(&self.report, "state") == "analyzing";
        let finished = s(&self.report, "state") == "done";
        let mut ready = finished;
        if kit
            .button(
                ui,
                f.at(433., y + 7., 129., 32.),
                Button::new("analyze-sound", if running { "Analyzing…" } else { "Analyze" })
                    .enabled(!running),
            )
            .clicked()
        {
            self.report = Value::Null;
            self.sample(e, l);
            ui.ctx().request_repaint();
            ready = false;
        }
        if running {
            let percent = int(&self.report, "progress", 0);
            f.progress(f.at(0., y + 22., 349., 4.), percent);
            f.text(363., y + 9., 70., &format!("{percent}%"), 13., c.ink);
        } else if !self.issue.is_empty() {
            f.note(ui, f.at(0., y + 5., 426., 34.), &self.issue, c.amber);
        } else if finished {
            if self.duck {
                let stats = format!(
                    "{} regions   ·   {} volume keyframes",
                    int(&self.report, "regions", 0),
                    int(&self.report, "keyCount", 0)
                );
                f.text(0., y + 10., 425., &stats, 14., c.ink);
                if b(&self.report, "replacesDucking") {
                    f.kit.checkbox(
                        ui,
                        f.at(0., y + 58., 562., 30.),
                        "replace-keys",
                        "Replace existing ducking keyframes",
                        &mut self.replace,
                    );
                    ready &= self.replace;
                }
            } else {
                let stats = format!(
                    "Peak {:.1} dBFS   ·   Trim {:+.1} dB",
                    n(&self.report, "peakDb", 0.),
                    n(&self.report, "deltaDb", 0.)
                );
                f.text(0., y + 10., 425., &stats, 14., c.ink);
                if !b(&self.report, "inRange") {
                    f.text(
                        0.,
                        y + 58.,
                        562.,
                        "Choose a target closer to the measured peak.",
                        13.,
                        c.amber,
                    );
                    ready = false;
                }
            }
        } else {
            f.text(
                0.,
                y + 10.,
                420.,
                if self.duck {
                    "Analyze the trigger audio to find when it plays."
                } else {
                    "Analyze the clip to measure its highest peak."
                },
                13.,
                c.secondary,
            );
        }
        if !self.duck && (!finished || ready) {
            f.text(
                0.,
                y + 57.,
                526.,
                "This applies a constant trim. Your gain keyframes stay intact.",
                13.,
                c.secondary,
            );
        } else if self.duck && !finished {
            f.text(
                0.,
                y + 57.,
                556.,
                "Rekala Studio adds volume keyframes when you apply the result.",
                13.,
                c.secondary,
            );
        }
        f.finish(ui, "", c.secondary, "Apply", ready, close)
    }
    pub fn apply(&mut self, e: &mut Editor, id: &str) -> Result<()> {
        self.scan.level(
            e,
            &json!({"group":id,"reviewId":s(&self.report,"reviewId"),"enabled":self.replace}),
        )?;
        Ok(())
    }
}
