// SPDX-License-Identifier: MPL-2.0
//! Translate a parsed launch request into a desktop session. Keep window
//! creation, project I/O and optional automation out of the frame loop.
use super::*;
#[derive(Default, Clone)]
pub struct Launch {
    #[cfg(debug_assertions)]
    pub exercise: Option<PathBuf>,
    #[cfg(debug_assertions)]
    pub layout: bool,
    #[cfg(debug_assertions)]
    pub exercise_media: Option<PathBuf>,
    #[cfg(debug_assertions)]
    pub native_case: Option<String>,
    pub software_decode: bool,
    pub benchmark: u32,
    pub stress_resize: bool,
    pub profile_log: Option<PathBuf>,
    pub quality: Option<MonitorQuality>,
    pub rolling: Option<bool>,
    pub warm_ticks: i32,
    pub create: bool,
    pub finish: Option<PathBuf>,
    pub test_session: bool,
    pub mcp: bool,
    pub file: Option<PathBuf>,
    pub scene: Option<String>,
    pub frame: i32,
    pub world: bool,
    pub select: Option<String>,
    pub shot: Option<PathBuf>,
    pub eye: Option<glam::Vec3>,
    pub aim: Option<glam::Vec3>,
    pub tab: Option<String>,
    pub light: bool,
    pub exit_after: bool,
    pub width: u32,
    pub height: u32,
    pub inspect: Option<String>,
}

impl Launch {
    fn isolated(&self) -> bool {
        self.benchmark > 0 || self.test_session || self.shot.is_some() && self.exit_after
    }

    fn open_project(&self, e: &mut Editor, path: &Path) -> Result<()> {
        if self.create {
            e.create(
                path.parent().context("Choose a valid parent folder")?,
                path.file_name()
                    .and_then(|s| s.to_str())
                    .context("Enter a project name")?,
            )
        } else {
            e.open(path)
        }
    }

    fn initial_view(&self, e: &mut Editor) -> Result<()> {
        if let Some(name) = &self.scene {
            let id = e
                .project
                .source(name)
                .or_else(|| {
                    e.project
                        .sources
                        .iter()
                        .find(|s| s.name == *name)
                        .map(AsRef::as_ref)
                })
                .map(|s| s.id.clone())
                .context("Requested Scene was not found")?;
            e.open_source(&id, None)?;
        }
        if self.world {
            e.focus.workspace = Workspace::World;
            if let Some(v) = self.eye {
                e.focus.inspect.eye = v;
            }
            if let Some(v) = self.aim {
                e.focus.inspect.target = v;
            }
        }
        e.seek(self.frame);
        if let Some(title) = &self.select
            && let Some(l) = e
                .scene()?
                .layers
                .iter()
                .find(|x| x.id == *title || x.name == *title)
        {
            e.focus.select(vec![l.id.clone()]);
        }

        Ok(())
    }

    fn browser(&self) -> library::Browser {
        let requested = self.tab.as_deref().unwrap_or("").to_ascii_lowercase();
        let tab = Tab::from_area(&requested).unwrap_or_default();
        let mut browser = library::Browser::new(tab, requested == "captions");
        if requested == "packs" {
            browser.tab = Tab::Effects;
            browser.show_packs();
        }
        browser
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, launch: Launch) -> Result<Self> {
        let isolated = launch.isolated();
        let prefs = if isolated { Prefs::default() } else { Prefs::load() };
        // The editor owns Ctrl +/- (timeline zoom) and the window layout.
        cc.egui_ctx
            .options_mut(|options| options.zoom_with_keyboard = false);
        let kit = Kit::new(&cc.egui_ctx, prefs.light || launch.light)?;
        let mut e = Editor::empty(Arc::new(Catalog::load()?));

        let mut tracks = timeline::Tracks::default();
        let mut preview = preview::Preview::new(cc)?;
        prefs.restore(&mut e, &mut tracks, &mut preview);
        e.theme_light = kit.is_light();
        e.quality = launch.quality.unwrap_or(e.quality);
        preview.rolling = launch.rolling.unwrap_or(preview.rolling);
        preview.idle &= launch.benchmark == 0;

        let mut alert = None;
        if let Some(path) = &launch.file {
            match launch.open_project(&mut e, path) {
                Ok(()) => launch.initial_view(&mut e)?,
                Err(err) if isolated || launch.mcp => return Err(err),
                Err(err) => alert = Some((format!("{err:#}"), true, Instant::now())),
            }
        }
        let mut fields = inspector::Fields::default();
        if let Some(group) = &launch.inspect {
            fields.tab = InspectorPage::from_argument(group).unwrap_or_default();
        }

        if !e.focus.primary().is_empty() {
            tracks.expanded.insert(e.focus.primary().into());
        }
        let tiles = tiles::Tiles::new(&cc.egui_ctx, preview.gpu())?;
        let mut app = Self {
            #[cfg(debug_assertions)]
            exercise: launch.exercise.as_deref().map(|root| {
                if let Some(case) = launch.native_case.as_deref() {
                    exercise::Exercise::window(root, case)
                } else {
                    exercise::Exercise::begin(root, launch.exercise_media.is_some(), launch.layout)
                }
            }),
            #[cfg(debug_assertions)]
            inject_error: false,
            incident: None,
            last_error: None,
            recovery: Default::default(),
            watcher: watch::Watch::new(&cc.egui_ctx)?,
            e,
            kit,
            tiles,
            preview,
            shaders: Default::default(),
            connection: Default::default(),
            sound: sound::Soundtrack::new(&cc.egui_ctx)?,
            job: Default::default(),
            user_export: String::new(),
            shot: None,
            prefs,
            #[cfg(windows)]
            updates: updates::Updates::new(!isolated && !launch.mcp && !cfg!(debug_assertions)),
            fields,
            tracks,
            tracking: Default::default(),
            panels: Default::default(),
            menu: None,
            menu_press: None,
            dialogs: vec![],
            perf: Default::default(),
            frame_costs: Default::default(),
            alert,
            quit: false,
            transport: Default::default(),
            ui_start: Instant::now(),
            browser: launch.browser(),
            canvas: Default::default(),
            launch,
            capture: None,
            isolated,
        };

        app.opened_document();
        app.finish_launch()?;
        Ok(app)
    }
    fn finish_launch(&mut self) -> Result<()> {
        #[cfg(debug_assertions)]
        if let Some(key) = self
            .launch
            .inspect
            .as_deref()
            .and_then(|name| name.strip_prefix("control/"))
        {
            let layer = self.e.current().context("Select the object to inspect")?;
            ensure!(layer.prop(key).is_some(), "Unknown control {key}");
            self.tracks.reveal_property(layer, key);
            self.fields.reveal = Some((layer.id.clone(), key.into()));
            self.e.focus.channel = key.into();
        }
        if self.isolated
            && let Some(prop) = self
                .launch
                .inspect
                .as_deref()
                .and_then(|a| a.strip_prefix("easing/"))
        {
            self.e.focus.channel = prop.to_string();
            self.dispatch(Action::Curves)?;
        }
        if self.launch.mcp {
            self.enable_link()?;
        }

        Ok(())
    }
}
fn configure_graphics(graphics: &mut eframe::egui_wgpu::WgpuConfiguration) -> Result<()> {
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut graphics.wgpu_setup {
        let options = rekala_studio::gpu::NativeOptions::from_env()?;
        setup.instance_descriptor = options.instance;
        setup.power_preference = options.power_preference;
    }
    Ok(())
}

pub fn start(launch: Launch) -> Result<()> {
    let img = image::load_from_memory(include_bytes!("../../assets/icon.png"))?.into_rgba8();
    let icon = egui::IconData {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    };
    let viewport = egui::ViewportBuilder::default()
        .with_visible(!launch.test_session)
        .with_title("Rekala Studio")
        .with_icon(icon)
        .with_app_id(if cfg!(target_os = "linux") {
            rekala_studio::runtime::LINUX_APP_ID
        } else {
            "Rekala Studio"
        })
        .with_inner_size([
            if launch.width > 0 {
                launch.width as f32
            } else {
                1500.
            },
            if launch.height > 0 {
                launch.height as f32
            } else {
                940.
            },
        ])
        .with_min_inner_size([980., 620.]);
    let mut graphics = eframe::egui_wgpu::WgpuConfiguration::default();
    configure_graphics(&mut graphics)?;
    let options = eframe::NativeOptions {
        wgpu_options: graphics,
        viewport,
        renderer: eframe::Renderer::Wgpu,
        dithering: false,
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Rekala Studio",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, launch)?))),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
