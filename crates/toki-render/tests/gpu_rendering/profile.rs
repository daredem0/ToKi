//! Optional relative performance check. No machine-dependent thresholds in CI.
use super::*;
use std::time::Instant;
use toki_core::{
    atmosphere::{Atmosphere, AtmosphereCommand, Depth},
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
