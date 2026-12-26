// SPDX-License-Identifier: MPL-2.0
//! Texture selection is identical on the asset and the instance. Returning
//! to the parent value is different from selecting the imported map.
use super::*;

#[derive(Hash, Debug)]
pub(super) enum Destination<'a> {
    Asset(&'a str),
    Slot(&'a Target),
}
impl Destination<'_> {
    fn set(&self, field: &str, value: Value) -> Action {
        let patch = json!({"textures":{(field):value}});
        match self {
            Self::Asset(id) => Op::Shared((*id).into(), patch),
            Self::Slot(t) => Op::Local((*t).clone(), patch),
        }
        .action()
    }
}
fn map_name<'a>(doc: &'a Project, id: &'a str) -> &'a str {
    match id {
        "source" => "From model",
        "white" => "White",
        "black" => "Black",
        "flatNormal" => "Flat normal",
        "transparent" => "Transparent",
        _ => doc.asset(id).map_or("Missing image", |v| s(v, "name")),
    }
}

pub(super) fn prompt(ui: &mut Ui, c: Color, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font(12.)).color(c)).wrap());
}
pub(super) fn left_caption(ui: &Ui, r: Rect, text: &str, c: Color) {
    label(
        ui.painter(),
        r,
        &ellipsis(ui.painter(), text, 12., r.width() - 3.),
        12.,
        c,
    );
}
pub(super) fn head(ui: &mut Ui, c: &Palette, title: &str, note: &str) -> Rect {
    ui.add_space(4.);
    let r = full_row(ui, 27.);
    line(ui.painter(), r.left_top(), r.right_top(), c.line);
    label(ui.painter(), r.translate(vec2(0., 1.)), title, 13., c.ink);
    if !note.is_empty() {
        ui.painter().text(
            r.right_center() + vec2(-1., 0.),
            Align2::RIGHT_CENTER,
            note,
            font(12.),
            c.secondary,
        );
    }
    r
}
pub(super) fn item_help(label: &str, id: &str, desc: &str) -> String {
    if desc.is_empty() {
        format!("{label} · {id}")
    } else {
        format!("{label} · {id}\n{desc}")
    }
}
pub(super) fn narrow(r: Rect, n: f32) -> Rect {
    area(r, 0., 0., r.width() - n, r.height())
}
pub(super) fn tail(r: Rect, n: f32) -> Rect {
    area(r, r.width() - n, 0., n, r.height())
}
pub(super) fn drop_action(
    ui: &Ui,
    r: Rect,
    c: Color,
    accept: impl FnOnce(&Action) -> Option<Action>,
) -> Option<Action> {
    if !ui.rect_contains_pointer(r) {
        return None;
    }
    let payload = egui::DragAndDrop::payload::<DropItem>(ui.ctx())?;
    let dst = accept(&payload.action)?;
    border(ui.painter(), r, c);
    if ui.input(|i| i.pointer.any_released()) {
        egui::DragAndDrop::clear_payload(ui.ctx());
        return Some(dst);
    }
    None
}

impl App {
    pub(super) fn texture_input(
        &mut self,
        ui: &mut Ui,
        dst: &Destination<'_>,
        map: &TextureInput,
        current: &str,
        changed: bool,
    ) {
        let c = self.kit.colors;
        let doc = self.e.project.clone();
        let name = map_name(&doc, current);
        let row = full_row(ui, 27.);
        let (cap, entry) = field_columns(narrow(row, 26.), 0.438);
        let hint = item_help(&map.label, &map.id, &map.description);
        left_caption(ui, cap, &map.label, if changed { c.teal } else { c.secondary });
        region(ui, cap, ("texture label", &map.id), Sense::hover()).on_hover_text(&hint);
        let tip = format!("{name}\n{hint}\nDrop an image here to replace it.");
        let pick = self.kit.dropdown(
            ui,
            entry,
            Dropdown::new(("texture", dst, &map.id), name)
                .hint(&tip)
                .leading_space(20.),
        );
        let sample = area(entry, 5., 5., 17., 17.);
        if ui.is_rect_visible(sample) {
            let p = ui.painter();
            match current {
                "source" => self.kit.icon(p, sample.center(), Icon::World, 15., c.secondary),
                "white" => fill(p, sample, Color::WHITE),
                "black" => fill(p, sample, Color::BLACK),
                "flatNormal" => fill(p, sample, rgb(0x8080ff)),
                "transparent" => border(p, sample, c.secondary),
                _ => {
                    if let Some(tex) = self.tiles.media(&self.e, current, 0) {
                        picture(p, fit_inside(sample, tex.aspect_ratio()), tex.id());
                    } else {
                        self.kit.icon(p, sample.center(), Icon::Picture, 14., c.secondary)
                    }
                }
            }
        }
        let reset = match dst {
            Destination::Asset(_) => "Use shader default",
            Destination::Slot(_) => "Use material texture",
        };
        if pick.clicked() {
            let mut items = vec![Entry::new(Icon::Reset, reset, dst.set(&map.id, Value::Null))];
            for id in ["source", "white", "black", "flatNormal", "transparent"] {
                items.push(Entry::new(
                    if current == id { Icon::Check } else { Icon::Blank },
                    map_name(&doc, id),
                    dst.set(&map.id, json!(id)),
                ));
            }
            for image in doc.assets.iter().filter(|v| s(v, "kind") == "image") {
                let id = s(image, "id");
                items.push(
                    Entry::new(
                        if current == id { Icon::Check } else { Icon::Picture },
                        s(image, "name"),
                        dst.set(&map.id, json!(id)),
                    )
                    .help(s(image, "path")),
                );
            }
            items.push(
                Entry::new(Icon::Import, "Import images…", Action::Import)
                    .help("Add images to Assets, then choose one from this list"),
            );
            self.show_menu(&map.label, entry.left_bottom(), items);
        }
        if let Some(action) = drop_action(ui, row, c.teal, |op| {
            if let Action::Asset(id, AssetAction::Place) = op
                && doc.asset(id).is_some_and(|a| s(a, "kind") == "image")
            {
                Some(dst.set(&map.id, json!(id)))
            } else {
                None
            }
        }) {
            self.action(action)
        }
        if changed
            && self
                .kit
                .button(
                    ui,
                    tail(row, 24.),
                    Button::icon_only(("reset-map", &map.id), Icon::Reset, reset),
                )
                .clicked()
        {
            self.action(dst.set(&map.id, Value::Null));
        }
    }
}
