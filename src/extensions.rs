// SPDX-License-Identifier: MPL-2.0
//! Out-of-process FBX decoding and explicit, session-only Python approval.
//! A child process protects the editor from crashes. It is not a sandbox.
use crate::{geometry::Geometry, media, model::*};
use anyhow::{Context, Result, bail, ensure};
use crossbeam_channel::{Sender, bounded};
use parking_lot::RwLock;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Arc,
    time::Duration,
};

fn resources() -> Result<(PathBuf, PathBuf)> {
    let exe = std::env::current_exe()?;
    let runtime = exe.parent().context("Missing app path")?.join("Runtime");
    #[cfg(debug_assertions)]
    let (runtime, tools) = {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        if root.join("Runtime").is_dir() {
            (root.join("Runtime"), root.join("tools/Render"))
        } else {
            let dir = runtime.join("Tools/Render");
            (runtime, dir)
        }
    };
    #[cfg(not(debug_assertions))]
    let tools = runtime.join("Tools/Render");
    let interpreter = crate::runtime::python(&runtime);
    ensure!(
        interpreter.is_file() && tools.is_dir(),
        "Install the optional Python runtime beside Rekala Studio"
    );
    Ok((interpreter, tools))
}
pub fn template(kind: &str) -> Result<PathBuf> {
    ensure!(
        matches!(kind, "2d" | "3d" | "effect" | "transition"),
        "Choose a script type"
    );
    Ok(resources()?.1.join("templates").join(format!("object_{kind}.py")))
}
pub fn scripted(v: &Value) -> bool {
    s(v, "kind") == "script" && !b(v, "gpu") && s(v, "path").to_lowercase().ends_with(".py")
}
#[derive(Debug, Default, Clone)]
pub struct Grants(Arc<RwLock<BTreeSet<(PathBuf, String)>>>);
// Approval is a session setting and never makes a project dirty.
impl PartialEq for Grants {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || *self.0.read() == *other.0.read()
    }
}
impl Grants {
    pub fn allowed(&self, root: &Path, asset: &Value) -> bool {
        scripted(asset)
            && self
                .0
                .read()
                .contains(&(root.join(s(asset, "path")), s(asset, "hash").to_owned()))
    }
    pub fn approve(&self, root: &Path, asset: &Value) -> Result<()> {
        self.apply_review(root, [(asset, true)])
    }
    /// Check every selected file before changing any session permission.
    /// A project can contain aliases. Conflicting choices for one file are ambiguous.
    pub fn apply_review<'a>(
        &self,
        root: &Path,
        files: impl IntoIterator<Item = (&'a Value, bool)>,
    ) -> Result<()> {
        let mut checked = std::collections::BTreeMap::new();
        for (asset, allow) in files {
            ensure!(scripted(asset), "Select a Python object");
            let key = root.join(s(asset, "path"));
            let version = allow.then(|| s(asset, "hash").to_owned());
            if let Some(other) = checked.get(&key) {
                ensure!(
                    other == &version,
                    "The same file has conflicting choices. Review the duplicate scripts."
                );
                continue;
            }
            // Revoking a grant must also work when the file is missing.
            if version.is_some() {
                verify_script(root, asset)?;
            }
            checked.insert(key, version);
        }
        let mut state = self.0.write();
        state.retain(|(path, _)| !checked.contains_key(path));
        state.extend(checked.into_iter().filter_map(|(p, h)| h.map(|v| (p, v))));
        Ok(())
    }
    /// A stale watcher snapshot must never revoke a newer review at the same path.
    /// This updates the UI promptly. Execution still verifies the bytes independently.
    pub fn withdraw_changed(&self, root: &Path, asset: &Value) -> bool {
        if !self.allowed(root, asset) || verify_script(root, asset).is_ok() {
            return false;
        }
        self.0
            .write()
            .remove(&(root.join(s(asset, "path")), s(asset, "hash").to_owned()))
    }
    pub fn revoke(&self, root: &Path, asset: &Value) {
        self.0.write().retain(|(p, _)| *p != root.join(s(asset, "path")));
    }
    pub fn clear(&self) {
        self.0.write().clear();
    }
}
pub fn metadata(file: &Path) -> Result<Value> {
    let gpu = crate::media::formats::LOOK.matches(file);
    let header = if gpu {
        crate::material::header(file)?
    } else {
        ensure!(
            file.metadata()?.len() <= 2 * 1024 * 1024,
            "Python file exceeds 2 MiB"
        );
        let mut header = None;
        for line in BufReader::new(fs::File::open(file)?).lines().take(10) {
            let line = line?;
            let line = line.trim_start_matches('\u{feff}').trim();
            if let Some(json) = line
                .strip_prefix("# rekala:")
                .or_else(|| line.strip_prefix("# mvstudio:"))
            {
                header = Some(json.to_owned());
                break;
            }
        }
        let data = header.context("Add a # rekala: header in the first ten lines")?;
        serde_json::from_str(&data).context("Invalid Scripted Object header")?
    };
    let kind = if !gpu && header.get("kind").is_none() {
        "2d"
    } else {
        s(&header, "kind")
    };
    ensure!(
        matches!(kind, "2d" | "effect" | "transition")
            || !gpu && kind == "3d"
            || gpu && matches!(kind, "surface" | "unity" | "world"),
        "Unsupported extension kind {kind}"
    );
    let mut params = vec![];
    let mut ids = BTreeSet::<String>::new();
    let values = if header.get("parameters").is_some() {
        arr(&header, "parameters")
    } else {
        arr(&header, "inputs")
    };
    let mut handles = 0;
    if let Some(flag) = header.get("timeDependent") {
        ensure!(flag.is_boolean(), "timeDependent must be true or false");
    }
    ensure!(values.len() <= 128, "Too many extension controls");
    for spec in values {
        let id = s(spec, "id");
        ensure!(
            !id.is_empty()
                && id.len() <= 64
                && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && ids.insert(id.to_owned()),
            "Invalid or repeated control ID"
        );
        let control = if s(spec, "kind").is_empty() {
            if !arr(spec, "choices").is_empty() || !arr(spec, "options").is_empty() {
                "choice"
            } else {
                "number"
            }
        } else {
            s(spec, "kind")
        };
        let mut p = spec.clone();
        if s(spec, "label").is_empty() {
            p["label"] = json!(id);
        }
        p["kind"] = json!(control);
        ensure!(
            s(spec, "unit").chars().count() <= 16
                && !s(spec, "unit").chars().any(char::is_control)
                && s(spec, "help").chars().count() <= 350,
            "Shorten the unit or help for {id}"
        );
        if control == "text" {
            ensure!(
                !gpu && kind != "transition",
                "{id} must be numeric in Rekala Looks and transitions"
            );
            let text = match spec.get("default").or_else(|| spec.get("text")) {
                None => "",
                Some(v) => v.as_str().with_context(|| format!("Enter text for {id}"))?,
            };
            crate::model::validate_content(&format!("param_{id}"), text)?;
            p["text"] = json!(text);
            p["start"] = json!(0.);
        } else {
            let whole = matches!(control, "choice" | "enum" | "integer" | "toggle");
            let (min, max) = match control {
                "choice" | "enum" => {
                    let list = if !arr(spec, "options").is_empty() {
                        arr(spec, "options")
                    } else {
                        arr(spec, "choices")
                    };
                    ensure!(
                        (2..=64).contains(&list.len())
                            && list.iter().all(|v| v.as_str().is_some_and(valid_name)),
                        "Give {id} between 2 and 64 choices"
                    );
                    p["options"] = json!(list);
                    (0., (list.len() - 1) as f64)
                }
                "toggle" => (0., 1.),
                "number" | "angle" | "integer" => (
                    n(spec, "min", if gpu { -1e6 } else { 0. }),
                    n(spec, "max", if gpu { 1e6 } else { 1. }),
                ),
                _ => bail!("Unknown control type {control} on {id}"),
            };
            let start = match spec
                .get("default")
                .or_else(|| spec.get("start"))
                .or_else(|| spec.get("value"))
            {
                Some(Value::Bool(v)) if control == "toggle" => f64::from(*v),
                Some(v) => v
                    .as_f64()
                    .with_context(|| format!("Enter a numeric default for {id}"))?,
                None => 0.,
            };
            let step = n(spec, "step", if whole { 1. } else { 0.005 });
            ensure!(
                min < max && start >= min && start <= max && step > 0. && (!whole || start.fract() == 0.),
                "Check the range, step and default for {id}"
            );
            p["start"] = json!(start);
            p["min"] = json!(min);
            p["max"] = json!(max);
            p["step"] = json!(step);
        }
        let handle = s(spec, "handle");
        if !handle.is_empty() {
            handles += 1;
            ensure!(
                kind == "3d"
                    && matches!(control, "angle" | "number")
                    && handles <= 12
                    && matches!(handle, "x" | "y" | "z" | "radius" | "slider"),
                "Use up to 12 numeric 3D handles. Check {id}"
            );
        }
        params.push(p);
    }
    Ok(
        json!({"kind":"script","gpu":gpu,"scriptType":kind,"parameters":params,"about":s(&header,"description"),
        "parametersOnly":header["timeDependent"].as_bool()==Some(false),"subjectMatte":b(&header,"subjectMatte"),"surfaceInputs":header.get("surfaceInputs")}),
    )
}
struct Message {
    packet: Vec<u8>,
    pixels: Vec<Vec<u8>>,
    limit: usize,
    reply: Sender<Result<Vec<u8>>>,
}
struct Worker {
    child: Child,
    send: Sender<Message>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    fn start() -> Result<Self> {
        let (python, tools) = resources()?;
        let mut cmd = Command::new(&python);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .current_dir(&tools)
            .args(["-I", "-B", "-u"])
            .arg(tools.join("studio_extensions.py"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("Starting extension process")?;
        let mut input = child.stdin.take().context("Extension input unavailable")?;
        let mut output = child.stdout.take().context("Extension output unavailable")?;
        let (send, rx) = bounded::<Message>(1);
        std::thread::Builder::new()
            .name("Extension protocol".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    let run = || -> Result<Vec<u8>> {
                        input.write_all(&u32::try_from(job.packet.len())?.to_le_bytes())?;
                        input.write_all(&job.packet)?;
                        for image in job.pixels {
                            input.write_all(&image)?;
                        }
                        input.flush()?;
                        let mut size = [0; 4];
                        output.read_exact(&mut size)?;
                        let n = i32::from_le_bytes(size);
                        let length = n.unsigned_abs() as usize;
                        ensure!(
                            length > 0 && length <= if n < 0 { 16384 } else { job.limit },
                            "Unexpected extension output size"
                        );
                        let mut result = vec![0; length];
                        output.read_exact(&mut result)?;
                        if n < 0 {
                            bail!("{}", String::from_utf8_lossy(&result))
                        }
                        Ok(result)
                    };
                    if job.reply.send(run()).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self { child, send })
    }
    fn request(&mut self, query: Value, pixels: Vec<Vec<u8>>, limit: usize, timeout: u64) -> Result<Vec<u8>> {
        let packet = serde_json::to_vec(&query)?;
        ensure!(packet.len() < 4 * 1024 * 1024, "Extension request too large");
        let (reply, receive) = bounded(1);
        self.send
            .try_send(Message {
                packet,
                pixels,
                limit,
                reply,
            })
            .map_err(|_| anyhow::anyhow!("Extension process unavailable"))?;
        receive
            .recv_timeout(Duration::from_secs(timeout))
            .context("Extension timed out or stopped")?
    }
}
pub fn fbx(path: &Path) -> Result<Geometry> {
    ensure!(
        path.extension().is_some_and(|v| v.eq_ignore_ascii_case("fbx"))
            && path.metadata()?.len() <= 512 * 1024 * 1024,
        "Invalid FBX file"
    );
    let packed = Worker::start()?.request(
        json!({"op":"fbx","path":path.canonicalize()?}),
        vec![],
        1024 * 1024 * 1024,
        120,
    )?;
    Geometry::packed(&packed, true)
}

#[derive(Default)]
pub struct Callback {
    pub(crate) calls: u64,
    worker: Option<Worker>,
    active: String,
}
pub fn check(project: &Project, root: &Path, a: &Value) -> Result<()> {
    ensure!(
        project.grants.allowed(root, a),
        "Python is off. Review this file in Scripts to run it."
    );
    verify_script(root, a)
}
fn verify_script(root: &Path, a: &Value) -> Result<()> {
    let path = resolve(root, s(a, "path"))?;
    ensure!(
        path.metadata()?.len() <= 2 * 1024 * 1024 && media::digest(&path)? == s(a, "hash"),
        "The script changed. Reload and review the updated file."
    );
    Ok(())
}
impl Callback {
    pub fn run(
        &mut self,
        project: &Project,
        root: &Path,
        id: &str,
        mut job: Value,
        pixels: Vec<Vec<u8>>,
    ) -> Result<Vec<u8>> {
        let a = project.asset(id).context("Missing Scripted Object")?;
        check(project, root, a)?;
        let op = match s(a, "scriptType") {
            "2d" => "draw",
            "3d" => "mesh",
            "effect" => "effect",
            "transition" => "transition",
            _ => bail!("Invalid callback"),
        };
        let path = resolve(root, s(a, "path"))?;
        job["path"] = json!(path);
        job["hash"] = json!(s(a, "hash"));
        job["op"] = json!(op);
        let required = match op {
            "effect" => 1,
            "transition" => 2,
            _ => 0,
        };
        let len = if op == "mesh" {
            256 * 1024 * 1024
        } else {
            let w = int(&job, "w", 0);
            let h = int(&job, "h", 0);
            ensure!(
                w > 0 && h > 0 && i64::from(w) * i64::from(h) <= 33_554_432,
                "Unsupported script resolution"
            );
            (w * h * 4) as usize
        };
        ensure!(
            pixels.len() == required && pixels.iter().all(|x| x.len() == len),
            "Invalid script input dimensions"
        );
        if self.active != project.id || self.worker.is_none() {
            self.worker = Some(Worker::start()?);
            self.active = project.id.clone();
        }
        self.calls += 1;
        let result = self
            .worker
            .as_mut()
            .context("Script service unavailable")?
            .request(job, pixels, len, 15);
        if result.is_err() {
            self.worker = None;
        }
        let bytes = result?;
        ensure!(op == "mesh" || bytes.len() == len, "Bad image dimensions");
        Ok(bytes)
    }
}
