use super::*;
pub(super) const GROVE: &str = "03b_Grove";
const MOON: i32 = 436;
const FISH: i32 = 508;
const REED: i32 = 580;
const STREAM: [i32; 4] = [REED, MOON, REED, FISH];

impl Crossing {
    fn reach_grove_bells(&mut self) {
        assert_eq!(self.game.active_scene_name(), Some(GROVE));
        self.walk_to(64, 160);
        self.walk_to(296, 160);
        self.walk_to(FISH, 160);
    }
    fn grove_note(&mut self, x: i32) {
        self.walk_to(x, 140);
        self.step(&[KeyE], 1);
        self.step(&[], 3);
        self.walk_to(x, 160);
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
        assert_eq!(self.hp(), hearts);
        assert_eq!(self.is_set("resonance_ready"), charge);
        self.step(&[KeyD], 162);
        assert_eq!(self.game.active_scene_name(), Some("02_Landing"));
    }
}
#[test]
fn the_stream_has_a_repeat_and_the_roots_cannot_be_skipped() {
    let mut c = Crossing::start(GROVE);
    assert_eq!(c.number("fares"), 2);
    c.reach_grove_bells();
    c.step(&[KeyD], 88);
    c.step(&[KeyA, Space], 1);
    c.step(&[], 20);
    assert!(c.x() < 624);
    assert_eq!(c.number("grove_step"), 0);
    assert!(!c.is_set("roots_raised"));
    c.walk_to(REED, 140);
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
    c.walk_to(300, 160);
    c.walk_to(64, 160);
    c.cross_grove();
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
    c.walk_to(64, 160);
    c.walk_to(284, 160);
    assert!(c.is_set("shower_seen"));
    assert!(c.number("shower") > 0);
    c.step(&[], 520);
    assert_eq!(c.number("shower"), 0);
    c.walk_to(64, 160);
    c.walk_to(284, 160);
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
    let mut c = Crossing::start(GROVE);
    c.reach_grove_bells();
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
    c.walk_to(64, 160);
    c.walk_to(201, 160);
    assert_eq!(rain(&c), 0);
    c.walk_to(251, 160);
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
    for index in 0..STREAM.len() {
        for x in [MOON, FISH, REED] {
            if x == STREAM[index] {
                continue;
            }
            let mut c = Crossing::start(GROVE);
            c.reach_grove_bells();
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
    let mut c = Crossing::start(GROVE);
    c.reach_grove_bells();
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
    restored.step(&[KeyD], 162);
    assert_eq!(restored.game.active_scene_name(), Some("02_Landing"));
}
