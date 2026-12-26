// SPDX-License-Identifier: MPL-2.0
//! Project and Scene framing share one aspect-ratio and resolution picker.
//! A Scene can inherit the project size. Frame rate belongs to the project.
use super::super::sheet::{self, Form};
use super::*;

const SHAPES: [(u32, u32, &str); 7] = [
    (16, 9, "Landscape"),
    (9, 16, "Shorts"),
    (1, 1, "Square"),
    (4, 5, "Portrait"),
    (4, 3, "Classic"),
    (3, 4, "Vertical"),
    (21, 9, "Wide"),
];
pub(in crate::desktop) fn name([w, h]: [u32; 2]) -> &'static str {
    SHAPES
        .iter()
        .find(|(x, y, _)| (w * y).abs_diff(h * x) <= (*x).max(*y))
        .map_or("Custom", |shape| shape.2)
}
const WIDTHS: [u32; 5] = [960, 1280, 1920, 2560, 3840];
const MAX: u32 = 8192;

pub(in crate::desktop) struct Format {
    pub local: bool,
    width: String,
    height: String,
    project: [u32; 2],
    rate: i32,
    focus: bool,
    invalid: bool,
}
fn scaled([w, h]: [u32; 2], short: u32) -> [u32; 2] {
    let scale =
        (f64::from(short) / f64::from(w.min(h).max(1))).min(f64::from(MAX) / f64::from(w.max(h).max(1)));
    [w, h].map(|v| ((f64::from(v) * scale / 2.).round().clamp(1., f64::from(MAX / 2)) as u32) * 2)
}
impl Format {
    pub(in crate::desktop) fn new(local: bool, [w, h]: [u32; 2], project: &Project) -> Self {
        Self {
            local,
            width: w.to_string(),
            height: h.to_string(),
            project: [project.width, project.height],
            rate: project.rate,
            focus: true,
            invalid: false,
        }
    }
    pub(super) fn height(&self) -> f32 {
        if self.local { 403. } else { 528. }
    }
    pub(super) fn heading(&self) -> &'static str {
        if self.local {
            "Scene format"
        } else {
            "Project format"
        }
    }
    fn size(&self) -> Option<[u32; 2]> {
        let w = self.width.trim().parse::<u32>().ok()?;
        let h = self.height.trim().parse::<u32>().ok()?;
        [w, h]
            .into_iter()
            .all(|v| (2..=MAX).contains(&v) && v % 2 == 0)
            .then_some([w, h])
    }
    fn set(&mut self, [w, h]: [u32; 2]) {
        self.width = w.to_string();
        self.height = h.to_string();
        self.invalid = false;
    }
    pub(super) fn panel(&mut self, ui: &mut Ui, kit: &Kit, close: &mut bool) -> bool {
        let height = self.height();
        let c = kit.colors;
        let r = ui.allocate_exact_size(vec2(664., height), Sense::hover()).0;
        let f = Form {
            r,
            c,
            p: ui.painter().clone(),
            kit,
        };
        let p = &f.p;
        f.text(0., 16., 400., self.heading(), 19., c.ink);
        if kit
            .button(
                ui,
                f.at(558., 15., 36., 27.),
                Button::icon_only("close", Icon::Close, "Close · Esc"),
            )
            .clicked()
        {
            *close = true;
        }
        f.text(
            0.,
            50.,
            616.,
            if self.local {
                "Choose a size for this Scene or select Project to follow the project size."
            } else {
                "Canvas size and default export rate. Your cuts and keyframes keep their timing."
            },
            13.,
            c.secondary,
        );
        let current = self.size();
        let [w, h] = current.unwrap_or(self.project);
        for (i, (x, y, name)) in SHAPES.into_iter().enumerate() {
            let tile = f.at(i as f32 * 89., 87., 82., 92.);
            let response = click(ui, tile, ("shape", name));
            let active = current.is_some() && (w * y).abs_diff(h * x) <= x.max(y);
            fill(
                p,
                tile,
                if response.hovered() {
                    c.hover
                } else if active {
                    c.active
                } else {
                    c.base
                },
            );
            let outline = Rect::from_center_size(
                tile.center_top() + vec2(0., 25.),
                vec2(x as f32, y as f32) * (31. / x.max(y) as f32),
            );
            fill(p, outline, if active { c.teal } else { c.secondary });
            fill(p, outline.shrink(1.6), if active { c.active } else { c.panel });
            center(
                p,
                area(tile, 0., 44., 82., 20.),
                &format!("{x}:{y}"),
                14.,
                if active { c.teal } else { c.ink },
            );
            center(
                p,
                area(tile, 0., 64., 82., 20.),
                name,
                12.,
                if active { c.teal } else { c.secondary },
            );
            if active {
                fill(p, area(tile, 0., 90., 82., 2.), c.teal);
            }
            if response.clicked() {
                self.set(scaled([x, y], w.min(h)));
            }
        }
        f.text(0., 206., 200., "RESOLUTION", 11., c.secondary);
        right(
            p,
            f.at(220., 206., 396., 28.),
            &current.map_or_else(
                || "2 to 8192 px, even values".into(),
                |[w, h]| format!("{w} × {h} px"),
            ),
            13.,
            if current.is_some() { c.teal } else { c.amber },
        );
        let mut selected = false;
        for (i, base) in WIDTHS.into_iter().enumerate() {
            if let Ok(target) = rekala_studio::export::dimensions([w, h], base) {
                let active = current == Some(target) && !selected;
                selected |= active;
                let txt = format!("{}p", base * 9 / 16);
                if f.kit
                    .button(
                        ui,
                        f.at((i + 1) as f32 * 104., 237., 96., 31.),
                        Button::new(("aspect", i), &txt).selected(active),
                    )
                    .clicked()
                {
                    self.set(target);
                }
            }
        }
        if f.kit
            .button(
                ui,
                f.at(0., 237., 96., 31.),
                Button::new("project", "Project").selected(!selected && current == Some(self.project)),
            )
            .clicked()
        {
            self.set(self.project);
        }
        f.text(0., 281., 62., "Width", 13., c.secondary);
        f.text(182., 281., 62., "Height", 13., c.secondary);
        kit.input(
            ui,
            f.at(62., 280., 103., 30.),
            &mut self.width,
            TextField::new("width").focus(std::mem::take(&mut self.focus)),
        );
        kit.input(
            ui,
            f.at(244., 280., 103., 30.),
            &mut self.height,
            TextField::new("height").focus(std::mem::take(&mut self.focus)),
        );
        if kit
            .button(
                ui,
                f.at(365., 280., 132., 30.),
                Button::new("swap", "Swap dimensions").compact(),
            )
            .clicked()
        {
            std::mem::swap(&mut self.width, &mut self.height);
        }
        if let Some(size) = current {
            right(
                p,
                f.at(503., 280., 112., 30.),
                &sheet::ratio(size),
                14.,
                c.secondary,
            );
        }
        if !self.local {
            f.text(0., 331., 200., "FRAMES PER SECOND", 11., c.secondary);
            if let Ok(rate) = animation::Rate::from_code(self.rate) {
                let ratio = if rate.den == 1 {
                    rate.num.to_string()
                } else {
                    format!("{}/{}", rate.num, rate.den)
                };
                right(
                    p,
                    f.at(240., 331., 376., 28.),
                    &format!("{ratio} fps"),
                    13.,
                    c.teal,
                );
            }
            for (i, rate) in animation::RATES.into_iter().enumerate() {
                if kit
                    .button(
                        ui,
                        f.at((i as f32 * 56.5).round_ties_even(), 362., 51., 30.),
                        Button::new(("rate", rate), &display_rate(rate))
                            .selected(rate == self.rate)
                            .compact(),
                    )
                    .clicked()
                {
                    self.rate = rate
                }
            }
            f.text(
                0.,
                403.,
                613.,
                "Edit on the 60 Hz timeline. Rekala Studio samples it at the selected output rate.",
                13.,
                c.secondary,
            );
        }
        f.rule(height - 73.);
        if self.invalid && self.size().is_none() {
            f.text(
                0.,
                height - 51.,
                337.,
                "Use even dimensions between 2 and 8192 px.",
                13.,
                c.red,
            )
        }
        if kit
            .button(
                ui,
                f.at(349., height - 54., 90., 34.),
                Button::new("cancel", "Cancel").large(),
            )
            .clicked()
        {
            *close = true
        }
        let go = kit
            .button(
                ui,
                f.at(447., height - 54., 169., 34.),
                Button::new("apply", "Apply format").primary().large(),
            )
            .clicked()
            || ui.input(|i| i.key_pressed(Key::Enter));
        if go {
            self.invalid = self.size().is_none();
        }
        go && !self.invalid
    }
    pub(super) fn apply(&self, e: &mut Editor) -> Result<()> {
        let [w, h] = self
            .size()
            .context("Use even dimensions between 2 and 8192 px.")?;
        e.edit("Change format", |p, f, _| {
            if self.local {
                let inherit = w == p.width && h == p.height;
                let sc = p.source_mut(&f.source)?;
                sc.width = if inherit { 0 } else { w };
                sc.height = if inherit { 0 } else { h };
            } else {
                p.width = w;
                p.height = h;
                p.rate = self.rate;
            }
            Ok(())
        })
    }
}

pub(in crate::desktop) fn creation_options(p: &Project) -> sheet::List<[u32; 2]> {
    let mut options = vec![sheet::Choice::new(
        "Match project",
        format!(
            "{}   ·   Follows project settings",
            super::super::viewer::ratio_label(p.width, p.height)
        ),
        Icon::Fit,
        true,
        [0, 0],
    )];
    for (x, y, label) in SHAPES {
        options.push(sheet::Choice::new(
            label,
            format!("{x}:{y}"),
            if x > y {
                Icon::Landscape
            } else if x < y {
                Icon::Portrait
            } else {
                Icon::Square
            },
            false,
            scaled([x, y], 1080),
        ));
    }
    sheet::List::new("New scene", options)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_keep_even_short_edge() {
        assert_eq!(scaled([4, 5], 1080), [1080, 1350]);
        assert_eq!(scaled([9, 16], 2160), [2160, 3840]);
        for (x, y, _) in SHAPES {
            let [w, h] = scaled([x, y], 8192);
            assert!(w <= MAX && h <= MAX && w % 2 == 0 && h % 2 == 0);
            assert!((w * y).abs_diff(h * x) <= x.max(y));
        }
    }
}
