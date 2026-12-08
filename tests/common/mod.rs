use incredible::*;
use incredible_elements::App;
use std::sync::Arc;

use shape_sorting::ui::app::{boot, build};

pub fn key_event(key: Key, mods: &[KeyMod]) -> EventKey {
    EventKey {
        loop_count: 0,
        key,
        modifiers: mods.to_vec(),
        repeated: 0,
        timestamp: 0.0,
    }
}

pub fn click_event(x: isize, y: isize) -> EventMouse {
    EventMouse {
        loop_count: 0,
        mouse: Mouse::Click,
        x,
        y,
        modifiers: Vec::new(),
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    }
}

pub fn drag_event(x: isize, y: isize) -> EventMouse {
    EventMouse {
        loop_count: 0,
        mouse: Mouse::Drag,
        x,
        y,
        modifiers: Vec::new(),
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    }
}

pub fn build_app_with_state(
    state: shape_sorting::core::State,
) -> incredible::tui::DeferredValue<shape_sorting::core::State> {
    build().run(state)
}

pub fn default_state() -> shape_sorting::core::State {
    boot()
}
