// The utility panel itself: the mod's own screen (opened with Right Alt),
// drawn over the world in the preview's look — categories on the left,
// module toggle cards in the middle, the Highlighter settings on the right,
// and a status footer. Presses and slider drags come through the screen
// hooks; every change is kept at once.
use super::utility_gui as ug;
use super::utility_gui_glue as glue;
use super::Game;
use horizon_client::hud::HudBatch;
use std::cell::Cell;

thread_local! {
    /// The category page showing.
    static CATEGORY: Cell<ug::Category> = const { Cell::new(ug::Category::All) };
    /// The slider being dragged, if any.
    static DRAGGING: Cell<Option<ug::Slider>> = const { Cell::new(None) };
}

fn fill(game: &Game<'_>, batch: &mut HudBatch, r: ug::Rect, argb: u32) {
    game.native_fill(batch, r, argb);
}

fn text(game: &Game<'_>, batch: &mut HudBatch, s: &str, x: f32, y: f32, argb: u32) {
    game.native_text(batch, s, [x, y], argb, false);
}

fn toggle_pill(game: &Game<'_>, batch: &mut HudBatch, r: ug::Rect, on: bool) {
    fill(game, batch, r, if on { ug::ACCENT } else { ug::TRACK });
    let knob = 14.0;
    let x = if on {
        r[0] + r[2] - knob - 3.0
    } else {
        r[0] + 3.0
    };
    fill(
        game,
        batch,
        [x, r[1] + (r[3] - knob) / 2.0, knob, knob],
        if on { 0xFF_0C241B } else { ug::INK },
    );
}

pub(super) fn render(game: &Game<'_>, batch: &mut HudBatch) {
    if game.native_mod_screen() != Some(ug::ID) || !game.native_on(ug::ID) {
        return;
    }
    let s = glue::settings(game);
    let category = CATEGORY.with(Cell::get);
    let l = ug::layout(batch.width, batch.height, category);
    let p = l.panel;

    fill(game, batch, [0.0, 0.0, batch.width, batch.height], ug::DIM);
    fill(game, batch, p, ug::PANEL_EDGE);
    fill(
        game,
        batch,
        [p[0] + 1.0, p[1] + 1.0, p[2] - 2.0, p[3] - 2.0],
        ug::PANEL,
    );

    // Header: title, the key pill, close.
    text(game, batch, "Utility", p[0] + 14.0, p[1] + 12.0, ug::INK);
    let pill = [p[0] + p[2] - 112.0, p[1] + 8.0, 68.0, 20.0];
    fill(game, batch, pill, ug::ACCENT_DIM);
    text(
        game,
        batch,
        "Right Alt",
        pill[0] + 8.0,
        pill[1] + 6.0,
        ug::ACCENT,
    );
    text(
        game,
        batch,
        "x",
        l.close[0] + 8.0,
        l.close[1] + 5.0,
        ug::MUTED,
    );

    // Categories.
    for (cat, r) in &l.categories {
        if *cat == category {
            fill(game, batch, *r, ug::ACCENT_DIM);
        }
        text(
            game,
            batch,
            cat.label(),
            r[0] + 10.0,
            r[1] + 10.0,
            if *cat == category {
                ug::ACCENT
            } else {
                ug::MUTED
            },
        );
    }

    // Module cards.
    for (module, card, toggle) in &l.cards {
        let on = s.on(*module);
        fill(game, batch, *card, ug::CARD);
        if on {
            fill(game, batch, [card[0], card[1], 2.0, card[3]], ug::ACCENT);
        }
        text(
            game,
            batch,
            module.name(),
            card[0] + 10.0,
            card[1] + 7.0,
            ug::INK,
        );
        if card[3] >= 38.0 {
            text(
                game,
                batch,
                module.description(),
                card[0] + 10.0,
                card[1] + 21.0,
                ug::MUTED,
            );
        }
        toggle_pill(game, batch, *toggle, on);
    }

    // Highlighter settings.
    let sx = l.settings_x;
    text(game, batch, "Highlighter", sx, l.body_top + 2.0, ug::INK);
    text(
        game,
        batch,
        &format!("Colour - {}", s.preset_name().unwrap_or("Custom")),
        sx,
        l.body_top + 16.0,
        ug::MUTED,
    );
    for (i, r) in l.presets.iter().enumerate() {
        let rgb = ug::PRESETS[i].1;
        let argb =
            0xFF00_0000 | (u32::from(rgb[0]) << 16) | (u32::from(rgb[1]) << 8) | u32::from(rgb[2]);
        if rgb == s.rgb {
            fill(
                game,
                batch,
                [r[0] - 2.0, r[1] - 2.0, r[2] + 4.0, r[3] + 4.0],
                ug::INK,
            );
        }
        fill(game, batch, *r, argb);
    }
    for (slider, r) in &l.sliders {
        text(game, batch, slider.label(), r[0], r[1] - 11.0, ug::MUTED);
        let value = s.slider_value(*slider);
        let vw = game.native_text_width(batch, &value);
        text(
            game,
            batch,
            &value,
            r[0] + r[2] - vw,
            r[1] - 11.0,
            ug::MUTED,
        );
        let track = [r[0], r[1] + 4.0, r[2], 5.0];
        fill(game, batch, track, ug::TRACK);
        let f = s.fraction(*slider);
        fill(
            game,
            batch,
            [track[0], track[1], track[2] * f, track[3]],
            ug::ACCENT,
        );
        fill(
            game,
            batch,
            [track[0] + track[2] * f - 5.0, r[1], 10.0, 13.0],
            ug::INK,
        );
    }

    // Footer: where the Highlighter stands.
    fill(game, batch, l.footer, ug::ACCENT_DIM);
    let (shown, loaded, sp) = glue::status();
    let line = if !s.highlighter {
        "Highlighter off - singleplayer only".to_owned()
    } else if !sp {
        "Highlighter locked: singleplayer only".to_owned()
    } else {
        format!("Singleplayer - {}", ug::count_note(shown, loaded))
    };
    text(
        game,
        batch,
        &line,
        l.footer[0] + 10.0,
        l.footer[1] + 8.0,
        ug::ACCENT,
    );
}

/// A press on the panel. True when the panel took it.
pub(super) fn pressed(game: &Game<'_>, mouse: [f32; 2], size: [f32; 2], button: i32) -> bool {
    if game.native_mod_screen() != Some(ug::ID) || button != 0 {
        return false;
    }
    let category = CATEGORY.with(Cell::get);
    let l = ug::layout(size[0], size[1], category);
    match ug::hit(&l, mouse[0], mouse[1]) {
        Some(ug::Action::Close) => {
            // Closing needs &mut Game: queue it as a panel-key press.
            glue::queue_toggle();
            true
        }
        Some(ug::Action::Category(c)) => {
            CATEGORY.with(|cell| cell.set(c));
            true
        }
        Some(ug::Action::Toggle(module)) => {
            let mut s = glue::settings(game);
            s.flip(module);
            glue::store(game, s);
            true
        }
        Some(ug::Action::Preset(i)) => {
            let mut s = glue::settings(game);
            s.rgb = ug::PRESETS[i].1;
            glue::store(game, s);
            true
        }
        Some(ug::Action::Slider(slider, fraction)) => {
            DRAGGING.with(|cell| cell.set(Some(slider)));
            let mut s = glue::settings(game);
            s.set_fraction(slider, fraction);
            glue::store(game, s);
            true
        }
        None => {
            // A press on the panel but on nothing: still the panel's.
            mouse[0] >= l.panel[0]
                && mouse[0] < l.panel[0] + l.panel[2]
                && mouse[1] >= l.panel[1]
                && mouse[1] < l.panel[1] + l.panel[3]
        }
    }
}

/// The pointer moved with a button held: a dragged slider follows it.
pub(super) fn dragged(game: &Game<'_>, mouse: [f32; 2], size: [f32; 2]) -> bool {
    if game.native_mod_screen() != Some(ug::ID) {
        return false;
    }
    let Some(slider) = DRAGGING.with(Cell::get) else {
        return false;
    };
    let l = ug::layout(size[0], size[1], CATEGORY.with(Cell::get));
    if let Some((_, rect)) = l.sliders.iter().find(|(s, _)| *s == slider) {
        let mut s = glue::settings(game);
        s.set_fraction(slider, (mouse[0] - rect[0]) / rect[2]);
        glue::store(game, s);
    }
    true
}

pub(super) fn released() {
    DRAGGING.with(|cell| cell.set(None));
}
