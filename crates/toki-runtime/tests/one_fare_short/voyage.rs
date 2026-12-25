use super::*;

#[test]
fn the_complete_voyage_carries_all_three_memories_home() {
    let mut c = Crossing::new();
    c.ring_quay();
    c.step(&[], 125);
    c.step(&[Digit2], 1);
    c.step(&[], 6);
    c.step(&[KeyW], 140);
    c.step(&[], 2);
    c.enter_wash();
    c.west_bank();
    c.fetch_sleeve();
    assert!(c.hud_tiles().iter().any(|tile| tile == "sleeve"));
    c.fight_to_island();
    c.drain_to_nave();
    c.board_pip_from_drain();
    c.fetch_toy_and_enter_grove();
    c.cross_grove();
    assert_eq!(c.number("fares"), 2);
    assert!(c.is_set("sleeve_found") && c.is_set("boat_found"));
    c.step(&[], 2);
    assert!(c.hud_tiles().iter().any(|tile| tile == "both"));
    assert_eq!(c.game.active_scene_name(), Some("04_Pit"));
    c.open_watch();
    c.break_iron();
    c.take_stair(false, true);
    c.row_home();
    assert_eq!(c.number("ending"), 2);
    c.step(&[KeyE], 1);
    assert_eq!(c.game.active_scene_name(), Some("00_Menu"));
    c.step(&[], 3);
    assert_eq!(c.game.active_scene_name(), Some("00_Opening"));
    c.step(&[], 1);
    for flag in [
        "sleeve_found",
        "token_found",
        "boat_found",
        "victory",
        "homecoming",
        "boy_aboard",
        "laundress_aboard",
        "quay_raised",
        "roots_raised",
        "consent",
        "pit_story",
    ] {
        assert!(!c.is_set(flag), "{flag}");
    }
    assert_eq!(c.number("ending"), 0);
    assert_eq!(c.number("fares"), 0);
}
