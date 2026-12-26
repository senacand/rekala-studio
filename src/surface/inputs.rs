// SPDX-License-Identifier: MPL-2.0
//! Shader declarations become both WGSL accessors and the controls used by the
//! inspector, document compiler and MCP. The GPU ABI keeps one scalar per lane.
use super::*;
use std::fmt::Write;
pub const LIMIT: usize = 8;
pub const MAPS: [&str; 5] = [
    "baseColorTexture",
    "normalTexture",
    "metallicRoughnessTexture",
    "emissiveTexture",
    "occlusionTexture",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Input {
    pub id: String,
    pub label: String,
    pub role: String,
    pub description: String,
    pub kind: String,
    pub default: Value,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextureInput {
    pub id: String,
    pub label: String,
    pub role: String,
    pub description: String,
    pub default: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Schema {
    pub textures: Vec<TextureInput>,
    pub parameters: Vec<Input>,
}
pub fn identifier(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn names(v: &Value) -> Result<(String, String, String, String)> {
    let id = s(v, "id");
    ensure!(
        identifier(id),
        "Choose a short input ID using letters, digits or underscores. Received {id:?}"
    );
    let role = v
        .get("role")
        .map(|x| x.as_str().context("Use a role name"))
        .transpose()?
        .unwrap_or(id);
    ensure!(identifier(role), "Invalid role for {id}");
    let title = v.get("label").and_then(Value::as_str).unwrap_or(id);
    let help = v
        .get("description")
        .or_else(|| v.get("help"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    ensure!(
        valid_name(title) && help.chars().count() <= 350,
        "Shorten the label or description of {id}"
    );
    Ok((
        id.to_string(),
        title.to_string(),
        role.to_string(),
        help.to_string(),
    ))
}
impl TextureInput {
    pub fn fallback(&self) -> &'static str {
        match self.role.as_str() {
            "normalTexture" => "flatNormal",
            "emissiveTexture" => "white",
            _ => "white",
        }
    }
    fn parse(v: &Value) -> Result<Self> {
        let (id, label, role, description) = names(v)?;
        let default = if let Some(x) = v.get("default") {
            x.as_str()
                .context("A texture default is source, white, black, transparent or flatNormal")?
        } else if MAPS.contains(&role.as_str()) {
            "source"
        } else {
            "white"
        };
        ensure!(
            texture_default(default),
            "Unknown texture default {default:?} on {id}"
        );
        Ok(Self {
            id,
            label,
            role,
            description,
            default: default.into(),
        })
    }
}
pub fn texture_default(x: &str) -> bool {
    matches!(x, "source" | "white" | "black" | "flatNormal" | "transparent")
}
impl Input {
    pub fn len(&self) -> usize {
        self.default.as_array().map_or(1, Vec::len)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn component(&self, i: usize) -> String {
        if self.len() == 1 {
            self.id.clone()
        } else {
            format!(
                "{}_{}",
                self.id,
                ["r", "g", "b", "a"].get(i).copied().unwrap_or("x")
            )
        }
    }
    pub fn label_at(&self, i: usize) -> String {
        if self.len() == 1 {
            self.label.clone()
        } else {
            format!(
                "{} {}",
                self.label,
                ["red", "green", "blue", "alpha"].get(i).copied().unwrap_or("")
            )
        }
    }
    pub fn scalar(&self, v: &Value, i: usize) -> Result<f64> {
        let part = if self.len() > 1 {
            v.get(i).context("Expected a color component")?
        } else {
            v
        };
        let x = match part {
            Value::Bool(x) if self.kind == "toggle" => f64::from(*x),
            Value::String(x) if !self.options.is_empty() => self
                .options
                .iter()
                .position(|y| y == x)
                .with_context(|| format!("Choose one of {}", self.options.join(", ")))?
                as f64,
            x => x
                .as_f64()
                .with_context(|| format!("Expected a number for {}", self.id))?,
        };
        ensure!(
            x.is_finite() && x >= self.min && x <= self.max,
            "{} must be between {} and {}",
            self.id,
            self.min,
            self.max
        );
        if matches!(self.kind.as_str(), "integer" | "toggle" | "choice" | "enum") {
            ensure!(x.fract() == 0., "Use a whole number for {}", self.id);
        }
        Ok(x)
    }
    pub fn normalize(&self, v: &Value) -> Result<Value> {
        if self.len() == 1 {
            return Ok(json!(self.scalar(v, 0)?));
        }
        ensure!(
            v.as_array().is_some_and(|a| a.len() == self.len()),
            "{} expects an array of {} color channels",
            self.id,
            self.len()
        );
        Ok(json!(
            (0..self.len())
                .map(|i| self.scalar(v, i))
                .collect::<Result<Vec<_>>>()?
        ))
    }
    pub fn param(&self, i: usize) -> Result<Value> {
        let default = self.scalar(&self.default, i)?;
        Ok(
            json!({"id":self.component(i),"label":self.label_at(i),"kind":if self.kind=="color"{"number"}else{self.kind.as_str()},
            "min":self.min,"max":self.max,"step":self.step,"default":default,"start":default,
            "options":self.options,"help":self.description,"surfaceInput":self.id,"role":self.role}),
        )
    }
    pub fn compatible(&self, other: &Self) -> bool {
        self.kind == other.kind && self.len() == other.len() && self.options == other.options
    }
    fn parse(v: &Value) -> Result<Self> {
        let (id, label, role, description) = names(v)?;
        let options = if let Some(opts) = v.get("options").or_else(|| v.get("choices")) {
            serde_json::from_value::<Vec<String>>(opts.clone()).context("Use text choices")?
        } else {
            vec![]
        };
        let kind = match s(v, "kind") {
            "" if options.is_empty() => "number",
            "" => "choice",
            k => k,
        };
        let (min, max, step) = match kind {
            "choice" | "enum" => {
                ensure!(
                    (2..=64).contains(&options.len()) && options.iter().all(|x| valid_name(x)),
                    "Give {id} between 2 and 64 choices"
                );
                (0., (options.len() - 1) as f64, 1.)
            }
            "toggle" => (0., 1., 1.),
            "color" => (n(v, "min", 0.), n(v, "max", 1.), 0.005),
            "number" | "integer" | "angle" => (
                n(v, "min", -1e6),
                n(v, "max", 1e6),
                if kind == "integer" { 1. } else { 0.005 },
            ),
            _ => bail!("Unsupported surface control {kind} on {id}"),
        };
        let step = n(v, "step", step);
        ensure!(
            min < max && step > 0. && min >= -1e30 && max <= 1e30,
            "Invalid range for {id}"
        );
        let default = v
            .get("default")
            .or_else(|| v.get("start"))
            .or_else(|| v.get("value"))
            .cloned()
            .unwrap_or_else(|| {
                if kind == "color" {
                    json!([1., 1., 1., 1.])
                } else {
                    json!(0.)
                }
            });
        ensure!(
            if kind == "color" {
                default.as_array().is_some_and(|a| matches!(a.len(), 3 | 4))
            } else {
                !default.is_array()
            },
            "Give {id} a compatible default. Colors use three or four channels"
        );
        let mut value = Self {
            id,
            label,
            role,
            description,
            kind: kind.to_string(),
            default,
            min,
            max,
            step,
            options,
        };
        value.default = value.normalize(&value.default)?;
        Ok(value)
    }
}

impl Schema {
    pub fn parse(meta: &Value) -> Result<Self> {
        let mut out = Self::default();
        let mut ids = BTreeSet::new();
        for key in ["textures", "parameters"] {
            ensure!(
                meta.get(key).is_none_or(Value::is_array),
                "{key} must be an array of inputs"
            );
        }
        let mut lanes = 0;
        for item in arr(meta, "parameters") {
            let slot = Input::parse(item)?;
            lanes += slot.len();
            ensure!(lanes <= 128, "Surface controls can use up to 128 scalar channels");
            ensure!(ids.insert(slot.id.clone()), "Repeated material input {}", slot.id);
            if slot.len() > 1 {
                for i in 0..slot.len() {
                    let name = slot.component(i);
                    ensure!(
                        identifier(&name) && ids.insert(name.clone()),
                        "Invalid or repeated color component {name}"
                    );
                }
            }
            out.parameters.push(slot);
        }
        ensure!(
            arr(meta, "textures").len() <= LIMIT,
            "A Surface Rekala Look can declare up to {LIMIT} textures"
        );
        for item in arr(meta, "textures") {
            let map = TextureInput::parse(item)?;
            ensure!(ids.insert(map.id.clone()), "Repeated material input {}", map.id);
            out.textures.push(map);
        }
        Ok(out)
    }
    pub fn value(&self, id: &str) -> Result<&Input> {
        self.parameters.iter().find(|x| x.id == id).with_context(|| {
            format!(
                "Unknown value {id:?}. Available values: {}",
                self.parameters
                    .iter()
                    .map(|x| x.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
    }
    pub fn texture(&self, id: &str) -> Result<&TextureInput> {
        self.textures.iter().find(|x| x.id == id).with_context(|| {
            format!(
                "Unknown texture {id:?}. Available textures: {}",
                self.textures
                    .iter()
                    .map(|x| x.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
    }
    pub fn base_map(&self) -> Option<&TextureInput> {
        self.textures.iter().find(|x| x.role == "baseColorTexture")
    }
    pub(crate) fn implicit_base(&mut self) -> Result<()> {
        if self.base_map().is_none() {
            ensure!(
                !self.parameters.iter().any(|x| x.id == "baseColorTexture"),
                "baseColorTexture is reserved for the albedo sampler"
            );
            self.textures.push(TextureInput::parse(
                &json!({"id":"baseColorTexture","label":"Base color texture","default":"source"}),
            )?);
        }
        Ok(())
    }
}

pub(crate) fn declare(meta: &mut Value, code: &mut String) -> Result<Schema> {
    let schema = Schema::parse(meta)?;
    let mut controls = vec![];
    for p in &schema.parameters {
        for i in 0..p.len() {
            controls.push(p.param(i)?);
        }
        if p.len() > 1 {
            let fields = (0..p.len())
                .map(|i| format!("param_{}()", p.component(i)))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(
                code,
                "fn param_{}()->vec{}f{{return vec{}f({fields});}}",
                p.id,
                p.len(),
                p.len()
            )?;
        }
    }
    for (i, input) in schema.textures.iter().enumerate() {
        let key = &input.id;
        writeln!(
            code,
            "@group(0) @binding({}) var mv_map_{key}:texture_2d<f32>;",
            11 + i
        )?;
        writeln!(
            code,
            "fn uv_{key}(v:Surface)->vec2f{{return surface_uv(v,{i}u);}}"
        )?;
        writeln!(
            code,
            "fn sample_{key}(v:Surface)->vec4f{{return tex_{key}(uv_{key}(v));}}"
        )?;
        writeln!(
            code,
            "fn tex_{key}(uv:vec2f)->vec4f{{return textureSampleLevel(mv_map_{key},linear_filter,uv,0.);}}"
        )?;
    }
    meta["parameters"] = Value::Array(controls);
    Ok(schema)
}
