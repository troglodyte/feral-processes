//! The recipe picker and its quantity prompt.

use crate::app::basket::halve;
use crate::app::list_filter::filter_matches;
use crate::run::{game_of, game_of_mut};
use crate::*;
use feral_processes_engine::CraftRecipe;

/// The most a compile may be asked for, matching the four-digit ceiling the
/// typed buffer already has. An arrow that walked past what the player can
/// type would leave the page in a state Backspace could not get back out of.
const CRAFT_QUANTITY_MAX: u32 = 9999;

/// The recipes the Compile list offers: everything `Game::craft_recipes`
/// holds at a bench (a BESIDE YOU entry's Compile tab), and only the
/// field recipes — those naming no bench — anywhere else. **Every reader of
/// the list goes through this**, so the row a key picks is the row the
/// screen draws and the count the filter reports.
pub fn craft_list(at_bench: bool, game: &Game) -> Vec<CraftRecipe> {
    let mut recipes = game.craft_recipes();
    if !at_bench {
        recipes.retain(|r| r.requires_structure.is_none());
    }
    recipes
}

/// Indices into `craft_list` that `filter` leaves, by the result's name — the
/// head of the row the screen draws. The handler and the gui both read the
/// list through it.
pub fn craft_visible(at_bench: bool, game: &Game, filter: &str) -> Vec<usize> {
    let names: Vec<String> = craft_list(at_bench, game)
        .iter()
        .map(|r| game.item_name(&r.result).to_string())
        .collect();
    filter_matches(names.iter().map(String::as_str), filter)
}

impl App {
    /// Where the compile flow lands when it ends or is refused: the hub
    /// page it was opened from (the bench's, or the base report's Compile
    /// tab), else the map.
    pub(crate) fn compile_exit_mode(&self) -> Mode {
        if self.hub_for(Mode::Craft).is_some() {
            Mode::Craft
        } else {
            Mode::Playing
        }
    }

    /// Whether the Compile list is a Workbench entry's: a BESIDE YOU entry
    /// in `i` is the only way to stand at a bench.
    pub fn craft_at_bench(&self) -> bool {
        self.held_structure().is_some() && self.hub_at().is_some()
    }

    pub(crate) fn handle_craft_key(&mut self, key: GameKey) {
        if self.take_filter_key(key) {
            return;
        }
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let at_bench = self.craft_at_bench();
        let Some(game) = game_of(&self.run) else {
            return;
        };
        let recipes = craft_list(at_bench, game);
        let visible = craft_visible(at_bench, game, self.filter_text());
        if let Some(pos) = self.selected_index(key, visible.len()) {
            if let Some(run) = &mut self.run {
                run.pending_craft = Some(recipes[visible[pos]].result.clone());
                run.craft_quantity_input.clear();
                run.careful_craft = false;
            }
            self.mode = Mode::CraftQuantity;
        }
    }

    /// The quantity this page is offering: what it draws, what an arrow
    /// steps, and what Enter compiles. An empty buffer is **1**, not 0 — the
    /// page opens on one, and an arrow that stepped the parsed zero would
    /// print the number already on screen and read as a dropped keypress.
    ///
    /// `pub` for `App::take_available`'s reason: the screen prints this same
    /// figure, and its own empty-buffer branch was a second copy of the rule
    /// rather than a call to the one the keys are answering.
    pub fn craft_quantity(&self) -> u32 {
        let typed = self
            .run
            .as_ref()
            .map_or("", |run| run.craft_quantity_input.as_str());
        if typed.is_empty() {
            1
        } else {
            typed.parse().unwrap_or(0)
        }
    }

    /// Second page of the compile flow: asks how many units of
    /// `pending_craft` to make before actually calling `Game::craft`. `[F]`
    /// is a shortcut for 5 at once, `[M]` for the most affordable right now
    /// (see `Game::max_craftable`) — both bypass typing digits and Enter.
    ///
    /// `[C]` toggles a careful compile, which is why `[M]` reads the
    /// maximum *at the price the batch will actually be charged*: a careful
    /// max quoted off the plain price is a batch the player cannot afford.
    ///
    /// **Right increases and Left decreases**, `app/caravan.rs`' rule and
    /// for its reason: the quantity is unsigned and there is no container
    /// column for an arrow to point at, so the transfer picker's inversion
    /// does not apply. Shift is a *target* and Ctrl a *step*, the split
    /// `app/basket.rs` made, and the end they head for is `craft_ceiling`.
    pub(crate) fn handle_craft_quantity_key(&mut self, key: GameKey) {
        match key {
            GameKey::Esc => {
                if let Some(run) = &mut self.run {
                    run.pending_craft = None;
                    run.craft_quantity_input.clear();
                }
                self.mode = Mode::Craft;
            }
            GameKey::Backspace => {
                if let Some(run) = &mut self.run {
                    run.craft_quantity_input.pop();
                }
            }
            GameKey::Char(c)
                if c.is_ascii_digit()
                    && self
                        .run
                        .as_ref()
                        .is_some_and(|run| run.craft_quantity_input.len() < 4) =>
            {
                if let Some(run) = &mut self.run {
                    run.craft_quantity_input.push(c);
                }
            }
            GameKey::Left => self.step_craft_quantity(|n, _| n.saturating_sub(1)),
            GameKey::Right => self.step_craft_quantity(|n, _| n.saturating_add(1)),
            GameKey::ShiftLeft => self.step_craft_quantity(|_, _| 0),
            GameKey::ShiftRight => self.step_craft_quantity(|_, max| max),
            GameKey::CtrlLeft => self.step_craft_quantity(|n, _| halve(n, 0)),
            GameKey::CtrlRight => self.step_craft_quantity(halve),
            GameKey::Char('c') | GameKey::Char('C') => {
                if let Some(run) = &mut self.run {
                    run.careful_craft = !run.careful_craft;
                }
            }
            GameKey::Char('o') | GameKey::Char('O') => self.order_missing(),
            GameKey::Char('f') | GameKey::Char('F') => {
                let Some(result) = self.run.as_mut().and_then(|run| run.pending_craft.take())
                else {
                    self.mode = self.compile_exit_mode();
                    return;
                };
                if let Some(run) = &mut self.run {
                    run.craft_quantity_input.clear();
                }
                self.commit_craft(result, 5);
            }
            GameKey::Char('m') | GameKey::Char('M') => {
                let Some(result) = self.run.as_mut().and_then(|run| run.pending_craft.take())
                else {
                    self.mode = self.compile_exit_mode();
                    return;
                };
                if let Some(run) = &mut self.run {
                    run.craft_quantity_input.clear();
                }
                let Some(game) = game_of(&self.run) else {
                    self.mode = self.compile_exit_mode();
                    return;
                };
                // Nothing affordable still commits one, so the refusal is
                // `begin_hand_craft`'s: it knows whether the pack or the
                // reserve is short, and a line written here did not.
                let max = game
                    .max_craftable(
                        &result,
                        self.run.as_ref().is_some_and(|run| run.careful_craft),
                    )
                    .max(1);
                self.commit_craft(result, max);
            }
            GameKey::Enter => {
                let Some(result) = self.run.as_mut().and_then(|run| run.pending_craft.take())
                else {
                    self.mode = self.compile_exit_mode();
                    return;
                };
                let quantity = self.craft_quantity();
                if let Some(run) = &mut self.run {
                    run.craft_quantity_input.clear();
                }
                self.commit_craft(result, quantity);
            }
            _ => {}
        }
    }

    /// Files a work order for whatever the batch on this page is short of.
    /// Every filed order leaves for the list — its log line is the receipt —
    /// and anything the base cannot make keeps the page open, naming why.
    fn order_missing(&mut self) {
        let quantity = self.craft_quantity();
        let Some(run) = &mut self.run else { return };
        let Some(result) = run.pending_craft.as_ref() else {
            return;
        };
        let outcome = match run
            .game
            .order_craft_shortfall(result, quantity, run.careful_craft)
        {
            Ok(outcome) => outcome,
            Err(e) => return self.refuse(e),
        };
        if outcome.refused.is_empty() {
            run.pending_craft = None;
            run.craft_quantity_input.clear();
            self.status_line = None;
            self.mode = self.compile_exit_mode();
            return;
        }
        let reasons: Vec<String> = outcome
            .refused
            .iter()
            .map(|(item, reason)| format!("Can't order {}: {reason}", run.game.item_name(item)))
            .collect();
        self.refuse(reasons.join(" "));
    }

    /// What `[M]` would compile: the most this batch can afford, priced with
    /// the careful flag the page is currently holding. The end the two
    /// right-hand modifiers head for, so the number an arrow reaches and the
    /// number the page prints are one call rather than two.
    fn craft_ceiling(&self) -> u32 {
        match (
            game_of(&self.run),
            self.run.as_ref().and_then(|run| run.pending_craft.as_ref()),
        ) {
            (Some(game), Some(result)) => game.max_craftable(
                result,
                self.run.as_ref().is_some_and(|run| run.careful_craft),
            ),
            _ => 0,
        }
    }

    /// Applies `f` to the quantity and writes it back, clamped to the page's
    /// own four-digit ceiling.
    ///
    /// The max affordable is handed in as the *target* the modifiers aim at
    /// rather than as a clamp on every arrow. `[F]` already offers a batch
    /// the purse may not cover and the engine refuses it by name, so a plain
    /// arrow that snapped a typed 50 down to the ten you can afford would be
    /// the one place on this screen where a number the player set moved on
    /// its own.
    fn step_craft_quantity(&mut self, f: impl FnOnce(u32, u32) -> u32) {
        let max = self.craft_ceiling();
        let n = f(self.craft_quantity(), max).min(CRAFT_QUANTITY_MAX);
        if let Some(run) = &mut self.run {
            run.craft_quantity_input = n.to_string();
        }
    }

    /// Arms `Game::begin_hand_craft` and opens `Mode::Compiling`, shared by
    /// the craft-quantity page's Enter, `[F]` (5), and `[M]` (max) paths. A
    /// quantity of 0 (e.g. Enter on an explicitly typed "0") is a silent
    /// no-op rather than a round-trip to the engine for an error.
    ///
    /// **Arms and returns — it does not drain the batch itself.**
    /// `App::advance_compile` is the only thing that spends a tick, driven
    /// once a frame while `Mode::Compiling` is open, the same split
    /// `advance_reveal`/`advance_status` already make between "start this"
    /// and "spend a frame of it."
    fn commit_craft(&mut self, result: ItemId, quantity: u32) {
        if quantity == 0 {
            self.mode = self.compile_exit_mode();
            return;
        }
        let Some(run) = &mut self.run else {
            self.mode = self.compile_exit_mode();
            return;
        };
        let outcome = run
            .game
            .begin_hand_craft(&result, quantity, run.careful_craft);
        let armed = outcome.is_ok();
        self.report(outcome);
        if armed {
            self.clear_compile();
            self.mode = Mode::Compiling;
        } else {
            self.mode = self.compile_exit_mode();
        }
    }

    /// Any key aborts the compile in flight — the spec's whole answer for
    /// this screen, and `Mode::CellDescribe`'s precedent for taking `_key`
    /// unused: there is nothing to page through, so unlike most popups
    /// there is no separate Esc case. `Game::abort_hand_craft` keeps every
    /// unit already finished and refunds the one in flight.
    pub(crate) fn handle_compiling_key(&mut self, _key: GameKey) {
        self.abort_compile();
        self.mode = self.compile_exit_mode();
    }

    /// Disarms the batch and its screen state, refunding the unit in flight.
    /// Shared by the abort key and by a hub that changes under the batch.
    pub(crate) fn abort_compile(&mut self) {
        if let Some(game) = game_of_mut(&mut self.run) {
            game.abort_hand_craft();
        }
        self.clear_compile();
    }

    /// The compile bar and its sub-tick carry back to nothing.
    fn clear_compile(&mut self) {
        if let Some(run) = &mut self.run {
            run.compile_progress = None;
            run.compile_ticks_carry = 0.0;
        }
    }
}
