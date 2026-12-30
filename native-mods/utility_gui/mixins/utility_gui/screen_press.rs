// A press on the utility panel: categories, toggles, presets, sliders.
fn utility_gui_screen_mouse_button_pressed_pre(
    game: &crate::game::Game<'_>,
    screen: &crate::game::native_hooks::NativeScreenView<'_>,
    button: i32,
    modifiers: u32,
    canceled: &mut bool,
) -> std::ops::ControlFlow<()> {
    let _ = modifiers;
    if screen.id == "mod"
        && crate::game::utility_gui_screen::pressed(
            game,
            screen.mouse,
            [screen.rect[2], screen.rect[3]],
            button,
        )
    {
        *canceled = true;
    }
    std::ops::ControlFlow::Continue(())
}
