use super::*;
use toki_core::menu::MenuInput;

impl Crossing {
    fn rail(&mut self, skip: bool) {
        assert_eq!(self.game.active_scene_name(), Some("05_Home"));
        self.step(&[], 3);
        assert!(self.hud_tiles().is_empty());
        assert_eq!((self.x(), self.y()), (376, 72));
        self.step(&[KeyS], 320);
        assert_eq!(self.game.active_scene_name(), Some("05_Boots"));
        assert!(self.is_set("homecoming"));
        assert_eq!(self.number("ending"), 0);
        self.watch_ending(240, skip);
        assert_eq!(self.game.active_scene_name(), Some("05_Home"));
        self.step(&[], 3);
        assert_eq!((self.x(), self.y()), (392, 456));
        assert!(self.hud_tiles().is_empty());
        assert!(self.active(50));
        assert!(!self.dialogs.is_open());
    }

    fn watch_ending(&mut self, length: usize, skip: bool) {
        let scene = self.game.active_scene_name().unwrap().to_owned();
        self.step(&[], 1);
        if skip {
            self.game.game_state.hold_presentation_skip(true);
        }
        let frames = if skip { 29 } else { length - 2 };
        self.step(&[KeyS, KeyE, Digit1, Space], frames);
        assert_eq!(self.game.active_scene_name(), Some(scene.as_str()));
        self.step(&[], 1);
        assert_ne!(self.game.active_scene_name(), Some(scene.as_str()));
    }

    fn words(&self, cursor: &str) {
        assert_eq!(self.dialogs.playtest_cursor().as_deref(), Some(cursor));
    }

    fn last_coin(&mut self) {
        self.tile(22, 29);
        self.step(&[KeyE], 1);
        self.words("last_coin/line0/0");
        for _ in 0..4 {
            self.finish_line();
        }
        self.step(&[], 65);
        if self.is_set("token_found") {
            self.words("tomorrow/wages/0");
            self.finish_line();
            self.words("tomorrow/earned/0");
            self.finish_line();
        }
        self.words("tomorrow/question/0");
        self.finish_line();
        self.words("tomorrow/choice/0");
    }

    fn preview(&mut self, seat: bool) {
        if !seat {
            self.dialogs
                .handle_input(MenuInput::Down, &self.game.game_state);
        }
        self.finish_line();
        self.words(if seat {
            "tomorrow/sit/0"
        } else {
            "tomorrow/row/0"
        });
        assert_eq!(self.number("ending"), 0);
    }

    fn confirm_ending(&mut self, seat: bool, skip: bool) {
        self.preview(seat);
        self.dialogs
            .handle_input(MenuInput::Down, &self.game.game_state);
        self.finish_line();
        self.finish_line();
        assert_eq!(self.number("ending"), if seat { 1 } else { 2 });
        assert_eq!(
            self.game.active_scene_name(),
            Some(if seat { "05_Seat" } else { "05_Oar" })
        );
        self.watch_ending(360, skip);
        assert_eq!(self.game.active_scene_name(), Some("05_Fare"));
        self.step(&[], 3);
        if seat {
            self.words("feet/line0/0");
        } else {
            self.words("stones/line0/0");
            self.finish_line();
            self.words("stones/line1/0");
        }
        self.finish_line();
        self.step(&[], 125);
        assert!(self.active(60));
        assert_ne!(self.active(50), seat);
        assert_eq!(self.active(51), seat);
        assert_ne!(self.active(52), seat);
        assert!(self.hud_tiles().is_empty());
    }

    pub(super) fn row_home(&mut self) {
        self.rail(false);
        self.last_coin();
        self.confirm_ending(false, false);
    }
}

#[test]
fn the_two_previews_both_default_to_decide_again_without_replaying_the_handoff() {
    let mut c = Crossing::start("05_Home");
    c.rail(true);
    c.last_coin();
    for seat in [true, false] {
        c.preview(seat);
        c.finish_line();
        c.words("tomorrow/choice/0");
    }
    assert_eq!(c.conversations, ["last_coin", "tomorrow"]);
    c.confirm_ending(true, true);
}

#[test]
fn an_unbroken_voyage_can_take_the_oar_then_wait_for_a_fresh_key() {
    let mut c = Crossing::start("05_Home");
    c.game
        .game_state
        .set_flag("token_found", FlagValue::Bool(true));
    c.row_home();
    c.step(&[KeyW, KeyD, Space, Digit1], 45);
    assert_eq!(c.game.active_scene_name(), Some("05_Fare"));
    assert!(c.is_set("token_found"));
    c.step(&[KeyE], 1);
    assert_eq!(c.game.active_scene_name(), Some("00_Menu"));
}

#[test]
fn holding_interact_across_the_last_line_cannot_start_another_voyage() {
    let mut c = Crossing::start("05_Fare");
    c.finish_line();
    c.finish_line();
    c.step(&[KeyE], 155);
    assert_eq!(c.game.active_scene_name(), Some("05_Fare"));
    assert!(c.active(60));
    c.step(&[], 3);
    c.step(&[KeyE], 1);
    assert_eq!(c.game.active_scene_name(), Some("00_Menu"));
}

#[test]
fn loading_during_the_handoff_preserves_the_unmade_choice() {
    use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot};

    let mut c = Crossing::start("05_Home");
    c.rail(true);
    c.tile(22, 29);
    c.step(&[KeyE], 1);
    for _ in 0..4 {
        c.finish_line();
    }
    c.step(&[], 21);
    assert!(c.active(54));
    let saves = tempfile::tempdir().unwrap();
    save_game_to_slot(&mut c.game.game_state, saves.path(), 1).unwrap();
    let slot = load_save_data_from_slot(saves.path(), 1).unwrap();
    let mut loaded = Crossing::start("05_Home");
    SceneSystem::restore_from_save_data(&mut loaded.game.game_state, &slot).unwrap();
    loaded.step(&[], 55);
    loaded.words("tomorrow/question/0");
    assert_eq!(loaded.number("ending"), 0);
    assert_eq!(loaded.conversations, ["tomorrow"]);
}
