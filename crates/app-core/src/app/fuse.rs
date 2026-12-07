//! Fusing two tamed programs: pick the first (`Mode::Fuse`, which holds
//! nothing), pick the second, then name the result. The second and third
//! pages hold the picks so far, and Esc steps back one page with the earlier
//! picks still in place.

use crate::*;

/// What the second and third fuse pages hold: the first parent, then the
/// second once picked, and the name typed so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FuseScreen {
    pub first: Entity,
    pub second: Option<Entity>,
    pub name: String,
}

impl FuseScreen {
    pub fn mode(&self) -> Mode {
        if self.second.is_some() {
            Mode::FuseName
        } else {
            Mode::FuseSecond
        }
    }
}

impl App {
    /// Picks the first of two tamed programs to fuse together. Draws from
    /// the whole roster rather than what's within `MENU_SCAN_RADIUS`:
    /// `Game::fuse_companions` has no distance requirement, so scanning by
    /// distance only hid programs left working across the map.
    pub(crate) fn handle_fuse_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let candidates = game.owned_pets();
        if let Some(idx) = self.selected_index(key, candidates.len()) {
            self.enter(ScreenState::Fuse(FuseScreen {
                first: candidates[idx].entity,
                second: None,
                name: String::new(),
            }));
        }
    }

    /// Picks the second program to fuse with the one from `handle_fuse_key`,
    /// then goes on to name the result.
    pub(crate) fn handle_fuse_second_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(first) = self.place.fuse().map(|s| s.first) else {
            return;
        };
        let Some(game) = self.game_mut() else { return };
        let candidates: Vec<_> = game
            .owned_pets()
            .into_iter()
            .filter(|p| p.entity != first)
            .collect();
        if let Some(idx) = self.selected_index(key, candidates.len()) {
            if let Some(screen) = self.place.fuse_mut() {
                screen.second = Some(candidates[idx].entity);
                screen.name.clear();
            }
            self.place.resync();
        }
    }

    /// Types a name (up to `feral_processes_engine::MAX_CUSTOM_NAME_LEN`
    /// characters) for the program that'll result from fusing the two
    /// picks; Enter runs the fusion (blank keeps the default species name).
    /// Esc backs up one step to re-pick the second program, rather than
    /// aborting the whole fusion — the first pick is still good.
    pub(crate) fn handle_fuse_name_key(&mut self, key: GameKey) {
        let Some(screen) = self.place.fuse_mut() else {
            return;
        };
        match key {
            GameKey::Esc => {
                screen.second = None;
                screen.name.clear();
                self.place.resync();
            }
            GameKey::Backspace => {
                screen.name.pop();
            }
            GameKey::Char(c)
                if !c.is_control()
                    && screen.name.chars().count()
                        < feral_processes_engine::MAX_CUSTOM_NAME_LEN =>
            {
                screen.name.push(c);
            }
            GameKey::Enter => {
                let Some(second) = screen.second else { return };
                let first = screen.first;
                let name = Some(screen.name.clone()).filter(|name| !name.is_empty());
                let Some(game) = self.game_mut() else { return };
                let outcome = game.fuse_companions(first, second, name);
                self.report(outcome);
                self.go(Mode::Playing);
            }
            _ => {}
        }
    }
}
