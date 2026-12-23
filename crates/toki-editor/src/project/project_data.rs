use crate::io::{read_text_file_with_limit, DEFAULT_TEXT_FILE_SIZE_LIMIT};
use crate::rule_graph::RuleGraph;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use toki_core::project_runtime::RuntimeSettings;

/// Identity of a single opening of a project, independent of path and content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionId(u64);

impl SessionId {
    fn next() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// Main project data structure
#[derive(Debug, Clone)]
pub struct Project {
    pub session: SessionId,
    pub(crate) metadata_source: Option<String>,
    pub(super) scene_sources: Option<super::scene_files::SceneSources>,
    /// Project name
    pub name: String,
    /// Path to project folder
    pub path: PathBuf,
    /// Project metadata (saved to project.toml)
    pub metadata: ProjectMetadata,
    /// Whether project has unsaved changes
    pub is_dirty: bool,
}

/// Project metadata stored in project.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    /// Project configuration
    pub project: ProjectConfig,
    /// Scene configuration
    pub scenes: HashMap<String, String>,
    /// Asset configuration
    pub assets: AssetConfig,
    /// Runtime-specific settings
    #[serde(default)]
    pub runtime: RuntimeSettings,
    /// Editor-specific settings
    #[serde(default)]
    pub editor: ProjectEditorMetadata,
}

/// Core project configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    /// Project name
    pub name: String,
    /// Project version
    pub version: String,
    /// Creation timestamp
    pub created: DateTime<Utc>,
    /// Last modified timestamp
    pub modified: DateTime<Utc>,
    /// Toki editor version used to create this project
    pub toki_editor_version: String,
    /// Project description
    #[serde(default)]
    pub description: String,
}

/// Asset paths configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetConfig {
    /// Sprites directory relative to project root
    pub sprites: String,
    /// Tilemaps directory relative to project root
    pub tilemaps: String,
    /// Audio directory relative to project root
    pub audio: String,
}

/// Editor-specific settings
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectEditorMetadata {
    /// Last opened scene
    pub last_scene: Option<String>,
    /// Recent files
    #[serde(default)]
    pub recent_files: Vec<String>,
    /// Editor camera settings for each scene
    #[serde(default)]
    pub camera_settings: HashMap<String, CameraSettings>,
    /// Scene graph layout settings for each scene
    #[serde(default)]
    pub graph_layouts: HashMap<String, SceneGraphLayout>,
    /// Persisted scene rule graph drafts for each scene
    #[serde(default)]
    pub rule_graph_drafts: HashMap<String, RuleGraph>,
    /// Persisted dialog graph layout settings for each dialog asset
    #[serde(default)]
    pub dialog_graph_layouts: HashMap<String, DialogGraphLayout>,
    /// Persisted authored UI editor view settings for each UI layout asset
    #[serde(default)]
    pub ui_layout_views: HashMap<String, UiEditorLayoutState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneGraphLayout {
    /// Persisted graph node positions keyed by stable node key
    #[serde(default)]
    pub node_positions: HashMap<String, [f32; 2]>,
    /// Graph zoom level for the scene
    #[serde(default = "default_graph_zoom")]
    pub zoom: f32,
    /// Graph pan offset for the scene
    #[serde(default = "default_graph_pan")]
    pub pan: [f32; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DialogGraphLayout {
    /// Persisted dialog graph node positions keyed by node id
    #[serde(default)]
    pub node_positions: HashMap<String, [f32; 2]>,
    /// Graph zoom level for the dialog graph
    #[serde(default = "default_graph_zoom")]
    pub zoom: f32,
    /// Graph pan offset for the dialog graph
    #[serde(default = "default_graph_pan")]
    pub pan: [f32; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiEditorLayoutState {
    #[serde(default = "default_graph_zoom")]
    pub zoom: f32,
    #[serde(default = "default_graph_pan")]
    pub pan: [f32; 2],
    #[serde(default)]
    pub selected_widget_id: Option<String>,
}

impl Default for SceneGraphLayout {
    fn default() -> Self {
        Self {
            node_positions: HashMap::new(),
            zoom: default_graph_zoom(),
            pan: default_graph_pan(),
        }
    }
}

impl Default for DialogGraphLayout {
    fn default() -> Self {
        Self {
            node_positions: HashMap::new(),
            zoom: default_graph_zoom(),
            pan: default_graph_pan(),
        }
    }
}

impl Default for UiEditorLayoutState {
    fn default() -> Self {
        Self {
            zoom: default_graph_zoom(),
            pan: default_graph_pan(),
            selected_widget_id: None,
        }
    }
}

fn default_graph_zoom() -> f32 {
    1.0
}

fn default_graph_pan() -> [f32; 2] {
    [16.0, 16.0]
}

/// Camera settings for a specific scene
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraSettings {
    /// Camera position
    pub position: [i32; 2],
    /// Camera scale/zoom
    pub scale: u32,
    /// Viewport size
    pub viewport_size: [u32; 2],
}

impl Default for AssetConfig {
    fn default() -> Self {
        Self {
            sprites: "assets/sprites/".to_string(),
            tilemaps: "assets/tilemaps/".to_string(),
            audio: "assets/audio/".to_string(),
        }
    }
}

impl Project {
    /// Create a new project with default settings
    pub fn new(name: String, path: PathBuf) -> Self {
        let now = Utc::now();

        let metadata = ProjectMetadata {
            project: ProjectConfig {
                name: name.clone(),
                version: "1.0.0".to_string(),
                created: now,
                modified: now,
                toki_editor_version: env!("TOKI_VERSION").to_string(),
                description: String::new(),
            },
            scenes: {
                let mut scenes = HashMap::new();
                scenes.insert("main".to_string(), "scenes/main.json".to_string());
                scenes
            },
            assets: AssetConfig::default(),
            runtime: RuntimeSettings::default(),
            editor: ProjectEditorMetadata::default(),
        };

        Self {
            session: SessionId::next(),
            metadata_source: None,
            scene_sources: None,
            name,
            path,
            metadata,
            is_dirty: false,
        }
    }

    /// Get the project.toml file path
    pub fn project_file_path(&self) -> PathBuf {
        self.path.join("project.toml")
    }

    /// Mark the project as saved
    pub fn mark_clean(&mut self) {
        self.is_dirty = false;
    }

    /// Get a reference to the runtime audio configuration.
    ///
    /// This accessor reduces message chain depth from
    /// `project.metadata.runtime.audio` to `project.audio_config()`.
    pub fn audio_config(&self) -> &toki_core::project_runtime::RuntimeAudioMixSettings {
        &self.metadata.runtime.audio
    }

    /// Get a mutable reference to the runtime audio configuration.
    ///
    /// This accessor reduces message chain depth from
    /// `project.metadata.runtime.audio` to `project.audio_config_mut()`.
    pub fn audio_config_mut(&mut self) -> &mut toki_core::project_runtime::RuntimeAudioMixSettings {
        &mut self.metadata.runtime.audio
    }

    /// Load project metadata from project.toml
    pub fn load_metadata(&mut self) -> Result<()> {
        let project_file = self.project_file_path();
        let toml_content =
            read_text_file_with_limit(&project_file, DEFAULT_TEXT_FILE_SIZE_LIMIT, "project file")?;

        self.metadata = toml::from_str(&toml_content)
            .map_err(|e| anyhow::anyhow!("Failed to parse project file: {}", e))?;
        self.metadata_source = Some(toml_content);

        Ok(())
    }

    pub(crate) fn acknowledge_files(&mut self, changes: &[super::files::ProjectFileChange]) {
        if let Some(change) = changes
            .iter()
            .find(|c| c.relative_path == std::path::Path::new("project.toml"))
        {
            self.metadata_source.clone_from(&change.after_contents);
        }
    }

    /// Save project metadata to project.toml.
    pub fn save_metadata(&mut self) -> Result<()> {
        if let Some(change) = super::save::metadata_change(self, &self.metadata)? {
            let changes = [change];
            super::files::commit(&self.path, &changes)?;
            self.acknowledge_files(&changes);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "project_data_tests.rs"]
mod tests;
