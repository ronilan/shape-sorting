use incredible_elements::{Frame, FrameKind};
use incredible_helpers_styling::*;

use crate::core::State;
use crate::ui::{APP_HEIGHT, APP_WIDTH};

/// Builds the Frame for the board screen.
pub fn build() -> Frame<State> {
    let frame: Frame<State> = Frame::default();

    frame
        .width(APP_WIDTH)
        .height(APP_HEIGHT)
        .faint(Some(true))
        .kind(Some(FrameKind::Dotted))
        .focused_kind(Some(FrameKind::Dotted));

    frame
}
