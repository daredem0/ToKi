//! Play the bundled adventure using its real scenes, collision atlas and input system.
use std::path::Path;
use toki_core::{
    game::{GameSimulation, RenderQueryService, SceneSystem},
    project_assets::{load_entity_definition_from_path, load_scene_from_path},
    project_content::build_game_state_from_project_content,
    project_runtime::ProjectRuntimeMetadata,
    FlagValue, GameState,
};
use toki_runtime::systems::{GameManager, ResourceManager};
use winit::keyboard::KeyCode;

const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../example_project/StarfallFerry"
);

// One letter per tile. A whirlpool changes the fox's position mid-step.
const VOYAGE: &[(&str, &str)] = &[
    ("00_Harbor", "E"),
    ("01_FirstLight", "RRRRUUUUDDDDRRRRRRRRLLLLUUUURRRR"),
    ("02_LotusLane", "RRRRUUUURRRRDDDDDDRRRRUULLLLUUUURRRR"),
    (
        "03_TwoBells",
        "UUUUUULLLLDDDDRRRRRRRRUUUURRRRDDDDLLLLDDRRRR",
    ),
    ("04_Undertow", "UUUURRRRDDDDRR!RRRRDDDDLLLLDDRRRR"),
    (
        "05_Fireflies",
        "RRRRUUUUUULLLLDDDDLLLLUUUULLLLDDDDRRRRDDLLLL",
    ),
    ("06_Rebloom", "RRRRUUUUDDDDRRRRUUUURRRRDDDDLLLLDDRRRR"),
    ("07_TheNarrows", "UUUUUURRRRDDDDDDRRRRUUUUUURRRRDDDDDD"),
    ("08_MoonMirror", "UUUUUURRRRDDDD!DDRRRRUUUURRDDDDDD"),
    (
        "09_StarGarden",
        "UUUULLLLRRRRDDDDLLLLDDRRRRRRRRRRRRUUUULLLLUURRRRLLLLDDDD",
    ),
    (
        "10_LastCrossing",
        "UULLLLUUUURRRRRRRRRRRRDDDDLLUULLLLDDRRDD",
    ),
    ("11_Dawn", "E"),
];

struct Voyage {
    game: GameManager,
}

impl Voyage {
    fn new(start: &str) -> Self {
        let root = Path::new(ROOT);
        let scenes = VOYAGE.iter().map(|(name, _)| {
            load_scene_from_path(&root.join(format!("scenes/{name}.json"))).unwrap()
        });
        let fox = load_entity_definition_from_path(&root.join("entities/skipper.json")).unwrap();
        let project = std::fs::read_to_string(root.join("project.toml")).unwrap();
        let settings = toml::from_str::<ProjectRuntimeMetadata>(&project)
            .unwrap()
            .runtime;
        assert!(!settings.scene_persistence, "retries need a fresh pond");
        let mut game = build_game_state_from_project_content(scenes, [fox], start).unwrap();
        game.apply_flag_defaults(&settings.flags.declarations);
        Self {
            game: GameManager::new(game),
        }
    }

    fn play(&mut self, route: &str) -> Option<String> {
        let scene = SceneSystem::active_scene(&self.game.game_state).unwrap();
        let resources =
            ResourceManager::load_for_project(Path::new(ROOT), Some(&scene.maps[0])).unwrap();
        resources.build_runtime_tilemap_batches(&[], None).unwrap();
        let resolver = resources.tileset_resolver();
        let map = resources.get_tilemap();
        let tick = |game: &mut GameState| {
            GameSimulation::tick_fixed(game, map.size * map.tile_size, map, &resolver)
        };
        tick(&mut self.game.game_state);
        let mut steps = route.chars().peekable();
        while let Some(step) = steps.next() {
            let key = match step {
                'U' => KeyCode::KeyW,
                'D' => KeyCode::KeyS,
                'L' => KeyCode::KeyA,
                'R' => KeyCode::KeyD,
                'E' => KeyCode::KeyE,
                _ => panic!("unknown input {step}"),
            };
            // Both whirlpools are entered going right or down. Release at the
            // half-tile boundary so the next step starts centered on the landing.
            let frames = if steps.next_if_eq(&'!').is_some() {
                8
            } else {
                16
            };
            self.game.handle_keyboard_input(key, true);
            for _ in 0..frames {
                if let Some(request) = tick(&mut self.game.game_state).scene_switch_request {
                    assert!(
                        steps.next().is_none(),
                        "unexpected early transition to {:?}",
                        request.scene_name
                    );
                    SceneSystem::transition(
                        &mut self.game.game_state,
                        &request.scene_name,
                        &request.spawn_point_id,
                    )
                    .unwrap();
                    return Some(request.scene_name.to_string());
                }
            }
            self.game.handle_keyboard_input(key, false);
        }
        None
    }

    fn visible(&self, category: &str) -> usize {
        let entities = self.game.game_state.world().entity_manager();
        let queries = RenderQueryService::new(entities, self.game.player_id(), false);
        assert_eq!(
            queries.sprite_render_requests().len(),
            entities.active_entity_count()
        );
        queries
            .renderable_entities()
            .into_iter()
            .filter(|&(id, _, _)| entities.get_entity(id).unwrap().category == category)
            .count()
    }
}

#[test]
fn sail_from_harbor_to_dawn_and_replay() {
    let mut run = Voyage::new("00_Harbor");
    for pair in VOYAGE.windows(2) {
        let (name, route) = pair[0];
        assert_eq!(run.play(route).as_deref(), Some(pair[1].0), "{name}");
    }
    run.play("");
    assert_eq!(run.visible("perfect"), 1);
    assert_eq!(run.visible("again"), 0);
    assert_eq!(
        run.visible("star"),
        5,
        "perfect voyage earns the fifth star"
    );
    assert_eq!(run.play("E").as_deref(), Some("01_FirstLight"));
    assert_eq!(run.visible("star"), 3);
}

#[test]
fn ferry_waits_and_lost_crossings_are_replayable() {
    let mut run = Voyage::new("01_FirstLight");
    assert_eq!(run.play("RRRRRRRRUUUURRRR"), None);
    assert_eq!(run.visible("lit"), 1);
    assert_eq!(run.visible("star"), 2);
    assert_eq!(run.visible("sail"), 0);
    assert_eq!(run.play("E").as_deref(), Some("01_FirstLight"));
    assert_eq!(run.play(VOYAGE[1].1).as_deref(), Some("02_LotusLane"));
    let lilies = run.visible("lily");
    assert_eq!(run.play("RR"), None);
    assert_eq!(run.visible("lily"), lilies - 1);
    assert_eq!(run.play("L").as_deref(), Some("02_LotusLane"));
    assert_eq!(run.visible("lily"), lilies);
    assert_eq!(
        run.game.game_state.flag("retries"),
        Some(&FlagValue::Int(2))
    );
}

#[test]
fn roses_restore_a_crossing_only_once() {
    let mut run = Voyage::new("06_Rebloom");
    let pads = run.visible("lily");
    assert_eq!(run.play("RRRRUUUU"), None);
    assert_eq!(run.visible("lily"), pads);
    assert_eq!(run.visible("rose"), 0);
    assert_eq!(run.play("DD"), None);
    assert_eq!(run.visible("lily"), pads - 1);
    assert_eq!(run.play("U").as_deref(), Some("06_Rebloom"));
    assert_eq!(run.visible("rose"), 1);
}

#[test]
fn retry_changes_the_ending_and_replay_clears_the_counter() {
    let mut run = Voyage::new("10_LastCrossing");
    assert_eq!(run.play("E").as_deref(), Some("10_LastCrossing"));
    assert_eq!(run.play(VOYAGE[10].1).as_deref(), Some("11_Dawn"));
    run.play("");
    assert_eq!(run.visible("perfect"), 0);
    assert_eq!(run.visible("again"), 1);
    assert_eq!(run.visible("star"), 4);
    assert_eq!(run.play("E").as_deref(), Some("01_FirstLight"));
    assert_eq!(
        run.game.game_state.flag("retries"),
        Some(&FlagValue::Int(0))
    );
}

#[test]
fn inspect_the_first_star_and_its_locked_ferry_without_changing_the_route() {
    use toki_core::game::RuleSystem;
    let mut run = Voyage::new("03_TwoBells");
    assert!(RuleSystem::trace(&run.game.game_state).is_none());
    RuleSystem::start_trace(&mut run.game.game_state, 12);
    run.play("UUUUUULLLL");
    let history = RuleSystem::trace(&run.game.game_state).unwrap();
    assert_eq!(history.len(), 12);
    let star = history
        .iter()
        .find(|t| t.rules.iter().any(|r| r.id == "star_1" && r.fired()))
        .unwrap();
    let next = history
        .iter()
        .find(|t| t.number == star.number + 1)
        .unwrap();
    let sail = next.rules.iter().find(|r| r.id == "raise_sail").unwrap();
    assert_eq!(
        sail.conditions.iter().map(|c| c.passed).collect::<Vec<_>>(),
        [Some(true), Some(false), None]
    );
    assert!(sail.conditions[1]
        .reads
        .iter()
        .any(|v| v.contains("12") && v.contains("true")));
    // A skipped check is never evaluated for display. The inspector can still
    // show which remaining stars were active at the start of the selected tick.
    assert!(sail.conditions[2].reads.is_empty());
    let collection = serde_json::to_value(star).unwrap();
    let following = serde_json::to_value(next).unwrap();
    assert_eq!(collection["activity"]["10"], true);
    assert_eq!(following["activity"]["10"], false);
    assert_eq!(following["activity"]["12"], true);
    assert_eq!(following["activity"]["14"], true);
    assert_eq!(run.visible("star"), 2);
    assert_eq!(run.visible("lit"), 1);
    assert_eq!(run.visible("sail"), 0);
    run.play("DDDDRRRRRRRRUUUURRRRDD!");
    assert_eq!(run.visible("sail"), 0);
    run.play("");
    assert_eq!(run.visible("sail"), 1);
    RuleSystem::stop_trace(&mut run.game.game_state);
    assert!(RuleSystem::trace(&run.game.game_state).is_none());
}

#[test]
fn replay_finds_the_exact_whirlpool_tick_and_the_teleport_that_changed_it() {
    use toki_core::{
        game::RuleSystem,
        playtest::{snapshot, Launch, Session},
        rules::{RuleAction, RuleIntSource},
    };
    let mut baseline = Session::new(Launch::default());
    let mut original = Voyage::new("04_Undertow");
    let mut edited = Voyage::new("04_Undertow");
    let mut rules = edited.game.game_state.scene().active_rules().clone();
    let current = rules.rules.iter_mut().find(|r| r.id == "current").unwrap();
    let RuleAction::TeleportEntity { tile_x, .. } = &mut current.actions[1] else {
        panic!()
    };
    *tile_x = RuleIntSource::literal(10);
    RuleSystem::set_rules(&mut edited.game.game_state, rules);
    let name = &SceneSystem::active_scene(&original.game.game_state)
        .unwrap()
        .maps[0];
    let resources = ResourceManager::load_for_project(Path::new(ROOT), Some(name)).unwrap();
    let map = resources.get_tilemap();
    let resolver = resources.tileset_resolver();
    let play = |game: &mut GameManager, session: &mut Session| {
        RuleSystem::start_trace(&mut game.game_state, 2);
        let tick = |game: &mut GameManager, session: &mut Session| {
            GameSimulation::tick_fixed(
                &mut game.game_state,
                map.size * map.tile_size,
                map,
                &resolver,
            );
            session.finish_tick(snapshot(&game.game_state, None), vec![]);
        };
        tick(game, session);
        for (key, ticks) in [
            (KeyCode::KeyW, 64),
            (KeyCode::KeyD, 64),
            (KeyCode::KeyS, 64),
            (KeyCode::KeyD, 32),
        ] {
            game.handle_keyboard_input(key, true);
            for _ in 0..ticks {
                tick(game, session);
                if session.finished() {
                    return;
                }
                if session.index() == 217 {
                    assert_eq!(
                        game.game_state
                            .world()
                            .entity_manager()
                            .get_player()
                            .unwrap()
                            .position,
                        glam::ivec2(144, 32)
                    );
                    session.checkpoint();
                }
            }
            game.handle_keyboard_input(key, false);
        }
    };
    play(&mut original.game, &mut baseline);
    assert_eq!(
        original
            .game
            .game_state
            .world()
            .entity_manager()
            .get_player()
            .unwrap()
            .position,
        glam::ivec2(152, 32)
    );
    let mut replay = Session::new(Launch::replay(baseline.recording().clone()));
    play(&mut edited.game, &mut replay);
    assert_eq!(replay.index(), 217);
    let diff = replay.difference().unwrap();
    assert_eq!(diff.key, "player");
    assert!(
        diff.expected.contains("144, 32") && diff.actual.contains("160, 32"),
        "{diff:?}"
    );
    let trace = RuleSystem::trace(&edited.game.game_state)
        .unwrap()
        .back()
        .unwrap();
    assert_eq!(trace.writer(&diff.key), Some(("current", 1)));
}

#[test]
fn inspection_preserves_the_full_two_bells_route_and_all_requests() {
    use toki_core::{game::RuleSystem, playtest::snapshot};
    let mut regular = Voyage::new("03_TwoBells").game;
    let mut inspected = Voyage::new("03_TwoBells").game;
    RuleSystem::start_trace(&mut inspected.game_state, 12);
    let name = &SceneSystem::active_scene(&regular.game_state).unwrap().maps[0];
    let resources = ResourceManager::load_for_project(Path::new(ROOT), Some(name)).unwrap();
    let map = resources.get_tilemap();
    let resolver = resources.tileset_resolver();
    let tick = |game: &mut GameManager| {
        let out = GameSimulation::tick_fixed(
            &mut game.game_state,
            map.size * map.tile_size,
            map,
            &resolver,
        );
        (
            snapshot(&game.game_state, None),
            format!("{out:?}"),
            out.scene_switch_request,
        )
    };
    assert_eq!(tick(&mut regular), tick(&mut inspected));
    for step in VOYAGE[3].1.chars() {
        let key = match step {
            'U' => KeyCode::KeyW,
            'D' => KeyCode::KeyS,
            'L' => KeyCode::KeyA,
            'R' => KeyCode::KeyD,
            _ => unreachable!(),
        };
        for game in [&mut regular, &mut inspected] {
            game.handle_keyboard_input(key, true);
        }
        for _ in 0..16 {
            let frame = tick(&mut inspected);
            assert_eq!(tick(&mut regular), frame);
            if let Some(request) = frame.2 {
                assert_eq!(request.scene_name.as_str(), VOYAGE[4].0);
                return;
            }
        }
        for game in [&mut regular, &mut inspected] {
            game.handle_keyboard_input(key, false);
        }
    }
    panic!("the ferry should have departed");
}

#[test]
fn inspection_captures_action_reads_and_draws_once_and_only_links_actual_changes() {
    use toki_core::{
        game::RuleSystem,
        random::RandomCapture,
        rules::{Rule, RuleAction, RuleFlagValueSource, RuleTrigger},
    };
    let mut capture = RandomCapture::start(151);
    let mut run = Voyage::new("03_TwoBells");
    let state = &mut run.game.game_state;
    state.set_flag("points", FlagValue::Int(7));
    let mut rules = state.scene().active_rules().clone();
    let add = RuleAction::SetFlag {
        flag: "points".into(),
        value: RuleFlagValueSource::Expression {
            expr: "flags.points + random(1, 10)".into(),
        },
    };
    rules.rules.push(Rule {
        id: "roll".into(),
        enabled: true,
        priority: 99,
        once: false,
        log_enabled: false,
        trigger: RuleTrigger::OnStart,
        conditions: vec![],
        actions: vec![
            add,
            RuleAction::IncrementFlag {
                flag: "points".into(),
                amount: toki_core::rules::RuleIntSource::literal(0),
            },
        ],
    });
    RuleSystem::set_rules(state, rules);
    RuleSystem::start_trace(state, 1);
    capture.take_draws();
    run.play("");
    let draws = capture.take_draws();
    assert_eq!(draws.len(), 1);
    let state = &run.game.game_state;
    let tick = RuleSystem::trace(state).unwrap().back().unwrap();
    let action = &tick.rules.iter().find(|r| r.id == "roll").unwrap().actions[0];
    assert!(action.reads[0].contains("flags.points"));
    assert_eq!(action.reads[1], format!("random(1, 10) = {}", draws[0]));
    assert_eq!(
        state.flag("points"),
        Some(&FlagValue::Int(7 + draws[0] as i32))
    );
    assert_eq!(tick.writer("flags.points"), Some(("roll", 0)));
}

#[test]
fn landing_preview_checks_the_real_map_edges_water_and_live_blockers() {
    use glam::UVec2;
    use toki_core::game::spatial::{landing_clear, landing_position};
    let run = Voyage::new("04_Undertow");
    let state = &run.game.game_state;
    let resources = ResourceManager::load_for_project(
        Path::new(ROOT),
        Some(&SceneSystem::active_scene(state).unwrap().maps[0]),
    )
    .unwrap();
    let map = resources.get_tilemap();
    let resolver = resources.tileset_resolver();
    let player = state.world().entity_manager().get_player().unwrap();
    let tile = UVec2::new(9, 2);
    let at = landing_position(tile, map.tile_size);
    let mut blocker = player.clone();
    blocker.id = 799;
    blocker.position = at;
    blocker.solid = true;
    let clear = |dest, blocker: &toki_core::entity::Entity| {
        landing_clear(player, dest, map, &resolver, [blocker])
    };
    assert!(!clear(tile, &blocker));
    blocker.active = false;
    assert!(clear(tile, &blocker));
    assert!(!clear(map.size, &blocker));
    assert!(!clear(UVec2::ZERO, &blocker));
    blocker.active = true;
    blocker.solid = false;
    assert!(clear(tile, &blocker));
}

#[test]
fn inspection_distinguishes_unavailable_participants_and_targets_lost_during_application() {
    use toki_core::{
        game::RuleSystem,
        rules::{Rule, RuleAction, RuleTarget, RuleTrigger},
    };
    let mut run = Voyage::new("03_TwoBells");
    let state = &mut run.game.game_state;
    let mut rules = state.scene().active_rules().clone();
    let hide = |target| RuleAction::SetEntityActive {
        target,
        active: false,
    };
    rules.rules.push(Rule {
        id: "remove_star".into(),
        enabled: true,
        priority: 99,
        once: false,
        log_enabled: false,
        trigger: RuleTrigger::OnStart,
        conditions: vec![],
        actions: vec![
            hide(RuleTarget::TriggerOther),
            hide(RuleTarget::Entity(777)),
            RuleAction::DestroySelf {
                target: RuleTarget::Entity(10),
            },
            hide(RuleTarget::Entity(10)),
            RuleAction::SaveGame { slot: 1 },
            RuleAction::SaveGame { slot: 2 },
        ],
    });
    RuleSystem::set_rules(state, rules);
    RuleSystem::start_trace(state, 1);
    run.play("");
    let tick = RuleSystem::trace(&run.game.game_state)
        .unwrap()
        .back()
        .unwrap();
    let actions = &tick
        .rules
        .iter()
        .find(|r| r.id == "remove_star")
        .unwrap()
        .actions;
    assert_eq!(actions[0].order, None);
    assert!(actions[0].result.contains("unresolved"));
    assert_eq!(actions[1].order, Some(1));
    assert!(
        actions[1].result.contains("unresolved target #777"),
        "{:?}",
        actions[1]
    );
    assert!(actions[2].result.contains("to absent"));
    assert!(actions[3].result.contains("unresolved target #10"));
    assert!(actions[3].write.is_none());
    assert!(actions[4].result.contains("Deferred"));
    assert!(actions[5].result.contains("earlier command"));
}
