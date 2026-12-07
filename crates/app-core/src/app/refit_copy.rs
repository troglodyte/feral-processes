//! The Refit Bench view: one copy's condition and the bench's reserve. It
//! only reads; the bench mends on its own while the player stands by it.

use crate::*;

impl App {
    /// Esc leaves; every other key is ignored.
    pub(crate) fn handle_refit_copy_key(&mut self, key: GameKey) {
        if key == GameKey::Esc || self.run.as_ref().is_none_or(|run| run.refit_copy.is_none()) {
            if let Some(run) = &mut self.run {
                run.refit_copy = None;
            }
            self.mode = Mode::Inventory;
        }
    }
}
