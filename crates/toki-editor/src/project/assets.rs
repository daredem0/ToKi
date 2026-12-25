use anyhow::Result;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use toki_core::dialog::DialogTree;
use toki_core::palette::{load_palette_asset_from_path, Palette};
use toki_core::project_assets::{
    decode_dialog, decode_scene, decode_ui_layout, discover_audio_files,
    load_entity_definition_from_path as load_entity_definition_from_project_path,
    ProjectAssetError,
};
use toki_core::ui_layout::UiLayoutAsset;
use toki_core::{entity::EntityDefinition, Scene};

/// Asset discovery and management for project
#[derive(Debug, Clone)]
pub struct ProjectAssets {
    pub(crate) session: Option<super::SessionId>,
    pub(super) sources: HashMap<PathBuf, std::sync::Arc<str>>,
    /// Project root path
    pub project_path: PathBuf,
    /// Discovered scenes
    pub scenes: HashMap<String, SceneAsset>,
    /// Discovered tilemaps
    pub tilemaps: HashMap<String, PathBuf>,
    /// Discovered tilesets
    pub tilesets: HashMap<String, TilesetAsset>,
    /// Discovered sprite atlases
    pub sprite_atlases: HashMap<String, SpriteAtlasAsset>,
    /// Discovered object sheets
    pub object_sheets: HashMap<String, ObjectSheetAsset>,
    /// Discovered entity definitions
    pub entities: HashMap<String, EntityAsset>,
    /// Discovered dialog trees
    pub dialogs: HashMap<String, DialogAsset>,
    /// Discovered UI layouts
    pub ui_layouts: HashMap<String, UiAsset>,
    /// Discovered project palette assets
    pub palettes: BTreeMap<String, PaletteAsset>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectAudioAssetKind {
    Music,
    Sfx,
}

/// Scene asset information.
#[derive(Debug, Clone)]
pub struct SceneAsset {
    /// Full path to scene file
    pub path: PathBuf,
    /// Scene data (loaded lazily)
    pub scene: Option<Scene>,
}

/// Tileset asset information.
#[derive(Debug, Clone)]
pub struct TilesetAsset {
    /// Full path to tileset file
    #[allow(dead_code)]
    pub path: PathBuf,
}

/// Sprite atlas asset information.
#[derive(Debug, Clone)]
pub struct SpriteAtlasAsset {
    /// Full path to atlas JSON file
    pub path: PathBuf,
}

/// Object sheet asset information.
#[derive(Debug, Clone)]
pub struct ObjectSheetAsset {
    /// Full path to object sheet JSON file
    pub path: PathBuf,
}

/// Entity definition asset information.
#[derive(Debug, Clone)]
pub struct EntityAsset {
    /// Full path to entity definition file
    pub path: PathBuf,
    /// Entity definition data (loaded lazily)
    pub definition: Option<EntityDefinition>,
}

#[derive(Debug, Clone)]
pub struct DialogAsset {
    pub path: PathBuf,
    pub dialog: Option<DialogTree>,
}

#[derive(Debug, Clone)]
pub struct UiAsset {
    pub path: PathBuf,
    pub layout: Option<UiLayoutAsset>,
}

#[derive(Debug, Clone)]
pub struct PaletteAsset {
    pub path: PathBuf,
    pub palette: Option<Palette>,
}

impl ProjectAssets {
    /// Create new project assets manager
    pub fn new(project_path: PathBuf) -> Self {
        Self {
            session: None,
            sources: HashMap::new(),
            project_path,
            scenes: HashMap::new(),
            tilemaps: HashMap::new(),
            tilesets: HashMap::new(),
            sprite_atlases: HashMap::new(),
            object_sheets: HashMap::new(),
            entities: HashMap::new(),
            dialogs: HashMap::new(),
            ui_layouts: HashMap::new(),
            palettes: BTreeMap::new(),
        }
    }

    pub(crate) fn require_owner(&self, owner: Option<super::SessionId>) -> Result<()> {
        anyhow::ensure!(
            owner == self.session,
            "This draft belongs to a different project session"
        );
        Ok(())
    }

    /// Scan project directories for assets
    pub fn scan_assets(&mut self) -> Result<()> {
        let inventory = toki_tools::Inventory::scan(&self.project_path)?;
        self.scenes = inventory
            .scenes
            .into_iter()
            .map(|(name, path)| (name, SceneAsset { path, scene: None }))
            .collect();
        let docs = inventory.documents;
        self.tilesets = docs
            .tilesets
            .into_iter()
            .map(|(id, path)| (id, TilesetAsset { path }))
            .collect();
        self.tilemaps = docs.tilemaps.into_iter().collect();
        self.sprite_atlases = docs
            .sprite_atlases
            .into_iter()
            .map(|(id, path)| (id, SpriteAtlasAsset { path }))
            .collect();
        self.object_sheets = docs
            .object_sheets
            .into_iter()
            .map(|(id, path)| (id, ObjectSheetAsset { path }))
            .collect();
        self.entities = docs
            .entities
            .into_iter()
            .map(|(id, path)| {
                (
                    id,
                    EntityAsset {
                        path,
                        definition: None,
                    },
                )
            })
            .collect();
        self.dialogs = docs
            .dialogs
            .into_iter()
            .map(|(id, path)| (id, DialogAsset { path, dialog: None }))
            .collect();
        self.ui_layouts = docs
            .ui_layouts
            .into_iter()
            .map(|(id, path)| (id, UiAsset { path, layout: None }))
            .collect();
        self.palettes = docs
            .palettes
            .into_iter()
            .map(|(name, path)| {
                let palette = Some(load_palette_asset_from_path(&path)?);
                Ok((name, PaletteAsset { path, palette }))
            })
            .collect::<Result<_>>()?;

        tracing::info!(
            "Scanned project assets: {} scenes, {} tilemaps, {} tilesets, {} atlases, {} object sheets, {} entities, {} dialogs, {} ui layouts, {} palettes",
            self.scenes.len(),
            self.tilemaps.len(),
            self.tilesets.len(),
            self.sprite_atlases.len(),
            self.object_sheets.len(),
            self.entities.len(),
            self.dialogs.len(),
            self.ui_layouts.len(),
            self.palettes.len()
        );

        Ok(())
    }

    pub fn discover_project_audio_names(
        project_path: &Path,
        kind: ProjectAudioAssetKind,
    ) -> Vec<String> {
        let dir = match kind {
            ProjectAudioAssetKind::Music => project_path.join("assets/audio/music"),
            ProjectAudioAssetKind::Sfx => project_path.join("assets/audio/sfx"),
        };
        Self::discover_audio_names_in_dir(&dir)
    }

    pub fn discover_project_entity_definition_names(project_path: &Path) -> Vec<String> {
        let dir = project_path.join("entities");
        if !dir.exists() {
            return Vec::new();
        }

        let mut names = match fs::read_dir(&dir) {
            Ok(entries) => entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("json")
                })
                .filter_map(|path| {
                    path.file_stem()
                        .and_then(|stem| stem.to_str())
                        .map(str::to_string)
                })
                .collect::<Vec<_>>(),
            Err(error) => {
                tracing::warn!(
                    "Failed to read entity definitions from '{}': {}",
                    dir.display(),
                    error
                );
                Vec::new()
            }
        };

        names.sort();
        names.dedup();
        names
    }

    fn discover_audio_names_in_dir(dir: &Path) -> Vec<String> {
        match discover_audio_files(dir) {
            Ok(assets) => {
                let mut names = assets
                    .into_iter()
                    .map(|asset| asset.name)
                    .collect::<Vec<_>>();
                names.sort();
                names.dedup();
                names
            }
            Err(error) => {
                tracing::warn!(
                    "Failed to discover audio assets from '{}': {}",
                    dir.display(),
                    error
                );
                Vec::new()
            }
        }
    }

    /// Load a scene by name
    pub fn load_scene(&mut self, scene_name: &str) -> Result<Option<Scene>> {
        let Some(asset) = self.scenes.get_mut(scene_name) else {
            return Ok(None);
        };
        load_document(
            &self.project_path,
            &asset.path,
            &mut asset.scene,
            &mut self.sources,
            |path, text| {
                let scene = decode_scene(path, text)?;
                if scene.name != scene_name {
                    return Err(ProjectAssetError::Validation(format!(
                        "{} declares '{}' but the project resolves it as '{scene_name}'",
                        path.display(),
                        scene.name
                    )));
                }
                Ok(scene)
            },
        )
        .map(Some)
        .map_err(|error| anyhow::anyhow!("Failed to load scene '{}': {}", scene_name, error))
    }

    /// Save a scene
    pub fn save_scene(&mut self, scene: &Scene) -> Result<()> {
        self.save_document(self.scene_path(&scene.name), scene)?;
        self.cache_scene(scene);
        Ok(())
    }

    /// Get all scene names
    pub fn get_scene_names(&self) -> Vec<String> {
        let mut names: Vec<_> = self.scenes.keys().cloned().collect();
        names.sort();
        names
    }

    /// Get all sprite atlas names
    #[cfg_attr(not(test), allow(dead_code))] // Used in tests
    pub fn get_sprite_atlas_names(&self) -> Vec<String> {
        self.sprite_atlases.keys().cloned().collect()
    }

    /// Get all object sheet names
    #[cfg_attr(not(test), allow(dead_code))] // Used in tests
    pub fn get_object_sheet_names(&self) -> Vec<String> {
        self.object_sheets.keys().cloned().collect()
    }

    /// Load an entity definition by name
    pub fn load_entity_definition(
        &mut self,
        entity_name: &str,
    ) -> Result<Option<EntityDefinition>> {
        if let Some(entity_asset) = self.entities.get_mut(entity_name) {
            if entity_asset.definition.is_none() {
                let definition = load_entity_definition_from_project_path(&entity_asset.path)
                    .map_err(|error| {
                        anyhow::anyhow!(
                            "Failed to load entity definition '{}': {}",
                            entity_name,
                            error
                        )
                    })?;

                entity_asset.definition = Some(definition.clone());
                tracing::info!(
                    "📖 Loaded entity definition '{}' from {:?}",
                    entity_name,
                    entity_asset.path
                );
                Ok(Some(definition))
            } else {
                Ok(entity_asset.definition.clone())
            }
        } else {
            Ok(None)
        }
    }

    pub fn load_project_palettes(&mut self) -> Result<BTreeMap<String, Palette>> {
        if self.palettes.values().any(|asset| asset.palette.is_none()) {
            for asset in self.palettes.values_mut() {
                if asset.palette.is_none() {
                    asset.palette = Some(load_palette_asset_from_path(&asset.path)?);
                }
            }
        }

        Ok(self
            .palettes
            .iter()
            .filter_map(|(name, asset)| {
                asset
                    .palette
                    .as_ref()
                    .map(|palette| (name.clone(), palette.clone()))
            })
            .collect())
    }

    pub fn load_dialog(&mut self, dialog_id: &str) -> Result<Option<DialogTree>> {
        let Some(asset) = self.dialogs.get_mut(dialog_id) else {
            return Ok(None);
        };
        load_document(
            &self.project_path,
            &asset.path,
            &mut asset.dialog,
            &mut self.sources,
            |_, json| decode_dialog(json),
        )
        .map(Some)
        .map_err(|error| anyhow::anyhow!("Failed to load dialog '{}': {}", dialog_id, error))
    }

    pub(crate) fn save_dialog(
        &mut self,
        dialog: &DialogTree,
    ) -> Result<Vec<super::files::ProjectFileChange>> {
        let path = super::save::asset_path("dialogs", dialog.id.as_str())?;
        let changes = self.save_document(path, dialog)?;
        self.cache_dialog(dialog);
        Ok(changes)
    }

    pub fn get_dialog_names(&self) -> Vec<String> {
        let mut names = self.dialogs.keys().cloned().collect::<Vec<_>>();
        names.sort();
        names
    }

    pub fn load_ui_layout(&mut self, layout_id: &str) -> Result<Option<UiLayoutAsset>> {
        let Some(asset) = self.ui_layouts.get_mut(layout_id) else {
            return Ok(None);
        };
        load_document(
            &self.project_path,
            &asset.path,
            &mut asset.layout,
            &mut self.sources,
            decode_ui_layout,
        )
        .map(Some)
        .map_err(|error| anyhow::anyhow!("Failed to load ui layout '{}': {}", layout_id, error))
    }

    pub(crate) fn save_ui_layout(
        &mut self,
        layout: &UiLayoutAsset,
    ) -> Result<Vec<super::files::ProjectFileChange>> {
        let path = super::save::asset_path("ui", layout.id.as_str())?;
        let changes = self.save_document(path, layout)?;
        self.cache_layout(layout);
        Ok(changes)
    }

    pub fn get_ui_layout_names(&self) -> Vec<String> {
        let mut names = self.ui_layouts.keys().cloned().collect::<Vec<_>>();
        names.sort();
        names
    }
}

/// Cache the exact input consumed by the decoder. Reading again after decode
/// could accept a concurrent edit as the base for a document we never saw.
fn load_document<T: Clone>(
    root: &Path,
    path: &Path,
    cached: &mut Option<T>,
    sources: &mut HashMap<PathBuf, std::sync::Arc<str>>,
    decode: impl FnOnce(&Path, &str) -> Result<T, ProjectAssetError>,
) -> Result<T> {
    if let Some(value) = cached {
        return Ok(value.clone());
    }
    let relative = path.strip_prefix(root)?;
    let source = crate::io::read_text_file_with_limit(
        path,
        crate::io::DEFAULT_TEXT_FILE_SIZE_LIMIT,
        "project document",
    )?;
    let value = decode(path, &source)?;
    sources.insert(relative.to_owned(), source.into());
    *cached = Some(value.clone());
    Ok(value)
}

#[cfg(test)]
#[path = "assets_tests.rs"]
mod tests;
