// SPDX-License-Identifier: MPL-2.0
//! Library rows come from a frozen project view. Search and range selection
//! operate on this same ordered list. Only materialize cards in the viewport.
use super::*;
use rekala_studio::folders::Collection;
mod card;
mod menu;
mod metadata;

struct Listing<'a> {
    doc: &'a Arc<Project>,
    sources: bool,
    groups: Vec<Collection>,
    links: HashMap<&'a str, usize>,
    rows: Vec<Row>,
    visible: Vec<&'a str>,
}

/// Asset artwork can be a real preview, a waveform, or a fallback symbol.
#[derive(Clone, Copy)]
pub(in crate::desktop) enum Thumbnail {
    Image,
    Typeface,
    Audio,
    Extension,
    Symbol(Icon),
}
struct Card<'a> {
    index: usize,
    id: &'a str,
    name: &'a str,
    thumbnail: Thumbnail,
    note: String,
    action: Action,
}

impl<'a> Listing<'a> {
    fn build(app: &mut App, doc: &'a Arc<Project>, q: &str) -> Self {
        let sources = matches!(app.browser.tab, Tab::Sets | Tab::Scenes);
        let groups = doc.collections(if sources { app.library_name() } else { "assets" });
        let mut links = HashMap::new();
        if sources {
            for layer in doc.sources.iter().flat_map(|s| &s.layers) {
                if !layer.source.is_empty() {
                    *links.entry(layer.source.as_str()).or_insert(0usize) += 1;
                }
            }
        }
        let items = if sources {
            doc.sources
                .iter()
                .enumerate()
                .filter(|(_, v)| v.is_set == (app.browser.tab == Tab::Sets) && !app.at_overview())
                .map(|(i, v)| (i, v.id.as_str()))
                .collect::<Vec<_>>()
        } else {
            doc.assets
                .iter()
                .enumerate()
                .filter(|(_, v)| {
                    matches!(s(v, "kind"), "script" | "python" | "look") == (app.browser.tab == Tab::Scripts)
                })
                .map(|(i, x)| (i, s(x, "id")))
                .collect()
        };
        let rows = tree::layout(
            &items,
            if q.is_empty() { &groups } else { &[] },
            &app.browser.tree.closed,
        );

        // Preserve a range anchor in a collapsed folder, but not for deleted items.
        if !app.browser.tree.selection.is_empty() {
            let ids: HashSet<_> = items.iter().map(|i| i.1).collect();
            app.browser.tree.selection.retain(|id| ids.contains(id.as_str()));
        }
        let mut list = Self {
            doc,
            sources,
            groups,
            links,
            rows: Vec::new(),
            visible: Vec::new(),
        };
        for row in rows {
            if let Row::Item(index, _) = row {
                let Some((id, name)) = list.identity(index) else {
                    continue;
                };
                if !matches_search(q, name, || {
                    list.card(app, index).map_or_else(String::new, |c| c.note)
                }) {
                    continue;
                }
                list.visible.push(id);
            }
            list.rows.push(row);
        }
        list
    }
    fn identity(&self, index: usize) -> Option<(&'a str, &'a str)> {
        if self.sources {
            let scene = self.doc.sources.get(index)?;
            Some((&scene.id, &scene.name))
        } else {
            let asset = self.doc.assets.get(index)?;
            Some((s(asset, "id"), s(asset, "name")))
        }
    }
    fn card(&self, app: &App, i: usize) -> Option<Card<'a>> {
        let doc = self.doc;
        let (id, name) = self.identity(i)?;
        let (thumbnail, note, action) = if self.sources {
            let sc = doc.sources.get(i)?;
            let linked = self.links.get(sc.id.as_str()).copied().unwrap_or(0);
            let starting = doc.source("main").is_some_and(|item| item.id == sc.id);
            let usage = if starting {
                "Start".into()
            } else {
                format!("{} link{}", linked, if linked == 1 { "" } else { "s" })
            };
            let [w, h] = sc.dimensions(doc);
            let name = if sc.is_set {
                ""
            } else {
                &crate::desktop::viewer::ratio_label(w, h)
            };
            let note = format!("{}   {}   {}", name, timecode(sc.ticks), usage)
                .trim()
                .to_string();

            (
                Thumbnail::Symbol(if sc.is_set { Icon::World } else { Icon::Clips }),
                note,
                Action::PlaceSource(sc.id.clone()),
            )
        } else {
            let asset = doc.assets.get(i)?;
            let (thumbnail, note) = app.asset_info(asset);
            (thumbnail, note, Placement::drop_action(asset))
        };
        Some(Card {
            index: i,
            id,
            name,
            thumbnail,
            note,
            action,
        })
    }

    fn draw(&self, app: &mut App, ui: &mut Ui, range: std::ops::Range<usize>) {
        for index in range.clone() {
            match self.rows.get(index) {
                Some(&Row::Item(i, depth)) => {
                    if let Some(card) = self.card(app, i) {
                        card.draw(app, ui, self, depth);
                    }
                }
                Some(&Row::Group(i, depth)) => {
                    if let Some(folder) = self.groups.get(i) {
                        app.folder_row(ui, folder, depth);
                    }
                }
                None => {}
            }
        }
        if range.end == self.rows.len() {
            app.blank_library_menu(ui, !self.groups.is_empty());
        }
    }
}

fn matches_search(query: &str, name: &str, note: impl FnOnce() -> String) -> bool {
    query.is_empty()
        || name.to_lowercase().contains(query)
        || format!("{name} {}", note()).to_lowercase().contains(query)
}

impl App {
    pub(super) fn files(&mut self, ui: &mut Ui, scroll: egui::ScrollArea, q: &str) {
        let doc = self.e.project.clone();
        let list = Listing::build(self, &doc, q);
        if list.rows.is_empty() {
            scroll.show(ui, |ui| {
                self.blank_library_menu(ui, !list.groups.is_empty());
                self.empty_library(ui, q);
            });
        } else {
            scroll.show_rows(ui, ROW_HEIGHT, list.rows.len(), |ui, range| {
                list.draw(self, ui, range)
            });
        }
    }
    fn empty_library(&self, ui: &mut Ui, q: &str) {
        let c = self.kit.colors;
        let message = match self.browser.tab {
            Tab::Assets => Some((
                "Your library is empty",
                "Import videos, images, fonts, audio or 3D models.",
            )),
            Tab::Scripts => Some((
                "No scripts yet",
                "Create a Python script or import a script or Rekala Look. Review it before enabling.",
            )),
            Tab::Sets => Some((
                "No Sets yet",
                "Create a 3D environment and drag it into a scene. Edits appear in every placement.",
            )),
            _ => None,
        };
        if let Some((title, description)) = message.filter(|_| q.is_empty()) {
            let r = ui.available_rect_before_wrap();
            label(
                ui.painter(),
                area(r, 8., 15., r.width() - 16., 26.),
                title,
                14.,
                c.ink,
            );
            ui.painter().galley(
                r.min + vec2(8., 53.),
                ui.painter()
                    .layout(description.into(), font(13.), c.secondary, r.width() - 16.),
                c.secondary,
            );
        } else {
            ui.add_space(28.);
            ui.vertical_centered(|ui| {
                ui.colored_label(
                    c.secondary,
                    if q.is_empty() {
                        "No Scenes yet"
                    } else {
                        "No matches"
                    },
                );
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_and_name_matches_share_the_range_selection_filter() {
        assert!(matches_search("3d", "My 3D Set", String::new));
        assert!(matches_search("2048", "Sky", || "PNG / 2048 × 2048".into()));
        assert!(!matches_search("png", "Song", || "WAV".into()));
        let mut formatted = false;
        assert!(matches_search("", "Any", || {
            formatted = true;
            String::new()
        }));
        assert!(!formatted);
    }
}
