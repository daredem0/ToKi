pub use toki_core::viewport::{compute_layout_for_mode, ViewportLayout};

#[cfg(test)]
mod tests {
    use toki_core::project_runtime::{IntegerScaleFactor, RuntimeViewportMode};
    use toki_core::viewport::{
        compute_aspect_fit_layout, compute_integer_scale_layout, compute_layout_for_mode,
        compute_window_fill_layout,
    };

    #[test]
    fn aspect_fit_centers_in_wide_windows() {
        let layout =
            compute_aspect_fit_layout(glam::UVec2::new(320, 144), glam::UVec2::new(160, 144), 100);

        assert!((layout.viewport_rect.x - 80.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.width - 160.0).abs() < 0.01);
        assert!((layout.viewport_rect.height - 144.0).abs() < 0.01);
    }

    #[test]
    fn aspect_fit_centers_in_tall_windows() {
        let layout =
            compute_aspect_fit_layout(glam::UVec2::new(160, 320), glam::UVec2::new(160, 144), 100);

        assert!((layout.viewport_rect.x - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 88.0).abs() < 0.01);
        assert!((layout.viewport_rect.width - 160.0).abs() < 0.01);
        assert!((layout.viewport_rect.height - 144.0).abs() < 0.01);
    }

    #[test]
    fn aspect_fit_respects_fit_percent() {
        let layout =
            compute_aspect_fit_layout(glam::UVec2::new(320, 288), glam::UVec2::new(160, 144), 50);

        assert!((layout.resolved_scale - 1.0).abs() < 0.01);
        assert!((layout.viewport_rect.x - 80.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 72.0).abs() < 0.01);
        assert!((layout.viewport_rect.width - 160.0).abs() < 0.01);
        assert!((layout.viewport_rect.height - 144.0).abs() < 0.01);
    }

    #[test]
    fn integer_scale_auto_picks_largest_factor_that_fits() {
        let layout = compute_integer_scale_layout(
            glam::UVec2::new(800, 600),
            glam::UVec2::new(160, 144),
            IntegerScaleFactor::Auto,
        );

        assert!((layout.resolved_scale - 4.0).abs() < 0.01);
        assert!((layout.viewport_rect.x - 80.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 12.0).abs() < 0.01);
        assert!((layout.viewport_rect.width - 640.0).abs() < 0.01);
        assert!((layout.viewport_rect.height - 576.0).abs() < 0.01);
    }

    #[test]
    fn integer_scale_fixed_uses_requested_factor_when_it_fits() {
        let layout = compute_integer_scale_layout(
            glam::UVec2::new(800, 600),
            glam::UVec2::new(160, 144),
            IntegerScaleFactor::Fixed(3),
        );

        assert!((layout.resolved_scale - 3.0).abs() < 0.01);
        assert!((layout.viewport_rect.x - 160.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 84.0).abs() < 0.01);
    }

    #[test]
    fn integer_scale_fixed_clamps_down_when_requested_factor_does_not_fit() {
        let layout = compute_integer_scale_layout(
            glam::UVec2::new(640, 576),
            glam::UVec2::new(160, 144),
            IntegerScaleFactor::Fixed(8),
        );

        assert!((layout.resolved_scale - 4.0).abs() < 0.01);
        assert!((layout.viewport_rect.x - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 0.0).abs() < 0.01);
    }

    #[test]
    fn integer_scale_falls_back_to_fractional_fit_when_window_is_smaller_than_base() {
        let layout = compute_integer_scale_layout(
            glam::UVec2::new(80, 72),
            glam::UVec2::new(160, 144),
            IntegerScaleFactor::Auto,
        );

        assert!((layout.resolved_scale - 0.5).abs() < 0.01);
        assert!((layout.viewport_rect.x - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 0.0).abs() < 0.01);
    }

    #[test]
    fn tiny_window_sizes_are_sanitized() {
        let layout = compute_layout_for_mode(
            glam::UVec2::ZERO,
            glam::UVec2::ZERO,
            RuntimeViewportMode::IntegerScale {
                factor: IntegerScaleFactor::Auto,
            },
        );

        assert_eq!(layout.target_window_size, glam::UVec2::ONE);
        assert_eq!(layout.logical_viewport_size, glam::UVec2::ONE);
        assert!(layout.viewport_rect.width > 0.0);
        assert!(layout.viewport_rect.height > 0.0);
    }

    #[test]
    fn window_fill_uses_full_window_in_wide_windows() {
        let layout =
            compute_window_fill_layout(glam::UVec2::new(320, 144), glam::UVec2::new(160, 144), 100);

        assert!((layout.viewport_rect.x - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.width - 320.0).abs() < 0.01);
        assert!((layout.viewport_rect.height - 144.0).abs() < 0.01);
        assert_eq!(layout.logical_viewport_size, glam::UVec2::new(320, 144));
    }

    #[test]
    fn window_fill_uses_full_window_in_tall_windows() {
        let layout =
            compute_window_fill_layout(glam::UVec2::new(160, 288), glam::UVec2::new(160, 144), 100);

        assert!((layout.viewport_rect.x - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.y - 0.0).abs() < 0.01);
        assert!((layout.viewport_rect.width - 160.0).abs() < 0.01);
        assert!((layout.viewport_rect.height - 288.0).abs() < 0.01);
        assert_eq!(layout.logical_viewport_size, glam::UVec2::new(160, 288));
    }

    #[test]
    fn window_fill_zoom_percent_changes_visible_world_area() {
        let zoomed_out =
            compute_window_fill_layout(glam::UVec2::new(160, 144), glam::UVec2::new(160, 144), 50);
        let baseline =
            compute_window_fill_layout(glam::UVec2::new(160, 144), glam::UVec2::new(160, 144), 100);
        let zoomed_in =
            compute_window_fill_layout(glam::UVec2::new(160, 144), glam::UVec2::new(160, 144), 200);

        assert!(zoomed_out.logical_viewport_size.x > baseline.logical_viewport_size.x);
        assert!(zoomed_out.logical_viewport_size.y > baseline.logical_viewport_size.y);
        assert!(zoomed_in.logical_viewport_size.x < baseline.logical_viewport_size.x);
        assert!(zoomed_in.logical_viewport_size.y < baseline.logical_viewport_size.y);
    }
}
