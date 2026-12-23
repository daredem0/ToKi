use super::*;

fn paint_pond(app: &mut EditorApp) {
    use crate::ui::{editor_context, editor_ui::MapEditorDraft};
    use toki_core::assets::tilemap::{TileLayer, TileMap};
    let map = editor_context::map_state_mut(&mut app.tabs.ui);
    map.draft = Some(MapEditorDraft {
        name: "pond".into(),
        tilemap: TileMap {
            size: glam::UVec2::splat(1),
            tile_size: glam::UVec2::splat(16),
            tileset: "pond.json".into(),
            layers: vec![TileLayer::new_empty("ground", 1)],
        },
    });
    map.dirty = true;
    map.save_requested = true;
    map.modified_tileset = Some(toki_core::assets::tileset::TileSetMeta {
        tile_size: glam::UVec2::splat(16),
        entries: Default::default(),
    });
}

#[test]
fn pending_map_save_cannot_be_retargeted_by_opening_a_project() {
    isolated(|| {
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        paint_pond(&mut app);
        app.open_project_at_path(b.path().to_owned());
        app.handle_save_map_editor_request();
        assert!(!b.path().join("assets/tilemaps/pond.json").exists());
        assert!(!b.path().join("assets/tilesets/pond.json").exists());
    });
}

#[test]
fn rejected_map_save_keeps_the_tileset_and_atlas_available_for_retry() {
    isolated(|| {
        use crate::ui::editor_context::{map_state, map_state_mut};
        let a = project("A");
        let mut app = opened(a.path());
        paint_pond(&mut app);
        let path = a.path().join("assets/tilemaps/pond.json");
        let tileset = a.path().join("assets/tilesets/pond.json");
        let atlas = a.path().join("assets/sprites/terrain.json");
        let state = map_state_mut(&mut app.tabs.ui);
        state.atlas_path = Some(atlas.clone());
        state.modified_atlas = Some(
            serde_json::from_str(r#"{"image":"terrain.png","tile_size":[16,16],"tiles":{}}"#)
                .unwrap(),
        );
        fs::create_dir_all(&path).unwrap();
        app.handle_save_map_editor_request();
        assert!(!tileset.exists(), "published the tileset without its map");
        assert!(!atlas.exists());
        assert!(map_state(&app.tabs.ui).dirty);
        assert!(map_state(&app.tabs.ui).modified_atlas.is_some());
        assert!(app.tabs.ui.project.error.is_some());
        fs::remove_dir(&path).unwrap();
        map_state_mut(&mut app.tabs.ui).save_requested = true;
        app.handle_save_map_editor_request();
        assert!(path.is_file() && tileset.is_file() && atlas.is_file());
        assert!(map_state(&app.tabs.ui).modified_atlas.is_none());
        assert!(!map_state(&app.tabs.ui).dirty);
    });
}

#[test]
fn switch_save_keeps_the_map_dirty_when_another_document_fails() {
    isolated(|| {
        use crate::ui::editor_context::map_state;
        let a = project("A");
        let b = project("B");
        let mut app = opened(a.path());
        paint_pond(&mut app);
        app.tabs.ui.scenes.push(Scene::new("occupied".into()));
        let obstacle = a.path().join("scenes/occupied.json");
        fs::create_dir(&obstacle).unwrap();
        app.open_project_at_path(b.path().to_owned());
        choose(&mut app, SwitchDecision::Save);
        let map_file = a.path().join("assets/tilemaps/pond.json");
        assert_eq!(app.core.config.project_path.as_deref(), Some(a.path()));
        assert!(!map_file.exists(), "committed the map before the scene");
        assert!(map_state(&app.tabs.ui).dirty);
        fs::remove_dir(&obstacle).unwrap();
        choose(&mut app, SwitchDecision::Save);
        assert_eq!(app.core.config.project_path.as_deref(), Some(b.path()));
        assert!(map_file.is_file() && obstacle.is_file());
        assert!(!b.path().join("assets/tilemaps/pond.json").exists());
    });
}

#[test]
fn invalid_map_layer_is_rejected_before_writing_the_tileset() {
    isolated(|| {
        use crate::ui::editor_context::{map_state, map_state_mut};
        let a = project("A");
        let mut app = opened(a.path());
        paint_pond(&mut app);
        let state = map_state_mut(&mut app.tabs.ui);
        state.draft.as_mut().unwrap().tilemap.layers.clear();
        app.handle_save_map_editor_request();
        assert!(!a.path().join("assets/tilesets/pond.json").exists());
        assert!(!a.path().join("assets/tilemaps/pond.json").exists());
        assert!(map_state(&app.tabs.ui).dirty);
    });
}

#[test]
fn saving_a_map_does_not_replace_another_maps_shared_tileset() {
    isolated(|| {
        use crate::ui::editor_context::map_state_mut;
        use toki_core::assets::{tilemap::TileMap, tileset::TileSetMeta};
        let a = project("A");
        let shared = a.path().join("assets/tilesets/lake.json");
        fs::create_dir_all(shared.parent().unwrap()).unwrap();
        let data = r#"{"tile_size":[16,16],"entries":{}}"#;
        fs::write(&shared, data).unwrap();
        let mut app = opened(a.path());
        paint_pond(&mut app);
        let state = map_state_mut(&mut app.tabs.ui);
        state.draft.as_mut().unwrap().tilemap.tileset = "lake.json".into();
        state.modified_tileset.as_mut().unwrap().tile_size = glam::UVec2::splat(32);
        app.handle_save_map_editor_request();
        assert_eq!(fs::read_to_string(&shared).unwrap(), data);
        let map = TileMap::load_from_file(a.path().join("assets/tilemaps/pond.json")).unwrap();
        let set = TileSetMeta::load_from_file(a.path().join("assets/tilesets").join(map.tileset))
            .unwrap();
        assert_eq!(set.tile_size, glam::UVec2::splat(32));
    });
}

fn load_pond(path: &Path) -> EditorApp {
    use crate::{scene::SceneViewport, ui::editor_context::map_state_mut};
    // This viewport uses the default tile and character data before loading the room.
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    fs::create_dir_all("assets/maps").unwrap();
    for file in [
        "terrain.json",
        "creatures.json",
        "maps/new_town_map_64x64_crossings.json",
    ] {
        fs::copy(assets.join(file), Path::new("assets").join(file)).unwrap();
    }
    let mut app = opened(path);
    app.viewport_manager.map_editor =
        Some(SceneViewport::with_game_state_responsive(toki_core::GameState::new_empty()).unwrap());
    map_state_mut(&mut app.tabs.ui).map_load_requested = Some("pond".into());
    app.handle_map_editor_map_requests();
    assert!(map_state_mut(&mut app.tabs.ui).draft.is_some());
    app
}

#[test]
fn loaded_map_and_tileset_reject_a_late_disk_edit_and_retry_together() {
    isolated(|| {
        use crate::ui::editor_context::map_state_mut;
        let a = project("A");
        let mut writer = opened(a.path());
        paint_pond(&mut writer);
        writer.save_working_project().unwrap();
        for folder in ["tilemaps", "tilesets"] {
            let mut app = load_pond(a.path());
            let state = map_state_mut(&mut app.tabs.ui);
            state.dirty = true;
            let mut updated = state.draft.as_ref().unwrap().tilemap.clone();
            updated.layers[0].name.push('!');
            state.pending_tilemap_sync = Some(updated);
            state.modified_tileset.as_mut().unwrap().tile_size.x += 1;
            let file = a.path().join(format!("assets/{folder}/pond.json"));
            let previous = fs::read_to_string(&file).unwrap();
            fs::write(&file, format!("{previous}\n")).unwrap();
            let before = crate::test_support::files_in(a.path());
            let result = app.save_working_project();
            assert!(result.is_err(), "lost external edit in {folder}");
            assert!(before == crate::test_support::files_in(a.path()));
            assert!(map_state_mut(&mut app.tabs.ui).dirty);
            fs::write(file, previous).unwrap();
            app.save_working_project().unwrap();
            assert!(!map_state_mut(&mut app.tabs.ui).dirty);
        }
    });
}

#[test]
fn a_new_map_must_not_replace_an_existing_map_or_tileset() {
    isolated(|| {
        let a = project("A");
        let mut writer = opened(a.path());
        paint_pond(&mut writer);
        writer.save_working_project().unwrap();
        let mut app = opened(a.path());
        paint_pond(&mut app);
        let state = crate::ui::editor_context::map_state_mut(&mut app.tabs.ui);
        state.draft.as_mut().unwrap().tilemap.layers[0].name = "replacement".into();
        let before = crate::test_support::files_in(a.path());
        assert!(app.save_working_project().is_err());
        assert!(before == crate::test_support::files_in(a.path()));
    });
}

#[test]
fn failed_map_open_preserves_the_previous_view_and_selection() {
    isolated(|| {
        use crate::ui::editor_context::map_state_mut;
        let a = project("A");
        let mut writer = opened(a.path());
        paint_pond(&mut writer);
        writer.save_working_project().unwrap();
        let mut app = load_pond(a.path());
        let state = map_state_mut(&mut app.tabs.ui);
        state.active_map = Some("damaged".into());
        state.map_load_requested = state.active_map.clone();
        fs::write(a.path().join("assets/tilemaps/damaged.json"), "{").unwrap();
        app.handle_map_editor_map_requests();
        let state = map_state_mut(&mut app.tabs.ui);
        assert_eq!(state.active_map.as_deref(), Some("pond"));
        assert_eq!(state.draft.as_ref().unwrap().name, "pond");
        assert!(app
            .viewport_manager
            .map_editor
            .as_ref()
            .unwrap()
            .tilemap()
            .is_some());
        assert!(app
            .tabs
            .ui
            .project
            .error
            .as_ref()
            .unwrap()
            .contains("damaged"));
        app.handle_reload_project_assets_request();
        map_state_mut(&mut app.tabs.ui).dirty = true;
        app.save_working_project().unwrap();
    });
}

#[test]
fn a_new_map_must_not_replace_an_unrelated_tileset() {
    isolated(|| {
        let a = project("A");
        fs::create_dir_all(a.path().join("assets/tilesets")).unwrap();
        fs::write(
            a.path().join("assets/tilesets/pond.json"),
            r#"{"tile_size":[16,16],"entries":{}}"#,
        )
        .unwrap();
        let mut app = opened(a.path());
        paint_pond(&mut app);
        let before = crate::test_support::files_in(a.path());
        assert!(app.save_working_project().is_err());
        assert!(before == crate::test_support::files_in(a.path()));
    });
}

#[test]
fn restored_autotile_and_filled_layer_round_trip_through_project_save() {
    isolated(|| {
        use crate::ui::{
            editor_context::{map_state, map_state_mut},
            editor_ui as editor,
            interactions::MapPaintInteraction as Paint,
        };
        use toki_core::assets::tileset::{TileSetEntry, TileSetEntryKind};
        let a = project("A");
        let mut writer = opened(a.path());
        paint_pond(&mut writer);
        let id = "AutoGrass/autotile/terrain";
        let state = map_state_mut(&mut writer.tabs.ui);
        state.modified_tileset.as_mut().unwrap().entries.insert(
            id.to_owned(),
            TileSetEntry {
                atlas_name: "AutoGrass.json".into(),
                kind: TileSetEntryKind::AutoTileGroup,
                source_name: "terrain".into(),
                display_name: Some("Grassy".into()),
            },
        );
        writer.save_working_project().unwrap();
        let mut app = load_pond(a.path());
        let ui = &mut app.tabs.ui;
        ui.set_active_tab(editor::CenterPanelTab::MapEditor);
        let live = app
            .viewport_manager
            .map_editor
            .as_mut()
            .unwrap()
            .tilemap_mut()
            .unwrap();
        editor::begin_map_editor_edit(ui, live);
        assert!(Paint::fill_all(live, 0, id));
        assert!(Paint::stamp_collision_override(
            live,
            0,
            glam::UVec2::ZERO,
            true
        ));
        assert!(editor::finish_map_editor_edit(ui, live));
        editor::add_layer_to_map(ui, "sky");
        assert!(editor::remove_auto_tile_from_map_tileset(
            ui,
            a.path(),
            id,
            true
        ));
        assert!(ui.undo());
        app.save_working_project().unwrap();
        let reopened = load_pond(a.path());
        let state = map_state(&reopened.tabs.ui);
        let map = &state.draft.as_ref().unwrap().tilemap;
        assert_eq!(map.layers[0].tiles, [id]);
        assert_eq!(map.layers[0].collision_overrides.get(&0), Some(&true));
        assert_eq!(map.layers[1].name, "sky");
        assert_eq!(
            state.modified_tileset.as_ref().unwrap().entries[id]
                .display_name
                .as_deref(),
            Some("Grassy")
        );
    });
}
