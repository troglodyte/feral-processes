//! The town screens: the page a bump or `x` opens, its market and its board.
//! One state because all three are about the same settlement and the market
//! and board return to the page, so each holds the key it was opened on.

use crate::*;
use feral_processes_engine::settlements::SettlementKey;

#[derive(Clone, Debug)]
pub enum SettlementScreen {
    /// `Mode::Settlement`: the town's own page.
    Page { key: SettlementKey },
    /// `Mode::SettlementMarket`, with how many of each row the basket holds.
    /// Index-aligned with `Game::settlement_view`'s drawn list, which is safe
    /// for `CaravanScreen`'s reason: editing costs no tick and neither list
    /// can change without one. Cleared on the way in and out, so a basket
    /// from an earlier visit never survives to be committed.
    Market {
        key: SettlementKey,
        amounts: Vec<u32>,
    },
    /// `Mode::SettlementBoard`: the town's job board.
    Board { key: SettlementKey },
}

impl SettlementScreen {
    pub fn key(&self) -> SettlementKey {
        match self {
            SettlementScreen::Page { key }
            | SettlementScreen::Market { key, .. }
            | SettlementScreen::Board { key } => *key,
        }
    }

    pub fn mode(&self) -> Mode {
        match self {
            SettlementScreen::Page { .. } => Mode::Settlement,
            SettlementScreen::Market { .. } => Mode::SettlementMarket,
            SettlementScreen::Board { .. } => Mode::SettlementBoard,
        }
    }

    /// The town's page, opened on `key`.
    pub fn page(key: SettlementKey) -> ScreenState {
        ScreenState::Settlement(SettlementScreen::Page { key })
    }

    /// The market, opened with an empty basket.
    pub fn market(key: SettlementKey) -> ScreenState {
        ScreenState::Settlement(SettlementScreen::Market {
            key,
            amounts: Vec::new(),
        })
    }

    pub fn board(key: SettlementKey) -> ScreenState {
        ScreenState::Settlement(SettlementScreen::Board { key })
    }
}
