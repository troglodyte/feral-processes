//! The transfer picker's two ends: what it opens on, and where the basket
//! goes. Everything between them — the key table, the cursor, the two
//! ceilings — is `app/basket.rs`.

use crate::run::game_of;
use crate::*;

impl App {
    /// Snapshots the offer and opens the picker with every row at zero.
    ///
    /// `room` comes straight from `Game::transfer_room_at` and is passed
    /// through untouched: `None` is "no Depot beside you", `Some(0)` is "a
    /// Depot with nothing left", and the screen has to be able to tell them
    /// apart.
    pub(crate) fn open_transfer(
        &mut self,
        rows: Vec<TransferRow>,
        carriers: Vec<TransferCarrier>,
        room: Option<u32>,
        rack_room: u32,
        source: TransferSource,
    ) {
        // Items first, carriers after: a carrier row's position less the
        // item count is its index into `Game::rack_offer_at`, which is what
        // `basket_request` hands the commit door.
        let entries: Vec<TransferEntry> = rows
            .into_iter()
            .map(TransferEntry::Item)
            .chain(carriers.into_iter().map(TransferEntry::Carrier))
            .collect();
        if let Some(run) = &mut self.run {
            run.basket_amounts = vec![0; entries.len()];
        }
        if let Some(run) = &mut self.run {
            run.basket_rows = entries;
        }
        if let Some(run) = &mut self.run {
            run.basket_room = room;
        }
        if let Some(run) = &mut self.run {
            run.basket_rack_room = rack_room;
        }
        if let Some(run) = &mut self.run {
            run.transfer_source = source;
        }
        self.menu_selected = 0;
        self.mode = Mode::Transfer;
    }

    /// Opens the picker on one structure's shelves, or on the pack's downed
    /// programs alone. A structure that is not a rack carries no carrier
    /// rows: the pack's downed programs have nowhere to go there.
    pub(crate) fn open_transfer_for(&mut self, at: TransferAt) {
        let Some(game) = game_of(&self.run) else {
            return;
        };
        let rack_room = match at {
            TransferAt::Structure(e) => game.rack_room_open(e),
            TransferAt::PackOnly => 0,
        };
        let carriers = match at {
            TransferAt::Structure(e) if game.rack_slots(e) == 0 => Vec::new(),
            _ => game.rack_offer_at(at),
        };
        let (rows, room) = (game.transfer_offer_at(at), game.transfer_room_at(at));
        self.open_transfer(rows, carriers, room, rack_room, TransferSource::Base(at));
    }

    /// Moves the basket and closes the screen.
    ///
    /// The two halves are split out of one signed list here rather than kept
    /// as two lists in `App`: the row is the thing the player edits, and a
    /// row has one amount.
    ///
    /// An all-zero basket never reaches the engine. `Game::transfer_items_at`
    /// and `Game::take_from_outpost` already make that request a no-op, so
    /// calling through would be harmless today — but then two places would
    /// both have to keep the no-op true.
    ///
    /// No `status_line`: the engine has already logged what moved, and the
    /// log pane is where a haul is reported.
    ///
    /// **`TransferSource` decides which door the basket spends through, and
    /// nothing else about the screen changes.** An outpost's rows are
    /// `can_put: 0` (`Game::outpost_transfer_offer`), so `basket.give` is
    /// always empty there — `Game::take_from_outpost` only ever sees a
    /// take.
    pub(crate) fn commit_transfer(&mut self) {
        if let Some(run) = &mut self.run {
            let basket = run.basket_request();
            if !basket.is_empty() {
                match run.transfer_source {
                    TransferSource::Base(at) => {
                        run.game.transfer_items_at(at, &basket);
                    }
                    TransferSource::Outpost(tile) => {
                        self.status_line = run.game.take_from_outpost(tile, &basket).err();
                    }
                }
            }
        }
        self.leave_basket();
    }
}
