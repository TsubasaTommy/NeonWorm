/// Maps FFT bins to visual bars on a logarithmic frequency scale.
/// Uses fractional bin positions with linear interpolation for smooth
/// low-frequency resolution even when FFT bins are coarse.
pub struct LogBinner {
    /// Fractional FFT bin position for each bar's center frequency
    center_bins: Vec<f32>,
    /// Integer bin range for max-magnitude fallback (used for wide bands)
    bin_ranges: Vec<(usize, usize)>,
    gains: Vec<f32>,
    smoothed: Vec<f32>,
    smoothing_alpha: f32,
}

impl LogBinner {
    pub fn new(
        num_bars: usize,
        num_fft_bins: usize,
        sample_rate: f32,
        freq_min: f32,
        freq_max: f32,
        smoothing_alpha: f32,
    ) -> Self {
        let bin_hz = sample_rate / (num_fft_bins as f32 * 2.0);
        let log_min = freq_min.ln();
        let log_max = freq_max.ln();

        let mut center_bins = Vec::with_capacity(num_bars);
        let mut bin_ranges = Vec::with_capacity(num_bars);
        let mut gains = Vec::with_capacity(num_bars);

        for i in 0..num_bars {
            let f_lo = (log_min + (log_max - log_min) * i as f32 / num_bars as f32).exp();
            let f_hi = (log_min + (log_max - log_min) * (i + 1) as f32 / num_bars as f32).exp();
            let f_center = (f_lo * f_hi).sqrt(); // Geometric mean

            // Fractional bin position for interpolation
            let center_bin = (f_center / bin_hz).clamp(0.0, (num_fft_bins - 1) as f32);
            center_bins.push(center_bin);

            // Integer range for wide bands (high frequencies)
            let bin_lo = (f_lo / bin_hz).floor() as usize;
            let bin_hi = (f_hi / bin_hz).ceil() as usize;
            let bin_lo = bin_lo.clamp(0, num_fft_bins - 1);
            let bin_hi = bin_hi.clamp(bin_lo + 1, num_fft_bins);
            bin_ranges.push((bin_lo, bin_hi));

            // Frequency gain correction (pink noise compensation)
            let t = i as f32 / num_bars as f32;
            gains.push(1.0 + t * 2.0);
        }

        Self {
            center_bins,
            bin_ranges,
            gains,
            smoothed: vec![0.0; num_bars],
            smoothing_alpha,
        }
    }

    /// Convert FFT magnitudes to bar heights (0.0..1.0).
    ///
    /// For narrow bands (few FFT bins), uses linear interpolation at the
    /// fractional center-bin position so adjacent bars get distinct values.
    /// For wide bands (many FFT bins), uses the max magnitude in the range.
    pub fn process(&mut self, magnitudes: &[f32]) -> &[f32] {
        let db_floor = -60.0f32;
        let db_range = -db_floor;
        let num_fft_bins = magnitudes.len();

        for i in 0..self.smoothed.len() {
            let (lo, hi) = self.bin_ranges[i];
            let band_width = hi - lo;

            let mag = if band_width <= 2 {
                // Narrow band: interpolate at fractional bin position
                // This gives each bar a unique value even when they share the same integer bin
                let pos = self.center_bins[i];
                let bin_lo = (pos.floor() as usize).min(num_fft_bins - 1);
                let bin_hi = (bin_lo + 1).min(num_fft_bins - 1);
                let frac = pos - pos.floor();
                magnitudes[bin_lo] * (1.0 - frac) + magnitudes[bin_hi] * frac
            } else {
                // Wide band: use max to avoid dilution
                magnitudes[lo..hi]
                    .iter()
                    .copied()
                    .fold(0.0f32, f32::max)
            };

            // Convert to dB
            let db = 10.0 * (mag + 1e-10).log10();

            // Apply frequency gain correction
            let db_corrected = db + 10.0 * self.gains[i].log10();

            // Normalize to 0..1
            let normalized = ((db_corrected - db_floor) / db_range).clamp(0.0, 1.0);

            // Exponential moving average
            self.smoothed[i] =
                self.smoothing_alpha * normalized + (1.0 - self.smoothing_alpha) * self.smoothed[i];
        }

        &self.smoothed
    }
}
