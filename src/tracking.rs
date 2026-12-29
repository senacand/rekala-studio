// SPDX-License-Identifier: MPL-2.0
//! Bounded translation tracking. The decoder owns a snapshot of source frame
//! numbers and can never mutate a live project. Applying a path is one edit.
mod marker;
mod path;
use crate::{
    editor::Editor,
    media::{Decoders, fit},
    model::*,
    scope::Scope,
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
pub use path::{Binding, Method};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{self, Receiver},
    },
};
const LIMIT: i32 = 1800;
#[derive(Clone, Copy)]
pub struct Sample {
    pub uv: Vec2,
    pub confidence: f32,
}
pub struct Scan {
    pub id: String,
    pub revision: u64,
    pub group: String,
    pub first: i32,
    pub end: i32,
    pub scope: Scope,
    project: String,
    pending: Receiver<Result<Vec<Sample>, String>>,
    cancel: Arc<AtomicBool>,
    progress: Arc<AtomicU32>,
    result: Option<Result<Vec<Sample>, String>>,
}
impl Drop for Scan {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
#[derive(Default)]
pub struct Tracker {
    pub scan: Option<Scan>,
}
impl Tracker {
    pub fn start(&mut self, e: &Editor, id: &str, range: [i32; 2], uv: Vec2, size: f32) -> Result<String> {
        ensure!(
            !e.in_gesture() && e.proposal.is_none(),
            "Finish the current edit first"
        );
        let scope = Scope::current(e)?;
        let sc = e.scene()?;
        let row = sc
            .layer(id)
            .filter(|l| l.kind == "video" && l.canvas() && !l.world())
            .context("Select a 2D video in this Scene")?;
        let first = if range[0] < 0 {
            e.focus.time + scope.origin
        } else {
            range[0]
        };
        let limit = scope
            .last
            .min(row.end().saturating_sub(1).saturating_add(scope.origin));
        let end = if range[1] < 0 {
            first.saturating_add(LIMIT - 1).min(limit)
        } else {
            range[1]
        };
        ensure!(
            (scope.first..=limit).contains(&first) && scope.local(first) >= row.start,
            "Start inside the video"
        );
        ensure!(
            end > first && end <= limit && end.saturating_sub(first) < LIMIT,
            "Choose 2 to 1800 ticks inside the video"
        );
        ensure!(
            uv.is_finite()
                && uv.min_element() >= 0.
                && uv.max_element() <= 1.
                && (0.03..=0.32).contains(&size),
            "Use source coordinates between 0 and 1 and a box size from 0.03 to 0.32"
        );
        let asset = e.project.asset(&row.asset).context("Missing video")?;
        let path = e.project.asset_file(&e.root, asset)?;
        let dims = fit(
            [
                int(asset, "width", 0).max(1) as u32,
                int(asset, "height", 0).max(1) as u32,
            ],
            480,
        );
        let duration = int(asset, "frames", row.length).max(1);
        let task = Task {
            path,
            dims,
            uv,
            size,
            indices: (first..=end)
                .map(|i| row.video_tick(scope.local(i), duration))
                .collect(),
        };
        let (send, pending) = mpsc::sync_channel(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(AtomicU32::new(0));
        let stop = cancel.clone();
        let counter = progress.clone();
        std::thread::Builder::new()
            .name("Video tracking".into())
            .spawn(move || {
                let r = task.run(&stop, &counter).map_err(|e| format!("{e:#}"));
                let _ = send.send(r);
            })?;
        let token = uuid::Uuid::new_v4().simple().to_string();
        self.scan = Some(Scan {
            id: token.clone(),
            project: e.project.id.clone(),
            revision: e.revision,
            scope,
            group: id.into(),
            first,
            end,
            pending,
            cancel,
            progress,
            result: None,
        });
        Ok(token)
    }
    pub fn get(&mut self, e: &Editor, id: &str) -> Result<&Scan> {
        let scan = self
            .scan
            .as_mut()
            .filter(|s| s.id == id)
            .context("Measure the motion again. The result expired")?;
        let scope = Scope::current(e)?;
        ensure!(
            scan.project == e.project.id
                && scan.revision == e.revision
                && scope.path == scan.scope.path
                && scope.origin == scan.scope.origin,
            "This track belongs to another Scene or revision"
        );
        if scan.result.is_none() {
            match scan.pending.try_recv() {
                Ok(r) => scan.result = Some(r),
                Err(mpsc::TryRecvError::Empty) => (),
                Err(_) => bail!("Tracking stopped before a result was available"),
            }
        }
        if let Some(Err(msg)) = &scan.result {
            bail!("{msg}")
        }
        Ok(scan)
    }
    pub fn handle(&mut self, e: &mut Editor, a: &Value) -> Result<Value> {
        let group = s(a, "group");
        let mut token = s(a, "reviewId").to_owned();
        if s(a, "op") == "apply_motion" {
            let method = Method::parse(s(a, "kind"))?;
            let count = self.get(e, &token)?.apply(e, group, method, b(a, "enabled"))?;
            return Ok(json!({"group":group,"keysPerAxis":count}));
        }
        if token.is_empty() {
            let [u, v] = arr(a, "points") else {
                bail!("Supply points=[u,v] in the uncropped picture")
            };
            let uv = Vec2::new(
                u.as_f64().context("Invalid u")? as f32,
                v.as_f64().context("Invalid v")? as f32,
            );
            token = self.start(
                e,
                group,
                [int(a, "first", -1), int(a, "last", -1)],
                uv,
                n(a, "value", 0.09) as f32,
            )?;
        }
        let scan = self.get(e, &token)?;
        let Some(points) = scan.samples() else {
            return Ok(json!({"reviewId":token,"state":"analyzing","progress":scan.progress()}));
        };
        let n = points.len().min(8);
        let samples = (0..n)
            .map(|j| {
                let i = j * (points.len() - 1) / n.saturating_sub(1).max(1);
                let p = points[i];
                json!({"frame":scan.first+i as i32,"u":p.uv.x,"v":p.uv.y,"score":p.confidence})
            })
            .collect::<Vec<_>>();
        let centers=scan.centers(e.scene()?).take(16).map(|(l,c,owner)|json!({
             "group":l.id,"name":l.name,"owner":owner,"kind":s(&l.meta,"effectType"),
             "x":format!("{}.{}",l.id,c.x),"y":format!("{}.{}",l.id,c.y),"hasKeys":c.animated(l),"colorFollow":c.color(l)
        })).collect::<Vec<_>>();
        Ok(
            json!({"reviewId":token,"state":"done","scene":scan.scope.source,"group":scan.group,"first":scan.first,
            "last":scan.last(),"requestedLast":scan.end,"count":points.len(),"lost":scan.lost(),"minScore":scan.min_score(),
            "samples":samples,"centers":centers}),
        )
    }
}
impl Scan {
    pub fn samples(&self) -> Option<&[Sample]> {
        self.result.as_ref()?.as_ref().ok().map(Vec::as_slice)
    }
    pub fn progress(&self) -> u32 {
        self.progress.load(Ordering::Relaxed)
    }
    pub fn last(&self) -> i32 {
        self.first + self.samples().map_or(0, |x| x.len()) as i32 - 1
    }
    pub fn lost(&self) -> bool {
        self.samples().is_some() && self.last() < self.end
    }
    pub fn min_score(&self) -> f32 {
        self.samples()
            .map_or(0., |p| p.iter().map(|s| s.confidence).fold(1., f32::min))
    }
}
struct Task {
    path: PathBuf,
    dims: [u32; 2],
    indices: Vec<i32>,
    uv: Vec2,
    size: f32,
}
impl Task {
    fn run(self, stop: &AtomicBool, progress: &AtomicU32) -> Result<Vec<Sample>> {
        let mut media = Decoders::default();
        let mut last = *self.indices.first().context("No video frames")?;
        let mut patch = marker::Marker::start(
            self.dims,
            self.uv,
            self.size,
            media.sample("track", &self.path, last, self.dims)?,
        )?;
        let mut out = Vec::with_capacity(self.indices.len());
        let mut point = patch.first();
        for &frame in &self.indices {
            ensure!(!stop.load(Ordering::Relaxed), "Tracking canceled");
            if frame != last {
                let Some(sample) = patch.follow(media.sample("track", &self.path, frame, self.dims)?)? else {
                    break;
                };
                point = sample;
                last = frame;
            }
            out.push(point);
            progress.store((out.len() * 100 / self.indices.len()) as u32, Ordering::Relaxed);
        }
        Ok(out)
    }
}
