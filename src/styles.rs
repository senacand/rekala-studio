// SPDX-License-Identifier: MPL-2.0
//! Presets are instructions for authoring ordinary keyframes and text properties.
use crate::{
    animation::{Key, MAX_TICKS},
    model::*,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

impl Layer {
    /// Add only missing surface tracks, preserving a previous placement's
    /// authored keys when an object moves between the canvas and 3D.
    pub fn projection_controls(&mut self) {
        let display = b(&self.meta, "sceneTexture");
        let plane = matches!(
            self.kind.as_str(),
            "imagePlane" | "text" | "image" | "video" | "scene" | "solid" | "ellipse" | "script2d" | "script"
        ) && s(&self.meta, "component") != "script3d";
        if !display && !plane {
            return;
        }
        if plane {
            for (key, title, start) in [
                ("lit", "Receive light", 0.),
                ("castShadow", "Cast shadows", 1.),
                ("subject", "FX subject", 0.),
            ] {
                if !self.props.contains_key(key) {
                    self.add_prop(key, title, start, 0., 1., "toggle");
                }
            }
            if !self.props.contains_key("renderLayer") {
                self.add_prop("renderLayer", "Render layer", 0., -32., 32., "integer");
            }
        }
        if display {
            if !self.props.contains_key("textureSlot") {
                self.add_prop(
                    "textureSlot",
                    "Texture slot",
                    if self.kind == "pack_phone" { 1. } else { -1. },
                    -1.,
                    127.,
                    "integer",
                );
            }
            if !self.props.contains_key("screenUnlit") {
                self.add_prop("screenUnlit", "Self-lit", 1., 0., 1., "toggle");
            }
            if !self.props.contains_key("screenAspect") {
                self.add_prop(
                    "screenAspect",
                    "Screen W / H",
                    if self.kind == "pack_phone" { 0.5625 } else { 0. },
                    0.,
                    32.,
                    "number",
                );
            }
            for (key, label, default) in [
                ("clipLeft", "Crop left", 0.),
                ("clipRight", "Crop right", 1.),
                ("clipTop", "Crop top", 0.),
                ("clipBottom", "Crop bottom", 1.),
                ("round", "Corner radius", 0.),
                ("feather", "Feather", 0.),
                ("flipX", "Flip horizontal", 0.),
                ("flipY", "Flip vertical", 0.),
            ] {
                if !self.props.contains_key(key) {
                    self.add_prop(
                        key,
                        label,
                        default,
                        0.,
                        1.,
                        if key.starts_with("flip") {
                            "toggle"
                        } else {
                            "number"
                        },
                    );
                }
            }
        }
        if (display
            || matches!(
                self.kind.as_str(),
                "image" | "imagePlane" | "video" | "scene" | "script2d" | "script"
            ))
            && !self.props.contains_key("surfaceFit")
        {
            self.add_control("surfaceFit",&json!({"label":"Framing","kind":"choice","options":["Fit","Fill","Stretch"],"start":if display{2}else{0},"min":0,"max":2,"step":1}),None);
        }
    }
    pub fn can_place(&self) -> bool {
        s(&self.meta, "component") != "script3d"
            && matches!(
                self.kind.as_str(),
                "text" | "image" | "video" | "scene" | "solid" | "ellipse" | "script2d" | "script"
            )
    }
    pub fn word_count(&self) -> usize {
        self.caption()
            .split(|ch: char| ch.is_whitespace() || ch == '\u{200b}' || ch == '|')
            .filter(|w| !w.is_empty())
            .count()
    }
    pub(crate) fn check_placeable(&self) -> Result<()> {
        self.editable()?;
        ensure!(self.can_place(), "This layer has a fixed placement");
        Ok(())
    }
    pub fn place(&mut self, world: bool) -> Result<()> {
        self.check_placeable()?;
        self.space = if world { "world" } else { "screen" }.into();
        if world {
            self.projection_controls();
        }
        self.meta_mut()["placement"] = json!(if world { "world" } else { "screen" });
        Ok(())
    }
    pub fn font(&mut self, family: &str) -> Result<()> {
        self.editable()?;
        ensure!(
            self.kind == "text" && family.chars().count() < 128 && !family.chars().any(char::is_control),
            "Choose a valid font family"
        );
        self.meta_mut()["fontFamily"] = json!(family);
        self.meta_mut()["fontId"] = json!("");
        Ok(())
    }
    pub fn style(&mut self, style: &Value, t: i32) -> Result<()> {
        self.editable()?;
        ensure!(self.kind == "text", "Select a text layer");
        let apply = |r: &mut Self, k: &str, val: &Value| -> Result<()> {
            ensure!(style_field(k), "Unexpected text style field {k}");
            if !r.props.contains_key(k) {
                return Ok(());
            }
            r.set(k, t, val.as_f64().context("Missing text style value")?)
        };
        if let Some(values) = style.get("values").and_then(Value::as_object) {
            for (k, val) in values {
                apply(self, k, val)?;
            }
        } else {
            let fields = arr(style, "fields");
            let values = arr(style, "values");
            ensure!(
                fields.len() == values.len() && !fields.is_empty(),
                "No text style settings"
            );
            for (k, v) in fields.iter().zip(values) {
                apply(self, k.as_str().context("Invalid text style")?, v)?;
            }
        }
        self.font(s(style, "family"))?;
        self.meta_mut()["fontId"] = json!(s(style, "fontId"));
        Ok(())
    }
    pub fn capture_style(&self, t: i32, name: &str) -> Result<Value> {
        ensure!(
            self.kind == "text" && valid_name(name) && name.chars().count() <= 60,
            "Select text and enter a style name"
        );
        let fields: Vec<_> = self.order.iter().filter(|k| style_field(k)).collect();
        let values: Vec<_> = fields.iter().map(|k| self.v(k, t, 0.)).collect();
        Ok(
            json!({"id":uid("style"),"title":name,"category":"Project","fields":fields,"values":values,
            "family":s(&self.meta,"fontFamily"),"fontId":s(&self.meta,"fontId")}),
        )
    }
    pub fn motion(&mut self, lib: &Catalog, code: &str, t: i32, duration: i32) -> Result<()> {
        self.motion_for(lib, code, t, duration, 16. / 9.)
    }
    pub fn motion_for(
        &mut self,
        lib: &Catalog,
        code: &str,
        t: i32,
        duration: i32,
        aspect: f64,
    ) -> Result<()> {
        self.timed_motion(lib, code, t, duration, aspect, &[])
    }
    pub fn timed_motion(
        &mut self,
        lib: &Catalog,
        code: &str,
        t: i32,
        duration: i32,
        aspect: f64,
        frames: &[i32],
    ) -> Result<()> {
        self.editable()?;
        let spec = lib.entry("motion", code).context("Unknown motion preset")?;
        ensure!(
            s(spec, "group") != "Text" || self.kind == "text",
            "Choose a text layer"
        );
        ensure!(
            t >= self.start && t < self.end() - 1,
            "Move the playhead inside the selected clip"
        );
        let length = if duration == 0 {
            int(spec, "ticks", 30)
        } else {
            duration
        }
        .min(self.end() - t - 1);
        ensure!((1..=MAX_TICKS).contains(&length), "Choose an animation duration");
        let a = self.v("opacity", t, 1.);
        let scale = self.v("scale", t, 1.);
        let travel = (0.12 + self.v("height", t, 1.) * scale * 0.33).min(0.44);
        let beyond = aspect + self.v("width", t, 1.) * scale * 0.52;
        let left = self.v("clipLeft", t, 0.);
        let right = self.v("clipRight", t, 1.);
        let words = self.word_count();
        let word = matches!(code, "wordFocus" | "wordReveal" | "wordKaraoke");
        if !frames.is_empty() {
            ensure!(
                word && frames.len() == words,
                "Supply one frame for each of the {words} words"
            );
            ensure!(
                frames.windows(2).all(|ab| ab[0] < ab[1]) && frames.iter().all(|&k| k >= t && k < self.end()),
                "Use increasing frames within the text layer"
            );
        }
        if word {
            ensure!(words > 0 && words <= 4096, "Enter between one and 4096 words");
            ensure!(
                length as usize + 1 >= words || !frames.is_empty(),
                "Choose at least one tick per word"
            );
        }
        if word || matches!(code, "typewriter" | "lineReveal" | "karaoke") {
            self.set(
                "readUnit",
                t,
                if word {
                    1.
                } else if code == "lineReveal" {
                    2.
                } else {
                    0.
                },
            )?;
            if !word || code == "wordReveal" {
                self.set("softness", t, 0.)?;
            }
            if code != "wordReveal" {
                self.set("currentOnly", t, if code == "wordFocus" { 1. } else { 0. })?;
            }
        }
        if code == "ink" {
            self.set("softness", t, 0.25)?;
        }
        for track in arr(spec, "tracks") {
            let k = match s(track, "label") {
                "Reveal" => "letters",
                "Karaoke" => "highlight",
                "Tracking" => "spacing",
                "Curve" => "arc",
                "Glow" => "glow",
                "Position X" => "x",
                "Position Y" => "y",
                "Rotation Y" => "ry",
                "Rotation Z" => "rz",
                "Scale" => "scale",
                "Opacity" => "opacity",
                "Crop left" => "clipLeft",
                "Crop right" => "clipRight",
                _ => bail!("Unknown preset channel"),
            };
            let start = self.start;
            let base = self.v(k, t, 0.);
            let prop = self.prop_mut(k)?;
            ensure!(!prop.track.locked, "{} is locked", prop.label);
            let finish = frames.last().copied().unwrap_or(t + length).max(t + length);
            ensure!(
                !prop
                    .track
                    .keys
                    .iter()
                    .any(|key| (t..=finish).contains(&key.frame)),
                "{} already has keys here. Move or remove the existing keys first.",
                prop.label
            );
            if word {
                let cue = |i: usize| {
                    frames
                        .get(i)
                        .copied()
                        .unwrap_or_else(|| t + ((i as i64 * i64::from(length + 1)) / words as i64) as i32)
                };
                let guard = if cue(0) > t {
                    Some(t)
                } else if t > start && prop.track.keys.is_empty() {
                    Some(start)
                } else {
                    None
                };
                if let Some(at) = guard {
                    let mut key = Key::new(at, 0.);
                    key.ease = "hold".into();
                    prop.track.put(key)?;
                }
                for i in 0..words {
                    let mut key = Key::new(cue(i), (i + 1) as f64 / words as f64);
                    key.ease = "hold".into();
                    prop.track.put(key)?;
                }
                continue;
            }
            for pair in arr(track, "points") {
                let u = pair
                    .get(0)
                    .and_then(Value::as_f64)
                    .context("Missing preset time")?
                    / n(spec, "ticks", 1.).max(1.);
                let v = pair
                    .get(1)
                    .and_then(Value::as_f64)
                    .context("Missing preset value")?;
                let val = match k {
                    "opacity" => a * v,
                    "scale" => scale * v,
                    "ry" | "rz" | "spacing" => base + v,
                    "x" if matches!(code, "slideLeft" | "slideRight") && u == 0. => v.signum() * beyond,
                    "x" => base + v,
                    "y" => {
                        base + match code {
                            "rise" if u == 0. => -travel,
                            "sink" if u >= 1. => -travel,
                            "drop" if u == 0. => travel * 1.8,
                            "bounce" if (u - 0.39).abs() < 0.06 => travel * 0.72,
                            _ => v - 0.01,
                        }
                    }
                    "clipLeft" | "clipRight" => left + (right - left) * v,
                    "glow" if v == 0. => base,
                    "arc" if u >= 1. => base,
                    _ => v,
                };
                let mut key = Key::new(t + (u * length as f64).round() as i32, val);
                key.ease = s(track, "curve").to_owned();
                prop.track.put(key)?;
            }
        }
        Ok(())
    }
}
fn style_field(k: &str) -> bool {
    "r g b fillOpacity weight spacing italic underline strike capital stroke backR backG backB shadow shadeR shadeG shadeB shadowX shadowY shadowBlur plate boxR boxG boxB round padX padY gradient gradientAngle endR endG endB glow glowSize glowR glowG glowB accentR accentG accentB fontSize leading align wrap arc softness".split_whitespace().any(|s|s==k)
}
impl Project {
    pub fn style<'a>(&'a self, lib: &'a Catalog, id: &str) -> Result<&'a Value> {
        arr(&self.seq, "textStyles")
            .iter()
            .find(|v| s(v, "id") == id)
            .or_else(|| lib.entry("styles", id))
            .context("Style not found")
    }
    pub fn save_style(&mut self, style: Value) {
        let mut styles = arr(&self.seq, "textStyles").to_vec();
        styles.push(style);
        Arc::make_mut(&mut self.seq)["textStyles"] = Value::Array(styles);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_are_editable() -> Result<()> {
        let c = Catalog::load()?;
        let orig = c.create("text", "Go go go!", 200)?;
        for style in c.all("styles") {
            let mut l = orig.clone();
            l.style(style, 0)?;
            assert_eq!(l.caption(), orig.caption());
        }
        for motion in c.all("motion") {
            let mut l = orig.clone();
            l.motion(&c, s(motion, "id"), 10, 45)?;
            assert!(l.props.values().any(|p| p.track.keys.len() >= 2));
            assert_eq!(l.caption(), orig.caption());
        }
        Ok(())
    }
}
