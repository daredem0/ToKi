//! Atlas grid for frame selection.

use crate::ui::EditorUI;

struct AtlasGridGeometry {
    rect: egui::Rect,
    canvas_screen_min: egui::Pos2,
    canvas_screen_max: egui::Pos2,
    cell_w: u32,
    cell_h: u32,
    cols: u32,
    rows: u32,
    zoom: f32,
}

pub fn render_atlas_grid(
    ui: &mut egui::Ui,
    ui_state: &mut EditorUI,
    ctx: &egui::Context,
    renderer: Option<&mut crate::rendering::WindowRenderer>,
) {
    let atlas_name = crate::ui::editor_context::animation_state(ui_state)
        .authoring
        .atlas_name
        .clone();
    if atlas_name.is_empty() {
        ui.label("No animation source selected. Select a source first.");

        // Source selector
        ui.horizontal(|ui| {
            ui.label("Source:");
            let mut atlas = crate::ui::editor_context::animation_state_mut(ui_state)
                .authoring
                .atlas_name
                .clone();
            if ui.text_edit_singleline(&mut atlas).changed() {
                crate::ui::editor_context::animation_state_mut(ui_state)
                    .authoring
                    .atlas_name = atlas;
                crate::ui::editor_context::animation_state_mut(ui_state)
                    .authoring
                    .dirty = true;
            }
        });
        return;
    }

    // Ensure atlas texture is loaded
    ensure_atlas_texture(ui_state, ctx, renderer);

    let atlas_state = crate::ui::editor_context::animation_state(ui_state);
    let Some(texture_id) = atlas_state.atlas_texture else {
        ui.label("Loading atlas...");
        return;
    };

    let Some((cell_w, cell_h)) = atlas_state.atlas_cell_size else {
        ui.label("Atlas metadata missing");
        return;
    };

    let Some((img_w, img_h)) = atlas_state.atlas_image_size else {
        ui.label("Atlas image not loaded");
        return;
    };

    // Calculate grid dimensions
    let cols = img_w / cell_w;
    let rows = img_h / cell_h;
    crate::ui::editor_context::animation_state_mut(ui_state).atlas_grid_size = Some((cols, rows));
    let has_selected_clip = crate::ui::editor_context::animation_state(ui_state)
        .authoring
        .selected_clip_index
        .is_some();

    // Zoom controls
    ui.horizontal(|ui| {
        ui.label("Zoom:");
        if ui.button("-").clicked() {
            crate::ui::editor_context::animation_state_mut(ui_state)
                .atlas_viewport
                .zoom_out();
        }
        ui.label(format!(
            "{:.1}x",
            crate::ui::editor_context::animation_state(ui_state)
                .atlas_viewport
                .zoom
        ));
        if ui.button("+").clicked() {
            crate::ui::editor_context::animation_state_mut(ui_state)
                .atlas_viewport
                .zoom_in();
        }
        ui.separator();
        ui.label("Click cells to add frames to clip");
    });

    // Allocate viewport area - use all remaining space
    let available_size = ui.available_size();
    let viewport_height = available_size.y.max(100.0);
    let viewport_width = available_size.x.max(100.0);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(viewport_width, viewport_height),
        egui::Sense::click_and_drag(),
    );

    // Handle pan with drag
    if response.dragged_by(egui::PointerButton::Primary)
        || response.dragged_by(egui::PointerButton::Middle)
    {
        let delta = response.drag_delta();
        ui_state
            .animation_editor_context_mut()
            .animation
            .atlas_viewport
            .pan_by(glam::Vec2::new(delta.x, delta.y));
    }

    // Handle scroll zoom
    if response.hovered() {
        let scroll_delta = ui.input(|input| input.smooth_scroll_delta.y);
        if scroll_delta != 0.0 {
            if scroll_delta > 0.0 {
                crate::ui::editor_context::animation_state_mut(ui_state)
                    .atlas_viewport
                    .zoom_in();
            } else {
                crate::ui::editor_context::animation_state_mut(ui_state)
                    .atlas_viewport
                    .zoom_out();
            }
        }

        // Handle +/- keys for zoom
        if ui.input(|i| i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals)) {
            crate::ui::editor_context::animation_state_mut(ui_state)
                .atlas_viewport
                .zoom_in();
        }
        if ui.input(|i| i.key_pressed(egui::Key::Minus)) {
            crate::ui::editor_context::animation_state_mut(ui_state)
                .atlas_viewport
                .zoom_out();
        }
    }

    // Update cursor position
    let cursor_canvas_pos = response.hover_pos().map(|hover_pos| {
        let canvas_pos = ui_state
            .animation_editor_context()
            .animation
            .atlas_viewport
            .screen_to_canvas(glam::Vec2::new(hover_pos.x, hover_pos.y), rect);
        glam::IVec2::new(canvas_pos.x.floor() as i32, canvas_pos.y.floor() as i32)
    });
    crate::ui::editor_context::animation_state_mut(ui_state)
        .atlas_viewport
        .cursor_canvas_pos = cursor_canvas_pos;

    // Draw background
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, egui::Color32::from_gray(40));

    // Draw atlas texture
    let zoom = crate::ui::editor_context::animation_state(ui_state)
        .atlas_viewport
        .zoom;
    let pan = crate::ui::editor_context::animation_state(ui_state)
        .atlas_viewport
        .pan;

    let canvas_screen_min = egui::pos2(rect.left() + (-pan.x * zoom), rect.top() + (-pan.y * zoom));
    let canvas_screen_max = egui::pos2(
        canvas_screen_min.x + img_w as f32 * zoom,
        canvas_screen_min.y + img_h as f32 * zoom,
    );
    let canvas_screen_rect = egui::Rect::from_min_max(canvas_screen_min, canvas_screen_max);
    let geometry = AtlasGridGeometry {
        rect,
        canvas_screen_min,
        canvas_screen_max,
        cell_w,
        cell_h,
        cols,
        rows,
        zoom,
    };

    // Draw the atlas image
    painter.image(
        texture_id,
        canvas_screen_rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );

    // Draw cell grid overlay
    draw_cell_grid(&painter, &geometry);

    // Highlight cells that are in the current clip
    highlight_clip_frames(ui_state, &painter, &geometry);

    // Highlight hovered cell and handle clicks
    let add_frame = handle_cell_interaction(
        ui_state,
        &painter,
        &response,
        cursor_canvas_pos,
        &geometry,
        has_selected_clip,
    );

    // Apply deferred add
    if let Some((col, row)) = add_frame {
        crate::ui::editor_context::animation_state_mut(ui_state)
            .authoring
            .add_frame_to_selected(col, row);
    }

    // Draw canvas border
    painter.rect_stroke(
        canvas_screen_rect,
        0.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_gray(100)),
        egui::StrokeKind::Outside,
    );
}

fn draw_cell_grid(painter: &egui::Painter, geometry: &AtlasGridGeometry) {
    let grid_stroke = egui::Stroke::new(
        1.0_f32,
        egui::Color32::from_rgba_unmultiplied(255, 200, 50, 150),
    );

    // Vertical lines
    for col in 0..=geometry.cols {
        let x = geometry.canvas_screen_min.x + (col * geometry.cell_w) as f32 * geometry.zoom;
        if x >= geometry.rect.left() && x <= geometry.rect.right() {
            painter.line_segment(
                [
                    egui::pos2(x, geometry.rect.top().max(geometry.canvas_screen_min.y)),
                    egui::pos2(x, geometry.rect.bottom().min(geometry.canvas_screen_max.y)),
                ],
                grid_stroke,
            );
        }
    }

    // Horizontal lines
    for row in 0..=geometry.rows {
        let y = geometry.canvas_screen_min.y + (row * geometry.cell_h) as f32 * geometry.zoom;
        if y >= geometry.rect.top() && y <= geometry.rect.bottom() {
            painter.line_segment(
                [
                    egui::pos2(geometry.rect.left().max(geometry.canvas_screen_min.x), y),
                    egui::pos2(geometry.rect.right().min(geometry.canvas_screen_max.x), y),
                ],
                grid_stroke,
            );
        }
    }
}

fn highlight_clip_frames(
    ui_state: &EditorUI,
    painter: &egui::Painter,
    geometry: &AtlasGridGeometry,
) {
    if let Some(clip) = crate::ui::editor_context::animation_state(ui_state)
        .authoring
        .selected_clip()
    {
        for frame in &clip.frames {
            let col = frame.position[0];
            let row = frame.position[1];
            if col < geometry.cols && row < geometry.rows {
                let cell_min = egui::pos2(
                    geometry.canvas_screen_min.x + (col * geometry.cell_w) as f32 * geometry.zoom,
                    geometry.canvas_screen_min.y + (row * geometry.cell_h) as f32 * geometry.zoom,
                );
                let cell_max = egui::pos2(
                    cell_min.x + geometry.cell_w as f32 * geometry.zoom,
                    cell_min.y + geometry.cell_h as f32 * geometry.zoom,
                );
                let cell_rect = egui::Rect::from_min_max(cell_min, cell_max);
                painter.rect_filled(
                    cell_rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(100, 200, 100, 80),
                );
            }
        }
    }
}

fn handle_cell_interaction(
    _ui_state: &EditorUI,
    painter: &egui::Painter,
    response: &egui::Response,
    cursor_canvas_pos: Option<glam::IVec2>,
    geometry: &AtlasGridGeometry,
    has_selected_clip: bool,
) -> Option<(u32, u32)> {
    let mut add_frame: Option<(u32, u32)> = None;

    if let Some(canvas_pos) = cursor_canvas_pos {
        if canvas_pos.x >= 0 && canvas_pos.y >= 0 {
            let col = (canvas_pos.x as u32) / geometry.cell_w;
            let row = (canvas_pos.y as u32) / geometry.cell_h;
            if col < geometry.cols && row < geometry.rows {
                let cell_min = egui::pos2(
                    geometry.canvas_screen_min.x + (col * geometry.cell_w) as f32 * geometry.zoom,
                    geometry.canvas_screen_min.y + (row * geometry.cell_h) as f32 * geometry.zoom,
                );
                let cell_max = egui::pos2(
                    cell_min.x + geometry.cell_w as f32 * geometry.zoom,
                    cell_min.y + geometry.cell_h as f32 * geometry.zoom,
                );
                let cell_rect = egui::Rect::from_min_max(cell_min, cell_max);

                // Highlight on hover
                if has_selected_clip {
                    painter.rect_stroke(
                        cell_rect,
                        0.0,
                        egui::Stroke::new(2.0_f32, egui::Color32::WHITE),
                        egui::StrokeKind::Inside,
                    );
                }

                // Handle click to add frame
                if response.clicked() && has_selected_clip {
                    add_frame = Some((col, row));
                }
            }
        }
    }

    add_frame
}

/// Ensure the atlas texture is loaded
fn ensure_atlas_texture(
    ui_state: &mut EditorUI,
    _ctx: &egui::Context,
    renderer: Option<&mut crate::rendering::WindowRenderer>,
) {
    let Some(renderer) = renderer else {
        return;
    };
    let atlas_state = crate::ui::editor_context::animation_state(ui_state);
    let Some(png_path) = atlas_state.atlas_texture_path.clone() else {
        return;
    };
    let atlas_color_mode = atlas_state.atlas_color_mode;
    let atlas_palette_id = atlas_state.atlas_palette_id.clone();
    let atlas_entity_palette_override = atlas_state.atlas_entity_palette_override.clone();
    let atlas_default_palette = atlas_state.atlas_default_palette.clone();
    let atlas_has_texture = atlas_state.atlas_texture.is_some();
    let atlas_texture_cache_key = atlas_state.atlas_texture_cache_key.clone();
    let available_palettes = ui_state.project.available_palettes.clone();
    let presentation_settings = ui_state.project.indexed_presentation_settings();

    let cache_key = toki_core::indexed_presentation::texture_preview_cache_key(
        &png_path.display().to_string(),
        atlas_color_mode,
        atlas_palette_id.as_deref(),
        &presentation_settings.resolve_post_process(&available_palettes),
    );
    if atlas_has_texture && atlas_texture_cache_key.as_deref() == Some(cache_key.as_str()) {
        return;
    }

    let Ok(texture) = renderer.preview_texture_from_path(
        &png_path,
        atlas_color_mode,
        &available_palettes,
        &presentation_settings,
        atlas_entity_palette_override.as_deref(),
        atlas_default_palette.as_deref(),
    ) else {
        tracing::error!(
            "Failed to load animation source preview image: {:?}",
            png_path
        );
        return;
    };

    crate::ui::editor_context::animation_state_mut(ui_state).atlas_image_size =
        Some((texture.size.x, texture.size.y));
    crate::ui::editor_context::animation_state_mut(ui_state).atlas_texture_cache_key =
        Some(cache_key);
    crate::ui::editor_context::animation_state_mut(ui_state).atlas_texture =
        Some(texture.texture_id);

    tracing::info!(
        "Loaded animation source texture: {}x{}",
        texture.size.x,
        texture.size.y
    );
}

#[cfg(test)]
mod tests {
    use toki_core::graphics::image::save_image_rgba8;
    use toki_core::indexed_presentation::load_materialized_indexed_image;
    use toki_core::palette::resolve_palette;

    #[test]
    fn load_animation_atlas_preview_image_recolors_palette_indexed_atlas() {
        let temp_dir = tempfile::tempdir().expect("temp dir should exist");
        let png_path = temp_dir.path().join("atlas.png");
        save_image_rgba8(&png_path, 1, 1, &[0x00, 0x00, 0x00, 0xFF])
            .expect("png should be written");

        let palettes = toki_core::palette::builtin_palettes();
        let settings = toki_core::indexed_presentation::IndexedPresentationSettings::default();
        let presentation = load_materialized_indexed_image(
            &png_path,
            toki_core::assets::atlas::ColorMode::PaletteIndexed,
            &palettes,
            &settings,
            Some("poison"),
            None,
            false,
        )
        .expect("preview image should load");

        assert_eq!(presentation.palette_id.as_deref(), Some("poison"));
        let poison = resolve_palette("poison", &palettes).expect("poison palette should exist");
        assert_eq!(
            presentation.image.data[..4].to_vec(),
            poison.color(0).to_vec()
        );
    }

    #[test]
    fn load_animation_atlas_preview_image_keeps_truecolor_pixels() {
        let temp_dir = tempfile::tempdir().expect("temp dir should exist");
        let png_path = temp_dir.path().join("atlas.png");
        save_image_rgba8(&png_path, 1, 1, &[1, 2, 3, 255]).expect("png should be written");

        let palettes = toki_core::palette::builtin_palettes();
        let settings = toki_core::indexed_presentation::IndexedPresentationSettings::default();
        let presentation = load_materialized_indexed_image(
            &png_path,
            toki_core::assets::atlas::ColorMode::TrueColor,
            &palettes,
            &settings,
            Some("poison"),
            None,
            false,
        )
        .expect("preview image should load");

        assert_eq!(presentation.palette_id, None);
        assert_eq!(presentation.image.data[..4].to_vec(), vec![1, 2, 3, 255]);
    }
}
