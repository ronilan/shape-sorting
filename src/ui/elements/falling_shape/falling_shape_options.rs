#[derive(Clone, Debug)]
pub struct FallingShapeOptions {
    pub color: u8,
    pub shape: char,
    pub velocity: f32,
}

impl Default for FallingShapeOptions {
    fn default() -> Self {
        Self {
            color: 15,
            shape: '+',
            velocity: 0.0,
        }
    }
}
