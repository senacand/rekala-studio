// SPDX-License-Identifier: MPL-2.0
use super::*;
use ring::signature::{Ed25519KeyPair, KeyPair};

fn sample(version: &str) -> Release {
    let file = |name: &str| File {
        url: format!("{BASE}/download/v{version}/{name}"),
        size: 40,
        sha256: "a".repeat(64),
    };
    let stem = format!("Rekala-Studio-{version}-Windows-x64");
    Release {
        schema: 1,
        product: "app.rekala.Studio".to_owned(),
        channel: "stable".to_owned(),
        version: version.to_owned(),
        revision: "e".repeat(40),
        ffmpeg: "8.1.4".to_owned(),
        notes: format!("{BASE}/tag/v{version}"),
        windows: Windows {
            installer: file(&format!("{stem}-Setup.exe")),
            portable: file(&format!("{stem}-Portable.zip")),
            source: file("FFmpeg-8.1.4-Windows-x64-Source.zip"),
            checksums: file("SHA256SUMS.txt"),
        },
    }
}

fn sign(r: &Release) -> Result<(Vec<u8>, Vec<u8>)> {
    let pair = Ed25519KeyPair::from_seed_unchecked(&[6; 32]).map_err(|_| anyhow::anyhow!("test key"))?;
    let sig = pair.sign(&serde_json::to_vec(r)?);
    let value = serde_json::json!({"release": r, "signature":STANDARD.encode(sig.as_ref())});
    Ok((
        serde_json::to_vec_pretty(&value)?,
        pair.public_key().as_ref().to_vec(),
    ))
}

fn signed(r: &Release) -> Result<Verified> {
    let (bytes, key) = sign(r)?;
    Verified::verify(&bytes, &key)
}

#[test]
fn every_binding_is_signed_and_versions_are_numeric() -> Result<()> {
    let release = sample("1.10.2");
    let (bytes, key) = sign(&release)?;
    let checked = Verified::verify(&bytes, &key)?;
    assert!(Verified::read(&bytes).is_err());
    let tampered = String::from_utf8(bytes)?.replace("1.10.2", "1.10.3");
    assert!(Verified::verify(tampered.as_bytes(), &key).is_err());
    assert!(Verified::verify(&vec![b' '; LIMIT + 1], &key).is_err());
    assert!(checked.newer_than("1.9.99")?);
    assert!(!checked.newer_than("1.10.2")?);
    assert!(!checked.newer_than("2.0.0")?);
    assert!(checked.accepts(&checked).is_ok());
    assert!(checked.accepts(&signed(&sample("1.9.99"))?).is_err());
    assert!(checked.accepts(&signed(&sample("1.11.0"))?).is_ok());
    let mut changed = release;
    changed.windows.installer.sha256 = "b".repeat(64);
    assert!(checked.accepts(&signed(&changed)?).is_err());
    Ok(())
}

#[test]
fn restricts_even_correctly_signed_documents() {
    for v in [
        "1.2.3-rc",
        "01.0.0",
        "v1.2.3",
        "1.0",
        "1.0.0.0",
        "0.1.+2",
        "100000000.0.1",
    ] {
        assert!(signed(&sample(v)).is_err());
    }
    let mut r = sample("1.0.0");
    r.channel = "nightly".into();
    assert!(signed(&r).is_err());
    let mut r = sample("1.0.0");
    r.windows.installer.url = "https://example.com/bad.exe".into();
    assert!(signed(&r).is_err());
    let mut r = sample("1.0.0");
    r.windows.portable.size = u64::MAX;
    assert!(signed(&r).is_err());
    let mut r = sample("1.0.0");
    r.windows.source.sha256 = "00".into();
    assert!(signed(&r).is_err());
}

#[test]
#[ignore = "Checks the public site and downloads the Windows installer to a temporary folder"]
fn public_stable_download() -> Result<()> {
    use super::super::{Progress, transfer};
    let release = Verified::read(&transfer::manifest()?)?;
    let mut tmp = tempfile::NamedTempFile::new()?;
    let progress = Progress::default();
    transfer::download(release.installer(), tmp.as_file_mut(), &progress)?;
    let file = std::fs::File::open(tmp.path())?;
    transfer::copy_verified(release.installer(), file, std::io::sink(), &progress)?;
    println!(
        "Verified release {} ({} bytes)",
        release.version(),
        release.installer().size
    );
    Ok(())
}
