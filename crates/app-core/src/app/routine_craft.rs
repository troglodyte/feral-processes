//! The Workbench's two routine-crafting pages (ADR 0029): Build routine and
//! Built routines.
//!
//! The build page keeps a draft (`RoutineDraft`) on `App`; every figure it
//! shows comes from `Game::build_rows` / `build_part_options` /
//! `build_preview`, and Compile calls `Game::build_routine`, so the screen
//! cannot promise what the engine would refuse.

use crate::*;
use feral_processes_engine::routine_craft::Subroutine;

/// The name a draft carries until the player types one: its Core's, or
/// nothing without a Core.
fn default_routine_name(parts: &[Subroutine]) -> String {
    parts
        .iter()
        .find_map(|p| match p {
            Subroutine::Core(core, _) => Some(core.name().to_string()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Longest routine name the name field takes.
pub use feral_processes_engine::tuning::CRAFT_NAME_MAX as ROUTINE_NAME_MAX;

/// The build page's cursor rows after the six part slots.
pub const NAME_ROW: usize = 6;
pub const COMPILE_ROW: usize = 7;
/// How many rows the build page has.
pub const BUILD_PAGE_ROWS: usize = 8;

/// The routine being designed on the build page. Session state: closing the
/// Workbench discards it, and nothing is spent until Compile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoutineDraft {
    pub parts: Vec<Subroutine>,
    pub name: TextField,
    /// The slot whose list `Mode::RoutineBuildPick` is showing.
    pub picking: Option<&'static str>,
    /// The build row to put the highlight back on after a pick or a name.
    pub row: usize,
}

impl App {
    pub(crate) fn drop_routine_craft_state(&mut self) {
        if let Some(run) = &mut self.run {
            run.routine_draft = RoutineDraft::default();
        }
    }

    pub(crate) fn handle_routine_build_key(&mut self, key: GameKey) {
        let Some(run) = &self.run else { return };
        let rows = run.game.build_rows(&run.routine_draft.parts);
        let Some(idx) = self.selected_index(key, BUILD_PAGE_ROWS) else {
            return;
        };
        if let Some(run) = &mut self.run {
            run.routine_draft.row = idx;
        }
        match idx {
            NAME_ROW => self.mode = Mode::RoutineBuildName,
            COMPILE_ROW => self.compile_draft(),
            _ => {
                let row = &rows[idx];
                if let Some(why) = row.unavailable {
                    self.refuse(why);
                    return;
                }
                if let Some(run) = &mut self.run {
                    run.routine_draft.picking = Some(row.slot);
                }
                self.menu_selected = 0;
                self.mode = Mode::RoutineBuildPick;
            }
        }
    }

    fn compile_draft(&mut self) {
        let Some(run) = &mut self.run else { return };
        let draft = std::mem::take(&mut run.routine_draft);
        match run.game.build_routine(draft.name.as_str(), &draft.parts) {
            Ok(_) => {
                run.routine_draft = RoutineDraft {
                    row: COMPILE_ROW,
                    ..RoutineDraft::default()
                };
                self.status_line = None;
            }
            Err(e) => {
                run.routine_draft = draft;
                self.refuse(e);
            }
        }
    }

    pub(crate) fn handle_routine_build_pick_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.leave_pick();
            return;
        }
        let Some(slot) = self.run.as_ref().and_then(|run| run.routine_draft.picking) else {
            self.leave_pick();
            return;
        };
        let Some(run) = &self.run else { return };
        let options = run.game.build_part_options(slot, &run.routine_draft.parts);
        let cap = run.game.part_cap();
        let Some(idx) = self.selected_index(key, options.len() + 1) else {
            return;
        };
        let Some(run) = &mut self.run else { return };
        let draft = &mut run.routine_draft;
        let defaulted = draft.name.as_str() == default_routine_name(&draft.parts);
        let parts = &mut draft.parts;
        if idx == options.len() {
            parts.retain(|p| p.slot() != slot);
        } else {
            let part = options[idx].part;
            // A Trickle adds a round, so it stacks; every other slot holds
            // one part and a pick replaces it.
            if slot == "Timing" {
                if parts.len() >= cap {
                    self.refuse(format!("A routine holds at most {cap} parts."));
                    return;
                }
            } else {
                parts.retain(|p| p.slot() != slot);
            }
            if slot == "Core" {
                parts.insert(0, part);
            } else {
                parts.push(part);
            }
        }
        self.prune_draft();
        if defaulted && let Some(run) = &mut self.run {
            let name = default_routine_name(&run.routine_draft.parts);
            run.routine_draft.name.set(name);
        }
        self.leave_pick();
    }

    /// Drops every part the Core no longer takes, so changing the Core never
    /// leaves a build the engine would refuse.
    fn prune_draft(&mut self) {
        let Some(run) = &mut self.run else { return };
        let parts = &run.routine_draft.parts;
        let core: Vec<Subroutine> = parts
            .iter()
            .copied()
            .filter(|p| p.slot() == "Core")
            .collect();
        let kept: Vec<Subroutine> = parts
            .iter()
            .copied()
            .filter(|part| {
                part.slot() == "Core"
                    || run
                        .game
                        .build_part_options(part.slot(), &core)
                        .iter()
                        .any(|o| o.part == *part)
            })
            .collect();
        run.routine_draft.parts = kept;
    }

    fn leave_pick(&mut self) {
        if let Some(run) = &mut self.run {
            run.routine_draft.picking = None;
            self.menu_selected = run.routine_draft.row;
        }
        self.mode = Mode::RoutineBuild;
    }

    pub(crate) fn handle_routine_build_name_key(&mut self, key: GameKey) {
        match key {
            GameKey::Esc | GameKey::Enter => {
                if let Some(run) = &self.run {
                    self.menu_selected = run.routine_draft.row;
                }
                self.mode = Mode::RoutineBuild;
            }
            key => {
                if let Some(run) = &mut self.run {
                    run.routine_draft.name.edit(key, ROUTINE_NAME_MAX);
                }
            }
        }
    }

    pub(crate) fn handle_built_routines_key(&mut self, key: GameKey) {
        let Some(game) = self.game() else { return };
        let len = game.built_routine_rows().len();
        if self.selected_index(key, len).is_some() {
            self.refuse("Install it from the routines screen (m).");
        }
    }
}
