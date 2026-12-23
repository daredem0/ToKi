use glyphon::{Buffer, Metrics, Resolution, Shaping, TextArea, TextBounds};

use super::*;

impl GlyphonTextRenderer {
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_width: u32,
        surface_height: u32,
        items: &[TextItem],
        world_to_screen_mvp: glam::Mat4,
    ) -> Result<Vec<TextBackgroundRect>, RenderError> {
        self.viewport.update(
            queue,
            Resolution {
                width: surface_width,
                height: surface_height,
            },
        );

        let prepared = self.layout_text_items(
            items,
            world_to_screen_mvp,
            surface_width as f32,
            surface_height as f32,
        );
        let text_areas = build_text_areas(
            &self.cached_buffers,
            &prepared.entries,
            surface_width,
            surface_height,
        );

        self.renderer
            .prepare(
                device,
                queue,
                &mut self.font_system,
                &mut self.atlas,
                &self.viewport,
                text_areas,
                &mut self.swash_cache,
            )
            .map_err(|error| RenderError::Other(format!("text prepare failed: {error}")))?;

        self.prune_unused_buffers(&prepared.used_buffer_indices);
        Ok(prepared.backgrounds)
    }

    fn layout_text_items(
        &mut self,
        items: &[TextItem],
        world_to_screen_mvp: glam::Mat4,
        surface_width: f32,
        surface_height: f32,
    ) -> PreparedTextLayout {
        let mut sorted_items = items.to_vec();
        sorted_items.sort_by_key(|item| item.layer);

        let mut entries = Vec::new();
        let mut backgrounds = Vec::new();
        let mut used_buffer_indices = vec![false; self.cached_buffers.len()];

        for item in &sorted_items {
            if item.content.is_empty() {
                continue;
            }

            let Some(base_pos) =
                to_screen_position(item, world_to_screen_mvp, surface_width, surface_height)
            else {
                continue;
            };

            let max_width = layout_width(item, base_pos, surface_width);
            let key = borrowed_buffer_key(item, max_width, surface_height);
            let buffer_index = self.upsert_buffer(item, max_width, surface_height, key);
            if buffer_index >= used_buffer_indices.len() {
                used_buffer_indices.resize(self.cached_buffers.len(), false);
            }
            used_buffer_indices[buffer_index] = true;
            let actual_size = measure_buffer_size(&self.cached_buffers[buffer_index].buffer);
            let anchored_pos = apply_anchor(base_pos, actual_size, item.anchor);
            entries.push(PreparedTextEntry {
                buffer_index,
                left: anchored_pos.x,
                top: anchored_pos.y,
                color: color_from_rgba(item.style.color),
            });

            if let Some(box_style) = &item.box_style {
                backgrounds.push(background_rect_for(anchored_pos, actual_size, box_style));
            }
        }

        PreparedTextLayout {
            entries,
            backgrounds,
            used_buffer_indices,
        }
    }

    fn prune_unused_buffers(&mut self, used_buffer_indices: &[bool]) {
        prune_cached_buffers(&mut self.cached_buffers, used_buffer_indices);
    }

    fn upsert_buffer(
        &mut self,
        item: &TextItem,
        max_width: f32,
        layout_height: f32,
        key: BorrowedTextBufferKey<'_>,
    ) -> usize {
        if let Some(existing_index) = self
            .cached_buffers
            .iter()
            .position(|entry| entry.key.matches(key))
        {
            return existing_index;
        }

        let buffer = shape_text(&mut self.font_system, item, max_width, layout_height);
        self.cached_buffers.push(CachedTextBuffer {
            key: key.into_owned(),
            buffer,
        });
        self.cached_buffers.len() - 1
    }
}

fn build_text_areas<'a>(
    cached_buffers: &'a [CachedTextBuffer],
    entries: &'a [PreparedTextEntry],
    surface_width: u32,
    surface_height: u32,
) -> Vec<TextArea<'a>> {
    entries
        .iter()
        .map(|entry| TextArea {
            buffer: &cached_buffers[entry.buffer_index].buffer,
            left: entry.left,
            top: entry.top,
            scale: 1.0,
            bounds: TextBounds {
                left: 0,
                top: 0,
                right: surface_width as i32,
                bottom: surface_height as i32,
            },
            default_color: entry.color,
            custom_glyphs: &[],
        })
        .collect()
}

fn layout_width(item: &TextItem, base_pos: glam::Vec2, surface_width: f32) -> f32 {
    let estimated_size = estimate_text_size(item);
    let estimated_anchored_pos = apply_anchor(base_pos, estimated_size, item.anchor);
    item.max_width
        .unwrap_or_else(|| (surface_width - estimated_anchored_pos.x).max(1.0))
}

pub(super) fn shape_text(
    fonts: &mut FontSystem,
    item: &TextItem,
    max_width: f32,
    layout_height: f32,
) -> Buffer {
    // Defer this until shaping so any project fonts have already been loaded.
    if fonts.db().is_empty() {
        tracing::warn!("No system or project fonts found. Using bundled Ubuntu Light.");
        fonts
            .db_mut()
            .load_font_data(epaint_default_fonts::UBUNTU_LIGHT.to_vec());
    }
    let mut buffer = Buffer::new(
        fonts,
        Metrics::new(item.style.size_px, item.style.size_px * 1.25),
    );
    buffer.set_size(
        fonts,
        Some(max_width.max(1.0)),
        Some(layout_height.max(1.0)),
    );
    let attrs = attrs_for_style(&item.style);
    let shaping = if item.content.is_ascii() {
        Shaping::Basic
    } else {
        Shaping::Advanced
    };
    buffer.set_text(fonts, &item.content, &attrs, shaping);
    buffer.shape_until_scroll(fonts, false);

    buffer
}

/// CPU preview shares font selection, shaping, wrapping, and anchors with the
/// GPU text renderer. No window or graphics device is required.
pub struct TextPreview {
    fonts: FontSystem,
    cache: SwashCache,
}

impl Default for TextPreview {
    fn default() -> Self {
        Self::new()
    }
}
impl TextPreview {
    pub fn new() -> Self {
        Self {
            fonts: FontSystem::new(),
            cache: SwashCache::new(),
        }
    }
    pub fn load_font_file(&mut self, path: &std::path::Path) -> std::io::Result<()> {
        self.fonts.db_mut().load_font_file(path)
    }
    fn layout(&mut self, item: &TextItem, viewport: glam::Vec2) -> (Buffer, toki_core::ui::UiRect) {
        let max_width = layout_width(item, item.position, viewport.x);
        let buffer = shape_text(&mut self.fonts, item, max_width, viewport.y);
        let size = measure_buffer_size(&buffer);
        let pos = apply_anchor(item.position, size, item.anchor);
        (
            buffer,
            toki_core::ui::UiRect {
                x: pos.x,
                y: pos.y,
                width: size.x,
                height: size.y,
            },
        )
    }
    pub fn measure(&mut self, item: &TextItem, viewport: glam::Vec2) -> toki_core::ui::UiRect {
        self.layout(item, viewport).1
    }
    pub fn draw(
        &mut self,
        item: &TextItem,
        viewport: glam::Vec2,
        mut pixel: impl FnMut(i32, i32, [u8; 4]),
    ) -> toki_core::ui::UiRect {
        let (buffer, rect) = self.layout(item, viewport);
        let color = color_from_rgba(item.style.color);
        buffer.draw(
            &mut self.fonts,
            &mut self.cache,
            color,
            |x, y, _, _, coverage| {
                pixel(
                    x + rect.x.round() as i32,
                    y + rect.y.round() as i32,
                    [coverage.r(), coverage.g(), coverage.b(), coverage.a()],
                );
            },
        );
        rect
    }
}
