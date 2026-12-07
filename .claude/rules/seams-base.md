---
paths:
  - "**/base*"
  - "**/base/**"
  - "**/hauling*"
  - "**/systems*"
  - "**/structures*"
  - "**/rock*"
  - "**/needs*"
  - "**/duties*"
  - "**/research*"
  - "**/research/**"
  - "**/power*"
  - "**/assign*"
  - "**/collect*"
  - "**/disposition*"
  - "**/party*"
  - "**/building*"
  - "**/building/**"
  - "**/depot*"
  - "**/transfer*"
  - "**/lifecycle*"
  - "**/lifecycle/**"
  - "**/memories*"
  - "**/skills/**"
  - "assets/structures/**"
  - "**/rooms*"
  - "assets/rooms/**"
  - "assets/needs/**"
---

# Load-bearing seams: The base

One sentence each, the rule alone. The trap is in the `seams` skill; the argument is `seam:<slug>` in the memory graph.

- **A deploy is a *request*, and the Home is the only build the player's own
  hands finish.**
- **A build costs a tamed program exactly when the structure runs a job**, so
  a Shield, a shelf and the Zone Portal are free of it for one reason rather
  than each for its own; a Teardown Rig (`strips`) is the one exempt job.
- **The Home costs `HOME_FOUNDING_COST` fragments (paid in code), and it and the anchor land on the tile the party
  founded from** — `Game::move_anchor_to` is the anchor's one writer and
  founding its only caller, and `lay_founding_floor` grows `FOUNDING_FLOOR_CELLS` of floor from it around rock (`footprint::founding_cells`).
- **A zone-portal line is ramped from the zone it was introduced in, and
  `build_cost` is `min_zone: 1`.**
- **Upgrading is a build request too, and `BuildSite::goal` is the whole of
  the difference.**
- **A drop pod's recharge is `Upgrade`'s build request with a third goal,
  `BuildGoal::Recharge`, and `cancel_build_request` refuses it.**
- **`Game::spawn_structure` is the one place a structure's component list is
  written**, `roster_parts`' argument on the other roster: two callers with
  nothing in common, and nothing fails to compile when a hand-written copy
  drifts — a crew-built machine missing its `MachineStatus` reads as the
  base being broken.
- **Materials are not spent until the structure is raised.**
- **Priority is a want's position in `base_wants`'s list, and
  `assignment::assign_by_priority`'s bipartite matching never un-seats an
  earlier want to work a later one** — it replaced `schedule_base_labour`'s
  old `truncate(staff.len())` cut and greedy hand-out, which assumed any
  body could take any want and could strand a restricted one.
- **Build wants are *prepended* in `base_wants`, the mirror of dig wants
  being appended** — priority is the position in that list, which the
  matching fills front to back rather than a survivor list cut from the
  end.
- **An unreachable request is dropped from `wanted` before the matching
  runs, build and dig alike, through one `hauling::crew_reach` field per
  body rather than a walk per want.**
- **A dry request is not a want, and `build_is_workable` is the one place in
  the scheduler a want is allowed to be a stock count.**
- **A builder *walks* to its materials, and that is what the dig crew does
  not do.**
- **`views::BuildOrderRow` is the one derivation of what a request looks
  like**, read by the map, the examine line and `build_order_report` alike,
  and every figure in it is a *call* — `BuildSite::required_ticks` is
  derived from the stored cost and never stored beside it.
- **A slab wide enough eats the Stack on-ramp's draw box, and the failure is
  the whole zone rather than one link.** `spawn_surface_links` shares an
  attempt budget across all three links, so an unplaceable on-ramp yields
  *zero*.
- **The base is a floor overlay on the field, and `Game::ground_tile` is
  where the overlay and the map meet.**
- **The crew walks on laid floor only, and the player and wild programs on
  `base_grid::Ground::walkable`, but nothing wild enters floor** —
  every wild mover asks `Tile::open_to_hostiles` of floor-merged ground
  (`Game::ground_tile` / `BaseGrid::ground_tile`), and
  `pick_habitat_species` refuses it; `habitat_pools` does not.
- **`field_pos` is where the party stands and `on_base_floor` is "home"**,
  chosen per site; `require_field`, refusing only the Stack, is the one
  locale guard.
- **Floor is refused on a Stack link, a settlement and an outpost
  (`Game::floor_conflict`), and distance to the base is
  `footprint::distance_to_floor`.**
- **The "someone is on this job" mark goes on whichever end of a posting has
  a glyph to wear it**, and `wears_job_mark` / `structure_attended` are the
  two halves — exactly one per posted program at every instant.
- **A supplier that declares `power_upkeep` (an `Option<ItemId>` naming its
  fuel) does nothing at all while it is dry — grid supply and its own
  `power_regen` trickle alike — and the Home never declares it.**
- **The grid cuts its fuel makers last, nearest the fuel last of all, and a
  short burner with nothing in store staffs them** — `power::grid_rung` is
  the ledger's first key and `base_wants` drops a dark machine from every
  source before `collapse`, asked of `ledger` fresh.
- **`collect::plan_adjacent_take` is the one machine-to-machine reach**, the
  assembler's pull and a supplier's fuel walking the same four tiles.
- **The raid clock is spent by a sweep, not by reaching its threshold, and
  both floors hold the pressure rather than forgiving it.**
- **An outpost's raid roll rides `raid_check`'s firing branch, after
  `run_raid`, so it inherits `RAID_MIN_ZONE` and is invisible to
  `dev_force_raid`.**
- **A raid's flash draws on the field, where the structures stand.**
- **The map pane's top-left corner is one box of three sections —
  researching, base stock, downed store — drawn on the field map alone, each silent when it has nothing to say and the two that
  cannot be cut claiming their height before the stock rows take the rest.**
- **Mining is gated by `field_mining::minable` (floor or pending floor
  orthogonally beside the blocker), and `strike_field_rock` is not.**
- **A blocker's kind is its biome's, derived and never stored**,
  `rock::RockDb::kind_at(biome)`.
- **A swing is capped at `durability / min_swings`, per kind.** The fix for
  a developed player demolishing their own base by clipping a corner —
  `swing_damage` grows all run and the rock does not.
- **A rock kind authors a brightness, never a hue or a colour.** Hue is one
  fixed signal for passability across the whole run — `biome_tint` no
  longer rotates per sector — and a rock kind may not spend it.
- **Only a blocker touching floor shows its kind, and that is a display rule
  only** — `view_tiles_at`'s `touches_floor`, derived per lookup.
- **`resources::MiningMode` is the player's own bump and nothing else**, off
  by default and off for any save that never said otherwise; armed, the bump
  still cuts only a plain dig mark (`pending_floor`).
- **`Tile::open_to_hostiles` is asked of a floor-merged tile**, never a
  bare `WorldMap::tile`, which does not show floor.
- **Wild population is a property of place, and the density target is what
  "populated" means.** `Game::ensure_local_population` stocks any world
  chunk within `POPULATION_CHUNK_MARGIN` of the player's that
  `PopulatedChunks` has not marked; `maybe_spawn_wild_creature` regrows the
  local box.
- **The opening ring needs an explicit radius**, `OPENING_RING_TILES`.
- **`Stock`'s `output` is public and its `input` is private**, and that
  asymmetry is the whole of a chain's directionality.
- **A Depot's filter is the *denied* set and `Game::depot_accepts` is the one
  door**, read by the player's own put and the crew's haul alike, an absent
  `components::DepotFilter` meaning the shelf takes anything.
- **A Depot pulls only what it accepts, only from a worked producer, and
  `Game::auto_filter_depots` fires once, from `Game::spawn_structure` and only for the Depot; setting a machine's recipe never touches a Depot.**
- **Taking and putting are one screen, one basket and one commit, scoped to
  one structure** — `Mode::Transfer`, the hub's Inventory page.
- **The put side is one budget (one structure's room) and the take side is per row, and the screen
  must tell "no Depot" from "a full Depot".** `App::put_available` subtracts
  the *other* rows from `basket_room` so the highlighted row can still be
  lowered and raised; `App::take_available` is that row's shelf alone.
- **On the picker screen `+` takes and `-` puts, the amount's own sign,
  because the bare arrows belong to `i`'s hub nav** — Shift/Ctrl
  on an arrow still reach the basket, Left toward `you`.
- **The picker's two figures are where the basket would leave the units**,
  `carried + amount` and `on_shelves - amount`, and they are the screen's only
  feedback on it.
- **`TransferRow::carried` is a holding and `can_put` is a permission**, and
  only `can_put` opens a row from the pack side.
- **The trade currency is offered on neither side**, its own filter rather
  than `ItemDef::banked`.
- **A modifier is four `GameKey` variants, and `Screen::modified_arrows` is
  the list of screens allowed to see one, which `App::handle_key` folds by.** `ShiftLeft`/`ShiftRight` is a
  **target** (an end of the row, idempotent under key repeat);
  `CtrlLeft`/`CtrlRight` is a **step** that halves the gap to that end,
  `div_ceil` so a gap of one closes rather than stranding.
- **A machine-to-machine reach is two halves: `collect::plan_adjacent_take`
  is the walk and `collect::feeders_by_tile` is which cells it may reach.**
- **`assembler_system` sorts machines by `(x, y)` before pulling**, because
  bevy's query iteration order is not stable and two machines competing for
  one feeder would resolve differently between runs.
- **Planning is per machine, not per base.** Planning the whole base at once
  compiles just as well and lets two machines take the same units, silently
  undoing the sort.
- **`Stock` keys by `ItemId` in a `BTreeMap`, and `ItemId` derives `Ord`
  only for that** — iteration order feeds the pull phase, and a `HashMap`
  would make the save encoding differ run to run.
- **A machine's recipe is the assembled item's own `craftable.cost`**, via
  `systems::assembly_recipe` on the placed instance's `Placed`.
- **Every `Assemble`-role recipe is one ingredient, and that is a property of
  the *items*.** A second ingredient on any of the four intermediates
  silently turns its bench back into a corner puzzle.
- **`structures::Placed` is the one door to what a placed structure makes**,
  and an unset machine produces, draws, serves and staffs nothing because
  every reader asks it.
- **A machine's recipe is the player's: `Game::set_machine_recipe` is the
  only writer of `MachineRecipe`**, and no order, auto-setup or load ever
  sets one; a rebuilt wreck only restores its own through the same write path.
- **A work order stores what was asked for, never how it will be done.** An
  item, a quantity and a `standing` flag — labels on the request, no plan.
- **Every unsatisfied order is worked at once, and `settle_orders` is where
  priority lives.** It accumulates the wants of every non-stalled order in
  **queue order** and dedupes by machine keeping the **first** occurrence;
  `base_wants` appends them in that order and `assign_by_priority`'s
  matching does the rest, so there is no sort and no score.
- **A satisfied standing order is skipped, not removed** — `index += 1`, the
  branch a stalled order already takes.
- **A work order's priority is its position in the queue, and
  `Game::move_work_order` is the one way to change it** — `queue_work_order`
  appends.
- **`schedule_base_labour` decides the whole assignment by priority and then
  diffs it.** Filling greedily around existing postings leaves a body on a
  standing job while an order goes unworked.
- **How short of bodies the base is, is a per-duty tally taken from the
  matching's own leftovers, never a truncated want list.**
  `LabourDemand::unworked` counts a want left unmatched by
  `assign_by_priority`, tallied by `unworked_by_duty` and written once a
  tick by `record_labour_demand`, read back by `Game::labour_demand` for
  the work order screen's header.
- **A program's role is derived, and there is no "owned but idle" state.**
  `Game::program_role` over `ProgramRole` — disjoint and exhaustive, so a
  program you own that is not fighting beside you, not held as your weapon
  and not away on a sortie **is** base staff.
- **`accepts_a_program` is the one predicate for "a program can be posted
  here"**, and `hauling::post_reach` is the other half — the walk to it.
- **A posted program sets off from its own tile, and the player's tile is
  read nowhere in the scheduler.** `post_worker` writes no `Position` at all
  — the same omission `post_guard` makes — and `can_walk_to_post` is asked
  from the body being considered.
- **An idle program wanders the base, and laid floor is the leash.**
  `wander_step` offers one of the eight neighbours of the tile the body is
  *standing on*, or a hold, every `IDLE_STAFF_STEP_TICKS` — relative, where
  the ring it replaced was absolute. A body arrived at its amenity takes the
  same `Game::wander_one` leashed to the amenity's reach, every
  `AMENITY_MILL_BEATS` beats.
- **A body may cross a structure's own floor but never stop on it**, the
  wander declining `Game::structure_tiles` and `Game::build_site_tiles`
  where `blocked_tiles` still emits anchors alone.
- **A body on a footprint is moved, never a refusal**: `placement_refusal`
  has no body check, and `Game::displace_bodies_from` runs in
  `spawn_build_site` (deploy and rebuild alike) and again in
  `raise_one_tick`'s `New` arm.
- **A body is squeezed past and never stopped on** — `hauling::blocked_tiles`
  takes the structures and the bodies as two iterators into `Occupancy`, a
  posted walk crosses a body's cell for `SQUEEZE_EXTRA_TICKS` more and never
  arrives on one, and the radius-arrival walkers and the caravan take
  `Occupancy::rigid`.
- **`party::walks_the_base` is the one definition of which bodies occupy
  ground**, shared with `Game::watch_position`.
- **`has_station` keeps the structures-only set**, `Game::structure_tiles`,
  because a body on the only face of a marked cell is proof something can
  stand there.
- **Sharing a cell with another idle body outranks every errand in
  `drift_idle_staff`**, which is what makes one-body-to-a-cell true of a
  save written before it; a posted passer is not a heap.
- **`task_progress_system` and `assembler_system` both write
  `Task::progress` and are `.chain()`ed** — bevy can see the conflict but
  not the disjointness.
- **A test fixture that hand-spawns a work node needs `work_node_parts()`**,
  and one that posts a program needs `park_at_post()`.
- **`MachineStatus::Stranded` is `Unstaffed` plus the knowledge that waiting
  will not fix it.** The two systems split by writer: `haul_step_system`
  marks the *worker*, `task_progress_system` stays the only writer of a
  machine's status. **A wait behind a body is not a stranding until
  `BODY_WAIT_GRACE_TICKS`** — both writes ask `hauling::cut_off` first.
- **`set_machine_status` is the one place a stall is announced, and it
  posts to the alert board only on transition — never to the message log;
  `Unstaffed` never posts, and `Running`/`Idle` clear the machine's rows.**
  Three callers, so "entering a state is news, staying in it is not" cannot
  lapse in one of them.
- **A production cycle is never logged** — not an extraction, a fizzle or a
  harvest, a posted program's or the player's own; the ledger and telemetry
  count them. The log is for what the player should act on.
- **"Nobody is posted here" is one pass over every machine**,
  `idle_machine_system`.
- **A banked resource can never clog, so a Research Node has no "full"
  state, and a node with no project selected reads `Idle` rather than
  anything new.**
- **Research is one project at a time, and `Game::select_research` is the one
  door — every refusal before anything is filed.**
- **A research bill is carried to the Research Station and consumed as it
  lands, into `ActiveResearch::delivered` (per node, kept through an
  abandon, never refunded), and the project files no work order** — the
  Station's own posted program fetches it — a Depot, a stockpile cell, then
  a buffer no worked neighbour pulls from (`research_supply::buffer_is_free`),
  only what it can reach — in `haul_step_system`'s research leg, every
  load capped by one per-pass `research_supply::ResearchLedger` across all
  Stations, and `Game::absorb_research_deliveries` is the one place it is
  spent; the screens read `ActiveResearch::reach`, a once-a-tick snapshot,
  never a live walk.
- **Departure lives in `haul_step_system`, not the clogged branch**, because
  it has to know whether a depot exists — a base with no depot must behave
  exactly as it did before depots shipped.
- **An attached building is one the base has a reason to run**, and the
  recipe alone was never enough: an unstaffed assembler pulls nothing, so an
  Assembler set to a recipe nothing has been ordered from reserved an
  Extractor's whole buffer for a machine that would never take a unit.
- **`Carrying` is the only thing hauling stores**, and the carry cap is what
  lets it be one `(item, qty)` pair.
- **A carrier `Stranded` past `STRANDED_SET_DOWN_TICKS` drops its load on
  its own tile through `Game::drop_load`, whatever the depots hold** — a
  load is never destroyed to free a body.
- **Destroying a structure has two paths** — `damage_structure` and
  `remove_structure`.
- **A demolition hands back what the structure was *holding* — both `Stock`
  maps and a rack's shelf — and a sweep does not**, the one deliberate
  exception to the rule above.
- **A trader's buyback shelf is keyed by `(kind, tile)`, not by `Entity`**,
  so it outlives the building.
- **A downed program lives in four places now, and the rack is the only one
  that is not a queue** — the fourth is a Research Station's `StudyYield`,
  where a spent subject's program waits for a body to carry it away, and
  research never touches the player's pack.
- **A Teardown Rig staffs itself — `can_progress` for a rig is
  `Game::rig_has_work`, which counts a fetcher's carried program, and the
  empty-queue guard's `a_rig_holds_a_body` is what lets the body go; a
  Holding Cell staffs itself the same way, through
  `Game::cell_wants_a_warden` and `a_cell_holds_a_body`.**
- **A rig holds its own tool and the player holds theirs** —
  `Game::install_rig_tool` is the one writer of `Hopper::standing_tool`, the
  strip resolves against `ToolDb`, and a rig with nothing fitted runs on
  the starter tool, derived by `Game::rig_tool` and never stored.
- **The rig's tool screen is a Tool tab on a BESIDE YOU entry of `i`, never a map
  key**, and `T` is one of `EASTER_EGGS.md`'s hidden keys.
- **A carrier in transit is carried, so the never-free rule and both
  destruction paths name `CarryingProgram` beside `Carrying`.**
- **A task-less `CarryingProgram` body is a rack carrier
  (`Game::is_rack_carrier`), and the scheduler's forced edge holds exactly
  that out of the posting pool, never a rig's posted fetcher** — a re-matched
  fetcher becomes a rack carrier and `drop_load` shelters its kill, whereas
  holding it would pin it to a rig that went dark or filled.
- **Racking ranks in `drift_idle_staff` as two arms: delivery (a body already
  holding a program) above the `OffShift` and respite arms, the pick-up above
  clearing; the pick-up takes a station's slot before a floor program, and lifts a floor program only to a rack, into room `RackBoard::spare` leaves past the stations** — and a carrier that has not left its tile for
  `RACK_CARRY_PATIENCE_BEATS` hands the program back through the shelter
  chain, so being held out of the pool is bounded.
- **`Game::shelter_program` is the one never-lose chain — a rack with room,
  a free stockpile cell, then the floor through `Game::set_down` — and it
  never uses the player's pack, bar `set_down`'s own no-free-floor fallback
  to `stow_program`**; `return_carried_program` and
  `return_study_yield` call it, and `Game::drop_load` calls it for a
  `CarryingProgram`, so every door that ends a hold also keeps the kill.
- **Three of the five classes do something at a post, each in a different
  system.** The Leech bonus rides the **scaled** branch only, which is why
  `CycleModifiers` carries the *class* rather than a finished bonus.
- **A structure's upgrade tier is bounded twice**, `min(def.max_tier,
  zone)`, checked in that order and both before the materials check.
- **`DigSite`'s cycle is `Game::run_dig_crew`, not a bevy system, and its
  station is a floor face.**
- **A mark is one verb and the cell under it decides what it means** — a
  marked blocker means cut then floor, marked walkable ground means floor,
  and the mark outlives the cut.
- **A dig site's two unreachable states are not symmetrical.** `BoxedIn` is
  silent (it is the normal interior of any marked block and resolves
  itself); `NoRoute` complains **once**, latched on
  `DigSite::announced_stuck`, per `set_machine_status`'s only-on-transition
  rule.
- **Dig wants are appended last in `base_wants`, and priority is still the
  position in that list** — `assign_by_priority` fills wants front to back
  and never un-seats an earlier one, so anything inserted above them
  silently starves production.
- **Mining does not go through `battle::resolve_attack`**, for
  `attack_nest`'s reason: rock cannot dodge and identical swings must land
  identical damage.
- **A cost the *base* incurs is walked to and carried; a cost the *player*
  incurs is paid from their pack — except at a bench on the base's floor, which
  pays through `Game::pay_from_reach` (base stores first, then the pack).** The crew's tile is fetched off a shelf
  by a body that walks there and carries it back — the same `Carrying` a
  hauler uses, over the same buffers the stock block counts.
- **A dry dig job is not a want either — `build_wants`' deadlock rule
  crossed over**, and `Game::drop_dry_dig_wants` is where it is asked.
- **A cut is never dry: a solid cell claims nothing from the fragment
  budget, so the crew cuts now and floors later**, and the cut cell is a tile
  job that is — the budget claimed in want order, open cells before solid
  ones, settled *after* the unreachable drop rather than inside
  `Game::dig_wants`.
- **A tile costs `FLOOR_TILE_COST` Core Fragments and a finish
  `FLOOR_FINISH_COST` Blank Substrate — two budgets in
  `drop_dry_dig_wants`, one per item**, hand and crew alike — and the
  crew's tile is paid from base stores **only**, never the pack (fragments
  are the player's currency); a finish still falls back on the pack.
- **The dig plan asks for its own tiles and finishes, through
  `Game::sync_dig_order`** — at most two standing orders flagged
  `WorkOrder::for_dig`, keyed by flag *and* item (fragments sized to every
  tile the plan will spend, a solid cell's included; substrate to every
  finish), filed at the bottom and never cancellable by hand.
- **What a program needs is a catalogue, and `assets/needs/` deleted is the
  pre-needs game.** `needs::NeedDb` is `MemoryDb`'s seam again — nine
  required fields, an absent directory loading silently empty, `iter` sorted
  by id because every caller walks it.
- **`OffShift(NeedId)` is the only thing this feature stores, and hysteresis
  is why.** In below the def's `critical`, out at its `content`, and the gap
  between them is the feature — read off the current value alone a body
  flickers on and off its post every tick at the boundary.
- **Amenity access is a visit tally through `base_ledger::emit`, and Coverage's `!` reads it; `needed` no longer exists.**
- **One gate decides whether a need may pull a body off a post, and failing
  it *is* acting out.** Below `critical`, something services it, not
  latched.
- **An off-shift program leaves the *posting* half of
  `schedule_base_labour` (`assign_base_labour`'s `on_shift` filter), not
  the drift half.** `drift_idle_staff` keeps the whole staff list — it is
  what walks the body to its amenity — while the matching,
  `record_labour_demand` and the standdown guard all read `on_shift`.
- **`components::Duties` is a denied-set, `DepotFilter`'s
  absent-means-everything precedent** — no component, or an empty one,
  admits every duty — **and the Base staff table's row order is
  `StaffRank`**, renumbered densely from 0 on every move.
- **A duty toggle (`set_duty`/`set_duty_column`) reassigns through
  `Game::reassign_base_labour`, the posting half of `schedule_base_labour`
  alone, and never runs the beat's clock-driven stages** (needs, morale,
  tantrums, bay admission, drift) — so a keypress with the game paused
  cannot re-roll anything.
- **The Drop Trooper column is `WorkColumnKey::DropTrooper`, never a fifth
  `Duty`**, because `Duties` is a denied-set and the marker is opt-in.
- **`idled_with` is an edge, never a period** — written when a serviced need
  reaches `content`, naming everyone else in reach of that amenity.
- **`needs::strain` is a free function and `need_shift` has its own cap.**
  `party::role_of`'s reason for the first — a bevy system has no `Game`, and
  two folds would disagree about whether an unresolvable def counts, which
  is what the whole empty-catalogue property rests on.
- **The need rows share the manifest's WORK box and cost a row elsewhere.**
  A NEEDS box did not fit at 1280x720 even at two rows, so `MAX_BAND_ROWS`
  went 4 → 3 to pay for them; `MAX_NEED_ROWS` trims needs *before* the box's
  own cap, or a modded catalogue pushes the post row off the end.
- **Neither shipped amenity has an upgrade path, deliberately.** A
  `StructureTier` buys an amenity nothing — `per_tick` is not scaled by it —
  so a priced upgrade row would change no number the player could find.
- **`fray`'s two branches write different memories, and neither writes below
  `Game::base_is_established`** — `frayed_here` where the base had an answer,
  `ran_down` where it had none, and the lines stay unconditional.
- **A bad mood is an errand, and `unwound_at` is what it buys** — morale has
  no reserve to refill, so `Game::note_respites` writes a `Structure`
  fondness on a period while a disgruntled body stands in reach of an
  amenity.
- **The errand is gated on there being one, and that is what keeps
  `Game::refuses_post` reachable** — a base with no amenity keeps its
  *sulking* programs in the posting pool, while `has_downed_tools` leaves it
  unconditionally.
- **No grudge is written when a respite is stranded**, `Game::fray`'s one
  asymmetry, and `Disgruntled::stranded` latches instead — re-asked every
  `RESPITE_RETRY_TICKS` rather than held until morale recovers.
- **`Game::is_on_shift` is the one predicate for "may be handed a job"**,
  read by `schedule_base_labour`'s filter, its free loop and its "nothing to
  do" early return alike.
- **A tantrum's non-lethal clamp is applied before `Game::apply_damage`,
  never inside it**, and it is the whole of "a tantrum never kills."
- **`Game::run_tantrums` sits between `update_disgruntled` and
  `admit_the_badly_hurt`**, and that ordering is what gets the Repair Bay
  with no new code.
- **`Grievance` is appended to, never inserted into** — `Ord` is the ladder,
  the variant name is the save, and `has_downed_tools` reads `>=`.
- **`EffectKind::Brawl` draws identically to `Hit` and exists only to carry
  sound**, at most one cue a frame.
- **Every per-tick base walker skips a `Fleeing` body, and fleeing never
  unposts it**, so a bystander walks clear of a tantrum keeping its `Task`
  and progress.
- **A Forgiving death benches a program and `Game::bench_or_dissolve` is the
  one door**, `dissolve_tamed_program`'s own argument one level up: the
  `DifficultyMode` branch is written once, not at each of the two death
  sites (`end_battle`'s dead-party loop and the raid defender).
- **A Bay's field is `recovery:`, because `structures::RepairDef` was
  already taken** — that one restores structure `Durability` per tier.
- **`components::Downed` has two writers and they mean the same thing by
  it** — `bench_or_dissolve` for a Forgiving death and
  `admit_the_badly_hurt` below `BAY_ADMISSION_HP_FRACTION`; released at full
  Integrity, and the occupancy mark reads the same marker so it cannot
  disagree with the heal.
- **`Game::run_repair_bays` is a `Game` method, `run_dig_crew`'s reason**:
  the line names the program through `creature_label` and heals through
  `restore_hp`, and a bevy system would be a second copy of the first.
- **A downed program walks itself, and the `Downed` arm of
  `drift_idle_staff` sits above the `OffShift` arm** — recovery outranks an
  amenity — **gated on laid floor**, which is what keeps `entry_tile` the
  one arrival path for a program downed in the Stack.
- **A Bay's capacity is the cells in reach of it that a body can stand in,
  since bodies block**, and `RecoveryDef::radius` is the whole of it.
- **A patient with no station to stand at mills instead of holding, and
  `Bays::is_empty` is what tells that from a base with no Bay at all** —
  which still leaves a benched program lying where it fell.
- **`Downed` joins the `on_shift` filter without the `Carrying` escape**,
  and is freed in the diff **unconditionally, ahead of every keep rule**.
- **A structure remembers how well it was built, and absent means neutral.**
  `components::BuildQuality`, written only by `Game::spawn_structure` and
  `raise_one_tick`'s upgrade arm, restored from the save and never
  re-derived from the def.
- **The build term goes inside `work_ticks_at_speed`, not at its callers** —
  `class_scale`'s own argument — and the picker's preview is a *call* into
  that function through `Game::build_candidates` rather than a percentage.
- **`Potential`'s two build rolls are deliberately independent of the four
  combat rolls, and `quality_percent` still folds only the four.**
- **A finish is a third dig mark over laid floor, stored beside `BaseGrid`'s
  cells and never in them, and `view_finishes_at` is gui's only door to it.**
- **A structure's `footprint` is a claim on placement and a derivation on
  read, never stored, and the anchor is the one cell that blocks.**
- **A pinned program is a fifth `ProgramRole` whose consequences are
  omissions, and only the rest-repair one fails to compile.**
- **The pin mark means *settled*, not *selected***, `view_pinned_at` gated on
  the subject standing on its own pen so it cannot disagree with
  `pinned_subject` or the research gate.
- **`PinMark::Strained` narrows that one answer rather than opening a second
  door, and only the body's own ink rattles.**
- **A research node's subject gate is one term both the screen and the
  selection reach through**, `research_block_with`, outside the per-`ItemId`
  memo.
- **A production line is derived from the grid every labour pass and staffed by
  one worker who switches machines only at a cycle boundary; its edges call
  `systems::feeds` over the pull's reach, Teardown Rigs are never members, and a body that is not staff (the player's own
  `work_structure`) removes only its own member from the line's candidates before `collapse` picks the active machine; the want drops only when every wanted member is held.**
- **A held program is `ProgramRole::Siphoned` and grid supply is counted off the `Siphoned` marker, so removing the marker is the whole release; every despawn path for a siphon must release first.**
- **A carrier's load is never destroyed: every path that ends a hold other than delivery calls `Game::drop_load`, never `remove::<Carrying>()` or a bare despawn** — builder and besieger loads are the exceptions; `drop_load` also hands back a `CarryingProgram`, which is why a door that frees or removes a body needs no program-specific code.

- **Rooms are derived per call by `rooms::of_world`, never a Resource or a stored field, and a `door` is the only structure anchor `blocked_tiles` lets the crew through.**

- **`[c]` opens `i` on its first BESIDE YOU entry, and `Game::adjacent_structures` is the one answer to what is beside the party and which pages each has; an Info-only structure is an entry only when `U` can upgrade it or `W` can work it.**
- **Destruction records a ruin in `damage_structure` (never in a demolish), and `file_ruins` files it only when no siege runs.**
- **Build sites are raised lowest production level first by `StructureDb::level`, which is derived at load and never authored in assets.**

- **`supply` and `power_upkeep` share one hauling path via `spends_supply()`, but only burners `draws_from_neighbours()`: a supply-only structure gets no beside credit, is never an attached consumer, and is sourced from stores only, with `has_machine_status()` the one component predicate and coils spent per defence event.**

- **Farm wants are appended after dig wants, and `run_farm_crew` drops a tender's `Task` on every landing and every tile/job mismatch** — that, not the quiet-base guard, is what keeps a farm-only base from stranding its tender (`FarmTile` is another non-`Structure` entity with a field `Position`).
- **A base tile holds at most one `FloorItem` of one unit; `floor::spawn_floor_item` is the one writer, `FreeFloor` the one predicate, `nearest_free_cells` the one search, and `Game::set_down` the door for every set-down that must not fail.**
- **Idle clearing ranks above tidy on `drift_idle_staff`'s fall-through, picks its destination (a Depot with room that accepts the item, else a free stockpile cell) before anything leaves the machine, takes only from a machine the Tend's own attached test (`hauling::wanted_consumer` beside, or an accepting Depot with room beside, unless full) calls a pile, holds `Carrying` plus the unit `Clearing` marker rather than a second load state, and when posted mid-trip shelves the load through `stock::shelve_on_depots` honouring `Game::depot_accepts` (the refund door `return_to_depots` is the same loop without the filter) before setting down the rest.**
- **A sweep reads `Game::sweep_defense_for(target)`** — only a Shield whose circle covers the target's footprint cuts or spends a coil, never the base-wide `structure_raid_defense`.
- **A structure's Patch Node mend is `patch_mend(patch_reaches, structure_cells)`**: a node heals only what its circle covers. Failover is the only base-wide repair.
- **A build or dig posting stands at any of eight neighbours and every other job at four sides (`hauling::touch_for`), and `dig_wants` still drops a solid cell `field_mining::minable` refuses.**
- **Every work site reads its pace and pays practice through `game/base/skill_scale.rs` (`work_skill_for`/`work_tick` for machines, `work_steps`/`skill_scale_of`/`practise_work` for crews), so a worker without `Skills` keeps today's rate and only a tick that advanced progress trains.**
- **Once the base AI owns research nobody is posted to a Research Station, so an idle body carries the running project's bill to the AI's station — `provision_step`, above clearing in `drift_idle_staff`, over the posted haulers' `ResearchLedger` and `research_sources`, holding `Carrying` plus `Clearing`, and crediting nothing: `absorb_research_deliveries` stays the one place a load is spent.**
- **A breeding visit is the `Visiting` `ProgramRole` (the seventh role outside the party and the labour pool); `cancel_breeding_visit` is the one door, called from both destruction paths.**
