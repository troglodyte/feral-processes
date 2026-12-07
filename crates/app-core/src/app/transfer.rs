//! The transfer picker's two ends: what it opens on, and where the basket
//! goes. Everything between them — the key table, the cursor, the two
//! ceilings — is `app/basket.rs`.

use crate::run::game_of;
use crate::*;

/// What the transfer picker holds: the offer snapshotted when it opened
/// (one entry per item, then the carriers), the signed amount asked of each
/// (**negative puts in, positive takes out**), the two shared put ceilings
/// and which door the basket spends through.
///
/// Snapshotted rather than re-derived per keypress, the opposite of the
/// trade screen: the amounts are indexed into the rows, so re-deriving opens
/// a gap where the two lengths disagree. Nothing ticks while a menu is open,
/// so the snapshot cannot go stale — the commit is the first tick.
///
/// `i64` rather than a pair of `u32`s: one signed number is what makes a
/// row's two ends one axis the arrows walk along, and it is wide enough
/// that a magnitude clamped against a modded Depot's `u32` capacity cannot
/// overflow.
#[derive(Clone, Debug)]
pub struct TransferScreen {
    pub rows: Vec<TransferEntry>,
    pub amounts: Vec<i64>,
    /// Room left across the adjacent Depots, shared across the rows (see
    /// `put_available`). **`None` is "no Depot beside you"; `Some(0)` is "a
    /// Depot with nothing left"** — never infer the `None` from a zero, or
    /// the screen claims the base is full beside an Extractor.
    pub room: Option<u32>,
    /// Free slots across the adjacent Quarantine Racks, `room`'s counterpart
    /// on the carrier axis. A plain `u32`: the screen says nothing about
    /// racks that a zero could be mistaken for.
    pub rack_room: u32,
    pub source: TransferSource,
}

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
        self.menu_selected = 0;
        self.enter(ScreenState::Transfer(TransferScreen {
            amounts: vec![0; entries.len()],
            rows: entries,
            room,
            rack_room,
            source,
        }));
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
        if let (Some(screen), Some(run)) = (self.place.transfer(), &mut self.run) {
            let basket = screen.basket_request();
            if !basket.is_empty() {
                match screen.source {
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
