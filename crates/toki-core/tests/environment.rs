use serde_json::json;
use toki_core::{atmosphere::*, lighting::*};

#[test]
fn legacy_cycle_and_lightning_remain_exact() {
    let mut v = VisualState::default();
    let scene = SceneLighting {
        day_ticks: 100,
        weather: Weather::Storm,
        ..Default::default()
    };
    let light = LightingSettings {
        enabled: true,
        style: Style::Original,
        ..Default::default()
    };
    for tick in 0..=300 {
        let f = v
            .frame(&light, &Default::default(), Some(&scene), |_| None)
            .unwrap();
        let phase = (tick % 100) as f32 / 100. * std::f32::consts::TAU;
        assert_eq!(f.ambient, [0.62 + 0.38 * phase.cos(); 3]);
        assert_eq!(!f.lights.is_empty(), tick % 300 < 9);
        v.advance(|_| true);
    }
}

#[test]
fn six_legacy_flags_become_stable_channel_names() {
    let p: LightingPreferences =
        serde_json::from_value(json!({"suppressed":[true,false,false,false,true,true]})).unwrap();
    assert!(p.suppressed[Channel::Embers as usize]);
    let saved = serde_json::to_value(p).unwrap();
    assert_eq!(saved["suppressed"], json!(["wind", "embers", "lightning"]));
    assert_eq!(
        serde_json::from_value::<LightingPreferences>(saved).unwrap(),
        p
    );
}

use toki_core::environment::{daylight_at, DayPart::*, Daylight};
use AtmosphereCommand::*;

fn view(state: &VisualState) -> LightingFrame {
    state
        .frame(&Default::default(), &Default::default(), None, |_| None)
        .unwrap()
}

#[test]
fn daylight_has_distinct_exposure_even_without_weather() {
    let luminance = |part: toki_core::environment::DayPart| {
        let [r, g, b] = daylight_at(part.minute());
        r * 0.2126 + g * 0.7152 + b * 0.0722
    };
    assert_eq!(daylight_at(Lunchtime.minute()), [1.; 3]);
    assert!((0.3..0.55).contains(&luminance(Morning)));
    assert!(luminance(Afternoon) > luminance(Morning));
    assert!((0.02..0.04).contains(&luminance(Night)));
    let [red, green, blue] = daylight_at(Night.minute());
    assert!(blue > green && green > red);
}

#[test]
fn daylight_needs_no_lamps_and_handles_midnight() {
    let light = Daylight {
        time: Night,
        fade_ticks: 4,
    };
    let mut v = VisualState::from_environment(Some(light), None);
    let frame = view(&v);
    assert!(!frame.surface_lighting && frame.lights.is_empty());
    assert_eq!(frame.ambient, daylight_at(22 * 60));
    assert_ne!(frame.ambient, daylight_at(8 * 60));
    assert_eq!(daylight_at(0), daylight_at(1440));
    assert!((daylight_at(1439)[0] - daylight_at(0)[0]).abs() < 0.01);
    v.apply_atmosphere(
        SetTime {
            time: Lunchtime,
            fade_ticks: None,
        },
        Weather::Clear,
    );
    for _ in 0..2 {
        v.advance(|_| true);
    }
    let half = view(&v).ambient;
    assert!(half[0] > frame.ambient[0] && half[0] < 1.);
    v.apply_atmosphere(ResetTime { fade_ticks: None }, Weather::Clear);
    assert_eq!(view(&v).ambient, half);
    for _ in 0..4 {
        v.advance(|_| true);
    }
    assert_eq!(view(&v).ambient, frame.ambient);
}

#[test]
fn time_commands_preserve_weather_and_master_preserves_individual_levels() {
    let mut a = Atmosphere::default();
    a.wind.enabled = true;
    a.rain.enabled = true;
    let mut v = VisualState::from_environment(None, Some(a));
    let mut baseline = v.clone();
    for _ in 0..80 {
        v.apply_atmosphere(
            SetTime {
                time: Afternoon,
                fade_ticks: Some(60),
            },
            Weather::Clear,
        );
        v.advance(|_| true);
        baseline.advance(|_| true);
    }
    assert_eq!(view(&v).atmosphere, view(&baseline).atmosphere);
    let ambient = view(&v).ambient;
    assert_eq!(ambient, daylight_at(16 * 60));
    v.apply_atmosphere(
        SetWeather {
            enabled: false,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    assert!(view(&v).atmosphere.is_empty());
    assert_eq!(view(&v).ambient, ambient);
    v.apply_atmosphere(
        SetWeather {
            enabled: true,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    assert_eq!(view(&v).atmosphere, view(&baseline).atmosphere);
}

fn storm_scene() -> VisualState {
    let mut a = Atmosphere {
        seed: 42,
        storm: Some(Storm {
            enabled: true,
            sounds: vec!["distant".into()],
            ..Default::default()
        }),
        ..Default::default()
    };
    a.lightning.enabled = true;
    a.wind.enabled = true;
    a.clouds.enabled = true;
    VisualState::from_environment(None, Some(a))
}

#[test]
fn thunder_lights_the_landscape_but_only_draws_forks_in_an_authored_sky() {
    let mut sky = Atmosphere {
        seed: 28,
        storm: Some(Storm {
            enabled: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    sky.lightning.enabled = true;
    sky.clouds.enabled = true;
    sky.clouds.sky = Some(Region {
        position: [500, 60],
        size: [120, 45],
    });
    let mut state = VisualState::from_environment(None, Some(sky));
    let mut forks = 0;
    for _ in 0..12 {
        state.apply_atmosphere(TriggerStrike, Weather::Clear);
        state.advance(|_| true);
        let frame = view(&state);
        let flash = frame.atmosphere.flash.unwrap();
        assert!((500.0..620.0).contains(&flash.world_x));
        forks += usize::from(flash.fork.is_some());
        let mut prefs = LightingPreferences::default();
        prefs.suppressed[Channel::Clouds as usize] = true;
        let ground = state
            .frame(&Default::default(), &prefs, None, |_| None)
            .unwrap();
        assert!(ground.atmosphere.flash.unwrap().fork.is_none());
        for sample in [frame, ground] {
            assert_eq!(sample.lights.len(), 1);
            assert_eq!(sample.lights[0].shape, Shape::Sun);
            assert_eq!(sample.lights[0].glow, 0.);
        }
    }
    assert!(forks > 0 && forks < 12);
}

#[test]
fn storms_are_seeded_and_reads_never_schedule_audio() {
    let mut v = storm_scene();
    let mut control = v.clone();
    let mut events = vec![];
    for tick in 1..=5500 {
        v.advance(|_| true);
        control.advance(|_| true);
        let audio = v.take_thunder();
        assert_eq!(audio, control.take_thunder());
        if !audio.is_empty() {
            events.push(tick);
            assert!(
                matches!(&audio[..],[ThunderEvent::Rumble{sound_id,..}] if sound_id=="distant")
            );
        }
        let a = view(&v);
        assert_eq!(a, view(&v));
        assert_eq!(a, view(&control));
        assert!(v.take_thunder().is_empty());
        if tick < 270 {
            assert!(a.lights.is_empty());
        }
    }
    assert!((270..=450).contains(&events[0]));
    assert!(events.len() >= 3);
    for pair in events.windows(2) {
        assert!((783..=1803).contains(&(pair[1] - pair[0])));
    }
}

#[test]
fn reduced_flashes_preserve_rumble_and_thunder_off_cancels_it() {
    let mut v = storm_scene();
    v.apply_atmosphere(TriggerStrike, Weather::Clear);
    assert!(matches!(
        v.take_thunder().as_slice(),
        [ThunderEvent::Rumble { .. }]
    ));
    v.advance(|_| true);
    assert!(!view(&v).lights.is_empty());
    let prefs = LightingPreferences {
        reduce_flashes: true,
        ..Default::default()
    };
    assert!(v
        .frame(&Default::default(), &prefs, None, |_| None)
        .unwrap()
        .lights
        .is_empty());
    v.apply_atmosphere(
        Set {
            channel: Channel::Thunder,
            enabled: Some(false),
            intensity: None,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    assert_eq!(v.take_thunder(), vec![ThunderEvent::Cancel]);
    assert!(view(&v).lights.is_empty());
}

#[test]
fn cloud_motion_ignores_sudden_gusts_and_wind_samples_preserve_speed_variation() {
    let mut a = storm_scene();
    let mut b = a.clone();
    b.apply_atmosphere(
        Gust {
            ticks: 120,
            strength: 88,
        },
        Weather::Clear,
    );
    let initial = view(&a).atmosphere.clouds.unwrap();
    for _ in 0..180 {
        a.advance(|_| true);
        b.advance(|_| true);
        assert_eq!(view(&a).atmosphere.clouds, view(&b).atmosphere.clouds);
    }
    assert_ne!(view(&a).atmosphere.clouds.unwrap().travel, initial.travel);
    let history = a.wind_history();
    assert!(history.windows(2).any(|p| p[0] != p[1]));
    assert_ne!(a.wind_history(), b.wind_history());
}

#[test]
fn thunder_rule_alone_is_visible_and_inspect_reports_missing_rumble() {
    let mut v = VisualState::default();
    v.apply_atmosphere(
        Set {
            channel: Channel::Thunder,
            enabled: Some(true),
            intensity: None,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    v.apply_atmosphere(TriggerStrike, Weather::Clear);
    v.advance(|_| true);
    assert!(!view(&v).lights.is_empty());
    let report = v.inspect_atmosphere(&Default::default(), &Default::default());
    assert_eq!(
        report[Channel::Rumble as usize].reason,
        Some(HiddenBy::NoSound)
    );
    assert!(v.take_thunder().is_empty());
}

#[test]
fn explicit_daylight_replaces_legacy_cycle_and_direct_override_can_be_retargeted() {
    let scene = SceneLighting {
        day_ticks: 10,
        ..Default::default()
    };
    let light = LightingSettings {
        enabled: true,
        style: Style::Original,
        ..Default::default()
    };
    let mut v = VisualState::from_environment(
        Some(Daylight {
            time: Lunchtime,
            fade_ticks: 5,
        }),
        None,
    );
    let read = |v: &VisualState| {
        v.frame(
            &light,
            &LightingPreferences {
                effects: Effects::Off,
                ..Default::default()
            },
            Some(&scene),
            |_| None,
        )
        .unwrap()
        .ambient
    };
    for _ in 0..15 {
        v.advance(|_| true);
        assert_eq!(read(&v), [1.; 3]);
    }
    v.apply(
        &LightCommand::SetAmbientLight {
            color: Color([255; 3]),
            percent: 30,
            ticks: 0,
        },
        None,
        [0; 2],
        &scene,
    );
    let direct = read(&v);
    assert_eq!(direct, [0.3; 3]);
    v.apply_environment(
        SetTime {
            time: Night,
            fade_ticks: None,
        },
        &scene,
    );
    assert_eq!(read(&v), direct);
    for _ in 0..5 {
        v.advance(|_| true);
    }
    assert_eq!(read(&v), daylight_at(1320));
}

#[test]
fn explicit_lightning_off_survives_starting_an_unauthored_storm() {
    let mut v = VisualState::default();
    for (channel, enabled) in [(Channel::Lightning, false), (Channel::Thunder, true)] {
        v.apply_atmosphere(
            Set {
                channel,
                enabled: Some(enabled),
                intensity: None,
                fade_ticks: 0,
            },
            Weather::Clear,
        );
    }
    v.apply_atmosphere(TriggerStrike, Weather::Clear);
    v.advance(|_| true);
    assert!(v
        .frame(&Default::default(), &Default::default(), None, |_| None)
        .is_none());
}

#[test]
fn resetting_a_rule_only_storm_restores_the_legacy_scheduler() {
    let mut data = Atmosphere::default();
    data.lightning.enabled = true;
    let mut v = VisualState::from_environment(None, Some(data));
    let old = view(&v);
    v.apply_atmosphere(
        Set {
            channel: Channel::Thunder,
            enabled: Some(true),
            intensity: None,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    v.apply_atmosphere(
        Reset {
            channel: Channel::Thunder,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    assert_eq!(view(&v), old);
}

#[test]
fn zero_frequency_allows_a_cued_strike_and_turning_off_cancels_the_sound() {
    let mut v = storm_scene();
    let set = |enabled| Set {
        channel: Channel::Thunder,
        enabled: Some(enabled),
        intensity: Some(0),
        fade_ticks: 0,
    };
    v.apply_atmosphere(set(true), Weather::Clear);
    v.take_thunder();
    for _ in 0..3600 {
        v.advance(|_| true);
        assert!(v.take_thunder().is_empty());
    }
    v.apply_atmosphere(TriggerStrike, Weather::Clear);
    v.advance(|_| true);
    assert!(matches!(
        v.take_thunder().as_slice(),
        [ThunderEvent::Rumble { .. }]
    ));
    assert!(view(&v).atmosphere.flash.is_some());
    v.apply_atmosphere(set(false), Weather::Clear);
    assert_eq!(v.take_thunder(), vec![ThunderEvent::Cancel]);
    assert!(view(&v).atmosphere.flash.is_none());
}

#[test]
fn wind_speed_scales_the_same_fronts_over_a_minute() {
    fn sample(strength: u8) -> Vec<f32> {
        let mut a = Atmosphere::default();
        a.wind.enabled = true;
        a.wind.strength = strength;
        a.rain.enabled = true;
        let mut state = VisualState::from_environment(None, Some(a));
        (0..3600)
            .map(|_| {
                state.advance(|_| true);
                view(&state).atmosphere.rain.unwrap().speed
            })
            .collect()
    }
    let calm = sample(0);
    let half = sample(50);
    let full = sample(100);
    assert!(calm.iter().all(|v| *v == 0.));
    assert!(full.windows(2).any(|p| p[0] != p[1]));
    assert!(half
        .iter()
        .zip(full)
        .all(|(a, b)| (a * 2. - b).abs() < 0.001));
}
