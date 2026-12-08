use std::cell::Cell;

#[derive(Clone, Debug, Default)]
pub struct FallingShapeState {
    pub y_f: Cell<f32>,
    pub velocity: Cell<f32>,
}
