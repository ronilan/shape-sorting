#[derive(Clone, Debug)]
pub struct ColoredShapeOptions {
    pub color: u8,
    pub shape: char,
    pub draggable: bool,
}

impl Default for ColoredShapeOptions {
    fn default() -> Self {
        Self {
            color: 0,
            shape: '+',
            draggable: false,
        }
    }
}
