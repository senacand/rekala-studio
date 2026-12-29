// SPDX-License-Identifier: MPL-2.0
//! Recovery never changes an asset's kind. Only videos may keep an external
//! reference. Managed inputs go through the same guarded importer as new files.
use super::{Prepared, VideoImport, analyze_with, changes::Origin, extension, formats, ingest, links};
use crate::{clips, model::*};
use anyhow::{Result, ensure};
use serde_json::Value;
use std::path::Path;

pub fn extensions(asset: &Value) -> &'static [&'static str] {
    match s(asset, "kind") {
        "video" => formats::VIDEO,
        "audio" => formats::AUDIO,
        "image" => formats::IMAGE,
        "model" => formats::MODEL,
        "font" => formats::FONT,
        "script" if !b(asset, "gpu") => &[formats::SCRIPT],
        "script" | "look" => &[formats::LOOK.preferred, formats::LOOK.legacy],
        "lut" => &["cube"],
        _ => &[],
    }
}

fn compatible(old: &Value, new: &Value) -> Result<()> {
    ensure!(
        s(old, "kind") == s(new, "kind")
            && s(old, "scriptType") == s(new, "scriptType")
            && b(old, "gpu") == b(new, "gpu"),
        "Choose a compatible {} file",
        s(old, "kind")
    );
    Ok(())
}

/// The picker and folder search share this path. A bulk search declines
/// every mismatch. A manual choice can pause for an explicit decision.
pub(super) fn candidate(
    root: &Path,
    old: &Value,
    path: &Path,
    origin: Origin,
    poll: &dyn Fn(usize) -> Result<()>,
    review: &mut dyn FnMut(&Value) -> Result<()>,
) -> Result<Prepared> {
    ensure!(
        extensions(old).contains(&extension(path).as_str()),
        "Choose a compatible {} file",
        s(old, "kind")
    );
    origin.check(root, path)?;
    let mut input = ingest::Input::open(path)?;
    let mut data = analyze_with(path, || poll(2))?;
    compatible(old, &data)?;
    if s(old, "kind") == "video" {
        let original = links::point_to(&mut data, root, path)?;
        let same = if s(old, "hash").is_empty() {
            !s(old, "videoSample").is_empty()
                && old["videoSample"] == data["videoSample"]
                && old["videoStamp"] == data["videoStamp"]
        } else {
            input.checksum(&|n| poll(5 + n * 8 / 10))? == s(old, "hash")
        } && ["frames", "width", "height"].iter().all(|&k| old[k] == data[k])
            && clips::streams(old) == clips::streams(&data)
            && (n(old, "sourceFps", 0.) - n(&data, "sourceFps", 0.)).abs() < 0.001;
        input.verify()?;
        drop(input);
        if !same {
            review(&data)?;
        }
        poll(95)?;
        origin.check(root, path)?;
        let guard = ingest::Input::open(path)?;
        ensure!(
            links::still_current(&data, path)?,
            "The selected video changed. Review the replacement again."
        );
        guard.verify()?;
        return Ok(Prepared { data, original });
    }

    let expected = input.checksum(&|n| poll(4 + n / 3))?;
    drop(input);
    if expected != s(old, "hash") {
        review(&data)?;
    }
    origin.check(root, path)?;
    let mut guard = ingest::Input::open(path)?;
    ensure!(
        guard.checksum(&|n| poll(38 + n / 5))? == expected,
        "The selected file changed. Review the replacement again."
    );
    // Python stays in the project and requires an independent, local code review.
    // Do not copy anything into the project until the user has accepted the change.
    let next = super::prepare(path, root, VideoImport::Copy, &|n| poll(58 + n * 4 / 10))?;
    guard.verify()?;
    origin.check(root, path)?;
    compatible(old, &next.data)?;
    ensure!(
        next.original.is_none(),
        "Only video can be linked outside the project"
    );
    Ok(next)
}
