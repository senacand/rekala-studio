// SPDX-License-Identifier: MPL-2.0
//! Background review of a frozen document, independent of the viewport camera,
//! selection, audio output settings and playhead.
mod comparison;
mod cues;
mod files;
mod labels;
use super::{scope::Scope, *};
use crate::{
    audio::{self, Mixer, Sound},
    geometry::Lens,
    link::session_id,
    render::{Renderer, View},
    viewport::guide_image::Guide,
};
use base64::{Engine, engine::general_purpose::STANDARD};
pub use comparison::Comparison;
use cues::Sampling;
use files::ReviewFile;
use glam::Vec3;
use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder};
use labels::{Labels, Version};
use std::{
    collections::{BTreeSet, VecDeque},
    thread::JoinHandle,
};

pub(super) fn requested_guide(e: &Editor, a: &Value) -> Result<Guide> {
    let Some(input) = a.get("guide") else {
        return Ok(Guide::OFF);
    };
    Guide::resolve(
        input.as_str().context("Choose a guide ID, current or off")?,
        &e.last_guide,
    )
}

struct Record {
    id: String,
    op: String,
    doc: std::sync::Weak<Project>,
    proposal: String,
    revision: u64,
    displayed: Option<String>,
    worker: Option<JoinHandle<Result<ReviewResult>>>,
    reply: Value,
    file: Option<ReviewFile>,
}
type ReviewResult = (Value, Option<ReviewFile>);

fn displayed(e: &Editor) -> String {
    proposals::pending(e)
        .filter(|(_, p)| b(&p.report, "showDraft"))
        .map_or_else(String::new, |(token, _)| token.clone())
}
#[derive(Default)]
pub(super) struct Reviews {
    list: VecDeque<Record>,
}
impl Reviews {
    fn poll(&mut self, e: &Editor, op: &str, key: &str) -> Result<Value> {
        let rec = self
            .list
            .iter_mut()
            .find(|r| r.op == op && r.id == key)
            .context("Expired review ID")?;
        if rec.worker.as_ref().is_some_and(|w| w.is_finished())
            && let Some(worker) = rec.worker.take()
        {
            rec.reply = match worker.join() {
                Ok(Ok((reply, file))) => {
                    rec.file = file;
                    reply
                }
                Ok(Err(err)) => json!({"state":"failed","error":format!("{err:#}")}),
                Err(_) => json!({"state":"failed","error":"Review worker stopped"}),
            };
        }
        if s(&rec.reply, "state") == "failed" {
            bail!("{}", s(&rec.reply, "error"))
        }
        let mut reply = rec.reply.clone();
        let live = if rec.proposal.is_empty() {
            Some(&e.project)
        } else {
            proposals::pending(e)
                .filter(|(token, _)| token == &rec.proposal)
                .map(|(_, p)| &p.project)
        };
        let stale = rec.displayed.as_ref().is_some_and(|at| *at != displayed(e))
            || rec.revision != e.revision
            || live.is_none_or(|p| !std::sync::Weak::ptr_eq(&rec.doc, &Arc::downgrade(p)));
        reply["stale"] = json!(stale);
        reply["currentRevision"] = json!(e.revision);
        reply["reviewId"] = json!(key);
        reply["revision"] = json!(rec.revision);
        Ok(reply)
    }
    pub(super) fn review(&mut self, e: &Editor, a: &Value, gpu: &Gpu) -> Result<Value> {
        let op = s(a, "op");
        let key = s(a, "reviewId");
        ensure!(
            a.get("guide").is_none()
                || (op != "review_audio" && key.is_empty() && s(a, "baseline").is_empty()),
            "Select a guide on the initial picture review. Polls and baselines keep its guide."
        );
        for id in [key, s(a, "baseline")] {
            if !id.is_empty()
                && let Some(previous) = self.list.iter().find(|v| v.id == id)
            {
                ensure!(previous.op == op, "Use {} for this review", previous.op);
            }
        }
        if !key.is_empty() {
            return self.poll(e, op, key);
        }
        ensure!(
            !e.in_gesture(),
            "Finish the current edit before starting a review"
        );
        let audio = op == "review_audio";
        let set = op == "review_set";
        if let Some(rec) = self.list.iter().find(|r| {
            audio == (r.op == "review_audio") && r.worker.as_ref().is_some_and(|w| !w.is_finished())
        }) {
            bail!("Wait for review {} to finish or poll it by reviewId", rec.id);
        }
        let baseline = s(a, "baseline");
        let prior = if baseline.is_empty() {
            None
        } else {
            let rec = self
                .list
                .iter()
                .find(|r| r.op == op && r.id == baseline && s(&r.reply, "state") == "done")
                .context("Choose a completed review as baseline")?;
            ensure!(
                s(&rec.reply, "beforeTake").is_empty(),
                "Use a single-take review as the baseline"
            );
            Some(rec.reply.clone())
        };
        let mut args = a.clone();
        if let Some(saved) = &prior {
            ensure!(
                s(a, "source").is_empty() || s(a, "source") == s(saved, "source"),
                "Use the baseline's source"
            );
            for key in ["view", "source", "eye", "aim", "roll", "fov", "frames", "guide"] {
                if saved.get(key).is_some() {
                    args[key] = saved[key].clone();
                }
            }
        }
        let guide = requested_guide(e, &args)?;
        let explicit = proposals::take(e, &args)?;
        let take = s(a, "take");
        ensure!(
            explicit.is_none() || take != "original",
            "Omit proposal for the original"
        );
        let stage = explicit.or_else(|| {
            proposals::pending(e).map(|q| &q.1).filter(|p| {
                matches!(take, "compare" | "draft") || take != "original" && b(&p.report, "showDraft")
            })
        });
        ensure!(
            stage.is_some() || !matches!(take, "draft" | "compare"),
            "No draft available"
        );
        let proposal = stage
            .and_then(|_| proposals::pending(e))
            .map_or(String::new(), |q| q.0.clone());
        let doc = stage.map_or_else(|| e.project.clone(), |p| p.project.clone());
        ensure!(!crate::documents::pristine(&doc), "Add a Scene to review first");
        let visible = Scope::current(e)?;
        let id = if !s(&args, "source").is_empty() {
            s(&args, "source")
        } else {
            stage.map_or(&*visible.path, |p| s(&p.report, "source"))
        };
        let scope = Scope::resolve(&doc, id)?;
        let scene = doc.source(&scope.source).context("Missing source")?;
        ensure!(
            scene.is_set == set,
            "Use review_set for a Set and review_scene or review_audio for a Scene"
        );
        let compare = (take == "compare").then_some(e.project.clone());
        if compare.is_some() {
            Scope::resolve(&e.project, &scope.path).context("There is no matching live shot to compare")?;
        }
        let head = e.focus.time.saturating_add(visible.origin);
        let world = set || s(&args, "view") == "3d";
        if let Some(old) = &prior {
            let shape = if world {
                [1600, 900]
            } else {
                scene.dimensions(&doc)
            };
            ensure!(
                old["shape"] == json!(shape),
                "The Scene shape has changed. Start a new review"
            );
            ensure!(
                arr(old, "frames").iter().all(|value| value
                    .as_i64()
                    .is_some_and(|v| v >= scope.first as i64 && v <= scope.last as i64)),
                "The saved ticks no longer fit this placement"
            );
        }
        if !audio && world && (args.get("eye").is_some() || args.get("aim").is_some()) {
            input_pose(&args)?;
        }
        let sampling = if audio {
            None
        } else {
            Some(Sampling::new(
                &doc,
                stage.map(|_| e.project.as_ref()),
                scene,
                &scope,
                &args,
                head,
            )?)
        };
        let draft_name = stage.map_or_else(String::new, |p| p.label.clone());
        let key = session_id();
        let root = e.root.clone();
        let plan = Plan {
            doc: doc.clone(),
            scope,
            root,
            args,
            compare,
            baseline: prior,
            revision: e.revision,
            sampling,
            guide,
            draft_name,
            take: if stage.is_none() {
                "original"
            } else if take == "compare" {
                "compare"
            } else {
                "draft"
            },
        };
        let gpu = gpu.clone();
        let worker = std::thread::Builder::new()
            .name("Review source".into())
            .spawn(move || {
                if audio {
                    plan.audio()
                } else {
                    plan.picture(gpu, set)
                }
            })?;
        while self.list.len() >= 8 {
            if let Some(i) = self
                .list
                .iter()
                .position(|r| r.worker.as_ref().is_none_or(|w| w.is_finished()))
            {
                self.list.remove(i);
            } else {
                break;
            }
        }
        self.list.push_back(Record {
            id: key.clone(),
            op: op.into(),
            doc: Arc::downgrade(&doc),
            revision: e.revision,
            proposal,
            displayed: (take.is_empty() && s(a, "proposal").is_empty()).then(|| displayed(e)),
            worker: Some(worker),
            file: None,
            reply: json!({"state":"rendering"}),
        });
        self.poll(e, op, &key)
    }
}
struct Plan {
    doc: Arc<Project>,
    root: PathBuf,
    scope: Scope,
    args: Value,
    compare: Option<Arc<Project>>,
    baseline: Option<Value>,
    revision: u64,
    sampling: Option<Sampling>,
    guide: Guide,
    draft_name: String,
    take: &'static str,
}
fn db(x: f64) -> f64 {
    (200. * x.max(0.000001).log10()).round_ties_even() / 10.
}
impl Plan {
    fn audio(self) -> Result<ReviewResult> {
        let mut file = None;
        let first = int(&self.args, "first", self.scope.first);
        let last = int(&self.args, "last", first.saturating_add(479).min(self.scope.last));
        ensure!(
            first >= self.scope.first && last >= first && last <= self.scope.last && last - first < 480,
            "Use up to 480 ticks within {}–{}",
            self.scope.first,
            self.scope.last
        );
        let delivery = match s(&self.args, "delivery") {
            "" => "inline",
            k => k,
        };
        ensure!(
            matches!(delivery, "levels" | "file" | "inline"),
            "Unsupported audio delivery"
        );
        let group = s(&self.args, "group");
        let sc = self.doc.source(&self.scope.source).context("Missing Scene")?;
        if !group.is_empty() {
            ensure!(
                sc.layer(group).is_some_and(|l| l.audio()),
                "Select an audio, video or Scene layer"
            );
        }
        let mut job = Sound::new(&self.doc, &self.root, &self.scope.clock, first, last - first + 1);
        let mut route = self.scope.layers.clone();
        if !group.is_empty() {
            route.push(group.into());
            job.route = &route;
        }
        let mut mixer = Mixer::default();
        let samples = mixer.mix(&job)?;
        let mut peak = 0_f64;
        let mut frame = -1;
        let mut rms = vec![];
        for (i, tick) in samples.chunks(audio::TICK).enumerate() {
            let mut power = 0.;
            for v in tick.iter().flatten() {
                let value = f64::from(*v);
                if value.abs() > peak {
                    peak = value.abs();
                    frame = first + i as i32;
                }
                power += value * value;
            }
            rms.push(db((power / (tick.len() * 2) as f64).sqrt()));
        }
        let voices = mixer.voice_count();
        let mut result = json!({"state":"done","source":self.scope.path,"clock":self.scope.clock,"first":first,"last":last,
            "localFirst":self.scope.local(first),"sampleRate":48000,"ticksPerSecond":60,"samplesPerTick":800,"channels":2,"take":self.take,
            "group":group,"voices":voices,"peakDbfs":db(peak),"peakFrame":frame,"rmsDbfs":rms,"delivery":delivery});
        if delivery != "levels" {
            let mut bytes = Vec::with_capacity(samples.len() * 4 + 44);
            let size = u32::try_from(samples.len() * 4)?;
            bytes.extend(b"RIFF");
            bytes.extend((size + 36).to_le_bytes());
            bytes.extend(b"WAVEfmt ");
            bytes.extend(16_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(48000_u32.to_le_bytes());
            bytes.extend(192000_u32.to_le_bytes());
            bytes.extend(4_u16.to_le_bytes());
            bytes.extend(16_u16.to_le_bytes());
            bytes.extend(b"data");
            bytes.extend(size.to_le_bytes());
            for value in samples.into_iter().flatten() {
                bytes.extend(((value * 32768.).round_ties_even() as i16).to_le_bytes());
            }
            if delivery == "inline" {
                result["audio"] = json!(STANDARD.encode(bytes));
            } else {
                let wav = ReviewFile::write(&self.root, ".wav", &bytes)?;
                result["path"] = json!(display_path(wav.path()));
                file = Some(wav);
            }
        }
        Ok((result, file))
    }
    fn picture(self, gpu: Gpu, set: bool) -> Result<ReviewResult> {
        let (mut data, rendered) = self.render_grid(gpu, set, None)?;
        let Some(sheet) = rendered else {
            return Ok((data, None));
        };
        let mut jpeg = vec![];
        for quality in [92, 85, 72, 58, 42, 28] {
            jpeg.clear();
            JpegEncoder::new_with_quality(&mut jpeg, quality).encode_image(&sheet)?;
            if jpeg.len() <= 2_097_150 {
                break;
            }
        }
        ensure!(jpeg.len() <= 2_097_150, "Choose fewer samples for this image");
        let file = ReviewFile::write(&self.root, ".jpg", &jpeg)?;
        data["output"] = json!(display_path(file.path()));
        data["image"] = json!(STANDARD.encode(jpeg));
        Ok((data, Some(file)))
    }
    fn render_grid(
        &self,
        gpu: Gpu,
        set: bool,
        cancel: Option<&std::sync::atomic::AtomicBool>,
    ) -> Result<(Value, Option<RgbImage>)> {
        let sc = self.doc.source(&self.scope.source).context("Unknown source")?;
        let a = &self.args;
        let world = set || s(a, "view") == "3d";
        ensure!(
            world || ["eye", "aim", "fov", "roll"].iter().all(|k| a.get(k).is_none()),
            "Use view=3d to choose an angle"
        );
        let sampling = self.sampling.as_ref().context("Select review ticks")?;
        let frames = &sampling.frames;
        if frames.is_empty() {
            return Ok((
                json!({"state":"empty","take":self.take,"guide":self.guide,"frames":[],"samples":[],"cutCount":sampling.count,"source":self.scope.path}),
                None,
            ));
        }
        let n = frames.len();
        for p in std::iter::once(&self.doc).chain(self.compare.iter()) {
            crate::export::permissions::ranges(
                p,
                &self.root,
                &self.scope.source,
                frames.iter().map(|f| {
                    let local = self.scope.local(*f);
                    (local, local)
                }),
            )?;
        }
        let paired = self.baseline.is_some() || self.compare.is_some();
        let mut renderer = Renderer::new(gpu.clone())?;
        let pose = if world {
            if a.get("eye").is_some() || a.get("aim").is_some() {
                Some(input_pose(a)?)
            } else {
                Some(fit_pose(self, &mut renderer, frames)?)
            }
        } else {
            None
        };
        let source_size = if world {
            [1600, 900]
        } else {
            sc.dimensions(&self.doc)
        };
        let total = n as u32 * if paired { 2 } else { 1 };
        let factor = (64. / f64::from(source_size[0].min(source_size[1]).max(1)))
            .max(if n == 1 { 960. } else { 480. } / f64::from(source_size[0].max(source_size[1]).max(1)));
        let [width, height] =
            source_size.map(|side| ((f64::from(side) * factor / 2.).round().clamp(1., 4096.) as u32) * 2);
        let step = if paired || sampling.mode == "cuts" && total.is_multiple_of(2) {
            2
        } else {
            1
        };
        let mut best = None;
        for cols in (step..=total.min(8)).step_by(step as usize) {
            let rows = total.div_ceil(cols);
            let scale = 1.0f64
                .min((1872 - 10 * (cols - 1)) as f64 / (cols * width) as f64)
                .min((1558 - 10 * (rows - 1) - rows * 32) as f64 / (rows * height) as f64);
            let aspect = (cols * width) as f64 / (rows * (height + 32)) as f64;
            let score = scale * (total as f64 / (cols * rows) as f64).powf(0.45)
                / (1. + 0.13 * (aspect / 1.5).ln().abs());
            if best.is_none_or(|(last, ..): (f64, u32, u32, f64)| last < score) {
                best = Some((score, cols, rows, scale));
            }
        }
        let (_, cols, rows, scale) = best.context("Choose a review frame")?;
        let w = ((width as f64 * scale) as u32).max(1);
        let h = ((height as f64 * scale) as u32).max(1);
        let mut sheet = RgbImage::from_pixel(
            (28 + w * cols + (cols - 1) * 10).max(460),
            62 + (h + 32) * rows + (rows - 1) * 10,
            Rgb([21, 24, 27]),
        );
        let mut labels = Labels::default();
        let description = if paired {
            "Before and after"
        } else {
            &sampling.mode
        };
        let overlay = self.guide.layout(w, h);
        let heading = self
            .guide
            .label()
            .map(|name| format!("{description}    ·    {name}"));
        labels.heading(&mut sheet, &sc.name, heading.as_deref().unwrap_or(description))?;
        let mut warnings = BTreeSet::new();
        let mut samples = vec![];
        let baseline = self
            .baseline
            .as_ref()
            .map(|v| -> Result<_> {
                let bytes = STANDARD.decode(s(v, "image"))?;
                let img = image::load_from_memory(&bytes)?.to_rgb8();
                Ok((v, img))
            })
            .transpose()?;
        let mut draw = |project: &Project, tick: i32| -> Result<RgbImage> {
            let source = project
                .source(&self.scope.source)
                .context("Missing counterpart")?;
            ensure!(
                tick >= 0 && tick < source.ticks,
                "Tick {tick} is outside {}",
                source.name
            );
            let mut view = View::new(project, source, &self.root, tick, [w, h]);
            view.lens = pose;
            let rendered = renderer.render(&view)?;
            warnings.extend(rendered.warnings);
            let rgba = gpu.pixels(&rendered.texture)?;
            Ok(image::DynamicImage::ImageRgba8(rgba).into_rgb8())
        };
        let mut actual = Vec::with_capacity(n);
        for (i, &cue) in frames.iter().enumerate() {
            ensure!(
                !cancel.is_some_and(|v| v.load(std::sync::atomic::Ordering::Relaxed)),
                "Review closed"
            );
            let mut frame = cue;
            let mut t = self.scope.local(frame);
            let slot = i as u32 * if paired { 2 } else { 1 };
            let left = 14 + slot % cols * (w + 10);
            let y = 48 + slot / cols * (h + 42);
            let x = if paired { left + w + 10 } else { left };
            let mut now = draw(&self.doc, t)?;
            let reason = sampling.reason(cue, i);
            if sampling.highlight
                && !paired
                && matches!(reason.as_ref(), "overview" | "key" | "camera key")
                && flat(&now)
            {
                let lo = if i == 0 {
                    sampling.first
                } else {
                    (frames[i - 1] + cue) / 2 + 1
                };
                let hi = if i + 1 == n {
                    sampling.last
                } else {
                    (frames[i + 1] + cue) / 2
                };
                for weight in [1, 2, 3] {
                    let toward = if cue - lo > hi - cue { lo } else { hi };
                    let candidate = cue + (toward - cue) * weight / 4;
                    if candidate == cue {
                        continue;
                    }
                    let other = draw(&self.doc, self.scope.local(candidate))?;
                    if !flat(&other) {
                        frame = candidate;
                        t = self.scope.local(frame);
                        now = other;
                        break;
                    }
                }
            }
            // Decide which frame to show before drawing a guide: a grid must
            // not turn an otherwise flat image into a sampling candidate.
            actual.push(frame);
            if let Some(overlay) = &overlay {
                overlay.stamp(&mut now);
            }
            if let Some(doc) = &self.compare {
                let mut old = draw(doc, t)?;
                if let Some(overlay) = &overlay {
                    overlay.stamp(&mut old);
                }
                image::imageops::replace(&mut sheet, &old, i64::from(left), i64::from(y));
            } else if let Some((info, old)) = &baseline {
                let cell = arr(info, "samples").get(i).context("Missing baseline sample")?;
                let ox = int(cell, "x", 0).max(0) as u32;
                let oy = int(cell, "y", 0).max(0) as u32;
                let ow = int(info, "tileWidth", w as i32).max(1) as u32;
                let oh = int(info, "tileHeight", h as i32).max(1) as u32;
                ensure!(
                    ox.saturating_add(ow) <= old.width() && oy.saturating_add(oh) <= old.height(),
                    "Baseline does not contain this tile"
                );
                let before = image::imageops::crop_imm(old, ox, oy, ow, oh).to_image();
                let resized = image::imageops::resize(&before, w, h, image::imageops::FilterType::Triangle);
                image::imageops::replace(&mut sheet, &resized, i64::from(left), i64::from(y));
            }
            image::imageops::replace(&mut sheet, &now, i64::from(x), i64::from(y));
            if paired {
                labels.frame(&mut sheet, [left, y + h, w], frame, Version::Before)?;
            }
            labels.frame(
                &mut sheet,
                [x, y + h, w],
                frame,
                if paired { Version::After } else { Version::Single },
            )?;
            samples.push(json!({"frame":frame,"local":t,"x":x,"y":y,"reason":reason,"cueFrame":cue,"adjustment":if cue==frame{""}else{"flat"}}));
        }
        let mut result = json!({"state":"done","source":self.scope.path,"sceneName":sc.name,"clock":self.scope.clock,
            "reviewTool":if set{"review_set"}else{"review_scene"},"take":self.take,"mode":sampling.mode,"view":if world{"3d"}else{"output"},
            "first":sampling.first,"last":sampling.last,"timelineFps":60,"width":width,"height":height,"sheetWidth":sheet.width(),"sheetHeight":sheet.height(),"tileWidth":w,"tileHeight":h,
            "shape":source_size,"draftName":self.draft_name,"beforeRevision":self.baseline.as_ref().map(|v|&v["revision"]),"beforeLocal":self.baseline.as_ref().map(|data|arr(data,"samples").iter().map(|v|v["local"].clone()).collect::<Vec<_>>()),
            "frames":actual,"samples":samples,"cutCount":sampling.count,"next":sampling.next,"completed":total,"total":total,"beforeTake":if self.baseline.is_some(){"baseline"}else if paired{"original"}else{""},"baseline":s(a,"baseline"),
            "warnings":warnings.into_iter().take(32).collect::<Vec<_>>(),"revision":self.revision});
        result["guide"] = json!(self.guide);
        // A contact sheet may round each tile by a pixel when a second take
        // is added. Report framing in the original shot's coordinate space.
        if let Some(frame) = self.guide.layout(source_size[0], source_size[1]) {
            let region = frame.polygon();
            if !region.is_empty() {
                result["guidePolygon"] = json!(region);
                result["guideEstimated"] = json!(self.guide.estimated());
            }
        }
        if let Some(p) = pose {
            result["eye"] = json!(p.eye);
            result["aim"] = json!(p.target);
            result["fov"] = json!(p.fov);
            result["roll"] = json!(p.roll);
            result["framing"] = json!(if self.baseline.is_some() {
                "baseline"
            } else if a.get("eye").is_none() {
                "fit"
            } else {
                "pose"
            });
        }
        Ok((result, Some(sheet)))
    }
}
fn flat(image: &RgbImage) -> bool {
    let mut lo = [255; 3];
    let mut hi = [0; 3];
    for rgb in image.pixels().step_by(37) {
        for k in 0..3 {
            lo[k] = lo[k].min(rgb[k]);
            hi[k] = hi[k].max(rgb[k]);
            if hi[k] - lo[k] > 9 {
                return false;
            }
        }
    }
    true
}
fn fit_pose(plan: &Plan, r: &mut Renderer, frames: &[i32]) -> Result<Lens> {
    let sc = plan
        .doc
        .source(&plan.scope.source)
        .context("Choose a 3D source")?;
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    for t in frames {
        let mut v = View::new(&plan.doc, sc, &plan.root, plan.scope.local(*t), [80, 45]);
        v.lens = Some(Lens::default());
        for item in r.render(&v)?.picks {
            let mesh = item.mesh;
            for x in [mesh.min.x, mesh.max.x] {
                for y in [mesh.min.y, mesh.max.y] {
                    for z in [mesh.min.z, mesh.max.z] {
                        let world = item.transform.transform_point3(Vec3::new(x, y, z));
                        min = min.min(world);
                        max = max.max(world);
                    }
                }
            }
        }
    }
    if !min.is_finite() {
        return Ok(Lens::default());
    }
    let target = (min + max) * 0.5;
    let fov = n(&plan.args, "fov", 42.).clamp(1., 170.) as f32;
    let distance = 0.59 * (max - min).length().max(0.5) / (0.5 * fov.to_radians()).sin();
    Ok(Lens {
        target,
        eye: target + Vec3::new(0.65, 0.43, -1.).normalize() * distance,
        fov,
        roll: n(&plan.args, "roll", 0.) as f32,
        ..Default::default()
    })
}
