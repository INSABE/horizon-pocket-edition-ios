// Once a frame: the panel key's presses, the frame rate.
fn utility_gui_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    crate::game::utility_gui_glue::frame(game, elapsed);
}
