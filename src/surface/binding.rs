// SPDX-License-Identifier: MPL-2.0
use super::state::{Correspondence, parameters, patch_maps};
use super::*;
use crate::animation::Track;

impl Layer {
    pub fn bindings(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.meta
            .get("slotBindings")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
    }
    pub fn slot_material(&self, key: &str) -> &str {
        s(&self.meta["slotBindings"][key], "material")
    }
    pub fn slot_maps(&self, key: &str) -> Option<&serde_json::Map<String, Value>> {
        self.meta["slotBindings"][key]["textures"].as_object()
    }
    pub fn binding(&self, key: &str) -> Result<Option<Binding>> {
        self.meta["slotBindings"]
            .get(key)
            .map(|x| serde_json::from_value(x.clone()).context("Invalid material binding"))
            .transpose()
    }
    pub(super) fn put_binding(&mut self, slot: &Slot, data: &Binding) -> Result<()> {
        let field = &mut self.meta_mut()["slotBindings"];
        if field.is_null() {
            *field = json!({});
        }
        let table = field.as_object_mut().context("Invalid slot bindings")?;
        if data.material.is_empty() {
            table.remove(&slot.id);
        } else {
            table.insert(slot.id.clone(), serde_json::to_value(data)?);
        }
        Ok(())
    }
    pub fn overrides(&self, slot: &Slot, input: &Input) -> bool {
        self.prop(&slot.channel(&input.component(0))).is_some()
    }
    fn clear_local(&mut self, slot: &Slot, input: &Input) {
        for i in 0..input.len() {
            let k = slot.channel(&input.component(i));
            self.props.remove(&k);
            self.order.retain(|x| x != &k);
        }
    }
    fn group_control(
        &mut self,
        slot: &Slot,
        param: &Input,
        i: usize,
        default: f64,
        mut track: Option<Track>,
    ) -> Result<()> {
        let k = slot.channel(&param.component(i));
        if let Some(t) = &mut track {
            t.id = format!("{}.{k}", self.id);
        }
        let mut control = param.param(i)?;
        control["start"] = json!(default);
        control["slot"] = json!(slot.id);
        control["label"] = json!(format!("{} · {}", slot.name, param.label_at(i)));
        self.add_control(&k, &control, track);
        Ok(())
    }
    pub fn override_value(
        &mut self,
        slot: &Slot,
        param: &Input,
        value: &Value,
        tick: i32,
        make_key: bool,
    ) -> Result<()> {
        self.editable()?;
        ensure!(
            !self.slot_material(&slot.id).is_empty(),
            "Assign a material before overriding an input"
        );
        if value.is_null() {
            ensure!(
                !(0..param.len()).any(|i| self
                    .prop(&slot.channel(&param.component(i)))
                    .is_some_and(|p| p.track.locked)),
                "Unlock {} before removing its override",
                param.label
            );
            self.clear_local(slot, param);
            return Ok(());
        }
        let v = param.normalize(value)?;
        for i in 0..param.len() {
            let k = slot.channel(&param.component(i));
            let scalar = param.scalar(&v, i)?;
            if self.prop(&k).is_none() {
                self.group_control(slot, param, i, scalar, None)?;
            }
            self.prop_mut(&k)?.set(tick, scalar, make_key)?;
        }
        Ok(())
    }
    pub fn slot_value(&self, slot: &Slot, m: &Material, param: &Input, tick: i32) -> Value {
        let inherited = m.value(slot, param);
        let component = |i: usize| {
            let default = param.scalar(inherited, i).unwrap_or_default();
            self.v(&slot.channel(&param.component(i)), tick, default)
        };
        if param.len() == 1 {
            json!(component(0))
        } else {
            json!((0..param.len()).map(component).collect::<Vec<_>>())
        }
    }
    pub(super) fn take_slot_controls(
        &mut self,
        slot: &Slot,
        from: &Schema,
        binding: &mut Binding,
    ) -> Result<Dormant> {
        let mut saved = Dormant {
            textures: std::mem::take(&mut binding.textures),
            ..Default::default()
        };
        for p in &from.parameters {
            if self.overrides(slot, p) {
                let tracks = (0..p.len())
                    .map(|i| {
                        self.prop(&slot.channel(&p.component(i)))
                            .map(|v| v.track.clone())
                            .context("Incomplete material override")
                    })
                    .collect::<Result<Vec<_>>>()?;
                saved.tracks.insert(p.id.clone(), tracks);
                self.clear_local(slot, p);
            }
        }
        Ok(saved)
    }
    pub(super) fn restore_slot_controls(
        &mut self,
        slot: &Slot,
        to: &Schema,
        binding: &mut Binding,
        mut restored: Dormant,
    ) -> Result<()> {
        for param in &to.parameters {
            if let Some(mut tracks) = restored.tracks.remove(&param.id) {
                ensure!(
                    tracks.len() == param.len(),
                    "Stored material controls do not match {}",
                    param.id
                );
                for (i, t) in tracks.drain(..).enumerate() {
                    self.group_control(slot, param, i, t.initial, Some(t))?;
                }
            }
        }
        binding.textures = restored.textures;
        Ok(())
    }
    pub(super) fn remap_slot(
        &mut self,
        slot: &Slot,
        old: &str,
        next: &str,
        from: &Schema,
        to: &Schema,
        pairs: &Correspondence<'_>,
    ) -> Result<()> {
        let mut binding = self.binding(&slot.id)?.context("Missing binding")?;
        let saved = self.take_slot_controls(slot, from, &mut binding)?;
        let mut restored = binding.retained.remove(next).unwrap_or_default();
        pairs.maps(&saved.textures, &mut restored.textures);
        let fits = |tracks: &[Track], param: &Input| {
            let valid = |x: f64| x >= param.min && x <= param.max;
            tracks
                .iter()
                .all(|t| valid(t.initial) && t.keys.iter().all(|k| valid(k.value)))
        };
        for (src, dst) in &pairs.values {
            if restored
                .tracks
                .get(&dst.id)
                .is_some_and(|tracks| !fits(tracks, src))
            {
                continue;
            }
            if let Some(tracks) = saved.tracks.get(&src.id) {
                if fits(tracks, dst) {
                    restored.tracks.insert(dst.id.clone(), tracks.clone());
                }
            } else {
                restored.tracks.remove(&dst.id);
            }
        }
        self.restore_slot_controls(slot, to, &mut binding, restored)?;
        binding.retained.insert(old.into(), saved);
        ensure!(
            binding.retained.len() <= 256,
            "This slot has too many previous shader layouts"
        );
        self.put_binding(slot, &binding)
    }
}

impl Project {
    /// Resolve both a newly created material and a reference to an existing
    /// material through this path. Absent local values keep following it.
    pub fn bind_slot(&self, l: &mut Layer, slot: &Slot, material: &str) -> Result<()> {
        l.editable()?;
        let mut binding = l.binding(&slot.id)?.unwrap_or_default();
        if material == binding.material {
            return Ok(());
        }
        if material.is_empty() {
            let prefix = format!("mat_{}_", slot.index);
            ensure!(
                !l.props
                    .iter()
                    .any(|(id, p)| id.starts_with(&prefix) && p.track.locked),
                "Unlock the slot's controls before removing its material"
            );
            l.order.retain(|k| !k.starts_with(&prefix));
            l.props.retain(|k, _| !k.starts_with(&prefix));
            return l.put_binding(slot, &Binding::default());
        }
        let new = self.material(material)?;
        let dest = self.surface_schema(&new.shader)?;
        if !binding.material.is_empty() {
            let old = self.material(&binding.material)?;
            if old.shader != new.shader {
                let origin = self.surface_schema(&old.shader)?;
                let pairs = Correspondence::between(&origin, &dest);
                l.remap_slot(slot, &old.shader, &new.shader, &origin, &dest, &pairs)?;
                binding = l
                    .binding(&slot.id)?
                    .context("Slot removed while changing shader")?;
            }
        }
        binding.material = material.into();
        l.put_binding(slot, &binding)
    }
    pub fn slot_patch(&self, l: &mut Layer, slot: &Slot, patch: &Value, tick: i32) -> Result<()> {
        l.editable()?;
        let mut binding = l
            .binding(&slot.id)?
            .context("Assign a material to this slot first")?;
        let material = self.material(&binding.material)?;
        let schema = self.surface_schema(&material.shader)?;
        patch_maps(self, &schema, &mut binding.textures, patch)?;
        for (k, value) in parameters(patch, "values")? {
            let input = schema.value(k)?;
            l.override_value(slot, input, value, tick, false)?;
        }
        for (key, _) in parameters(patch, "keys")? {
            let param = schema.value(key)?;
            if !l.overrides(slot, param) {
                l.override_value(slot, param, material.value(slot, param), tick, false)?;
            }
        }
        l.put_binding(slot, &binding)
    }
    pub fn assign_slot(&mut self, source: &str, owner: &str, slot_id: &str, id: &str) -> Result<()> {
        let mut l = self
            .source(source)
            .and_then(|sc| sc.layer(owner))
            .context("Choose a 3D model")?
            .clone();
        let slot = self.slot(&l, slot_id)?;
        self.bind_slot(&mut l, &slot, id)?;
        *self.source_mut(source)?.layer_mut(owner)? = l;
        Ok(())
    }
    pub fn edit_slot(
        &mut self,
        source: &str,
        owner: &str,
        slot_id: &str,
        patch: &Value,
        tick: i32,
    ) -> Result<()> {
        state::require_fields(patch, "values textures")?;
        let mut l = self
            .source(source)
            .and_then(|sc| sc.layer(owner))
            .context("Choose a 3D model")?
            .clone();
        let slot = self.slot(&l, slot_id)?;
        self.slot_patch(&mut l, &slot, patch, tick)?;
        *self.source_mut(source)?.layer_mut(owner)? = l;
        Ok(())
    }
    pub fn independent(
        &mut self,
        source: &str,
        owner: &str,
        slot_id: &str,
        title: Option<&str>,
    ) -> Result<String> {
        let l = self
            .source(source)
            .and_then(|sc| sc.layer(owner))
            .context("Choose a 3D model")?;
        l.editable()?;
        let slot = self.slot(l, slot_id)?;
        let base = l.slot_material(&slot.id).to_owned();
        let original = self
            .asset(&base)
            .context("This slot is using its original material")?;
        let fallback = format!(
            "{} copy",
            s(original, "name").chars().take(93).collect::<String>()
        );
        let new = self.new_material(title.unwrap_or(&fallback), "", Some(&base))?;
        self.assign_slot(source, owner, slot_id, &new)?;
        Ok(new)
    }
}
