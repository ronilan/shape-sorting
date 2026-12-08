use std::cell::Cell;

use incredible::*;
use incredible_elements::{Button, Frame};
use incredible_macros_decl::element_for;

use crate::core::State;
use crate::core::enums::GameState;
use crate::ui::screens::board::shape_sorting::ShapeSorting;
use crate::ui::screens::board::{controls, exit_button, frame, reset_button, timer};
use crate::ui::{APP_HEIGHT, APP_WIDTH};

element_for! {
  pub struct Board for State {
      selected_index: Cell<Option<usize>> = Cell::new(None)
  }
}

impl Board {
    /// Builds the main game board UI and wires all handlers.
    pub fn new() -> Self {
        let el = Self::blank();

        el.look(Look::from((APP_WIDTH, APP_HEIGHT, ' ')));
        // Board owns compositing for its subtree. It paints on demand instead
        // of auto-rendering every tick; child draw() calls become requests
        // that Board services in its on_loop handler below.
        el.draw_override(Some(DrawOverride::default()));

        let frame: Frame<State> = frame::build();

        let shape_sorting = ShapeSorting::new();

        let timer_el = timer::build();
        let controls_text = controls::build();
        let exit_button: Button<State> = exit_button::build();
        let reset_button: Button<State> = reset_button::build();

        // Element are fixed positioned.
        frame.add(shape_sorting);
        frame.add(timer_el);
        frame.add(reset_button);
        frame.add(exit_button);
        frame.add(controls_text);

        el.add(frame);

        // Setting showed to false on the fully composed element
        // allows setter to act on sub elements.
        el.showed(false);

        el
            // Tab cycles focus between board-level buttons (Back/Reset).
            .internal_on_key(|el, _state, event| {
                if event.key == Key::Tab {
                    let text_btns = el.elements.dcot::<Button<State>>();

                    let total = text_btns.len();
                    if total == 0 {
                        return;
                    }

                    let next = match el.selected_index.get() {
                        Some(idx) => (idx + 1) % total,
                        None => 0,
                    };

                    el.selected_index.set(Some(next));

                    let selected = el.selected_index.get();
                    for (i, btn) in text_btns.into_iter().enumerate() {
                        btn.focused(Some(i) == selected);
                    }
                }

                el.draw();
            })
            // Sub elements cannot present themselves while Board owns the
            // surface; their draw() calls arrive here as draw_requested.
            .internal_on_loop(|el, _, event| {
                if event.draw_requested {
                    el.draw();
                }
            })
            .internal_on_state(|el, state, event| {
                let showed = state.game_state != GameState::Splash
                    && state.game_state != GameState::Completed;
                let was_showed = el.get_showed();
                el.showed(showed);

                // A state transition can change descendant visibility (for
                // example the Reset button) without changing Board's own
                // status, so repaint on both kinds of change.
                if was_showed != showed || event.prev_state.game_state != state.game_state {
                    el.draw();
                }
            });

        el
    }
}

impl Default for Board {
    /// Default constructor for the board element.
    fn default() -> Self {
        Self::new()
    }
}
