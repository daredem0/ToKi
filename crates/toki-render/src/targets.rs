use crate::RenderError;

/// Platform abstraction for surface creation.
/// Implementors provide a pre-created wgpu surface and dimensions.
/// This decouples the render layer from specific windowing systems like winit.
pub trait SurfaceProvider {
    /// Get the wgpu surface for rendering
    fn surface(&self) -> &wgpu::Surface<'static>;
    /// Get the current dimensions of the surface
    fn dimensions(&self) -> (u32, u32);
}

/// Trait for different render targets (window surface, offscreen texture, etc.)
pub trait RenderTarget {
    /// Get the texture view to render to
    fn get_render_view(&mut self) -> Result<&wgpu::TextureView, RenderError>;

    /// Get the size of the render target
    fn size(&self) -> (u32, u32);

    /// Called before rendering starts - prepares the render target
    fn begin_frame(&mut self) -> Result<(), RenderError>;

    /// Called after rendering completes - presents or finalizes the target
    fn end_frame(&mut self) -> Result<(), RenderError>;

    /// Get the texture format
    fn format(&self) -> wgpu::TextureFormat;

    /// Handle resize events
    fn resize(&mut self, device: &wgpu::Device, new_size: (u32, u32)) -> Result<(), RenderError>;
}

/// Render target for offscreen textures (used by toki-editor)
pub struct OffscreenTarget {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    // For egui integration
    #[cfg(feature = "editor")]
    pub egui_texture_id: Option<egui::TextureId>,
}

impl OffscreenTarget {
    pub fn new(
        device: &wgpu::Device,
        size: (u32, u32),
        format: wgpu::TextureFormat,
    ) -> Result<Self, RenderError> {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Offscreen Render Target"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Ok(Self {
            texture,
            view,
            size,
            format,
            #[cfg(feature = "editor")]
            egui_texture_id: None,
        })
    }

    /// Read a four-channel RGBA8 target without the GPU row padding.
    pub fn read_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u8>, RenderError> {
        if !matches!(
            self.format,
            wgpu::TextureFormat::Rgba8UnormSrgb | wgpu::TextureFormat::Rgba8Unorm
        ) {
            return Err(RenderError::Other("Expected an RGBA8 target".into()));
        }
        let size = self.texture().size();
        let row = size.width * 4;
        let pitch = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(size.height) * u64::from(pitch),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.texture().as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(pitch),
                    rows_per_image: None,
                },
            },
            size,
        );
        queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        device
            .poll(wgpu::PollType::Wait)
            .map_err(|e| RenderError::Other(e.to_string()))?;
        rx.recv()
            .map_err(|e| RenderError::Other(e.to_string()))?
            .map_err(|e| RenderError::Other(e.to_string()))?;
        let data = buffer.slice(..).get_mapped_range();
        let mut pixels = Vec::with_capacity((row * size.height) as usize);
        for line in data.chunks_exact(pitch as usize) {
            pixels.extend_from_slice(&line[..row as usize]);
        }
        Ok(pixels)
    }

    /// Get the underlying texture for egui integration
    pub fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    /// Register this texture with egui renderer
    #[cfg(feature = "editor")]
    pub fn register_with_egui(
        &mut self,
        device: &wgpu::Device,
        renderer: &mut egui_wgpu::Renderer,
    ) -> egui::TextureId {
        let texture_id = renderer.register_native_texture(
            device,
            &self.view,
            wgpu::FilterMode::Nearest, // Use nearest neighbor for sharp pixel art
        );
        self.egui_texture_id = Some(texture_id);
        texture_id
    }
}

impl RenderTarget for OffscreenTarget {
    fn get_render_view(&mut self) -> Result<&wgpu::TextureView, RenderError> {
        Ok(&self.view)
    }

    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn begin_frame(&mut self) -> Result<(), RenderError> {
        tracing::trace!(
            "OffscreenTarget: Beginning frame ({}x{})",
            self.size.0,
            self.size.1
        );
        Ok(())
    }

    fn end_frame(&mut self) -> Result<(), RenderError> {
        tracing::trace!("OffscreenTarget: Frame complete");
        Ok(())
    }

    fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    fn resize(&mut self, device: &wgpu::Device, new_size: (u32, u32)) -> Result<(), RenderError> {
        if new_size == self.size {
            return Ok(());
        }

        // Recreate texture with new size
        let new_target = Self::new(device, new_size, self.format)?;
        self.texture = new_target.texture;
        self.view = new_target.view;
        self.size = new_target.size;
        #[cfg(feature = "editor")]
        {
            self.egui_texture_id = None;
        }
        Ok(())
    }
}
