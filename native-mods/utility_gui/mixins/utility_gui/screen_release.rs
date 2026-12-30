// A release ends a slider drag on the utility panel.
fn utility_gui_screen_mouse_button_released_pre(
    game: &crate::game::Game<'_>,
    screen: &crate::game::native_hooks::NativeScreenView<'_>,
    button: i32,
    modifiers: u32,
    canceled: &mut bool,
) -> std::ops::ControlFlow<()> {
    let _ = (game, button, modifiers, canceled);
    if screen.id == "mod" {
        crate::game::utility_gui_screen::released();
    }
    std::ops::ControlFlow::Continue(())
}
