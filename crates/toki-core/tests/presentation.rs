mod support;

use glam::IVec2;
use serde_json::{json, Value};
use support::{
    scene_with_test_player, test_atlas, test_tilemap, test_tileset_context, test_tileset_resolver,
};
use toki_core::{
    game::{GameSimulation, InputSystem, RenderQueryService, SceneSystem},
    project_content::build_game_state_from_project_content,
    scene::{SceneAnchor, SceneAnchorKind},
    GameState, InputKey, Scene, SceneSwitchRequest,
};

fn sequence() -> Value {
    json!({
        "duration_ticks": 8, "skip_hold_ticks": 3,
        "next_scene":"play", "spawn_point_id":"arrival",
        "shots":[
            {"at_tick":0, "camera_origin":[4,0]},
            {"at_tick":3, "camera_origin":[12,12]}
        ]
    })
}

fn intro() -> Scene {
    let mut scene = scene_with_test_player("film", IVec2::splat(56));
    scene.presentation = Some(serde_json::from_value(sequence()).unwrap());
    scene
}

fn play() -> Scene {
    let mut scene = Scene::new("play".into());
    scene.add_anchor(SceneAnchor {
        id: "arrival".into(),
        kind: SceneAnchorKind::SpawnPoint,
        position: IVec2::splat(32),
        facing: None,
    });
    scene
}

fn fixture() -> GameState {
    build_game_state_from_project_content([intro(), play()], [], "film").unwrap()
}

fn step(state: &mut GameState) -> Option<SceneSwitchRequest> {
    let (tileset, atlases) = test_tileset_context(&test_atlas());
    let resolver = test_tileset_resolver(&tileset, &atlases);
    let map = test_tilemap();
    GameSimulation::tick_fixed(state, map.size * map.tile_size, &map, &resolver)
        .scene_switch_request
}

#[test]
fn presentation_is_optional_and_rejects_bad_cuts_and_continuations() {
    assert!(serde_json::to_value(play())
        .unwrap()
        .get("presentation")
        .is_none());
    let doc = serde_json::to_value(intro()).unwrap();
    let scene: Scene = serde_json::from_value(doc.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(scene).unwrap()["presentation"],
        sequence()
    );
    for (path, value) in [
        ("/duration_ticks", json!(0)),
        ("/skip_hold_ticks", json!(0)),
        ("/shots/0/at_tick", json!(1)),
        ("/shots/1/at_tick", json!(0)),
        ("/shots/1/at_tick", json!(8)),
        ("/shots/1/camera_origin", json!([-1, 0])),
        ("/shots", json!([])),
        ("/spawn_point_id", json!("  ")),
        ("/next_scene", json!("film")),
    ] {
        let mut bad = doc.clone();
        *bad["presentation"].pointer_mut(path).unwrap() = value;
        assert!(serde_json::from_value::<Scene>(bad).is_err(), "{path}");
    }
    assert!(build_game_state_from_project_content([intro()], [], "film").is_err());
    let mut missing = play();
    missing.anchors.clear();
    assert!(build_game_state_from_project_content([intro(), missing], [], "film").is_err());
}

#[test]
fn presentation_cuts_hide_the_player_and_gate_actions_until_one_instant_continuation() {
    let mut state = fixture();
    for tick in 1..=8 {
        for key in [InputKey::Right, InputKey::AttackPrimary, InputKey::Interact] {
            InputSystem::handle_key_press(state.runtime_mut(), key);
        }
        let request = step(&mut state);
        assert_eq!(request.is_some(), tick == 8);
        let frame = state.presentation_frame().unwrap();
        let camera = if tick < 3 {
            IVec2::new(4, 0)
        } else {
            IVec2::splat(12)
        };
        assert_eq!(frame.camera_origin, camera);
        let view = RenderQueryService::for_game(&state);
        assert_eq!(view.player_position(), IVec2::splat(56));
        assert!(view.sprite_render_requests().is_empty());
        assert!(view.entity_ground_shadows().is_empty());
        assert!(view.entity_health_bars().is_empty());
    }
    assert!(step(&mut state).is_none());
    SceneSystem::transition(&mut state, "play", "arrival").unwrap();
    assert!(state.presentation_frame().is_none());
    step(&mut state);
    let view = RenderQueryService::for_game(&state);
    assert_eq!(view.player_position(), IVec2::splat(32));
    assert!(!view.sprite_render_requests().is_empty());
}

#[test]
fn released_skip_cancels_progress_and_held_skip_matches_completion_and_reentry() {
    let mut state = fixture();
    state.hold_presentation_skip(true);
    assert!(step(&mut state).is_none());
    assert_eq!(state.presentation_frame().unwrap().held_ticks, 1);
    state.hold_presentation_skip(false);
    assert_eq!(state.presentation_frame().unwrap().held_ticks, 0);
    state.hold_presentation_skip(true);
    for _ in 0..2 {
        assert!(step(&mut state).is_none());
    }
    let skip = step(&mut state).unwrap();
    assert_eq!(skip.scene_name.as_str(), "play");
    assert_eq!(skip.spawn_point_id, "arrival");
    assert_eq!(skip.duration_ms, Some(0));
    assert!(step(&mut state).is_none());
    SceneSystem::load(&mut state, "film").unwrap();
    for _ in 0..7 {
        assert!(step(&mut state).is_none());
    }
    assert_eq!(step(&mut state).unwrap(), skip);
}

#[test]
fn presentation_replay_checks_cut_and_hold_state_without_advancing_during_pause() {
    use toki_core::{game::AudioEvent, playtest::snapshot, FlagValue};
    let mut scene = intro();
    scene.rules = serde_json::from_value(json!({"rules":[{
        "id":"clock","trigger":"OnUpdate",
        "actions":[{"IncrementFlag":{"flag":"clock","amount":1}},
          {"PlaySound":{"channel":"Movement","sound_id":"pulse"}}]
    }]}))
    .unwrap();
    let mut state = build_game_state_from_project_content([scene, play()], [], "film").unwrap();
    let map = test_tilemap();
    let (meta, atlases) = test_tileset_context(&test_atlas());
    let resolver = test_tileset_resolver(&meta, &atlases);
    let mut playback = || {
        SceneSystem::load(&mut state, "film").unwrap();
        state.set_flag("clock", FlagValue::Int(0));
        let mut frames = Vec::new();
        for tick in 1..=4 {
            state.hold_presentation_skip(tick > 2);
            let result =
                GameSimulation::tick_fixed(&mut state, map.size * map.tile_size, &map, &resolver);
            assert!(
                matches!(result.events.as_slice(), [AudioEvent::PlaySound{sound_id,..}] if sound_id == "pulse")
            );
            let frame = snapshot(&state, None);
            assert!(frame.contains_key("presentation"));
            assert_eq!(state.flag("clock"), Some(&FlagValue::Int(tick)));
            GameSimulation::tick_with_delta(
                &mut state,
                0.,
                map.size * map.tile_size,
                &map,
                &resolver,
            );
            assert_eq!(snapshot(&state, None), frame);
            frames.push(frame);
        }
        frames
    };
    assert_eq!(playback(), playback());
}

#[test]
fn presentation_restarts_from_the_authored_set_even_when_rooms_persist() {
    let mut opening = intro();
    let mut prop = support::test_entity();
    prop.id = 42;
    prop.entity_kind = toki_core::entity::EntityKind::Decoration;
    prop.control_role = toki_core::entity::ControlRole::None;
    prop.persistent_across_saves = true;
    prop.position = IVec2::splat(22);
    opening.add_entity(prop);
    let mut state = build_game_state_from_project_content([opening, play()], [], "film").unwrap();
    let prop = state
        .world_mut()
        .entity_manager_mut()
        .get_entity_mut(42)
        .unwrap();
    prop.position = IVec2::splat(56);
    SceneSystem::sync_persistent_entities_to_active_scene(&mut state);
    SceneSystem::sync_entities_to_active_scene(&mut state);
    SceneSystem::load(&mut state, "film").unwrap();
    assert_eq!(
        state
            .world()
            .entity_manager()
            .get_entity(42)
            .unwrap()
            .position,
        IVec2::splat(22)
    );
}

#[test]
fn presentation_can_wait_for_an_authored_entry_menu() {
    let mut scene = serde_json::to_value(intro()).unwrap();
    scene["presentation"]["entry_menu"] = json!("voyage");
    let loaded: Scene = serde_json::from_value(scene.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(&loaded).unwrap()["presentation"],
        scene["presentation"]
    );
    scene["presentation"]["entry_menu"] = json!("  ");
    assert!(serde_json::from_value::<Scene>(scene).is_err());
}
