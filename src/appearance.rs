// SPDX-License-Identifier: MPL-2.0
use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    sync::{Arc, OnceLock},
};

pub const DEFAULT_FACE: &str = "Segoe UI";
/// Index both typographic and Windows family names. One catalog serves the
/// chooser, the preview worker, the renderer and headless automation.
pub(crate) fn device_fonts() -> &'static fontdb::Database {
    use skrifa::{FontRef, MetadataProvider, string::StringId};
    static DB: OnceLock<fontdb::Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        db.load_font_data(include_bytes!("../assets/PlusJakartaSans.ttf").to_vec());
        db.load_system_fonts();
        let aliases = db
            .faces()
            .filter_map(|info| {
                let family = db.with_face_data(info.id, |data, index| {
                    Some(
                        FontRef::from_index(data, index)
                            .ok()?
                            .localized_strings(StringId::FAMILY_NAME)
                            .english_or_first()?
                            .to_string(),
                    )
                })??;
                if family.is_empty() || info.families.iter().any(|(name, _)| name == &family) {
                    return None;
                }
                let mut alias = info.clone();
                alias.families = vec![(family, info.families.first()?.1)];
                Some(alias)
            })
            .collect::<Vec<_>>();
        for alias in aliases {
            db.push_face_info(alias);
        }
        db
    })
}
pub fn installed_fonts() -> &'static [String] {
    static NAMES: OnceLock<Vec<String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        device_fonts()
            .faces()
            .filter_map(|face| face.families.first().map(|(s, _)| s.to_owned()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    })
}
impl Layer {
    pub fn bitmap_font(&self, p: &Project) -> bool {
        p.asset(s(&self.meta, "fontId"))
            .is_some_and(|a| s(a, "path").to_ascii_lowercase().ends_with(".mvfont"))
    }
    pub(crate) fn enable_alternates(&mut self) {
        if self.prop("wander").is_none() {
            self.add_control(
                "wander",
                &json!({"label":"Variation","kind":"number","min":0.,"max":2.,"step":0.005,"value":0.}),
                None,
            );
        }
        if self.prop("letterSeed").is_none() {
            self.add_prop("letterSeed", "Alternates", 0., 0., 65535., "integer");
        }
    }
    pub fn set_face(&mut self, asset: Option<&Value>, family: &str) -> Result<()> {
        if let Some(a) = asset {
            ensure!(
                s(a, "kind") == "font" && family.is_empty(),
                "Use one project or device font"
            );
            self.font("")?;
            self.meta_mut()["fontId"] = json!(s(a, "id"));
            if s(a, "path").to_ascii_lowercase().ends_with(".mvfont") {
                self.enable_alternates();
            }
        } else {
            let face = if family.is_empty() || family.eq_ignore_ascii_case(DEFAULT_FACE) {
                ""
            } else {
                installed_fonts()
                    .iter()
                    .find(|name| name.eq_ignore_ascii_case(family))
                    .with_context(|| {
                        format!(
                            "Font family {family} is not installed. Import a font file or use list_fonts."
                        )
                    })?
            };
            self.font(face)?;
        }
        Ok(())
    }
    pub fn apply_style(&mut self, style: &Value, at: i32, keep_font: bool) -> Result<()> {
        let previous = (self.meta["fontId"].clone(), self.meta["fontFamily"].clone());
        self.style(style, at)?;
        if keep_font {
            let m = self.meta_mut();
            m["fontId"] = previous.0;
            m["fontFamily"] = previous.1;
        }
        Ok(())
    }
    pub fn material_target(&self) -> bool {
        self.kind == "output"
            || self.kind.starts_with("pack_")
            || matches!(
                self.kind.as_str(),
                "cube" | "sphere" | "cylinder" | "floor" | "plane" | "model" | "script" | "imagePlane"
            )
    }
    pub fn accepts_material(&self, asset: &Value) -> bool {
        b(asset, "gpu")
            && match s(asset, "scriptType") {
                "surface" => self.material_target() && self.kind != "output",
                "world" => self.kind == "output",
                "unity" => self.kind == "model",
                _ => false,
            }
    }
    pub fn set_material(&mut self, asset: Option<&Value>) -> Result<()> {
        ensure!(!self.locked, "Unlock this layer first");
        if let Some(a) = asset {
            ensure!(
                self.accepts_material(a),
                "This MV Look needs a different kind of object"
            );
        }
        let id = asset.map_or("", |v| s(v, "id"));
        if s(&self.meta, "lookId") == id {
            return Ok(());
        }
        let keep = |k: &String| k != "materialOn" && !k.starts_with("material_");
        self.order.retain(keep);
        self.props.retain(|k, _| keep(k));
        self.meta_mut()["lookId"] = json!(id);
        if let Some(a) = asset {
            self.add_prop("materialOn", "Use material", 1., 0., 1., "toggle");
            for p in arr(a, "parameters") {
                let key = s(p, "id");
                ensure!(!key.is_empty() && key.len() <= 96, "Invalid material property");
                self.add_control(&format!("material_{key}"), p, None);
            }
        }
        Ok(())
    }
    pub fn grade(&mut self, lib: &Catalog, id: &str, time: i32) -> Result<()> {
        let preset = lib.entry("grades", id).context("Unknown color preset")?;
        ensure!(s(&self.meta, "effectType") == "colorGrade", "Select Color grade");
        for spec in arr(
            lib.entry("effects", "colorGrade")
                .context("Color grade missing")?,
            "params",
        ) {
            let id = s(spec, "id");
            if id != "strength" {
                self.set(id, time, n(&preset["values"], id, n(spec, "value", 0.)))?;
            }
        }
        Ok(())
    }
}
impl Project {
    pub fn style_items(&self, lib: &Catalog) -> Vec<Value> {
        arr(&self.seq, "textStyles")
            .iter()
            .chain(lib.all("styles"))
            .map(|v| {
                let mut item = v.clone();
                if s(&item, "name").is_empty() {
                    item["name"] = json!(s(v, "title"));
                }
                if s(&item, "title").is_empty() {
                    item["title"] = json!(s(v, "name"));
                }
                item
            })
            .collect()
    }
    pub fn change_style(&mut self, id: &str, name: Option<&str>) -> Result<()> {
        let mut styles = arr(&self.seq, "textStyles").to_vec();
        let Some(i) = styles.iter().position(|x| s(x, "id") == id) else {
            bail!("Only project styles can be renamed or removed")
        };
        if let Some(title) = name {
            ensure!(
                valid_name(title) && title.chars().count() <= 60,
                "Enter a short style name"
            );
            let spec = styles.get_mut(i).context("Style removed")?;
            spec["title"] = json!(title);
            if spec.get("name").is_some() {
                spec["name"] = json!(title);
            }
        } else {
            styles.remove(i);
        }
        Arc::make_mut(&mut self.seq)["textStyles"] = Value::Array(styles);
        Ok(())
    }
}
