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
