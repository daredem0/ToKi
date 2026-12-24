use glam::UVec2;
use toki_core::{atmosphere::*, lighting::*};

fn windy() -> VisualState {
    let mut data = Atmosphere {
        seed: 39,
        ..Default::default()
    };
    data.wind.enabled = true;
    data.embers.enabled = true;
    data.leaves.enabled = true;
    data.embers.sources.push(Region {
        position: [80, 160],
        size: [16, 4],
    });
    let mut state = VisualState::default();
    state.set_atmosphere(data);
    state
}

fn draw(state: &VisualState, prefs: &LightingPreferences) -> AtmosphereFrame {
    let settings = LightingSettings {
        enabled: true,
        ..Default::default()
    };
    state
        .frame_for_world(&settings, prefs, None, UVec2::new(320, 240), |_| None)
        .unwrap()
        .atmosphere
}

#[test]
fn staggered_tracks_are_repeatable_and_independent() {
    let mut a = windy();
    let mut b = windy();
    let mut prefs = LightingPreferences::default();
    for _ in 0..180 {
        a.advance(|_| true);
        b.advance(|_| true);
    }
    let frame = draw(&a, &prefs);
    assert_eq!(frame, draw(&b, &prefs));
    let leaves: Vec<_> = frame
        .particles
        .iter()
        .filter(|p| matches!(p.kind, ParticleKind::Leaf { .. }))
        .copied()
        .collect();
    assert!(leaves.len() > 4 && leaves.len() < frame.particles.len());
    assert!(leaves.iter().any(|a| leaves
        .iter()
        .any(|b| (a.position.y - b.position.y).abs() > 80.)));
    prefs.suppressed[Channel::Embers as usize] = true;
    assert_eq!(draw(&a, &prefs).particles, leaves);
    a.apply_atmosphere(
        AtmosphereCommand::Set {
            channel: Channel::Embers,
            enabled: Some(false),
            intensity: None,
            fade_ticks: 8,
        },
        Weather::Clear,
    );
    for _ in 0..8 {
        a.advance(|_| true);
        b.advance(|_| true);
    }
    assert_eq!(draw(&a, &Default::default()), draw(&b, &prefs));
    prefs.particles = 0;
    assert!(draw(&b, &prefs).is_empty());
}

#[test]
fn visible_bright_heads_have_short_dim_trails_and_effects_keep_priority() {
    let mut state = windy();
    state.apply_atmosphere(
        AtmosphereCommand::Gust {
            strength: 100,
            ticks: 84,
        },
        Weather::Clear,
    );
    let mut saw_trail = false;
    for _ in 0..90 {
        state.advance(|_| true);
        let frame = draw(&state, &Default::default());
        for p in &frame.particles {
            if let ParticleKind::Trail { head } = p.kind {
                saw_trail = true;
                assert_ne!(head.floor(), p.position.floor());
                assert!(head.distance(p.position) < 12.);
                assert!(p.alpha <= 0.34);
                assert!(frame.particles.iter().any(|h| h.position == head
                    && h.depth == p.depth
                    && matches!(h.kind, ParticleKind::Spark { .. })));
            }
        }
    }
    assert!(saw_trail);
    state.apply(
        &LightCommand::PlayEffect {
            effect: Effect::Explosion,
            channel: "spell".into(),
            stack: false,
            follow: false,
        },
        None,
        [100, 100],
        &Default::default(),
    );
    let prefs = LightingPreferences {
        quality: Some(Quality::Low),
        particles: 25,
        ..Default::default()
    };
    let frame = state
        .frame(
            &LightingSettings {
                enabled: true,
                ..Default::default()
            },
            &prefs,
            None,
            |_| None,
        )
        .unwrap();
    assert!(!frame.lights.is_empty());
    assert!(frame.atmosphere.particles.len() + frame.lights.len() <= frame.particles);
}

#[test]
fn three_world_depths_and_source_placement_are_respected() {
    for depth in [Depth::Behind, Depth::Middle, Depth::Front] {
        let mut data = Atmosphere::default();
        data.embers.enabled = true;
        data.embers.depth = depth;
        data.embers.ambient = 0;
        data.embers.sources.push(Region {
            position: [42, 80],
            size: [4, 3],
        });
        let mut state = VisualState::default();
        state.set_atmosphere(data);
        let frame = draw(&state, &Default::default());
        assert!(!frame.particles.is_empty());
        for p in frame.particles {
            assert_eq!(p.depth, depth);
            assert!((38.0..50.0).contains(&p.position.x));
            assert!(p.position.y <= 84.);
        }
    }
}

#[test]
fn inspect_explains_hidden_channels_without_changing_the_simulation() {
    let mut state = windy();
    let mut prefs = LightingPreferences::default();
    let settings = LightingSettings::default();
    let visible = draw(&state, &prefs);
    prefs.suppressed[Channel::Embers as usize] = true;
    prefs.particles = 0;
    let report = state.inspect_atmosphere(&settings, &prefs);
    let status = |ch| report.iter().find(|r| r.channel == ch).unwrap().reason;
    assert_eq!(status(Channel::Embers), Some(HiddenBy::Player));
    assert_eq!(status(Channel::Leaves), Some(HiddenBy::Particles));
    assert_eq!(status(Channel::Rain), Some(HiddenBy::Scene));
    assert_eq!(status(Channel::Wind), None);
    state.apply_atmosphere(
        AtmosphereCommand::Set {
            channel: Channel::Wind,
            enabled: Some(false),
            intensity: None,
            fade_ticks: 0,
        },
        Weather::Clear,
    );
    prefs.effects = Effects::Off;
    let report = state.inspect_atmosphere(&settings, &prefs);
    assert_eq!(report[Channel::Wind as usize].reason, Some(HiddenBy::Rule));
    assert_eq!(
        report[Channel::Leaves as usize].reason,
        Some(HiddenBy::Effects)
    );
    prefs.quality = Some(Quality::Off);
    assert_eq!(
        state.inspect_atmosphere(&settings, &prefs)[Channel::Leaves as usize].reason,
        Some(HiddenBy::Quality)
    );
    assert_eq!(visible, draw(&state, &Default::default()));
}

#[test]
fn glints_require_a_visible_hot_cinder_near_reflective_ground() {
    let mut data = Atmosphere::default();
    data.embers.enabled = true;
    data.embers.sources.push(Region {
        position: [99, 150],
        size: [2, 1],
    });
    data.embers.depth = Depth::Front;
    data.embers.ambient = 0;
    data.embers.cinders = 100;
    data.embers.heat = 100;
    let mut state = VisualState::default();
    state.set_atmosphere(data);
    let paint = |material, top, height| Paint {
        position: [80, top],
        size: [40, height],
        layer: Layer::Terrain,
        material,
    };
    let frame = |paint: Vec<Paint>| {
        let scene = SceneLighting {
            paint,
            ..Default::default()
        };
        state
            .frame(
                &Default::default(),
                &Default::default(),
                Some(&scene),
                |_| None,
            )
            .unwrap()
            .atmosphere
            .particles
    };
    let glint = |p: &&Particle| matches!(p.kind, ParticleKind::Glint { .. });
    assert_eq!(frame(vec![]).iter().filter(glint).count(), 0);
    assert_eq!(
        frame(vec![paint(Material::Water, 202, 8)])
            .iter()
            .filter(glint)
            .count(),
        0
    );
    let wet = paint(Material::Metal, 155, 8);
    let lit = frame(vec![wet.clone()]);
    assert!(lit.iter().any(|p|matches!(p.kind,ParticleKind::Glint{head} if head.y<150. && p.position.y>=155. && p.position.y<163.)));
    assert_eq!(
        frame(vec![wet, paint(Material::Unlit, 0, 151)])
            .iter()
            .filter(glint)
            .count(),
        0
    );
}

#[test]
fn live_player_wind_limit_freezes_travel_and_keeps_flights_in_place() {
    let mut data = Atmosphere {
        seed: 28,
        ..Default::default()
    };
    data.wind.enabled = true;
    data.rain.enabled = true;
    data.embers.enabled = true;
    data.fog.enabled = true;
    data.leaves.enabled = true;
    let mut state = VisualState::default();
    state.set_atmosphere(data);
    let mut prefs = LightingPreferences::default();
    for _ in 0..180 {
        state.advance(|_| true);
    }
    let before = draw(&state, &prefs);
    assert!(before.rain.unwrap().travel.abs() > 1.);
    prefs.suppressed[Channel::Wind as usize] = true;
    state.sync_wind_limit(&prefs);
    let muted = draw(&state, &prefs);
    assert_eq!(muted.rain.unwrap().speed, 0.);
    assert_eq!(muted.rain.unwrap().travel, before.rain.unwrap().travel);
    assert_eq!(muted.particles, before.particles);
    for _ in 0..120 {
        state.advance(|_| true);
    }
    let calm = draw(&state, &prefs);
    assert_eq!(calm.rain, muted.rain);
    assert_eq!(calm.fog, muted.fog);
    assert_ne!(calm.particles, muted.particles);
    prefs.suppressed[Channel::Wind as usize] = false;
    state.sync_wind_limit(&prefs);
    assert_eq!(draw(&state, &prefs), calm);
    state.advance(|_| true);
    assert_ne!(draw(&state, &prefs).rain, calm.rain);
}

#[test]
fn a_stored_wind_limit_starts_calm_instead_of_replaying_prewarmed_weather() {
    let mut state = windy();
    let mut prefs = LightingPreferences::default();
    prefs.suppressed[Channel::Wind as usize] = true;
    let calm = draw(&state, &prefs);
    state.sync_wind_limit(&prefs);
    assert_eq!(draw(&state, &prefs), calm);
}

#[test]
fn rain_tilt_tracks_the_last_two_ticks_of_displacement() {
    let mut data = Atmosphere {
        seed: 28,
        ..Default::default()
    };
    data.wind.enabled = true;
    data.rain.enabled = true;
    let mut state = VisualState::default();
    state.set_atmosphere(data);
    state.apply_atmosphere(
        AtmosphereCommand::Gust {
            strength: 100,
            ticks: 25,
        },
        Weather::Clear,
    );
    let mut travel = [0.; 2];
    for tick in 0..60 {
        state.advance(|_| true);
        let rain = draw(&state, &Default::default()).rain.unwrap();
        if tick > 1 {
            let recent = ((rain.travel - travel[tick % 2]) * 30.) as f32;
            assert!(
                (rain.speed - recent).abs() < 0.001,
                "{} vs {recent}",
                rain.speed
            );
        }
        travel[tick % 2] = rain.travel;
    }
}

#[test]
fn zero_wind_response_keeps_the_embers_own_curl() {
    let mut data = Atmosphere::default();
    data.embers.enabled = true;
    let mut still = VisualState::default();
    still.set_atmosphere(data.clone());
    data.wind.enabled = true;
    data.embers.wind_response = 0;
    let mut unaffected = VisualState::default();
    unaffected.set_atmosphere(data);
    for _ in 0..40 {
        still.advance(|_| true);
        unaffected.advance(|_| true);
    }
    assert!(
        draw(&still, &Default::default()).particles
            == draw(&unaffected, &Default::default()).particles
    );
}

#[test]
fn each_combination_produces_only_the_selected_layers_in_daylight() {
    let settings = LightingSettings::default();
    for mask in 0..32 {
        let on = |channel: Channel| mask & (1 << channel as u8) != 0;
        let mut data = Atmosphere::default();
        for channel in Channel::ALL {
            *data.controls(channel).0 = on(channel);
        }
        let mut visual = VisualState::default();
        visual.set_atmosphere(data);
        for _ in 0..100 {
            visual.advance(|_| true);
        }
        let result = visual.frame(&settings, &Default::default(), None, |_| None);
        assert_eq!(result.is_some(), mask & !1 != 0, "mask {mask:05b}");
        let Some(frame) = result else { continue };
        assert_eq!(frame.ambient, [1.; 3]);
        assert!(frame.lights.is_empty());
        let weather = frame.atmosphere;
        assert_eq!(weather.rain.is_some(), on(Channel::Rain));
        if let Some(rain) = weather.rain {
            assert_eq!(rain.travel != 0., on(Channel::Wind));
        }
        assert_eq!(weather.fog.is_some(), on(Channel::Fog));
        assert_eq!(
            weather
                .particles
                .iter()
                .any(|p| matches!(p.kind, ParticleKind::Leaf { .. })),
            on(Channel::Leaves)
        );
        assert_eq!(
            weather
                .particles
                .iter()
                .any(|p| matches!(p.kind, ParticleKind::Spark { .. })),
            on(Channel::Embers)
        );
    }
}

#[test]
fn lightning_alone_returns_to_direct_rendering_between_flashes() {
    let mut data = Atmosphere::default();
    data.lightning.enabled = true;
    let mut state = VisualState::default();
    state.set_atmosphere(data);
    let frame =
        |state: &VisualState| state.frame(&Default::default(), &Default::default(), None, |_| None);
    assert!(!frame(&state).unwrap().lights.is_empty());
    for _ in 0..150 {
        state.advance(|_| true);
    }
    assert!(frame(&state).is_none());
    for _ in 0..150 {
        state.advance(|_| true);
    }
    assert!(!frame(&state).unwrap().lights.is_empty());
}
