// SPDX-License-Identifier: MPL-2.0
//! Stable channel v1. The publisher signs compact UTF-8 JSON in the field
//! order below. Verify that representation, never a subset of the metadata.
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};

pub(super) const URL: &str = "https://www.rekala.app/updates/v1/stable.json";
pub(super) const LIMIT: usize = 16 * 1024;
const PUBLIC_KEY: &str = include_str!("../../assets/update-ed25519.pub");
const BASE: &str = "https://github.com/senacand/rekala-studio/releases";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    release: Release,
    signature: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: u32,
    product: String,
    channel: String,
    version: String,
    revision: String,
    ffmpeg: String,
    notes: String,
    windows: Windows,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Windows {
    installer: File,
    portable: File,
    source: File,
    checksums: File,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// Only produced after checking the signature, product, channel and every URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified(std::sync::Arc<Release>, [u32; 3]);

fn version(text: &str) -> Result<[u32; 3]> {
    let mut parts = text.split('.');
    let mut result = [0; 3];
    for value in &mut result {
        let part = parts.next().context("Incomplete release version")?;
        ensure!(
            (1..=8).contains(&part.len())
                && part.bytes().all(|n| n.is_ascii_digit())
                && (part == "0" || !part.starts_with('0')),
            "Invalid release version"
        );
        *value = part.parse()?;
    }
    ensure!(parts.next().is_none(), "Invalid release version");
    Ok(result)
}

fn hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl Verified {
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::verify(bytes, &STANDARD.decode(PUBLIC_KEY.trim())?)
    }

    fn verify(bytes: &[u8], key: &[u8]) -> Result<Self> {
        ensure!(bytes.len() <= LIMIT, "Update information is too large");
        let Document { release, signature } =
            serde_json::from_slice(bytes).context("Could not read the update information")?;
        let signature = STANDARD.decode(signature).context("Invalid update signature")?;
        UnparsedPublicKey::new(&ED25519, key)
            .verify(&serde_json::to_vec(&release)?, &signature)
            .map_err(|_| anyhow::anyhow!("Could not verify the update signature"))?;
        ensure!(
            release.schema == 1
                && release.product == "app.rekala.Studio"
                && release.channel == "stable"
                && hex(&release.revision, 40),
            "Unrecognized update channel"
        );
        let v = &release.version;
        let number = version(v)?;
        version(&release.ffmpeg)?;
        ensure!(
            release.notes == format!("{BASE}/tag/v{v}"),
            "Unexpected release notes link"
        );
        let files = &release.windows;
        let stem = format!("Rekala-Studio-{v}-Windows-x64");
        for (file, name) in [
            (&files.installer, format!("{stem}-Setup.exe")),
            (&files.portable, format!("{stem}-Portable.zip")),
            (
                &files.source,
                format!("FFmpeg-{}-Windows-x64-Source.zip", release.ffmpeg),
            ),
            (&files.checksums, "SHA256SUMS.txt".to_owned()),
        ] {
            ensure!(
                file.url == format!("{BASE}/download/v{v}/{name}")
                    && (1..=2_147_483_648).contains(&file.size)
                    && hex(&file.sha256, 64),
                "Unexpected file in this update"
            );
        }
        Ok(Self(std::sync::Arc::new(release), number))
    }

    pub fn newer_than(&self, current: &str) -> Result<bool> {
        Ok(self.1 > version(current)?)
    }

    /// A stable version is immutable, including after an interrupted download.
    pub fn accepts(&self, next: &Self) -> Result<()> {
        ensure!(
            next.1 > self.1 || next == self,
            "The release is older than expected or has changed"
        );
        Ok(())
    }

    pub fn version(&self) -> &str {
        &self.0.version
    }
    pub fn notes(&self) -> &str {
        &self.0.notes
    }
    pub fn installer(&self) -> &File {
        &self.0.windows.installer
    }
    pub fn portable(&self) -> &File {
        &self.0.windows.portable
    }
}

#[cfg(test)]
mod tests;
