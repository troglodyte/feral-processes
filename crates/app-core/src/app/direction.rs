//! `Mode::Direction`: aiming at one of the four neighbouring tiles. What the
//! aim is for is the screen's state, so the four prompts (place a structure,
//! place a trap, demolish, examine) are one screen the table cannot tell apart.

use crate::*;
use feral_processes_engine::items::ItemId;

/// What a direction is for, with what it needs to carry out.
#[derive(Clone, Debug)]
pub enum DirectionScreen {
    /// Place the structure kind (a def id) that way. The build menu's row is
    /// off screen by then, so the painter names it from here.
    Build { structure: String },
    /// Place a trapping item that way.
    Trap { item: ItemId },
    /// Demolish whatever stands that way.
    Remove,
    /// Describe whatever lies that way.
    Inspect,
}

impl App {
    /// Esc is the same for every purpose: back to where the prompt was
    /// opened from. Nothing was spent, so the state goes with the screen.
    pub(crate) fn handle_direction_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(direction) = self.place.direction().cloned() else {
            return;
        };
        match direction {
            DirectionScreen::Build { structure } => self.handle_build_direction_key(structure, key),
            DirectionScreen::Trap { item } => self.handle_trap_direction_key(item, key),
            DirectionScreen::Remove => self.handle_remove_direction_key(key),
            DirectionScreen::Inspect => self.handle_inspect_direction_key(key),
        }
    }
}
