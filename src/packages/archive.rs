// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::media;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};
use tempfile::NamedTempFile;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MANIFEST: &str = "package.json";
const MANIFEST_LIMIT: u64 = 96 * 1024 * 1024;
const BYTE_LIMIT: u64 = 128 * 1024 * 1024 * 1024;
fn entry(i: usize) -> String {
    format!("media/{i:05}")
}
pub fn package_name(name: &str) -> Result<String> {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_uppercase();
    ensure!(
        valid_name(name)
            && name == slug(name)
            && !matches!(
                stem.as_str(),
                "NUL" | "CON" | "AUX" | "PRN" | "CONIN$" | "CONOUT$"
            )
            && !(stem.len() == 4
                && (stem.starts_with("LPT") || stem.starts_with("COM"))
                && stem.ends_with(|c: char| c.is_ascii_digit())),
        "Choose a simple filename without folders"
    );
    let format = media::formats::PACKAGE;
    if format.matches(name) {
        Ok(Path::new(name)
            .with_extension(format.preferred)
            .to_string_lossy()
            .into_owned())
    } else {
        Ok(format!("{name}.{}", format.preferred))
    }
}
fn extension(a: &Value) -> String {
    Path::new(s(a, "path"))
        .extension()
        .and_then(|p| p.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}
pub(super) fn check_shape(a: &Value, length: u64) -> Result<()> {
    ensure!(
        a.get("videoLink").is_none(),
        "A package cannot contain external media links"
    );
    let ext = extension(a);
    let kind = s(a, "kind");
    use crate::media::formats;
    let supported = match kind {
        "video" => formats::VIDEO.contains(&ext.as_str()),
        "audio" => formats::AUDIO.contains(&ext.as_str()),
        "image" => formats::IMAGE.contains(&ext.as_str()),
        "font" => formats::FONT.contains(&ext.as_str()),
        "model" => formats::MODEL.contains(&ext.as_str()),
        "material" => formats::MATERIAL.accepts(&ext) && length <= 4 * 1024 * 1024,
        "script" => {
            if b(a, "gpu") {
                formats::LOOK.accepts(&ext)
            } else {
                ext == formats::SCRIPT
            }
        }
        "lut" => ext == formats::LUT,
        _ => false,
    };
    let max = if kind == "video" {
        BYTE_LIMIT
    } else {
        512 * 1024 * 1024
    };
    ensure!(
        supported && valid_name(s(a, "name")) && length > 0 && length <= max,
        "Unsupported or oversized asset {}",
        s(a, "name")
    );
    Ok(())
}

pub(super) fn check_asset(a: &Value, length: u64) -> Result<()> {
    check_shape(a, length)?;
    let hash = s(a, "hash");
    ensure!(
        hash.len() == 64 && hash.bytes().all(|v| v.is_ascii_hexdigit()),
        "Reload {} before packaging it",
        s(a, "name")
    );
    Ok(())
}
pub(super) fn check_total(bytes: u64) -> Result<()> {
    ensure!(
        bytes <= BYTE_LIMIT,
        "Each package can hold up to 128 GiB of media"
    );
    Ok(())
}

fn open(path: &Path) -> Result<ZipArchive<File>> {
    ensure!(
        !path.is_symlink() && path.is_file() && media::formats::PACKAGE.matches(path),
        "Select a Rekala Studio package"
    );
    let file = File::open(path)?;
    ensure!(
        file.metadata()?.len() <= BYTE_LIMIT + 2 * MANIFEST_LIMIT,
        "Package exceeds file size limit"
    );
    let archive = ZipArchive::new(file)?;
    ensure!(archive.len() <= 8193, "Too many files in package");
    Ok(archive)
}
fn manifest(zip: &mut ZipArchive<File>) -> Result<(Vec<u8>, String)> {
    let r = zip.by_name(MANIFEST).context("Missing package.json")?;
    ensure!(r.size() <= MANIFEST_LIMIT, "Package manifest exceeds 96 MiB");
    let mut buf = Vec::new();
    r.take(MANIFEST_LIMIT + 1).read_to_end(&mut buf)?;
    ensure!(
        buf.len() as u64 <= MANIFEST_LIMIT,
        "Package manifest exceeds 96 MiB"
    );
    let digest = format!("{:x}", Sha256::digest(&buf));
    Ok((buf, digest))
}
impl Bundle {
    fn manifest(&self) -> Result<Vec<u8>> {
        let mut raw = self.doc.encode(0)?;
        let mut seq = raw["sequence"].take();
        let mut sources = seq["scenes"].take().as_array().cloned().unwrap_or_default();
        sources.extend(crate::project_io::take_array(&mut seq, "unused")?);
        let mut rigs = crate::project_io::take_array(&mut seq, "rigs")?;
        for row in &mut rigs {
            row["ranges"] = json!([]);
            row["unplaced"] = json!(true);
        }
        let lengths = self
            .doc
            .assets
            .iter()
            .map(|a| self.sizes.get(s(a, "id")).copied().context("Missing file size"))
            .collect::<Result<Vec<_>>>()?;
        let mut body = json!({"format":"Rekala Studio Package","version":1,"createdWith":env!("CARGO_PKG_VERSION"),
            "width":self.doc.width,"height":self.doc.height,"roots":self.pick.sources,"extras":self.pick.assets,"musicGuide":self.guide,"lengths":lengths});
        body["sources"] = Value::Array(sources);
        body["rigs"] = Value::Array(rigs);
        body["tracks"] = raw["tracks"].take();
        for (to, from) in [
            ("assets", "library"),
            ("folders", "libraryFolders"),
            ("cuts", "layerCuts"),
        ] {
            body[to] = seq[from].take();
        }
        let bytes = serde_json::to_vec(&body)?;
        ensure!(bytes.len() as u64 <= MANIFEST_LIMIT, "Export a smaller selection");
        Ok(bytes)
    }
}

pub struct Index {
    pub bundle: Bundle,
    pub digest: String,
    slots: BTreeMap<String, usize>,
}
impl Index {
    pub fn selection(&self) -> &Choice {
        &self.bundle.pick
    }
}
pub fn inspect(path: &Path, choice: &Choice, lib: &Catalog) -> Result<Index> {
    let mut zip = open(path)?;
    let (buf, digest) = manifest(&mut zip)?;
    let mut v: Value = serde_json::from_slice(&buf).context("Invalid package manifest")?;
    ensure!(
        matches!(s(&v, "format"), "Rekala Studio Package" | "MV Studio Package")
            && int(&v, "version", 0) == 1,
        "Unsupported Rekala Studio package"
    );
    for k in [
        "sources", "roots", "extras", "rigs", "tracks", "assets", "lengths", "cuts", "folders",
    ] {
        ensure!(v[k].is_array(), "Missing {k} in the package manifest");
    }
    ensure!(
        arr(&v, "sources").len() <= 2000
            && arr(&v, "rigs").len() <= 4096
            && arr(&v, "tracks").len() <= 500000
            && arr(&v, "assets").len() == arr(&v, "lengths").len()
            && arr(&v, "assets").len() + 1 == zip.len(),
        "Invalid package counts"
    );
    ensure!(
        arr(&v, "tracks").iter().all(|t| t["recording"].is_null()),
        "Bake recordings into keys before exporting"
    );
    let roots = Choice::read(&v, "roots", "extras")?;
    let mut slots = BTreeMap::new();
    let mut sizes = BTreeMap::new();
    for (i, a) in arr(&v, "assets").iter().enumerate() {
        let id = s(a, "id");
        let len = v["lengths"][i].as_u64().context("Invalid file size")?;
        check_asset(a, len)?;
        let file = zip.by_name(&entry(i)).context("Missing package media")?;
        ensure!(
            file.is_file()
                && file.size() == len
                && !id.is_empty()
                && slots.insert(id.to_string(), i).is_none(),
            "Invalid or repeated media entry"
        );
        sizes.insert(id.to_string(), len);
    }
    check_total(sizes.values().sum())?;
    let mut data = json!({"format":2,"projectId":uid("archive"),"title":"Package","sequence":{"scenes":[],"width":v["width"],"height":v["height"]}});
    for (from, to) in [
        ("sources", "unused"),
        ("assets", "library"),
        ("folders", "libraryFolders"),
        ("rigs", "rigs"),
        ("cuts", "layerCuts"),
    ] {
        data["sequence"][to] = v[from].take();
    }
    data["tracks"] = v["tracks"].take();
    let (all, _) = Project::decode(data)?;
    ensure!(
        all.sources.iter().all(|sc| valid_name(&sc.name)),
        "Invalid source name"
    );
    let mut bundle = Bundle::collect(&all, &roots, lib)?;
    ensure!(
        bundle.doc.sources.len() == all.sources.len() && bundle.doc.assets.len() == all.assets.len(),
        "The package has undeclared dependencies"
    );
    if !choice.is_empty() {
        bundle = Bundle::collect(&all, choice, lib)?;
    }
    bundle.guide = s(&v, "musicGuide").into();
    sizes.retain(|id, _| bundle.doc.asset(id).is_some());
    bundle.sizes = sizes;
    Ok(Index {
        bundle,
        digest,
        slots,
    })
}

pub(super) struct Progress {
    pub cancel: AtomicBool,
    pub pct: AtomicUsize,
}
impl Progress {
    pub fn new() -> Self {
        Self {
            cancel: AtomicBool::new(false),
            pct: AtomicUsize::new(0),
        }
    }
    fn check(&self) -> Result<()> {
        ensure!(!self.cancel.load(Ordering::Acquire), "Transfer cancelled");
        Ok(())
    }
}
struct Copy<'a> {
    control: &'a Progress,
    done: u64,
    total: u64,
    buffer: Vec<u8>,
}
impl<'a> Copy<'a> {
    fn new(progress: &'a Progress, length: u64) -> Self {
        Self {
            control: progress,
            done: 0,
            total: length.max(1),
            buffer: vec![0; 262144],
        }
    }
    fn verify(&mut self, from: impl Read, to: impl Write, asset: &Value, length: u64) -> Result<()> {
        let digest = self.transfer(from, to, length)?;
        ensure!(
            digest.eq_ignore_ascii_case(s(asset, "hash")),
            "Media check failed. File contents changed for {}. Reload the asset before trying again.",
            s(asset, "name")
        );
        Ok(())
    }
    fn transfer(&mut self, mut from: impl Read, mut to: impl Write, mut remain: u64) -> Result<String> {
        let mut hash = Sha256::new();
        while remain > 0 {
            self.control.check()?;
            let n = self.buffer.len().min(usize::try_from(remain)?);
            let buf = &mut self.buffer[..n];
            from.read_exact(buf)?;
            to.write_all(buf)?;
            hash.update(buf);
            self.done += n as u64;
            remain -= n as u64;
            self.control
                .pct
                .store(((self.done * 98) / self.total) as usize, Ordering::Release);
        }
        ensure!(from.read(&mut [0])? == 0, "File length changed during transfer");
        Ok(format!("{:x}", hash.finalize()))
    }
}
pub(super) fn write_archive(
    mut item: Bundle,
    root: &Path,
    target: &Path,
    control: &Progress,
) -> Result<NamedTempFile> {
    let parent = target.parent().context("Choose a destination folder")?;
    ensure!(!target.exists(), "Choose a new package filename");
    let mut staged = NamedTempFile::new_in(parent)?;
    let mut out = ZipWriter::new(&mut staged);
    let mut copy = Copy::new(control, item.bytes());
    control.check()?;
    let mut digests = vec![];
    for (i, a) in item.doc.assets.iter().enumerate() {
        let len = *item.sizes.get(s(a, "id")).context("Missing library size")?;
        out.start_file(
            entry(i),
            SimpleFileOptions::default()
                .compression_method(CompressionMethod::Stored)
                .large_file(len >= u64::from(u32::MAX)),
        )?;
        if let Some(path) = item.originals.get(s(a, "id")) {
            let mut input = media::ingest::Input::open(path)?;
            ensure!(
                path.canonicalize()? == *path && media::links::still_current(a, path)?,
                "Linked video changed. Review it before packaging."
            );
            let hash = copy.transfer(input.reader(), &mut out, len)?;
            input.verify()?;
            digests.push((i, hash, len));
        } else if s(a, "kind") == "material" {
            let data = item.doc.material_file(a)?;
            copy.verify(&data[..], &mut out, a, len)?;
        } else {
            let path = resolve(root, s(a, "path"))?;
            copy.verify(File::open(&path)?, &mut out, a, len)?;
        }
    }
    for (i, hash, len) in digests {
        let asset = std::sync::Arc::make_mut(item.doc.assets.get_mut(i).context("Missing linked video")?);
        asset["hash"] = json!(hash);
        check_asset(asset, len)?;
    }
    control.check()?;
    out.start_file(
        MANIFEST,
        SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
    )?;
    out.write_all(&item.manifest()?)?;
    out.finish()?.as_file().sync_all()?;
    control.check()?;
    Ok(staged)
}
pub(super) struct StagedAsset {
    pub old: String,
    pub info: Value,
    pub file: Option<NamedTempFile>,
    pub path: PathBuf,
}
pub(super) struct Import {
    pub data: Bundle,
    pub assets: Vec<StagedAsset>,
}
pub(super) fn read_archive(
    index: Index,
    path: &Path,
    doc: &Project,
    root: &Path,
    control: &Progress,
) -> Result<Import> {
    let mut zip = open(path)?;
    ensure!(
        manifest(&mut zip)?.1 == index.digest,
        "The package changed after inspection"
    );
    let mut copy = Copy::new(control, index.bundle.bytes());
    let mut assets: Vec<StagedAsset> = vec![];
    for a in &index.bundle.doc.assets {
        control.check()?;
        let id = s(a, "id");
        let kind = s(a, "kind");
        let hash = s(a, "hash");
        let slot = *index.slots.get(id).context("Unknown media slot")?;
        let len = *index.bundle.sizes.get(id).context("No size for this asset")?;
        let entry = zip.by_name(&entry(slot))?;
        let ext = extension(a);
        if kind == "material" {
            let mut payload = vec![];
            copy.verify(entry, &mut payload, a, len)?;
            let file: Value = serde_json::from_slice(&payload)?;
            ensure!(
                crate::surface::material_v1(&file) && file["material"] == a["material"] && file["id"] == id,
                "Material does not match package"
            );
            let fresh = uid("material");
            let info = json!({"kind":"material","name":a["name"],"id":fresh,"path":format!("Assets/Materials/{fresh}.rekalamat"),"material":a["material"]});
            assets.push(StagedAsset {
                old: id.into(),
                info,
                file: None,
                path: PathBuf::new(),
            });
            continue;
        }
        let folder = match kind {
            "model" => "Models",
            "image" => "Images",
            "font" => "Fonts",
            "audio" => "Audio",
            "video" => "Video",
            "lut" => "LUTs",
            "script" => "Scripts",
            _ => anyhow::bail!("Unsupported asset"),
        };
        let base = root.join("Assets").join(folder);
        media::ensure_folder(root, &base)?;
        let mut stage = tempfile::Builder::new()
            .prefix(".incoming-")
            .suffix(&format!(".{ext}"))
            .tempfile_in(&base)?;
        copy.verify(entry, &mut stage, a, len)?;
        stage.as_file().sync_all()?;
        let mut info = media::analyze(stage.path())?;
        if kind == "video" {
            media::links::fingerprint(&mut info, stage.path())?;
        }
        ensure!(s(&info, "kind") == kind, "File type does not match the package");
        if kind == "script" {
            let fields = |x: &Value| {
                arr(x, "parameters")
                    .iter()
                    .map(|t| s(t, "id").to_string())
                    .collect::<Vec<_>>()
            };
            ensure!(
                b(a, "gpu") == b(&info, "gpu")
                    && s(a, "scriptType") == s(&info, "scriptType")
                    && fields(a) == fields(&info),
                "Script controls have changed"
            );
        }
        // Executable project code has a distinct approval boundary on every import.
        if !crate::extensions::scripted(a)
            && let Some(existing) = doc.assets.iter().find(|v| {
                s(v, "kind") == kind
                    && s(v, "hash").eq_ignore_ascii_case(hash)
                    && extension(v) == ext
                    && resolve(root, s(v, "path"))
                        .and_then(|p| media::digest(&p))
                        .is_ok_and(|v| v.eq_ignore_ascii_case(hash))
            })
        {
            assets.push(StagedAsset {
                old: id.into(),
                info: existing.as_ref().clone(),
                file: None,
                path: PathBuf::new(),
            });
            continue;
        }
        let name = slug(s(a, "name"));
        let stem = if package_name(&name).is_ok() {
            name
        } else {
            format!("Asset {}", assets.len() + 1)
        };
        let mut chosen = None;
        for n in 0..10000 {
            let title = if n == 0 {
                stem.clone()
            } else {
                format!("{stem} {}", n + 1)
            };
            let rel = format!("Assets/{folder}/{title}.{ext}");
            let dest = root.join(relative(&rel)?);
            if !dest.exists()
                && !assets
                    .iter()
                    .any(|d| s(&d.info, "path").eq_ignore_ascii_case(&rel))
            {
                chosen = Some((rel, dest));
                break;
            }
        }
        let (rel, path) = chosen.context("No free filename in the project")?;
        info["name"] = a["name"].clone();
        info["hash"] = json!(hash.to_ascii_lowercase());
        info["path"] = json!(rel);
        assets.push(StagedAsset {
            old: id.into(),
            info,
            file: Some(stage),
            path,
        });
    }
    control.check()?;
    Ok(Import {
        data: index.bundle,
        assets,
    })
}
