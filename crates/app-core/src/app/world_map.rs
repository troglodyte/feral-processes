//! `Mode::WorldMap` — the surface at chunk scale. Every figure on it comes
//! from `Game::world_map`; this file holds only the pan centre, the row
//! cursor, which of the two the arrows drive, and the compass key.

use crate::*;

impl App {
    /// The view the screen draws, at the pan centre and the shared radius.
    pub fn world_map(&mut self) -> Option<WorldMapView> {
        let center = self.run.as_ref().map_or((0, 0), |run| run.world_map_center);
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
        if let Some(run) = &mut self.run {
            run.world_map_center = party;
        }
        self.menu_selected = 0;
        if let Some(run) = &mut self.run {
            run.world_map_list_focused = false;
        }
        self.mode = Mode::WorldMap;
    }

    pub(crate) fn handle_world_map_key(&mut self, key: GameKey) {
        match key {
            GameKey::Esc => self.close_screen(),
            GameKey::Tab => {
                if let Some(run) = &mut self.run {
                    run.world_map_list_focused = !run.world_map_list_focused;
                }
            }
            GameKey::Char('P') => {
                if let Some(v) = self.game_mut().and_then(|g| g.world_map((0, 0), 0)) {
                    if let Some(run) = &mut self.run {
                        run.world_map_center = v.party;
                    }
                }
            }
            GameKey::Char('C') => {
                let marks = self.world_map_marks();
                if let Some(mark) = marks.get(self.menu_selected) {
                    self.steer_compass_at(mark);
                }
            }
            GameKey::Up | GameKey::Down | GameKey::PageUp | GameKey::PageDown
                if self
                    .run
                    .as_ref()
                    .is_some_and(|run| run.world_map_list_focused) =>
            {
                // Enter is deliberately inert: the list only points, and `C`
                // acts on the point.
                let len = self.world_map_marks().len();
                self.scroll(key, len);
            }
            GameKey::Left | GameKey::Right | GameKey::Up | GameKey::Down => {
                if let Some(run) = &mut self.run {
                    match key {
                        GameKey::Left => run.world_map_center.0 -= 1,
                        GameKey::Right => run.world_map_center.0 += 1,
                        GameKey::Up => run.world_map_center.1 -= 1,
                        _ => run.world_map_center.1 += 1,
                    }
                }
            }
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
            if let Some(run) = &mut self.run {
                run.world_map_list_focused = true;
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
