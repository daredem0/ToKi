use serde_json::json;
use toki_core::{lighting::*, project_runtime::ProjectRuntimeMetadata, scene::Scene};

#[test]
fn legacy_project_and_scene_do_not_opt_in_or_grow_on_save() {
    let project: ProjectRuntimeMetadata = toml::from_str("[runtime]").unwrap();
    assert!(!project.runtime.lighting.enabled);
    assert!(!toml::to_string(&project)
        .unwrap()
        .contains("[runtime.lighting]"));
    let scene = Scene::new("Original".into());
    assert!(serde_json::to_value(scene)
        .unwrap()
        .get("lighting")
        .is_none());
}

fn lamp_scene() -> serde_json::Value {
    let mut scene = serde_json::to_value(Scene::new("Port".into())).unwrap();
    scene["lighting"] = json!({"ambient":{"color":"#808AC0","intensity":0.65},
        "lights":[{"id":"grove_lamp","preset":"warm_lantern","group":"street_lamps","position":[40,160],"radius":48,"intensity":1.0}]});
    scene
}

#[test]
fn authoring_roundtrips_and_rejects_broken_lamps() {
    let project: ProjectRuntimeMetadata=toml::from_str("[runtime.lighting]\nenabled=true\nstyle='harbor_dusk'\ncolor_mode='truecolor'\nquality='standard'").unwrap();
    assert_eq!(
        project,
        toml::from_str(&toml::to_string(&project).unwrap()).unwrap()
    );
    let scene: Scene = serde_json::from_value(lamp_scene()).unwrap();
    let saved: Scene = serde_json::from_str(&serde_json::to_string(&scene).unwrap()).unwrap();
    assert_eq!(scene.lighting, saved.lighting);
    assert_eq!(saved.lighting.unwrap().lights[0].position, [40, 160]);
    for value in [
        json!({"radius":0}),
        json!({"intensity":-2}),
        json!({"color":"oops"}),
        json!({"id":""}),
    ] {
        let mut bad = lamp_scene();
        bad["lighting"]["lights"][0]
            .as_object_mut()
            .unwrap()
            .extend(value.as_object().unwrap().clone());
        assert!(serde_json::from_value::<Scene>(bad).is_err());
    }
    let mut bad = lamp_scene();
    let duplicate = bad["lighting"]["lights"][0].clone();
    bad["lighting"]["lights"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(serde_json::from_value::<Scene>(bad).is_err());
}

#[test]
fn player_limits_and_project_disable_override_effects() {
    let mut settings = LightingSettings::default();
    let mut preferences = LightingPreferences {
        quality: Some(Quality::High),
        ..Default::default()
    };
    assert!(settings.resolve(&preferences).is_none());
    settings.enabled = true;
    assert_eq!(
        settings.resolve(&preferences).unwrap().quality.budget(),
        (64, 8, 1024)
    );
    preferences.quality = Some(Quality::Off);
    assert!(settings.resolve(&preferences).is_none());
}

fn enabled() -> LightingSettings {
    LightingSettings {
        enabled: true,
        ..Default::default()
    }
}

#[test]
fn effect_sampling_is_pure_bounded_and_cancelable() {
    let mut state = VisualState::default();
    let command = LightCommand::PlayEffect {
        effect: Effect::Lightning,
        channel: "attack".into(),
        follow: false,
        stack: false,
    };
    state.apply(&command, Some(71), [40, 50], &SceneLighting::default());
    let sample =
        |s: &VisualState, p: &LightingPreferences| s.frame(&enabled(), p, None, |_| None).unwrap();
    let p = LightingPreferences::default();
    let strike = sample(&state, &p);
    assert_eq!(strike, sample(&state, &p));
    assert!(strike.lights.iter().any(|l| l.shape == Shape::Line));
    assert!(sample(
        &state,
        &LightingPreferences {
            effects: Effects::Off,
            ..p
        }
    )
    .lights
    .is_empty());
    assert!(sample(
        &state,
        &LightingPreferences {
            reduce_flashes: true,
            ..p
        }
    )
    .lights
    .iter()
    .all(|l| l.glow <= 0.3));
    for _ in 0..2 {
        state.advance(|_| true)
    }
    assert_ne!(strike, sample(&state, &p));
    state.apply(
        &LightCommand::StopEffect {
            channel: "attack".into(),
        },
        Some(71),
        [0; 2],
        &SceneLighting::default(),
    );
    assert!(sample(&state, &p).lights.is_empty());
}
#[test]
fn moving_light_follows_owner_and_group_fades() {
    let mut scene = serde_json::from_value::<Scene>(lamp_scene())
        .unwrap()
        .lighting
        .unwrap();
    scene.lights[0].attachment = Some(3);
    let mut s = VisualState::default();
    let frame = |s: &VisualState| {
        s.frame(&enabled(), &Default::default(), Some(&scene), |id| {
            (id == 3).then_some([10, 20])
        })
        .unwrap()
    };
    assert_eq!(frame(&s).lights[0].center, [50., 180.]);
    s.apply(
        &LightCommand::SetLightGroup {
            group: "street_lamps".into(),
            percent: 0,
            ticks: 2,
        },
        None,
        [0; 2],
        &scene,
    );
    s.advance(|_| true);
    assert_eq!(frame(&s).lights[0].energy[0], 0.5);
    s.advance(|_| true);
    assert!(frame(&s).lights.is_empty());
}

#[test]
fn keyed_effect_plays_at_marker_scrubs_and_stops_delayed_tracks() {
    let mut doc = lamp_scene();
    doc["lighting"] = json!({"timelines":[{"id":"echo","tracks":[
 {"start":3,"preset":"jade","shape":"ring","keys":[
 {"tick":0,"radius":4,"percent":100},{"tick":10,"radius":24,"percent":0}]},
 {"start":20,"effect":"lightning"}]}]});
    let scene = serde_json::from_value::<Scene>(doc)
        .unwrap()
        .lighting
        .unwrap();
    let mut state = VisualState::default();
    let command = LightCommand::PlayTimeline {
        timeline: "echo".into(),
        channel: "boss".into(),
        follow: false,
        stack: false,
    };
    state.apply(&command, Some(3), [9, 15], &scene);
    let sample = |s: &VisualState| {
        s.frame(&enabled(), &Default::default(), Some(&scene), |_| None)
            .unwrap()
            .lights
    };
    assert!(sample(&state).is_empty());
    for _ in 0..8 {
        state.advance(|_| true)
    }
    let direct = scene.timelines[0].sample(8, [9, 15]);
    let played = sample(&state);
    assert_eq!(played, direct);
    assert_eq!(played[0].center, [9., 15.]);
    assert_eq!(played[0].radius, 14.);
    assert_eq!(played[0].energy[1], 0.5);
    state.apply(
        &LightCommand::StopEffect {
            channel: "boss".into(),
        },
        Some(3),
        [0; 2],
        &scene,
    );
    for _ in 0..12 {
        state.advance(|_| true)
    }
    assert!(sample(&state).is_empty());
}

#[test]
fn invalid_tracks_and_excess_paint_are_rejected() {
    let mut doc = lamp_scene();
    doc["lighting"] = json!({"timelines":[{"id":"bad","tracks":[{"keys":[{"tick":4,"radius":0},{"tick":2,"radius":10}]}]}]});
    assert!(serde_json::from_value::<Scene>(doc.clone()).is_err());
    doc["lighting"] =
        json!({"paint":vec![json!({"position":[0,0],"size":[4,4],"material":"stone"});129]});
    assert!(serde_json::from_value::<Scene>(doc).is_err());
}

#[test]
fn ramp_indices_are_validated_in_project_reader_and_frame() {
    for size in [4usize, 8, 16, 32, 64, 256] {
        let mut project = enabled();
        project.color_mode = ColorMode::Palette;
        project.palette = (0..size).map(|i| Color([i as u8; 3])).collect();
        project.ramps.push(Ramp {
            id: "iris".into(),
            material: Material::Water,
            indices: [0, 1, 2, (size - 1) as u8],
        });
        let text = toml::to_string(&project).unwrap();
        let decoded: LightingSettings = toml::from_str(&text).unwrap();
        let f = VisualState::default()
            .frame(&decoded, &Default::default(), None, |_| None)
            .unwrap();
        assert_eq!(f.ramps, project.ramps);
    }
    for config in [
        "palette=['#ffffff']",
        "ramps=[{id='water',material='water',indices=[0,1,2,4]}]",
    ] {
        assert!(toml::from_str::<LightingSettings>(config).is_err());
    }
}

#[test]
fn storm_uses_local_strike_and_never_exceeds_flash_limit() {
    let scene = SceneLighting {
        weather: Weather::Storm,
        ..Default::default()
    };
    let mut s = VisualState::default();
    let p = LightingPreferences {
        reduce_flashes: true,
        ..Default::default()
    };
    for _ in 0..5 {
        s.apply(
            &LightCommand::PlayEffect {
                effect: Effect::Lightning,
                channel: "spell".into(),
                follow: false,
                stack: true,
            },
            None,
            [4, 4],
            &scene,
        );
    }
    let reduced = s.frame(&enabled(), &p, Some(&scene), |_| None).unwrap();
    assert!(
        reduced
            .lights
            .iter()
            .map(|l| l.glow * l.energy[0])
            .sum::<f32>()
            <= 0.5
    );
    assert_eq!(reduced.shake, [0.; 2]);
    let clear = VisualState::default();
    let mut strikes = 0;
    for age in 0..600 {
        let mut state = VisualState::default();
        state.tick = age;
        let frame = state
            .frame(&enabled(), &Default::default(), Some(&scene), |_| None)
            .unwrap();
        strikes += usize::from(frame.lights.iter().any(|l| l.shape == Shape::Line));
    }
    assert!(strikes > 0 && strikes < 60);
    assert!(clear
        .frame(&enabled(), &p, Some(&scene), |_| None)
        .unwrap()
        .lights
        .is_empty());
}

#[test]
fn interrupted_fades_use_the_resolved_style_and_current_daylight() {
    let settings = LightingSettings {
        style: Style::Original,
        ..enabled()
    };
    let mut state = VisualState::default();
    let scene = SceneLighting {
        day_ticks: 100,
        ..Default::default()
    };
    let sample = |s: &VisualState| {
        s.frame(&settings, &Default::default(), Some(&scene), |_| None)
            .unwrap()
            .ambient
    };
    state.tick = 50;
    let start = sample(&state);
    let fade = |percent| LightCommand::SetAmbientLight {
        color: Color::default(),
        percent,
        ticks: 10,
    };
    state.apply(&fade(0), None, [0; 2], &scene);
    assert_eq!(sample(&state), start);
    state.tick = 55;
    let mid = sample(&state);
    for (v, s) in mid.into_iter().zip(start) {
        assert!((v - s * 0.5).abs() < 0.001);
    }
    state.apply(&fade(100), None, [0; 2], &scene);
    assert_eq!(sample(&state), mid);
    state.tick = 65;
    assert_eq!(sample(&state), [1.; 3]);
}

#[test]
fn lights_cull_by_bounds_and_respect_budget_and_priority() {
    let mut scene = SceneLighting {
        lights: (0..128)
            .map(|i| Light {
                id: format!("lamp_{i}"),
                position: [i * 2, 0],
                radius: 8.,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    scene.lights.push(Light {
        position: [-6, 10],
        id: "priority".into(),
        priority: 200,
        radius: 8.,
        ..Default::default()
    });
    for (quality, count) in [
        (Quality::Low, 8),
        (Quality::Standard, 32),
        (Quality::High, 64),
    ] {
        let p = LightingPreferences {
            quality: Some(quality),
            ..Default::default()
        };
        let frame = VisualState::default()
            .frame(&enabled(), &p, Some(&scene), |_| None)
            .unwrap();
        let visible = frame.visible(glam::Vec2::ZERO, glam::vec2(160., 90.));
        assert_eq!(visible.len(), count);
        assert_eq!(visible[0].center, [-6., 10.]);
        assert!(frame
            .visible(glam::vec2(500., 500.), glam::vec2(800., 700.))
            .is_empty());
    }
}

#[test]
fn visibility_uses_each_shapes_actual_extents() {
    let overlaps = |shape, pos, extent| {
        let lamp = Light {
            shape,
            radius: 5.,
            extent,
            ..Default::default()
        };
        Sample::from_light(&lamp, pos, 1.).intersects(glam::Vec2::ZERO, glam::Vec2::splat(20.))
    };
    assert!(!overlaps(Shape::Point, [-10, 5], [32., 8.]));
    assert!(overlaps(Shape::Ring, [7, -10], [8., 0.]));
    assert!(overlaps(Shape::Line, [-12, 4], [10., -4.]));
    assert!(!overlaps(Shape::Line, [-12, 4], [-10., -4.]));
    assert!(overlaps(Shape::Sun, [500, 300], [0., 0.]));
}

#[test]
fn atmosphere_respects_preferences_and_keeps_legacy_weather_until_conversion() {
    use toki_core::atmosphere::*;
    let mut state = VisualState::default();
    let legacy = SceneLighting {
        weather: Weather::Storm,
        ..Default::default()
    };
    let draw = |s: &VisualState, p: &LightingPreferences| {
        s.frame(&enabled(), p, Some(&legacy), |_| None).unwrap()
    };
    let mut prefs = LightingPreferences::default();
    assert_eq!(draw(&state, &prefs).weather, Weather::Storm);
    state.apply_atmosphere(
        AtmosphereCommand::Set {
            channel: Channel::Fog,
            enabled: Some(false),
            intensity: None,
            fade_ticks: 0,
        },
        Weather::Storm,
    );
    let frame = draw(&state, &prefs);
    assert_eq!(frame.weather, Weather::Clear);
    assert!(frame.atmosphere.rain.is_some() && frame.atmosphere.fog.is_none());
    assert!(!frame.lights.is_empty());
    prefs.reduce_flashes = true;
    prefs.suppressed[Channel::Rain as usize] = true;
    let frame = draw(&state, &prefs);
    assert!(frame.lights.is_empty() && frame.atmosphere.rain.is_none());
    prefs = LightingPreferences {
        effects: Effects::Off,
        ..Default::default()
    };
    assert!(draw(&state, &prefs).atmosphere.is_empty());
    assert!(state
        .frame(&LightingSettings::default(), &prefs, None, |_| None)
        .is_none());
    prefs = LightingPreferences {
        quality: Some(Quality::Off),
        ..Default::default()
    };
    assert!(state
        .frame(&enabled(), &prefs, Some(&legacy), |_| None)
        .is_none());
}

#[test]
fn atmosphere_wind_off_retains_travel_and_does_not_change_density() {
    use toki_core::atmosphere::*;
    let mut state = VisualState::default();
    let mut data = Atmosphere::default();
    data.wind.enabled = true;
    data.rain.enabled = true;
    state.set_atmosphere(data);
    let rain = |s: &VisualState| {
        s.frame(&enabled(), &Default::default(), None, |_| None)
            .unwrap()
            .atmosphere
            .rain
            .unwrap()
    };
    for _ in 0..120 {
        state.advance(|_| true);
    }
    let before = rain(&state);
    assert!(before.travel.abs() > 1.);
    state.apply_atmosphere(
        AtmosphereCommand::Set {
            channel: Channel::Wind,
            enabled: Some(false),
            intensity: None,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    for _ in 0..80 {
        state.advance(|_| true);
    }
    let after = rain(&state);
    assert_eq!(before.travel, after.travel);
    assert_eq!(before.density, after.density);
    assert_eq!(after.speed, 0.);
}
