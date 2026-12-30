// A slider drag on the utility panel.
fn utility_gui_screen_mouse_dragged_pre(
    game: &crate::game::Game<'_>,
    screen: &crate::game::native_hooks::NativeScreenView<'_>,
    button: i32,
    delta: [f32; 2],
    modifiers: u32,
    canceled: &mut bool,
) -> std::ops::ControlFlow<()> {
    let _ = (button, delta, modifiers);
    if screen.id == "mod"
        && crate::game::utility_gui_screen::dragged(
            game,
            screen.mouse,
            [screen.rect[2], screen.rect[3]],
        )
    {
        *canceled = true;
    }
    std::ops::ControlFlow::Continue(())
}
