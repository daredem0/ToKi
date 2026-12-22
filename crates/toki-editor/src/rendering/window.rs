use anyhow::Result;
use std::sync::Arc;
use toki_render::wgpu_utils;
use winit::window::Window;

use super::{EditorPreviewRenderer, EditorPreviewTexture};

/// Handles WGPU window rendering and egui integration
pub struct WindowRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    egui_renderer: egui_wgpu::Renderer,
    preview_renderer: EditorPreviewRenderer,
}

impl WindowRenderer {
    fn acquire_surface_texture(&mut self) -> Result<Option<wgpu::SurfaceTexture>> {
        match self.surface.get_current_texture() {
            Ok(texture) => Ok(Some(texture)),
            Err(error) => self.handle_surface_acquire_error(error),
        }
    }

    fn handle_surface_acquire_error(
        &mut self,
        error: wgpu::SurfaceError,
    ) -> Result<Option<wgpu::SurfaceTexture>> {
        match error {
            wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated => {
                self.surface.configure(&self.device, &self.surface_config);
                Ok(None)
            }
            wgpu::SurfaceError::Timeout => {
                tracing::debug!(
                    "Skipping editor frame after timed out surface acquire while window is likely occluded or backgrounded"
                );
                Ok(None)
            }
            wgpu::SurfaceError::Other => {
                tracing::debug!("Skipping editor frame after transient surface acquire failure");
                Ok(None)
            }
            wgpu::SurfaceError::OutOfMemory => {
                Err(anyhow::anyhow!("Failed to get surface texture: {error}"))
            }
        }
    }

    /// Initialize the renderer with a window
    pub async fn new(window: Arc<Window>) -> Result<Self> {
        // Use consolidated WGPU setup from toki-render
        let (device, queue, surface, surface_config, _) =
            wgpu_utils::create_device_and_surface_async(window, true).await?;

        // Initialize egui renderer
        let egui_renderer =
            egui_wgpu::Renderer::new(&device, surface_config.format, None, 1, false);
        let preview_renderer = EditorPreviewRenderer::new(&device, &queue)?;

        Ok(Self {
            device,
            queue,
            surface,
            surface_config,
            egui_renderer,
            preview_renderer,
        })
    }

    /// Handle window resize
    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.surface_config.width = new_size.width;
            self.surface_config.height = new_size.height;
            self.surface.configure(&self.device, &self.surface_config);
        }
    }

    /// Get reference to WGPU device (for viewport initialization)
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Get reference to WGPU queue (for viewport initialization)
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// Get mutable reference to egui renderer (for viewport texture registration)
    pub fn egui_renderer_mut(&mut self) -> &mut egui_wgpu::Renderer {
        &mut self.egui_renderer
    }

    pub fn preview_texture_from_path(
        &mut self,
        texture_path: &std::path::Path,
        color_mode: toki_core::assets::atlas::ColorMode,
        available_palettes: &std::collections::BTreeMap<String, toki_core::palette::Palette>,
        settings: &toki_core::indexed_presentation::IndexedPresentationSettings,
        local_override: Option<&str>,
        asset_palette: Option<&str>,
    ) -> Result<EditorPreviewTexture, String> {
        self.preview_renderer.texture_preview_from_path(
            &mut self.egui_renderer,
            texture_path,
            color_mode,
            available_palettes,
            settings,
            local_override,
            asset_palette,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn preview_texture_from_image(
        &mut self,
        cache_source: &str,
        decoded: &toki_core::graphics::image::DecodedImage,
        color_mode: toki_core::assets::atlas::ColorMode,
        available_palettes: &std::collections::BTreeMap<String, toki_core::palette::Palette>,
        settings: &toki_core::indexed_presentation::IndexedPresentationSettings,
        local_override: Option<&str>,
        asset_palette: Option<&str>,
    ) -> Result<EditorPreviewTexture, String> {
        self.preview_renderer.texture_preview_from_image(
            &mut self.egui_renderer,
            cache_source,
            decoded,
            color_mode,
            available_palettes,
            settings,
            local_override,
            asset_palette,
        )
    }

    /// Render a frame with the given egui output and context
    pub fn render(
        &mut self,
        _window: &Window,
        egui_output: egui::FullOutput,
        egui_ctx: &egui::Context,
    ) -> Result<()> {
        let Some(surface_texture) = self.acquire_surface_texture()? else {
            return Ok(());
        };

        let surface_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Create encoder
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Editor Render Encoder"),
            });

        // Clear screen with dark background
        {
            let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Clear Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &surface_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.1,
                            b: 0.12,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }

        // Render egui if we have shapes to render
        if !egui_output.shapes.is_empty() {
            let screen_descriptor = egui_wgpu::ScreenDescriptor {
                size_in_pixels: [self.surface_config.width, self.surface_config.height],
                pixels_per_point: egui_output.pixels_per_point,
            };

            // Tessellate egui shapes using the context
            let clipped_primitives =
                egui_ctx.tessellate(egui_output.shapes, egui_output.pixels_per_point);

            // Update egui textures
            for (id, image_delta) in &egui_output.textures_delta.set {
                self.egui_renderer
                    .update_texture(&self.device, &self.queue, *id, image_delta);
            }

            // Update buffers
            self.egui_renderer.update_buffers(
                &self.device,
                &self.queue,
                &mut encoder,
                &clipped_primitives,
                &screen_descriptor,
            );

            // Create render pass and render egui
            let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &surface_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            let mut render_pass_static = render_pass.forget_lifetime();
            self.egui_renderer.render(
                &mut render_pass_static,
                &clipped_primitives,
                &screen_descriptor,
            );
        }

        // Free egui textures
        for id in &egui_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }

        // Submit and present
        self.queue.submit(std::iter::once(encoder.finish()));
        surface_texture.present();

        Ok(())
    }
}
