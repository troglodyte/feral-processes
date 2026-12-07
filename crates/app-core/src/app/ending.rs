//! The Basin Exit's confirmation and the ending pages that follow it.

use crate::*;
use feral_processes_engine::story::EndingScreen;

/// `Mode::Ending`: the pages, fetched once at the escape, and the one on
/// show.
#[derive(Clone, Debug)]
pub struct EndingPages {
    pub screens: Vec<EndingScreen>,
    pub page: usize,
}

impl App {
    /// Takes the engine's "stepped onto the exit" flag and, if it was set,
    /// opens `Mode::BasinExitConfirm`. Returns whether it did, so the caller
    /// skips the rest of its after-step bookkeeping for a step that did not
    /// happen. Drops any queued walk: the player was stopped by a question
    /// and should not march on through it when it is answered.
    pub(crate) fn open_basin_exit_prompt(&mut self) -> bool {
        let asked = self
            .game_mut()
            .is_some_and(|game| game.take_basin_exit_prompt());
        if asked {
            self.end_walk();
            self.status_line = None;
            self.menu_selected = 0;
            self.go(Mode::BasinExitConfirm);
        }
        asked
    }

    /// `y` leaves the Basin and opens the ending; `n` and Esc stay. The
    /// row-selector shape of every other yes/no popup.
    pub(crate) fn handle_basin_exit_confirm_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.go(Mode::Playing);
            return;
        }
        match self.yes_no(key) {
            Some(true) => self.escape_basin(),
            Some(false) => self.go(Mode::Playing),
            _ => {}
        }
    }

    /// The one opener of the ending pages. A refusal (the engine re-checks
    /// the gate) lands on the map's status line.
    fn escape_basin(&mut self) {
        let Some(game) = self.game_mut() else { return };
        match game.escape_basin() {
            Ok(()) => {
                let screens = game.ending_screens();
                self.bank_run_score();
                self.seal_run();
                self.enter(ScreenState::Ending(EndingPages { screens, page: 0 }));
            }
            Err(why) => {
                self.status_line = Some(why);
                self.go(Mode::Playing);
            }
        }
    }

    /// Enter or Right turns the page forward, Left back; Esc, or Enter on
    /// the last page, resumes play.
    pub(crate) fn handle_ending_key(&mut self, key: GameKey) {
        match key {
            GameKey::Enter | GameKey::Right => {
                let Some(ending) = self.place.ending_mut() else {
                    return;
                };
                if ending.page + 1 < ending.screens.len() {
                    ending.page += 1;
                } else {
                    self.go(Mode::Escaped);
                }
            }
            GameKey::Left => {
                if let Some(ending) = self.place.ending_mut() {
                    ending.page = ending.page.saturating_sub(1);
                }
            }
            GameKey::Esc => self.go(Mode::Escaped),
            _ => {}
        }
    }

    /// Enter or Esc leaves the score card for the map.
    pub(crate) fn handle_escaped_key(&mut self, key: GameKey) {
        if matches!(key, GameKey::Enter | GameKey::Esc) {
            self.go(Mode::Playing);
            // The escape's own achievement is waiting in the queue.
            self.show_next_notification();
        }
    }
}
