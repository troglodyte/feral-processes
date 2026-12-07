# 0014 Per-screen state and one exhaustive screen table

- Status: Accepted (next release)
- Decided by: Claude, delegated by the user
- Date: 2026-10-21 (agreed 2026-12-07)
- Pattern: State; table-driven dispatch

## Context

`Mode` (`crates/app-core/src/lib.rs`) is a plain id with 178 variants, and the data a screen needs — `pending_craft`, `fuse_name_input`, `pending_plot` and their kin — sits on `App` beside it.
So a screen can be open without its data.
Handlers recover with "missing data, go back to the map", and the gui census in `render::tests` keeps `NEEDS_PENDING_STATE`, a hand list of 42 screens it cannot draw from a fresh `App`.

What a mode is, is spread over several lists: the census's `ALL_MODES`, `Mode::is_battle`, the Shift/Ctrl fold list, `needs_status_banner`, `hub_of`, and `render::draw_mode_overlay`'s match with its `_ => {}` arm.
A missed entry in some of these is silent.

Hubs already solved this for their own screens.
Since 2026-10-20 a hub is a `HubKind` impl in its own module, `App::handle_hub_nav` is the one nav rule, and gui names no hub.
`RigToolScreen` and `DepotFilterScreen` already keep their state in a per-screen struct.

Between 2026-10-21 and 2026-12-07 `Mode` grew from about 158 variants to 178 and `NEEDS_PENDING_STATE` from 29 to 42, so the cost rises with every feature.

Split out of [0006](0006-per-screen-state-and-a-per-run-struct.md), part (b).

## Decision

Each screen's state is a struct in its `app/<mode>.rs` module, held in one enum beside `Mode`; `Mode` stays a plain `Copy` id because `hub_of` and the `HubKind` tables key on it.
What a screen is lives in one exhaustive `fn screen(mode) -> Screen` table: what draws underneath, whether a refusal goes to the banner, whether it is a battle mode, which painter draws it.
It is the `HubKind` idea applied to screens, and a hub page is a screen whose row names its hub.
`Mode::ALL` is generated rather than hand-listed.

### Amendment (2026-12-07): where the state lives, and the one door

State is held on `App` in `Place { mode, state }`, not in `Run` ([0013](0013-a-run-struct-on-app.md) is amended to match), because mode and data in two owners could disagree. Both fields are private to `app/screen.rs`, so two methods are the only writers: `App::go(mode)` opens a screen that needs no data and drops whatever the last one held, and `App::enter(state)` opens one that does. `set_mode_for_test` (hidden) is for tests and gui fixtures only; `App::mode()` replaces the public field.
`Screen` gains `holds_state`: `go` refuses a mode whose row sets it and `enter` refuses one whose row does not (both `debug_assert!`), so a screen migrated into `ScreenState` cannot be opened bare by a stray `go`, and a census test pins the flag against the variants. In a release build `go` to such a mode lands on the map (the main menu with no run) rather than stranding the player on a screen with no data, and `set_mode_for_test` refuses one outright. A page that is also a hub page, or that reads the world when no pick was made (`Mode::Breed`, `Mode::DownedPrograms`), sets `may_hold_state` instead: `go` opens it bare and `enter` may hand it a pick.
A handler reads its state through `Place` (`self.place.rig_tool()`, `rig_tool_mut()`), not an `&mut self` method, so a borrow of it and one of `self.run` are disjoint fields. A family whose screens share one state derives its `Mode` from that state (`MachineRecipeScreen::mode`) and calls `Place::resync` after an in-place write that moves it between them.
Phase 2 migrated the structure pages: the tool holder, depot filter, recipe menu with its confirm, Splice Rig and Siphon. The inventory hub's `show_tab` and `open_hub` open a structure page through its opener, never a bare mode.

## Alternatives considered

- A `ScreenKind` trait object per mode, as `HubKind` is per hub. A hub has behaviour (turning pages, leaving); most screens differ only in data, so a table row is enough.
- Fold state into `Mode` variants (`Mode::Craft(CraftState)`). Loses `Copy`, which the hub tables and every `self.mode == Mode::X` comparison rely on.

## Consequences

A screen cannot be entered without its data, so the recovery handlers and `NEEDS_PENDING_STATE` go. What was left of the census list is two named lists: `NEEDS_A_PLACE`, screens that need a world (a held hub member or site, a Workbench frame, a fight, an armed compile) rather than a pick a sample can name, and `DRAWS_NO_REFUSAL`, screens that draw none (the box tools, the stack market, a real manifest sheet).
Adding a screen is one module and one table row, and a missed row is a compile error.
The `*Direction` modes and the four `*Quantity` modes can each collapse to one screen with a return target; phase 5 collapsed the four direction prompts into `Mode::Direction` (state says what the aim is for).
Screens migrated one family at a time behind a `Legacy` arm, now `Plain`, the state of a screen that needs no data.
[0007](0007-navigation-is-a-stack.md) builds on this.

## Evidence

- `crates/app-core/src/app/hub.rs` — `HubKind`, `hub_of`, `App::handle_hub_nav`.
- `crates/app-core/src/app/rig_tool.rs`, `app/depot_filter.rs` — the per-screen precedent.
- `crates/gui/src/render/mod.rs` — `draw_mode_overlay`; `ALL_MODES`, `NEEDS_A_PLACE`, `DRAWS_NO_REFUSAL` in `render/tests/refusals.rs`.
- `.claude/rules/seams-screens.md` — the hub rule.
