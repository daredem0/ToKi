use crate::config::EditorConfig;
use crate::editor_grid::GridInteraction;
use glam::{IVec2, UVec2, Vec2};
use toki_core::assets::tilemap::TileMap;
use toki_core::camera::{viewport_to_world, world_to_viewport};

#[derive(Debug, Clone, Copy)]
pub struct EditorViewportContext {
    viewport_size: (u32, u32),
    display_rect: egui::Rect,
    camera_position: IVec2,
    camera_scale: f32,
}

impl EditorViewportContext {
    pub fn new(
        outer_rect: egui::Rect,
        viewport_size: (u32, u32),
        responsive: bool,
        camera_position: IVec2,
        camera_scale: f32,
    ) -> Self {
        Self {
            viewport_size,
            display_rect: compute_display_rect(outer_rect, viewport_size, responsive),
            camera_position,
            camera_scale,
        }
    }

    pub fn display_rect(&self) -> egui::Rect {
        self.display_rect
    }

    pub fn screen_to_world(&self, screen_pos: egui::Pos2) -> Vec2 {
        screen_to_world_from_camera(
            screen_pos,
            self.display_rect,
            self.viewport_size,
            self.camera_position,
            self.camera_scale,
        )
    }

    pub fn contains_screen_pos(&self, screen_pos: egui::Pos2) -> bool {
        self.display_rect.contains(screen_pos)
    }

    pub fn hover_world_from_response(&self, response: &egui::Response) -> Option<Vec2> {
        response
            .hover_pos()
            .filter(|pos| self.contains_screen_pos(*pos))
            .map(|pos| self.screen_to_world(pos))
    }

    pub fn world_rect_to_screen_rect(
        &self,
        world_top_left: UVec2,
        world_size: UVec2,
    ) -> Option<egui::Rect> {
        self.bounds_to_screen(world_top_left.as_ivec2(), world_size)
    }

    /// Keep signed origins until clipping so that attack boxes can cross map edges.
    pub fn bounds_to_screen(&self, origin: IVec2, size: UVec2) -> Option<egui::Rect> {
        if self.camera_scale <= 0.0 || self.viewport_size.0 == 0 || self.viewport_size.1 == 0 {
            return None;
        }
        let content = compute_display_rect(self.display_rect, self.viewport_size, false);
        let scale = content.width() / self.viewport_size.0 as f32;
        let pos =
            world_to_viewport(origin.as_vec2(), self.camera_position, self.camera_scale) * scale;
        let dimensions = size.as_vec2() * (scale / self.camera_scale);
        Some(egui::Rect::from_min_size(
            content.min + egui::vec2(pos.x, pos.y),
            egui::vec2(dimensions.x, dimensions.y),
        ))
    }

    pub fn tile_screen_rect(&self, tile_size: UVec2, tile_pos: UVec2) -> Option<egui::Rect> {
        let world_top_left = UVec2::new(tile_pos.x * tile_size.x, tile_pos.y * tile_size.y);
        self.world_rect_to_screen_rect(world_top_left, tile_size)
    }

    pub fn effective_grid_size(tilemap: Option<&TileMap>, config: Option<&EditorConfig>) -> UVec2 {
        GridInteraction::effective_grid_size(tilemap, config)
            .unwrap_or(UVec2::ONE)
            .max(UVec2::ONE)
    }

    pub fn world_to_tile_coords(world_pos: IVec2, grid_size: UVec2) -> IVec2 {
        IVec2::new(
            world_pos.x.div_euclid(grid_size.x.max(1) as i32),
            world_pos.y.div_euclid(grid_size.y.max(1) as i32),
        )
    }
}

pub fn compute_display_rect(
    outer_rect: egui::Rect,
    viewport_size: (u32, u32),
    responsive: bool,
) -> egui::Rect {
    if responsive {
        return outer_rect;
    }

    let viewport_aspect = viewport_size.0 as f32 / viewport_size.1 as f32;
    let available_size = outer_rect.size();
    let available_aspect = available_size.x / available_size.y;

    let display_size = if available_aspect > viewport_aspect {
        egui::Vec2::new(available_size.y * viewport_aspect, available_size.y)
    } else {
        egui::Vec2::new(available_size.x, available_size.x / viewport_aspect)
    };
    let offset = (available_size - display_size) * 0.5;
    egui::Rect::from_min_size(outer_rect.min + offset, display_size)
}

pub fn screen_to_world_from_camera(
    screen_pos: egui::Pos2,
    display_rect: egui::Rect,
    viewport_size: (u32, u32),
    camera_position: IVec2,
    camera_scale: f32,
) -> Vec2 {
    let viewport_pos = screen_to_viewport(screen_pos, display_rect, viewport_size);
    viewport_to_world(viewport_pos, camera_position, camera_scale)
}

fn screen_to_viewport(
    screen_pos: egui::Pos2,
    display_rect: egui::Rect,
    viewport_size: (u32, u32),
) -> Vec2 {
    let normalized_x = (screen_pos.x - display_rect.min.x) / display_rect.width();
    let normalized_y = (screen_pos.y - display_rect.min.y) / display_rect.height();

    let display_aspect = display_rect.width() / display_rect.height();
    let viewport_aspect = viewport_size.0 as f32 / viewport_size.1 as f32;

    if display_aspect > viewport_aspect {
        let effective_width = display_rect.height() * viewport_aspect;
        let x_offset = (display_rect.width() - effective_width) * 0.5;
        let adjusted_x = (screen_pos.x - display_rect.min.x - x_offset) / effective_width;

        Vec2::new(
            adjusted_x.clamp(0.0, 1.0) * viewport_size.0 as f32,
            normalized_y * viewport_size.1 as f32,
        )
    } else {
        let effective_height = display_rect.width() / viewport_aspect;
        let y_offset = (display_rect.height() - effective_height) * 0.5;
        let adjusted_y = (screen_pos.y - display_rect.min.y - y_offset) / effective_height;

        Vec2::new(
            normalized_x * viewport_size.0 as f32,
            adjusted_y.clamp(0.0, 1.0) * viewport_size.1 as f32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_display_rect_centers_fixed_aspect_viewport() {
        let outer = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 200.0));
        let display = compute_display_rect(outer, (160, 144), false);
        assert_eq!(display.size(), egui::vec2(222.22223, 200.0));
        assert!(display.min.x > 0.0);
    }

    #[test]
    fn screen_to_world_clamps_letterbox_sides() {
        let display = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 144.0));
        let left = screen_to_world_from_camera(
            egui::Pos2::new(0.0, 72.0),
            display,
            (160, 144),
            IVec2::ZERO,
            1.0,
        );
        let right = screen_to_world_from_camera(
            egui::Pos2::new(320.0, 72.0),
            display,
            (160, 144),
            IVec2::ZERO,
            1.0,
        );
        assert_eq!(left.x, 0.0);
        assert_eq!(right.x, 160.0);
    }

    #[test]
    fn reach_and_copy_rects_follow_a_scaled_letterboxed_preview() {
        let outer = egui::Rect::from_min_size(egui::pos2(258., 90.), egui::vec2(744., 746.));
        for (camera, zoom, responsive) in
            [(IVec2::ZERO, 1.0, false), (IVec2::new(72, 32), 1.25, true)]
        {
            let view = EditorViewportContext::new(outer, (320, 240), responsive, camera, zoom);
            let hit = view
                .world_rect_to_screen_rect(UVec2::new(130, 97), UVec2::splat(30))
                .unwrap();
            let center = view.screen_to_world(hit.center());
            assert!(
                center.abs_diff_eq(Vec2::new(145., 112.), 0.001),
                "{center:?}"
            );
            assert!((hit.width() - 30. * 744. / 320. / zoom).abs() < 0.001);
        }
    }

    #[test]
    fn world_rect_to_screen_rect_respects_camera_scale() {
        let ctx = EditorViewportContext::new(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(160.0, 144.0)),
            (160, 144),
            true,
            IVec2::new(0, 0),
            2.0,
        );
        let rect = ctx
            .world_rect_to_screen_rect(UVec2::new(16, 32), UVec2::new(32, 16))
            .expect("screen rect");
        assert_eq!(rect.min, egui::pos2(8.0, 16.0));
        assert_eq!(rect.size(), egui::vec2(16.0, 8.0));
    }

    #[test]
    fn world_to_tile_coords_uses_euclidean_division() {
        let tile =
            EditorViewportContext::world_to_tile_coords(IVec2::new(-1, 17), UVec2::new(16, 16));
        assert_eq!(tile, IVec2::new(-1, 1));
    }
}
