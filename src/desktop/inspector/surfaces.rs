// SPDX-License-Identifier: MPL-2.0
//! Material assets are shared. The target of a local edit is the full
//! (source, layer, slot) address, captured when the user opens a picker.
use super::*;
use crate::desktop::library::DropItem;
use rekala_studio::surface::{self, Input, Material, Slot, TextureInput};
use serde_json::{Value, json};
mod instance;
mod shared;
mod widgets;

#[derive(Clone, Debug, Hash, PartialEq)]
pub(in crate::desktop) struct Target {
    source: String,
    owner: String,
    slot: String,
}
impl Target {
    fn new(app: &App, l: &Layer, slot: &Slot) -> Self {
        Self {
            source: app.e.focus.source.clone(),
            owner: l.id.clone(),
            slot: slot.id.clone(),
        }
    }
    fn layer<'a>(&self, p: &'a Project) -> Result<&'a Layer> {
        p.source(&self.source)
            .and_then(|s| s.layer(&self.owner))
            .context("The selected model was removed")
    }
}
#[derive(Clone, PartialEq)]
pub(in crate::desktop) enum Op {
    New(Option<Target>),
    Open(String),
    Duplicate(String),
    Inspect(Target),
    Assign(Target, String),
    Independent(Target),
    Shared(String, Value),
    Local(Target, Value),
}
impl Op {
    pub(in crate::desktop) fn action(self) -> Action {
        Action::Surface(Box::new(self))
    }
}

fn copy_name(p: &Project, base: &str) -> String {
    let prefix = base.chars().take(89).collect::<String>();
    let free = |name: &str| {
        !p.assets
            .iter()
            .any(|x| s(x, "kind") == "material" && s(x, "name") == name)
    };
    if free(&prefix) {
        return prefix;
    }
    (2..=100000)
        .map(|k| format!("{prefix} {k}"))
        .find(|k| free(k))
        .unwrap_or(prefix)
}
impl App {
    fn inspect_slot(&mut self, target: &Target) -> Result<()> {
        ensure!(
            target.source == self.e.focus.source,
            "Reopen the material picker in the current Scene or Set"
        );
        let layer = target.layer(&self.e.project)?;
        let slot = self.e.project.slot(layer, &target.slot)?;
        if self.e.focus.primary() != target.owner {
            self.e.focus.select(vec![target.owner.clone()]);
        }
        self.panels.show_inspector();
        self.fields.project = None;
        self.fields.asset = None;
        self.fields.reveal = None;
        self.fields.scroll = None;
        self.fields.tab = InspectorPage::Materials;
        self.fields.object = target.owner.clone();
        self.fields.slot = slot.id;
        self.browser.selected.clear();
        Ok(())
    }
    fn inspect_shared(&mut self, id: &str) -> Result<()> {
        self.e.project.material(id)?;
        self.panels.inspector = true;
        self.panels.show_library();
        self.browser.tab = Tab::Assets;
        self.fields.reveal = None;
        self.fields.project = None;
        self.fields.asset = Some((
            self.e.focus.source.clone(),
            self.e.focus.primary().into(),
            id.into(),
        ));
        self.browser.query.clear();
        self.browser.tree.choose(id, &[id], egui::Modifiers::NONE);
        self.browser.selected = id.into();
        Ok(())
    }
    pub(in crate::desktop) fn create_material(
        &mut self,
        name: &str,
        for_slot: Option<&Target>,
    ) -> Result<()> {
        let mut id = String::new();
        self.e.edit("Create material", |p, _, _| {
            let unlit = if let Some(t) = for_slot {
                p.slot(t.layer(p)?, &t.slot)?.unlit
            } else {
                false
            };
            id = p.new_material(name, if unlit { "unlit" } else { "lit" }, None)?;
            if let Some(t) = for_slot {
                p.assign_slot(&t.source, &t.owner, &t.slot, &id)?;
            }
            Ok(())
        })?;
        if let Some(t) = for_slot {
            self.inspect_slot(t)?;
        }
        self.inspect_shared(&id)
    }
    pub(in crate::desktop) fn surface_action(&mut self, op: Op) -> Result<()> {
        match op {
            Op::New(target) => {
                let title = if let Some(t) = &target {
                    self.e.project.slot(t.layer(&self.e.project)?, &t.slot)?.name
                } else {
                    "Material".to_owned()
                };
                let draft = copy_name(&self.e.project, &title);
                self.dialogs.push(Dialog::Name(Naming::Material(target), draft));
            }
            Op::Open(id) => self.inspect_shared(&id)?,
            Op::Duplicate(id) => {
                let mut copy = String::new();
                self.e.edit("Duplicate material", |p, _, _| {
                    let a = p.asset(&id).context("Missing material")?;
                    let name = copy_name(p, &format!("{} copy", s(a, "name")));
                    copy = p.new_material(&name, "", Some(&id))?;
                    Ok(())
                })?;
                self.inspect_shared(&copy)?;
            }
            Op::Inspect(target) => self.inspect_slot(&target)?,
            Op::Assign(t, id) => {
                self.e.edit(
                    if id.is_empty() {
                        "Restore imported material"
                    } else {
                        "Assign material"
                    },
                    |p, _, _| p.assign_slot(&t.source, &t.owner, &t.slot, &id),
                )?;
                self.inspect_slot(&t)?;
            }
            Op::Independent(t) => {
                let mut copy = String::new();
                self.e.edit("Make material independent", |p, _, _| {
                    let id = t.layer(p)?.slot_material(&t.slot);
                    let a = p.asset(id).context("Missing material")?;
                    let name = copy_name(p, &format!("{} copy", s(a, "name")));
                    copy = p.independent(&t.source, &t.owner, &t.slot, Some(&name))?;
                    Ok(())
                })?;
                self.inspect_slot(&t)?;
                self.inspect_shared(&copy)?;
            }
            Op::Shared(id, patch) => self
                .e
                .edit("Edit material", |p, _, _| p.edit_material(&id, &patch))?,
            Op::Local(t, patch) => {
                self.e.edit("Edit slot override", |p, f, _| {
                    p.edit_slot(&t.source, &t.owner, &t.slot, &patch, f.time)
                })?;
                self.inspect_slot(&t)?;
                if let Some(layer) = self.e.current()
                    && let Some(id) = patch
                        .get("values")
                        .and_then(Value::as_object)
                        .and_then(|o| o.iter().find(|(_, v)| !v.is_null()).map(|(id, _)| id))
                    && let Some(key) = layer.order.iter().find(|k| {
                        layer
                            .prop(k)
                            .is_some_and(|c| s(&c.meta, "slot") == t.slot && s(&c.meta, "surfaceInput") == id)
                    })
                {
                    self.fields.scroll = Some(key.clone());
                    self.tracks.reveal_property(layer, key);
                }
            }
        }
        Ok(())
    }

    pub(in crate::desktop) fn assign_material_menu(
        &mut self,
        id: &str,
        where_at: Option<Pos2>,
    ) -> Result<()> {
        let doc = &self.e.project;
        let Some(l) = self
            .e
            .current()
            .filter(|l| l.material_target() && l.world() && l.kind != "output")
        else {
            return self.inspect_shared(id);
        };
        l.editable()?;
        let slots = doc.slots(l)?;
        let mut entries = vec![];
        let labels = slot_labels(&slots);
        for slot in &slots {
            let active = l.slot_material(&slot.id);
            let old = doc.asset(active).map_or("Original", |v| s(v, "name"));
            entries.push(
                Entry::new(
                    if active == id { Icon::Check } else { Icon::Sphere },
                    &slot_title(&labels, slot),
                    Op::Assign(Target::new(self, l, slot), id.into()).action(),
                )
                .help(&format!("{} · {old}", slot.id)),
            );
        }
        let title = format!("Assign to {}", l.name);
        self.show_menu(&title, where_at.unwrap_or(self.panels.menu_anchor()), entries);
        Ok(())
    }
    pub(super) fn surface_error(&self, ui: &mut Ui, err: &anyhow::Error) {
        let c = self.kit.colors;
        ui.colored_label(c.secondary, format!("{err:#}"));
    }
}

fn slot_labels(slots: &[Slot]) -> HashMap<&str, usize> {
    let mut labels = HashMap::new();
    for slot in slots {
        *labels.entry(slot.name.as_str()).or_insert(0) += 1;
    }
    labels
}
fn slot_title(labels: &HashMap<&str, usize>, slot: &Slot) -> String {
    if labels.get(slot.name.as_str()).copied().unwrap_or_default() > 1 {
        format!("{} · {}", slot.name, slot.id)
    } else {
        slot.name.clone()
    }
}

#[derive(Default)]
pub(super) struct Usage {
    doc: std::sync::Weak<Project>,
    id: String,
    count: usize,
    tip: String,
}
impl Usage {
    fn lookup(&mut self, p: &Arc<Project>, id: &str) -> (usize, String) {
        if self.id != id || !self.doc.ptr_eq(&Arc::downgrade(p)) {
            let mut lines = Vec::new();
            let mut n = 0;
            for (sc, l, slot) in p.material_assignments(id) {
                if n < 12 {
                    lines.push(format!("{} · {} · {slot}", sc.name, l.name));
                }
                n += 1;
            }
            if n == 0 {
                lines.push("No assignments yet".into());
            }
            if n > 12 {
                lines.push(format!("And {} more", n - 12));
            }
            self.doc = Arc::downgrade(p);
            self.id = id.to_owned();
            self.count = n;
            self.tip = lines.join("\n");
        }
        (self.count, self.tip.clone())
    }
}
