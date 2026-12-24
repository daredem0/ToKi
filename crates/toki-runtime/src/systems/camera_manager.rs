use toki_core::assets::tilemap::TileMap;
use toki_core::camera::{Camera, CameraController, RuntimeState};

/// Camera manager that handles camera state coordination, controller logic, and chunk caching optimization.
///
/// Manages the coordination between camera movement, world bounds, and visible chunk caching
/// for optimal rendering performance.
#[derive(Debug)]
pub struct CameraManager {
    camera: Camera,
    controller: CameraController,
    cached_visible_chunks: Vec<(u32, u32)>,
}

impl CameraManager {
    /// Create a new CameraManager with the given camera and controller
    pub fn new(camera: Camera, controller: CameraController) -> Self {
        Self {
            camera,
            controller,
            cached_visible_chunks: Vec::new(),
        }
    }

    /// Get a reference to the camera
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// Get a mutable reference to the camera
    pub fn camera_mut(&mut self) -> &mut Camera {
        &mut self.camera
    }

    /// Get a reference to the controller
    pub fn controller(&self) -> &CameraController {
        &self.controller
    }

    /// Get a mutable reference to the controller
    pub fn controller_mut(&mut self) -> &mut CameraController {
        &mut self.controller
    }

    /// Get the cached visible chunks
    pub fn cached_visible_chunks(&self) -> &[(u32, u32)] {
        &self.cached_visible_chunks
    }

    /// Update camera position based on controller and clamp to world bounds.
    /// Returns true if the camera position changed.
    pub fn update(&mut self, runtime: &RuntimeState, world_size: glam::UVec2) -> bool {
        let prev_pos = self.camera.position;

        // Update camera based on controller
        self.controller.update(&mut self.camera, runtime);

        // Clamp to world bounds
        self.camera.clamp_to_world_bounds(world_size);

        // Return whether camera moved
        prev_pos != self.camera.position
    }

    /// Frame an authored cut without replacing the active follow controller.
    pub fn frame_shot(&mut self, origin: glam::IVec2, world_size: glam::UVec2) -> bool {
        let previous = self.camera.position;
        self.camera.position = origin;
        self.camera.clamp_to_world_bounds(world_size);
        previous != self.camera.position
    }

    /// Update the visible chunks cache based on current camera position.
    /// Returns true if the visible chunks changed (indicating rendering updates are needed).
    pub fn update_chunk_cache(&mut self, tilemap: &TileMap) -> bool {
        let visible_world_size = self.camera.visible_world_size();
        let viewport_size = glam::UVec2::new(
            visible_world_size.x.ceil().max(1.0) as u32,
            visible_world_size.y.ceil().max(1.0) as u32,
        );
        let current_chunks = tilemap.visible_chunks(
            glam::UVec2::new(self.camera.position.x as u32, self.camera.position.y as u32),
            viewport_size,
        );

        if current_chunks != self.cached_visible_chunks {
            self.cached_visible_chunks = current_chunks;
            true
        } else {
            false
        }
    }

    /// Convenience method to get the camera position for rendering calculations
    pub fn position(&self) -> glam::IVec2 {
        self.camera.position
    }

    pub fn apply_runtime_viewport(
        &mut self,
        viewport_size: glam::UVec2,
        world_size: glam::UVec2,
    ) -> bool {
        let viewport_size = glam::UVec2::new(viewport_size.x.max(1), viewport_size.y.max(1));
        if self.camera.viewport_size == viewport_size {
            return false;
        }

        self.camera.viewport_size = viewport_size;
        self.camera.clamp_to_world_bounds(world_size);
        true
    }

    /// Convenience method to get the viewport size
    pub fn viewport_size(&self) -> glam::UVec2 {
        self.camera.viewport_size
    }

    /// Create view matrix for rendering.
    /// Combines translation (camera position) and scale (zoom factor).
    /// Zoom > 1 means zoomed in (world appears larger), zoom < 1 means zoomed out.
    pub fn view_matrix(&self) -> glam::Mat4 {
        let translation = glam::Mat4::from_translation(glam::vec3(
            -(self.camera.position.x as f32),
            -(self.camera.position.y as f32),
            0.0,
        ));
        let scale = glam::Mat4::from_scale(glam::vec3(self.camera.zoom, self.camera.zoom, 1.0));
        // Apply translation first (move to camera origin), then scale
        scale * translation
    }

    /// Get camera projection matrix
    pub fn projection_matrix(&self) -> glam::Mat4 {
        self.camera.calculate_projection()
    }
}

#[cfg(test)]
#[path = "camera_manager_tests.rs"]
mod tests;
