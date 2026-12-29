// SPDX-License-Identifier: MPL-2.0
use super::*;
use serde_json::Value;
use tiles::Input;
mod collections;
mod files;
mod gallery;
mod header;
mod placement;
mod presets;
use gallery::Shelf;
pub(super) use placement::Placement;
pub(super) mod tree;
use tree::{Edit, Row};

/// Folder and media rows share their bounds, so expanding a folder doesn't
/// leave a half row between the scroll area and the project status.
const ROW_HEIGHT: f32 = 47.;
struct ShelfRow {
    outer: Rect,
    item: Rect,
    more: Rect,
}
impl ShelfRow {
    fn allocate(ui: &mut Ui, depth: usize) -> (Self, Response) {
        let (slot, res) = ui.allocate_exact_size(
            vec2((ui.available_width() - 5.).max(1.), ROW_HEIGHT),
            Sense::click_and_drag(),
        );
        let outer = area(slot, 0., 0., slot.width(), ROW_HEIGHT - 2.);
        let indent = (depth as f32 * 14.).min((slot.width() - 169.).max(20.));
        let item = area(outer, indent, 0., outer.width() - indent, outer.height());
        let more = area(outer, outer.width() - 32., 7., 30., 30.);
        (Self { outer, item, more }, res)
    }
    fn paint(&self, p: &Painter, c: Palette, active: bool, mark: bool, hot: bool) {
        if active || hot {
            fill(
                p,
                self.outer,
                if active {
                    if hot {
                        c.active.lerp_to_gamma(c.edge, 0.13)
                    } else {
                        c.active
                    }
                } else {
                    c.raised
                },
            );
        }
        if mark {
            fill(p, area(self.outer, 0., 0., 3., self.outer.height()), c.edge);
        }
        if self.item.left() > self.outer.left() {
            fill(p, area(self.item, -4., -1., 1., ROW_HEIGHT), c.line);
        }
    }
}

pub(super) struct Browser {
    pub tab: Tab,
    pub request_search: bool,
    pub place_sound: Option<(String, String, i32)>,
    pub first_drop: Option<(String, String)>,
    pub layers: stack::Browser,
    pub(super) tree: tree::Tree,
    pub query: String,
    pub captions: bool,
    collection: &'static str,
    section: Shelf,
    pub category: String,
    pub fade_ticks: i32,
    pub transition_ticks: i32,
    keep_font: bool,
    pub selected: String,
}
impl Default for Browser {
    fn default() -> Self {
        Self {
            tab: Tab::Assets,
            request_search: false,
            place_sound: None,
            first_drop: None,
            layers: Default::default(),
            tree: Default::default(),
            query: String::new(),
            captions: false,
            collection: "",
            section: Default::default(),
            category: String::new(),
            fade_ticks: 30,
            transition_ticks: 30,
            keep_font: true,
            selected: String::new(),
        }
    }
}
#[derive(Clone)]
pub(super) struct DropItem {
    pub action: Action,
    pub name: String,
}

impl App {
    pub(super) fn apply_style(&mut self, code: &str, create: bool) -> Result<()> {
        let font = self.browser.keep_font;
        self.e.edit("Apply text style", |p, f, c| {
            let style = p.style(c, code)?.clone();
            let sc = p.source_mut(&f.source)?;
            if create
                || !f
                    .selected
                    .iter()
                    .any(|id| sc.layer(id).is_some_and(|l| l.kind == "text"))
            {
                let mut row = c.create("text", "Text", sc.ticks)?;
                row.start = f.time;
                row.length = sc.ticks - f.time;
                if sc.is_set {
                    row.place(true)?;
                } else {
                    f.workspace = Workspace::Canvas;
                }
                f.select(vec![row.id.clone()]);
                sc.insert(row);
            }
            for key in &f.selected {
                let l = sc.layer_mut(key)?;
                if l.kind != "text" {
                    continue;
                }
                l.apply_style(&style, f.time, !font)?;
            }
            Ok(())
        })
    }
    pub(super) fn show_asset(&mut self, id: &str) -> Result<()> {
        let name = s(self.e.project.asset(id).context("Asset not found")?, "name").to_owned();
        self.dispatch(Action::Browse(Tab::Assets))?;
        self.browser.query = name;
        self.panels.show_inspector();
        self.browser.tree.choose(id, &[id], egui::Modifiers::default());
        self.browser.selected = id.into();
        self.fields.project = None;
        self.fields.asset = Some((
            self.e.focus.source.clone(),
            self.e.focus.primary().to_owned(),
            id.to_owned(),
        ));
        Ok(())
    }
    pub(super) fn show_motion(&mut self) {
        self.panels.library = true;
        self.browser.tab = Tab::Effects;
        self.browser.change_shelf(Shelf::Motion);
    }
    pub(super) fn accept_drop(&mut self, ctx: &egui::Context, object: Option<&str>, time: Option<i32>) {
        let Some(item) = egui::DragAndDrop::take_payload::<DropItem>(ctx) else {
            return;
        };
        if matches!(item.action, Action::SoundCurve(_)) {
            self.notify("Drop on the audio clip in the timeline", false);
            return;
        }
        if matches!(
            item.action,
            Action::Pack(_)
                | Action::AddFx(_)
                | Action::SetMotion(_)
                | Action::SetStyle(_)
                | Action::AddTransition(_)
                | Action::Asset(
                    _,
                    AssetAction::Surface
                        | AssetAction::Unity
                        | AssetAction::World
                        | AssetAction::Font
                        | AssetAction::Material
                )
        ) {
            if let Some(id) = object {
                if !self.e.focus.selected.iter().any(|x| x == id)
                    || matches!(
                        item.action,
                        Action::Asset(..) | Action::AddFx(_) | Action::Pack(_)
                    )
                {
                    self.e.focus.select(vec![id.to_owned()]);
                }
            } else if matches!(item.action, Action::AddFx(_)) {
                self.e.focus.select(vec![])
            }
        }
        if let (Some(at), Action::Asset(id, AssetAction::Place)) = (time, &item.action)
            && self
                .e
                .project
                .asset(id)
                .is_some_and(|a| matches!(s(a, "kind"), "video" | "audio"))
        {
            // Seeking first would clamp the drop to the last existing frame.
            self.action(Action::Asset(id.clone(), AssetAction::DropAt(at)));
            return;
        }
        if let Some(t) = time
            && !matches!(&item.action, Action::Asset(_, AssetAction::Material))
        {
            self.e.seek(t);
        }
        self.action(item.action.clone());
    }

    pub(super) fn library_name(&self) -> &'static str {
        if self.browser.tab == Tab::Text && self.browser.captions {
            "captions"
        } else {
            self.browser.tab.id()
        }
    }
    pub(super) fn library(&mut self, ui: &mut Ui, r: Rect) {
        let pp = ui.painter().clone();
        let p = &pp;
        let c = self.kit.colors;
        fill(p, r, c.panel);
        let width = r.width();

        self.library_tabs(ui, r);
        if !self.e.is_open() {
            label(
                p,
                area(r, 13., 62., width - 25., 27.),
                "Project library",
                15.,
                c.ink,
            );
            let mut job = egui::text::LayoutJob::simple(
                "Open or create a project to browse assets, scripts and scenes.".into(),
                font(13.),
                c.secondary,
                (width - 26.).min(228.),
            );
            job.wrap.max_rows = 4;
            p.galley(r.min + vec2(13., 101.), p.layout_job(job), c.secondary);
            vline(p, r, r.right() - 0.5, c.line);
            return;
        }

        let mut y = self.library_toolbar(ui, r);
        if self.browser.tab == Tab::Layers
            && let Some(sc) = self.e.project.clone().source(&self.e.focus.source)
            && !sc.is_set
            && let Some(output) = sc.output()
        {
            self.tree_row_at(ui, sc, output, false, rect(r.left() + 5., y, width - 13., 26.));
            y += 32.;
        }
        let list = match self.browser.tab {
            Tab::Scenes | Tab::Sets | Tab::Assets | Tab::Scripts => {
                let y = y + 1.;
                let available = (r.bottom() - y - 45.).max(0.);
                let h = ((available / ROW_HEIGHT).floor().max(1.) * ROW_HEIGHT).min(available);
                rect(r.left() + 5., y, width - 10., h)
            }
            Tab::Text if self.browser.captions => rect(r.left() + 5., y, width - 10., r.bottom() - y - 44.),
            _ => rect(r.left() + 6., y, width - 10., r.bottom() - y - 44.),
        };
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(list));
        inner.set_clip_rect(list);
        let q = self.browser.query.to_lowercase();
        let mut scroll = scroll_body((
            "library list",
            self.library_name(),
            self.browser.section,
            self.browser.collection,
            &self.browser.category,
            &q,
        ));
        if std::mem::take(&mut self.browser.tree.scroll_home) {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        inner.spacing_mut().item_spacing.y = 0.;
        if matches!(
            self.browser.tab,
            Tab::Assets | Tab::Scenes | Tab::Sets | Tab::Scripts
        ) {
            self.files(&mut inner, scroll, &q);
        } else {
            scroll.show(&mut inner, |ui| match self.browser.tab {
                Tab::Layers => self.object_tree(ui, &q),
                Tab::Text if self.browser.captions => self.caption_list(ui, &q),
                Tab::Effects if self.browser.section == Shelf::Audio => self.sound_cards(ui, &q),
                Tab::Effects if self.browser.section == Shelf::Packs => self.collection_cards(ui, &q),

                _ => self.presets(ui, &q),
            });
        }
        self.library_footer(ui, r);
    }
    fn library_footer(&mut self, ui: &Ui, r: Rect) {
        let width = r.width();
        let pp = ui.painter().clone();
        let p = &pp;
        let c = self.kit.colors;
        let footer = area(r, 0., r.height() - 42., width, 42.);
        hline(p, footer, footer.top(), c.line);
        let import = &mut self.connection.session.imports;
        let package = &mut self.connection.session.packages;
        if package.active() {
            label(
                p,
                footer.shrink2(vec2(11., 0.)),
                &format!(
                    "{} package  {}%",
                    if package.importing() {
                        "Importing"
                    } else {
                        "Exporting"
                    },
                    package.percent()
                ),
                12.,
                c.teal,
            );
            if self
                .kit
                .button(
                    ui,
                    area(footer, width - 67., 4., 61., 28.),
                    Button::new("cancel-package", "Cancel").flat(),
                )
                .clicked()
            {
                let id = package.ticket.clone();
                let _ = package.cancel(&id);
            }
        } else if import.active() {
            label(
                p,
                footer.shrink2(vec2(11., 0.)),
                &if import.review().is_some() {
                    "Review replacement".to_owned()
                } else {
                    format!("{}  {}%", import.operation, import.percent())
                },
                12.,
                c.teal,
            );
            if self
                .kit
                .button(
                    ui,
                    area(footer, width - 67., 4., 61., 28.),
                    Button::new("cancel-import", "Cancel").flat(),
                )
                .clicked()
            {
                let id = import.ticket.clone();
                let _ = import.cancel(&id);
            }
        } else {
            label(
                p,
                footer.shrink2(vec2(11., 0.)),
                if self.e.dirty() {
                    "Unsaved changes"
                } else {
                    "Saved"
                },
                12.,
                c.secondary,
            );
        }
        vline(p, r, r.right() - 0.5, c.line);
        if let Some(item) = egui::DragAndDrop::payload::<DropItem>(ui.ctx())
            && let Some(pt) = ui.ctx().pointer_hover_pos()
        {
            let layer = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::unique("library drag"),
            ));
            let box_ = Rect::from_min_size(
                pt + vec2(8., 8.),
                vec2(measure(&layer, &item.name, 13.) + 29., 32.),
            );
            fill(&layer, box_, c.active);
            border(&layer, box_, c.edge);
            center(&layer, box_, &item.name, 13., c.teal);
        }
    }
}

impl Browser {
    pub(super) fn show_packs(&mut self) {
        self.change_shelf(Shelf::Packs);
    }
    pub(super) fn open_collection(&mut self, id: &'static str) {
        self.show_packs();
        self.collection = id;
    }
}
pub(super) fn cut_targets(sc: &Source, f: &Focus) -> Result<(String, String)> {
    let mut ids = f.selected.clone();
    ids.sort_by_key(|key| sc.layer(key).map_or(0, |x| x.start));
    match &ids[..] {
        [a, b] => Ok((a.clone(), b.clone())),
        [a] => {
            let l = sc.layer(a).context("Invalid layer")?;
            Ok(if f.time - l.start < l.end() - f.time {
                (String::new(), a.clone())
            } else {
                (a.clone(), String::new())
            })
        }
        _ => bail!("Select a layer or two adjacent layers"),
    }
}
impl App {
    pub(super) fn use_pack(&mut self, code: &str) -> Result<()> {
        use rekala_studio::packs::Request;
        let project = self.e.project.clone();
        let mut action = Request {
            code,
            ..Default::default()
        };
        let edge;
        if let Some(it) = self.e.lib.entry("packs", code) {
            let kind = s(it, "kind");
            let focus = self.e.focus.clone();
            let sc = project.source(&focus.source).context("Open a Scene first")?;
            let selected = sc.layer(focus.primary());
            match kind {
                "transition" if self.active_join().is_some() => {
                    let kind = s(
                        self.e.lib.entry("recipes", code).context("Missing transition")?,
                        "transition",
                    )
                    .to_owned();
                    return self.apply_visual_transition(kind, None);
                }
                "transition" => {
                    edge = cut_targets(sc, &focus)?;
                    action.outgoing = &edge.0;
                    action.incoming = &edge.1;
                }
                "surface" | "world" => {
                    let target = if kind == "world" { sc.output() } else { selected }
                        .context("Choose a model or mesh")?;
                    let current = s(&target.meta, "lookId");
                    if !current.is_empty() && current != code {
                        self.dialogs
                            .push(Dialog::ReplacePack(code.into(), target.id.clone()));
                        return Ok(());
                    }
                    if kind == "surface" {
                        action.target = &target.id;
                    }
                }
                "effect" | "stack" => {
                    action.target = match selected {
                        Some(l) if l.effect() => sc.effect_owner(l, focus.time),
                        Some(l) if l.receives_fx() => &l.id,
                        _ => &sc.output().context("Choose a camera, layer or Scene Output")?.id,
                    };
                }
                _ => {}
            }
        }
        let id = self.e.apply_pack(&action)?;
        self.tracks.expanded.insert(id);
        Ok(())
    }
}

impl Browser {
    pub(super) fn new(tab: Tab, captions: bool) -> Self {
        Self {
            tab,
            captions,
            ..Self::default()
        }
    }
    pub(super) fn browse(&mut self, tab: Tab) {
        if self.tab != tab {
            self.category.clear();
        }
        self.tab = tab;
        self.query.clear();
    }
}
