// SPDX-License-Identifier: MPL-2.0
//! Read-only view of a resolved package. The desktop borrows it directly.
//! Serde supplies the same fields to MCP without a second dependency walk.
use super::*;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contents<'a> {
    pub scenes: usize,
    pub sets: usize,
    pub files: usize,
    pub bytes: u64,
    pub python_requires_approval: bool,
    pub system_fonts: BTreeSet<&'a str>,
    pub sources: Vec<SourceItem<'a>>,
    pub assets: Vec<AssetItem<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceItem<'a> {
    pub source: &'a str,
    pub name: &'a str,
    pub kind: &'static str,
    pub duration: i32,
    pub required: bool,
    pub used_by: Vec<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetItem<'a> {
    pub asset: &'a str,
    pub name: &'a str,
    pub kind: &'a str,
    pub bytes: Option<u64>,
    pub required: bool,
    pub used_by: Vec<&'a str>,
}

impl Bundle {
    fn parents(&self, id: &str) -> Vec<&str> {
        self.parents
            .get(id)
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect()
    }

    pub fn contents(&self) -> Contents<'_> {
        let scenes = self.doc.sources.iter().filter(|sc| !sc.is_set).count();
        let system_fonts = self
            .doc
            .sources
            .iter()
            .flat_map(|sc| &sc.layers)
            .map(|l| s(&l.meta, "fontFamily"))
            .filter(|v| !v.is_empty())
            .collect::<BTreeSet<_>>();

        let selected_sources = self
            .pick
            .sources
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let selected_assets = self
            .pick
            .assets
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let sources = self
            .doc
            .sources
            .iter()
            .map(|sc| SourceItem {
                source: &sc.id,
                name: &sc.name,
                kind: if sc.is_set { "set" } else { "scene" },
                duration: sc.ticks,
                required: !selected_sources.contains(sc.id.as_str()),
                used_by: self.parents(&sc.id),
            })
            .collect::<Vec<_>>();
        let assets = self
            .doc
            .assets
            .iter()
            .map(|a| {
                let id = s(a, "id");
                AssetItem {
                    asset: id,
                    name: s(a, "name"),
                    kind: s(a, "kind"),
                    bytes: self.sizes.get(id).copied(),
                    required: !selected_assets.contains(id),
                    used_by: self.parents(id),
                }
            })
            .collect::<Vec<_>>();
        Contents {
            scenes,
            sets: sources.len() - scenes,
            files: assets.len(),
            bytes: self.bytes(),
            python_requires_approval: self.python(),
            system_fonts,
            sources,
            assets,
        }
    }

    pub fn summary(&self) -> Value {
        json!(self.contents())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_items_and_wire_names_survive_projection() -> Result<()> {
        let library = Catalog::load()?;
        let mut doc = Project::blank("Package");
        let main = doc.add_source(&library, "Main", false, 90)?;
        let set = doc.add_source(&library, "Room", true, 60)?;
        let mut layer = library.create("set", "Environment", 90)?;
        layer.source = set.clone();
        doc.source_mut(&main)?.insert(layer);
        let choice = Choice {
            sources: vec![main.clone()],
            ..Default::default()
        };
        let bundle = Bundle::collect(&doc, &choice, &library)?;
        let summary = bundle.summary();
        assert_eq!(summary["scenes"], 1);
        assert_eq!(summary["sets"], 1);
        assert_eq!(summary["files"], 0);
        assert_eq!(summary["pythonRequiresApproval"], false);
        assert!(summary["systemFonts"].is_array());
        let room = arr(&summary, "sources")
            .iter()
            .find(|s| s["source"] == set)
            .context("missing Set")?;
        assert_eq!(room["required"], true);
        assert_eq!(room["usedBy"], json!([main]));
        assert_eq!(room["duration"], 60);
        Ok(())
    }
}
