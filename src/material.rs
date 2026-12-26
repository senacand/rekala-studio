// SPDX-License-Identifier: MPL-2.0
//! Project-local material data. An MVL1 header is read without loading the
//! executable Unity payload. Unity materials are data, including texture GUIDs.
use crate::model::{arr, relative, resolve, s};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{Read, Seek},
    path::{Path, PathBuf},
    sync::Arc,
};
mod images;
pub mod legacy;
pub mod portable;
const MAX: u64 = 2 * 1024 * 1024;
pub fn header(file: &Path) -> Result<Value> {
    Ok(open(file)?.0)
}
fn open(file: &Path) -> Result<(Value, images::Bank)> {
    let mut f = fs::File::open(file)?;
    let mut magic = [0; 4];
    f.read_exact(&mut magic)?;
    let mut bytes = vec![];
    if &magic == b"MVL1" {
        if let Some(source) = legacy::sdk_source(&mut f)? {
            return Ok((portable::manifest(source)?, images::Bank::default()));
        }
        let mut n = [0; 4];
        f.read_exact(&mut n)?;
        let n = u32::from_le_bytes(n);
        ensure!((1..=MAX as u32).contains(&n), "Invalid Rekala Look header");
        bytes.resize(n as usize, 0);
        f.read_exact(&mut bytes)?;
    } else {
        ensure!(f.metadata()?.len() <= MAX, "Oversized Rekala Look file");
        f.rewind()?;
        f.read_to_end(&mut bytes)?;
    }
    let raw = std::str::from_utf8(&bytes)?.trim_start_matches('\u{feff}');
    if &magic != b"MVL1" && raw.trim_start().starts_with("//") {
        return Ok((portable::manifest(raw)?, images::Bank::default()));
    }
    let value: Value = serde_json::from_str(raw).context("Invalid Rekala Look manifest")?;
    ensure!(value.is_object(), "Missing look manifest");
    let images = images::Bank::read(&mut f, &value, &magic == b"MVL1")?;
    Ok((value, images))
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Material {
    pub shader: String,
    pub name: String,
    pub values: BTreeMap<String, f32>,
    pub colors: BTreeMap<String, [f32; 4]>,
    pub textures: BTreeMap<String, String>,
    pub uv: BTreeMap<String, [f32; 4]>,
}
impl Material {
    pub fn scalar(&self, key: &str, fallback: f32) -> f32 {
        self.values.get(key).copied().unwrap_or(fallback)
    }
    pub fn color(&self, key: &str, fallback: [f32; 4]) -> [f32; 4] {
        self.colors.get(key).copied().unwrap_or(fallback)
    }
    pub fn texture(&self, name: &str) -> Option<&str> {
        self.textures.get(name).map(String::as_str)
    }
    pub fn toon(&self) -> bool {
        self.shader.starts_with("lilToon/") || self.shader == "lilToon"
    }
    pub fn outline(&self) -> bool {
        self.shader.contains("Outline")
    }
    pub fn parse(raw: &str, paths: &HashMap<String, String>) -> Result<Self> {
        let mut m = Self::default();
        let mut key = String::new();
        for line in raw.lines() {
            let line = line.trim();
            let Some((k, val)) = line.split_once(':') else {
                continue;
            };
            let val = val.trim();
            match k {
                "m_Name" => m.name = val.to_string(),
                "m_Shader" => {
                    let id = guid(val).context("Missing shader id")?;
                    m.shader = match id {
                        "df12117ecd77c31469c224178886498e" => "lilToon",
                        "efa77a80ca0344749b4f19fdd5891cbe" => "lilToon/Outline",
                        "165365ab7100a044ca85fc8c33548a62" => "lilToon/Transparent",
                        _ => paths.get(id).map(String::as_str).unwrap_or(id),
                    }
                    .into()
                }
                "m_Texture" if !key.is_empty() => {
                    if let Some(p) = guid(val).and_then(|guid| paths.get(guid)) {
                        m.textures.insert(key.clone(), p.clone());
                    }
                }
                "m_Scale" | "m_Offset" if !key.is_empty() => {
                    let [x, y] = vector(val)?;
                    let v = m.uv.entry(key.clone()).or_insert([1., 1., 0., 0.]);
                    let i = if k == "m_Scale" { 0 } else { 2 };
                    v[i] = x;
                    v[i + 1] = y;
                }
                _ => {
                    let Some(name) = k.strip_prefix("- ").filter(|v| v.starts_with('_')) else {
                        continue;
                    };
                    key = name.to_string();
                    if val.is_empty() {
                        continue;
                    }
                    if val.starts_with('{') {
                        let c = vector(val)?;
                        m.colors.insert(key.clone(), c);
                    } else if let Ok(v) = val.parse::<f32>() {
                        ensure!(v.is_finite(), "Invalid value for {key}");
                        m.values.insert(key.clone(), v);
                    }
                }
            }
        }
        ensure!(!m.shader.is_empty(), "Missing material shader");
        Ok(m)
    }
}
fn guid(raw: &str) -> Option<&str> {
    raw.split_once("guid:")?
        .1
        .trim()
        .split([',', '}', ' '])
        .next()
        .filter(|k| k.len() == 32 && k.chars().all(|c| c.is_ascii_hexdigit()))
}
fn vector<const N: usize>(raw: &str) -> Result<[f32; N]> {
    let mut out = [0.; N];
    let mut parts = raw.trim_matches(['{', '}']).split(',');
    for v in &mut out {
        let (_, raw) = parts
            .next()
            .and_then(|k| k.split_once(':'))
            .context("Short material vector")?;
        *v = raw.trim().parse::<f32>()?;
        ensure!(v.is_finite(), "Invalid material vector");
    }
    Ok(out)
}
// Identify lilToon derivatives from the pipeline contract, not a project name
// or shader GUID. Only recognize features the native implementation supports.
fn shader_family(source: &str) -> Option<&'static str> {
    let includes = |name: &str| {
        source
            .lines()
            .any(|line| line.trim_start().starts_with("#include") && line.contains(name))
    };
    if !includes("lil_pass_forward.hlsl") {
        return None;
    }
    let custom_color = source.contains("LIL_REQUIRE_APP_COLOR")
        && source.contains("LIL_CUSTOM_VERT_COPY")
        && source.contains("input.color.rgb")
        && source.contains("OVERRIDE_MAIN")
        && source.contains("GammaToLinearSpace(");
    if source.contains("OVERRIDE_MAIN") && !custom_color {
        return None;
    }
    if custom_color {
        return Some("lilToon/VertexColor");
    }
    if source.contains("LIL_OUTLINE") && source.contains("FORWARD_OUTLINE") {
        return Some("lilToon/Outline");
    }
    if source.contains("LIL_RENDER") && source.contains("Transparent") {
        return Some("lilToon/Transparent");
    }
    Some("lilToon")
}
fn meta_index(root: &Path, base: &Path) -> Result<HashMap<String, String>> {
    let mut paths = HashMap::new();
    let mut todo = vec![base.join("Assets")];
    let mut count = 0;
    while let Some(dir) = todo.pop() {
        let canon = dir.canonicalize()?;
        ensure!(canon.starts_with(root), "Material directory outside the project");
        for item in fs::read_dir(dir)? {
            let item = item?;
            count += 1;
            ensure!(count <= 65_536, "Too many material files");
            let p = item.path();
            let ty = item.file_type()?;
            if ty.is_dir() {
                todo.push(p);
                continue;
            }
            if !ty.is_file() || p.extension().is_none_or(|x| x != "meta") {
                continue;
            }
            let mut bytes = vec![];
            fs::File::open(&p)?.take(1024).read_to_end(&mut bytes)?;
            if let Some(id) = guid(&String::from_utf8_lossy(&bytes).replace(['\r', '\n'], " ")) {
                let name = p.with_extension("");
                let rel = name.strip_prefix(root)?.to_string_lossy().replace('\\', "/");
                paths.insert(id.into(), rel);
            }
        }
    }
    Ok(paths)
}
pub struct Look {
    pub header: Value,
    pub materials: Vec<Material>,
    pub path: PathBuf,
    images: images::Bank,
}
impl Look {
    pub(crate) fn image_digest(&self, id: &str) -> Result<&str> {
        self.images.digest(id)
    }
    pub fn embedded_image(&self, id: &str) -> Result<image::RgbaImage> {
        self.images.load(&self.path, id)
    }
}
#[derive(Default)]
pub struct Library {
    loaded: HashMap<PathBuf, Arc<Look>>,
    metadata: HashMap<PathBuf, HashMap<String, String>>,
}
impl Library {
    pub fn read(&mut self, root: &Path, path: &str) -> Result<Arc<Look>> {
        let canonical = root.canonicalize()?;
        let file = resolve(&canonical, path)?;
        if let Some(x) = self.loaded.get(&file) {
            return Ok(x.clone());
        }
        let (header, images) = open(&file)?;
        let mut materials = vec![];
        for val in arr(&header, "materials") {
            ensure!(materials.len() < 512, "Too many materials");
            if val.is_object() {
                materials.push(serde_json::from_value(val.clone())?);
                continue;
            }
            let Some(rel) = val.as_str() else { continue };
            let rel = relative(rel)?;
            let base = ["Source/Materials", "Source", ""]
                .iter()
                .map(|r| canonical.join(r))
                .find(|r| r.join(&rel).is_file());
            let Some(base) = base else { continue };
            let path = base.join(&rel).canonicalize()?;
            ensure!(
                path.starts_with(&canonical) && path.metadata()?.len() <= MAX,
                "Material path is outside this project or too large"
            );
            if !self.metadata.contains_key(&base) {
                self.metadata.insert(base.clone(), meta_index(&canonical, &base)?);
            }
            let paths = self.metadata.get(&base).context("Missing texture metadata")?;
            let raw = fs::read_to_string(&path)?;
            let mut parsed =
                Material::parse(&raw, paths).with_context(|| format!("Reading {}", path.display()))?;
            if parsed.shader.ends_with(".shader")
                && let Ok(file) = resolve(&canonical, &parsed.shader)
                && file.metadata()?.len() <= MAX
                && let Ok(program) = fs::read_to_string(file)
                && let Some(family) = shader_family(&program)
            {
                parsed.shader = family.to_owned();
            }
            materials.push(parsed);
        }
        if s(&header, "kind") == "unity" || s(&header, "kind") == "lilToon" {
            ensure!(
                !materials.is_empty() && materials.len() == arr(&header, "materials").len(),
                "This Unity material needs its .mat files under Source/Materials or a portable Rekala Look export"
            );
        }
        let look = Arc::new(Look {
            path: file.clone(),
            header,
            materials,
            images,
        });
        self.loaded.insert(file, look.clone());
        Ok(look)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vertex_color_variant() {
        let variant = "#include \"lil_pass_forward.hlsl\"\n#define LIL_REQUIRE_APP_COLOR\n#define LIL_CUSTOM_VERT_COPY input.color.rgb\n#define OVERRIDE_MAIN GammaToLinearSpace(input.color)";
        assert_eq!(shader_family(variant), Some("lilToon/VertexColor"));
        assert_eq!(
            shader_family("#include \"lil_pass_forward.hlsl\"\n#define OVERRIDE_MAIN Apply()"),
            None
        );
        assert_eq!(shader_family("Shader \"Unrelated\""), None);
    }
    #[test]
    fn parses_slot_and_mask() -> Result<()> {
        let map = HashMap::from([("a".repeat(32), "Textures/Face.png".into())]);
        let m = Material::parse(
            "m_Shader: {guid: efa77a80ca0344749b4f19fdd5891cbe}\n- _MainTex:\n  m_Texture: {guid: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa}\n  m_Offset: {x: 0.3, y: 0.1}\n- _UseShadow: 1\n- _Color: {r: 0.5, g: 1, b: 0, a: 1}",
            &map,
        )?;
        assert!(m.toon() && m.outline());
        assert_eq!(m.texture("_MainTex"), Some("Textures/Face.png"));
        assert_eq!(m.uv.get("_MainTex"), Some(&[1., 1., 0.3, 0.1]));
        assert_eq!(m.scalar("_UseShadow", 0.), 1.);
        assert_eq!(m.color("_Color", [0.; 4]), [0.5, 1., 0., 1.]);
        Ok(())
    }
}
