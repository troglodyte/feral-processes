//! The inventory list, its per-item action page, and erasing a stack.

use crate::app::list_filter::filter_matches;
use crate::*;

/// The equipped Weapon/Armor/Module rows that lead the pack list. The
/// filter never hides them.
pub(crate) const INVENTORY_SLOT_ROWS: usize = 3;

/// Indices into the pack (`player_status().inventory`) that `filter` leaves,
/// by displayed name. The handler and the gui both read the list through it.
pub fn inventory_visible(game: &Game, filter: &str) -> Vec<usize> {
    let status = game.player_status();
    let names: Vec<String> = status
        .inventory
        .iter()
        .map(|row| game.copy_name(&row.copy))
        .collect();
    filter_matches(names.iter().map(String::as_str), filter)
}

/// Indices into `rows` that `filter` leaves. The Unequip row names no item,
/// so like the pack's slot rows it is always shown, where it stands.
pub fn equip_swap_visible(rows: &[SwapRow], filter: &str) -> Vec<usize> {
    let kept = filter_matches(rows.iter().map(|r| r.label.trim()), filter);
    (0..rows.len())
        .filter(|i| matches!(rows[*i].choice, SwapChoice::Unequip) || kept.contains(i))
        .collect()
}

impl App {
    /// `[A]` on the inventory and companion equip pages. The report is a
    /// confirmation for the status line, like fuse-all's; only a refusal
    /// is history.
    pub(crate) fn autofit(&mut self, wearer: Entity) {
        let Some(game) = self.game_mut() else { return };
        match game.autofit(wearer) {
            Ok(report) => self.status_line = Some(report.message),
            Err(e) => self.refuse(e),
        }
    }

    /// Opens the inspect page on `copy`, measured for `wearer`, returning to
    /// `from` on Esc.
    ///
    /// **The one way into `Mode::ItemDescribe`.** Seven screens reach it and
    /// each has to hand over all three: a page that inherited the previous
    /// screen's subject, wearer or return mode would describe the wrong copy,
    /// price it for the wrong body, or strand the player a screen out.
    pub(crate) fn open_gear_inspect(&mut self, copy: GearCopy, wearer: Option<Entity>, from: Mode) {
        if let Some(run) = &mut self.run {
            run.pending_inspect = Some(GearInspect { copy, wearer, from });
        }
        self.mode = Mode::ItemDescribe;
    }

    /// Inspects whatever `wearer` has in `slot`, or says there is nothing
    /// there. An empty slot names no item, and a page about no item is worse
    /// than a line saying so — the same call `open_equip_swap` makes about a
    /// picker with no rows.
    pub(crate) fn inspect_worn(&mut self, wearer: Option<Entity>, slot: EquipmentSlot, from: Mode) {
        let Some(game) = self.game() else { return };
        let entity = wearer.unwrap_or_else(|| game.player_entity());
        match game.worn(entity, slot) {
            Some(worn) => self.open_gear_inspect(worn.copy, wearer, from),
            None => {
                let line = format!("Nothing in the {} slot.", slot.label());
                self.refuse(line);
            }
        }
    }

    /// The keys page is read-only: Up/Down move the highlight and nothing
    /// else resolves, so sell, fuse, inspect and equip cannot reach a row
    /// that is not an item.
    pub(crate) fn handle_phase_keys_key(&mut self, key: GameKey) {
        self.scroll(
            key,
            feral_processes_engine::tuning::PHASE_KEY_COUNT as usize,
        );
    }

    /// The first three rows are the equipped slots
    /// (Weapon/Armor/Module) and open `Mode::EquipSwap` for that slot;
    /// unequipped inventory items follow and open `Mode::InventoryItemAction` for the selected item.
    pub(crate) fn handle_inventory_key(&mut self, key: GameKey) {
        if self.take_filter_key(key) {
            return;
        }
        let Some(game) = self.game() else { return };
        let inventory = game.player_status().inventory;
        let visible = inventory_visible(game, self.filter_text());
        let total = INVENTORY_SLOT_ROWS + visible.len();
        // The pack row under a highlight position, past the slot rows. The
        // one place a position becomes a source row.
        let pack_row = |pos: usize| {
            pos.checked_sub(INVENTORY_SLOT_ROWS)
                .and_then(|p| visible.get(p))
                .map(|&src| &inventory[src])
        };

        // Sell one of the highlighted item without the item-action page,
        // the trader picker and the quantity page in between. The three
        // equipment slot rows come first, so only rows past them are items.
        if key == GameKey::Char('S') {
            if let Some(copy) = pack_row(self.menu_selected).map(|row| row.copy.clone()) {
                self.quick_sell_from_inventory(copy);
            }
            return;
        }

        // Fuses every matching pair in cargo for one turn, rather than the
        // action page's `[U]` per stack.
        if key == GameKey::Char('U') {
            if let Some(game) = self.game_mut() {
                match game.fuse_all_items() {
                    // A confirmation, not a refusal: it says what the key
                    // did, and nothing else visible from behind this popup
                    // says it. Only the `Err` half is history.
                    Ok(msg) => self.status_line = Some(msg),
                    Err(e) => self.refuse(e),
                }
            }
            return;
        }

        // Uppercase only: a lowercase letter is the page filter's.
        if key == GameKey::Char('A') {
            if let Some(player) = self.game().map(Game::player_entity) {
                self.autofit(player);
            }
            return;
        }

        // Reads the highlighted row rather than picking one, so it works on
        // a worn slot and a cargo stack alike.
        if key == GameKey::Char('I') {
            match self.menu_selected {
                idx @ 0..=2 => self.inspect_worn(None, EquipmentSlot::ALL[idx], Mode::Inventory),
                idx => {
                    if let Some(row) = pack_row(idx) {
                        self.open_gear_inspect(row.copy.clone(), None, Mode::Inventory);
                    }
                }
            }
            return;
        }

        // The store, not the pack. The same key on the map lands on the
        // same page, in it, so Esc means the same from both.
        // The cursor is already in the page here, so it needs no moving.
        if key == GameKey::Char('D') {
            self.mode = Mode::DownedPrograms;
            return;
        }

        let Some(idx) = self.selected_index(key, total) else {
            return;
        };
        let slot = match idx {
            0 => Some(EquipmentSlot::Weapon),
            1 => Some(EquipmentSlot::Armor),
            2 => Some(EquipmentSlot::Module),
            _ => None,
        };
        if let Some(slot) = slot {
            self.open_equip_swap(slot);
            return;
        }
        if let Some(row) = pack_row(idx) {
            if let Some(run) = &mut self.run {
                run.pending_inventory_item = Some(row.copy.clone());
            }
            self.mode = Mode::InventoryItemAction;
        }
    }

    /// Which row each equipment slot sits on, so Esc can put the highlight
    /// back where the player left it. The inventory leads with the three
    /// slots and `Mode::CompanionEquip` is nothing but them, so one answer
    /// serves both — it is `EquipmentSlot::ALL`'s order, which is also the
    /// order both screens draw.
    pub(crate) fn slot_row(slot: EquipmentSlot) -> usize {
        EquipmentSlot::ALL
            .iter()
            .position(|s| *s == slot)
            .unwrap_or(0)
    }

    /// Opens the replacement picker for `slot`, unless there is nothing to
    /// pick. An occupied slot always offers to be emptied, so the empty case
    /// only arises for a bare slot with no gear in cargo that fits it —
    /// where opening a picker with no rows would just be a dead end.
    fn open_equip_swap(&mut self, slot: EquipmentSlot) {
        let Some(game) = self.game() else { return };
        let wearer = game.player_entity();
        if equip_swap_rows(game, wearer, slot).is_empty() {
            let line = format!("Nothing in cargo fits your {} slot.", slot.label());
            self.refuse(line);
            return;
        }
        if let Some(run) = &mut self.run {
            run.pending_swap_slot = Some(slot);
        }
        // The inventory's highlight indexes a different list from this one,
        // and can sit well past its end.
        self.menu_selected = 0;
        self.mode = Mode::EquipSwap;
    }

    /// Picks a replacement for `pending_swap_slot`, or empties it.
    ///
    /// Both outcomes are one engine call that already handles the exchange:
    /// `Game::equip` returns the outgoing item to cargo itself, so a swap is
    /// never an unequip followed by an equip — which could strand the player
    /// bare-handed if the second half were refused.
    ///
    /// `pending_swap_target` decides both the wearer and where Esc goes: the
    /// screen a picker returns to is the one that opened it. It is cleared on
    /// *every* exit, the commit path included, so a later swap opened from
    /// the inventory can never inherit a program from an earlier one.
    pub(crate) fn handle_equip_swap_key(&mut self, key: GameKey) {
        let Some(slot) = self.run.as_ref().and_then(|run| run.pending_swap_slot) else {
            self.mode = Mode::Inventory;
            return;
        };
        if self.take_filter_key(key) {
            return;
        }
        let target = self.run.as_ref().and_then(|run| run.pending_swap_target);
        let done = |app: &mut Self| {
            if let Some(run) = &mut app.run {
                run.pending_swap_slot = None;
            }
            if let Some(run) = &mut app.run {
                run.pending_swap_target = None;
            }
            app.menu_selected = Self::slot_row(slot);
            match target {
                Some(_) => app.mode = Mode::CompanionEquip,
                None => app.mode = Mode::Inventory,
            }
        };
        if key == GameKey::Esc {
            done(self);
            return;
        }
        let Some(game) = self.game() else { return };
        let wearer = target.unwrap_or_else(|| game.player_entity());
        // Wear lands only on what is worn, so its condition has to be
        // readable from the slot itself. The view backs out to the player's
        // inventory, so a companion's slot does not open it. Uppercase for
        // `I`'s reason.
        if key == GameKey::Char('R') {
            let worn = game.worn(wearer, slot).map(|w| w.copy);
            match (target, worn) {
                (Some(_), _) => self.refuse("Only your own slots open the refit status."),
                (None, None) => self.refuse("That slot is empty."),
                (None, Some(copy)) => {
                    if let Some(run) = &mut self.run {
                        run.refit_copy = Some(copy);
                    }
                    if let Some(run) = &mut self.run {
                        run.pending_swap_slot = None;
                    }
                    // Esc from the bench returns to the inventory, so land
                    // on this slot's row as backing out of here would.
                    self.menu_selected = Self::slot_row(slot);
                    self.status_line = None;
                    self.mode = Mode::RefitCopy;
                }
            }
            return;
        }
        // The picker is where the question is actually asked — its rows name
        // candidates the player does not own the consequences of yet. The
        // unequip row names no item and so opens nothing.
        if key == GameKey::Char('I') {
            let rows = equip_swap_rows(game, wearer, slot);
            let visible = equip_swap_visible(&rows, self.filter_text());
            let row = visible
                .get(self.menu_selected)
                .and_then(|&src| rows.into_iter().nth(src));
            if let Some(SwapRow {
                choice: SwapChoice::Equip(copy),
                ..
            }) = row
            {
                self.open_gear_inspect(copy, target, Mode::EquipSwap);
            }
            return;
        }
        let rows = equip_swap_rows(game, wearer, slot);
        let visible = equip_swap_visible(&rows, self.filter_text());
        let Some(pos) = self.selected_index(key, visible.len()) else {
            return;
        };
        let Some(SwapRow { choice, .. }) = rows.into_iter().nth(visible[pos]) else {
            return;
        };
        let Some(game) = self.game_mut() else { return };
        let outcome = match &choice {
            SwapChoice::Equip(copy) => game.equip(wearer, copy),
            SwapChoice::Unequip => game.unequip(wearer, slot),
        };
        self.report(outcome);
        done(self);
    }

    /// Sells one `item` to the trader in range, or asks which one.
    ///
    /// Two traders is a question this key cannot answer — their buyback
    /// shelves are separate, so which shop you sell to decides where the
    /// goods can be bought back. Rather than pick a shop on the player's
    /// behalf it opens the existing picker with the item already decided,
    /// which is the `TradeOrigin::Inventory` path.
    fn quick_sell_from_inventory(&mut self, copy: GearCopy) {
        let Some(game) = self.game_mut() else { return };
        let traders = traders_in_range(game);
        match traders.as_slice() {
            [] => {
                self.status_line =
                    Some("Nothing in range buys anything. Find a trading post.".to_string())
            }
            [only] => {
                let structure = *only;
                self.execute_trade(structure, TradeChoice::Sell(copy), 1);
            }
            _ => {
                self.pending_trade_choice = Some(TradeChoice::Sell(copy));
                self.trade_origin = TradeOrigin::Inventory;
                self.mode = Mode::Trade;
            }
        }
    }

    pub(crate) fn handle_inventory_item_action_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_inventory_item = None;
            }
            self.mode = Mode::Inventory;
            return;
        }
        let Some(copy) = self
            .run
            .as_ref()
            .and_then(|run| run.pending_inventory_item.clone())
        else {
            self.mode = Mode::Inventory;
            return;
        };
        let actions: Vec<char> = {
            let Some(game) = self.game_mut() else {
                self.mode = Mode::Inventory;
                return;
            };
            inventory_item_actions(game, &copy.item)
                .into_iter()
                .map(|(k, _)| k)
                .collect()
        };
        let idx = self
            .selected_index(key, actions.len())
            .or_else(|| match key {
                GameKey::Char(c) => actions.iter().position(|&o| o == c.to_ascii_lowercase()),
                _ => None,
            });
        if idx.map(|i| actions[i]) == Some('x') {
            if let Some(run) = &mut self.run {
                run.pending_erase = Some(copy);
            }
            if let Some(run) = &mut self.run {
                run.erase_quantity_input.clear();
            }
            self.mode = Mode::EraseQuantity;
            if let Some(run) = &mut self.run {
                run.pending_inventory_item = None;
            }
            return;
        }
        if idx.map(|i| actions[i]) == Some('s') {
            self.begin_sale_from_inventory(copy);
            return;
        }
        if idx.map(|i| actions[i]) == Some('d') || key == GameKey::Char('I') {
            // `pending_inventory_item` deliberately survives: Esc comes back
            // here, to the action list for this same copy.
            self.open_gear_inspect(copy, None, Mode::InventoryItemAction);
            return;
        }
        if idx.map(|i| actions[i]) == Some('m') {
            if let Some(run) = &mut self.run {
                run.mod_copy = Some(copy);
            }
            if let Some(run) = &mut self.run {
                run.pending_inventory_item = None;
            }
            self.status_line = None;
            self.mode = Mode::ModCopy;
            return;
        }
        if idx.map(|i| actions[i]) == Some('r') {
            if let Some(run) = &mut self.run {
                run.refit_copy = Some(copy);
            }
            if let Some(run) = &mut self.run {
                run.pending_inventory_item = None;
            }
            self.status_line = None;
            self.mode = Mode::RefitCopy;
            return;
        }
        if idx.map(|i| actions[i]) == Some('p') {
            if let Some(run) = &mut self.run {
                run.pending_trap = Some(copy.item.clone());
            }
            if let Some(run) = &mut self.run {
                run.pending_inventory_item = None;
            }
            self.status_line = None;
            self.mode = Mode::TrapDirection;
            return;
        }
        if idx.map(|i| actions[i]) == Some('c') {
            let Some(game) = self.game_mut() else { return };
            game.use_item(&copy.item);
            self.status_line = None;
            if let Some(run) = &mut self.run {
                run.pending_inventory_item = None;
            }
            self.mode = Mode::Inventory;
            return;
        }
        let Some(game) = self.game_mut() else { return };
        // Equipping clears the status line (its result shows in the equipment
        // panel); a fuse hands back a confirmation to surface, since it
        // changes nothing else visible from behind the inventory popup. Both
        // report a refusal on the status line.
        let wearer = game.player_entity();
        // `Ok(None)` clears the line, `Ok(Some)` confirms, `Err` refuses.
        // Taken as one value while the `game` borrow is live and acted on
        // once it has ended, because `refuse` wants the whole of `self`.
        let outcome = match idx.map(|i| actions[i]) {
            Some('e') => game.equip(wearer, &copy).map(|()| None),
            Some('u') => game.fuse_item(&copy).map(Some),
            _ => return,
        };
        match outcome {
            Ok(msg) => self.status_line = msg,
            Err(e) => self.refuse(e),
        }
        if let Some(run) = &mut self.run {
            run.pending_inventory_item = None;
        }
        self.mode = Mode::Inventory;
    }

    /// Starts a sale of `item` from the inventory rather than from the
    /// trader's list, reusing the same quantity page the trader flow ends
    /// on. With exactly one trading post in range there is nothing to
    /// choose, so the picker is skipped; with several the player still has
    /// to say which, and `Mode::Trade` already asks that question.
    ///
    /// `[S]ell` is only listed when a post is in range at all
    /// (`inventory_item_actions`), so the empty case is unreachable from
    /// the menu and falls back to the inventory rather than inventing an
    /// error for it.
    fn begin_sale_from_inventory(&mut self, copy: GearCopy) {
        let Some(game) = self.game_mut() else { return };
        let posts: Vec<_> = game
            .view_entities(MENU_SCAN_RADIUS, MENU_SCAN_RADIUS)
            .into_iter()
            .filter(|e| e.can_trade)
            .collect();
        self.trade_origin = TradeOrigin::Inventory;
        self.pending_trade_choice = Some(TradeChoice::Sell(copy));
        self.trade_quantity_input.clear();
        match posts.as_slice() {
            [] => {
                self.pending_trade_choice = None;
                self.mode = Mode::Inventory;
            }
            [only] => {
                self.pending_trade_structure = Some(only.entity);
                self.mode = Mode::TradeQuantity;
            }
            _ => self.mode = Mode::Trade,
        }
    }

    /// The describe page is read-only: any key steps back to the actions.
    pub(crate) fn handle_item_describe_key(&mut self, _key: GameKey) {
        // Back to whichever screen opened it. `pending_inspect` is taken
        // rather than read, so a later page cannot inherit this one's return
        // mode the way `pending_swap_target` must not outlive its picker.
        self.mode = self
            .run
            .as_mut()
            .and_then(|run| run.pending_inspect.take())
            .map(|inspect| inspect.from)
            .unwrap_or(Mode::InventoryItemAction);
    }

    /// Second page of the erase flow: how many units of `pending_erase` to
    /// destroy. `[A]` erases the whole stack, matching the pre-cap
    /// behavior. An empty input on Enter means 1.
    pub(crate) fn handle_erase_quantity_key(&mut self, key: GameKey) {
        let Some(copy) = self.run.as_ref().and_then(|run| run.pending_erase.clone()) else {
            self.mode = Mode::Inventory;
            return;
        };
        let stack_qty = self
            .game()
            .map(|g| {
                g.player_status()
                    .inventory
                    .iter()
                    .find(|r| r.copy == copy)
                    .map(|r| r.qty)
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        let typed = self
            .run
            .as_ref()
            .map(|run| run.erase_quantity_input.clone())
            .unwrap_or_default();
        match key {
            GameKey::Esc => {
                if let Some(run) = &mut self.run {
                    run.pending_erase = None;
                }
                if let Some(run) = &mut self.run {
                    run.erase_quantity_input.clear();
                }
                self.mode = Mode::Inventory;
            }
            GameKey::Backspace => {
                if let Some(run) = &mut self.run {
                    run.erase_quantity_input.pop();
                }
            }
            GameKey::Char(c) if c.is_ascii_digit() && typed.len() < 4 => {
                if let Some(run) = &mut self.run {
                    run.erase_quantity_input.push(c);
                }
            }
            GameKey::Char('a') | GameKey::Char('A') => {
                self.commit_erase(copy, stack_qty);
            }
            GameKey::Enter => {
                let quantity: u32 = if typed.is_empty() {
                    1
                } else {
                    typed.parse().unwrap_or(0)
                };
                self.commit_erase(copy.clone(), quantity);
            }
            _ => {}
        }
    }

    /// Calls `Game::erase_item` and returns to the inventory screen. A
    /// quantity of 0 is a silent no-op rather than a round-trip to the
    /// engine for an error, matching `commit_craft`.
    fn commit_erase(&mut self, copy: GearCopy, quantity: u32) {
        if let Some(run) = &mut self.run {
            run.pending_erase = None;
        }
        if let Some(run) = &mut self.run {
            run.erase_quantity_input.clear();
        }
        self.mode = Mode::Inventory;
        if quantity == 0 {
            return;
        }
        if let Some(game) = self.game_mut() {
            let outcome = game.erase_item(&copy, quantity);
            self.report(outcome);
        }
    }
}
