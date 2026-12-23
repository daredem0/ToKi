//! A scene deletion changes only this scene's entries in both the working
//! metadata and the last saved revision. The two can differ before deletion.
use super::{
    files::{self, ProjectFileChange},
    project_data::CameraSettings,
    save::{asset_path, metadata_change},
    Project, ProjectMetadata, SceneGraphLayout, SessionId,
};
use crate::rule_graph::RuleGraph;
use anyhow::{ensure, Context, Result};
use std::path::Path;

#[derive(Debug, Clone)]
pub(crate) struct SceneDeletion {
    owner: SessionId,
    name: String,
    fallback: Option<String>,
    scene_file: Option<ProjectFileChange>,
    original: String,
    working: SceneEntries,
}

#[derive(Debug, Clone)]
struct SceneEntries {
    mapping: Option<String>,
    camera: Option<CameraSettings>,
    layout: Option<SceneGraphLayout>,
    graph: Option<RuleGraph>,
    last_scene: bool,
}

impl SceneEntries {
    fn capture(metadata: &ProjectMetadata, name: &str) -> Self {
        let editor = &metadata.editor;
        Self {
            mapping: metadata.scenes.get(name).cloned(),
            camera: editor.camera_settings.get(name).cloned(),
            layout: editor.graph_layouts.get(name).cloned(),
            graph: editor.rule_graph_drafts.get(name).cloned(),
            last_scene: editor.last_scene.as_deref() == Some(name),
        }
    }

    fn restore(&self, metadata: &mut ProjectMetadata, name: &str, fallback: &Option<String>) {
        if let Some(path) = &self.mapping {
            metadata.scenes.insert(name.into(), path.clone());
        }
        let editor = &mut metadata.editor;
        if let Some(camera) = &self.camera {
            editor.camera_settings.insert(name.into(), camera.clone());
        }
        if let Some(layout) = &self.layout {
            editor.graph_layouts.insert(name.into(), layout.clone());
        }
        if let Some(graph) = &self.graph {
            editor.rule_graph_drafts.insert(name.into(), graph.clone());
        }
        if self.last_scene && editor.last_scene == *fallback {
            editor.last_scene = Some(name.into());
        }
    }

    fn remove(metadata: &mut ProjectMetadata, name: &str, fallback: &Option<String>) {
        metadata.scenes.remove(name);
        let editor = &mut metadata.editor;
        editor.camera_settings.remove(name);
        editor.graph_layouts.remove(name);
        editor.rule_graph_drafts.remove(name);
        if editor.last_scene.as_deref() == Some(name) {
            editor.last_scene.clone_from(fallback);
        }
    }
}

fn deletion_target(project: &Project, name: &str) -> Result<Option<ProjectFileChange>> {
    let conventional = asset_path("scenes", name)?;
    let Some(path) = project.verified_scene_paths()?.remove(name) else {
        return Ok(None);
    };
    if path != conventional {
        ensure!(
            !files::checked_path(&project.path, &conventional)?.try_exists()?,
            "Cannot delete {}. Reopening would load {} as '{name}'.",
            path.display(),
            conventional.display()
        );
    }
    let text = files::read(&project.path, &path)?.with_context(|| path.display().to_string())?;
    project.verify_scene_bytes(&path, &text)?;
    Ok(Some(ProjectFileChange {
        relative_path: path,
        before_contents: Some(text),
        after_contents: None,
    }))
}

impl SceneDeletion {
    pub fn plan(project: &Project, name: &str, fallback: Option<String>) -> Result<Self> {
        files::require_ready(&project.path)?;
        let original = read_metadata(project)?;
        let working = SceneEntries::capture(&project.metadata, name);
        let scene_file = deletion_target(project, name)?;
        Ok(Self {
            owner: project.session,
            name: name.into(),
            fallback,
            scene_file,
            original,
            working,
        })
    }

    fn update_metadata(
        &self,
        saved: &mut ProjectMetadata,
        working: &mut ProjectMetadata,
        deleting: bool,
    ) -> Result<bool> {
        if deleting {
            SceneEntries::remove(saved, &self.name, &self.fallback);
            SceneEntries::remove(working, &self.name, &self.fallback);
            return Ok(false);
        }
        let original = toml::from_str(&self.original)?;
        SceneEntries::capture(&original, &self.name).restore(saved, &self.name, &self.fallback);
        self.working.restore(working, &self.name, &self.fallback);
        Ok(toml::Value::try_from(&*saved)? == toml::Value::try_from(original)?)
    }

    fn verify_target(&self, project: &Project, deleting: bool) -> Result<()> {
        ensure!(
            self.owner == project.session,
            "This scene belongs to an earlier project session"
        );
        let target = deletion_target(project, &self.name)?;
        let expected = if deleting {
            self.scene_file.as_ref()
        } else {
            None
        };
        ensure!(
            target.as_ref() == expected,
            "The scene file for '{}' changed",
            self.name
        );
        Ok(())
    }

    pub fn commit(&self, project: &mut Project, deleting: bool) -> Result<()> {
        self.verify_target(project, deleting)?;
        let text = read_metadata(project)?;
        let mut saved: ProjectMetadata = toml::from_str(&text)?;
        let mut working = project.metadata.clone();
        let mut changes = Vec::new();
        if let Some(file) = &self.scene_file {
            changes.push(if deleting {
                file.clone()
            } else {
                file.reversed()
            });
        }
        let restore_original = self.update_metadata(&mut saved, &mut working, deleting)?;
        if let Some(mut change) = metadata_change(project, &saved)? {
            if restore_original {
                change.after_contents = Some(self.original.clone());
            }
            changes.push(change);
        }
        let dirty = toml::Value::try_from(&working)? != toml::Value::try_from(&saved)?;
        files::commit(&project.path, &changes)?;
        project.acknowledge_files(&changes);
        if let Some(scenes) = &mut project.scene_sources {
            scenes.acknowledge(&changes);
        }
        project.metadata = working;
        project.is_dirty = dirty;
        Ok(())
    }
}

fn read_metadata(project: &Project) -> Result<String> {
    let source =
        files::read(&project.path, Path::new("project.toml"))?.context("Missing project.toml")?;
    if let Some(expected) = &project.metadata_source {
        ensure!(*expected == source, "project.toml changed on disk");
    }
    Ok(source)
}
