// SPDX-License-Identifier: MPL-2.0
//! Native editors keep IME, selection, clipboard, keyboard repeat and word
//! movement in egui. Callers choose geometry and own the draft / commit policy.
use super::*;
use crate::metrics as m;

pub fn line_editor(value: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(value).font(font(m::BODY))
}
pub fn caption_editor(value: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::multiline(value)
        .char_limit(16_384)
        .font(font(16.))
}
pub fn text_box(
    ui: &mut Ui,
    r: Rect,
    key: impl egui::AsIdSalt,
    value: &mut String,
    placeholder: &str,
) -> Response {
    let id = ui.make_persistent_id(key);
    ui.place(
        r,
        line_editor(value)
            .id(id)
            .desired_width(r.width())
            .hint_text(egui::RichText::new(placeholder).color(ui.visuals().text_color()))
            .margin(egui::Margin::symmetric(7, 5)),
    )
}

/// A scrubber opens this editor after a click. Select the draft once per
/// editing session so typing replaces the value. Later clicks place the caret.
pub fn inline_number(
    ui: &mut Ui,
    r: Rect,
    key: impl egui::AsIdSalt,
    draft: &mut String,
    first: bool,
) -> Response {
    let editor = text_box(ui, r, key, draft, "");
    if first {
        editor.request_focus();
        select_all(ui, editor.id, draft);
    }
    editor
}

/// Text input in a measured panel. Placement leaves the parent's layout
/// cursor alone. Commit and cancel belong to the caller.
#[derive(Clone, Copy)]
#[must_use]
pub struct TextField<'a> {
    key: egui::IdSalt,
    hint: &'a str,
    kind: FieldKind,
    focus: bool,
    replace_on_focus: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FieldKind {
    Value,
    Search(SearchLayout),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchLayout {
    Panel,
    Form,
    Picker,
    Menu { back: bool },
    Finder,
}

impl<'a> TextField<'a> {
    pub fn new(key: impl egui::AsIdSalt) -> Self {
        Self {
            key: egui::IdSalt::new(key),
            hint: "",
            kind: FieldKind::Value,
            focus: false,
            replace_on_focus: false,
        }
    }
    pub fn search(key: impl egui::AsIdSalt, hint: &'a str, layout: SearchLayout) -> Self {
        Self {
            kind: FieldKind::Search(layout),
            hint,
            ..Self::new(key)
        }
    }
    /// Numeric or timecode drafts typically replace the whole previous value.
    /// A second click and pointer drags must still support normal text editing.
    pub fn replace_on_focus(mut self, enabled: bool) -> Self {
        self.replace_on_focus = enabled;
        self
    }
    /// True for the first draw or an explicit keyboard focus request.
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }
}

pub struct FieldResponse {
    pub editor: Response,
    pub back: bool,
}

impl TextField<'_> {
    fn geometry(self, r: Rect) -> (Rect, f32) {
        use SearchLayout::*;
        let w = r.width();
        match self.kind {
            FieldKind::Search(Panel) => (area(r, 29., 6., w - 34., r.height() - 10.), m::BODY),
            FieldKind::Search(Picker) => (area(r, 36., 9., w - 42., 25.), 15.),
            FieldKind::Search(Menu { .. }) => (area(r, 37., 5., w - 72., 20.), m::ACTION),
            FieldKind::Search(Finder) => (area(r, 36., 7., w - 72., 24.), 15.),
            FieldKind::Value | FieldKind::Search(Form) => {
                let left = if self.kind == FieldKind::Value { 10. } else { 34. };
                (
                    area(r, left, ((r.height() - 21.) * 0.5).round(), w - left - 10., 23.),
                    m::ACTION,
                )
            }
        }
    }
}

impl Kit {
    pub fn input(&self, ui: &mut Ui, r: Rect, value: &mut String, field: TextField<'_>) -> FieldResponse {
        use FieldKind::*;
        use SearchLayout::*;
        let p = ui.painter().clone();
        let c = self.colors;
        let kind = field.kind;
        fill(&p, r, c.field);
        if kind != Search(Panel) {
            hline(&p, r, r.bottom() - 1., c.weak);
        }
        let (bounds, size) = field.geometry(r);
        let mut back = false;
        let mut focus = field.focus;
        if let Search(layout) = kind {
            if layout == (Menu { back: true }) {
                back = self
                    .button(
                        ui,
                        area(r, 0., 0., 31., r.height()),
                        Button::new(("field-back", field.key), "")
                            .icon(Icon::Back)
                            .hint("Back"),
                    )
                    .clicked();
            } else {
                let (dx, sz) = match layout {
                    Panel => (15., m::ICON),
                    Form => (16., m::ICON),
                    Picker => (18., m::LARGE_ICON),
                    Menu { .. } => (14., m::ICON),
                    Finder => (19., m::LARGE_ICON),
                };
                self.icon(&p, r.left_center() + vec2(dx, 0.), Icon::Search, sz, c.secondary);
                let left = area(r, 0., 0., (bounds.left() - r.left()).max(0.), r.height());
                if region(ui, left, ("search-focus", field.key), Sense::click())
                    .on_hover_cursor(CursorIcon::Text)
                    .clicked()
                {
                    focus = true;
                }
            }
        }
        let id = ui.make_persistent_id(("text-entry", field.key));
        let mut edit = line_editor(value)
            .id(id)
            .desired_width(bounds.width())
            .font(font(size))
            .frame(egui::Frame::NONE);
        if kind != Search(Panel) {
            edit = edit.return_key(None)
        }
        if kind != Search(Picker) {
            edit = edit.margin(egui::Margin::ZERO);
        }
        if matches!(kind, Search(Form | Picker)) {
            edit = edit.hint_text(
                egui::RichText::new(field.hint)
                    .color(c.secondary)
                    .font(font(size)),
            );
        }
        let mut editor = ui.place(bounds, edit);
        if focus || (field.replace_on_focus && editor.gained_focus()) {
            editor.request_focus();
            if matches!(kind, Value | Search(Form)) {
                select_all(ui, id, value);
            }
        }
        let focused = editor.has_focus();
        if kind == Search(Panel) {
            if value.is_empty() && !focused {
                label(
                    &p,
                    area(r, 29., 0., bounds.width(), r.height()),
                    field.hint,
                    size,
                    c.secondary,
                );
            }
            fill(
                &p,
                area(r, 0., r.height() - 1., r.width(), 1.),
                if focused { c.edge } else { c.weak },
            );
        } else if matches!(kind, Search(Menu { .. } | Finder)) {
            if value.is_empty() {
                let hint = area(bounds, 1., -1., bounds.width() - 2., bounds.height());
                label(
                    &p,
                    hint,
                    &ellipsis(&p, field.hint, size, hint.width()),
                    size,
                    c.secondary,
                );
            }
            if kind == Search(Finder) || !value.is_empty() {
                focus_ring(&p, r, c, 2.);
            }
            if !value.is_empty()
                && self
                    .button(
                        ui,
                        area(r, r.width() - 28., 0., 28., r.height()),
                        Button::icon_only(("field-clear", field.key), Icon::Close, "Clear search"),
                    )
                    .clicked()
            {
                value.clear();
                editor.mark_changed();
                editor.request_focus();
            }
        } else if focused {
            focus_ring(&p, r, c, if kind == Search(Picker) { 2. } else { 3. });
        }
        FieldResponse { editor, back }
    }
}

// Text indices are character offsets. A byte count would select past the end
// of a Japanese or Indonesian project name containing multi-byte characters.
fn select_all(ui: &Ui, id: egui::Id, value: &str) {
    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
        use egui::text::{CCursor, CCursorRange};
        state.cursor.set_char_range(Some(CCursorRange::two(
            CCursor::new(0),
            CCursor::new(value.chars().count()),
        )));
        state.store(ui.ctx(), id);
    }
}
