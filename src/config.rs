use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    // DSP
    pub dsp_hz: u32,
    pub fft_size: usize,
    pub num_bars: usize,
    pub freq_min: f32,
    pub freq_max: f32,
    pub smoothing: f32,

    // Audio
    pub device: String,
    pub latency_ms: u32,

    // Display
    pub bar_gap: f32,

    // Colors (RGBA, 0.0-1.0)
    pub color_base: [f32; 4],
    pub color_peak: [f32; 4],

    // CLI-only (not in config file)
    #[serde(skip)]
    pub list_devices: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            dsp_hz: 10,
            fft_size: 2048,
            num_bars: 48,
            freq_min: 20.0,
            freq_max: 12000.0,
            smoothing: 0.3,
            device: String::new(),
            latency_ms: 100,
            bar_gap: 0.2,
            color_base: [0.0, 0.8, 0.4, 1.0],
            color_peak: [0.0, 1.0, 0.6, 1.0],
            list_devices: false,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let mut config = Self::load_from_file();
        config.apply_cli_args();
        config
    }

    fn config_path() -> Option<PathBuf> {
        dirs::home_dir().map(|d| d.join(".config").join("neonworm").join("config.toml"))
    }

    fn load_from_file() -> Self {
        let Some(path) = Self::config_path() else {
            log::info!("No config directory found, using defaults");
            return Self::default();
        };

        match std::fs::read_to_string(&path) {
            Ok(contents) => match toml::from_str::<Config>(&contents) {
                Ok(config) => {
                    log::info!("Loaded config from {}", path.display());
                    config
                }
                Err(e) => {
                    log::warn!("Failed to parse {}: {}, using defaults", path.display(), e);
                    Self::default()
                }
            },
            Err(_) => {
                log::info!(
                    "No config file at {}, using defaults",
                    path.display()
                );
                Self::default()
            }
        }
    }

    fn apply_cli_args(&mut self) {
        let args: Vec<String> = std::env::args().collect();

        if args.iter().any(|a| a == "--list-devices") {
            self.list_devices = true;
        }

        if let Some(name) = args
            .windows(2)
            .find(|w| w[0] == "--device")
            .map(|w| w[1].clone())
        {
            self.device = name;
        }
    }

    pub fn device_name(&self) -> Option<&str> {
        if self.device.is_empty() {
            None
        } else {
            Some(&self.device)
        }
    }
}
