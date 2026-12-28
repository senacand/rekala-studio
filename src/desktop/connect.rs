// SPDX-License-Identifier: MPL-2.0
mod launcher;
use super::*;
use launcher::Launcher;
use rekala_studio::{
    link::Link,
    mcp::{EditorView, Session, ViewChange},
};
use serde_json::json;
struct Capture {
    id: String,
    reply: serde_json::Value,
    requested: Instant,
    snapshot: Option<crossbeam_channel::Receiver<Result<PathBuf, String>>>,
}
impl Capture {
    fn advance(&mut self, ctx: &egui::Context, e: &Editor, ready: bool) -> Result<bool> {
        ensure!(
            self.requested.elapsed() < Duration::from_secs(6),
            "Workspace capture timed out. Wait for the preview to finish."
        );
        if let Some(rx) = &self.snapshot {
            return match rx.try_recv() {
                Ok(Ok(path)) => {
                    let text = pretty_path(&path);
                    self.reply["path"] = json!(text);
                    self.reply["output"] = json!(text);
                    Ok(true)
                }
                Ok(Err(msg)) => bail!("{msg}"),
                Err(crossbeam_channel::TryRecvError::Empty) => Ok(false),
                Err(_) => bail!("Workspace capture interrupted"),
            };
        }
        ensure!(
            self.reply["revision"].as_u64() == Some(e.revision)
                && self.reply["sceneFrame"].as_i64() == Some(e.focus.time.into())
                && self.reply["placement"].as_str()
                    == Some(rekala_studio::scope::Scope::current(e)?.path.as_str())
                && self.reply["scene"].as_str() == Some(e.focus.source.as_str()),
            "The timeline changed before capture"
        );
        if !ready || self.requested.elapsed() < Duration::from_millis(65) {
            return Ok(false);
        }
        let (tx, rx) = crossbeam_channel::bounded(1);
        self.snapshot = Some(rx);
        let base = rekala_studio::mcp::review_dir(&e.root)?;
        ctx.request_screenshot(move |img| {
            let write = (|| -> Result<PathBuf> {
                let file = base.join(format!(
                    "rekala-workspace-{}.png",
                    rekala_studio::link::session_id()
                ));
                let bytes = img
                    .pixels
                    .iter()
                    .flat_map(|c| c.to_srgba_unmultiplied())
                    .collect::<Vec<_>>();
                let mut out = std::io::BufWriter::new(std::fs::File::create_new(&file)?);
                use image::ImageEncoder;
                image::codecs::png::PngEncoder::new(&mut out).write_image(
                    &bytes,
                    img.width() as u32,
                    img.height() as u32,
                    image::ExtendedColorType::Rgba8,
                )?;
                std::io::Write::flush(&mut out)?;
                Ok(file)
            })();
            let _ = tx.send(write.map_err(|e| e.to_string()));
        });
        Ok(false)
    }
}
#[derive(Default)]
pub(super) struct Connection {
    pub link: Option<Link>,
    pub session: Session,
    pub connected: bool,
    capture: Option<Capture>,
}
impl App {
    pub(super) fn enable_link(&mut self) -> Result<()> {
        ensure!(self.e.is_open(), "Open a project first");
        if self.connection.link.is_none() {
            self.connection.link = Some(Link::start(&self.e.root)?);
        }
        Ok(())
    }
    pub(super) fn pump(&mut self, ctx: &egui::Context) {
        if self
            .connection
            .link
            .as_ref()
            .is_some_and(|l| !l.matches(&self.e.root))
        {
            self.connection = Connection::default();
        }
        let ready = self.capture_ready();
        let shelf = self.library_name();
        let Some(link) = self.connection.link.as_ref() else {
            return;
        };
        self.connection.connected = link.connected();
        ctx.request_repaint_after(Duration::from_millis(if self.connection.connected {
            26
        } else {
            120
        }));
        let rpc = (|| -> Result<()> {
            if let Some(c) = &mut self.connection.capture {
                ctx.request_repaint_after(Duration::from_millis(18));
                // Sample the displayed result at capture time. The request can
                // arrive while the requested frame is still being rendered.
                if ready && c.snapshot.is_none() {
                    let origin = int(&c.reply, "frame", self.e.focus.time).saturating_sub(self.e.focus.time);
                    let mut state = json!({});
                    self.preview.report(&mut state, &self.e, origin);
                    if self.e.focus.workspace == Workspace::World
                        && !self.e.focus.workspace.previewing()
                        && !self.preview.canvas_plane
                        && self.canvas.pin_layer.is_empty()
                        && self.canvas.cropping.is_empty()
                        && self.canvas.shot_visible()
                        && let Some(shot) = self.shot.as_ref()
                    {
                        shot.report_shot(&mut state, &self.e, origin);
                    }
                    for key in [
                        "preview",
                        "previewFrame",
                        "shotSource",
                        "shotFrame",
                        "shotRevision",
                    ] {
                        c.reply[key] = state[key].take();
                    }
                    c.reply["reviewEnabled"] = json!(self.e.auto_review);
                }
                match c.advance(ctx, &self.e, ready) {
                    Ok(false) => return Ok(()),
                    Ok(true) => link.write(&c.id, &c.reply)?,
                    Err(e) => link.write(&c.id, &json!({"ok":false,"error":e.to_string()}))?,
                }
                self.connection.capture = None;
                return Ok(());
            }
            let Some(request) = link.read()? else {
                return Ok(());
            };
            let operation = s(&request.body, "op");
            if self.shaders.busy()
                && matches!(
                    operation,
                    "preview_frame" | "review_scene" | "review_set" | "render_range"
                )
            {
                link.write(&request.id,&json!({"ok":false,"error":"Preparing Rekala Looks. Retry when get_context reports preparingLooks = false.","retryable":true}))?;
                return Ok(());
            }
            if self.dialogs.iter().any(|d| matches!(d, Dialog::Recover))
                && s(&request.body, "op") != "get_context"
            {
                link.write(&request.id,&json!({"ok":false,"error":"Choose whether to restore edits in Rekala Studio before continuing."}))?;
                return Ok(());
            }
            let response = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.connection
                    .session
                    .call(&mut self.e, &request.body, &self.preview.gpu(), &mut self.job)
            }));
            let mut data = match response {
                Ok(Ok(v)) => v,
                Ok(Err(e)) => json!({"ok":false,"error":format!("{e:#}"),"revision":self.e.revision}),
                Err(_) => {
                    json!({"ok":false,"error":"The editor caught an exception. Re-read the current state before retrying."})
                }
            };
            if operation == "get_context" && data.is_object() {
                data["preparingLooks"] = json!(self.shaders.busy());
            }
            if operation == "get_context"
                && s(&request.body, "mode") != "brief"
                && let Some(sc) = self.e.active()
            {
                let origin = int(&data, "frame", self.e.focus.time) - self.e.focus.time;
                let mut costs = self.frame_costs.iter().copied().collect::<Vec<_>>();
                costs.sort_unstable_by(f32::total_cmp);
                data["editorP95Ms"] = json!(
                    costs
                        .get(costs.len().saturating_sub(1) * 95 / 100)
                        .copied()
                        .unwrap_or_default()
                );
                data["exporting"] = json!(self.job.status().running);
                data["lastEditorError"] = json!(self.incident.as_ref().map_or("", |i| i.details.as_str()));
                data["recoveryScreen"] = json!(self.dialogs.iter().any(|d| matches!(d, Dialog::Recover)));
                data["reviewEnabled"] = json!(self.e.auto_review);
                data["pivot"] = json!("center");
                data["activeToolName"] = json!(if self.e.focus.workspace.previewing() {
                    "preview"
                } else if !self.canvas.cropping.is_empty() {
                    "crop"
                } else if !self.canvas.pin_layer.is_empty() {
                    "puppet"
                } else if self.e.focus.workspace == Workspace::World {
                    self.canvas.mode.id()
                } else {
                    ""
                });
                data["activeTool"] = json!(
                    viewport::tool_key(&self.e, s(&data, "activeToolName"))
                        .map_or_else(String::new, |key| key.to_string())
                );
                if let Some((_, cut)) = self.tracks.active_join(&self.e) {
                    data["hasTransition"] = json!(true);
                    data["activeTransition"] = json!(cut);
                }
                data["textTab"] = json!(if self.e.current().is_some_and(|l| l.kind == "text") {
                    self.fields.tab.id()
                } else {
                    ""
                });
                data["reframing"] = json!(
                    !self.canvas.reframe.is_empty()
                        && self.canvas.reframe == self.e.focus.primary()
                        && self.e.focus.workspace == Workspace::Canvas
                );
                data["canvasZoom"] = json!(self.canvas.zoom);
                data["canvasPanX"] = json!(self.canvas.pan.x);
                data["canvasPanY"] = json!(self.canvas.pan.y);
                data["shelf"] = json!(shelf);
                data["libraryTab"] = json!(shelf);
                data["textPage"] = json!(self.fields.tab.id());
                let pins = !self.canvas.pin_layer.is_empty()
                    && self.canvas.pin_layer == self.e.focus.primary()
                    && !self.e.focus.workspace.previewing();
                data["pythonReviewPending"] =
                    json!(self.dialogs.iter().any(|d| matches!(d, Dialog::Scripts(..))));
                data["puppetTool"] = json!(pins);
                data["puppetPin"] = json!(if pins { self.canvas.pin.as_str() } else { "" });
                self.tracks.report(&mut data, sc.ticks, origin);
                self.preview.report(&mut data, &self.e, origin);
                if self.e.focus.workspace == Workspace::World
                    && !self.e.focus.workspace.previewing()
                    && !self.preview.canvas_plane
                    && self.canvas.pin_layer.is_empty()
                    && self.canvas.cropping.is_empty()
                    && self.canvas.shot_visible()
                    && let Some(shot) = self.shot.as_ref()
                {
                    shot.report_shot(&mut data, &self.e, origin);
                }
            }
            if b(&data, "capture") {
                self.connection.capture = Some(Capture {
                    id: request.id,
                    reply: data,
                    requested: Instant::now(),
                    snapshot: None,
                });
            } else {
                link.write(&request.id, &data)?;
            }
            ctx.request_repaint();
            Ok(())
        })();
        if let Some(request) = self.connection.session.view.take() {
            match request {
                ViewChange::Editor(change) => self.handle_view(change),
                ViewChange::Cache(command) => self.preview.manage(command),
                ViewChange::Timeline(command) => self
                    .tracks
                    .navigate(command, self.e.active().map_or(1, |x| x.ticks)),
                ViewChange::FrameSelection => self.frame_selection(),
                ViewChange::InspectControl => {
                    self.panels.inspector = true;
                    self.e.focus.workspace = self.e.focus.workspace.editing();
                    if let Some(layer) = self.e.current() {
                        let key = &self.e.focus.channel;
                        self.tracks.reveal_property(layer, key);
                        self.fields.reveal = Some((layer.id.clone(), key.clone()));
                    }
                }
            }
        }
        if let Err(e) = rpc {
            self.notify(&e.to_string(), true);
        }
    }

    fn handle_view(&mut self, request: EditorView) {
        match request {
            EditorView::Refresh => {}
            EditorView::Plane(enabled) => self.preview.canvas_plane = enabled,
            EditorView::Grid(enabled) => self.preview.edit_grid = enabled,
            EditorView::Reframe(enabled) => {
                self.canvas.reframe = if enabled {
                    self.e.focus.primary().into()
                } else {
                    String::new()
                };
                self.canvas.pin_layer.clear();
                self.canvas.pin.clear();
            }

            EditorView::Canvas { zoom, pan } => self.canvas.set_view(zoom, vec2(pan[0], pan[1])),
            EditorView::Puppet {
                enabled,
                pin: requested,
            } => {
                self.canvas.pin_layer = if enabled {
                    self.e.focus.primary().to_owned()
                } else {
                    String::new()
                };
                self.canvas.pin.clear();
                if enabled {
                    self.canvas.cropping.clear();
                    self.canvas.reframe.clear();
                    self.fields.project = None;
                    self.fields.asset = None;
                    self.panels.inspector = true;

                    if let Some(l) = self.e.current() {
                        let pins = l.pins();
                        if let Some(pin) = pins.iter().find(|p| requested.is_empty() || p.id == requested) {
                            self.canvas.pin = pin.id.clone();
                            self.e.focus.channel = pin.key("x");
                            self.e.focus.keys.clear();
                        }
                    }
                }
            }

            EditorView::Workspace {
                tab,
                captions,
                page,
                tool,
            } => {
                if let Some(tab) = tab {
                    self.browser.browse(tab);
                    self.browser.captions = captions;
                    self.browser.category.clear();
                    self.panels.show_library();
                }
                if let Some(page) = page {
                    self.fields.object = self.e.focus.primary().to_string();
                    self.panels.show_inspector();
                    self.fields.tab = page;
                }
                if let Some(tool) = tool {
                    self.select_transform(tool);
                }
            }
        }
    }
    pub(super) fn link_menu(&self) -> sheet::List<LinkAction> {
        use LinkAction::*;
        let labels = [
            ("JSON", "Copy MCP config", "mcpServers  /  local stdio"),
            ("JSON", "Copy VS Code config", "servers  /  mcp.json"),
            ("JSON", "Copy one server", "command and arguments"),
            ("Field", "Copy command", "Local MCP launcher"),
            ("Field", "Copy arguments", "JSON array for stdio"),
            ("CLI", "Copy Codex command", "Register in your terminal"),
            ("Folder", "Copy project path", "Project directory"),
        ];
        let mut rows = Vec::new();
        if self.connection.link.is_none() {
            rows.push(
                sheet::Choice::new(
                    "Connect MCP",
                    "Allow a local MCP client",
                    Icon::Mcp,
                    false,
                    Connect,
                )
                .category("Access"),
            );
        }
        rows.extend(
            Format::ALL
                .into_iter()
                .zip(labels)
                .map(|(f, (group, name, desc))| {
                    sheet::Choice::new(name, desc, Icon::Copy, false, Copy(f)).category(group)
                }),
        );
        if resources::folder("Skills/rekala-studio")
            .join("SKILL.md")
            .is_file()
        {
            rows.push(
                sheet::Choice::new(
                    "Show Rekala Studio skill",
                    "Open the skill folder",
                    Icon::Open,
                    false,
                    Skill,
                )
                .category("Folder"),
            );
        }
        if self.connection.link.is_some() {
            rows.push(
                sheet::Choice::new(
                    "Disconnect",
                    "Stop local MCP access",
                    Icon::Mcp,
                    false,
                    Disconnect,
                )
                .category("Access"),
            );
        }
        sheet::List::new("Local MCP", rows).heading(format!("Local MCP    /    {}", self.e.project.title))
    }
    pub(super) fn link_action(&mut self, ctx: &egui::Context, act: LinkAction) -> Result<()> {
        match act {
            LinkAction::Connect => self.enable_link()?,
            LinkAction::Disconnect => {
                self.connection = Connection::default();
                self.notify("MCP disconnected", false);
            }
            LinkAction::Skill => actions::open_folder(&resources::folder("Skills/rekala-studio"), None)?,
            LinkAction::Copy(format) => {
                let py = rekala_studio::runtime::python(&resources::folder("Runtime"));
                let bridge = resources::folder("Runtime/Tools/bridge").join("rekala_mcp.py");
                ensure!(
                    format == Format::Project || py.is_file() && bridge.is_file(),
                    "The local Python runtime or MCP adapter is missing. Reinstall Rekala Studio to restore it."
                );
                let cli = Config {
                    launcher: Launcher::installed(pretty_path(&py), pretty_path(&bridge)),
                    root: pretty_path(&self.e.root),
                    id: self.e.project.id.clone(),
                };
                ctx.copy_text(cli.render(format)?);
                self.notify(&format!("Copied {}", format.label()), false);
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub(super) enum LinkAction {
    Connect,
    Disconnect,
    Skill,
    Copy(Format),
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Format {
    Config,
    VsCode,
    Entry,
    Command,
    Arguments,
    Codex,
    Project,
}
impl Format {
    const ALL: [Self; 7] = [
        Self::Config,
        Self::VsCode,
        Self::Entry,
        Self::Command,
        Self::Arguments,
        Self::Codex,
        Self::Project,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::Config => "MCP configuration",
            Self::VsCode => "VS Code · mcp.json",
            Self::Entry => "Single server",
            Self::Command => "Command",
            Self::Arguments => "Arguments",
            Self::Codex if cfg!(windows) => "Codex · PowerShell",
            Self::Codex => "Codex · Terminal",
            Self::Project => "Project path",
        }
    }
}
struct Config {
    launcher: Launcher,
    root: String,
    id: String,
}
impl Config {
    fn render(&self, format: Format) -> Result<String> {
        // Never put an arbitrary user-controlled project title in a shell expression.
        let id = uuid::Uuid::parse_str(&self.id)
            .map(|v| v.simple().to_string())
            .unwrap_or_else(|_| {
                use sha2::{Digest, Sha256};
                format!("{:x}", Sha256::digest(self.root.as_bytes()))
            });
        let name = format!("rekala-{}", id.chars().take(8).collect::<String>());
        let mut args = self.launcher.prefix.clone();
        args.extend(["--project".to_string(), self.root.clone()]);
        let mut entry = json!({"command":self.launcher.command,"args":args});
        let value = match format {
            Format::Config => json!({"mcpServers":{(name):entry}}),
            Format::VsCode => {
                entry["type"] = json!("stdio");
                json!({"servers":{(name):entry}})
            }
            Format::Entry => entry,
            Format::Arguments => return Ok(serde_json::to_string(&args)?),
            Format::Command => return Ok(self.launcher.command.clone()),
            Format::Project => return Ok(self.root.clone()),
            Format::Codex => {
                let command = std::iter::once(self.launcher.command.as_str())
                    .chain(args.iter().map(String::as_str))
                    .map(launcher::quote)
                    .collect::<Vec<_>>()
                    .join(" ");
                return Ok(format!("codex mcp add {name} -- {command}"));
            }
        };
        Ok(serde_json::to_string_pretty(&value)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn client_formats_share_one_isolated_command() -> Result<()> {
        let c = Config {
            launcher: Launcher::direct(
                "C:/Rekala Studio/Runtime/python.exe".into(),
                "C:/Rekala Studio/Runtime/Tools/bridge/rekala_mcp.py".into(),
            ),
            root: "C:/Data/Lia's video/動画".into(),
            id: "1234abcd-2334-4a33-8a33-123456789012".into(),
        };
        let entry: serde_json::Value = serde_json::from_str(&c.render(Format::Entry)?)?;
        let cfg: serde_json::Value = serde_json::from_str(&c.render(Format::Config)?)?;
        let vscode: serde_json::Value = serde_json::from_str(&c.render(Format::VsCode)?)?;
        assert_eq!(entry, cfg["mcpServers"]["rekala-1234abcd"]);
        assert_eq!(vscode["servers"]["rekala-1234abcd"]["type"], "stdio");
        assert_eq!(entry["command"], c.render(Format::Command)?);
        assert_eq!(
            entry["args"],
            serde_json::from_str::<serde_json::Value>(&c.render(Format::Arguments)?)?
        );
        assert_eq!(entry["args"][0], "-I");
        assert_eq!(entry["args"][4], c.render(Format::Project)?);
        let expected = if cfg!(windows) {
            "'C:/Data/Lia''s video/動画'"
        } else {
            r"'C:/Data/Lia'\''s video/動画'"
        };
        assert!(c.render(Format::Codex)?.ends_with(expected));
        Ok(())
    }
}
