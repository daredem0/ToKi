use super::*;

impl Crossing {
    pub(super) fn count_fares(&mut self) {
        assert_eq!(self.conversations, ["mother"]);
        assert!(self.hud_tiles().is_empty());
        for _ in 0..5 {
            assert!(self.dialogs.is_open());
            assert!(!self.is_set("heard_mother"));
            self.finish_line();
        }
        assert!(!self.dialogs.is_open());
        assert!(self.is_set("heard_mother"));
        assert!(!self.hud_tiles().is_empty());
        assert!(!self.is_set("quay_raised"));
        self.conversations.clear();
    }

    pub(super) fn tile(&mut self, x: i32, y: i32) {
        self.walk_to(x * 16 + 8, y * 16 + 8);
    }

    fn door(&mut self, room: &str, x: i32, y: i32) {
        self.step(&[KeyE], 1);
        assert_eq!(self.game.active_scene_name(), Some(room));
        self.step(&[], 3);
        assert_eq!((self.x(), self.y()), (16 * x + 8, 16 * y + 8));
        assert!(!self.dialogs.is_open());
    }

    fn discover(&mut self, id: &str, flag: &str) {
        self.step(&[KeyE], 1);
        assert_eq!(self.conversations.last().unwrap(), id);
        assert!(!self.is_set(flag));
        self.finish_line();
        assert!(self.is_set(flag));
        assert!(!self.dialogs.is_open());
    }
}

#[test]
fn the_rail_holds_each_line_before_free_exploration() {
    let mut c = Crossing::start("01_Quay");
    assert_eq!((c.x(), c.y()), (392, 472));
    c.count_fares();
    c.tile(22, 29);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["footing"]);
    assert_eq!(c.strikes, 0);
}

#[test]
fn both_homes_return_to_their_own_door_without_erasing_discoveries() {
    let mut c = Crossing::start("01_Quay");
    c.count_fares();
    c.tile(24, 25);
    c.tile(12, 29);
    c.tile(8, 28);
    c.door("01_Cottage", 10, 8);
    c.tile(7, 6);
    c.discover("stove", "bowls_found");
    c.tile(10, 8);
    c.door("01_Quay", 8, 29);
    c.tile(12, 18);
    c.tile(7, 15);
    c.discover("graves", "letter_found");
    c.tile(7, 18);
    c.tile(12, 21);
    c.tile(24, 21);
    c.tile(34, 24);
    c.tile(41, 23);
    c.door("01_Boathouse", 10, 8);
    c.tile(12, 6);
    c.discover("ledger", "ledger_found");
    c.tile(10, 8);
    c.door("01_Quay", 41, 24);
    for flag in [
        "bowls_found",
        "ledger_found",
        "letter_found",
        "heard_mother",
    ] {
        assert!(c.is_set(flag), "{flag}");
    }
    assert_eq!(c.strikes, 0);
    assert_eq!(c.conversations, ["stove", "graves", "ledger"]);
}

#[test]
fn returning_with_a_wound_keeps_the_road_and_never_awards_a_second_charge() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 196);
    assert!(c.hp() < 5);
    c.cast_twice();
    assert!(c.is_set("hood_down"));
    let health = c.hp();
    c.tile(23, 25);
    c.tile(12, 29);
    c.tile(8, 28);
    c.door("01_Cottage", 10, 8);
    assert_eq!(c.hp(), health);
    c.door("01_Quay", 8, 29);
    assert_eq!(c.hp(), health);
    assert!(c.is_set("quay_raised") && c.is_set("resonance_ready"));
    assert!(!c.active(10) && !c.active(20));
    assert!(c.active(22) && c.active(23) && c.active(24));
    assert_eq!(c.strikes, 1);
}

#[test]
fn the_market_lane_leads_directly_to_the_bell() {
    let mut c = Crossing::start("01_Quay");
    c.count_fares();
    c.step(&[KeyW], 200);
    assert!(c.active(18));
    c.step(&[KeyE], 1);
    assert_eq!(c.strikes, 1);
}

#[test]
fn every_cut_holds_for_its_full_length_and_delivers_one_count() {
    let mut c = Crossing::start("00_Opening");
    let keys = [KeyW, KeyD, Space, KeyE, Digit1, Digit2];
    let start = (c.x(), c.y());
    for tick in 1..1440 {
        assert_eq!(c.game.active_scene_name(), Some("00_Opening"));
        assert_eq!(c.number("opening_tick"), tick);
        for actor in c.game.game_state.world().entity_manager().active_entities() {
            let entity = c
                .game
                .game_state
                .world()
                .entity_manager()
                .get_entity(actor)
                .unwrap();
            if let Some(clip) = &entity.rendering.animation_controller {
                assert!(
                    clip.current_tile_name().is_ok(),
                    "Missing frame for {actor} at tick {tick}"
                );
            }
        }
        let frame = c.game.game_state.presentation_frame().unwrap();
        assert_eq!(frame.camera_origin, glam::ivec2(0, (tick / 300) * 288));
        if tick % 300 == 0 {
            assert!(c.hud_tiles().is_empty());
            assert_eq!(c.hp(), 5);
            assert_eq!((c.x(), c.y()), start);
            assert!(!c.is_set("quay_raised"));
        }
        c.step(&keys, 1);
    }
    assert_eq!(c.game.active_scene_name(), Some("01_Quay"));
    c.step(&[], 1);
    assert_eq!(c.hp(), 5);
    assert!(!c.is_set("resonance_ready"));
    assert_eq!(c.strikes, 0);
    c.count_fares();
    c.step(&[KeyW], 10);
    assert!(c.y() < 472);
}

#[test]
fn a_skip_in_each_shot_cannot_skip_a_line_or_change_the_voyage() {
    for tick in [1, 300, 600, 900, 1200, 1410] {
        let mut c = Crossing::start("00_Opening");
        c.step(&[], tick - 1);
        c.game.game_state.hold_presentation_skip(true);
        c.step(&[KeyW, KeyE, Digit1, Space], 29);
        assert_eq!(c.game.active_scene_name(), Some("00_Opening"));
        c.step(&[], 1);
        assert_eq!(c.game.active_scene_name(), Some("01_Quay"));
        c.step(&[], 1);
        assert_eq!(c.hp(), 5);
        assert_eq!((c.x(), c.y()), (392, 472));
        assert_eq!(c.strikes, 0);
        assert!(!c.is_set("resonance_ready"));
        c.count_fares();
    }
}

#[test]
fn the_wash_house_exit_returns_to_a_quiet_crossing_with_no_refill() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 125);
    c.step(&[Digit2], 1);
    c.step(&[], 6);
    c.step(&[KeyW], 140);
    c.step(&[], 3);
    c.enter_wash();
    assert_eq!(c.game.active_scene_name(), Some("02_WashHouse"));
    assert!(!c.is_set("resonance_ready"));
    let health = c.hp();
    c.tile(34, 43);
    c.door("02_Streets", 27, 9);
    c.tile(27, 16);
    c.step(&[KeyE], 1);
    c.tile(27, 35);
    c.step(&[KeyS], 40);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some("01_Quay"));
    assert!(!c.is_set("wash_attempt"));
    c.step(&[KeyS], 142);
    assert!(c.y() > 284);
    assert_eq!(c.hp(), health);
    assert!(!c.active(10) && !c.active(20));
    assert!(!c.is_set("resonance_ready"));
    assert!(c.conversations.is_empty());
    assert_eq!(c.strikes, 1);
}

#[test]
fn the_tide_gauge_and_fish_sign_tell_their_stories_without_ringing() {
    let mut c = Crossing::start("01_Quay");
    c.count_fares();
    c.tile(24, 25);
    c.tile(12, 29);
    for id in ["tide_post", "fish_sign"] {
        c.step(&[KeyE], 1);
        assert_eq!(c.conversations.last().unwrap(), id);
        c.finish_line();
        assert!(c.dialogs.is_open());
        c.finish_line();
        if id == "tide_post" {
            c.tile(12, 20);
            c.tile(18, 20);
        }
    }
    assert_eq!(c.number("fares"), 0);
    assert_eq!(c.strikes, 0);
    assert!(!c.is_set("quay_raised"));
}
