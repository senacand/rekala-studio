// SPDX-License-Identifier: MPL-2.0
//! Bounded blocking requests run exclusively in the update worker. An
//! installer may leave GitHub only for its HTTPS asset CDN. Never log signed
//! redirect query strings or send editor credentials, paths or project data.
use super::{Progress, feed};
use anyhow::{Context, Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::time::Duration;
use ureq::{
    Agent, Body,
    http::Response,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

fn client(seconds: u64) -> Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    Agent::config_builder()
        .tls_config(tls)
        .https_only(true)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_per_read(Some(Duration::from_secs(15)))
        .timeout_global(Some(Duration::from_secs(seconds)))
        .user_agent("Rekala-Studio-Updater")
        .build()
        .into()
}

fn request(client: &Agent, url: &str) -> Result<Response<Body>> {
    client
        .get(url)
        .header("Cache-Control", "no-cache")
        .call()
        .map_err(|_| anyhow::anyhow!("Could not connect. Check your internet connection and try again."))
}

pub(super) fn manifest() -> Result<Vec<u8>> {
    let mut response = request(&client(25), feed::URL)?;
    ensure!(response.status() == 200, "The update service is unavailable");
    let mut data = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(feed::LIMIT as u64 + 1)
        .read_to_end(&mut data)
        .context("Could not read the update information")?;
    ensure!(data.len() <= feed::LIMIT, "Update information is too large");
    Ok(data)
}

fn asset_redirect(location: &str) -> bool {
    [
        "https://release-assets.githubusercontent.com/",
        "https://objects.githubusercontent.com/",
    ]
    .iter()
    .any(|prefix| location.starts_with(prefix))
        && !location.contains(['#', '\\'])
        && location.bytes().all(|b| b.is_ascii_graphic())
}

pub(super) fn download(file: &feed::File, output: &mut impl Write, progress: &Progress) -> Result<()> {
    let client = client(1800);
    // Only the URL authenticated by the feed can start this request.
    let mut response = request(&client, &file.url)?;
    if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
        let target = response
            .headers()
            .get("Location")
            .and_then(|v| v.to_str().ok())
            .filter(|v| asset_redirect(v))
            .context("Unexpected update download location")?;
        progress.check()?;
        response = request(&client, target)?;
    }
    ensure!(response.status() == 200, "The update file is unavailable");
    if let Some(length) = response.headers().get("Content-Length") {
        ensure!(
            length.to_str().ok().and_then(|v| v.parse::<u64>().ok()) == Some(file.size),
            "The installer size does not match the signed release"
        );
    }
    copy_verified(file, response.body_mut().as_reader(), output, progress)
}

/// Shared by streaming download and the final read from the locked file.
/// The limit also applies when the server omits Content-Length.
pub(super) fn copy_verified(
    file: &feed::File,
    mut source: impl Read,
    mut output: impl Write,
    progress: &Progress,
) -> Result<()> {
    let mut hash = Sha256::new();
    let mut buffer = vec![0_u8; 128 * 1024];
    let mut bytes = 0_u64;
    progress.set(0);
    loop {
        progress.check()?;
        let n = source
            .read(&mut buffer)
            .context("Could not read the installer. Try again.")?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        ensure!(bytes <= file.size, "The installer is larger than expected");
        hash.update(&buffer[..n]);
        output
            .write_all(&buffer[..n])
            .context("Could not save the installer. Check free disk space.")?;
        progress.set(bytes);
    }
    progress.check()?;
    ensure!(
        bytes == file.size,
        "The installer is incomplete. Download it again."
    );
    if format!("{:x}", hash.finalize()) != file.sha256 {
        bail!("The installer failed verification. Download it again.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permits_only_the_expected_https_asset_hosts() {
        assert!(asset_redirect(
            "https://release-assets.githubusercontent.com/x?q=1"
        ));
        for url in [
            "https://release-assets.githubusercontent.com.evil.example/test",
            "https://objects.githubusercontent.com@other.example/test",
            "http://objects.githubusercontent.com/test",
            "https://example.com/path",
            "https://github.com/",
            "/other",
        ] {
            assert!(!asset_redirect(url));
        }
    }
    #[test]
    fn verifies_the_entire_stream_before_success() -> Result<()> {
        let data = b"installer bytes";
        let file = feed::File {
            url: String::new(),
            size: data.len() as u64,
            sha256: format!("{:x}", Sha256::digest(data)),
        };
        let state = Progress::default();
        let mut copied = Vec::new();
        copy_verified(&file, data.as_slice(), &mut copied, &state)?;
        assert_eq!(copied, data);
        for bad in [b"installer Bytes".as_slice(), b"installer", b"installer bytes!"] {
            assert!(copy_verified(&file, bad, std::io::sink(), &state).is_err());
        }
        state.cancel();
        assert!(copy_verified(&file, data.as_slice(), std::io::sink(), &state).is_err());
        Ok(())
    }
}
