use crate::project_runtime::{IntegerScaleFactor, RuntimeViewportMode};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportLayout {
    pub target_window_size: glam::UVec2,
    pub viewport_rect: ViewportRect,
    pub resolved_scale: f32,
    pub logical_viewport_size: glam::UVec2,
}

pub fn compute_aspect_fit_layout(
    window_size: glam::UVec2,
    base_viewport: glam::UVec2,
    fit_percent: u16,
) -> ViewportLayout {
    let window_size = sanitize_size(window_size);
    let logical_viewport_size = sanitize_size(base_viewport);
    let fit_scale = (window_size.x as f32 / logical_viewport_size.x as f32)
        .min(window_size.y as f32 / logical_viewport_size.y as f32);
    let percent_scale = (fit_percent.max(1) as f32 / 100.0).min(1.0);
    let resolved_scale = (fit_scale * percent_scale).max(f32::EPSILON);

    build_layout(window_size, logical_viewport_size, resolved_scale)
}

pub fn compute_integer_scale_layout(
    window_size: glam::UVec2,
    base_viewport: glam::UVec2,
    factor: IntegerScaleFactor,
) -> ViewportLayout {
    let window_size = sanitize_size(window_size);
    let logical_viewport_size = sanitize_size(base_viewport);
    let max_factor_x = window_size.x / logical_viewport_size.x;
    let max_factor_y = window_size.y / logical_viewport_size.y;
    let max_factor = max_factor_x.min(max_factor_y);

    let resolved_scale = match factor {
        IntegerScaleFactor::Auto => {
            if max_factor > 0 {
                max_factor as f32
            } else {
                fractional_fit_scale(window_size, logical_viewport_size)
            }
        }
        IntegerScaleFactor::Fixed(requested) => {
            let requested = requested.max(1) as u32;
            let effective = requested.min(max_factor);
            if effective > 0 {
                effective as f32
            } else {
                fractional_fit_scale(window_size, logical_viewport_size)
            }
        }
    };

    build_layout(window_size, logical_viewport_size, resolved_scale)
}

pub fn compute_window_fill_layout(
    window_size: glam::UVec2,
    base_viewport: glam::UVec2,
    zoom_percent: u16,
) -> ViewportLayout {
    let window_size = sanitize_size(window_size);
    let base_viewport = sanitize_size(base_viewport);
    let zoom_percent = zoom_percent.max(1) as f32;
    let zoomed_base = glam::Vec2::new(
        base_viewport.x as f32 * 100.0 / zoom_percent,
        base_viewport.y as f32 * 100.0 / zoom_percent,
    );
    let window_aspect = window_size.x as f32 / window_size.y as f32;
    let base_aspect = zoomed_base.x / zoomed_base.y;

    let logical_viewport_size = if window_aspect >= base_aspect {
        glam::UVec2::new(
            (zoomed_base.y * window_aspect).round().max(1.0) as u32,
            zoomed_base.y.round().max(1.0) as u32,
        )
    } else {
        glam::UVec2::new(
            zoomed_base.x.round().max(1.0) as u32,
            (zoomed_base.x / window_aspect).round().max(1.0) as u32,
        )
    };

    let resolved_scale = (window_size.x as f32 / logical_viewport_size.x as f32)
        .min(window_size.y as f32 / logical_viewport_size.y as f32)
        .max(f32::EPSILON);

    build_layout(window_size, logical_viewport_size, resolved_scale)
}

pub fn compute_layout_for_mode(
    window_size: glam::UVec2,
    base_viewport: glam::UVec2,
    mode: RuntimeViewportMode,
) -> ViewportLayout {
    match mode {
        RuntimeViewportMode::AspectFit { fit_percent } => {
            compute_aspect_fit_layout(window_size, base_viewport, fit_percent)
        }
        RuntimeViewportMode::IntegerScale { factor } => {
            compute_integer_scale_layout(window_size, base_viewport, factor)
        }
        RuntimeViewportMode::WindowFill { zoom_percent } => {
            compute_window_fill_layout(window_size, base_viewport, zoom_percent)
        }
    }
}

fn sanitize_size(size: glam::UVec2) -> glam::UVec2 {
    glam::UVec2::new(size.x.max(1), size.y.max(1))
}

fn fractional_fit_scale(window_size: glam::UVec2, logical_viewport_size: glam::UVec2) -> f32 {
    (window_size.x as f32 / logical_viewport_size.x as f32)
        .min(window_size.y as f32 / logical_viewport_size.y as f32)
        .max(f32::EPSILON)
}

fn build_layout(
    window_size: glam::UVec2,
    logical_viewport_size: glam::UVec2,
    resolved_scale: f32,
) -> ViewportLayout {
    let width = logical_viewport_size.x as f32 * resolved_scale;
    let height = logical_viewport_size.y as f32 * resolved_scale;

    ViewportLayout {
        target_window_size: window_size,
        viewport_rect: ViewportRect {
            x: (window_size.x as f32 - width) * 0.5,
            y: (window_size.y as f32 - height) * 0.5,
            width,
            height,
        },
        resolved_scale,
        logical_viewport_size,
    }
}
