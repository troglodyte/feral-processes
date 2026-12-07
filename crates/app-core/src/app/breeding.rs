//! The three-page breeding flow: first parent, second parent, then the
//! confirm that spends a seed. Its first page is a hub page in two places —
//! a bay's Breed page in the `[c]` hub, and the base report's Breed page
//! once a bay stands — and a bay's sheet (`x`) opens the latter with `B`.
//! Confirming reserves the slot and sends both parents to the bay; the child
//! starts once they have been there together.

use crate::*;
use feral_processes_engine::breeding::BreedRefusal;

/// What the breeding pages hold: the bay a sheet or the `[c]` hub named
/// (`None` on the base report, where the engine picks one), and the parents
/// picked so far. A child page holds its parent's picks, so Esc steps back
/// with them still in place.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BreedScreen {
    pub bay: Option<Entity>,
    pub first: Option<Entity>,
    pub second: Option<Entity>,
}

impl BreedScreen {
    /// Opens on a bay's first page.
    pub fn at_bay(bay: Entity) -> Self {
        Self {
            bay: Some(bay),
            ..Self::default()
        }
    }

    pub fn mode(&self) -> Mode {
        match (self.first, self.second) {
            (None, _) => Mode::Breed,
            (Some(_), None) => Mode::BreedSecond,
            (Some(_), Some(_)) => Mode::BreedConfirm,
        }
    }
}

impl App {
    /// The bay this breeding is for: the one a sheet or the `[c]` hub named,
    /// else, on the base report, the bay the engine picks for it.
    pub fn breeding_bay(&self) -> Option<Entity> {
        self.place.breed().and_then(|s| s.bay).or_else(|| {
            self.hub_for(Mode::Breed)
                .and(self.game())
                .and_then(|g| g.base_breeding_bay())
        })
    }

    /// Picks the first parent from the whole roster, as fusion does: the
    /// rows are every program, near the bay or not. One that cannot be a
    /// parent right now (resting, away from base, held) is a row like any
    /// other and refuses with the engine's reason, so the picker and
    /// `Game::breed` cannot disagree about who is ready.
    pub(crate) fn handle_breed_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.leave_breeding();
            return;
        }
        // A Breed page stays offered while its bay is full, so it says so on
        // the first pick rather than after both parents and the confirm.
        if key == GameKey::Enter
            && let Some(bay) = self.breeding_bay()
            && !self.game().is_some_and(|g| bay_has_room(g, bay))
        {
            self.refuse(BreedRefusal::NoFreeSlot.reason());
            return;
        }
        // Likewise a breed with no seed to spend: `Game::breed` would refuse
        // it only on the confirm page.
        if key == GameKey::Enter && self.game().is_some_and(|g| g.breeding_seeds_held() == 0) {
            self.refuse(BreedRefusal::NoSeed.reason());
            return;
        }
        if let Some(parent) = self.pick_parent(key, None) {
            let bay = self.place.breed().and_then(|s| s.bay);
            self.enter(ScreenState::Breed(BreedScreen {
                bay,
                first: Some(parent),
                second: None,
            }));
        }
    }

    /// Picks the second parent. Esc steps back to re-pick the first.
    pub(crate) fn handle_breed_second_key(&mut self, key: GameKey) {
        let Some(first) = self.place.breed().and_then(|s| s.first) else {
            return;
        };
        if key == GameKey::Esc {
            if let Some(screen) = self.place.breed_mut() {
                screen.first = None;
            }
            self.place.resync();
            self.status_line = None;
            return;
        }
        if let Some(parent) = self.pick_parent(key, Some(first))
            && let Some(screen) = self.place.breed_mut()
        {
            screen.second = Some(parent);
            self.place.resync();
        }
    }

    /// Enter runs the breeding. Esc steps back to re-pick the second parent.
    pub(crate) fn handle_breed_confirm_key(&mut self, key: GameKey) {
        let Some((first, second)) = self.place.breed().and_then(|s| s.first.zip(s.second)) else {
            return;
        };
        let Some(bay) = self.breeding_bay() else {
            self.leave_breeding();
            return;
        };
        match key {
            GameKey::Esc => {
                if let Some(screen) = self.place.breed_mut() {
                    screen.second = None;
                }
                self.place.resync();
                self.status_line = None;
            }
            GameKey::Enter => {
                let Some(game) = self.game_mut() else { return };
                match game.breed(first, second, bay) {
                    Ok(_) => {
                        self.status_line = None;
                        self.leave_breeding();
                    }
                    Err(refusal) => self.refuse(refusal.reason()),
                }
            }
            _ => {}
        }
    }

    /// The roster row `key` picks, minus `exclude`, or `None` — after
    /// saying why when that program cannot be a parent right now.
    fn pick_parent(&mut self, key: GameKey, exclude: Option<Entity>) -> Option<Entity> {
        let game = self.game_mut()?;
        let candidates: Vec<Entity> = game
            .owned_pets()
            .into_iter()
            .map(|p| p.entity)
            .filter(|e| Some(*e) != exclude)
            .collect();
        let idx = self.selected_index(key, candidates.len())?;
        let parent = candidates[idx];
        match self.game()?.breed_refusal(parent) {
            Some(refusal) => {
                self.refuse(refusal.reason());
                None
            }
            None => {
                self.status_line = None;
                Some(parent)
            }
        }
    }

    /// In the `[c]` hub, on to the bay's Info page, which shows the child
    /// hatching. On the base report, back to its Breed page, which shows the
    /// same. Outside both (no bay left standing), back to the map.
    fn leave_breeding(&mut self) {
        if let Some(bay) = self.held_structure() {
            self.enter_structure_page(bay, StructurePage::Info);
        } else if let Some((hub, page, _)) = self.hub_for(Mode::Breed) {
            let key = hub.kind().pages(self)[page].key;
            self.enter_hub_at(hub, key, Mode::Breed);
        } else {
            self.close_screen();
        }
    }
}

/// Whether `bay` has an empty slot to grow a child in.
pub(crate) fn bay_has_room(game: &Game, bay: Entity) -> bool {
    game.incubations(bay).iter().any(|i| i.child.is_none())
}
