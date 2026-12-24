use super::*;
use crate::{
    editor_services::commands,
    ui::{editor_ui::rule_graph_for_scene, EditorUI},
};

fn scene(file: &str) -> Scene {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../example_project")
        .join(file);
    toki_core::project_assets::load_scene_from_path(&path).unwrap()
}
fn grid() -> Grid {
    Grid {
        size: UVec2::new(20, 15),
        tile: UVec2::splat(16),
    }
}

#[test]
fn copy_pad_moves_two_tile_events_and_undo_restores_the_graph_and_ids() {
    let before = scene("StarfallFerry/scenes/03_TwoBells.json");
    let mut editor = EditorUI::new();
    let name = before.name.clone();
    editor.active_scene = Some(name.clone());
    editor.scenes = vec![before.clone()];
    let recipe = Blueprint::capture(&before, &[16], grid()).unwrap();
    assert_eq!(recipe.selected.len(), 2);
    let params = Placement::at(IVec2::new(3, 3));
    let first = recipe.preview(&before, grid(), &params).unwrap();
    let first_id = first.ids[&16];
    assert_ne!(first_id, 16);
    assert_eq!(
        first.after.entity(first_id).unwrap().position,
        IVec2::splat(48)
    );
    let copied = &first.after.rules.rules[before.rules.rules.len()..];
    assert_eq!(copied.len(), 2);
    for rule in copied {
        assert_eq!(rule.trigger.tile_coordinates(), Some((3, 3)));
        assert!(Links::inspect(rule).mentions(first_id));
        assert!(!Links::inspect(rule).mentions(16));
    }
    commit(&mut editor, first).unwrap();
    let graph = rule_graph_for_scene(&editor, &name).unwrap().clone();
    assert_eq!(graph.to_rule_set().unwrap(), editor.scenes[0].rules);
    let second = recipe
        .preview(&editor.scenes[0], grid(), &Placement::at(IVec2::new(4, 3)))
        .unwrap();
    let second_id = second.ids[&16];
    commit(&mut editor, second).unwrap();
    assert!(commands::undo(&mut editor, None));
    assert_eq!(rule_graph_for_scene(&editor, &name).unwrap(), &graph);
    assert!(editor.scenes[0].entity(second_id).is_none());
    assert!(commands::redo(&mut editor, None));
    let loaded: Scene =
        serde_json::from_slice(&serde_json::to_vec(&editor.scenes[0]).unwrap()).unwrap();
    assert!(loaded.entity(second_id).is_some());
    assert_eq!(loaded.entity(16).unwrap().position, IVec2::splat(32));
    let moved = Blueprint::capture(&loaded, &[second_id], grid()).unwrap();
    let mut dest = Placement::at(IVec2::new(5, 3));
    dest.moving = true;
    let proposal = moved.preview(&loaded, grid(), &dest).unwrap();
    assert_eq!(proposal.after.entity_count(), loaded.entity_count());
    assert_eq!(
        proposal
            .after
            .rules
            .rules
            .iter()
            .filter(|r| r.trigger.tile_coordinates() == Some((5, 3))
                && Links::inspect(r).mentions(second_id))
            .count(),
        2
    );
}

#[test]
fn copy_pad_requires_a_dock_across_ponds_and_rose_links_are_opt_in() {
    let pond = scene("StarfallFerry/scenes/06_Rebloom.json");
    let mut recipe = Blueprint::capture(&pond, &[16], grid()).unwrap();
    assert!(!recipe.selected.contains("bloom_33"));
    let mut dest = Placement::at(IVec2::new(2, 7));
    let rose =
        |s: &Scene| Links::inspect(s.rules.rules.iter().find(|r| r.id == "bloom_33").unwrap());
    let separated = recipe.preview(&pond, grid(), &dest).unwrap();
    assert!(!rose(&separated.after).mentions(separated.ids[&16]));
    recipe.extend.insert("bloom_33".into());
    let joined = recipe.preview(&pond, grid(), &dest).unwrap();
    assert!(rose(&joined.after).mentions(joined.ids[&16]));
    recipe.extend.clear();
    let other = scene("StarfallFerry/scenes/03_TwoBells.json");
    assert!(recipe.preview(&other, grid(), &dest).is_err());
    dest.dock = Some("dock".into());
    let copy = recipe.preview(&other, grid(), &dest).unwrap();
    assert!(copy
        .after
        .rules
        .rules
        .iter()
        .any(|r| Links::inspect(r).mentions(copy.ids[&16])
            && Links::inspect(r)
                .exits
                .contains(&(other.name.clone(), "dock".into()))));
    dest.tile = IVec2::new(-1, 15);
    assert!(recipe.preview(&other, grid(), &dest).is_err());
}

#[test]
fn copy_sprout_preserves_pickup_and_only_rewrites_entity_paths() {
    let room = scene("Bellwake/scenes/02_Mosswalk.json");
    let mut recipe = Blueprint::capture(&room, &[54, 55], grid()).unwrap();
    recipe.drop_here(54, 55).unwrap();
    let mut preset: Blueprint =
        serde_json::from_str(&serde_json::to_string(&recipe).unwrap()).unwrap();
    let pickup = preset
        .entities
        .iter_mut()
        .find(|e| e.entity.id == 55)
        .unwrap()
        .components
        .pickup
        .as_mut()
        .unwrap();
    pickup.count = 3;
    let rectangular = Grid {
        size: grid().size,
        tile: UVec2::new(24, 16),
    };
    let copy = preset
        .preview(&room, rectangular, &Placement::at(IVec2::new(4, 5)))
        .unwrap();
    let victim = copy.ids[&54];
    let loot = copy.ids[&55];
    assert!(!copy.after.entity(loot).unwrap().active);
    assert_eq!(
        copy.after.optional_components(loot).pickup.unwrap().count,
        3
    );
    let rules = &copy.after.rules.rules[room.rules.rules.len()..];
    assert!(rules
        .iter()
        .any(|r| Links::inspect(r).reads.contains(&victim)));
    assert!(rules.iter().all(|r| !Links::inspect(r).mentions(54)));
    let reward = rules.iter().find(|r| {
        matches!(r.trigger, RuleTrigger::OnDeath { entity: Some(RuleTarget::Entity(id)) } if id == victim)
    }).unwrap();
    assert_eq!(
        reward
            .actions
            .iter()
            .filter(|a| matches!(a, RuleAction::TeleportEntity { .. }))
            .count(),
        1
    );
    assert!(reward.actions.iter().any(|a| matches!(a,
        RuleAction::TeleportEntity { target: RuleTarget::Entity(id), tile_x, tile_y }
            if *id == loot && tile_x.expression() == Some("self.center_x / 24")
                && tile_y.expression() == Some("self.center_y / 16")
    )));
    assert!(Links::inspect(reward).flag_writes.contains("won"));
}

#[test]
fn toolbox_names_cannot_escape_the_project_and_presets_reopen() {
    let project = tempfile::tempdir().unwrap();
    let pond = scene("StarfallFerry/scenes/03_TwoBells.json");
    let mut recipe = Blueprint::capture(&pond, &[16], grid()).unwrap();
    recipe.name = "../escape".into();
    assert!(recipe.save(project.path()).is_err());
    recipe.name = "Sinking pad".into();
    recipe.save(project.path()).unwrap();
    let paths = Blueprint::saved(project.path());
    assert_eq!(paths.len(), 1);
    let restored = Blueprint::open(&paths[0]).unwrap();
    assert_eq!(restored.selected, recipe.selected);
    assert_eq!(restored.name, recipe.name);
    assert_eq!(restored.entities[0].entity.id, 16);
}

#[test]
fn preview_refuses_missing_targets_and_never_uses_an_unrelated_object_with_the_same_id() {
    let room = scene("Bellwake/scenes/02_Mosswalk.json");
    let mut recipe = Blueprint::capture(&room, &[54], grid()).unwrap();
    recipe.selected.insert("sprout_54_reward".into());
    let mut other = room.clone();
    other.name = "Other room".into();
    let mut dest = Placement::at(IVec2::new(4, 5));
    assert!(recipe.preview(&other, grid(), &dest).is_err());
    dest.bindings.insert(55, 57);
    assert!(recipe.preview(&other, grid(), &dest).is_ok());
    other.remove_entity(57);
    assert!(recipe.preview(&other, grid(), &dest).is_err());
}

fn run_room(room: Scene, definition: &str) -> toki_core::GameState {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../example_project")
        .join(definition);
    let player = toki_core::project_assets::load_entity_definition_from_path(&path).unwrap();
    toki_core::project_content::build_game_state_from_scene(room, [player]).unwrap()
}

fn step(state: &mut toki_core::GameState) -> bool {
    use toki_core::assets::{
        tilemap::{TileLayer, TileMap},
        tileset::{TileSetMeta, TileSetResolver},
    };
    let grid = grid();
    let map = TileMap {
        size: grid.size,
        tile_size: grid.tile,
        tileset: Default::default(),
        layers: vec![TileLayer::new_empty("grid", 300)],
    };
    let set = TileSetMeta {
        tile_size: grid.tile,
        entries: Default::default(),
    };
    let atlases = Default::default();
    let resolver = TileSetResolver::new(&set, &atlases);
    toki_core::game::GameSimulation::tick_fixed(state, map.size * map.tile_size, &map, &resolver)
        .scene_switch_request
        .is_some()
}

#[test]
fn copied_pads_sink_independently_and_reentry_requests_a_retry() {
    let mut room = scene("StarfallFerry/scenes/03_TwoBells.json");
    let recipe = Blueprint::capture(&room, &[16], grid()).unwrap();
    let mut ids = Vec::new();
    for x in [3, 4] {
        let proposal = recipe
            .preview(&room, grid(), &Placement::at(IVec2::new(x, 3)))
            .unwrap();
        ids.push(proposal.ids[&16]);
        room = proposal.after;
    }
    let mut state = run_room(room, "StarfallFerry/entities/skipper.json");
    let fox = state.world().player_id().unwrap();
    let visit = |state: &mut toki_core::GameState, x: i32| {
        let e = state
            .world_mut()
            .entity_manager_mut()
            .get_entity_mut(fox)
            .unwrap();
        e.position = IVec2::new(x * 16 + 8, 56) - e.size.as_ivec2() / 2;
        step(state)
    };
    let active = |state: &toki_core::GameState, id| {
        state
            .world()
            .entity_manager()
            .get_entity(id)
            .unwrap()
            .active
    };
    assert!(!visit(&mut state, 3));
    assert!(!visit(&mut state, 4));
    assert!(!active(&state, ids[0]));
    assert!(active(&state, ids[1]));
    assert!(visit(&mut state, 3));
    assert!(!active(&state, ids[1]));
    assert!(active(&state, 16));
}

#[test]
fn two_copied_sprouts_leave_rewards_at_distinct_death_tiles_and_open_the_chosen_gate() {
    let mut room = scene("Bellwake/scenes/02_Mosswalk.json");
    let mut recipe = Blueprint::capture(&room, &[54, 55], grid()).unwrap();
    recipe.drop_here(54, 55).unwrap();
    let mut rewards = vec![];
    for x in [4, 9] {
        let mut dest = Placement::at(IVec2::new(x, 5));
        dest.thresholds.insert(("open_road".into(), 1), 2);
        let patch = recipe.preview(&room, grid(), &dest).unwrap();
        rewards.push((patch.ids[&54], patch.ids[&55]));
        room = patch.after;
    }
    let actions = rewards
        .iter()
        .map(|(victim, _)| RuleAction::DamageEntity {
            target: RuleTarget::Entity(*victim),
            amount: RuleIntSource::Literal(100),
        })
        .collect();
    room.rules.rules.push(Rule {
        id: "defeat".into(),
        enabled: true,
        priority: 0,
        log_enabled: false,
        once: true,
        trigger: RuleTrigger::OnStart,
        conditions: vec![],
        actions,
    });
    let mut state = run_room(room, "Bellwake/entities/kip.json");
    for _ in 0..5 {
        step(&mut state);
    }
    assert_eq!(state.flag("won"), Some(&toki_core::FlagValue::Int(2)));
    let em = state.world().entity_manager();
    assert!(!em.get_entity(65).unwrap().active);
    for ((enemy, item), x) in rewards.iter().zip([4, 9]) {
        assert!(em.get_entity(*enemy).is_none());
        let drop = em.get_entity(*item).unwrap();
        assert!(drop.active);
        assert_eq!(drop.position, IVec2::new(x * 16, 5 * 16));
    }
}

#[test]
fn graph_autosave_does_not_publish_dangling_pad_links_before_save_project() {
    use crate::{editor_services::graph_metadata, project::Project};
    let temp = tempfile::tempdir().unwrap();
    let mut project = Project::new("ponds".into(), temp.path().into());
    let mut editor = EditorUI::new();
    let before = scene("StarfallFerry/scenes/03_TwoBells.json");
    let name = before.name.clone();
    editor.active_scene = Some(name.clone());
    editor.scenes = vec![before.clone()];
    let recipe = Blueprint::capture(&before, &[16], grid()).unwrap();
    let patch = recipe
        .preview(&before, grid(), &Placement::at(IVec2::new(8, 4)))
        .unwrap();
    commit(&mut editor, patch).unwrap();
    graph_metadata::persist_if_dirty(&mut editor, Some(&mut project), &egui::Context::default());
    assert!(!project
        .metadata
        .editor
        .rule_graph_drafts
        .contains_key(&name));
    assert!(!project.metadata.editor.graph_layouts.contains_key(&name));
    graph_metadata::copy_ui_into_project(&editor, &mut project);
    let saved = editor.scenes[0].rules.clone();
    assert_eq!(
        project.metadata.editor.rule_graph_drafts[&name]
            .to_rule_set()
            .unwrap(),
        saved
    );
    assert!(commands::undo(&mut editor, None));
    graph_metadata::persist_if_dirty(&mut editor, Some(&mut project), &egui::Context::default());
    assert_eq!(
        project.metadata.editor.rule_graph_drafts[&name]
            .to_rule_set()
            .unwrap(),
        saved
    );
}

#[test]
fn toolbox_names_cannot_silently_replace_a_working_interaction() {
    let temp = tempfile::tempdir().unwrap();
    let pond = scene("StarfallFerry/scenes/03_TwoBells.json");
    let mut recipe = Blueprint::capture(&pond, &[16], grid()).unwrap();
    recipe.save(temp.path()).unwrap();
    let path = Blueprint::saved(temp.path()).pop().unwrap();
    recipe.selected.clear();
    assert!(recipe.save(temp.path()).is_err());
    assert_eq!(Blueprint::open(&path).unwrap().selected.len(), 2);
    recipe.replace(temp.path()).unwrap();
    assert!(Blueprint::open(&path).unwrap().selected.is_empty());
}

#[test]
fn copying_between_grids_keeps_the_pad_center_on_the_trigger_tile() {
    let source = scene("StarfallFerry/scenes/03_TwoBells.json");
    let other = scene("StarfallFerry/scenes/06_Rebloom.json");
    let recipe = Blueprint::capture(&source, &[16], grid()).unwrap();
    let mut dest = Placement::at(IVec2::new(4, 4));
    dest.dock = Some("dock".into());
    let grid = Grid {
        size: grid().size,
        tile: UVec2::new(8, 24),
    };
    let patch = recipe.preview(&other, grid, &dest).unwrap();
    let new_pad = patch.after.stored_entity(patch.ids[&16]).unwrap();
    assert_eq!(grid.center(&new_pad), dest.tile);
    let links = patch
        .after
        .rules
        .rules
        .iter()
        .filter(|r| Links::inspect(r).mentions(new_pad.entity.id))
        .map(|r| r.trigger.tile_coordinates())
        .collect::<Vec<_>>();
    assert_eq!(links, [Some((4, 4)), Some((4, 4))]);
}

#[test]
fn placing_a_copy_checks_other_rooms_and_docks_before_mutating_the_scene() {
    let source = scene("StarfallFerry/scenes/03_TwoBells.json");
    let other = scene("StarfallFerry/scenes/06_Rebloom.json");
    let mut recipe = Blueprint::capture(&source, &[16], grid()).unwrap();
    let mut editor = EditorUI::new();
    editor.active_scene = Some(source.name.clone());
    editor.scenes = vec![source.clone()];
    let dest = Placement::at(IVec2::new(4, 4));
    let redirect = |recipe: &mut Blueprint, anchor: &str| {
        let rule = recipe
            .candidates
            .iter_mut()
            .find(|r| r.id == "splash_16")
            .unwrap();
        let RuleAction::SwitchScene {
            scene_name,
            spawn_point_id,
            ..
        } = rule.actions.last_mut().unwrap()
        else {
            panic!()
        };
        *scene_name = other.name.clone().into();
        *spawn_point_id = anchor.into();
    };
    redirect(&mut recipe, "dock");
    let proposal = recipe.preview(&source, grid(), &dest).unwrap();
    assert!(commit(&mut editor, proposal)
        .unwrap_err()
        .contains(&other.name));
    editor.scenes.push(other.clone());
    redirect(&mut recipe, "lost");
    let proposal = recipe.preview(&source, grid(), &dest).unwrap();
    assert!(commit(&mut editor, proposal).unwrap_err().contains("lost"));
    assert_eq!(editor.scenes[0].entity_count(), source.entity_count());
    assert_eq!(editor.scenes[0].rules, source.rules);
    assert!(!commands::undo(&mut editor, None));
    redirect(&mut recipe, "dock");
    let proposal = recipe.preview(&source, grid(), &dest).unwrap();
    commit(&mut editor, proposal).unwrap();
    assert_eq!(editor.scenes[0].entity_count(), source.entity_count() + 1);
}

#[test]
fn copying_rejects_a_rule_that_targets_an_unavailable_owner() {
    let pond = scene("StarfallFerry/scenes/03_TwoBells.json");
    let mut recipe = Blueprint::capture(&pond, &[16], grid()).unwrap();
    let sink = recipe
        .candidates
        .iter_mut()
        .find(|r| r.id == "sink_16")
        .unwrap();
    sink.actions.push(RuleAction::DestroySelf {
        target: RuleTarget::RuleOwner,
    });
    let preview = recipe.preview(&pond, grid(), &Placement::at(IVec2::new(4, 4)));
    assert!(
        matches!(preview,Err(error) if error.contains("RuleOwner") && error.contains("sink_16"))
    );
}

#[test]
fn unchecking_the_reward_stops_a_hidden_threshold_from_editing_the_original_gate() {
    let room = scene("Bellwake/scenes/02_Mosswalk.json");
    let mut recipe = Blueprint::capture(&room, &[54, 55], grid()).unwrap();
    let mut dest = Placement::at(IVec2::new(4, 5));
    dest.thresholds.insert(("open_road".into(), 1), 2);
    let gate = |scene: &Scene| {
        scene
            .rules
            .rules
            .iter()
            .find(|r| r.id == "open_road")
            .unwrap()
            .clone()
    };
    assert_ne!(
        gate(&recipe.preview(&room, grid(), &dest).unwrap().after),
        gate(&room)
    );
    assert!(recipe.selected.remove("sprout_54_reward"));
    let preview = recipe.preview(&room, grid(), &dest).unwrap();
    assert_eq!(gate(&preview.after), gate(&room));
    assert!(!preview
        .changes
        .iter()
        .any(|change| change.contains("open_road")));
}

#[test]
fn stale_placement_preserves_an_intervening_edit_without_creating_history() {
    let before = scene("StarfallFerry/scenes/03_TwoBells.json");
    let mut editor = EditorUI::new();
    editor.active_scene = Some(before.name.clone());
    editor.scenes = vec![before.clone()];
    let recipe = Blueprint::capture(&before, &[16], grid()).unwrap();
    let patch = recipe
        .preview(&before, grid(), &Placement::at(IVec2::new(3, 3)))
        .unwrap();
    editor.scenes[0].entity_mut(12).unwrap().active = false;
    let result = commit(&mut editor, patch);
    assert!(
        !editor.scenes[0].entity(12).unwrap().active,
        "overwrote intervening edit, result={result:?}"
    );
    assert!(result.is_err());
    assert_eq!(editor.scenes[0].rules, before.rules);
    assert_eq!(editor.scenes[0].entities().len(), before.entities().len());
    assert!(!editor.command_history.can_undo());
    assert!(crate::ui::editor_context::graph_state(&editor)
        .awaiting_scene_save
        .is_empty());
}

#[test]
fn lighting_copies_attachments_with_their_owner_and_undo_restores_both() {
    use toki_core::lighting::{Light, SceneLighting};
    let mut before = scene("StarfallFerry/scenes/03_TwoBells.json");
    before.lighting = Some(SceneLighting {
        lights: vec![Light {
            attachment: Some(16),
            id: "firefly".into(),
            position: [1, -4],
            ..Default::default()
        }],
        ..Default::default()
    });
    let recipe = Blueprint::capture(&before, &[16], grid()).unwrap();
    let copy = recipe
        .preview(&before, grid(), &Placement::at(IVec2::new(3, 3)))
        .unwrap();
    let new_id = copy.ids[&16];
    let mut ui = EditorUI::new();
    ui.active_scene = Some(before.name.clone());
    ui.scenes = vec![before.clone()];
    commit(&mut ui, copy).unwrap();
    let lights = &ui.scenes[0].lighting.as_ref().unwrap().lights;
    assert_eq!(lights.len(), 2);
    assert_eq!(lights[1].attachment, Some(new_id));
    assert_ne!(lights[1].id, lights[0].id);
    assert_eq!(lights[1].position, [1, -4]);
    assert!(commands::undo(&mut ui, None));
    assert_eq!(ui.scenes[0].lighting, before.lighting);
    assert!(commands::redo(&mut ui, None));
    assert_eq!(ui.scenes[0].lighting.as_ref().unwrap().lights.len(), 2);
}

#[test]
fn lighting_removes_the_attached_lamp_with_an_entity_and_undo_restores_it() {
    use crate::ui::undo_redo::{EditorCommand, IndexedEntity};
    use toki_core::lighting::{Light, SceneLighting};
    let mut before = scene("StarfallFerry/scenes/03_TwoBells.json");
    before.lighting = Some(SceneLighting {
        lights: vec![Light {
            attachment: Some(16),
            id: "firefly".into(),
            ..Default::default()
        }],
        ..Default::default()
    });
    let entity = IndexedEntity {
        entity: before.stored_entity(16).unwrap(),
        index: before.entity_index(16).unwrap(),
    };
    let command = EditorCommand::remove_entities(before.name.clone(), vec![entity]);
    let mut ui = EditorUI::new();
    ui.scenes = vec![before.clone()];
    commands::execute(&mut ui, command);
    assert!(ui.scenes[0].lighting.as_ref().unwrap().lights.is_empty());
    assert!(commands::undo(&mut ui, None));
    assert_eq!(ui.scenes[0].lighting, before.lighting);
}
