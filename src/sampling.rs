use std::time::Instant;

use device_query::{DeviceQuery, DeviceState};
use thiserror::Error;
use xcap::Monitor;

use crate::{
    color::Rgb,
    placement::{CursorPoint, Offset, OverlayPosition, overlay_position},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorSample {
    pub cursor: CursorPoint,
    pub color: Rgb,
    pub sampled_at: Instant,
}

impl CursorSample {
    #[must_use]
    pub fn overlay_position(self, offset: Offset) -> OverlayPosition {
        overlay_position(self.cursor, offset)
    }
}

#[derive(Debug, Error)]
pub enum SampleError {
    #[error("mouse query failed")]
    Mouse,
    #[error("screen capture failed: {0}")]
    Capture(String),
    #[error("cursor is outside the selected monitor")]
    OutOfBounds,
}

pub trait ColorSampler {
    fn sample(&self) -> Result<CursorSample, SampleError>;
}

pub struct XcapColorSampler {
    device_state: DeviceState,
}

impl XcapColorSampler {
    #[must_use]
    pub fn new() -> Self {
        Self {
            device_state: DeviceState::new(),
        }
    }

    #[must_use]
    pub fn cursor_position(&self) -> CursorPoint {
        let mouse = self.device_state.get_mouse();
        CursorPoint {
            x: mouse.coords.0,
            y: mouse.coords.1,
        }
    }
}

impl Default for XcapColorSampler {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorSampler for XcapColorSampler {
    fn sample(&self) -> Result<CursorSample, SampleError> {
        let cursor = self.cursor_position();
        let monitor = Monitor::from_point(cursor.x, cursor.y)
            .map_err(|error| SampleError::Capture(error.to_string()))?;
        let monitor_x = monitor
            .x()
            .map_err(|error| SampleError::Capture(error.to_string()))?;
        let monitor_y = monitor
            .y()
            .map_err(|error| SampleError::Capture(error.to_string()))?;
        let monitor_width = monitor
            .width()
            .map_err(|error| SampleError::Capture(error.to_string()))?;
        let monitor_height = monitor
            .height()
            .map_err(|error| SampleError::Capture(error.to_string()))?;

        if monitor_width == 0 || monitor_height == 0 {
            return Err(SampleError::OutOfBounds);
        }

        let local_x = (cursor.x - monitor_x).clamp(
            0,
            i32::try_from(monitor_width.saturating_sub(1)).unwrap_or(i32::MAX),
        ) as u32;
        let local_y = (cursor.y - monitor_y).clamp(
            0,
            i32::try_from(monitor_height.saturating_sub(1)).unwrap_or(i32::MAX),
        ) as u32;
        let image = monitor
            .capture_region(local_x, local_y, 1, 1)
            .map_err(|error| SampleError::Capture(error.to_string()))?;
        let pixel = image.get_pixel(0, 0).0;

        Ok(CursorSample {
            cursor,
            color: Rgb::new(pixel[0], pixel[1], pixel[2]),
            sampled_at: Instant::now(),
        })
    }
}
