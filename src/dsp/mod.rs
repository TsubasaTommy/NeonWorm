pub mod binning;
pub mod fft;
pub mod vdsp_ffi;
pub mod windowing;

use std::time::{Duration, Instant};

use crossbeam_channel::Sender;
use ringbuf::traits::Consumer;

use crate::audio::ring_buffer::RingBufferConsumer;
use crate::config::Config;

use self::binning::LogBinner;
use self::fft::FftProcessor;

const SAMPLE_RATE: f32 = 44100.0;

#[derive(Clone)]
pub struct DspFrame {
    pub bar_heights: Vec<f32>,
}

impl DspFrame {
    pub fn empty(num_bars: usize) -> Self {
        Self {
            bar_heights: vec![0.0; num_bars],
        }
    }
}

pub fn dsp_thread_main(mut consumer: RingBufferConsumer, sender: Sender<DspFrame>, config: Config) {
    let fft_size = config.fft_size;
    let mut fft = FftProcessor::new(fft_size);
    let mut binner = LogBinner::new(
        config.num_bars,
        fft.num_bins(),
        SAMPLE_RATE,
        config.freq_min,
        config.freq_max,
        config.smoothing,
    );
    let mut sample_buf = vec![0.0f32; fft_size];
    let interval = Duration::from_nanos(1_000_000_000 / config.dsp_hz as u64);

    log::info!(
        "DSP thread started: FFT={}, bars={}, rate={}Hz, freq={}-{}Hz",
        fft_size,
        config.num_bars,
        config.dsp_hz,
        config.freq_min,
        config.freq_max,
    );

    loop {
        let frame_start = Instant::now();

        // Read latest samples from ring buffer
        let read = consumer.pop_slice(&mut sample_buf);
        if read < fft_size {
            sample_buf[read..].fill(0.0);
        }

        // FFT
        let magnitudes = fft.process(&sample_buf);

        // Log-scale binning with smoothing
        let bar_heights = binner.process(magnitudes);

        let frame = DspFrame {
            bar_heights: bar_heights.to_vec(),
        };

        let _ = sender.try_send(frame);

        let elapsed = frame_start.elapsed();
        if elapsed < interval {
            std::thread::sleep(interval - elapsed);
        }
    }
}
