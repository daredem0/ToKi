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
    hud: toki_core::ui_layout::UiController,
    coins: usize,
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
            hud: toki_core::ui_layout::UiController::new(
                toki_core::project_assets::discover_project_ui_paths(root)
                    .unwrap()
                    .into_iter()
                    .map(|path| {
                        toki_core::project_assets::load_ui_layout_from_path(&path).unwrap()
                    }),
            ),
            coins: 0,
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
        self.coins += result.events.iter().filter(|e| {
            matches!(e, toki_core::game::AudioEvent::PlaySound { sound_id, .. } if sound_id == "coin")
        }).count();
        for request in result.ui_requests {
            self.hud.apply_request(request);
        }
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

    fn hud_tiles(&self) -> Vec<String> {
        let state = &self.game.game_state;
        let surfaces = self.hud.render_visible_surfaces(
            &Default::default(),
            glam::vec2(320., 240.),
            toki_core::ui_layout::UiBindingContext {
                value_paths: toki_core::value_path::ValuePathContext {
                    entity_manager: state.world().entity_manager(),
                    game_flags: state.game_flags(),
                    player_id: state.world().player_id(),
                    trigger_context: &Default::default(),
                },
                binding_overrides: &HashMap::new(),
                declared_flags: &[],
            },
        );
        assert!(surfaces.len() <= 1, "multiple HUDs");
        surfaces
            .into_iter()
            .flat_map(|surface| surface.output.composition.blocks)
            .filter_map(|block| block.image.map(|icon| icon.tile))
            .collect()
    }

    fn icons(&self, tile: &str) -> usize {
        self.hud_tiles()
            .iter()
            .filter(|name| name.as_str() == tile)
            .count()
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
    assert_eq!(v.icons("equipped"), 0);
    v.play(". E");
    v.finish("post", &[Down, Confirm, Confirm]);
    assert_eq!(v.flag("bow"), 1);
    assert_eq!(v.icons("equipped"), 1);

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
    assert!(v.hud_tiles().is_empty());
    v.play("E .");
    v.at("01_Hushport");
    assert_eq!(v.flag("falls"), 1);
    assert_eq!(v.icons("tonic"), 1);
    assert_eq!(v.icons("heart"), 6);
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

#[test]
fn inspection_reports_the_read_before_both_charge_writes() {
    let mut v = Voyage::new("02_Mosswalk");
    let state = &mut v.game.game_state;
    state.set_flag("charge", FlagValue::Int(12));
    let mut rules = SceneSystem::active_scene(state).unwrap().rules.clone();
    let tick = rules
        .rules
        .iter_mut()
        .find(|r| r.id == "tick_charge")
        .unwrap();
    tick.conditions
        .retain(|c| matches!(c, toki_core::rules::RuleCondition::FlagGreaterThan { .. }));
    RuleSystem::set_rules(state, rules);
    RuleSystem::start_trace(state, 2);
    v.tick();
    let trace = RuleSystem::trace(&v.game.game_state)
        .unwrap()
        .back()
        .unwrap();
    let find = |id: &str| {
        trace
            .rules
            .iter()
            .find(|r| r.id == id && r.fired())
            .unwrap()
    };
    let reset = find("enter_battle")
        .actions
        .iter()
        .find(|a| a.command.contains("charge"))
        .unwrap();
    let decrement = find("tick_charge");
    assert!(decrement.conditions[0]
        .reads
        .iter()
        .any(|s| s.contains("12")));
    assert!(reset.order < decrement.actions[0].order);
    assert!(reset.result.contains("0"));
    assert!(decrement.actions[0].result.contains("-1"));
    assert_eq!(v.flag("charge"), -1);
}

#[test]
fn first_tick_reports_a_visit_or_a_restore_then_clears_the_reason() {
    use toki_core::rules::{EntryReason as E, RuleCondition};
    let mut v = Voyage::new("02_Mosswalk");
    let state = &mut v.game.game_state;
    assert_eq!(RuleSystem::entry_reason(state), E::Start);
    let mut room = SceneSystem::active_scene(state).unwrap().clone();
    room.rules
        .rules
        .iter_mut()
        .find(|r| r.id == "enter_battle")
        .unwrap()
        .conditions = vec![RuleCondition::EntryReason {
        any_of: vec![E::Start, E::Transition],
    }];
    room.rules
        .rules
        .iter_mut()
        .find(|r| r.id == "tick_charge")
        .unwrap()
        .conditions[0] = RuleCondition::EntryReason {
        any_of: vec![E::Restore, E::Later],
    };
    SceneSystem::add_scene(state, room);
    SceneSystem::load(state, "02_Mosswalk").unwrap();
    RuleSystem::start_trace(state, 6);
    state.set_flag("charge", FlagValue::Int(12));
    v.tick();
    assert_eq!(v.flag("charge"), 0);
    assert_eq!(RuleSystem::entry_reason(&v.game.game_state), E::Later);
    v.game.game_state.set_flag("charge", FlagValue::Int(12));
    v.game.game_state.set_flag("won", FlagValue::Int(1));
    let save = v.save();
    SceneSystem::transition(&mut v.game.game_state, "02_Mosswalk", "start").unwrap();
    assert_eq!(RuleSystem::entry_reason(&v.game.game_state), E::Transition);
    v.tick();
    assert_eq!(v.flag("charge"), 0);
    SceneSystem::restore_from_save_data(&mut v.game.game_state, &save).unwrap();
    assert_eq!(RuleSystem::entry_reason(&v.game.game_state), E::Restore);
    v.tick();
    assert_eq!(v.flag("charge"), 11);
    assert_eq!(v.flag("won"), 1);
    v.tick();
    assert_eq!(v.flag("charge"), 10);
    let history = RuleSystem::trace(&v.game.game_state).unwrap();
    assert_eq!(
        history.iter().map(|t| t.entry).collect::<Vec<_>>(),
        [E::Start, E::Transition, E::Restore, E::Later]
    );
}

#[test]
fn visits_reset_charge_even_when_the_decorative_glint_is_active() {
    let mut v = Voyage::new("02_Mosswalk");
    let state = &mut v.game.game_state;
    state
        .world_mut()
        .entity_manager_mut()
        .set_entity_active(51, true);
    state.set_flag("charge", FlagValue::Int(12));
    v.tick();
    assert_eq!(v.flag("charge"), 0);
    let state = &mut v.game.game_state;
    state
        .world_mut()
        .entity_manager_mut()
        .set_entity_active(51, false);
    state.set_flag("charge", FlagValue::Int(12));
    let save = v.save();
    v.load(&save);
    assert_eq!(v.flag("charge"), 11);
}

#[test]
fn reed_preview_predicts_the_one_pixel_boundary_in_mosswalk() {
    use toki_core::{
        animation::AnimationState,
        game::spatial::{FacingDirection, Geometry},
    };
    for (distance, hp) in [(27, 2), (28, 6)] {
        let mut v = Voyage::new("02_Mosswalk");
        let p = v.game.player_id().unwrap();
        let em = v.game.game_state.world_mut().entity_manager_mut();
        let kip = em.get_entity_mut(p).unwrap();
        kip.rendering
            .animation_controller
            .as_mut()
            .unwrap()
            .current_clip_state = AnimationState::IdleLeft;
        let pip = Geometry::new(kip, glam::UVec2::splat(16));
        let sprout = em.get_entity_mut(54).unwrap();
        sprout.position = pip.center - glam::IVec2::new(distance, 0) - sprout.size.as_ivec2() / 2;
        assert_eq!(pip.hits(FacingDirection::Left, sprout), distance == 27);
        RuleSystem::start_trace(&mut v.game.game_state, 2);
        v.play("X");
        let health = v
            .game
            .game_state
            .world()
            .entity_manager()
            .combat(54)
            .unwrap()
            .current_stat("health");
        assert_eq!(health, Some(hp), "distance {distance}");
        let tick = RuleSystem::trace(&v.game.game_state)
            .unwrap()
            .back()
            .unwrap();
        let damage = tick.stats.iter().find(|e| e.target == 54);
        if distance == 27 {
            let hit = damage.unwrap();
            assert_eq!((hit.before, hit.after, hit.source), (Some(6), 2, Some(p)));
        } else {
            assert!(damage.is_none());
        }
    }
}

#[test]
fn focused_prompt_and_dialog_agree_at_32_and_33_pixels_and_ignore_inactive_pip() {
    for (distance, active, expected) in [(32, true, true), (33, true, false), (28, false, false)] {
        let mut v = Voyage::new("01_Hushport");
        let p = v.game.player_id().unwrap();
        let state = &mut v.game.game_state;
        // The first visit opens the introduction before any talk request.
        state.set_flag("started", FlagValue::Int(1));
        let em = state.world_mut().entity_manager_mut();
        em.set_entity_active(52, active);
        let pip = em.get_entity(52).unwrap();
        let center = pip.position + pip.size.as_ivec2() / 2;
        let kip = em.get_entity_mut(p).unwrap();
        kip.position = center + glam::IVec2::new(distance, 0) - kip.size.as_ivec2() / 2;
        v.play("E");
        let em = v.game.game_state.world().entity_manager();
        assert_eq!(
            em.get_entity(53).unwrap().active,
            expected,
            "prompt at {distance}"
        );
        assert_eq!(
            v.dialogs.active_dialog_id().map(|id| id.as_str()),
            expected.then_some("post"),
            "talk at {distance}"
        );
    }
}

#[test]
fn nearest_interactable_uses_an_id_tie_break_and_a_facing_constraint() {
    use toki_core::{animation::AnimationState, game::InteractionSystem, rules::InteractionMode};
    let mut v = Voyage::new("01_Hushport");
    let p = v.game.player_id().unwrap();
    let em = v.game.game_state.world_mut().entity_manager_mut();
    let kip = em.get_entity_mut(p).unwrap();
    kip.rendering
        .animation_controller
        .as_mut()
        .unwrap()
        .current_clip_state = AnimationState::IdleRight;
    let center = kip.position + kip.size.as_ivec2() / 2;
    for (id, delta) in [(48, -32), (52, 32)] {
        let e = em.get_entity_mut(id).unwrap();
        e.position = center + glam::IVec2::new(delta, 0) - e.size.as_ivec2() / 2;
    }
    assert_eq!(
        InteractionSystem::nearest(em, p, 32, InteractionMode::Adjacent),
        Some(48)
    );
    assert_eq!(
        InteractionSystem::nearest(em, p, 32, InteractionMode::InFront),
        Some(52)
    );
    em.set_entity_active(48, false);
    assert_eq!(
        InteractionSystem::nearest(em, p, 32, InteractionMode::Adjacent),
        Some(52)
    );
}

#[test]
fn shared_hud_follows_the_scene_and_the_bound_state() {
    let mut v = sail();
    assert_eq!(v.icons("heart"), 6);
    let player = v.game.player_id().unwrap();
    for (count, chimes) in [(9, 1), (10, 2), (4, 2)] {
        v.game
            .game_state
            .world_mut()
            .entity_manager_mut()
            .storage_mut()
            .components_mut()
            .ensure_inventory(player)
            .items
            .insert("Shell".into(), count);
        v.tick();
        assert_eq!(v.icons(&format!("num{count}")), 1);
        assert_eq!(v.coins, chimes);
        v.tick();
        assert_eq!(v.coins, chimes);
    }
    for (letter, bow, step) in [(0, 0, 20), (1, 0, 10), (1, 1, 13)] {
        v.game.game_state.set_flag("letter", FlagValue::Int(letter));
        v.game.game_state.set_flag("bow", FlagValue::Int(bow));
        for charge in 0..=step * 5 {
            v.game.game_state.set_flag("charge", FlagValue::Int(charge));
            assert_eq!(
                v.icons("charge"),
                (0..5).filter(|i| charge <= i * step).count(),
                "step {step} charge {charge}"
            );
        }
    }
    for id in [
        "00_Overture",
        "01_Hushport",
        "02_Mosswalk",
        "03_BriarCourt",
        "04_Glowmine",
        "05_Glassworks",
        "06_Skybridge",
        "07_Belfry",
        "08_Daybreak",
        "09_StarTide",
        "11_SunkenPost",
        "10_Lifeboat",
    ] {
        SceneSystem::load(&mut v.game.game_state, id).unwrap();
        v.tick();
        let hidden = matches!(
            id,
            "00_Overture" | "08_Daybreak" | "09_StarTide" | "10_Lifeboat"
        );
        assert_eq!(v.hud_tiles().is_empty(), hidden, "{id}");
        if !hidden {
            assert_eq!(v.icons("heart"), 6, "{id}");
            let scene = SceneSystem::active_scene(&v.game.game_state).unwrap();
            assert!(
                scene.entities().iter().all(|e| !(10..=45).contains(&e.id)),
                "{id}"
            );
            assert!(scene.rules.rules.iter().all(|r| !r.id.starts_with("hp_")));
        }
    }
}

fn legacy_mosswalk_slot(save: &SaveData) -> serde_json::Value {
    let mut old = serde_json::to_value(save).unwrap();
    let room = old["scene_snapshots"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["name"] == "02_Mosswalk")
        .unwrap();
    room.as_object_mut().unwrap().remove("save_upgrade");
    let mut heart = room["entities"][0].clone();
    heart["id"] = 10.into();
    heart["category"] = "half".into();
    room["entities"].as_array_mut().unwrap().push(heart);
    room["rules"]["rules"] = serde_json::json!([{
        "id": "hp_1",
        "trigger": "OnUpdate",
        "conditions": [],
        "actions": [{"SetEntityActive": {"target": {"Entity": 10}, "active": true}}]
    }]);
    old
}

fn assert_restored_visit(v: &mut Voyage, charge: i32, survivors: &[i32]) {
    use toki_core::rules::EntryReason;
    assert_eq!(
        RuleSystem::entry_reason(&v.game.game_state),
        EntryReason::Restore
    );
    for expected in [charge - 1, charge - 2] {
        v.tick();
        v.at("02_Mosswalk");
        assert_eq!(v.icons("heart"), 6);
        assert_eq!(v.flag("won"), 1);
        assert_eq!(v.flag("charge"), expected);
        assert_eq!((v.bag("Reed"), v.bag("Shell")), (1, 1));
        assert_eq!(v.enemy_health("sprout"), survivors);
        let state = &v.game.game_state;
        assert_eq!(RuleSystem::entry_reason(state), EntryReason::Later);
        assert!(state.world().entity_manager().get_entity(10).is_none());
        assert!(!state
            .scene()
            .active_rules()
            .rules
            .iter()
            .any(|r| r.id == "hp_1"));
    }
}

#[test]
fn a_direct_slot_load_and_an_older_scene_snapshot_show_one_hud() {
    let mut v = sail();
    v.play("A86 A44 E W2 X .10 S3 A28");
    v.at("02_Mosswalk");
    v.game.game_state.set_flag("charge", FlagValue::Int(12));
    let survivors = v.enemy_health("sprout");
    assert_eq!(survivors.len(), 1);
    let save = v.save();
    let mut fresh = Voyage::new("00_Overture");
    SceneSystem::restore_from_save_data(&mut fresh.game.game_state, &save).unwrap();
    assert_restored_visit(&mut fresh, 12, &survivors);

    let slots = tempfile::tempdir().unwrap();
    let old = serde_json::to_vec(&legacy_mosswalk_slot(&save)).unwrap();
    let original = toki_core::serialization::save_slot_file_path(slots.path(), 1).unwrap();
    std::fs::write(&original, &old).unwrap();
    let mut upgraded = Voyage::new("00_Overture");
    let legacy = load_save_data_from_slot(slots.path(), 1).unwrap();
    SceneSystem::restore_from_save_data(&mut upgraded.game.game_state, &legacy).unwrap();
    assert_restored_visit(&mut upgraded, 12, &survivors);
    save_game_to_slot(&mut upgraded.game.game_state, slots.path(), 2).unwrap();

    let mut reopened = Voyage::new("00_Overture");
    let saved = load_save_data_from_slot(slots.path(), 2).unwrap();
    let room = saved
        .scene_snapshots
        .iter()
        .find(|room| room.name == "02_Mosswalk")
        .unwrap();
    assert!(room.save_upgrade.is_some());
    assert!(room.entity(10).is_none());
    SceneSystem::restore_from_save_data(&mut reopened.game.game_state, &saved).unwrap();
    assert_restored_visit(&mut reopened, 10, &survivors);
    assert_eq!(std::fs::read(original).unwrap(), old);
}

fn visit_flint(shells: u32, price: u32) -> Voyage {
    use toki_core::rules::RuleAction;
    let mut v = sail();
    let state = &mut v.game.game_state;
    let mut rules = state.scene().active_rules().clone();
    let blade = rules.rules.iter_mut().find(|r| r.id == "sunblade").unwrap();
    let RuleAction::RemoveInventoryItem { count, .. } = &mut blade.actions[0] else {
        panic!()
    };
    *count = price;
    RuleSystem::set_rules(state, rules);
    RuleSystem::start_trace(state, 4);
    let id = state.world().player_id().unwrap();
    let entities = state.world_mut().entity_manager_mut();
    entities.get_entity_mut(id).unwrap().position = glam::ivec2(72, 90);
    entities
        .storage_mut()
        .components_mut()
        .ensure_inventory(id)
        .add_item("Shell", shells);
    v
}

fn shop(shells: u32, price: u32, run: &mut toki_core::playtest::Session) -> Voyage {
    use toki_core::playtest::snapshot;
    let mut v = visit_flint(shells, price);
    v.play("E");
    run.finish_tick(
        snapshot(&v.game.game_state, v.dialogs.playtest_cursor()),
        vec![],
    );
    run.checkpoint();
    if shells == 4 {
        v.finish("smith", &[Confirm, Confirm]);
    } else {
        v.finish("smith", &[Confirm]);
    }
    run.finish_tick(
        snapshot(&v.game.game_state, v.dialogs.playtest_cursor()),
        vec![],
    );
    // Place the debit between checkpoints and let a successful run advance.
    if !run.finished() {
        v.tick();
        run.finish_tick(snapshot(&v.game.game_state, None), vec![]);
        run.checkpoint();
    }
    v
}

#[test]
fn replay_of_flints_offer_links_the_debit_to_the_forge_outcome() {
    use toki_core::playtest::{Launch, Session};
    let mut recording = Session::new(Launch::default());
    let good = shop(4, 4, &mut recording);
    assert_eq!((good.bag("Shell"), good.bag("Sunblade")), (0, 1));
    let broke = shop(3, 4, &mut Session::new(Launch::default()));
    assert_eq!((broke.bag("Shell"), broke.bag("Reed")), (3, 1));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shop.tokiroute");
    toki_core::playtest::publish(&path, recording.recording()).unwrap();
    drop(recording);
    let bytes = std::fs::read(&path).unwrap();
    let reopen = || Session::new(Launch::replay(toki_core::playtest::read(&path).unwrap()));
    let mut same = reopen();
    shop(4, 4, &mut same);
    assert!(same.finished() && same.difference().is_none());
    assert_eq!(same.index(), 3);
    let checkpoints: Vec<_> = same
        .recording()
        .frames
        .iter()
        .map(|f| f.checkpoint)
        .collect();
    assert_eq!(checkpoints, [true, false, true]);

    let mut replay = reopen();
    let changed = shop(4, 3, &mut replay);
    assert!(replay.finished());
    assert_eq!(replay.index(), 2);
    let diff = replay.difference().unwrap();
    assert_eq!(diff.key, "bag.Shell");
    assert_eq!((diff.expected.as_str(), diff.actual.as_str()), ("0", "1"));
    let trace = RuleSystem::trace(&changed.game.game_state)
        .unwrap()
        .back()
        .unwrap();
    assert_eq!(trace.writer(&diff.key), Some(("sunblade", 0)));
    assert_eq!(replay.recording(), same.recording());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn the_bite_and_pollen_trace_follows_the_winning_wound_through_to_health() {
    use toki_core::game::spatial::center;
    let mut v = Voyage::new("02_Mosswalk");
    v.tick();
    let p = v.game.player_id().unwrap();
    let state = &mut v.game.game_state;
    state.set_flag("guard", FlagValue::Int(0));
    state.set_flag("pulse", FlagValue::Int(88));
    let em = state.world_mut().entity_manager_mut();
    let point = center(em.get_player().unwrap());
    for id in [54, 60] {
        em.set_entity_active(id, true);
        let e = em.get_entity_mut(id).unwrap();
        e.position = point - e.size.as_ivec2() / 2;
    }
    RuleSystem::start_trace(state, 4);
    v.tick();
    assert_eq!((v.flag("wound"), v.hp()), (2, 12));
    v.tick();
    assert_eq!((v.flag("wound"), v.hp()), (0, 10));
    let ticks = RuleSystem::trace(&v.game.game_state).unwrap();
    let writers = ticks[0]
        .rules
        .iter()
        .filter(|r| {
            r.fired()
                && r.actions
                    .iter()
                    .any(|a| a.write.as_deref() == Some("flags.wound"))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        writers.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["sprout_54_bite", "pollen_hit"]
    );
    let applied = &ticks[1];
    let damage = &applied
        .rules
        .iter()
        .find(|r| r.id == "take_hit")
        .unwrap()
        .actions[0];
    assert!(damage
        .reads
        .iter()
        .any(|r| r.contains("flags.wound") && r.contains('2')));
    let stat = applied.stats.iter().find(|s| s.target == p).unwrap();
    assert_eq!((stat.before, stat.after), (Some(12), 10));
    assert!(
        damage.result.contains("12") && damage.result.contains("10"),
        "{}",
        damage.result
    );
    assert_eq!(applied.writer("player"), Some(("take_hit", 0)));
    assert!(stat.rule.as_deref().unwrap().contains("take_hit"));
}

#[test]
fn leaving_mosswalk_keeps_gear_and_obeys_the_selected_entity_policy() {
    for persistent in [false, true] {
        let mut v = sail();
        v.play("A86 A44 E W2 X .10 S3 A28");
        v.at("02_Mosswalk");
        assert_eq!(v.flag("won"), 1);
        assert_eq!(v.enemy_health("sprout").len(), 1);
        let state = &mut v.game.game_state;
        SceneSystem::sync_persistent_entities_to_active_scene(state);
        if persistent {
            SceneSystem::sync_entities_to_active_scene(state);
        }
        SceneSystem::transition(state, "01_Hushport", "west").unwrap();
        SceneSystem::transition(state, "02_Mosswalk", "start").unwrap();
        RuleSystem::start_trace(state, 2);
        v.tick();
        assert_eq!(v.bag("Reed"), 1);
        assert_eq!(v.bag("Shell"), 1);
        assert_eq!(
            v.enemy_health("sprout").len(),
            if persistent { 1 } else { 2 }
        );
        // enter_battle is authored to reset the shared count on every transition.
        assert_eq!(v.flag("won"), 0);
        let tick = RuleSystem::trace(&v.game.game_state)
            .unwrap()
            .back()
            .unwrap();
        assert_eq!(tick.entry, toki_core::rules::EntryReason::Transition);
        assert_eq!(tick.writer("flags.won"), Some(("enter_battle", 0)));
    }
}
