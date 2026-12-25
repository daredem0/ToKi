use super::*;
use toki_core::menu::MenuInput;

impl Crossing {
    fn watch_board(&mut self, accept: bool) {
        self.tile(24, 35);
        self.step(&[KeyE], 1);
        assert_eq!(self.conversations.last().unwrap(), "watch");
        self.finish_line();
        if accept {
            self.dialogs
                .handle_input(MenuInput::Down, &self.game.game_state);
        }
        self.finish_line();
        self.finish_line();
        self.step(&[], 3);
        assert_eq!(self.is_set("consent"), accept);
    }
    fn bell_eye(&mut self, x: i32) {
        self.tile(x - 14, 8);
        self.tile(x - 14, 7);
        self.step(&[KeyE], 1);
        self.step(&[], 2);
    }
    pub(super) fn open_watch(&mut self) {
        self.watch_board(true);
        assert_eq!(self.number("pit_phase"), 1);
        self.bell_eye(17);
        assert_eq!(self.number("pit_phase"), 2);
        assert!(self.active(10));
        self.bell_eye(31);
        assert_eq!(self.number("pit_phase"), 3);
        assert!(!self.active(10));
        assert_eq!(self.number("pit_hits"), 0);
    }
}

#[test]
fn the_winch_and_the_default_choice_leave_the_grove_accessible() {
    let mut c = Crossing::start("04_Pit");
    c.tile(24, 37);
    c.tile(10, 37);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["tally"]);
    c.finish_line();
    c.tile(24, 37);
    c.watch_board(false);
    c.step(&[KeyS], 160);
    assert_eq!(c.game.active_scene_name(), Some("03b_Grove"));
}
#[test]
fn the_east_eye_stays_shut_until_the_west_bell_rings() {
    let mut c = Crossing::start("04_Pit");
    c.watch_board(true);
    c.step(&[Digit1], 1);
    c.bell_eye(31);
    assert_eq!(c.number("pit_phase"), 1);
    assert_eq!(c.strikes, 0);
    assert_eq!(c.number("pit_hits"), 0);
}
#[test]
fn the_second_bell_releases_the_helper_but_does_not_spend_a_hit() {
    let mut c = Crossing::start("04_Pit");
    c.open_watch();
    assert_eq!(c.strikes, 2);
}
fn sexton(c: &Crossing) -> glam::IVec2 {
    let id = if c.number("pit_phase") == 3 { 81 } else { 80 };
    c.game
        .game_state
        .world()
        .entity_manager()
        .get_entity(id)
        .unwrap()
        .position
}
#[test]
fn the_watch_marks_a_lane_then_commits_to_it_even_after_kit_evades() {
    let mut c = Crossing::start("04_Pit");
    c.watch_board(true);
    c.step(&[], 84);
    assert!(!c.active(82));
    c.step(&[], 5);
    assert!(c.active(82));
    let mark = sexton(&c);
    c.step(&[KeyA], 44);
    assert_eq!(sexton(&c), mark);
    c.step(&[], 22);
    assert_eq!(sexton(&c), mark + glam::ivec2(0, 64));
    assert_eq!(c.hp(), 5);
    assert!(!c.active(82));
}

#[test]
fn defeat_resets_all_phases_and_keeps_permission_to_go_below() {
    let mut c = Crossing::start("04_Pit");
    c.open_watch();
    c.step(&[], 1300);
    assert_eq!(c.game.active_scene_name(), Some("03_Adrift"));
    c.step(&[], 2);
    c.step(&[KeyE], 1);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some("04_Watch"));
    assert_eq!(c.number("pit_phase"), 1);
    assert!(c.is_set("consent"));
    assert_eq!(c.hp(), 5);
    assert_eq!(c.number("pit_hits"), 0);
    assert!(c.active(42) && !c.active(45) && !c.active(10));
    assert_eq!(c.conversations, ["watch"]);
}
#[test]
fn the_entire_fight_fits_in_one_native_frame() {
    let mut c = Crossing::start("04_Pit");
    c.watch_board(true);
    assert_eq!(c.map.get_tilemap().size, glam::uvec2(20, 12));
    assert_eq!(c.game.active_scene_name(), Some("04_Watch"));
}
impl Crossing {
    pub(super) fn break_iron(&mut self) {
        self.step(&[], 60);
        assert!(self.active(82));
        self.step(&[KeyW], 1);
        for n in 1..=4 {
            self.step(&[Digit1], 1);
            self.step(&[], 10);
            assert_eq!(
                self.number("pit_hits"),
                n,
                "shot {n} at {:?}, Kit ({},{})",
                sexton(self),
                self.x(),
                self.y()
            );
        }
        assert_eq!(self.game.active_scene_name(), Some("04_Pool"));
    }
}
#[test]
fn four_distinct_casts_stop_the_bell() {
    let mut c = Crossing::start("04_Pit");
    c.open_watch();
    c.break_iron();
}

impl Crossing {
    pub(super) fn take_stair(&mut self, skip: bool, token: bool) {
        assert!(self.is_set("victory"));
        self.step(&[], 2);
        assert!(self.hud_tiles().is_empty());
        if skip {
            self.game.game_state.hold_presentation_skip(true);
        }
        self.step(&[KeyE, KeyW, Digit1], if skip { 30 } else { 358 });
        assert_eq!(self.game.active_scene_name(), Some("04_Pit"));
        self.step(&[], 1);
        assert_eq!(self.conversations.last().unwrap(), "drowned");
        for _ in 0..3 {
            self.finish_line();
        }
        assert!(self.is_set("pit_story"));
        self.tile(26, 24);
        self.tile(26, 18);
        self.tile(24, 18);
        self.tile(24, 11);
        if token {
            self.tile(33, 11);
            self.step(&[KeyE], 1);
            assert_eq!(self.conversations.last().unwrap(), "wages");
            self.finish_line();
            self.tile(24, 11);
            assert!(self.hud_tiles().iter().any(|tile| tile == "token"));
        }
        assert_eq!(self.is_set("token_found"), token);
        let hp = self.hp();
        self.step(&[KeyW], 85);
        assert_eq!(self.game.active_scene_name(), Some("05_Home"));
        assert_eq!(self.hp(), hp);
        assert_eq!(self.number("fares"), 2);
    }
}
#[test]
fn the_skipped_pool_still_reveals_what_happened_and_never_requires_the_token() {
    let mut c = Crossing::start("04_Pit");
    c.open_watch();
    c.break_iron();
    c.take_stair(true, false);
}
#[test]
fn spending_a_charge_counts_as_one_hit_and_cannot_repeat() {
    let mut c = Crossing::start("04_Pit");
    c.open_watch();
    c.step(&[], 66);
    c.game
        .game_state
        .set_flag("resonance_ready", FlagValue::Bool(true));
    c.step(&[Digit2], 4);
    assert!(!c.is_set("resonance_ready"));
    assert_eq!(c.number("pit_hits"), 1);
}
