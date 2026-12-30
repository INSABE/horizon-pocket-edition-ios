// The HUD: Highlighter boxes, the readouts, the NPC count note.
fn utility_gui_hud(
    game: &mut crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    corners: &mut horizon_client::extras_hud::Corners,
) {
    crate::game::utility_gui_glue::hud(game, batch, corners);
}
