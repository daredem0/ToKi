//! Open the supplied games through the real editor, then execute the published
//! revision through the core scene loader and fixed-step simulation.
use super::*;
use crate::test_support::{example, files_in, run_scene, tick};
use crate::{
    editor_services::{
        behavior::{self, Blueprint, Grid, Placement},
        commands, flags, graph_metadata,
    },
    ui::{editor_context::graph_state, editor_ui, EditorUI},
};
use glam::IVec2;
use toki_core::{assets::tilemap::TileMap, project_assets as assets, FlagValue, GameState};

const POND: &str = "03_TwoBells";
const LOTUS: &str = "02_LotusLane";

fn cross_pads(root: &Path, copy: u32) {
    use toki_core::{
        entity::MovementProfile,
        game::{InputKey, InputSystem},
    };
    let mut game = run_scene(root, POND, "skipper.json");
    let tick = crate::test_support::simulation_tick(root, POND);
    tick(&mut game);
    let walk = |game: &mut GameState, key, frames| {
        let profile = MovementProfile::PlayerWasd;
        InputSystem::handle_profile_key_press(game.runtime_mut(), profile, key);
        for _ in 0..frames {
            assert!(tick(game).scene_switch_request.is_none());
        }
        InputSystem::handle_profile_key_release(game.runtime_mut(), profile, key);
    };
    let active =
        |game: &GameState, id| game.world().entity_manager().get_entity(id).unwrap().active;
    // Walk from the dock along the upper crossing. Leaving the copy must
    // sink just that pad, then leaving its source must sink the original.
    walk(&mut game, InputKey::Up, 96);
    walk(&mut game, InputKey::Left, 32);
    assert!(active(&game, copy) && active(&game, 16));
    walk(&mut game, InputKey::Left, 16);
    assert!(!active(&game, copy) && active(&game, 16));
    walk(&mut game, InputKey::Left, 16);
    assert!(!active(&game, copy) && !active(&game, 16));
    assert!(
        !active(&game, 10),
        "the first star must have been collected"
    );
}

fn place(ui: &mut EditorUI, recipe: &Blueprint, x: i32) -> u32 {
    let scene = ui.get_scene(POND).unwrap();
    let patch = recipe
        .preview(scene, recipe.grid, &Placement::at(IVec2::new(x, 2)))
        .unwrap();
    let id = patch.ids[&16];
    behavior::commit(ui, patch).unwrap();
    id
}

fn save_views(app: &mut EditorApp) {
    graph_metadata::persist_views(
        &mut app.tabs.ui,
        app.core.project_manager.current_project.as_ref(),
    );
}

#[test]
fn two_pads_undo_save_reopen_and_execute_the_remaining_copy() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let root = dir.path();
        let mut app = opened(root);
        let ui = &mut app.tabs.ui;
        ui.active_scene = Some(POND.into());
        let map = TileMap::load_from_file(assets::tilemap_file_path(root, POND)).unwrap();
        let mut recipe =
            Blueprint::capture(ui.get_scene(POND).unwrap(), &[16], Grid::from(&map)).unwrap();
        recipe.save(root).unwrap();
        let first = place(ui, &recipe, 3);
        let second = place(ui, &recipe, 5);
        assert!(commands::undo(ui, None));
        app.save_working_project().unwrap();
        drop(app);
        let reopened = opened(root);
        let room = reopened.tabs.ui.get_scene(POND).unwrap();
        assert!(room.entity(first).is_some() && room.entity(second).is_none());
        let graph = editor_ui::rule_graph_for_scene(&reopened.tabs.ui, POND).unwrap();
        assert_eq!(graph.to_rule_set().unwrap(), room.rules);
        recipe.selected.clear();
        recipe.replace(root).unwrap();
        let future = Blueprint::open(&Blueprint::saved(root).pop().unwrap()).unwrap();
        let patch = future
            .preview(room, future.grid, &Placement::at(IVec2::new(5, 2)))
            .unwrap();
        assert_eq!(patch.after.rules, room.rules);
        cross_pads(root, first);
    });
}

#[test]
fn a_pending_scene_keeps_its_published_view_until_successful_retry() {
    isolated(|| {
        let dir = example("StarfallFerry");
        let root = dir.path();
        let mut app = opened(root);
        let before = files_in(root);
        let ui = &mut app.tabs.ui;
        ui.active_scene = Some(POND.into());
        editor_ui::set_graph_view_for_scene(ui, POND, 1.1, [12., 20.]);
        save_views(&mut app);
        let map = TileMap::load_from_file(assets::tilemap_file_path(root, POND)).unwrap();
        let ui = &mut app.tabs.ui;
        let recipe =
            Blueprint::capture(ui.get_scene(POND).unwrap(), &[16], Grid::from(&map)).unwrap();
        place(ui, &recipe, 3);
        assert!(commands::undo(ui, None));
        assert!(commands::redo(ui, None));
        editor_ui::set_graph_view_for_scene(ui, POND, 1.3, [44., 36.]);
        editor_ui::set_graph_view_for_scene(ui, LOTUS, 1.5, [55., 24.]);
        save_views(&mut app);
        let other = opened(root);
        assert_eq!(
            editor_ui::graph_view_for_scene(&other.tabs.ui, POND),
            (1.1, [12., 20.])
        );
        assert_eq!(
            editor_ui::graph_view_for_scene(&other.tabs.ui, LOTUS),
            (1.5, [55., 24.])
        );
        assert!(
            files_in(root) == before,
            "view autosave changed a project file"
        );
        let file = root.join("project.toml");
        let metadata = fs::read(&file).unwrap();
        fs::write(&file, "conflict").unwrap();
        assert!(app.save_working_project().is_err());
        assert!(graph_state(&app.tabs.ui).awaiting_scene_save.contains(POND));
        fs::write(&file, metadata).unwrap();
        app.save_working_project().unwrap();
        assert!(!graph_state(&app.tabs.ui).awaiting_scene_save.contains(POND));
        let other = opened(root);
        assert_eq!(
            editor_ui::graph_view_for_scene(&other.tabs.ui, POND),
            (1.3, [44., 36.])
        );
        let saved = files_in(root);
        app.save_working_project().unwrap();
        assert!(files_in(root) == saved, "second save changed the project");
    });
}

#[test]
fn bellwake_rename_changes_hud_and_executes_the_reloaded_room_rule() {
    isolated(|| {
        let dir = example("Bellwake");
        let root = dir.path();
        let mut app = opened(root);
        let p = app.core.project_manager.current_project.as_mut().unwrap();
        let edit = flags::FlagOperation::Rename {
            from: "letter".into(),
            to: "gate_open".into(),
        };
        let plan = flags::preview(&app.tabs.ui, p, edit).unwrap();
        assert!(plan.sites.iter().any(|site| site.contains("vitals")));
        flags::confirm(&mut app.tabs.ui, p, plan).unwrap();
        assert!(commands::undo(&mut app.tabs.ui, Some(p)));
        assert!(commands::redo(&mut app.tabs.ui, Some(p)));
        app.save_working_project().unwrap();
        drop(app);
        let other = opened(root);
        let flags = &other
            .core
            .project_manager
            .current_project
            .as_ref()
            .unwrap()
            .metadata
            .runtime
            .flags;
        assert!(flags.declarations.iter().any(|f| f.id == "gate_open"));
        assert!(!flags.declarations.iter().any(|f| f.id == "letter"));
        let hud = assets::load_ui_layout_from_path(&root.join("ui/vitals.json")).unwrap();
        let text = serde_json::to_string(&hud).unwrap();
        assert_eq!(text.matches("flags.gate_open").count(), 3);
        assert!(!text.contains("flags.letter"));
        for value in [0, 1] {
            let mut state = run_scene(root, "02_Mosswalk", "kip.json");
            state.set_flag("gate_open", FlagValue::Int(value));
            state.set_flag("letter", FlagValue::Int(1 - value));
            tick(root, "02_Mosswalk", &mut state);
            assert_eq!(
                state
                    .world()
                    .entity_manager()
                    .get_entity(64)
                    .unwrap()
                    .active,
                value == 0
            );
        }
    });
}

#[test]
fn bellwake_project_with_a_draft_in_every_room_keeps_its_runtime_settings() {
    isolated(|| {
        use crate::rule_graph::RuleGraph;
        use toki_core::rules::RuleCondition;
        let dir = example("Bellwake");
        let root = dir.path();
        let mut app = opened(root);
        let settings = assets::load_runtime_settings(root).unwrap().unwrap();
        let ui = &mut app.tabs.ui;
        for index in 0..ui.scenes.len() {
            let scene = &ui.scenes[index];
            let mut draft = RuleGraph::from_rule_set(&scene.rules);
            draft.add_condition_node(RuleCondition::Always).unwrap();
            editor_ui::set_rule_graph_for_scene(ui, scene.name.clone(), draft);
        }
        app.save_working_project().unwrap();
        let saved = assets::load_runtime_settings(root).unwrap().unwrap();
        assert_eq!(saved.flags, settings.flags);
        assert_eq!(saved.scene_persistence, settings.scene_persistence);
        let reopened = opened(root);
        let drafts = &graph_state(&reopened.tabs.ui).rule_graphs_by_scene;
        assert_eq!(drafts.len(), reopened.tabs.ui.scenes.len());
        for scene in &reopened.tabs.ui.scenes {
            assert_eq!(drafts[&scene.name].to_rule_set().unwrap(), scene.rules);
        }
    })
}

#[test]
fn one_fare_short_reopens_with_tuned_controls_and_a_playable_crossing() {
    isolated(|| {
        use crate::project::ProjectSettingsDraft;
        use toki_core::entity::MovementProfile;
        use toki_core::game::{InputAction, InputSystem};
        use toki_core::project_runtime::Controls;
        let dir = example("OneFareShort");
        let root = dir.path();
        let mut app = opened(root);
        let project = app.core.project_manager.current_project.as_mut().unwrap();
        let mut draft = ProjectSettingsDraft::from_project(project);
        let original = Controls {
            backstep: true,
            ..Controls::action_layout()
        };
        assert_eq!(draft.controls, original);
        draft.controls.backstep = false;
        draft.controls.distance = 24;
        let ui = &mut app.tabs.ui;
        assert!(commands::change_controls(ui, project, draft.controls));
        assert!(commands::undo(ui, Some(project)));
        assert_eq!(project.metadata.runtime.controls, original);
        assert_eq!(ui.project_settings_draft_for(project).controls, original);
        assert!(commands::redo(ui, Some(project)));
        assert_eq!(
            ui.project_settings_draft_for(project).controls,
            draft.controls
        );
        let mut invalid = draft.controls;
        invalid.dodge = invalid.secondary;
        assert!(!commands::change_controls(ui, project, invalid));
        assert_eq!(project.metadata.runtime.controls, draft.controls);
        app.save_working_project().unwrap();
        drop(app);
        let reopened = opened(root);
        let runtime = &reopened
            .core
            .project_manager
            .current_project
            .as_ref()
            .unwrap()
            .metadata
            .runtime;
        assert_eq!(runtime.controls, draft.controls);
        let mut game = run_scene(root, "01_Quay", "kit.json");
        game.set_controls(runtime.controls);
        game.apply_flag_defaults(&runtime.flags.declarations);
        let tick = crate::test_support::simulation_tick(root, "harbour");
        let arrival = tick(&mut game);
        assert_eq!(
            arrival.dialog_start_request.unwrap().dialog_id.as_str(),
            "mother"
        );
        toki_core::game::RuleSystem::record_dialog_completion(&mut game, "mother", "done");
        tick(&mut game);
        let profile = MovementProfile::PlayerWasd;
        InputSystem::handle_profile_key_press(game.runtime_mut(), profile, toki_core::InputKey::Up);
        InputSystem::handle_profile_action_press(game.runtime_mut(), profile, InputAction::Dodge);
        for _ in 0..9 {
            tick(&mut game);
        }
        assert_eq!(
            game.world()
                .entity_manager()
                .get_player()
                .unwrap()
                .position
                .y,
            432
        );
        // Cross the market and walk to the bell on the water's edge.
        for _ in 0..150 {
            tick(&mut game);
        }
        assert_eq!(game.flag("quay_raised"), Some(&FlagValue::Bool(false)));
        assert!(game.world().entity_manager().get_entity(18).unwrap().active);
        InputSystem::handle_key_press(game.runtime_mut(), toki_core::InputKey::Interact);
        tick(&mut game);
        assert_eq!(game.flag("quay_raised"), Some(&FlagValue::Bool(true)));
    });
}
