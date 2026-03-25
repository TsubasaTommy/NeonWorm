use std::sync::Arc;
use winit::window::Window;

use super::buffers::{self, BarInstance, Uniforms, QUAD_VERTICES};
use super::pipeline;
use crate::config::Config;
use crate::dsp::DspFrame;

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    instance_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    start_time: std::time::Instant,
    config: Config,
}

impl Renderer {
    pub async fn new(window: Arc<Window>, config: Config) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::METAL,
            ..Default::default()
        });

        let surface = instance.create_surface(window).unwrap();

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .expect("Failed to find a suitable GPU adapter");

        log::info!("Using GPU: {}", adapter.get_info().name);

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("NeonWorm Device"),
                    ..Default::default()
                },
                None,
            )
            .await
            .expect("Failed to create device");

        let surface_caps = surface.get_capabilities(&adapter);
        let format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &surface_config);

        let bind_group_layout = pipeline::create_bind_group_layout(&device);
        let vertex_buffer = buffers::create_vertex_buffer(&device);
        let instance_buffer = buffers::create_instance_buffer(&device, config.num_bars);
        let uniform_buffer = buffers::create_uniform_buffer(&device, &config);
        let bind_group = pipeline::create_bind_group(&device, &bind_group_layout, &uniform_buffer);
        let render_pipeline = pipeline::create_render_pipeline(&device, format, &bind_group_layout);

        Self {
            device,
            queue,
            surface,
            surface_config,
            pipeline: render_pipeline,
            vertex_buffer,
            instance_buffer,
            uniform_buffer,
            bind_group,
            start_time: std::time::Instant::now(),
            config,
        }
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.surface_config.width = new_size.width;
            self.surface_config.height = new_size.height;
            self.surface.configure(&self.device, &self.surface_config);
        }
    }

    pub fn render(
        &mut self,
        prev_frame: &DspFrame,
        curr_frame: &DspFrame,
        lerp_t: f32,
    ) {
        let num_bars = self.config.num_bars;

        // Update instance buffer
        let instances: Vec<BarInstance> = (0..num_bars)
            .map(|i| BarInstance {
                height_prev: prev_frame.bar_heights.get(i).copied().unwrap_or(0.0),
                height_curr: curr_frame.bar_heights.get(i).copied().unwrap_or(0.0),
                bar_index: i as f32,
                _padding: 0.0,
            })
            .collect();
        self.queue
            .write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&instances));

        // Update uniforms
        let uniforms = Uniforms {
            lerp_t,
            time: self.start_time.elapsed().as_secs_f32(),
            ..Uniforms::from_config(&self.config)
        };
        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));

        // Render
        let output = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.surface_config);
                return;
            }
            Err(e) => {
                log::error!("Surface error: {}", e);
                return;
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Bar Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.04,
                            g: 0.04,
                            b: 0.06,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });

            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, &self.bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
            render_pass.draw(0..QUAD_VERTICES.len() as u32, 0..num_bars as u32);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
    }
}
