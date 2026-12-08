use std::cell::Cell;

use incredible::*;
use incredible_elements::{Button, Frame};
use incredible_helpers_layout::*;
use incredible_macros_decl::element_for;

use crate::core::State;
use crate::core::enums::GameState;
use crate::ui::screens::splash::{
    controls, desc, exit_button, fastest_game, frame, selector, sub_title, title, total_time_wasted,
};
use crate::ui::{APP_HEIGHT, APP_WIDTH};

element_for! {
  pub struct Splash for State {
      selected_index: Cell<Option<usize>> = Cell::new(None)
  }
}

impl Splash {
    /// Builds the splash screen UI and wires all handlers.
    pub fn new() -> Self {
        let el = Self::blank();

        el.look(Look::from((APP_WIDTH, APP_HEIGHT, ' ')));

        let frame: Frame<State> = frame::build();

        let name = title::build();
        let sub_title = sub_title::build();
        let selector = selector::build();
        let fastest_game_text = fastest_game::build();
        let desc = desc::build();
        let total_time_wasted_text = total_time_wasted::build();
        let controls = controls::build();

        // Elements are auto positioned according to order
        frame.add(name);
        frame.add(sub_title);
        frame.add(selector);
        frame.add(fastest_game_text);
        frame.add(desc);
        frame.add(total_time_wasted_text);

        frame
            .elements_flow_down(1) // Align is Start by default
            .elements_snap_center_x() // Equivalent to setting Align Center
            .elements_to_center_y(); // All to center

        // Elements are fixed positioned.
        let exit_button = exit_button::build();
        frame.add(exit_button);
        frame.add(controls);

        el.add(frame);

        el
            // Tab cycles focus between the mode buttons and the Exit button.
            .internal_on_key(|el, _state, event| {
                if event.key == Key::Tab {
                    // get selector (Rectangle)

                    let btns = el.elements.dcot::<Button<State>>();

                    if btns.is_empty() {
                        return;
                    }

                    let next = match el.selected_index.get() {
                        Some(idx) => (idx + 1) % btns.len(),
                        None => 0,
                    };

                    el.selected_index.set(Some(next));

                    let selected = el.selected_index.get();
                    for (i, btn) in btns.into_iter().enumerate() {
                        btn.focused(Some(i) == selected);
                    }
                }

                el.draw();
            })
            // Only show splash elements while in Splash state.
            .internal_on_state(|el, state, _ev| {
                el.showed(state.game_state == GameState::Splash);
                el.draw();
            });

        el
    }
}

impl Default for Splash {
    /// Default constructor for the splash element.
    fn default() -> Self {
        Self::new()
    }
}
