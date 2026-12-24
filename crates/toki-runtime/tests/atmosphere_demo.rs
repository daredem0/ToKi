//! Exercise the opt-in demo generator, runtime loader, collision map and real input.
use std::{path::Path, process::Command};
use toki_core::{
    atmosphere::{AtmosphereCommand, ParticleKind},
    environment::{daylight_at, DayPart},
    game::{GameSimulation, SceneSystem},
    lighting::{Effects, LightingFrame, LightingPreferences, LightingSettings},
    playtest::{self, Snapshot},
    project_assets::{
        load_entity_definition_from_path, load_runtime_settings, load_scene_from_path,
        load_ui_layout_from_path,
    },
    project_content::build_game_state_from_project_content,
    rules::RuleAction,
    ui_layout::UiController,
    FlagValue,
};
use toki_runtime::systems::{GameManager, ResourceManager};
use winit::keyboard::KeyCode;

fn generate(dest: &Path, options: &[&str]) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/lighting_demo.py");
    let python = if cfg!(windows) { "python" } else { "python3" };
    assert!(Command::new(python)
        .arg("-B")
        .arg(script)
        .args(options)
        .arg(dest)
        .status()
        .unwrap()
        .success());
}

#[test]
fn atmosphere_demo_keeps_the_harbour_and_builds_a_walkable_forest() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("demo");
    generate(&dest, &[]);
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

#[test]
fn hushport_lanterns_match_the_four_painted_wicks() {
    let dir = tempfile::tempdir().unwrap();
    for mode in ["--weather", "--weather-loop"] {
        let dest = dir.path().join(mode);
        generate(&dest, &[mode]);
        let port = load_scene_from_path(&dest.join("Bellwake/scenes/01_Hushport.json")).unwrap();
        let lamps = port.lighting.unwrap().lights;
        let mut positions: Vec<_> = lamps.iter().map(|lamp| lamp.position).collect();
        positions.sort();
        assert_eq!(
            positions,
            [[49, 107], [49, 158], [271, 107], [271, 158]],
            "{mode}"
        );
        for lamp in lamps {
            assert_eq!(lamp.group, "lamps");
            assert_eq!(lamp.preset, toki_core::lighting::Preset::WarmLantern);
            assert!(lamp.radius <= 32., "keep spill within two tiles");
        }
    }
}

#[test]
fn weather_variant_previews_afternoon_and_a_dry_storm_without_changing_gameplay() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("weather");
    generate(&dest, &["--weather"]);
    let port = load_scene_from_path(&dest.join("Bellwake/scenes/01_Hushport.json")).unwrap();
    assert_eq!(
        port.daylight.unwrap().time,
        toki_core::environment::DayPart::Afternoon
    );
    let atmosphere = port.atmosphere.unwrap();
    assert!(atmosphere.clouds.enabled && atmosphere.rain.enabled);
    let forest = dest.join("Ashfall");
    let (frame, route) = walk(&forest, true, &Default::default());
    assert!(frame.atmosphere.clouds.unwrap().sky.is_some());
    assert!(frame.atmosphere.rain.is_none());
    let mut prefs = LightingPreferences::default();
    prefs.suppressed[toki_core::atmosphere::Channel::Clouds as usize] = true;
    let (clear, replay) = walk(&forest, true, &prefs);
    assert!(clear.atmosphere.clouds.is_none());
    assert_eq!(route, replay);
}

struct Hushport {
    game: GameManager,
    resources: ResourceManager,
    hud: UiController,
    lighting: LightingSettings,
}

impl Hushport {
    fn new(root: &Path) -> Self {
        let scenes = ["01_Hushport", "02_Mosswalk"]
            .map(|name| load_scene_from_path(&root.join(format!("scenes/{name}.json"))).unwrap());
        let kip = load_entity_definition_from_path(&root.join("entities/kip.json")).unwrap();
        let settings = load_runtime_settings(root).unwrap().unwrap();
        let mut state =
            build_game_state_from_project_content(scenes, [kip], "01_Hushport").unwrap();
        state.apply_flag_defaults(&settings.flags.declarations);
        Self {
            game: GameManager::new(state),
            resources: ResourceManager::load_for_project(root, Some("01_Hushport")).unwrap(),
            hud: UiController::new([
                load_ui_layout_from_path(&root.join("ui/forecast.json")).unwrap()
            ]),
            lighting: settings.lighting,
        }
    }

    fn frame(&self) -> LightingFrame {
        self.game
            .game_state
            .lighting_frame(&self.lighting, &Default::default())
            .unwrap()
    }

    fn tick(&mut self) -> Option<toki_core::events::SceneSwitchRequest> {
        let map = self.resources.get_tilemap();
        let update = GameSimulation::tick_fixed(
            &mut self.game.game_state,
            map.size * map.tile_size,
            map,
            &self.resources.tileset_resolver(),
        );
        assert!(update.dialog_start_request.is_none());
        for request in update.ui_requests {
            self.hud.apply_request(request);
        }
        update.scene_switch_request
    }

    fn forecast(&self) -> Vec<String> {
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
                binding_overrides: &Default::default(),
                declared_flags: &[],
            },
        );
        surfaces
            .into_iter()
            .flat_map(|surface| surface.output.composition.blocks)
            .filter_map(|block| block.text.map(|text| text.content))
            .collect()
    }
}

#[test]
fn hushport_weather_loop_runs_unattended_and_repeats_every_3600_ticks() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("loop");
    generate(&dest, &["--weather-loop"]);
    let mut tour = Hushport::new(&dest.join("Bellwake"));
    let visit = tour.game.game_state.scene_visit();
    let initial = tour.frame();
    for tick in 1..=7200 {
        assert!(tour.tick().is_none());
        let phase = tick % 3600;
        assert_eq!(
            tour.game.game_state.flag("weather_tick"),
            Some(&FlagValue::Int(phase))
        );
        if phase % 60 == 0 {
            check_weather(phase / 60, &tour.frame());
            let labels = tour.forecast();
            assert_eq!(labels[1], format!("{} / 60 s", phase / 60));
            assert!(labels[0].starts_with(&tour.game.game_state.daylight_source().to_uppercase()));
        }
        if phase == 38 * 60 + 4 || phase == 44 * 60 + 4 {
            let frame = tour.frame();
            // Hushport looks down onto roofs and streets. Neither strike should
            // draw a bolt across the actors, even when the seed rolls a fork.
            assert!(frame.atmosphere.flash.unwrap().fork.is_none());
            assert!(frame
                .lights
                .iter()
                .any(|light| light.shape == toki_core::lighting::Shape::Sun));
            assert!(frame
                .lights
                .iter()
                .all(|light| light.shape != toki_core::lighting::Shape::Line));
            let reduced = LightingPreferences {
                reduce_flashes: true,
                ..Default::default()
            };
            let safe = tour
                .game
                .game_state
                .lighting_frame(&tour.lighting, &reduced)
                .unwrap();
            assert!(safe.atmosphere.flash.is_none());
            assert_eq!(safe.atmosphere.rain, frame.atmosphere.rain);
        }
    }
    assert_eq!(tour.game.game_state.scene_visit(), visit);
    assert_eq!(tour.frame().ambient, initial.ambient);
}

#[test]
fn hushport_forecast_hides_on_exit_and_restarts_at_dawn_on_return() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("loop");
    generate(&dest, &["--weather-loop"]);
    let mut tour = Hushport::new(&dest.join("Bellwake"));
    assert!(tour.tick().is_none());
    assert!(!tour.forecast().is_empty());
    tour.game.handle_keyboard_input(KeyCode::KeyA, true);
    let req = (0..100)
        .find_map(|_| tour.tick())
        .expect("walk west into the Grove");
    tour.game.handle_keyboard_input(KeyCode::KeyA, false);
    assert_eq!(req.scene_name.as_str(), "02_Mosswalk");
    assert!(tour.forecast().is_empty());
    let state = &mut tour.game.game_state;
    SceneSystem::transition(state, &req.scene_name, &req.spawn_point_id).unwrap();
    // Return just when the old clock would have fired a lightning cue.
    state.set_flag("weather_tick", FlagValue::Int(38 * 60 - 1));
    SceneSystem::transition(state, "01_Hushport", "west").unwrap();
    assert!(tour.tick().is_none());
    assert_eq!(
        tour.game.game_state.flag("weather_tick"),
        Some(&FlagValue::Int(1))
    );
    assert!(tour.forecast()[0].contains("Sea mist"));
    check_weather(0, &tour.frame());
}

fn check_weather(second: i32, frame: &LightingFrame) {
    let air = &frame.atmosphere;
    assert!(
        !air.particles
            .iter()
            .any(|p| matches!(p.kind, ParticleKind::Spark { .. })),
        "unexpected embers in Hushport at second {second}"
    );
    let day = match second {
        0 | 4 | 10 => DayPart::Morning,
        18 | 25 => DayPart::Lunchtime,
        32 | 37 => DayPart::Afternoon,
        45 | 54 => DayPart::Night,
        _ => return,
    };
    assert_eq!(frame.ambient, daylight_at(day.minute()), "second {second}");
    match second {
        0 | 4 => {
            let mist = air.fog.unwrap();
            assert!(
                mist.top >= 90. && mist.density <= 0.4,
                "keep the market readable"
            );
            assert!(
                mist.top + mist.height >= 223.,
                "carry the mist to the water"
            );
            assert!(air.rain.is_none());
        }
        10 => assert!(air.is_empty()),
        18 => assert!(air
            .particles
            .iter()
            .any(|p| matches!(p.kind, ParticleKind::Leaf { .. }))),
        25 => assert!(air.clouds.is_some() && air.rain.is_none()),
        32 | 37 | 45 => assert!(air.clouds.is_some() && air.rain.is_some()),
        54 => assert!(air.clouds.is_none() && air.rain.is_none()),
        _ => unreachable!(),
    }
}

fn demo_audio(root: &Path) -> toki_audio::AudioSession {
    let mut catalog = toki_audio::CueCatalog::load(root).unwrap();
    assert!(
        catalog.diagnostics().is_empty(),
        "{:?}",
        catalog.diagnostics()
    );
    assert!(catalog.get("breeze").is_some());
    let bank = toki_audio::ClipBank::prepare(&mut catalog);
    assert!(bank.errors().is_empty(), "{:?}", bank.errors());
    toki_audio::AudioSession::new(catalog)
}

#[test]
fn sound_tour_keeps_continuous_layers_and_times_two_rumbles_per_minute() {
    use toki_audio::{AudioUpdate, RecordingOutput, VoiceCommand};
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("forecast");
    generate(&dest, &["--weather-loop"]);
    let root = dest.join("Bellwake");
    let mut session = demo_audio(&root);
    let mut output = RecordingOutput::default();
    let mut tour = Hushport::new(&root);
    let state = &mut tour.game.game_state;
    let prefs = LightingPreferences {
        reduce_flashes: true,
        ..Default::default()
    };
    let map = tour.resources.get_tilemap();
    let resolver = tour.resources.tileset_resolver();
    let mut starts = Vec::new();
    let mut stops = std::collections::BTreeSet::new();
    for frame in 1..=7200 {
        let result = GameSimulation::tick_fixed(state, map.size * map.tile_size, map, &resolver);
        let layers = state.audio_layers(None, &prefs);
        session.update(
            AudioUpdate {
                visit: state.scene_visit(),
                tick: state.visual_tick(),
                events: &result.events,
                listener: None,
                layers: Some(&layers),
                thunder: true,
                paused: false,
            },
            &mut output,
        );
        for cmd in output.commands.drain(..) {
            match cmd {
                VoiceCommand::Start(v) => starts.push((frame, v)),
                VoiceCommand::Stop(id, _) => {
                    stops.insert(id);
                }
                _ => {}
            }
        }
        if frame % 3600 == 54 * 60 {
            assert!(starts.iter().all(|(_, v)| !matches!(
                v.clip.as_str(),
                "bw_rain" | "bw_downpour"
            ) || stops.contains(&v.id)));
        }
    }
    let times = |name: &str| {
        starts
            .iter()
            .filter(|(_, v)| v.clip.starts_with(name))
            .map(|(frame, _)| *frame)
            .collect::<Vec<_>>()
    };
    let thunder = times("bw_thunder");
    assert_eq!(thunder.len(), 4, "{thunder:?}");
    for (heard, strike) in thunder.iter().zip([38, 44, 98, 104]) {
        assert!((12..=144).contains(&(heard - 60 * strike)));
    }
    assert_eq!(times("bw_downpour").len(), 2);
    assert_eq!(times("bw_rain").len(), 4);
    assert!(times("bw_gust").len() >= 2);
    assert!(times("bw_breeze").len() < 8);
}

#[test]
fn sound_demos_bind_a_dry_storm_and_opt_into_combat_without_duplicate_swings() {
    use toki_core::{
        atmosphere::ThunderEvent,
        lighting::{VisualState, Weather},
    };
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("weather");
    generate(&dest, &["--weather"]);
    let root = dest.join("Ashfall");
    demo_audio(&root);
    let scene = load_scene_from_path(&root.join("scenes/Ashfall.json")).unwrap();
    let mut visual = VisualState::from_environment(None, scene.atmosphere);
    visual.apply_atmosphere(AtmosphereCommand::TriggerStrike, Weather::Clear);
    assert!(matches!(
        visual.take_thunder().as_slice(),
        [ThunderEvent::Cue { .. }]
    ));
    assert!(visual
        .weather_layers(None, &Default::default())
        .iter()
        .all(|l| !l.slot.contains("rain")));
    let root = dest.join("Bellwake");
    demo_audio(&root);
    let actor = load_entity_definition_from_path(&root.join("entities/kip.json")).unwrap();
    assert!(actor.audio.cues.unwrap().swing.is_some());
    let room = load_scene_from_path(&root.join("scenes/05_Glassworks.json")).unwrap();
    assert!(room
        .entity(54)
        .unwrap()
        .audio
        .cues
        .as_ref()
        .unwrap()
        .death
        .is_some());
    for r in &room.rules.rules {
        assert!(!r.actions.iter().any(
            |a| matches!(a, RuleAction::PlaySound{sound_id,..} if sound_id.as_str()=="swing")
        ));
    }
}

#[path = "atmosphere_demo/audio.rs"]
mod audio;
