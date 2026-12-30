// SPDX-License-Identifier: MPL-2.0
//! Each export gets one immutable revision and an independent render cache. No window state
//! or preview volume enters delivery. Only a successfully finalized file can replace a target.
mod destination;
mod encoder;
pub use encoder::{ENCODERS, choose_encoder};
pub(crate) mod permissions;
mod worker;
use crate::{
    animation::Rate,
    audio,
    encode::Pack,
    gpu::Gpu,
    media::process,
    model::*,
    render::{Rendered, Renderer, View},
    viewport::guide_image::Guide,
};
use anyhow::{Context, Result, ensure};
pub use destination::Replacement;
use parking_lot::Mutex;
use serde::Serialize;
use std::{
    fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use tempfile::Builder;
pub const RESOLUTION_PRESETS: [u32; 5] = [960, 1280, 1920, 2560, 3840];

/// Preset codes use their landscape width. Portrait and square formats use
/// the same short side at each quality level in the desktop and MCP.
pub fn dimensions(size: [u32; 2], preset: u32) -> Result<[u32; 2]> {
    if preset == 0 {
        return Ok(size);
    }
    ensure!(
        RESOLUTION_PRESETS.contains(&preset),
        "Unsupported resolution preset"
    );
    let short = size[0].min(size[1]).max(1) as f64;
    let max = size[0].max(size[1]).max(1) as f64;
    let scale = (f64::from(preset) * 9. / 16. / short).min(8192. / max);
    Ok(size.map(|side| ((f64::from(side) * scale * 0.5).round().clamp(1., 4096.) as u32) * 2))
}
#[derive(Clone, Debug)]
pub struct Spec {
    pub scene: String,
    pub path: PathBuf,
    pub first: i32,
    pub last: i32,
    pub size: [u32; 2],
    pub rate: i32,
    pub encoder: String,
    pub audio: bool,
    pub stems: bool,
    pub audio_source: Option<(String, i32)>,
    pub image: bool,
    pub replacement: Option<Replacement>,
    pub quality: u8,
}
impl Spec {
    pub fn validate(&self, p: &Project) -> Result<()> {
        let sc = p.source(&self.scene).context("Select a Scene")?;
        ensure!(!sc.is_set, "Place the Set in a Scene before export");
        ensure!(
            self.first >= 0 && self.last >= self.first && self.last < sc.ticks,
            "Select a range in this Scene"
        );
        ensure!(
            self.size
                .iter()
                .all(|n| (2..=8192).contains(n) && (self.image || n % 2 == 0)),
            "Select an even frame size up to 8192"
        );
        Rate::from_code(self.rate)?;
        if let Some((root, first)) = &self.audio_source {
            let outer = p.source(root).context("Missing parent sound")?;
            ensure!(
                *first >= 0 && first.saturating_add(self.last - self.first) < outer.ticks,
                "Parent audio is out of range"
            );
        }
        ensure!(
            self.path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case(if self.image { "png" } else { "mp4" })),
            "Choose a matching extension"
        );
        Replacement::verify(&self.path, self.replacement.as_ref())?;
        ensure!(
            !self.path.is_symlink() && !self.path.is_dir(),
            "Invalid export path"
        );
        Ok(())
    }
}
#[derive(Default, Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guide: Option<Guide>,
    pub source: String,
    pub output_rate: String,
    pub stem_count: usize,
    pub id: String,
    pub running: bool,
    pub phase: String,
    pub encoder: String,
    pub adapter: String,
    pub error: String,
    pub file: PathBuf,
    pub done: i32,
    pub total: i32,
    pub seconds: f64,
    pub peak: f32,
    pub audio_peak_frame: i32,
    pub stems_path: Option<PathBuf>,
    pub scene_name: String,
    pub first: i32,
    pub last: i32,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub attempts: u32,
    pub reused_renderer: bool,
    pub fallback: String,
    pub warnings: Vec<String>,
}
/// Caller clock and optional instructions for a separate review PNG.
pub(crate) struct Request {
    pub source: String,
    pub first: i32,
    pub guide: Option<Guide>,
}

#[derive(Clone, Default)]
pub struct Job {
    state: Arc<Mutex<Progress>>,
    stop: Arc<AtomicBool>,
    // Retain only the last still. A weak reference prevents delivery history
    // from keeping an old project alive or matching a newly reopened copy.
    review: Option<Still>,
    previews: Option<worker::Session>,
}
#[derive(Clone)]
struct Still {
    owner: std::sync::Weak<Project>,
    source: String,
    root: PathBuf,
    tick: i32,
    frame: Arc<Mutex<Option<Arc<Rendered>>>>,
}
impl Job {
    pub fn matching_frame(
        &self,
        project: &Arc<Project>,
        root: &Path,
        source: &str,
        tick: i32,
    ) -> Option<Arc<Rendered>> {
        let still = self.review.as_ref()?;
        if !std::sync::Weak::ptr_eq(&still.owner, &Arc::downgrade(project))
            || still.source != source
            || still.root != root
            || still.tick != tick
            || self.state.lock().phase != "Complete"
        {
            return None;
        }
        still.frame.lock().clone()
    }
    pub fn forget_frame(&mut self) {
        self.review = None;
        self.previews = None;
    }

    pub fn status(&self) -> Progress {
        self.state.lock().clone()
    }
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Release);
    }
    pub fn cancelled(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
    pub fn launch(&mut self, p: Arc<Project>, root: PathBuf, gpu: Gpu, spec: Spec) -> Result<()> {
        self.launch_request(p, root, gpu, spec, None)
    }
    pub(crate) fn launch_request(
        &mut self,
        p: Arc<Project>,
        root: PathBuf,
        gpu: Gpu,
        spec: Spec,
        request: Option<Request>,
    ) -> Result<()> {
        ensure!(!self.state.lock().running, "Finish the current export first");
        spec.validate(&p)?;
        destination::check(&p, &root, &spec)?;
        permissions::validate(&p, &root, &spec)?;
        let mut progress = Progress {
            id: uid("render"),
            running: true,
            file: spec.path.clone(),
            phase: "Preparing".into(),
            adapter: gpu.name.clone(),
            audio_peak_frame: -1,
            scene_name: p.source(&spec.scene).map_or(String::new(), |v| v.name.clone()),
            first: spec.first,
            last: spec.last,
            width: spec.size[0],
            height: spec.size[1],
            fps: Rate::from_code(spec.rate)?.fps(),
            ..Default::default()
        };
        let requested_rate = Rate::from_code(spec.rate)?;
        progress.output_rate = format!("{}/{}", requested_rate.num, requested_rate.den);
        progress.source = spec.scene.clone();
        let preview = spec.image && request.is_some();
        if let Some(Request { source, first, guide }) = request {
            ensure!(spec.image || guide.is_none(), "Guides are for image reviews only");
            progress.guide = guide;
            progress.source = source;
            progress.first = first;
            progress.last = first.saturating_add(spec.last - spec.first);
        }
        progress.total = if spec.image {
            1
        } else {
            Rate::from_code(spec.rate)?.count(spec.last - spec.first + 1)
        };
        let mut next = Self {
            previews: None,
            state: Arc::new(Mutex::new(progress)),
            stop: Default::default(),
            review: if spec.image {
                Some(Still {
                    owner: Arc::downgrade(&p),
                    source: p.source(&spec.scene).context("Scene missing")?.id.clone(),
                    root: root.clone(),
                    tick: spec.first,
                    frame: Default::default(),
                })
            } else {
                None
            },
        };
        let task = worker::Task {
            job: next.clone(),
            doc: p,
            root,
            gpu,
            spec,
        };
        next.previews = worker::Session::submit(self.previews.as_ref(), task, preview)?;
        *self = next;
        Ok(())
    }
    fn run(
        &self,
        p: &Project,
        root: &Path,
        gpu: &Gpu,
        spec: &Spec,
        cache: &mut Option<Renderer>,
    ) -> Result<()> {
        let folder = spec.path.parent().context("Select a destination")?;
        destination::check(p, root, spec)?;
        let sc = p.source(&spec.scene).context("Scene missing")?;
        let file = Builder::new()
            .prefix(".mvs-render-")
            .suffix(if spec.image { ".png" } else { ".mp4" })
            .tempfile_in(folder)?;
        let mut renderer = if let Some(ready) = cache.take() {
            self.state.lock().reused_renderer = true;
            ready
        } else {
            Renderer::new(gpu.clone())?
        };
        let mut sidecars = None;
        if spec.image {
            let out = renderer.render_export(&View::new(p, sc, root, spec.first, spec.size))?;
            let mut image = gpu.pixels(&out.texture)?;
            for pixel in image.pixels_mut() {
                let a = pixel.0[3] as u32;
                if a != 0 && a != 255 {
                    for ch in &mut pixel.0[..3] {
                        *ch = ((*ch as u32 * 255 + a / 2) / a).min(255) as u8;
                    }
                }
            }
            // Never draw on the retained GPU texture used for matching_frame.
            let guide = self.state.lock().guide;
            if let Some(overlay) = guide.and_then(|g| g.layout(image.width(), image.height())) {
                overlay.stamp(&mut image);
            }
            image.write_to(&mut BufWriter::new(file.as_file()), image::ImageFormat::Png)?;
            let mut state = self.state.lock();
            state.done = 1;
            state.warnings = out.warnings.clone();
            if let Some(still) = &self.review {
                *still.frame.lock() = Some(Arc::new(out));
            }
        } else {
            let (audio_id, first) = spec
                .audio_source
                .as_ref()
                .map_or((&*sc.id, spec.first), |(id, t)| (&**id, *t));
            let sound = audio::Sound::new(p, root, audio_id, first, spec.last - spec.first + 1);
            let routes = if spec.audio {
                audio::stems_in(p, audio_id, Some((first, first.saturating_add(sound.length))))?
            } else {
                vec![]
            };
            let wav = if !routes.is_empty() {
                self.state.lock().phase = "Mixing audio".into();
                let temp = Builder::new().prefix("mvs-audio-").suffix(".wav").tempfile()?;
                let (peak, tick) =
                    audio::write_wav(&sound, || self.cancelled(), BufWriter::new(temp.as_file()), false)?;
                {
                    let mut state = self.state.lock();
                    state.peak = peak;
                    state.audio_peak_frame = tick;
                }
                if spec.stems {
                    let tracks = tempfile::Builder::new()
                        .prefix(".mvs-stems-")
                        .tempdir_in(folder)?;
                    self.state.lock().phase = "Mixing stems".into();
                    let write = |name: &str, job: &audio::Sound<'_>| -> Result<()> {
                        let out = fs::File::create_new(tracks.path().join(name))?;
                        audio::write_wav(job, || self.cancelled(), BufWriter::new(out), true)?;
                        Ok(())
                    };
                    write("00 - Mix.wav", &sound)?;
                    for (i, (name, path)) in routes.iter().enumerate() {
                        let mut stem = audio::Sound::new(p, root, audio_id, first, sound.length);
                        stem.route = path;
                        write(
                            &format!(
                                "{:02} - {}.wav",
                                i + 1,
                                slug(name).chars().take(78).collect::<String>()
                            ),
                            &stem,
                        )?;
                    }
                    let own = spec
                        .path
                        .file_stem()
                        .context("Missing file name")?
                        .to_string_lossy();
                    let dst = folder.join(format!("{own} - Stems"));
                    ensure!(
                        !dst.try_exists()?,
                        "Stems folder already exists. Choose a different filename."
                    );
                    self.state.lock().stem_count = routes.len();
                    sidecars = Some((tracks, dst));
                }
                Some(temp)
            } else {
                None
            };
            let encoder = encoder::probe(&spec.encoder, spec.size, spec.rate, || self.cancelled())?;
            let mut pack = if encoder == "libx264" {
                None
            } else {
                Some(Pack::new(gpu, spec.size)?)
            };
            {
                let mut state = self.state.lock();
                state.encoder = encoder.into();
                state.attempts = 1;
                if spec.encoder == "Auto" && encoder == "libx264" {
                    state.fallback = "No hardware encoder passed the format probe".into();
                }
            }
            let result = self.video(
                p,
                root,
                &mut renderer,
                &mut pack,
                spec,
                file.path(),
                wav.as_ref().map(|f| f.path()),
                encoder,
            );
            if let Err(e) = result {
                if self.cancelled()
                    || e.is::<crate::render::MissingFootage>()
                    || encoder == "libx264"
                    || spec.encoder != "Auto"
                {
                    return Err(e);
                }
                {
                    let mut state = self.state.lock();
                    state
                        .warnings
                        .push(format!("{encoder} failed. Retrying on CPU. {e:#}"));
                    state.encoder = "libx264".into();
                    state.done = 0;
                    state.attempts += 1;
                    state.fallback = e.to_string();
                }
                let mut pack = None;
                self.video(
                    p,
                    root,
                    &mut renderer,
                    &mut pack,
                    spec,
                    file.path(),
                    wav.as_ref().map(|f| f.path()),
                    "libx264",
                )?;
            }
        }
        ensure!(!self.cancelled(), "Cancelled");
        file.as_file().sync_all()?;
        ensure!(file.as_file().metadata()?.len() > 0, "No output was written");
        destination::check(p, root, spec)?;
        if let Some((tracks, dst)) = sidecars {
            ensure!(
                !dst.try_exists()?,
                "The stems destination changed. Choose another name."
            );
            fs::rename(tracks.path(), &dst)?;
            self.state.lock().stems_path = Some(dst);
        }
        if spec.replacement.is_some() {
            file.persist(&spec.path)?;
        } else {
            file.persist_noclobber(&spec.path)?;
        }
        if spec.image {
            *cache = Some(renderer);
        }
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn video(
        &self,
        p: &Project,
        root: &Path,
        renderer: &mut Renderer,
        pack: &mut Option<Pack>,
        spec: &Spec,
        out: &Path,
        audio: Option<&Path>,
        encoder: &str,
    ) -> Result<()> {
        let sc = p.source(&spec.scene).context("Scene missing")?;
        let rate = Rate::from_code(spec.rate)?;
        let [w, h] = spec.size;
        let count = rate.count(spec.last - spec.first + 1);
        let mut cmd = encoder::command(spec, out, audio, encoder, pack.is_some())?;
        self.state.lock().phase = "Rendering".into();
        process::encode(
            &mut cmd,
            || self.cancelled(),
            |pipe| {
                for n in 0..count {
                    ensure!(!self.cancelled(), "Cancelled");
                    let tick = (spec.first + rate.tick(n)).min(spec.last);
                    let frame = renderer.render_export(&View::new(p, sc, root, tick, [w, h]))?;
                    if let Some(pack) = pack {
                        pack.feed(&renderer.gpu, &frame.texture, pipe)?;
                    } else {
                        pipe.write_all(renderer.gpu.pixels(&frame.texture)?.as_raw())?;
                    }
                    let mut state = self.state.lock();
                    state.done = n + 1;
                    for warning in frame.warnings {
                        if state.warnings.len() < 16 && !state.warnings.contains(&warning) {
                            state.warnings.push(warning)
                        }
                    }
                }
                self.state.lock().phase = "Finalizing".into();
                if let Some(pack) = pack {
                    pack.flush(&renderer.gpu, pipe)?;
                }
                Ok(())
            },
        )
    }
}
