use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::config::Config;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct QuadVertex {
    pub position: [f32; 2],
}

impl QuadVertex {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<QuadVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            }],
        }
    }
}

pub const QUAD_VERTICES: &[QuadVertex] = &[
    QuadVertex { position: [0.0, 0.0] },
    QuadVertex { position: [1.0, 0.0] },
    QuadVertex { position: [1.0, 1.0] },
    QuadVertex { position: [0.0, 0.0] },
    QuadVertex { position: [1.0, 1.0] },
    QuadVertex { position: [0.0, 1.0] },
];

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct BarInstance {
    pub height_prev: f32,
    pub height_curr: f32,
    pub bar_index: f32,
    pub _padding: f32,
}

impl BarInstance {
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<BarInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32,
                },
                wgpu::VertexAttribute {
                    offset: 4,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32,
                },
                wgpu::VertexAttribute {
                    offset: 8,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32,
                },
                wgpu::VertexAttribute {
                    offset: 12,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32,
                },
            ],
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct Uniforms {
    pub num_bars: f32,
    pub bar_width: f32,
    pub bar_gap: f32,
    pub lerp_t: f32,
    pub color_base: [f32; 4],
    pub color_peak: [f32; 4],
    pub time: f32,
    pub _pad: [f32; 3],
}

impl Uniforms {
    pub fn from_config(config: &Config) -> Self {
        Self {
            num_bars: config.num_bars as f32,
            bar_width: 1.0,
            bar_gap: config.bar_gap,
            lerp_t: 0.0,
            color_base: config.color_base,
            color_peak: config.color_peak,
            time: 0.0,
            _pad: [0.0; 3],
        }
    }
}

pub fn create_vertex_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Quad Vertex Buffer"),
        contents: bytemuck::cast_slice(QUAD_VERTICES),
        usage: wgpu::BufferUsages::VERTEX,
    })
}

pub fn create_instance_buffer(device: &wgpu::Device, num_bars: usize) -> wgpu::Buffer {
    let instances: Vec<BarInstance> = (0..num_bars)
        .map(|i| BarInstance {
            height_prev: 0.0,
            height_curr: 0.0,
            bar_index: i as f32,
            _padding: 0.0,
        })
        .collect();

    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Bar Instance Buffer"),
        contents: bytemuck::cast_slice(&instances),
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
    })
}

pub fn create_uniform_buffer(device: &wgpu::Device, config: &Config) -> wgpu::Buffer {
    let uniforms = Uniforms::from_config(config);
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Uniform Buffer"),
        contents: bytemuck::cast_slice(&[uniforms]),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    })
}
