use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, StreamConfig};
use ringbuf::traits::Producer;

use super::ring_buffer::RingBufferProducer;

pub struct AudioCapture {
    stream: cpal::Stream,
}

impl AudioCapture {
    pub fn new(
        device_name: Option<&str>,
        mut producer: RingBufferProducer,
        latency_ms: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let host = cpal::default_host();

        let device = match device_name {
            Some(name) => host
                .input_devices()?
                .find(|d| d.name().map(|n| n == name).unwrap_or(false))
                .ok_or_else(|| format!("Audio device '{}' not found", name))?,
            None => host
                .default_input_device()
                .ok_or("No default input device available")?,
        };

        let device_name = device.name().unwrap_or_else(|_| "unknown".into());
        log::info!("Using audio device: {}", device_name);

        // Use the device's default config to avoid StreamConfigNotSupported,
        // then just override sample rate if needed
        let supported = device.default_input_config()?;
        let sample_rate = supported.sample_rate();
        let channels = supported.channels();
        log::info!("Device config: {}ch, {}Hz, latency_ms={}", channels, sample_rate.0, latency_ms);

        let config = StreamConfig {
            channels,
            sample_rate,
            buffer_size: BufferSize::Default,
        };

        let ch = channels as usize;
        let stream = device.build_input_stream(
            &config,
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                if ch == 1 {
                    let _ = producer.push_slice(data);
                } else {
                    // Downmix to mono
                    let mono_samples: Vec<f32> = data
                        .chunks_exact(ch)
                        .map(|frame| frame.iter().sum::<f32>() / ch as f32)
                        .collect();
                    let _ = producer.push_slice(&mono_samples);
                }
            },
            move |err| {
                log::error!("Audio stream error: {}", err);
            },
            None,
        )?;

        Ok(Self { stream })
    }

    pub fn start(&self) -> Result<(), cpal::PlayStreamError> {
        self.stream.play()
    }
}

pub fn list_devices() {
    let host = cpal::default_host();

    println!("Available input devices:");
    if let Ok(devices) = host.input_devices() {
        for (i, device) in devices.enumerate() {
            let name = device.name().unwrap_or_else(|_| "unknown".into());
            let is_default = host
                .default_input_device()
                .and_then(|d| d.name().ok())
                .map(|n| n == name)
                .unwrap_or(false);
            let marker = if is_default { " (default)" } else { "" };
            println!("  [{}] {}{}", i, name, marker);
        }
    }
}
