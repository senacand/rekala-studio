// SPDX-License-Identifier: MPL-2.0
//! The small native dialogs share a grid. Keep field positions unchanged if
//! the hint wraps, and keep the "fit" operation separate from applying a value.
use super::*;
pub(in crate::desktop) fn seconds(ticks: i32) -> String {
    format!("{:.4}", f64::from(ticks) / 60.)
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}
pub(super) enum Choice {
    NoChange,
    Cancel,
    Discard(Pending),
    Accept,
}
impl Dialog {
    pub(super) fn prompt_height(&self) -> Option<f32> {
        match self {
            Self::Name(Naming::Caption, _) => None,
            Self::Name(..) | Self::Jump(..) | Self::Marker(..) => Some(276.),
            Self::First(..) | Self::Source(..) | Self::Append(..) | Self::LayerTime(_, _, _, _, None) => {
                Some(324.)
            }
            Self::LayerTime(_, _, _, _, Some(_)) | Self::Music(..) | Self::Short(..) => Some(372.),
            Self::Duration(_) => Some(320.),
            Self::BeatKeys(..)
            | Self::ResetProperty(..)
            | Self::Overwrite(..)
            | Self::RemoveLibrary(..)
            | Self::RemoveFile(_)
            | Self::RemovePins(_)
            | Self::RemoveStyle(_)
            | Self::ReplacePack(..) => Some(228.),
            Self::ReplaceFile(..) => Some(362.),
            Self::CollectVideos | Self::Confirm(_) => Some(228.),
            _ => None,
        }
    }
}
mod labels;
use labels::{Labels, labels};
pub(super) fn draw(ui: &mut Ui, d: &mut Dialog, app: &mut App, h: f32, was_open: bool) -> Choice {
    let Some(Labels {
        title,
        detail,
        caption,
        ok,
    }) = labels(ui.painter(), d, app)
    else {
        return Choice::NoChange;
    };
    let frame = ui.ctx().cumulative_frame_nr();
    let id = ui.make_persistent_id("last prompt frame");
    let mut focus = !was_open
        || ui.data_mut(|memory| {
            let previous = memory.get_temp::<u64>(id);
            memory.insert_temp(id, frame);
            previous.is_none_or(|n| n.saturating_add(1) < frame)
        });
    let kit = &app.kit;
    let c = kit.colors;
    let r = ui.allocate_exact_size(vec2(532., h), Sense::hover()).0;
    let pp = ui.painter().clone();
    let p = &pp;
    let at = |x, y, w, h| area(r, x, y, w, h);
    label(
        p,
        at(24., 16., 444., 26.),
        &ellipsis(p, &title, 19., 442.),
        19.,
        c.ink,
    );
    if kit
        .button(
            ui,
            at(474., 15., 40., 28.),
            Button::icon_only("close", Icon::Close, "Close · Esc"),
        )
        .clicked()
    {
        return Choice::Cancel;
    }
    let mut job = egui::text::LayoutJob::simple(detail, font(14.), c.secondary, 484.);
    job.wrap.max_rows = 3;
    for section in &mut job.sections {
        section.format.line_height = Some(18.5);
    }
    p.galley(r.min + vec2(24., 56.), p.layout_job(job), c.secondary);
    let input = |ui: &mut Ui, id: &str, y, caption: &str, value: &mut String, focus: &mut bool| {
        label(p, at(24., y + 5., 114., 26.), caption, 14., c.secondary);
        kit.input(
            ui,
            at(145., y, 363., 36.),
            value,
            TextField::new(("prompt-input", id))
                .replace_on_focus(!matches!(id, "name" | "text"))
                .focus(std::mem::take(focus)),
        );
    };
    let mut allow_enter = was_open;
    let mut error = None;
    let mut validation = String::new();
    match d {
        Dialog::LayerTime(_, _, start, length, offset) => {
            input(ui, "start", 121., caption, start, &mut focus);
            input(ui, "length", 169., "Duration", length, &mut false);
            if let Some(v) = offset {
                input(ui, "source-in", 217., "Source in", v, &mut false);
                if v.trim().parse::<i32>().map_or(true, |n| n < 0) {
                    error = Some("Source in starts at zero.");
                }
            }
            if start.trim().parse::<i32>().is_err() || length.trim().parse::<i32>().map_or(true, |n| n <= 0) {
                error = Some("Use whole frames and a positive duration.");
            }
        }
        Dialog::Music(form) => {
            ui.add_enabled_ui(!form.running(), |ui| {
                input(ui, "quiet", 121., caption, &mut form.quiet, &mut focus);
                input(ui, "loud", 169., "Loud value", &mut form.loud, &mut false);
                input(
                    ui,
                    "spacing",
                    217.,
                    "Spacing (ticks)",
                    &mut form.spacing,
                    &mut false,
                );
            });
            if form.running() {
                allow_enter = false;
                error = Some("Reading the music guide…")
            } else if let Err(e) = form.request(&app.e) {
                validation.push_str(&e.to_string());
                error = Some(validation.as_str());
            }
        }
        Dialog::Short(id, name, at, len) => {
            input(ui, "name", 121., caption, name, &mut focus);
            input(ui, "start", 169., "Start", at, &mut false);
            input(ui, "length", 217., "Duration (s)", len, &mut false);
            if !valid_name(name) {
                error = Some("Enter a name.")
            } else if let (Ok(a), Ok(span), Some(sc)) =
                (start(at), parse_duration(len), app.e.project.source(id))
            {
                if a.saturating_add(span) > sc.ticks {
                    error = Some("Choose a range within the source Scene.")
                }
            } else {
                error = Some("Enter a start time and positive duration.");
            }
        }
        Dialog::First(name, len) => {
            input(ui, "name", 121., caption, name, &mut focus);
            input(ui, "length", 169., "Duration", len, &mut false);
            if !valid_name(name) {
                error = Some("Enter a name.")
            } else if !len.trim().eq_ignore_ascii_case("auto") && parse_duration(len).is_err() {
                error = Some("Enter Auto or a positive duration in seconds or frames.");
            }
        }
        Dialog::Source(_, name, len, _) | Dialog::Append(name, len) => {
            input(ui, "name", 121., caption, name, &mut focus);
            input(ui, "length", 169., "Duration (s)", len, &mut false);
            if !valid_name(name) {
                error = Some("Enter a name.")
            } else if parse_duration(len).is_err() {
                error = Some("Enter a positive duration in seconds or frames.")
            }
        }
        Dialog::Duration(length) => {
            let fits = app.e.project.duration_targets();
            let fit = fits.get(app.e.focus.source.as_str());
            let note = fit.map_or_else(
                || "No end yet. Trim a layer or add a keyframe.".to_string(),
                |(n, why)| format!("{} s    ·    {n}f    /    {why}", seconds(*n)),
            );

            if kit
                .button(
                    ui,
                    at(24., 170., 142., 32.),
                    Button::new("fit", "Fit to content")
                        .icon(Icon::Fit)
                        .hint("Fill in the duration. Choose Apply to confirm.")
                        .flat()
                        .enabled(fit.is_some()),
                )
                .clicked()
                && let Some((n, _)) = fit
            {
                *length = seconds(*n);
                focus = true;
            }
            label(
                p,
                at(180., 170., 328., 32.),
                &ellipsis(p, &note, 13., 328.),
                13.,
                c.secondary,
            );
            input(ui, "length", 121., caption, length, &mut focus);
            if parse_duration(length).is_err() {
                error = Some("Enter a positive duration in seconds or frames.")
            }
        }
        Dialog::Name(_, name) => input(ui, "name", 121., caption, name, &mut focus),
        Dialog::Marker(_, text) => {
            input(ui, "text", 121., caption, text, &mut focus);
            if text.chars().count() > 512 {
                error = Some("Use up to 512 characters.");
            }
        }
        Dialog::Jump(value, first) => input(ui, "value", 121., caption, value, first),
        Dialog::ReplaceFile(ticket, review) => {
            allow_enter = false;
            let visual = matches!(review.kind.as_str(), "image" | "video");
            let room = if visual { 268. } else { 398. };
            for (row, title, info) in [(105., "Original", &review.old), (166., "New file", &review.new)] {
                label(p, at(24., row, 86., 26.), title, 13., c.secondary);
                let area = at(109., row, room, 26.);
                label(p, area, &ellipsis(p, &info.file, 14., area.width()), 14., c.ink);
                let audio = match info.streams {
                    0 => "No audio".into(),
                    1 => "1 track".into(),
                    n => format!("{n} tracks"),
                };
                let specs = match review.kind.as_str() {
                    "video" => format!(
                        "{} × {}  ·  {:.2} fps  ·  {}  ·  {audio}",
                        info.width,
                        info.height,
                        info.fps,
                        timecode(info.frames)
                    ),
                    "audio" => format!("{}  ·  {audio}", timecode(info.frames)),
                    "image" => format!("{} × {}", info.width, info.height),
                    _ => info.file.rsplit('.').next().unwrap_or("File").to_uppercase(),
                };
                label(
                    p,
                    at(109., row + 23., room, 23.),
                    &ellipsis(p, &specs, 12., room),
                    12.,
                    c.secondary,
                );
                region(ui, at(109., row, room, 46.), title, Sense::hover())
                    .on_hover_text(format!("{}\n{specs}", info.file));
            }
            if visual {
                let preview = at(389., 137., 119., 76.);
                center(p, at(389., 107., 119., 26.), "New file", 12., c.secondary);
                fill(p, preview, c.base);
                if let Some(texture) = app.tiles.replacement(ticket, review) {
                    picture(p, fit_inside(preview, texture.aspect_ratio()), texture.id());
                } else {
                    kit.icon(p, preview.center(), Icon::Clips, 20., c.weak);
                }
            }
            let warning = match review.kind.as_str() {
                "video" if review.new.frames < review.old.frames => {
                    "Shorter video. The last frame holds if a clip runs past the end."
                }
                "audio" if review.new.frames < review.old.frames => {
                    "Shorter audio. Clips will be silent past the end of this file."
                }
                "script" if review.new.file.to_ascii_lowercase().ends_with(".py") => {
                    "Python stays off until you review and approve the new code in Scripts."
                }
                "model" => "The replacement must support the existing rig and animation.",
                _ => "",
            };
            if !warning.is_empty() {
                label(p, at(24., 231., 484., 24.), warning, 13., c.amber);
            }
            if review.missing_streams > 0 {
                let warning = if review.missing_streams == 1 {
                    "One clip will be silent because its audio track is missing.".into()
                } else {
                    format!(
                        "{} clips will be silent because their audio tracks are missing.",
                        review.missing_streams
                    )
                };
                label(p, at(24., 256., 484., 24.), &warning, 13., c.amber);
            }
        }
        Dialog::Confirm(next) => {
            allow_enter = false;
            if kit
                .button(
                    ui,
                    at(24., h - 56., 142., 34.),
                    Button::new("discard", "Don’t save").hint("Discard these changes"),
                )
                .clicked()
            {
                return Choice::Discard(next.clone());
            }
        }
        _ => allow_enter = false,
    }
    if let Some(message) = error {
        label(p, at(24., h - 102., 484., 30.), message, 13., c.amber);
    }
    if kit
        .button(ui, at(237., h - 56., 96., 34.), Button::new("cancel", "Cancel"))
        .clicked()
    {
        return Choice::Cancel;
    }

    if kit
        .button(
            ui,
            at(340., h - 56., 168., 34.),
            Button::new("confirm", ok).primary().enabled(error.is_none()),
        )
        .clicked()
        || allow_enter && error.is_none() && ui.input(|i| i.key_pressed(Key::Enter))
    {
        Choice::Accept
    } else {
        Choice::NoChange
    }
}

pub(super) fn start(v: &str) -> Result<i32> {
    let value = v.trim();
    if !value.is_empty() && value.trim_end_matches(['f', 's']).parse::<f64>().ok() == Some(0.) {
        return Ok(0);
    }
    parse_duration(value)
}
pub(in crate::desktop) fn placements(e: &Editor, sid: &str) -> Option<sheet::List<Action>> {
    let sc = e.project.source(sid)?;
    if sc.is_set {
        return None;
    }
    let placements = e.project.scene_placements(sid);
    if placements.is_empty() {
        return None;
    }
    let active = e.focus.location();
    let mut rows = vec![
        sheet::Choice::new(
            "Open on its own",
            "Full scene    /    Own audio",
            Icon::Layers,
            active == sc.id,
            Action::OpenSource(sid.into()),
        )
        .category("Source"),
    ];
    for link in placements {
        let view = link.scope;
        rows.push(
            sheet::Choice::new(
                link.parents,
                format!(
                    "{} – {}    •    Parent audio",
                    timecode(view.first),
                    timecode(view.last)
                ),
                Icon::Clips,
                active == view.path,
                Action::OpenPlacement(view.path),
            )
            .category("In"),
        );
    }
    Some(
        sheet::List::new("Open Scene", rows)
            .columns(57., 178.)
            .search_hint("Find a timeline or time")
            .heading(format!("Open {}", sc.name)),
    )
}
#[cfg(test)]
mod tests {
    #[test]
    fn seconds_are_exact_to_one_tick() {
        for ticks in [1, 5, 12, 59, 60, 149, 600, 61_101, 1_296_000] {
            assert_eq!(super::parse_duration(&super::seconds(ticks)).ok(), Some(ticks));
        }
    }
}
