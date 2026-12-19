use crate::domain::resolution::Resolution;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplayMode {
    resolution: Resolution,
    refresh_rate: f64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum DisplayModeError {
    InvalidRefreshRate,
}

impl DisplayMode {
    pub fn new(
        resolution: Resolution,
        refresh_rate: f64,
    ) -> Result<Self, DisplayModeError> {
        if refresh_rate <= 0.0 || !refresh_rate.is_finite() {
            return Err(DisplayModeError::InvalidRefreshRate);
        }

        Ok(Self {
            resolution,
            refresh_rate,
        })
    }

    pub fn resolution(&self) -> Resolution {
        self.resolution
    }

    pub fn refresh_rate(&self) -> f64 {
        self.refresh_rate
    }
}

#[cfg(test)]
#[path = "display_mode/tests.rs"]
mod tests;