//! `Mode::WorldMap` — the surface at chunk scale. Every figure on it comes
//! from `Game::world_map`; this file holds only the pan centre, which of the
//! two the arrows drive, and the compass key (the row cursor is the shared
//! `menu_selected`).

use crate::*;

/// What `Mode::WorldMap` holds. Both fields start fresh on every opening (the
/// centre on the party's chunk, the arrows on the grid), so nothing here is
/// read on a later visit and nothing outlives the screen.
#[derive(Clone, Debug)]
pub struct WorldMapScreen {
    /// The chunk at the middle of the grid. Moved by the arrows; not saved.
    pub center: (i32, i32),
    /// Whether the arrows drive the place list rather than pan the grid. Tab
    /// flips it.
    pub list_focused: bool,
}

impl App {
    /// The view the screen draws, at the pan centre and the shared radius.
    /// `None` off the screen.
    pub fn world_map(&mut self) -> Option<WorldMapView> {
        let center = self.place.world_map_screen()?.center;
        self.game_mut()?.world_map(center, WORLD_MAP_VIEW_RADIUS)
    }

    /// The side list: `WorldMapView::marks`, which the engine already hands
    /// over nearest the party first. Gui and the key handler both read it,
    /// so a row index means the same mark in each.
    pub fn world_map_marks(&mut self) -> Vec<WorldMapMark> {
        self.world_map().map(|v| v.marks).unwrap_or_default()
    }

    pub(crate) fn open_world_map(&mut self) {
        let Some(party) = self
            .game_mut()
            .and_then(|g| g.world_map((0, 0), 0))
            .map(|v| v.party)
        else {
            return;
        };
        self.menu_selected = 0;
        self.enter(ScreenState::WorldMap(WorldMapScreen {
            center: party,
            list_focused: false,
        }));
    }

    pub(crate) fn handle_world_map_key(&mut self, key: GameKey) {
        let Some(screen) = self.place.world_map_mut() else {
            return;
        };
        let list_focused = screen.list_focused;
        match key {
            GameKey::Esc => self.close_screen(),
            GameKey::Tab => screen.list_focused = !screen.list_focused,
            GameKey::Char('P') => {
                if let Some(v) = self.game_mut().and_then(|g| g.world_map((0, 0), 0))
                    && let Some(screen) = self.place.world_map_mut()
                {
                    screen.center = v.party;
                }
            }
            GameKey::Char('C') => {
                let marks = self.world_map_marks();
                if let Some(mark) = marks.get(self.menu_selected) {
                    self.steer_compass_at(mark);
                }
            }
            GameKey::Up | GameKey::Down | GameKey::PageUp | GameKey::PageDown if list_focused => {
                // Enter is deliberately inert: the list only points, and `C`
                // acts on the point.
                let len = self.world_map_marks().len();
                self.scroll(key, len);
            }
            GameKey::Left | GameKey::Right | GameKey::Up | GameKey::Down => match key {
                GameKey::Left => screen.center.0 -= 1,
                GameKey::Right => screen.center.0 += 1,
                GameKey::Up => screen.center.1 -= 1,
                _ => screen.center.1 += 1,
            },
            _ => {}
        }
    }

    /// A click on the grid: selects a mark on `chunk`. Two marks can share a
    /// chunk (a nest beside home), so a click on the chunk already selected
    /// steps to its next mark rather than doing nothing. A chunk with no
    /// mark leaves the selection alone.
    pub fn pick_world_map_chunk(&mut self, chunk: (i32, i32)) {
        let on_chunk: Vec<usize> = self
            .world_map_marks()
            .iter()
            .enumerate()
            .filter(|(_, m)| m.chunk == chunk)
            .map(|(i, _)| i)
            .collect();
        let next = on_chunk
            .iter()
            .position(|&i| i == self.menu_selected)
            .map_or(0, |at| (at + 1) % on_chunk.len());
        if let Some(&idx) = on_chunk.get(next) {
            self.menu_selected = idx;
        }
    }

    /// A click on the side list. An index past the list is ignored: the gui
    /// sizes its rows off the same list, but a stale frame must not be able
    /// to select nothing. It also hands the list focus, since the list only
    /// draws a highlight while it has it.
    pub fn pick_world_map_row(&mut self, index: usize) {
        if index < self.world_map_marks().len() {
            self.menu_selected = index;
            if let Some(screen) = self.place.world_map_mut() {
                screen.list_focused = true;
            }
        }
    }

    /// Points the compass at `mark`, or refuses when the mark is map-only.
    /// The refusal is a row fragment, `ability_unavailable`'s convention.
    pub(crate) fn steer_compass_at(&mut self, mark: &WorldMapMark) {
        let Some(target) = mark.target.clone() else {
            self.refuse("a nest is not a destination");
            return;
        };
        if let Some(game) = self.game_mut() {
            game.set_compass_bearing(Some(target));
        }
        self.status_line = None;
    }
}
