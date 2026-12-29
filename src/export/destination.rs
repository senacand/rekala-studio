// SPDX-License-Identifier: MPL-2.0
//! An overwrite decision identifies one existing file. A failed render, a
//! concurrent edit, or a change to the chosen file leaves that file intact.
use super::*;
use anyhow::bail;
use std::time::SystemTime;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replacement {
    file: PathBuf,
    bytes: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
}
impl Replacement {
    pub fn inspect(file: &Path) -> Result<Option<Self>> {
        let meta = match fs::symlink_metadata(file) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        ensure!(
            meta.is_file() && !meta.permissions().readonly(),
            "Choose a writable file, away from folders and links"
        );
        Ok(Some(Self {
            file: file.canonicalize()?,
            bytes: meta.len(),
            modified: meta.modified()?,
            created: meta.created().ok(),
        }))
    }
    pub fn verify(file: &Path, approval: Option<&Self>) -> Result<()> {
        let current = Self::inspect(file)?;
        if approval.is_none() {
            ensure!(current.is_none(), "The destination already exists");
        }
        ensure!(
            current.as_ref() == approval,
            "The destination changed. Choose the file again before replacing it."
        );
        Ok(())
    }
}
/// Also protect the application cache and imported files that happen to
/// be valid export targets, such as movie clips or PNG image assets.
pub(super) fn check(doc: &Project, root: &Path, spec: &Spec) -> Result<()> {
    let file = &spec.path;
    let folder = file.parent().context("Select an export folder")?;
    if folder == root.join("exports") && !folder.try_exists()? {
        fs::create_dir(folder)?;
    }
    ensure!(
        folder.is_dir() && !folder.is_symlink(),
        "Choose an existing local export folder"
    );
    let parent = folder.canonicalize()?;
    let base = root.canonicalize()?;
    for name in [".rekala", ".mvstudio"] {
        let cache = base.join(name);
        ensure!(
            !parent.starts_with(cache.canonicalize().unwrap_or(cache)),
            "Choose a location outside the project cache"
        );
    }
    let target = parent.join(file.file_name().context("Name the export file")?);
    for asset in &doc.assets {
        if doc.expected_file(root, asset).is_ok_and(|path| path == target)
            || spec.replacement.as_ref().is_some_and(|grant| {
                doc.asset_location(root, asset)
                    .is_ok_and(|path| path == grant.file)
            })
        {
            bail!("Choose a different file. This media is in the project library.");
        }
    }
    Replacement::verify(file, spec.replacement.as_ref())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approval_is_bound_to_the_existing_version() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let a = dir.path().join("take.mp4");
        let b = dir.path().join("other.mp4");
        Replacement::verify(&a, None)?;
        fs::write(&a, b"first")?;
        fs::write(&b, b"first")?;
        let approval = Replacement::inspect(&a)?;
        Replacement::verify(&a, approval.as_ref())?;
        assert!(Replacement::verify(&a, None).is_err());
        assert!(Replacement::verify(&b, approval.as_ref()).is_err());
        fs::write(&a, b"new version")?;
        assert!(Replacement::verify(&a, approval.as_ref()).is_err());
        assert_eq!(fs::read(&a)?, b"new version");
        Ok(())
    }
}
