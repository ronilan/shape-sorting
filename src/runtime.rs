use crate::core::State;
use crate::platform;
use crate::ui::app;

pub fn run() -> incredible::tui::DeferredValue<State> {
    platform::init();

    let state = app::boot();
    let app = app::build();

    let deferred = app.run(state);

    deferred.on_set(|final_state| {
        platform::save_state(&final_state);
    });

    deferred
}
