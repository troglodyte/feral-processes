# Per-screen state and one screen table

Builds [ADR 0014](../../adr/0014-per-screen-state-and-one-screen-table.md).
No gameplay, schema or save-format change: every phase is a refactor, and existing tests keep their intent.

## Phases

Each phase fits one context, ends green, and lands as its own patch release. Stop and `/clear` between them.
Tick the box here in the phase's last commit.

- [x] 1. The table
- [ ] 2. The door, and the structure pages
- [ ] 3. Program screens
- [ ] 4. Pack, trade and craft
- [ ] 5. Build, dig, towns and dispatch
- [ ] 6. Manifest, fights and reports; close out

Gate per phase: `cargo fmt`; `cargo clippy --workspace --all-targets`; `cargo test --workspace`; one opus review of the phase's diff.
Read the `seams` skill's screens section before phase 1; the hub rule (`handle_hub_nav`, `settle_hub`) must not change.

## Interfaces

New `crates/app-core/src/app/screen.rs`:

- `pub struct Screen { pub banner: bool, pub battle: bool, pub modified_arrows: bool, pub filter_home: bool, pub opens_on: usize, pub popup_parent: Option<Mode>, pub under: Under }`.
- `pub enum Under { Nothing, Map, Battle, MainMenu, ArenaBuilder }`: what draws underneath.
- `pub fn screen(mode: Mode) -> Screen`: one `match` with **no `_` arm**. Group like modes with `|` over a few base rows so it stays short.
- `pub struct Place { mode, state }`, both private, so no other module can write either (phase 2).
- `pub enum ScreenState { Legacy, RigTool(RigToolScreen), … }`, with `fn mode(&self) -> Option<Mode>` (`None` for `Legacy`). A screen family may share one variant, its struct holding the `Mode`.

On `App`, from phase 2:

- `mode() -> Mode` replaces the public field.
- `go(mode)` opens a screen that needs no data, and drops any held state. `debug_assert!`s that the mode has no `ScreenState` variant.
- `enter(state)` opens a screen that does. It is the only way to one.
- `#[doc(hidden)] set_mode_for_test(mode)`, without the assert, for tests and gui fixtures.

### Decisions

- **The painter is gui's.** app-core cannot name one (ADR 0018), so "which painter draws it" is gui's own match with no `_` arm, not a column of `Screen`.
- **State lives on `App`, inside `Place`, not in `Run`.** This departs from the run-struct plan's "inside `Run`": mode and state in two owners could disagree. `install_game` and `leave_run` reset the state, so ADR 0013's guarantee holds. Amend both records in phase 2.
- **A child holds its parent's state by value** when `Esc` must return to it. ADR 0007's stack replaces that later; build no stack here.
- **The direction prompts collapse; the quantity prompts do not.** The four quantity modes differ in parent, arrow keys and filter, so one mode would make the table read state. They share one input struct instead.
- **Only a screen's data moves.** Drafts, preferences and memory that outlive the screen stay in `Run`: `routine_draft`, `design_draft`, `hub_last`, `site_return`, `last_level_up`, `careful_craft`, `info_tab`.

## Phase 1: the table

Files: app-core `lib.rs`, new `app/screen.rs`, `app/input.rs`, `app/list_filter.rs`; gui `render/mod.rs`, `render/tests/`.

1. Declare `Mode` (178 variants) through a small `macro_rules!` that keeps doc comments and generates `Mode::ALL`. Delete the census's `ALL_MODES`.
2. Add `screen()`. Replace with reads of it, deleting each list: `Mode::is_battle`'s match (keep the method and its tactical comment), `needs_status_banner`, the Shift/Ctrl fold list, `is_filter_home`, `opening_row`'s fixed rows (the dynamic ones, `History`, `ExcavateBrush`, `FarmRecipe`, stay in `App::opening_row`; `opens_on` carries only the fixed `1`s), `base_popup_parent`.
3. Make three `match`es exhaustive (done; the `_ if hub_frame.is_some()` guard cannot count toward exhaustiveness, so the overlay's final arm lists every mode no explicit arm draws, in three commented groups, and the outer `Under::Map` arm `debug_assert`s the table agrees): `draw`'s outer match (its `_` becomes the modes whose `under` is the map), `draw_mode_overlay`'s two fallbacks. Its `_ if hub_frame.is_some()` guard stays; the final `_ => {}` becomes a list of the modes that deliberately draw nothing.

Leave `keeps_highlight` and `filter_lives`: they are pairs, and 0007's.

Test first: before deleting each list, a test that `screen()` agrees with it over `Mode::ALL`; delete that test with the list. The refusal census walks `Mode::ALL`.

## Phase 2: the door, and the structure pages

1. Add `Place`, `mode()` and `go()`. Script the conversion: about 350 writes and 450 reads in app-core, 180 writes and 1,640 reads in tests and gui. Commit alone.
2. Add `ScreenState` and `enter()`. Migrate the four screens that already have structs: `rig_tool`, `depot_filter`, `machine_recipe` (with its confirm), `splice_rig`; then `siphon`.

Traps:

- These are hub pages. `open_hub`, `enter_hub_at`, `HubKind::show_tab` and the inventory hub write a bare `Mode`, so a remembered or turned-to page could skip its state. Each such write for a migrated mode must go through that screen's opener; the `go` assert finds the misses.
- `structure_hub.rs` clears these fields when the structure goes, and `refresh_beside` runs every tick. Dropping the state must also leave the mode.
- `show_rig_tool` re-reads in place: that is a write to the held state, not an `enter`.

Tests: `install_game` and `leave_run` drop the state; `go` drops it; `enter` sets the matching mode; each migrated page survives a tab turn away and back, and its structure's removal.

## Phases 3 to 6: migrate by family

One commit per family. For each: struct in the family's own `app/` module, `ScreenState` variant, `enter` at each door, delete the `Run` fields, delete the handler's "missing data" branch and the painter's `Option`, remove its `NEEDS_PENDING_STATE` entries, and have the census `enter` a sample. A family's state carries every earlier pick (naming a fusion holds both programs).

| Phase | Families (the `Run` fields that go) |
| --- | --- |
| 3 | fuse (`pending_fuse_*`, `fuse_name_input`); breed (`pending_breed_*`); rename; routines (`pending_routine_holder`); refactor; develop; extract (`pending_extract_*`, `pending_downed_program_index`); field routine (`pending_field_routine`, `field_cursor`) |
| 4 | pack item and erase; mod and refit copy; gear swap and equip (`pending_swap_*`, `pending_equip_program`); inspect; trade (`pending_trade_*`, `trade_origin`); craft and compiling; work order; transfer basket; caravan |
| 5 | build, remove and trap (`pending_structure`, `pending_build`, `pending_trap`, `pending_remove_structure`, `pending_post_structure`), collapsing the four `*Direction` modes; excavate and plot; settlement and outpost; dispatch and route cargo; world map |
| 6 | manifest, dossier, memories (`pending_manifest`, `manifest_*`, `memories_*`); stat allocation; notification, level-up, perk and ending pages; battle pickers (`pending_battle_action`, `pending_special_ability`, `pending_party_attack`); tactical aim and emulate |

Traps:

- **Phase 3:** `handle_key`'s tail clears `pending_downed_program_index` on leaving `DownedPrograms`, and `hub.rs` reads it. `go` now does the clearing.
- **Phase 4:** the same tail keeps `caravan_amounts` while a gear look is open over the caravan. Make the look hold the basket; delete the check.
- **Phase 4:** `Compiling` is paced by `advance_compile` on `dt`. Keep that, and `after_tick`.
- **Phase 5:** `pending_settlement` is read by the sites hub pages as well as the town popups; migrate both in one commit.
- **Phase 6:** `pending_manifest` has the most uses (about 80) and several return paths. Do it last.
- **Phase 6:** `run.watching = run.pending_manifest.take()` starts the camera; `watching` stays in `Run`.
- **Phase 6:** battle pickers clear their state at many exits; check each against `is_battle`, which gates the reveal.

### Close out (phase 6)

- Delete `ScreenState::Legacy`, renaming it `Plain` for screens that need no data.
- `NEEDS_PENDING_STATE` goes. Screens that need a world rather than a pick (site pages, settlement market, stack market, workbench pages) are drawn by a fixture; any that cannot be stay in a list named `NEEDS_A_PLACE` with its reason. Say so in the ADR.
- ADR 0014 to Accepted with its release; update the pattern index, ADR 0024's `lib.rs` note, and the seams if a rule's named symbol moved (graph, skill, rules file).
