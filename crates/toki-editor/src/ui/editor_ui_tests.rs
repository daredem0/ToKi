use glam::{IVec2, UVec2};
use std::collections::HashMap;
use std::path::PathBuf;
use tempfile::tempdir;
use toki_core::menu::{MenuItemDefinition, MenuScreenDefinition, UiAction};
use toki_core::rules::{Rule, RuleAction, RuleCondition, RuleSet, RuleSoundChannel, RuleTrigger};

use super::{EditorUI, MapEditorDraft, ProjectRequest, Selection};
use crate::project::Project;
use crate::ui::editor_ui::editor_ui_map_editor::MapEditorEditCommand;
use crate::ui::rule_graph::RuleGraph;
use crate::ui::sprite_editor::PixelColor;
use crate::ui::undo_redo::EditorCommand;

fn sample_entity(id: u32, position: IVec2) -> toki_core::entity::Entity {
    toki_core::entity::Entity {
        id,
        position,
        size: glam::UVec2::new(16, 16),
        entity_kind: toki_core::entity::EntityKind::Npc,
        category: "creature".to_string(),
        definition_name: Some("npc".to_string().into()),
        persistent_across_saves: false,
        control_role: toki_core::entity::ControlRole::None,
        audio: toki_core::entity::EntityAudioSettings::default(),
        rendering: toki_core::entity::EntityRendering::default(),
        collision_box: None,
        solid: true,
        active: true,
        movement_accumulator: glam::Vec2::ZERO,
        tags: Vec::new(),
    }
}

fn sample_plain_brush_atlas() -> toki_core::assets::atlas::AtlasMeta {
    let mut tiles = HashMap::new();
    for (name, x) in [("water", 0), ("grass", 1), ("bush", 2)] {
        tiles.insert(
            name.to_string(),
            toki_core::assets::atlas::TileInfo {
                position: UVec2::new(x, 0),
                properties: toki_core::assets::atlas::TileProperties::default(),
            },
        );
    }
    toki_core::assets::atlas::AtlasMeta {
        image: PathBuf::from("terrain.png"),
        tile_size: UVec2::new(8, 8),
        color_mode: toki_core::assets::atlas::ColorMode::TrueColor,
        palette: None,
        palette_size: None,
        tiles,
        auto_tile_groups: HashMap::new(),
        animated_tiles: HashMap::new(),
        imported_auto_tiles: Vec::new(),
    }
}

fn sample_auto_tile_brush_atlas() -> toki_core::assets::atlas::AtlasMeta {
    let mut tiles = HashMap::new();
    for (name, x) in [
        ("brick", 0),
        ("grass_center", 1),
        ("grass_corner", 2),
        ("water_frame_b", 3),
    ] {
        tiles.insert(
            name.to_string(),
            toki_core::assets::atlas::TileInfo {
                position: UVec2::new(x, 0),
                properties: toki_core::assets::atlas::TileProperties::default(),
            },
        );
    }

    let auto_tile_groups = HashMap::from([(
        "terrain".to_string(),
        toki_core::assets::autotile::AutoTileGroup {
            mode: toki_core::assets::autotile::AutoTileMode::FourBit,
            preview_tile: Some("grass_center".to_string()),
            variants: HashMap::from([
                (0, "grass_corner".to_string()),
                (1, "grass_center".to_string()),
            ]),
        },
    )]);

    let animated_tiles = HashMap::from([(
        "water_anim".to_string(),
        toki_core::assets::animated_tile::AnimatedTileDef {
            frames: vec!["missing".to_string(), "water_frame_b".to_string()],
            frame_duration_ms: 120.0,
            frame_durations_ms: None,
            loop_mode: toki_core::assets::animated_tile::TileLoopMode::Loop,
        },
    )]);

    toki_core::assets::atlas::AtlasMeta {
        image: PathBuf::from("terrain.png"),
        tile_size: UVec2::new(8, 8),
        color_mode: toki_core::assets::atlas::ColorMode::TrueColor,
        palette: None,
        palette_size: None,
        tiles,
        auto_tile_groups,
        animated_tiles,
        imported_auto_tiles: Vec::new(),
    }
}

fn write_test_sprite_atlas(
    project_path: &std::path::Path,
    file_name: &str,
    atlas: &toki_core::assets::atlas::AtlasMeta,
) {
    let sprites_dir = project_path.join("assets").join("sprites");
    std::fs::create_dir_all(&sprites_dir).expect("sprites dir should be created");
    std::fs::write(
        sprites_dir.join(file_name),
        serde_json::to_vec_pretty(atlas).expect("atlas json"),
    )
    .expect("atlas should be written");
}

fn setup_auto_tile_composition_ui(_project_path: &std::path::Path) -> EditorUI {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "CompositionMap".to_string(),
            tilemap: toki_core::assets::tilemap::TileMap {
                size: UVec2::new(2, 2),
                tile_size: UVec2::new(8, 8),
                tileset: PathBuf::from("CompositionMap.json"),
                layers: vec![
                    toki_core::assets::tilemap::TileLayer::new_empty("ground", 4),
                    toki_core::assets::tilemap::TileLayer::new_empty("detail", 4),
                ],
            },
        },
    );
    crate::ui::editor_context::map_state_mut(&mut ui).modified_tileset =
        Some(toki_core::assets::tileset::TileSetMeta {
            tile_size: UVec2::new(8, 8),
            entries: HashMap::new(),
        });
    crate::ui::editor_context::map_state_mut(&mut ui).dirty = false;
    ui
}

#[test]
fn draft_map_brush_source_uses_modified_tileset_before_save() {
    let project_dir = tempdir().expect("temp dir");
    write_test_sprite_atlas(
        project_dir.path(),
        "terrain.json",
        &sample_plain_brush_atlas(),
    );

    let mut ui = EditorUI::new();
    let tilemap = toki_core::assets::tilemap::TileMap {
        size: UVec2::new(2, 2),
        tile_size: UVec2::new(8, 8),
        tileset: PathBuf::from("DraftMap.json"),
        layers: vec![toki_core::assets::tilemap::TileLayer::new_empty(
            "ground", 4,
        )],
    };
    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "DraftMap".to_string(),
            tilemap: tilemap.clone(),
        },
    );
    crate::ui::editor_context::map_state_mut(&mut ui).modified_tileset =
        Some(toki_core::assets::tileset::TileSetMeta::from_atlas(
            "terrain.json",
            &sample_plain_brush_atlas(),
        ));

    let source = crate::ui::editor_ui::load_map_editor_brush_source_for_tilemap(
        &ui,
        project_dir.path(),
        &tilemap,
    )
    .expect("draft brush source");

    assert!(
        !source.brush_entries.is_empty(),
        "draft map should expose brush entries before first save"
    );
    assert!(
        source
            .brush_entries
            .iter()
            .any(|entry| entry.display_label.contains("grass")),
        "draft brush source should include atlas-backed tiles from the in-memory tileset"
    );
}

#[test]
fn editor_ui_groups_workspace_state_defaults() {
    let ui = EditorUI::new();

    assert_eq!(
        ui.workspace.center_panel_tab,
        super::CenterPanelTab::SceneViewport
    );
    assert_eq!(
        ui.workspace.right_panel_tab,
        super::RightPanelTab::Inspector
    );
}

#[test]
fn editor_ui_groups_multi_entity_and_cursor_state() {
    let mut ui = EditorUI::new();

    assert_eq!(ui.multi_entity.render_layer_input, 0);
    assert_eq!(ui.multi_entity.delta_x_input, 0);
    assert_eq!(ui.multi_entity.delta_y_input, 0);
    assert!(ui.multi_entity.selection_signature.is_empty());
    assert_eq!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .viewport_cursor
            .world_position,
        None
    );
    assert!(
        !crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .viewport_cursor
            .show_tiles
    );

    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .viewport_cursor
        .world_position = Some(IVec2::new(10, 4));
    assert_eq!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .viewport_cursor
            .world_position,
        Some(IVec2::new(10, 4))
    );
}

#[test]
fn sync_rule_graph_with_rule_set_preserves_unserializable_existing_draft() {
    let mut ui = EditorUI::new();
    let rule_set = RuleSet {
        rules: vec![Rule {
            id: "rule_1".to_string(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnUpdate,
            conditions: vec![RuleCondition::Always],
            actions: vec![RuleAction::PlaySound {
                channel: RuleSoundChannel::Movement,
                sound_id: "sfx".to_string(),
            }],
        }],
    };
    let mut graph = RuleGraph::from_rule_set(&rule_set);
    let trigger_id = graph.chains[0].trigger_node_id;
    let detached_target = graph
        .add_condition_node(RuleCondition::KeyHeld {
            key: toki_core::rules::RuleKey::Left,
        })
        .expect("detached target should be created");
    graph
        .connect_nodes(trigger_id, detached_target)
        .expect("branching connect should succeed");
    assert!(
        graph.to_rule_set().is_err(),
        "graph should be intentionally non-serializable due to branching"
    );

    crate::ui::editor_ui::set_rule_graph_for_scene(
        &mut ui,
        "Main Scene".to_string(),
        graph.clone(),
    );
    crate::ui::editor_ui::sync_rule_graph_with_rule_set(&mut ui, "Main Scene", &rule_set);

    let persisted_graph = crate::ui::editor_ui::rule_graph_for_scene(&ui, "Main Scene")
        .expect("graph draft should still exist");
    assert!(
        persisted_graph
            .edges
            .iter()
            .any(|edge| edge.from == trigger_id && edge.to == detached_target),
        "branching edge should be preserved instead of rebuilding from RuleSet"
    );
}

#[test]
fn add_entity_to_selection_preserves_existing_and_avoids_duplicates() {
    let mut ui = EditorUI::new();

    ui.add_entity_to_selection(1);
    ui.add_entity_to_selection(2);
    ui.add_entity_to_selection(1);

    assert_eq!(ui.selected_entity_ids(), &[1, 2]);
    assert_eq!(ui.selected_entity_id(), Some(1));
}

#[test]
fn marquee_selection_lifecycle_tracks_start_update_and_finish() {
    let mut ui = EditorUI::new();
    assert!(!crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_marquee_selection_active());

    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .start_marquee_selection(egui::pos2(10.0, 20.0));
    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .update_marquee_selection(egui::pos2(30.0, 40.0));

    let marquee = crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .finish_marquee_selection()
        .expect("marquee should be active");
    assert_eq!(marquee.start_screen, egui::pos2(10.0, 20.0));
    assert_eq!(marquee.current_screen, egui::pos2(30.0, 40.0));
    assert!(!crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_marquee_selection_active());
}

#[test]
fn execute_command_undo_and_redo_round_trip_entity_creation() {
    let mut ui = EditorUI::new();
    let command = EditorCommand::add_entity("Main Scene", sample_entity(11, IVec2::new(8, 9)));

    assert!(ui.execute_command(command));
    assert!(ui.can_undo());
    assert_eq!(
        ui.scenes
            .iter()
            .find(|scene| scene.name == "Main Scene")
            .expect("main scene should exist")
            .entities()
            .len(),
        1
    );

    assert!(ui.undo());
    assert!(ui.can_redo());
    assert!(ui
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .entities()
        .is_empty());

    assert!(ui.redo());
    assert_eq!(
        ui.scenes
            .iter()
            .find(|scene| scene.name == "Main Scene")
            .expect("main scene should exist")
            .entities()
            .len(),
        1
    );
}

#[test]
fn load_scenes_from_project_clears_undo_redo_history() {
    let mut ui = EditorUI::new();
    assert!(ui.execute_command(EditorCommand::add_entity(
        "Main Scene",
        sample_entity(1, IVec2::new(0, 0))
    )));
    assert!(ui.can_undo());

    ui.load_scenes_from_project(vec![toki_core::Scene::new("Imported".to_string())]);

    assert!(!ui.can_undo());
    assert!(!ui.can_redo());
}

#[test]
fn load_scenes_from_project_replaces_missing_active_scene_with_first_loaded_scene() {
    let mut ui = EditorUI::new();
    ui.active_scene = Some("Missing".to_string());

    ui.load_scenes_from_project(vec![toki_core::Scene::new("main".to_string())]);

    assert_eq!(ui.active_scene.as_deref(), Some("main"));
}

#[test]
fn sync_map_editor_selection_picks_sorted_first_map_and_requests_load() {
    let mut ui = EditorUI::new();
    let maps = vec![
        "zeta".to_string(),
        "alpha".to_string(),
        "middle".to_string(),
    ];

    crate::ui::editor_ui::sync_map_editor_selection(&mut ui, &maps);

    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .active_map
            .as_deref(),
        Some("alpha")
    );
    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .map_load_requested
            .as_deref(),
        Some("alpha")
    );
}

#[test]
fn sync_map_editor_selection_preserves_existing_valid_choice() {
    let mut ui = EditorUI::new();
    crate::ui::editor_context::map_state_mut(&mut ui).active_map = Some("middle".to_string());
    let maps = vec![
        "zeta".to_string(),
        "alpha".to_string(),
        "middle".to_string(),
    ];

    crate::ui::editor_ui::sync_map_editor_selection(&mut ui, &maps);

    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .active_map
            .as_deref(),
        Some("middle")
    );
    assert!(crate::ui::editor_context::map_state_mut(&mut ui)
        .map_load_requested
        .is_none());
}

#[test]
fn sync_map_editor_selection_preserves_unsaved_draft() {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "draft_map".to_string(),
            tilemap: toki_core::assets::tilemap::TileMap {
                size: glam::UVec2::new(2, 2),
                tile_size: glam::UVec2::new(8, 8),
                tileset: std::path::PathBuf::from("terrain.json"),
                layers: vec![toki_core::assets::tilemap::TileLayer::new(
                    "ground",
                    vec!["grass".to_string(); 4],
                )],
            },
        },
    );

    crate::ui::editor_ui::sync_map_editor_selection(
        &mut ui,
        &["alpha".to_string(), "zeta".to_string()],
    );

    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .active_map
            .as_deref(),
        Some("draft_map")
    );
    assert!(crate::ui::editor_context::map_state_mut(&mut ui)
        .map_load_requested
        .is_none());
    assert!(crate::ui::editor_ui::has_unsaved_map_editor_draft(&ui));
}

#[test]
fn finalize_saved_map_editor_draft_requests_reload_from_disk() {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "draft_map".to_string(),
            tilemap: toki_core::assets::tilemap::TileMap {
                size: glam::UVec2::new(2, 2),
                tile_size: glam::UVec2::new(8, 8),
                tileset: std::path::PathBuf::from("terrain.json"),
                layers: vec![toki_core::assets::tilemap::TileLayer::new(
                    "ground",
                    vec!["grass".to_string(); 4],
                )],
            },
        },
    );

    crate::ui::editor_ui::finalize_saved_map_editor_draft(&mut ui, "draft_map".to_string());

    assert!(!crate::ui::editor_ui::has_unsaved_map_editor_draft(&ui));
    assert!(!crate::ui::editor_ui::has_unsaved_map_editor_changes(&ui));
    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .active_map
            .as_deref(),
        Some("draft_map")
    );
    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .map_load_requested
            .as_deref(),
        Some("draft_map")
    );
}

#[test]
fn set_active_tab_keeps_workspace_tab_in_sync() {
    let mut ui = EditorUI::new();

    ui.set_active_tab(super::CenterPanelTab::SpriteEditor);

    assert_eq!(ui.active_tab(), super::CenterPanelTab::SpriteEditor);
    assert_eq!(
        ui.workspace.center_panel_tab,
        super::CenterPanelTab::SpriteEditor
    );
}

#[test]
fn switching_tabs_preserves_sprite_map_and_graph_state() {
    let mut ui = EditorUI::new();
    crate::ui::editor_context::sprite_state_mut(&mut ui).new_canvas(8, 8);
    crate::ui::editor_context::sprite_state_mut(&mut ui).foreground_color =
        PixelColor::new(10, 20, 30, 255);
    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "draft_map".to_string(),
            tilemap: toki_core::assets::tilemap::TileMap {
                size: glam::UVec2::new(2, 2),
                tile_size: glam::UVec2::new(8, 8),
                tileset: std::path::PathBuf::from("terrain.json"),
                layers: vec![toki_core::assets::tilemap::TileLayer::new(
                    "ground",
                    vec!["grass".to_string(); 4],
                )],
            },
        },
    );
    crate::ui::editor_context::graph_state_mut(&mut ui)
        .canvas_state
        .zoom = 1.75;
    crate::ui::editor_context::graph_state_mut(&mut ui)
        .canvas_state
        .pan = [24.0, 48.0];

    ui.set_active_tab(super::CenterPanelTab::SpriteEditor);
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    ui.set_active_tab(super::CenterPanelTab::SceneGraph);
    ui.set_active_tab(super::CenterPanelTab::SpriteEditor);

    assert!(crate::ui::editor_context::sprite_state_mut(&mut ui).has_canvas());
    assert_eq!(
        crate::ui::editor_context::sprite_state_mut(&mut ui).foreground_color,
        PixelColor::new(10, 20, 30, 255)
    );
    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .active_map
            .as_deref(),
        Some("draft_map")
    );
    assert_eq!(
        crate::ui::editor_context::graph_state_mut(&mut ui)
            .canvas_state
            .zoom,
        1.75
    );
    assert_eq!(
        crate::ui::editor_context::graph_state_mut(&mut ui)
            .canvas_state
            .pan,
        [24.0, 48.0]
    );
}

#[test]
fn scene_editor_sub_view_state_persists_when_switching_tabs() {
    let mut ui = EditorUI::new();
    ui.set_active_tab(super::CenterPanelTab::SceneGraph);
    ui.rule_graph_context_mut().graph.sub_view = super::SceneEditorSubView::Rules;
    ui.rule_graph_context_mut().graph.canvas_state.zoom = 2.25;
    ui.rule_graph_context_mut().graph.canvas_state.pan = [12.0, 34.0];

    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    ui.set_active_tab(super::CenterPanelTab::SceneGraph);

    assert_eq!(
        ui.rule_graph_context().graph.sub_view,
        super::SceneEditorSubView::Rules
    );
    assert_eq!(ui.rule_graph_context().graph.canvas_state.zoom, 2.25);
    assert_eq!(ui.rule_graph_context().graph.canvas_state.pan, [12.0, 34.0]);
}

#[test]
fn rule_graph_context_resolves_deterministically_when_graph_tabs_are_inactive() {
    let mut ui = EditorUI::new();
    ui.set_active_tab(super::CenterPanelTab::SceneGraph);
    ui.rule_graph_context_mut().graph.canvas_state.zoom = 1.5;
    ui.set_active_tab(super::CenterPanelTab::MapEditor);

    assert_eq!(
        ui.rule_graph_context_tab(),
        super::CenterPanelTab::SceneGraph
    );
    assert_eq!(ui.rule_graph_context().graph.canvas_state.zoom, 1.5);
}

#[test]
fn rule_graph_context_resolves_from_parked_scene_graph_context() {
    let mut ui = EditorUI::new();
    ui.set_active_tab(super::CenterPanelTab::SceneGraph);
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    ui.parked_contexts
        .get_mut(&super::CenterPanelTab::SceneGraph)
        .expect("scene graph context should remain parked")
        .as_any_mut()
        .downcast_mut::<crate::ui::editor_context::RuleGraphContext>()
        .expect("scene graph context should still be a rule graph context")
        .graph
        .canvas_state
        .zoom = 3.0;

    assert_eq!(
        ui.rule_graph_context_tab(),
        super::CenterPanelTab::SceneGraph
    );
    assert_eq!(ui.rule_graph_context().graph.canvas_state.zoom, 3.0);
}

#[test]
fn rule_graph_context_mut_recreates_missing_graph_context_when_neither_tab_is_active() {
    let mut ui = EditorUI::new();
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    ui.parked_contexts
        .remove(&super::CenterPanelTab::SceneGraph);

    ui.rule_graph_context_mut().graph.canvas_state.zoom = 4.0;

    assert_eq!(
        ui.rule_graph_context_tab(),
        super::CenterPanelTab::SceneGraph
    );
    assert_eq!(ui.rule_graph_context().graph.canvas_state.zoom, 4.0);
}

#[test]
fn active_context_undo_prefers_map_history_when_map_tab_is_active() {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "draft_map".to_string(),
            tilemap: toki_core::assets::tilemap::TileMap {
                size: glam::UVec2::new(2, 2),
                tile_size: glam::UVec2::new(8, 8),
                tileset: std::path::PathBuf::from("terrain.json"),
                layers: vec![toki_core::assets::tilemap::TileLayer::new(
                    "ground",
                    vec!["grass".to_string(); 4],
                )],
            },
        },
    );
    let before = crate::ui::editor_context::map_state_mut(&mut ui)
        .draft
        .as_ref()
        .expect("draft")
        .tilemap
        .clone();
    let mut after = before.clone();
    after.tiles_mut()[0] = "water".to_string();
    crate::ui::editor_context::map_state_mut(&mut ui)
        .history
        .push(MapEditorEditCommand {
            map_name: "draft_map".to_string(),
            is_draft: true,
            before: before.clone(),
            after,
        });
    ui.set_active_tab(super::CenterPanelTab::MapEditor);

    assert!(crate::editor_services::commands::undo(&mut ui, None));
    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .draft
            .as_ref()
            .expect("draft should remain")
            .tilemap
            .tiles()[0],
        before.tiles()[0]
    );
}

#[test]
fn sync_map_editor_selection_preserves_dirty_loaded_map() {
    let mut ui = EditorUI::new();
    crate::ui::editor_context::map_state_mut(&mut ui).active_map = Some("middle".to_string());
    crate::ui::editor_ui::mark_map_editor_dirty(&mut ui);

    crate::ui::editor_ui::sync_map_editor_selection(
        &mut ui,
        &["alpha".to_string(), "middle".to_string()],
    );

    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .active_map
            .as_deref(),
        Some("middle")
    );
    assert!(crate::ui::editor_context::map_state_mut(&mut ui)
        .map_load_requested
        .is_none());
}

fn sample_project_with_menu_screens(screen_ids: &[&str]) -> Project {
    let temp_dir = tempdir().expect("temp dir should exist");
    let mut project = Project::new("Menu Demo".to_string(), temp_dir.path().join("MenuDemo"));
    project.metadata.runtime.menu.screens = screen_ids
        .iter()
        .map(|screen_id| MenuScreenDefinition {
            id: (*screen_id).to_string(),
            title: format!("{screen_id} title"),
            title_border_style_override: None,
            items: vec![MenuItemDefinition::Button {
                text: "Resume".to_string(),
                border_style_override: None,
                action: UiAction::CloseUi,
            }],
        })
        .collect();
    project
}

fn sample_project_with_menu_dialogs(dialog_ids: &[&str]) -> Project {
    let temp_dir = tempdir().expect("temp dir should exist");
    let mut project = Project::new("Menu Demo".to_string(), temp_dir.path().join("MenuDemo"));
    project.metadata.runtime.menu.screens.clear();
    project.metadata.runtime.menu.dialogs = dialog_ids
        .iter()
        .map(|dialog_id| toki_core::menu::MenuDialogDefinition {
            id: (*dialog_id).to_string(),
            title: format!("{dialog_id} title"),
            body: "Are you sure?".to_string(),
            confirm_text: "Confirm".to_string(),
            cancel_text: "Cancel".to_string(),
            confirm_action: UiAction::CloseSurface,
            cancel_action: UiAction::CloseSurface,
            hide_main_menu: false,
        })
        .collect();
    project
}

#[test]
fn sync_menu_editor_selection_picks_first_screen_when_none_selected() {
    let mut ui = EditorUI::new();
    let project = sample_project_with_menu_screens(&["pause_menu", "inventory_menu"]);

    crate::ui::editor_ui::sync_menu_editor_selection(&mut ui, Some(&project));

    assert_eq!(
        ui.selection,
        Some(Selection::MenuScreen("pause_menu".to_string()))
    );
}

#[test]
fn sync_menu_editor_selection_picks_first_dialog_when_only_dialogs_exist() {
    let mut ui = EditorUI::new();
    let project = sample_project_with_menu_dialogs(&["exit_confirm", "discard_confirm"]);

    crate::ui::editor_ui::sync_menu_editor_selection(&mut ui, Some(&project));

    assert_eq!(
        ui.selection,
        Some(Selection::MenuDialog("exit_confirm".to_string()))
    );
}

#[test]
fn sync_menu_editor_selection_preserves_valid_entry_selection() {
    let mut ui = EditorUI::new();
    let project = sample_project_with_menu_screens(&["pause_menu"]);
    crate::ui::editor_ui::select_menu_entry(&mut ui, "pause_menu", 0);

    crate::ui::editor_ui::sync_menu_editor_selection(&mut ui, Some(&project));

    assert_eq!(
        ui.selection,
        Some(Selection::MenuEntry {
            screen_id: "pause_menu".to_string(),
            item_index: 0,
        })
    );
}

#[test]
fn sync_menu_editor_selection_downgrades_missing_entry_to_screen_selection() {
    let mut ui = EditorUI::new();
    let project = sample_project_with_menu_screens(&["pause_menu"]);
    crate::ui::editor_ui::select_menu_entry(&mut ui, "pause_menu", 3);

    crate::ui::editor_ui::sync_menu_editor_selection(&mut ui, Some(&project));

    assert_eq!(
        ui.selection,
        Some(Selection::MenuScreen("pause_menu".to_string()))
    );
}

#[test]
fn sync_menu_editor_selection_replaces_missing_screen_selection() {
    let mut ui = EditorUI::new();
    let project = sample_project_with_menu_screens(&["pause_menu", "inventory_menu"]);
    crate::ui::editor_ui::select_menu_screen(&mut ui, "missing_menu");

    crate::ui::editor_ui::sync_menu_editor_selection(&mut ui, Some(&project));

    assert_eq!(
        ui.selection,
        Some(Selection::MenuScreen("pause_menu".to_string()))
    );
}

#[test]
fn sync_map_editor_brush_selection_picks_first_sorted_tile() {
    let mut ui = EditorUI::new();
    let brush_entries =
        crate::ui::editor_ui::build_map_editor_brush_entries(&sample_plain_brush_atlas());

    crate::ui::editor_ui::sync_map_editor_brush_selection(&mut ui, &brush_entries);

    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .selected_tile
            .as_deref(),
        Some("bush")
    );
}

#[test]
fn sync_map_editor_brush_selection_preserves_auto_tile_group_selection() {
    let mut ui = EditorUI::new();
    let brush_entries =
        crate::ui::editor_ui::build_map_editor_brush_entries(&sample_auto_tile_brush_atlas());
    crate::ui::editor_context::map_state_mut(&mut ui).selected_tile = Some("terrain".to_string());

    crate::ui::editor_ui::sync_map_editor_brush_selection(&mut ui, &brush_entries);

    assert_eq!(
        crate::ui::editor_context::map_state(&ui)
            .selected_tile
            .as_deref(),
        Some("terrain")
    );
}

#[test]
fn build_map_editor_brush_entries_include_auto_tile_and_animated_entries() {
    let atlas = sample_auto_tile_brush_atlas();
    let brush_entries = crate::ui::editor_ui::build_map_editor_brush_entries(&atlas);

    let terrain = brush_entries
        .iter()
        .find(|entry| entry.id == "terrain")
        .expect("auto-tile group should be exposed as a brush entry");
    assert_eq!(
        terrain.kind,
        crate::ui::editor_ui::MapEditorBrushKind::AutoTileGroup
    );
    assert_eq!(terrain.display_label, "[A] terrain");
    assert_eq!(terrain.preview_tile_id.as_deref(), Some("grass_center"));

    let water_anim = brush_entries
        .iter()
        .find(|entry| entry.id == "water_anim")
        .expect("animated tile should be exposed as a brush entry");
    assert_eq!(
        water_anim.kind,
        crate::ui::editor_ui::MapEditorBrushKind::AnimatedTile
    );
    assert_eq!(water_anim.display_label, "[~] water_anim");
    assert_eq!(water_anim.preview_tile_id.as_deref(), Some("water_frame_b"));
}

#[test]
fn build_map_editor_brush_entries_fall_back_to_variant_preview_when_group_preview_is_missing() {
    let mut atlas = sample_auto_tile_brush_atlas();
    atlas
        .auto_tile_groups
        .get_mut("terrain")
        .expect("terrain group should exist")
        .preview_tile = Some("missing_preview".to_string());

    let brush_entries = crate::ui::editor_ui::build_map_editor_brush_entries(&atlas);
    let terrain = brush_entries
        .iter()
        .find(|entry| entry.id == "terrain")
        .expect("auto-tile group should be exposed as a brush entry");

    assert_eq!(terrain.preview_tile_id.as_deref(), Some("grass_corner"));
}

#[test]
fn build_map_editor_brush_entries_use_import_source_name_for_auto_tile_labels() {
    let mut atlas = sample_auto_tile_brush_atlas();
    atlas
        .imported_auto_tiles
        .push(toki_core::assets::atlas::ImportedAutoTile {
            source_path: PathBuf::from("assets/sprites/AutoTile_Grass.json"),
            group_name: "terrain".to_string(),
            tile_names: vec!["grass_center".to_string(), "grass_corner".to_string()],
        });

    let brush_entries = crate::ui::editor_ui::build_map_editor_brush_entries(&atlas);
    let terrain = brush_entries
        .iter()
        .find(|entry| entry.id == "terrain")
        .expect("imported auto-tile group should be exposed as a brush entry");

    assert_eq!(terrain.id, "terrain");
    assert_eq!(terrain.display_label, "[A] AutoTile_Grass");
}

#[test]
fn available_map_editor_auto_tile_sources_discovers_compatible_and_incompatible_groups() {
    let temp_dir = tempdir().expect("temp dir should exist");
    let mut ui = setup_auto_tile_composition_ui(temp_dir.path());

    write_test_sprite_atlas(
        temp_dir.path(),
        "AutoGrass.json",
        &sample_auto_tile_brush_atlas(),
    );
    write_test_sprite_atlas(temp_dir.path(), "Plain.json", &sample_plain_brush_atlas());
    let mut mismatch = sample_auto_tile_brush_atlas();
    mismatch.tile_size = UVec2::new(16, 16);
    write_test_sprite_atlas(temp_dir.path(), "LargeAuto.json", &mismatch);

    let tilemap = crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .expect("draft")
        .tilemap
        .clone();
    let sources = crate::ui::editor_ui::available_map_editor_auto_tile_sources(
        &mut ui,
        temp_dir.path(),
        &tilemap,
    );

    assert_eq!(sources.len(), 2, "plain atlases should be excluded");
    let compatible = sources
        .iter()
        .find(|source| source.atlas_file_name == "AutoGrass.json")
        .expect("compatible autotile source");
    assert!(compatible.disabled_reason.is_none());

    let incompatible = sources
        .iter()
        .find(|source| source.atlas_file_name == "LargeAuto.json")
        .expect("mismatched autotile source");
    assert!(incompatible
        .disabled_reason
        .as_deref()
        .is_some_and(|reason| reason.contains("Tile size mismatch")));
}

#[test]
fn add_auto_tile_to_map_tileset_updates_modified_tileset_and_pending_sync() {
    let temp_dir = tempdir().expect("temp dir should exist");
    let mut ui = setup_auto_tile_composition_ui(temp_dir.path());
    write_test_sprite_atlas(
        temp_dir.path(),
        "AutoGrass.json",
        &sample_auto_tile_brush_atlas(),
    );

    let tilemap = crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .expect("draft")
        .tilemap
        .clone();
    let source_id = crate::ui::editor_ui::available_map_editor_auto_tile_sources(
        &mut ui,
        temp_dir.path(),
        &tilemap,
    )
    .into_iter()
    .find(|source| source.disabled_reason.is_none())
    .expect("addable source")
    .id;

    assert!(crate::ui::editor_ui::add_auto_tile_to_map_tileset(
        &mut ui,
        temp_dir.path(),
        &source_id,
    ));
    assert!(!crate::ui::editor_ui::add_auto_tile_to_map_tileset(
        &mut ui,
        temp_dir.path(),
        &source_id,
    ));

    let entry_id = toki_core::assets::tileset::TileSetMeta::build_entry_id(
        "AutoGrass.json",
        toki_core::assets::tileset::TileSetEntryKind::AutoTileGroup,
        "terrain",
    );
    let state = crate::ui::editor_context::map_state(&ui);
    let entry = state
        .modified_tileset
        .as_ref()
        .and_then(|tileset| tileset.entries.get(&entry_id))
        .expect("added autotile entry");
    assert_eq!(entry.atlas_name, "AutoGrass.json");
    assert_eq!(entry.source_name, "terrain");
    assert_eq!(entry.display_name.as_deref(), Some("AutoGrass"));
    assert!(state.pending_tileset_sync.is_some());
    assert!(state.dirty);
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    assert!(ui.undo());
    assert!(crate::ui::editor_context::map_state(&ui)
        .modified_tileset
        .as_ref()
        .unwrap()
        .entries
        .is_empty());
    assert!(ui.redo());
    assert!(crate::ui::editor_context::map_state(&ui)
        .modified_tileset
        .as_ref()
        .unwrap()
        .entries
        .contains_key(&entry_id));
}

#[test]
fn rename_map_auto_tile_display_name_only_updates_label() {
    let temp_dir = tempdir().expect("temp dir should exist");
    let mut ui = setup_auto_tile_composition_ui(temp_dir.path());
    let entry_id = toki_core::assets::tileset::TileSetMeta::build_entry_id(
        "AutoGrass.json",
        toki_core::assets::tileset::TileSetEntryKind::AutoTileGroup,
        "terrain",
    );
    crate::ui::editor_context::map_state_mut(&mut ui)
        .modified_tileset
        .as_mut()
        .expect("tileset")
        .entries
        .insert(
            entry_id.clone(),
            toki_core::assets::tileset::TileSetEntry {
                atlas_name: "AutoGrass.json".to_string(),
                kind: toki_core::assets::tileset::TileSetEntryKind::AutoTileGroup,
                source_name: "terrain".to_string(),
                display_name: Some("Old".to_string()),
            },
        );

    assert!(crate::ui::editor_ui::rename_map_auto_tile_display_name(
        &mut ui,
        temp_dir.path(),
        &entry_id,
        " Meadow ",
    ));

    let entry = crate::ui::editor_context::map_state(&ui)
        .modified_tileset
        .as_ref()
        .and_then(|tileset| tileset.entries.get(&entry_id))
        .expect("renamed entry");
    assert_eq!(entry.display_name.as_deref(), Some("Meadow"));
    assert_eq!(entry.atlas_name, "AutoGrass.json");
    assert_eq!(entry.source_name, "terrain");
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    assert!(ui.undo());
    let state = crate::ui::editor_context::map_state(&ui);
    assert_eq!(
        state.modified_tileset.as_ref().unwrap().entries[&entry_id]
            .display_name
            .as_deref(),
        Some("Old")
    );
    assert!(ui.redo());
    let update = crate::ui::editor_ui::take_pending_map_editor_tileset_sync(&mut ui).unwrap();
    assert_eq!(
        update.entries[&entry_id].display_name.as_deref(),
        Some("Meadow")
    );
}

#[test]
fn remove_auto_tile_from_map_tileset_clears_used_cells_across_layers() {
    let temp_dir = tempdir().expect("temp dir should exist");
    let mut ui = setup_auto_tile_composition_ui(temp_dir.path());
    let entry_id = toki_core::assets::tileset::TileSetMeta::build_entry_id(
        "AutoGrass.json",
        toki_core::assets::tileset::TileSetEntryKind::AutoTileGroup,
        "terrain",
    );
    crate::ui::editor_context::map_state_mut(&mut ui)
        .modified_tileset
        .as_mut()
        .expect("tileset")
        .entries
        .insert(
            entry_id.clone(),
            toki_core::assets::tileset::TileSetEntry {
                atlas_name: "AutoGrass.json".to_string(),
                kind: toki_core::assets::tileset::TileSetEntryKind::AutoTileGroup,
                source_name: "terrain".to_string(),
                display_name: Some("AutoGrass".to_string()),
            },
        );
    {
        let draft = &mut crate::ui::editor_context::map_state_mut(&mut ui)
            .draft
            .as_mut()
            .expect("draft")
            .tilemap;
        draft.layers[0].tiles[0] = entry_id.clone();
        draft.layers[1].tiles[3] = entry_id.clone();
    }

    crate::ui::editor_context::map_state_mut(&mut ui).selected_tile = Some(entry_id.clone());
    assert!(!crate::ui::editor_ui::remove_auto_tile_from_map_tileset(
        &mut ui,
        temp_dir.path(),
        &entry_id,
        false,
    ));
    assert!(!crate::ui::editor_context::map_state(&ui).history.can_undo());
    assert!(crate::ui::editor_ui::remove_auto_tile_from_map_tileset(
        &mut ui,
        temp_dir.path(),
        &entry_id,
        true,
    ));

    let state = crate::ui::editor_context::map_state(&ui);
    let draft = &state.draft.as_ref().expect("draft").tilemap;
    assert_eq!(draft.layers[0].tiles[0], "");
    assert_eq!(draft.layers[1].tiles[3], "");
    assert_eq!(
        crate::ui::editor_ui::auto_tile_entry_usage_count(draft, &entry_id),
        0
    );
    assert!(state
        .modified_tileset
        .as_ref()
        .is_some_and(|tileset| !tileset.entries.contains_key(&entry_id)));
    assert!(state.pending_tilemap_sync.is_some());
    assert!(state.pending_tileset_sync.is_some());
    assert!(state.history.can_undo());

    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    assert!(ui.undo());
    let restored = crate::ui::editor_context::map_state(&ui);
    let tileset = restored.modified_tileset.as_ref().unwrap();
    assert!(
        tileset.entries.contains_key(&entry_id),
        "restored a dangling cell reference"
    );
    assert_eq!(restored.selected_tile.as_ref(), Some(&entry_id));
    let tilemap = &restored.draft.as_ref().unwrap().tilemap;
    assert_eq!(tilemap.layers[0].tiles[0], entry_id);
    assert_eq!(tilemap.layers[1].tiles[3], entry_id);
    assert!(restored
        .pending_tileset_sync
        .as_ref()
        .unwrap()
        .entries
        .contains_key(&entry_id));
    assert!(ui.redo());
    let removed = crate::ui::editor_context::map_state(&ui);
    assert!(!removed
        .modified_tileset
        .as_ref()
        .unwrap()
        .entries
        .contains_key(&entry_id));
    assert_ne!(removed.selected_tile.as_ref(), Some(&entry_id));
    assert_eq!(
        removed.draft.as_ref().unwrap().tilemap.layers[1].tiles[3],
        ""
    );
}

#[test]
fn map_editor_defaults_to_drag_tool() {
    let ui = EditorUI::new();
    assert_eq!(
        crate::ui::editor_context::map_state(&ui).tool,
        super::MapEditorTool::Drag
    );
    assert_eq!(
        crate::ui::editor_context::map_state(&ui).brush_size_tiles,
        1
    );
    assert!(crate::ui::editor_context::map_state(&ui)
        .selected_tile_info
        .is_none());
}

#[test]
fn pick_map_editor_tile_sets_selected_tile_and_switches_back_to_brush() {
    let mut ui = EditorUI::new();
    crate::ui::editor_context::map_state_mut(&mut ui).tool = super::MapEditorTool::PickTile;

    crate::ui::editor_ui::pick_map_editor_tile(&mut ui, "water".to_string());

    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui)
            .selected_tile
            .as_deref(),
        Some("water")
    );
    assert_eq!(
        crate::ui::editor_context::map_state_mut(&mut ui).tool,
        super::MapEditorTool::Brush
    );
}

#[test]
fn map_editor_undo_and_redo_round_trip_a_draft_edit() {
    let mut ui = EditorUI::new();
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "draft_map".to_string(),
            tilemap: toki_core::assets::tilemap::TileMap {
                size: glam::UVec2::new(2, 2),
                tile_size: glam::UVec2::new(8, 8),
                tileset: std::path::PathBuf::from("terrain.json"),
                layers: vec![toki_core::assets::tilemap::TileLayer::new(
                    "ground",
                    vec!["grass".to_string(); 4],
                )],
            },
        },
    );

    let before = crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .expect("draft should exist")
        .tilemap
        .clone();
    let mut after = before.clone();
    after.tiles_mut()[0] = "water".to_string();

    crate::ui::editor_ui::begin_map_editor_edit(&mut ui, &before);
    assert!(crate::ui::editor_ui::finish_map_editor_edit(
        &mut ui, &after
    ));
    assert!(ui.can_undo());

    assert!(ui.undo());
    let undone = crate::ui::editor_ui::take_pending_map_editor_tilemap_sync(&mut ui)
        .expect("undo should queue a tilemap sync");
    assert_eq!(undone.tiles()[0], "grass");

    assert!(ui.redo());
    let redone = crate::ui::editor_ui::take_pending_map_editor_tilemap_sync(&mut ui)
        .expect("redo should queue a tilemap sync");
    assert_eq!(redone.tiles()[0], "water");
}

#[test]
fn map_editor_can_undo_prefers_map_history_when_map_editor_tab_is_active() {
    let mut ui = EditorUI::new();
    assert!(ui.execute_command(EditorCommand::add_entity(
        "Main Scene",
        sample_entity(1, IVec2::new(0, 0))
    )));
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    assert!(!ui.can_undo());

    crate::ui::editor_ui::set_map_editor_draft(
        &mut ui,
        MapEditorDraft {
            name: "draft_map".to_string(),
            tilemap: toki_core::assets::tilemap::TileMap {
                size: glam::UVec2::new(1, 1),
                tile_size: glam::UVec2::new(8, 8),
                tileset: std::path::PathBuf::from("terrain.json"),
                layers: vec![toki_core::assets::tilemap::TileLayer::new(
                    "ground",
                    vec!["grass".to_string()],
                )],
            },
        },
    );
    let before = crate::ui::editor_context::map_state_mut(&mut ui)
        .draft
        .as_ref()
        .unwrap()
        .tilemap
        .clone();
    let mut after = before.clone();
    after.tiles_mut()[0] = "water".to_string();
    crate::ui::editor_ui::begin_map_editor_edit(&mut ui, &before);
    assert!(crate::ui::editor_ui::finish_map_editor_edit(
        &mut ui, &after
    ));

    assert!(ui.can_undo());
    assert!(ui.undo());
    assert!(crate::ui::editor_ui::take_pending_map_editor_tilemap_sync(&mut ui).is_some());
}

// =============================================================================
// UIVisibilityState regression tests
// =============================================================================

#[test]
fn editor_ui_default_visibility_flags() {
    let ui = EditorUI::new();

    // Default visibility settings
    assert!(
        ui.visibility.show_hierarchy,
        "hierarchy panel should be visible by default"
    );
    assert!(
        ui.visibility.show_inspector,
        "inspector panel should be visible by default"
    );
    assert!(
        ui.visibility.show_maps,
        "maps panel should be visible by default"
    );
    assert!(
        ui.visibility.show_console,
        "console panel should be visible by default"
    );

    // Non-default visibility settings
    assert!(
        !ui.visibility.show_runtime_entities,
        "runtime entities should be hidden by default"
    );
    assert!(
        !ui.visibility.should_exit,
        "should_exit should be false by default"
    );
    assert!(
        !ui.visibility.create_test_entities,
        "create_test_entities should be false by default"
    );
}

#[test]
fn apply_config_sets_visibility_flags() {
    use crate::config::EditorConfig;

    let mut ui = EditorUI::new();

    // Create config with inverted visibility
    let mut config = EditorConfig::default();
    config.editor_settings.panels.hierarchy_visible = false;
    config.editor_settings.panels.inspector_visible = false;
    config.editor_settings.panels.console_visible = false;

    ui.apply_config(&config);

    assert!(
        !ui.visibility.show_hierarchy,
        "hierarchy visibility should match config"
    );
    assert!(
        !ui.visibility.show_inspector,
        "inspector visibility should match config"
    );
    assert!(
        !ui.visibility.show_console,
        "console visibility should match config"
    );
}

#[test]
fn apply_config_preserves_non_config_visibility_flags() {
    use crate::config::EditorConfig;

    let mut ui = EditorUI::new();
    ui.visibility.show_runtime_entities = true;
    ui.visibility.should_exit = true;
    ui.visibility.create_test_entities = true;

    let config = EditorConfig::default();
    ui.apply_config(&config);

    // These flags are not controlled by config and should be preserved
    assert!(
        ui.visibility.show_runtime_entities,
        "show_runtime_entities should be preserved"
    );
    assert!(ui.visibility.should_exit, "should_exit should be preserved");
    assert!(
        ui.visibility.create_test_entities,
        "create_test_entities should be preserved"
    );
}

// =============================================================================
// PlacementState regression tests
// =============================================================================

#[test]
fn placement_mode_default_is_inactive() {
    let ui = EditorUI::new();

    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .kind
        .is_none());
    assert!(!crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_in_placement_mode());
    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .entity_definition()
        .is_none());
    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .preview_position
        .is_none());
    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .preview_cached_frame
        .is_none());
    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .preview_valid
        .is_none());
    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .entity_move_drag
        .is_none());
    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .marquee_selection
        .is_none());
}

#[test]
fn enter_placement_mode_sets_mode_and_definition() {
    let mut ui = EditorUI::new();

    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .enter_placement_mode("player".to_string());

    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .kind
            .is_some()
    );
    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_in_placement_mode());
    assert_eq!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .entity_definition(),
        Some("player")
    );
}

#[test]
fn exit_placement_mode_clears_all_placement_state() {
    let mut ui = EditorUI::new();

    // Setup placement mode with various state
    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .enter_placement_mode("player".to_string());
    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .preview_position = Some(glam::Vec2::new(10.0, 20.0));
    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .preview_valid = Some(true);

    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .exit_placement_mode();

    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .kind
            .is_none()
    );
    assert!(!crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_in_placement_mode());
    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .entity_definition()
            .is_none()
    );
    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .preview_position
            .is_none()
    );
    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .preview_cached_frame
            .is_none()
    );
    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .preview_valid
            .is_none()
    );
    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .entity_move_drag
            .is_none()
    );
    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .marquee_selection
            .is_none()
    );
}

#[test]
fn entity_move_drag_lifecycle() {
    use super::EntityMoveDragState;

    let mut ui = EditorUI::new();
    assert!(!crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_entity_move_drag_active());

    let drag_state = EntityMoveDragState {
        scene_name: "Main Scene".to_string(),
        entity: sample_entity(1, IVec2::new(10, 20)),
        dragged_entities: vec![],
        grab_offset: glam::Vec2::new(5.0, 5.0),
    };
    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .begin_entity_move_drag(drag_state);

    assert!(crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_entity_move_drag_active());
    assert!(
        crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
            .placement
            .entity_move_drag
            .is_some()
    );

    // exit_placement_mode also clears drag
    crate::ui::editor_context::scene_viewport_context_mut(&mut ui)
        .placement
        .exit_placement_mode();
    assert!(!crate::ui::editor_context::scene_viewport_context(&ui)
        .placement
        .is_entity_move_drag_active());
}

// =============================================================================
// ProjectEditorState regression tests
// =============================================================================

#[test]
fn project_editor_state_defaults() {
    let ui = EditorUI::new();

    assert!(ui.project.pending_request.is_none());
    assert!(!ui.project.show_new_project_dialog);
    assert!(!ui.project.background_task_running);
    assert!(!ui.project.cancel_background_task_requested);

    // Other project state defaults
    assert_eq!(ui.project.new_project_name, "NewProject");
    assert!(ui.project.new_project_parent_directory.is_none());
    assert!(ui.project.new_project_submit_requested.is_none());
    assert!(ui.project.background_task_status.is_none());
    assert!(ui.project.window_title.is_some());
}

#[test]
fn project_editor_state_pending_request_round_trips() {
    let mut ui = EditorUI::new();
    ui.project.request(ProjectRequest::SaveProject);
    assert_eq!(
        ui.project.pending_request,
        Some(ProjectRequest::SaveProject)
    );
    assert_eq!(ui.project.take_request(), Some(ProjectRequest::SaveProject));
    assert_eq!(ui.project.take_request(), None);
    assert!(ui.project.pending_request.is_none());
}

#[test]
fn begin_new_project_dialog_sets_up_dialog_state() {
    use crate::project::ProjectTemplateKind;
    use std::path::PathBuf;

    let mut ui = EditorUI::new();

    ui.begin_new_project_dialog(
        ProjectTemplateKind::TopDownStarter,
        Some(PathBuf::from("/home/user/projects")),
        "MyGame".to_string(),
    );

    assert!(ui.project.show_new_project_dialog);
    assert_eq!(
        ui.project.new_project_template,
        ProjectTemplateKind::TopDownStarter
    );
    assert_eq!(
        ui.project.new_project_parent_directory.as_deref(),
        Some(std::path::Path::new("/home/user/projects"))
    );
    assert_eq!(ui.project.new_project_name, "MyGame");
}

#[test]
fn submit_new_project_request_creates_request_and_closes_dialog() {
    use crate::project::ProjectTemplateKind;
    use std::path::PathBuf;

    let mut ui = EditorUI::new();
    ui.project.show_new_project_dialog = true;
    ui.project.new_project_template = ProjectTemplateKind::Empty;
    ui.project.new_project_parent_directory = Some(PathBuf::from("/home/user"));
    ui.project.new_project_name = "TestProject".to_string();

    ui.submit_new_project_request();

    assert!(
        !ui.project.show_new_project_dialog,
        "dialog should close after submit"
    );
    let request = ui
        .project
        .new_project_submit_requested
        .as_ref()
        .expect("request should exist");
    assert_eq!(request.name, "TestProject");
    assert_eq!(request.parent_path, PathBuf::from("/home/user"));
    assert_eq!(request.template, ProjectTemplateKind::Empty);
}

#[test]
fn submit_new_project_request_requires_parent_directory() {
    let mut ui = EditorUI::new();
    ui.project.new_project_name = "TestProject".to_string();
    ui.project.new_project_parent_directory = None;

    ui.submit_new_project_request();

    assert!(
        ui.project.new_project_submit_requested.is_none(),
        "should not create request without parent"
    );
}

#[test]
fn submit_new_project_request_requires_non_empty_name() {
    use std::path::PathBuf;

    let mut ui = EditorUI::new();
    ui.project.new_project_parent_directory = Some(PathBuf::from("/home/user"));
    ui.project.new_project_name = "   ".to_string(); // whitespace only

    ui.submit_new_project_request();

    assert!(
        ui.project.new_project_submit_requested.is_none(),
        "should not create request with empty name"
    );
}

#[test]
fn map_load_request_stores_scene_and_map_name() {
    use super::MapLoadRequest;

    let request = MapLoadRequest {
        scene_name: "overworld".to_string(),
        map_name: "forest".to_string(),
    };

    assert_eq!(request.scene_name, "overworld");
    assert_eq!(request.map_name, "forest");
}

#[test]
fn map_editor_load_requested_uses_struct_instead_of_tuple() {
    use super::MapLoadRequest;

    let mut ui = EditorUI::new();
    assert!(crate::ui::editor_context::map_state_mut(&mut ui)
        .load_requested
        .is_none());

    crate::ui::editor_context::map_state_mut(&mut ui).load_requested = Some(MapLoadRequest {
        scene_name: "main_scene".to_string(),
        map_name: "town_map".to_string(),
    });

    let request = crate::ui::editor_context::map_state_mut(&mut ui)
        .load_requested
        .as_ref()
        .unwrap();
    assert_eq!(request.scene_name, "main_scene");
    assert_eq!(request.map_name, "town_map");
}

#[test]
fn toolbox_tab_default_is_decorations() {
    use super::ToolboxTab;
    assert_eq!(ToolboxTab::default(), ToolboxTab::Decorations);
}

#[test]
fn toolbox_tab_all_covers_required_kinds() {
    use super::ToolboxTab;
    // Exhaustive match ensures compile failure if a variant is added without updating ALL
    for tab in ToolboxTab::ALL {
        match tab {
            ToolboxTab::Creatures
            | ToolboxTab::Humans
            | ToolboxTab::Items
            | ToolboxTab::Decorations => {}
        }
    }
    assert_eq!(ToolboxTab::ALL.len(), 4);
}

#[test]
fn toolbox_tab_labels_are_nonempty() {
    use super::ToolboxTab;
    for tab in ToolboxTab::ALL {
        assert!(!tab.label().is_empty());
    }
}

// --- Layer operation tests ---

fn layer_test_draft() -> MapEditorDraft {
    MapEditorDraft {
        name: "test_map".to_string(),
        tilemap: toki_core::assets::tilemap::TileMap {
            size: glam::UVec2::new(2, 2),
            tile_size: glam::UVec2::new(8, 8),
            tileset: std::path::PathBuf::from("terrain.json"),
            layers: vec![toki_core::assets::tilemap::TileLayer::new(
                "ground",
                vec!["grass".to_string(); 4],
            )],
        },
    }
}

fn setup_layer_test() -> EditorUI {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(&mut ui, layer_test_draft());
    ui
}

fn resize_test_draft() -> MapEditorDraft {
    let mut ground = toki_core::assets::tilemap::TileLayer::new(
        "ground",
        ["a", "b", "c", "d", "e", "f", "g", "h", "i"]
            .into_iter()
            .map(str::to_string)
            .collect(),
    );
    ground.visible = false;
    ground.collision_enabled = true;
    ground.above_entities = true;
    ground.collision_overrides.insert(4, true);

    let detail = toki_core::assets::tilemap::TileLayer {
        name: "detail".to_string(),
        tiles: ["j", "k", "l", "m", "n", "o", "p", "q", "r"]
            .into_iter()
            .map(str::to_string)
            .collect(),
        visible: true,
        collision_enabled: false,
        above_entities: false,
        collision_overrides: HashMap::new(),
    };

    MapEditorDraft {
        name: "resize_map".to_string(),
        tilemap: toki_core::assets::tilemap::TileMap {
            size: glam::UVec2::new(3, 3),
            tile_size: glam::UVec2::new(8, 8),
            tileset: std::path::PathBuf::from("terrain.json"),
            layers: vec![ground, detail],
        },
    }
}

#[test]
fn add_layer_increases_count_and_sets_active() {
    let mut ui = setup_layer_test();
    crate::ui::editor_ui::add_layer_to_map(&mut ui, "detail");

    let state = crate::ui::editor_context::map_state(&ui);
    let draft = state.draft.as_ref().expect("draft");
    assert_eq!(draft.tilemap.layers.len(), 2);
    assert_eq!(draft.tilemap.layers[1].name, "detail");
    assert_eq!(draft.tilemap.layers[1].tiles.len(), 4);
    assert!(draft.tilemap.layers[1].tiles.iter().all(|t| t.is_empty()));
    assert_eq!(state.active_layer, 1);
    assert!(state.pending_tilemap_sync.is_some());
}

#[test]
fn remove_layer_decreases_count_and_clamps_active() {
    let mut ui = setup_layer_test();
    crate::ui::editor_ui::add_layer_to_map(&mut ui, "detail");
    crate::ui::editor_ui::set_active_layer(&mut ui, 1);
    crate::ui::editor_ui::remove_layer_from_map(&mut ui, 1);

    let state = crate::ui::editor_context::map_state(&ui);
    let draft = state.draft.as_ref().expect("draft");
    assert_eq!(draft.tilemap.layers.len(), 1);
    assert_eq!(state.active_layer, 0);
}

#[test]
fn remove_last_layer_is_rejected() {
    let mut ui = setup_layer_test();
    let before_layers = crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .unwrap()
        .tilemap
        .layers
        .len();
    crate::ui::editor_ui::remove_layer_from_map(&mut ui, 0);

    let after_layers = crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .unwrap()
        .tilemap
        .layers
        .len();
    assert_eq!(before_layers, after_layers);
}

#[test]
fn move_layer_reorders_and_tracks_active() {
    let mut ui = setup_layer_test();
    crate::ui::editor_ui::add_layer_to_map(&mut ui, "detail");
    crate::ui::editor_ui::set_active_layer(&mut ui, 0);
    crate::ui::editor_ui::move_layer(&mut ui, 0, 1);

    let state = crate::ui::editor_context::map_state(&ui);
    let draft = state.draft.as_ref().expect("draft");
    assert_eq!(draft.tilemap.layers[0].name, "detail");
    assert_eq!(draft.tilemap.layers[1].name, "ground");
    assert_eq!(state.active_layer, 1);
}

#[test]
fn toggle_visibility_flips_flag_and_syncs_without_undo() {
    let mut ui = setup_layer_test();
    assert!(
        crate::ui::editor_context::map_state(&ui)
            .draft
            .as_ref()
            .unwrap()
            .tilemap
            .layers[0]
            .visible
    );

    crate::ui::editor_ui::toggle_layer_visibility(&mut ui, 0);

    let state = crate::ui::editor_context::map_state(&ui);
    assert!(!state.draft.as_ref().unwrap().tilemap.layers[0].visible);
    assert!(state.pending_tilemap_sync.is_some());
    // Visibility toggle does NOT push undo
    assert!(!state.history.can_undo());
}

#[test]
fn toggle_above_entities_pushes_undo() {
    let mut ui = setup_layer_test();
    crate::ui::editor_ui::toggle_layer_above_entities(&mut ui, 0);

    let state = crate::ui::editor_context::map_state(&ui);
    assert!(state.draft.as_ref().unwrap().tilemap.layers[0].above_entities);
    assert!(state.history.can_undo());
}

#[test]
fn set_active_layer_clamps_to_bounds() {
    let mut ui = setup_layer_test();
    crate::ui::editor_ui::set_active_layer(&mut ui, 99);

    let state = crate::ui::editor_context::map_state(&ui);
    assert_eq!(state.active_layer, 0); // only 1 layer, max index is 0
}

#[test]
fn begin_resize_map_dialog_resets_fields() {
    let mut ui = setup_layer_test();
    {
        let state = crate::ui::editor_context::map_state_mut(&mut ui);
        state.resize_add_all = 3;
        state.resize_remove_west = 2;
    }

    crate::ui::editor_ui::begin_resize_map_dialog(&mut ui);

    let state = crate::ui::editor_context::map_state(&ui);
    assert!(state.show_resize_map_dialog);
    assert_eq!(state.resize_add_all, 0);
    assert_eq!(state.resize_remove_west, 0);
    assert_eq!(state.resize_add_north, 0);
    assert_eq!(state.resize_remove_south, 0);
}

#[test]
fn resize_map_expand_west_and_north_shifts_layers_and_collision_overrides() {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(&mut ui, resize_test_draft());

    assert!(crate::ui::editor_ui::resize_map(
        &mut ui,
        crate::ui::editor_ui::MapResizeSpec {
            add_north: 1,
            add_west: 1,
            ..Default::default()
        },
    ));

    let state = crate::ui::editor_context::map_state(&ui);
    let tilemap = &state.draft.as_ref().expect("draft").tilemap;
    assert_eq!(tilemap.size, UVec2::new(4, 4));
    assert_eq!(tilemap.layers[0].tiles[0], "");
    assert_eq!(tilemap.layers[0].tiles[5], "a");
    assert_eq!(tilemap.layers[1].tiles[5], "j");
    assert_eq!(tilemap.layers[0].tiles[10], "e");
    assert_eq!(tilemap.layers[0].collision_overrides.get(&10), Some(&true));
    assert!(!tilemap.layers[0].visible);
    assert!(tilemap.layers[0].collision_enabled);
    assert!(tilemap.layers[0].above_entities);
    assert!(state.pending_tilemap_sync.is_some());
    assert!(state.history.can_undo());
}

#[test]
fn resize_map_shrink_all_sides_keeps_center_tile() {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(&mut ui, resize_test_draft());

    assert!(crate::ui::editor_ui::resize_map(
        &mut ui,
        crate::ui::editor_ui::MapResizeSpec {
            remove_north: 1,
            remove_east: 1,
            remove_south: 1,
            remove_west: 1,
            ..Default::default()
        },
    ));

    let tilemap = &crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .expect("draft")
        .tilemap;
    assert_eq!(tilemap.size, UVec2::new(1, 1));
    assert_eq!(tilemap.layers[0].tiles, vec!["e".to_string()]);
    assert_eq!(tilemap.layers[1].tiles, vec!["n".to_string()]);
    assert_eq!(tilemap.layers[0].collision_overrides.get(&0), Some(&true));
}

#[test]
fn resize_map_combined_add_and_remove_repositions_content() {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(&mut ui, resize_test_draft());

    assert!(crate::ui::editor_ui::resize_map(
        &mut ui,
        crate::ui::editor_ui::MapResizeSpec {
            remove_west: 1,
            add_east: 2,
            remove_south: 1,
            ..Default::default()
        },
    ));

    let tilemap = &crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .expect("draft")
        .tilemap;
    assert_eq!(tilemap.size, UVec2::new(4, 2));
    assert_eq!(
        tilemap.layers[0].tiles,
        vec![
            "b".to_string(),
            "c".to_string(),
            "".to_string(),
            "".to_string(),
            "e".to_string(),
            "f".to_string(),
            "".to_string(),
            "".to_string(),
        ]
    );
    assert_eq!(tilemap.layers[0].collision_overrides.get(&4), Some(&true));
}

#[test]
fn resize_map_rejects_invalid_result_size() {
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::set_map_editor_draft(&mut ui, resize_test_draft());
    let before = crate::ui::editor_context::map_state(&ui)
        .draft
        .as_ref()
        .expect("draft")
        .tilemap
        .clone();

    assert!(!crate::ui::editor_ui::resize_map(
        &mut ui,
        crate::ui::editor_ui::MapResizeSpec {
            remove_north: 3,
            remove_south: 1,
            ..Default::default()
        },
    ));

    let state = crate::ui::editor_context::map_state(&ui);
    assert_eq!(state.draft.as_ref().expect("draft").tilemap, before);
    assert!(state.pending_tilemap_sync.is_none());
}

#[test]
fn resize_map_undo_and_redo_round_trip() {
    let mut ui = EditorUI::new();
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    crate::ui::editor_ui::set_map_editor_draft(&mut ui, resize_test_draft());

    assert!(crate::ui::editor_ui::resize_map(
        &mut ui,
        crate::ui::editor_ui::MapResizeSpec {
            add_east: 2,
            add_south: 1,
            ..Default::default()
        },
    ));
    assert!(ui.can_undo());

    assert!(ui.undo());
    let undone = crate::ui::editor_ui::take_pending_map_editor_tilemap_sync(&mut ui)
        .expect("undo should queue tilemap sync");
    assert_eq!(undone.size, UVec2::new(3, 3));

    assert!(ui.redo());
    let redone = crate::ui::editor_ui::take_pending_map_editor_tilemap_sync(&mut ui)
        .expect("redo should queue tilemap sync");
    assert_eq!(redone.size, UVec2::new(5, 4));
}

#[test]
fn graph_sync_preserves_a_detached_node_when_executable_rules_change() {
    let mut ui = EditorUI::new();
    let mut rules: RuleSet = serde_json::from_str(
        r#"{"rules":[{"id":"gate","trigger":"OnStart","actions":[{"ClearFlag":{"flag":"B"}}]}]}"#,
    )
    .unwrap();
    let mut graph = RuleGraph::from_rule_set(&rules);
    let id = graph.add_condition_node(RuleCondition::Always).unwrap();
    crate::ui::editor_ui::set_rule_graph_for_scene(&mut ui, "pond".into(), graph);
    rules.rules[0].priority = 17;
    crate::ui::editor_ui::sync_rule_graph_with_rule_set(&mut ui, "pond", &rules);
    let live = crate::ui::editor_ui::rule_graph_for_scene(&ui, "pond").unwrap();
    assert!(
        live.nodes.iter().any(|node| node.id == id),
        "detached node lost"
    );
    assert_eq!(live.to_rule_set().unwrap(), rules);
}

#[test]
fn local_history_exhaustion_never_consumes_scene_commands_in_either_direction() {
    use super::CenterPanelTab;
    use crate::editor_services::commands;
    for tab in [CenterPanelTab::MapEditor, CenterPanelTab::SpriteEditor] {
        let mut ui = EditorUI::new();
        let mut project = Project::new("history".into(), Default::default());
        let add = EditorCommand::add_entity("Main Scene", sample_entity(42, IVec2::ZERO));
        assert!(commands::execute_with_project(&mut ui, &mut project, add));
        ui.set_active_tab(tab);
        assert!(!commands::can_undo(&ui));
        assert!(!commands::undo(&mut ui, Some(&mut project)));
        assert!(!commands::undo(&mut ui, None));
        assert!(ui.get_scene("Main Scene").unwrap().entity(42).is_some());
        ui.set_active_tab(CenterPanelTab::SceneViewport);
        assert!(commands::can_undo(&ui) && commands::undo(&mut ui, None));
        ui.set_active_tab(tab);
        assert!(!commands::can_redo(&ui));
        assert!(!commands::redo(&mut ui, Some(&mut project)));
        assert!(!commands::redo(&mut ui, None));
        assert!(ui.get_scene("Main Scene").unwrap().entity(42).is_none());
        ui.set_active_tab(CenterPanelTab::SceneViewport);
        assert!(commands::can_redo(&ui) && commands::redo(&mut ui, Some(&mut project)));
        assert!(ui.get_scene("Main Scene").unwrap().entity(42).is_some());
    }
}

#[test]
fn a_finished_stroke_survives_layer_commands_resize_and_local_history() {
    use crate::ui::{editor_context::map_state, editor_ui as editor};
    let mut ui = setup_layer_test();
    ui.set_active_tab(super::CenterPanelTab::MapEditor);
    let mut live = layer_test_draft().tilemap;
    editor::begin_map_editor_edit(&mut ui, &live);
    use crate::ui::interactions::MapPaintInteraction as Paint;
    let pos = UVec2::new(1, 0);
    assert!(Paint::paint_brush(&mut live, 0, pos, "stone", 1));
    assert!(Paint::stamp_collision_override(&mut live, 0, pos, true));
    assert!(editor::finish_map_editor_edit(&mut ui, &live));
    editor::add_layer_to_map(&mut ui, "plants");
    let layered = editor::take_pending_map_editor_tilemap_sync(&mut ui).unwrap();
    assert_eq!(layered.layers[0], live.layers[0]);
    editor::toggle_layer_visibility(&mut ui, 1);
    assert!(editor::resize_map(
        &mut ui,
        editor::MapResizeSpec {
            add_east: 1,
            ..Default::default()
        }
    ));
    let resized = editor::take_pending_map_editor_tilemap_sync(&mut ui).unwrap();
    assert_eq!(&resized.layers[0].tiles[1], "stone");
    assert_eq!(resized.layers[0].collision_overrides.get(&1), Some(&true));
    assert!(!resized.layers[1].visible);
    // Visibility alone does not consume an undo step. Undo the resize and added layer.
    for _ in 0..2 {
        assert!(ui.undo());
    }
    assert_eq!(map_state(&ui).active_layer, 0);
    assert_eq!(
        editor::take_pending_map_editor_tilemap_sync(&mut ui).unwrap(),
        live
    );
    for _ in 0..2 {
        assert!(ui.redo());
    }
    assert_eq!(
        editor::take_pending_map_editor_tilemap_sync(&mut ui).unwrap(),
        resized
    );
}

#[test]
fn a_new_map_request_does_not_replace_a_dirty_working_map() {
    use crate::ui::{editor_context::map_state, editor_ui as editor};
    let mut ui = setup_layer_test();
    editor::begin_new_map_dialog(&mut ui);
    editor::submit_new_map_request(&mut ui);
    assert!(map_state(&ui).new_map_requested.is_none());
    assert_eq!(map_state(&ui).draft, Some(layer_test_draft()));
    assert!(map_state(&ui).dirty);
    assert!(ui
        .project
        .error
        .as_ref()
        .is_some_and(|msg| msg.contains("Save")));
}
