// The mod's settings page.
fn utility_gui_page(game: &mut crate::game::Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    crate::game::utility_gui_glue::page(game, mod_id, buttons);
}
