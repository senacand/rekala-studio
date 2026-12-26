// SPDX-License-Identifier: MPL-2.0
//! Resolve the active editor surface, then route layer controls, pages and
//! property rows. Panel borrows one project snapshot for the entire draw.
use super::clips::MixRows;
use rekala_studio::viewport::inspector::{PropertyGroup as Group, channel, is_joint, is_shape};
mod header;
mod pages;
mod rows;
mod sections;
use super::*;
mod asset;
mod composite;
mod grade;
mod materials;
mod pins;
mod project;
pub(super) mod rig;
mod scrub;
pub(super) mod surfaces;
mod typography;
#[derive(Default)]
pub(super) struct Fields {
    pub asset: Option<(String, String, String)>,
    pub project: Option<(String, String)>,
    pub tab: InspectorPage,
    pub focus_text: bool,
    format_switches: bool,
    inline_text: String,
    scroll_fx: bool,
    disclosures: DisclosureState<Group>,
    edit: Option<(String, String, bool)>,
    scrub: Option<scrub::Scrub>,
    start_value: f64,
    camera_channels: [String; 2],
    pub reveal: Option<(String, String)>,
    scroll: Option<String>,
    pub object: String,
    pub slot: String,
    users: surfaces::Usage,
    grade: grade::Panel,
    bones: rig::RigPanel,
    shapes: rig::RigPanel,
}

struct Panel<'a> {
    doc: &'a Project,
    source: &'a Source,
    layer: &'a Layer,
    now: i32,
    fx: Vec<&'a Layer>,
    accepts_fx: bool,
    mix: MixRows,
}

impl<'a> Panel<'a> {
    fn new(doc: &'a Project, source: &'a Source, layer: &'a Layer, now: i32) -> Self {
        Self {
            doc,
            source,
            layer,
            now,
            fx: source.effect_stack(&layer.id, now),
            accepts_fx: layer.receives_fx() && !source.is_set,
            mix: MixRows::new(doc, source, layer),
        }
    }
}
/// Match the original inspector's rhythm. Dense panels need narrower rows
/// on a short display, while a few controls can use the available space.
fn row_stride(room: f32, count: usize) -> f32 {
    let rows = count.max(1) as f32;
    let step = (room / rows)
        .floor()
        .clamp(27., if room < 340. { 29. } else { 32. });
    if rows * step > room && room > 390. {
        30.
    } else {
        step
    }
}
pub(super) fn swatch_keys(layer: &Layer, name: &str) -> Option<[String; 3]> {
    let (prefix, parts) = if let Some(a) = name.strip_suffix("red") {
        (a, ["red", "green", "blue"])
    } else if let Some(a) = name.strip_suffix('R') {
        (a, ["R", "G", "B"])
    } else if let Some(a) = name.strip_suffix('r')
        && a.ends_with(['_', '.'])
    {
        (a, ["r", "g", "b"])
    } else {
        return None;
    };
    let keys = parts.map(|ch| format!("{prefix}{ch}"));
    keys.iter()
        .all(|key| {
            layer.prop(key).is_some_and(|p| {
                p.min <= 0.
                    && p.max >= 1.
                    && !matches!(p.kind.as_str(), "toggle" | "integer" | "choice" | "text")
            })
        })
        .then_some(keys)
}

impl App {
    pub(super) fn arrange_menu(&mut self, origin: Pos2) {
        let camera = self.e.current().is_some_and(Layer::camera_rect);
        let mut entries = vec![];
        for (icon, title, cmd) in [
            (Icon::Fit, "Fit to canvas", "fit"),
            (Icon::Canvas, "Fill canvas", "fill"),
            (Icon::Aim, "Center", "center"),
            (Icon::Rotate, "Reset rotation", "level"),
            (Icon::Move, "Flip horizontally", "flipX"),
            (Icon::Move, "Flip vertically", "flipY"),
            (Icon::Reset, "Reset crop", "uncrop"),
        ] {
            if camera && cmd == "flipY" && self.e.current().is_some_and(|l| l.prop(cmd).is_none()) {
                continue;
            }
            entries.push(Entry::new(icon, title, Action::Arrange(cmd)));
        }
        self.show_menu("Arrange", origin, entries)
    }
    pub(super) fn inspector(&mut self, ui: &mut Ui, r: Rect) {
        let doc = self.e.project.clone();
        let Some(sc) = doc.source(&self.e.focus.source) else {
            return;
        };
        let c = self.kit.colors;
        let pp = ui.painter().clone();
        let p = &pp;
        fill(p, r, c.panel);
        vline(p, r, r.left() + 0.5, c.line);
        let header = area(r, 1., 0., r.width() - 1., 42.);
        fill(p, header, c.bar);
        fill(
            p,
            area(header, 0., header.height() - 1., header.width(), 1.),
            c.line,
        );
        if let Some((source, object, id)) = &self.fields.asset {
            if *source == self.e.focus.source
                && object == self.e.focus.primary()
                && self.fields.reveal.is_none()
                && matches!(self.browser.tab, Tab::Assets | Tab::Scripts)
                && let Some(a) = doc.asset(id)
            {
                self.asset_panel(ui, r, a);
                return;
            }
            self.fields.asset = None;
        }
        if let Some((source, object)) = &self.fields.project {
            if *source == self.e.focus.source
                && object == self.e.focus.primary()
                && self.fields.reveal.is_none()
            {
                self.project_panel(ui, r);
                return;
            }
            self.fields.project = None;
        }
        if let Some((key, cut)) = self.active_join() {
            self.inspect_join(ui, r, key, cut);
            return;
        }
        let Some(l) = sc.layer(self.e.focus.primary()) else {
            self.project_panel(ui, r);
            return;
        };
        let h = r.width();

        let panel = Panel::new(&doc, sc, l, self.e.focus.time);
        self.select_inspected_layer(l);
        self.layer_header(ui, r, &panel);
        if self.posing(l) {
            self.pose_panel(ui, area(r, 16., 49., h - 32., r.height() - 54.), l);
            return;
        }
        let inner = area(r, 16., 50., h - 32., r.height() - 55.);

        let mut y = self.layer_controls(ui, inner, &panel);
        let w = inner.width();
        y += self.inspector_pages(ui, area(inner, 0., y, w, inner.height() - y), l);
        if !self.tracking.source.is_empty()
            && (self.fields.tab != InspectorPage::Tracking || self.tracking.source != l.id)
        {
            self.stop_tracking();
        }
        if l.beat_effect() {
            self.beat_header(ui, area(inner, 0., y, w, 26.), sc, l);
            y += 31.;
        }
        // The camera switch and clear mode are shared by both tabs.
        // Keep them reachable while scrolling long output or lens controls.
        let pin_shared = l.kind == "camera" && inner.height() - y >= 156.;
        if pin_shared {
            for k in ["enabled", "backgroundMode"] {
                if l.prop(k).is_some() {
                    self.property_row(ui, area(inner, 0., y, w, 26.), l, k, false);
                    if self.fields.scroll.as_deref() == Some(k) {
                        self.fields.scroll = None;
                    }
                    y += 31.;
                }
            }
        }
        let viewport = area(inner, 0., y, w, (inner.height() - y).max(0.));
        if l.effect() && s(&l.meta, "effectType") == "colorGrade" {
            self.color_grade(ui, viewport, l);
            return;
        }
        if l.kind == "model" && matches!(self.fields.tab, InspectorPage::Bones | InspectorPage::Shapes) {
            self.rig_panel(ui, viewport, l, &doc);
            return;
        }
        // Keep a real scroll thumb visible in the outside gutter. It must not
        // cover the key buttons when it expands under the pointer.
        let mut gutter = viewport;
        gutter.max.x = r.right() - 2.;
        let tab = self.fields.tab;
        ScrollPanel::new(("inspector fields", &l.id, tab), gutter)
            .gutter(w)
            .align_header()
            .show(ui, |ui| {
                self.inspector_body(ui, &panel, viewport, pin_shared, tab);
            });
    }
    fn tint_field(&mut self, ui: &mut Ui, r: Rect, l: &Layer, keys: [&str; 3], title: &str) {
        self.color_button(ui, area(r, r.width() - 38., 5., 35., 18.), l, keys, title);
    }
    fn color_button(&mut self, ui: &mut Ui, box_: Rect, l: &Layer, keys: [&str; 3], title: &str) {
        let [red, green, blue] =
            keys.map(|k| (l.f(k, self.e.focus.time, 0.).clamp(0., 1.) * 255.).round() as u8);
        let response = click(ui, box_, ("tint", &l.id, keys, box_.width().round() as i32))
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(format!("Choose color · #{red:02X}{green:02X}{blue:02X}"));
        fill(ui.painter(), box_, Color::from_rgb(red, green, blue));
        border(
            ui.painter(),
            box_,
            if response.hovered() {
                self.kit.colors.teal
            } else {
                self.kit.colors.secondary
            },
        );
        if response.clicked()
            && !l.locked
            && keys
                .iter()
                .all(|k| l.prop(k).is_some_and(|prop| !prop.track.locked))
        {
            self.e.focus.playing = false;
            self.dialogs
                .push(Dialog::Palette(Box::new(dialogs::palette::PaletteEdit::new(
                    &self.e, l, keys, title,
                ))));
        }
    }
    fn property_in_view(&mut self, ui: &mut Ui, r: Rect, l: &Layer, k: &str) {
        self.reveal_property_row(ui, r, l, k, ui.clip_rect());
    }
}
