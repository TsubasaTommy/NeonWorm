use super::vdsp_ffi::{self, vDSP_Length};

/// Generate a Hann window of the given length using vDSP hardware acceleration.
pub fn generate_hann_window(length: usize) -> Vec<f32> {
    let mut window = vec![0.0f32; length];
    unsafe {
        // flag = 0: vDSP_HALF_WINDOW (full symmetric Hann window)
        vdsp_ffi::vDSP_hann_window(window.as_mut_ptr(), length as vDSP_Length, 0);
    }
    window
}

/// Apply a window function to input samples using vDSP vector multiply.
pub fn apply_window(samples: &[f32], window: &[f32], output: &mut [f32]) {
    let n = samples.len().min(window.len()).min(output.len());
    unsafe {
        vdsp_ffi::vDSP_vmul(
            samples.as_ptr(),
            1,
            window.as_ptr(),
            1,
            output.as_mut_ptr(),
            1,
            n as vDSP_Length,
        );
    }
}
