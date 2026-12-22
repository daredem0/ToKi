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
