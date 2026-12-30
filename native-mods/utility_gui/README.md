# Utility GUI + Highlighter

A clean, comfortable utility panel for Horizon PE (Minecraft Java 26.3),
opened with **Right Alt**, with toggleable quality-of-life modules and a
**Highlighter** that boxes loaded player-shaped entities (NPCs) in a colour
you pick. Default colour: **Aurora Mint `#62FFC8`**.

## The panel

- **Right Alt** opens and closes it (rebindable in Options > Mods >
  Utility GUI; on touch, put its key on the HUD like any mod key).
- Categories on the left (**All / Visual / HUD / Quality / Admin**), module
  toggle cards in the middle, the Highlighter settings on the right.
- Modules: **Highlighter**, **Distance Labels**, **Box Fill**,
  **FPS Counter**, **Coordinates**, **NPC Counter**. Every toggle works and
  is kept between sessions.
- Highlighter settings: five colour presets plus **R / G / B** sliders,
  **Opacity**, and **Distance** (up to "All loaded"). Drag the sliders, or
  tap a preset. The same switches and a colour cycle are also on the mod's
  Options > Mods settings page.
- The footer always says where the Highlighter stands, including the loaded
  NPC count.

## Singleplayer only

The Highlighter draws **only in your own singleplayer world**: it checks
that this window owns an integrated world that is not opened to LAN and has
no splitscreen guests. On any server — multiplayer, a LAN guest, or your
world opened to LAN — it stays locked off and the panel and HUD say so. It
is an NPC finder for your own world, never a player ESP. The local player
and spectators are never boxed.

Boxes are screen-space outlines projected from each NPC's bounding box
(with an optional distance label), drawn for the **nearest 256** loaded
NPCs; the count note says how many more are loaded but not drawn.

## The 400,000 NPC caveat

A client can only box entities the game has loaded and is tracking near
you. NPCs in unloaded chunks are invisible to it at any distance setting,
so the Highlighter alone cannot find all 400,000. To actually clear a huge
accidental spawn:

1. Back up the world and the NPC plugin's data.
2. Stop whatever spawned them.
3. Take a census from the plugin/server side (counts by world and chunk, a
   sample of UUIDs) — dry-run first, so you know what would be removed.
4. Remove in small batches, clearing the plugin's records too so they do
   not respawn on restart.
5. Then use the Highlighter in game to verify spots are clear.

## Building / installing it in Horizon PE

This is an older-format native (mixin) mod, like `coords_hud` and
`dynamiclights` beside it in `native-mods/`. iOS runs no code the app did
not ship with, so it is compiled into the app:

- In the app: **Options > Mods > Build** makes a build with the mods you
  have turned on (the build service compiles it; see `docs/ios.md`).
- From source: the Shared Worlds + Mods edition is built from this
  repository with the `native-mods/` mods applied
  (`packaging/ios/native_stage.sh` applies the bundles, then the app is
  built as usual). Adding this folder to `native-mods/` puts Utility GUI in
  that edition's source; to offer it through the catalog build it also
  needs a row in `packaging/ios/older-mods.json` once it has been checked
  against a release.

The bundle is pinned in `horizon-mixin.toml` to the commit it was written
against, because it reads the game's entity list and integrated-server
state directly.
