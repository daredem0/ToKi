//! Shared, lazy world lighting for the scene viewport and runtime.
use crate::pipelines::airborne::Airborne;
use crate::{
    pipelines::build_standard_render_pipeline, vertex::VertexLayout, OffscreenTarget, RenderError,
    RenderTarget, SceneClipRect,
};
use bytemuck::{Pod, Zeroable};
use toki_core::{graphics::vertex::QuadVertex, lighting::*};
use wgpu::{Device, Queue, TextureFormat};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Parameters {
    inverse: [[f32; 4]; 4],
    ambient: [f32; 4],
    counts: [u32; 4],
    options: [f32; 4],
    motion: [f32; 4],
    rain: [f32; 4],
    rain_motion: [f32; 4],
    fog: [f32; 4],
    fog_region: [f32; 4],
    fog_motion: [f32; 4],
    clouds: [f32; 4],
    cloud_motion: [f32; 4],
    sky: [f32; 4],
    lights: [[[f32; 4]; 4]; 64],
    regions: [[[f32; 4]; 2]; 128],
    palette: [[f32; 4]; 256],
    ramps: [[u32; 4]; 6],
}
impl Parameters {
    fn new(frame: &LightingFrame, mvp: glam::Mat4) -> Self {
        let inverse = mvp.inverse();
        let a = inverse.transform_point3(glam::vec3(-1., 1., 0.)).truncate();
        let b = inverse.transform_point3(glam::vec3(1., -1., 0.)).truncate();
        let lights = frame.visible(a.min(b), a.max(b));
        let [r, g, b] = frame.ambient;
        let mut data = Self {
            inverse: inverse.to_cols_array_2d(),
            ambient: [r, g, b, (frame.tick % 65536) as f32],
            counts: [
                lights.len() as u32,
                frame.paint.len().min(128) as u32,
                frame.palette.len().min(256) as u32,
                frame.debug as u32,
            ],
            options: [
                frame.dither as u8 as f32,
                frame.weather as u8 as f32,
                frame.particles as f32 / frame.quality.budget().2.max(1) as f32,
                frame.effects,
            ],
            motion: [
                frame.shake[0],
                frame.shake[1],
                (frame.surface_lighting && frame.quality != Quality::Low) as u8 as f32,
                // Avoid a second material lookup per pixel for the common
                // case where protected lettering is only on the terrain.
                frame
                    .paint
                    .iter()
                    .any(|r| r.layer != Layer::Terrain && r.material == Material::Unlit)
                    as u8 as f32,
            ],
            ..Self::zeroed()
        };
        data.set_atmosphere(&frame.atmosphere);
        if let Some(cloud) = frame.atmosphere.clouds {
            data.clouds = [cloud.cover, cloud.shadow, cloud.softness, 0.];
            // All three horizontal noise bands wrap after this distance.
            data.cloud_motion = [
                cloud.travel.rem_euclid(204800.) as f32,
                (cloud.seed % 8192) as f32,
                0.,
                0.,
            ];
            if let Some(sky) = cloud.sky {
                let [x, y] = sky.position.map(|x| x as f32);
                data.sky = [x, y, x + sky.size[0] as f32, y + sky.size[1] as f32];
            }
        }
        if let Some(flash) = frame.atmosphere.flash {
            // Zero means sheet lightning. Preserve shape seed zero as a valid fork.
            data.clouds[3] = flash.fork.map_or(0., |seed| f32::from(seed) + 1.);
            data.cloud_motion[2] = flash.world_x;
            data.cloud_motion[3] = flash.energy;
        }
        let mut shadows = frame.quality.budget().1;
        for (out, l) in data.lights.iter_mut().zip(lights) {
            let shadow = l.shadows && shadows > 0;
            shadows -= usize::from(shadow);
            let [r, g, b] = l.energy;
            *out = [
                [l.center[0], l.center[1], l.radius, l.shape as u8 as f32],
                [r, g, b, l.glow],
                [
                    l.extent[0],
                    l.extent[1],
                    l.direction.to_radians(),
                    (l.angle.to_radians() * 0.5).cos(),
                ],
                [
                    l.softness,
                    shadow as u8 as f32,
                    l.layer as u8 as f32,
                    l.falloff,
                ],
            ];
        }
        for (out, r) in data.regions.iter_mut().zip(&frame.paint) {
            let [x, y] = r.position.map(|x| x as f32);
            let material = match r.material {
                Material::Emissive
                    if !frame.surface_lighting
                        && frame.ambient == [1.; 3]
                        && frame.atmosphere.clouds.is_none() =>
                {
                    Material::Stone
                }
                other => other,
            };
            *out = [
                [x, y, x + r.size[0] as f32, y + r.size[1] as f32],
                [material as u8 as f32, r.layer as u8 as f32, 0., 0.],
            ];
        }
        // Zero denotes an inherited response. Palette slots are one-based here.
        for ramp in &frame.ramps {
            data.ramps[ramp.material as usize] = ramp.indices.map(|x| u32::from(x) + 1);
        }
        for (out, c) in data.palette.iter_mut().zip(&frame.palette) {
            out[..3].copy_from_slice(&c.linear());
        }
        data
    }

    fn set_atmosphere(&mut self, frame: &toki_core::atmosphere::AtmosphereFrame) {
        if let Some(rain) = frame.rain {
            let [r, g, b] = rain.tint.linear();
            self.rain = [r, g, b, rain.density];
            // Wrap on whole periods of the hashed grid, independent of the tick clock.
            let layer =
                |depth: f64, width: f64| (rain.travel * depth).rem_euclid(4096. * width) as f32;
            self.rain_motion = [
                layer(0.55, 20.),
                layer(0.8, 14.),
                layer(1., 20.),
                rain.speed / 60.,
            ];
        }
        if let Some(fog) = frame.fog {
            let [r, g, b] = fog.color.linear();
            self.fog = [r, g, b, fog.density];
            self.fog_region = [fog.top, fog.height, fog.edge_fade, fog.ground];
            self.fog_motion = [fog.travel[0], fog.travel[1], fog.breakup, 0.];
        }
    }
}

#[derive(Default)]
pub(crate) struct WorldLighting {
    frame: Option<LightingFrame>,
    resources: Option<Box<Resources>>,
}

impl WorldLighting {
    pub fn set(&mut self, frame: Option<LightingFrame>) -> bool {
        if frame == self.frame {
            return false;
        }
        self.frame = frame;
        if self.frame.is_none() {
            self.resources = None;
        }
        true
    }
    pub fn resources(&self) -> Option<&Resources> {
        self.resources.as_deref()
    }
    pub fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        size: (u32, u32),
        format: TextureFormat,
        mvp: glam::Mat4,
    ) -> Result<(), RenderError> {
        let Some(frame) = &self.frame else {
            return Ok(());
        };
        if self.resources.is_none() {
            self.resources = Some(Box::new(Resources::new(device, size, format)?));
        }
        if let Some(res) = self.resources.as_mut() {
            res.resize(device, size)?;
            let particles = &frame.atmosphere.particles;
            if !particles.is_empty() && res.airborne.is_none() {
                res.airborne = Some(Airborne::new(
                    device,
                    format,
                    &res.compose.get_bind_group_layout(1),
                ));
            }
            if let Some(batch) = &mut res.airborne {
                batch.prepare(device, queue, mvp, particles);
            }
            queue.write_buffer(
                &res.buffer,
                0,
                bytemuck::bytes_of(&Parameters::new(frame, mvp)),
            );
        }
        Ok(())
    }
}

pub(crate) struct Resources {
    airborne: Option<Airborne>,
    pub terrain: wgpu::RenderPipeline,
    pub sprites: wgpu::RenderPipeline,
    pub group: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    compose: wgpu::RenderPipeline,
    source: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    target: OffscreenTarget,
    pub view: wgpu::TextureView,
}
fn single_layout(device: &Device, ty: wgpu::BindingType) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Lighting"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        }],
    })
}
fn bind(
    device: &Device,
    layout: &wgpu::BindGroupLayout,
    resource: wgpu::BindingResource<'_>,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Lighting"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource,
        }],
    })
}
impl Resources {
    fn new(device: &Device, size: (u32, u32), format: TextureFormat) -> Result<Self, RenderError> {
        let uniform = single_layout(
            device,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        );
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Light parameters"),
            size: std::mem::size_of::<Parameters>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = bind(device, &uniform, buffer.as_entire_binding());
        let layout = single_layout(
            device,
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
        );
        let mut target = OffscreenTarget::new(device, size, format)?;
        let view = target.get_render_view()?.clone();
        let source = bind(device, &layout, wgpu::BindingResource::TextureView(&view));
        let pipeline = |name: &str,
                        body: String,
                        source_layout: &wgpu::BindGroupLayout,
                        buffers: &[wgpu::VertexBufferLayout<'_>]| {
            let code = format!(
                "{}\n{}\n{}",
                include_str!("../shaders/lighting.wgsl"),
                include_str!("../shaders/clouds.wgsl"),
                body
            );
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(name),
                source: wgpu::ShaderSource::Wgsl(code.into()),
            });
            build_standard_render_pipeline(
                device,
                format,
                &shader,
                name,
                name,
                &[source_layout, &uniform],
                buffers,
            )
        };
        let surface = |name: &str, layer: u8| {
            let body = format!(
                "const LAYER:f32={layer}.;\n{}\n{}",
                include_str!("../shaders/lit_surface.wgsl"),
                include_str!("../shaders/shadow.wgsl")
            );
            pipeline(
                name,
                body,
                &crate::wgpu_utils::create_bind_group_layout(device),
                &[QuadVertex::desc()],
            )
        };
        let terrain = surface("Lit terrain", 0);
        let sprites = surface("Lit sprites", 1);
        let compose = pipeline(
            "World composition",
            concat!(
                include_str!("../shaders/compose.wgsl"),
                "\n",
                include_str!("../shaders/atmosphere.wgsl")
            )
            .to_owned(),
            &layout,
            &[],
        );
        Ok(Self {
            airborne: None,
            terrain,
            sprites,
            group,
            buffer,
            compose,
            source,
            layout,
            target,
            view,
        })
    }
    fn resize(&mut self, device: &Device, size: (u32, u32)) -> Result<(), RenderError> {
        if self.target.size() != size {
            self.target.resize(device, size)?;
            self.view = self.target.get_render_view()?.clone();
            self.source = bind(
                device,
                &self.layout,
                wgpu::BindingResource::TextureView(&self.view),
            );
        }
        Ok(())
    }
    pub fn particles<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        depth: toki_core::atmosphere::Depth,
    ) {
        if let Some(batch) = &self.airborne {
            batch.draw(pass, &self.group, depth);
        }
    }

    pub fn compose<'a>(
        &'a self,
        encoder: &'a mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        clip: Option<SceneClipRect>,
    ) -> wgpu::RenderPass<'a> {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("World lighting and protected overlays"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        if let Some(r) = clip {
            pass.set_scissor_rect(r.x, r.y, r.width, r.height);
        }
        pass.set_pipeline(&self.compose);
        pass.set_bind_group(0, &self.source, &[]);
        pass.set_bind_group(1, &self.group, &[]);
        pass.draw(0..3, 0..1);
        pass
    }
}
