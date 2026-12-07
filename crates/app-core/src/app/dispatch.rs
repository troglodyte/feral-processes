//! The Relay hub (`Mode::Dispatch`) and its two pickers — a squad
//! (`Mode::SortieSquad`) and a cargo basket (`Mode::RouteCargo`).
//!
//! The hub lists sortie sites alone; sending cargo, stopping a standing route
//! and fast-travel live on `b`'s site pages (`app::sites_hub`), which is also
//! the only opener of `RouteCargo`. The picker screens are
//! `app::settlement_market`'s basket shape, one door over.

use crate::app::basket::halve;
use crate::*;

/// Why a `SortieRefusal` or `RouteRefusal` was refused, worded for the
/// status line and the log — `app::contracts::refusal_line`'s shape, one
/// door for each engine refusal type since neither screen otherwise touches
/// `Game::item_name`.
pub(crate) fn sortie_refusal_line(game: &Game, why: SortieRefusal) -> String {
    match why {
        SortieRefusal::NotAtRelay => {
            "You need to be standing in your base, at the Relay, to dispatch a squad.".to_string()
        }
        SortieRefusal::NotOffered => "That site isn't on the board anymore.".to_string(),
        SortieRefusal::NoSquad => "Pick at least one program to send.".to_string(),
        SortieRefusal::Duplicate => "You picked the same program twice.".to_string(),
        SortieRefusal::NotStaff(name) => {
            format!("{name} isn't base staff — pull it out of the party or off the wield first.")
        }
        SortieRefusal::Downed(name) => {
            format!("{name} is down and needs a Bay before it can go anywhere.")
        }
        SortieRefusal::Wounded(name) => format!("{name} is too hurt to send out."),
        SortieRefusal::WouldEmptyTheBase => "That would leave nobody at the base.".to_string(),
        SortieRefusal::Unprovisioned { item, need, held } => format!(
            "Not enough {} to provision the squad: need {need}, have {held}.",
            game.item_name(&item)
        ),
    }
}

/// `sortie_refusal_line`'s twin for a caravan route.
pub(crate) fn route_refusal_line(game: &Game, why: RouteRefusal) -> String {
    match why {
        RouteRefusal::NotAtRelay => {
            "You need to be standing in your base, at the Relay, to dispatch a caravan.".to_string()
        }
        RouteRefusal::UnknownDestination => "You haven't found that settlement yet.".to_string(),
        RouteRefusal::Refused => "They won't deal with you.".to_string(),
        RouteRefusal::NoStandingRoutes => {
            "They don't trust you enough yet for a standing arrangement.".to_string()
        }
        RouteRefusal::EmptyManifest => "Put something in the cargo first.".to_string(),
        RouteRefusal::Understocked { item, need, held } => format!(
            "Not enough {} on hand: need {need}, have {held}.",
            game.item_name(&item)
        ),
        RouteRefusal::Duplicate => "A caravan is already on its way there.".to_string(),
        RouteRefusal::TooMany => "Too many caravans are already out.".to_string(),
    }
}

/// One candidate on `Mode::SortieSquad`'s list.
pub struct SortieSquadRow {
    pub entity: Entity,
    pub name: String,
    /// Whether `[X]` has already put this program in the squad.
    pub picked: bool,
}

/// A cargo basket over `Game::base_stock`, and what it is worth at the
/// picked destination — `settlement_market::SettlementMarketBasket`'s shape.
///
/// **An outpost destination builds no manifest.** Its outbound leg carries
/// nothing (`Game::dispatch_outpost_route`'s own rule), so `stock`/`cells`
/// stay empty and `quote` stays `0` for one; `outpost_carry_cap` is `Some`
/// in exactly that case, and the screen shows it — "hauls up to N" — in
/// place of the sale preview.
pub struct RouteCargoBasket {
    pub destination_name: String,
    pub stock: Vec<StockRow>,
    /// `(amount, ceiling)` per `stock` row, index-aligned with
    /// `Run::route_cargo_amounts` exactly.
    pub cells: Vec<(u32, u32)>,
    /// What the basket, as built, would sell for — `Game::route_manifest_quote`,
    /// so this can never quote a different figure from the sale it previews.
    pub quote: u32,
    pub standing: bool,
    pub outpost_carry_cap: Option<u32>,
}

impl App {
    /// The hub's numbered list: the sortie board. `None` with no Relay
    /// standing anywhere in the run, `sortie_board`'s own gate.
    pub fn dispatch_sites(&mut self) -> Option<Vec<SortieRow>> {
        self.game_mut()?.sortie_board()
    }

    /// Every trip currently away, for the hub's read-only status list —
    /// `contract_sections`' shape again, but neither half is numbered: there
    /// is nothing on either row to pick.
    pub fn dispatch_trip_reports(&mut self) -> (Vec<SortieReport>, Vec<RouteReport>) {
        let Some(game) = self.game() else {
            return (Vec::new(), Vec::new());
        };
        (game.sortie_reports(), game.route_reports())
    }

    pub(crate) fn handle_dispatch_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let sites = self.dispatch_sites().unwrap_or_default();
        self.menu_selected = self.menu_selected.min(sites.len().saturating_sub(1));

        match key {
            GameKey::Char('S') => match sites.get(self.menu_selected) {
                Some(site) => {
                    if let Some(run) = &mut self.run {
                        run.pending_dispatch_site = Some(site.id.clone());
                        run.dispatch_squad.clear();
                    }
                    self.status_line = None;
                    self.menu_selected = 0;
                    self.mode = Mode::SortieSquad;
                }
                None => self.refuse("Highlight a site to send a squad to."),
            },
            _ => {
                if let Some(idx) = self.selected_index(key, sites.len()) {
                    self.menu_selected = idx;
                }
            }
        }
    }

    /// Every base-staff program, and whether `[X]` has already put it in
    /// `dispatch_squad`.
    pub fn sortie_squad_candidates(&mut self) -> Vec<SortieSquadRow> {
        let picked = self
            .run
            .as_ref()
            .map(|run| run.dispatch_squad.clone())
            .unwrap_or_default();
        let Some(game) = self.game() else {
            return Vec::new();
        };
        game.base_staff()
            .into_iter()
            .map(|entity| SortieSquadRow {
                entity,
                name: game.creature_label(entity),
                picked: picked.contains(&entity),
            })
            .collect()
    }

    /// The board row `Run::pending_dispatch_site` names, re-resolved off the
    /// live board rather than cached — the board is derived and can rotate
    /// under a page left open, `sortie_board`'s own three-state rule.
    pub fn sortie_squad_site(&mut self) -> Option<SortieRow> {
        let id = self
            .run
            .as_ref()
            .and_then(|run| run.pending_dispatch_site.clone())?;
        let game = self.game_mut()?;
        game.sortie_board()?.into_iter().find(|r| r.id == id)
    }

    /// What provisioning the squad built so far would cost, named rather
    /// than an `ItemId` — `Game::sortie_provision_cost`, the same call
    /// `dispatch_sortie` prices its own charge through, so this page cannot
    /// quote a figure the dispatch disagrees with.
    pub fn sortie_squad_cost(&mut self) -> Vec<(String, u32)> {
        let Some(site) = self.sortie_squad_site() else {
            return Vec::new();
        };
        let squad = self.dispatch_squad().len();
        let Some(game) = self.game() else {
            return Vec::new();
        };
        game.sortie_provision_cost(site.battles, squad)
            .into_iter()
            .map(|(item, qty)| (game.item_name(&item).to_string(), qty))
            .collect()
    }

    pub(crate) fn handle_sortie_squad_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_dispatch_site = None;
                run.dispatch_squad.clear();
            }
            self.status_line = None;
            self.mode = Mode::Dispatch;
            return;
        }
        if self
            .run
            .as_ref()
            .is_none_or(|run| run.pending_dispatch_site.is_none())
        {
            self.mode = Mode::Dispatch;
            return;
        }
        let candidates = self.sortie_squad_candidates();
        match key {
            GameKey::Up | GameKey::Down | GameKey::PageUp | GameKey::PageDown => {
                self.scroll(key, candidates.len())
            }
            GameKey::Char('X') => {
                if let Some(row) = candidates.get(self.menu_selected) {
                    match self.dispatch_squad().iter().position(|&e| e == row.entity) {
                        Some(pos) => {
                            if let Some(run) = &mut self.run {
                                run.dispatch_squad.remove(pos);
                            }
                        }
                        None => {
                            if let Some(run) = &mut self.run {
                                run.dispatch_squad.push(row.entity);
                            }
                        }
                    }
                }
            }
            GameKey::Enter => {
                let Some(site) = self
                    .run
                    .as_ref()
                    .and_then(|run| run.pending_dispatch_site.clone())
                else {
                    self.mode = Mode::Dispatch;
                    return;
                };
                let squad = self
                    .run
                    .as_ref()
                    .map(|run| run.dispatch_squad.clone())
                    .unwrap_or_default();
                let Some(game) = self.game_mut() else { return };
                match game.dispatch_sortie(&site, &squad) {
                    Ok(()) => {
                        if let Some(run) = &mut self.run {
                            run.pending_dispatch_site = None;
                            run.dispatch_squad.clear();
                        }
                        self.status_line = None;
                        self.mode = Mode::Dispatch;
                    }
                    Err(e) => {
                        let line = sortie_refusal_line(game, e);
                        self.refuse(line);
                    }
                }
            }
            _ => {
                if let Some(idx) = self.selected_index(key, candidates.len()) {
                    self.menu_selected = idx;
                }
            }
        }
    }

    /// The cargo basket over `Game::base_stock` for `pending_dispatch_destination`
    /// — `None` only when there is no active game or no pending destination
    /// at all. **Not** a graceful fallback for a settlement that has since
    /// vanished: `game.settlement_report(destination)` below `.expect()`s a
    /// `resources::Settlements` record for the key, which is safe only
    /// because nothing removes a settlement from that resource today — a
    /// stale key here panics rather than drawing nothing. A future removal
    /// path needs its own refusal before this comment's old claim is true.
    ///
    /// An outpost destination builds no manifest — see `RouteCargoBasket`'s
    /// own doc — so this branch never touches `route_cargo_amounts` at all.
    pub fn route_cargo_basket(&mut self) -> Option<RouteCargoBasket> {
        match self.run.as_ref()?.pending_dispatch_destination? {
            RouteDestinationId::Settlement(destination) => {
                let game = self.game()?;
                let stock = game.base_stock();
                if self.route_cargo_amounts().len() != stock.len() {
                    if let Some(run) = &mut self.run {
                        run.route_cargo_amounts = vec![0; stock.len()];
                    }
                }
                let cells: Vec<(u32, u32)> = stock
                    .iter()
                    .enumerate()
                    .map(|(i, row)| {
                        (
                            self.route_cargo_amounts().get(i).copied().unwrap_or(0),
                            row.qty,
                        )
                    })
                    .collect();
                let cargo = route_cargo_manifest(self.route_cargo_amounts(), &stock);
                let game = self.game()?;
                let quote = game.route_manifest_quote(destination, &cargo).unwrap_or(0);
                let destination_name = game.settlement_name(destination);
                Some(RouteCargoBasket {
                    destination_name,
                    stock,
                    cells,
                    quote,
                    standing: self.run.as_ref().is_some_and(|run| run.route_standing),
                    outpost_carry_cap: None,
                })
            }
            RouteDestinationId::Outpost(tile) => {
                let game = self.game()?;
                let destination_name = game.outpost_destination_name(tile);
                Some(RouteCargoBasket {
                    destination_name,
                    stock: Vec::new(),
                    cells: Vec::new(),
                    quote: 0,
                    standing: self.run.as_ref().is_some_and(|run| run.route_standing),
                    outpost_carry_cap: Some(feral_processes_engine::tuning::ROUTE_OUTPOST_CARRY),
                })
            }
        }
    }

    fn edit_route_cargo_row(&mut self, stock: &[StockRow], f: impl FnOnce(u32, u32) -> u32) {
        let row = self.menu_selected;
        if row >= self.route_cargo_amounts().len() {
            return;
        }
        let ceiling = stock.get(row).map(|r| r.qty).unwrap_or(0);
        if let Some(n) = self
            .run
            .as_mut()
            .and_then(|run| run.route_cargo_amounts.get_mut(row))
        {
            *n = f(*n, ceiling).min(ceiling);
        }
    }

    pub(crate) fn handle_route_cargo_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_dispatch_destination = None;
                run.route_cargo_amounts.clear();
            }
            self.status_line = None;
            self.leave_site_screen(Mode::Playing);
            return;
        }
        match self
            .run
            .as_ref()
            .and_then(|run| run.pending_dispatch_destination)
        {
            Some(RouteDestinationId::Settlement(destination)) => {
                self.handle_settlement_cargo_key(destination, key)
            }
            Some(RouteDestinationId::Outpost(tile)) => self.handle_outpost_cargo_key(tile, key),
            None => self.leave_site_screen(Mode::Playing),
        }
    }

    /// `Mode::RouteCargo`'s settlement branch — the original manifest
    /// builder, unchanged in every particular but its own entry point.
    fn handle_settlement_cargo_key(&mut self, destination: SettlementKey, key: GameKey) {
        let Some(game) = self.game() else { return };
        let stock = game.base_stock();
        if self.route_cargo_amounts().len() != stock.len() {
            if let Some(run) = &mut self.run {
                run.route_cargo_amounts = vec![0; stock.len()];
            }
        }
        self.menu_selected = self.menu_selected.min(stock.len().saturating_sub(1));

        match key {
            GameKey::Up | GameKey::Down | GameKey::PageUp | GameKey::PageDown => {
                self.scroll(key, stock.len())
            }
            GameKey::Char('T') => {
                if let Some(run) = &mut self.run {
                    run.route_standing = !run.route_standing;
                }
            }
            GameKey::Char('N') => {
                if let Some(run) = &mut self.run {
                    run.route_cargo_amounts.iter_mut().for_each(|n| *n = 0);
                }
            }
            GameKey::Left => self.edit_route_cargo_row(&stock, |n, _| n.saturating_sub(1)),
            GameKey::Right => self.edit_route_cargo_row(&stock, |n, _| n.saturating_add(1)),
            GameKey::ShiftLeft => self.edit_route_cargo_row(&stock, |_, _| 0),
            GameKey::ShiftRight => self.edit_route_cargo_row(&stock, |_, ceiling| ceiling),
            GameKey::CtrlLeft => self.edit_route_cargo_row(&stock, |n, _| halve(n, 0)),
            GameKey::CtrlRight => self.edit_route_cargo_row(&stock, halve),
            GameKey::Enter => {
                let cargo = route_cargo_manifest(self.route_cargo_amounts(), &stock);
                let standing = self.run.as_ref().is_some_and(|run| run.route_standing);
                let Some(game) = self.game_mut() else { return };
                match game.dispatch_route(destination, cargo, standing) {
                    Ok(()) => {
                        if let Some(run) = &mut self.run {
                            run.pending_dispatch_destination = None;
                            run.route_cargo_amounts.clear();
                            run.route_standing = false;
                        }
                        self.status_line = None;
                        self.leave_site_screen(Mode::Playing);
                    }
                    Err(e) => {
                        let line = route_refusal_line(game, e);
                        self.refuse(line);
                    }
                }
            }
            _ => {}
        }
    }

    /// `Mode::RouteCargo`'s outpost branch — no manifest to build, so only
    /// standing and dispatch itself are reachable, `RouteCargoBasket`'s own
    /// doc: `Game::dispatch_outpost_route` takes no cargo argument at all.
    fn handle_outpost_cargo_key(&mut self, tile: (i32, i32), key: GameKey) {
        match key {
            GameKey::Char('T') => {
                if let Some(run) = &mut self.run {
                    run.route_standing = !run.route_standing;
                }
            }
            GameKey::Enter => {
                let standing = self.run.as_ref().is_some_and(|run| run.route_standing);
                let Some(game) = self.game_mut() else { return };
                match game.dispatch_outpost_route(tile, standing) {
                    Ok(()) => {
                        if let Some(run) = &mut self.run {
                            run.pending_dispatch_destination = None;
                            run.route_standing = false;
                        }
                        self.status_line = None;
                        self.leave_site_screen(Mode::Playing);
                    }
                    Err(e) => {
                        let line = route_refusal_line(game, e);
                        self.refuse(line);
                    }
                }
            }
            _ => {}
        }
    }
}

/// `amounts` and `stock`, zipped down into what `Game::dispatch_route`
/// wants — every zero row dropped, since an untouched row is not part of
/// the manifest.
fn route_cargo_manifest(amounts: &[u32], stock: &[StockRow]) -> Vec<(ItemId, u32)> {
    amounts
        .iter()
        .zip(stock.iter())
        .filter(|(n, _)| **n > 0)
        .map(|(&n, row)| (row.item.clone(), n))
        .collect()
}
