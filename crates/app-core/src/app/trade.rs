//! Buying, selling, and the extra confirmation a program sale takes.

use crate::app::list_filter::filter_matches;
use crate::*;

/// Which section of the trade screen a picked row number lands in, and its
/// index within that section.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum TradeRow {
    Sell(usize),
    Buy(usize),
    BuyBack(usize),
    Program(usize),
}

/// Resolves a row number against the trade screen's four stacked sections —
/// sell, buy, buyback, programs, in that order — given how many rows each
/// contributed. `None` for a row past the end.
///
/// Pulled out of `handle_trade_action_key` and shared with the renderer that
/// numbers the same rows: the offset arithmetic is where a screen with more
/// than two sections goes wrong, and it is the one part of this flow that
/// can be tested without a trading post to stand in front of.
pub(crate) fn trade_row(
    idx: usize,
    sells: usize,
    buys: usize,
    buybacks: usize,
    programs: usize,
) -> Option<TradeRow> {
    if idx < sells {
        return Some(TradeRow::Sell(idx));
    }
    let idx = idx - sells;
    if idx < buys {
        return Some(TradeRow::Buy(idx));
    }
    let idx = idx - buys;
    if idx < buybacks {
        return Some(TradeRow::BuyBack(idx));
    }
    let idx = idx - buybacks;
    (idx < programs).then_some(TradeRow::Program(idx))
}

/// Source indices into each of the trade screen's four sections that the
/// filter leaves. Each section is filtered on its own.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TradeVisible {
    pub sells: Vec<usize>,
    pub buys: Vec<usize>,
    pub buybacks: Vec<usize>,
    pub programs: Vec<usize>,
}

impl TradeVisible {
    pub fn total(&self) -> usize {
        self.sells.len() + self.buys.len() + self.buybacks.len() + self.programs.len()
    }

    /// The row a highlight position lands on, as a section and a *source*
    /// index into that section's list. The one place a position becomes a
    /// source row.
    pub(crate) fn resolve(&self, pos: usize) -> Option<TradeRow> {
        let row = trade_row(
            pos,
            self.sells.len(),
            self.buys.len(),
            self.buybacks.len(),
            self.programs.len(),
        )?;
        Some(match row {
            TradeRow::Sell(k) => TradeRow::Sell(self.sells[k]),
            TradeRow::Buy(k) => TradeRow::Buy(self.buys[k]),
            TradeRow::BuyBack(k) => TradeRow::BuyBack(self.buybacks[k]),
            TradeRow::Program(k) => TradeRow::Program(self.programs[k]),
        })
    }
}

/// What the player can sell a trader: the pack minus the trade currency,
/// which is what no trader buys. Shared by the handler and the visible set so
/// the two number the same rows.
pub fn trade_sellable(game: &Game) -> Vec<feral_processes_engine::InventoryRow> {
    let currency = game.trade_currency();
    game.player_status()
        .inventory
        .into_iter()
        .filter(|row| row.copy.item != currency)
        .collect()
}

/// The rows of the trade screen at `structure` that `filter` leaves, by
/// displayed name. The handler and the gui both read the screen through it.
pub fn trade_visible(game: &mut Game, structure: Entity, filter: &str) -> TradeVisible {
    let Some(trade) = game.trade_options(structure) else {
        return TradeVisible::default();
    };
    let sell_names: Vec<String> = trade_sellable(game)
        .iter()
        .map(|row| game.copy_name(&row.copy))
        .collect();
    let buy_names: Vec<String> = trade
        .buy
        .iter()
        .map(|(item, _)| game.item_name(item).to_string())
        .collect();
    let buybacks = game.buyback_options(structure);
    let programs = game.program_sale_options(structure);
    let by = |names: &[String]| filter_matches(names.iter().map(String::as_str), filter);
    TradeVisible {
        sells: by(&sell_names),
        buys: by(&buy_names),
        buybacks: filter_matches(buybacks.iter().map(|b| b.name.as_str()), filter),
        programs: filter_matches(programs.iter().map(|p| p.name.as_str()), filter),
    }
}

/// What the trade pages hold. Each page is a variant, so the data a page
/// needs is the data it has: the picker needs none (it also opens bare from
/// the map), the list a post, the quantity page the post and the line item,
/// the program confirm the post and the priced row.
#[derive(Clone, Debug)]
pub enum TradeScreen {
    /// Which post to trade with. `choice` and `origin` are set when the sale
    /// began in the pack and several posts are in range, so the line item is
    /// already decided.
    Picker {
        choice: Option<TradeChoice>,
        origin: TradeOrigin,
    },
    /// The post's sell, buy, buyback and program rows.
    Action { structure: Entity },
    /// How many of the picked line item. `origin` says where Esc and a
    /// finished sale go.
    Quantity {
        structure: Entity,
        choice: TradeChoice,
        origin: TradeOrigin,
        input: QuantityInput,
    },
    /// Confirming a program sale: the whole priced row rather than just the
    /// entity, so the confirmation shows the payout and detach list the
    /// player was actually offered.
    ProgramConfirm {
        structure: Entity,
        option: ProgramSaleOption,
    },
}

impl TradeScreen {
    pub fn mode(&self) -> Mode {
        match self {
            TradeScreen::Picker { .. } => Mode::Trade,
            TradeScreen::Action { .. } => Mode::TradeAction,
            TradeScreen::Quantity { .. } => Mode::TradeQuantity,
            TradeScreen::ProgramConfirm { .. } => Mode::TradeProgramConfirm,
        }
    }

    /// The post being traded with, once one is picked.
    pub fn structure(&self) -> Option<Entity> {
        match self {
            TradeScreen::Picker { .. } => None,
            TradeScreen::Action { structure }
            | TradeScreen::Quantity { structure, .. }
            | TradeScreen::ProgramConfirm { structure, .. } => Some(*structure),
        }
    }
}

impl App {
    /// Moves between the trade pages in place: the held state is replaced and
    /// the mode follows it. A sale or a refusal that ended the run leaves no
    /// held state, so this does nothing there.
    fn move_trade(&mut self, to: TradeScreen) {
        if let Some(screen) = self.place.trade_mut() {
            *screen = to;
        }
        self.place.resync();
    }

    /// Picks a nearby trading-post structure to open a trade session with.
    pub(crate) fn handle_trade_key(&mut self, key: GameKey) {
        let (choice, origin) = match self.place.trade() {
            Some(TradeScreen::Picker { choice, origin }) => (choice.clone(), origin.clone()),
            _ => (None, TradeOrigin::Trader),
        };
        if key == GameKey::Esc {
            self.abandon_trader_picker(origin);
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let structures: Vec<_> = game
            .view_entities(MENU_SCAN_RADIUS, MENU_SCAN_RADIUS)
            .into_iter()
            .filter(|e| e.can_trade)
            .collect();
        if let Some(idx) = self.selected_index(key, structures.len()) {
            let structure = structures[idx].entity;
            // Coming from `[S]ell` in the inventory the line item is already
            // decided, so picking the post is the last question — go
            // straight to the quantity rather than back through a list the
            // player didn't come here for.
            self.enter(ScreenState::Trade(match (origin, choice) {
                (origin @ TradeOrigin::Inventory(_), Some(choice)) => TradeScreen::Quantity {
                    structure,
                    choice,
                    origin,
                    input: QuantityInput::default(),
                },
                _ => TradeScreen::Action { structure },
            }));
        }
    }

    /// Picks a sell (from inventory) or buy (from the structure's trade
    /// list) line item — sell offers are numbered first, then buy offers.
    pub(crate) fn handle_trade_action_key(&mut self, key: GameKey) {
        if self.take_filter_key(key) {
            return;
        }
        let Some(&TradeScreen::Action { structure }) = self.place.trade() else {
            return;
        };
        if key == GameKey::Esc {
            self.go(Mode::Trade);
            return;
        }
        let filter = self.filter_text().to_owned();
        let Some(game) = self.game_mut() else { return };
        let Some(trade) = game.trade_options(structure) else {
            self.go(Mode::Playing);
            return;
        };
        // The trade currency, not the build salvage: `trade_sellable` is the
        // one list the renderer and this handler both number their sell
        // rows from, so a different exclusion would sell the line above or
        // below the one the player is looking at.
        let sell_rows = trade_sellable(game);
        let buy_items: Vec<ItemId> = trade.buy.iter().map(|(item, _)| item.clone()).collect();
        // Empty until the player sells this trader something, so the screen
        // is unchanged at a trader they have never sold to.
        let buybacks = game.buyback_options(structure);
        // Programs come last, and are empty for a trader that deals in items
        // only — so this screen is unchanged at such a trader.
        let programs = game.program_sale_options(structure);
        let vis = trade_visible(game, structure, &filter);
        let total = vis.total();

        // One unit off the highlighted row, no quantity page — a visit is
        // normally a run of trades, so the four-screen round trip is paid
        // per item. Uppercase so a stray lowercase letter never spends
        // money.
        // Every shelf but the program one names an item, so `[I]` answers
        // on three of the four sections. A buy row names an id rather than a
        // copy the player owns — a trader's stock is plain, which is what
        // `GearCopy::plain` says.
        if key == GameKey::Char('I') {
            let row = vis.resolve(self.menu_selected.min(total.saturating_sub(1)));
            let copy = match row {
                Some(TradeRow::Sell(i)) => Some(sell_rows[i].copy.clone()),
                Some(TradeRow::Buy(i)) => Some(GearCopy::plain(buy_items[i].clone())),
                Some(TradeRow::BuyBack(i)) => Some(buybacks[i].copy.clone()),
                Some(TradeRow::Program(_)) | None => None,
            };
            if let Some(copy) = copy {
                self.open_gear_inspect(copy, None);
            }
            return;
        }

        if let GameKey::Char(dir @ ('S' | 'B')) = key {
            let selling = dir == 'S';
            let row = vis.resolve(self.menu_selected.min(total.saturating_sub(1)));
            match row {
                Some(TradeRow::Sell(i)) if selling => {
                    let copy = sell_rows[i].copy.clone();
                    self.execute_trade(structure, TradeChoice::Sell(copy), 1)
                }
                Some(TradeRow::Buy(i)) if !selling => {
                    self.execute_trade(structure, TradeChoice::Buy(buy_items[i].clone()), 1)
                }
                Some(TradeRow::BuyBack(i)) if !selling => {
                    let row = &buybacks[i];
                    self.execute_trade(structure, TradeChoice::BuyBack(row.copy.clone()), 1)
                }
                // Deliberately not a quick sale. Selling a levelled program
                // is permanent and a quick key is exactly a mis-hit, so this
                // row goes the slow way however it was reached — see
                // `handle_trade_program_confirm_key`.
                Some(TradeRow::Program(i)) if selling => {
                    self.move_trade(TradeScreen::ProgramConfirm {
                        structure,
                        option: programs[i].clone(),
                    });
                }
                // A row is a sell or a buy, never both, so the other key is
                // a mis-hit. Say which one this row wants rather than
                // guessing at a transaction.
                Some(_) => self.refuse(if selling {
                    "That's the trader's — [B] buys one."
                } else {
                    "That's yours — [S] sells one."
                }),
                None => {}
            }
            return;
        }

        if let Some(idx) = self.selected_index(key, total) {
            let choice = match vis.resolve(idx) {
                Some(TradeRow::Sell(i)) => TradeChoice::Sell(sell_rows[i].copy.clone()),
                Some(TradeRow::Buy(i)) => TradeChoice::Buy(buy_items[i].clone()),
                Some(TradeRow::BuyBack(i)) => TradeChoice::BuyBack(buybacks[i].copy.clone()),
                Some(TradeRow::Program(i)) => {
                    // A program needs no quantity — there is exactly one of it
                    // — so it skips the quantity page and goes to confirmation.
                    self.move_trade(TradeScreen::ProgramConfirm {
                        structure,
                        option: programs[i].clone(),
                    });
                    return;
                }
                None => return,
            };
            self.move_trade(TradeScreen::Quantity {
                structure,
                choice,
                origin: TradeOrigin::Trader,
                input: QuantityInput::default(),
            });
        }
    }

    /// Runs one transaction and reports it, without deciding where the
    /// player ends up — the quantity page returns to wherever the trade
    /// began, while a quick key stays on the list.
    ///
    /// The single place either path reaches the engine, so what may be
    /// traded is decided once, by `Game`. A quick key that re-checked the
    /// rules itself would be a second copy of them, and the copy that
    /// drifts is the one nobody runs.
    pub(crate) fn execute_trade(&mut self, structure: Entity, choice: TradeChoice, qty: u32) {
        let Some(game) = self.game_mut() else { return };
        let result = match choice {
            TradeChoice::Sell(copy) => game.sell_item(structure, copy, qty),
            TradeChoice::Buy(item) => game.buy_item(structure, item, qty),
            TradeChoice::BuyBack(copy) => game.buy_back(structure, copy, qty),
        };
        let outcome = result;
        self.report(outcome);
    }

    /// Confirms or abandons the program sale picked in `Mode::TradeAction`.
    /// `y` (or Enter on Yes) sells; Esc and `n` both back out, the highlight
    /// opens on No, because a mis-hit on a screen
    /// that permanently destroys a levelled program must not be a sale.
    pub(crate) fn handle_trade_program_confirm_key(&mut self, key: GameKey) {
        let confirmed = match key {
            GameKey::Esc => false,
            _ => match self.yes_no(key) {
                Some(answer) => answer,
                None => return,
            },
        };
        let Some(TradeScreen::ProgramConfirm { structure, option }) = self.place.trade().cloned()
        else {
            return;
        };
        if !confirmed {
            self.move_trade(TradeScreen::Action { structure });
            return;
        }
        if let Some(game) = self.game_mut() {
            let outcome = game.sell_companion(structure, option.entity);
            self.report(outcome);
        }
        self.return_to_trade_list(structure, TradeOrigin::Trader);
    }

    /// Backing out of the trader picker. Reached from the map with `t`, in
    /// which case there is nothing behind it but the map, or from `[S]ell`
    /// with several posts in range, in which case the item's action page is.
    fn abandon_trader_picker(&mut self, origin: TradeOrigin) {
        match origin {
            TradeOrigin::Inventory(copy) => self.back_to_pack(copy),
            TradeOrigin::Trader => self.go(Mode::Playing),
        }
    }

    /// Where backing out of the quantity page lands, without the
    /// tick-and-game-over handling `return_to_trade_list` does — nothing was
    /// bought or sold, so there is no tick to have starved anyone.
    fn abandon_trade(&mut self) {
        let Some(TradeScreen::Quantity {
            structure, origin, ..
        }) = self.place.trade().cloned()
        else {
            return;
        };
        match origin {
            TradeOrigin::Inventory(copy) => self.back_to_pack(copy),
            TradeOrigin::Trader => self.move_trade(TradeScreen::Action { structure }),
        }
    }

    /// The pack screen a sale from the pack came from: the action page for
    /// the copy, or the list when the sale began on its quick key.
    fn back_to_pack(&mut self, copy: Option<GearCopy>) {
        match copy {
            Some(copy) => self.enter(ScreenState::ItemAction(ItemActionScreen { copy })),
            None => self.go(Mode::Inventory),
        }
    }

    /// Where a finished transaction leaves the player: back on the trader's
    /// list, since a visit is normally a run of trades — clear the pack a
    /// stack at a time, then spend the proceeds — and dropping to the map
    /// after each one means walking the whole menu path again for the next.
    ///
    /// A trade costs a tick (`Game::sell_item` and friends call it), and a
    /// tick can be the one that starves the player. That is the only thing
    /// that takes the screen away instead.
    fn return_to_trade_list(&mut self, structure: Entity, origin: TradeOrigin) {
        self.check_game_over();
        if self.mode() == Mode::GameOver {
            return;
        }
        match origin {
            TradeOrigin::Inventory(_) => self.go(Mode::Inventory),
            TradeOrigin::Trader => self.move_trade(TradeScreen::Action { structure }),
        }
    }

    /// Types a quantity for the pending sell/buy line item; Enter commits it.
    pub(crate) fn handle_trade_quantity_key(&mut self, key: GameKey) {
        let Some(TradeScreen::Quantity { input, .. }) = self.place.trade_mut() else {
            return;
        };
        if input.edit(key) {
            return;
        }
        match key {
            GameKey::Esc => self.abandon_trade(),
            GameKey::Enter => {
                let Some(TradeScreen::Quantity {
                    structure,
                    choice,
                    origin,
                    input,
                }) = self.place.trade().cloned()
                else {
                    return;
                };
                let quantity = input.value();
                // Nothing traded and no tick spent, so this is the same
                // step back Esc takes.
                if quantity == 0 {
                    self.abandon_trade();
                    return;
                }
                self.execute_trade(structure, choice, quantity);
                self.return_to_trade_list(structure, origin);
            }
            _ => {}
        }
    }
}
