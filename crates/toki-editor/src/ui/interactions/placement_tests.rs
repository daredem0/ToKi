use super::PlacementInteraction;
use crate::ui::EditorUI;
use glam::{IVec2, UVec2, Vec2};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use toki_core::assets::atlas::{AtlasMeta, TileInfo, TileProperties};
use toki_core::assets::tilemap::{TileLayer, TileMap};
use toki_core::assets::tileset::{TileSetAtlasSource, TileSetMeta, TileSetResolver};
use toki_core::entity::{
    AnimationClipDef, AnimationsDef, AudioDef, CollisionDef, CombatComponent, ComponentsDef,
    EntityDefinition, EntityStats, PickupDef, RenderingDef, StaticObjectRenderDef,
};
use toki_core::scene::SceneAnchorKind;

fn sample_entity_definition(name: &str) -> EntityDefinition {
    EntityDefinition {
        name: name.to_string().into(),
        display_name: "Sample Entity".to_string(),
        description: "Entity used for placement tests".to_string(),
        rendering: RenderingDef {
            size: [16, 16],
            render_layer: 0,
            visible: true,
            has_shadow: true,
            has_drop_shadow: false,
            palette_override: None,
            static_object: None,
            grounding: Default::default(),
        },
        solid: true,
        active: true,
        components: ComponentsDef {
            combat: Some(CombatComponent {
                health: Some(10),
                stats: EntityStats::from_legacy_health(Some(10)),
            }),
            ..Default::default()
        },
        collision: CollisionDef {
            enabled: true,
            offset: [0, 0],
            size: [16, 16],
            trigger: false,
        },
        audio: AudioDef {
            cues: None,
            footstep_trigger_distance: 32.0,
            hearing_radius: 192,
            movement_sound_trigger: toki_core::entity::MovementSoundTrigger::Distance,
            movement_sound: "sfx_step".to_string(),
            collision_sound: Some("sfx_hit2".to_string()),
        },
        animations: AnimationsDef {
            atlas_name: "creatures".to_string(),
            clips: vec![AnimationClipDef {
                state: "idle".to_string(),
                frame_tiles: vec!["slime/idle_0".to_string()],
                frame_positions: None,
                frame_duration_ms: 120.0,
                frame_durations_ms: None,
                loop_mode: "loop".to_string(),
            }],
            default_state: "idle".to_string(),
        },
        category: "creature".to_string(),
        tags: vec!["placement".to_string()],
    }
}

fn sample_item_definition(name: &str) -> EntityDefinition {
    let mut definition = sample_entity_definition(name);
    definition.category = "item".to_string();
    definition.solid = false;
    definition.components.combat = None;
    definition.components.movement = None;
    definition.components.pickup = Some(PickupDef {
        item_id: "coin".to_string(),
        count: 2,
    });
    definition.collision.enabled = true;
    definition.collision.trigger = true;
    definition.rendering.static_object = Some(StaticObjectRenderDef {
        sheet: "items".to_string(),
        object_name: "coin".to_string(),
    });
    definition
}

fn unique_temp_project_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX_EPOCH")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "toki-placement-tests-{}-{}",
        std::process::id(),
        nanos
    ));
    fs::create_dir_all(dir.join("entities")).expect("failed to create temp entities directory");
    dir
}

fn write_entity_definition_file(project_dir: &Path, entity_def: &EntityDefinition) {
    let file_path = project_dir
        .join("entities")
        .join(format!("{}.json", entity_def.name));
    let json =
        serde_json::to_string_pretty(entity_def).expect("failed to serialize entity definition");
    fs::write(&file_path, json).expect("failed to write entity definition file");
}

fn placement_collision_assets() -> (TileMap, TileSetMeta, HashMap<String, TileSetAtlasSource>) {
    let mut tiles = HashMap::new();
    tiles.insert(
        "solid".to_string(),
        TileInfo {
            position: UVec2::new(0, 0),
            properties: TileProperties {
                solid: true,
                trigger: false,
            },
        },
    );
    tiles.insert(
        "floor".to_string(),
        TileInfo {
            position: UVec2::new(1, 0),
            properties: TileProperties {
                solid: false,
                trigger: false,
            },
        },
    );

    let atlas = AtlasMeta {
        image: PathBuf::from("test.png"),
        tile_size: UVec2::new(16, 16),
        color_mode: toki_core::assets::atlas::ColorMode::TrueColor,
        palette: None,
        palette_size: None,
        tiles,
        auto_tile_groups: HashMap::new(),
        animated_tiles: HashMap::new(),
        imported_auto_tiles: Vec::new(),
    };

    let tilemap = TileMap {
        size: UVec2::new(2, 2),
        tile_size: UVec2::new(16, 16),
        tileset: PathBuf::from("test_atlas.json"),
        // top-left is solid, others are floor
        layers: vec![TileLayer::new(
            "ground",
            vec![
                "test_atlas/tile/solid".to_string(),
                "test_atlas/tile/floor".to_string(),
                "test_atlas/tile/floor".to_string(),
                "test_atlas/tile/floor".to_string(),
            ],
        )],
    };

    let atlas_sources = HashMap::from([(
        "test_atlas".to_string(),
        TileSetAtlasSource {
            name: "test_atlas".to_string(),
            path: PathBuf::from("test_atlas.json"),
            meta: atlas.clone(),
        },
    )]);

    (
        tilemap,
        TileSetMeta::from_atlas("test_atlas", &atlas),
        atlas_sources,
    )
}

#[test]
fn placement_world_position_to_entity_position_uses_top_left_floored_coordinates() {
    let placed =
        PlacementInteraction::placement_world_position_to_entity_position(Vec2::new(64.9, 48.1));
    assert_eq!(placed, IVec2::new(64, 48));
}

#[test]
fn placement_world_position_to_entity_position_handles_negative_values_with_floor() {
    let placed =
        PlacementInteraction::placement_world_position_to_entity_position(Vec2::new(-0.1, -16.1));
    assert_eq!(placed, IVec2::new(-1, -17));
}

#[test]
fn next_entity_id_returns_one_for_empty_scene() {
    let next = PlacementInteraction::next_entity_id(&[]);
    assert_eq!(next, 1);
}

#[test]
fn next_entity_id_uses_max_id_plus_one() {
    let entity_def = sample_entity_definition("entity_a");
    let a = entity_def
        .create_entity(IVec2::new(0, 0), 7)
        .expect("failed to create entity a");
    let b = entity_def
        .create_entity(IVec2::new(0, 0), 42)
        .expect("failed to create entity b");
    let next = PlacementInteraction::next_entity_id(&[a, b]);
    assert_eq!(next, 43);
}

#[test]
fn next_scene_anchor_id_uses_kind_prefix_and_skips_existing_ids() {
    let anchors = vec![
        toki_core::scene::SceneAnchor {
            id: "spawn_point_1".to_string(),
            kind: SceneAnchorKind::SpawnPoint,
            position: IVec2::new(0, 0),
            facing: None,
        },
        toki_core::scene::SceneAnchor {
            id: "spawn_point_2".to_string(),
            kind: SceneAnchorKind::SpawnPoint,
            position: IVec2::new(16, 0),
            facing: None,
        },
    ];

    let next = PlacementInteraction::next_scene_anchor_id(&anchors, SceneAnchorKind::SpawnPoint);
    assert_eq!(next, "spawn_point_3");
}

#[test]
fn load_entity_definition_succeeds_for_valid_file() {
    let project_dir = unique_temp_project_dir();
    let entity_def = sample_entity_definition("valid_entity");
    write_entity_definition_file(&project_dir, &entity_def);

    let loaded = PlacementInteraction::load_entity_definition(&project_dir, "valid_entity")
        .expect("expected valid entity definition to load");
    assert_eq!(loaded.name, "valid_entity");
    assert_eq!(loaded.category, "creature");
}

#[test]
fn load_entity_definition_fails_for_missing_file() {
    let project_dir = unique_temp_project_dir();
    let err = PlacementInteraction::load_entity_definition(&project_dir, "does_not_exist")
        .expect_err("expected missing definition to fail");
    assert!(err.contains("not found"));
}

#[test]
fn load_entity_definition_fails_for_invalid_json() {
    let project_dir = unique_temp_project_dir();
    let file_path = project_dir.join("entities").join("broken.json");
    fs::write(&file_path, "{ this is not valid json").expect("failed to write broken json");

    let err = PlacementInteraction::load_entity_definition(&project_dir, "broken")
        .expect_err("expected invalid json to fail");
    assert!(err.contains("Failed to parse entity definition"));
}

#[test]
fn create_entity_in_scene_adds_entity_and_marks_scene_changed() {
    let mut ui_state = EditorUI::new();
    ui_state
        .scene_viewport_context_mut()
        .placement
        .enter_placement_mode("sample".to_string());
    let entity_def = sample_entity_definition("sample");

    let placed = PlacementInteraction::create_entity_in_scene_with_collision_context(
        &mut ui_state,
        entity_def,
        "sample",
        IVec2::new(32, 48),
        None,
        None,
    );
    assert!(placed);

    let scene = ui_state
        .scenes
        .iter()
        .find(|s| s.name == "Main Scene")
        .expect("missing default scene");
    assert_eq!(scene.entities().len(), 1);
    assert_eq!(scene.entities()[0].position, IVec2::new(32, 48));
    assert_eq!(scene.entities()[0].category, "creature");
    assert_eq!(
        scene.entities()[0].definition_name.as_deref(),
        Some("sample")
    );
    assert!(ui_state.scene_content_changed);
    assert!(ui_state.can_undo());
    // Placement mode exits at a higher level after successful click.
    assert!(ui_state
        .scene_viewport_context()
        .placement
        .is_in_placement_mode());

    assert!(ui_state.undo());
    let scene = ui_state
        .scenes
        .iter()
        .find(|s| s.name == "Main Scene")
        .expect("missing default scene");
    assert!(scene.entities().is_empty());

    assert!(ui_state.redo());
    let scene = ui_state
        .scenes
        .iter()
        .find(|s| s.name == "Main Scene")
        .expect("missing default scene");
    assert_eq!(scene.entities().len(), 1);
}

#[test]
fn create_entity_in_scene_preserves_item_kind_and_pickup_components() {
    let mut ui_state = EditorUI::new();
    ui_state
        .scene_viewport_context_mut()
        .placement
        .enter_placement_mode("coin_pickup".to_string());
    let entity_def = sample_item_definition("coin_pickup");

    let placed = PlacementInteraction::create_entity_in_scene_with_collision_context(
        &mut ui_state,
        entity_def,
        "coin_pickup",
        IVec2::new(16, 16),
        None,
        None,
    );

    assert!(placed);
    let scene = ui_state
        .scenes
        .iter()
        .find(|s| s.name == "Main Scene")
        .expect("missing default scene");
    let stored = scene
        .stored_entity(scene.entities()[0].id)
        .expect("stored entity should exist");
    assert_eq!(
        stored.entity.entity_kind,
        toki_core::entity::EntityKind::Item
    );
    assert_eq!(stored.entity.category, "item");
    let pickup = stored.components.pickup.expect("pickup should be present");
    assert_eq!(pickup.item_id, "coin");
    assert_eq!(pickup.count, 2);
    assert!(stored
        .entity
        .collision_box
        .as_ref()
        .is_some_and(|collision| collision.trigger));
}

#[test]
fn create_entity_in_scene_exits_placement_mode_when_no_active_scene() {
    let mut ui_state = EditorUI::new();
    ui_state.active_scene = None;
    ui_state
        .scene_viewport_context_mut()
        .placement
        .enter_placement_mode("sample".to_string());

    let placed = PlacementInteraction::create_entity_in_scene_with_collision_context(
        &mut ui_state,
        sample_entity_definition("sample"),
        "sample",
        IVec2::new(0, 0),
        None,
        None,
    );
    assert!(!placed);
    assert!(!ui_state
        .scene_viewport_context()
        .placement
        .is_in_placement_mode());
}

#[test]
fn create_entity_in_scene_exits_placement_mode_when_active_scene_missing() {
    let mut ui_state = EditorUI::new();
    ui_state.active_scene = Some("Missing Scene".to_string());
    ui_state
        .scene_viewport_context_mut()
        .placement
        .enter_placement_mode("sample".to_string());

    let placed = PlacementInteraction::create_entity_in_scene_with_collision_context(
        &mut ui_state,
        sample_entity_definition("sample"),
        "sample",
        IVec2::new(0, 0),
        None,
        None,
    );
    assert!(!placed);
    assert!(!ui_state
        .scene_viewport_context()
        .placement
        .is_in_placement_mode());
}

#[test]
fn create_entity_in_scene_blocks_on_solid_terrain_and_keeps_placement_mode() {
    let mut ui_state = EditorUI::new();
    ui_state
        .scene_viewport_context_mut()
        .placement
        .enter_placement_mode("sample".to_string());
    let (tilemap, tileset, atlas_sources) = placement_collision_assets();
    let resolver = TileSetResolver::new(&tileset, &atlas_sources);

    let placed = PlacementInteraction::create_entity_in_scene_with_collision_context(
        &mut ui_state,
        sample_entity_definition("sample"),
        "sample",
        IVec2::new(0, 0), // top-left tile is solid in test map
        Some(&tilemap),
        Some(&resolver),
    );

    assert!(!placed);
    let scene = ui_state
        .scenes
        .iter()
        .find(|s| s.name == "Main Scene")
        .expect("missing default scene");
    assert_eq!(scene.entities().len(), 0);
    assert!(!ui_state.scene_content_changed);
    assert!(ui_state
        .scene_viewport_context()
        .placement
        .is_in_placement_mode());
}

#[test]
fn scene_anchor_placement_adds_anchor_and_selects_it() {
    let mut ui_state = EditorUI::new();
    ui_state
        .scene_viewport_context_mut()
        .placement
        .enter_scene_anchor_placement_mode(crate::ui::editor_ui::SceneAnchorPlacementDraft {
            kind: SceneAnchorKind::SpawnPoint,
            suggested_id: "spawn_point_1".to_string(),
        });

    let placed = PlacementInteraction::try_place_scene_anchor(
        &mut ui_state,
        crate::ui::editor_ui::SceneAnchorPlacementDraft {
            kind: SceneAnchorKind::SpawnPoint,
            suggested_id: "spawn_point_1".to_string(),
        },
        Vec2::new(32.0, 48.0),
    );

    assert!(placed);
    let scene = ui_state
        .scenes
        .iter()
        .find(|s| s.name == "Main Scene")
        .expect("missing default scene");
    assert_eq!(scene.anchors.len(), 1);
    assert_eq!(scene.anchors[0].id, "spawn_point_1");
    assert_eq!(scene.anchors[0].position, IVec2::new(32, 48));
    assert!(matches!(
        ui_state.selection,
        Some(crate::ui::editor_ui::Selection::SceneAnchor {
            ref scene_name,
            ref anchor_id
        }) if scene_name == "Main Scene" && anchor_id == "spawn_point_1"
    ));
}

#[test]
fn can_place_entity_returns_true_without_collision_context() {
    let entity = sample_entity_definition("sample")
        .create_entity(IVec2::new(0, 0), 1)
        .expect("failed to create entity");
    assert!(PlacementInteraction::can_place_entity(
        &entity,
        IVec2::new(0, 0),
        None,
        None
    ));
}

// --- Generic entity definition placement tests ---

use crate::ui::editor_ui::PlacementKind;

#[test]
fn enter_placement_mode_sets_entity_definition_kind() {
    let mut state = crate::ui::editor_ui::PlacementState::default();
    state.enter_placement_mode("coin_pickup".to_string());
    assert!(matches!(
        state.kind,
        Some(PlacementKind::EntityDefinition(_))
    ));
    assert!(state.is_in_placement_mode());
}

#[test]
fn entity_definition_returns_name_for_items_too() {
    let mut state = crate::ui::editor_ui::PlacementState::default();
    state.enter_placement_mode("coin_pickup".to_string());
    assert_eq!(state.entity_definition(), Some("coin_pickup"));
}

#[test]
fn enter_placement_mode_resets_cached_preview_state() {
    let mut state = crate::ui::editor_ui::PlacementState {
        preview_position: Some(Vec2::new(1.0, 2.0)),
        preview_valid: Some(false),
        ..Default::default()
    };
    state.enter_placement_mode("goblin".to_string());
    assert_eq!(state.preview_position, None);
    assert_eq!(state.preview_valid, None);
}

#[test]
fn mode_label_uses_generic_entity_prefix_for_items() {
    let mut state = crate::ui::editor_ui::PlacementState::default();
    state.enter_placement_mode("gem_pickup".to_string());
    assert_eq!(state.mode_label(), Some("Entity: gem_pickup".to_string()));
}

#[test]
fn exit_clears_generic_entity_placement() {
    let mut state = crate::ui::editor_ui::PlacementState::default();
    state.enter_placement_mode("coin_pickup".to_string());
    state.exit_placement_mode();
    assert!(!state.is_in_placement_mode());
    assert_eq!(state.entity_definition(), None);
}
