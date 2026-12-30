// SPDX-License-Identifier: MPL-2.0
//! Row-based settings dialogs. Layout, scroll extent and centering all
//! derive from the same rows. A row's key belongs to the caller.
use super::*;
use crate::form::{FOOTER, HEADER};
use crate::metrics as m;

const TOP: f32 = HEADER + 8.;
const GAP: f32 = 7.;
const CONTROL: f32 = 30.;
const NOTE: f32 = 30.;

/// A labeled or full-width control, or a section heading without a control.
#[derive(Clone, Copy)]
pub struct Setting<'a, T> {
    title: &'a str,
    control: Option<T>,
    note: Option<&'a str>,
    width: f32,
}

impl<'a, T> Setting<'a, T> {
    pub const fn section(title: &'a str) -> Self {
        Self {
            title,
            control: None,
            note: None,
            width: 0.,
        }
    }
    pub const fn new(control: T, title: &'a str) -> Self {
        Self {
            title,
            control: Some(control),
            note: None,
            // Three 96-point choices and two 2-point gaps. Keep all rows aligned.
            width: 292.,
        }
    }
    /// Description on a separate line below this setting.
    #[must_use]
    pub const fn note(mut self, note: &'a str) -> Self {
        self.note = Some(note);
        self
    }
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    fn height(&self, first: bool) -> f32 {
        if self.control.is_none() {
            if first { 43. } else { 48. }
        } else {
            CONTROL + GAP + if self.note.is_some() { NOTE } else { 0. }
        }
    }
}

/// A scrollable form with a fixed header and room for Form::footer.
/// Its controls operate on the caller's draft, never on application state.
pub struct SettingsPage<'a, T, const N: usize> {
    title: &'a str,
    icon: Icon,
    rows: [Setting<'a, T>; N],
}
impl<'a, T: Copy, const N: usize> SettingsPage<'a, T, N> {
    pub const fn new(title: &'a str, icon: Icon, rows: [Setting<'a, T>; N]) -> Self {
        Self { title, icon, rows }
    }
    fn content_height(&self) -> f32 {
        self.rows
            .iter()
            .enumerate()
            .map(|(i, r)| r.height(i == 0))
            .sum::<f32>()
    }
    pub fn height_in(&self, available: f32) -> f32 {
        let content = self.content_height().max(CONTROL);
        (TOP + content + FOOTER).min((available - 32.).max(TOP + CONTROL + FOOTER))
    }
    pub fn show<'k>(
        &self,
        ui: &mut Ui,
        kit: &'k Kit,
        close: &mut bool,
        mut draw: impl FnMut(&mut Ui, Rect, T),
    ) -> Form<'k> {
        let window = ui.ctx().content_rect();
        let width = (window.width() - 32.).clamp(380., 636.);
        let h = self.height_in(window.height());
        let form = Form::new(ui, kit, vec2(width, h), self.title, self.icon, close);
        let body = form.at(0., TOP, width - 2. * m::FORM_INSET, h - TOP - FOOTER);
        // Leave room for a floating scroll thumb in the right-hand margin.
        let panel = ScrollPanel::new(
            "settings-body",
            Rect::from_min_max(body.min, body.max + vec2(14., 0.)),
        )
        .gutter(body.width())
        .gap(0.);
        panel.show(ui, |ui| {
            for (i, row) in self.rows.iter().enumerate() {
                let first = i == 0;
                // Keep the last control's focus ring clear of the footer rule.
                let height = row.height(first);
                let r = full_row(ui, height);
                let p = ui.painter();
                let Some(control) = row.control else {
                    if !first {
                        hline(p, r, r.top() + 2., form.c.line);
                    }
                    label(
                        p,
                        area(r, 0., if first { 10. } else { 16. }, r.width(), 26.),
                        row.title,
                        11.,
                        form.c.secondary,
                    );
                    continue;
                };
                let value = if row.title.is_empty() {
                    area(r, 0., 0., r.width(), CONTROL)
                } else {
                    let w = row.width.clamp(0., r.width() * 0.70);
                    let title = area(r, 0., 2., r.width() - w - m::GROUP_GAP, 26.);
                    caption(ui, ("title", i), title, row.title, m::ACTION, form.c.ink);
                    area(r, r.width() - w, 0., w, CONTROL)
                };
                draw(ui, value, control);
                if let Some(note) = row.note {
                    caption(
                        ui,
                        ("note", i),
                        area(r, 0., CONTROL, r.width(), 26.),
                        note,
                        m::COMPACT,
                        form.c.secondary,
                    );
                }
            }
        });
        form
    }
}

fn caption(ui: &Ui, key: (&str, usize), r: Rect, text: &str, size: f32, color: Color) {
    let p = ui.painter();
    let title = typography::fit_caption(p, text, size, r.width());
    label(p, r, &title, size, color);
    if title != text {
        // Hover only. No focus target or widget state to preserve.
        region(ui, r, key, Sense::hover()).on_hover_text(text);
    }
}
