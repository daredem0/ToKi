//! An offscreen destination for the production runtime frame, including text and post-processing.
use super::*;

pub struct Capture {
    target: OffscreenTarget,
    device: Device,
    queue: Queue,
    pub adapter: String,
}
impl Capture {
    pub fn size(&self) -> (u32, u32) {
        self.target.size()
    }
    pub fn wait(&self) -> Result<(), RenderError> {
        self.device
            .poll(wgpu::PollType::Wait)
            .map(|_| ())
            .map_err(|e| RenderError::Other(e.to_string()))
    }
    pub fn rgba(&self) -> Result<Vec<u8>, RenderError> {
        self.target.read_rgba(&self.device, &self.queue)
    }
}
impl GpuState {
    pub fn offscreen(
        width: u32,
        height: u32,
        sprite: Option<&Path>,
    ) -> Result<(Self, Capture), RenderError> {
        let instance = crate::wgpu_utils::instance();
        let (adapter, device, queue) =
            pollster::block_on(crate::wgpu_utils::request_device(&instance, None))?;
        let info = adapter.get_info();
        let adapter = format!(
            "{} {:?} {:?} {}",
            info.name, info.device_type, info.backend, info.driver_info
        );
        let limit = device.limits().max_texture_dimension_2d;
        if width == 0
            || height == 0
            || width > limit
            || height > limit
            || u64::from(width) * u64::from(height) > 16_777_216
        {
            return Err(RenderError::Other(format!(
                "Unsupported capture size {width}x{height}"
            )));
        }
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let target = OffscreenTarget::new(&device, (width, height), format)?;
        let output = Output::Offscreen(target.texture().create_view(&Default::default()));
        let config = SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        let gpu = Self::with_target(
            device.clone(),
            queue.clone(),
            output,
            config,
            vec![],
            TextureSource::placeholder(),
            sprite
                .map(TextureSource::path)
                .unwrap_or_else(TextureSource::placeholder),
        )?;
        Ok((
            gpu,
            Capture {
                target,
                device,
                queue,
                adapter,
            },
        ))
    }
}
