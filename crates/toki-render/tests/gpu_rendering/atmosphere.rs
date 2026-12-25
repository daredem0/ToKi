use super::*;

#[test]
fn atmosphere_rain_and_fog_are_independent_across_the_shader_clock_wrap() {
    use toki_core::{atmosphere::*, lighting::*};
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 128), format).unwrap();
    let projection = Mat4::orthographic_rh(0., 64., 128., 0., -1., 1.);
    let mut draw = |frame: LightingFrame| {
        renderer.set_lighting(Some(frame));
        renderer
            .render_scene_with_projection(&mut target, &SceneData::default(), projection)
            .unwrap();
        read_pixels(&device, &queue, &target)
    };
    let settings = LightingSettings {
        enabled: true,
        ..Default::default()
    };
    let mut data = Atmosphere::default();
    data.rain.enabled = true;
    data.rain.density = 100;
    data.fog.enabled = true;
    data.fog.top = 24;
    data.fog.height = 80;
    let mut state = VisualState::default();
    state.set_atmosphere(data);
    let frame = state
        .frame(&settings, &Default::default(), None, |_| None)
        .unwrap();
    let mut empty = frame.clone();
    empty.atmosphere = Default::default();
    let dry = draw(empty);
    let mut mist = frame.clone();
    mist.atmosphere.rain = None;
    let fog = draw(mist.clone());
    assert_eq!(dry[..64 * 24 * 4], fog[..64 * 24 * 4]);
    assert_ne!(dry, fog);
    mist.tick = 65535;
    let before = draw(mist.clone());
    mist.tick += 1;
    let after = draw(mist);
    assert!(before.iter().zip(after).all(|(&x, y)| x.abs_diff(y) < 6));
    let mut shower = frame.clone();
    shower.atmosphere.fog = None;
    let mut masks = Vec::new();
    for tick in 65524..65548 {
        shower.tick = tick;
        let pixels = draw(shower.clone());
        masks.push(
            rgba_pixels(&pixels)
                .zip(rgba_pixels(&dry))
                .map(|(a, b)| a[2] > b[2])
                .collect::<Vec<_>>(),
        );
    }
    check_rain_distribution(&masks);
    for pair in masks.windows(2) {
        check_rain_motion(&pair[0], &pair[1]);
    }
    let mut gust = shower.clone();
    gust.atmosphere.rain.as_mut().unwrap().travel = -9.5;
    gust.atmosphere.rain.as_mut().unwrap().speed = -80.;
    assert_ne!(draw(gust), draw(shower));
    let mut protected = frame;
    protected.paint.push(Paint {
        position: [0, 0],
        size: [64, 128],
        material: Material::Unlit,
        layer: Layer::Terrain,
    });
    assert_eq!(dry, draw(protected.clone()));
    protected.paint[0].layer = Layer::Sprites;
    assert!(dry == draw(protected), "unlit sprite lettering");
}

#[test]
fn airborne_particles_respect_sprites_unlit_paint_glints_and_palette() {
    use toki_core::{atmosphere::*, lighting::*};
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    let mut scene = build_scene_data(vec![]);
    scene.tilemap = None;
    scene.debug_shapes.clear();
    let mut draw = |frame: LightingFrame| {
        renderer.set_lighting(Some(frame));
        renderer
            .render_scene_with_projection(
                &mut target,
                &scene,
                Mat4::orthographic_rh(0., 64., 64., 0., -1., 1.),
            )
            .unwrap();
        read_pixels(&device, &queue, &target)
    };
    let mut frame = VisualState::default()
        .frame(
            &LightingSettings {
                enabled: true,
                style: Style::Original,
                ..Default::default()
            },
            &Default::default(),
            None,
            |_| None,
        )
        .unwrap();
    let pixel = |pixels: &[u8], x: usize| pixels[(16 * 64 + x) * 4..(16 * 64 + x) * 4 + 3].to_vec();
    let dry = draw(frame.clone());
    let spark = Particle {
        position: Vec2::new(12.4, 16.3),
        alpha: 1.,
        depth: Depth::Behind,
        kind: ParticleKind::Spark {
            heat: 1.,
            cinder: false,
            turn: 0,
        },
    };
    frame.atmosphere.particles.push(spark);
    assert_eq!(draw(frame.clone()), dry);
    frame.atmosphere.particles[0].depth = Depth::Middle;
    let pixels = draw(frame.clone());
    assert_eq!(pixel(&pixels, 12), [255, 184, 73]);
    frame.paint.push(Paint {
        position: [12, 16],
        size: [1, 1],
        material: Material::Unlit,
        layer: Layer::Both,
    });
    assert_eq!(draw(frame.clone()), dry);
    let head = Vec2::new(40.2, 16.1);
    frame.atmosphere.particles.push(Particle {
        position: head,
        depth: Depth::Front,
        kind: ParticleKind::Glint { head },
        ..spark
    });
    assert_eq!(draw(frame.clone()), dry);
    frame.paint.push(Paint {
        position: [35, 13],
        size: [12, 8],
        material: Material::Metal,
        layer: Layer::Terrain,
    });
    let glint = draw(frame.clone());
    assert!(pixel(&glint, 41)[0] > pixel(&dry, 41)[0]);
    let mut hidden = frame.clone();
    hidden.atmosphere.particles.last_mut().unwrap().kind = ParticleKind::Glint {
        head: Vec2::new(40.2, -2.),
    };
    assert!(draw(hidden) == dry, "offscreen cinder");
    frame.paint.push(Paint {
        position: [40, 16],
        size: [1, 1],
        material: Material::Unlit,
        layer: Layer::Terrain,
    });
    assert_eq!(draw(frame.clone()), dry);
    frame.atmosphere.particles.push(Particle {
        position: Vec2::new(30., 16.),
        depth: Depth::Front,
        kind: ParticleKind::Leaf {
            palette: LeafPalette::Autumn,
            turn: 0,
            variant: 0,
        },
        ..spark
    });
    assert_ne!(draw(frame.clone()), dry);
    frame.palette = Style::Woodblock.palette();
    assert!(rgba_pixels(&draw(frame.clone())).all(|p| frame.palette.iter().any(|c| c.0 == p[..3])));
}

fn forest_layers() -> SceneData {
    use toki_core::graphics::{image::DecodedImage, vertex::QuadVertex};
    use toki_render::SceneTilemapBatch;
    let layer = |x: f32, width, u, above_entities| SceneTilemapBatch {
        texture_cache_key: Some("forest".into()),
        texture_path: None,
        texture_image: Some(DecodedImage {
            width: 2,
            height: 1,
            data: vec![255, 0, 0, 255, 0, 255, 0, 255],
        }),
        vertices: QuadVertex::quad([x, 0.], [width, 64.], [u, 0., u, 1.]).to_vec(),
        above_entities,
    };
    let mut sprites = build_scene_data(vec![]).sprites;
    sprites[0].size.x = 48;
    SceneData {
        sprites,
        tilemap_batches: vec![
            layer(0., 24., 0.25, false),
            layer(24., 40., 0.25, false),
            layer(32., 32., 0.75, true),
        ],
        ..Default::default()
    }
}

#[test]
fn forest_frame_matches_the_ground_actor_and_foreground_pixel_for_pixel() {
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    renderer
        .render_scene_with_projection(
            &mut target,
            &forest_layers(),
            Mat4::orthographic_rh(0., 64., 64., 0., -1., 1.),
        )
        .unwrap();

    // Flat colours make the whole frame portable across adapters. The trunk
    // must hide the actor's right edge when ground and trunk share an atlas.
    let pixels = read_pixels(&device, &queue, &target);
    assert_eq!(pixels.len(), 64 * 64 * 4);
    for (index, actual) in rgba_pixels(&pixels).enumerate() {
        let (x, y) = (index % 64, index / 64);
        let expected = match (x, y) {
            (32.., _) => [0, 255, 0, 255],
            (4.., 8..24) => [255, 255, 255, 255],
            _ => [255, 0, 0, 255],
        };
        assert_eq!(*actual, expected, "forest frame at ({x}, {y})");
    }
}

#[test]
fn shared_tile_atlas_preserves_both_sides_of_the_particle_and_sprite_passes() {
    use toki_core::{atmosphere::*, lighting::*};
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    let mut scene = forest_layers();
    let mut frame = VisualState::default()
        .frame(
            &LightingSettings {
                enabled: true,
                style: Style::Original,
                ..Default::default()
            },
            &Default::default(),
            None,
            |_| None,
        )
        .unwrap();
    for (x, depth) in [
        (8., Depth::Behind),
        (16., Depth::Middle),
        (40., Depth::Middle),
        (48., Depth::Front),
    ] {
        frame.atmosphere.particles.push(Particle {
            position: Vec2::new(x, 16.),
            alpha: 1.,
            depth,
            kind: ParticleKind::Spark {
                heat: 1.,
                cinder: false,
                turn: 0,
            },
        });
    }
    renderer.set_lighting(Some(frame));
    for _ in 0..2 {
        renderer
            .render_scene_with_projection(
                &mut target,
                &scene,
                Mat4::orthographic_rh(0., 64., 64., 0., -1., 1.),
            )
            .unwrap();
        let pixels = read_pixels(&device, &queue, &target);
        assert_eq!(&pixels[32..36], &[255, 0, 0, 255], "clearing");
        assert_eq!(&pixels[112..116], &[255, 0, 0, 255], "second ground batch");
        assert_eq!(&pixels[160..164], &[0, 255, 0, 255], "trunk");
        let row = &pixels[16 * 256..];
        assert_eq!(
            &row[32..36],
            &[255, 255, 255, 255],
            "actor covers far spark"
        );
        assert_eq!(
            &row[64..68],
            &[255, 184, 73, 255],
            "middle spark covers actor"
        );
        assert_eq!(
            &row[160..164],
            &[0, 255, 0, 255],
            "trunk covers middle spark"
        );
        assert_eq!(
            &row[192..196],
            &[255, 184, 73, 255],
            "front spark covers trunk"
        );
        scene.tilemap_batches.reverse();
    }
}

#[test]
fn rain_fog_and_particles_stay_on_the_map_during_a_camera_pan() {
    use toki_core::{atmosphere::*, lighting::*};
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 128), format).unwrap();
    let mut data = Atmosphere {
        seed: 28,
        ..Default::default()
    };
    data.wind.enabled = true;
    data.rain.enabled = true;
    data.fog.enabled = true;
    data.leaves.enabled = true;
    data.embers.enabled = true;
    let mut state = VisualState::default();
    state.set_atmosphere(data);
    for _ in 0..353 {
        state.advance(|_| true);
    }
    let frame = state
        .frame_for_world(
            &Default::default(),
            &Default::default(),
            None,
            UVec2::new(100, 128),
            |_| None,
        )
        .unwrap();
    assert!(!frame.atmosphere.particles.is_empty());
    let mut draw = |offset| {
        renderer.set_lighting(Some(frame.clone()));
        let projection = Mat4::orthographic_rh(offset, offset + 64., 128., 0., -1., 1.);
        renderer
            .render_scene_with_projection(&mut target, &SceneData::default(), projection)
            .unwrap();
        read_pixels(&device, &queue, &target)
    };
    let a = draw(0.);
    let b = draw(13.);
    // Leave room at the sides for leaves partially clipped by the camera.
    for y in 0..128 {
        let start = 256 * y + 4 * 4;
        assert_eq!(
            &a[start + 13 * 4..start + 56 * 4],
            &b[start..start + 43 * 4],
            "row {y}"
        );
    }
}

#[test]
fn daylight_fog_does_not_turn_on_emissive_or_reflective_lighting() {
    use toki_core::{
        atmosphere::Atmosphere,
        graphics::{image::DecodedImage, vertex::QuadVertex},
        lighting::*,
    };
    use toki_render::SceneTilemapBatch;
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    let scene = SceneData {
        tilemap_batches: vec![SceneTilemapBatch {
            texture_cache_key: Some("stone".into()),
            texture_path: None,
            texture_image: Some(DecodedImage {
                width: 1,
                height: 1,
                data: vec![120, 120, 120, 255],
            }),
            vertices: QuadVertex::quad([0., 0.], [64., 64.], [0., 0., 1., 1.]).to_vec(),
            above_entities: false,
        }],
        ..Default::default()
    };
    let mut draw = |frame: Option<LightingFrame>| {
        renderer.set_lighting(frame);
        renderer
            .render_scene_with_projection(
                &mut target,
                &scene,
                Mat4::orthographic_rh(0., 64., 64., 0., -1., 1.),
            )
            .unwrap();
        read_pixels(&device, &queue, &target)
    };
    let direct = draw(None);
    let mut state = VisualState::default();
    let mut data = Atmosphere::default();
    data.fog.enabled = true;
    data.fog.top = 32;
    data.fog.height = 32;
    state.set_atmosphere(data);
    let mut lighting = SceneLighting::default();
    for (x, material) in [(0, Material::Emissive), (32, Material::Water)] {
        lighting.paint.push(Paint {
            position: [x, 0],
            size: [32, 64],
            material,
            layer: Layer::Terrain,
        });
    }
    let pixels = draw(state.frame(
        &Default::default(),
        &Default::default(),
        Some(&lighting),
        |_| None,
    ));
    let first = &direct[..4];
    assert_eq!(first, &[120, 120, 120, 255]);
    assert_eq!(&pixels[..4], first);
    assert_eq!(&pixels[160..164], first);
    assert_ne!(&pixels[48 * 256..48 * 256 + 4], first);
}

fn atmosphere_renderer() -> Option<impl FnMut(toki_core::lighting::LightingFrame, f32) -> Vec<u8>> {
    use toki_core::lighting::LightingFrame;
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return None;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    Some(move |frame: LightingFrame, x: f32| {
        renderer.set_lighting(Some(frame));
        renderer
            .render_scene_with_projection(
                &mut target,
                &SceneData::default(),
                Mat4::orthographic_rh(x, x + 64., 64., 0., -1., 1.),
            )
            .unwrap();
        read_pixels(&device, &queue, &target)
    })
}

#[test]
fn fog_follows_daylight_instead_of_glowing_at_night() {
    use toki_core::{
        atmosphere::Atmosphere,
        environment::{DayPart, Daylight},
        lighting::VisualState,
    };
    let Some(mut draw) = atmosphere_renderer() else {
        return;
    };
    let mut render = |time| {
        let mut air = Atmosphere::default();
        air.fog.enabled = true;
        air.fog.density = 100;
        air.fog.height = 64;
        let state = VisualState::from_environment(
            Some(Daylight {
                time,
                fade_ticks: 0,
            }),
            Some(air),
        );
        let frame = state
            .frame(&Default::default(), &Default::default(), None, |_| None)
            .unwrap();
        let pixels = draw(frame, 0.);
        rgba_pixels(&pixels).map(|p| u32::from(p[1])).sum::<u32>()
    };
    let day = render(DayPart::Lunchtime);
    let dawn = render(DayPart::Morning);
    let night = render(DayPart::Night);
    assert!(
        night * 2 < day && night < dawn && dawn * 5 < day * 4,
        "{night} {dawn} {day}"
    );
}

#[test]
fn lightning_branches_stay_inside_the_moving_cloud_bank() {
    use toki_core::{atmosphere::*, lighting::*};
    let Some(mut draw) = atmosphere_renderer() else {
        return;
    };
    let mut air = Atmosphere::default();
    air.clouds.enabled = true;
    air.clouds.cover = 65;
    air.clouds.sky = Some(Region {
        position: [8, 12],
        size: [48, 36],
    });
    let state = VisualState::from_environment(None, Some(air));
    let mut frame = state
        .frame(&Default::default(), &Default::default(), None, |_| None)
        .unwrap();
    let clear = draw(frame.clone(), 0.);
    frame.atmosphere.flash = Some(Flash {
        world_x: 32.,
        energy: 1.,
        fork: None,
    });
    let sheet = draw(frame.clone(), 0.);
    frame.atmosphere.flash.as_mut().unwrap().fork = Some(42);
    let fork = draw(frame.clone(), 0.);
    let moved = draw(frame.clone(), 8.);
    let mut branches = 0;
    for (i, pixel) in rgba_pixels(&fork).enumerate() {
        let (x, y) = (i % 64, i / 64);
        let offset = i * 4;
        if !(8..56).contains(&x) || !(12..48).contains(&y) {
            assert_eq!(pixel, &clear[offset..offset + 4]);
        } else {
            assert_eq!(pixel, &moved[offset - 32..offset - 28]);
            if pixel[2] > sheet[offset + 2] {
                assert!(sheet[offset + 2] > clear[offset + 2]);
                branches += 1;
            }
        }
    }
    assert!(branches > 4, "fork must reveal a channel inside lit clouds");
    frame.effects = 0.;
    frame.atmosphere.flash = None;
    let disabled = draw(frame.clone(), 0.);
    frame.atmosphere.flash = Some(Flash {
        world_x: 32.,
        energy: 1.,
        fork: Some(42),
    });
    assert!(disabled == draw(frame, 0.));
}

#[test]
fn cloud_bank_is_world_anchored_and_respects_the_sky_and_unlit_regions() {
    use toki_core::{atmosphere::*, lighting::*};
    let Some(mut draw) = atmosphere_renderer() else {
        return;
    };
    let mut settings = Atmosphere::default();
    settings.clouds.enabled = true;
    settings.clouds.cover = 90;
    settings.clouds.sky = Some(Region {
        position: [0, 0],
        size: [88, 32],
    });
    let v = VisualState::from_environment(None, Some(settings));
    let frame = v
        .frame(&Default::default(), &Default::default(), None, |_| None)
        .unwrap();
    let visible = draw(frame.clone(), 0.);
    let moved = draw(frame.clone(), 8.);
    let mut clear = frame.clone();
    clear.atmosphere.clouds = None;
    let dry = draw(clear, 0.);
    assert!(dry != visible, "a sky bank must be visible");
    assert_eq!(&dry[64 * 32 * 4..], &visible[64 * 32 * 4..]);
    for y in 0..32 {
        let start = 64 * y * 4;
        assert_eq!(
            &visible[start + 32..start + 256],
            &moved[start..start + 224]
        );
    }
    let mut protected = frame;
    protected.paint.push(Paint {
        position: [0, 0],
        size: [64, 64],
        material: Material::Unlit,
        layer: Layer::Both,
    });
    assert_eq!(dry, draw(protected, 0.));
}

#[test]
fn cloud_bank_keeps_a_dark_sky_and_has_distinct_folds() {
    use toki_core::{atmosphere::*, lighting::*};
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    let mut settings = Atmosphere {
        seed: 114,
        ..Default::default()
    };
    settings.clouds.enabled = true;
    settings.clouds.cover = 70;
    settings.clouds.sky = Some(Region {
        position: [0, 0],
        size: [320, 64],
    });
    let v = VisualState::from_environment(None, Some(settings));
    renderer.set_lighting(v.frame(&Default::default(), &Default::default(), None, |_| None));
    renderer
        .render_scene_with_projection(
            &mut target,
            &SceneData::default(),
            Mat4::orthographic_rh(0., 320., 64., 0., -1., 1.),
        )
        .unwrap();
    let pixels = read_pixels(&device, &queue, &target);
    let blue = rgba_pixels(&pixels)
        .map(|p| p[2])
        .collect::<std::collections::BTreeSet<_>>();
    let peak = *blue.last().unwrap();
    assert!(peak < 112, "dark sky overexposed at {peak}");
    assert!(blue.len() >= 8, "expected distinct tonal bands");
}
