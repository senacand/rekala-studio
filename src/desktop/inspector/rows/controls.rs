// SPDX-License-Identifier: MPL-2.0
//! Data-dependent editor choice and value formatting. Keep a choice's
//! stored number separate from its row index: routed slots can have gaps.
use super::*;

pub(super) enum Control<'a> {
    Number,
    Toggle,
    Options(&'a [serde_json::Value]),
    Destinations(Vec<(usize, &'a str)>),
}
impl<'a> Control<'a> {
    pub(super) fn choose(row: &Row<'a>, source: Option<&'a Source>) -> Self {
        if let Some(options) = source.and_then(|sc| sc.destinations(row.layer, row.key)) {
            return Self::Destinations(options);
        }
        let prop = row.prop;
        match prop.kind.as_str() {
            "toggle" => Self::Toggle,
            "integer" | "enum" | "choice" if !prop.choices().is_empty() => Self::Options(prop.choices()),
            _ => Self::Number,
        }
    }
    pub(super) fn is_choice(&self) -> bool {
        matches!(self, Self::Destinations(_) | Self::Options(_))
    }
    pub(super) fn entries(&self, row: &Row<'_>) -> Vec<Entry> {
        let option = |slot: usize, name: &str| {
            let current = slot == row.value.round() as usize;
            Entry::new(
                if current { Icon::Check } else { Icon::Blank },
                name,
                Action::SetNumber(row.layer.id.clone(), row.key.into(), slot as f64),
            )
        };
        match self {
            Self::Destinations(list) => list.iter().map(|&(slot, name)| option(slot, name)).collect(),
            Self::Options(choices) => choices
                .iter()
                .enumerate()
                .map(|(slot, item)| option(slot, item.as_str().unwrap_or("—")))
                .collect(),
            Self::Toggle | Self::Number => Vec::new(),
        }
    }
    pub(super) fn display(&self, row: &Row<'_>) -> String {
        let v = row.value;
        let slot = v.round() as usize;
        match self {
            Self::Toggle => if v > 0.5 { "On" } else { "Off" }.to_owned(),
            Self::Destinations(list) => list
                .iter()
                .find(|(id, _)| *id == slot)
                .map_or("Unavailable", |(_, name)| *name)
                .to_owned(),
            Self::Options(values) => values
                .get(slot)
                .and_then(|v| v.as_str())
                .unwrap_or("—")
                .to_owned(),
            Self::Number if row.layer.kind == "text" && row.key == "fontSize" && v == 0. => "Fit".to_owned(),
            Self::Number => format!("{}{}", value_str(v), row.unit()),
        }
    }
}

impl Row<'_> {
    fn unit(&self) -> &str {
        let (l, k, prop) = (self.layer, self.key, self.prop);
        if self.small && l.kind == "model" && rig::axis(k).is_some() {
            return "";
        }
        if matches!(k, "near" | "far" | "focusDistance" | "focusRange") {
            " m"
        } else if k == "defocus" {
            " px"
        } else if s(&prop.meta, "unit") == "EV" {
            " EV"
        } else if !s(&prop.meta, "unit").is_empty() {
            s(&prop.meta, "unit")
        } else if l.kind != "scene" && rig::axis(k).is_some_and(|(axis, _)| axis == "Rotation") {
            "°"
        } else if l.kind == "model" && is_shape(k) {
            "%"
        } else if k.ends_with("Db") {
            " dB"
        } else {
            ""
        }
    }
    pub(super) fn step(&self) -> f64 {
        let (l, k, prop) = (self.layer, self.key, self.prop);
        let cond = prop.kind.as_str();
        let span = prop.max - prop.min;
        if (k.starts_with("param_") || k.starts_with("material_") || k.starts_with("mat_")) && prop.step > 0.
        {
            prop.step
        } else if l.kind == "model" && is_joint(k) {
            if rig::axis(k).is_some_and(|(axis, _)| axis == "Rotation") {
                0.2
            } else {
                0.001
            }
        } else if l.kind == "model" && is_shape(k) {
            0.5
        } else if cond == "integer" {
            1.
        } else if cond == "angle" {
            0.5
        } else if span > 0. && span <= 4. {
            0.005
        } else if k == "fontSize" {
            0.5
        } else if span > 60. && span < 500. {
            0.1
        } else {
            0.01
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routed_options_keep_sparse_slot_ids() -> Result<()> {
        let layer = Catalog::load()?.create("camera", "Test", 120)?;
        let key = "fov";
        let mut row = Row::new(
            &layer,
            key,
            0,
            Rect::from_min_size(Pos2::ZERO, vec2(250., 22.)),
            false,
        )
        .context("Camera FOV")?;
        row.value = 5.;
        let choices = Control::Destinations(vec![(1, "First"), (5, "Last")]);
        assert_eq!(choices.display(&row), "Last");
        assert!(
            choices
                .entries(&row)
                .get(1)
                .is_some_and(|v| v.icon == Icon::Check && matches!(v.action, Action::SetNumber(_, _, 5.)))
        );
        row.value = 2.;
        assert_eq!(choices.display(&row), "Unavailable");
        Ok(())
    }
}
