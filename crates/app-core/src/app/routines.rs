//! The routine panel — installing and popping out abilities — and the
//! three-page extraction flow.

use crate::*;

/// The routine panel for one holder (the player or a program): its slots, or
/// while `installing` the picker for a built routine to write into a slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoutinesScreen {
    pub holder: Entity,
    pub installing: bool,
}

impl RoutinesScreen {
    pub fn mode(&self) -> Mode {
        if self.installing {
            Mode::RoutineInstall
        } else {
            Mode::Routines
        }
    }
}

/// An extraction in progress: the program picked, and once a routine is
/// picked the index awaiting confirmation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtractScreen {
    pub program: Entity,
    pub index: Option<usize>,
}

impl ExtractScreen {
    pub fn mode(&self) -> Mode {
        if self.index.is_some() {
            Mode::ExtractConfirm
        } else {
            Mode::ExtractPick
        }
    }
}

impl App {
    pub(crate) fn handle_routine_target_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let holders = game.routine_holders();
        if let Some(idx) = self.selected_index(key, holders.len()) {
            self.enter(ScreenState::Routines(RoutinesScreen {
                holder: holders[idx].entity,
                installing: false,
            }));
        }
    }

    pub(crate) fn handle_routines_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.go(Mode::RoutineTarget);
            return;
        }
        let Some(entity) = self.place.routines().map(|s| s.holder) else {
            return;
        };
        // Collecting through `as_ref().map` ends the borrow here —
        // `selected_index` needs `&mut self` (see `handle_research_key`).
        let Some(slots) = self.game().map(|g| g.routine_view(entity)) else {
            return;
        };
        let Some(idx) = self.selected_index(key, slots.len()) else {
            return;
        };
        let Some(game) = self.game_mut() else { return };
        if slots[idx].ability.is_some() {
            let outcome = game.uninstall_routine(entity, idx);
            self.report(outcome);
            return;
        }
        self.set_installing(true);
    }

    fn set_installing(&mut self, installing: bool) {
        if let Some(screen) = self.place.routines_mut() {
            screen.installing = installing;
        }
        self.place.resync();
    }

    /// Writes a built routine into the slot chosen in `Mode::Routines`.
    /// Only unslotted built routines are listed; they are made at the
    /// Workbench, so there is nothing to detour to from here.
    pub(crate) fn handle_routine_install_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.set_installing(false);
            return;
        }
        let Some(entity) = self.place.routines().map(|s| s.holder) else {
            return;
        };
        let Some(built) = self.game().map(|g| g.built_routine_rows()) else {
            return;
        };
        if let Some(idx) = self.selected_index(key, built.len()) {
            let id = built[idx].id.clone();
            let Some(game) = self.game_mut() else { return };
            let outcome = game.install_built(entity, &id);
            self.report(outcome);
            self.set_installing(false);
        }
    }

    pub(crate) fn handle_extract_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let programs = game.owned_pets();
        if let Some(idx) = self.selected_index(key, programs.len()) {
            self.enter(ScreenState::Extract(ExtractScreen {
                program: programs[idx].entity,
                index: None,
            }));
        }
    }

    pub(crate) fn handle_extract_pick_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.go(Mode::Extract);
            return;
        }
        let Some(program) = self.place.extract().map(|s| s.program) else {
            return;
        };
        let Some(game) = self.game() else { return };
        let offered = game.extractable_routines(program);
        if let Some(idx) = self.selected_index(key, offered.len()) {
            if let Some(screen) = self.place.extract_mut() {
                screen.index = Some(idx);
            }
            self.place.resync();
        }
    }

    /// `y`, or Enter on Yes, destroys the program; `n`, Esc, or Enter on the
    /// default No back out, and any other key leaves the question standing.
    /// The last stop before an irreversible act, so it opens on No.
    pub(crate) fn handle_extract_confirm_key(&mut self, key: GameKey) {
        let Some((program, index)) = self
            .place
            .extract()
            .and_then(|s| s.index.map(|index| (s.program, index)))
        else {
            return;
        };
        let confirmed = match key {
            GameKey::Esc => Some(false),
            _ => self.yes_no(key),
        };
        match confirmed {
            None => return,
            Some(false) => {
                if let Some(screen) = self.place.extract_mut() {
                    screen.index = None;
                }
                self.place.resync();
                return;
            }
            Some(true) => {}
        }
        self.go(Mode::Playing);
        let Some(game) = self.game_mut() else { return };
        let outcome = game.extract_routine(program, index);
        self.report(outcome);
    }
}
