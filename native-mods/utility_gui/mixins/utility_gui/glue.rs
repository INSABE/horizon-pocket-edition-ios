// Utility GUI in the game (not in the pure runtime): the module row and
// settings page, the Right Alt key, and the HUD — the Highlighter's boxes
// around loaded player-shaped entities, the coordinates/FPS readouts and the
// NPC count note.
//
// The Highlighter is singleplayer-only: it draws only while this window
// positively owns an integrated world that is not published to the network
// and has no splitscreen guests. On any server (multiplayer, LAN guest, a
// world opened to LAN) it stays locked off, so it is an NPC finder for your
// own world, never a player ESP.
use super::utility_gui as ug;
use super::Game;
use horizon_client::extras::Corner;
use horizon_client::extras_hud::Corners;
use horizon_client::hud::HudBatch;
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

thread_local! {
    /// The settings, read once from their files, then kept.
    static SETTINGS: Cell<Option<ug::Settings>> = const { Cell::new(None) };
    /// What the last HUD pass found: boxes drawn, NPCs loaded, singleplayer.
    static STATUS: Cell<(usize, usize, bool)> = const { Cell::new((0, 0, false)) };
    /// The frame rate, smoothed from the frame hook's elapsed time.
    static FPS: Cell<f32> = const { Cell::new(0.0) };
}

/// Right Alt presses since the last frame.
static TOGGLES: AtomicU32 = AtomicU32::new(0);

pub(super) fn settings(game: &Game<'_>) -> ug::Settings {
    SETTINGS.with(|s| {
        let found = s
            .get()
            .unwrap_or_else(|| ug::Settings::read(|key| game.native_setting(ug::ID, key)));
        s.set(Some(found));
        found
    })
}

pub(super) fn store(game: &Game<'_>, s: ug::Settings) {
    SETTINGS.with(|cell| cell.set(Some(s)));
    for (key, value) in s.stored() {
        game.native_set_setting(ug::ID, key, &value);
    }
}

/// Whether this window is positively in its own unpublished singleplayer
/// world. Anything else — a server, a LAN guest, a world opened to LAN,
/// splitscreen guests, the title screen — is not, and the Highlighter
/// stays off there.
pub(super) fn singleplayer(game: &Game<'_>) -> bool {
    game.player.is_some()
        && game.lan.is_none()
        && game
            .integrated
            .as_ref()
            .is_some_and(|s| s.published().is_none() && !s.has_split_players())
}

/// The last HUD pass's `(shown, loaded, singleplayer)`, for the panel footer.
pub(super) fn status() -> (usize, usize, bool) {
    STATUS.with(Cell::get)
}

// ---- the mod's row and page --------------------------------------------------

pub(super) fn list(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: ug::ID.into(),
        title: format!("{} {}", ug::NAME, ug::VERSION),
        description: ug::DESCRIPTION.into(),
        keys: vec![[
            ug::OPEN_KEY.into(),
            "Open utility panel".into(),
            ug::DEFAULT_KEY.into(),
        ]],
    });
}

pub(super) fn page(game: &Game<'_>, mod_id: &str, buttons: &mut Vec<String>) {
    if mod_id == ug::ID {
        buttons.extend(ug::page_labels(settings(game)));
    }
}

pub(super) fn page_click(game: &Game<'_>, mod_id: &str, button: usize) {
    if mod_id != ug::ID {
        return;
    }
    let mut s = settings(game);
    if ug::page_click(&mut s, button) {
        store(game, s);
    }
}

// ---- the panel key -----------------------------------------------------------

/// A key went down or up: Right Alt (or the player's rebind) toggles the
/// panel. The opening itself waits for the frame, as screen hooks only read.
pub(super) fn key(game: &Game<'_>, key: &str, pressed: bool) {
    if !pressed || !game.native_on(ug::ID) {
        return;
    }
    let bound = game.native_mod_key(ug::ID, ug::OPEN_KEY, ug::DEFAULT_KEY);
    if key == bound && (game.native_playing() || game.native_mod_screen() == Some(ug::ID)) {
        TOGGLES.fetch_add(1, Ordering::Relaxed);
    }
}

/// Asks the next frame to toggle the panel (the screen's close button:
/// screen hooks only read the game, closing needs it mutably).
pub(super) fn queue_toggle() {
    TOGGLES.fetch_add(1, Ordering::Relaxed);
}

/// Once a frame: the panel key's presses open or close the panel, and the
/// frame rate is kept for the FPS module.
pub(super) fn frame(game: &mut Game<'_>, elapsed: Duration) {
    let secs = elapsed.as_secs_f32();
    if secs > 0.0 {
        FPS.with(|fps| {
            let now = 1.0 / secs;
            let old = fps.get();
            fps.set(if old <= 0.0 {
                now
            } else {
                old * 0.9 + now * 0.1
            });
        });
    }
    if TOGGLES.swap(0, Ordering::Relaxed) % 2 == 0 || !game.native_on(ug::ID) {
        return;
    }
    if game.native_mod_screen() == Some(ug::ID) {
        game.native_mod_screen_close(ug::ID);
    } else if game.native_playing() {
        game.native_mod_screen_open(ug::ID);
    }
}

// ---- the HUD -----------------------------------------------------------------

fn facing(yaw: f32) -> &'static str {
    let i = (yaw / 90.0 + 0.5).floor() as i32 & 3;
    ["South (+Z)", "West (-X)", "North (-Z)", "East (+X)"][i as usize]
}

/// The coordinates/FPS readout in the top-left corner.
fn readout(game: &Game<'_>, batch: &mut HudBatch, corners: &mut Corners, s: ug::Settings) {
    let mut lines: Vec<String> = Vec::new();
    if s.coordinates {
        if let Some(p) = game.native_player() {
            lines.push(format!("XYZ {:.1} / {:.1} / {:.1}", p.x, p.y, p.z));
            lines.push(format!("Facing {}", facing(p.yaw)));
        }
    }
    if s.fps {
        lines.push(format!("FPS {:.0}", FPS.with(Cell::get)));
    }
    if lines.is_empty() {
        return;
    }
    let w = lines
        .iter()
        .map(|l| game.native_text_width(batch, l))
        .fold(0.0, f32::max)
        + 8.0;
    let h = 11.0 * lines.len() as f32 + 5.0;
    let (x, y) = corners.place(Corner::TopLeft, w, h);
    game.native_fill(batch, [x, y, w, h], 0xB3_11181F);
    for (i, line) in lines.iter().enumerate() {
        game.native_text(
            batch,
            line,
            [x + 4.0, y + 3.0 + 11.0 * i as f32],
            ug::INK,
            true,
        );
    }
}

/// One NPC's screen-space box: its eight bounding-box corners projected with
/// this frame's camera, as a rectangle. None when it is behind the camera.
fn screen_box(
    game: &Game<'_>,
    batch: &HudBatch,
    feet: [f64; 3],
    half: f64,
    height: f64,
) -> Option<[f32; 4]> {
    let mut min = [f32::MAX, f32::MAX];
    let mut max = [f32::MIN, f32::MIN];
    for dx in [-half, half] {
        for dz in [-half, half] {
            for dy in [0.0, height] {
                let ndc = game.project([feet[0] + dx, feet[1] + dy, feet[2] + dz])?;
                let sx = (ndc[0] + 1.0) * 0.5 * batch.width;
                let sy = (1.0 - ndc[1]) * 0.5 * batch.height;
                min = [min[0].min(sx), min[1].min(sy)];
                max = [max[0].max(sx), max[1].max(sy)];
            }
        }
    }
    // A far NPC still gets a box big enough to see.
    let w = (max[0] - min[0]).max(6.0);
    let h = (max[1] - min[1]).max(10.0);
    let cx = (min[0] + max[0]) / 2.0;
    Some([cx - w / 2.0, max[1] - h, w, h])
}

fn outline(game: &Game<'_>, batch: &mut HudBatch, r: [f32; 4], argb: u32) {
    let t = 1.5;
    game.native_fill(batch, [r[0], r[1], r[2], t], argb);
    game.native_fill(batch, [r[0], r[1] + r[3] - t, r[2], t], argb);
    game.native_fill(batch, [r[0], r[1], t, r[3]], argb);
    game.native_fill(batch, [r[0] + r[2] - t, r[1], t, r[3]], argb);
}

/// The Highlighter and the count note. Returns nothing; the panel footer
/// reads the same numbers through `status`.
fn highlighter(game: &Game<'_>, batch: &mut HudBatch, corners: &mut Corners, s: ug::Settings) {
    let sp = singleplayer(game);
    let mut shown = 0usize;
    let mut loaded = 0usize;
    if s.highlighter && sp {
        if let Some(player) = game.player.as_ref() {
            let own = i64::from(game.own_entity_id());
            let reach = f64::from(s.distance);
            let mut candidates: Vec<(u32, f64)> = game
                .mobs
                .iter()
                .filter(|m| {
                    !m.removed
                        && m.kind.id == "minecraft:player"
                        && !m.extra.spectator
                        && i64::from(m.id) != own
                })
                .map(|m| (m.id, m.position.distance_squared(player.position)))
                .filter(|(_, d2)| *d2 <= reach * reach)
                .collect();
            loaded = ug::select_nearest(&mut candidates, ug::MAX_BOXES);
            let alpha = game.clock.camera_fraction();
            for (id, d2) in &candidates {
                let Some(m) = game.mobs.iter().find(|m| m.id == *id) else {
                    continue;
                };
                let feet = m.previous.lerp(m.position, alpha);
                let half = f64::from(m.width()) / 2.0 + 0.05;
                let height = f64::from(m.height()).max(0.5) + 0.1;
                let Some(r) = screen_box(game, batch, feet.to_array(), half, height) else {
                    continue;
                };
                if r[0] + r[2] < 0.0
                    || r[1] + r[3] < 0.0
                    || r[0] > batch.width
                    || r[1] > batch.height
                {
                    continue;
                }
                if s.fill {
                    game.native_fill(batch, r, s.fill_argb());
                }
                outline(game, batch, r, s.argb());
                shown += 1;
                if s.labels {
                    let label = format!("{:.0}m", d2.sqrt());
                    let tw = game.native_text_width(batch, &label);
                    game.native_text(
                        batch,
                        &label,
                        [r[0] + (r[2] - tw) / 2.0, r[1] - 11.0],
                        s.argb() | 0xFF00_0000,
                        true,
                    );
                }
            }
        }
    }
    STATUS.with(|cell| cell.set((shown, loaded, sp)));

    // The note: the count, or why the Highlighter is locked.
    let note = if s.highlighter && !sp {
        Some("Highlighter locked: singleplayer only".to_owned())
    } else if s.highlighter && s.npc_counter {
        Some(ug::count_note(shown, loaded))
    } else {
        None
    };
    if let Some(note) = note {
        let w = game.native_text_width(batch, &note) + 8.0;
        let (x, y) = corners.place(Corner::BottomLeft, w, 16.0);
        game.native_fill(batch, [x, y, w, 16.0], 0xB3_11181F);
        game.native_text(batch, &note, [x + 4.0, y + 4.0], ug::ACCENT, true);
    }
}

pub(super) fn hud(game: &Game<'_>, batch: &mut HudBatch, corners: &mut Corners) {
    if !game.native_on(ug::ID) {
        return;
    }
    let s = settings(game);
    readout(game, batch, corners, s);
    highlighter(game, batch, corners, s);
}
