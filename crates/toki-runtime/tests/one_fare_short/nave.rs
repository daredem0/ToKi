use super::*;
const NAVE: &str = "03_Nave";
const MOON: i32 = 88;
const FISH: i32 = 184;
const REED: i32 = 280;

impl Crossing {
    fn pos(&self, id: u32) -> (i32, i32) {
        let p = self
            .game
            .game_state
            .world()
            .entity_manager()
            .get_entity(id)
            .unwrap()
            .position;
        (p.x + 16, p.y + 16)
    }

    fn beside_bells() -> Self {
        let mut c = Self::start(NAVE);
        c.walk_to(152, 270);
        c.walk_to(FISH, 270);
        assert_eq!(c.hp(), 5);
        assert!(c.is_set("nave_safe"));
        c
    }

    fn ring_at(&mut self, x: i32) {
        self.walk_to(x, 248);
        self.step(&[KeyE], 1);
        self.step(&[], 4);
        self.walk_to(x, 270);
    }

    fn solve(&mut self) {
        for x in [FISH, REED, MOON] {
            self.ring_at(x);
        }
        assert_eq!(self.number("nave_step"), 3);
        self.step(&[], 64);
    }
}

#[test]
fn the_approach_is_quiet_until_kit_enters_the_lane() {
    let mut c = Crossing::start(NAVE);
    c.step(&[], 150);
    assert_eq!(c.number("rush"), 0);
    assert_eq!(c.number("fares"), 1);
    assert!(!c.is_set("resonance_ready"));
    c.walk_to(FISH, 390);
    assert!((1..=8).contains(&c.number("rush")));
    c.step(&[], 28);
    assert_eq!(c.pos(12), (184, 312));
    assert_eq!(c.hp(), 5);
    c.step(&[], 37);
    assert_eq!(c.hp(), 4);
    assert_eq!(c.pos(12), (184, 392));
    c.step(&[], 45);
    assert_eq!(c.pos(12), (184, 392));
    assert_eq!(c.hp(), 4);
}

#[test]
fn a_sidestep_escapes_the_locked_lane_and_leaves_time_for_two_casts() {
    let mut c = Crossing::start(NAVE);
    c.walk_to(FISH, 390);
    c.walk_to(152, 392);
    c.step(&[], 42);
    assert_eq!(c.pos(12), (184, 392));
    assert_eq!(c.hp(), 5);
    c.step(&[KeyD], 1);
    c.cast_twice();
    assert!(c.is_set("rusher_down"));
    assert_eq!(c.number("rush"), 0);
    c.step(&[], 160);
    assert_eq!(c.hp(), 5);
}

#[test]
fn the_twelve_bell_transitions_keep_the_solution_and_warn_on_mistakes() {
    for (before, row) in [[0, 1, 0], [0, 0, 2], [3, 0, 0], [3, 3, 3]]
        .into_iter()
        .enumerate()
    {
        for ((x, note), expected) in [(MOON, "moon"), (FISH, "fish"), (REED, "reed")]
            .into_iter()
            .zip(row)
        {
            let mut c = Crossing::beside_bells();
            for &bell in &[FISH, REED, MOON][..before] {
                c.ring_at(bell);
            }
            c.sounds.clear();
            c.ring_at(x);
            if expected == 0 {
                assert!(c.is_set("echo_awake"));
                // Reach the side aisle before the returning Rusher charges.
                c.walk_to(x + 28, 270);
            }
            c.step(&[], 55);
            assert_eq!(c.number("nave_step"), expected, "{before} -> {note}");
            assert_eq!(
                c.sounds.iter().filter(|s| *s == note).count(),
                usize::from(before != 3)
            );
            assert_eq!(c.sounds.iter().any(|s| s == "knock"), expected == 0);
            assert_eq!(c.is_set("resonance_ready"), expected == 3);
            assert_eq!(c.hp(), 5);
        }
    }
}

#[test]
fn holding_interact_cannot_play_twice_or_rouse_the_guard() {
    let mut c = Crossing::beside_bells();
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["carving"]);
    c.finish_line();
    c.walk_to(FISH, 248);
    c.step(&[], 25);
    assert_eq!(c.number("nave_step"), 0);
    assert!(c.active(52));
    c.step(&[KeyE], 100);
    c.step(&[], 3);
    assert_eq!(c.number("nave_step"), 1);
    assert_eq!(c.sounds.iter().filter(|s| *s == "fish").count(), 1);
    c.step(&[KeyW], 70);
    assert!(c.y() >= 208);
    assert_eq!(c.hp(), 5);
}

impl Crossing {
    fn confront_guard(&mut self) {
        let hearts = self.hp();
        self.solve();
        self.walk_to(FISH, 196);
        for _ in 0..60 {
            if self.is_set("pulse_in_reach") {
                break;
            }
            self.step(&[], 1);
        }
        assert_eq!(self.hp(), hearts);
        assert!(self.is_set("pulse_in_reach"));
        self.step(&[Digit2], 1);
        self.step(&[], 4);
        assert!(!self.is_set("resonance_ready"));
    }

    fn board_boy(&mut self) {
        self.walk_to(FISH, 72);
        self.walk_to(146, 72);
        self.step(&[KeyE], 1);
        assert_eq!(self.conversations.last().unwrap(), "boy");
        self.finish_line();
        assert_eq!(self.number("fares"), 1);
        assert!(!self.is_set("boy_aboard"));
        self.finish_line();
        assert_eq!(self.number("fares"), 2);
        assert!(self.is_set("boy_aboard"));
    }
}
#[test]
fn the_altar_boards_once_and_the_optional_boat_does_not_spend_a_fare() {
    let mut c = Crossing::beside_bells();
    c.confront_guard();
    c.walk_to(FISH, 248);
    c.step(&[], 42);
    assert!(!c.is_set("resonance_ready"));
    c.board_boy();
    c.step(&[KeyE], 1);
    assert!(!c.dialogs.is_open());
    c.walk_to(235, 72);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["boy", "toy_boat"]);
    c.finish_line();
    assert!(!c.is_set("boat_found"));
    c.finish_line();
    assert!(c.is_set("boat_found"));
    assert!(c.hud_tiles().iter().any(|tile| tile == "boat"));
    c.step(&[KeyD], 35);
    c.cross_grove();
    assert_eq!(c.number("fares"), 2);
    c.step(&[], 3);
    assert_eq!(c.hud_tiles(), ["boat"]);
    c.step(&[KeyE], 1);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some("00_Opening"));
    assert!(!c.hud_tiles().iter().any(|tile| tile == "boat"));
    for key in [
        "quay_raised",
        "wash_raised",
        "sleeve_found",
        "laundress_aboard",
        "nave_attempt",
        "boy_aboard",
        "boat_found",
    ] {
        assert!(!c.is_set(key), "{key}");
    }
    assert_eq!(c.number("fares"), 0);
    assert_eq!(c.number("grove_step"), 0);
    assert!(!c.is_set("roots_raised") && !c.is_set("shower_seen"));
    assert_eq!(c.number("nave_step"), 0);
}
#[test]
fn the_stairs_cannot_skip_the_boy_even_if_kit_slips_past_the_guard() {
    let mut c = Crossing::beside_bells();
    c.solve();
    c.walk_to(166, 126);
    c.walk_to(268, 126);
    c.step(&[KeyW], 45);
    assert_eq!(c.game.active_scene_name(), Some(NAVE));
    assert_eq!(c.conversations, ["boy"]);
    assert!(c.is_set("resonance_ready"));
    c.finish_line();
    c.finish_line();
    c.step(&[], 4);
    assert_eq!(c.game.active_scene_name(), Some(grove::GROVE));
    assert!(c.is_set("resonance_ready"));
    assert!(!c.is_set("boat_found"));
    assert_eq!(c.number("fares"), 2);
}

#[test]
fn a_retry_leaves_the_aisle_open_without_replaying_the_bells() {
    let mut c = Crossing::beside_bells();
    c.solve();
    c.walk_to(FISH, 196);
    c.step(&[], 500);
    assert_eq!(c.game.active_scene_name(), Some("03_Adrift"));
    c.step(&[], 3);
    c.step(&[KeyE], 1);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some(NAVE));
    assert_eq!(c.hp(), 5);
    assert_eq!(c.number("fares"), 1);
    assert_eq!(c.number("nave_step"), 3);
    c.walk_to(152, 270);
    c.walk_to(FISH, 196);
    assert_eq!(
        c.sounds
            .iter()
            .filter(|s| matches!(s.as_str(), "fish" | "reed" | "moon"))
            .count(),
        3
    );
}

#[test]
fn the_rusher_returns_to_the_same_lane_after_a_miss() {
    let mut c = Crossing::start(NAVE);
    c.walk_to(FISH, 390);
    c.walk_to(152, 390);
    c.step(&[], 188);
    assert_eq!(c.pos(12), (184, 312));
    assert_eq!(c.number("rush"), 0);
    c.walk_to(184, 390);
    c.step(&[], 67);
    assert_eq!(c.hp(), 4);
}

#[test]
fn only_the_side_bells_remain_above_water_after_the_solution() {
    let mut c = Crossing::beside_bells();
    c.solve();
    let entities = c.game.game_state.world().entity_manager();
    for (id, standing) in [
        (40, true),
        (50, false),
        (60, true),
        (83, false),
        (84, false),
        (85, false),
    ] {
        assert_eq!(entities.get_entity(id).unwrap().active, standing);
    }
}

#[test]
fn the_guard_can_leave_its_post_when_kit_commits_to_the_crossing() {
    let mut c = Crossing::beside_bells();
    c.solve();
    c.walk_to(FISH, 210);
    c.step(&[], 35);
    assert!(
        c.game
            .game_state
            .world()
            .entity_manager()
            .get_entity(10)
            .unwrap()
            .active
    );
    assert!(c.pos(10).1 > 130, "guard still at {:?}", c.pos(10));
}

#[test]
fn a_new_tap_can_retry_the_same_bell_without_leaving_it() {
    let mut c = Crossing::beside_bells();
    c.walk_to(FISH, 232);
    for expected in [1, 0, 1] {
        c.step(&[KeyE], 3);
        c.step(&[], 65);
        assert_eq!(c.number("nave_step"), expected);
        assert!(c.conversations.is_empty());
    }
}

#[test]
fn restoring_the_second_socket_preserves_the_phrase_without_replaying_it() {
    use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot};
    let mut c = Crossing::beside_bells();
    c.ring_at(FISH);
    c.ring_at(REED);
    let saves = tempfile::tempdir().unwrap();
    save_game_to_slot(&mut c.game.game_state, saves.path(), 1).unwrap();
    let slot = load_save_data_from_slot(saves.path(), 1).unwrap();
    let mut loaded = Crossing::start(NAVE);
    SceneSystem::restore_from_save_data(&mut loaded.game.game_state, &slot).unwrap();
    loaded.step(&[], 35);
    assert_eq!(loaded.number("nave_step"), 2);
    assert!(loaded.active(34) && loaded.active(35) && !loaded.active(36));
    assert!(!loaded.is_set("resonance_ready"));
    assert!(!loaded
        .sounds
        .iter()
        .any(|id| matches!(id.as_str(), "fish" | "reed")));
    loaded.ring_at(MOON);
    loaded.step(&[], 38);
    assert_eq!(loaded.number("nave_step"), 3);
    assert!(loaded.is_set("resonance_ready"));
}

#[test]
fn a_carried_pulse_cancels_the_rush_and_clears_the_lane() {
    let mut c = Crossing::start(NAVE);
    c.game
        .game_state
        .set_flag("resonance_ready", FlagValue::Bool(true));
    c.walk_to(FISH, 360);
    c.step(&[KeyW], 10);
    assert!(c.active(17));
    c.step(&[Digit2], 1);
    c.step(&[], 55);
    assert!(!c.active(16) && !c.active(17));
    assert!(c.is_set("rusher_down"));
    assert!(!c.is_set("resonance_ready"));
    assert_eq!(c.hp(), 5);
}

#[test]
fn the_complete_voyage_carries_both_memories_and_never_rings_in_passing() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 125);
    c.step(&[Digit2], 1);
    c.step(&[], 6);
    c.step(&[KeyW], 140);
    c.step(&[], 2);
    assert_eq!(c.game.active_scene_name(), Some("02_WashHouse"));
    c.west_bank();
    c.fetch_sleeve();
    assert!(c.hud_tiles().iter().any(|tile| tile == "sleeve"));
    c.fight_to_island();
    c.step(&[KeyE], 1);
    for _ in 0..3 {
        c.finish_line();
    }
    let remaining_hearts = c.hp();
    c.step(&[KeyD], 41);
    c.step(&[KeyW], 33);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some(NAVE));
    assert_eq!(c.hp(), remaining_hearts);
    assert!(c.is_set("resonance_ready"));
    c.walk_to(152, 270);
    c.confront_guard();
    c.board_boy();
    c.walk_to(235, 72);
    c.step(&[KeyE], 1);
    c.finish_line();
    c.finish_line();
    c.step(&[KeyD], 35);
    c.cross_grove();
    assert_eq!(c.conversations, ["sleeve", "sailcloth", "boy", "toy_boat"]);
    assert_eq!(c.strikes, 2);
    assert_eq!(c.number("fares"), 2);
    assert!(c.is_set("sleeve_found") && c.is_set("boat_found"));
    c.step(&[], 2);
    assert_eq!(c.hud_tiles(), ["both"]);
}

#[test]
fn a_wrong_bell_brings_back_the_defeated_rusher_with_a_full_warning() {
    let mut c = Crossing::start(NAVE);
    c.walk_to(FISH, 390);
    c.walk_to(152, 392);
    c.step(&[], 42);
    c.step(&[KeyD], 1);
    c.cast_twice();
    assert!(c.is_set("rusher_down"));
    c.walk_to(152, 270);
    c.walk_to(MOON, 232);
    c.step(&[KeyE], 1);
    c.step(&[], 34);
    assert!(c.is_set("echo_awake"));
    assert!(c.active(12));
    assert!(!c.is_set("rusher_down"));
    assert_eq!(c.hp(), 5);
    assert_eq!(c.pos(12), (80, 288));
    c.step(&[], 40);
    assert_eq!(c.hp(), 4);
    assert_eq!(c.number("nave_step"), 0);
    c.step(&[KeyW], 1);
    c.cast_twice();
    assert!(c.is_set("rusher_down"));
    assert!(!c.is_set("echo_awake"));
    c.step(&[], 5);
    c.step(&[KeyE], 1);
    c.step(&[], 3);
    assert!(c.is_set("echo_awake"));
    assert!(c.active(12));
}

#[test]
fn the_recalled_rusher_can_be_evaded_and_the_right_phrase_sends_it_away() {
    let mut c = Crossing::beside_bells();
    c.walk_to(REED, 241);
    c.step(&[KeyE], 1);
    c.step(&[], 3);
    assert!(c.active(12));
    c.walk_to(303, 241);
    c.step(&[], 65);
    assert_eq!(c.hp(), 5);
    // The leading edge of its collider stops at the water on row 13.
    assert_eq!(c.pos(12), (272, 13 * 16 + 8));
    c.walk_to(303, 270);
    c.solve();
    assert!(!c.is_set("echo_awake"));
    assert!(!c.active(12));
    assert_eq!(c.hp(), 5);
}

#[test]
fn holding_a_wrong_note_gives_one_charge_and_the_rusher_leaves_the_bell_clear() {
    let mut c = Crossing::beside_bells();
    c.walk_to(MOON, 248);
    c.step(&[KeyE], 12);
    assert!(c.active(92));
    assert!(!c.active(93));
    c.step(&[KeyE], 17);
    assert!(c.active(93));
    assert!(!c.active(92));
    c.step(&[KeyE], 110);
    assert_eq!(c.hp(), 4);
    assert_eq!(c.sounds.iter().filter(|s| *s == "moon").count(), 1);
    assert!(!c.active(92) && !c.active(93));
    assert_eq!(c.pos(12), (80, 288));
    assert!(c.active(42));
}

#[test]
fn a_saved_pulse_can_interrupt_the_recalled_rusher_before_contact() {
    let mut c = Crossing::beside_bells();
    c.game
        .game_state
        .set_flag("resonance_ready", FlagValue::Bool(true));
    c.walk_to(MOON, 248);
    c.step(&[KeyE], 1);
    c.step(&[], 41);
    assert!(c.is_set("pulse_in_reach"));
    c.step(&[Digit2], 1);
    c.step(&[], 50);
    assert_eq!(c.hp(), 5);
    assert!(!c.is_set("resonance_ready"));
    assert!(!c.is_set("echo_awake"));
    assert!(c.is_set("rusher_down"));
    assert!(!c.active(92) && !c.active(93));
}
