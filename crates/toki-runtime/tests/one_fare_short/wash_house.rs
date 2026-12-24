use super::*;
const HALL: &str = "02_WashHouse";

impl Crossing {
    fn wait_for_mark(&mut self) {
        for _ in 0..70 {
            self.step(&[KeyA], 1);
            if self.is_set("marked") {
                return;
            }
        }
        panic!(
            "No warning on approach at position {:?}",
            self.kit().position
        );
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
fn the_linen_island_cannot_be_reached_from_the_entry_bank() {
    let mut c = Crossing::start(HALL);
    c.step(&[KeyD], 54);
    c.step(&[KeyW], 70);
    assert!(c.y() >= 208);
    assert!(c.conversations.is_empty());
    assert!(!c.is_set("wash_raised"));
}
impl Crossing {
    pub(super) fn west_bank(&mut self) {
        let earlier_strikes = self.strikes;
        self.step(&[KeyA], 57);
        self.cast_twice();
        assert!(!self.is_set("marked"));
        self.step(&[KeyA], 92);
        assert!((70..=74).contains(&self.x()), "at {}", self.x());
        self.step(&[KeyW], 53);
        self.step(&[], 2);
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
        self.step(&[KeyW], 53);
        self.step(&[KeyD], 102);
        self.step(&[KeyE], 1);
        assert_eq!(self.conversations.last().unwrap(), "sleeve");
        assert!(!self.is_set("sleeve_found"));
        self.finish_line();
        self.finish_line();
        assert!(self.is_set("sleeve_found"));
        self.step(&[KeyA], 102);
        self.step(&[KeyS], 53);
    }
    pub(super) fn fight_to_island(&mut self) {
        let earlier_strikes = self.strikes;
        // Draw the first guard west, then advance until the second guard gives chase.
        self.step(&[KeyD], 34);
        self.step(&[], 64);
        self.cast_twice();
        self.step(&[KeyD], 82);
        self.cast_twice();
        self.step(&[KeyD], 75);
        assert!(
            (354..=365).contains(&self.x()),
            "island at {} {}",
            self.x(),
            self.y()
        );
        assert!(self.is_set("wash_safe"));
        assert_eq!(self.strikes, earlier_strikes);
    }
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
        c.finish_line();
        if sleeve {
            c.finish_line();
        }
        assert!(!c.is_set("laundress_aboard"));
        c.finish_line();
        assert!(c.is_set("laundress_aboard"));
        c.step(&[KeyE], 1);
        assert!(!c.dialogs.is_open());
        assert_eq!(c.game.game_state.flag("fares"), Some(&FlagValue::Int(1)));
        c.step(&[KeyD], 41);
        c.step(&[KeyW], 33);
        assert_eq!(c.game.active_scene_name(), Some("03_Nave"));
        c.step(&[], 3);
        assert!(c.is_set("laundress_aboard"));
        assert_eq!(c.is_set("sleeve_found"), sleeve);
        assert!(c.is_set("resonance_ready"));
        assert_eq!(c.game.game_state.flag("fares"), Some(&FlagValue::Int(1)));
    }
}
#[test]
fn stairs_start_the_conversation_if_kit_walks_past_the_passenger() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.fight_to_island();
    c.step(&[KeyD], 42);
    c.step(&[KeyW], 34);
    assert_eq!(c.game.active_scene_name(), Some(HALL));
    assert_eq!(c.conversations, ["laundress"]);
    c.finish_line();
    assert!(!c.is_set("laundress_aboard"));
    c.finish_line();
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some("03_Nave"));
    assert!(c.is_set("laundress_aboard"));
}
#[test]
fn the_bridge_never_gives_a_free_recharge_or_a_second_strike_on_retry() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.fetch_sleeve();
    c.step(&[KeyD], 43);
    c.step(&[], 55);
    assert!(c.is_set("pulse_in_reach"));
    c.step(&[Digit2], 1);
    c.step(&[], 4);
    assert!(!c.is_set("pulse_in_reach"));
    assert!(!c.is_set("resonance_ready"));
    c.step(&[KeyD], 68);
    c.step(&[], 480);
    assert_eq!(c.game.active_scene_name(), Some("03_Adrift"));
    c.step(&[], 3);
    c.step(&[KeyE], 1);
    c.step(&[], 2);
    assert_eq!(c.game.active_scene_name(), Some(HALL));
    assert_eq!(c.hp(), 5);
    assert!(c.is_set("sleeve_found"));
    assert!(c.is_set("wash_raised"));
    assert!(!c.is_set("resonance_ready"));
    c.step(&[KeyA], 57);
    c.cast_twice();
    c.step(&[KeyA], 92);
    c.step(&[KeyW], 53);
    c.step(&[KeyD], 37);
    assert!(c.x() > 110);
    assert_eq!(c.strikes, 1);
    assert!(!c.is_set("resonance_ready"));
}
#[test]
fn load_mid_rise_finishes_the_same_crossing_without_replaying_the_bell() {
    use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot};
    let mut c = Crossing::start(HALL);
    c.step(&[KeyA], 149);
    c.step(&[KeyW], 53);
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
    loaded.step(&[KeyD], 37);
    assert!(loaded.x() > 110);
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
    assert_eq!(c.game.active_scene_name(), Some(HALL));
    assert!(!c.is_set("resonance_ready"));
    assert!(!c.is_set("pulse_in_reach"));
    assert_eq!(c.x(), 296);
    c.step(&[KeyA], 30);
    assert!(c.x() < 260);
}
#[test]
fn the_rail_keeps_a_fast_backstep_out_of_the_water_before_the_strike() {
    let mut c = Crossing::start(HALL);
    c.step(&[KeyA], 149);
    c.step(&[KeyW], 40);
    assert!(!c.is_set("wash_raised"));
    c.step(&[KeyD], 12);
    c.step(&[KeyA], 1);
    c.step(&[Space], 9);
    assert!(c.x() < 96);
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
fn the_dry_lane_never_draws_the_guards_away_from_their_posts() {
    let mut c = Crossing::start(HALL);
    c.west_bank();
    c.step(&[KeyW], 53);
    c.step(&[KeyD], 102);
    c.step(&[], 280);
    for id in [10, 11] {
        assert!(
            !c.game
                .game_state
                .world()
                .entity_manager()
                .get_entity(id)
                .unwrap()
                .active,
            "Guard {id} pursued Kit across the trough"
        );
    }
}

#[test]
fn walk_past_the_wash_house_bell_then_ring_from_another_side() {
    let mut c = Crossing::start(HALL);
    c.step(&[KeyA], 149);
    c.step(&[KeyW], 79);
    c.step(&[], 2);
    assert_eq!(c.strikes, 0);
    assert!(c.active(19));
    c.step(&[KeyE], 65);
    assert!(c.is_set("wash_raised"));
    assert_eq!(c.strikes, 1);
    assert!(!c.active(19));
}
