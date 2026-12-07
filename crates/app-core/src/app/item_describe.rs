//! The inspect page: one copy, measured for one wearer, read-only.

use crate::*;

/// What `Mode::ItemDescribe` holds: the subject, and the screen it was
/// opened from with everything that screen held. A side trip returns to its
/// origin as it left it, so the origin's state is held by value here rather
/// than left on `Run` (a pack action page keeps its copy, the caravan its
/// basket).
#[derive(Clone, Debug)]
pub struct ItemDescribeScreen {
    pub inspect: GearInspect,
    /// `None` when the origin held nothing, so Esc is a plain `go`.
    pub origin: Option<Box<ScreenState>>,
}

impl App {
    /// Opens the inspect page on `copy`, measured for `wearer`, returning to
    /// the screen it is opened from on Esc.
    ///
    /// **The one way into `Mode::ItemDescribe`.** Eight screens reach it and
    /// each has to hand over the subject and the wearer: a page that
    /// inherited the previous screen's subject or wearer would describe the
    /// wrong copy or price it for the wrong body. The way back is read off
    /// the open screen, so it cannot name a different one.
    pub(crate) fn open_gear_inspect(&mut self, copy: GearCopy, wearer: Option<Entity>) {
        let inspect = GearInspect {
            copy,
            wearer,
            from: self.mode(),
        };
        let origin = self.place.snapshot();
        self.enter(ScreenState::ItemDescribe(ItemDescribeScreen {
            inspect,
            origin,
        }));
    }

    /// Inspects whatever `wearer` has in `slot`, or says there is nothing
    /// there. An empty slot names no item, and a page about no item is worse
    /// than a line saying so — the same call `open_equip_swap` makes about a
    /// picker with no rows.
    pub(crate) fn inspect_worn(&mut self, wearer: Option<Entity>, slot: EquipmentSlot) {
        let Some(game) = self.game() else { return };
        let entity = wearer.unwrap_or_else(|| game.player_entity());
        match game.worn(entity, slot) {
            Some(worn) => self.open_gear_inspect(worn.copy, wearer),
            None => {
                let line = format!("Nothing in the {} slot.", slot.label());
                self.refuse(line);
            }
        }
    }

    /// The describe page is read-only: any key steps back to whichever
    /// screen opened it.
    pub(crate) fn handle_item_describe_key(&mut self, _key: GameKey) {
        let Some(screen) = self.place.item_describe().cloned() else {
            return;
        };
        match screen.origin {
            Some(state) => self.enter(*state),
            None => self.go(screen.inspect.from),
        }
    }
}
