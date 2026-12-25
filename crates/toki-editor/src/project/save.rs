//! Assemble and validate the editor's working documents before publishing any file.
use super::{
    assets::{DialogAsset, SceneAsset, UiAsset},
    files::{self, ProjectFileChange},
    project_data::ProjectEditorMetadata,
    Project, ProjectAssets, ProjectMetadata,
};
use anyhow::{ensure, Context, Result};
use serde::{de::DeserializeOwned, Serialize};
use std::path::{Path, PathBuf};
use toki_core::{dialog::DialogTree, ui_layout::UiLayoutAsset, Scene};

pub(crate) use super::map_documents::MapDocuments;

#[derive(Default)]
pub(crate) struct WorkingDocuments<'a> {
    pub map: Option<MapDocuments<'a>>,
    pub extra: Vec<ProjectFileChange>,
    pub scenes: &'a [Scene],
    pub editor: Option<ProjectEditorMetadata>,
    pub dialog: Option<&'a DialogTree>,
    pub layout: Option<&'a UiLayoutAsset>,
}

pub(crate) fn save(
    project: &mut Project,
    assets: &mut ProjectAssets,
    docs: WorkingDocuments<'_>,
) -> Result<Vec<ProjectFileChange>> {
    let mut metadata = project.metadata.clone();
    if let Some(layout) = docs.layout {
        let events = &metadata.runtime.ui.event_declarations;
        let issues = crate::validation::layout::validate_ui_layout(layout, events);
        if let Some(reason) = issues.first() {
            anyhow::bail!("Cannot save layout '{}'. {reason}", layout.id);
        }
    }
    for scene in docs.scenes {
        if let Some(id) = scene
            .presentation
            .as_ref()
            .and_then(|p| p.entry_menu.as_deref())
        {
            ensure!(
                metadata
                    .runtime
                    .menu
                    .screens
                    .iter()
                    .any(|screen| screen.id == id),
                "Unknown entry menu '{id}' in scene '{}'",
                scene.name
            );
        }
    }
    let mut docs = docs;
    if let Some(editor) = docs.editor.take() {
        metadata.editor = editor;
    }
    let mut changes = std::mem::take(&mut docs.extra);
    assets.sync_scene_index(project)?;
    assets.plan_documents(&mut changes, &docs)?;
    if let Some(change) = metadata_change(project, &metadata)? {
        changes.push(change);
    }
    files::commit(&project.path, &changes)?;

    project.metadata = metadata;
    project.acknowledge_files(&changes);
    project.mark_clean();
    assets.acknowledge(&changes);
    assets.cache_documents(docs);
    project.track_scenes(assets);
    Ok(changes)
}

pub(crate) fn metadata_change(
    project: &Project,
    metadata: &ProjectMetadata,
) -> Result<Option<ProjectFileChange>> {
    let path = PathBuf::from("project.toml");
    let before = files::read(&project.path, &path)?;
    if let Some(expected) = &project.metadata_source {
        ensure!(
            Some(expected) == before.as_ref(),
            "File changed on disk: project.toml"
        );
    }
    let value = toml::Value::try_from(metadata)?;
    if let Some(text) = &before {
        let original: ProjectMetadata = toml::from_str(text).context("Cannot read project.toml")?;
        if toml::Value::try_from(&original)? == value {
            return Ok(None);
        }
    }
    let after = toml::to_string_pretty(&value)?;
    let _: ProjectMetadata = toml::from_str(&after).context("Cannot reload project.toml")?;
    Ok(Some(ProjectFileChange {
        relative_path: path,
        before_contents: before,
        after_contents: Some(after),
    }))
}

/// Only the document opened from this path may replace it. A changed ID
/// creates a copy and must leave the original and every other asset intact.
pub(crate) fn check_destination(
    root: &Path,
    folder: &str,
    loaded: Option<&str>,
    id: &str,
) -> Result<PathBuf> {
    let path = asset_path(folder, id)?;
    if loaded != Some(id) {
        ensure!(
            !files::checked_path(root, &path)?.try_exists()?,
            "Cannot save a copy. {} already exists.",
            path.display()
        );
    }
    Ok(path)
}

pub(crate) fn asset_path(folder: &str, id: &str) -> Result<PathBuf> {
    ensure!(
        !id.trim().is_empty() && !id.contains(['/', '\\']) && !matches!(id, "." | ".."),
        "Invalid asset name '{id}'"
    );
    Ok(Path::new(folder).join(format!("{id}.json")))
}

fn validate_lighting_links(scene: &Scene) -> Result<()> {
    use toki_core::{lighting::LightCommand, rules::RuleAction};
    if let Some(data) = &scene.atmosphere {
        data.validate()
            .map_err(|e| anyhow::anyhow!("Scene '{}' {e}", scene.name))?;
    }
    if let Some(data) = &scene.lighting {
        for lamp in &data.lights {
            if let Some(id) = lamp.attachment {
                ensure!(
                    scene.get_entity(id).is_some(),
                    "Scene '{}' lamp '{}' refers to missing entity #{id}",
                    scene.name,
                    lamp.id
                );
            }
        }
    }
    for rule in &scene.rules.rules {
        for action in &rule.actions {
            if let RuleAction::Atmosphere(command) = action {
                command.validate().map_err(|e| {
                    anyhow::anyhow!("Scene '{}' rule '{}' {e}", scene.name, rule.id)
                })?;
            }
            let RuleAction::Lighting {
                command: LightCommand::PlayTimeline { timeline, .. },
                ..
            } = action
            else {
                continue;
            };
            ensure!(
                scene
                    .lighting
                    .as_ref()
                    .is_some_and(|s| s.timelines.iter().any(|t| t.id == *timeline)),
                "Scene '{}' rule '{}' refers to missing timeline '{timeline}'",
                scene.name,
                rule.id
            );
        }
    }
    Ok(())
}

impl ProjectAssets {
    pub(super) fn scene_path(&self, name: &str) -> PathBuf {
        self.scenes
            .get(name)
            .map(|asset| asset.path.clone())
            .unwrap_or_else(|| {
                self.project_path
                    .join("scenes")
                    .join(format!("{name}.json"))
            })
    }

    pub(super) fn plan_json<T: Serialize + DeserializeOwned>(
        &self,
        changes: &mut Vec<ProjectFileChange>,
        path: PathBuf,
        document: &T,
        loaded: Option<&T>,
    ) -> Result<()> {
        let path = path.strip_prefix(&self.project_path).unwrap_or(&path);
        let before = files::read(&self.project_path, path)?;
        if let Some(source) = self.sources.get(path) {
            ensure!(
                Some(source.as_ref()) == before.as_deref(),
                "File changed on disk: {}",
                path.display()
            );
        }
        let value = serde_json::to_value(document)?;
        if let Some(loaded) = loaded {
            if before.is_some() && serde_json::to_value(loaded)? == value {
                return Ok(());
            }
        }
        if let Some(data) = &before {
            let previous: T = serde_json::from_str(data)
                .with_context(|| format!("Cannot reload {}", path.display()))?;
            if serde_json::to_value(previous)? == value {
                return Ok(());
            }
        }
        let after = serde_json::to_string_pretty(&value)?;
        let _: T = serde_json::from_str(&after)
            .with_context(|| format!("Cannot reload {}", path.display()))?;
        changes.push(ProjectFileChange {
            relative_path: path.into(),
            before_contents: before,
            after_contents: Some(after),
        });
        Ok(())
    }

    pub(super) fn save_document<T: Serialize + DeserializeOwned>(
        &mut self,
        path: PathBuf,
        document: &T,
    ) -> Result<Vec<ProjectFileChange>> {
        let mut changes = Vec::new();
        self.plan_json(&mut changes, path, document, None)?;
        files::commit(&self.project_path, &changes)?;
        self.acknowledge(&changes);
        Ok(changes)
    }

    pub(super) fn acknowledge(&mut self, changes: &[ProjectFileChange]) {
        for change in changes {
            let path = self.project_path.join(&change.relative_path);
            for asset in self.dialogs.values_mut().filter(|asset| asset.path == path) {
                asset.dialog = None;
            }
            for asset in self
                .ui_layouts
                .values_mut()
                .filter(|asset| asset.path == path)
            {
                asset.layout = None;
            }
            if let Some(contents) = &change.after_contents {
                self.cache_map_asset(&change.relative_path);
                self.sources
                    .insert(change.relative_path.clone(), contents.as_str().into());
            } else {
                self.sources.remove(&change.relative_path);
            }
        }
    }

    pub(super) fn cache_scene(&mut self, scene: &Scene) {
        let path = self.scene_path(&scene.name);
        self.scenes.insert(
            scene.name.clone(),
            SceneAsset {
                path,
                scene: Some(scene.clone()),
            },
        );
    }

    pub(super) fn cache_layout(&mut self, layout: &UiLayoutAsset) {
        let path = self
            .project_path
            .join("ui")
            .join(format!("{}.json", layout.id));
        self.ui_layouts.insert(
            layout.id.to_string(),
            UiAsset {
                path,
                layout: Some(layout.clone()),
            },
        );
    }

    pub(super) fn cache_dialog(&mut self, dialog: &DialogTree) {
        let path = self
            .project_path
            .join("dialogs")
            .join(format!("{}.json", dialog.id));
        self.dialogs.insert(
            dialog.id.to_string(),
            DialogAsset {
                path,
                dialog: Some(dialog.clone()),
            },
        );
    }
}

impl ProjectAssets {
    /// Prefer the live destination during a multi-document save. For a single
    /// scene save or asset scan, resolve only paths from the project index.
    pub(crate) fn validate_presentation(&self, scene: &Scene, working: &[Scene]) -> Result<()> {
        let Some(sequence) = &scene.presentation else {
            return Ok(());
        };
        sequence.validate(&scene.name)?;
        let name = sequence.next_scene.as_str();
        let loaded;
        let target = if let Some(target) = working.iter().find(|s| s.name == name) {
            Some(target)
        } else if let Some(asset) = self.scenes.get(name) {
            loaded = toki_core::project_assets::load_scene_from_path(&asset.path)?;
            Some(&loaded)
        } else {
            None
        };
        sequence.validate_destination(target)?;
        Ok(())
    }

    fn plan_documents(
        &self,
        changes: &mut Vec<ProjectFileChange>,
        docs: &WorkingDocuments<'_>,
    ) -> Result<()> {
        let mut names = std::collections::BTreeSet::new();
        for scene in docs.scenes {
            asset_path("scenes", &scene.name)?;
            validate_lighting_links(scene)?;
            self.validate_presentation(scene, docs.scenes)
                .with_context(|| format!("Cannot save presentation in scene '{}'", scene.name))?;
            ensure!(
                names.insert(&scene.name),
                "Duplicate scene ID '{}'",
                scene.name
            );
            let path = self.scene_path(&scene.name);
            let source = self
                .scenes
                .get(&scene.name)
                .and_then(|asset| asset.scene.as_ref());
            self.plan_json(changes, path, scene, source)?;
        }
        if let Some(layout) = docs.layout {
            self.plan_json(changes, asset_path("ui", layout.id.as_str())?, layout, None)?;
        }
        if let Some(dialog) = docs.dialog {
            ensure!(
                dialog.validate().is_valid(),
                "Cannot save invalid dialog '{}'",
                dialog.id
            );
            self.plan_json(
                changes,
                asset_path("dialogs", dialog.id.as_str())?,
                dialog,
                None,
            )?;
        }
        if let Some(map) = &docs.map {
            self.plan_map(changes, map)?;
        }
        Ok(())
    }

    fn cache_documents(&mut self, docs: WorkingDocuments<'_>) {
        for scene in docs.scenes {
            self.cache_scene(scene);
        }
        if let Some(layout) = docs.layout {
            self.cache_layout(layout);
        }
        if let Some(dialog) = docs.dialog {
            self.cache_dialog(dialog);
        }
    }
}
