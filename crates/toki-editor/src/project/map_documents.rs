//! Map editing reads the same revisions that must still exist at publication.
use super::{
    assets::{TilemapAsset, TilesetAsset},
    files::{self, ProjectFileChange},
    save::asset_path,
    ProjectAssets,
};
use anyhow::{ensure, Context, Result};
use std::path::{Path, PathBuf};
use toki_core::{
    assets::{atlas::AtlasMeta, tilemap::TileMap, tileset::TileSetMeta},
    project_assets::resolve_tilemap_tileset_path,
};

pub(crate) struct LoadedMap {
    pub path: PathBuf,
    pub tilemap: TileMap,
    pub tileset: Option<TileSetMeta>,
}

fn validate_map(tilemap: &TileMap) -> Result<()> {
    tilemap
        .size
        .x
        .checked_mul(tilemap.size.y)
        .context("Map dimensions overflow")?;
    tilemap.validate().context("Invalid map layers")
}

impl ProjectAssets {
    pub(crate) fn load_map_for_editing(&mut self, name: &str) -> Result<LoadedMap> {
        let map = asset_path("assets/tilemaps", name)?;
        let path = self.project_path.join(&map);
        let source = files::read(&self.project_path, &map)?
            .with_context(|| format!("Missing map {}", path.display()))?;
        let tilemap = serde_json::from_str(&source)?;
        validate_map(&tilemap)?;
        let mut tileset = None;
        if let Some(target) = resolve_tilemap_tileset_path(&self.project_path, &path, &tilemap) {
            let relative = target.strip_prefix(&self.project_path)?;
            let data = files::read(&self.project_path, relative)?
                .with_context(|| format!("Missing tileset {}", target.display()))?;
            tileset = Some(
                serde_json::from_str(&data)
                    .with_context(|| format!("Malformed tileset {}", target.display()))?,
            );
            self.sources.insert(relative.to_owned(), data.into());
        }
        self.sources.insert(map, source.into());
        Ok(LoadedMap {
            path,
            tilemap,
            tileset,
        })
    }

    fn require_open_or_new(&self, path: &Path) -> Result<()> {
        ensure!(
            self.sources.contains_key(path)
                || !files::checked_path(&self.project_path, path)?.try_exists()?,
            "Open {} before editing it. A new map cannot replace this file.",
            path.display()
        );
        Ok(())
    }

    pub(super) fn save_map(&mut self, map: MapDocuments<'_>) -> Result<PathBuf> {
        let mut changes = Vec::new();
        let path = self.plan_map(&mut changes, &map)?;
        files::commit(&self.project_path, &changes)?;
        self.acknowledge(&changes);
        Ok(self.project_path.join(path))
    }

    pub(super) fn plan_map(
        &self,
        changes: &mut Vec<ProjectFileChange>,
        map: &MapDocuments<'_>,
    ) -> Result<PathBuf> {
        let path = asset_path("assets/tilemaps", map.name)?;
        self.require_open_or_new(&path)?;
        validate_map(map.tilemap)?;
        let mut tilemap = std::borrow::Cow::Borrowed(map.tilemap);
        if let Some(tileset) = map.tileset {
            if let Some(private) = self.plan_tileset(changes, &path, map, tileset)? {
                tilemap.to_mut().tileset = private;
            }
        }
        if let Some((path, atlas)) = map.atlas {
            self.plan_json(changes, path.to_owned(), atlas, None)?;
        }
        self.plan_json(changes, path.clone(), tilemap.as_ref(), None)?;
        Ok(path)
    }

    // Editing a map that points at a differently named set must never silently
    // change other rooms. Preserve a shared reference until the first real edit.
    fn plan_tileset(
        &self,
        changes: &mut Vec<ProjectFileChange>,
        path: &Path,
        map: &MapDocuments<'_>,
        tileset: &TileSetMeta,
    ) -> Result<Option<PathBuf>> {
        let own = asset_path("assets/tilesets", map.name)?;
        let target = resolve_tilemap_tileset_path(
            &self.project_path,
            &self.project_path.join(path),
            map.tilemap,
        )
        .unwrap_or_else(|| {
            self.project_path
                .join("assets/tilesets")
                .join(&map.tilemap.tileset)
        });
        if target == self.project_path.join(&own) {
            self.require_open_or_new(&own)?;
            self.plan_json(changes, own, tileset, None)?;
            return Ok(None);
        }
        let mut shared = Vec::new();
        self.plan_json(&mut shared, target, tileset, None)?;
        if shared.is_empty() {
            return Ok(None);
        }
        ensure!(
            files::read(&self.project_path, &own)?.is_none(),
            "Cannot create a private tileset. {} already exists.",
            own.display()
        );
        let name = own.strip_prefix("assets/tilesets")?.to_owned();
        self.plan_json(changes, own, tileset, None)?;
        Ok(Some(name))
    }

    pub(super) fn cache_map_asset(&mut self, relative: &Path) {
        let Some(id) = relative.file_stem().and_then(|name| name.to_str()) else {
            return;
        };
        let path = self.project_path.join(relative);
        if relative.starts_with("assets/tilemaps") {
            self.tilemaps.insert(id.into(), TilemapAsset { path });
        } else if relative.starts_with("assets/tilesets") {
            self.tilesets.insert(id.into(), TilesetAsset { path });
        }
    }
}

pub(crate) struct MapDocuments<'a> {
    pub name: &'a str,
    pub tilemap: &'a TileMap,
    pub tileset: Option<&'a TileSetMeta>,
    pub atlas: Option<(&'a Path, &'a AtlasMeta)>,
}

impl<'a> MapDocuments<'a> {
    pub fn new(name: &'a str, tilemap: &'a TileMap) -> Self {
        Self {
            name,
            tilemap,
            tileset: None,
            atlas: None,
        }
    }
}
