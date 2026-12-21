#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolution {
    width: u32,
    height: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ResolutionError {
    ZeroWidth,
    ZeroHeight,
}

impl Resolution {
    pub fn new(width: u32, height: u32) -> Result<Self, ResolutionError> {
        if width == 0 || height == 0 {
            return Err(if width == 0 {
                ResolutionError::ZeroWidth
            } else {
                ResolutionError::ZeroHeight
            });
        }
        Ok(Self { width, height })
    }

    pub fn aspect_ratio(&self) -> f64 {
        let ratio = self.width as f64 / self.height as f64;
        return ratio;
    }

    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    pub(crate) fn height(&self) -> u32 {
        self.height
    }
}

#[cfg(test)]
#[path = "resolution/tests.rs"]
mod tests;
