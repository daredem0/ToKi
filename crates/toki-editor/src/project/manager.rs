use crate::project::templates::{populate_project_template, top_down_main_scene_bytes};
use crate::project::{Project, ProjectAssets, ProjectTemplateKind};
use anyhow::Result;
use std::fs;
use std::path::PathBuf;
use toki_core::{GameState, Scene};

/// Manages project operations (create, load, save)
#[derive(Debug)]
pub struct ProjectManager {
    /// Currently active project
    pub current_project: Option<Project>,
    /// Asset manager for current project
    pub project_assets: Option<ProjectAssets>,
    /// List of recently opened projects
    recent_projects: Vec<PathBuf>,
    /// Maximum number of recent projects to track
    max_recent: usize,
}

impl Default for ProjectManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectManager {
    fn current_project(&self) -> Result<&Project> {
        self.current_project
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No project currently loaded"))
    }

    /// Create a new project manager
    pub fn new() -> Self {
        Self {
            current_project: None,
            project_assets: None,
            recent_projects: Vec::new(),
            max_recent: 10,
        }
    }

    pub(crate) fn candidate(&self) -> Self {
        Self {
            recent_projects: self.recent_projects.clone(),
            max_recent: self.max_recent,
            ..Self::new()
        }
    }

    pub(crate) fn require_session(&self, owner: Option<super::SessionId>) -> Result<()> {
        let project = self.current_project()?;
        let assets = self
            .get_project_assets()
            .ok_or_else(|| anyhow::anyhow!("No project assets manager available"))?;
        anyhow::ensure!(
            owner == Some(project.session) && assets.project_path == project.path,
            "The active project changed. The previous draft has been kept."
        );
        assets.require_owner(owner)
    }

    /// Create a new project at the specified location
    #[cfg(test)]
    pub fn create_new_project(&mut self, name: String, parent_path: PathBuf) -> Result<GameState> {
        self.create_new_project_with_template(name, parent_path, ProjectTemplateKind::Empty)
    }

    /// Create a new project at the specified location from a specific template
    pub fn create_new_project_with_template(
        &mut self,
        name: String,
        parent_path: PathBuf,
        template: ProjectTemplateKind,
    ) -> Result<GameState> {
        // Create project folder
        let project_path = parent_path.join(&name);
        if project_path.exists() {
            return Err(anyhow::anyhow!(
                "Project folder already exists: {:?}",
                project_path
            ));
        }

        tracing::info!(
            "Creating project '{}' from template '{}' at {:?}",
            name,
            template.label(),
            project_path
        );

        // Create project structure
        self.create_project_structure(&project_path)?;

        // Create project data
        let mut project = Project::new(name, project_path);
        if template == ProjectTemplateKind::TopDownStarter {
            project.metadata.project.description = template.description().to_string();
        }

        // Save project metadata
        project.save_metadata()?;

        populate_project_template(&project.path, template)?;
        let mut assets = ProjectAssets::new(project.path.clone());
        let starter = match template {
            ProjectTemplateKind::Empty => Scene::new("main".into()),
            ProjectTemplateKind::TopDownStarter => {
                serde_json::from_slice(top_down_main_scene_bytes())?
            }
        };
        assets.save_scene(&starter)?;
        self.install_project(project, assets)
    }

    /// Prepare all required content before publishing a new session.
    pub fn open_project(&mut self, project_path: PathBuf) -> Result<GameState> {
        anyhow::ensure!(
            project_path.is_dir(),
            "Project path is not a directory: {project_path:?}"
        );
        super::files::recover(&project_path)?;
        anyhow::ensure!(
            project_path.join("project.toml").is_file(),
            "Not a valid project: project.toml not found in {project_path:?}"
        );
        let mut project = Project::new(String::new(), project_path.clone());
        project.load_metadata()?;
        project.name = project.metadata.project.name.clone();
        self.install_project(project, ProjectAssets::new(project_path))
    }

    fn install_project(
        &mut self,
        mut project: Project,
        mut assets: ProjectAssets,
    ) -> Result<GameState> {
        assets.session = Some(project.session);
        assets.scan_assets()?;
        for name in assets.get_scene_names() {
            assets.load_scene(&name)?;
        }
        project.track_scenes(&assets);
        self.add_to_recent(project.path.clone());
        self.current_project = Some(project);
        self.project_assets = Some(assets);
        Ok(GameState::new_empty())
    }

    /// Publish working content and update caches only after the entire save succeeds.
    pub(crate) fn save_current_project(
        &mut self,
        docs: super::save::WorkingDocuments<'_>,
    ) -> Result<Vec<super::files::ProjectFileChange>> {
        let (project, assets) = self.current_project_and_assets_mut();
        let project = project.ok_or_else(|| anyhow::anyhow!("No project currently loaded"))?;
        let assets =
            assets.ok_or_else(|| anyhow::anyhow!("No project assets manager available"))?;
        assets.require_owner(Some(project.session))?;
        anyhow::ensure!(
            assets.project_path == project.path,
            "Wrong project asset directory"
        );
        super::save::save(project, assets, docs)
    }

    /// Get asset manager for current project
    pub fn get_project_assets(&self) -> Option<&ProjectAssets> {
        self.project_assets.as_ref()
    }

    /// Get mutable asset manager for current project
    pub fn get_project_assets_mut(&mut self) -> Option<&mut ProjectAssets> {
        self.project_assets.as_mut()
    }

    pub fn current_project_and_assets_mut(
        &mut self,
    ) -> (Option<&mut Project>, Option<&mut ProjectAssets>) {
        (self.current_project.as_mut(), self.project_assets.as_mut())
    }

    /// Rescan project assets (e.g., after saving new sprites)
    pub(crate) fn rescan_assets(&mut self, reload_documents: bool) -> Result<()> {
        let Some(current) = &mut self.project_assets else {
            return Ok(());
        };
        let mut candidate = ProjectAssets::new(current.project_path.clone());
        candidate.session = current.session;
        candidate.scan_assets()?;
        if reload_documents {
            // A resource rescan does not replace the live map viewport.
            candidate.sources.extend(
                current
                    .sources
                    .iter()
                    .filter(|(path, _)| path.starts_with("assets"))
                    .map(|(path, source)| (path.clone(), source.clone())),
            );
            for name in candidate.get_scene_names() {
                candidate.load_scene(&name)?;
            }
            if let Some(project) = &mut self.current_project {
                project.track_scenes(&candidate);
            }
        } else {
            // A sprite refresh must not replace the base revision of any open draft.
            candidate.scenes = std::mem::take(&mut current.scenes);
            candidate.dialogs = std::mem::take(&mut current.dialogs);
            candidate.ui_layouts = std::mem::take(&mut current.ui_layouts);
            candidate.sources = std::mem::take(&mut current.sources);
        }
        *current = candidate;
        Ok(())
    }

    /// Load scenes from the asset manager
    pub fn load_scenes(&mut self) -> Result<Vec<Scene>> {
        if let Some(project_assets) = &mut self.project_assets {
            let mut scenes = Vec::new();
            for scene_name in project_assets.get_scene_names() {
                if let Some(scene) = project_assets.load_scene(&scene_name)? {
                    scenes.push(scene);
                }
            }
            Ok(scenes)
        } else {
            Ok(Vec::new())
        }
    }

    pub(crate) fn save_tilemap_asset(
        &mut self,
        owner: Option<super::SessionId>,
        map: super::save::MapDocuments<'_>,
    ) -> Result<PathBuf> {
        self.require_session(owner)?;
        let assets = self.get_project_assets_mut().expect("verified session");
        assets.save_map(map)
    }

    /// Create the project folder structure
    fn create_project_structure(&self, project_path: &PathBuf) -> Result<()> {
        // Create main project directory
        fs::create_dir_all(project_path)?;

        // Create subdirectories
        fs::create_dir_all(project_path.join("scenes"))?;
        fs::create_dir_all(project_path.join("assets").join("sprites"))?;
        fs::create_dir_all(project_path.join("assets").join("tilemaps"))?;
        fs::create_dir_all(project_path.join("assets").join("tilesets"))?;
        fs::create_dir_all(project_path.join("assets").join("audio"))?;
        fs::create_dir_all(project_path.join("entities"))?;
        fs::create_dir_all(project_path.join("dialogs"))?;
        fs::create_dir_all(project_path.join("palettes"))?;
        fs::create_dir_all(project_path.join("settings"))?;

        tracing::debug!("Created project folder structure at {:?}", project_path);
        Ok(())
    }

    /// Add a project path to recent projects list
    fn add_to_recent(&mut self, project_path: PathBuf) {
        // Remove if already exists
        self.recent_projects.retain(|path| path != &project_path);

        // Add to front
        self.recent_projects.insert(0, project_path);

        // Trim to max size
        self.recent_projects.truncate(self.max_recent);
    }
}

#[cfg(test)]
#[path = "manager_tests.rs"]
mod tests;
