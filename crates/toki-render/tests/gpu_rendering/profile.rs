//! Optional relative performance check. No machine-dependent thresholds in CI.
use super::*;
use std::time::Instant;
use toki_core::{
    atmosphere::{Atmosphere, AtmosphereCommand, Depth, Region, Storm},
    graphics::{image::DecodedImage, vertex::QuadVertex},
    lighting::*,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    Direct,
    LegacyRain,
    Weather,
    Spells,
}

fn fixture() -> SceneData {
    let mut scene = build_scene_data(vec![]);
    scene.tilemap = None;
    scene.debug_shapes.clear();
    scene.tilemap_batches.push(toki_render::SceneTilemapBatch {
        texture_cache_key: Some("ground".into()),
        texture_path: None,
        texture_image: Some(DecodedImage {
            width: 1,
            height: 1,
            data: vec![31, 41, 61, 255],
        }),
        vertices: QuadVertex::quad([0., 0.], [320., 240.], [0., 0., 1., 1.]).to_vec(),
        above_entities: false,
    });
    scene
}

fn start(case: Case) -> VisualState {
    let mut state = VisualState::default();
    if matches!(case, Case::Weather | Case::Spells) {
        let mut settings = Atmosphere {
            seed: 28,
            ..Default::default()
        };
        settings.rain.enabled = true;
        settings.rain.density = 100;
        settings.fog.enabled = true;
        settings.wind.enabled = true;
        settings.embers.enabled = true;
        settings.leaves.enabled = true;
        settings.embers.amount = 100;
        settings.leaves.amount = 100;
        if case == Case::Spells {
            settings.clouds.enabled = true;
            settings.clouds.sky = Some(Region {
                position: [0; 2],
                size: [320, 64],
            });
            settings.storm = Some(Storm {
                enabled: true,
                ..Default::default()
            });
            settings.lightning.enabled = true;
        }
        state.set_atmosphere(settings);
        state.apply_atmosphere(
            AtmosphereCommand::Gust {
                strength: 65,
                ticks: 84,
            },
            Weather::Clear,
        );
    }
    state
}

fn spells(state: &mut VisualState, room: &SceneLighting) {
    for (i, effect) in [Effect::Explosion, Effect::Bell, Effect::Sparkle]
        .into_iter()
        .enumerate()
    {
        let cmd = LightCommand::PlayEffect {
            effect,
            channel: format!("spell{i}"),
            stack: false,
            follow: false,
        };
        state.apply(&cmd, None, [80 + i as i32 * 80, 120], room);
    }
}

fn depth_draws(frame: &LightingFrame) -> usize {
    [Depth::Behind, Depth::Middle, Depth::Front]
        .into_iter()
        .filter(|depth| frame.atmosphere.particles.iter().any(|p| p.depth == *depth))
        .count()
}

#[test]
#[ignore = "manual 320x240 renderer profile, run on an idle adapter with --ignored --nocapture"]
fn profile_atmosphere() {
    let (device, queue) = create_device_and_queue().expect("profile requires an adapter");
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (320, 240), format).unwrap();
    let projection = Mat4::orthographic_rh(0., 320., 240., 0., -1., 1.);
    let scene = fixture();
    for quality in [Quality::Low, Quality::Standard, Quality::High] {
        for case in [Case::Direct, Case::LegacyRain, Case::Weather, Case::Spells] {
            let settings = LightingSettings {
                enabled: case != Case::Direct,
                quality,
                ..Default::default()
            };
            let room = SceneLighting {
                weather: if case == Case::LegacyRain {
                    Weather::Rain
                } else {
                    Weather::Clear
                },
                ..Default::default()
            };
            let mut state = start(case);
            let mut times = Vec::new();
            let mut max_instances = 0;
            let mut max_draws = 2; // The fixture draws one terrain batch and one sprite.
            for tick in 0..132 {
                let start = Instant::now();
                state.advance(|_| true);
                if case == Case::Spells && tick % 12 == 0 {
                    spells(&mut state, &room);
                }
                if case == Case::Spells && tick % 60 == 0 {
                    state.apply_atmosphere(AtmosphereCommand::TriggerStrike, Weather::Clear);
                }
                let frame = state.frame(&settings, &Default::default(), Some(&room), |_| None);
                if let Some(f) = &frame {
                    max_instances = max_instances.max(f.atmosphere.particles.len());
                    max_draws = max_draws.max(3 + depth_draws(f)); // One composition pass.
                    assert!(f.atmosphere.particles.len() + f.lights.len() <= f.particles);
                }
                renderer.set_lighting(frame);
                renderer
                    .render_scene_with_projection(&mut target, &scene, projection)
                    .unwrap();
                device.poll(wgpu::PollType::Wait).unwrap();
                if tick >= 12 {
                    times.push(start.elapsed().as_micros());
                }
            }
            times.sort_unstable();
            println!("{quality:?} {case:?}  median {}us  p95 {}us  max draws {max_draws}  max instances {max_instances}",times[60],times[113]);
        }
    }
}

#[test]
fn cloud_shadow_dims_the_ambient_but_leaves_the_lamp_energy_alone() {
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    let mut world = fixture();
    world.sprites.clear();
    let mut data = Atmosphere::default();
    data.clouds.enabled = true;
    data.clouds.cover = 100;
    data.clouds.shadow = 65;
    let state = VisualState::from_environment(None, Some(data));
    let room = SceneLighting {
        lights: vec![Light {
            position: [32, 32],
            radius: 48.,
            intensity: 1.,
            ..Default::default()
        }],
        ..Default::default()
    };
    let light = LightingSettings {
        enabled: true,
        style: Style::Original,
        ..Default::default()
    };
    let mut frame = state
        .frame(&light, &Default::default(), Some(&room), |_| None)
        .unwrap();
    let mut draw = |frame: &LightingFrame| {
        renderer.set_lighting(Some(frame.clone()));
        renderer
            .render_scene_with_projection(
                &mut target,
                &world,
                Mat4::orthographic_rh(0., 64., 64., 0., -1., 1.),
            )
            .unwrap();
        let pixels = read_pixels(&device, &queue, &target);
        let red = f32::from(pixels[(32 * 64 + 32) * 4]) / 255.;
        ((red + 0.055) / 1.055).powf(2.4)
    };
    let lit = draw(&frame);
    let lamp = std::mem::take(&mut frame.lights);
    let shaded = draw(&frame);
    frame.atmosphere.clouds = None;
    let clear = draw(&frame);
    frame.lights = lamp;
    let bright = draw(&frame);
    assert!(shaded < clear && lit > shaded);
    assert!(((lit - shaded) - (bright - clear)).abs() < 0.002);
}
