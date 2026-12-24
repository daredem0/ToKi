//! Instanced pixel sprites. One upload for the whole field, at most one draw per depth.
use super::{
    build_standard_render_pipeline, create_mvp_uniform_buffer, dynamic_buffer::DynamicVertexBuffer,
    write_uniform_buffer,
};
use bytemuck::{Pod, Zeroable};
use std::ops::Range;
use toki_core::{
    atmosphere::{Depth, LeafPalette, Particle, ParticleKind},
    lighting::Color,
};
use wgpu::{Device, Queue, TextureFormat};

const DEPTHS: [Depth; 3] = [Depth::Behind, Depth::Middle, Depth::Front];
// Difficile Watchtower FIRE[2..=10], see toki-core/src/atmosphere/LICENSE-DIFFICILE.
const FIRE: [[u8; 3]; 9] = [
    [73, 13, 5],
    [106, 22, 6],
    [144, 34, 8],
    [177, 49, 9],
    [205, 69, 12],
    [229, 96, 17],
    [246, 126, 26],
    [255, 155, 44],
    [255, 184, 73],
];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Instance {
    position: [f32; 2],
    head: [f32; 2],
    color: [f32; 4],
    shape: u32,
}

impl From<&Particle> for Instance {
    fn from(p: &Particle) -> Self {
        let (head, color, shape) = match p.kind {
            ParticleKind::Spark { heat, cinder, turn } => {
                let shape = if cinder && heat >= 0.26 {
                    1 + u32::from(turn)
                } else {
                    0
                };
                (
                    p.position,
                    FIRE[(heat.clamp(0., 1.) * 8.).round() as usize],
                    shape,
                )
            }
            ParticleKind::Trail { head } => (head, FIRE[5], 0),
            ParticleKind::Glint { head } => (head, FIRE[7], 7),
            ParticleKind::Leaf {
                palette,
                variant,
                turn,
            } => {
                let colors = match palette {
                    LeafPalette::Autumn => [[210, 119, 49], [226, 163, 66], [162, 71, 44]],
                    LeafPalette::Green => [[97, 144, 72], [161, 171, 67], [61, 117, 78]],
                };
                (
                    p.position,
                    colors[usize::from(variant) % 3],
                    4 + u32::from(turn),
                )
            }
        };
        let [r, g, b] = Color(color).linear();
        Self {
            position: p.position.floor().to_array(),
            head: head.floor().to_array(),
            color: [r, g, b, p.alpha],
            shape,
        }
    }
}

pub(crate) struct Airborne {
    pipeline: wgpu::RenderPipeline,
    projection: wgpu::Buffer,
    camera: wgpu::BindGroup,
    instances: Vec<Instance>,
    buffer: DynamicVertexBuffer,
    ranges: [Range<u32>; 3],
}

impl Airborne {
    pub fn new(device: &Device, format: TextureFormat, lighting: &wgpu::BindGroupLayout) -> Self {
        let projection = create_mvp_uniform_buffer(
            device,
            "Airborne camera",
            glam::Mat4::IDENTITY.to_cols_array(),
        );
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Airborne camera"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let camera = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Airborne camera"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: projection.as_entire_binding(),
            }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Airborne sprites"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("../../shaders/lighting.wgsl"),
                    "\n",
                    include_str!("../../shaders/airborne.wgsl")
                )
                .into(),
            ),
        });
        let pipeline = build_standard_render_pipeline(
            device,
            format,
            &shader,
            "Airborne",
            "Airborne",
            &[&layout, lighting],
            &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Instance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4,3=>Uint32],
            }],
        );
        Self {
            pipeline,
            projection,
            camera,
            instances: Vec::new(),
            buffer: DynamicVertexBuffer::new("Airborne sprites"),
            ranges: Default::default(),
        }
    }

    pub fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        mvp: glam::Mat4,
        particles: &[Particle],
    ) {
        self.instances.clear();
        for (range, depth) in self.ranges.iter_mut().zip(DEPTHS) {
            let start = self.instances.len() as u32;
            self.instances.extend(
                particles
                    .iter()
                    .filter(|p| p.depth == depth)
                    .map(Instance::from),
            );
            *range = start..self.instances.len() as u32;
        }
        if !self.instances.is_empty() {
            write_uniform_buffer(queue, &self.projection, mvp.to_cols_array());
            self.buffer
                .write(device, queue, bytemuck::cast_slice(&self.instances));
        }
    }

    pub fn draw<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        lights: &'a wgpu::BindGroup,
        depth: Depth,
    ) {
        let Some(index) = DEPTHS.iter().position(|&d| d == depth) else {
            return;
        };
        let range = &self.ranges[index];
        if range.is_empty() {
            return;
        }
        let Some(buffer) = self.buffer.buffer() else {
            return;
        };
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.camera, &[]);
        pass.set_bind_group(1, lights, &[]);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..6, range.clone());
    }
}
