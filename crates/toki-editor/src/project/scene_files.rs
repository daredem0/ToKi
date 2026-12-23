//! Bind editor documents to the same scene files that runtime play resolves.
use super::{files, save};
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) fn discover(root: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut paths = BTreeMap::new();
    let mut used = BTreeSet::new();
    for (name, path) in toki_core::project_assets::discover_project_scene_paths(root)? {
        let relative = path.strip_prefix(root).with_context(|| {
            format!("Scene '{name}' is outside the project: {}", path.display())
        })?;
        save::asset_path("scenes", &name)?;
        ensure!(
            relative.starts_with("scenes")
                && relative
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json")),
            "Cannot edit scene '{name}' outside the project's scenes folder: {}",
            path.display()
        );
        let target = files::checked_path(root, relative)?;
        ensure!(
            used.insert(target),
            "Multiple scene IDs resolve to {}",
            relative.display()
        );
        paths.insert(name, relative.to_owned());
    }
    Ok(paths)
}

/// Keep the base revisions available to commands that have no asset browser.
/// Share immutable text with the asset cache, including large scene files.
#[derive(Debug, Clone, Default)]
pub(super) struct SceneSources(BTreeMap<PathBuf, std::sync::Arc<str>>);

impl SceneSources {
    pub(super) fn acknowledge(&mut self, changes: &[files::ProjectFileChange]) {
        for change in changes {
            let path = &change.relative_path;
            if !path.starts_with("scenes") {
                continue;
            }
            if let Some(text) = &change.after_contents {
                self.0.insert(path.clone(), text.as_str().into());
            } else {
                self.0.remove(path);
            }
        }
    }

    fn verify_paths(&self, paths: &BTreeMap<String, PathBuf>) -> Result<()> {
        let current: BTreeSet<_> = paths.values().collect();
        let changed = current
            .iter()
            .copied()
            .find(|p| !self.0.contains_key(*p))
            .or_else(|| self.0.keys().find(|p| !current.contains(p)));
        if let Some(path) = changed {
            anyhow::bail!(
                "Scene files changed on disk at {}. Reload the project.",
                path.display()
            );
        }
        Ok(())
    }
}

impl super::Project {
    pub(super) fn track_scenes(&mut self, assets: &super::ProjectAssets) {
        let sources = assets
            .sources
            .iter()
            .filter(|(path, _)| path.starts_with("scenes"))
            .map(|(path, text)| (path.clone(), text.clone()))
            .collect();
        self.scene_sources = Some(SceneSources(sources));
    }

    pub(crate) fn verified_scene_paths(&self) -> Result<BTreeMap<String, PathBuf>> {
        let paths = discover(&self.path)?;
        if let Some(sources) = &self.scene_sources {
            sources.verify_paths(&paths)?;
        }
        Ok(paths)
    }

    pub(crate) fn has_scene_file(&self, path: &Path) -> bool {
        self.scene_sources.as_ref().is_none_or(|sources| {
            path.strip_prefix(&self.path)
                .is_ok_and(|relative| sources.0.contains_key(relative))
        })
    }

    pub(crate) fn verify_scene_bytes(&self, path: &Path, text: &str) -> Result<()> {
        if let Some(sources) = &self.scene_sources {
            ensure!(
                sources.0.get(path).map(AsRef::as_ref) == Some(text),
                "Scene changed on disk: {}",
                path.display()
            );
        }
        Ok(())
    }
}

impl super::ProjectAssets {
    /// Delete, undo and redo publish independently of the asset browser.
    /// Drop retired destinations before planning a new scene with an old ID.
    pub(super) fn sync_scene_index(&mut self, project: &super::Project) -> Result<()> {
        let paths = project.verified_scene_paths()?;
        let Some(sources) = &project.scene_sources else {
            return Ok(());
        };
        self.sources
            .retain(|path, _| !path.starts_with("scenes") || sources.0.contains_key(path));
        self.scenes.retain(|name, asset| {
            paths
                .get(name)
                .is_some_and(|path| asset.path == project.path.join(path))
        });
        for (name, relative) in paths {
            if self.scenes.contains_key(&name) {
                continue;
            }
            let path = project.path.join(&relative);
            let text = &sources.0[&relative];
            let scene = toki_core::project_assets::decode_scene(&path, text)?;
            self.sources.insert(relative, text.clone());
            self.scenes.insert(
                name,
                super::assets::SceneAsset {
                    path,
                    scene: Some(scene),
                },
            );
        }
        Ok(())
    }
}
