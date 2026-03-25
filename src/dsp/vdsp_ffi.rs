//! Raw FFI bindings to Apple Accelerate/vDSP framework.
//! Type sizes are for arm64 (Apple Silicon): vDSP_Length = u64, vDSP_Stride = i64.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::c_void;

pub type vDSP_Length = u64;
pub type vDSP_Stride = i64;
pub type vDSP_DFT_Setup = *mut c_void;

#[repr(i32)]
pub enum vDSP_DFT_Direction {
    Forward = 1,
    Inverse = -1,
}

#[repr(C)]
pub struct DSPSplitComplex {
    pub realp: *mut f32,
    pub imagp: *mut f32,
}

#[link(name = "Accelerate", kind = "framework")]
extern "C" {
    /// Create a DFT setup for real-to-complex, out-of-place transform.
    pub fn vDSP_DFT_zrop_CreateSetup(
        previous: vDSP_DFT_Setup,
        length: vDSP_Length,
        direction: vDSP_DFT_Direction,
    ) -> vDSP_DFT_Setup;

    /// Execute a previously created DFT setup.
    pub fn vDSP_DFT_Execute(
        setup: vDSP_DFT_Setup,
        ir: *const f32,
        ii: *const f32,
        or_: *mut f32,
        oi: *mut f32,
    );

    /// Destroy a DFT setup.
    pub fn vDSP_DFT_DestroySetup(setup: vDSP_DFT_Setup);

    /// Generate a Hann window.
    /// flag: 0 = vDSP_HALF_WINDOW, 1 = vDSP_HANN_DENORM, 2 = vDSP_HANN_NORM
    pub fn vDSP_hann_window(c: *mut f32, length: vDSP_Length, flag: i32);

    /// Vector multiply: C[i] = A[i] * B[i]
    pub fn vDSP_vmul(
        a: *const f32,
        ia: vDSP_Stride,
        b: *const f32,
        ib: vDSP_Stride,
        c: *mut f32,
        ic: vDSP_Stride,
        n: vDSP_Length,
    );

    /// Complex magnitude squared: C[i] = A.real[i]^2 + A.imag[i]^2
    pub fn vDSP_zvmags(
        a: *const DSPSplitComplex,
        ia: vDSP_Stride,
        c: *mut f32,
        ic: vDSP_Stride,
        n: vDSP_Length,
    );

    /// Scalar-vector multiply: C[i] = A[i] * B
    pub fn vDSP_vsmul(
        a: *const f32,
        ia: vDSP_Stride,
        b: *const f32,
        c: *mut f32,
        ic: vDSP_Stride,
        n: vDSP_Length,
    );
}

/// Safe wrapper around vDSP_DFT_Setup with automatic cleanup.
pub struct DftSetup {
    setup: vDSP_DFT_Setup,
}

impl DftSetup {
    pub fn new(length: usize) -> Option<Self> {
        let setup = unsafe {
            vDSP_DFT_zrop_CreateSetup(
                std::ptr::null_mut(),
                length as vDSP_Length,
                vDSP_DFT_Direction::Forward,
            )
        };
        if setup.is_null() {
            None
        } else {
            Some(Self { setup })
        }
    }

    pub fn raw(&self) -> vDSP_DFT_Setup {
        self.setup
    }
}

impl Drop for DftSetup {
    fn drop(&mut self) {
        if !self.setup.is_null() {
            unsafe {
                vDSP_DFT_DestroySetup(self.setup);
            }
        }
    }
}

// DftSetup is Send because vDSP_DFT_Execute is thread-safe
// as long as the setup is not destroyed concurrently.
unsafe impl Send for DftSetup {}
