// SPDX-License-Identifier: MPL-2.0
use super::*;
use sheet::Form;

pub(super) fn create(
    ui: &mut Ui,
    kit: &Kit,
    name: &mut String,
    kind: &mut &'static str,
    gpu: &mut bool,
    close: &mut bool,
    was_open: bool,
) -> bool {
    let f = Form::new(
        ui,
        kit,
        vec2(620., 354.),
        "New script or Rekala Look",
        Icon::Script,
        close,
    );
    let c = f.c;
    f.tag(82., "File type");
    for (i, (mode, txt)) in [(true, "Rekala Look · WGSL"), (false, "Python")]
        .iter()
        .enumerate()
    {
        if f.kit
            .button(
                ui,
                f.at(124. + i as f32 * 225., 78., 223., 34.),
                Button::new(("type", mode), txt).selected(*mode == *gpu),
            )
            .clicked()
        {
            *gpu = *mode;
        }
    }
    f.tag(132., "Template");
    let types = if *gpu {
        &[
            ("2d", "2D object"),
            ("effect", "Effect"),
            ("transition", "Transition"),
            ("surface", "Material"),
            ("world", "Sky"),
        ][..]
    } else {
        &[
            ("2d", "2D object"),
            ("3d", "3D object"),
            ("effect", "Effect"),
            ("transition", "Transition"),
        ][..]
    };
    if !types.iter().any(|(id, _)| id == kind) {
        *kind = "2d";
    }
    let stride = 450. / types.len() as f32;
    for (i, &(id, title)) in types.iter().enumerate() {
        if kit
            .button(
                ui,
                f.at(124. + i as f32 * stride, 128., stride - 2., 34.),
                Button::new(("script", id), title)
                    .selected(*kind == id)
                    .text_size(metrics::BODY),
            )
            .clicked()
        {
            *kind = id;
        }
    }
    f.tag(183., "File name");
    kit.input(
        ui,
        f.at(124., 178., 448., 36.),
        name,
        TextField::new("script name").focus(!was_open),
    );
    let file = name.trim();
    let stem = if file.is_empty() { "…" } else { file };
    let path = if *gpu {
        format!("Assets/Looks/{stem}.rekalalook")
    } else {
        format!("Assets/Scripts/{stem}.py")
    };
    let valid = valid_name(file) && slug(file) == file;
    let invalid = !file.is_empty() && !valid;
    let msg = if invalid { "Use a valid file name." } else { &path };
    f.text(
        124.,
        218.,
        448.,
        msg,
        13.,
        if invalid { c.amber } else { c.secondary },
    );
    if measure(&f.p, msg, 13.) > 448. {
        region(ui, f.at(124., 218., 448., 26.), "source path", Sense::hover()).on_hover_text(msg);
    }
    f.text(
        0.,
        249.,
        572.,
        "Edit the file in a code editor, then choose Reload in Scripts.",
        14.,
        c.secondary,
    );
    f.rule(285.);
    if f.kit
        .button(ui, f.at(333., 302., 93., 34.), Button::new("cancel", "Cancel"))
        .clicked()
    {
        *close = true;
    }
    let accept = kit
        .button(
            ui,
            f.at(434., 302., 138., 34.),
            Button::new("create", "Create file")
                .primary()
                .enabled(valid)
                .large(),
        )
        .clicked();
    valid && (accept || was_open && ui.input(|i| i.key_pressed(Key::Enter)))
}

/// Store byte offsets once. Only visible lines receive a text layout. Copy
/// always uses the original UTF-8 source including line endings and tabs.
pub(in crate::desktop) struct Code {
    text: String,
    starts: Vec<usize>,
    copied: bool,
}
impl Code {
    pub(in crate::desktop) fn read(text: String) -> Self {
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
        Self {
            text,
            starts,
            copied: false,
        }
    }
    fn line(&self, index: usize) -> &str {
        let Some(&start) = self.starts.get(index) else {
            return "";
        };
        let end = self.starts.get(index + 1).copied().unwrap_or(self.text.len());
        self.text
            .get(start..end)
            .unwrap_or_default()
            .trim_end_matches(['\r', '\n'])
    }
}
pub(super) fn source(ui: &mut Ui, kit: &Kit, path: &Path, doc: &mut Code, close: &mut bool) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("Source");
    let screen = ui.ctx().content_rect().size();
    let w = (screen.x - 76.).clamp(520., 1016.);
    let h = (screen.y - 80.).clamp(356., 754.);
    let f = Form::new(ui, kit, vec2(w, h), "Source code", Icon::Script, close);
    let c = f.c;
    let content = w - 48.;
    f.text(0., 67., content - 100., name, 14., c.ink);
    f.text(content - 74., 67., 74., "Read only", 13., c.secondary);
    if measure(&f.p, name, 14.) > content - 100. {
        region(ui, f.at(0., 67., content - 100., 26.), "source", Sense::hover()).on_hover_text(name);
    }
    let r = f.at(0., 102., content, h - 184.);
    fill(&f.p, r, c.field);
    border(&f.p, r, c.line);
    let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink(9.)));
    sub.spacing_mut().item_spacing = Vec2::ZERO;
    let gutter = (doc.starts.len().to_string().len() as f32 * 9. + 16.).max(42.);
    rekala_ui::scroll_body(("code", name))
        .scroll([true, true])
        .show_rows(&mut sub, 21., doc.starts.len(), |ui, rows| {
            for n in rows {
                ui.horizontal(|ui| {
                    let line = doc.line(n);
                    let (r, _) = ui.allocate_exact_size(vec2(gutter, 21.), Sense::hover());
                    label(ui.painter(), r, &(n + 1).to_string(), 12., c.secondary);
                    ui.add(
                        egui::Label::new(egui::RichText::new(line).monospace().size(14.).color(c.ink))
                            .selectable(true)
                            .extend(),
                    );
                });
            }
        });
    f.rule(h - 68.);
    if kit
        .button(
            ui,
            f.at(0., h - 51., 126., 34.),
            Button::new("copy", if doc.copied { "Copied" } else { "Copy code" })
                .icon(if doc.copied { Icon::Check } else { Icon::Copy })
                .hint("Copy the complete source"),
        )
        .clicked()
    {
        ui.ctx().copy_text(doc.text.clone());
        doc.copied = true;
    }
    if f.kit
        .button(
            ui,
            f.at(132., h - 51., 100., 34.),
            Button::new("copy-path", "Copy path"),
        )
        .clicked()
    {
        ui.ctx().copy_text(rekala_studio::project_io::display_path(path));
    }
    if f.kit
        .button(
            ui,
            f.at(content - 90., h - 51., 90., 34.),
            Button::new("close", "Close"),
        )
        .clicked()
    {
        *close = true;
    }
    f.kit
        .button(
            ui,
            f.at(content - 226., h - 51., 130., 34.),
            Button::new("external", "Open in editor").selected(true),
        )
        .clicked()
}
pub(super) enum Recovery {
    None,
    Restore,
    KeepSaved,
}
pub(super) fn recover(ui: &mut Ui, app: &App, close: &mut bool) -> Recovery {
    let conflict = app.recovery.conflict();
    let title = if conflict {
        "The saved project has changed"
    } else {
        "Restore unsaved edits?"
    };
    let kit = &app.kit;
    let f = Form::new(ui, kit, vec2(584., 271.), title, Icon::Undo, close);
    let c = f.c;
    f.text(0., 68., 536., &app.e.project.title, 16., c.ink);
    let lines = if conflict {
        [
            "These edits are from another version of this project.",
            "You can undo the recovery before saving.",
        ]
    } else {
        [
            "Rekala Studio found edits from an earlier session. Restore them for review",
            "or open the saved project and keep a backup of those edits.",
        ]
    };
    for (i, line) in lines.iter().enumerate() {
        f.text(0., 100. + i as f32 * 21., 536., line, 14., c.secondary);
    }
    if let Some(path) = app.recovery.path() {
        let caption = pretty_path(path);
        f.text(0., 158., 536., &caption, 13., c.secondary);
        region(ui, f.at(0., 158., 536., 26.), "recover path", Sense::hover()).on_hover_text(caption);
    }
    f.rule(202.);
    if f.kit
        .button(
            ui,
            f.at(0., 219., 166., 34.),
            Button::new("saved", "Open saved version"),
        )
        .clicked()
    {
        return Recovery::KeepSaved;
    }
    if f.kit
        .button(ui, f.at(254., 219., 90., 34.), Button::new("cancel", "Cancel"))
        .clicked()
    {
        *close = true;
    }
    if kit
        .button(
            ui,
            f.at(352., 219., 184., 34.),
            Button::new(
                "recover",
                if conflict {
                    "Review recovered version"
                } else {
                    "Restore edits"
                },
            )
            .primary()
            .large(),
        )
        .clicked()
    {
        return Recovery::Restore;
    }
    Recovery::None
}
