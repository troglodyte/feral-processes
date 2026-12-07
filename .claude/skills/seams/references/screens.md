# Saves, logs and screens

- **The save is field-named RON, and that is what retired save migrations.**
  An additive change behind `#[serde(default)]` costs **no version bump**. A
  field *removed*, or one whose meaning changes under a name it keeps, still
  does. The version is the file's **first line**, so an unreadable file is
  refused *by version*. **A positional tuple is the one shape this does not
  save you from** — prefer a named struct, or the next property costs a legacy
  field.
- **A run that ends is written into its save, and `Game::load` is what
  refuses it.** `resources::GameOver` is a resource and was persisted
  nowhere, so a Permadeath flatline left the slot holding the last autosave
  — at most `AUTOSAVE_INTERVAL_TICKS` (50) behind the death and with no
  record of it — and reloading gave back a clean run. `SaveData::game_over`
  is the *reason*, not a flag: `history_summary` already proves that string
  is the sentence, and the load list spends it as `FLATLINED`. Additive
  behind `#[serde(default)]`, so no bump. Four placements are load-bearing.
  `Game::save` writes it **unconditionally** — `None` for a live run, so an
  autosave is as truthful as the seal and there is no branch to forget.
  **Nothing branches on `DifficultyMode`**: `death_handling_system`'s
  Permadeath arm is the only writer of a reason, so the check is spent, and
  a Forgiving reboot leaves its save loadable with no rule of its own. The
  refusal is in **`Game::load`, never `load_from_file`** — `list_saves`
  reads a dead save to label it and `savetool dump` must open one, so the
  refusal is the game's and not the format's, and a developer can still
  clear the field and pack a run back to life. And the **seal is
  app-core's**, since `current_save_path` is the `App`'s: it rides
  `check_game_over`'s `history_written` latch (same event, recorded once)
  and sits **below** its `in_arena()` return, or a lost arena fight against
  a Permadeath save would end the run that was never fought. A failed write
  is surfaced in `flush_profile_writes`' wording — it is the one failure
  that hands the run back. **Quitting is deliberately not closed**:
  `Mode::QuitRunConfirm` still offers "quit without saving", so a rewind of
  up to 50 ticks survives; save-on-exit and delete-on-load were weighed and
  left.
- **A log line carries two independent axes, `MessageKind` and
  `MessageSource`.** Kind has three consumers that each mean something
  different by it, which is why "this came from the base" is a second field.
  Power reserves are field on purpose. The tagging table lives in
  `MessageSource`'s doc comment.
- **A swing's outcome is a third axis on `LogLine`, `resources::SwingOutcome`,
  and it is keyed to the *raw* line the reveal releases, never to a condensed
  row.** `App::advance_reveal` fires a per-swing sound cue off
  `Game::battle_log()[revealed].outcome` as `revealed` advances — the same
  raw index `battle_rows` truncates by and `condense` folds only *after*, so
  a wipe that condenses three kills into one display row still fires three
  cues — **on the group model's screens only**; a battle map is heard off
  `SwingCueQueue` (see `references/combat-tactical-actions.md`). Six call
  sites set it, all through the one door, `Game::log_swing`.
  **Three cues, not four**: `SwingOutcome::Fumble` plays the same clip as
  `Miss` (`app::input::swing_sound`), since the log line already carries the
  severity a fourth sound would only duplicate. A key pressed mid-reveal is
  heard as **one** cue for the loudest band it dumped (`App::skip_reveal`,
  ranking through `cue_rank`) — not one per blow, which is six clips in a
  frame, and not silence, which is what shipped first and made the feature
  inaudible: the player presses the action key again well inside the ~0.5s
  the first cue waits for its own line, so a fight fought at speed made no
  sound at all. **The cue rides the gesture, not the release** —
  `finish_reveal` stays silent because `finish_arena_fight` and the test
  fixtures call it as a transition.
- **A refusal is one sentence on two surfaces, and `App::refuse` is the one
  door** — `App::status_line` for the popup the player typed into, and
  `Game::note_refusal` for the log they scroll back through. It is drawn
  **inside the popup**, under the title: `draw_popup` takes it as an
  argument, which is what makes 83 call sites decide rather than default,
  and `draw` is the one place that knows which surface is on top — where an
  arm draws two things the underlying one takes `None`. It is **counted by
  `popup_layout` and is not a `Row`**, so the panel grows a line rather than
  covering one and the `Row::Item` span a keypress indexes never moves.
  `Screen::banner` (one column of `screen`'s exhaustive table) names the
  screens that draw **no popup** — `Battle`, `BattleResult`, `FrameMap`,
  `FieldRoutineCell` and the rest of that column. **`note_refusal` is
  silent while a battle is open**: `since_round` slices by position and the
  reveal counts raw lines, so a refusal pushed from a battle submenu draws as
  narration and eats a keypress — which is why `Battle` keeps the strip.
  **Not every `status_line` write is a refusal**; a confirmation and an IO
  failure assign the field directly, or the history fills with the game
  saying yes. `App::report` is the verdict form 28 sites collapse into and
  takes a finished `Result`, so the `&mut self.game` borrow ends before
  `refuse` wants the whole of `self`. The census
  (`every_screen_draws_a_refusal_exactly_once`) drives all 86 `Mode`s
  through `draw` and counts what was painted.
- **`MessageSource` has two readers, and the battle pane's is not the
  filter.** `battle_rows` drops base news unconditionally, because
  `since_round` slices by *position*. The filter is app-core's and **not**
  `Game::battle_log`'s, since everything pacing the reveal counts *raw* lines;
  `battle_rows` truncates *before* it filters, the mirror image of `pane_rows`.
- **The reveal is gated on `Mode::is_battle`, and that gate keeps it off the
  map.** `MessageLog::round_start` is deliberately never closed. Ungated it
  paced the map's log forever and **swallowed one keypress per line the base
  logged**.
- **The map log pane is filtered; the history screen (`L`) is not.**
  `pane_rows`' stage order is load-bearing: unrevealed tail, then filter, then
  fold, then capacity.
- **All three log surfaces fold repeats, and `resources::condense` is the one
  fold.** It sits in `pane_rows` and `battle_rows` — on the rows about to be
  drawn, *after* the truncation — because `revealed`, `hidden_log_lines` and
  `battle_view_at` all count **raw** lines. A wipe still takes one beat per
  kill; the count ticks up. Adjacent-runs-only would fold nothing, since
  `finish_member` logs the pack's next program between kills.
- **The map log pane wraps, and the cut comes off the *oldest* end.**
  `Painter` clips nothing horizontally — `draw_row`'s rule from the other side
  of the screen — so an unwrapped entry drew clean across the info column
  beside it (x=2193.3 against an 846.9 pane edge at 1280x720). The wrap is
  `text::wrap` called, not copied, and `message_columns` divides the pane's
  remaining advance by a **measured** `"M"`, since the UI face is DejaVu Sans
  Mono and `Metrics` carries no advance. **The trap is the direction of the
  cut**: `pane_rows` hands rows over **oldest first**, and `draw_playing_base`
  counts the capacity it asks for in *entries*, so once an entry is several
  rows the old `break` at the floor dropped the **newest** news — the half the
  player is reading. Rows are built, counted by `rows_fitting`, then `drain`ed
  from the front; an entry taller than the pane keeps its own tail, which is
  what a terminal does. The tag rides the **first row of its entry alone**, or
  one line reads as five lines of traffic. `draw_message_line` split into
  `message_text` + `draw_message_text` rather than gaining a parameter, so
  `battle.rs` keeps one call and the styling logic has no second copy —
  `battle.rs` is still unwrapped on purpose, its box measures itself and
  widens.
- **`retain_outcomes_since_battle` keeps only `Outcome`, `Loot`, `LevelUp`,
  `Raid` and `Complete`.** A plain `log()` is `Info` and is pruned.
- **The map's status column cannot grow, and `draw_row` clips vertically
  only.** It holds 38.5 monospace cells; the widest shipped buff row already
  spends all but 3.8 of them, so a companion's `(holder)` tag drew 360px off
  the panel in silence. `TagStyle` on `buff_entries` is the fix — `Inline`
  for the battle box, which measures itself through `buff_panel_width` and
  widens, `OwnLine` for the column, which cannot. `cap_entries` takes
  `Vec<Vec<Row>>` because an entry may be two rows: a flat cap strands a
  holder line's name and miscounts "+N more" as lines rather than routines.
  A width test that skips non-`Item` rows measures nothing here.

- **A read-only screen's row count is owned by app-core and drawn by gui, so
  any per-row transform must live in the engine.** Both sides call
  `Game::message_history`; folding in the renderer opens the screen on a row
  that isn't drawn.
- **A group menu's rows are hidden dynamically**, so `command_rows`
  (the party pages; the base's structure verbs are `W`/`U`/`X` on a BESIDE
  YOU entry's Info tab) must be the *only* source of them; the base launcher
  tables are gone and their verbs are tabs of `b`'s pages or keys on a tab. A row survives two
  clauses, and `surface_only` is a flag in that table rather than a check
  inside each predicate, because what it must stay in step with is
  `require_field`'s caller list.
- **Every hub — `b`, `i` and the game menu (`c` opens `i` on the first structure beside; `w` is a shortcut that opens `b` on the site beside the party, else the first town, else Overview) — walks one nav rule,
  `App::handle_hub_nav`, and `App::screen_claims` is the one place a page
  takes an arrow, `Esc` or a brace back from it.** The rule (ADR 0045):
  arrows move the cursor, so `Right` in a page is the page's own and `Left`
  from its leftmost position returns to the rail; `Tab`/`Shift+Tab` switch
  the page's `HubTab`s (a named `{ name, mode }`, drawn as the title row's
  strip, dots only when `tab_strip_fits` says no), wrapping, in the half the
  cursor is in, and are the hub's even on a one-tab page so a `Tab` never
  falls through to a second meaning; `{ }` jump to the first page of the
  next/previous `section` and do nothing on a rail with fewer than two. The
  trap is the old overloading: `←/→` once switched tabs *and* moved a cursor,
  so the Duties table changed meaning partway across it. **`ShiftTab` exists
  only for this rule**: `App::handle_key` folds it to `Tab` after the hub has
  had it, so the canvas editor, help links and the map's manifest keep a
  Shift-held Tab. **A manifest shown as a hub tab** gives `Tab` to the hub and
  its faces to `→/←` (`step_manifest_face`); off every hub (the map's sheet)
  it keeps `Tab`, because the hub rule is not running. The structure hub is
  gone: its pages are the tabs of `i`'s BESIDE YOU entries
  (`HubPageKey::Structure`, one per `Game::adjacent_structures`), so `Tab`
  walks one structure's pages and `[ ]` walks the structures. `i`'s rail is
  YOU, PARTY (`HubPageKey::Member`), PROGRAMS and BESIDE YOU, built live;
  `HubKind::show_tab` opens a tab's per-structure or per-member state,
  `entry_tab` carries the tab on show to an entry that has it, and
  `settle_hub` never adopts a `Structure` page by guess (their screens are
  also opened from the map for whatever was aimed at) and opens a vanished
  entry's successor through `show_tab`. A page that wants an arrow adds
  an arm to `screen_claims`, never a guard inside the nav match or a second
  nav function. **What a hub *is* is its `HubKind` (`app/hub.rs`), one impl
  in that hub's module**, and neither the nav nor gui names a hub: a fixed
  hub writes `title` and `table` and takes the defaults, and `i`'s hub
  overrides `pages`, `show_tab` (a tab is re-opened for its structure or
  member), `leave`, `key`, `extra_keys` and `heading`. A new hub is a `Hub` variant, its arm in
  `Hub::kind`, and the impl — a `match hub` anywhere else is the trap
  coming back, and gui choosing a draw path by hub rather than by mode is
  the same trap (`render/mod.rs`'s `page_rows` is by mode).
- **The research tree draws inside the hub content rect and claims no key while the rail has focus.** `Left` at the tree's left-most column and `Esc` return to the rail (`screen_claims`, like any page; `G` is the list switch); a click on a node selects it and a second click on the selected node works it (a click is Enter on the highlighted row, so it is select-then-Enter). The tree used to take the whole frame and swallow the rail's arrows.
- **Hub pages draw no key footer; the key bar carries their keys.** `draw_rows_in` strips `Row::Keys` and the blank spacer above it for a hub page, while a popup still draws it. The trap: a popup row builder reused as a hub page brings its footer with it, so a new footer must be a `Row::Keys` row (never a hand-built text row, which the strip cannot see) and its keys must also go on `screen_keys`, or the hint is lost from the hub page.
- **A pointer target is registered by the draw that places it
  (`Painter::target`), `gui/src/pointer.rs` is the only reader of egui pointer
  input, and every `PointerHit` ends in a key the keyboard already presses
  (`App::handle_pointer_event`).** The traps: (1) **recomputing or stashing a
  layout** to hit-test it (the sprite editor's old hit rects, the map's old
  `Fx` layout stash) is the pattern this retired — the rect is known only
  where it is drawn, and a stash is a frame old by construction; the map's
  `MapLayout` is a draw-time value the map draw returns, and each tile is a
  `MapTile` target, whose click is resolved at the release (the camera eases
  between press and release) and whose Alt+click stays primary; (2) a hit
  that does *new* work instead of a key (a bespoke setter for "select row")
  drifts from the keyboard — `Row(i)` is the arrows walked to `i` and a
  second click or a double-click is `Enter`, once (`second || double`, never
  both), and `Page`/`Tab` call the same `turn_hub_to`/`show_hub_tab` the
  keys do; (3) **`Row::Item` ordinal must equal the handler's selection
  index**, so only an entry's own head is an `Item`: a heading, spacer or
  wrapped tail is a `Row::Detail` (`popup::as_detail`; `page_rows` keeps
  Details above the first entry in the scrolling body), and the wielded
  weapon line stays an `Item` because the cursor has a slot there.
  `item_ordinals.rs` drives the **real** `render::draw` into a recording
  painter for every `b`, `i` and game-menu tab, with the cursor on the first
  and the last row, and compares the registered ordinals to the cursor's wrap
  length; a tab that skips `draw_rows_in` or hands it no targets fails it;
  (4) the frame drawn
  behind a popup child (`keybar_mode == None`) registers nothing, or a click
  would land under the popup, and `hub_at` is `None` there so app-core
  ignores a stale hub hit anyway; (5) `pointer.rs` reading **before** the
  draw swaps last frame's list in, so hover runs one frame behind, a button
  already held when a screen opens is unarmed until a frame with none held,
  and the list is dropped when `Reader::drawn`'s screen stamp (mode and held
  page) is no longer the app's; **a hub acts on the click (release over the
  press's target, no drag), never the press**, and while that gesture is live
  `Reader::owns_gesture` keeps the world-map path from
  reading the same press or release again (a keycap that closes a hub must
  not also travel; egui's double-click flag spans screens, so the picker
  takes it only if `double_click_on_one_screen`); there is no double-click
  flag in `PointerEvent`, since a click on the row already under the cursor
  is `Enter`; (6) `App::handle_pointer(hit, button, phase)` is the sprite editor's
  stroke door, driven from `handle_pointer_event`; (7)
  keycap labels *are* the keys (`keys_of`): `↑/↓` is two targets, `1–9` is
  none, so a hint spelled differently from its handler is also unclickable.
- **A Broker's board is derived, never stored** — seeded off
  `(world seed, zone, epoch)`. No save field, no `GameRng` draw, no
  save-scumming, and it rotates on its own. Readable from **anywhere**,
  underground included: it makes no claim about where the party is standing.
- **Reading a Broker's board and signing it are two questions, and
  `Game::broker_reach` is the one call that answers both.** `NoBroker` /
  `OffBase` / `AtBroker`; `board_defs` refuses on `NoBroker` alone, the two
  verbs require `AtBroker`, and the command page's row test and the screen's
  header read the same value. Three states rather than two booleans for
  `NoPost::BoxedIn`'s reason, and `ContractRefusal::NotAtBroker` is distinct
  from `NotOffered` because the two leave the player different errands.
  `AtBroker` measures the **base** — `field_pos` then `BaseGrid::is_floor` —
  never the distance to the Broker. `CONTRACT_BOARD_RANGE_TILES` was deleted
  rather than widened: a constant would freeze the desk at the radius a base
  *starts* at. Two traps: the row test must call `broker_reach` and not
  `contract_board` (which rolls every template and walks the habitat ring
  before it can answer), and a fixture standing a Broker up must stand a
  **Home** up with it.
- **A `starter` contract jumps the board queue, and only in sector 1.**
  `board_defs` fills its three slots from unfinished starters first — three
  uniform draws out of fourteen made a new run's first job a coin flip, and
  `min_zone: 0` says a contract *may* be offered, not that it is offered
  first. The gate is `ZoneLevel <= 1`, so a mid-run board is untouched, and
  the second tier draws exactly as the old single loop did. Templates have no
  such field.
- **You *run* (or *invoke*) a routine; the noun is an *invocation*.** "Cast"
  and "spell" are the fantasy words this setting does not use, and unlike
  Raid the rename went all the way through the identifiers —
  `Game::run_field_routine`, `Mode::FieldRoutine*`, `FieldRoutineTarget`,
  `FieldBuffKind::scales_with_invoker`. **The two collisions are what pick
  the words**: "run" as a noun is a playthrough, and "runner" is a hauling
  body, so neither may carry the ability sense. `assets/` is gated by
  `no_player_facing_text_says_cast_or_spell`, which matches **tokens** — a
  substring rule fails `broadcast_storm` and "spelled out" while proving
  nothing. Player-facing strings built in Rust are held by review.
- **"Raid" is the code's word and "GC Entropy Sweep" is the player's.** The
  `.ron` fields are mod schema and deliberately kept their names. New
  player-facing text follows the player's word; note the noun-phrase trap.
- **A fight's vocabulary is security, not swordplay.** The nouns were already
  right — Integrity, routine, ICE, decompile, jack out, *intrusion* for a
  fight — and every verb around them was melee. An attempt **lands**, lands
  **unchecked**, fumbles, or is **refused**; Bleed is a **leak**, Stun a
  **stall**, Exposed **unpatched**; a defender **hardens**. Raid's depth, not
  Cast's: player-facing text only, so `apply_damage`, `DamageRange` and the
  `.ron` `kind: Bleed`/`kind: Stun` keep their names. **Three traps.** The
  unit is `for {dmg} Integrity` and never a bare number —
  `tests/wielded.rs::damage_in` splits on `" for "` and parses the next
  token, so a sentence-final number arrives as `"7."`. The stun word is the
  game's own from `Pipeline Stall` **because `STATUS_W` is 13**:
  `Deadlocked (12)` is 15 where `Stalled (12)` is 12, so the word was picked
  against the layout. And `no_player_facing_text_uses_melee_vocabulary` needs
  **two lists** — `bleed` is correct engineering prose in an item
  (`static_mesh` bleeds off a charge) and only wrong in an ability, which is
  why `player_facing_census` tags each complaint with its surface. `damage`
  and `swing` are deliberately unbanned: the first is the spec form an
  ability description uses, the second is mining's word for hitting rock.
- **`world.get::<Stats>(e).is_none()` is the idiom for "this entity is
  gone"** — don't reach for `World::get_entity`.
- **There is one place a runtime path is decided,
  `crates/launcher/src/paths.rs`**, and `main` reads nothing else: the loose
  asset tree, the player-data directory, and whether this build has a repo
  behind it. Installed-ness is **sniffed** (an `assets/` beside
  `current_exe()`, then a macOS bundle's `../Resources/assets`) rather than
  flagged, because a forgotten flag ships a zip that works only on the build
  machine. Player data goes to the **OS data directory in every layout**, a
  repo build included, so a dev build can reproduce a player's report. `dev`
  is `Some` **iff** the repo layout was chosen. **The trap is a second site
  resolving against `CARGO_MANIFEST_DIR`**: it works on the build machine,
  works nowhere else, and nothing fails to compile. **Bevy's `AssetPlugin` is
  exactly that second site** and had to be fed rather than left alone —
  `gui::asset_plugin` hands it the resolved path off the `App` already
  carrying it, never a parameter of its own. An absolute `file_path` survives
  bevy's `get_base_path().join()`, which is what makes it override the guess.
  The four dev bins keep `repo_root()` on purpose, so "one place" is about
  the *game's* paths. `resolve()` is **infallible** — a fallible lookup would
  ripple through `DevTemplates`' `fn` pointer and force an app-core change.
  `FERAL_ASSETS_DIR` is the one override and a second per-path override is
  refused; empty reads as unset. `migrate_from_repo` is a **move, not a
  copy**, and does nothing when the data directory already holds a `.bin`.
- **A path that spends ticks owes `after_tick()`**, and there are three:
  `handle_key`'s tail, `update_realtime` and `App::advance_compile`. That
  function is the one place `sync_info_tab_to_locale`,
  `flush_battle_telemetry`, `flush_profile_writes`, `maybe_autosave` and
  `show_next_notification` happen, so a fourth site that forgets it compiles
  clean and simply *suspends* all five — `advance_compile` did, and at
  `AUTOSAVE_INTERVAL_TICKS = 50` a twelve-shell batch was 3,600 ticks and
  seventy-two autosaves that never fired. It self-heals on the next idle
  tick, which is why nothing caught it. **Once per call, never once per
  tick**: `maybe_autosave` is keyed to the game clock, so inside the loop the
  same batch writes seventy-two saves in one frame instead. The visible
  consequence is that a queued notification takes the screen the instant a
  batch ends — the timing rule working, since `show_next_notification`
  returns unless `mode == Mode::Playing`. And **`finish_compile` calls
  `after_world_action` rather than restating its checks**: written as a copy
  it had already dropped the `SoundEvent::Defeat` line, so a run that ended
  on a compile tick reached the game-over screen in silence.
- **A screen that spends the engine's ticks paces them against `dt`, never
  one per rendered frame.** One-tick-per-frame compiles fine and reads right
  at 60fps, and it ties the cost the engine *charges* to the frame rate the
  machine happens to render at — `hand_craft_ticks` pricing hand-compiling
  as a real cost means nothing if a faster GPU makes the batch cheaper.
  `world_speed.ticks_per_second()` is the rate and `compile_ticks_carry` is
  `BattleReveal::accumulated`'s carry, so a frame worth less than one tick is
  not rounded away. The *ticks spent must still be exactly* `hand_craft_ticks`
  — the pace is presentation, the cost is not.
- **And that rate is the world's own at the player's selected speed —
  `world_speed.ticks_per_second()`, called and never restated.** A rate
  pinned to `Normal` ignored a player who had fast-forwarded with `,`;
  `a_compile_fills_at_the_selected_world_speed` gates that half. The ticks a compile spends are ordinary world ticks —
  needs decay, base production, raid pressure and wild spawns all ride them
  — so any rate but the idle one makes the world sprint for as long as the
  bar is up. **The trap is that nothing in the suite can see it**: every
  gate here measures *how many* ticks a batch spends, which is the same
  number at any pace, so the 60/sec this shipped with aged a base by minutes
  per batch against a fully green suite and was found only in play.
  `a_compile_advances_the_world_at_the_idle_tick_rate` is the gate that
  exists now — one real second of bar against one real second of standing
  still. The second half of the pair is `tuning::HAND_CRAFT_TICK_MULT`: the
  wall-clock wait is the tick price divided by the rate, so slowing one
  without cutting the other turns a five-second stare into two and a half
  minutes. Read the two together or a retune of either ships a wait nobody
  measured.
- **Engine test fixtures live in `crates/engine/src/tests/support/`.** Look
  there before writing a new one.

- **A contract is delivered where it was signed, and
  `ActiveContract::issuer` is the whole of it.** `None` is the run's own
  Broker; `Some(key)` the town that posted the job. One value answers whose
  board it came off, where it may be handed over, whose standing its
  completion moves and which held rows a town's screen lists. The rule is
  one clause inside `deliver_to_contract`'s existing find (`held.issuer ==
  at`) and deliberately **not** a new `ContractRefusal` variant — a town's
  job is simply not one of the Broker's held deliveries, which is what
  `NotOffered` already means. **The trap is that the two reaches are
  mutually exclusive by construction**: `settlement_reach` is false in base
  space and `broker_reach` answers `AtBroker` only there, so a test standing
  in one place proves nothing about the refusal being the *issuer*'s rather
  than the reach's. `a_job_is_delivered_where_it_was_signed` stands at both
  counters in turn. Additive behind `#[serde(default)]`, so no version bump
  — a pre-Phase-5 save loads its held contracts as the Broker's, which is
  what they were.
- **A `Deed` is the extension point for a new job kind; an `Objective`
  variant is for a parameterised one.** An `Objective` variant costs six to
  eight touch points — `target`, `already_met`, `objective_line`,
  `objective_hint`, a `contract_system` branch, a `Specialty::of_objective`
  arm, usually a field on `ObjectiveState` *and* a query on the bevy system,
  and a parallel `TemplateObjective` arm if it should roll. A `Deed` behind
  the existing `Perform` costs five, all local. `Deed`'s own doc made this
  call for the first six; the seven added after them followed it, against
  exactly one new `Objective` variant — `Standing { band }`, which earned it
  because a band is a *degree* and a deed carries no parameters by design.
  **Two traps in `Perform`'s `count`.** `contract_system` credits
  `Deed::already_true` — the standing-condition half, which only
  `PostedStaff` answers — *every tick the state holds*: harmless while the
  target was 1 and the `min` capped it, and a three-deed job that fills
  itself in three ticks otherwise, so the standing half is gated on
  `count == 1` in both readers. And `asks_for_none` reads the **authored
  count**, never `target()` — `Hold` is state-shaped, so its target is 1
  whatever its count and `Hold(count: 0)` asks whether the pack holds at
  least nothing. `every_deed_has_an_emit_site` scans real source for a
  literal `note_deed(...)` call, but its deed list is hand-written, so it
  carries an exhaustive match beside it or a new variant is checked by
  nothing.
- **How and where a contract is satisfied is its own derivation, and the
  reason is fourteen characters.** `Game::objective_hint` sits beside
  `objective_line` rather than inside it because the widest shipped row
  leaves 159.5px of `PopupSize::Large`'s 1243.2px body against a 10.84px
  average character — " to the Broker" spends all fourteen and a town's name
  does not fit. The failure it closes is a player compiling a `Deliver`'s
  items, shelving them, and watching nothing happen. Exhaustive on
  `Objective` (`cell_mark`'s rule); `Terminate` answers `None` and `Perform`
  delegates to `Deed::hint`, whose first six answer `None` because their
  objective line already names their key. `Game::deliverable_now` is a
  **call** into the hint's own `at_contract_counter` and `player_carrying`,
  never a second reading, or the attention badge and the row disagree.
  Drawn through `description_rows` so the description census covers it. The
  `held` flag exists because picking an *offer*'s row signs it rather than
  delivering. `has_broker`/`broker_reach` are `&self` to enable this —
  `iter_entities`, as `standing_structures` beside them already did.
- **A town's board is `board_defs` with four things changed**, sharing the
  pool, the roll, the two-tier draw and the `swap_remove` stream: the reach
  that gates it (`settlement_reach`, one call, where `broker_reach` splits
  the two questions), the seed, the slot count and which tier goes first.
  **The two seed folds are different lengths and neither is padded to
  match** — a trailing zero word on the Broker's arm reshuffles every board
  in every existing save for nothing. A town folds its region coordinates,
  its own salt and its own slower epoch, because a board that had rotated by
  the time you walked there is unplannable. Slots come from
  `Standing::job_slots`, the second named query on the band and the first
  consequence of standing that is not a number on a receipt. The first tier
  is the town's `Specialty` where the Broker's is the `starter` queue, and
  **both are rankings and never filters**, so a board whose pool speaks to
  nobody still fills every slot it has — `Specialty::of_objective` is
  exhaustive on `Objective`, not on `Specialty`, which is the direction that
  makes a sixth objective kind say whose business it is. Two omissions carry
  weight: a town never posts an onboarding mission (`ensure_tutorial_held`
  would hand it straight back out), and a Hostile town answers
  `Some(vec![])` rather than `None`, `settlement_view`'s rule. The screen is
  one section taller than the Broker's and **has no absolute height gate** —
  `draw_contracts` has never had one either; what is held is the delta, the
  contracts screen's chrome plus exactly a three-row header.

- **The tactical modes are deliberately not `is_battle`.** They are fights,
  so the classification reads wrong, and the exhaustive match makes whoever
  adds one pick a side — `Mode::TacticalResult`, the fourth, is out for the
  same reason. `Mode::is_battle` gates two things and both
  want `false` here. It gates the **reveal** — `App::unrevealed` returns
  zero unless `mode.is_battle()` — and the reveal exists because the
  abstract model narrates a whole round at once and has to let it land a
  line at a time; a tactical fight resolves one body at a time in front of
  the player, who watched it happen, so there is nothing to hold back.
  Classified in, every line a turn logged would be paced out at
  `REVEAL_LINES_PER_SECOND` **and `handle_key` would swallow one keypress
  per line**, which is the exact failure ungating the reveal caused on the
  map before it was gated. It also routes `Fx`, and a tactical fight is
  drawn on the map, so its hits belong to the map's effects layer. What
  paces the wild side instead is `App::advance_tactical`, a carry against
  `dt` — `advance_compile`'s rule and its reason, since one beat per rendered
  frame ties the fight's pace to the frame rate the machine happens to
  manage. **The carry is in seconds because there are two rates**: a body
  mid-walk owes a cell every `TACTICAL_STEPS_PER_SECOND`, everything else a
  beat every `TACTICAL_TURNS_PER_SECOND`, and a carry counted in beats cannot
  be spent against the other one. Which is owed is **derived**, off
  `Game::tactical_walking`, rather than remembered in a second field beside
  the carry — and it reads false on a turn nothing has planned yet, which is
  what buys the beat of anticipation before a body sets off.

- **The research tree's flow-chart layout is derived once, in
  `Game::research_graph`, and keyed by `ResearchId`.** Two consumers ask
  "what is next to this node" — app-core's cursor, which moves
  `menu_selected` on an arrow key, and gui's draw, which puts a box
  somewhere — and neither owns the answer. `views::ResearchGraph` holds the
  whole layout, and `ResearchGraph::step` is the one rule for an arrow key;
  app-core computes no neighbours at all. That is the "a comment claiming to
  mirror other code must be a call, not a copy" rule applied to geometry
  rather than to a formula, and the copy that drifts here is the cursor —
  the symptom is the highlight sitting on empty pane. **Keyed by
  `ResearchId` and never by index into `Game::research_nodes()`**, which
  sorts by `ResearchState`: an index-parallel structure is correct on the
  day it ships and wrong the first time anyone buys anything. **`tier` is
  the *longest* path from a root**, so every edge points strictly rightward —
  the shipped tree's one diamond (`paging` → `segmentation` beside `paging` →
  `cache_coherence` → `segmentation`) puts `segmentation` at tier 1 under
  shortest path, with an edge from a tier-1 node pointing nowhere; under
  longest path the short leg stretches instead, and
  `every_edge_points_strictly_rightward` pins that edge by name so a
  "simplification" cannot ship quietly. **`step` returns a `ResearchId` and
  never an `Option`**, total in all four directions: a branch in app-core
  about where the cursor may go is the first half of a second cursor. Up and
  down clamp rather than wrap, because a column's ends are at opposite edges
  of the pane where a list's are adjacent. The tier fold is a plain
  `1 + max(parents)` and has no fixpoint on a cycle, which is why
  `ResearchDb::load_dir` now drops one — both members are permanently
  unresearchable anyway, the same condition it already dropped a dangling
  prereq for. **The pane pans, and what is a correctness property is that
  the *selected* node is in view** — "the whole tree fits at 1280x720" was
  the rule until the view was widened, and the trap it left behind is that
  a box sized off the pane shrinks as a mod adds nodes. A box is sized off
  the font instead (`CELL_FONTS` x `Metrics::font_size`), so a 20x30 modded
  tree scrolls further and draws the same box; the viewport is **derived
  from the selection and never stored**, because a stored offset is a second
  cursor to keep in step with the first. A label still draws at
  `Metrics::small()` — `text::wrap` splits on whitespace only, so the
  longest unbreakable shipped word is `Self-Execution` at 14 and not
  `Fabrication` at 11. On a failure the knob is `CELL_FONTS` or
  `PANEL_FRACTION`, never the assertion. **The gutter is the other trap**:
  every elbow used to take the midpoint of its span, so all nine edges into
  tier 3 drew their vertical run on one x and read as a single bar with
  stubs. A gutter is now sized by the edges crossing it and each gets its
  own lane, and a parent's lines leave from points spread down its edge
  rather than all from its middle — `assign_lanes` and `anchor_y`, both
  held by tests, because the failure is invisible to anything that only
  counts shapes.
 - **A screen is entered through `go` or `enter`, and `go` drops the state.**
  `App::go(mode)` is for a screen that needs no data, `App::enter(ScreenState)`
  for one that holds some. The trap is a bare `go` to a state-holding mode: it
  debug-asserts, and in release lands on the map, so a side trip (the dossier,
  memories, Points, a level-up report) that must come back to a held screen
  holds that screen by value (`Place::snapshot`, or a `Copy` struct like
  `ManifestScreen`) and re-enters it on Esc. `menu_origin` names a mode and so
  cannot carry one: `menu_origin_sheet` does. Read what you need from the held
  state *before* `go`; a commit that spends leaves its page before it spends;
  and an action can end the run or start a fight mid-handler, so never `enter`
  over the mode it set. `screen(mode)` has no catch-all arm and
  `tests/screen_state.rs` (`HELD`) plus `sample_state` are the census.
  Argument: `seam:screens-door-go-enter`, ADR 0014.
