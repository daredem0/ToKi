use super::*;
const HALL: &str = "02_WashHouse";

impl Crossing {
    fn wait_for_mark(&mut self) {
        self.tile(27, 34);
        for _ in 0..110 {
            self.step(&[KeyA], 1);
            if self.is_set("marked") {
                return;
            }
        }
        panic!("no warning on approach at {:?}", self.kit().position);
    }

    fn wash_bell(&mut self) {
        self.tile(27, 34);
        self.tile(14, 21);
        self.step(&[], 2);
    }

    pub(super) fn west_bank(&mut self) {
        let earlier_strikes = self.strikes;
        self.wash_bell();
        assert_eq!(self.strikes, earlier_strikes);
        assert!(self.active(19));
        self.step(&[KeyE], 1);
        self.step(&[], 41);
        assert!(!self.active(19));
        assert_eq!(self.strikes, earlier_strikes + 1);
        assert!(self.is_set("wash_raised"));
        assert!(self.is_set("resonance_ready"));
    }

    pub(super) fn fetch_sleeve(&mut self) {
        self.tile(14, 10);
        self.tile(9, 10);
        self.step(&[KeyE], 1);
        assert_eq!(self.conversations.last().unwrap(), "sleeve");
        assert!(!self.is_set("sleeve_found"));
        self.finish_line();
        self.finish_line();
        assert!(self.is_set("sleeve_found"));
        self.tile(14, 21);
    }

    pub(super) fn fight_to_island(&mut self) {
        let earlier_strikes = self.strikes;
        self.tile(20, 21);
        self.step(&[], 40);
        assert!(self.active(10) && !self.active(11));
        self.cast_twice();
        self.tile(30, 21);
        self.step(&[], 45);
        assert!(self.active(11));
        self.cast_twice();
        self.tile(44, 21);
        assert!(self.is_set("wash_safe"));
        assert_eq!(self.strikes, earlier_strikes);
    }

    fn finish_mara(&mut self) {
        let n = if self.is_set("sleeve_found") { 6 } else { 5 };
        for _ in 0..n {
            assert!(self.dialogs.is_open());
            assert!(!self.is_set("laundress_aboard"));
            self.finish_line();
        }
        assert!(self.is_set("laundress_aboard"));
        assert_eq!(self.number("fares"), 1);
    }

    pub(super) fn drain_to_nave(&mut self) {
        self.tile(54, 21);
        self.step(&[KeyW], 152);
        if self.dialogs.is_open() {
            self.finish_mara();
            self.step(&[], 50);
        }
        assert_eq!(self.game.active_scene_name(), Some("03_Nave"));
        self.step(&[], 3);
    }
}
#[test]
fn the_veil_marks_once_and_a_stationary_player_loses_one_heart() {
    let mut c = Crossing::start(HALL);
    c.step(&[], 160);
    assert!(!c.is_set("marked"));
    c.wait_for_mark();
    c.step(&[], 44);
    assert_eq!(c.hp(), 5);
    c.step(&[], 3);
    assert_eq!(c.hp(), 4);
    c.step(&[], 36);
    assert_eq!(c.hp(), 4);
    assert!(!c.is_set("marked"));
}
#[test]
fn the_wailers_circle_stays_on_the_floor_through_a_backstep() {
    let mut c = Crossing::start(HALL);
    c.wait_for_mark();
    let mark = |c: &Crossing| {
        c.game
            .game_state
            .world()
            .entity_manager()
            .get_entity(41)
            .unwrap()
            .position
    };
    let start = mark(&c);
    c.step(&[Space], 9);
    assert_eq!(mark(&c), start);
    assert!(c.is_set("marked"));
    c.step(&[], 45);
    assert_eq!(c.hp(), 5);
}

#[test]
fn the_dry_lane_changes_one_line_and_boarding_waits_for_the_farewell() {
    for sleeve in [false, true] {
        let mut c = Crossing::start(HALL);
        c.west_bank();
        if sleeve {
            c.fetch_sleeve();
        }
        c.fight_to_island();
        c.step(&[KeyE], 1);
        assert_eq!(
            c.conversations.last().unwrap(),
            if sleeve { "sailcloth" } else { "laundress" }
        );
        c.finish_mara();
        c.step(&[KeyE], 1);
        assert!(!c.dialogs.is_open());
        c.step(&[], 55);
        assert!(c.active(64));
        assert_eq!(c.sounds.iter().filter(|s| *s == "glass").count(), 1);
        c.drain_to_nave();
        assert!(c.is_set("laundress_aboard"));
        assert_eq!(c.is_set("sleeve_found"), sleeve);
        assert!(c.is_set("resonance_ready"));
        assert_eq!(c.number("fares"), 1);
    }
}

#[test]
fn stairs_start_the_conversation_if_kit_walks_past_the_passenger() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.fight_to_island();
    c.tile(54, 21);
    c.step(&[KeyW, KeyE], 150);
    assert_eq!(c.game.active_scene_name(), Some(HALL));
    assert_eq!(c.conversations, ["laundress"]);
    c.finish_mara();
    c.step(&[], 55);
    assert_eq!(c.game.active_scene_name(), Some("03_Nave"));
    assert_eq!(c.sounds.iter().filter(|s| *s == "glass").count(), 1);
}

#[test]
fn the_bridge_never_gives_a_free_recharge_or_a_second_strike_on_retry() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.fetch_sleeve();
    c.tile(20, 21);
    c.step(&[], 50);
    assert!(c.is_set("pulse_in_reach"));
    c.step(&[Digit2], 1);
    c.step(&[], 4);
    assert!(!c.is_set("pulse_in_reach"));
    assert!(!c.is_set("resonance_ready"));
    c.tile(30, 21);
    c.step(&[], 510);
    assert_eq!(c.game.active_scene_name(), Some("03_Adrift"));
    c.step(&[], 3);
    c.step(&[KeyE], 1);
    c.step(&[], 2);
    assert_eq!(c.game.active_scene_name(), Some(HALL));
    assert_eq!(c.hp(), 5);
    assert!(c.is_set("sleeve_found"));
    assert!(c.is_set("wash_raised"));
    assert!(!c.is_set("resonance_ready"));
    c.wash_bell();
    c.tile(20, 21);
    assert_eq!(c.strikes, 1);
    assert!(!c.is_set("resonance_ready"));
}

#[test]
fn load_mid_rise_finishes_the_same_crossing_without_replaying_the_bell() {
    use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot};
    let mut c = Crossing::start(HALL);
    c.wash_bell();
    c.step(&[KeyE], 1);
    c.step(&[], 9);
    assert_eq!(c.strikes, 1);
    let saves = tempfile::tempdir().unwrap();
    save_game_to_slot(&mut c.game.game_state, saves.path(), 1).unwrap();
    let slot = load_save_data_from_slot(saves.path(), 1).unwrap();
    let mut loaded = Crossing::start(HALL);
    SceneSystem::restore_from_save_data(&mut loaded.game.game_state, &slot).unwrap();
    loaded.step(&[], 38);
    assert!(loaded.is_set("resonance_ready"));
    assert_eq!(loaded.strikes, 0);
    loaded.tile(20, 21);
}
#[test]
fn entering_the_wash_house_after_spending_the_charge_keeps_it_empty() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 125);
    c.step(&[Digit2], 1);
    c.step(&[], 6);
    c.step(&[KeyW], 140);
    c.step(&[], 3);
    c.enter_wash();
    assert_eq!(c.game.active_scene_name(), Some(HALL));
    assert!(!c.is_set("resonance_ready"));
    assert!(!c.is_set("pulse_in_reach"));
    assert_eq!(c.x(), 520);
    c.step(&[KeyA], 30);
    assert!(c.x() < 490);
}
#[test]
fn the_rail_keeps_a_fast_backstep_out_of_the_water_before_the_strike() {
    let mut c = Crossing::start(HALL);
    c.wash_bell();
    assert!(!c.is_set("wash_raised"));
    c.tile(19, 21);
    c.step(&[KeyA], 1);
    c.step(&[Space], 9);
    assert!(c.x() < 320);
    assert_eq!(c.strikes, 0);
}
#[test]
fn wash_house_has_no_component_warnings() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../example_project/OneFareShort/scenes/02_WashHouse.json");
    let hall = load_scene_from_path(&path).unwrap();
    for entity in hall.entities() {
        let stored = hall.stored_entity(entity.id).unwrap();
        let warnings = toki_core::entity::validate_stored_entity_warnings(&stored);
        assert!(
            warnings.is_empty(),
            "{} #{} {warnings:?}",
            entity.category,
            entity.id
        );
    }
}
#[test]
fn a_pulse_beside_the_laundress_never_spends_a_charge() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.fight_to_island();
    assert!(c.is_set("resonance_ready"));
    c.step(&[Digit2], 1);
    c.step(&[], 3);
    assert!(c.is_set("resonance_ready"));
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["laundress"]);
}

#[test]
fn the_loft_and_yard_do_not_bypass_the_guards() {
    let mut c = Crossing::start(HALL);
    c.tile(39, 43);
    c.tile(39, 37);
    c.tile(45, 37);
    c.step(&[KeyW, KeyE], 124);
    assert!(c.y() >= 29 * 16);
    assert!(!c.is_set("wash_yard"));
    c.tile(45, 37);
    c.tile(39, 43);
    c.wash_bell();
    c.tile(14, 9);
    c.tile(33, 9);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["loft"]);
    c.finish_line();
    assert!(c.is_set("loft_read"));
    c.tile(42, 9);
    c.step(&[KeyS, KeyE], 106);
    assert!(!c.is_set("wash_ladder"));
    assert!(!c.is_set("wash_safe"));
    assert!(c.y() < 13 * 16);
    assert_eq!(c.strikes, 0);
}

#[test]
fn the_dry_lane_never_draws_the_guards_away_from_their_posts() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.tile(14, 9);
    c.tile(33, 9);
    c.step(&[], 280);
    assert!(!c.active(10) && !c.active(11));
    assert!(!c.is_set("wash_safe"));
}

#[test]
fn walk_past_the_wash_house_bell_then_ring_from_another_side() {
    let mut c = Crossing::start(HALL);
    c.wash_bell();
    c.tile(14, 19);
    assert_eq!(c.strikes, 0);
    assert!(c.active(19));
    c.step(&[KeyE], 65);
    assert!(c.is_set("wash_raised"));
    assert_eq!(c.strikes, 1);
    assert!(!c.active(19));
}

#[test]
fn both_shortcuts_reopen_silently_and_the_late_cuff_does_not_duplicate_a_fare() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.fight_to_island();
    c.step(&[KeyE], 1);
    c.finish_mara();
    c.step(&[], 42);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["laundress", "needle"]);
    c.finish_line();
    c.tile(42, 17);
    c.step(&[KeyE], 1);
    assert!(c.is_set("wash_ladder"));
    c.tile(42, 10);
    c.tile(14, 10);
    c.fetch_sleeve();
    c.tile(45, 27);
    c.step(&[KeyE], 1);
    assert!(c.is_set("wash_yard"));
    c.tile(45, 37);
    let health = c.hp();
    SceneSystem::transition(&mut c.game.game_state, HALL, "drain").unwrap();
    c.step(&[], 4);
    assert_eq!(c.hp(), health);
    assert_eq!(c.number("fares"), 1);
    assert_eq!(c.strikes, 1);
    assert!(c.is_set("wash_safe") && c.is_set("resonance_ready"));
    assert!(!c.active(10) && !c.active(11) && !c.active(12));
    assert!(c.active(64));
    c.tile(54, 21);
    c.tile(45, 37);
    c.tile(45, 21);
    c.tile(42, 9);
    assert_eq!(c.conversations, ["laundress", "needle", "sleeve"]);
    assert_eq!(c.sounds.iter().filter(|s| *s == "glass").count(), 1);
}
