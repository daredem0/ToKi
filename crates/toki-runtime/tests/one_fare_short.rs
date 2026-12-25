//! Drive the vertical slice through the same asset readers and keyboard as the player.
use std::path::Path;
use toki_core::{
    dialog_runtime::{DialogAdvanceResult, DialogController},
    game::{AudioEvent, GameSimulation, RuleSystem, SceneSystem},
    menu::MenuInput::Confirm,
    project_assets::{
        discover_project_dialog_paths, discover_project_scene_paths, load_dialog_from_path,
        load_entity_definition_from_path, load_runtime_settings, load_scene_from_path,
    },
    project_content::build_game_state_from_project_content,
    FlagValue,
};
use toki_runtime::systems::{GameManager, ResourceManager};
use winit::keyboard::KeyCode::{self, *};

struct Crossing {
    game: GameManager,
    map: ResourceManager,
    dialogs: DialogController,
    hud: toki_core::ui_layout::UiController,
    strikes: usize,
    sounds: Vec<String>,
    conversations: Vec<String>,
}
impl Crossing {
    fn new() -> Self {
        let mut c = Self::start("01_Quay");
        c.count_fares();
        c.tile(23, 16);
        c
    }
    fn start(name: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example_project/OneFareShort");
        let settings = load_runtime_settings(&root).unwrap().unwrap();
        let scenes = discover_project_scene_paths(&root)
            .unwrap()
            .into_iter()
            .map(|(_, p)| load_scene_from_path(&p).unwrap());
        let kit = load_entity_definition_from_path(&root.join("entities/kit.json")).unwrap();
        let mut state = build_game_state_from_project_content(scenes, [kit], name).unwrap();
        state.apply_flag_defaults(&settings.flags.declarations);
        state.set_controls(settings.controls);
        let dialogs = discover_project_dialog_paths(&root)
            .unwrap()
            .into_iter()
            .map(|p| load_dialog_from_path(&p).unwrap())
            .collect();
        let world = &SceneSystem::active_scene(&state).unwrap().maps[0];
        let map = ResourceManager::load_for_project(&root, Some(world)).unwrap();
        map.build_runtime_tilemap_batches(&[], None).unwrap();
        let mut c = Self {
            game: GameManager::new(state),
            dialogs: DialogController::new(dialogs),
            hud: toki_core::ui_layout::UiController::new(
                toki_core::project_assets::discover_project_ui_paths(&root)
                    .unwrap()
                    .into_iter()
                    .map(|path| {
                        toki_core::project_assets::load_ui_layout_from_path(&path).unwrap()
                    }),
            ),
            map,
            strikes: 0,
            sounds: Vec::new(),
            conversations: Vec::new(),
        };
        c.step(&[], 1);
        c
    }
    fn number(&self, name: &str) -> i32 {
        match self.game.game_state.flag(name) {
            Some(FlagValue::Int(n)) => *n,
            other => panic!("missing counter {name}: {other:?}"),
        }
    }

    fn walk_to(&mut self, x: i32, y: i32) {
        for _ in 0..1500 {
            let key = if self.x() < x - 1 {
                KeyD
            } else if self.x() > x + 1 {
                KeyA
            } else if self.y() < y - 1 {
                KeyS
            } else if self.y() > y + 1 {
                KeyW
            } else {
                return;
            };
            self.step(&[key], 1);
        }
        panic!("blocked at {}, {} en route to {x}, {y}", self.x(), self.y());
    }

    fn step(&mut self, keys: &[KeyCode], frames: usize) {
        for &k in keys {
            self.game.handle_keyboard_input(k, true)
        }
        for _ in 0..frames {
            assert!(!self.dialogs.is_open());
            let m = self.map.get_tilemap();
            let r = GameSimulation::tick_fixed(
                &mut self.game.game_state,
                m.size * m.tile_size,
                m,
                &self.map.tileset_resolver(),
            );
            for request in r.ui_requests {
                self.hud.apply_request(request);
            }
            for event in &r.events {
                if let AudioEvent::PlaySound { sound_id, .. } = event {
                    if sound_id == "ring" {
                        self.strikes += 1;
                    }
                    self.sounds.push(sound_id.to_string());
                }
            }
            if let Some(req) = r.dialog_start_request {
                self.dialogs
                    .start_dialog(&self.game.game_state, &req.dialog_id, req.context)
                    .unwrap();
                self.conversations.push(req.dialog_id.to_string());
                self.game.clear_runtime_inputs();
                break;
            }
            if let Some(req) = r.scene_switch_request {
                SceneSystem::transition(
                    &mut self.game.game_state,
                    &req.scene_name,
                    &req.spawn_point_id,
                )
                .unwrap();
                let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../example_project/OneFareShort");
                let map = &SceneSystem::active_scene(&self.game.game_state)
                    .unwrap()
                    .maps[0];
                self.map = ResourceManager::load_for_project(&root, Some(map)).unwrap();
                self.map.build_runtime_tilemap_batches(&[], None).unwrap();
                break;
            }
        }
        for &k in keys {
            self.game.handle_keyboard_input(k, false)
        }
    }
    fn finish_line(&mut self) {
        if let DialogAdvanceResult::Closed(end) =
            self.dialogs.handle_input(Confirm, &self.game.game_state)
        {
            RuleSystem::record_dialog_completion(
                &mut self.game.game_state,
                end.dialog_id,
                end.outcome_id.unwrap(),
            );
            self.step(&[], 1);
        }
    }
    fn is_set(&self, key: &str) -> bool {
        self.game.game_state.flag(key) == Some(&FlagValue::Bool(true))
    }
    fn ring_quay(&mut self) {
        self.step(&[KeyW], 19);
        assert_eq!(self.strikes, 0);
        self.step(&[KeyE], 1);
        assert_eq!(self.strikes, 1);
    }
    fn active(&self, id: u32) -> bool {
        self.game
            .game_state
            .world()
            .entity_manager()
            .get_entity(id)
            .is_some_and(|e| e.active)
    }
    fn hud_tiles(&self) -> Vec<String> {
        let state = &self.game.game_state;
        self.hud
            .render_visible_surfaces(
                &Default::default(),
                glam::vec2(320., 192.),
                toki_core::ui_layout::UiBindingContext {
                    value_paths: toki_core::value_path::ValuePathContext {
                        entity_manager: state.world().entity_manager(),
                        game_flags: state.game_flags(),
                        player_id: state.world().player_id(),
                        trigger_context: &Default::default(),
                    },
                    binding_overrides: &Default::default(),
                    declared_flags: &[],
                },
            )
            .into_iter()
            .flat_map(|surface| surface.output.composition.blocks)
            .filter_map(|block| block.image.map(|icon| icon.tile))
            .collect()
    }
    fn hp(&self) -> i32 {
        self.game
            .game_state
            .world()
            .entity_manager()
            .combat(self.kit().id)
            .unwrap()
            .current_stat("health")
            .unwrap()
    }
    fn x(&self) -> i32 {
        self.kit().position.x + 16
    }
    fn cast_twice(&mut self) {
        self.step(&[Digit1], 1);
        self.step(&[], 14);
        self.step(&[Digit1], 1);
        self.step(&[], 18);
    }
    fn y(&self) -> i32 {
        self.game
            .game_state
            .world()
            .entity_manager()
            .get_player()
            .unwrap()
            .position
            .y
            + 16
    }
}
#[test]
fn quay_is_closed_until_kit_rings() {
    let mut c = Crossing::new();
    c.step(&[KeyA], 12);
    c.step(&[KeyW], 55);
    assert!(c.y() >= 224);
    assert_eq!(c.strikes, 0);
    assert!(!c.is_set("quay_raised"));
    let mut c = Crossing::new();
    c.step(&[KeyS], 2);
    c.step(&[Space], 9);
    assert!(c.y() >= 224);
    assert_eq!(c.strikes, 0);
    c.step(&[], 2);
    assert!(c.active(18));
    c.step(&[KeyE], 55);
    assert!(!c.active(18));
    assert_eq!(c.strikes, 1);
    assert!(c.is_set("quay_raised"));
    assert!(c.is_set("resonance_ready"));
    c.step(&[KeyS], 12);
    c.step(&[KeyW], 12);
    assert_eq!(c.strikes, 1);
}
#[test]
fn the_drowned_reaches_the_start_without_ringing_again() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[KeyS], 19);
    c.step(&[], 215);
    let state = &c.game.game_state;
    assert_eq!(c.strikes, 1);
    let hp = state.world().entity_manager().get_player().unwrap().id;
    assert!(
        state
            .world()
            .entity_manager()
            .combat(hp)
            .unwrap()
            .current_stat("health")
            .unwrap()
            < 5
    );
}
#[test]
fn holding_secondary_never_spends_a_new_charge() {
    let mut c = Crossing::new();
    c.game.handle_keyboard_input(Digit2, true);
    c.ring_quay();
    c.step(&[], 125);
    assert!(c.is_set("resonance_ready"));
    c.game.handle_keyboard_input(Digit2, false);
    c.step(&[Digit2], 1);
    c.step(&[], 5);
    assert!(!c.is_set("resonance_ready"));
    assert!(c.is_set("hood_down"));
}
#[test]
fn two_oar_strikes_clear_the_road_and_carry_the_charge_into_the_hall() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 103);
    c.step(&[Digit1], 1);
    c.step(&[], 22);
    assert!(!c.is_set("hood_down"));
    assert_eq!(
        c.game
            .game_state
            .world()
            .entity_manager()
            .combat(10)
            .unwrap()
            .current_stat("health"),
        Some(1)
    );
    c.step(&[Digit1], 1);
    c.step(&[], 24);
    assert!(c.is_set("hood_down"));
    assert!(c.is_set("resonance_ready"));
    c.step(&[KeyW], 140);
    assert_eq!(c.game.active_scene_name(), Some("02_Streets"));
    c.step(&[], 2);
    assert!(c.is_set("resonance_ready"));
    assert!(c.is_set("quay_raised"));
}
#[test]
fn take_the_east_lane_without_attacking() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[KeyW], 2);
    c.step(&[KeyD], 12);
    c.step(&[], 20);
    c.step(&[KeyW], 55);
    c.step(&[KeyA], 12);
    c.step(&[KeyW], 69);
    assert_eq!(c.game.active_scene_name(), Some("02_Streets"));
    assert!(!c.is_set("hood_down"));
}
#[test]
fn overboard_retry_restores_five_hearts_without_replaying_the_crossing() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[KeyW], 2);
    c.step(&[], 600);
    assert_eq!(c.game.active_scene_name(), Some("03_Adrift"));
    c.step(&[], 2);
    c.step(&[KeyE], 1);
    c.step(&[], 2);
    assert_eq!(c.game.active_scene_name(), Some("01_Quay"));
    let w = c.game.game_state.world().entity_manager();
    let kit = w.get_player().unwrap();
    assert!(kit.active);
    assert_eq!(w.combat(kit.id).unwrap().current_stat("health"), Some(5));
    assert!(c.is_set("quay_raised") && c.is_set("resonance_ready"));
    assert!(c.active(22) && !c.active(20));
    assert_eq!(c.strikes, 1);
}

#[test]
fn loading_during_a_hop_keeps_the_trajectory_and_rings_only_once() {
    use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot};
    let mut before = Crossing::new();
    before.step(&[KeyS], 2);
    before.step(&[Space], 3);
    let saves = tempfile::tempdir().unwrap();
    save_game_to_slot(&mut before.game.game_state, saves.path(), 1).unwrap();
    let save = load_save_data_from_slot(saves.path(), 1).unwrap();
    let mut after = Crossing::new();
    SceneSystem::restore_from_save_data(&mut after.game.game_state, &save).unwrap();
    for _ in 0..12 {
        after.step(&[], 1);
        before.step(&[], 1);
        assert_eq!(before.y(), after.y());
    }
    assert_eq!(after.y(), 236);
    assert_eq!(after.strikes, 0);
    after.step(&[KeyE], 1);
    assert_eq!(after.strikes, 1);
    save_game_to_slot(&mut after.game.game_state, saves.path(), 1).unwrap();
    let rising = load_save_data_from_slot(saves.path(), 1).unwrap();
    SceneSystem::restore_from_save_data(&mut after.game.game_state, &rising).unwrap();
    after.step(&[], 52);
    assert!(after.is_set("resonance_ready"));
    assert_eq!(after.strikes, 1);
}
#[test]
fn oar_strike_has_no_dead_zone_between_the_blade_and_the_crescent() {
    for wait in [101, 110, 120, 130, 140, 151, 162] {
        let mut c = Crossing::new();
        c.ring_quay();
        c.step(&[], wait);
        c.step(&[Digit1], 1);
        c.step(&[], 12);
        let hp = c
            .game
            .game_state
            .world()
            .entity_manager()
            .combat(10)
            .and_then(|v| v.current_stat("health"));
        assert_eq!(hp, Some(1), "One hit at tick {wait}");
    }
}

#[test]
fn the_coin_conversation_is_legible_at_native_scale() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example_project/OneFareShort");
    let settings = load_runtime_settings(&root).unwrap().unwrap();
    assert!(settings.ui.theme.dialog_body_font_size_px >= 38);
    assert!(settings.dialog_theme_override.opacity_percent >= 95);
    assert!(settings
        .menu
        .screens
        .iter()
        .any(|screen| screen.id == settings.menu.pause_root_screen_id));
}

#[test]
fn an_empty_or_blocked_hop_costs_nothing_and_a_diagonal_hop_suppresses_both_attacks() {
    use toki_core::playtest::snapshot;
    let mut c = Crossing::new();
    c.game
        .game_state
        .set_controls(toki_core::project_runtime::Controls::action_layout());
    let recovery = |c: &Crossing| {
        snapshot(&c.game.game_state, None)
            .get("player.dodge")
            .cloned()
    };
    c.step(&[Space], 1);
    assert!(recovery(&c).is_none());
    c.step(&[KeyS], 210);
    let at_wall = c.y();
    c.step(&[KeyS, Space], 1);
    assert_eq!(c.y(), at_wall);
    assert!(recovery(&c).is_none());
    c.step(&[KeyD, KeyW, Space], 1);
    let first =
        recovery(&c).expect("Replay should see a dodge even between two identical positions");
    c.step(&[], 8);
    assert_ne!(recovery(&c), Some(first));
    assert_eq!(c.y(), at_wall - 23);
    c.step(&[], 28);
    assert!(recovery(&c).is_none());

    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 125);
    c.step(&[KeyS, KeyD, Space, Digit1, Digit2], 1);
    c.step(&[], 18);
    assert!(c.is_set("resonance_ready"));
    assert_eq!(
        c.game
            .game_state
            .world()
            .entity_manager()
            .combat(10)
            .unwrap()
            .current_stat("health"),
        Some(2)
    );
    assert!(c.y() > 252);
}

#[test]
fn pulse_hint_waits_for_a_target_and_clears_after_an_evade_or_a_hit() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 56);
    assert!(c.is_set("resonance_ready"));
    assert!(!c.is_set("pulse_in_reach"));
    c.step(&[Digit2], 1);
    assert!(c.is_set("resonance_ready"));
    c.step(&[], 66);
    assert!(c.is_set("pulse_in_reach"));
    c.step(&[Space], 9);
    assert!(!c.is_set("pulse_in_reach"));
    c.step(&[], 48);
    assert!(c.is_set("pulse_in_reach"));
    c.step(&[Digit2], 1);
    c.step(&[], 2);
    assert!(c.is_set("hood_down"));
    assert!(!c.is_set("pulse_in_reach"));
}

#[test]
fn the_drowned_eye_stays_above_kits_hood_at_contact() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 174);
    let enemy = c
        .game
        .game_state
        .world()
        .entity_manager()
        .get_entity(10)
        .unwrap();
    // The bottom of the walking eye is at row 10. Kit's hood starts at row 1.
    assert!(enemy.position.y + 10 < c.y() - 15);
    assert!(c.is_set("pulse_in_reach"));
    c.step(&[Digit1], 1);
    c.step(&[], 16);
    c.step(&[Digit1], 1);
    c.step(&[], 16);
    assert!(c.is_set("hood_down"));
}

impl Crossing {
    fn kit(&self) -> &toki_core::entity::Entity {
        self.game
            .game_state
            .world()
            .entity_manager()
            .get_player()
            .unwrap()
    }
    fn pose(&self) -> toki_core::animation::AnimationState {
        self.kit()
            .rendering
            .animation_controller
            .as_ref()
            .unwrap()
            .current_clip_state
    }
}
#[test]
fn space_alone_backsteps_away_from_facing_even_with_conflicting_input() {
    use toki_core::animation::AnimationState::*;
    for (toward, pose, dx) in [(KeyA, IdleLeft, 32), (KeyD, IdleRight, -32)] {
        let mut c = Crossing::new();
        c.step(&[toward], 3);
        c.step(&[], 1);
        assert_eq!(c.pose(), pose);
        let x = c.kit().position.x;
        c.step(&[Space], 1);
        c.step(&[KeyW], 8);
        assert_eq!(c.kit().position.x, x + dx);
        assert_eq!(c.pose(), pose);
        c.step(&[], 2);
        assert_eq!(c.pose(), pose);
    }
}
#[test]
fn hit_backstep_and_hit_again_without_turning_or_waiting_for_windup() {
    use toki_core::animation::AnimationState::*;
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 166);
    let at_contact = c.y();
    c.step(&[Digit1], 1);
    assert_eq!(c.pose(), AttackUp);
    c.step(&[Space], 9);
    assert_eq!(c.y(), at_contact + 32);
    assert_eq!(c.pose(), IdleUp);
    c.step(&[Digit1], 1);
    assert_eq!(c.pose(), AttackUp);
    c.step(&[], 15);
    assert!(c.is_set("hood_down"));
}

#[test]
fn strike_from_pulse_range_and_counter_on_landing_without_losing_a_heart() {
    let mut c = Crossing::new();
    c.ring_quay();
    for _ in 0..1500 {
        if c.is_set("pulse_in_reach") {
            break;
        }
        c.step(&[], 1);
    }
    assert!(c.is_set("pulse_in_reach"));
    c.step(&[Digit1], 1);
    c.step(&[Space], 9);
    c.step(&[Digit1], 1);
    c.step(&[], 25);
    assert!(
        c.is_set("hood_down"),
        "Both shots should reach the approaching hood"
    );
    assert_eq!(
        c.game
            .game_state
            .world()
            .entity_manager()
            .combat(c.kit().id)
            .unwrap()
            .current_stat("health"),
        Some(5)
    );
}

#[test]
fn oar_accepts_a_second_tap_ten_ticks_after_a_strike() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 125);
    c.step(&[Digit1], 1);
    c.step(&[], 9);
    c.step(&[Digit1], 1);
    c.step(&[], 16);
    assert!(c.is_set("hood_down"));
}

#[path = "one_fare_short/wash_house.rs"]
mod wash_house;

#[path = "one_fare_short/nave.rs"]
mod nave;

#[test]
fn the_nearest_prompt_at_the_quay_chooses_one_action_per_press() {
    let mut c = Crossing::new();
    c.step(&[KeyA], 21);
    c.step(&[KeyW], 16);
    c.step(&[], 2);
    assert!(c.active(18));
    assert!(!c.active(21));
    c.step(&[KeyE], 3);
    assert_eq!(c.strikes, 1);
    assert!(c.conversations.is_empty());
}

#[test]
fn carrying_a_held_key_to_the_bell_does_not_ring_it() {
    let mut c = Crossing::new();
    c.step(&[KeyE, KeyW], 26);
    assert_eq!(c.strikes, 0);
    c.step(&[], 2);
    assert!(c.active(18));
    c.step(&[KeyE], 2);
    assert_eq!(c.strikes, 1);
}

#[path = "one_fare_short/grove.rs"]
mod grove;

#[path = "one_fare_short/harbour.rs"]
mod harbour;

#[path = "one_fare_short/streets.rs"]
mod streets;

#[path = "one_fare_short/pit.rs"]
mod pit;

#[path = "one_fare_short/home.rs"]
mod home;

#[path = "one_fare_short/voyage.rs"]
mod voyage;
