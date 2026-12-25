use super::*;
pub(super) const GROVE: &str = "03b_Grove";
const REED: i32 = 63;
const MOON: i32 = 67;
const FISH: i32 = 71;
const STREAM: [i32; 4] = [REED, MOON, REED, FISH];

impl Crossing {
    // Reuse the court for isolated input and persistence checks. The crossing test
    // and high path test both walk all the way here from the spring.
    fn at_grove_bells() -> Self {
        let mut c = Self::start(GROVE);
        let kit = c
            .game
            .game_state
            .world_mut()
            .entity_manager_mut()
            .get_player_mut()
            .unwrap();
        kit.position.x = MOON * 16 - 8;
        kit.position.y = 32 * 16 - 8;
        c.step(&[], 3);
        c
    }

    fn reach_grove_bells(&mut self) {
        assert_eq!(self.game.active_scene_name(), Some(GROVE));
        for (x, y) in [
            (29, 31),
            (38, 31),
            (44, 22),
            (50, 22),
            (58, 26),
            (61, 32),
            (67, 32),
        ] {
            self.tile(x, y);
        }
    }
    fn grove_note(&mut self, x: i32) {
        self.tile(x, 32);
        self.step(&[KeyE], 1);
        self.step(&[], 28);
    }
    fn remember_gutter(&mut self) {
        self.step(&[KeyD], 190);
        assert!(self.dialogs.is_open());
        assert_eq!(self.conversations.last().unwrap(), "gutter");
        assert!(!self.is_set("gutter_seen"));
        for _ in 0..3 {
            self.finish_line();
        }
        assert!(self.is_set("gutter_seen"));
        assert!(!self.dialogs.is_open());
    }
    fn climb_to_pit(&mut self) {
        self.tile(88, 14);
        self.step(&[KeyD], 95);
        assert_eq!(self.game.active_scene_name(), Some("04_Pit"));
    }
    pub(super) fn cross_grove(&mut self) {
        let hearts = self.hp();
        let charge = self.is_set("resonance_ready");
        self.reach_grove_bells();
        for (i, x) in STREAM.into_iter().enumerate() {
            self.grove_note(x);
            assert_eq!(self.number("grove_step"), (i + 1) as i32);
        }
        self.step(&[], 60);
        assert!(self.is_set("roots_raised"));
        self.remember_gutter();
        assert_eq!(self.hp(), hearts);
        assert_eq!(self.is_set("resonance_ready"), charge);
        self.climb_to_pit();
    }
}

#[test]
fn the_stream_has_a_repeat_and_the_roots_cannot_be_skipped() {
    let mut c = Crossing::start(GROVE);
    assert_eq!(c.number("fares"), 2);
    c.reach_grove_bells();
    c.step(&[KeyD], 120);
    c.step(&[KeyA, Space], 1);
    c.step(&[], 20);
    assert!(c.x() < 1200);
    assert_eq!(c.number("grove_step"), 0);
    assert!(!c.is_set("roots_raised"));
    c.tile(REED, 32);
    c.step(&[KeyE], 76);
    assert_eq!(c.number("grove_step"), 1);
    assert_eq!(c.sounds.iter().filter(|s| *s == "reed").count(), 1);
    c.step(&[], 3);
    c.grove_note(FISH);
    assert_eq!(c.number("grove_step"), 0);
    assert!(c.sounds.iter().any(|s| s == "knock"));
    assert_eq!(c.hp(), 5);
    for id in 34..38 {
        assert!(!c.active(id));
    }
    c.tile(61, 26);
    c.tile(58, 22);
    c.tile(44, 31);
    c.tile(9, 30);
    c.cross_grove();
}

#[test]
fn the_cave_overlook_returns_to_the_shrine_and_camp_in_either_direction() {
    let mut c = Crossing::start(GROVE);
    assert_eq!((c.x(), c.y()), (152, 488));
    for (x, y) in [(7, 22), (19, 24), (17, 10), (47, 9)] {
        c.tile(x, y);
    }
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["grove_shrine"]);
    c.finish_line();
    assert!(c.is_set("shrine_seen"));
    c.tile(47, 22);
    c.tile(58, 13);
    c.tile(65, 10);
    c.step(&[KeyE], 1);
    c.finish_line();
    assert_eq!(c.conversations, ["grove_shrine", "dry_coat"]);
    assert!(c.is_set("camp_seen"));
    c.tile(73, 32);
    c.grove_note(REED);
    assert_eq!(c.number("grove_step"), 1);
    c.tile(61, 26);
    c.tile(58, 22);
    c.tile(47, 10);
    c.tile(17, 22);
    c.tile(7, 30);
    c.tile(4, 30);
    c.step(&[KeyE], 1);
    assert_eq!(c.game.active_scene_name(), Some("03_Nave"));
    assert_eq!(c.number("grove_step"), 0);
}

#[test]
fn the_return_stays_open_and_quiet_while_the_gutter_remembers() {
    let mut c = Crossing::at_grove_bells();
    for x in STREAM {
        c.grove_note(x);
    }
    c.step(&[], 60);
    c.remember_gutter();
    assert!(c.number("grove_rings") > 0);
    c.step(&[], 95);
    assert_eq!(c.number("grove_rings"), 0);
    SceneSystem::transition(&mut c.game.game_state, GROVE, "east").unwrap();
    c.sounds.clear();
    c.step(&[], 5);
    assert_eq!((c.x(), c.y()), (1416, 232));
    assert!(c.is_set("roots_raised"));
    assert!((70..74).all(|id| c.active(id)));
    assert!((34..38).all(|id| c.active(id)));
    assert!(!c.active(20));
    c.tile(88, 32);
    c.tile(85, 32);
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["gutter", "still_here"]);
    c.finish_line();
    c.tile(67, 32);
    assert!(c.sounds.is_empty(), "{:?}", c.sounds);
    c.grove_note(REED);
    assert_eq!(c.number("grove_step"), 4);
}

#[test]
fn the_shower_passes_once_and_the_stone_hint_does_not_ring_a_bell() {
    let mut c = Crossing::start(GROVE);
    c.step(&[], 35);
    assert!(c.active(22));
    c.step(&[KeyE], 1);
    assert_eq!(c.conversations, ["spring"]);
    c.finish_line();
    c.finish_line();
    c.tile(9, 30);
    c.tile(29, 30);
    assert!(c.is_set("shower_seen"));
    assert!(c.number("shower") > 0);
    c.step(&[], 520);
    assert_eq!(c.number("shower"), 0);
    c.tile(9, 30);
    c.tile(29, 30);
    assert_eq!(c.number("shower"), 0);
    assert_eq!(c.number("grove_step"), 0);
}
fn reload_grove(c: &mut Crossing) -> Crossing {
    use toki_core::serialization::{load_save_data_from_slot, save_game_to_slot};
    let saves = tempfile::tempdir().unwrap();
    save_game_to_slot(&mut c.game.game_state, saves.path(), 1).unwrap();
    let slot = load_save_data_from_slot(saves.path(), 1).unwrap();
    let mut loaded = Crossing::start(GROVE);
    SceneSystem::restore_from_save_data(&mut loaded.game.game_state, &slot).unwrap();
    loaded
}

#[test]
fn a_saved_grove_phrase_resumes_after_the_repeated_glyph() {
    let mut c = Crossing::at_grove_bells();
    for x in [REED, MOON, REED] {
        c.grove_note(x);
    }
    let mut loaded = reload_grove(&mut c);
    loaded.step(&[], 35);
    assert_eq!(loaded.number("grove_step"), 3);
    assert!(loaded.active(34) && loaded.active(35) && loaded.active(36) && !loaded.active(37));
    assert!(!loaded
        .sounds
        .iter()
        .any(|s| matches!(s.as_str(), "reed" | "moon")));
    loaded.grove_note(FISH);
    loaded.step(&[], 67);
    assert!(loaded.is_set("roots_raised"));
    loaded.grove_note(MOON);
    assert_eq!(loaded.number("grove_step"), 4);
    assert!(!loaded.is_set("resonance_ready"));
}

fn rain(c: &Crossing) -> u8 {
    let state = &c.game.game_state;
    let percent = state
        .inspect_atmosphere(&Default::default(), &Default::default())
        .into_iter()
        .find(|s| s.channel == toki_core::atmosphere::Channel::Rain)
        .unwrap()
        .percent;
    let layers = state.audio_layers(state.audio_listener(), &Default::default());
    let playing = |slot: &str| layers.iter().any(|a| a.slot == slot);
    assert!(playing("scene/canopy"));
    assert!(playing("scene/spring"));
    assert_eq!(playing("weather/rain"), percent > 0);
    percent
}

#[test]
fn the_sunshower_fades_in_and_out_with_the_rain_loop() {
    let mut c = Crossing::start(GROVE);
    c.tile(9, 30);
    c.tile(24, 30);
    assert_eq!(rain(&c), 0);
    c.tile(27, 30);
    let first_drops = rain(&c);
    assert!(first_drops > 0);
    c.step(&[], 84);
    let heavy = rain(&c);
    assert!(heavy > first_drops);
    c.step(&[], 348);
    assert!((1..heavy).contains(&rain(&c)));
    c.step(&[], 72);
    assert_eq!(rain(&c), 0);
}

#[test]
fn each_wrong_note_empties_every_socket_without_a_free_first_note() {
    let mut c = Crossing::at_grove_bells();
    for index in 0..STREAM.len() {
        for x in [MOON, FISH, REED] {
            if x == STREAM[index] {
                continue;
            }

            for &note in &STREAM[..index] {
                c.grove_note(note);
            }
            assert_eq!(c.number("grove_step"), index as i32);
            c.grove_note(x);
            assert_eq!(c.number("grove_step"), 0, "step {index}, bell at {x}");
            assert!((34..38).all(|id| !c.active(id)));
            assert_eq!(c.number("root_rise"), 0);
            assert!(!c.is_set("roots_raised"));
        }
    }
}

#[test]
fn reloading_a_raised_bridge_keeps_it_passable_without_repeating_the_celebration() {
    let mut c = Crossing::at_grove_bells();
    for x in STREAM {
        c.grove_note(x);
    }
    c.step(&[], 55);
    assert!(c.is_set("roots_raised"));
    let mut restored = reload_grove(&mut c);
    restored.step(&[], 13);
    assert!(restored.is_set("roots_raised"));
    assert!((70..74).all(|id| restored.active(id)));
    assert!(!restored.active(20));
    assert!(!restored
        .sounds
        .iter()
        .any(|s| matches!(s.as_str(), "rise" | "glass")));
    restored.remember_gutter();
    restored.climb_to_pit();
}
