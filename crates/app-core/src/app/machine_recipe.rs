//! The recipe menu: what the Extractor, Factory, Assembler or Printer
//! beside the party makes.
//!
//! A tab of a BESIDE YOU entry in `i` (`app/structure_hub.rs`) on a machine, re-read
//! on every key; the hub closes it the moment the machine stops being one
//! the player is standing at.
//!
//! Picking a row on an unset machine sets it at once. Picking one on a set
//! machine asks first (`Mode::MachineRecipeConfirm`), because a change
//! empties what the machine held.

use crate::*;

/// Which machine the screen is setting and what it last read of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineRecipeScreen {
    pub machine: Entity,
    pub view: MachineRecipeView,
    /// The row awaiting a yes or no while in `Mode::MachineRecipeConfirm`.
    pub pending: Option<ItemId>,
}

impl MachineRecipeScreen {
    /// The recipe list, or its confirm while a pick awaits its answer. The
    /// mode is read off `pending`, so the two cannot disagree.
    pub fn mode(&self) -> Mode {
        if self.pending.is_some() {
            Mode::MachineRecipeConfirm
        } else {
            Mode::MachineRecipe
        }
    }

    /// The question the confirm page asks, naming what the change empties.
    /// `None` when nothing is pending.
    pub fn confirm_prompt(&self) -> Option<String> {
        let pending = self.pending.as_ref()?;
        let item = self
            .view
            .rows
            .iter()
            .find(|r| &r.item == pending)
            .map_or_else(|| pending.to_string(), |r| r.name.clone());
        let mut prompt = format!("Switch the {} to {}?", self.view.name, item);
        if self.view.held > 0 {
            prompt.push_str(&format!(
                " It empties {} units to the Depots or the floor beside it.",
                self.view.held
            ));
        }
        Some(prompt)
    }
}

impl App {
    /// Opens the recipe menu on one adjacent machine, the hub's Recipe page.
    /// `false` when the machine is gone, leaving the screen unopened.
    pub(crate) fn open_machine_recipe_for(&mut self, machine: Entity) -> bool {
        let Some(view) = self.game().and_then(|g| g.machine_recipe_view(machine)) else {
            return false;
        };
        self.enter(ScreenState::MachineRecipe(MachineRecipeScreen {
            machine,
            view,
            pending: None,
        }));
        self.menu_selected = 0;
        true
    }

    /// Re-reads the open machine into the screen in place, a pending pick
    /// kept, answering it while the machine is still there. A machine that
    /// has gone leaves the last read up until the hub's refresh closes the
    /// page.
    fn revalidate_machine_recipe(&mut self) -> Option<Entity> {
        let machine = self.place.machine_recipe()?.machine;
        let view = self.game()?.machine_recipe_view(machine)?;
        self.place.machine_recipe_mut()?.view = view;
        Some(machine)
    }

    pub(crate) fn handle_machine_recipe_key(&mut self, key: GameKey) {
        let Some(machine) = self.revalidate_machine_recipe() else {
            return;
        };
        let rows = self.place.machine_recipe().map_or(0, |s| s.view.rows.len());
        match key {
            GameKey::Up | GameKey::Down | GameKey::PageUp | GameKey::PageDown => {
                self.scroll(key, rows)
            }
            GameKey::Enter => self.pick_machine_recipe(machine),
            key => {
                if let Some(idx) = self.selected_index(key, rows) {
                    self.menu_selected = idx;
                    self.pick_machine_recipe(machine);
                }
            }
        }
    }

    fn pick_machine_recipe(&mut self, machine: Entity) {
        let Some(screen) = self.place.machine_recipe() else {
            return;
        };
        let Some(row) = screen.view.rows.get(self.menu_selected) else {
            return;
        };
        let item = row.item.clone();
        if screen.view.current.is_none() {
            self.apply_machine_recipe(machine, &item);
        } else {
            if let Some(screen) = self.place.machine_recipe_mut() {
                screen.pending = Some(item);
            }
            // A pending pick is what makes this the confirm screen.
            self.place.resync();
            // The confirm's two rows are picked from the top, and a cursor
            // left on a deep recipe row would sit past them.
            self.menu_selected = 0;
        }
    }

    fn apply_machine_recipe(&mut self, machine: Entity, item: &ItemId) {
        let Some(game) = self.game_mut() else {
            return;
        };
        let outcome = game.set_machine_recipe(machine, item);
        self.report(outcome);
        if let Some(screen) = self.place.machine_recipe_mut() {
            screen.pending = None;
        }
        self.place.resync();
        self.revalidate_machine_recipe();
        self.after_tick();
    }

    pub(crate) fn handle_machine_recipe_confirm_key(&mut self, key: GameKey) {
        let Some(machine) = self.revalidate_machine_recipe() else {
            return;
        };
        let Some(item) = self.place.machine_recipe().and_then(|s| s.pending.clone()) else {
            return;
        };
        if key == GameKey::Esc {
            self.decline_machine_recipe();
            return;
        }
        match self.yes_no(key) {
            Some(true) => self.apply_machine_recipe(machine, &item),
            Some(false) => self.decline_machine_recipe(),
            None => {}
        }
    }

    fn decline_machine_recipe(&mut self) {
        if let Some(screen) = self.place.machine_recipe_mut() {
            let asked = screen.pending.take();
            self.menu_selected = asked
                .and_then(|item| screen.view.rows.iter().position(|r| r.item == item))
                .unwrap_or(0);
        }
        self.place.resync();
    }
}
