---
paths:
  - "crates/gui/**"
  - "assets/sprites/**"
---

# The drawing seam

**The drawing seam:** `crates/gui/src/paint.rs` is the only file that names a
graphics library. The ~3,000 lines in `crates/gui/src/render/` draw through
`Painter` — sixteen operations, plus local `Color`/`Rect`/`TextDims`/`TextRun`
— and know nothing about the backend. That is what made the macroquad→Bevy swap
touch five files and no drawing code. Don't reintroduce direct backend calls
in `render/`. **The panes take their origin from the caller** — a `Rect`,
not a width and a height — because the status bar claims a row off the top
of the window. That is affordable only because each view states the origin
once: `stack::slice` for the whole corridor projection, `tile_origin_px` for
the surface map, `inset_rect` for the frame inset. A literal `0.0` in either
file draws under the strip and no test sees it. The fourteenth is `clipped`,
the only one about *not* drawing: the Stack corridor's lateral columns
overhang their pane by construction, and hand-clipping a trapezoid changes
the perspective it was drawn with. **The fifteenth is `sprite`**, the only
one that names a texture: a one-cell sprite **substitutes** for an entity's
glyph and never draws beside it, and a name the table has nothing under
returns `false` so the caller draws that glyph instead. `sprite` takes a
`phase_key` and picks a cell of a two-frame sheet from the painter's
animation clock, which is `None` (first cell) when effects are off. Three
things hold it up. `assets/sprites/` is optional by construction — a missing directory, file
or name all end at the glyph, so never gate the draw or the loader on it
being non-empty. `color` is a **multiplying tint**, so art is authored
near-white and inherits `difficulty_color`, `biome_tint` and the damage
dimming for free. And `sprite` takes a **top-left** and fills its square
while `map` takes a *baseline* centred on measured ink — reading the two as
one convention is a half-cell offset that reads as a camera fault. **The trap
is overdraw**: painting the sprite over a glyph that is still there looks
perfect against opaque art and breaks the moment one has any transparency, so
the test asserts the mesh *and* the absent `@`. Sprites are 16x16 because
`map_cell`'s ladder is integer multiples of unscii's cell, and
`ImageSampler::nearest()` at load is what makes that worth anything —
bevy_egui binds the image's own sampler and Bevy's default is linear.
**The player's drawn icon is the one sprite drawn untinted, and the
player tile's fallback is three-step**: the runtime-only `"@drawn"` key,
then `player.png` under `"player"`, then the `@` glyph — on the map and
the battle map's body alike, gated by the one `render::wears_drawing`. It is the
exception to "art is authored near-white" because it is the one tile
that inherits none of the hues that rule protects — no species colour,
no `biome_tint`, no damage dimming — so putting the hue back reads as a
bug fix and is not one. **The avatar is a sprite drawn at the sprite's size on the sprite
palette, animated like one**, and the save string is `v3`, with `v1` and `v2`
folded forward.

**The sixteenth is `target`, and it is the pointer's half of the seam**
(ADR 0046). A screen registers each place the mouse can act as a local `Rect`
plus an app-core `PointerHit` **while it draws**, because the draw that
places a thing is the only code that knows its rect: never recompute a
layout to hit-test it, and never stash one for the next frame. The list a
painter records into is lent by the reader (`recording_into`; a clone of the
handle rides through `clipped`), so there is no global or static state, and
`target` names no graphics type. `crates/gui/src/pointer.rs` is the one
reader: it resolves hover and presses against the **previous** frame's list
(the last target drawn wins, so a row over a region's background is the row),
owns "armed", the wheel remainder and the click (a press and release on one
target with no drag between, which is when a hub acts), drops targets drawn
for a screen the app has since left, and hands `App::handle_pointer_event`
one `PointerEvent`; while a gesture that began on a target is live the older
per-screen path (the world map's) stands down (`Reader::owns_gesture`). **The map registers a `MapTile` per tile it draws**
(`MapLayout::register_tiles`, called by `draw_surface_map` and
`draw_tactical_map`, which return the `MapLayout` for what is drawn over the
map that frame): a click on any tile that ends a press on any tile within
`CLICK_DRAG_TOLERANCE_PX` is a click on the tile it ended on, because the camera
eases between press and release, and Alt+click on a tile stays a primary click
(Alt is the room overlay there; elsewhere it is the middle button). **`pointer.rs` is the one exception to "only `paint.rs`
names a graphics library"**: it names `egui` to read pointer input and
nothing else — it draws nothing and `render/` still never names egui. It
has no `match app.mode()` and names no hub; what a hit means is app-core's, and
it is always a key the keyboard already presses. Hover is drawn from
`App::hovered` (`palette::HOVER_BG`, the cursor's fill at 40% alpha), and a
frame drawn behind a popup child registers no targets.

**The battle portrait** (`render/battle.rs::draw_battle_portrait`) is the
one sprite drawn as a picture pane rather than in a glyph's place; its glyph
is only the `false`-return fallback (trap: `seams` skill, `hud.md`).

**Battle-map ground tiles** (`render/tactical/ground.rs::draw_ground`) are the
second sprite with no glyph to replace: the flat `cell_color` fill is drawn
first on purpose, as the no-art look and the backdrop under transparent
pixels, and the art goes over it — not overdraw. Their tint is
`palette::ground_cast`, deliberately not `terrain::biome_tint`'s saturated
surface colour, because hue on the board belongs to the washes.
