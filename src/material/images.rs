// SPDX-License-Identifier: MPL-2.0
//! Portable material slots, packed by the optional Unity Creator SDK.
//! Image offsets are relative to the end of the MVL1 header. Legacy
//! AssetBundles are never interpreted as textures or executable shaders.
use super::Material;
use crate::model::{arr, s};
use anyhow::{Context, Result, ensure};
use image::{ImageFormat, ImageReader, RgbaImage};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Cursor, Read, Seek, SeekFrom},
    path::Path,
};

const VERSION: &str = "rekala/png-v1";
const PREVIOUS_VERSION: &str = "mvstudio-2/png-v1";
const MIB: u64 = 1 << 20;
const MAX_TEXTURE: u64 = 128 * MIB;
const MAX_LOOK: u64 = 512 * MIB;
const MAX_TOTAL_PIXELS: u64 = 128 * MIB;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    offset: u64,
    length: u64,
    sha256: String,
}

#[derive(Default)]
pub(super) struct Bank {
    images: Vec<Record>,
}

fn index(path: &str) -> Result<usize> {
    let id = path
        .strip_prefix("$map:")
        .context("Embedded materials cannot read an external texture")?;
    ensure!(
        !id.is_empty() && id.len() <= 3 && id.bytes().all(|v| v.is_ascii_digit()),
        "Invalid embedded texture ID"
    );
    Ok(id.parse()?)
}
fn dimensions(bytes: &[u8]) -> Result<(u32, u32)> {
    let mut head = Cursor::new(bytes);
    let mut prefix = [0; 16];
    let mut num = [0; 4];
    head.read_exact(&mut prefix)?;
    ensure!(
        &prefix == b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR",
        "Expected a PNG texture"
    );
    head.read_exact(&mut num)?;
    let width = u32::from_be_bytes(num);
    head.read_exact(&mut num)?;
    let height = u32::from_be_bytes(num);
    ensure!(
        (1..=8192).contains(&width)
            && (1..=8192).contains(&height)
            && u64::from(width) * u64::from(height) <= 32 * MIB,
        "Oversized material image"
    );
    Ok((width, height))
}

impl Bank {
    pub(super) fn read(file: &mut File, header: &Value, framed: bool) -> Result<Self> {
        if !header.get("materialFormat").is_some_and(|v| !v.is_null()) {
            return Ok(Self::default());
        }
        ensure!(
            framed
                && s(header, "kind") == "unity"
                && matches!(s(header, "materialFormat"), VERSION | PREVIOUS_VERSION),
            "Unsupported Rekala Look material format"
        );
        let data_start = file.stream_position()?;
        let file_len = file.metadata()?.len();
        ensure!(file_len <= MAX_LOOK, "Material file exceeds 512 MiB");
        let maps = header["images"].as_array().context("Expected a texture list")?;
        ensure!(maps.len() <= 256, "Too many embedded textures");
        let slots = arr(header, "materials");
        ensure!(
            (1..=128).contains(&slots.len()),
            "Expected 1 to 128 material slots"
        );
        for slot in slots {
            let material: Material = serde_json::from_value(slot.clone()).context("Invalid material slot")?;
            ensure!(
                !material.shader.is_empty() && material.shader.len() <= 256,
                "Missing shader name"
            );
            ensure!(
                material
                    .values
                    .values()
                    .chain(material.colors.values().flatten())
                    .chain(material.uv.values().flatten())
                    .all(|x| x.is_finite()),
                "Invalid material parameter"
            );
            for path in material.textures.values() {
                ensure!(
                    index(path)? < maps.len(),
                    "Texture {path} is outside the material file"
                );
            }
        }
        let mut images = Vec::with_capacity(maps.len());
        let mut start = data_start;
        let mut total = 0_u64;
        for info in maps {
            let mut r: Record = serde_json::from_value(info.clone())?;
            ensure!(
                r.offset == start - data_start && (24..=MAX_TEXTURE).contains(&r.length),
                "Invalid texture span"
            );
            ensure!(
                r.sha256.len() == 64 && r.sha256.bytes().all(|c| c.is_ascii_hexdigit()),
                "Invalid image digest"
            );
            r.offset = start;
            start = start.checked_add(r.length).context("Texture offset overflow")?;
            ensure!(start <= file_len, "Truncated Rekala Look");
            file.seek(SeekFrom::Start(r.offset))?;
            let mut prefix = [0; 24];
            file.read_exact(&mut prefix)?;
            let (w, h) = dimensions(&prefix)?;
            total += u64::from(w) * u64::from(h);
            ensure!(
                total <= MAX_TOTAL_PIXELS,
                "The textures in this material exceed 128 megapixels"
            );
            images.push(r);
        }
        ensure!(start == file_len, "Unexpected data after material images");
        Ok(Self { images })
    }
    fn image(&self, id: &str) -> Result<&Record> {
        self.images.get(index(id)?).context("Missing material texture")
    }
    pub(super) fn digest(&self, id: &str) -> Result<&str> {
        Ok(&self.image(id)?.sha256)
    }
    pub(super) fn load(&self, file: &Path, id: &str) -> Result<RgbaImage> {
        let r = self.image(id)?;
        let mut source = File::open(file)?;
        source.seek(SeekFrom::Start(r.offset))?;
        let mut png = vec![0; usize::try_from(r.length)?];
        source.read_exact(&mut png)?;
        ensure!(
            format!("{:x}", Sha256::digest(&png)).eq_ignore_ascii_case(&r.sha256),
            "Damaged Rekala Look texture {id}"
        );
        let dims = dimensions(&png)?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(dims.0);
        limits.max_image_height = Some(dims.1);
        limits.max_alloc = Some(180 * MIB);
        let mut reader = ImageReader::with_format(Cursor::new(png), ImageFormat::Png);
        reader.limits(limits);
        let pixels = reader.decode()?;
        ensure!(
            (pixels.width(), pixels.height()) == dims,
            "Embedded texture changed dimensions"
        );
        Ok(pixels.into_rgba8())
    }
}
