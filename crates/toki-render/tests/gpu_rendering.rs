use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use glam::{IVec2, Mat4, UVec2, Vec2};
use toki_core::assets::atlas::{AtlasMeta, TileInfo, TileProperties};
use toki_core::assets::tilemap::{TileLayer, TileMap};
use toki_core::sprite::SpriteFrame;
use toki_render::{
    DebugShape, DebugShapeType, OffscreenTarget, RenderTarget, SceneData, SceneRenderer,
    SpriteInstance,
};

fn create_device_and_queue() -> Option<(wgpu::Device, wgpu::Queue)> {
    for backends in [
        wgpu::Backends::PRIMARY,
        wgpu::Backends::VULKAN,
        wgpu::Backends::GL,
    ] {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends,
            flags: wgpu::InstanceFlags::default(),
            ..Default::default()
        });

        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: None,
                // Allow hardware on machines without a software adapter for `just visual`.
                force_fallback_adapter: std::env::var_os("TOKI_REQUIRE_GPU").is_none(),
            }))
        else {
            continue;
        };

        let Ok((device, queue)) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::default(),
                label: Some("toki-render-test-device"),
            }))
        else {
            continue;
        };

        return Some((device, queue));
    }

    None
}

fn write_test_png(path: &Path, rgba: [u8; 4]) {
    let image = image::RgbaImage::from_pixel(1, 1, image::Rgba(rgba));
    image
        .save(path)
        .expect("test png should be written successfully");
}

fn make_unique_temp_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time before unix epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("toki_render_tests_{nanos}"));
    std::fs::create_dir_all(&dir).expect("temp dir should be created");
    dir
}

fn build_scene_data(visible_chunks: Vec<(u32, u32)>) -> SceneData {
    let mut atlas_tiles = HashMap::new();
    atlas_tiles.insert(
        "floor".to_string(),
        TileInfo {
            position: UVec2::new(0, 0),
            properties: TileProperties {
                solid: false,
                trigger: false,
            },
        },
    );

    let tilemap = TileMap {
        size: UVec2::new(2, 2),
        tile_size: UVec2::new(16, 16),
        tileset: PathBuf::from("terrain.json"),
        layers: vec![TileLayer::new(
            "ground",
            vec![
                "floor".to_string(),
                "floor".to_string(),
                "floor".to_string(),
                "floor".to_string(),
            ],
        )],
    };
    let atlas = AtlasMeta {
        image: PathBuf::from("terrain.png"),
        tile_size: UVec2::new(16, 16),
        color_mode: toki_core::assets::atlas::ColorMode::TrueColor,
        palette: None,
        palette_size: None,
        tiles: atlas_tiles,
        auto_tile_groups: HashMap::new(),
        animated_tiles: HashMap::new(),
        imported_auto_tiles: Vec::new(),
    };

    SceneData {
        tilemap: Some(tilemap),
        atlas: Some(atlas),
        texture_size: UVec2::new(16, 16),
        visible_chunks,
        tilemap_batches: Vec::new(),
        tile_animation_clock: None,
        sprites: vec![SpriteInstance {
            frame: SpriteFrame {
                u0: 0.0,
                v0: 0.0,
                u1: 1.0,
                v1: 1.0,
            },
            position: IVec2::new(4, 8),
            size: UVec2::new(16, 16),
            texture_path: None,
            texture_image: None,
            texture_cache_key: None,
            flip_x: false,
        }],
        underlay_shapes: vec![],
        debug_shapes: vec![
            DebugShape {
                shape_type: DebugShapeType::Rectangle,
                position: Vec2::new(1.0, 2.0),
                size: Vec2::new(3.0, 4.0),
                color: [1.0, 0.0, 0.0, 1.0],
            },
            DebugShape {
                shape_type: DebugShapeType::Circle,
                position: Vec2::new(3.0, 3.0),
                size: Vec2::new(2.0, 2.0),
                color: [0.0, 1.0, 0.0, 1.0],
            },
            DebugShape {
                shape_type: DebugShapeType::Line {
                    end: Vec2::new(8.0, 8.0),
                    thickness: 1.0,
                },
                position: Vec2::new(1.0, 1.0),
                size: Vec2::new(0.0, 0.0),
                color: [0.0, 0.0, 1.0, 1.0],
            },
        ],
        overlay_shapes: vec![],
    }
}

fn build_textured_sprite_scene(texture_path: PathBuf) -> SceneData {
    SceneData {
        sprites: vec![SpriteInstance {
            frame: SpriteFrame {
                u0: 0.0,
                v0: 0.0,
                u1: 1.0,
                v1: 1.0,
            },
            position: IVec2::new(4, 8),
            size: UVec2::new(16, 16),
            texture_path: Some(texture_path),
            texture_image: None,
            texture_cache_key: None,
            flip_x: false,
        }],
        ..SceneData::default()
    }
}

#[test]
fn offscreen_target_lifecycle_and_resize_works() {
    let Some((device, _queue)) = create_device_and_queue() else {
        eprintln!("Skipping GPU-backed test: no compatible adapter/device available");
        return;
    };
    let mut target = OffscreenTarget::new(&device, (64, 48), wgpu::TextureFormat::Bgra8UnormSrgb)
        .expect("offscreen target should be created");

    assert_eq!(target.size(), (64, 48));
    assert_eq!(target.format(), wgpu::TextureFormat::Bgra8UnormSrgb);

    target.begin_frame().expect("begin_frame should succeed");
    let _ = target
        .get_render_view()
        .expect("render view should be available");
    target.end_frame().expect("end_frame should succeed");

    target
        .resize(&device, (64, 48))
        .expect("resize with unchanged size should be a no-op");
    target
        .resize(&device, (128, 96))
        .expect("resize with new size should recreate target");
    assert_eq!(target.size(), (128, 96));
    let _ = target.texture();
}

#[test]
fn scene_renderer_renders_with_and_without_chunking() {
    let Some((device, queue)) = create_device_and_queue() else {
        eprintln!("Skipping GPU-backed test: no compatible adapter/device available");
        return;
    };
    let mut renderer = SceneRenderer::new(
        device.clone(),
        queue.clone(),
        wgpu::TextureFormat::Bgra8UnormSrgb,
        None,
        None,
    )
    .expect("scene renderer should be created");
    let mut target = OffscreenTarget::new(&device, (160, 144), wgpu::TextureFormat::Bgra8UnormSrgb)
        .expect("offscreen target should be created");

    let full_scene = build_scene_data(Vec::new());
    renderer
        .render_scene(&mut target, &full_scene)
        .expect("full-scene render should succeed");

    let chunked_scene = build_scene_data(vec![(0, 0)]);
    renderer
        .render_scene_with_projection(&mut target, &chunked_scene, Mat4::IDENTITY)
        .expect("chunked-scene render with custom projection should succeed");

    // Also exercise empty scene defaults path.
    renderer
        .render_scene(&mut target, &SceneData::default())
        .expect("rendering default scene should succeed");
}

#[test]
fn scene_renderer_texture_reload_paths_are_supported() {
    let Some((device, queue)) = create_device_and_queue() else {
        eprintln!("Skipping GPU-backed test: no compatible adapter/device available");
        return;
    };
    let tmp = make_unique_temp_dir();
    let terrain_png = tmp.join("terrain.png");
    let creatures_png = tmp.join("creatures.png");
    write_test_png(&terrain_png, [255, 255, 255, 255]);
    write_test_png(&creatures_png, [255, 0, 255, 255]);

    let mut renderer = SceneRenderer::new(
        device,
        queue,
        wgpu::TextureFormat::Bgra8UnormSrgb,
        Some(terrain_png.clone()),
        Some(creatures_png.clone()),
    )
    .expect("scene renderer should be created with explicit textures");

    renderer
        .load_tilemap_texture(terrain_png.clone())
        .expect("tilemap texture reload should succeed");
    renderer
        .load_sprite_texture(creatures_png.clone())
        .expect("sprite texture reload should succeed");
    // Cached same-texture path should return quickly and still succeed.
    renderer
        .load_sprite_texture(creatures_png)
        .expect("sprite texture cache fast path should succeed");

    std::fs::remove_dir_all(tmp).expect("temp dir cleanup should succeed");
}

#[test]
fn scene_renderer_evicts_textured_sprite_pipelines_after_streaming_many_unique_textures() {
    let Some((device, queue)) = create_device_and_queue() else {
        eprintln!("Skipping GPU-backed test: no compatible adapter/device available");
        return;
    };
    let tmp = make_unique_temp_dir();
    let terrain_png = tmp.join("terrain.png");
    let creatures_png = tmp.join("creatures.png");
    write_test_png(&terrain_png, [255, 255, 255, 255]);
    write_test_png(&creatures_png, [255, 0, 255, 255]);

    let mut renderer = SceneRenderer::new(
        device.clone(),
        queue,
        wgpu::TextureFormat::Bgra8UnormSrgb,
        Some(terrain_png),
        Some(creatures_png),
    )
    .expect("scene renderer should be created with explicit textures");
    let mut target = OffscreenTarget::new(&device, (160, 144), wgpu::TextureFormat::Bgra8UnormSrgb)
        .expect("offscreen target should be created");

    let unique_texture_count = 70;
    let first_streamed = tmp.join("stream_000.png");
    let last_streamed = tmp.join(format!("stream_{:03}.png", unique_texture_count - 1));

    for index in 0..unique_texture_count {
        let texture_path = tmp.join(format!("stream_{index:03}.png"));
        write_test_png(
            &texture_path,
            [index as u8, 255u8.saturating_sub(index as u8), 127, 255],
        );
        let scene = build_textured_sprite_scene(texture_path);
        renderer
            .render_scene(&mut target, &scene)
            .expect("streamed textured scene render should succeed");
    }

    renderer
        .render_scene(&mut target, &SceneData::default())
        .expect("cleanup render should succeed");

    assert!(
        renderer.debug_textured_sprite_pipeline_cache_len() <= 64,
        "textured sprite pipeline cache should be bounded after cleanup render"
    );
    assert!(
        !renderer.debug_has_textured_sprite_pipeline(first_streamed.as_path()),
        "oldest streamed texture should have been evicted"
    );
    assert!(
        renderer.debug_has_textured_sprite_pipeline(last_streamed.as_path()),
        "most recently used texture should still be cached"
    );

    std::fs::remove_dir_all(tmp).expect("temp dir cleanup should succeed");
}

#[test]
fn scene_renderer_reuses_injected_surface_format_for_texture_reload() {
    let Some((device, queue)) = create_device_and_queue() else {
        eprintln!("Skipping GPU-backed test: no compatible adapter/device available");
        return;
    };
    let tmp = make_unique_temp_dir();
    let terrain_png = tmp.join("terrain.png");
    let creatures_png = tmp.join("creatures.png");
    write_test_png(&terrain_png, [255, 255, 255, 255]);
    write_test_png(&creatures_png, [255, 0, 255, 255]);

    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = SceneRenderer::new(
        device.clone(),
        queue,
        format,
        Some(terrain_png.clone()),
        Some(creatures_png.clone()),
    )
    .expect("scene renderer should be created with a non-default target format");
    let mut target =
        OffscreenTarget::new(&device, (160, 144), format).expect("offscreen target should exist");

    renderer
        .load_tilemap_texture(terrain_png)
        .expect("tilemap texture reload should succeed");
    renderer
        .load_sprite_texture(creatures_png)
        .expect("sprite texture reload should succeed");
    renderer
        .render_scene(&mut target, &SceneData::default())
        .expect("render should keep using the injected format");

    std::fs::remove_dir_all(tmp).expect("temp dir cleanup should succeed");
}

#[test]
fn scene_renderer_creation_returns_error_for_missing_explicit_texture() {
    let Some((device, queue)) = create_device_and_queue() else {
        eprintln!("Skipping GPU-backed test: no compatible adapter/device available");
        return;
    };

    let missing_texture = std::env::temp_dir().join("toki_render_missing_texture_creation.png");
    let result = SceneRenderer::new(
        device,
        queue,
        wgpu::TextureFormat::Bgra8UnormSrgb,
        Some(missing_texture.clone()),
        None,
    );

    assert!(
        result.is_err(),
        "missing explicit texture should return Err"
    );
}

#[test]
fn scene_renderer_texture_reload_returns_error_for_missing_file() {
    let Some((device, queue)) = create_device_and_queue() else {
        eprintln!("Skipping GPU-backed test: no compatible adapter/device available");
        return;
    };

    let mut renderer = SceneRenderer::new(
        device,
        queue,
        wgpu::TextureFormat::Bgra8UnormSrgb,
        None,
        None,
    )
    .expect("scene renderer should be created with default placeholder textures");

    let missing_texture = std::env::temp_dir().join("toki_render_missing_texture_reload.png");
    let result = renderer.load_sprite_texture(missing_texture);
    assert!(result.is_err(), "missing reload texture should return Err");
}

fn rgba_pixels(bytes: &[u8]) -> impl Iterator<Item = &[u8; 4]> {
    bytes.as_chunks::<4>().0.iter()
}

fn read_pixels(device: &wgpu::Device, queue: &wgpu::Queue, target: &OffscreenTarget) -> Vec<u8> {
    let size = target.texture().size();
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(size.height) * 256,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.texture().as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: None,
            },
        },
        size,
    );
    queue.submit([encoder.finish()]);
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.unwrap());
    device.poll(wgpu::PollType::Wait).unwrap();
    let bytes = buffer.slice(..).get_mapped_range().to_vec();
    bytes
}

#[test]
fn lighting_shades_world_preserves_unlit_paint_and_locks_palette() {
    use toki_core::lighting::*;
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        eprintln!("no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    let mut scene = build_scene_data(vec![]);
    scene.debug_shapes.clear();
    scene.tilemap = None;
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
    let original = draw(None);
    let pixel = |image: &[u8], x: usize| image[16 * 256 + x * 4];
    assert_eq!(pixel(&original, 10), 255);
    let settings = LightingSettings {
        enabled: true,
        ..Default::default()
    };
    let mut lighting = SceneLighting {
        ambient: Some(Ambient {
            intensity: 0.,
            ..Default::default()
        }),
        lights: vec![Light {
            radius: 4.,
            position: [10, 16],
            id: "lamp".into(),
            ..Default::default()
        }],
        paint: vec![Paint {
            position: [17, 8],
            size: [2, 16],
            material: Material::Unlit,
            layer: Layer::Sprites,
        }],
        ..Default::default()
    };
    let mut frame = VisualState::default()
        .frame(&settings, &Default::default(), Some(&lighting), |_| None)
        .unwrap();
    let lit = draw(Some(frame.clone()));
    assert!(pixel(&lit, 10) > 225);
    assert_eq!(pixel(&lit, 15), 0);
    assert_eq!(pixel(&lit, 17), 255);
    // At half range the wick should cast a dim pool, even on a white surface.
    lighting.lights[0].radius = 10.;
    let mut render_lamp = |scene: &SceneLighting| {
        draw(VisualState::default().frame(&settings, &Default::default(), Some(scene), |_| None))
    };
    let pool = render_lamp(&lighting);
    assert!(pixel(&pool, 10) > 225);
    assert!(
        (45..105).contains(&pixel(&pool, 15)),
        "{}",
        pixel(&pool, 15)
    );
    // A custom colour still uses the artist's original soft edge.
    lighting.lights[0].color = Some(Preset::WarmLantern.color());
    assert!(pixel(&render_lamp(&lighting), 15) > 160);
    frame.palette = Style::Woodblock.palette();
    let locked = draw(Some(frame.clone()));
    assert!(rgba_pixels(&locked).all(|p| frame.palette.iter().any(|c| c.0 == p[..3])));
    frame.ramps = vec![Ramp {
        id: "ink".into(),
        material: Material::Stone,
        indices: [2, 2, 2, 2],
    }];
    let painted = draw(Some(frame.clone()));
    assert_eq!(pixel(&painted, 15), frame.palette[2].0[0]);
    assert_eq!(pixel(&painted, 17), frame.palette[3].0[0]);
    assert_eq!(original, draw(None));
}

#[test]
fn lighting_shadow_follows_the_lamp_and_respects_the_quality_budget() {
    use toki_core::lighting::*;
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let mut target = OffscreenTarget::new(&device, (64, 64), format).unwrap();
    let mut scene = build_scene_data(vec![]);
    scene.debug_shapes.clear();
    scene.tilemap = None;
    let mut draw = |x, quality| {
        let settings = LightingSettings {
            enabled: true,
            quality,
            ..Default::default()
        };
        let lighting = SceneLighting {
            ambient: Some(Ambient {
                intensity: 0.,
                ..Default::default()
            }),
            lights: vec![Light {
                id: "torch".into(),
                shadows: true,
                position: [x, 16],
                ..Default::default()
            }],
            paint: vec![Paint {
                position: [11, 8],
                size: [2, 16],
                material: Material::Blocker,
                layer: Layer::Both,
            }],
            ..Default::default()
        };
        renderer.set_lighting(VisualState::default().frame(
            &settings,
            &Default::default(),
            Some(&lighting),
            |_| None,
        ));
        renderer
            .render_scene_with_projection(
                &mut target,
                &scene,
                Mat4::orthographic_rh(0., 64., 64., 0., -1., 1.),
            )
            .unwrap();
        let pixels = read_pixels(&device, &queue, &target);
        [8, 16].map(|x| pixels[16 * 256 + x * 4])
    };
    let [left, right] = draw(8, Quality::Standard);
    assert!(left > 225 && right == 0);
    let [left, right] = draw(16, Quality::High);
    assert!(right > 225 && left == 0);
    assert!(draw(16, Quality::Low).iter().all(|&x| x > 200));
}

// One tightly packed RGBA row matches the 256-byte pitch in read_pixels.
const RAIN_WIDTH: usize = 64;
const RAIN_HEIGHT: usize = 128;

#[test]
fn rain_falls_in_short_streaks_without_synchronized_bands() {
    use toki_core::lighting::*;
    let Some((device, queue)) = create_device_and_queue() else {
        assert!(std::env::var_os("TOKI_REQUIRE_GPU").is_none(), "no adapter");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer =
        SceneRenderer::new(device.clone(), queue.clone(), format, None, None).unwrap();
    let size = (RAIN_WIDTH as u32, RAIN_HEIGHT as u32);
    let mut target = OffscreenTarget::new(&device, size, format).unwrap();
    let projection = Mat4::orthographic_rh(0., size.0 as f32, size.1 as f32, 0., -1., 1.);
    let settings = LightingSettings {
        enabled: true,
        ..Default::default()
    };
    let mut draw = |tick, weather, particles| {
        let mut frame = VisualState::default()
            .frame(&settings, &Default::default(), None, |_| None)
            .unwrap();
        frame.tick = tick;
        frame.weather = weather;
        frame.particles = particles;
        renderer.set_lighting(Some(frame));
        renderer
            .render_scene_with_projection(&mut target, &SceneData::default(), projection)
            .unwrap();
        read_pixels(&device, &queue, &target)
    };
    let full = Quality::Standard.budget().2;
    assert_eq!(draw(0, Weather::Rain, 0), draw(0, Weather::Mist, full));
    let mut masks = Vec::new();
    for tick in 0..24 {
        // Subtract the same frame's mist to isolate rain, including dimmer drops.
        let mist = draw(tick, Weather::Mist, full);
        let rain = draw(tick, Weather::Rain, full);
        let mask: Vec<_> = rgba_pixels(&rain)
            .zip(rgba_pixels(&mist))
            .map(|(wet, dry)| wet[2] > dry[2])
            .collect();
        masks.push(mask);
    }
    check_rain_distribution(&masks);
    for pair in masks.windows(2) {
        check_rain_motion(&pair[0], &pair[1]);
    }
}

fn check_rain_distribution(masks: &[Vec<bool>]) {
    // A passing band used to leave most of each 64-pixel interval dry.
    const BAND_HEIGHT: usize = 16;
    let mut occupied = 0;
    let mut streaks = 0;
    let mut wet = 0;
    for mask in masks {
        let (bands, _) = mask.as_chunks::<{ RAIN_WIDTH * BAND_HEIGHT }>();
        occupied += bands.iter().filter(|band| band.contains(&true)).count();
        wet += mask.iter().filter(|&&drop| drop).count();
        streaks += mask
            .windows(3 * RAIN_WIDTH + 1)
            .filter(|w| w.iter().step_by(RAIN_WIDTH).all(|&pixel| pixel))
            .count();
    }
    let bands = masks.len() * (RAIN_HEIGHT / BAND_HEIGHT);
    assert!(
        occupied * 4 > bands * 3,
        "rain in only {occupied}/{bands} horizontal bands"
    );
    // Occasional overlapping drops can still form a longer vertical run.
    assert!(
        streaks * 20 < wet,
        "{streaks} four-pixel runs among {wet} rain pixels"
    );
}

fn check_rain_motion(before: &[bool], after: &[bool]) {
    // Look for the same drop one or two pixels lower, allowing for the breeze.
    let mut drops = 0;
    let mut moved = 0;
    for (i, &wet) in before[..before.len() - 2 * RAIN_WIDTH].iter().enumerate() {
        if !wet || i % RAIN_WIDTH == 0 {
            continue;
        }
        drops += 1;
        if (1..=2).any(|dy| {
            let below = i + dy * RAIN_WIDTH;
            after[below] || after[below - 1]
        }) {
            moved += 1;
        }
    }
    assert!(
        moved * 5 > drops * 4,
        "only {moved}/{drops} rain pixels fell between ticks"
    );
}

#[path = "gpu_rendering/atmosphere.rs"]
mod atmosphere;
#[path = "gpu_rendering/profile.rs"]
mod profile;
