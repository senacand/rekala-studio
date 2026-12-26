// SPDX-License-Identifier: MPL-2.0
//! Package selection and transfer. Keep package dependencies in the core,
//! using a typed projection of the worker result for the sheet.
mod list;
use super::*;
use list::List;
use rekala_studio::packages::{self, Bundle, Choice, Index};
use serde_json::Value;
use std::sync::mpsc;

struct Item {
    id: String,
    name: String,
    kind: String,
    detail: String,
    asset: bool,
}
impl Item {
    fn page(&self) -> usize {
        if self.asset {
            2
        } else if self.kind.eq_ignore_ascii_case("set") {
            1
        } else {
            0
        }
    }
    fn icon(&self) -> Icon {
        match self.kind.as_str() {
            "Set" | "set" | "model" => Icon::World,
            "Scene" | "scene" => Icon::Clips,
            "video" => Icon::Clips,
            "audio" => Icon::Music,
            "font" => Icon::Type,
            "script" => Icon::Script,
            "look" => Icon::Sparkles,
            _ => Icon::Picture,
        }
    }
}
enum Plan {
    Read(Index),
    Write(Bundle),
}
impl Plan {
    fn bundle(&self) -> &Bundle {
        match self {
            Self::Read(v) => &v.bundle,
            Self::Write(v) => v,
        }
    }
}

#[derive(Default)]
struct Details {
    required: usize,
    size: String,
    parents: HashMap<String, Vec<usize>>,
    python: bool,
    fonts: String,
}
impl Details {
    fn new(contents: &packages::Contents<'_>, inventory: &[Item]) -> Self {
        let items = contents
            .sources
            .iter()
            .map(|v| (v.source, v.required, &v.used_by))
            .chain(contents.assets.iter().map(|v| (v.asset, v.required, &v.used_by)));
        // Refer to the stable sheet inventory. Shared media may be used by many sources.
        let positions = inventory
            .iter()
            .enumerate()
            .map(|(i, v)| (v.id.as_str(), i))
            .collect::<HashMap<_, _>>();
        let mut parents = HashMap::new();
        let mut required = 0;
        for (id, dep, users) in items {
            required += usize::from(dep);
            parents.insert(
                id.to_owned(),
                users
                    .iter()
                    .filter_map(|key| positions.get(key).copied())
                    .collect(),
            );
        }
        Self {
            required,
            parents,
            size: media_size(contents.bytes as f64),
            fonts: contents
                .system_fonts
                .iter()
                .copied()
                .collect::<Vec<_>>()
                .join(", "),
            python: contents.python_requires_approval,
        }
    }
}

pub(super) struct Sheet {
    file: Option<PathBuf>,
    items: Vec<Item>,
    chosen: BTreeSet<String>,
    list: List,
    digest: String,
    pending: Option<mpsc::Receiver<Result<Plan>>>,
    plan: Option<Plan>,
    details: Details,
    error: String,
    revision: u64,
    pub started: bool,
    recheck: bool,
}
impl Sheet {
    fn new(e: &Editor, file: Option<PathBuf>, targets: &[String]) -> Result<Self> {
        let mut items = vec![];
        let mut chosen = BTreeSet::new();
        if file.is_none() {
            let fallback = std::slice::from_ref(&e.focus.source);
            let targets = if targets.is_empty() && !e.focus.source.is_empty() {
                fallback
            } else {
                targets
            };
            for sc in &e.project.sources {
                items.push(Item {
                    id: sc.id.clone(),
                    name: sc.name.clone(),
                    kind: if sc.is_set { "Set" } else { "Scene" }.into(),
                    detail: if sc.is_set {
                        timecode(sc.ticks)
                    } else {
                        format!(
                            "{}  ·  {}",
                            sheet::ratio(sc.dimensions(&e.project)),
                            timecode(sc.ticks)
                        )
                    },
                    asset: false,
                });
            }
            for a in &e.project.assets {
                items.push(Item {
                    id: s(a, "id").into(),
                    name: s(a, "name").into(),
                    kind: s(a, "kind").into(),
                    detail: s(a, "kind").to_uppercase(),
                    asset: true,
                });
            }
            let wanted: BTreeSet<_> = targets.iter().collect();
            chosen.extend(
                items
                    .iter()
                    .filter(|o| wanted.contains(&o.id))
                    .map(|o| o.id.clone()),
            );
            ensure!(
                chosen.len() == wanted.len(),
                "A selected library item was removed"
            );
        }

        let mut list = List::new();
        list.load(&items, &chosen);
        let mut sheet = Self {
            file,
            items,
            chosen,
            list,
            recheck: false,

            digest: String::new(),
            pending: None,
            plan: None,
            details: Details::default(),
            error: String::new(),
            revision: e.revision,
            started: false,
        };
        sheet.inspect(e)?;
        Ok(sheet)
    }
    pub fn title(&self) -> &'static str {
        if self.file.is_some() {
            "Import package"
        } else {
            "Export package"
        }
    }
    fn inspect(&mut self, e: &Editor) -> Result<()> {
        self.plan = None;
        self.details = Details::default();
        self.error.clear();
        // At most one inspection at a time. Collapse quick selection edits
        // into one follow-up request and discard obsolete responses.
        if self.pending.is_some() {
            self.recheck = true;
            return Ok(());
        }
        if self.chosen.is_empty() && (self.file.is_none() || !self.items.is_empty()) {
            return Ok(());
        }
        let mut choice = Choice::default();
        for item in &self.items {
            if self.chosen.contains(&item.id) {
                if item.asset {
                    choice.assets.push(item.id.clone())
                } else {
                    choice.sources.push(item.id.clone())
                }
            }
        }
        let file = self.file.clone();
        let root = e.root.clone();
        let doc = e.project.clone();
        let lib = e.lib.clone();
        let (send, recv) = mpsc::channel();
        std::thread::Builder::new()
            .name("package-inspect".into())
            .spawn(move || {
                let data = if let Some(path) = file {
                    packages::inspect(&path, &choice, &lib).map(Plan::Read)
                } else {
                    Bundle::from_project(&doc, &root, &choice, &lib).map(Plan::Write)
                };
                let _ = send.send(data);
            })?;
        self.pending = Some(recv);
        Ok(())
    }
    fn poll(&mut self, e: &Editor) -> Result<()> {
        let Some(rx) = &self.pending else { return Ok(()) };
        let result = match rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return Ok(()),
            Err(_) => Err(anyhow::anyhow!("Could not inspect package")),
            Ok(v) => v,
        };
        self.pending = None;
        if std::mem::take(&mut self.recheck) {
            return self.inspect(e);
        }
        let plan = result?;

        let contents = plan.bundle().contents();
        if let Plan::Read(index) = &plan {
            ensure!(
                self.digest.is_empty() || self.digest == index.digest,
                "This package changed. Close and reopen it."
            );
            if self.digest.is_empty() {
                self.digest = index.digest.clone();

                self.items.extend(contents.sources.iter().map(|v| Item {
                    id: v.source.into(),
                    name: v.name.into(),
                    kind: v.kind.into(),
                    detail: timecode(v.duration),
                    asset: false,
                }));
                self.items.extend(contents.assets.iter().map(|v| Item {
                    id: v.asset.into(),
                    name: v.name.into(),
                    kind: v.kind.into(),
                    detail: v.kind.to_uppercase(),
                    asset: true,
                }));
                let initial = index.selection();
                self.chosen
                    .extend(initial.sources.iter().chain(&initial.assets).cloned());
                self.list.load(&self.items, &self.chosen);
            }
        }
        self.details = Details::new(&contents, &self.items);
        self.plan = Some(plan);
        Ok(())
    }
    #[cfg(debug_assertions)]
    pub(super) fn selection_counts(&self) -> Option<(usize, usize)> {
        self.plan
            .as_ref()
            .map(|_| (self.chosen.len(), self.details.parents.len()))
    }
    pub fn height(screen: f32) -> f32 {
        (screen - 30.).clamp(450., 638.)
    }
    fn toggle(&mut self, key: String, only: bool) {
        if only {
            self.chosen.clear();
        }
        if !self.chosen.remove(&key) {
            self.chosen.insert(key);
        }
    }
    pub fn panel(&mut self, ui: &mut Ui, kit: &Kit, e: &Editor, close: &mut bool) -> bool {
        if let Err(err) = self.poll(e) {
            self.error = format!("{err:#}");
        }
        let importing = self.file.is_some();
        let icon = if importing { Icon::Import } else { Icon::Export };
        let h = Self::height(ui.ctx().content_rect().height());
        let form = sheet::Form::new(ui, kit, vec2(716., h), self.title(), icon, close);
        let c = form.c;
        let note = if importing {
            "Copies into this project. Existing scenes and Sets stay intact."
        } else {
            "Linked scenes, Sets and media are included automatically."
        };
        form.text(0., 62., 668., note, 14., c.secondary);

        let (changed, dependency) = self.picker(ui, &form);
        if changed && let Err(err) = self.inspect(e) {
            self.error = err.to_string();
        }

        self.footer(ui, &form, e, dependency, close)
    }

    fn footer(
        &self,
        ui: &mut Ui,
        form: &sheet::Form<'_>,
        e: &Editor,
        dependency: Option<String>,
        close: &mut bool,
    ) -> bool {
        let h = form.r.height();
        let c = form.c;
        let importing = self.file.is_some();
        let icon = if importing { Icon::Import } else { Icon::Export };
        let stale = e.revision != self.revision;
        let ready = !stale && self.plan.is_some() && self.pending.is_none() && self.error.is_empty();

        let required = self.details.required;
        let size = &self.details.size;
        let summary = if self.pending.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(35));
            "Checking dependencies…".into()
        } else if self.chosen.is_empty() {
            "Select an item to continue.".into()
        } else {
            format!(
                "{} selected  ·  {required} required  ·  {size} of media",
                self.chosen.len()
            )
        };
        form.text(0., h - 138., 668., &summary, 14., c.ink);
        let mut hints = Vec::new();
        if !self.error.is_empty() {
            hints.push(self.error.clone());
        } else if stale {
            hints.push("The project changed. Reopen the package to continue.".into());
        } else if let Some(text) = dependency {
            hints.push(text);
        } else {
            if self.details.python {
                hints.push("Python scripts need separate approval.".into());
            }

            let names = &self.details.fonts;
            if !names.is_empty() {
                hints.push(format!("System fonts required · {names}"));
            }
            if hints.is_empty() {
                hints.push(
                    if importing {
                        "You can undo the entire import in one step."
                    } else {
                        "Hover over a required item to see which scenes or Sets use it."
                    }
                    .into(),
                );
            }
        }
        let hint = hints.join("   ");
        let tone = if stale || !self.error.is_empty() {
            c.red
        } else {
            c.secondary
        };
        let note = form.at(0., h - 112., 668., 43.);
        let g = form.p.layout(hint.clone(), font(13.), tone, 668.);
        form.p.with_clip_rect(note).galley(note.min, g, tone);
        region(ui, note, "package hint", Sense::hover()).on_hover_text(hint);
        if form
            .kit
            .button(
                ui,
                form.at(398., h - 56., 100., 36.),
                Button::new("cancel", "Cancel"),
            )
            .clicked()
        {
            *close = true;
        }
        form.kit
            .button(
                ui,
                form.at(508., h - 56., 160., 36.),
                Button::new("submit", if importing { "Import" } else { "Save package…" })
                    .icon(icon)
                    .primary()
                    .enabled(ready),
            )
            .clicked()
            && ready
    }
}
fn media_size(bytes: f64) -> String {
    if bytes < 1024. {
        format!("{bytes:.0} B")
    } else if bytes < 1048576. {
        format!("{:.0} KB", bytes / 1024.)
    } else if bytes < 1073741824. {
        format!("{:.1} MB", bytes / 1048576.)
    } else {
        format!("{:.1} GB", bytes / 1073741824.)
    }
}
impl App {
    pub(super) fn show_package(&mut self, file: Option<PathBuf>, target: &str) -> Result<()> {
        if target.is_empty() {
            self.show_package_selection(file, &[])
        } else {
            self.show_package_selection(file, &[target.into()])
        }
    }
    pub(super) fn show_package_selection(&mut self, file: Option<PathBuf>, target: &[String]) -> Result<()> {
        ensure!(self.e.is_open(), "Open a project first");
        let session = &self.connection.session;
        ensure!(
            !session.imports.active() && !session.packages.active() && self.e.proposal.is_none(),
            "Finish the current transfer or proposal first"
        );
        self.e.focus.playing = false;
        self.dialogs
            .push(Dialog::Package(Box::new(Sheet::new(&self.e, file, target)?)));
        Ok(())
    }
    pub(super) fn submit_package(&mut self, s: &mut Sheet) -> Result<()> {
        ensure!(
            self.e.revision == s.revision,
            "Review the new selection before continuing"
        );
        let file = if let Some(path) = &s.file {
            path.clone()
        } else {
            let name = s
                .items
                .iter()
                .find(|it| s.chosen.contains(&it.id))
                .map_or("Collection", |it| &it.name);
            let suggested =
                packages::package_name(&slug(name)).unwrap_or_else(|_| "Collection.rekalapackage".into());
            let Some(path) = rfd::FileDialog::new()
                .add_filter("Rekala Studio package", &["rekalapackage"])
                .set_file_name(suggested)
                .set_directory(&self.e.root)
                .save_file()
            else {
                return Ok(());
            };
            let path = if path.extension().is_none() {
                path.with_extension("rekalapackage")
            } else {
                path
            };
            ensure!(!path.exists(), "Choose a new package filename");
            path
        };
        let job = &mut self.connection.session.packages;
        ensure!(!job.active(), "Wait for the current package transfer");
        match s.plan.take().context("Inspect this package first")? {
            Plan::Read(index) => job.launch_import(&self.e, index, file)?,
            Plan::Write(bundle) => job.launch_export(&self.e, bundle, file)?,
        };
        self.panels.library = true;
        s.started = true;
        Ok(())
    }
    pub(super) fn package_updates(&mut self, ctx: &egui::Context) {
        let transfer = &mut self.connection.session.packages;
        if !transfer.active() {
            return;
        }
        let loading = transfer.importing();
        ctx.request_repaint_after(Duration::from_millis(40));
        if !transfer.poll(&mut self.e) {
            return;
        }
        if s(&transfer.result, "state") == "failed" {
            let msg = s(&transfer.result, "error").to_string();
            self.notify(&msg, true);
            return;
        }
        if loading {
            if let Some(id) = transfer.result["sources"]
                .as_object()
                .and_then(|v| v.values().next())
                .and_then(Value::as_str)
            {
                self.browser.selected = id.into();
                self.browser.tab = if self.e.project.source(id).is_some_and(|k| k.is_set) {
                    Tab::Sets
                } else {
                    Tab::Scenes
                };
            } else {
                self.browser.tab = Tab::Assets;
            }
            let message = if b(&transfer.result, "pythonRequiresApproval") {
                "Package imported · Review Python permissions in Scripts"
            } else {
                "Package imported"
            };
            self.notify(message, false);
        } else {
            self.notify("Package exported", false);
        }
    }
}
