// Keys: Right Alt opens and closes the utility panel.
fn utility_gui_key(game: &mut crate::game::Game<'_>, key: &str, pressed: bool) {
    crate::game::utility_gui_glue::key(game, key, pressed);
}
