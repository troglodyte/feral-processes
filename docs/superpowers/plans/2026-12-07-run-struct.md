# A `Run` struct on `App`

Builds [ADR 0013](../../adr/0013-a-run-struct-on-app.md). No gameplay or save-format change.

## Goal

State that belongs to one run lives in `Run`, so replacing or leaving a run drops all of it.
`App` keeps `run: Option<Run>`, and no run field is reset by hand.

## Interfaces

`crates/app-core/src/run.rs`:

- `pub struct Run { pub game: Game, … }`.
- `Run::new(game: Game) -> Run` gives every other field its starting value. It is the only place those values are written.

On `App`:

- `pub run: Option<Run>` replaces `pub game: Option<Game>`.
- `pub fn game(&self) -> Option<&Game>` and `pub fn game_mut(&mut self) -> Option<&mut Game>`, for callers that touch nothing else on `App`.
- A caller that also needs another `App` field borrows `self.run` directly; `game_mut()` borrows all of `App`.
- `install_game` builds a fresh `Run`; `leave_run` sets `run` to `None`. Tests and gui fixtures get one `#[doc(hidden)]` setter, `App::set_game_for_test(Option<Game>)`, in place of the roughly 138 `app.game = …` assignments.

## Which fields move

A field moves if a stale value would be wrong in the next run. Check each against its doc comment.

- **Game first:** `game`.
- **Run bookkeeping:** `history_written`, `current_save_path`, `last_autosave_tick`, `watching`, `walk`, `drag_ticks_owed`, `last_on_base_floor`, `info_tab`, `realtime_ticks_carry`, `reveal`, `pending_impacts`.
- **Compile and tactical progress:** `compile_progress`, `compile_ticks_carry`, `tactical_cursor`, `tactical_target`, `pending_tactical`, `pending_tactical_emulate`, `tactical_carry`.
- **Anything holding an `Entity`, a map position or a run's item:** the `pending_*` fields, `hub_last`, `hub_place`, `hub_rail_seen`, `site_return`, the basket and trade fields, the drafts and the per-screen structs. They move as they are; ADR 0014 later groups them by screen inside `Run`.

These stay on `App`: `mode`, `menu_selected`, paths, `profile`, asset dbs, character creation, the sprite forge, dev switches, and preferences (`zoom`, `stack_zoom`, `log_filter`, `world_speed`, `research_graph_view`).

Decide when reached, by reading the code:

- `arena`: `ArenaSession` outlives the fights it stages, so check before moving it.
- `current_save_path`: load and new game may set it before `install_game`; pass it in rather than losing it.
- `paused`, `tactical_auto`, `careful_craft`: preference or run state. Keep today's behaviour.

## Steps

Each ends green and is committed.

1. Add `Run` holding only `game`, plus the accessors and the setter. Convert app-core production code (about 410 lines), then gui (about 80), then tests (about 1,120). Script the test conversion.
2. Move run bookkeeping. Delete the hand resets in `install_game` and `leave_run`.
3. Move compile and tactical progress.
4. Move the `pending_*` and per-screen fields, one screen group per commit.
5. Set ADR 0013 to Accepted with its release, and update the pattern index.

## Tests

- The existing `install_game_clears_*` and `*_drops_the_watch` tests pass unchanged in intent.
- New: loading a second save leaves each moved group at its starting value.
- New: preferences that stay on `App` survive a load.

## Gates

`cargo fmt`; `cargo clippy --workspace --all-targets`; `cargo test --workspace`. One final opus review of the branch.
