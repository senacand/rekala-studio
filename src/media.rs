// SPDX-License-Identifier: MPL-2.0
//! Project media. One FFmpeg decoder per active video reader, retained across sequential samples.
pub mod formats;
pub(crate) mod ingest;
pub mod links;
mod locations;
pub use links::{MediaState, VideoImport};
pub(crate) mod changes;
mod recovery;
pub use changes::recoverable;
pub use recovery::extensions as replacement_extensions;
pub(crate) mod process;
mod tools;
pub use self::process::DecoderPipe;
use crate::{animation::MAX_TICKS, model::*};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
pub use tools::{ffmpeg, file_decoder, probe};

fn fraction(fr: &str) -> Option<f64> {
    let (a, b) = fr.split_once('/')?;
    let n = a.parse::<f64>().ok()? / b.parse::<f64>().ok()?;
    if n.is_finite() && n > 0. { Some(n) } else { None }
}
fn extension(file: &Path) -> String {
    file.extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}
pub fn analyze(file: &Path) -> Result<Value> {
    analyze_with(file, || Ok(()))
}
fn analyze_with(file: &Path, poll: impl Fn() -> Result<()>) -> Result<Value> {
    ensure!(file.is_file(), "Missing file {}", file.display());
    let ext = extension(file);
    let mut data = json!({"name":file.file_stem().and_then(|s|s.to_str()).unwrap_or("Media")});
    let kind = match ext.as_str() {
        ext if formats::MATERIAL.accepts(ext) => return crate::surface::read_asset(file),
        ext if formats::IMAGE.contains(&ext) => {
            let (w, h) = image::image_dimensions(file)?;
            data["width"] = json!(w);
            data["height"] = json!(h);
            "image"
        }
        ext if formats::MODEL.contains(&ext) => {
            ensure!(
                file.metadata()?.len() <= 512 * 1024 * 1024,
                "Model exceeds 512 MiB"
            );
            let rig = if ext == "fbx" {
                let model = crate::extensions::fbx(file)?;
                data["materialSlots"] = json!(crate::surface::geometry_slots(&model));
                model.rig
            } else {
                let m = crate::geometry::read_glb(&fs::read(file)?).context("Unable to read model")?;
                data["materialSlots"] = json!(crate::surface::glb_slots(&m.document)?);
                Arc::new(crate::skeleton::Rig::read(&m.document)?)
            };
            data["joints"] = json!(rig.names);
            data["morphs"] = json!(rig.morphs);
            data["parents"] = json!(rig.parent_indices);
            data["bones"] = json!(rig.names.len());
            data["shapes"] = json!(rig.morphs.len());
            "model"
        }
        ext if formats::BITMAP.accepts(ext) => {
            crate::render::verify_bitmap(file)?;
            "font"
        }
        ext if formats::FONT.contains(&ext) => {
            crate::render::verify_typeface(file)?;
            "font"
        }
        formats::LUT => {
            let lut = crate::lut::Table::read(file)?;
            data["dimension"] = json!(lut.dims);
            data["size"] = json!(lut.size);
            "lut"
        }
        ext if ext == formats::SCRIPT || formats::LOOK.accepts(ext) => {
            let mut extra = crate::extensions::metadata(file)?;
            data.as_object_mut()
                .context("Invalid asset")?
                .append(extra.as_object_mut().context("Missing extension fields")?);
            "script"
        }
        ext if formats::timed(ext) => {
            let info = tools::probe_with(file, poll)?;
            let streams = arr(&info, "streams");
            let video = streams.iter().find(|v| {
                s(v, "codec_type") == "video"
                    && v.pointer("/disposition/attached_pic").and_then(Value::as_i64) != Some(1)
            });
            let audio: Vec<_> = streams.iter().filter(|v| s(v, "codec_type") == "audio").collect();
            let dur = info
                .get("format")
                .and_then(|v| s(v, "duration").parse::<f64>().ok())
                .or_else(|| {
                    streams
                        .iter()
                        .filter_map(|v| s(v, "duration").parse::<f64>().ok())
                        .max_by(f64::total_cmp)
                })
                .context("The media duration is unknown")?;
            ensure!(
                dur.is_finite() && dur > 0. && dur * 60. <= f64::from(MAX_TICKS),
                "Unsupported duration {dur}"
            );
            data["frames"] = json!((dur * 60.).round().max(1.) as i32);
            data["audioStreams"] = json!(audio.len());
            data["hasAudio"] = json!(!audio.is_empty());
            data["hasSound"] = data["hasAudio"].clone();
            data["streams"]=json!(audio.iter().enumerate().map(|(i,a)|json!({"index":i,"codec":s(a,"codec_name"),
                "channels":int(a,"channels",2),"sampleRate":s(a,"sample_rate").parse::<u32>().unwrap_or(48000),
                "language":a.pointer("/tags/language"),"name":a.pointer("/tags/title")})).collect::<Vec<_>>());
            data["streamNames"] = json!(
                audio
                    .iter()
                    .enumerate()
                    .map(|(i, x)| x
                        .pointer("/tags/title")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                        .unwrap_or_else(|| format!("Audio {}", i + 1)))
                    .collect::<Vec<_>>()
            );
            if let Some(v) = video {
                let rotate = v
                    .pointer("/side_data_list/0/rotation")
                    .and_then(|r| r.as_i64())
                    .is_some_and(|a| a.rem_euclid(180) != 0);
                data["videoCodec"] = json!(s(v, "codec_name"));
                let fmt = s(v, "pix_fmt");
                data["pixelFormat"] = json!(fmt);
                data["hasAlpha"] = json!(
                    fmt.contains("yuva")
                        || fmt.contains("rgba")
                        || fmt.contains("argb")
                        || fmt.contains("bgra")
                        || fmt.contains("gbrap")
                );
                data["width"] = json!(int(v, if rotate { "height" } else { "width" }, 0));
                data["height"] = json!(int(v, if rotate { "width" } else { "height" }, 0));
                if let Some(base) = fraction(s(v, "time_base")) {
                    data["sourceTimeBase"] = json!(base);
                }
                data["sourceFps"] = json!(
                    fraction(s(v, "avg_frame_rate"))
                        .or_else(|| fraction(s(v, "r_frame_rate")))
                        .unwrap_or(30.)
                );
                "video"
            } else if let Some(first) = audio.first() {
                let rate = s(first, "sample_rate").parse::<f64>().unwrap_or(0.);
                let samples = first["duration_ts"].as_f64().filter(|&v| {
                    v > 0. && rate > 0. && s(first, "time_base") == format!("1/{}", rate as u32)
                });
                let ticks = samples.map_or_else(|| dur * 60., |x| x * 60. / rate);
                data["frames"] = json!(ticks.ceil().clamp(1., MAX_TICKS as f64) as i32);
                "audio"
            } else {
                bail!("No usable media streams")
            }
        }
        _ => bail!("Unsupported file type .{ext}"),
    };
    data["kind"] = json!(kind);
    data["id"] = json!(uid(kind));
    Ok(data)
}
pub fn digest(file: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    std::io::copy(&mut File::open(file)?, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}
fn bitmap_font(file: &Path) -> Result<tempfile::NamedTempFile> {
    ensure!(
        file.metadata()?.len() <= 4 * 1024 * 1024,
        "Font metadata too large"
    );
    let text = fs::read_to_string(file)?;
    let mut pages = text.lines().filter(|l| l.trim_start().starts_with("page "));
    let page = pages
        .next()
        .context("Choose a BMFont text file")?
        .split_once("file=")
        .context("Missing font atlas")?
        .1
        .trim()
        .trim_matches('"');
    ensure!(
        pages.next().is_none() && !page.contains(['/', '\\']) && page.to_ascii_lowercase().ends_with(".png"),
        "Use one PNG atlas in the same folder"
    );
    let dir = file.parent().context("Font folder missing")?;
    let image = resolve(dir, page)?;
    ensure!(
        image.metadata()?.len() <= 64 * 1024 * 1024,
        "Font image too large"
    );
    let mut out = tempfile::Builder::new().suffix(".rekalafont").tempfile()?;
    out.write_all(b"MVF1")?;
    out.write_all(&u32::try_from(text.len())?.to_le_bytes())?;
    out.write_all(text.as_bytes())?;
    std::io::copy(&mut File::open(&image)?, &mut out)?;
    out.flush()?;
    Ok(out)
}
pub fn ensure_folder(root: &Path, dir: &Path) -> Result<()> {
    let mut running = root.to_owned();
    let safe = root.canonicalize()?;
    for part in dir.strip_prefix(root)?.components() {
        ensure!(
            matches!(part, std::path::Component::Normal(_)),
            "Invalid asset folder"
        );
        running.push(part);
        if !running.exists() {
            fs::create_dir(&running)?;
        }
        ensure!(
            running.is_dir() && !running.is_symlink() && running.canonicalize()?.starts_with(&safe),
            "Asset folder is outside the project"
        );
    }
    Ok(())
}
pub fn import(file: &Path, root: &Path) -> Result<Value> {
    import_with(file, root, &|_| Ok(()))
}
pub fn import_with(file: &Path, root: &Path, report: &dyn Fn(usize) -> Result<()>) -> Result<Value> {
    Ok(prepare(file, root, VideoImport::Copy, report)?.data)
}

/// A picker result travels from the worker to one editor transaction. Only
/// the local picker may supply an external path, never a serialized project.
pub(crate) struct Prepared {
    pub data: Value,
    pub original: Option<PathBuf>,
}

impl Prepared {
    pub fn bind(&self, doc: &Project, root: &Path) -> Result<()> {
        if let Some(path) = &self.original {
            let record = locations::record(root, &doc.id, &self.data, true)?;
            locations::remember(&record, path)?;
        }
        Ok(())
    }

    pub fn register(self, doc: &mut Project, root: &Path) -> Result<String> {
        if s(&self.data, "kind") == "video" {
            let original = self.original.as_ref();
            for a in doc.assets.iter().filter(|a| s(a, "kind") == "video") {
                let same = if let Some(path) = original {
                    links::external(a)
                        && links::file_label(a) == links::file_label(&self.data)
                        && doc.asset_location(root, a).is_ok_and(|old| old == *path)
                } else {
                    !links::external(a) && s(a, "path") == s(&self.data, "path")
                };
                if same {
                    ensure!(
                        doc.media_state(root, a) == MediaState::Ready,
                        "This file has changed. Review the replacement in Assets."
                    );
                    return Ok(s(a, "id").into());
                }
            }
        }
        self.bind(doc, root)?;
        doc.register(self.data, root)
    }
}

pub(crate) fn prepare(
    file: &Path,
    root: &Path,
    mode: VideoImport,
    report: &dyn Fn(usize) -> Result<()>,
) -> Result<Prepared> {
    report(1)?;
    let _converted;
    let stem_name = file.file_stem().and_then(|v| v.to_str()).unwrap_or("Media");
    let file = if extension(file) == formats::BITMAP_SOURCE {
        _converted = bitmap_font(file)?.into_temp_path();
        _converted.as_ref()
    } else {
        file
    };
    let mut input = ingest::Input::open(file)?;
    let mut info = analyze_with(file, || report(1))?;
    if s(&info, "kind") == "material" {
        report(100)?;
        return Ok(Prepared {
            data: info,
            original: None,
        });
    }
    report(10)?;
    if mode == VideoImport::Link && s(&info, "kind") == "video" {
        let original = links::point_to(&mut info, root, file)?;
        input.verify()?;
        report(100)?;
        return Ok(Prepared { data: info, original });
    }
    // Keep WAVs byte-for-byte. A single compressed track becomes a portable,
    // seekable master while multi-stream containers keep their selectable streams.
    let decoded;
    if s(&info, "kind") == "audio" && extension(file) != "wav" && int(&info, "audioStreams", 1) == 1 {
        decoded = tempfile::Builder::new()
            .suffix(".wav")
            .tempfile()?
            .into_temp_path();
        let mut command = file_decoder()?;
        command
            .args(["-threads", "2", "-i"])
            .arg(file)
            .args([
                "-map",
                "0:a:0",
                "-t",
                &(MAX_TICKS / 60 + 1).to_string(),
                "-vn",
                "-sn",
                "-dn",
                "-map_metadata",
                "-1",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-c:a",
                "pcm_f32le",
                "-rf64",
                "auto",
                "-fflags",
                "+bitexact",
                "-f",
                "wav",
                "-y",
            ])
            .arg(&decoded);
        let result = process::capture(&mut command, 0, Duration::from_secs(15 * 60), || report(10))
            .context("Failed to transcode the audio")?;
        ensure!(
            result.status.success(),
            "Could not import {}. {}",
            file.display(),
            String::from_utf8_lossy(&result.stderr)
        );
        input.verify()?;
        input = ingest::Input::open(decoded.as_ref())?;
        info = analyze_with(decoded.as_ref(), || report(10))?;
    }
    info["name"] = json!(stem_name);
    let kind = s(&info, "kind");
    let dir = match kind {
        "model" => "Models",
        "image" => "Images",
        "font" => "Fonts",
        "audio" => "Audio",
        "video" => "Video",
        "look" => "Looks",
        "lut" => "LUTs",
        "script" => "Scripts",
        _ => bail!("Unknown media type"),
    };
    let bucket = root.join("Assets").join(dir);
    ensure_folder(root, &bucket)?;
    ensure!(
        bucket.canonicalize()?.starts_with(root.canonicalize()?),
        "Asset folder is outside the project"
    );
    let stem = slug(s(&info, "name"));
    let (file_name, hash) = input.store(&bucket, &stem, report)?;
    if kind == "video" {
        links::fingerprint(&mut info, &bucket.join(&file_name))?;
    }
    info["hash"] = json!(hash);
    info["path"] = json!(format!("Assets/{dir}/{file_name}"));
    Ok(Prepared {
        data: info,
        original: None,
    })
}
impl Project {
    pub fn import_media(&mut self, file: &Path, root: &Path, mode: VideoImport) -> Result<String> {
        prepare(file, root, mode, &|_| Ok(()))?.register(self, root)
    }
    /// Explicitly ingest a managed copy (also used by the SDK fixtures).
    pub fn import_asset(&mut self, file: &Path, root: &Path) -> Result<String> {
        let info = import(file, root)?;
        self.register(info, root)
    }
    pub fn register(&mut self, info: Value, root: &Path) -> Result<String> {
        if s(&info, "kind") == "material" {
            return self.register_material(info);
        }
        if let Some(old) = self.assets.iter().find(|a| {
            !s(&info, "hash").is_empty()
                && s(a, "hash") == s(&info, "hash")
                && (s(a, "kind") != "audio" || s(a, "path") == s(&info, "path"))
                && resolve(root, s(a, "path")).is_ok()
        }) {
            return Ok(s(old, "id").to_string());
        }
        let id = s(&info, "id").into();
        self.assets.push(Arc::new(info));
        Ok(id)
    }
}
pub fn fit([w, h]: [u32; 2], max: u32) -> [u32; 2] {
    let max = max.clamp(2, 8192);
    let f = (max as f64 / f64::from(w.max(h).max(1))).min(1.);
    [
        (w as f64 * f).round().clamp(1., max as f64) as u32,
        (h as f64 * f).round().clamp(1., max as f64) as u32,
    ]
}
pub fn decode_image(file: &Path, max: u32) -> Result<image::RgbaImage> {
    let mut reader = image::ImageReader::open(file)?.with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(512 * 1024 * 1024);
    limits.max_image_width = Some(32768);
    limits.max_image_height = Some(32768);
    reader.limits(limits);
    let d = reader.decode()?;
    if d.width().max(d.height()) > max {
        Ok(d.resize(max, max, image::imageops::FilterType::Lanczos3)
            .into_rgba8())
    } else {
        Ok(d.into_rgba8())
    }
}
mod video;
pub use video::{DecodeStats, Decoders};
