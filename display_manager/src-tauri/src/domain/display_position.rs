#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayPosition {
    x: i32,
    y: i32,
}

impl DisplayPosition {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }
}

#[cfg(test)]
#[path = "display_position/tests.rs"]
mod tests;
