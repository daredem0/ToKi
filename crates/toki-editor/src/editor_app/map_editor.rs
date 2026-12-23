use super::*;
use crate::project::save::MapDocuments;
use crate::ui::{editor_context, editor_ui, EditorUI};
use anyhow::Context;
use toki_core::assets::tileset::TileSetMeta;

impl EditorApp {
    pub(super) fn build_map_editor_draft(
        project_assets: &ProjectAssets,
        name: &str,
        width: u32,
        height: u32,
        tile_width: u32,
        tile_height: u32,
    ) -> Result<MapEditorDraft> {
        if name.trim().is_empty() {
            return Err(anyhow::anyhow!("Map name cannot be empty"));
        }
        if name.contains('/') || name.contains('\\') {
            return Err(anyhow::anyhow!("Map name cannot contain path separators"));
        }

        for folder in ["assets/tilemaps", "assets/tilesets"] {
            crate::project::save::check_destination(
                &project_assets.project_path,
                folder,
                None,
                name.trim(),
            )?;
        }
        if project_assets.sprite_atlases.is_empty() {
            return Err(anyhow::anyhow!("No sprite atlases available for new map"));
        }

        let tilemap = TileMap {
            size: glam::UVec2::new(width.max(1), height.max(1)),
            tile_size: glam::UVec2::new(tile_width.max(1), tile_height.max(1)),
            tileset: PathBuf::from(format!("{}.json", name.trim())),
            layers: vec![TileLayer::new_empty(
                "ground",
                width.max(1) as usize * height.max(1) as usize,
            )],
        };

        Ok(MapEditorDraft {
            name: name.trim().to_string(),
            tilemap,
        })
    }

    pub(super) fn build_map_editor_tileset_draft(
        project_assets: &ProjectAssets,
        map_name: &str,
    ) -> Result<TileSetMeta> {
        let mut atlas_names = project_assets
            .sprite_atlases
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        atlas_names.sort();

        let chosen_atlas_name = if project_assets.sprite_atlases.contains_key("terrain") {
            "terrain".to_string()
        } else {
            atlas_names
                .into_iter()
                .next()
                .ok_or_else(|| anyhow::anyhow!("No sprite atlases available for new map"))?
        };

        let atlas_asset = project_assets
            .sprite_atlases
            .get(&chosen_atlas_name)
            .ok_or_else(|| anyhow::anyhow!("Missing atlas asset '{}'", chosen_atlas_name))?;
        let atlas_meta = AtlasMeta::load_from_file(&atlas_asset.path)
            .map_err(|e| anyhow::anyhow!("Failed to load atlas '{}': {}", chosen_atlas_name, e))?;
        let atlas_file_name = atlas_asset
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| anyhow::anyhow!("Atlas path has no valid file name"))?;
        let mut tileset = TileSetMeta::from_atlas(atlas_file_name, &atlas_meta);
        for entry in tileset.entries.values_mut() {
            if entry.display_name.is_none() {
                entry.display_name = Some(format!("{map_name}: {}", entry.source_name));
            }
        }
        Ok(tileset)
    }

    pub(super) fn tilemap_to_save_for_map_editor_draft<'a>(
        draft: &'a MapEditorDraft,
        viewport_tilemap: Option<&'a TileMap>,
    ) -> &'a TileMap {
        viewport_tilemap.unwrap_or(&draft.tilemap)
    }

    pub(super) fn map_documents<'a>(
        ui: &'a EditorUI,
        live: Option<&'a TileMap>,
    ) -> Result<MapDocuments<'a>> {
        let state = editor_context::map_state(ui);
        let live = state.pending_tilemap_sync.as_ref().or(live);
        let (name, tilemap) = if let Some(draft) = &state.draft {
            (
                draft.name.as_str(),
                Self::tilemap_to_save_for_map_editor_draft(draft, live),
            )
        } else {
            (
                state.active_map.as_deref().context("Missing map name")?,
                live.context("Missing map contents")?,
            )
        };
        let mut docs = MapDocuments::new(name, tilemap);
        docs.tileset = state
            .pending_tileset_sync
            .as_ref()
            .or(state.modified_tileset.as_ref());
        if let Some(atlas) = &state.modified_atlas {
            let path = state
                .atlas_path
                .as_deref()
                .context("Missing path for the modified atlas")?;
            docs.atlas = Some((path, atlas));
        }
        Ok(docs)
    }

    pub(super) fn acknowledge_map(ui: &mut EditorUI) {
        let state = editor_context::map_state_mut(ui);
        state.modified_atlas = None;
        if let Some(draft) = &state.draft {
            let name = draft.name.clone();
            editor_ui::finalize_saved_map_editor_draft(ui, name);
        } else {
            editor_ui::finalize_saved_existing_map(ui);
        }
    }

    pub(super) fn handle_map_requests(&mut self) {
        // Handle Map Loading request
        if let Some(request) = crate::ui::editor_context::map_state_mut(&mut self.tabs.ui)
            .load_requested
            .take()
        {
            let scene_name = request.scene_name;
            let map_name = request.map_name;
            if let Some(config) = self.core.config.current_project_path() {
                let map_file = config
                    .join("assets")
                    .join("tilemaps")
                    .join(format!("{}.json", map_name));

                if let Some(viewport) = &mut self.viewport_manager.scene {
                    match viewport.load_tilemap(&map_file) {
                        Ok(()) => {
                            tracing::info!(
                                "Successfully loaded map '{}' from scene '{}' into viewport",
                                map_name,
                                scene_name
                            );
                            self.project_session
                                .loaded_scene_maps
                                .insert(scene_name.clone(), map_name.clone());
                            // Mark viewport as needing re-render
                            viewport.mark_dirty();
                        }
                        Err(e) => {
                            tracing::error!(
                                "Failed to load map '{}' from scene '{}': {}",
                                map_name,
                                scene_name,
                                e
                            );
                        }
                    }
                } else {
                    tracing::warn!(
                        "No scene viewport available for loading map '{}' from scene '{}'",
                        map_name,
                        scene_name
                    );
                }
            } else {
                tracing::warn!(
                    "No project loaded for map loading request: '{}' from scene '{}'",
                    map_name,
                    scene_name
                );
            }
        }
    }

    pub(super) fn handle_new_map_editor_requests(&mut self) {
        let Some(request) = crate::ui::editor_context::map_state_mut(&mut self.tabs.ui)
            .new_map_requested
            .take()
        else {
            return;
        };

        if !editor_ui::can_start_map(&mut self.tabs.ui) {
            return;
        }
        let Some(project_assets) = self.core.project_manager.get_project_assets() else {
            tracing::warn!(
                "No project assets available for new map request '{}'",
                request.name
            );
            return;
        };

        match Self::build_map_editor_draft(
            project_assets,
            &request.name,
            request.width,
            request.height,
            request.tile_width,
            request.tile_height,
        ) {
            Ok(draft) => {
                let tileset =
                    match Self::build_map_editor_tileset_draft(project_assets, &request.name) {
                        Ok(tileset) => tileset,
                        Err(error) => {
                            tracing::error!(
                                "Failed to create tileset draft for new map '{}': {}",
                                request.name,
                                error
                            );
                            return;
                        }
                    };
                let Some(viewport) = &mut self.viewport_manager.map_editor else {
                    tracing::warn!(
                        "No map editor viewport available for new map '{}'",
                        request.name
                    );
                    return;
                };

                if let Err(error) = viewport.set_tilemap(draft.tilemap.clone()) {
                    tracing::error!(
                        "Failed to load new map draft '{}' into map editor viewport: {}",
                        draft.name,
                        error
                    );
                    return;
                }

                crate::ui::editor_ui::set_map_editor_draft(&mut self.tabs.ui, draft);
                crate::ui::editor_context::map_state_mut(&mut self.tabs.ui).modified_tileset =
                    Some(tileset.clone());
                if let Some(project_path) = self.core.config.current_project_path().cloned() {
                    if let Err(error) =
                        viewport.set_tileset_for_current_tilemap(&project_path, tileset)
                    {
                        tracing::error!(
                            "Failed to seed new map editor draft tileset into viewport: {}",
                            error
                        );
                    }
                }
                viewport.mark_dirty();
            }
            Err(error) => {
                let message = format!("Could not create map '{}'. {error:#}", request.name);
                tracing::error!("{message}");
                self.tabs.ui.project.error = Some(message);
            }
        }
    }

    pub(super) fn handle_save_map_editor_request(&mut self) {
        let ui = &mut self.tabs.ui;
        if !std::mem::take(&mut editor_context::map_state_mut(ui).save_requested) {
            return;
        }
        let live = self
            .viewport_manager
            .map_editor
            .as_ref()
            .and_then(|view| view.tilemap());
        let result = Self::map_documents(ui, live).and_then(|docs| {
            self.core
                .project_manager
                .save_tilemap_asset(ui.project.session, docs)
        });
        match result {
            Ok(_) => Self::acknowledge_map(ui),
            Err(error) => {
                let message = format!("Map save stopped. {error:#}");
                tracing::error!("{message}");
                ui.project.error = Some(message);
            }
        }
    }

    pub(super) fn handle_map_editor_map_requests(&mut self) {
        let state = editor_context::map_state_mut(&mut self.tabs.ui);
        let Some(name) = state.map_load_requested.take() else {
            return;
        };
        if state.dirty {
            return;
        }
        if let Err(error) = self.open_map_for_editing(&name) {
            let state = editor_context::map_state_mut(&mut self.tabs.ui);
            state.active_map = state.draft.as_ref().map(|draft| draft.name.clone());
            let message = format!("Could not open map '{name}'. {error:#}");
            tracing::error!("{message}");
            self.tabs.ui.project.error = Some(message);
        }
    }

    fn open_map_for_editing(&mut self, name: &str) -> Result<()> {
        let viewport = self
            .viewport_manager
            .map_editor
            .as_mut()
            .context("No map editor viewport")?;
        let manager = &mut self.core.project_manager;
        manager.require_session(self.tabs.ui.project.session)?;
        let loaded = manager
            .get_project_assets_mut()
            .context("No project assets")?
            .load_map_for_editing(name)?;
        viewport.set_loaded_tilemap(loaded.tilemap.clone(), loaded.path)?;
        let ui = &mut self.tabs.ui;
        editor_ui::set_map_editor_draft(
            ui,
            MapEditorDraft {
                name: name.into(),
                tilemap: loaded.tilemap,
            },
        );
        let state = editor_context::map_state_mut(ui);
        state.modified_tileset = loaded.tileset;
        state.atlas_path = None;
        state.modified_atlas = None;
        editor_ui::clear_map_editor_dirty(ui);
        Ok(())
    }

    pub(super) fn handle_pending_map_editor_tilemap_sync(&mut self) {
        let Some(tilemap) =
            crate::ui::editor_ui::take_pending_map_editor_tilemap_sync(&mut self.tabs.ui)
        else {
            return;
        };

        let Some(viewport) = &mut self.viewport_manager.map_editor else {
            return;
        };

        match viewport.set_tilemap(tilemap) {
            Ok(()) => viewport.mark_dirty(),
            Err(error) => tracing::error!(
                "Failed to apply pending map editor undo/redo snapshot to viewport: {}",
                error
            ),
        }
    }

    pub(super) fn handle_pending_map_editor_tileset_sync(&mut self) {
        let Some(tileset) =
            crate::ui::editor_ui::take_pending_map_editor_tileset_sync(&mut self.tabs.ui)
        else {
            return;
        };

        let Some(project_path) = self.core.config.current_project_path().cloned() else {
            return;
        };
        let Some(viewport) = &mut self.viewport_manager.map_editor else {
            return;
        };

        if let Err(error) = viewport.set_tileset_for_current_tilemap(&project_path, tileset) {
            tracing::error!(
                "Failed to apply pending map editor tileset snapshot to viewport: {}",
                error
            );
        }
    }
}
