use incredible::*;

use crate::core::State;
use crate::ui::elements::timer::Timer;

/// Builds the win-screen timer element.
pub(crate) fn build() -> Timer<State> {
    let timer = Timer::default();
    timer.focused(false);
    timer
}
