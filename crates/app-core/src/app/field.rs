//! Running a field routine outside battle — see `Game::field_routines`.

use crate::run::game_of_mut;
use crate::*;

impl App {
    /// Who a `OneAlly` field routine can be aimed at: you, then your active
    /// `Party` — `Game::field_routine_targets`, not the wider
    /// `Game::routine_holders` `Mode::RoutineTarget` uses. That wider list is
    /// every program you own regardless of location, but only the player and
    /// the party are ever ticked (`tick_field_buffs`); offering a benched
    /// program here used to let an invocation pay Power for a buff that ticked
    /// nowhere. `Game::run_field_routine` checks the same narrower set
    /// again on its own, so this is a UX narrowing, not the only guard.
    ///
    /// `routine` is the pending `field_routines` index, which is what lets a
    /// row say the invocation would displace a buff already running on that target.
    pub(crate) fn field_ally_options(&mut self, routine: usize) -> Vec<FieldRoutineTargetView> {
        game_of_mut(&mut self.run)
            .map(|g| g.field_routine_targets(routine))
            .unwrap_or_default()
    }

    /// Picks which installed field routine to run. A row that needs no
    /// second pick runs on the spot; one that does hands off to whichever
    /// picker its `FieldRoutinePick` names — the routine and its target are
    /// separate choices, same split `Mode::BattleSpecial` makes before
    /// `Mode::BattleAlly`.
    pub(crate) fn handle_field_routine_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let routines = game.field_routines();
        // Uppercase for the reason `toggle_party_member` is: a stray
        // lowercase letter must not flip a flag. Acts on the highlight and
        // leaves it where it is.
        if key == GameKey::Char('A') {
            self.toggle_auto_recast();
            return;
        }
        let Some(idx) = self.selected_index(key, routines.len()) else {
            return;
        };
        let row = &routines[idx];
        // The engine wrote the sentence, so this never has to guess which
        // need a routine spends or whether it needs open grid — see
        // `FieldRoutineView::unavailable`.
        if let Some(reason) = &row.unavailable {
            let line = format!("Can't run {} — {reason}.", row.name);
            self.refuse(line);
            return;
        }
        match row.second_pick {
            FieldRoutinePick::Ally => {
                if let Some(run) = &mut self.run {
                    run.pending_field_routine = Some(idx);
                }
                self.menu_selected = 0;
                self.mode = Mode::FieldRoutineAlly;
                return;
            }
            FieldRoutinePick::Cell => {
                if let Some(run) = &mut self.run {
                    run.pending_field_routine = Some(idx);
                }
                // The cursor opens on the party's own cell, which is the one
                // coordinate a player already knows the meaning of.
                if let Some(run) = &mut self.run {
                    run.field_cursor = run.game.stack_pos_xy();
                }
                self.mode = Mode::FieldRoutineCell;
                return;
            }
            FieldRoutinePick::None => {}
        }
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let outcome = game.run_field_routine(idx, FieldRoutineTarget::None);
        self.report(outcome);
        self.mode = Mode::Playing;
    }

    /// Flips auto-recast on the highlighted routine row; the list stays put.
    fn toggle_auto_recast(&mut self) {
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let routines = game.field_routines();
        let Some(last) = routines.len().checked_sub(1) else {
            return;
        };
        let idx = self.menu_selected.min(last);
        let name = &routines[idx].name;
        match game.toggle_field_auto_recast(idx) {
            Ok(on) => {
                let state = if on { "on" } else { "off" };
                self.status_line = Some(format!("Auto-recast {state} for {name}."));
            }
            Err(line) => self.refuse(line),
        }
    }

    /// Moves the cell cursor and commits the jump it is aimed at.
    ///
    /// The cursor walks with the same keys the player already walks with,
    /// read north-up like the map it is drawn over rather than relative to
    /// the party's facing — a cursor that rotated with the party would make
    /// the one screen the player bets their run on the hardest to read.
    ///
    /// Clamped to the frame's bounds, so an out-of-bounds coordinate is
    /// unreachable rather than lethal. Inside the grid, solid is solid.
    pub(crate) fn handle_field_routine_cell_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_field_routine = None;
            }
            if let Some(run) = &mut self.run {
                run.field_cursor = None;
            }
            self.mode = Mode::FieldRoutine;
            return;
        }
        let Some(run) = &mut self.run else {
            return;
        };
        let Some((w, h)) = run.game.frame_bounds() else {
            self.mode = Mode::Playing;
            return;
        };
        let Some((cx, cy)) = run.field_cursor else {
            self.mode = Mode::FieldRoutine;
            return;
        };
        let (dx, dy) = match key {
            GameKey::Up | GameKey::Char('k') => (0, -1),
            GameKey::Down | GameKey::Char('j') => (0, 1),
            GameKey::Left | GameKey::Char('h') => (-1, 0),
            GameKey::Right | GameKey::Char('l') => (1, 0),
            GameKey::Enter => {
                let Some(index) = run.pending_field_routine.take() else {
                    self.mode = Mode::FieldRoutine;
                    return;
                };
                run.field_cursor = None;
                let outcome = run
                    .game
                    .run_field_routine(index, FieldRoutineTarget::Cell(cx, cy));
                self.report(outcome);
                self.mode = Mode::Playing;
                return;
            }
            _ => return,
        };
        run.field_cursor = Some(((cx + dx).clamp(0, w - 1), (cy + dy).clamp(0, h - 1)));
    }

    /// Picks who the routine chosen in `Mode::FieldRoutine` lands on, then
    /// runs it.
    pub(crate) fn handle_field_routine_ally_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_field_routine = None;
            }
            self.menu_selected = 0;
            self.mode = Mode::FieldRoutine;
            return;
        }
        let Some(index) = self.run.as_ref().and_then(|run| run.pending_field_routine) else {
            self.mode = Mode::FieldRoutine;
            return;
        };
        let targets = self.field_ally_options(index);
        let Some(idx) = self.selected_index(key, targets.len()) else {
            return;
        };
        let target = targets[idx].entity;
        if let Some(run) = &mut self.run {
            run.pending_field_routine = None;
        }
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let outcome = game.run_field_routine(index, FieldRoutineTarget::Ally(target));
        self.report(outcome);
        self.mode = Mode::Playing;
    }
}
