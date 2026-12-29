// SPDX-License-Identifier: MPL-2.0
//! The host resolves one asset and dispatches the intent after drawing.
//! The view receives no App, selection, document or file-system handles.
use super::*;
use crate::desktop::library::Placement;
use rekala_studio::extensions::scripted;
use serde_json::Value;

impl App {
    pub(super) fn asset_panel(&mut self, ui: &mut Ui, r: Rect, asset: &Value) {
        let kind = s(asset, "kind");
        let title = if kind == "material" {
            "Material"
        } else {
            "Asset details"
        };
        label(
            ui.painter(),
            area(r, 16., 0., r.width() - 116., 42.),
            title,
            16.,
            self.kit.colors.ink,
        );
        let back = Button::new("back-asset", "Selection")
            .icon(Icon::Back)
            .hint("Return to selection")
            .flat()
            .compact();
        if self
            .kit
            .button(ui, area(r, r.width() - 98., 6., 87., 28.), back)
            .clicked()
        {
            self.fields.asset = None;
            self.browser.selected.clear();
            return;
        }
        if kind == "material" {
            self.shared_material(ui, r, asset, &self.e.project.clone());
            return;
        }

        let details = self.asset_details(asset);
        let body = area(r, 1., 42., r.width() - 1., (r.height() - 42.).max(1.));
        if let Some(cmd) = details.show(ui, &self.kit, body) {
            self.action(cmd);
        }
    }

    fn asset_details<'a>(&mut self, asset: &'a Value) -> Details<'a> {
        let id = s(asset, "id");
        let kind = s(asset, "kind");
        let (_, note) = self.asset_info(asset);
        let placement = Placement::for_editor(asset, &self.e);
        let code = if !scripts::has_source(asset) {
            None
        } else if scripted(asset) {
            Some(Code::Python {
                allowed: self.e.project.grants.allowed(&self.e.root, asset),
            })
        } else {
            Some(Code::Editable)
        };
        let preview = matches!(kind, "image" | "model" | "video" | "font").then(|| Preview {
            font: kind == "font",
            texture: self
                .tiles
                .media(&self.e, id, 0)
                .map(|t| (t.id(), t.aspect_ratio())),
        });
        Details {
            id,
            name: s(asset, "name"),
            path: media::links::file_label(asset),
            linked: media::links::external(asset),
            state: self.watcher.state(id),
            note,
            used: self.e.project.uses(id),
            placement,
            code,
            preview,
            video: (kind == "video").then(|| video_details(asset)),
        }
    }
}

struct Details<'a> {
    id: &'a str,
    name: &'a str,
    path: &'a str,
    linked: bool,
    state: media::MediaState,
    note: String,
    used: usize,
    placement: Placement,
    code: Option<Code>,
    preview: Option<Preview>,
    video: Option<String>,
}

impl Details<'_> {
    fn show(self, ui: &mut Ui, kit: &Kit, body: Rect) -> Option<Action> {
        ScrollPanel::new(("asset details", self.id), body).show(ui, |ui| {
            let c = kit.colors;
            let y = if self.code.is_some() { 184. } else { 156. };
            let controls_y = y + if self.video.is_some() { 35. } else { 0. };
            let footer = controls_y + 80. + if self.video.is_some() { 33. } else { 0. };
            let height = if self.preview.is_some() {
                (body.height() - footer - 16.).clamp(88., 185.)
            } else {
                0.
            };
            let frame = full_row(ui, footer + height + 12.);
            let w = (body.width() - 31.).max(0.);
            let line = |top, h| area(frame, 15., top, w, h);
            let tag = |key: &str, top, text: &str, size, ink| {
                let r = line(top, 26.);
                let caption = if key == "path" {
                    path_ellipsis(ui.painter(), text, size, w)
                } else {
                    ellipsis(ui.painter(), text, size, w)
                };
                label(ui.painter(), r, &caption, size, ink);
                region(ui, r, ("asset description", key), Sense::hover()).on_hover_text(text);
            };
            tag("name", 9., self.name, 16., c.ink);
            tag(
                "details",
                37.,
                &self.note,
                13.,
                if self.state == media::MediaState::Ready {
                    c.secondary
                } else {
                    c.teal
                },
            );
            tag("path", 66., self.path, 12., c.secondary);
            if let Some(info) = self.video.as_deref() {
                tag("video", controls_y + 80., info, 12., c.secondary);
            }
            if let Some(preview) = self.preview {
                preview.draw(ui.painter(), c, line(footer, height));
            }

            let place = buttons(ui, kit, line(105., 34.), self.placement);
            let code = self.code.and_then(|code| code.show(ui, kit, line(148., 28.)));
            let link = if self.video.is_some() {
                video_actions(ui, kit, line(y, 28.), self.linked, self.state)
            } else {
                None
            };
            let file = files(
                ui,
                kit,
                line(controls_y, 28.),
                self.used,
                self.state,
                self.video.is_some(),
            );
            place.or_else(|| {
                code.or(link)
                    .or(file)
                    .map(|command| Action::Asset(self.id.into(), command))
            })
        })
    }
}

fn buttons(ui: &Ui, kit: &Kit, r: Rect, placement: Placement) -> Option<Action> {
    let first = placement.primary;
    let button = Button::new("asset-primary", first.title)
        .icon(first.icon)
        .primary()
        .enabled(placement.enabled);
    if let Some(second) = placement.secondary {
        let other = Button::new("asset-secondary", second.title)
            .icon(second.icon)
            .enabled(placement.enabled);
        kit.button_row(ui, r, 6., [(button, first.action), (other, second.action)])
    } else {
        kit.button(ui, r, button).clicked().then_some(first.action)
    }
}

enum Code {
    Editable,
    Python { allowed: bool },
}
impl Code {
    fn show(self, ui: &Ui, kit: &Kit, r: Rect) -> Option<AssetAction> {
        let read = Button::new("view-code", "Open code")
            .icon(Icon::Script)
            .hint("Read the code without running it");
        let edit = match self {
            Self::Editable => (
                Button::new("edit-code", "Edit code")
                    .icon(Icon::Edit)
                    .hint("Open in an external editor"),
                AssetAction::EditCode,
            ),
            Self::Python { allowed } => (
                Button::new("permissions", if allowed { "Disable…" } else { "Enable…" })
                    .hint("Review Python permissions"),
                AssetAction::Permissions,
            ),
        };
        kit.button_row(ui, r, 6., [(read, AssetAction::ViewCode), edit])
    }
}

fn video_actions(ui: &Ui, kit: &Kit, r: Rect, linked: bool, state: media::MediaState) -> Option<AssetAction> {
    let relink = Button::new("relink", "Relink…")
        .icon(Icon::Link)
        .hint("Find the original video or choose a replacement");
    if state == media::MediaState::Changed {
        return kit
            .button(
                ui,
                r,
                Button::new("review-video", "Review replacement…")
                    .icon(Icon::Refresh)
                    .primary(),
            )
            .clicked()
            .then_some(AssetAction::Reload);
    }
    if linked && state == media::MediaState::Ready {
        let collect = Button::new("collect", "Collect")
            .icon(Icon::Copy)
            .hint("Copy this video into the project folder");
        kit.button_row(
            ui,
            r,
            6.,
            [(relink, AssetAction::Relink), (collect, AssetAction::Collect)],
        )
    } else {
        let button = if state == media::MediaState::Offline {
            relink.primary()
        } else {
            Button::new("relink-video", "Relink or replace video…").icon(Icon::Link)
        };
        kit.button(ui, r, button).clicked().then_some(AssetAction::Relink)
    }
}

fn files(
    ui: &Ui,
    kit: &Kit,
    r: Rect,
    used: usize,
    state: media::MediaState,
    is_video: bool,
) -> Option<AssetAction> {
    let show = Button::new("show-file", "Show file")
        .icon(Icon::Open)
        .enabled(state != media::MediaState::Offline)
        .hint("Show in file manager");
    let (reload, action) =
        if state == media::MediaState::Changed || (!is_video && state == media::MediaState::Offline) {
            (
                Button::new("relink", "Relink…")
                    .icon(Icon::Link)
                    .hint("Choose another file"),
                AssetAction::Relink,
            )
        } else {
            (
                Button::new("reload", "Reload")
                    .icon(Icon::Refresh)
                    .enabled(state != media::MediaState::Offline)
                    .hint("Reload from disk"),
                AssetAction::Reload,
            )
        };
    let file = kit.button_row(ui, r, 6., [(show, AssetAction::Reveal), (reload, action)]);
    let mut row = ToolRow::new(r.translate(vec2(0., 39.)));
    let count = row.take((r.width() - 6.) * 0.5, 6.);
    label(
        ui.painter(),
        count,
        &format!("{used} in project"),
        13.,
        kit.colors.secondary,
    );
    let remove = Button::new("remove", "Remove")
        .icon(Icon::Trash)
        .enabled(used == 0)
        .hint(if used == 0 {
            "Keep the file on disk"
        } else {
            "Remove instances first"
        });
    if kit.button(ui, row.take(row.remaining(), 0.), remove).clicked() {
        Some(AssetAction::Remove)
    } else {
        file
    }
}

struct Preview {
    font: bool,
    texture: Option<(egui::TextureId, f32)>,
}
impl Preview {
    fn draw(&self, p: &Painter, c: Palette, r: Rect) {
        fill(p, r, c.base);
        if let Some((texture, aspect)) = self.texture {
            let dst = fit_inside(r.shrink(6.), aspect);
            if self.font {
                p.image(texture, dst, rect(0., 0., 1., 1.), c.ink);
            } else {
                picture(p, dst, texture);
            }
        } else if self.font {
            center(p, r, "Aa", 35., c.secondary);
        } else {
            center(p, r, "Preview", 12., c.secondary);
        }
    }
}

fn video_details(a: &Value) -> String {
    let rate = format!("{:.3}", n(a, "sourceFps", 0.));
    format!(
        "{}   /   {} fps   /   {}{}",
        s(a, "videoCodec"),
        rate.trim_end_matches('0').trim_end_matches('.'),
        if b(a, "hasSound") || b(a, "hasAudio") || !arr(a, "streams").is_empty() {
            "Audio"
        } else {
            "Silent"
        },
        if b(a, "hasAlpha") { "    Alpha" } else { "" }
    )
}
