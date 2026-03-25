use super::vdsp_ffi::{self, DSPSplitComplex, DftSetup, vDSP_Length};
use super::windowing;

pub struct FftProcessor {
    setup: DftSetup,
    fft_size: usize,
    window: Vec<f32>,
    windowed: Vec<f32>,
    input_imag: Vec<f32>,
    output_real: Vec<f32>,
    output_imag: Vec<f32>,
    magnitudes: Vec<f32>,
}

impl FftProcessor {
    pub fn new(fft_size: usize) -> Self {
        let setup = DftSetup::new(fft_size).expect("Failed to create vDSP DFT setup");
        let window = windowing::generate_hann_window(fft_size);
        let half = fft_size / 2;

        Self {
            setup,
            fft_size,
            window,
            windowed: vec![0.0; fft_size],
            input_imag: vec![0.0; fft_size],
            output_real: vec![0.0; half],
            output_imag: vec![0.0; half],
            magnitudes: vec![0.0; half],
        }
    }

    /// Process input samples through FFT and return magnitude spectrum.
    /// Input must be exactly `fft_size` samples.
    /// Returns `fft_size / 2` magnitude values.
    pub fn process(&mut self, input: &[f32]) -> &[f32] {
        assert_eq!(input.len(), self.fft_size);

        // Apply Hann window
        windowing::apply_window(input, &self.window, &mut self.windowed);

        let half = self.fft_size / 2;

        // Execute real-to-complex DFT
        unsafe {
            vdsp_ffi::vDSP_DFT_Execute(
                self.setup.raw(),
                self.windowed.as_ptr(),
                self.input_imag.as_ptr(),
                self.output_real.as_mut_ptr(),
                self.output_imag.as_mut_ptr(),
            );
        }

        // Compute magnitude squared: |X[k]|^2 = Re^2 + Im^2
        unsafe {
            let split = DSPSplitComplex {
                realp: self.output_real.as_mut_ptr(),
                imagp: self.output_imag.as_mut_ptr(),
            };
            vdsp_ffi::vDSP_zvmags(
                &split,
                1,
                self.magnitudes.as_mut_ptr(),
                1,
                half as vDSP_Length,
            );
        }

        // Scale by 1/(fft_size^2) to normalize
        let scale = 1.0 / (self.fft_size as f32 * self.fft_size as f32);
        unsafe {
            vdsp_ffi::vDSP_vsmul(
                self.magnitudes.as_ptr(),
                1,
                &scale,
                self.magnitudes.as_mut_ptr(),
                1,
                half as vDSP_Length,
            );
        }

        &self.magnitudes
    }

    pub fn fft_size(&self) -> usize {
        self.fft_size
    }

    pub fn num_bins(&self) -> usize {
        self.fft_size / 2
    }
}
