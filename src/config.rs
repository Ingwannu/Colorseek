use std::{
    fs, io,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::color::ColorFormat;

const MIN_OFFSET: i32 = -240;
const MAX_OFFSET: i32 = 240;
const MIN_SAMPLE_INTERVAL_MS: u64 = 16;
const MAX_SAMPLE_INTERVAL_MS: u64 = 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    pub formats: Vec<ColorFormat>,
    pub offset_x: i32,
    pub offset_y: i32,
    pub sample_interval_ms: u64,
    pub copy_hotkey: String,
    pub autostart: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            formats: vec![ColorFormat::Hex, ColorFormat::Rgb],
            offset_x: 18,
            offset_y: 18,
            sample_interval_ms: 60,
            copy_hotkey: "Control+Alt+KeyC".to_string(),
            autostart: false,
        }
    }
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        if self.formats.is_empty() {
            self.formats.push(ColorFormat::Hex);
        }

        self.deduplicate_formats();
        self.offset_x = self.offset_x.clamp(MIN_OFFSET, MAX_OFFSET);
        self.offset_y = self.offset_y.clamp(MIN_OFFSET, MAX_OFFSET);
        self.sample_interval_ms = self
            .sample_interval_ms
            .clamp(MIN_SAMPLE_INTERVAL_MS, MAX_SAMPLE_INTERVAL_MS);
    }

    pub fn load_or_default(path: &Path) -> Self {
        let mut config = fs::read_to_string(path)
            .ok()
            .and_then(|json| serde_json::from_str::<Self>(&json).ok())
            .unwrap_or_default();
        config.sanitize();
        config
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        fs::write(path, json)
    }

    #[must_use]
    pub fn config_path() -> PathBuf {
        ProjectDirs::from("dev", "ingwannu", "Colorseek")
            .map(|dirs| dirs.config_dir().join("settings.json"))
            .unwrap_or_else(|| PathBuf::from("colorseek-settings.json"))
    }

    fn deduplicate_formats(&mut self) {
        let mut deduped = Vec::with_capacity(self.formats.len());

        for format in &self.formats {
            if !deduped.contains(format) {
                deduped.push(*format);
            }
        }

        self.formats = deduped;
    }
}
