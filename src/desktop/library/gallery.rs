// SPDX-License-Identifier: MPL-2.0
//! The preset shelf is a view of editable project operations. Dropping a
//! preset supplies an explicit destination instead of using the selection.
use super::*;
use rekala_studio::audio::{self, edges};
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(super) enum Shelf {
    #[default]
    Effects,
    Cuts,
    Audio,
    Packs,
    Motion,
}
/// All preset tabs share the same sample rectangle, caption and gutters.
/// Fit four complete rows at 960 px and trade sample height for an extra
/// row on smaller displays. The sample itself always keeps its aspect ratio.
pub(super) struct Grid {
    pub cols: usize,
    pub w: f32,
    pub h: f32,
}
impl Grid {
    pub fn new(ui: &Ui) -> Self {
        let width = ui.available_width() + 10.;
        let cols = (width / 117.).floor().max(2.) as usize;
        let w = (width - 15.) / cols as f32;
        let natural = ((w - 6.) * 9. / 16.).min(91.);
        let available = ui.clip_rect().height() + 3.;
        let slots = (available / (natural * 0.86 + 31.)).floor().max(2.);
        let h = (natural + 31.).min((available / slots).floor()).max(61.);
        Self { cols, w, h }
    }
}
pub(super) fn crop_picture(p: &Painter, r: Rect, tex: egui::TextureId, aspect: f32) {
    let factor = r.aspect_ratio() / aspect;
    let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(factor.min(1.), (1. / factor).min(1.)));
    p.image(tex, r, uv, Color::WHITE);
}
pub(super) fn caption(p: &Painter, c: Palette, r: Rect, title: &str, hot: bool) {
    center(
        p,
        area(r, 4., r.height() - 24., r.width() - 8., 22.),
        &ellipsis(p, title, 12., r.width() - 8.),
        12.,
        if hot { c.teal } else { c.ink },
    );
}
impl Shelf {
    pub(super) fn catalog(self) -> (&'static str, &'static str) {
        match self {
            Self::Effects => ("effects", "fx"),
            Self::Cuts => ("transitions", "join"),
            Self::Motion => ("motion", "motion"),
            Self::Packs => ("packs", "pack"),
            Self::Audio => ("audio", "audio"),
        }
    }
}
impl Browser {
    pub(in crate::desktop) fn browse_transitions(&mut self) {
        self.change_shelf(Shelf::Cuts)
    }
    pub(in crate::desktop) fn browse_audio(&mut self) {
        self.change_shelf(Shelf::Audio)
    }
    pub(in crate::desktop) fn browse_effects(&mut self) {
        self.change_shelf(Shelf::Effects)
    }
    pub(super) fn change_shelf(&mut self, section: Shelf) {
        self.section = section;
        self.collection = "";
        self.category.clear();
        self.query.clear();
    }
}
impl App {
    pub(super) fn filter_button(&mut self, ui: &Ui, r: Rect, text: bool) {
        let value = &self.browser.category;
        let label = if value.is_empty() { "All" } else { value.as_str() };
        let caption = ellipsis(ui.painter(), label, 12., r.width() - 34.);
        if !self
            .kit
            .button(
                ui,
                r,
                Button::new("preset-category", &caption)
                    .icon(if text { Icon::Down } else { Icon::Layers })
                    .hint("Filter by category")
                    .text_size(if text { metrics::COMPACT } else { metrics::BODY }),
            )
            .clicked()
        {
            return;
        }
        let table = if text {
            "styles"
        } else {
            self.browser.section.catalog().0
        };
        let mut options = BTreeSet::<String>::new();
        for row in self.e.lib.all(table) {
            let key = s(row, if table == "motion" { "group" } else { "category" });
            if !key.is_empty() {
                options.insert(key.into());
            }
        }
        if text {
            options.insert("Saved".into());
        }
        if table == "effects"
            && self
                .e
                .project
                .assets
                .iter()
                .any(|a| s(a, "scriptType") == "effect")
        {
            options.insert("Project".into());
        }
        let mut items = vec![Entry::new(
            if value.is_empty() {
                Icon::Check
            } else {
                Icon::Layers
            },
            "All",
            Action::Category(String::new()),
        )];
        for k in options {
            items.push(Entry::new(
                if value == &k { Icon::Check } else { Icon::Blank },
                &k,
                Action::Category(k.clone()),
            ));
        }
        self.show_menu(
            if text { "Text styles" } else { "Filter presets" },
            r.left_bottom(),
            items,
        )
    }
    pub(super) fn filter_shelf(&mut self, ui: &Ui, search: &mut Rect, text: bool) {
        let offset = (search.width() * 0.45).min(124.).round();
        self.filter_button(ui, area(*search, 0., 0., offset - 4., 28.), text);
        search.min.x += offset;
    }
    pub(super) fn shelf_header(&mut self, ui: &Ui, top: Rect, search: &mut Rect) -> f32 {
        let c = self.kit.colors;
        let top = area(top, -4., -3., top.width() + 5., 28.);
        *search = area(*search, -2., -5., search.width() + 4., 28.);
        let mut x = 0.;
        for (shelf, title, weight) in [
            (Shelf::Effects, "Effects", 0.246),
            (Shelf::Cuts, "Transitions", 0.333),
            (Shelf::Audio, "Audio", 0.207),
            (Shelf::Packs, "Packs", 0.214),
        ] {
            let width = top.width() * weight;
            let r = area(top, x, 0., width - 4., 28.);
            let hit = click(ui, r, ("preset group", title)).on_hover_cursor(CursorIcon::PointingHand);
            let active = self.browser.section == shelf;
            if hit.hovered() || active {
                fill(ui.painter(), r, if active { c.active } else { c.hover });
            }
            let short = if shelf == Shelf::Cuts && top.width() < 218. {
                "Cuts"
            } else {
                title
            };
            let size = if top.width() < 234. { 11. } else { 12. };
            center(ui.painter(), r, short, size, if active { c.teal } else { c.ink });
            if hit
                .on_hover_text(if shelf == Shelf::Audio {
                    "Audio transitions"
                } else {
                    title
                })
                .clicked()
            {
                self.browser.change_shelf(shelf);
            }
            x += width;
        }
        let dest = search.translate(vec2(0., 34.));
        let dest = area(dest, 0., 0., dest.width(), 26.);
        let audio = self.browser.section == Shelf::Audio;
        match self.browser.section {
            Shelf::Audio | Shelf::Cuts => {
                let ticks = if audio {
                    self.browser.fade_ticks
                } else {
                    self.browser.transition_ticks
                };
                let b = area(*search, 0., 0., 89., 28.);
                if self
                    .kit
                    .button(
                        ui,
                        b,
                        Button::new(
                            "transition-length",
                            &format!("{} s", value_str(f64::from(ticks) / 60.)),
                        )
                        .icon(Icon::Clock)
                        .hint("Default transition length"),
                    )
                    .clicked()
                {
                    self.dialogs
                        .push(Dialog::Name(Naming::FadeLength(audio), format!("{ticks}f")));
                }
                search.min.x += 94.;
                if let Some(sc) = self.e.active() {
                    let edge = if audio {
                        self.current_sound_edge()
                    } else {
                        self.active_join()
                            .filter(|(h, _)| !h.is_sound())
                            .map(|(_, t)| t)
                            .or_else(|| {
                                let (a, b) = cut_targets(sc, &self.e.focus).ok()?;
                                if [&a, &b]
                                    .into_iter()
                                    .any(|id| !id.is_empty() && !sc.layer(id).is_some_and(Layer::canvas))
                                {
                                    return None;
                                }
                                Some(Cut {
                                    outgoing: a,
                                    incoming: b,
                                    ..Default::default()
                                })
                            })
                    };
                    let name = edge.as_ref().map_or_else(
                        || {
                            if audio {
                                "Drag to an audio edge"
                            } else {
                                "Drag to a cut"
                            }
                            .to_string()
                        },
                        |t| edges::name(sc, t),
                    );
                    let title = ellipsis(ui.painter(), &name, 12., dest.width() - 38.);
                    let icon = if audio { Icon::Volume } else { Icon::Transition };
                    let hit = self.kit.button(
                        ui,
                        dest,
                        Button::new("effect-target", &title)
                            .icon(icon)
                            .hint("Pick a target clip or drop onto the timeline"),
                    );
                    if hit.clicked() {
                        let rows = sc
                            .layers
                            .iter()
                            .filter(|l| {
                                if audio {
                                    edges::audible(&self.e.project, l)
                                } else {
                                    l.canvas() && !l.locked
                                }
                            })
                            .map(|l| Entry::new(symbol(l), &l.name, Action::Select(l.id.clone())))
                            .collect();
                        self.show_menu("Choose a clip", dest.left_bottom(), rows);
                    }
                }
            }
            Shelf::Effects => {
                self.filter_shelf(ui, search, false);
                if let Some(sc) = self.e.active() {
                    let owner = self
                        .e
                        .current()
                        .and_then(|l| {
                            if l.effect() {
                                sc.layer(sc.effect_owner(l, self.e.focus.time))
                            } else {
                                Some(l)
                            }
                        })
                        .filter(|l| l.receives_fx())
                        .or_else(|| sc.output());
                    let text = owner.map_or_else(
                        || "No effect target".into(),
                        |l| format!("{}   {}", if l.locked { "Locked" } else { "Apply to" }, l.name),
                    );
                    if self
                        .kit
                        .button(
                            ui,
                            dest,
                            Button::new(
                                "effect-choice",
                                &ellipsis(ui.painter(), &text, 12., dest.width() - 31.),
                            )
                            .icon(Icon::Sparkles)
                            .hint("Select an effect target. Drag to override."),
                        )
                        .clicked()
                    {
                        let rows = sc
                            .layers
                            .iter()
                            .filter(|l| l.receives_fx() && !l.locked)
                            .map(|l| Entry::new(symbol(l), &l.name, Action::Select(l.id.clone())))
                            .collect();
                        self.show_menu("Select an effect target", dest.left_bottom(), rows);
                    }
                }
            }
            Shelf::Motion => {
                self.filter_shelf(ui, search, false);
                if self
                    .kit
                    .button(
                        ui,
                        dest,
                        Button::new("back-motion", "Motion presets")
                            .icon(Icon::Back)
                            .hint("Back to effects")
                            .selected(true),
                    )
                    .clicked()
                {
                    self.browser.browse_effects();
                }
            }
            Shelf::Packs => self.collection_header(ui, search, dest),
        }
        32.
    }
    pub(super) fn sound_cards(&mut self, ui: &mut Ui, query: &str) {
        let c = self.kit.colors;
        let target = self.current_sound_edge();
        let pair = target
            .as_ref()
            .is_some_and(|cut| !cut.incoming.is_empty() && !cut.outgoing.is_empty());
        let cols = (ui.available_width() / 108.).floor().clamp(2., 6.) as usize;
        let width = (ui.available_width() - 4.) / cols as f32;
        let height = (width * 0.55).clamp(54., 94.) + 30.;
        let rows = audio::CURVES
            .iter()
            .filter(|(id, name)| format!("{id} {name}").to_lowercase().contains(query))
            .collect::<Vec<_>>();
        if rows.is_empty() {
            ui.colored_label(c.secondary, "No matching curves");
        }
        for cards in rows.chunks(cols) {
            let (r, _) = ui.allocate_exact_size(vec2(cols as f32 * width, height), Sense::hover());
            if !ui.is_rect_visible(r) {
                continue;
            }
            for (i, &&(id, title)) in cards.iter().enumerate() {
                let rect = area(r, i as f32 * width + 2., 0., width - 5., height - 6.);
                let hit = region(ui, rect, ("audio curve", id), Sense::click_and_drag())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let action = Action::SoundCurve(id);
                hit.dnd_set_drag_payload(DropItem {
                    action: action.clone(),
                    name: title.into(),
                });
                let p = ui.painter();
                fill(p, rect, if hit.hovered() { c.active } else { c.control });
                let img = area(rect, 0., 0., rect.width(), rect.height() - 24.);
                fill(p, img, c.field);
                let area_graph = img.shrink(8.);
                for incoming in [false, true] {
                    let points = (0..=36)
                        .map(|j| {
                            let t = j as f32 / 36.;
                            let x = if incoming { t } else { 1. - t };
                            let y = if id == "dip" {
                                audio::rise("smooth", 2. * x - 1.)
                            } else {
                                audio::rise(id, x)
                            };
                            pos2(
                                area_graph.left() + t * area_graph.width(),
                                area_graph.bottom() - y * area_graph.height(),
                            )
                        })
                        .collect::<Vec<_>>();
                    p.add(egui::Shape::line(
                        points,
                        Stroke::new(2., if incoming { c.teal } else { c.violet }),
                    ));
                }
                let label = area(rect, 0., img.height(), img.width(), 24.);
                center(p, label, &ellipsis(p, title, 12., img.width() - 4.), 12., c.ink);
                if hit.hovered() {
                    border(p, rect, c.edge);
                }
                if hit.clicked() {
                    self.action(action)
                }
                hit.on_hover_text(if id == "dip" && !pair {
                    "Drop between two sounds"
                } else {
                    "Drag to a clip with sound. Alt drops a one-sided fade."
                });
            }
        }
    }
}
