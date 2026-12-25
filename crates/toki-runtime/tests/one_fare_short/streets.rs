use super::*;

#[test]
fn the_door_reveals_the_flood_before_the_fork_and_only_once() {
    let mut c = Crossing::start("02_Streets");
    c.step(&[KeyW], 135);
    assert_eq!(c.conversations, ["back_door"]);
    c.finish_line();
    c.finish_line();
    assert!(c.is_set("tide_seen"));
    c.tile(27, 35);
    c.tile(27, 28);
    assert_eq!(c.conversations.len(), 1);
}

impl Crossing {
    pub(super) fn enter_wash(&mut self) {
        assert_eq!(self.game.active_scene_name(), Some("02_Streets"));
        let lines = self.conversations.len();
        self.step(&[KeyW], 135);
        self.finish_line();
        self.finish_line();
        self.conversations.truncate(lines);
        self.tile(27, 28);
        self.tile(43, 28);
        self.tile(43, 10);
        self.tile(27, 10);
        self.step(&[KeyW], 75);
        self.step(&[], 3);
        assert_eq!(self.game.active_scene_name(), Some("02_WashHouse"));
    }
}

impl Crossing {
    fn hear_the_flood(&mut self) {
        self.step(&[KeyW], 135);
        assert!(self.dialogs.is_open());
        self.finish_line();
        self.finish_line();
        self.tile(27, 28);
    }
}

#[test]
fn the_iron_latch_only_opens_from_the_north_and_survives_the_walk_home() {
    let mut c = Crossing::start("02_Streets");
    c.hear_the_flood();
    c.step(&[KeyW], 145);
    c.step(&[KeyE], 1);
    assert!(!c.is_set("latch_open") && c.y() > 284);
    c.tile(27, 28);
    c.tile(43, 28);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations.last().unwrap(), "flour");
    c.finish_line();
    c.tile(43, 12);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations.last().unwrap(), "knots");
    c.finish_line();
    c.tile(43, 10);
    c.tile(27, 10);
    assert!(!c.is_set("cart_awake"));
    c.tile(27, 16);
    c.step(&[KeyE], 1);
    assert!(c.is_set("latch_open"));
    c.tile(27, 35);
    c.step(&[KeyS], 45);
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some("01_Quay"));
    c.step(&[KeyW], 46);
    c.step(&[], 2);
    c.tile(27, 10);
    assert_eq!(c.conversations, ["back_door", "flour", "knots"]);
    assert_eq!(c.hp(), 5);
}

#[test]
fn the_western_cart_wakes_one_hood_but_leaves_the_outer_lane_free() {
    let mut c = Crossing::start("02_Streets");
    c.hear_the_flood();
    c.tile(11, 28);
    c.tile(11, 10);
    assert!(c.is_set("cart_awake"));
    c.tile(27, 10);
    c.step(&[KeyW], 75);
    assert_eq!(c.game.active_scene_name(), Some("02_WashHouse"));
}
