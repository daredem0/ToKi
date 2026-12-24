use super::*;
use serde_json::json;
use toki_core::audio::CueRequest;

fn world() -> GameState {
    let mut state = GameState::new(create_test_sprite());
    prepare_player_attack_clips(&mut state);
    let player = state
        .world_mut()
        .entity_manager_mut()
        .get_player_mut()
        .unwrap();
    player.audio = serde_json::from_value(json!({"footstep_trigger_distance":32.0,"cues":{
        "swing":"slash","impact":"cut",
        "weapons":[{"item":"moon","swing":"loose","impact":"pierce"}]
    }}))
    .unwrap();
    state
}

fn target(state: &mut GameState, health: u32, offset: i32) -> u32 {
    let mut def = test_entity_definition("target", "creature");
    def.audio=serde_json::from_value(json!({"footstep_trigger_distance":32.0,"movement_sound":"","cues":{"hurt":"grunt","death":"fall"}})).unwrap();
    def.components.combat = Some(CombatComponent {
        health: Some(health),
        stats: EntityStats::from_legacy_health(Some(health)),
    });
    let position = player_position(state) + IVec2::new(offset, 0);
    spawn_definition_entity(state, &def, position)
}

fn tick(state: &mut GameState) -> Vec<CueRequest> {
    GameSimulation::tick_fixed(state, UVec2::new(192, 160), &test_tilemap(), &test_atlas())
        .events
        .into_iter()
        .filter_map(|e| {
            if let AudioEvent::PlayCue(req) = e {
                Some(req)
            } else {
                None
            }
        })
        .collect()
}

fn press(state: &mut GameState) -> Vec<CueRequest> {
    InputSystem::handle_profile_action_press(
        state.runtime_mut(),
        MovementProfile::PlayerWasd,
        InputAction::Primary,
    );
    tick(state)
}

fn names(cues: &[CueRequest]) -> Vec<&str> {
    cues.iter().map(|c| c.cue.as_str()).collect()
}

#[test]
fn miss_swings_once_and_a_rejected_attack_is_silent() {
    let mut state = world();
    assert_eq!(names(&press(&mut state)), ["slash"]);
    assert!(tick(&mut state).is_empty());
    let mut state = world();
    state
        .world_mut()
        .entity_manager_mut()
        .get_player_mut()
        .unwrap()
        .rendering
        .animation_controller = None;
    assert!(press(&mut state).is_empty());
}

#[test]
fn cleave_emits_one_swing_and_each_impact_at_its_victim_before_despawn() {
    let mut state = world();
    let a = target(&mut state, 11, 16);
    let b = target(&mut state, 1, 17);
    let cues = press(&mut state);
    assert_eq!(names(&cues), ["slash", "cut", "grunt", "cut", "fall"]);
    assert_eq!(cues[0].source, state.world().player_id());
    assert_eq!(cues[1].source, Some(a));
    assert_eq!(cues[4].source, Some(b));
    assert_ne!(cues[1].position, cues[4].position);
    assert!(state.world().entity_manager().get_entity(b).is_none());
    assert!(tick(&mut state).is_empty());
}

#[test]
fn non_weapon_damage_and_overkill_never_fabricate_an_impact_or_second_death() {
    let mut state = world();
    let a = target(&mut state, 10, 16);
    state.deal_damage_to_entity(a, 1, state.world().player_id());
    assert_eq!(names(&tick(&mut state)), ["grunt"]);
    state.deal_damage_to_entity(a, 10, None);
    state.deal_damage_to_entity(a, 10, None);
    assert_eq!(names(&tick(&mut state)), ["fall"]);
}

#[test]
fn projectile_keeps_its_impact_after_inventory_changes() {
    let mut state = world();
    let player = state.world().player_id().unwrap();
    let parts = state
        .world_mut()
        .entity_manager_mut()
        .storage_mut()
        .components_mut();
    parts.ensure_inventory(player).add_item("moon", 1);
    parts.set_primary_projectile(
        player,
        Some(PrimaryProjectileDef {
            sheet: "fauna".into(),
            object_name: "rock".into(),
            size: [8, 8],
            speed: 4,
            damage: 2,
            lifetime_ticks: 20,
            spawn_offset: [0, 0],
            launch_distance: Some(16),
        }),
    );
    target(&mut state, 10, 44);
    assert_eq!(names(&press(&mut state)), ["loose"]);
    state
        .world_mut()
        .entity_manager_mut()
        .storage_mut()
        .components_mut()
        .set_inventory(player, None);
    let cues: Vec<_> = (0..15).flat_map(|_| tick(&mut state)).collect();
    assert_eq!(names(&cues), ["pierce", "grunt"]);
}

#[test]
fn animation_cues_follow_crossed_frames_exactly_once_and_do_not_replay_after_load() {
    use toki_core::animation::{AnimationClip, AnimationState, LoopMode};
    let mut state = world();
    let player = state
        .world_mut()
        .entity_manager_mut()
        .get_player_mut()
        .unwrap();
    player.audio = serde_json::from_value(json!({"footstep_trigger_distance":32.0,"cues":{
        "markers":[
            {"state":"AttackRight","frame":0,"cue":"draw"},
            {"state":"AttackRight","frame":1,"cue":"release"},
            {"state":"AttackRight","frame":2,"cue":"ring"}
        ]
    }}))
    .unwrap();
    let controller = player.rendering.animation_controller.as_mut().unwrap();
    controller.add_clip(AnimationClip {
        state: AnimationState::AttackRight,
        atlas_name: "weapon".into(),
        frame_tile_names: vec!["a".into(), "b".into(), "c".into()],
        frame_positions: None,
        frame_duration_ms: 120.,
        frame_durations_ms: Some(vec![4., 6., 100.]),
        loop_mode: LoopMode::Once,
    });
    let requests = press(&mut state);
    assert_eq!(names(&requests), ["draw", "release", "ring"]);
    assert!(tick(&mut state).is_empty());
    let player = state
        .world_mut()
        .entity_manager_mut()
        .get_player_mut()
        .unwrap();
    let controller = player.rendering.animation_controller.as_mut().unwrap();
    *controller = serde_json::from_value(serde_json::to_value(&*controller).unwrap()).unwrap();
    assert!(tick(&mut state).is_empty());
}

#[test]
fn looping_animation_reports_each_frame_entry_across_multiple_crossings() {
    use toki_core::animation::{AnimationClip, AnimationState, LoopMode};
    let mut state = world();
    let player = state
        .world_mut()
        .entity_manager_mut()
        .get_player_mut()
        .unwrap();
    player.audio = serde_json::from_value(json!({
        "cues": {"markers": [
            {"state": "AttackRight", "frame": 0, "cue": "left"},
            {"state": "AttackRight", "frame": 1, "cue": "right"}
        ]}
    }))
    .unwrap();
    let controller = player.rendering.animation_controller.as_mut().unwrap();
    controller.add_clip(AnimationClip {
        state: AnimationState::AttackRight,
        atlas_name: "weapon".into(),
        frame_tile_names: vec!["a".into(), "b".into()],
        frame_positions: None,
        frame_duration_ms: 5.,
        frame_durations_ms: None,
        loop_mode: LoopMode::Loop,
    });
    assert_eq!(
        names(&press(&mut state)),
        ["left", "right", "left", "right"]
    );
    assert_eq!(names(&tick(&mut state)), ["left", "right", "left"]);
}

#[test]
fn step_and_collision_cues_replace_only_the_corresponding_raw_slot() {
    for blocked in [false, true] {
        let mut state = world();
        let id = state.world().player_id().unwrap();
        let manager = state.world_mut().entity_manager_mut();
        let player = manager.get_player_mut().unwrap();
        player.audio=serde_json::from_value(json!({"footstep_trigger_distance":1.0,"movement_sound":"raw_step","collision_sound":"raw_wall","cues":{"footstep":"stone","collision":"bump"}})).unwrap();
        let component = player.audio.to_component();
        *manager.storage_mut().audio_component_mut(id).unwrap() = component;
        InputSystem::handle_key_press(state.runtime_mut(), InputKey::Right);
        let atlas = if blocked {
            create_solid_test_atlas()
        } else {
            test_atlas()
        };
        let result =
            GameSimulation::tick_fixed(&mut state, UVec2::splat(160), &test_tilemap(), &atlas);
        let expected = if blocked { "bump" } else { "stone" };
        assert!(result.events.iter().any(
            |e| matches!(e,AudioEvent::PlayCue(q) if q.cue.as_str()==expected && q.source==Some(id))
        ));
        assert!(!result
            .events
            .iter()
            .any(|e| matches!(e, AudioEvent::PlaySound { .. })));
    }
}

#[test]
fn the_players_own_attack_is_centered_even_with_a_large_sprite() {
    let mut state = world();
    state
        .world_mut()
        .entity_manager_mut()
        .get_player_mut()
        .unwrap()
        .size = UVec2::new(72, 40);
    let cues = press(&mut state);
    assert_eq!(cues[0].position, state.audio_listener());
    assert_eq!(
        state.audio_listener(),
        Some(player_position(&state) + IVec2::new(36, 20))
    );
}
