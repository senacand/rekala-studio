// SPDX-License-Identifier: MPL-2.0
//! Library tabs and their toolbars. Keep scrolling and query state in Browser.
use super::*;

fn presentation(tab: Tab) -> (Icon, &'static str, f32) {
    match tab {
        Tab::Assets => (Icon::Assets, "Assets", 44.),
        Tab::Scenes => (Icon::Clips, "Scenes", 45.),
        Tab::Sets => (Icon::World, "Sets", 44.),
        Tab::Text => (Icon::Type, "Text", 36.),
        Tab::Effects => (Icon::Sparkles, "Effects", 45.),
        Tab::Scripts => (Icon::Script, "Scripts", 46.),
        Tab::Layers => (Icon::Layers, "Layers", 44.),
    }
}

impl App {
    pub(super) fn library_tabs(&mut self, ui: &mut Ui, r: Rect) {
        let width = r.width();
        let pp = ui.painter().clone();
        let p = &pp;
        let c = self.kit.colors;
        fill(p, area(r, 0., 0., width, 41.), c.bar);
        let bounds = area(r, 0., 2., width, 38.);
        for (tab, cell) in segments(bounds, Tab::PRIMARY, 0., |t| presentation(t).2) {
            let (icon, title, _) = presentation(tab);
            let hit = self.kit.navigation_tab(
                ui,
                cell,
                Navigation::for_width(width),
                Button::new(tab.id(), title)
                    .icon(icon)
                    .tab(self.browser.tab == tab),
            );
            if hit.clicked() && self.e.is_open() {
                self.action(Action::Browse(tab));
                self.browser.selected.clear();
            }
        }
    }

    /// Returns the first available list row below the current page's search field.
    pub(super) fn library_toolbar(&mut self, ui: &mut Ui, r: Rect) -> f32 {
        let pp = ui.painter().clone();
        let p = &pp;
        let c = self.kit.colors;
        let y = 42.;
        let width = r.width();
        let mut top = area(r, 10., y + 7., width - 22., 29.);
        if matches!(self.browser.tab, Tab::Assets | Tab::Scenes | Tab::Sets) {
            self.browser.tree.reset(self.library_name());
            let files = self.browser.tab == Tab::Assets;
            let create = area(
                top,
                top.width() - if files { 71. } else { 31. },
                0.,
                30.,
                top.height(),
            );
            if !files {
                top.max.x -= 35.;
            }
            let multi = self.browser.tree.selection.len() > 1;
            let tip = if multi {
                format!("New folder with {} selected", self.browser.tree.selection.len())
            } else {
                "New folder · Drop here to move items to the top level".into()
            };
            let hit = self.kit.button(
                ui,
                create,
                Button::icon_only("library-folder", Icon::FolderPlus, &tip),
            );
            if self.drop_folder(&hit, "") {
                self.kit.icon(p, create.center(), Icon::Open, 17., c.teal);
            } else if hit.clicked() {
                self.action(
                    Edit::New {
                        parent: String::new(),
                        members: if multi {
                            self.browser.tree.selection.iter().cloned().collect()
                        } else {
                            vec![]
                        },
                    }
                    .action(),
                )
            }
        }
        let mut search = area(r, 10., y + 44., width - 22., 29.);
        let mut extra = 0.;
        match self.browser.tab {
            Tab::Assets => self.asset_toolbar(ui, top),
            Tab::Scripts => self.script_toolbar(ui, top),
            Tab::Scenes | Tab::Sets => self.source_toolbar(ui, top),
            Tab::Layers => {
                top = top.translate(vec2(0., -4.));
                search = area(top, 0., 29., top.width(), 24.);
                self.tree_header(ui, top, search);
                if self.browser.layers.search {
                    search = area(search, 0., 27., top.width(), 29.);
                }
            }
            Tab::Text if self.browser.captions => {
                search = area(r, 8., 80., width - 16., 28.);
                extra = 34.;
                self.caption_header(ui, r);
            }

            Tab::Text => {
                search = self.text_toolbar(ui, r);
                extra = 34.;
            }
            Tab::Effects => {
                extra = self.shelf_header(ui, top, &mut search);
            }
        }

        self.library_search(ui, search);
        search.bottom()
            + extra
            + if self.browser.tab == Tab::Text && !self.browser.captions {
                5.
            } else {
                6.
            }
    }
    fn library_search(&mut self, ui: &mut Ui, search: Rect) {
        let hint = match self.browser.tab {
            Tab::Layers => "Search layers",
            Tab::Text if self.browser.captions => "Find words",
            Tab::Assets => "Find asset or folder",
            Tab::Text => "Search styles",
            Tab::Sets => "Find Set or folder",
            Tab::Scenes => "Find scene or folder",
            Tab::Effects => {
                if self.browser.section == Shelf::Audio {
                    "Search audio"
                } else {
                    "Search"
                }
            }
            Tab::Scripts => "Search scripts",
        };
        if self.browser.tab != Tab::Layers || self.browser.layers.search {
            self.kit.input(
                ui,
                search,
                &mut self.browser.query,
                TextField::search("library", hint, SearchLayout::Panel)
                    .focus(std::mem::take(&mut self.browser.request_search)),
            );
        }
    }
    fn asset_toolbar(&mut self, ui: &mut Ui, top: Rect) {
        let part = ((top.width() - 83.) / 2.).floor();
        let alt = area(top, part + 4., 0., top.width() - 83. - part, 29.);
        if self
            .kit
            .button(
                ui,
                area(top, 0., 0., part, 29.),
                Button::new("import", "Import")
                    .icon(if part >= 72. { Icon::Import } else { Icon::Blank })
                    .hint(keyboard::tip(&Action::Import))
                    .compact(),
            )
            .clicked()
        {
            self.action(Action::Import)
        }
        if self
            .kit
            .button(
                ui,
                alt,
                Button::new("create", "Create")
                    .icon(if part >= 72. { Icon::Plus } else { Icon::Blank })
                    .hint("Create an asset")
                    .compact(),
            )
            .clicked()
        {
            self.show_menu(
                "Create",
                alt.left_bottom(),
                vec![
                    Entry::new(
                        Icon::Sphere,
                        "Material…",
                        inspector::surfaces::Op::New(None).action(),
                    )
                    .help("Create a reusable material for one or more mesh slots"),
                    Entry::new(Icon::Script, "Script…", Action::NewScript)
                        .help("Start a Scripted Object or Rekala Look"),
                ],
            )
        }
        if self
            .kit
            .button(
                ui,
                area(top, top.width() - 31., 0., 31., 29.),
                Button::icon_only("project-dir", Icon::Open, "Show project folder"),
            )
            .clicked()
        {
            self.action(Action::OpenFolder)
        }
    }
    fn script_toolbar(&mut self, ui: &mut Ui, top: Rect) {
        self.browser.tree.reset("scripts");
        let w = (top.width() - 5.) * 0.5;
        if self
            .kit
            .button(
                ui,
                area(top, 0., 0., w, 29.),
                Button::new("import-script", "Import")
                    .icon(Icon::Import)
                    .hint("Import a script or Rekala Look"),
            )
            .clicked()
        {
            self.action(Action::Import)
        }
        if self
            .kit
            .button(
                ui,
                area(top, w + 5., 0., w, 29.),
                Button::new("new-script", "New script")
                    .icon(Icon::Script)
                    .hint("New Rekala Look or Python script"),
            )
            .clicked()
        {
            self.action(Action::NewScript)
        }
    }
    fn source_toolbar(&mut self, ui: &mut Ui, mut top: Rect) {
        let set = self.browser.tab == Tab::Sets;
        if !set {
            let more = area(top, top.width() - 31., 0., 32., 29.);
            top.max.x -= 35.;
            if self
                .kit
                .button(
                    ui,
                    more,
                    Button::icon_only("source-options", Icon::Down, "More scene options"),
                )
                .clicked()
            {
                let mut choices = Vec::new();
                if self.at_overview() || self.e.active().is_some_and(|s| s.is_set) {
                    choices.push(
                        Entry::new(Icon::NewScene, "New scene…", Action::NewSource(false))
                            .info("Scene", "Start with an empty scene"),
                    );
                } else if let Ok(sc) = self.e.scene() {
                    choices.push(
                        Entry::new(Icon::NewScene, "Append scene…", Action::AppendScene)
                            .info("Scene", format!("Add a linked clip to {}", sc.name)),
                    );
                }
                choices.push(
                    Entry::new(Icon::NewFile, "New independent scene…", Action::IndependentScene)
                        .info("Scene", "Choose a canvas and open an empty timeline"),
                );
                choices.push(
                    Entry::new(Icon::Import, "Import scenes…", Action::ImportComposition)
                        .info("Scene", "Add editable layers from a .rekalascene file"),
                );
                self.show_menu("Create scene", more.left_bottom(), choices);
            }
        }
        if self
            .kit
            .button(
                ui,
                top,
                Button::new("new-source", if set { "New Set" } else { "New scene" }).icon(if set {
                    Icon::World
                } else {
                    Icon::NewScene
                }),
            )
            .clicked()
        {
            self.action(Action::NewSource(set))
        }
    }
    fn text_toolbar(&mut self, ui: &mut Ui, r: Rect) -> Rect {
        let pp = ui.painter().clone();
        let p = &pp;
        let c = self.kit.colors;
        let width = r.width();
        let half = (width - 56.) * 0.5;
        let can = self.e.active().is_some();
        if self
            .kit
            .button(
                ui,
                area(r, 8., 47., half, 28.),
                Button::new("new-text", "Add text")
                    .icon(Icon::Plus)
                    .hint("Add an editable layer at the playhead")
                    .enabled(can)
                    .compact(),
            )
            .clicked()
            && can
        {
            self.action(Action::Add(kinds::TEXT))
        }
        if self
            .kit
            .button(
                ui,
                area(r, 14. + half, 47., half, 28.),
                Button::new("captions", "Captions")
                    .icon(Icon::Note)
                    .hint("Review timed lyrics and subtitles")
                    .compact(),
            )
            .clicked()
        {
            self.browser.captions = true;
            self.browser.query.clear();
            self.browser.selected.clear();
        }
        let selected = self
            .e
            .active()
            .into_iter()
            .flat_map(|sc| self.e.focus.selected.iter().filter_map(|id| sc.layer(id)))
            .filter(|l| l.kind == "text")
            .collect::<Vec<_>>();
        if self
            .kit
            .button(
                ui,
                area(r, width - 36., 47., 28., 28.),
                Button::icon_only("save-style", Icon::Save, "Save the selected text style")
                    .enabled(selected.len() == 1),
            )
            .clicked()
            && selected.len() == 1
        {
            self.dialogs.push(Dialog::Name(Naming::Style, "My style".into()))
        }
        let toggle = (width * 0.55).min(140.);
        let name = match &*selected {
            [] => "New layer".into(),
            [one] => one.name.clone(),
            many => format!("{} layers", many.len()),
        };
        if self
            .kit
            .button(
                ui,
                area(r, 8., 115., toggle, 25.),
                Button::new("font-option", "Use preset font")
                    .icon(if self.browser.keep_font {
                        Icon::Check
                    } else {
                        Icon::Square
                    })
                    .hint("Turn off to keep the current font")
                    .flat()
                    .selected(self.browser.keep_font)
                    .compact(),
            )
            .clicked()
        {
            self.browser.keep_font = !self.browser.keep_font
        }
        let target = area(r, 14. + toggle, 115., width - 22. - toggle, 25.);
        right(
            p,
            target,
            &ellipsis(p, &name, 12., target.width()),
            12.,
            c.secondary,
        );

        let split = (width * 0.43).min(112.);
        self.filter_button(ui, area(r, 8., 81., split - 6., 28.), true);

        area(r, 6. + split, 81., width - 14. - split, 28.)
    }
}
