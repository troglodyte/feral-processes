//! The Mod Bench screens: stripping and fitting affixes on one copy.

use crate::*;

/// What the Mod Bench holds: the copy being edited, re-keyed from the copy
/// each apply or strip hands back (a modded copy is a different ledger key
/// from the one the screen was opened on), and whether the affix picker is
/// open over the slot list. The picker holds its parent's copy, so Esc steps
/// back with it.
#[derive(Clone, Debug, PartialEq)]
pub struct ModCopyScreen {
    pub copy: GearCopy,
    pub picking: bool,
}

impl ModCopyScreen {
    pub fn new(copy: GearCopy) -> Self {
        Self {
            copy,
            picking: false,
        }
    }

    pub fn mode(&self) -> Mode {
        if self.picking {
            Mode::ModPickAffix
        } else {
            Mode::ModCopy
        }
    }
}

impl App {
    /// Slot rows: lowercase or a digit highlights one, `R` strips the
    /// highlighted affix, Enter on an empty slot opens the picker. Stripping
    /// is an uppercase action beside the row selectors, the rule every
    /// lettered list follows.
    pub(crate) fn handle_mod_copy_key(&mut self, key: GameKey) {
        let Some(copy) = self.place.mod_copy().map(|s| s.copy.clone()) else {
            return;
        };
        if key == GameKey::Esc {
            self.go(Mode::Inventory);
            return;
        }
        let Some(rows) = self.game().map(|g| mod_slot_rows(g, &copy)) else {
            return;
        };
        // Enter is the one key `selected_index` resolves to a row, and here
        // it is an action on the highlighted row, not a selection.
        if key != GameKey::Enter
            && let Some(i) = self.selected_index(key, rows.len())
        {
            self.menu_selected = i;
            return;
        }
        let row = rows.get(self.menu_selected).cloned().flatten();
        match (key, row) {
            (GameKey::Char('R'), Some(affix)) => {
                let Some(game) = self.game_mut() else { return };
                let outcome = game.remove_affix(&copy, &affix);
                // An over-cap copy loses a row when stripped, so the
                // highlight may now sit past the end of the list.
                if let Ok((stripped, _)) = &outcome {
                    let left = mod_slot_rows(game, stripped).len();
                    self.menu_selected = self.menu_selected.min(left.saturating_sub(1));
                }
                self.finish_mod(outcome);
            }
            (GameKey::Char('R'), None) => self.refuse("That slot is empty."),
            (GameKey::Enter, None) => {
                self.status_line = None;
                if let Some(screen) = self.place.mod_copy_mut() {
                    screen.picking = true;
                }
                self.place.resync();
            }
            (GameKey::Enter, Some(_)) => self.refuse("That slot is full — press R to strip it."),
            _ => {}
        }
    }

    /// Picker rows apply on select; a refusal (no free slot, can't pay)
    /// stays on the picker's status line so the player can pick differently.
    pub(crate) fn handle_mod_pick_affix_key(&mut self, key: GameKey) {
        let Some(copy) = self.place.mod_copy().map(|s| s.copy.clone()) else {
            return;
        };
        if key == GameKey::Esc {
            if let Some(screen) = self.place.mod_copy_mut() {
                screen.picking = false;
            }
            self.place.resync();
            return;
        }
        let Some(affixes) = self.game().map(|g| g.appliable_affixes(&copy)) else {
            return;
        };
        let Some(affix) = self
            .selected_index(key, affixes.len())
            .map(|i| affixes[i].clone())
        else {
            return;
        };
        let Some(game) = self.game_mut() else { return };
        let outcome = game.apply_affix(&copy, &affix);
        self.finish_mod(outcome);
    }

    /// Follows the re-keyed copy on success and lands on the slot list; a
    /// refusal goes to the status line and stays where it was. Success
    /// clears the line, as `report` does: the popup draws it in the refusal
    /// colour, and the engine has already logged the sentence.
    fn finish_mod(&mut self, outcome: Result<(GearCopy, String), String>) {
        match outcome {
            Ok((copy, _)) => {
                self.status_line = None;
                self.place
                    .enter(ScreenState::ModCopy(ModCopyScreen::new(copy)));
            }
            Err(e) => self.refuse(e),
        }
    }
}
