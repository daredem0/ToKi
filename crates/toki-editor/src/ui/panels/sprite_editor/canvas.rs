//! Canvas rendering and drawing operations.

use std::borrow::Cow;

use crate::ui::editor_ui::{
    CanvasSide, PixelColor, SelectionMask, SpriteCanvas, SpriteCanvasViewport, SpriteEditorTool,
};
use crate::ui::sprite_editor::{FloatingOrigin, FloatingSelection};
use crate::ui::EditorUI;
use toki_core::assets::atlas::ColorMode;
use toki_core::assets::autotile::{canonical_8bit_mask_for_slot, AutoTileMode};
use toki_core::graphics::image::DecodedImage;
use toki_core::palette::Palette;

use super::tools::{handle_tool_interaction, handle_tool_shortcuts};

#[allow(clippy::needless_option_as_deref)]
pub fn render_canvas_viewport(
    ui: &mut egui::Ui,
    ui_state: &mut EditorUI,
    ctx: &egui::Context,
    target_side: Option<CanvasSide>,
    mut renderer: Option<&mut crate::rendering::WindowRenderer>,
) {
    let available_size = ui.available_size();

    let viewport_height = (available_size.y - 24.0).max(50.0);
    let viewport_width = available_size.x.max(50.0);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(viewport_width, viewport_height),
        egui::Sense::click_and_drag(),
    );

    let render_side =
        target_side.unwrap_or(crate::ui::editor_context::sprite_state_mut(ui_state).active_canvas);

    if let Some(side) = target_side {
        if response.clicked() || response.dragged() {
            crate::ui::editor_context::sprite_state_mut(ui_state).set_active_canvas(side);
        }
    }

    let is_interactive = target_side.is_none()
        || target_side == Some(crate::ui::editor_context::sprite_state_mut(ui_state).active_canvas);

    // Handle pan with right-click drag or middle-click drag.
    // Right-click is reserved for erase in paint tools; only pan when no tool claims it.
    let tool = crate::ui::editor_context::sprite_state(ui_state).tool;
    let right_click_erases = matches!(
        tool,
        SpriteEditorTool::Brush
            | SpriteEditorTool::Fill
            | SpriteEditorTool::Line
            | SpriteEditorTool::Rectangle
            | SpriteEditorTool::Ellipse
    );
    if response.dragged_by(egui::PointerButton::Middle)
        || (!right_click_erases && response.dragged_by(egui::PointerButton::Secondary))
    {
        let delta = response.drag_delta();
        ui_state
            .sprite_editor_context_mut()
            .sprite
            .canvas_state_mut(render_side)
            .viewport
            .pan_by(glam::Vec2::new(delta.x, delta.y));
    }

    // Handle scroll zoom (damped so mouse wheel isn't too aggressive)
    if response.hovered() {
        let scroll_delta = ui.input(|input| input.smooth_scroll_delta.y);
        if scroll_delta.abs() > 1.0 {
            let factor = 1.0 + scroll_delta.clamp(-20.0, 20.0) * 0.005;
            let vp = &mut ui_state
                .sprite_editor_context_mut()
                .sprite
                .canvas_state_mut(render_side)
                .viewport;
            vp.zoom = (vp.zoom * factor).clamp(vp.zoom_min, vp.zoom_max);
        }
    }

    // Handle keyboard shortcuts
    if is_interactive && !ui.ctx().wants_keyboard_input() {
        if ui.input(|input| {
            input.key_pressed(egui::Key::Plus) || input.key_pressed(egui::Key::Equals)
        }) {
            crate::ui::editor_context::sprite_state_mut(ui_state)
                .active_mut()
                .viewport
                .zoom_in();
        }
        if ui.input(|input| input.key_pressed(egui::Key::Minus)) {
            crate::ui::editor_context::sprite_state_mut(ui_state)
                .active_mut()
                .viewport
                .zoom_out();
        }

        handle_floating_shortcuts(ui_state, ui);
        handle_tool_shortcuts(ui_state, ui);
    }

    // Update cursor position
    if let Some(hover_pos) = response.hover_pos() {
        let canvas_pos = ui_state
            .sprite_editor_context_mut()
            .sprite
            .canvas_state(render_side)
            .viewport
            .screen_to_canvas(glam::Vec2::new(hover_pos.x, hover_pos.y), rect);
        ui_state
            .sprite_editor_context_mut()
            .sprite
            .canvas_state_mut(render_side)
            .cursor_canvas_pos = Some(glam::IVec2::new(
            canvas_pos.x.floor() as i32,
            canvas_pos.y.floor() as i32,
        ));
    } else {
        ui_state
            .sprite_editor_context_mut()
            .sprite
            .canvas_state_mut(render_side)
            .cursor_canvas_pos = None;
    }

    // Handle tool interactions
    if is_interactive {
        handle_tool_interaction(ui_state, &response, rect, ctx);
    }

    // Draw canvas background
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, egui::Color32::from_gray(40));

    // Ensure canvas texture is created
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if canvas_state.canvas.is_some() {
        ensure_canvas_texture_for_side(ui_state, ctx, render_side, renderer.as_deref_mut());
    }

    // Draw checkerboard and canvas
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if let Some(canvas) = &canvas_state.canvas {
        let viewport = canvas_state.viewport.clone();
        let texture = canvas_state.canvas_texture;
        draw_canvas_with_checkerboard(&painter, rect, &viewport, canvas, texture);
    }

    // Draw tile preview (3x3 tiled copies) — uses canvas texture, O(1) per copy
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if canvas_state.tile_preview {
        if let (Some(canvas), Some(texture)) = (&canvas_state.canvas, canvas_state.canvas_texture) {
            draw_tile_preview(&painter, rect, &canvas_state.viewport, canvas, texture);
        }
    }

    // Draw pixel grid overlay
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if canvas_state.show_grid && canvas_state.viewport.zoom >= 4.0 {
        if let Some(canvas) = &canvas_state.canvas {
            draw_pixel_grid(&painter, rect, &canvas_state.viewport, canvas);
        }
    }

    // Draw cell grid overlay for sprite sheets
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if canvas_state.show_cell_grid {
        if let Some(canvas) = &canvas_state.canvas {
            draw_cell_grid(
                &painter,
                rect,
                &canvas_state.viewport,
                canvas,
                canvas_state.cell_size,
                canvas_state.selected_cell,
            );
        }
    }

    // Draw cell cross overlay (symmetry axes per cell)
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if canvas_state.show_cell_cross && canvas_state.show_cell_grid {
        if let Some(canvas) = &canvas_state.canvas {
            draw_cell_cross(
                &painter,
                rect,
                &canvas_state.viewport,
                canvas,
                canvas_state.cell_size,
            );
        }
    }

    // Draw autotile authoring overlay
    let autotile_info = crate::ui::editor_context::sprite_state(ui_state)
        .autotile_info
        .clone();
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if let (Some(canvas), Some(autotile_info)) = (&canvas_state.canvas, autotile_info.as_ref()) {
        draw_autotile_overlay(
            &painter,
            rect,
            &canvas_state.viewport,
            canvas,
            canvas_state.cell_size,
            autotile_info,
            canvas_state.show_autotile_labels,
            canvas_state.show_autotile_guides,
        );
    }

    // Draw hovered pixel highlight
    let brush_size = crate::ui::editor_context::sprite_state(ui_state).brush_size;
    let tool = crate::ui::editor_context::sprite_state(ui_state).tool;
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if let Some(canvas) = &canvas_state.canvas {
        draw_hovered_pixel_highlight(
            &painter,
            rect,
            &canvas_state.viewport,
            canvas,
            canvas_state.cursor_canvas_pos,
            brush_size,
            tool,
        );
    }

    // Draw symmetry guide lines
    let symmetry_horizontal = crate::ui::editor_context::sprite_state(ui_state).symmetry_horizontal;
    let symmetry_vertical = crate::ui::editor_context::sprite_state(ui_state).symmetry_vertical;
    if symmetry_horizontal || symmetry_vertical {
        let canvas_state =
            crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
        if let Some(canvas) = &canvas_state.canvas {
            draw_symmetry_guides(
                &painter,
                rect,
                &canvas_state.viewport,
                canvas,
                symmetry_horizontal,
                symmetry_vertical,
            );
        }
    }

    // Keep floating-selection texture in sync before drawing
    ensure_floating_texture(ui_state, ctx, render_side, renderer.as_deref_mut());

    // Draw floating selection overlay OR static selection overlay
    let canvas_state =
        crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state(render_side);
    if let Some(floating) = &canvas_state.floating {
        let texture = canvas_state.floating_texture;
        draw_floating_selection(&painter, rect, &canvas_state.viewport, floating, texture);
    } else if let Some(selection) = &canvas_state.selection {
        draw_selection_mask(&painter, rect, &canvas_state.viewport, selection);
    }

    // Status bar
    if target_side.is_none()
        || target_side == Some(crate::ui::editor_context::sprite_state_mut(ui_state).active_canvas)
    {
        render_status_bar(ui, ui_state);
    }
}

/// Render an empty canvas slot with options to create/load
pub fn render_empty_canvas_slot(
    ui: &mut egui::Ui,
    ui_state: &mut EditorUI,
    sprites_dir: Option<&std::path::Path>,
    side: CanvasSide,
) {
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.label("Empty");
            if ui.button("New").clicked() {
                crate::ui::editor_context::sprite_state_mut(ui_state).set_active_canvas(side);
                crate::ui::editor_ui::begin_new_sprite_canvas_dialog(ui_state);
            }
            let load_enabled = sprites_dir.is_some();
            if ui
                .add_enabled(load_enabled, egui::Button::new("Load"))
                .clicked()
            {
                if let Some(dir) = sprites_dir {
                    crate::ui::editor_context::sprite_state_mut(ui_state).set_active_canvas(side);
                    crate::ui::editor_context::sprite_state_mut(ui_state).begin_load_dialog(dir);
                }
            }
        });
    });
}

pub fn ensure_canvas_texture_for_side(
    ui_state: &mut EditorUI,
    _ctx: &egui::Context,
    side: CanvasSide,
    renderer: Option<&mut crate::rendering::WindowRenderer>,
) {
    let Some(canvas) = crate::ui::editor_context::sprite_state(ui_state)
        .canvas_state(side)
        .canvas
        .clone()
    else {
        return;
    };
    let Some(renderer) = renderer else {
        return;
    };

    let (color_mode, authored_palette_id, presentation_settings) = {
        let sprite_state = crate::ui::editor_context::sprite_state(ui_state);
        (
            sprite_state.color_mode,
            sprite_state.authored_palette_id.clone(),
            ui_state.project.indexed_presentation_settings(),
        )
    };
    let preview_image = DecodedImage {
        width: canvas.width,
        height: canvas.height,
        data: canvas.pixels().to_vec(),
    };
    let cache_key = inline_preview_cache_key(
        "sprite_editor_canvas",
        &preview_image,
        color_mode,
        authored_palette_id.as_deref(),
        &ui_state.project.available_palettes,
        &presentation_settings,
    );

    let cs = crate::ui::editor_context::sprite_state(ui_state).canvas_state(side);
    if cs.canvas_texture.is_some()
        && !cs.canvas_texture_dirty
        && cs.canvas_texture_cache_key.as_deref() == Some(cache_key.as_str())
    {
        return;
    }
    crate::ui::editor_context::sprite_state_mut(ui_state)
        .canvas_state_mut(side)
        .canvas_texture_dirty = false;
    let Ok(texture) = renderer.preview_texture_from_image(
        "sprite_editor_canvas",
        &preview_image,
        color_mode,
        &ui_state.project.available_palettes,
        &presentation_settings,
        None,
        authored_palette_id.as_deref(),
    ) else {
        return;
    };
    let cs = crate::ui::editor_context::sprite_state_mut(ui_state).canvas_state_mut(side);
    cs.canvas_texture_cache_key = Some(cache_key);
    cs.canvas_texture = Some(texture.texture_id);
}

/// Keeps the floating-selection GPU texture in sync with `CanvasState::floating`.
/// - If `floating` is None, clears any stale texture.
/// - If `floating` is Some but no texture exists yet, builds it from the pixel data.
/// - Does nothing if texture is already current.
pub fn ensure_floating_texture(
    ui_state: &mut EditorUI,
    _ctx: &egui::Context,
    side: CanvasSide,
    renderer: Option<&mut crate::rendering::WindowRenderer>,
) {
    let cs = crate::ui::editor_context::sprite_state(ui_state).canvas_state(side);
    let has_floating = cs.floating.is_some();
    let has_texture = cs.floating_texture.is_some();

    if !has_floating {
        if has_texture {
            crate::ui::editor_context::sprite_state_mut(ui_state)
                .canvas_state_mut(side)
                .floating_texture = None;
        }
        return;
    }
    if has_texture {
        return;
    }
    let Some(renderer) = renderer else {
        return;
    };

    let Some(decoded) = crate::ui::editor_context::sprite_state(ui_state)
        .canvas_state(side)
        .floating
        .as_ref()
        .map(|f| DecodedImage {
            width: f.pixels.width,
            height: f.pixels.height,
            data: f.pixels.pixels().to_vec(),
        })
    else {
        return;
    };

    let settings = ui_state.project.indexed_presentation_settings();
    let color_mode = crate::ui::editor_context::sprite_state(ui_state).color_mode;
    let authored_palette_id = crate::ui::editor_context::sprite_state(ui_state)
        .authored_palette_id
        .clone();
    let Ok(texture) = renderer.preview_texture_from_image(
        "sprite_editor_floating",
        &decoded,
        color_mode,
        &ui_state.project.available_palettes,
        &settings,
        None,
        authored_palette_id.as_deref(),
    ) else {
        return;
    };
    crate::ui::editor_context::sprite_state_mut(ui_state)
        .canvas_state_mut(side)
        .floating_texture = Some(texture.texture_id);
}

pub fn invalidate_canvas_texture(ui_state: &mut EditorUI) {
    crate::ui::editor_context::sprite_state_mut(ui_state)
        .active_mut()
        .canvas_texture_dirty = true;
}

pub fn invalidate_canvas_texture_for_side(ui_state: &mut EditorUI, side: CanvasSide) {
    crate::ui::editor_context::sprite_state_mut(ui_state)
        .canvas_state_mut(side)
        .canvas_texture_dirty = true;
}

fn handle_floating_shortcuts(ui_state: &mut EditorUI, ui: &egui::Ui) {
    if crate::ui::editor_context::sprite_state_mut(ui_state).has_floating() {
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            crate::ui::editor_context::sprite_state_mut(ui_state).commit_floating();
            invalidate_canvas_texture(ui_state);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            crate::ui::editor_context::sprite_state_mut(ui_state).cancel_floating();
            invalidate_canvas_texture(ui_state);
        }
    } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        crate::ui::editor_context::sprite_state_mut(ui_state)
            .active_mut()
            .selection = None;
    }

    // Arrow keys: lift selection into float (if needed) and nudge.
    // Works whether a float already exists or just a selection.
    let has_selection_or_float = crate::ui::editor_context::sprite_state_mut(ui_state)
        .has_floating()
        || crate::ui::editor_context::sprite_state_mut(ui_state)
            .active()
            .selection
            .is_some();
    if has_selection_or_float {
        let arrow_keys = [
            (egui::Key::ArrowUp, glam::IVec2::new(0, -1)),
            (egui::Key::ArrowDown, glam::IVec2::new(0, 1)),
            (egui::Key::ArrowLeft, glam::IVec2::new(-1, 0)),
            (egui::Key::ArrowRight, glam::IVec2::new(1, 0)),
        ];
        for (key, delta) in arrow_keys {
            if ui.input(|i| i.key_pressed(key)) {
                crate::ui::editor_context::sprite_state_mut(ui_state).lift_and_nudge(delta);
                invalidate_canvas_texture(ui_state);
            }
        }
    }
}

fn draw_canvas_with_checkerboard(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    texture: Option<egui::TextureId>,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;

    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let canvas_screen_max = egui::pos2(
        canvas_screen_min.x + canvas.width as f32 * zoom,
        canvas_screen_min.y + canvas.height as f32 * zoom,
    );
    let canvas_screen_rect = egui::Rect::from_min_max(canvas_screen_min, canvas_screen_max);
    draw_canvas_checkerboard(painter, rect, canvas_screen_rect, viewport.zoom, canvas);

    let visible_rect = canvas_screen_rect.intersect(rect);
    if visible_rect.is_positive() {
        if let Some(texture_id) = texture {
            painter.image(
                texture_id,
                canvas_screen_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
    }

    painter.rect_stroke(
        canvas_screen_rect,
        0.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_gray(100)),
        egui::StrokeKind::Outside,
    );
}

fn draw_tile_preview(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    texture: egui::TextureId,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;
    let canvas_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let tile_w = canvas.width as f32 * zoom;
    let tile_h = canvas.height as f32 * zoom;

    // One painter.image() per copy instead of O(W×H) rect_filled calls per copy.
    let tint = egui::Color32::from_white_alpha(90);
    let full_uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    let offsets: [(i32, i32); 8] = [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];

    for (dx, dy) in offsets {
        let copy_min = egui::pos2(
            canvas_min.x + dx as f32 * tile_w,
            canvas_min.y + dy as f32 * tile_h,
        );
        let copy_rect = egui::Rect::from_min_size(copy_min, egui::vec2(tile_w, tile_h));
        if !copy_rect.intersects(rect) {
            continue;
        }
        painter.image(texture, copy_rect, full_uv, tint);
    }
}

fn draw_canvas_checkerboard(
    painter: &egui::Painter,
    clip_rect: egui::Rect,
    canvas_rect: egui::Rect,
    zoom: f32,
    canvas: &SpriteCanvas,
) {
    let visible = canvas_rect.intersect(clip_rect);
    if !visible.is_positive() {
        return;
    }

    let zoom = zoom.max(0.01);
    let light = egui::Color32::from_gray(220);
    let dark = egui::Color32::from_gray(180);

    for y in 0..canvas.height {
        let min_y = canvas_rect.top() + y as f32 * zoom;
        let max_y = min_y + zoom;
        if max_y < visible.top() || min_y > visible.bottom() {
            continue;
        }
        for x in 0..canvas.width {
            let min_x = canvas_rect.left() + x as f32 * zoom;
            let max_x = min_x + zoom;
            if max_x < visible.left() || min_x > visible.right() {
                continue;
            }
            let cell_rect =
                egui::Rect::from_min_max(egui::pos2(min_x, min_y), egui::pos2(max_x, max_y))
                    .intersect(visible);
            painter.rect_filled(
                cell_rect,
                0.0,
                checkerboard_color_for_pixel(x, y, light, dark),
            );
        }
    }
}

fn checkerboard_color_for_pixel(
    x: u32,
    y: u32,
    light: egui::Color32,
    dark: egui::Color32,
) -> egui::Color32 {
    if ((x + y) & 1) == 0 {
        light
    } else {
        dark
    }
}

fn inline_preview_cache_key(
    cache_source: &str,
    decoded: &DecodedImage,
    color_mode: ColorMode,
    asset_palette: Option<&str>,
    available_palettes: &std::collections::BTreeMap<String, Palette>,
    presentation_settings: &toki_core::indexed_presentation::IndexedPresentationSettings,
) -> String {
    let palette_id = toki_core::indexed_presentation::resolve_indexed_palette(
        color_mode,
        available_palettes,
        presentation_settings,
        None,
        asset_palette,
    )
    .ok()
    .flatten()
    .map(|(palette_id, _)| palette_id);
    toki_core::indexed_presentation::texture_preview_cache_key(
        &format!("{cache_source}:{}", image_content_hash(decoded)),
        color_mode,
        palette_id.as_deref(),
        &presentation_settings.resolve_post_process(available_palettes),
    )
}

fn image_content_hash(image: &DecodedImage) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    image.width.hash(&mut hasher);
    image.height.hash(&mut hasher);
    image.data.hash(&mut hasher);
    hasher.finish()
}

fn draw_pixel_grid(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;

    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let stroke = egui::Stroke::new(
        1.0_f32,
        egui::Color32::from_rgba_unmultiplied(80, 80, 80, 180),
    );

    // Vertical lines
    for x in 0..=canvas.width {
        let screen_x = canvas_screen_min.x + x as f32 * zoom;
        if screen_x >= rect.left() && screen_x <= rect.right() {
            painter.line_segment(
                [
                    egui::pos2(screen_x, rect.top().max(canvas_screen_min.y)),
                    egui::pos2(
                        screen_x,
                        rect.bottom()
                            .min(canvas_screen_min.y + canvas.height as f32 * zoom),
                    ),
                ],
                stroke,
            );
        }
    }

    // Horizontal lines
    for y in 0..=canvas.height {
        let screen_y = canvas_screen_min.y + y as f32 * zoom;
        if screen_y >= rect.top() && screen_y <= rect.bottom() {
            painter.line_segment(
                [
                    egui::pos2(rect.left().max(canvas_screen_min.x), screen_y),
                    egui::pos2(
                        rect.right()
                            .min(canvas_screen_min.x + canvas.width as f32 * zoom),
                        screen_y,
                    ),
                ],
                stroke,
            );
        }
    }
}

fn draw_cell_grid(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    cell_size: glam::UVec2,
    selected_cell: Option<usize>,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;

    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let stroke = egui::Stroke::new(
        2.0_f32,
        egui::Color32::from_rgba_unmultiplied(255, 200, 50, 180),
    );

    let cols = canvas.width / cell_size.x.max(1);
    let rows = canvas.height / cell_size.y.max(1);

    // Vertical cell lines
    for x in 0..=cols {
        let pixel_x = x * cell_size.x;
        let screen_x = canvas_screen_min.x + pixel_x as f32 * zoom;
        if screen_x >= rect.left() && screen_x <= rect.right() {
            painter.line_segment(
                [
                    egui::pos2(screen_x, rect.top().max(canvas_screen_min.y)),
                    egui::pos2(
                        screen_x,
                        rect.bottom()
                            .min(canvas_screen_min.y + canvas.height as f32 * zoom),
                    ),
                ],
                stroke,
            );
        }
    }

    // Horizontal cell lines
    for y in 0..=rows {
        let pixel_y = y * cell_size.y;
        let screen_y = canvas_screen_min.y + pixel_y as f32 * zoom;
        if screen_y >= rect.top() && screen_y <= rect.bottom() {
            painter.line_segment(
                [
                    egui::pos2(rect.left().max(canvas_screen_min.x), screen_y),
                    egui::pos2(
                        rect.right()
                            .min(canvas_screen_min.x + canvas.width as f32 * zoom),
                        screen_y,
                    ),
                ],
                stroke,
            );
        }
    }

    // Highlight selected cell
    if let Some(cell_idx) = selected_cell {
        let col = cell_idx as u32 % cols;
        let row = cell_idx as u32 / cols;
        if row < rows {
            let cell_min = egui::pos2(
                canvas_screen_min.x + (col * cell_size.x) as f32 * zoom,
                canvas_screen_min.y + (row * cell_size.y) as f32 * zoom,
            );
            let cell_max = egui::pos2(
                cell_min.x + cell_size.x as f32 * zoom,
                cell_min.y + cell_size.y as f32 * zoom,
            );
            let cell_rect = egui::Rect::from_min_max(cell_min, cell_max);

            let fill = egui::Color32::from_rgba_unmultiplied(255, 200, 50, 40);
            let highlight_stroke =
                egui::Stroke::new(3.0_f32, egui::Color32::from_rgb(255, 200, 50));

            painter.rect_filled(cell_rect, 0.0, fill);
            painter.rect_stroke(cell_rect, 0.0, highlight_stroke, egui::StrokeKind::Inside);
        }
    }
}

fn draw_cell_cross(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    cell_size: glam::UVec2,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;
    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let stroke = egui::Stroke::new(
        1.5_f32,
        egui::Color32::from_rgba_unmultiplied(180, 140, 30, 200),
    );

    let cols = canvas.width / cell_size.x.max(1);
    let rows = canvas.height / cell_size.y.max(1);
    let canvas_screen_bottom = canvas_screen_min.y + canvas.height as f32 * zoom;
    let canvas_screen_right = canvas_screen_min.x + canvas.width as f32 * zoom;

    // Vertical midpoint lines (one per column, spanning that column's rows)
    for col in 0..cols {
        let pixel_x = col * cell_size.x + cell_size.x / 2;
        let screen_x = canvas_screen_min.x + pixel_x as f32 * zoom;
        if screen_x >= rect.left() && screen_x <= rect.right() {
            painter.line_segment(
                [
                    egui::pos2(screen_x, rect.top().max(canvas_screen_min.y)),
                    egui::pos2(screen_x, rect.bottom().min(canvas_screen_bottom)),
                ],
                stroke,
            );
        }
    }

    // Horizontal midpoint lines (one per row, spanning that row's columns)
    for row in 0..rows {
        let pixel_y = row * cell_size.y + cell_size.y / 2;
        let screen_y = canvas_screen_min.y + pixel_y as f32 * zoom;
        if screen_y >= rect.top() && screen_y <= rect.bottom() {
            painter.line_segment(
                [
                    egui::pos2(rect.left().max(canvas_screen_min.x), screen_y),
                    egui::pos2(rect.right().min(canvas_screen_right), screen_y),
                ],
                stroke,
            );
        }
    }
}

const AUTOTILE_LABEL_MIN_SCREEN_SIZE: f32 = 24.0;
const AUTOTILE_GUIDE_MIN_SCREEN_SIZE: f32 = 12.0;

const GUIDE_N: u8 = 0x01;
const GUIDE_NE: u8 = 0x02;
const GUIDE_E: u8 = 0x04;
const GUIDE_SE: u8 = 0x08;
const GUIDE_S: u8 = 0x10;
const GUIDE_SW: u8 = 0x20;
const GUIDE_W: u8 = 0x40;
const GUIDE_NW: u8 = 0x80;

#[allow(clippy::too_many_arguments)]
fn draw_autotile_overlay(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    cell_size: glam::UVec2,
    autotile_info: &crate::ui::sprite_editor::AutoTileSpriteInfo,
    show_labels: bool,
    show_guides: bool,
) {
    if cell_size.x == 0 || cell_size.y == 0 || (!show_labels && !show_guides) {
        return;
    }

    let cols = canvas.width / cell_size.x.max(1);
    let rows = canvas.height / cell_size.y.max(1);
    if cols == 0 || rows == 0 {
        return;
    }

    let screen_cell_size = autotile_overlay_screen_cell_size(cell_size, viewport.zoom);
    let labels_visible = show_labels && autotile_labels_visible(screen_cell_size);
    let guides_visible = show_guides && autotile_guides_visible(screen_cell_size);
    if !labels_visible && !guides_visible {
        return;
    }

    let zoom = viewport.zoom;
    let pan = viewport.pan;
    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let canvas_screen_max = egui::pos2(
        canvas_screen_min.x + canvas.width as f32 * zoom,
        canvas_screen_min.y + canvas.height as f32 * zoom,
    );
    let clip_rect = rect.intersect(egui::Rect::from_min_max(
        canvas_screen_min,
        canvas_screen_max,
    ));
    if !clip_rect.is_positive() {
        return;
    }

    let painter = painter.with_clip_rect(clip_rect);

    for row in 0..rows {
        for col in 0..cols {
            let slot_index = (row * cols + col) as usize;
            let cell_min = egui::pos2(
                canvas_screen_min.x + (col * cell_size.x) as f32 * zoom,
                canvas_screen_min.y + (row * cell_size.y) as f32 * zoom,
            );
            let cell_max = egui::pos2(
                cell_min.x + cell_size.x as f32 * zoom,
                cell_min.y + cell_size.y as f32 * zoom,
            );
            let cell_rect = egui::Rect::from_min_max(cell_min, cell_max);
            if !cell_rect.intersects(clip_rect) {
                continue;
            }

            if guides_visible {
                if let Some(guide_mask) =
                    autotile_guide_mask_for_slot(autotile_info.mode, slot_index)
                {
                    draw_autotile_guides(&painter, cell_rect, guide_mask);
                }
            }

            if labels_visible {
                if let Some(label) = autotile_label_for_slot(autotile_info.mode, slot_index) {
                    draw_autotile_label(&painter, cell_rect, label.as_ref());
                }
            }
        }
    }
}

fn autotile_overlay_screen_cell_size(cell_size: glam::UVec2, zoom: f32) -> f32 {
    (cell_size.x.min(cell_size.y) as f32 * zoom).max(0.0)
}

fn autotile_labels_visible(screen_cell_size: f32) -> bool {
    screen_cell_size >= AUTOTILE_LABEL_MIN_SCREEN_SIZE
}

fn autotile_guides_visible(screen_cell_size: f32) -> bool {
    screen_cell_size >= AUTOTILE_GUIDE_MIN_SCREEN_SIZE
}

fn autotile_label_for_slot(mode: AutoTileMode, slot_index: usize) -> Option<Cow<'static, str>> {
    match mode {
        AutoTileMode::FourBit => {
            crate::ui::sprite_editor::four_bit_visual_label_for_slot(slot_index as u8)
                .map(Cow::Borrowed)
        }
        AutoTileMode::EightBit => canonical_8bit_mask_for_slot(slot_index as u8)
            .map(|_| Cow::Owned(slot_index.to_string())),
    }
}

fn autotile_guide_mask_for_slot(mode: AutoTileMode, slot_index: usize) -> Option<u8> {
    match mode {
        AutoTileMode::FourBit => {
            if slot_index >= 16 {
                return None;
            }
            let neighbor_mask =
                crate::ui::sprite_editor::four_bit_mask_for_visual_slot(slot_index as u8);
            let mut guide_mask = 0u8;
            if neighbor_mask & 0x01 != 0 {
                guide_mask |= GUIDE_N;
            }
            if neighbor_mask & 0x02 != 0 {
                guide_mask |= GUIDE_E;
            }
            if neighbor_mask & 0x04 != 0 {
                guide_mask |= GUIDE_S;
            }
            if neighbor_mask & 0x08 != 0 {
                guide_mask |= GUIDE_W;
            }
            Some(guide_mask)
        }
        AutoTileMode::EightBit => canonical_8bit_mask_for_slot(slot_index as u8),
    }
}

fn draw_autotile_label(painter: &egui::Painter, cell_rect: egui::Rect, label: &str) {
    let font_size = (cell_rect.width().min(cell_rect.height()) * 0.35).clamp(10.0, 18.0);
    let font_id = egui::FontId::monospace(font_size);
    let shadow_pos = cell_rect.center() + egui::vec2(1.0, 1.0);
    painter.text(
        shadow_pos,
        egui::Align2::CENTER_CENTER,
        label,
        font_id.clone(),
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 220),
    );
    painter.text(
        cell_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_id,
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 235),
    );
}

fn draw_autotile_guides(painter: &egui::Painter, cell_rect: egui::Rect, guide_mask: u8) {
    let min_dim = cell_rect.width().min(cell_rect.height());
    let edge_inset = (min_dim * 0.06).clamp(0.75, 2.5);
    let edge_shadow = egui::Stroke::new(
        (min_dim * 0.14).clamp(2.5, 5.0),
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 35),
    );
    let edge_stroke = egui::Stroke::new(
        (min_dim * 0.085).clamp(2.0, 3.5),
        egui::Color32::from_rgba_unmultiplied(255, 222, 120, 125),
    );
    let corner_radius = (min_dim * 0.055).clamp(1.5, 3.5);
    let corner_fill = egui::Color32::from_rgba_unmultiplied(255, 222, 120, 95);

    for edge in [GUIDE_N, GUIDE_E, GUIDE_S, GUIDE_W] {
        if guide_mask & edge == 0 {
            continue;
        }
        let [start, end] = autotile_edge_highlight_segment(cell_rect, edge, edge_inset);
        painter.line_segment([start, end], edge_shadow);
        painter.line_segment([start, end], edge_stroke);
    }

    for corner in [GUIDE_NE, GUIDE_SE, GUIDE_SW, GUIDE_NW] {
        if guide_mask & corner == 0 {
            continue;
        }
        let center = autotile_corner_highlight_center(cell_rect, corner, edge_inset);
        painter.circle_filled(center, corner_radius, corner_fill);
    }
}

fn autotile_edge_highlight_segment(cell_rect: egui::Rect, edge: u8, inset: f32) -> [egui::Pos2; 2] {
    match edge {
        GUIDE_N => [
            egui::pos2(cell_rect.left(), cell_rect.top() + inset),
            egui::pos2(cell_rect.right(), cell_rect.top() + inset),
        ],
        GUIDE_E => [
            egui::pos2(cell_rect.right() - inset, cell_rect.top()),
            egui::pos2(cell_rect.right() - inset, cell_rect.bottom()),
        ],
        GUIDE_S => [
            egui::pos2(cell_rect.left(), cell_rect.bottom() - inset),
            egui::pos2(cell_rect.right(), cell_rect.bottom() - inset),
        ],
        GUIDE_W => [
            egui::pos2(cell_rect.left() + inset, cell_rect.top()),
            egui::pos2(cell_rect.left() + inset, cell_rect.bottom()),
        ],
        _ => [cell_rect.center(), cell_rect.center()],
    }
}

fn autotile_corner_highlight_center(cell_rect: egui::Rect, corner: u8, inset: f32) -> egui::Pos2 {
    match corner {
        GUIDE_NE => egui::pos2(cell_rect.right() - inset, cell_rect.top() + inset),
        GUIDE_SE => egui::pos2(cell_rect.right() - inset, cell_rect.bottom() - inset),
        GUIDE_SW => egui::pos2(cell_rect.left() + inset, cell_rect.bottom() - inset),
        GUIDE_NW => egui::pos2(cell_rect.left() + inset, cell_rect.top() + inset),
        _ => cell_rect.center(),
    }
}

fn draw_selection_mask(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    selection: &SelectionMask,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;

    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(100, 150, 255));

    for y in 0..selection.height {
        for x in 0..selection.width {
            if !selection.is_selected(x, y) {
                continue;
            }

            let pixel_min = egui::pos2(
                canvas_screen_min.x + x as f32 * zoom,
                canvas_screen_min.y + y as f32 * zoom,
            );
            let pixel_max = egui::pos2(pixel_min.x + zoom, pixel_min.y + zoom);

            if y == 0 || !selection.is_selected(x, y - 1) {
                painter.line_segment(
                    [
                        egui::pos2(pixel_min.x, pixel_min.y),
                        egui::pos2(pixel_max.x, pixel_min.y),
                    ],
                    stroke,
                );
            }
            if y + 1 >= selection.height || !selection.is_selected(x, y + 1) {
                painter.line_segment(
                    [
                        egui::pos2(pixel_min.x, pixel_max.y),
                        egui::pos2(pixel_max.x, pixel_max.y),
                    ],
                    stroke,
                );
            }
            if x == 0 || !selection.is_selected(x - 1, y) {
                painter.line_segment(
                    [
                        egui::pos2(pixel_min.x, pixel_min.y),
                        egui::pos2(pixel_min.x, pixel_max.y),
                    ],
                    stroke,
                );
            }
            if x + 1 >= selection.width || !selection.is_selected(x + 1, y) {
                painter.line_segment(
                    [
                        egui::pos2(pixel_max.x, pixel_min.y),
                        egui::pos2(pixel_max.x, pixel_max.y),
                    ],
                    stroke,
                );
            }
        }
    }
}

fn draw_symmetry_guides(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    horizontal: bool,
    vertical: bool,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;
    let canvas_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let stroke = egui::Stroke::new(
        1.0_f32,
        egui::Color32::from_rgba_unmultiplied(255, 100, 100, 160),
    );

    if horizontal {
        let mid_x = canvas_min.x + (canvas.width as f32 / 2.0) * zoom;
        let top = canvas_min.y.max(rect.top());
        let bottom = (canvas_min.y + canvas.height as f32 * zoom).min(rect.bottom());
        painter.line_segment([egui::pos2(mid_x, top), egui::pos2(mid_x, bottom)], stroke);
    }
    if vertical {
        let mid_y = canvas_min.y + (canvas.height as f32 / 2.0) * zoom;
        let left = canvas_min.x.max(rect.left());
        let right = (canvas_min.x + canvas.width as f32 * zoom).min(rect.right());
        painter.line_segment([egui::pos2(left, mid_y), egui::pos2(right, mid_y)], stroke);
    }
}

fn draw_floating_selection(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    floating: &FloatingSelection,
    texture: Option<egui::TextureId>,
) {
    let zoom = viewport.zoom;
    let pan = viewport.pan;
    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));

    let display = floating.display_size();
    draw_floating_pixels(painter, canvas_screen_min, zoom, floating, display, texture);

    if floating.resize_size.is_some() {
        draw_resize_rect_border(painter, canvas_screen_min, zoom, floating, display);
    } else {
        let mask_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(100, 150, 255));
        draw_offset_mask_border(painter, canvas_screen_min, zoom, floating, mask_stroke);
    }

    draw_resize_handles(painter, canvas_screen_min, zoom, floating, display);
}

fn draw_floating_pixels(
    painter: &egui::Painter,
    canvas_screen_min: egui::Pos2,
    zoom: f32,
    floating: &FloatingSelection,
    display: glam::UVec2,
    texture: Option<egui::TextureId>,
) {
    let tl = egui::pos2(
        canvas_screen_min.x + floating.offset.x as f32 * zoom,
        canvas_screen_min.y + floating.offset.y as f32 * zoom,
    );
    let size = egui::vec2(display.x as f32 * zoom, display.y as f32 * zoom);
    let dest = egui::Rect::from_min_size(tl, size);

    if let Some(texture_id) = texture {
        // Fast path: one GPU blit instead of O(W×H) rect_filled calls.
        let tint = if floating.origin.is_paste_preview() {
            egui::Color32::from_white_alpha(160)
        } else {
            egui::Color32::WHITE
        };
        let full_uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(texture_id, dest, full_uv, tint);
        return;
    }

    // Fallback per-pixel path (used when texture isn't ready yet)
    let src_w = floating.pixels.width;
    let src_h = floating.pixels.height;
    let pixel_w = display.x as f32 / src_w as f32 * zoom;
    let pixel_h = display.y as f32 / src_h as f32 * zoom;
    for sy in 0..src_h {
        for sx in 0..src_w {
            let Some(color) = floating.pixels.get_pixel(sx, sy) else {
                continue;
            };
            if color.a == 0 {
                continue;
            }
            let px = canvas_screen_min.x
                + (floating.offset.x as f32 + sx as f32 * pixel_w / zoom) * zoom;
            let py = canvas_screen_min.y
                + (floating.offset.y as f32 + sy as f32 * pixel_h / zoom) * zoom;
            painter.rect_filled(
                egui::Rect::from_min_size(egui::pos2(px, py), egui::vec2(pixel_w, pixel_h)),
                0.0,
                floating_preview_color(color, &floating.origin),
            );
        }
    }
}

fn floating_preview_color(color: PixelColor, origin: &FloatingOrigin) -> egui::Color32 {
    if !origin.is_paste_preview() {
        return color.to_color32();
    }

    let alpha = ((u16::from(color.a) * 160) / 255) as u8;
    egui::Color32::from_rgba_unmultiplied(color.r, color.g, color.b, alpha)
}

/// Draw a simple rectangle border around the floating selection at its display size.
/// Used when the selection has been resized (per-pixel mask edges would be misleading).
fn draw_resize_rect_border(
    painter: &egui::Painter,
    canvas_screen_min: egui::Pos2,
    zoom: f32,
    floating: &FloatingSelection,
    display: glam::UVec2,
) {
    let stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(100, 150, 255));
    let tl = egui::pos2(
        canvas_screen_min.x + floating.offset.x as f32 * zoom,
        canvas_screen_min.y + floating.offset.y as f32 * zoom,
    );
    let br = egui::pos2(
        tl.x + display.x as f32 * zoom,
        tl.y + display.y as f32 * zoom,
    );
    let r = egui::Rect::from_min_max(tl, br);
    painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Inside);
}

fn draw_offset_mask_border(
    painter: &egui::Painter,
    canvas_screen_min: egui::Pos2,
    zoom: f32,
    floating: &FloatingSelection,
    stroke: egui::Stroke,
) {
    let mask = &floating.mask;
    for y in 0..mask.height {
        for x in 0..mask.width {
            if !mask.is_selected(x, y) {
                continue;
            }
            let sx = canvas_screen_min.x + (floating.offset.x + x as i32) as f32 * zoom;
            let sy = canvas_screen_min.y + (floating.offset.y + y as i32) as f32 * zoom;
            let p_min = egui::pos2(sx, sy);
            let p_max = egui::pos2(sx + zoom, sy + zoom);

            if y == 0 || !mask.is_selected(x, y - 1) {
                painter.line_segment(
                    [egui::pos2(p_min.x, p_min.y), egui::pos2(p_max.x, p_min.y)],
                    stroke,
                );
            }
            if y + 1 >= mask.height || !mask.is_selected(x, y + 1) {
                painter.line_segment(
                    [egui::pos2(p_min.x, p_max.y), egui::pos2(p_max.x, p_max.y)],
                    stroke,
                );
            }
            if x == 0 || !mask.is_selected(x - 1, y) {
                painter.line_segment(
                    [egui::pos2(p_min.x, p_min.y), egui::pos2(p_min.x, p_max.y)],
                    stroke,
                );
            }
            if x + 1 >= mask.width || !mask.is_selected(x + 1, y) {
                painter.line_segment(
                    [egui::pos2(p_max.x, p_min.y), egui::pos2(p_max.x, p_max.y)],
                    stroke,
                );
            }
        }
    }
}

/// Draw small square handles at the four corners of the floating selection.
fn draw_resize_handles(
    painter: &egui::Painter,
    canvas_screen_min: egui::Pos2,
    zoom: f32,
    floating: &FloatingSelection,
    display: glam::UVec2,
) {
    let tl = egui::pos2(
        canvas_screen_min.x + floating.offset.x as f32 * zoom,
        canvas_screen_min.y + floating.offset.y as f32 * zoom,
    );
    let br = egui::pos2(
        tl.x + display.x as f32 * zoom,
        tl.y + display.y as f32 * zoom,
    );

    let handle_half = 4.5_f32;
    let fill = egui::Color32::WHITE;
    let outline = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 40, 40));

    for pos in [tl, egui::pos2(br.x, tl.y), egui::pos2(tl.x, br.y), br] {
        let r = egui::Rect::from_center_size(pos, egui::vec2(handle_half * 2.0, handle_half * 2.0));
        painter.rect_filled(r, 0.0, fill);
        painter.rect_stroke(r, 0.0, outline, egui::StrokeKind::Inside);
    }
}

#[cfg_attr(not(test), allow(dead_code))]
fn hovered_pixel_screen_rect(
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    cursor_canvas_pos: Option<glam::IVec2>,
) -> Option<egui::Rect> {
    let pos = cursor_canvas_pos?;
    if pos.x < 0 || pos.y < 0 || pos.x >= canvas.width as i32 || pos.y >= canvas.height as i32 {
        return None;
    }

    let zoom = viewport.zoom;
    let pan = viewport.pan;
    let min = egui::pos2(
        rect.left() + (pos.x as f32 - pan.x) * zoom,
        rect.top() + (pos.y as f32 - pan.y) * zoom,
    );
    let pixel_rect = egui::Rect::from_min_size(min, egui::vec2(zoom, zoom));
    let clipped = pixel_rect.intersect(rect);
    if clipped.is_positive() {
        Some(clipped)
    } else {
        None
    }
}

fn draw_hovered_pixel_highlight(
    painter: &egui::Painter,
    rect: egui::Rect,
    viewport: &SpriteCanvasViewport,
    canvas: &SpriteCanvas,
    cursor_canvas_pos: Option<glam::IVec2>,
    brush_size: u32,
    tool: SpriteEditorTool,
) {
    let pos = match cursor_canvas_pos {
        Some(p)
            if p.x >= 0 && p.y >= 0 && p.x < canvas.width as i32 && p.y < canvas.height as i32 =>
        {
            p
        }
        _ => return,
    };

    let zoom = viewport.zoom;
    let pan = viewport.pan;

    let pixel_rect = if uses_brush_size(tool) && brush_size > 1 {
        let radius = ((brush_size - 1) / 2) as i32;
        let top_left_canvas = glam::IVec2::new(pos.x - radius, pos.y - radius);
        let min = egui::pos2(
            rect.left() + (top_left_canvas.x as f32 - pan.x) * zoom,
            rect.top() + (top_left_canvas.y as f32 - pan.y) * zoom,
        );
        egui::Rect::from_min_size(
            min,
            egui::vec2(brush_size as f32 * zoom, brush_size as f32 * zoom),
        )
    } else {
        let min = egui::pos2(
            rect.left() + (pos.x as f32 - pan.x) * zoom,
            rect.top() + (pos.y as f32 - pan.y) * zoom,
        );
        egui::Rect::from_min_size(min, egui::vec2(zoom, zoom))
    };

    let clipped = pixel_rect.intersect(rect);
    if !clipped.is_positive() {
        return;
    }

    let fill = egui::Color32::from_rgba_unmultiplied(90, 160, 255, 70);
    let stroke = egui::Stroke::new(
        1.0_f32,
        egui::Color32::from_rgba_unmultiplied(120, 190, 255, 220),
    );
    painter.rect_filled(clipped, 0.0, fill);
    painter.rect_stroke(pixel_rect, 0.0, stroke, egui::StrokeKind::Outside);
}

/// Returns true for tools where the cursor footprint matches the brush size.
fn uses_brush_size(tool: SpriteEditorTool) -> bool {
    matches!(
        tool,
        SpriteEditorTool::Brush
            | SpriteEditorTool::Eraser
            | SpriteEditorTool::Line
            | SpriteEditorTool::Rectangle
            | SpriteEditorTool::Ellipse
    )
}

fn render_status_bar(ui: &mut egui::Ui, ui_state: &EditorUI) {
    ui.horizontal(|ui| {
        if let Some(pos) = crate::ui::editor_context::sprite_state(ui_state)
            .active()
            .cursor_canvas_pos
        {
            ui.label(format!("Cursor: {}, {}", pos.x, pos.y));
        } else {
            ui.label("Cursor: -, -");
        }

        ui.separator();

        if let Some((w, h)) = crate::ui::editor_context::sprite_state(ui_state).canvas_dimensions()
        {
            ui.label(format!("Canvas: {}x{}", w, h));
        }

        ui.separator();

        ui.label(format!(
            "Zoom: {}x",
            crate::ui::editor_context::sprite_state(ui_state)
                .active()
                .viewport
                .zoom as i32
        ));

        ui.separator();

        if crate::ui::editor_context::sprite_state(ui_state)
            .active()
            .dirty
        {
            ui.label("*Modified");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::editor_ui::PixelColor;

    #[test]
    fn hovered_pixel_screen_rect_returns_none_for_out_of_bounds_cursor() {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 100.0));
        let viewport = SpriteCanvasViewport::default();
        let canvas = SpriteCanvas::new(8, 8);

        assert!(
            hovered_pixel_screen_rect(rect, &viewport, &canvas, Some(glam::IVec2::new(-1, 0)))
                .is_none()
        );
        assert!(
            hovered_pixel_screen_rect(rect, &viewport, &canvas, Some(glam::IVec2::new(8, 0)))
                .is_none()
        );
        assert!(hovered_pixel_screen_rect(rect, &viewport, &canvas, None).is_none());
    }

    #[test]
    fn hovered_pixel_screen_rect_maps_canvas_pixel_to_screen_rect() {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(200.0, 200.0));
        let viewport = SpriteCanvasViewport {
            zoom: 4.0,
            pan: glam::Vec2::new(1.0, 2.0),
            ..Default::default()
        };
        let canvas = SpriteCanvas::new(8, 8);

        let pixel_rect =
            hovered_pixel_screen_rect(rect, &viewport, &canvas, Some(glam::IVec2::new(3, 5)))
                .unwrap();

        assert_eq!(pixel_rect.min, egui::pos2(18.0, 32.0));
        assert_eq!(pixel_rect.max, egui::pos2(22.0, 36.0));
    }

    #[test]
    fn canvas_display_pixels_recolors_canonical_indexed_shades_with_selected_palette() {
        let canvas =
            SpriteCanvas::from_rgba(2, 1, vec![0x00, 0x00, 0x00, 0xFF, 0xAA, 0xAA, 0xAA, 0x80])
                .unwrap();
        let palette = Palette::new(
            toki_core::palette::PaletteSize::Pal4,
            vec![
                [10, 20, 30, 255],
                [40, 50, 60, 255],
                [70, 80, 90, 255],
                [100, 110, 120, 255],
            ],
        )
        .unwrap();
        let palettes = std::collections::BTreeMap::from([("preview".to_string(), palette.clone())]);
        let settings = toki_core::indexed_presentation::IndexedPresentationSettings::default();
        let preview_image = DecodedImage {
            width: canvas.width,
            height: canvas.height,
            data: canvas.pixels().to_vec(),
        };

        let materialized = toki_core::indexed_presentation::materialize_indexed_image(
            &preview_image,
            "sprite_editor_canvas_test",
            ColorMode::PaletteIndexed,
            &palettes,
            &settings,
            toki_core::indexed_presentation::IndexedImageMaterialization {
                local_override: None,
                asset_palette: Some("preview"),
                apply_post_process: false,
            },
        )
        .expect("preview image should materialize");

        assert_eq!(
            materialized.image.data,
            vec![10, 20, 30, 255, 70, 80, 90, 128]
        );
    }

    #[test]
    fn canvas_display_pixels_rejects_noncanonical_indexed_pixels() {
        let canvas = SpriteCanvas::filled(1, 1, PixelColor::rgb(12, 34, 56));
        let palette = Palette::new(
            toki_core::palette::PaletteSize::Pal4,
            vec![[1, 2, 3, 255]; 4],
        )
        .unwrap();
        let palettes = std::collections::BTreeMap::from([("preview".to_string(), palette.clone())]);
        let settings = toki_core::indexed_presentation::IndexedPresentationSettings::default();
        let preview_image = DecodedImage {
            width: canvas.width,
            height: canvas.height,
            data: canvas.pixels().to_vec(),
        };

        let error = toki_core::indexed_presentation::materialize_indexed_image(
            &preview_image,
            "sprite_editor_canvas_test",
            ColorMode::PaletteIndexed,
            &palettes,
            &settings,
            toki_core::indexed_presentation::IndexedImageMaterialization {
                local_override: None,
                asset_palette: Some("preview"),
                apply_post_process: false,
            },
        )
        .expect_err("non-canonical indexed colors should be rejected");

        assert!(error.contains("invalid colors"));
    }

    #[test]
    fn canvas_display_pixels_runtime_preview_prefers_project_palette_override() {
        let canvas = SpriteCanvas::from_rgba(1, 1, vec![0x00, 0x00, 0x00, 0xFF]).expect("canvas");
        let mut palettes = std::collections::BTreeMap::new();
        palettes.insert(
            "authored".to_string(),
            Palette::new(
                toki_core::palette::PaletteSize::Pal4,
                vec![[10, 20, 30, 255]; 4],
            )
            .unwrap(),
        );
        palettes.insert(
            "override".to_string(),
            Palette::new(
                toki_core::palette::PaletteSize::Pal4,
                vec![[40, 50, 60, 255]; 4],
            )
            .unwrap(),
        );
        let settings = toki_core::indexed_presentation::IndexedPresentationSettings {
            indexed_palette_override: Some("override".to_string()),
            ..Default::default()
        };
        let preview_image = DecodedImage {
            width: canvas.width,
            height: canvas.height,
            data: canvas.pixels().to_vec(),
        };

        let materialized = toki_core::indexed_presentation::materialize_indexed_image(
            &preview_image,
            "sprite_editor_canvas_test",
            ColorMode::PaletteIndexed,
            &palettes,
            &settings,
            toki_core::indexed_presentation::IndexedImageMaterialization {
                local_override: None,
                asset_palette: Some("authored"),
                apply_post_process: true,
            },
        )
        .expect("preview image should materialize");

        assert_eq!(materialized.image.data[..4], [40, 50, 60, 255]);
    }

    #[test]
    fn floating_preview_color_keeps_full_alpha_for_lifted_selection() {
        let color = PixelColor::new(10, 20, 30, 200);
        let origin = FloatingOrigin::SelectionLift {
            selection_before_float: SelectionMask::new(1, 1),
        };

        assert_eq!(
            floating_preview_color(color, &origin),
            egui::Color32::from_rgba_unmultiplied(10, 20, 30, 200)
        );
    }

    #[test]
    fn floating_preview_color_reduces_alpha_for_paste_preview() {
        let color = PixelColor::new(10, 20, 30, 200);
        let origin = FloatingOrigin::PastePreview {
            selection_before_float: None,
        };

        assert_eq!(
            floating_preview_color(color, &origin),
            egui::Color32::from_rgba_unmultiplied(10, 20, 30, 125)
        );
    }

    #[test]
    fn checkerboard_color_is_locked_to_canvas_pixel_parity() {
        let light = egui::Color32::from_gray(220);
        let dark = egui::Color32::from_gray(180);

        assert_eq!(checkerboard_color_for_pixel(0, 0, light, dark), light);
        assert_eq!(checkerboard_color_for_pixel(1, 0, light, dark), dark);
        assert_eq!(checkerboard_color_for_pixel(0, 1, light, dark), dark);
        assert_eq!(checkerboard_color_for_pixel(1, 1, light, dark), light);
        assert_eq!(checkerboard_color_for_pixel(5, 7, light, dark), light);
        assert_eq!(checkerboard_color_for_pixel(6, 7, light, dark), dark);
    }

    #[test]
    fn autotile_overlay_visibility_thresholds_use_on_screen_cell_size() {
        let cell_size = glam::UVec2::new(8, 8);

        assert!(!autotile_labels_visible(autotile_overlay_screen_cell_size(
            cell_size, 2.0
        )));
        assert!(autotile_labels_visible(autotile_overlay_screen_cell_size(
            cell_size, 3.0
        )));

        assert!(!autotile_guides_visible(autotile_overlay_screen_cell_size(
            cell_size, 1.0
        )));
        assert!(autotile_guides_visible(autotile_overlay_screen_cell_size(
            cell_size, 1.5
        )));
    }

    #[test]
    fn four_bit_autotile_guide_mask_follows_runtime_neighbor_bits() {
        assert_eq!(
            autotile_guide_mask_for_slot(AutoTileMode::FourBit, 0),
            Some(GUIDE_E | GUIDE_S)
        );
        assert_eq!(
            autotile_guide_mask_for_slot(AutoTileMode::FourBit, 5),
            Some(GUIDE_N | GUIDE_E | GUIDE_S | GUIDE_W)
        );
        assert_eq!(
            autotile_guide_mask_for_slot(AutoTileMode::FourBit, 15),
            Some(0)
        );
        assert_eq!(
            autotile_guide_mask_for_slot(AutoTileMode::FourBit, 16),
            None
        );
    }

    #[test]
    fn eight_bit_autotile_guide_mask_matches_canonical_slot_mask() {
        for slot in 0..47usize {
            assert_eq!(
                autotile_guide_mask_for_slot(AutoTileMode::EightBit, slot),
                canonical_8bit_mask_for_slot(slot as u8)
            );
        }

        assert_eq!(
            autotile_guide_mask_for_slot(AutoTileMode::EightBit, 47),
            None
        );
    }

    #[test]
    fn autotile_edge_highlight_segment_hugs_requested_edge() {
        let rect = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(42.0, 52.0));
        let north = autotile_edge_highlight_segment(rect, GUIDE_N, 2.0);
        let east = autotile_edge_highlight_segment(rect, GUIDE_E, 3.0);

        assert_eq!(north[0], egui::pos2(10.0, 22.0));
        assert_eq!(north[1], egui::pos2(42.0, 22.0));
        assert_eq!(east[0], egui::pos2(39.0, 20.0));
        assert_eq!(east[1], egui::pos2(39.0, 52.0));
    }

    #[test]
    fn autotile_corner_highlight_center_hugs_requested_corner() {
        let rect = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(42.0, 52.0));
        let ne = autotile_corner_highlight_center(rect, GUIDE_NE, 2.5);
        let sw = autotile_corner_highlight_center(rect, GUIDE_SW, 3.0);

        assert_eq!(ne, egui::pos2(39.5, 22.5));
        assert_eq!(sw, egui::pos2(13.0, 49.0));
    }
}

#[test]
fn one_sprite_shortcut_only_undoes_one_stroke_when_the_canvas_draws() {
    use crate::{
        editor_services::commands,
        ui::{editor_context::sprite_state_mut, editor_ui::CenterPanelTab},
    };
    let mut editor = EditorUI::new();
    editor.set_active_tab(CenterPanelTab::SpriteEditor);
    let sprite = sprite_state_mut(&mut editor);
    sprite.new_canvas(4, 4);
    let red = PixelColor::rgb(255, 0, 0);
    for color in [red, PixelColor::rgb(0, 0, 255)] {
        let before = sprite.active().canvas.clone().unwrap();
        sprite
            .active_mut()
            .canvas
            .as_mut()
            .unwrap()
            .set_pixel(0, 0, color);
        sprite.push_undo_state(before);
    }
    // The window handler has already dispatched this same Ctrl+Z to the active editor.
    assert!(commands::undo(&mut editor, None));
    let modifiers = egui::Modifiers::CTRL;
    let input = egui::RawInput {
        modifiers,
        events: vec![egui::Event::Key {
            key: egui::Key::Z,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }],
        ..Default::default()
    };
    let ctx = egui::Context::default();
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            render_canvas_viewport(ui, &mut editor, ctx, None, None);
        });
    });
    let sprite = sprite_state_mut(&mut editor);
    assert_eq!(
        sprite.active().canvas.as_ref().unwrap().get_pixel(0, 0),
        Some(red)
    );
    assert!(sprite.active().history.can_undo() && sprite.active().history.can_redo());
}
