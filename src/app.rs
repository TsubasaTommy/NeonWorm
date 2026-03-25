use std::sync::Arc;
use std::time::Instant;

use crossbeam_channel::Receiver;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use crate::config::Config;
use crate::dsp::DspFrame;
use crate::renderer::gpu::Renderer;

pub struct App {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    frame_receiver: Receiver<DspFrame>,
    previous_frame: DspFrame,
    current_frame: DspFrame,
    frame_time: Instant,
    config: Config,
    dsp_frame_interval: f32,
}

impl App {
    pub fn new(frame_receiver: Receiver<DspFrame>, config: Config) -> Self {
        let dsp_frame_interval = 1.0 / config.dsp_hz as f32;
        let num_bars = config.num_bars;
        Self {
            window: None,
            renderer: None,
            frame_receiver,
            previous_frame: DspFrame::empty(num_bars),
            current_frame: DspFrame::empty(num_bars),
            frame_time: Instant::now(),
            config,
            dsp_frame_interval,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = Window::default_attributes()
            .with_title("NeonWorm")
            .with_inner_size(LogicalSize::new(900, 400));

        let window = Arc::new(event_loop.create_window(attrs).unwrap());
        let renderer = pollster::block_on(Renderer::new(window.clone(), self.config.clone()));

        self.window = Some(window);
        self.renderer = Some(renderer);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size);
                }
            }
            WindowEvent::RedrawRequested => {
                while let Ok(frame) = self.frame_receiver.try_recv() {
                    self.previous_frame = std::mem::replace(&mut self.current_frame, frame);
                    self.frame_time = Instant::now();
                }

                let t = self.frame_time.elapsed().as_secs_f32() / self.dsp_frame_interval;
                let t = t.clamp(0.0, 1.0);

                if let Some(renderer) = &mut self.renderer {
                    renderer.render(&self.previous_frame, &self.current_frame, t);
                }

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}
