//! Exercise the opt-in demo generator, runtime loader, collision map and real input.
use std::{path::Path, process::Command};
use toki_core::{
    atmosphere::{AtmosphereCommand, ParticleKind},
    game::GameSimulation,
    lighting::{Effects, LightingFrame, LightingPreferences, LightingSettings},
    playtest::{self, Snapshot},
    project_assets::{
        load_entity_definition_from_path, load_runtime_settings, load_scene_from_path,
    },
    project_content::build_game_state_from_project_content,
    rules::RuleAction,
};
use toki_runtime::systems::{GameManager, ResourceManager};
use winit::keyboard::KeyCode;

#[test]
fn atmosphere_demo_keeps_the_harbour_and_builds_a_walkable_forest() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("demo");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/lighting_demo.py");
    let python = if cfg!(windows) { "python" } else { "python3" };
    assert!(Command::new(python)
        .arg("-B")
        .arg(script)
        .arg(&dest)
        .status()
        .unwrap()
        .success());
    let port = load_scene_from_path(&dest.join("Bellwake/scenes/01_Hushport.json")).unwrap();
    let atmosphere = port.atmosphere.unwrap();
    assert!(atmosphere.wind.enabled && atmosphere.leaves.enabled && atmosphere.rain.enabled);
    assert!(!atmosphere.fog.enabled && !atmosphere.embers.enabled);
    let actions = &port
        .rules
        .rules
        .iter()
        .find(|r| r.id == "bell_preview")
        .unwrap()
        .actions;
    assert!(actions
        .iter()
        .any(|a| matches!(a, RuleAction::Lighting { .. })));
    assert!(actions.iter().any(|a| matches!(
        a,
        RuleAction::Atmosphere(AtmosphereCommand::Gust { ticks: 84, .. })
    )));
    let root = dest.join("Ashfall");
    check_forest_sources(&root);
    let (normal, _) = walk(&root, false, &Default::default());
    let (gust, gameplay) = walk(&root, true, &Default::default());
    for effects in [Effects::Reduced, Effects::Off] {
        let prefs = LightingPreferences {
            effects,
            reduce_flashes: true,
            ..Default::default()
        };
        let (limited, other) = walk(&root, true, &prefs);
        assert_eq!(gameplay, other);
        assert_eq!(limited.atmosphere.is_empty(), effects == Effects::Off);
        assert!(limited.atmosphere.particles.len() < gust.atmosphere.particles.len());
    }
    assert_eq!(normal.atmosphere.fog, gust.atmosphere.fog);
    assert!(gust.atmosphere.rain.is_none() && gust.atmosphere.fog.is_some());
    assert_ne!(normal.atmosphere.particles, gust.atmosphere.particles);
    assert!(gust
        .atmosphere
        .particles
        .iter()
        .any(|p| matches!(p.kind, ParticleKind::Spark { .. })));
}

fn check_forest_sources(root: &Path) {
    let scene = load_scene_from_path(&root.join("scenes/Ashfall.json")).unwrap();
    let sources = scene.atmosphere.unwrap().embers.sources;
    let lights = scene.lighting.unwrap().lights;
    assert_eq!(sources.len(), 3);
    assert!(sources.windows(2).any(|s| s[0].size != s[1].size));
    for source in sources {
        let center = std::array::from_fn(|i| source.position[i] + (source.size[i] / 2) as i32);
        assert!(lights.iter().any(|light| light.position == center));
    }
}

fn walk(root: &Path, gust: bool, prefs: &LightingPreferences) -> (LightingFrame, Vec<Snapshot>) {
    let settings: LightingSettings = load_runtime_settings(root).unwrap().unwrap().lighting;
    let room = load_scene_from_path(&root.join("scenes/Ashfall.json")).unwrap();
    let kip = load_entity_definition_from_path(&root.join("entities/kip.json")).unwrap();
    let resources = ResourceManager::load_for_project(root, Some("Ashfall")).unwrap();
    let map = resources.get_tilemap();
    assert!(map.layers.iter().any(|l| l.above_entities));
    let state = build_game_state_from_project_content([room], [kip], "Ashfall").unwrap();
    let mut game = GameManager::new(state);
    let player_x = |game: &GameManager| {
        let w = game.game_state.world();
        w.entity_manager()
            .get_entity(w.player_id().unwrap())
            .unwrap()
            .position
            .x
    };
    let mut frames = vec![];
    let start = player_x(&game);
    game.handle_keyboard_input(KeyCode::KeyD, true);
    for tick in 0..70 {
        if tick == 18 {
            game.handle_keyboard_input(KeyCode::KeyD, false);
            if gust {
                game.handle_keyboard_input(KeyCode::KeyE, true);
            }
        }
        if tick == 19 && gust {
            game.handle_keyboard_input(KeyCode::KeyE, false);
        }
        game.game_state.sync_wind_limit(prefs);
        GameSimulation::tick_fixed(
            &mut game.game_state,
            map.size * map.tile_size,
            map,
            &resources.tileset_resolver(),
        );
        frames.push(playtest::snapshot(&game.game_state, None));
    }
    assert!(player_x(&game) > start + 10);
    (
        game.game_state.lighting_frame(&settings, prefs).unwrap(),
        frames,
    )
}
