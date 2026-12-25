//! Exercise the real decoder, loops, level ramps and stereo mixer without a sound card.
use super::{generate, Hushport, KeyCode};
use kira::{
    backend::{Backend, Renderer},
    AudioManager,
};
use std::path::Path;
use toki_audio::{AudioSession, AudioUpdate, ClipBank, CueCatalog, KiraOutput};
use toki_core::{
    audio::Bus,
    game::{AudioEvent, GameSimulation},
    playtest::snapshot,
    GameState,
};

#[derive(Default)]
struct Capture(Option<Renderer>);

impl Backend for Capture {
    type Settings = ();
    type Error = std::convert::Infallible;
    fn setup(_: (), _: usize) -> Result<(Self, u32), Self::Error> {
        Ok((Self::default(), 24_000))
    }
    fn start(&mut self, renderer: Renderer) -> Result<(), Self::Error> {
        self.0 = Some(renderer);
        Ok(())
    }
}

struct RenderedMix {
    session: AudioSession,
    output: KiraOutput<Capture>,
}

impl RenderedMix {
    fn open(root: &Path) -> Self {
        let mut lib = CueCatalog::load(root).unwrap();
        let bank = ClipBank::prepare(&mut lib);
        assert!(bank.errors().is_empty(), "{:?}", bank.errors());
        let manager = AudioManager::new(Default::default()).unwrap();
        Self {
            session: AudioSession::new(lib),
            output: KiraOutput::from_manager(manager, bank),
        }
    }

    fn render(&mut self, state: &GameState, events: &[AudioEvent], buffer: &mut [f32]) {
        let listener = state.audio_listener();
        let layers = state.audio_layers(listener, &Default::default());
        self.session.update(
            AudioUpdate {
                visit: state.scene_visit(),
                tick: state.visual_tick(),
                events,
                listener,
                layers: Some(&layers),
                thunder: true,
                paused: false,
            },
            &mut self.output,
        );
        let renderer = self.output.manager().backend_mut().0.as_mut().unwrap();
        renderer.on_start_processing();
        renderer.process(buffer, 2);
    }
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|v| v * v).sum::<f32>() / samples.len() as f32).sqrt()
}

#[test]
fn sound_mix_renders_real_rain_thunder_and_clear_skies_with_no_device() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("forecast");
    generate(&dest, &["--weather-loop"]);
    let root = dest.join("Bellwake");
    let mut tour = Hushport::new(&root);
    let mut capture = RenderedMix::open(&root);
    let state = &mut tour.game.game_state;
    let map = tour.resources.get_tilemap();
    let resolver = tour.resources.tileset_resolver();
    let mut mix = vec![0f32; 60 * 48000];
    let (buffers, _) = mix.as_chunks_mut::<800>();
    for (frame, buffer) in buffers.iter_mut().enumerate() {
        let update = GameSimulation::tick_fixed(state, map.size * map.tile_size, map, &resolver);
        if frame == 17 * 60 || frame == 18 * 60 {
            capture
                .session
                .set_bus(Bus::Environment, if frame == 17 * 60 { 0 } else { 100 });
        }
        capture.render(state, &update.events, buffer);
    }
    let peak = mix.iter().map(|v| v.abs()).fold(0., f32::max);
    assert!(peak < 1. && peak > 0.08, "peak {peak}");
    for (start, end) in [(12, 15), (30, 33), (35, 38), (40, 43), (44, 46)] {
        let energy = rms(&mix[start * 48000..end * 48000]);
        assert!(energy > 0.001, "quiet mix at {start}s ({energy})");
    }
    for second in [9, 17] {
        let energy = rms(&mix[second * 48000 + 12000..(second + 1) * 48000]);
        assert!(
            energy < 0.00005,
            "audible during calm/mute at {second}s ({energy})"
        );
    }
}

fn glassworks(root: &Path) -> (super::GameManager, super::ResourceManager) {
    let name = "05_Glassworks";
    let scene = super::load_scene_from_path(&root.join(format!("scenes/{name}.json"))).unwrap();
    let kip = super::load_entity_definition_from_path(&root.join("entities/kip.json")).unwrap();
    let mut state = super::build_game_state_from_project_content([scene], [kip], name).unwrap();
    let settings = super::load_runtime_settings(root).unwrap().unwrap();
    state.apply_flag_defaults(&settings.flags.declarations);
    (
        super::GameManager::new(state),
        super::ResourceManager::load_for_project(root, Some(name)).unwrap(),
    )
}

fn glassworks_input(frame: usize) -> Option<(KeyCode, bool)> {
    use KeyCode::{KeyD, KeyW, Space};
    match frame {
        0 => Some((Space, true)),
        1 => Some((Space, false)),
        80 => Some((KeyD, true)),
        143 => Some((KeyD, false)),
        144 => Some((KeyW, true)),
        164 => Some((KeyW, false)),
        165 => Some((KeyD, true)),
        182 => Some((KeyD, false)),
        185..=318 if (frame - 185) % 12 < 2 => Some((Space, (frame - 185).is_multiple_of(12))),
        _ => None,
    }
}

type CueTrace = (usize, String, Option<u32>);

#[test]
fn sound_mix_overlaps_blades_reactions_and_the_glassworks_drop() {
    let temp = tempfile::tempdir().unwrap();
    let dest = temp.path().join("weather");
    generate(&dest, &["--weather"]);
    let root = dest.join("Bellwake");
    let (mut game, resources) = glassworks(&root);
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example_project/Bellwake");
    let (mut baseline, _) = glassworks(&original);
    let mut capture = RenderedMix::open(&root);
    let map = resources.get_tilemap();
    let resolver = resources.tileset_resolver();
    let mut mix = vec![0f32; 10 * 48000];
    let mut events = Vec::new();
    let (buffers, _) = mix.as_chunks_mut::<800>();
    for (frame, buffer) in buffers.iter_mut().enumerate() {
        if let Some((key, pressed)) = glassworks_input(frame) {
            game.handle_keyboard_input(key, pressed);
            baseline.handle_keyboard_input(key, pressed);
        }
        let state = &mut game.game_state;
        let update = GameSimulation::tick_fixed(state, map.size * map.tile_size, map, &resolver);
        for event in &update.events {
            if let AudioEvent::PlayCue(q) = event {
                events.push((frame, q.cue.to_string(), q.source));
            }
        }
        capture.render(state, &update.events, buffer);
        GameSimulation::tick_fixed(
            &mut baseline.game_state,
            map.size * map.tile_size,
            map,
            &resolver,
        );
        assert_eq!(
            snapshot(state, None),
            snapshot(&baseline.game_state, None),
            "cue bindings changed gameplay on tick {frame}"
        );
    }
    check_fight(&events, &capture.session);
    check_drop(&events, &capture.session, &mix);
}

fn check_fight(events: &[CueTrace], session: &AudioSession) {
    for id in [
        "reed_swing",
        "reed_hit",
        "enemy_warning",
        "enemy_attack",
        "kip_hurt",
        "guardian_hurt",
        "creature_fall",
        "loot",
    ] {
        assert!(events.iter().any(|e| e.1 == id), "missing {id}: {events:?}");
    }
    // With a 12-tick attack rhythm, let the guardian finish a vocal reaction.
    assert!(session
        .trace()
        .any(|t| t.contains("guardian_hurt #54") && t.contains("cooldown")));
    assert!(!session
        .trace()
        .any(|t| t.contains("reed_hit #54") && t.contains("cooldown")));
}

fn check_drop(events: &[CueTrace], session: &AudioSession, mix: &[f32]) {
    let lethal = events.iter().find(|e| e.1 == "creature_fall").unwrap().0;
    let order: Vec<_> = events
        .iter()
        .filter(|e| e.0 == lethal)
        .map(|e| e.1.as_str())
        .filter(|id| matches!(*id, "reed_swing" | "reed_hit" | "creature_fall" | "loot"))
        .collect();
    assert_eq!(order, ["reed_swing", "reed_hit", "creature_fall", "loot"]);
    for id in ["reed_hit", "creature_fall", "loot"] {
        assert!(
            events
                .iter()
                .any(|e| e.0 == lethal && e.1 == id && e.2 == Some(54)),
            "{events:?}"
        );
        assert!(
            session.trace().any(|t| t.contains(&format!("{id} #54 →"))),
            "{:?}",
            session.trace().collect::<Vec<_>>()
        );
    }
    assert!(rms(&mix[lethal * 800..lethal * 800 + 7200]) > 0.005);
    let peak = mix.iter().map(|v| v.abs()).fold(0., f32::max);
    assert!(peak < 1. && peak > 0.08, "peak {peak}");
}
