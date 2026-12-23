use anyhow::Result;
use serde::{Deserialize, Deserializer, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::io::{read_text_file_with_limit, DEFAULT_TEXT_FILE_SIZE_LIMIT};

const CONFIG_FILE_NAME: &str = "toki_editor_config.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    /// Path to the current project folder
    pub project_path: Option<PathBuf>,

    /// Optional user-selected runtime binary path used for export/runtime discovery.
    #[serde(default)]
    pub runtime_binary_path: Option<PathBuf>,

    /// Editor UI settings
    pub editor_settings: EditorSettings,

    /// Recently opened projects
    pub recent_projects: Vec<PathBuf>,

    /// Rendering and viewport settings
    pub rendering: RenderingSettings,

    /// Logging Setup
    pub log_to_terminal: bool,
    pub log_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorSettings {
    /// Default window size [width, height]
    pub window_size: [u32; 2],

    /// Panel visibility settings
    pub panels: PanelSettings,

    /// Grid settings for the viewport
    pub grid: GridSettings,

    /// Camera settings for viewport navigation
    pub camera: CameraSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelSettings {
    pub hierarchy_visible: bool,
    pub inspector_visible: bool,
    pub console_visible: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GridSettings {
    pub show_grid: bool,
    pub grid_size: [u32; 2],
    pub snap_to_grid: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum GridSizeField {
    Scalar(u32),
    Vector([u32; 2]),
}

#[derive(Debug, Clone, Deserialize)]
struct GridSettingsWire {
    #[serde(default = "default_show_grid")]
    show_grid: bool,
    #[serde(default = "default_grid_size_field")]
    grid_size: GridSizeField,
    #[serde(default = "default_snap_to_grid")]
    snap_to_grid: bool,
}

impl<'de> Deserialize<'de> for GridSettings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let wire = GridSettingsWire::deserialize(deserializer)?;
        let grid_size = match wire.grid_size {
            GridSizeField::Scalar(size) => [size, size],
            GridSizeField::Vector(size) => size,
        };

        Ok(Self {
            show_grid: wire.show_grid,
            grid_size,
            snap_to_grid: wire.snap_to_grid,
        })
    }
}

fn default_show_grid() -> bool {
    true
}

fn default_snap_to_grid() -> bool {
    true
}

fn default_grid_size_field() -> GridSizeField {
    GridSizeField::Vector([16, 16])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraSettings {
    /// Camera panning speed multiplier (1.0 = normal speed)
    pub pan_speed: f32,
    /// Camera zoom speed multiplier (1.0 = normal speed)
    pub zoom_speed: f32,
    /// Scroll wheel zoom sensitivity (lower = less sensitive, default 0.02)
    #[serde(default = "default_scroll_zoom_sensitivity")]
    pub scroll_zoom_sensitivity: f32,
}

fn default_scroll_zoom_sensitivity() -> f32 {
    0.02
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderingSettings {
    pub vsync: bool,
    pub target_fps: u32,
    pub show_collision_boxes: bool,
    pub show_debug_info: bool,
}

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            project_path: None,
            runtime_binary_path: None,
            editor_settings: EditorSettings::default(),
            recent_projects: Vec::new(),
            rendering: RenderingSettings::default(),
            log_to_terminal: true,
            log_level: "INFO".to_string(),
        }
    }
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            window_size: [1200, 800],
            panels: PanelSettings::default(),
            grid: GridSettings::default(),
            camera: CameraSettings::default(),
        }
    }
}

impl Default for PanelSettings {
    fn default() -> Self {
        Self {
            hierarchy_visible: true,
            inspector_visible: true,
            console_visible: true,
        }
    }
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            show_grid: true,
            grid_size: [16, 16],
            snap_to_grid: true,
        }
    }
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            pan_speed: 1.0,
            zoom_speed: 1.0,
            scroll_zoom_sensitivity: default_scroll_zoom_sensitivity(),
        }
    }
}

impl Default for RenderingSettings {
    fn default() -> Self {
        Self {
            vsync: true,
            target_fps: 60,
            show_collision_boxes: true,
            show_debug_info: false,
        }
    }
}

impl EditorConfig {
    /// Import the old working-directory file once. All subsequent launches
    /// share the per-user settings, even from a different checkout.
    pub fn load() -> Result<Self> {
        let path = Self::config_file_path()?;
        if path.try_exists()? {
            return Self::read(&path);
        }
        let legacy = std::path::Path::new(CONFIG_FILE_NAME);
        let config = if legacy.try_exists()? {
            Self::read(legacy)?
        } else {
            Self::default()
        };
        config.save()?;
        Ok(config)
    }

    fn read(path: &std::path::Path) -> Result<Self> {
        let json = read_text_file_with_limit(path, DEFAULT_TEXT_FILE_SIZE_LIMIT, "editor config")?;
        Ok(serde_json::from_str(&json)?)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_file_path()?;
        let dir = path.parent().expect("user config directory");
        fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(&mut file, self)?;
        file.persist(path)?;
        Ok(())
    }

    pub fn init_default_config() -> Result<Self> {
        let config = Self::default();
        config.save()?;
        Ok(config)
    }

    fn config_file_path() -> Result<PathBuf> {
        Ok(Self::user_directory()?.join(CONFIG_FILE_NAME))
    }

    pub(crate) fn user_directory() -> Result<PathBuf> {
        #[cfg(test)]
        {
            // Unit tests can launch an editor without touching real preferences.
            thread_local! { static DIRECTORY: tempfile::TempDir = tempfile::tempdir().unwrap(); }
            Ok(DIRECTORY.with(|dir| dir.path().to_owned()))
        }
        #[cfg(not(test))]
        directories::ProjectDirs::from("", "", "toki")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .ok_or_else(|| anyhow::anyhow!("Cannot locate the user configuration directory"))
    }

    /// Set the current project path
    pub fn set_project_path(&mut self, path: PathBuf) {
        // Add to recent projects if it's different from current
        if Some(&path) != self.project_path.as_ref() {
            self.add_recent_project(path.clone());
        }
        self.project_path = Some(path);
    }

    /// Add a project to recent projects list
    pub fn add_recent_project(&mut self, path: PathBuf) {
        // Remove if already exists
        self.recent_projects.retain(|p| p != &path);

        // Add to front
        self.recent_projects.insert(0, path);

        // Keep only last 10
        self.recent_projects.truncate(10);
    }

    /// Get current project path
    pub fn current_project_path(&self) -> Option<&PathBuf> {
        self.project_path.as_ref()
    }

    /// Set or clear the persisted runtime binary path used for export discovery.
    pub fn set_runtime_binary_path(&mut self, path: Option<PathBuf>) {
        self.runtime_binary_path = path;
    }

    /// Get the persisted runtime binary path, if any.
    pub fn current_runtime_binary_path(&self) -> Option<&PathBuf> {
        self.runtime_binary_path.as_ref()
    }

    /// Check if a project path is set
    pub fn has_project_path(&self) -> bool {
        self.project_path.is_some()
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
