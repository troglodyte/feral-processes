//! The state that belongs to one run.
//!
//! `App` holds `run: Option<Run>`, so leaving a run or installing another
//! drops everything here at once. A field lives in `Run` when a stale value
//! would be wrong in the next run (ADR 0013); session state such as
//! preferences, menus and paths stays on `App`.

use std::path::PathBuf;

use feral_processes_engine::{Entity, Game};

use crate::app::travel::Walk;
use crate::*;

/// One run: the `Game` and whatever app-core keeps about playing it.
pub struct Run {
    pub game: Game,
    /// Which file this run's manual and auto-saves go to. `None` until a
    /// new game claims a slot or a load points it at the picked file, which
    /// is also what keeps an arena session off the disk: it installs a run
    /// and never sets this.
    pub(crate) current_save_path: Option<PathBuf>,
    /// Whether this run's line is already in `run_history.log`.
    pub(crate) history_written: bool,
    /// The game tick as of the last autosave. Starts at the run's own tick,
    /// so a resumed session does not autosave on its very first move.
    pub(crate) last_autosave_tick: u64,
    /// Which owned program the map's camera is following, if any, started
    /// with `W` on that program's manifest and handed back by `Esc`, by a
    /// step, or by the program ceasing to be watchable.
    ///
    /// **Transient, and deliberately not saved**, `BattleReveal`'s
    /// precedent: a loaded game opens on the party, so this costs no
    /// `SAVE_FORMAT_VERSION` bump. Read every frame through
    /// `App::watch_center`, which is also what releases it. It lives in
    /// the run because the `Entity` names a body only in this run's world.
    pub watching: Option<Entity>,
    /// What the clock is about to spend its next tick on: an arrow's
    /// queued step, or a route toward a click. `App::update_realtime`'s own
    /// field, so `handle_key`'s tail never ticks on an unpaused arrow
    /// (`travel-on-the-clock`). Not saved: a walk is intent, not state.
    pub(crate) walk: Option<Walk>,
    /// Drag ground's extra ticks, owed and not yet spent: `Game::
    /// move_player_paced`'s own report, paid one plain `idle_tick` a clock
    /// tick by `App::spend_walk_tick`, which is what stops the clocked walk
    /// from fast-forwarding the world past the speed setting on drag
    /// ground. Not saved. Opening a screen does not forgive it; only the
    /// run ending does.
    pub(crate) drag_ticks_owed: u32,
    /// Which pane of the HUD's info column is open, see [`InfoTab`]. Kept
    /// in step with the base boundary by `App::sync_info_tab_to_locale`,
    /// which a manual `1`/`2`/`3`/`4` press overrides until the next
    /// crossing.
    pub info_tab: InfoTab,
    /// Whether the party stood on the base floor when `info_tab` was last
    /// synced. UI bookkeeping only, so `sync_info_tab_to_locale` can tell an
    /// actual crossing from staying put.
    pub(crate) last_on_base_floor: bool,
    /// Sub-tick carry against `world_speed`, `compile_ticks_carry`'s shape:
    /// reset whenever the clock is held so leaving a menu or unpausing never
    /// fires time banked while it was.
    pub(crate) realtime_ticks_carry: f32,
    /// Paces battle narration into the log pane, see `App::advance_reveal`.
    pub(crate) reveal: BattleReveal,
    /// What each revealed battle line did, awaiting
    /// `App::take_pending_impacts`. Filled as the reveal releases lines so a
    /// frontend's floats land with the narration instead of ahead of it.
    pub(crate) pending_impacts: Vec<Impact>,
    /// The compile `App::advance_compile` is driving while `Mode::Compiling`
    /// is open — the engine's own report, so the bar can never show a
    /// number the loop did not actually spend. `None` before the first tick
    /// lands and once the batch is over, which is also the frame the mode
    /// leaves `Mode::Compiling`.
    pub compile_progress: Option<HandCraftProgress>,
    /// Sub-tick carry against `world_speed`'s rate, `BattleReveal::
    /// accumulated`'s reason: a frame covering less than one tick's worth of
    /// wall-clock time must not be rounded away and lost.
    pub(crate) compile_ticks_carry: f32,
    /// Where the cell cursor is aimed in `Mode::TacticalAim`, in **battle
    /// map** coordinates.
    ///
    /// A separate coordinate space from `field_cursor`'s frame and the
    /// map's field coordinates. `None` outside
    /// that mode; opening it puts the cursor on the acting body's own cell.
    pub tactical_cursor: Option<(i32, i32)>,
    /// The hostile a click has picked for a second click to swing at.
    /// Per fight and per turn, never saved: `settle_tactical_end` clears it
    /// and `tactical_target_cell` drops it once its turn has passed.
    pub tactical_target: Option<TargetMark>,
    /// What the cursor above will commit to. `None` outside
    /// `Mode::TacticalAim`, and taken rather than read on commit so a
    /// second Enter cannot spend the same action twice.
    pub pending_tactical: Option<TacticalIntent>,
    /// The routine index (a position in `actor_abilities`, `TacticalIntent::
    /// Routine`'s own reading) awaiting an image from `Mode::TacticalEmulate`
    /// — todo #100 Task 6. `None` outside that mode: Emulate has no cell to
    /// aim, so it never reaches `pending_tactical`, and this is its own
    /// door instead of a `TacticalIntent` variant that would carry a cell
    /// `commit_tactical_aim` never has anything to fill.
    pub pending_tactical_emulate: Option<usize>,
    /// Seconds owed toward the wild side's next beat.
    ///
    /// **Seconds and not beats**, because a tactical fight has two rates: a
    /// body mid-walk owes a step and everything else owes a turn, and a
    /// carry counted in one of them cannot be spent against the other.
    ///
    /// `BattleReveal::accumulated`'s counterpart, and **transient, not
    /// saved**, for its reason: a fight is not serialized, so neither is
    /// what a fight is part-way through.
    pub tactical_carry: f32,
    /// Whether the party's own turns are being spent for the player.
    ///
    /// **The engine is not told.** `Game::tactical_awaits_input` still answers
    /// `true` for every party body, because every party body really is the
    /// player's to command — this is app-core deciding to answer for one, and
    /// `Game::tactical_auto_beat` is the door it answers through. So the whole
    /// feature is this flag, the key that clears it, and which beat door
    /// `advance_tactical` reaches for.
    ///
    /// Transient and per fight, for `tactical_carry`'s reason above and one
    /// more: a fight the player did not open hands-off is a fight they can
    /// lose a companion in before they have read the board.
    pub tactical_auto: bool,
    /// The first program picked in `Mode::Fuse`, awaiting a second from
    /// `Mode::FuseSecond` before `Game::fuse_companions` is actually called.
    pub pending_fuse_first: Option<Entity>,
    /// The second program picked in `Mode::FuseSecond`, awaiting a name
    /// from `Mode::FuseName` before `Game::fuse_companions` is actually
    /// called.
    pub pending_fuse_second: Option<Entity>,
    /// Characters typed so far on the fuse-naming page (see `Mode::FuseName`).
    pub fuse_name_input: String,
    /// The program being renamed in `Mode::RenamePet`, captured when `N` is
    /// pressed rather than re-read from the highlight on Enter — the roster
    /// reorders itself around a name change, so the row index is not a
    /// stable handle across the page.
    pub pending_rename: Option<Entity>,
    /// Characters typed so far on the renaming page (see `Mode::RenamePet`).
    pub rename_input: String,
    /// The routine holder picked in `Mode::RoutineTarget` — the player or one
    /// of their programs — awaiting a slot pick from `Mode::Routines`.
    pub pending_routine_holder: Option<Entity>,
    /// The program picked in `Mode::Refactor`, awaiting an upgrade pick from
    /// `Mode::RefactorItem`.
    pub pending_refactor_target: Option<Entity>,
    /// The program picked in `Mode::Develop`, whose rings and talents
    /// `Mode::DevelopProgram` then spends on.
    pub pending_develop_target: Option<Entity>,
    /// The program picked in `Mode::Extract`, awaiting a routine pick from
    /// `Mode::ExtractPick`.
    pub pending_extract_program: Option<Entity>,
    /// The routine index picked in `Mode::ExtractPick`, awaiting confirmation
    /// from `Mode::ExtractConfirm` before `Game::extract_routine` is called.
    pub pending_extract_index: Option<usize>,
    /// The index into `Game::field_routines` picked in `Mode::FieldRoutine`,
    /// awaiting a target from `Mode::FieldRoutineAlly` before
    /// `Game::run_field_routine` is called. `None` outside that wait — a
    /// routine needing no ally runs straight from `Mode::FieldRoutine` and
    /// never sets this.
    pub pending_field_routine: Option<usize>,
    /// Where the cell cursor is aimed in `Mode::FieldRoutineCell`, in frame
    /// coordinates. `None` outside that mode — a routine needing no cell
    /// never sets it, and Esc and a committed jump both clear it.
    pub field_cursor: Option<(i32, i32)>,
    /// The Breeding Bay whose sheet opened `Mode::Breed`, held across the
    /// three pages because the sheet's own subject is dropped on leaving it.
    pub pending_breed_bay: Option<Entity>,
    /// The first parent picked in `Mode::Breed`.
    pub pending_breed_first: Option<Entity>,
    /// The second parent picked in `Mode::BreedSecond`.
    pub pending_breed_second: Option<Entity>,
    /// Whose stat sheet `Mode::Manifest` is showing — the player, a program
    /// you own, or the wild one `Mode::InspectDirection` just found.
    pub pending_manifest: Option<Entity>,
    /// Which face of an owned program's sheet is up. Reset by
    /// `leave_manifest`; paging between programs keeps it.
    pub manifest_tab: ManifestTab,
    /// Which structure `Mode::StructureManifest` is showing — whatever the
    /// inspector found in the direction you pointed. Not `pending_structure`:
    /// that one is a structure *kind* awaiting placement in `Mode::Build`.
    pub pending_structure_manifest: Option<Entity>,
    /// What `Mode::CellDescribe` is showing. Held rather than re-derived per
    /// frame because the paragraph is a function of the party's *facing* at
    /// the moment `x` was pressed, and the popup must not change under the
    /// player if something later moves them.
    pub pending_description: Option<String>,
    /// The notification on screen in `Mode::Notification`. The **one**
    /// writer is `App::show_next_notification`; a second one is three
    /// distinct failures inherited, `GearInspect`'s rule.
    pub pending_notification: Option<feral_processes_engine::notifications::Notification>,
    /// The report on screen in `Mode::LevelUp`. Written by
    /// `App::show_next_notification`, `pending_notification`'s own rule —
    /// and it is checked first, so a level earned in the same tick a
    /// notification queued takes the screen before the notification does —
    /// and by `App::reopen_level_up`, from `last_level_up`.
    pub pending_level_up: Option<LevelUpReport>,
    /// The latest level-up page, kept once it closes so `L` on your own
    /// Manifest can show it again while points are left to spend. The
    /// engine hands each report over once, so this is the only copy. Not
    /// saved: a reload loses the page, never the points.
    pub last_level_up: Option<LevelUpReport>,
    /// Where `Mode::LevelUp` and the screens it opens go back to.
    pub level_up_origin: LevelUpOrigin,
    /// The Points screen on show in `Mode::AllocateStats`. Its **one**
    /// writer is `App::open_stat_allocation`.
    pub stat_allocation: Option<StatAllocation>,
    /// What the pending spend on the Points screen would change in a fight.
    /// The **one** writer is `App::refresh_allocation_duel`, called on open
    /// and after every spend key; never on the creation wizard's Points
    /// step, where it stays `None`.
    pub allocation_duel: Option<DuelComparison>,
    /// What one more level of each perk would change, indexed as
    /// `Game::perk_defs`. The **one** writer is `App::refresh_perk_previews`,
    /// run by `App::handle_key`'s hub bookkeeping on every entry to
    /// `Mode::Perks`, so no route into the page (rail turn, `p`, a return
    /// from a sub-screen) shows a stale list.
    pub perk_previews: Vec<Option<PerkPreview>>,
    /// The report on screen in `Mode::PerkBought`. Its one writer is
    /// `handle_perks_key`.
    pub pending_perk_report: Option<PerkReport>,
    /// The screens on show in `Mode::Ending`, fetched once by
    /// `App::escape_basin`, its one writer.
    pub ending_screens: Vec<feral_processes_engine::story::EndingScreen>,
    /// Which of `ending_screens` is showing.
    pub ending_page: usize,
    /// Where `Mode::AllocateStats` was opened from, and so where it returns.
    pub allocation_origin: AllocationOrigin,
    /// Which screen `Mode::Manifest` was opened from, and so where Esc goes
    /// back to. See `ManifestOrigin`.
    pub manifest_origin: ManifestOrigin,
    /// The spend pending on `stat_allocation`, per attribute. Empty when
    /// the screen opens; the allocation's methods take it as an argument.
    pub allocation_spent:
        std::collections::BTreeMap<feral_processes_engine::attributes::AttributeId, u32>,
    /// Which structure *kind* `Mode::BuildDirection` is about to place. Public
    /// because that screen names it: the build menu's row is off screen by
    /// then, so a renderer without this can only draw an anonymous compass.
    pub pending_structure: Option<String>,
    /// Which item `Mode::TrapDirection` is about to place — `pending_structure`'s
    /// shape one verb over. Cleared by the commit and by Esc alike, so a
    /// cancelled placement leaves nothing behind to be spent later.
    pub pending_trap: Option<ItemId>,
    /// The order awaiting a program pick on `Mode::BuildProgram` — see
    /// `PendingBuild`. `None` on every other screen, and cleared the moment
    /// the picker resolves it, Esc included: nothing about this is a "last
    /// build" memory, it exists only while that one screen is up.
    pub pending_build: Option<PendingBuild>,
    /// Which structure `Mode::StructureAssign` is setting standing orders on
    /// — the row that was highlighted on the roster.
    pub(crate) pending_post_structure: Option<Entity>,
    /// The Home picked for demolition, awaiting `Mode::RemoveConfirm` (see
    /// `Game::remove_structure`).
    pub(crate) pending_remove_structure: Option<Entity>,
    /// Where the box cursor is aimed, in field coordinates, shared
    /// by `Mode::Excavate`, `Mode::Stockpile` and `Mode::WallBox`. `None`
    /// outside those and
    /// the brush picker —
    /// opening the mode puts it on the party's own cell and leaving clears
    /// it.
    ///
    /// A different coordinate space from `App::field_cursor` above, which is
    /// in Stack frame coordinates. Nothing converts between them and nothing
    /// should: the two modes are reachable from different locales.
    pub excavate_cursor: Option<(i32, i32)>,
    /// The far corner of the box being drawn in either box mode, once
    /// `space` has dropped it.
    /// `None` while the cursor is loose, which is what makes `space` a
    /// two-press verb rather than a drag.
    pub excavate_anchor: Option<(i32, i32)>,
    /// The Excavation plan's brush — `None` is today's plain cut-or-tile
    /// mark; `[F]` opens `Mode::ExcavateBrush` to pick a finish or strip
    /// instead. Reset to `None` whenever the mode opens, the
    /// same way `excavate_anchor` is: a brush left over from the last visit
    /// would paint the first box drawn this time with a choice the player
    /// never made this session.
    pub excavate_brush: Option<FinishOrder>,
    /// Whether the Excavation plan's boxes mark farm plots instead of
    /// rock. Reset whenever the plan opens, the brush's reason.
    pub excavate_plot: bool,
    /// The plot `Mode::FarmRecipe` is choosing a recipe for.
    pub pending_plot: Option<Entity>,
    /// The action kind picked in `Mode::Battle`, awaiting an enemy group
    /// from `Mode::BattleTarget` before it becomes a `BattleAction`.
    pub pending_battle_action: Option<ActionKind>,
    /// Set when `Mode::BattleTarget` was opened by the party-wide `[A]ll
    /// attack` rather than by one slot's Attack — the group picked then plans
    /// every open slot instead of just `battle_active_slot`.
    pub pending_party_attack: bool,
    /// The ability index picked in `Mode::BattleSpecial`, awaiting a group
    /// from `Mode::BattleTarget` before it becomes a `BattleAction::Special`.
    pub pending_special_ability: Option<usize>,
    /// The cargo row picked on `Mode::Inventory`, as `(item, fusion tier)`
    /// — a fused copy and its ordinary spares are separate rows and every
    /// action on one has to say which it meant.
    pub pending_inventory_item: Option<GearCopy>,
    /// The copy `Mode::ModCopy` is editing. Re-keyed from the copy each
    /// apply or strip hands back, because a modded copy is a different
    /// ledger key from the one the screen was opened on.
    pub mod_copy: Option<GearCopy>,
    /// The copy `Mode::RefitCopy` is showing.
    pub refit_copy: Option<GearCopy>,
    /// What `Mode::ItemDescribe` is showing, and where Esc goes — see
    /// `GearInspect`. Set by every `[I]` and by `[d]` on the action list,
    /// so the page has one subject however it was reached.
    pub pending_inspect: Option<GearInspect>,
    /// The equipment slot picked on `Mode::Inventory` or
    /// `Mode::CompanionEquip`, awaiting a replacement (or an unequip) from
    /// `Mode::EquipSwap`.
    pub pending_swap_slot: Option<EquipmentSlot>,
    /// Who the pending swap is *for*. `None` means the player, which is what
    /// keeps the inventory screen's flow untouched; the roster sets it to the
    /// program whose slot page opened the picker. Cleared on every exit from
    /// `Mode::EquipSwap`, including the commit path — it says which picker is
    /// open, not which program the slot page is about, and
    /// `pending_equip_program` is the field that outlives it.
    pub pending_swap_target: Option<Entity>,
    /// The program `Mode::CompanionEquip` is showing the slots of, picked
    /// with `E` on the roster.
    pub pending_equip_program: Option<Entity>,
    /// The program `Mode::CompanionMemories` is showing the memories of,
    /// picked with `R` on the roster.
    ///
    /// Its own field rather than `pending_equip_program` reused, for
    /// `GearInspect`'s reason: a page whose subject is inherited from
    /// another page's field is a distinct failure per axis, and the two are
    /// set by different keys and cleared at different times.
    pub pending_memory_program: Option<Entity>,
    /// Where Esc on `Mode::CompanionMemories` goes: the roster when `R` was
    /// pressed there, the manifest when it was pressed on a sheet.
    pub memories_origin: Mode,
    /// The highlight the page was opened from, parked while the page uses
    /// `menu_selected` as its scroll position (the history screen's
    /// mechanism) and put back on Esc.
    pub memories_return_row: usize,
    /// The inventory item picked for erasure, awaiting a quantity from
    /// `Mode::EraseQuantity`.
    pub pending_erase: Option<GearCopy>,
    /// Digits typed so far on the erase-quantity page.
    pub erase_quantity_input: String,
    /// Which held program's tool page `Mode::DownedPrograms` is showing —
    /// an index into `Game::downed_program_rows`, not an `Entity`, since a
    /// `DownedProgram` is a plain value in a `Vec` rather than a spawned
    /// body. `None` is the list page; `Some` is the tool-and-yield page for
    /// that row. Session state, not save state — cleared on Esc or on an
    /// extraction attempt of either outcome, never carried past the mode.
    pub pending_downed_program_index: Option<usize>,
    /// The settlement `Mode::Settlement` is showing, set from either of the
    /// two doors onto it: `Game::take_visit`, drained in
    /// `after_world_action` the tick a bump lands on the tile, or
    /// `Game::settlement_key` off the `Entity` an `x` toward one resolves
    /// to. A key rather than an `Entity` because the bump cue already hands
    /// back one — `Game::settlement_report`'s own reason for taking the
    /// same type.
    pub pending_settlement: Option<SettlementKey>,
    /// The outpost tile `Mode::OutpostVisit` is showing, set from
    /// `Game::take_visit`'s `Visit::Outpost` arm the tick a bump lands on
    /// it — `pending_settlement`'s own shape, one tile of content over. A
    /// tile rather than an `Entity` because an outpost is a record with no
    /// entity at all (design spec §2), so there is nothing else to hold.
    pub pending_outpost: Option<(i32, i32)>,
    /// The text `Mode::OutpostName` is editing, for the outpost in
    /// `pending_outpost`.
    pub outpost_name: TextField,
    /// What is on offer, snapshotted when the transfer picker opens — one
    /// row per item, carrying what the adjacent shelves hold of it and what
    /// the pack could put back.
    ///
    /// Snapshotted rather than re-derived per keypress, which is the
    /// opposite of what the trade screen does. The amounts below are pending
    /// state *indexed into this list*, so re-deriving opens a gap where the
    /// two lengths disagree. Nothing ticks while a menu is open, so the
    /// snapshot cannot go stale — the commit is the first tick.
    pub basket_rows: Vec<TransferEntry>,
    /// How much of each `basket_rows` entry the player has asked for, and in
    /// which direction: **negative puts in, positive takes out**. Same length
    /// as that list, all zeroes on open. Written with it, so the two cannot
    /// drift apart.
    ///
    /// `i64` rather than a pair of `u32`s: one signed number is what makes a
    /// row's two ends one axis the arrows walk along, and it is wide enough
    /// that a magnitude clamped against a modded Depot's `u32` capacity
    /// cannot overflow.
    pub basket_amounts: Vec<i64>,
    /// Room left across the adjacent Depots — the ceiling every *put* is
    /// clamped against, shared across the rows, see `App::put_available`.
    ///
    /// **`None` is "no Depot beside you"; `Some(0)` is "a Depot with nothing
    /// left".** Keeping those distinguishable is what stops the screen
    /// drawing a room line reading 0 beside an Extractor, which would claim
    /// the base is full when it has no shelf at all. Never infer the `None`
    /// from a zero.
    pub basket_room: Option<u32>,
    /// Which door `App::commit_transfer` spends the basket through — see
    /// `TransferSource`. Set by whichever opener called `App::open_transfer`
    /// and read only at the commit.
    pub transfer_source: TransferSource,
    /// Free slots across the adjacent Quarantine Racks — `basket_room`'s
    /// counterpart on the carrier axis, and the ceiling every carrier *put*
    /// is clamped against.
    ///
    /// A plain `u32` and not an `Option`: the screen says nothing about
    /// racks that a zero could be mistaken for. Where a carrier may go is
    /// already legible from the rows — a pack-side carrier with nowhere to
    /// put it simply will not move.
    pub basket_rack_room: u32,
    /// The Depot whose allow/deny list `Mode::DepotFilter` is editing, and
    /// what it last read of it — `None` whenever that screen is shut.
    ///
    /// Unlike the basket above this is not pending state: every keypress
    /// writes through to the engine and re-reads, so what is here is a
    /// cache of the answer rather than an edit waiting to be committed.
    pub depot_filter: Option<DepotFilterScreen>,
    /// The rig `Mode::RigTool` is fitting, and what it last read of it.
    /// Session state, `depot_filter`'s reason — the screen acts on a
    /// machine, so it is re-read after every edit rather than restored.
    pub rig_tool: Option<RigToolScreen>,
    /// The machine `Mode::MachineRecipe` is setting, and what it last read
    /// of it. Session state, `rig_tool`'s reason.
    pub machine_recipe: Option<MachineRecipeScreen>,
    /// What `Mode::SpliceRig` last read of the player's implants, and the
    /// install it is asking to confirm. Session state, `rig_tool`'s reason.
    pub splice_rig: Option<SpliceRigScreen>,
    /// The Power Siphon `Mode::Siphon` is acting on. Re-validated against
    /// `Game::adjacent_structures` on every key, since the machine can be
    /// destroyed or walked away from while the screen is open.
    pub siphon: Option<Entity>,
    /// The routine the Workbench's build page is designing.
    pub routine_draft: RoutineDraft,
    /// The weapon the Workbench's Build weapon page is designing.
    pub design_draft: DesignDraft,
    /// How many of each caravan row the basket is holding, **index-aligned**
    /// with the drawn list: the wagon's offers first, then the cargo it will
    /// take, exactly as `caravan_row` resolves them.
    ///
    /// Unsigned, unlike `basket_amounts`: the sign is fixed by which section
    /// a row is in, so there is no direction for a number to carry. An offer
    /// row is `0..=1` — a shelf slot is spent whole and `CaravanOffer::qty`
    /// is part of the price the player was quoted.
    ///
    /// Index alignment is safe because **editing costs no tick** and neither
    /// list can change without one. Cleared on commit and on leaving, so a
    /// reopened wagon never shows a stale basket.
    pub caravan_amounts: Vec<u32>,
    /// How many of each settlement market row the basket is holding —
    /// `caravan_amounts`' shape exactly, index-aligned with
    /// `Game::settlement_view`'s drawn list the same way. Index alignment is
    /// safe for the same reason: editing costs no tick and neither list can
    /// change without one.
    pub settlement_amounts: Vec<u32>,
    /// The sortie site picked with `[S]` on `Mode::Dispatch`, awaiting a
    /// squad from `Mode::SortieSquad` before `Game::dispatch_sortie` is
    /// called. The whole id rather than a board index — `sortie_board`'s
    /// three-state rule means the board can shrink under this page, and the
    /// id is what still finds the same row (or says it is gone).
    pub pending_dispatch_site: Option<SortieId>,
    /// The squad being built on `Mode::SortieSquad` — every base-staff
    /// program `[X]` has toggled in, in toggle order. Cleared on the way in
    /// and on the way out, `careful_craft`'s reason: a squad left standing
    /// from an earlier visit would silently dispatch programs the player is
    /// no longer looking at.
    pub dispatch_squad: Vec<Entity>,
    /// The destination picked with `[C]` on `Mode::Dispatch`, awaiting a
    /// cargo basket from `Mode::RouteCargo` before `Game::dispatch_route` or
    /// `Game::dispatch_outpost_route` is called.
    pub pending_dispatch_destination: Option<RouteDestinationId>,
    /// How many of each `Game::base_stock` row the cargo basket is holding —
    /// `settlement_amounts`' shape exactly, index-aligned with that list the
    /// same way.
    pub route_cargo_amounts: Vec<u32>,
    /// Whether the pending route is a standing arrangement rather than a
    /// one-off — `standing_order`'s shape, cleared on the way in for the
    /// same reason: a toggle left set would silently commit the next basket
    /// to repeat.
    pub route_standing: bool,
    /// The recipe result picked in `Mode::Craft`, awaiting a quantity from
    /// `Mode::CraftQuantity` before `Game::craft` is actually called.
    pub pending_craft: Option<ItemId>,
    /// Digits typed so far on the craft-quantity page.
    pub craft_quantity_input: String,
    /// Whether the pending compile spends extra material for a better
    /// quality floor — see `Game::craft`.
    ///
    /// Cleared when the quantity page opens rather than when it closes, so
    /// a toggle can never outlive the batch it was set for: the next
    /// compile would otherwise quietly charge half again for a floor the
    /// player did not ask for, on a page that had stopped mentioning it.
    pub careful_craft: bool,
    /// The item picked in `Mode::WorkOrderPick`, awaiting a quantity from
    /// `Mode::WorkOrderQuantity` before `Game::queue_work_order` is called.
    /// The same two-page shape the compile flow uses.
    pub pending_order: Option<ItemId>,
    /// Digits typed so far on the work-order quantity page.
    pub order_quantity_input: String,
    /// Whether the pending order is a level the base holds forever rather
    /// than a batch it makes once — see `WorkOrder::standing`.
    ///
    /// Cleared where `careful_craft` is and for its reason: a flag that
    /// outlived its page would turn the next batch into a standing order on
    /// a screen that had gone back to saying nothing about it.
    pub standing_order: bool,
    /// The trading post picked in `Mode::Trade`, awaiting a line-item pick
    /// from `Mode::TradeAction`.
    pub pending_trade_structure: Option<Entity>,
    /// The sell/buy line item picked in `Mode::TradeAction`, awaiting a
    /// quantity from `Mode::TradeQuantity` before `Game::sell_item`/
    /// `Game::buy_item` is actually called.
    pub pending_trade_choice: Option<TradeChoice>,
    /// Which screen the in-flight trade was started from — see
    /// `TradeOrigin`. Set when a trade begins, read when it ends.
    pub trade_origin: TradeOrigin,
    /// The program picked in `Mode::TradeAction`, awaiting confirmation in
    /// `Mode::TradeProgramConfirm`. Holds the whole priced row rather than
    /// just the entity, so the confirmation shows the payout and detach list
    /// the player was actually offered.
    pub pending_trade_program: Option<ProgramSaleOption>,
    /// Digits typed so far on the trade-quantity page.
    pub trade_quantity_input: String,
    /// The screen last on screen in each hub that `HubKind::remembers`,
    /// indexed by `Hub::slot`, so `b` and `i` reopen where the player left
    /// off. `None` until a hub has been opened, which lands on its first
    /// page.
    pub(crate) hub_last: [Option<(HubPageKey, Mode)>; Hub::ALL.len()],
    /// The Sites page and tab a launched site screen (market, board, post
    /// picker, outpost take, route cargo) was opened from, so its Esc lands
    /// back on that exact tab (`App::leave_site_screen`). Cleared with
    /// `menu_origin` when the map is reached.
    pub(crate) site_return: Option<(HubPageKey, Mode)>,
    /// The command-page row that opened the screen the player is on, so Esc
    /// lands back with the highlight on it. Taken when the mode returns to a
    /// command page and cleared with `menu_origin`.
    pub(crate) command_return_row: Option<usize>,
    /// The category `Mode::Build` has open, or `None` on its top level.
    /// Cleared whenever the Deploy tab is entered, so the menu never reopens
    /// inside a category the player left by some other door.
    pub build_category: Option<feral_processes_engine::structures::StructureCategory>,
    /// The column half of `Mode::BaseStaff`'s cursor — `menu_selected` is
    /// the row half, shared with every other menu. A second field rather
    /// than widening `menu_selected` into a pair, since only this one
    /// screen has a column to point at; reset to 0 whenever `BaseStaff` is
    /// entered, `menu_selected`'s own rule.
    pub work_column: usize,
    /// The chunk at the middle of `Mode::WorldMap`'s grid. Set to the
    /// party's chunk on opening and moved by the arrows; not saved.
    pub world_map_center: (i32, i32),
    /// Whether `Mode::WorldMap`'s arrows drive the place list rather than
    /// pan the grid. Tab flips it; `open_world_map` clears it. Not saved.
    pub world_map_list_focused: bool,
}

impl Run {
    /// The only place a run's starting values are written. `save_path` is
    /// the slot its saves go to: `None` for a run that must touch no disk.
    ///
    /// The info tab opens on the side the party actually stands on rather
    /// than waiting for a crossing that, from this run's point of view,
    /// already happened before it existed.
    pub fn new(game: Game, save_path: Option<PathBuf>) -> Self {
        let on_base_floor = game.on_base_floor();
        Self {
            last_autosave_tick: game.current_tick(),
            current_save_path: save_path,
            history_written: false,
            watching: None,
            walk: None,
            drag_ticks_owed: 0,
            info_tab: InfoTab::for_floor(on_base_floor),
            last_on_base_floor: on_base_floor,
            realtime_ticks_carry: 0.0,
            reveal: BattleReveal::default(),
            pending_impacts: Vec::new(),
            compile_progress: None,
            compile_ticks_carry: 0.0,
            tactical_cursor: None,
            tactical_target: None,
            pending_tactical: None,
            pending_tactical_emulate: None,
            tactical_carry: 0.0,
            tactical_auto: false,
            pending_fuse_first: None,
            pending_fuse_second: None,
            fuse_name_input: String::new(),
            pending_rename: None,
            rename_input: String::new(),
            pending_routine_holder: None,
            pending_refactor_target: None,
            pending_develop_target: None,
            pending_extract_program: None,
            pending_extract_index: None,
            pending_field_routine: None,
            field_cursor: None,
            pending_breed_bay: None,
            pending_breed_first: None,
            pending_breed_second: None,
            pending_manifest: None,
            manifest_tab: ManifestTab::default(),
            pending_structure_manifest: None,
            pending_description: None,
            pending_notification: None,
            pending_level_up: None,
            last_level_up: None,
            level_up_origin: LevelUpOrigin::default(),
            stat_allocation: None,
            allocation_duel: None,
            perk_previews: Vec::new(),
            pending_perk_report: None,
            ending_screens: Vec::new(),
            ending_page: 0,
            allocation_origin: AllocationOrigin::default(),
            manifest_origin: ManifestOrigin::default(),
            allocation_spent: Default::default(),
            pending_structure: None,
            pending_trap: None,
            pending_build: None,
            pending_post_structure: None,
            pending_remove_structure: None,
            excavate_cursor: None,
            excavate_anchor: None,
            excavate_brush: None,
            excavate_plot: false,
            pending_plot: None,
            pending_battle_action: None,
            pending_party_attack: false,
            pending_special_ability: None,
            pending_inventory_item: None,
            mod_copy: None,
            refit_copy: None,
            pending_inspect: None,
            pending_swap_slot: None,
            pending_swap_target: None,
            pending_equip_program: None,
            pending_memory_program: None,
            memories_origin: Mode::Companion,
            memories_return_row: 0,
            pending_erase: None,
            erase_quantity_input: String::new(),
            pending_downed_program_index: None,
            pending_settlement: None,
            pending_outpost: None,
            outpost_name: TextField::default(),
            basket_rows: Vec::new(),
            basket_amounts: Vec::new(),
            basket_room: None,
            transfer_source: TransferSource::Base(TransferAt::PackOnly),
            basket_rack_room: 0,
            depot_filter: None,
            rig_tool: None,
            machine_recipe: None,
            splice_rig: None,
            siphon: None,
            routine_draft: RoutineDraft::default(),
            design_draft: DesignDraft::default(),
            caravan_amounts: Vec::new(),
            settlement_amounts: Vec::new(),
            pending_dispatch_site: None,
            dispatch_squad: Vec::new(),
            pending_dispatch_destination: None,
            route_cargo_amounts: Vec::new(),
            route_standing: false,
            pending_craft: None,
            craft_quantity_input: String::new(),
            careful_craft: false,
            pending_order: None,
            order_quantity_input: String::new(),
            standing_order: false,
            pending_trade_structure: None,
            pending_trade_choice: None,
            trade_origin: TradeOrigin::Trader,
            pending_trade_program: None,
            trade_quantity_input: String::new(),
            hub_last: [const { None }; Hub::ALL.len()],
            site_return: None,
            command_return_row: None,
            build_category: None,
            work_column: 0,
            world_map_center: (0, 0),
            world_map_list_focused: false,
            game,
        }
    }
}

/// `App::game` over just the `run` field, for a caller that also holds
/// another field of `App`: borrowing `self.run` directly leaves the others
/// free, where a method on `App` borrows all of it.
pub(crate) fn game_of(run: &Option<Run>) -> Option<&Game> {
    run.as_ref().map(|run| &run.game)
}

/// `game_of`'s mutable twin.
pub(crate) fn game_of_mut(run: &mut Option<Run>) -> Option<&mut Game> {
    run.as_mut().map(|run| &mut run.game)
}
