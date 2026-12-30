// The mod's row in Options > Mods, with its panel key.
fn utility_gui_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    crate::game::utility_gui_glue::list(mods);
}
