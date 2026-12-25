//! Shared read-only project operations for the editor and developer tools.
pub mod inspect;
pub mod io;
pub mod paths;
pub mod rule_links;
pub mod validation;

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use toki_core::project_assets as assets;

type Paths = BTreeMap<String, PathBuf>;

pub struct Inventory {
    pub project_path: PathBuf,
    pub scenes: Paths,
    pub documents: Documents,
}

/// Read-only paths. Revision tracking, lazy document caches and save policy stay in the editor.
pub struct Documents {
    pub dialogs: Paths,
    pub object_sheets: Paths,
    pub entities: Paths,
    pub tilemaps: Paths,
    pub tilesets: Paths,
    pub palettes: Paths,
    pub sprite_atlases: Paths,
    pub unknown_sprites: Vec<PathBuf>,
    pub ui_layouts: Paths,
}

fn by_name(paths: Vec<PathBuf>) -> anyhow::Result<Paths> {
    let mut files = Paths::new();
    for path in paths {
        let id = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if let Some(other) = files.insert(id, path.clone()) {
            anyhow::bail!("Ambiguous asset {} and {}", other.display(), path.display());
        }
    }
    Ok(files)
}

impl Inventory {
    pub fn scan(root: &Path) -> anyhow::Result<Self> {
        Ok(Self {
            project_path: root.into(),
            scenes: paths::discover(root)?
                .into_iter()
                .map(|(id, path)| (id, root.join(path)))
                .collect(),
            documents: Documents::scan(root)?,
        })
    }
}
impl Documents {
    pub fn scan(root: &Path) -> anyhow::Result<Self> {
        let sprites = assets::discover_sprite_metadata(&root.join("assets/sprites"))?;
        Ok(Self {
            dialogs: by_name(assets::discover_project_dialog_paths(root)?)?,
            object_sheets: by_name(sprites.object_sheet_paths)?,
            entities: by_name(assets::discover_project_entity_definition_paths(root)?)?,
            tilesets: by_name(assets::find_json_files(&root.join("assets/tilesets"))?)?,
            palettes: by_name(assets::find_json_files(&root.join("palettes"))?)?,
            tilemaps: by_name(assets::find_json_files(&root.join("assets/tilemaps"))?)?,
            sprite_atlases: by_name(sprites.sprite_atlas_paths)?,
            unknown_sprites: sprites.unknown_paths,
            ui_layouts: by_name(assets::discover_project_ui_paths(root)?)?,
        })
    }
}
mod flag_refs;
pub mod live;
pub mod script;
pub mod timing;

pub fn fingerprint(value: &impl serde::Serialize) -> serde_json::Result<String> {
    let mut hash = blake3::Hasher::new();
    serde_json::to_writer(&mut hash, value)?;
    Ok(hash.finalize().to_hex().to_string())
}
