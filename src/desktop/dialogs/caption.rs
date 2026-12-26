// SPDX-License-Identifier: MPL-2.0
//! Text in an open form is a draft. Syllable boundaries use the same
//! zero-width marker as the lyric renderer, text animator and subtitle exporter.
use super::*;
use egui::text::{CCursor, CCursorRange};

fn insert_break(text: &mut String, selection: Option<CCursorRange>) -> usize {
    let range = selection.map(|v| v.as_sorted_char_range());
    let start = range.as_ref().map_or(text.chars().count(), |v| v.start.0);
    let end = range.as_ref().map_or(start, |v| v.end.0);
    let byte = |n: usize| text.char_indices().nth(n).map_or(text.len(), |(at, _)| at);
    text.replace_range(byte(start)..byte(end), "\u{200b}");
    start + 1
}
pub(super) fn panel(ui: &mut Ui, kit: &Kit, value: &mut String, first: bool, close: &mut bool) -> bool {
    let r = ui.allocate_exact_size(vec2(628., 314.), Sense::hover()).0;
    let p = ui.painter().clone();
    let c = kit.colors;
    let at = |x, y, w, h| area(r, x, y, w, h);
    fill(&p, r, c.panel);
    label(&p, at(22., 17., 392., 26.), "Edit text", 17., c.ink);
    let count = value.chars().count();
    label(
        &p,
        at(487., 17., 86., 26.),
        &format!("{count} / 16384"),
        12.,
        c.secondary,
    );
    if kit
        .button(
            ui,
            at(572., 14., 36., 30.),
            Button::icon_only("close", Icon::Close, "Cancel editing · Esc"),
        )
        .clicked()
    {
        *close = true
    }
    let apply = !first && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Enter));
    let cut = ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Space));
    let field = at(22., 59., 584., 174.);
    fill(&p, field, c.base);
    let clip = at(32., 66., 564., 161.);
    let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(clip));
    sub.set_clip_rect(clip);
    let id = ui.make_persistent_id("caption draft");
    mv_studio_ui::scroll_body("scroll caption").show(&mut sub, |ui| {
        let text = caption_editor(value)
            .id(id)
            .desired_rows(8)
            .desired_width(555.)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .font(font(15.));
        let response = ui.add(text);
        if first || !response.has_focus() {
            response.request_focus();
        }
    });
    let modifier = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
    label(
        &p,
        at(22., 236., 584., 26.),
        &format!("Enter for a new line     {modifier} + Enter to apply"),
        12.,
        c.secondary,
    );
    let clear = kit
        .button(
            ui,
            at(22., 266., 108., 33.),
            Button::new("clear", "Clear").large(),
        )
        .clicked();
    let split = kit
        .button(
            ui,
            at(142., 266., 181., 33.),
            Button::new("syllable", "Syllable break")
                .icon(Icon::Music)
                .hint(&format!("Split a word for timing · {modifier} + Space"))
                .enabled(count < 16384),
        )
        .clicked();
    if clear || ((cut || split) && count < 16384) {
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        let pos = if clear {
            value.clear();
            0
        } else {
            insert_break(value, state.cursor.char_range())
        };
        state
            .cursor
            .set_char_range(Some(CCursorRange::one(CCursor::new(pos))));
        state.store(ui.ctx(), id);
        ui.memory_mut(|m| m.request_focus(id));
    }
    if kit
        .button(
            ui,
            at(362., 266., 110., 33.),
            Button::new("cancel", "Cancel").large(),
        )
        .clicked()
    {
        *close = true
    }
    kit.button(
        ui,
        at(482., 266., 124., 33.),
        Button::new("apply", "Apply")
            .icon(Icon::Check)
            .hint("Keep the new text")
            .primary(),
    )
    .clicked()
        || apply
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing_mark_replaces_selected_unicode() {
        let mut v = "日光😀A".to_owned();
        let range = CCursorRange::two(CCursor::new(3), CCursor::new(1));
        let pos = insert_break(&mut v, Some(range));
        assert_eq!(pos, 2);
        assert_eq!(v, "日\u{200b}A");
    }
}
