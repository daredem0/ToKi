use super::CameraManager;
use toki_core::assets::tilemap::{TileLayer, TileMap};
use toki_core::camera::{Camera, CameraController, CameraMode, RuntimeState};
use toki_core::entity::{Entity, EntityKind, EntityRendering};

fn sample_camera_manager() -> CameraManager {
    let camera = Camera {
        position: glam::IVec2::new(0, 0),
        viewport_size: glam::UVec2::new(32, 32),
        zoom: 1.0,
    };
    let controller = CameraController {
        mode: CameraMode::FreeScroll,
    };
    CameraManager::new(camera, controller)
}

fn sample_tilemap() -> TileMap {
    TileMap {
        size: glam::UVec2::new(4, 4),
        tile_size: glam::UVec2::new(16, 16),
        tileset: std::path::PathBuf::from("atlas.json"),
        layers: vec![TileLayer::new("ground", vec!["floor".to_string(); 16])],
    }
}

fn multi_chunk_tilemap() -> TileMap {
    TileMap {
        size: glam::UVec2::new(48, 16),
        tile_size: glam::UVec2::new(16, 16),
        tileset: std::path::PathBuf::from("atlas.json"),
        layers: vec![TileLayer::new("ground", vec!["floor".to_string(); 48 * 16])],
    }
}

#[test]
fn update_chunk_cache_reports_changes_then_stabilizes() {
    let mut manager = sample_camera_manager();
    let tilemap = sample_tilemap();

    assert!(manager.update_chunk_cache(&tilemap));
    assert!(!manager.update_chunk_cache(&tilemap));
}

#[test]
fn update_with_follow_mode_moves_camera_and_view_matrix_matches() {
    let mut manager = sample_camera_manager();
    manager.controller_mut().mode = CameraMode::FollowEntity(1);

    let entity = Entity {
        id: 1,
        position: glam::IVec2::new(20, 30),
        size: glam::UVec2::new(16, 16),
        entity_kind: EntityKind::Player,
        category: "human".to_string(),
        persistent_across_saves: false,
        control_role: toki_core::entity::ControlRole::PlayerCharacter,
        audio: toki_core::entity::EntityAudioSettings::default(),
        rendering: EntityRendering::default(),
        collision_box: None,
        solid: true,
        active: true,
        definition_name: None,
        movement_accumulator: glam::Vec2::ZERO,
        tags: Vec::new(),
    };
    let runtime = RuntimeState {
        entities: &[entity],
    };

    let changed = manager.update(&runtime, glam::UVec2::new(256, 256));
    assert!(changed);
    let position = manager.position();
    let view = manager.view_matrix();
    // With zoom = 1.0, the view matrix should be scale(1) * translate(-pos)
    let translation =
        glam::Mat4::from_translation(glam::vec3(-(position.x as f32), -(position.y as f32), 0.0));
    let scale = glam::Mat4::from_scale(glam::vec3(1.0, 1.0, 1.0));
    let expected = scale * translation;
    assert_eq!(view, expected);
}

#[test]
fn view_matrix_includes_zoom_scale() {
    let camera = Camera {
        position: glam::IVec2::new(100, 50),
        viewport_size: glam::UVec2::new(160, 144),
        zoom: 2.0,
    };
    let controller = CameraController {
        mode: CameraMode::FreeScroll,
    };
    let manager = CameraManager::new(camera, controller);

    let view = manager.view_matrix();
    // View matrix should be: scale(zoom) * translate(-position)
    let translation = glam::Mat4::from_translation(glam::vec3(-100.0, -50.0, 0.0));
    let scale = glam::Mat4::from_scale(glam::vec3(2.0, 2.0, 1.0));
    let expected = scale * translation;
    assert_eq!(view, expected);

    // Verify that a world point is transformed correctly:
    // World point (100, 50) should map to origin (0, 0) after translation, then scaled
    let point = glam::vec4(100.0, 50.0, 0.0, 1.0);
    let transformed = view * point;
    assert_eq!(transformed, glam::vec4(0.0, 0.0, 0.0, 1.0));

    // World point (108, 50) should be 8 pixels right of camera, scaled by 2 = 16 screen pixels
    let point2 = glam::vec4(108.0, 50.0, 0.0, 1.0);
    let transformed2 = view * point2;
    assert_eq!(transformed2, glam::vec4(16.0, 0.0, 0.0, 1.0));
}

#[test]
fn update_chunk_cache_uses_visible_world_size_when_zoomed_out() {
    let camera = Camera {
        position: glam::IVec2::ZERO,
        viewport_size: glam::UVec2::new(160, 144),
        zoom: 0.5,
    };
    let controller = CameraController {
        mode: CameraMode::FreeScroll,
    };
    let mut manager = CameraManager::new(camera, controller);
    let tilemap = multi_chunk_tilemap();

    assert!(manager.update_chunk_cache(&tilemap));
    assert_eq!(manager.cached_visible_chunks().len(), 2);
}

#[test]
fn apply_runtime_viewport_updates_camera_viewport_size() {
    let mut manager = sample_camera_manager();

    assert!(manager.apply_runtime_viewport(glam::UVec2::new(64, 48), glam::UVec2::new(256, 256)));
    assert_eq!(manager.viewport_size(), glam::UVec2::new(64, 48));
    assert!(!manager.apply_runtime_viewport(glam::UVec2::new(64, 48), glam::UVec2::new(256, 256)));
}

#[test]
fn presentation_camera_cuts_are_clamped_and_preserve_the_follow_controller() {
    let mut manager = sample_camera_manager();
    manager.controller_mut().mode = CameraMode::FollowEntity(17);
    let bounds = glam::uvec2(80, 320);
    let origin = glam::ivec2(6, 301);
    assert!(manager.frame_shot(origin, bounds));
    assert_eq!(manager.position(), glam::ivec2(6, 288));
    assert!(!manager.frame_shot(origin, bounds));
    assert!(matches!(
        manager.controller().mode,
        CameraMode::FollowEntity(17)
    ));
}
