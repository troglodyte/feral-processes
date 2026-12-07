//! The state that belongs to one run.
//!
//! `App` holds `run: Option<Run>`, so leaving a run or installing another
//! drops everything here at once. A field lives in `Run` when a stale value
//! would be wrong in the next run (ADR 0013); session state such as
//! preferences, menus and paths stays on `App`.

use feral_processes_engine::Game;

/// One run: the `Game` and whatever app-core keeps about playing it.
pub struct Run {
    pub game: Game,
}

impl Run {
    /// The only place a run's starting values are written.
    pub fn new(game: Game) -> Self {
        Self { game }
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
