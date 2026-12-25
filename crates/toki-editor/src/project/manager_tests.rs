use super::ProjectManager;
use crate::project::ProjectTemplateKind;
use crate::rule_graph::RuleGraph;
use crate::ui::interactions::MapPaintInteraction;
use jsonschema::JSONSchema;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use toki_core::assets::atlas::{AtlasMeta, TileInfo, TileProperties};
use toki_core::assets::tilemap::{TileLayer, TileMap};
use toki_core::assets::tileset::{TileSetAtlasSource, TileSetMeta, TileSetResolver};
use toki_core::collision::{can_place_collision_box_at_position, CollisionBox};
use toki_core::game::{
    AudioChannel, AudioEvent, GameSimulation, InputSystem, RuleSystem, SceneSystem,
};
use toki_core::rules::{Rule, RuleAction, RuleCondition, RuleSet, RuleSoundChannel, RuleTrigger};
use toki_core::{GameState, InputKey, Scene};

const FULL_SURFACE_FIXTURE: &str =
    include_str!("../../tests/fixtures/scene_rules_full_surface.json");
const ON_PLAYER_MOVE_RUNTIME_FIXTURE: &str =
    include_str!("../../tests/fixtures/scene_rules_on_player_move_runtime.json");

#[test]
fn create_top_down_starter_project_populates_template_content() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let parent = temp_dir.path().to_path_buf();

    let mut manager = ProjectManager::new();
    manager
        .create_new_project_with_template(
            "starter_project".to_string(),
            parent.clone(),
            ProjectTemplateKind::TopDownStarter,
        )
        .expect("top-down starter project should be created");

    let project_path = parent.join("starter_project");
    assert!(project_path.join("entities/player.json").exists());
    assert!(project_path.join("entities/villager.json").exists());
    assert!(project_path.join("palettes").exists());
    assert!(project_path.join("assets/sprites/terrain.png").exists());
    assert!(project_path.join("assets/sprites/creatures.png").exists());
    assert!(project_path
        .join("assets/tilemaps/starter_overworld.json")
        .exists());

    let loaded_scenes = manager.load_scenes().expect("starter scenes should load");
    assert_eq!(loaded_scenes.len(), 1);
    let scene = &loaded_scenes[0];
    assert_eq!(scene.name, "main");
    assert_eq!(scene.maps, vec!["starter_overworld".to_string()]);
    assert_eq!(scene.entities().len(), 2);

    let terrain_atlas = toki_core::assets::atlas::AtlasMeta::load_from_file(
        project_path.join("assets/sprites/terrain.json"),
    )
    .expect("starter terrain atlas should load");
    let creature_atlas = toki_core::assets::atlas::AtlasMeta::load_from_file(
        project_path.join("assets/sprites/creatures.json"),
    )
    .expect("starter creature atlas should load");
    let tilemap = toki_core::assets::tilemap::TileMap::load_from_file(
        project_path.join("assets/tilemaps/starter_overworld.json"),
    )
    .expect("starter tilemap should load");
    tilemap.validate().expect("starter tilemap should validate");
    assert_eq!(terrain_atlas.tile_size, glam::UVec2::new(8, 8));
    assert_eq!(creature_atlas.tile_size, glam::UVec2::new(16, 16));
    assert_eq!(tilemap.size, glam::UVec2::new(20, 18));
}

#[test]
fn top_down_starter_player_is_loaded_as_runtime_player_and_can_move() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let parent = temp_dir.path().to_path_buf();

    let mut manager = ProjectManager::new();
    manager
        .create_new_project_with_template(
            "starter_project".to_string(),
            parent.clone(),
            ProjectTemplateKind::TopDownStarter,
        )
        .expect("top-down starter project should be created");

    let project_path = parent.join("starter_project");
    let mut loaded_scenes = manager.load_scenes().expect("starter scenes should load");
    let scene = loaded_scenes.pop().expect("starter scene should exist");

    let tilemap = toki_core::assets::tilemap::TileMap::load_from_file(
        project_path.join("assets/tilemaps/starter_overworld.json"),
    )
    .expect("starter tilemap should load");
    let atlas = toki_core::assets::atlas::AtlasMeta::load_from_file(
        project_path.join("assets/sprites/terrain.json"),
    )
    .expect("starter atlas should load");
    let (tileset, atlas_sources) = tileset_from_atlas("terrain", &atlas);
    let resolver = TileSetResolver::new(&tileset, &atlas_sources);

    let mut game_state = GameState::new_empty();
    let scene_name = scene.name.clone();
    SceneSystem::add_scene(&mut game_state, scene);
    SceneSystem::load(&mut game_state, &scene_name)
        .expect("starter scene should load into runtime game state");

    let player_id = game_state
        .world()
        .player_id()
        .expect("starter scene should provide a player entity");
    let initial_position = game_state
        .world()
        .entity_manager()
        .get_entity(player_id)
        .expect("player should exist")
        .position;

    InputSystem::handle_key_press(game_state.runtime_mut(), InputKey::Left);
    let _ = GameSimulation::tick_fixed(
        &mut game_state,
        glam::UVec2::new(160, 144),
        &tilemap,
        &resolver,
    );
    InputSystem::handle_key_release(game_state.runtime_mut(), InputKey::Left);

    let moved_position = game_state
        .world()
        .entity_manager()
        .get_entity(player_id)
        .expect("player should still exist")
        .position;
    assert!(
        moved_position.x < initial_position.x,
        "starter player should be able to move left after scene load"
    );
}

#[test]
fn scene_json_roundtrip_through_editor_persists_rules_and_executes_in_runtime() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let parent = temp_dir.path().to_path_buf();

    let mut creator = ProjectManager::new();
    creator
        .create_new_project("e2e_project".to_string(), parent.clone())
        .expect("project should be created");
    let project_path = parent.join("e2e_project");

    let mut authored_scene = Scene::new("main".to_string());
    authored_scene.description = Some("integration test scene".to_string());
    authored_scene.maps = vec!["main_map".to_string()];
    authored_scene.rules = RuleSet {
        rules: vec![Rule {
            id: "rule_1".to_string(),
            enabled: true,
            priority: 5,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnStart,
            conditions: vec![RuleCondition::Always],
            actions: vec![
                RuleAction::PlayMusic {
                    track_id: "lavandia".to_string(),
                },
                RuleAction::PlaySound {
                    channel: RuleSoundChannel::Movement,
                    sound_id: "sfx_slime_bounce".to_string(),
                },
            ],
        }],
    };

    let scene_path = project_path.join("scenes").join("main.json");
    let authored_json = serde_json::to_string_pretty(&authored_scene)
        .expect("scene json serialization should succeed");
    fs::write(&scene_path, authored_json).expect("scene json should be written");

    let mut manager = ProjectManager::new();
    manager
        .open_project(project_path.clone())
        .expect("project should open");
    let mut loaded_scenes = manager.load_scenes().expect("scenes should load");
    assert_eq!(loaded_scenes.len(), 1);

    let scene = loaded_scenes
        .iter_mut()
        .find(|scene| scene.name == "main")
        .expect("main scene should be present");
    scene.description = Some("saved through editor project manager".to_string());

    manager
        .save_current_project(crate::project::save::WorkingDocuments {
            scenes: &loaded_scenes,
            ..Default::default()
        })
        .expect("scene save should succeed");

    let saved_scene_json =
        fs::read_to_string(&scene_path).expect("saved scene json should be readable");
    let saved_scene: Scene =
        serde_json::from_str(&saved_scene_json).expect("saved scene json should parse");
    assert_eq!(
        saved_scene.description.as_deref(),
        Some("saved through editor project manager")
    );
    assert_eq!(saved_scene.rules, authored_scene.rules);

    let mut game_state = GameState::new_empty();
    SceneSystem::add_scene(&mut game_state, saved_scene.clone());
    SceneSystem::load(&mut game_state, &saved_scene.name)
        .expect("saved scene should load in runtime");

    let atlas = test_atlas();
    let (tileset, atlas_sources) = tileset_from_atlas("atlas", &atlas);
    let resolver = TileSetResolver::new(&tileset, &atlas_sources);
    let tilemap = test_tilemap();

    let first_update = GameSimulation::tick_fixed(
        &mut game_state,
        glam::UVec2::new(16, 16),
        &tilemap,
        &resolver,
    );
    assert!(first_update.events.iter().any(|event| {
        matches!(
            event,
            AudioEvent::BackgroundMusic(track_id) if track_id == "lavandia"
        )
    }));
    assert!(first_update.events.iter().any(|event| {
        matches!(
            event,
            AudioEvent::PlaySound {
                channel: AudioChannel::Movement,
                sound_id,
                ..
            } if sound_id == "sfx_slime_bounce"
        )
    }));

    let second_update = GameSimulation::tick_fixed(
        &mut game_state,
        glam::UVec2::new(16, 16),
        &tilemap,
        &resolver,
    );
    assert!(!second_update.events.iter().any(|event| {
        matches!(event, AudioEvent::BackgroundMusic(track_id) if track_id == "lavandia")
    }));
}

#[test]
fn regression_fixtures_validate_schema_and_roundtrip_across_core_and_editor_graph() {
    let scene_schema = compile_scene_schema();

    for (fixture_name, fixture_source) in [
        ("scene_rules_full_surface.json", FULL_SURFACE_FIXTURE),
        (
            "scene_rules_on_player_move_runtime.json",
            ON_PLAYER_MOVE_RUNTIME_FIXTURE,
        ),
    ] {
        let fixture_value: Value = serde_json::from_str(fixture_source)
            .unwrap_or_else(|error| panic!("Fixture '{}' should parse: {}", fixture_name, error));
        assert_valid_scene_schema(&scene_schema, &fixture_value, fixture_name);

        let scene: Scene = serde_json::from_str(fixture_source).unwrap_or_else(|error| {
            panic!(
                "Fixture '{}' should deserialize into toki-core Scene: {}",
                fixture_name, error
            )
        });

        let graph = RuleGraph::from_rule_set(&scene.rules);
        let roundtrip_rules = graph.to_rule_set().unwrap_or_else(|error| {
            panic!(
                "Fixture '{}' should roundtrip through editor RuleGraph: {:?}",
                fixture_name, error
            )
        });
        assert_eq!(
            roundtrip_rules, scene.rules,
            "Fixture '{}' rules should survive RuleGraph conversion unchanged",
            fixture_name
        );

        let reserialized_scene =
            serde_json::to_value(&scene).expect("scene should serialize back to JSON");
        assert_valid_scene_schema(&scene_schema, &reserialized_scene, fixture_name);
    }
}

#[test]
fn full_surface_fixture_covers_all_rule_trigger_and_action_variants() {
    let scene: Scene = serde_json::from_str(FULL_SURFACE_FIXTURE)
        .expect("full-surface fixture should deserialize into Scene");

    let mut seen_triggers = HashSet::new();
    let mut seen_actions = HashSet::new();

    for rule in &scene.rules.rules {
        seen_triggers.insert(trigger_kind_label(&rule.trigger));
        for action in &rule.actions {
            seen_actions.insert(action_kind_label(action));
        }
    }

    assert_eq!(
        seen_triggers,
        HashSet::from([
            "OnStart",
            "OnUpdate",
            "OnPlayerMove",
            "OnKey",
            "OnCollision",
            "OnDamaged",
            "OnDeath",
            "OnTrigger",
        ]),
        "Fixture should cover every supported trigger variant"
    );
    assert_eq!(
        seen_actions,
        HashSet::from([
            "PlaySound",
            "PlayMusic",
            "PlayAnimation",
            "SetVelocity",
            "Spawn",
            "DestroySelf",
            "SwitchScene",
        ]),
        "Fixture should cover every supported action variant"
    );
}

#[test]
fn on_player_move_fixture_executes_in_runtime_and_emits_expected_audio_event() {
    let scene: Scene = serde_json::from_str(ON_PLAYER_MOVE_RUNTIME_FIXTURE)
        .expect("on-player-move fixture should deserialize into Scene");

    let mut game_state = GameState::new_empty();
    SceneSystem::spawn_player_at(&mut game_state, glam::IVec2::new(0, 0));
    RuleSystem::set_rules(&mut game_state, scene.rules.clone());
    InputSystem::handle_key_press(game_state.runtime_mut(), InputKey::Right);

    let atlas = test_atlas();
    let (tileset, atlas_sources) = tileset_from_atlas("atlas", &atlas);
    let resolver = TileSetResolver::new(&tileset, &atlas_sources);
    let update = GameSimulation::tick_fixed(
        &mut game_state,
        glam::UVec2::new(128, 128),
        &movement_test_tilemap(),
        &resolver,
    );
    assert!(
        update.player_moved,
        "player should move to trigger OnPlayerMove"
    );
    assert!(update.events.iter().any(|event| {
        matches!(
            event,
            AudioEvent::PlaySound {
                channel: AudioChannel::Movement,
                sound_id,
                ..
            } if sound_id == "sfx_move_tick"
        )
    }));
}

fn compile_scene_schema() -> JSONSchema {
    let scene_schema_json: Value =
        serde_json::from_str(toki_schemas::SCENE_SCHEMA).expect("schema should parse");
    JSONSchema::compile(&scene_schema_json).expect("scene schema should compile")
}

fn assert_valid_scene_schema(schema: &JSONSchema, scene_json: &Value, fixture_name: &str) {
    if let Err(errors) = schema.validate(scene_json) {
        let details = errors.map(|error| error.to_string()).collect::<Vec<_>>();
        panic!(
            "Fixture '{}' failed scene schema validation: {}",
            fixture_name,
            details.join(" | ")
        );
    }
}

fn trigger_kind_label(trigger: &RuleTrigger) -> &'static str {
    match trigger {
        RuleTrigger::OnStart => "OnStart",
        RuleTrigger::OnUpdate => "OnUpdate",
        RuleTrigger::OnPlayerMove => "OnPlayerMove",
        RuleTrigger::OnKey { .. } => "OnKey",
        RuleTrigger::OnCollision { .. } => "OnCollision",
        RuleTrigger::OnDamaged { .. } => "OnDamaged",
        RuleTrigger::OnDeath { .. } => "OnDeath",
        RuleTrigger::OnTrigger => "OnTrigger",
        RuleTrigger::OnInteract { .. } => "OnInteract",
        RuleTrigger::OnDialogComplete { .. } => "OnDialogComplete",
        RuleTrigger::OnTileEnter { .. } => "OnTileEnter",
        RuleTrigger::OnTileExit { .. } => "OnTileExit",
    }
}

fn action_kind_label(action: &RuleAction) -> &'static str {
    match action {
        RuleAction::CancelCueGroup { .. } => "CancelCueGroup",
        RuleAction::PlayCue(_) => "PlayCue",
        RuleAction::PlaySound { .. } => "PlaySound",
        RuleAction::Atmosphere(_) => "Atmosphere",
        RuleAction::Lighting { .. } => "Lighting",
        RuleAction::PlayMusic { .. } => "PlayMusic",
        RuleAction::PlayAnimation { .. } => "PlayAnimation",
        RuleAction::SetVelocity { .. } => "SetVelocity",
        RuleAction::Spawn { .. } => "Spawn",
        RuleAction::DestroySelf { .. } => "DestroySelf",
        RuleAction::SwitchScene { .. } => "SwitchScene",
        RuleAction::StartDialog { .. } => "StartDialog",
        RuleAction::DamageEntity { .. } => "DamageEntity",
        RuleAction::HealEntity { .. } => "HealEntity",
        RuleAction::AddInventoryItem { .. } => "AddInventoryItem",
        RuleAction::RemoveInventoryItem { .. } => "RemoveInventoryItem",
        RuleAction::SetEntityActive { .. } => "SetEntityActive",
        RuleAction::TeleportEntity { .. } => "TeleportEntity",
        RuleAction::SetFlag { .. } => "SetFlag",
        RuleAction::IncrementFlag { .. } => "IncrementFlag",
        RuleAction::ClearFlag { .. } => "ClearFlag",
        RuleAction::SaveGame { .. } => "SaveGame",
        RuleAction::LoadGame { .. } => "LoadGame",
        RuleAction::ShowUi { .. } => "ShowUi",
        RuleAction::HideUi { .. } => "HideUi",
        RuleAction::UpdateUiBinding { .. } => "UpdateUiBinding",
    }
}

fn movement_test_tilemap() -> TileMap {
    TileMap {
        size: glam::UVec2::new(8, 8),
        tile_size: glam::UVec2::new(16, 16),
        tileset: PathBuf::from("atlas.json"),
        layers: vec![TileLayer::new(
            "ground",
            vec!["atlas/tile/floor".to_string(); 64],
        )],
    }
}

fn test_tilemap() -> TileMap {
    TileMap {
        size: glam::UVec2::new(1, 1),
        tile_size: glam::UVec2::new(16, 16),
        tileset: PathBuf::from("atlas.json"),
        layers: vec![TileLayer::new(
            "ground",
            vec!["atlas/tile/floor".to_string()],
        )],
    }
}

#[test]
fn save_tilemap_asset_writes_map_and_rescans_assets() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let parent = temp_dir.path().to_path_buf();

    let mut manager = ProjectManager::new();
    manager
        .create_new_project("test_project".to_string(), parent.clone())
        .expect("project should be created");

    let tilemap = TileMap {
        size: glam::UVec2::new(4, 3),
        tile_size: glam::UVec2::new(8, 8),
        tileset: PathBuf::from("terrain.json"),
        layers: vec![TileLayer::new(
            "ground",
            vec!["terrain/tile/grass".to_string(); 12],
        )],
    };

    let saved_path = manager
        .save_tilemap_asset(
            manager.current_project.as_ref().map(|p| p.session),
            crate::project::save::MapDocuments::new("draft_map", &tilemap),
        )
        .expect("tilemap should save");

    assert_eq!(
        saved_path,
        parent
            .join("test_project")
            .join("assets")
            .join("tilemaps")
            .join("draft_map.json")
    );
    assert!(saved_path.exists());

    let loaded = TileMap::load_from_file(&saved_path).expect("saved tilemap should load");
    assert_eq!(loaded, tilemap);

    let project_assets = manager
        .get_project_assets()
        .expect("project assets should be available");
    assert!(project_assets.tilemaps.contains_key("draft_map"));
}

#[test]
fn save_tilemap_asset_persists_painted_brush_and_fill_changes() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let parent = temp_dir.path().to_path_buf();

    let mut manager = ProjectManager::new();
    manager
        .create_new_project("test_project".to_string(), parent.clone())
        .expect("project should be created");

    let mut tilemap = TileMap {
        size: glam::UVec2::new(3, 3),
        tile_size: glam::UVec2::new(8, 8),
        tileset: PathBuf::from("terrain.json"),
        layers: vec![TileLayer::new(
            "ground",
            vec!["terrain/tile/grass".to_string(); 9],
        )],
    };

    assert!(MapPaintInteraction::paint_brush(
        &mut tilemap,
        0,
        glam::UVec2::new(1, 1),
        "terrain/tile/water",
        1,
    ));
    assert!(MapPaintInteraction::fill_all(
        &mut tilemap,
        0,
        "terrain/tile/stone",
    ));
    assert!(MapPaintInteraction::paint_brush(
        &mut tilemap,
        0,
        glam::UVec2::new(0, 0),
        "terrain/tile/water",
        2,
    ));

    let saved_path = manager
        .save_tilemap_asset(
            manager.current_project.as_ref().map(|p| p.session),
            crate::project::save::MapDocuments::new("painted_map", &tilemap),
        )
        .expect("painted tilemap should save");

    let reloaded = TileMap::load_from_file(&saved_path).expect("saved tilemap should reload");
    assert_eq!(reloaded, tilemap);
    assert_eq!(reloaded.tiles()[0], "terrain/tile/water");
    assert_eq!(reloaded.tiles()[1], "terrain/tile/water");
    assert_eq!(reloaded.tiles()[3], "terrain/tile/water");
    assert_eq!(reloaded.tiles()[4], "terrain/tile/water");
    assert_eq!(reloaded.tiles()[8], "terrain/tile/stone");
}

#[test]
fn painted_map_reloaded_from_disk_keeps_atlas_collision_and_trigger_metadata() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let parent = temp_dir.path().to_path_buf();

    let mut manager = ProjectManager::new();
    manager
        .create_new_project("test_project".to_string(), parent.clone())
        .expect("project should be created");

    let project_path = parent.join("test_project");
    fs::write(
            project_path.join("assets").join("sprites").join("terrain.json"),
            r#"{
                "image": "terrain.png",
                "tile_size": [16, 16],
                "tiles": {
                    "grass": { "position": [0, 0] },
                    "wall": { "position": [1, 0], "properties": { "solid": true, "trigger": false } },
                    "switch": { "position": [2, 0], "properties": { "solid": false, "trigger": true } }
                }
            }"#,
        )
        .expect("terrain atlas should be written");

    let mut tilemap = TileMap {
        size: glam::UVec2::new(3, 1),
        tile_size: glam::UVec2::new(16, 16),
        tileset: PathBuf::from("terrain.json"),
        layers: vec![TileLayer::new(
            "ground",
            vec![
                "terrain/tile/grass".to_string(),
                "terrain/tile/grass".to_string(),
                "terrain/tile/grass".to_string(),
            ],
        )],
    };

    assert!(MapPaintInteraction::paint_tile(
        &mut tilemap,
        0,
        glam::UVec2::new(1, 0),
        "terrain/tile/wall",
    ));
    assert!(MapPaintInteraction::paint_tile(
        &mut tilemap,
        0,
        glam::UVec2::new(2, 0),
        "terrain/tile/switch",
    ));

    let saved_path = manager
        .save_tilemap_asset(
            manager.current_project.as_ref().map(|p| p.session),
            crate::project::save::MapDocuments::new("collision_map", &tilemap),
        )
        .expect("tilemap should save");

    let reloaded_map = TileMap::load_from_file(&saved_path).expect("saved tilemap should load");
    let reloaded_atlas = AtlasMeta::load_from_file(
        project_path
            .join("assets")
            .join("sprites")
            .join("terrain.json"),
    )
    .expect("terrain atlas should load");

    assert_eq!(reloaded_map.tiles()[1], "terrain/tile/wall");
    assert_eq!(reloaded_map.tiles()[2], "terrain/tile/switch");
    assert_eq!(
        reloaded_atlas.get_tile_properties("wall"),
        Some(&TileProperties {
            solid: true,
            trigger: false,
        })
    );
    assert_eq!(
        reloaded_atlas.get_tile_properties("switch"),
        Some(&TileProperties {
            solid: false,
            trigger: true,
        })
    );

    let collision_box = CollisionBox::solid_box(glam::UVec2::new(16, 16));
    let (tileset, atlas_sources) = tileset_from_atlas("terrain", &reloaded_atlas);
    let resolver = TileSetResolver::new(&tileset, &atlas_sources);
    assert!(!can_place_collision_box_at_position(
        Some(&collision_box),
        glam::IVec2::new(16, 0),
        &reloaded_map,
        &resolver,
    ));
    assert!(can_place_collision_box_at_position(
        Some(&collision_box),
        glam::IVec2::new(32, 0),
        &reloaded_map,
        &resolver,
    ));
    assert!(
        reloaded_atlas
            .get_tile_properties("switch")
            .expect("switch tile metadata should exist")
            .trigger
    );
}

fn test_atlas() -> AtlasMeta {
    let mut tiles = HashMap::new();
    tiles.insert(
        "floor".to_string(),
        TileInfo {
            position: glam::UVec2::ZERO,
            properties: TileProperties {
                solid: false,
                trigger: false,
            },
        },
    );

    AtlasMeta {
        image: PathBuf::from("terrain.png"),
        tile_size: glam::UVec2::new(16, 16),
        color_mode: toki_core::assets::atlas::ColorMode::TrueColor,
        palette: None,
        palette_size: None,
        tiles,
        auto_tile_groups: HashMap::new(),
        animated_tiles: HashMap::new(),
        imported_auto_tiles: Vec::new(),
    }
}

fn tileset_from_atlas(
    name: &str,
    atlas: &AtlasMeta,
) -> (TileSetMeta, HashMap<String, TileSetAtlasSource>) {
    let tileset = TileSetMeta::from_atlas(name, atlas);
    let atlas_sources = HashMap::from([(
        name.to_string(),
        TileSetAtlasSource {
            name: name.to_string(),
            path: PathBuf::from(format!("{name}.json")),
            meta: atlas.clone(),
        },
    )]);
    (tileset, atlas_sources)
}

#[test]
fn failed_asset_scan_keeps_the_entire_previous_project() {
    let dir = tempfile::tempdir().unwrap();
    let mut manager = ProjectManager::new();
    manager
        .create_new_project("A".into(), dir.path().to_owned())
        .unwrap();
    let previous = dir.path().join("A");
    manager.current_project.as_mut().unwrap().is_dirty = true;
    let broken = dir.path().join("B");
    fs::create_dir(&broken).unwrap();
    crate::project::Project::new("B".into(), broken.clone())
        .save_metadata()
        .unwrap();
    fs::write(broken.join("scenes"), "This must be a directory").unwrap();
    assert!(manager.open_project(broken).is_err());
    let owner = manager.current_project.as_ref().unwrap();
    assert_eq!(owner.path, previous);
    assert!(owner.is_dirty);
    assert_eq!(manager.get_project_assets().unwrap().project_path, previous);
    assert_eq!(manager.load_scenes().unwrap()[0].name, "main");
}

#[test]
fn invalid_scene_in_candidate_does_not_replace_a_usable_project() {
    let dir = tempfile::tempdir().unwrap();
    let mut manager = ProjectManager::new();
    manager
        .create_new_project("A".into(), dir.path().to_owned())
        .unwrap();
    let broken = dir.path().join("B");
    fs::create_dir_all(broken.join("scenes")).unwrap();
    crate::project::Project::new("B".into(), broken.clone())
        .save_metadata()
        .unwrap();
    fs::write(broken.join("scenes/bad.json"), "invalid json").unwrap();
    assert!(manager.open_project(broken).is_err());
    assert_eq!(manager.current_project.as_ref().unwrap().name, "A");
    assert_eq!(manager.load_scenes().unwrap()[0].name, "main");
}

#[path = "validation_tests.rs"]
mod validation;

#[test]
fn lighting_save_reports_broken_references_before_publishing_and_allows_retry() {
    use crate::project::save::WorkingDocuments;
    use toki_core::lighting::{Light, LightCommand, SceneLighting, Timeline, Track};
    let temp = tempfile::tempdir().unwrap();
    let mut manager = ProjectManager::new();
    manager
        .create_new_project("test".into(), temp.path().into())
        .unwrap();
    let mut scene = Scene::new("harbor".into());
    let path = temp.path().join("test/scenes/harbor.json");
    scene.lighting = Some(SceneLighting {
        lights: vec![Light {
            id: "lamp".into(),
            attachment: Some(999),
            ..Default::default()
        }],
        ..Default::default()
    });
    let mut save = |scene: &Scene| {
        manager.save_current_project(WorkingDocuments {
            scenes: std::slice::from_ref(scene),
            ..Default::default()
        })
    };
    let reason = save(&scene)
        .expect_err("dangling lamp should fail")
        .to_string();
    assert!(
        reason.contains("harbor") && reason.contains("lamp") && reason.contains("999"),
        "{reason}"
    );
    assert!(!path.exists());
    scene.lighting.as_mut().unwrap().lights[0].attachment = None;
    scene.rules.rules.push(Rule {
        id: "strike".into(),
        enabled: true,
        priority: 0,
        once: false,
        log_enabled: false,
        trigger: RuleTrigger::OnStart,
        conditions: vec![],
        actions: vec![RuleAction::Lighting {
            target: None,
            position: [0; 2],
            command: LightCommand::PlayTimeline {
                timeline: "spark".into(),
                channel: "storm".into(),
                follow: false,
                stack: false,
            },
        }],
    });
    let reason = save(&scene)
        .expect_err("dangling timeline should fail")
        .to_string();
    assert!(
        reason.contains("harbor") && reason.contains("strike") && reason.contains("spark"),
        "{reason}"
    );
    assert!(!path.exists());
    scene.lighting.as_mut().unwrap().timelines.push(Timeline {
        id: "spark".into(),
        tracks: vec![Track::default()],
    });
    save(&scene).unwrap();
    let saved: Scene = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(saved.lighting, scene.lighting);
}

#[test]
fn atmosphere_undoable_settings_and_scene_actions_survive_save_reload() {
    use crate::project::save::WorkingDocuments;
    use toki_core::atmosphere::*;
    let temp = tempfile::tempdir().unwrap();
    let mut manager = ProjectManager::new();
    manager
        .create_new_project("test".into(), temp.path().into())
        .unwrap();
    let mut scene = Scene::new("Ashfall".into());
    let mut data = Atmosphere::default();
    data.embers.enabled = true;
    data.embers.sources.push(Region {
        position: [4, 8],
        size: [16, 0],
    });
    scene.atmosphere = Some(data);
    let path = temp.path().join("test/scenes/Ashfall.json");
    let mut save = |scene: &Scene| {
        manager.save_current_project(WorkingDocuments {
            scenes: std::slice::from_ref(scene),
            ..Default::default()
        })
    };
    assert!(save(&scene).is_err());
    assert!(!path.exists());
    scene.atmosphere.as_mut().unwrap().embers.sources[0].size[1] = 5;
    let action = RuleAction::Atmosphere(AtmosphereCommand::Gust {
        strength: 65,
        ticks: 0,
    });
    scene.rules.rules.push(Rule {
        id: "gust".into(),
        enabled: true,
        priority: 0,
        once: false,
        log_enabled: false,
        trigger: RuleTrigger::OnStart,
        conditions: vec![],
        actions: vec![action],
    });
    assert!(save(&scene).is_err());
    assert!(!path.exists());
    scene.rules.rules[0].actions[0] = RuleAction::Atmosphere(AtmosphereCommand::Gust {
        strength: 65,
        ticks: 84,
    });
    save(&scene).unwrap();
    let reloaded = toki_core::project_assets::load_scene_from_path(&path).unwrap();
    assert_eq!(scene.atmosphere, reloaded.atmosphere);
    assert_eq!(scene.rules, reloaded.rules);
}

#[test]
fn presentation_save_reload_checks_live_destination_and_keeps_shot_order() {
    use crate::project::save::WorkingDocuments;
    use toki_core::scene::{SceneAnchor, SceneAnchorKind};
    let temp = tempfile::tempdir().unwrap();
    let mut manager = ProjectManager::new();
    manager
        .create_new_project("test".into(), temp.path().into())
        .unwrap();
    let mut start = Scene::new("Film".into());
    start.presentation = Some(
        serde_json::from_value(serde_json::json!({
            "entry_menu":"pause_menu","duration_ticks":90,"skip_hold_ticks":24,"next_scene":"City","spawn_point_id":"arrival",
            "shots":[{"at_tick":0,"camera_origin":[32,0]},{"at_tick":45,"camera_origin":[0,144]}]
        }))
        .unwrap(),
    );
    let path = temp.path().join("test/scenes/Film.json");
    let mut save = |scenes: &[Scene]| {
        manager.save_current_project(WorkingDocuments {
            scenes,
            ..Default::default()
        })
    };
    let mut city = Scene::new("City".into());
    assert!(save(&[start.clone(), city.clone()]).is_err());
    assert!(!path.exists());
    city.add_anchor(SceneAnchor {
        id: "arrival".into(),
        kind: SceneAnchorKind::SpawnPoint,
        position: glam::IVec2::ZERO,
        facing: None,
    });
    save(&[start.clone(), city.clone()]).unwrap();
    let loaded = toki_core::project_assets::load_scene_from_path(&path).unwrap();
    assert_eq!(loaded.presentation, start.presentation);
    save(std::slice::from_ref(&start)).unwrap();
    city.anchors.clear();
    assert!(save(&[start, city]).is_err());
}
