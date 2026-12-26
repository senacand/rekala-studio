// SPDX-License-Identifier: MPL-2.0
//! Project snapshots own the data, including undo and proposals. Publish
//! editable, portable sidecars only when a project is actually saved.
use super::*;
use crate::{media, project_io::atomic_write};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

const TYPE: &str = "Rekala Studio Material";
const OLD_TYPE: &str = "MV Studio Material";

pub(crate) fn material_v1(doc: &Value) -> bool {
    matches!(s(doc, "format"), TYPE | OLD_TYPE) && doc["version"] == 1
}

/// Both the model validator and the writer require the exact generated path.
/// Allowing an arbitrary path with a material suffix would break that boundary.
pub(super) fn valid_path(id: &str, path: &str) -> bool {
    id.starts_with("material_")
        && inputs::identifier(id)
        && media::formats::MATERIAL
            .extensions()
            .iter()
            .any(|ext| path == format!("Assets/Materials/{id}.{ext}"))
}

const LIMIT: u64 = 4 * 1024 * 1024;
fn digest(data: &Value) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(data)?)))
}
fn read_file(path: &Path) -> Result<Value> {
    let file = fs::File::open(path)?;
    let mut data = vec![];
    file.take(LIMIT + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= LIMIT, "Material exceeds 4 MiB");
    let v: Value = serde_json::from_slice(&data).context("Invalid .rekalamat JSON")?;
    ensure!(material_v1(&v), "Expected a version 1 material");
    ensure!(valid_name(s(&v, "name")), "Missing material name");
    serde_json::from_value::<Material>(v["material"].clone()).context("Invalid material settings")?;
    Ok(v)
}
pub(crate) fn read_asset(file: &Path) -> Result<Value> {
    let v = read_file(file)?;
    let id = uid("material");
    Ok(
        json!({"kind":"material","id":id,"path":format!("Assets/Materials/{id}.rekalamat"),
        "name":v["name"],"material":v["material"],"dependencies":v["dependencies"]}),
    )
}

pub(crate) fn model_header(file: &Path) -> Result<Value> {
    // Only the JSON chunk is needed to index a model in a 0.9 project.
    let mut f = fs::File::open(file)?;
    let mut bytes = [0u8; 20];
    f.read_exact(&mut bytes)?;
    ensure!(
        &bytes[..4] == b"glTF" && &bytes[16..] == b"JSON",
        "Invalid GLB header"
    );
    let len = u32::from_le_bytes(bytes[12..16].try_into()?) as usize;
    ensure!((2..=32 * 1024 * 1024).contains(&len), "Invalid GLB JSON length");
    let mut content = vec![0u8; len];
    f.read_exact(&mut content)?;
    let model = gltf::Gltf::from_slice(&content)?;
    Ok(json!(glb_slots(&model.document)?))
}
impl Project {
    pub(crate) fn index_model_slots(&mut self, root: &Path) {
        for asset in &mut self.assets {
            if s(asset, "kind") != "model" || asset.get("materialSlots").is_some() {
                continue;
            }
            let name = s(asset, "path");
            if !matches!(
                Path::new(name)
                    .extension()
                    .and_then(|x| x.to_str())
                    .map(str::to_ascii_lowercase)
                    .as_deref(),
                Some("glb" | "vrm")
            ) {
                continue;
            }
            if let Ok(slots) = resolve(root, name).and_then(|p| model_header(&p)) {
                Arc::make_mut(asset)["materialSlots"] = slots;
            }
        }
    }

    pub fn material_file(&self, a: &Value) -> Result<Vec<u8>> {
        let mut dependencies = BTreeMap::new();
        for key in asset_refs(a) {
            let entry = self
                .asset(key)
                .with_context(|| format!("Cannot save material. Missing dependency {key}"))?;
            dependencies.insert(
                key,
                json!({"name":entry["name"],"kind":entry["kind"],"hash":entry["hash"]}),
            );
        }
        // Preserve the identity and digest of an unmodified existing sidecar.
        let kind = if s(a, "path").ends_with(".mvmat") {
            OLD_TYPE
        } else {
            TYPE
        };
        let mut file = json!({"format":kind,"version":1,"name":a["name"],"id":a["id"],
            "material":a["material"],"dependencies":dependencies});
        file["savedHash"] = json!(digest(&file)?);
        let data = serde_json::to_vec_pretty(&file)?;
        ensure!(data.len() as u64 <= LIMIT, "Material exceeds 4 MiB");
        Ok(data)
    }
    pub(crate) fn register_material(&mut self, mut a: Value) -> Result<String> {
        let mut map = BTreeMap::new();
        for key in asset_refs(&a) {
            let entry = &a["dependencies"][key];
            let hash = s(entry, "hash");
            let kind = s(entry, "kind");
            let title = s(entry, "name");
            ensure!(
                matches!(kind, "script" | "image"),
                "Missing shader or texture dependency {key}"
            );
            let existing=self.assets.iter().filter(|item|s(item,"kind")==kind).find(|item|{
                if hash.is_empty(){s(item,"id")==key}else{s(item,"hash")==hash}
            }).with_context(||format!("Import {title:?} before this material, or transfer it with a .rekalapackage to include the files"))?;
            map.insert(key.into(), s(existing, "id").into());
        }
        checks::remap_material(&mut a["material"], &map);
        a.as_object_mut().context("Invalid asset")?.remove("dependencies");
        let id = s(&a, "id").to_owned();
        let mut temp = self.clone();
        temp.assets.push(Arc::new(a));
        temp.validate()?;
        self.assets = temp.assets;
        Ok(id)
    }
    pub(crate) fn save_materials(&self, root: &Path) -> Result<Sidecars> {
        let mut pending = vec![];
        let mut used = 0usize;
        for a in self.assets.iter().filter(|a| s(a, "kind") == "material") {
            let path = root.join(relative(s(a, "path"))?);
            ensure!(valid_path(s(a, "id"), s(a, "path")), "Invalid material path");
            media::ensure_folder(root, path.parent().context("No material folder")?)?;
            let bytes = self.material_file(a)?;
            let original = if path.try_exists()? {
                ensure!(
                    !path.is_symlink() && path.is_file() && path.metadata()?.len() <= LIMIT,
                    "Unexpected file at {}",
                    path.display()
                );
                let prior = fs::read(&path)?;
                if prior == bytes {
                    continue;
                }
                let mut record = read_file(&path)?;
                let hash = record
                    .as_object_mut()
                    .and_then(|data| data.remove("savedHash"))
                    .unwrap_or_default();
                ensure!(
                    record["id"] == a["id"] && hash == digest(&record)?,
                    "The file {} changed outside Rekala Studio. Move it aside before saving to keep both copies.",
                    path.display()
                );
                Some(prior)
            } else {
                None
            };
            used = used
                .saturating_add(bytes.len())
                .saturating_add(original.as_ref().map_or(0, Vec::len));
            ensure!(used <= 128 * 1024 * 1024, "Too many unsaved material changes");
            pending.push((path, bytes, original));
        }
        let mut undo = Sidecars(vec![]);
        for (path, bytes, original) in pending {
            if original.is_some() {
                atomic_write(&path, &bytes)?;
            } else {
                let mut stage =
                    tempfile::NamedTempFile::new_in(path.parent().context("Material folder missing")?)?;
                stage.write_all(&bytes)?;
                stage.as_file().sync_all()?;
                stage.persist_noclobber(&path).map_err(|e| e.error)?;
            }
            undo.0.push((path, original));
        }
        Ok(undo)
    }
}
pub(crate) struct Sidecars(Vec<(PathBuf, Option<Vec<u8>>)>);
impl Sidecars {
    pub(crate) fn commit(mut self) {
        self.0.clear();
    }
}
impl Drop for Sidecars {
    fn drop(&mut self) {
        for (path, original) in self.0.iter().rev() {
            if let Some(bytes) = original {
                let _ = atomic_write(path, bytes);
            } else {
                let _ = fs::remove_file(path);
            }
        }
    }
}
