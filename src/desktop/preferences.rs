// SPDX-License-Identifier: MPL-2.0
//! Local preferences. Window state is intentionally separate from saved projects.
use super::*;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Prefs {
    pub navigation: timeline::navigation::Settings,
    pub snap: bool,
    pub wrap_values: bool,
    pub hw_decode: bool,
    pub disk_gib: u32,
    pub cache_rolling: bool,
    pub cache_idle: bool,
    pub light: bool,
    pub volume: f32,
    pub show_mcp: bool,
    pub copy_videos: bool,
    #[cfg(windows)]
    pub updates: updates::Mode,
    pub quality: MonitorQuality,
    pub guide: String,
    pub show_guides: bool,
    pub projects: PathBuf,
    pub recent: Vec<PathBuf>,
    #[serde(flatten)]
    pub sizes: panels::Sizes,
    pub encoder: String,
}
impl Default for Prefs {
    fn default() -> Self {
        // Flatpak grants one predictable project folder even when the
        // system localizes Documents. Other locations use the file portal.
        let docs = directories::UserDirs::new()
            .filter(|_| !rekala_studio::runtime::in_flatpak())
            .and_then(|d| d.document_dir().map(Path::to_path_buf))
            .or_else(|| directories::BaseDirs::new().map(|d| d.home_dir().to_owned()))
            .unwrap_or_default();
        Self {
            navigation: Default::default(),
            snap: true,
            wrap_values: true,
            hw_decode: true,
            disk_gib: 4,
            cache_rolling: true,
            cache_idle: true,
            light: false,
            volume: 0.25,
            show_mcp: true,
            copy_videos: false,
            #[cfg(windows)]
            updates: updates::Mode::default(),
            quality: MonitorQuality::Auto,
            guide: "Safe margins".into(),
            show_guides: false,
            projects: docs.join("Rekala Studio Projects"),
            recent: vec![],
            sizes: Default::default(),
            encoder: "Auto".into(),
        }
    }
}
impl Prefs {
    /// Only session-level fields belong in this pair. Paths, window sizes,
    /// manual guide choices and recent projects are edited directly on Prefs.
    pub(super) fn restore(
        &self,
        e: &mut Editor,
        tracks: &mut timeline::Tracks,
        preview: &mut preview::Preview,
    ) {
        e.quality = self.quality;
        e.mcp_visible = self.show_mcp;
        e.video_import = if self.copy_videos {
            media::VideoImport::Copy
        } else {
            media::VideoImport::Link
        };
        e.set_volume(self.volume);
        e.last_guide = viewport::guide_label(&self.guide).into();
        if self.show_guides {
            e.guides.clone_from(&e.last_guide);
        } else {
            e.guides.clear()
        }
        tracks.snap = self.snap;
        tracks.set_navigation(self.navigation);
        preview.disk_gib = CacheBudget::from_gib(self.disk_gib).gib();
        preview.idle = self.cache_idle;
        preview.rolling = self.cache_rolling;
    }

    pub(super) fn persist(
        &mut self,
        e: &Editor,
        tracks: &timeline::Tracks,
        preview: &preview::Preview,
    ) -> Result<()> {
        self.navigation = tracks.navigation();
        self.snap = tracks.snap;
        self.disk_gib = preview.disk_gib;
        self.cache_idle = preview.idle;
        self.cache_rolling = preview.rolling;
        self.light = e.theme_light;
        self.volume = e.volume;
        self.show_mcp = e.mcp_visible;
        self.copy_videos = e.video_import == media::VideoImport::Copy;
        self.quality = e.quality;

        self.store()
    }

    fn path_for(name: &str) -> Option<PathBuf> {
        directories::ProjectDirs::from("org", name, name)
            .map(|dirs| dirs.config_dir().join("preferences.json"))
    }
    pub(super) fn load() -> Self {
        let Some(path) = Self::path_for("Rekala Studio") else {
            return Self::default();
        };
        Self::read(&path, Self::path_for("MV Studio").as_deref())
    }
    fn read(current: &Path, previous: Option<&Path>) -> Self {
        // Import recent projects, theme and layout once. Only write the new profile.
        let data = match std::fs::read(current) {
            Ok(data) => Some(data),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                previous.and_then(|p| std::fs::read(p).ok())
            }
            Err(_) => None,
        };
        data.and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }
    pub(super) fn store(&self) -> Result<()> {
        let path = Self::path_for("Rekala Studio").context("Preferences path missing")?;
        std::fs::create_dir_all(path.parent().context("Missing preferences folder")?)?;
        atomic_write(&path, &serde_json::to_vec_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previous_settings_are_read_only_and_new_settings_take_priority() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let old = dir.path().join("old.json");
        let current = dir.path().join("current.json");
        let before = br#"{"light":true,"recent":["a.mvstudio"],"volume":0.125}"#;
        std::fs::write(&old, before)?;
        let prefs = Prefs::read(&current, Some(&old));
        assert!(prefs.light);
        assert_eq!(prefs.volume, 0.125);
        assert_eq!(prefs.recent, [PathBuf::from("a.mvstudio")]);
        assert!(!current.exists());
        std::fs::write(&current, br#"{"light":false}"#)?;
        assert!(!Prefs::read(&current, Some(&old)).light);
        assert_eq!(std::fs::read(old)?, before);
        Ok(())
    }
    #[cfg(windows)]
    #[test]
    fn updates_are_account_preferences_and_older_settings_still_load() -> Result<()> {
        let mut prefs: Prefs = serde_json::from_str(r#"{"snap":false}"#)?;
        assert!(!prefs.snap);
        assert_eq!(prefs.updates, updates::Mode::Download);
        for mode in [
            updates::Mode::Notify,
            updates::Mode::Manual,
            updates::Mode::Download,
        ] {
            prefs.updates = mode;
            let restored: Prefs = serde_json::from_slice(&serde_json::to_vec(&prefs)?)?;
            assert_eq!(restored.updates, mode);
        }
        Ok(())
    }

    #[test]
    fn video_import_defaults_and_roundtrip() -> Result<()> {
        let mut prefs: Prefs = serde_json::from_str(r#"{"light":true}"#)?;
        assert!(!prefs.copy_videos);
        prefs.copy_videos = true;
        let back: Prefs = serde_json::from_slice(&serde_json::to_vec(&prefs)?)?;
        assert!(back.copy_videos);
        Ok(())
    }
    #[test]
    fn layout_round_trips_in_existing_preferences() -> Result<()> {
        let old = serde_json::json!({"left":416.0, "bottom":308.0, "show_mcp":false, "light":true});
        let prefs: Prefs = serde_json::from_value(old)?;
        let value = serde_json::to_value(prefs)?;
        assert_eq!(value["left"], 416.);
        assert_eq!(value["bottom"], 308.);
        assert_eq!(value["right"], 288.);
        assert_eq!(value["header"], 276.);
        assert_eq!(value["light"], true);
        assert_eq!(value["show_mcp"], false);
        Ok(())
    }
}
