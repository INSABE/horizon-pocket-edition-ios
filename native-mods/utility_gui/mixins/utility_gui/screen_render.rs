// The utility panel over the world (the mod's own screen).
fn utility_gui_screen_render_post(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    screen: &crate::game::native_hooks::NativeScreenView<'_>,
) {
    if screen.id == "mod" {
        crate::game::utility_gui_screen::render(game, batch);
    }
}
