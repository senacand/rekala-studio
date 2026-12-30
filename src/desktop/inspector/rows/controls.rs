// SPDX-License-Identifier: MPL-2.0
//! Data-dependent editor choice and value formatting. Keep a choice's
//! stored number separate from its row index: routed slots can have gaps.
use super::*;

pub(super) enum Choice {
    Search,
    Pending,
    Custom,
    Value(f64),
}

pub(super) enum Control<'a> {
    Number,
    Toggle,
    Options(&'a [serde_json::Value]),
    Presets(&'a [serde_json::Value]),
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
            "integer" | "number" if !arr(&prop.meta, "presets").is_empty() => {
                Self::Presets(arr(&prop.meta, "presets"))
            }
            _ => Self::Number,
        }
    }
    pub(super) fn is_choice(&self) -> bool {
        matches!(self, Self::Destinations(_) | Self::Options(_) | Self::Presets(_))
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

            Self::Toggle | Self::Number | Self::Presets(_) => Vec::new(),
        }
    }
    /// Inline lists stay next to the trigger. Long lists and routing
    /// destinations still open the editor's searchable menu.
    pub(super) fn inline(&self, row: &Row<'_>, kit: &Kit, ui: &mut Ui, trigger: &Response) -> Choice {
        use rekala_ui::metrics::{CHOICE_WIDTH, INLINE_CHOICES};
        let changed = match self {
            Self::Options(options) if options.len() <= INLINE_CHOICES => {
                let items = options
                    .iter()
                    .enumerate()
                    .map(|(index, value)| (index, value.as_str().unwrap_or("—")));
                kit.select_popup(ui, trigger, CHOICE_WIDTH, row.value.round() as usize, items)
                    .map(|index| index as f64)
            }
            Self::Presets(presets) => {
                let valid = |p: &serde_json::Value| {
                    p["value"]
                        .as_f64()
                        .filter(|v| (row.prop.min..=row.prop.max).contains(v) && !s(p, "label").is_empty())
                };
                let selected = presets
                    .iter()
                    .position(|p| valid(p).is_some_and(|v| (v - row.value).abs() < 1e-8))
                    .unwrap_or(usize::MAX);
                let labels = presets
                    .iter()
                    .map(|p| valid(p).map(|value| (s(p, "label"), value_str(value))))
                    .collect::<Vec<_>>();
                let items = labels
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| p.as_ref().map(|(text, v)| (i, *text, v.as_str())))
                    .chain(std::iter::once((presets.len(), "Custom…", "")));
                match kit.select_details(ui, trigger, CHOICE_WIDTH, selected, items) {
                    Some(i) if i == presets.len() => {
                        return Choice::Custom;
                    }
                    Some(i) => presets.get(i).and_then(valid),
                    None => None,
                }
            }
            _ => return Choice::Search,
        };
        changed.map_or(Choice::Pending, Choice::Value)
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
            Self::Presets(presets) => presets
                .iter()
                .find(|item| item["value"].as_f64().is_some_and(|p| (v - p).abs() < 1e-8))
                .and_then(|p| p["label"].as_str())
                .map_or_else(|| format!("Custom ({})", value_str(v)), str::to_owned),
            Self::Number if amount::percent(row.prop) => format!("{}%", row.input_value()),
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
        if amount::percent(prop) {
            span / 200.
        } else if (k.starts_with("param_") || k.starts_with("material_") || k.starts_with("mat_"))
            && prop.step > 0.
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
    fn presentation_units_keep_existing_tracks_and_precise_entry() -> Result<()> {
        let layer = Catalog::load()?.effect("motionBlur", "test", 60)?;
        let new = |key, w, small| {
            Row::new(
                &layer,
                key,
                0,
                Rect::from_min_size(Pos2::ZERO, vec2(w, 26.)),
                small,
                |_| 32.,
            )
            .context("Missing row")
        };
        for (key, expected) in [("shutter", 180.), ("strength", 0.5)] {
            for (width, small, slider) in [
                (262., false, true),
                (220., false, true),
                (194., false, false),
                (133., false, false),
                (198., true, false),
            ] {
                let mut row = new(key, width, small)?;
                assert_eq!(row.rail.is_some(), slider);
                if let Some(track) = row.rail {
                    assert!(
                        track.width() >= rekala_ui::metrics::ADJUSTMENT_TRACK
                            && row.name.right() < track.left()
                            && track.right() < row.entry.left()
                            && row.entry.right() < row.keyframe.left()
                    );
                }
                assert_eq!(row.parse_input("50"), Some(expected));
                assert_eq!(row.parse_input("50,0 %"), Some(expected));
                assert!(row.parse_input("NaN").is_none());
                row.value = expected;
                assert_eq!(Control::choose(&row, None).display(&row), "50%");
                assert_eq!(row.step(), expected / 100.);
            }
        }
        let mut quality = new("samples", 250., false)?;
        let control = Control::choose(&quality, None);
        assert_eq!(control.display(&quality), "Balanced");
        quality.value = 21.;
        assert_eq!(control.display(&quality), "Custom (21)");
        let direction = new("direction", 250., false)?;
        assert_eq!(Control::choose(&direction, None).display(&direction), "Both");
        Ok(())
    }
    #[test]
    fn amount_controls_are_semantic_and_keep_native_input_units() -> Result<()> {
        let book = Catalog::load()?;
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(262., 26.));
        for (name, key, rail) in [
            ("text", "opacity", true),
            ("text", "letters", true),
            ("text", "softness", true),
            ("text", "highlight", true),
            ("text", "fontSize", false),
            ("camera", "outOpacity", true),
            ("camera", "fov", false),
            ("image", "clipLeft", false),
            ("image", "feather", true),
            ("directional", "shadowStrength", true),
            ("spot", "coneSoft", true),
            ("output", "backgroundAlpha", true),
            ("output", "r", false),
        ] {
            let layer = book.create(name, "Test", 60)?;
            let row = Row::new(&layer, key, 0, rect, false, |_| 61.)
                .with_context(|| format!("Missing {name}.{key}"))?;
            assert_eq!(row.rail.is_some(), rail, "{name}.{key}");
        }
        let mut layer = book.effect("vignette", "target", 60)?;
        assert!(amount::adjustment(
            &layer,
            "softness",
            layer.prop("softness").context("Softness")?
        ));
        layer.set("strength", 0, 0.5)?;
        let read = |layer: &Layer, width| {
            let row = Row::new(layer, "strength", 0, rect, false, |_| width).context("Amount")?;
            assert_eq!(row.parse_input("0.512"), Some(0.512));
            assert_eq!(row.input_value(), "0.5");
            assert_eq!(Control::choose(&row, None).display(&row), "0.5");
            Ok::<_, anyhow::Error>(row.rail.is_some())
        };
        assert!(read(&layer, 62.)?);
        assert!(!read(&layer, 155.)?);
        layer.locked = true;
        assert!(!read(&layer, 62.)?);
        Ok(())
    }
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
            |_| 70.,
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
