// SPDX-License-Identifier: MPL-2.0
use super::*;
use crate::{
    export::{Progress, Request, Spec},
    link::session_id,
};
pub(super) fn status(p: Progress) -> Result<Value> {
    let mut data = serde_json::to_value(&p)?;
    let db = 20. * p.peak.max(0.000001).log10();
    data["output"] = json!(display_path(&p.file));
    data["state"] = json!(if p.running {
        "running"
    } else if !p.error.is_empty() {
        "failed"
    } else if p.phase == "Complete" {
        "done"
    } else if p.phase == "Cancelled" {
        "cancelled"
    } else {
        "idle"
    });
    data["job"] = json!(p.id);
    data["audioPeakDbfs"] = json!(db);
    data["audioOver"] = json!(p.peak > 1.);
    data["renderFps"] = json!(if p.seconds > 0. {
        f64::from(p.done) / p.seconds
    } else {
        0.
    });
    data["completed"] = json!(p.done);
    if let Some(folder) = p.stems_path.as_ref() {
        data["stemsPath"] = json!(display_path(folder));
    }
    data["transfer"] = json!(if p.encoder.is_empty() {
        "GPU readback"
    } else if p.encoder == "libx264" {
        "RGBA readback + software BT.709"
    } else {
        "GPU NV12 + asynchronous readback"
    });
    if p.encoder == "libx264" {
        data["encoder"] = json!("CPU · libx264");
    }
    data["progress"] = json!(p.done as f64 / p.total.max(1) as f64);
    Ok(data)
}
pub(super) fn start(e: &Editor, gpu: &Gpu, job: &mut Job, a: &Value) -> Result<Value> {
    let image = s(a, "op") == "preview_frame";
    ensure!(
        image || a.get("guide").is_none(),
        "Use guide with preview_frame or review_scene. Video exports have no guide."
    );
    let guide = if image {
        Some(review::requested_guide(e, a)?)
    } else {
        None
    };
    let scope = scope::Scope::resolve(&e.project, s(a, "source"))?;
    let first = int(a, if image { "frame" } else { "first" }, scope.first);
    let last = if image { first } else { int(a, "last", scope.last) };
    ensure!(
        first >= scope.first && last >= first && last <= scope.last,
        "Specify a range within {}–{}",
        scope.first,
        scope.last
    );
    let scene = e.project.source(&scope.source).context("Missing source")?;
    ensure!(!scene.is_set, "Place this Set in a scene or use review_set");
    let width = int(a, "width", 0);
    let size = crate::export::dimensions(scene.dimensions(&e.project), u32::try_from(width)?)?;
    let rate = if let Some(v) = a.get("fps") {
        Rate::code(v.as_f64().context("Expected frame rate")?)?
    } else {
        e.project.rate
    };
    let parent = e.root.join("exports");
    if !parent.exists() {
        std::fs::create_dir(&parent)?;
    }
    ensure!(
        parent.is_dir()
            && !parent.is_symlink()
            && parent.canonicalize()?.parent() == Some(e.root.canonicalize()?.as_path()),
        "Use a local exports folder"
    );
    let ext = if image { "png" } else { "mp4" };
    let name = slug(&scene.name).chars().take(80).collect::<String>();
    let path = parent.join(format!("{name} - {first}-{last} - {}.{ext}", &session_id()[..8]));
    let spec = Spec {
        scene: scene.id.clone(),
        path,
        first: scope.local(first),
        last: scope.local(last),
        size,
        rate,
        audio: !image,
        image,
        replacement: None,
        stems: b(a, "stems"),
        audio_source: Some((scope.clock, first)),
        encoder: if s(a, "acceleration") == "software" {
            "CPU"
        } else {
            "Auto"
        }
        .into(),
        quality: 18,
    };
    let requested = if s(a, "source").is_empty() {
        scope.path
    } else {
        s(a, "source").to_owned()
    };
    job.launch_request(
        e.project.clone(),
        e.root.clone(),
        gpu.clone(),
        spec,
        Some(Request {
            source: requested,
            first,
            guide,
        }),
    )?;
    status(job.status())
}
