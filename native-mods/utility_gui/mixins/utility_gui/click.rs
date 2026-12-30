// A click on the settings page.
fn utility_gui_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    crate::game::utility_gui_glue::page_click(game, mod_id, button);
}
