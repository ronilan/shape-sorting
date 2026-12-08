use std::cell::Cell;

#[derive(Clone, Debug, Default)]
pub struct TimerState {
    pub elapsed_ms: Cell<u128>,
}
