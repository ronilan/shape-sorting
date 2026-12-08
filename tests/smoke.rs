mod common;

use shape_sorting::core::State;
use shape_sorting::ui::app::{boot, build};

#[test]
fn app_builds_and_runs() {
    let state = boot();
    let _deferred = build().run(state);
}

#[test]
fn screens_instantiate() {
    use shape_sorting::ui::screens::board::screen::Board;
    use shape_sorting::ui::screens::splash::screen::Splash;
    use shape_sorting::ui::screens::win::screen::Win;
    let _ = Board::new();
    let _ = Splash::new();
    let _ = Win::new();
}

#[test]
fn elements_instantiate() {
    use shape_sorting::core::State;
    use shape_sorting::ui::elements::colored_shape::ColoredShape;
    use shape_sorting::ui::elements::falling_shape::FallingShape;
    use shape_sorting::ui::elements::timer::Timer;
    let _ = ColoredShape::<State>::default();
    let _ = FallingShape::<State>::default();
    let _ = Timer::<State>::default();
    let _ = shape_sorting::ui::screens::board::build_drop_boxes();
    let _ = shape_sorting::ui::screens::board::build_shape_box();
    let _ = shape_sorting::ui::screens::board::build_shapes();
}
