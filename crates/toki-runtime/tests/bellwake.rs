//! Exercise the example with real input bindings, dialog outcomes and map collisions.
use std::{collections::HashMap, path::Path};
use toki_core::{
    dialog_runtime::{DialogAdvanceResult, DialogController},
    entity::{validate_entity_definition_warnings, validate_stored_entity_warnings},
    game::{GameSimulation, RuleSystem, SceneSystem},
    menu::MenuInput::{self, Confirm, Down},
    project_assets::{
        discover_project_dialog_paths, discover_project_scene_paths, load_dialog_from_path,
        load_entity_definition_from_path, load_scene_from_path,
    },
    project_content::build_game_state_from_project_content,
    project_runtime::ProjectRuntimeMetadata,
    serialization::{load_save_data_from_slot, save_game_to_slot, SaveData},
    FlagValue,
};
use toki_runtime::systems::{GameManager, ResourceManager};
use winit::keyboard::KeyCode;

const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../example_project/Bellwake"
);

struct Voyage {
    game: GameManager,
    dialogs: DialogController,
    maps: HashMap<String, ResourceManager>,
}

impl Voyage {
    fn new(start: &str) -> Self {
        let root = Path::new(ROOT);
        let scenes = discover_project_scene_paths(root)
            .unwrap()
            .into_iter()
            .map(|(_, path)| load_scene_from_path(&path).unwrap());
        let kip = load_entity_definition_from_path(&root.join("entities/kip.json")).unwrap();
        let project = std::fs::read_to_string(root.join("project.toml")).unwrap();
        let settings = toml::from_str::<ProjectRuntimeMetadata>(&project)
            .unwrap()
            .runtime;
        assert!(
            !settings.scene_persistence,
            "hunting grounds reset on entry"
        );
        let mut state = build_game_state_from_project_content(scenes, [kip], start).unwrap();
        state.apply_flag_defaults(&settings.flags.declarations);
        let dialogs = discover_project_dialog_paths(root)
            .unwrap()
            .into_iter()
            .map(|path| {
                let tree = load_dialog_from_path(&path).unwrap();
                assert!(tree.validate().is_valid(), "{path:?}");
                tree
            })
            .collect();
        Self {
            game: GameManager::new(state),
            dialogs: DialogController::new(dialogs),
            maps: HashMap::new(),
        }
    }

    fn tick(&mut self) {
        assert!(!self.dialogs.is_open());
        let map_name = &SceneSystem::active_scene(&self.game.game_state)
            .unwrap()
            .maps[0];
        let resources = self.maps.entry(map_name.clone()).or_insert_with(|| {
            let map = ResourceManager::load_for_project(Path::new(ROOT), Some(map_name)).unwrap();
            map.build_runtime_tilemap_batches(&[], None).unwrap();
            map
        });
        let map = resources.get_tilemap();
        let result = GameSimulation::tick_fixed(
            &mut self.game.game_state,
            map.size * map.tile_size,
            map,
            &resources.tileset_resolver(),
        );
        if let Some(req) = result.dialog_start_request {
            self.dialogs
                .start_dialog(&self.game.game_state, &req.dialog_id, req.context)
                .unwrap();
            self.game.clear_runtime_inputs();
        }
        if let Some(req) = result.scene_switch_request {
            SceneSystem::transition(
                &mut self.game.game_state,
                &req.scene_name,
                &req.spawn_point_id,
            )
            .unwrap();
        }
    }

    /// WASD and E use their real bindings, X taps Space and . waits.
    /// A number holds a key for that many simulation ticks. Stop at a dialog.
    #[track_caller]
    fn play(&mut self, route: &str) {
        for step in route.split_whitespace() {
            assert!(!self.dialogs.is_open(), "unexpected dialog before {step}");
            let (button, time) = step.split_at(1);
            let frames = if time.is_empty() {
                1
            } else {
                time.parse::<usize>().unwrap()
            };
            let key = match button {
                "W" => Some(KeyCode::KeyW),
                "A" => Some(KeyCode::KeyA),
                "S" => Some(KeyCode::KeyS),
                "D" => Some(KeyCode::KeyD),
                "E" => Some(KeyCode::KeyE),
                "X" => Some(KeyCode::Space),
                "." => None,
                _ => panic!("unknown test step {step}"),
            };
            if let Some(key) = key {
                self.game.handle_keyboard_input(key, true);
            }
            for _ in 0..frames {
                self.tick();
                if self.dialogs.is_open() {
                    break;
                }
            }
            if let Some(key) = key {
                self.game.handle_keyboard_input(key, false);
            }
        }
    }

    #[track_caller]
    fn finish(&mut self, id: &str, inputs: &[MenuInput]) {
        assert_eq!(
            self.dialogs.active_dialog_id().map(|name| name.as_str()),
            Some(id)
        );
        for &input in inputs {
            assert!(self.dialogs.is_open(), "{id} closed too soon");
            if let DialogAdvanceResult::Closed(end) =
                self.dialogs.handle_input(input, &self.game.game_state)
            {
                if let Some(outcome) = end.outcome_id {
                    RuleSystem::record_dialog_completion(
                        &mut self.game.game_state,
                        end.dialog_id,
                        outcome,
                    );
                }
                self.tick();
            }
        }
        assert!(!self.dialogs.is_open(), "{id} is still open");
    }

    fn save(&mut self) -> SaveData {
        let dir = tempfile::tempdir().unwrap();
        save_game_to_slot(&mut self.game.game_state, dir.path(), 1).unwrap();
        load_save_data_from_slot(dir.path(), 1).unwrap()
    }

    fn load(&mut self, save: &SaveData) {
        SceneSystem::restore_from_save_data(&mut self.game.game_state, save).unwrap();
        self.tick();
    }

    #[track_caller]
    fn at(&self, scene: &str) {
        assert_eq!(self.game.active_scene_name(), Some(scene));
    }

    fn enemy_health(&self, kind: &str) -> Vec<i32> {
        let entities = self.game.game_state.world().entity_manager();
        let mut health: Vec<_> = entities
            .active_entities_iter()
            .filter(|&id| entities.get_entity(id).unwrap().category == kind)
            .map(|id| entities.combat(id).unwrap().current_stat("health").unwrap())
            .collect();
        health.sort_unstable();
        health
    }

    fn bag(&self, id: &str) -> u32 {
        self.game
            .game_state
            .player_inventory_entries()
            .iter()
            .find(|e| e.item_id == id)
            .map_or(0, |e| e.count)
    }

    fn hp(&self) -> i32 {
        self.game
            .game_state
            .world()
            .entity_manager()
            .combat(self.game.player_id().unwrap())
            .unwrap()
            .current_stat("health")
            .unwrap()
    }

    fn flag(&self, key: &str) -> i32 {
        self.game
            .game_state
            .flag(key)
            .and_then(FlagValue::as_int)
            .unwrap()
    }
}

fn sail() -> Voyage {
    let mut v = Voyage::new("00_Overture");
    v.play(". E .");
    v.at("01_Hushport");
    v.finish("opening", &[Confirm, Confirm]);
    assert_eq!(v.hp(), 12);
    for id in ["Reed", "Bell", "Tonic"] {
        assert_eq!(v.bag(id), 1);
    }
    v
}

#[test]
fn characters_and_pickups_pass_the_editors_component_checks() {
    let root = Path::new(ROOT);
    let kip = load_entity_definition_from_path(&root.join("entities/kip.json")).unwrap();
    let warnings = validate_entity_definition_warnings(&kip);
    assert!(warnings.is_empty(), "Kip: {warnings:?}");

    for (name, path) in discover_project_scene_paths(root).unwrap() {
        let scene = load_scene_from_path(&path).unwrap();
        for entity in scene.entities() {
            let stored = scene.stored_entity(entity.id).unwrap();
            let warnings = validate_stored_entity_warnings(&stored);
            assert!(warnings.is_empty(), "{name} #{}: {warnings:?}", entity.id);
        }
    }
}

fn deliver_first_note() -> Voyage {
    let mut v = sail();
    v.play("A86 A44 E W2 X .10 S3 A28");
    v.at("02_Mosswalk");
    assert_eq!(v.flag("won"), 1);
    assert_eq!(v.bag("Shell"), 1);

    // Loading mid-fight must keep the kill count and the unfinished cooldown.
    let remaining = v.flag("charge");
    let save = v.save();
    v.play(".6");
    v.load(&save);
    assert_eq!(v.flag("won"), 1);
    assert_eq!(v.flag("charge"), remaining - 1);

    v.play(".59");
    finish_grove(&mut v);
    assert_eq!(v.bag("Shell"), 4);

    v.play("A38 S12 E");
    v.finish("post", &[Confirm, Confirm]);
    v.play(".");
    assert_eq!(v.bag("Letter"), 0);
    assert_eq!(v.bag("Echo"), 1);
    v
}

fn finish_grove(v: &mut Voyage) {
    v.play("E A14 X .11 W4 X A16 W4 A40 W35 S38");
    assert_eq!(v.flag("won"), 3);
    assert_eq!(v.bag("Letter"), 1);
    v.play("A28 .");
    v.at("03_BriarCourt");
    v.play("A55 E W13 .15 W");
    for _ in 0..8 {
        v.play("X .11");
    }
    v.play("A8 W25");
    v.finish("woods", &[Confirm]);
    v.play(".");
    v.at("01_Hushport");
    assert_eq!(v.bag("Leaf"), 1);
    assert_eq!(v.flag("grove"), 1);
}

fn deliver_second_note(v: &mut Voyage) {
    v.play("W27 A21 E");
    v.finish("smith", &[Confirm, Confirm]);
    v.play(".");
    assert_eq!(v.bag("Shell"), 0);
    assert_eq!(v.bag("Reed"), 0);
    assert_eq!(v.bag("Sunblade"), 1);

    v.play("S21 D136 . D30 E W10 X .35 D50 E X .14 D48 W42 E X .4 D6 W14 S38");
    v.at("04_Glowmine");
    assert_eq!(v.bag("Shell"), 5);
    // Ring just before crossing the bridge. The new battle starts fully charged.
    v.play("E D39 .");
    v.at("05_Glassworks");
    assert_eq!(v.flag("charge"), 0);
    v.play("D63 W20 D17 E");
    for _ in 0..6 {
        v.play("X .11");
    }
    v.play("D32");
    v.finish("quarry", &[Confirm]);
    v.play(".");
    assert_eq!(v.bag("Glass"), 1);
    assert_eq!(v.bag("Tonic"), 0);
}

fn climb(v: &mut Voyage) {
    v.play("D59 W21 E");
    v.finish("tea", &[Confirm, Confirm]);
    v.play(". S16 A59");
    assert_eq!(v.hp(), 12);
    assert_eq!(v.bag("Tonic"), 1);
    assert_eq!(v.bag("Shell"), 3);
    v.play("W55 .");
    v.at("06_Skybridge");
    v.play("W24 A20 E X .18 W11 A13 W18 X .18 X .16 E D38 X .19 E S17 D13 X .15 D16");
    assert_eq!(v.flag("won"), 4);
    v.play("W46");
    v.at("07_Belfry");
}

fn wake_vesper(v: &mut Voyage) {
    // Chase Vesper west and then east as she dives.
    for (phase, path) in ["W30", "A36 W6", "D66"].into_iter().enumerate() {
        assert_eq!(v.flag("phase"), phase as i32);
        v.play(path);
        v.play("E X .14 X .14 X .14");
    }
    assert!(v.enemy_health("whale").is_empty());
}

#[test]
fn both_songs_and_a_clean_restart() {
    let mut v = deliver_first_note();
    deliver_second_note(&mut v);
    climb(&mut v);
    let save = v.save();
    v.play(".");
    wake_vesper(&mut v);
    v.finish("song", &[Confirm, Confirm, Confirm]);
    v.play(".");
    v.at("08_Daybreak");

    v.load(&save);
    v.at("07_Belfry");
    wake_vesper(&mut v);
    v.finish("song", &[Confirm, Down, Confirm, Confirm]);
    v.play(".");
    v.at("09_StarTide");
    v.play("E . E .");
    v.finish("opening", &[Confirm, Confirm]);
    v.at("01_Hushport");
    for id in ["Shell", "Sunblade", "Echo", "Leaf", "Glass"] {
        assert_eq!(v.bag(id), 0, "carried {id} into a new voyage");
    }
    assert_eq!(v.bag("Reed"), 1);
    assert_eq!(v.bag("Tonic"), 1);
    assert_eq!(v.hp(), 12);
}

#[test]
fn both_notes_can_be_recovered_mine_first_with_the_starting_gear() {
    let mut v = sail();
    v.play("D86 . D30 E W10 X .11 X .11 D60 X .11 X .11 X .11");
    v.play("D51 W36 E X .11 X .11 W13 S38 D39 .");
    v.at("05_Glassworks");
    v.play("D63 W20 D17 E");
    for _ in 0..10 {
        v.play("X .11");
    }
    v.play("D32");
    v.finish("quarry", &[Confirm]);
    v.play(". W70");
    v.finish("gate", &[Confirm]);
    v.play("S33 A86 A44 E W2 X .10 S3 A28 .60");
    finish_grove(&mut v);
    for id in ["Glass", "Leaf", "Reed", "Bell"] {
        assert_eq!(v.bag(id), 1);
    }
    v.play("W57");
    v.at("06_Skybridge");
}

#[test]
fn smith_charges_once_for_the_choice_of_charms() {
    let mut v = deliver_first_note();
    deliver_second_note(&mut v);
    v.play("A60 W18 E");
    v.finish("smith", &[Confirm, Confirm]);
    assert_eq!(v.bag("Ward"), 1);
    assert_eq!(v.bag("Shell"), 2);
    let save = v.save();
    v.play(". S16 D146 . D30 .40");
    v.at("04_Glowmine");
    assert!(v.flag("guard") > 65, "Ward extends normal hit protection");

    v.load(&save);
    v.play("E");
    v.finish("smith", &[Down, Confirm, Confirm]);
    assert_eq!(v.bag("Ward"), 0);
    assert_eq!(v.bag("Ember"), 1);
    assert_eq!(v.bag("Shell"), 2);
    v.play(". S16 D146 . D30 E");
    assert_eq!(v.enemy_health("crab"), [1, 10], "Ember adds two to Echo");
}

#[test]
fn post_office_puzzle_weapon_swap_and_rescue() {
    let mut v = deliver_first_note();
    v.play("D38 S27 .");
    v.at("11_SunkenPost");
    v.play("W28 D75");
    assert_eq!(v.flag("seal"), 1);
    // Trying the moon too soon must reset the puzzle without making it unwinnable.
    v.play("A75 W44");
    assert_eq!(v.flag("seal"), 0);
    assert_eq!(v.bag("Starbow"), 0);
    v.play("S44 D75 A150 D75 W43");
    assert_eq!(v.flag("seal"), 3);
    v.play("S43");
    v.finish("starbow", &[Confirm, Confirm]);
    v.play(".");
    v.at("01_Hushport");
    assert_eq!(v.bag("Starbow"), 1);

    v.play("A30 E");
    v.finish("post", &[Confirm, Confirm]);
    assert_eq!(v.flag("bow"), 0);
    v.play(". E");
    v.finish("post", &[Down, Confirm, Confirm]);
    assert_eq!(v.flag("bow"), 1);

    // From the shore the distant crab lines up with the shot, the near one doesn't.
    v.play(". W14 D118 . E .");
    v.at("04_Glowmine");
    assert_eq!(v.enemy_health("crab"), [1, 10]);
    assert_eq!(v.bag("Tonic"), 1);
    // Let the crabs hit Kip until the tonic opens at two hearts or fewer.
    for _ in 0..500 {
        if v.hp() <= 4 {
            break;
        }
        v.tick();
    }
    let before = v.hp();
    assert!((1..=4).contains(&before));
    v.tick();
    assert_eq!(v.bag("Tonic"), 0);
    assert_eq!(v.hp(), before + 6);
    v.play(".700");
    v.at("10_Lifeboat");
    v.play("E .");
    v.at("01_Hushport");
    assert_eq!(v.flag("falls"), 1);
    assert_eq!(v.bag("Shell"), 0);
    assert_eq!(v.hp(), 12);
    for id in ["Reed", "Echo", "Leaf", "Starbow", "Tonic"] {
        assert_eq!(v.bag(id), 1, "lost or duplicated {id} during rescue");
    }
}

#[test]
fn the_locked_gate_and_empty_purse_have_dialogue() {
    let mut v = sail();
    v.play("W80");
    v.finish("gate", &[Confirm]);
    v.at("01_Hushport");
    // Both villagers' interaction rectangles reach here, but neither shows a prompt.
    v.play("S30 A58 E");
    assert!(!v.dialogs.is_open());
    v.play("W20 E");
    v.finish("smith", &[Confirm]);
    assert_eq!(v.bag("Sunblade"), 0);
    v.play("S20 D60 W16 E");
    v.finish("keeper", &[Confirm, Down, Confirm, Confirm]);
}

#[test]
fn glass_eye_marks_the_original_tile_so_the_cross_can_be_dodged() {
    let mut still = Voyage::new("05_Glassworks");
    still.play(".79");
    assert_eq!(still.hp(), 9);

    let mut dodge = Voyage::new("05_Glassworks");
    dodge.play(".26 D19 W18 .16");
    assert_eq!(dodge.hp(), 12);
}
