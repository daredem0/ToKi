//! Read-only discovery for a preview and deferred versions of unopened files.
use super::{Change, FlagReferences};
use crate::{
    editor_services::{behavior::Blueprint, documents},
    project::{
        files::{self, ProjectFileChange},
        save::asset_path,
        Project,
    },
    ui::{editor_context as context, EditorUI},
};
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use toki_core::{dialog::DialogTree, ui_layout::UiLayoutAsset};

#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Sources {
    contents: BTreeMap<PathBuf, String>,
    scenes: BTreeMap<String, PathBuf>,
}

impl Sources {
    pub fn read(project: &Project) -> Result<Self> {
        files::require_ready(&project.path)?;
        let mut sources = Self {
            scenes: project.verified_scene_paths()?,
            ..Self::default()
        };
        for path in sources.scenes.values() {
            let text =
                files::read(&project.path, path)?.with_context(|| path.display().to_string())?;
            project.verify_scene_bytes(path, &text)?;
            sources.contents.insert(path.clone(), text);
        }
        for folder in ["dialogs", "ui", ".toki/toolbox"] {
            sources.read_assets(&project.path, Path::new(folder))?;
        }
        let metadata = files::read(&project.path, Path::new("project.toml"))?;
        ensure!(
            metadata == project.metadata_source,
            "project.toml changed on disk"
        );
        if let Some(data) = metadata {
            sources.contents.insert("project.toml".into(), data);
        }
        Ok(sources)
    }

    fn read_assets(&mut self, root: &Path, folder: &Path) -> Result<()> {
        let dir = files::checked_path(root, folder)?;
        if !dir.try_exists()? {
            return Ok(());
        }
        // Keep discovery as broad as the browser. Reject a noncanonical
        // document in Asset::decode instead of dropping it from the preview.
        let toolbox = folder == Path::new(".toki/toolbox");
        for entry in fs::read_dir(&dir).with_context(|| dir.display().to_string())? {
            let path = folder.join(entry?.file_name());
            let Some(ext) = path.extension() else {
                continue;
            };
            if !ext.eq_ignore_ascii_case("json") || (toolbox && ext != "json") {
                continue;
            }
            let data = files::read(root, &path)?.with_context(|| path.display().to_string())?;
            self.contents.insert(path, data);
        }
        Ok(())
    }

    pub fn difference<'a>(&'a self, other: &'a Self) -> Option<&'a Path> {
        other
            .contents
            .keys()
            .chain(self.contents.keys())
            .find(|p| self.contents.get(*p) != other.contents.get(*p))
            .map(PathBuf::as_path)
    }

    pub fn scene_label(&self, name: &str) -> String {
        self.scenes
            .get(name)
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| format!("scenes/{name}.json"))
    }

    pub fn verify_scenes(&self, ui: &EditorUI) -> Result<()> {
        for (name, path) in &self.scenes {
            let scene: toki_core::Scene = serde_json::from_str(&self.contents[path])
                .with_context(|| format!("Cannot read {}", path.display()))?;
            ensure!(
                scene.name == *name && ui.get_scene(name).is_some(),
                "Cannot match {} to an open scene. Reload the project.",
                path.display()
            );
        }
        Ok(())
    }

    pub fn collect_assets(
        &self,
        ui: &EditorUI,
        root: &Path,
        refs: &mut FlagReferences,
    ) -> Result<Vec<AssetEdit>> {
        let linked = &ui.project.linked;
        let mut paths: BTreeSet<_> = self
            .contents
            .keys()
            .filter(|p| !p.starts_with("scenes") && *p != Path::new("project.toml"))
            .cloned()
            .collect();
        let drafts = drafts(ui, root)?;
        paths.extend(drafts.keys().cloned());
        paths.extend(linked.pending.keys().cloned());
        let mut edits = Vec::new();
        for path in paths {
            let disk = self.contents.get(&path);
            let current = linked.resolve(&path, &drafts, disk)?.current;
            let mut next = current.clone();
            next.rename(&path, refs)
                .with_context(|| path.display().to_string())?;
            if next != current {
                edits.push(AssetEdit {
                    path,
                    content: Change {
                        before: current,
                        after: next,
                    },
                    original: disk.cloned(),
                });
            }
        }
        Ok(edits)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Asset {
    Layout(Box<UiLayoutAsset>),
    Dialog(Box<DialogTree>),
    Preset(serde_json::Value),
}

fn drafts(ui: &EditorUI, root: &Path) -> Result<BTreeMap<PathBuf, Asset>> {
    let mut drafts = BTreeMap::new();
    if let Some(doc) = &context::dialog_state(ui).draft {
        drafts.insert(
            documents::dialog_path(ui, root, doc)?,
            Asset::Dialog(Box::new(doc.clone())),
        );
    }
    if let Some(doc) = &context::ui_editor_state(ui).ui.draft {
        drafts.insert(
            documents::layout_path(ui, root, doc)?,
            Asset::Layout(Box::new(doc.clone())),
        );
    }
    Ok(drafts)
}

impl Asset {
    fn decode(path: &Path, text: &str) -> Result<Self> {
        let exact = |folder: &str, id: &str| -> Result<()> {
            ensure!(
                asset_path(folder, id)? == path,
                "ID '{id}' does not match {}",
                path.display()
            );
            Ok(())
        };
        if path.starts_with("ui") {
            let doc = toki_core::project_assets::decode_ui_layout(path, text)?;
            exact("ui", doc.id.as_str())?;
            return Ok(Self::Layout(Box::new(doc)));
        }
        if path.starts_with("dialogs") {
            let doc = toki_core::project_assets::decode_dialog(text)?;
            exact("dialogs", doc.id.as_str())?;
            return Ok(Self::Dialog(Box::new(doc)));
        }
        let recipe = Blueprint::decode(text)?;
        Ok(Self::Preset(serde_json::to_value(recipe)?))
    }

    fn rename(&mut self, path: &Path, refs: &mut FlagReferences) -> Result<()> {
        let file = path.display().to_string();
        match self {
            Self::Dialog(dialog) => refs.dialog(&file, dialog),
            Self::Layout(layout) => refs.widget(&file, &mut layout.root)?,
            Self::Preset(value) => {
                let mut recipe: Blueprint = serde_json::from_value(value.clone())?;
                refs.rules(&file, &mut recipe.candidates)?;
                *value = serde_json::to_value(recipe)?;
            }
        }
        Ok(())
    }

    fn encode(&self) -> Result<String> {
        fn json(value: &impl Serialize) -> Result<String> {
            Ok(serde_json::to_string_pretty(&serde_json::to_value(value)?)?)
        }
        match self {
            Self::Layout(layout) => json(layout),
            Self::Dialog(dialog) => json(dialog),
            Self::Preset(preset) => json(preset),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct AssetEdit {
    path: PathBuf,
    content: Change<Asset>,
    original: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct LinkedDocuments {
    pub(super) flags_dirty: bool,
    pending: BTreeMap<PathBuf, ProjectFileChange>,
    saved: BTreeMap<PathBuf, Option<String>>,
}

struct Versions {
    current: Asset,
    saved: Option<Asset>,
}

impl LinkedDocuments {
    pub fn is_dirty(&self) -> bool {
        self.flags_dirty || !self.pending.is_empty()
    }

    pub fn changes(&self) -> impl Iterator<Item = &ProjectFileChange> {
        self.pending.values()
    }

    pub fn pending(&self, path: &Path) -> Option<&str> {
        self.pending.get(path)?.after_contents.as_deref()
    }

    pub fn record_published(&mut self, changes: &[ProjectFileChange]) {
        for change in changes {
            if let Some(version) = self.saved.get_mut(&change.relative_path) {
                version.clone_from(&change.after_contents);
            }
        }
    }

    pub fn acknowledge(&mut self, changes: &[ProjectFileChange]) {
        self.record_published(changes);
        self.flags_dirty = false;
        self.pending.clear();
    }

    fn resolve(
        &self,
        path: &Path,
        drafts: &BTreeMap<PathBuf, Asset>,
        disk: Option<&String>,
    ) -> Result<Versions> {
        if let Some(pending) = self.pending.get(path) {
            ensure!(
                pending.before_contents.as_ref() == disk,
                "{} changed on disk",
                path.display()
            );
        }
        let decode =
            |text: &str| Asset::decode(path, text).with_context(|| path.display().to_string());
        let saved = disk.map(|text| decode(text)).transpose()?;
        let current = if let Some(draft) = drafts.get(path) {
            draft.clone()
        } else if let Some(text) = self.pending(path) {
            decode(text)?
        } else {
            saved
                .clone()
                .with_context(|| format!("Missing {}", path.display()))?
        };
        Ok(Versions { current, saved })
    }
}

pub(super) struct Updates {
    linked: LinkedDocuments,
    layout: Option<(UiLayoutAsset, bool)>,
    dialog: Option<(DialogTree, bool)>,
}

pub(super) fn prepare_updates(
    ui: &EditorUI,
    project: &Project,
    edits: &[AssetEdit],
    forward: bool,
) -> Result<Updates> {
    let mut updates = Updates {
        linked: ui.project.linked.clone(),
        dialog: None,
        layout: None,
    };
    if !edits.is_empty() {
        let drafts = drafts(ui, &project.path)?;
        for edit in edits {
            let disk = files::read(&project.path, &edit.path)?;
            updates.prepare(edit, &drafts, disk, forward)?;
        }
    }
    Ok(updates)
}

impl Updates {
    fn prepare(
        &mut self,
        edit: &AssetEdit,
        drafts: &BTreeMap<PathBuf, Asset>,
        disk: Option<String>,
        forward: bool,
    ) -> Result<()> {
        let path = &edit.path;
        let active = drafts.contains_key(path);
        let from_disk = !active && !self.linked.pending.contains_key(path);
        let saved = self.linked.saved.get(path).unwrap_or(&edit.original);
        // An unopened document may have been replaced since a previous command.
        // A fresh preview of those exact bytes is authoritative for a new edit.
        let previewed = forward && from_disk && edit.original == disk;
        ensure!(
            previewed || *saved == disk,
            "{} changed on disk",
            path.display()
        );

        let (expected, desired) = edit.content.direction(forward);
        let versions = self.linked.resolve(path, drafts, disk.as_ref())?;
        ensure!(
            versions.current == *expected,
            "{} has newer edits",
            path.display()
        );
        let dirty = versions.saved.as_ref() != Some(desired);
        if active {
            self.active(desired, dirty);
        }
        self.linked.saved.insert(path.clone(), disk.clone());
        if dirty {
            let change = ProjectFileChange {
                relative_path: path.clone(),
                before_contents: disk,
                after_contents: Some(desired.encode()?),
            };
            self.linked.pending.insert(path.clone(), change);
        } else {
            self.linked.pending.remove(path);
        }
        Ok(())
    }

    fn active(&mut self, asset: &Asset, dirty: bool) {
        match asset {
            Asset::Dialog(doc) => self.dialog = Some(((**doc).clone(), dirty)),
            Asset::Layout(doc) => self.layout = Some(((**doc).clone(), dirty)),
            Asset::Preset(_) => (),
        }
    }

    pub(super) fn install(self, ui: &mut EditorUI) {
        ui.project.linked = self.linked;
        if let Some((doc, dirty)) = self.layout {
            let editor = &mut context::ui_editor_state_mut(ui).ui;
            editor.draft = Some(doc);
            editor.dirty = dirty;
        }
        if let Some((doc, dirty)) = self.dialog {
            let editor = context::dialog_state_mut(ui);
            editor.draft = Some(doc);
            editor.dirty = dirty;
        }
    }
}
