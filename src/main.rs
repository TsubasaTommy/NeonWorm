mod app;
mod audio;
mod config;
mod dsp;
mod renderer;

use winit::event_loop::EventLoop;

use app::App;
use audio::capture::{self, AudioCapture};
use audio::ring_buffer::create_ring_buffer;
use config::Config;
use dsp::DspFrame;

fn main() {
    env_logger::init();

    let config = Config::load();

    if config.list_devices {
        capture::list_devices();
        return;
    }

    log::info!("Config: dsp_hz={}, num_bars={}, freq={}-{}Hz",
        config.dsp_hz, config.num_bars, config.freq_min, config.freq_max);

    // Create communication channels
    let (ring_producer, ring_consumer) = create_ring_buffer(8192);
    let (dsp_sender, dsp_receiver) = crossbeam_channel::bounded::<DspFrame>(2);

    // Start audio capture
    let audio = AudioCapture::new(config.device_name(), ring_producer, config.latency_ms)
        .expect("Failed to start audio capture");
    audio.start().expect("Failed to play audio stream");
    log::info!("Audio capture started");

    // Start DSP thread
    let dsp_config = config.clone();
    std::thread::Builder::new()
        .name("neonworm-dsp".into())
        .spawn(move || {
            dsp::dsp_thread_main(ring_consumer, dsp_sender, dsp_config);
        })
        .expect("Failed to spawn DSP thread");

    // Run winit event loop on main thread (required on macOS)
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    let mut app = App::new(dsp_receiver, config);
    event_loop.run_app(&mut app).expect("Event loop error");
}
