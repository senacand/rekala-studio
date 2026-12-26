// SPDX-License-Identifier: MPL-2.0
//! Material selection always targets an explicit layer. Dragging a Look,
//! clicking its library tile and choosing a preset use the same edit.
use super::*;
impl App {
    pub(in crate::desktop) fn change_material(
        &mut self,
        target: &str,
        code: &str,
        confirmed: bool,
    ) -> Result<()> {
        let layer = self
            .e
            .scene()?
            .layer(target)
            .context("Choose a model, mesh or Scene Output first")?;
        layer.editable()?;
        let current = s(&layer.meta, "lookId");
        if current == code {
            return Ok(());
        }
        if !code.is_empty() {
            let builtin = self.e.lib.pack_material(code);
            let asset = builtin
                .as_ref()
                .or_else(|| self.e.project.asset(code))
                .context("This material is missing")?;
            ensure!(
                layer.accepts_material(asset),
                "Choose a compatible object for this material"
            );
        }
        if !confirmed && !current.is_empty() {
            self.dialogs.push(Dialog::ReplacePack(code.into(), target.into()));
            return Ok(());
        }
        self.e.edit("Change material", |p, f, lib| {
            let mut updated = p
                .source(&f.source)
                .and_then(|sc| sc.layer(target))
                .context("Missing object")?
                .clone();
            p.assign_material(lib, &mut updated, code)?;
            *p.source_mut(&f.source)?.layer_mut(target)? = updated;
            f.select(vec![target.to_owned()]);
            Ok(())
        })
    }
    pub(super) fn material_picker(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        l: &Layer,
        doc: &Project,
        empty: bool,
    ) -> f32 {
        let w = r.width();
        let active = s(&l.meta, "lookId");
        let title = if active.is_empty() {
            "Default"
        } else {
            self.e
                .lib
                .entry("packs", active)
                .or_else(|| doc.asset(active))
                .map_or("Unavailable", |a| s(a, "name"))
        };
        let width = (w - if l.kind == "output" { 112. } else { 89. }).clamp(58., 148.);
        let field = area(r, w - width, 0., width, 27.);
        let tip = format!("{title} · Choose material");
        let hit = self.kit.button(
            ui,
            field,
            Button::new("material", &ellipsis(ui.painter(), title, 12., width - 37.))
                .icon(Icon::World)
                .hint(&tip)
                .flat()
                .enabled(!l.locked)
                .compact(),
        );
        let label = empty
            && !l.locked
            && click(ui, area(r, 0., 0., w - width, 27.), ("material header", &l.id))
                .on_hover_text(&tip)
                .clicked();
        if (label || hit.clicked()) && !l.locked {
            let mut choices = vec![Entry::new(
                if active.is_empty() {
                    Icon::Check
                } else {
                    Icon::Reset
                },
                "Default",
                Action::Material(l.id.clone(), String::new()),
            )];
            let mut add = |asset: &serde_json::Value, group: &'static str| {
                if l.accepts_material(asset) {
                    let id = s(asset, "id");
                    choices.push(
                        Entry::new(
                            if id == active { Icon::Check } else { Icon::Sphere },
                            s(asset, "name"),
                            Action::Material(l.id.clone(), id.into()),
                        )
                        .badge(group),
                    );
                }
            };
            for asset in &doc.assets {
                add(asset, "Project");
            }
            for preset in self.e.lib.all("packs") {
                if let Some(asset) = self.e.lib.pack_material(s(preset, "id")) {
                    add(&asset, "Built-in");
                }
            }
            choices.push(Entry::new(Icon::Import, "Import Rekala Look…", Action::Import));
            self.show_menu("Material", field.left_bottom(), choices);
        }
        width
    }
}
