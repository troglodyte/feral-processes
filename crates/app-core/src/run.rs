//! The state that belongs to one run.
//!
//! `App` holds `run: Option<Run>`, so leaving a run or installing another
//! drops everything here at once. A field lives in `Run` when a stale value
//! would be wrong in the next run (ADR 0013); session state such as
//! preferences, menus and paths stays on `App`.

use std::path::PathBuf;

use feral_processes_engine::{Entity, Game};

use crate::app::travel::Walk;
use crate::{BattleReveal, Impact, InfoTab};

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
