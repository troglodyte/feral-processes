//! The Splice Rig's screen: build an implant into the player, or cut one out.
//!
//! A tab of a BESIDE YOU entry in `i` (`app/structure_hub.rs`) on a Splice Rig. One list, the installed implants
//! first and then the implant items in the pack, so a single highlight
//! covers either; the verbs are uppercase (`[I]` install, `[R]` remove).
//!
//! Splicing past the Load cap is allowed — rejection is its price — so that
//! install asks first, as a state of this screen rather than a `Mode` of its
//! own: it is one question about one row, and a mode would owe a row in every
//! exhaustive list for it.

use crate::run::game_of_mut;
use crate::*;
use feral_processes_engine::ImplantView;
use feral_processes_engine::implants::ImplantId;
use feral_processes_engine::items::ItemId;

/// The screen's cached read of the player's implants, and the install it is
/// waiting on a yes for.
#[derive(Clone, Debug, PartialEq)]
pub struct SpliceRigScreen {
    pub view: ImplantView,
    /// The overloading install awaiting `[Y]`, if one has been asked for.
    pub confirm: Option<ItemId>,
}

impl SpliceRigScreen {
    /// How many rows the one list has: installed, then installable.
    pub fn rows(&self) -> usize {
        self.view.installed.len() + self.view.installable.len()
    }
}

impl App {
    /// Opens the screen, the hub's Splice page. The implants are the
    /// player's own, so the page needs no rig handle.
    pub(crate) fn open_splice_rig(&mut self) {
        let Some(run) = &mut self.run else {
            return;
        };
        run.splice_rig = Some(SpliceRigScreen {
            view: run.game.implant_view(),
            confirm: None,
        });
        self.menu_selected = 0;
        self.mode = Mode::SpliceRig;
    }

    fn refresh_splice_rig(&mut self) {
        let Some(run) = &mut self.run else {
            return;
        };
        if let Some(screen) = run.splice_rig.as_mut() {
            screen.view = run.game.implant_view();
            screen.confirm = None;
        }
        let rows = run.splice_rig.as_ref().map_or(0, SpliceRigScreen::rows);
        self.menu_selected = self.menu_selected.min(rows.saturating_sub(1));
    }

    pub(crate) fn handle_splice_rig_key(&mut self, key: GameKey) {
        let Some(screen) = self.run.as_ref().and_then(|run| run.splice_rig.as_ref()) else {
            return;
        };
        if let Some(item) = screen.confirm.clone() {
            match key {
                GameKey::Char('Y') => self.install_splice_item(&item),
                GameKey::Esc | GameKey::Char('N') => {
                    if let Some(screen) = self.run.as_mut().and_then(|run| run.splice_rig.as_mut())
                    {
                        screen.confirm = None;
                    }
                }
                _ => {}
            }
            return;
        }
        let rows = screen.rows();
        match key {
            GameKey::Up | GameKey::Down | GameKey::PageUp | GameKey::PageDown => {
                self.scroll(key, rows)
            }
            GameKey::Enter => match self.selected_splice_row() {
                Some(SpliceRow::Installed(id)) => self.remove_splice_implant(&id),
                Some(SpliceRow::Installable(item)) => self.begin_splice_install(item),
                None => {}
            },
            GameKey::Char('I') => {
                if let Some(SpliceRow::Installable(item)) = self.selected_splice_row() {
                    self.begin_splice_install(item);
                } else {
                    self.refuse("Pick an implant from your pack to install.");
                }
            }
            GameKey::Char('R') => {
                if let Some(SpliceRow::Installed(id)) = self.selected_splice_row() {
                    self.remove_splice_implant(&id);
                } else {
                    self.refuse("Pick an installed implant to remove.");
                }
            }
            key => {
                if let Some(idx) = self.selected_index(key, rows) {
                    self.menu_selected = idx;
                }
            }
        }
    }

    fn selected_splice_row(&self) -> Option<SpliceRow> {
        let view = &self
            .run
            .as_ref()
            .and_then(|run| run.splice_rig.as_ref())?
            .view;
        let at = self.menu_selected;
        match view.installed.get(at) {
            Some(row) => Some(SpliceRow::Installed(row.id.clone())),
            None => view
                .installable
                .get(at - view.installed.len())
                .map(|row| SpliceRow::Installable(row.item.clone())),
        }
    }

    /// Installs straight away, or asks first when the Load would pass the
    /// cap. The question is only for the player's own sake: the engine
    /// allows it either way.
    fn begin_splice_install(&mut self, item: ItemId) {
        let Some(screen) = self.run.as_mut().and_then(|run| run.splice_rig.as_mut()) else {
            return;
        };
        let load = screen
            .view
            .installable
            .iter()
            .find(|row| row.item == item)
            .map_or(0, |row| row.load);
        if screen.view.load + load > screen.view.cap {
            screen.confirm = Some(item);
        } else {
            self.install_splice_item(&item);
        }
    }

    fn install_splice_item(&mut self, item: &ItemId) {
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let outcome = game.install_implant(item);
        self.report(outcome);
        self.refresh_splice_rig();
        self.after_tick();
    }

    fn remove_splice_implant(&mut self, id: &ImplantId) {
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let outcome = game.remove_implant(id);
        self.report(outcome);
        self.refresh_splice_rig();
        self.after_tick();
    }
}

enum SpliceRow {
    Installed(ImplantId),
    Installable(ItemId),
}
