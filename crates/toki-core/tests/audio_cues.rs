use toki_core::audio::{Bus, Cue, CueKind};

#[test]
fn minimal_cue_roundtrips_and_invalid_playback_settings_are_rejected() {
    let source = serde_json::json!({"version":1,"id":"reed_swing","kind":"one_shot","clips":["reed_a", "reed_b"]});
    let cue: Cue = serde_json::from_value(source.clone()).unwrap();
    cue.validate().unwrap();
    assert_eq!(cue.kind, CueKind::OneShot);
    assert_eq!(cue.bus, Bus::Effects);
    assert_eq!(
        cue,
        serde_json::from_value(serde_json::to_value(&cue).unwrap()).unwrap()
    );
    for (key, value) in [
        ("version", serde_json::json!(2)),
        ("id", serde_json::json!("../reed")),
        ("clips", serde_json::json!([])),
        ("clips", serde_json::json!(["abc", "abc"])),
        ("pitch_cents", serde_json::json!([100, -20])),
        ("limit", serde_json::json!({"voices":0})),
        ("radius_px", serde_json::json!(0)),
    ] {
        let mut candidate = source.clone();
        candidate[key] = value;
        let cue: Cue = serde_json::from_value(candidate).unwrap();
        assert!(cue.validate().is_err(), "{key}");
    }
}

use glam::IVec2;
use serde_json::json;
use toki_core::{
    atmosphere::{Atmosphere, AtmosphereCommand, Channel, ThunderEvent},
    lighting::{LightingPreferences, VisualState, Weather},
    scene::Scene,
};

#[test]
fn weather_audio_follows_simulation_without_drawing_or_flashing() {
    let atmosphere: Atmosphere = serde_json::from_value(json!({
        "audio":{"rain":"light","heavy_rain":"pour","wind":"air","gust":"howl","thunder":"roll"},
        "storm":{"enabled":true, "frequency":0, "gain":91},
        "rain":{"enabled":true,"density":60},
        "wind":{"enabled":true,"strength":90,"gustiness":0,"squall_strength":0}
    }))
    .unwrap();
    let mut visuals = VisualState::from_environment(None, Some(atmosphere));
    let mut prefs = LightingPreferences {
        reduce_flashes: true,
        particles: 0,
        ..Default::default()
    };
    let layers = visuals.weather_layers(None, &prefs);
    for name in ["light", "pour", "air"] {
        assert!(
            layers.iter().any(|l| l.cue.as_str() == name && l.gain > 0.),
            "{name}"
        );
    }
    assert!(layers.iter().all(|l| l.cue.as_str() != "howl"));
    visuals.apply_atmosphere(
        AtmosphereCommand::Gust {
            strength: 100,
            ticks: 60,
        },
        Weather::Clear,
    );
    for _ in 0..30 {
        visuals.advance(|_| true);
    }
    prefs.suppressed[Channel::Rain as usize] = true;
    let layers = visuals.weather_layers(Some(IVec2::ZERO), &prefs);
    assert!(layers
        .iter()
        .any(|l| l.cue.as_str() == "howl" && l.gain > 0.2));
    assert!(layers
        .iter()
        .all(|l| matches!(l.cue.as_str(), "air" | "howl")));
    visuals.apply_atmosphere(AtmosphereCommand::TriggerStrike, Weather::Clear);
    let events = visuals.take_thunder();
    let [ThunderEvent::Cue {
        strike_id: 1,
        request,
    }] = events.as_slice()
    else {
        panic!("{events:?}")
    };
    assert_eq!(request.cue.as_str(), "roll");
    assert!((12..=144).contains(&request.delay_ticks));
    assert!((29..=91).contains(&request.gain));
    visuals.apply_atmosphere(
        AtmosphereCommand::SetWeather {
            enabled: false,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    assert_eq!(visuals.take_thunder(), vec![ThunderEvent::Cancel]);
    assert!(visuals.weather_layers(None, &Default::default()).is_empty());
}

#[test]
fn scene_layers_resolve_live_sources_and_reject_ambiguous_bindings() {
    let mut source = serde_json::to_value(Scene::new("quay".into())).unwrap();
    assert!(source.get("audio").is_none());
    source["audio"] = json!({"emitters":[
        {"id":"sea","cue":"waves","gain":40},
        {"id":"crane","cue":"creak","position":[8,12]},
        {"id":"boat","cue":"wake","entity":123,"while_flag":"departed"}
    ]});
    let scene: Scene = serde_json::from_value(source.clone()).unwrap();
    assert_eq!(
        scene.audio,
        serde_json::from_value::<Scene>(serde_json::to_value(&scene).unwrap())
            .unwrap()
            .audio
    );
    let layers = scene.audio.layers(|_| Some(IVec2::ZERO), |_| false);
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[0].gain, 0.4);
    assert_eq!(layers[1].position, Some(IVec2::new(8, 12)));
    let moved = scene.audio.layers(
        |id| (id == 123).then_some(IVec2::X),
        |name| name == "departed",
    );
    assert_eq!(moved[2].position, Some(IVec2::X));
    assert_eq!(scene.audio.layers(|_| None, |_| true).len(), 2);
    for invalid in [
        json!({"id":"sea","cue":"duplicate"}),
        json!({"id":"bell","cue":"bell","entity":7,"position":[0,1]}),
        json!({"id":"glow","cue":"../invalid"}),
        json!({"id":"a","cue":"bell","gain":101}),
    ] {
        source["audio"]["emitters"][2] = invalid;
        assert!(serde_json::from_value::<Scene>(source.clone()).is_err());
    }
}

#[test]
fn inspection_reports_keep_cue_diagnostics_out_of_gameplay_snapshots() {
    use toki_core::playtest::Report;
    let mut value = serde_json::to_value(Report::default()).unwrap();
    assert!(value.get("sound_cues").is_none());
    value["sound_cues"] = json!(["16  hit #47 → impact_a (combat)"]);
    let loaded: Report = serde_json::from_value(value.clone()).unwrap();
    assert!(loaded.state.is_empty());
    assert_eq!(serde_json::to_value(loaded).unwrap(), value);
}
