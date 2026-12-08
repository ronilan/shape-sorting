use incredible::*;
use incredible_helpers_styling::*;
use incredible_macros_decl::element;

use crate::ui::elements::falling_shape::falling_shape_options::FallingShapeOptions;
use crate::ui::elements::falling_shape::falling_shape_state::FallingShapeState;

// -----------------------------
// FallingShape
// -----------------------------
element! {
  pub struct FallingShape<S> {
      options: FallingShapeOptions = FallingShapeOptions::default(),
      internal_state: FallingShapeState = FallingShapeState::default(),
  }
}

impl<S: Clone + PartialEq> FallingShape<S> {
    /// Constructs a falling shape with default options applied to look/color.
    pub fn default() -> Self {
        let el = Self::blank();

        el.look(Look::from(el.options.shape))
            .color(Some(Color::Ansi(el.options.color)));
        el.internal_state.velocity.set(el.options.velocity);

        el
            // Respond to status change with a draw
            .internal_on_change(|el, _, _event| {
                if el.decoration().should_request_draw(&el.status) {
                    el.draw();
                }
            });

        el
    }

    /// Constructs a falling shape with the provided options.
    pub fn new(options: FallingShapeOptions) -> Self {
        let mut el = Self::default();

        el.options.color = options.color;
        el.options.shape = options.shape;
        el.options.velocity = options.velocity;
        el.internal_state.velocity.set(options.velocity);

        el.look(Look::from(el.options.shape))
            .color(Some(Color::Ansi(el.options.color)));

        el
    }

    /// Advances the falling shape using simple gravity.
    pub fn step(&self, gravity: f32, max_velocity: f32) {
        let v = (self.internal_state.velocity.get() + gravity).min(max_velocity);
        self.internal_state.velocity.set(v);

        let next_y = self.internal_state.y_f.get() + v;
        self.internal_state.y_f.set(next_y);
        self.y(next_y.floor() as isize);
    }
}
