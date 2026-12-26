// SPDX-License-Identifier: MPL-2.0
//! A file reload replaces an input declaration in place, unlike switching
//! between two different assets. Never silently discard authored controls.
use super::*;
use state::Correspondence;

fn keep_values<T>(data: &mut BTreeMap<String, T>, pairs: &Correspondence<'_>) -> Result<()> {
    let mut out = BTreeMap::new();
    for (id, value) in std::mem::take(data) {
        let (_, to) = pairs
            .values
            .iter()
            .find(|(from, _)| from.id == id)
            .with_context(|| {
                format!("Keep input {id}, its type and options, or import the changed Rekala Look separately")
            })?;
        out.insert(to.id.clone(), value);
    }
    *data = out;
    Ok(())
}
fn keep_maps(data: &mut Textures, pairs: &Correspondence<'_>) -> Result<()> {
    let mut out = Textures::new();
    pairs.maps(data, &mut out);
    ensure!(
        out.len() == data.len(),
        "A texture input still in use was removed. Keep its ID or role, or import the new shader separately."
    );
    *data = out;
    Ok(())
}

impl Project {
    pub(crate) fn check_reloaded_model(&self, id: &str, new: &Value) -> Result<()> {
        for l in self
            .sources
            .iter()
            .flat_map(|sc| &sc.layers)
            .filter(|l| l.asset == id && l.kind == "model")
        {
            if l.bindings().next().is_none() {
                continue;
            }
            let slots = self.slots(l)?;
            for (key, _) in l.bindings() {
                let old = slots
                    .iter()
                    .find(|s| s.id == *key)
                    .context("Unknown material slot")?;
                ensure!(
                    arr(new, "materialSlots")
                        .iter()
                        .any(|v| s(v, "id") == key && s(v, "name") == old.name),
                    "Material slot {} on {} moved or changed name. Import the updated model separately to keep its assignments.",
                    old.name,
                    l.name
                );
            }
        }
        Ok(())
    }

    /// Runs on a draft. Commit only after the new ranges and every mapped
    /// channel, including dormant animation, have passed validation.
    pub(crate) fn refresh_surface_schema(&mut self, prior: &Project, shader: &str) -> Result<()> {
        let from = prior.surface_schema(shader)?;
        let to = self.surface_schema(shader)?;
        if from == to {
            return Ok(());
        }
        let pairs = Correspondence::between(&from, &to);
        let mut active = BTreeSet::new();
        for asset in &mut self.assets {
            if s(asset, "kind") != "material" {
                continue;
            }
            let mut m = Material::from_asset(asset)?;
            let (values, textures) = if m.shader == shader {
                active.insert(s(asset, "id").to_owned());
                (&mut m.values, &mut m.textures)
            } else if let Some(old) = m.retained.get_mut(shader) {
                (&mut old.values, &mut old.textures)
            } else {
                continue;
            };
            keep_values(values, &pairs).with_context(|| format!("Material {}", s(asset, "name")))?;
            keep_maps(textures, &pairs).with_context(|| format!("Material {}", s(asset, "name")))?;
            Arc::make_mut(asset)["material"] = serde_json::to_value(m)?;
        }
        for sc in &prior.sources {
            for l in &sc.layers {
                for (key, data) in l.bindings() {
                    let active = active.contains(s(data, "material"));
                    if !active && data["retained"].get(shader).is_none() {
                        continue;
                    }
                    let slot = prior.slot(l, key)?;
                    let updated = self.source_mut(&sc.id)?.layer_mut(&l.id)?;
                    let mut binding = updated.binding(key)?.context("Missing material assignment")?;
                    if active {
                        let mut state = updated.take_slot_controls(&slot, &from, &mut binding)?;
                        keep_values(&mut state.tracks, &pairs)?;
                        keep_maps(&mut state.textures, &pairs)?;
                        updated.restore_slot_controls(&slot, &to, &mut binding, state)?;
                    } else if let Some(old) = binding.retained.get_mut(shader) {
                        keep_values(&mut old.tracks, &pairs)?;
                        keep_maps(&mut old.textures, &pairs)?;
                    }
                    updated.put_binding(&slot, &binding)?;
                }
            }
        }
        self.validate_surfaces().context("The new shader inputs would invalidate existing material settings. Keep the original ranges or import separately.")
    }
}
