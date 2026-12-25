use super::*;
pub(super) const NAVE: &str = "03_Nave";
const MOON: i32 = 424;
const FISH: i32 = 488;
const REED: i32 = 552;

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

    fn approach_nave_bells(&mut self) {
        self.walk_to(456, 888);
        self.walk_to(456, 686);
        self.walk_to(FISH, 686);
        assert!(self.is_set("nave_safe"));
    }

    fn beside_bells() -> Self {
        let mut c = Self::start(NAVE);
        c.approach_nave_bells();
        assert_eq!(c.hp(), 5);
        assert!(c.is_set("nave_safe"));
        c
    }

    fn ring_at(&mut self, x: i32) {
        self.walk_to(x, 664);
        self.step(&[KeyE], 1);
        self.step(&[], 4);
        self.walk_to(x, 686);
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
    c.walk_to(FISH, 870);
    assert!((1..=8).contains(&c.number("rush")));
    c.step(&[], 28);
    assert_eq!(c.pos(12), (FISH, 792));
    assert_eq!(c.hp(), 5);
    c.step(&[], 37);
    assert_eq!(c.hp(), 4);
    assert_eq!(c.pos(12), (FISH, 872));
    c.step(&[], 45);
    assert_eq!(c.pos(12), (FISH, 872));
    assert_eq!(c.hp(), 4);
}

#[test]
fn a_sidestep_escapes_the_locked_lane_and_leaves_time_for_two_casts() {
    let mut c = Crossing::start(NAVE);
    c.walk_to(FISH, 870);
    c.walk_to(456, 872);
    c.step(&[], 42);
    assert_eq!(c.pos(12), (FISH, 872));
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
                c.walk_to(x + 28, 686);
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
    c.walk_to(344, 716);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["carving"]);
    c.finish_line();
    c.walk_to(FISH, 664);
    c.step(&[], 25);
    assert_eq!(c.number("nave_step"), 0);
    assert!(c.active(52));
    c.step(&[KeyE], 100);
    c.step(&[], 3);
    assert_eq!(c.number("nave_step"), 1);
    assert_eq!(c.sounds.iter().filter(|s| *s == "fish").count(), 1);
    c.step(&[KeyW], 70);
    assert!(c.y() >= 624);
    assert_eq!(c.hp(), 5);
}

impl Crossing {
    fn confront_guard(&mut self) {
        let hearts = self.hp();
        self.solve();
        self.walk_to(FISH, 532);
        for _ in 0..155 {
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

    fn wait_for_alarm(&mut self) {
        for _ in 0..4 {
            self.finish_line();
            assert!(!self.is_set("boy_aboard"));
            assert_eq!(self.number("fares"), 1);
        }
        self.finish_line();
        assert_eq!(self.number("fares"), 2);
        assert!(self.is_set("boy_aboard") && !self.active(13));
        assert!(self.active(14) && !self.active(94));
        assert!(!self.is_set("alarm_heard"));
        assert!(self.is_set("speaking"));
        assert!(self.hud_tiles().iter().any(|tile| tile == "roof0"));
        self.step(&[], 108);
        assert!(self.hud_tiles().iter().any(|tile| tile == "roof18"));
        self.step(&[], 96);
        assert!(!self.hud_tiles().iter().any(|tile| tile.starts_with("roof")));
        assert!(self.active(97) && !self.is_set("speaking"));
        self.step(&[], 48);
        assert!(!self.active(97));
        assert_eq!(self.conversations.last().unwrap(), "nave_alarm");
        self.finish_line();
        assert!(self.is_set("alarm_heard"));
        assert!(!self.active(95));
    }

    fn board_boy(&mut self) {
        self.walk_to(FISH, 322);
        self.walk_to(FISH, 256);
        self.walk_to(456, 256);
        self.step(&[KeyE], 1);
        assert_eq!(self.conversations.last().unwrap(), "boy");
        self.wait_for_alarm();
    }

    pub(super) fn board_pip_from_drain(&mut self) {
        assert_eq!(self.game.active_scene_name(), Some(NAVE));
        self.approach_nave_bells();
        self.confront_guard();
        self.board_boy();
    }

    fn find_toy(&mut self) {
        self.walk_to(600, 256);
        self.walk_to(752, 256);
        self.walk_to(752, 384);
        self.walk_to(712, 384);
        self.step(&[KeyE], 1);
        assert_eq!(self.conversations.last().unwrap(), "toy_boat");
        self.finish_line();
        assert!(!self.is_set("boat_found"));
        self.finish_line();
        assert!(self.is_set("boat_found"));
        let memory = if self.is_set("sleeve_found") {
            "both"
        } else {
            "boat"
        };
        assert!(self.hud_tiles().iter().any(|tile| tile == memory));
    }

    pub(super) fn fetch_toy_and_enter_grove(&mut self) {
        self.find_toy();
        self.walk_to(752, 260);
        self.walk_to(792, 260);
        self.step(&[KeyW], 58);
        self.step(&[], 2);
        assert_eq!(self.game.active_scene_name(), Some(grove::GROVE));
    }
}

#[test]
fn the_altar_boards_once_and_the_optional_boat_does_not_spend_a_fare() {
    let mut c = Crossing::beside_bells();
    c.confront_guard();
    assert!(!c.is_set("resonance_ready"));
    c.board_boy();
    c.step(&[KeyE], 1);
    assert!(!c.dialogs.is_open());
    c.fetch_toy_and_enter_grove();
    assert_eq!(c.conversations, ["boy", "nave_alarm", "toy_boat"]);
    assert_eq!(c.number("fares"), 2);
}

#[test]
fn the_stairs_cannot_skip_the_boy_even_if_kit_slips_past_the_guard() {
    let mut c = Crossing::beside_bells();
    c.solve();
    c.walk_to(470, 550);
    c.walk_to(456, 550);
    c.walk_to(456, 340);
    c.walk_to(488, 256);
    c.walk_to(624, 256);
    c.walk_to(792, 256);
    c.step(&[KeyW], 45);
    assert_eq!(c.game.active_scene_name(), Some(NAVE));
    assert_eq!(c.conversations, ["boy"]);
    assert!(c.is_set("resonance_ready"));
    c.wait_for_alarm();
    c.step(&[KeyW], 45);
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
    c.walk_to(FISH, 612);
    c.step(&[], 500);
    assert_eq!(c.game.active_scene_name(), Some("03_Adrift"));
    c.step(&[], 3);
    c.step(&[KeyE], 1);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some(NAVE));
    assert_eq!(c.hp(), 5);
    assert_eq!(c.number("fares"), 1);
    assert_eq!(c.number("nave_step"), 3);
    c.approach_nave_bells();
    c.walk_to(FISH, 612);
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
    c.walk_to(FISH, 870);
    c.walk_to(456, 870);
    c.step(&[], 188);
    assert_eq!(c.pos(12), (FISH, 792));
    assert_eq!(c.number("rush"), 0);
    c.walk_to(FISH, 870);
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
    c.walk_to(FISH, 626);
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
    assert!(c.pos(10).1 > 450, "guard still at {:?}", c.pos(10));
}

#[test]
fn a_new_tap_can_retry_the_same_bell_without_leaving_it() {
    let mut c = Crossing::beside_bells();
    c.walk_to(FISH, 648);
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
    c.walk_to(FISH, 840);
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
fn a_wrong_bell_brings_back_the_defeated_rusher_with_a_full_warning() {
    let mut c = Crossing::start(NAVE);
    c.walk_to(FISH, 870);
    c.walk_to(456, 872);
    c.step(&[], 42);
    c.step(&[KeyD], 1);
    c.cast_twice();
    assert!(c.is_set("rusher_down"));
    c.walk_to(456, 686);
    c.walk_to(MOON, 648);
    c.step(&[KeyE], 1);
    c.step(&[], 34);
    assert!(c.is_set("echo_awake"));
    assert!(c.active(12));
    assert!(!c.is_set("rusher_down"));
    assert_eq!(c.hp(), 5);
    assert_eq!(c.pos(12), (416, 704));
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
    c.walk_to(REED, 657);
    c.step(&[KeyE], 1);
    c.step(&[], 3);
    assert!(c.active(12));
    c.walk_to(575, 657);
    c.step(&[], 65);
    assert_eq!(c.hp(), 5);
    // The leading edge of its collider stops at the water on row 39.
    assert_eq!(c.pos(12), (544, 39 * 16 + 8));
    c.walk_to(575, 686);
    c.solve();
    assert!(!c.is_set("echo_awake"));
    assert!(!c.active(12));
    assert_eq!(c.hp(), 5);
}

#[test]
fn holding_a_wrong_note_gives_one_charge_and_the_rusher_leaves_the_bell_clear() {
    let mut c = Crossing::beside_bells();
    c.walk_to(MOON, 664);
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
    assert_eq!(c.pos(12), (416, 704));
    assert!(c.active(42));
}

#[test]
fn a_saved_pulse_can_interrupt_the_recalled_rusher_before_contact() {
    let mut c = Crossing::beside_bells();
    c.game
        .game_state
        .set_flag("resonance_ready", FlagValue::Bool(true));
    c.walk_to(MOON, 664);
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

#[test]
fn the_register_and_crypt_explain_the_empty_seat_without_unlocking_a_bypass() {
    let mut c = Crossing::start(NAVE);
    c.walk_to(456, 890);
    c.walk_to(456, 822);
    c.walk_to(230, 822);
    c.walk_to(200, 822);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["register"]);
    c.finish_line();
    assert!(c.is_set("register_read"));
    c.walk_to(168, 816);
    c.walk_to(168, 630);
    c.walk_to(168, 438);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["register", "crypt"]);
    c.finish_line();
    assert!(c.is_set("crypt_read"));
    c.walk_to(168, 676);
    c.walk_to(344, 676);
    c.walk_to(FISH, 676);
    c.step(&[KeyW], 66);
    assert!(c.y() >= 624);
    assert_eq!(c.number("nave_step"), 0);
    assert_eq!(c.number("fares"), 1);
    assert_eq!(c.hp(), 5);
}

#[test]
fn the_chapel_screen_opens_only_from_the_altar_and_stays_open_on_reentry() {
    let mut c = Crossing::beside_bells();
    c.walk_to(670, 684);
    c.walk_to(794, 684);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["waterline"]);
    c.finish_line();
    assert!(c.is_set("waterline_read"));
    c.walk_to(776, 692);
    c.step(&[KeyW], 121);
    assert!(c.y() >= 560 && c.active(95));
    c.walk_to(776, 686);
    c.walk_to(584, 686);
    c.confront_guard();
    c.board_boy();
    c.find_toy();
    let hearts = c.hp();
    c.sounds.clear();
    SceneSystem::transition(&mut c.game.game_state, NAVE, "east").unwrap();
    c.step(&[], 2);
    assert_eq!(c.hp(), hearts);
    assert_eq!(c.number("fares"), 2);
    assert!(c.is_set("boat_found") && c.is_set("alarm_heard"));
    for id in [10, 12, 13, 14, 15, 20, 37, 50, 94, 95] {
        assert!(!c.active(id), "actor {id} reappeared");
    }
    assert!(c.active(25) && c.active(28));
    assert!(!c.is_set("resonance_ready"));
    c.walk_to(776, 400);
    c.walk_to(776, 590);
    c.walk_to(776, 692);
    assert!(c.sounds.is_empty());
    assert_eq!(
        c.conversations,
        ["waterline", "boy", "nave_alarm", "toy_boat"]
    );
}

#[test]
fn the_cloister_returns_to_the_drain_without_a_second_fare_or_stair_loop() {
    let mut c = Crossing::start(NAVE);
    assert!(c.is_set("heard_mother") && c.is_set("quay_raised") && c.is_set("tide_seen"));
    assert!(c.is_set("wash_raised") && c.is_set("laundress_aboard"));
    c.walk_to(FISH, 1096);
    assert!(c.active(117));
    c.step(&[KeyE], 1);
    c.step(&[KeyE], 15);
    assert_eq!(c.game.active_scene_name(), Some("02_WashHouse"));
    assert_eq!(c.number("fares"), 1);
    c.step(&[KeyW], 27);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some(NAVE));
    assert_eq!(c.number("fares"), 1);
    assert!(c.conversations.is_empty());
}

#[test]
fn restoring_the_roof_memory_keeps_the_second_fare_and_continues_to_the_alarm() {
    use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot};
    let mut c = Crossing::beside_bells();
    c.confront_guard();
    c.walk_to(FISH, 256);
    c.walk_to(456, 256);
    c.step(&[KeyE], 1);
    for _ in 0..5 {
        c.finish_line();
    }
    c.step(&[], 60);
    assert!(c.hud_tiles().iter().any(|tile| tile == "roof10"));
    let saves = tempfile::tempdir().unwrap();
    save_game_to_slot(&mut c.game.game_state, saves.path(), 1).unwrap();
    let slot = load_save_data_from_slot(saves.path(), 1).unwrap();
    let mut loaded = Crossing::start(NAVE);
    SceneSystem::restore_from_save_data(&mut loaded.game.game_state, &slot).unwrap();
    loaded.step(&[], 1);
    assert!(loaded.hud_tiles().iter().any(|tile| tile == "roof10"));
    assert_eq!(loaded.number("fares"), 2);
    assert!(!loaded.active(13) && !loaded.active(94));
    assert!(loaded.active(14) && loaded.active(95));
    loaded.step(&[], 181);
    assert_eq!(loaded.conversations, ["nave_alarm"]);
    loaded.finish_line();
    assert!(loaded.is_set("alarm_heard"));
    assert!(!loaded.active(95));
}
