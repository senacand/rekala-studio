// SPDX-License-Identifier: MPL-2.0
//! One-time conversion of source-backed HLSL looks. Neither Unity bundles
//! nor project scripts run. A rebuilt shader is private to this project path.
use super::*;
use crate::model::{Project, b};
use anyhow::bail;
use sha2::{Digest, Sha256};
use std::process::{Command, Stdio};

/// Original, published SDK downloads have portable source equivalents.
/// Identify the entire file. Matching a file name, material path or declared
/// project hash alone would replace a user's customized shader.
pub(super) fn sdk_source(reader: &mut fs::File) -> Result<Option<&'static str>> {
    const NEWS: &str = include_str!("../../sdk/looks/newsprint.rekalalook");
    // Filter by size before any extra read. Third-party AssetBundles can
    // contain many megabytes of textures.
    if reader.metadata()?.len() != 9349 {
        return Ok(None);
    }
    let pos = reader.stream_position()?;
    reader.rewind()?;
    let mut sha = Sha256::new();
    std::io::copy(&mut reader.take(9350), &mut sha)?;
    reader.seek(std::io::SeekFrom::Start(pos))?;
    Ok(match format!("{:x}", sha.finalize()).as_str() {
        "7f0a82257f124fbb9677546ae7f7915f9f9cbfa7de9a6676b22fd9c6d46e38c1" => Some(NEWS),
        _ => None,
    })
}
pub fn supported(a: &Value) -> bool {
    b(a, "gpu") && crate::media::formats::LOOK.matches(s(a, "path")) && s(a, "scriptType") != "unity"
}
fn cache(root: &Path) -> Option<PathBuf> {
    let cache = std::env::var_os("REKALA_STUDIO_CACHE_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            directories::ProjectDirs::from("org", "Rekala Studio", "Rekala Studio")
                .map(|d| d.cache_dir().into())
        })?;
    let id = Sha256::digest(root.canonicalize().ok()?.as_os_str().as_encoded_bytes());
    Some(cache.join("looks-v3").join(format!("{id:x}")))
}
fn digest_ok(key: &str) -> bool {
    key.len() == 64 && key.bytes().all(|c| c.is_ascii_hexdigit())
}
pub fn compiled(root: &Path, digest: &str) -> Option<PathBuf> {
    if !digest_ok(digest) {
        return None;
    }
    let key = format!("{digest}.json");
    cache(root)
        .and_then(|base| resolve(&base, &key).ok())
        .or_else(|| {
            std::env::var_os("REKALA_STUDIO_SHADER_CACHE")
                .and_then(|base| resolve(Path::new(&base), &key).ok())
        })
        .or_else(|| resolve(root, &format!(".rekala/wgpu/{key}")).ok())
        .or_else(|| resolve(root, &format!(".mvstudio/wgpu/{key}")).ok())
}
struct Compiler {
    python: PathBuf,
    converter: PathBuf,
    dxc: PathBuf,
    validate: PathBuf,
}
fn tool(dir: &Path, exe: &str) -> PathBuf {
    dir.join(format!("{exe}{}", std::env::consts::EXE_SUFFIX))
}
impl Compiler {
    fn locate() -> Result<Self> {
        let binary = std::env::current_exe()?;
        let base = binary.parent().context("Unknown installation folder")?;
        let folder = base.join("Runtime/Tools/Looks");
        let python = crate::runtime::python(&base.join("Runtime"));
        let c = Self {
            python,
            dxc: tool(&folder, "dxc"),
            validate: tool(&folder, "validate_shader"),
            converter: folder.join("import_looks.py"),
        };
        if c.available() {
            return Ok(c);
        }
        #[cfg(debug_assertions)]
        {
            let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            let tools = Self {
                python: crate::runtime::python(&dev.join("Runtime")),
                dxc: std::env::var_os("DXC")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .unwrap_or_else(|| tool(&dev.join(".tools/dxc/bin/x64"), "dxc")),
                validate: tool(&dev.join("target/debug/examples"), "validate_shader"),
                converter: dev.join("tools/import_looks.py"),
            };
            if tools.available() {
                return Ok(tools);
            }
        }
        bail!("Reinstall the Rekala Look conversion tools or import a portable .rekalalook")
    }
    fn available(&self) -> bool {
        [&self.python, &self.converter, &self.dxc, &self.validate]
            .iter()
            .all(|p| p.is_file() && p.is_absolute())
    }
    fn compile(&self, base: &Path, target: &Path, files: &[(String, String)]) -> Result<String> {
        fs::create_dir_all(target)?;
        let mut plan = tempfile::NamedTempFile::new_in(target)?;
        serde_json::to_writer(plan.as_file_mut(), files)?;
        let mut cmd = Command::new(&self.python);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let out = cmd
            .current_dir(self.converter.parent().context("Missing compiler")?)
            .args(["-I", "-B", "-X", "utf8"])
            .arg(&self.converter)
            .arg(base)
            .arg("--output")
            .arg(target)
            .arg("--dxc")
            .arg(&self.dxc)
            .arg("--validate")
            .arg(&self.validate)
            .arg("--manifest")
            .arg(plan.path())
            .stdin(Stdio::null())
            .output()?;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stdout);
            let detail = if msg.trim().is_empty() {
                String::from_utf8_lossy(&out.stderr)
            } else {
                msg
            };
            bail!(
                "Rekala Look conversion · {}",
                detail.trim().chars().take(460).collect::<String>()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }
}

/// DXC imports exposed directional depth as point-sampled RFloat textures.
/// Adapt the converter's generated bindings to the native depth texture views.
/// This also reads previously compiled projects without a second conversion.
/// The resulting shader still goes through Naga and wgpu validation.
pub(crate) fn shadow_samplers(shader: &str) -> std::borrow::Cow<'_, str> {
    if !shader.contains("var _ShadowMap") {
        return std::borrow::Cow::Borrowed(shader);
    }
    let mut result = shader.to_owned();
    for (slot, name) in ["_ShadowMap", "_ShadowMap1_", "_ShadowMap2_", "_ShadowMap3_"]
        .iter()
        .enumerate()
    {
        let declaration = format!("var {name}: texture_2d<f32>;");
        if !result.contains(&declaration) {
            continue;
        }
        let sample = format!("textureSampleLevel({name}, sampler_Source, ");
        let helper = format!("studioDepthRead{slot}");
        result = result
            .replace(&sample, &format!("{helper}("))
            .replace(&declaration, &format!("var {name}: texture_depth_2d;"));
        result.push_str(&format!(
            r#"
fn {helper}(uv:vec2f,level:f32)->vec4f{{
    let size=vec2i(textureDimensions({name},0));
    let pixel=vec2i(vec2f(uv.x,1.-uv.y)*vec2f(size));
    return vec4f(textureLoad({name},clamp(pixel,vec2i(0),size-vec2i(1)),0));
}}
"#
        ));
    }
    std::borrow::Cow::Owned(result)
}

#[cfg(test)]
mod depth_tests {
    use super::*;
    #[test]
    fn point_sampled_maps_share_the_native_depth_binding() -> Result<()> {
        use std::collections::BTreeSet;
        let code = r#"
@group(0) @binding(2) var sampler_Source:sampler;
@group(0) @binding(7) var _ShadowMap: texture_2d<f32>;
@group(0) @binding(10) var _ShadowMap3_: texture_2d<f32>;
@fragment fn fs_main(@builtin(position) xy:vec4f)->@location(0) vec4f {
    let a=textureSampleLevel(_ShadowMap, sampler_Source, xy.xy, 0f);
    let b=textureSampleLevel(_ShadowMap3_, sampler_Source, xy.xy, 0f);
    return vec4f(a.x,b.x,0.,1.);
}"#;
        let native = shadow_samplers(code);
        let mut slots = BTreeSet::new();
        super::super::portable::resources(&native, "fs_main", &mut slots)?;
        assert_eq!(slots, BTreeSet::from([7, 10]));
        assert_eq!(native, shadow_samplers(&native));
        Ok(())
    }
}
pub fn prepare(root: &Path, project: &Project, rebuild: bool) -> Result<usize> {
    let folder = root.canonicalize()?;
    let mut entries = BTreeMap::new();
    for a in project.assets.iter().filter(|a| supported(a)) {
        let key = s(a, "hash");
        if !digest_ok(key) || !rebuild && compiled(&folder, key).is_some() {
            continue;
        }
        let rel = s(a, "path");
        let Ok(file) = resolve(&folder, rel) else { continue };
        let mut magic = [0u8; 4];
        if fs::File::open(&file)
            .and_then(|mut f| f.read_exact(&mut magic))
            .is_err()
            || &magic != b"MVL1"
        {
            continue;
        }
        let h = header(&file)?;
        if matches!(s(&h, "kind"), "unity" | "lilToon")
            || h.get("portable").and_then(Value::as_u64) == Some(1)
        {
            continue;
        }
        entries.insert(key.to_owned(), rel.to_owned());
        ensure!(
            entries.len() <= 512,
            "Prepare at most 512 legacy shaders in one pass"
        );
    }
    if entries.is_empty() {
        return Ok(0);
    }
    let output = cache(&folder).context("No local directory for compiled Rekala Looks")?;
    ensure!(
        folder.join("Source/Materials").is_dir(),
        "{} Rekala Looks need their original .shader and .mat sources in Source/Materials",
        entries.len()
    );
    let files = entries.into_iter().collect::<Vec<_>>();
    Compiler::locate()?.compile(&folder, &output, &files)?;
    for (key, _) in &files {
        ensure!(
            compiled(&folder, key).is_some(),
            "The converter did not produce the requested shader"
        );
    }
    Ok(files.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn published_sdk_look_is_portable_and_uses_original_tracks() -> Result<()> {
        let meta = super::super::portable::manifest(include_str!("../../sdk/looks/newsprint.rekalalook"))?;
        assert_eq!(s(&meta, "kind"), "effect");
        assert_eq!(meta["inputs"], serde_json::json!(["mix", "frequency", "angle"]));
        let mut sample = tempfile::tempfile()?;
        sample.set_len(9349)?;
        sample.seek(std::io::SeekFrom::Start(128))?;
        assert!(sdk_source(&mut sample)?.is_none());
        assert_eq!(sample.stream_position()?, 128);
        Ok(())
    }
    #[test]
    fn cache_is_per_project() -> Result<()> {
        let a = tempfile::tempdir()?;
        let b = tempfile::tempdir()?;
        assert_ne!(cache(a.path()), cache(b.path()));
        assert!(compiled(a.path(), "../somewhere").is_none());
        Ok(())
    }
}
