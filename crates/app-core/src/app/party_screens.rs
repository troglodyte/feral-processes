//! The pages of the party menu that act on one picked program: rename,
//! refactor and develop. Each holds the program picked on the page before.

use crate::*;

/// `Mode::RenamePet`: the program being renamed, captured when `N` is pressed
/// rather than re-read from the highlight on Enter, because the roster
/// reorders itself around a name change; and the characters typed so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameScreen {
    pub pet: Entity,
    pub input: String,
}

/// `Mode::CompanionEquip`: the program whose three slots are on show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompanionEquipScreen {
    pub program: Entity,
}

/// `Mode::RefactorItem`: the program whose upgrade is being picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefactorScreen {
    pub target: Entity,
}

/// `Mode::DevelopProgram`, or its talent-refund confirm while `respec` is
/// set: the program whose rings and talents are being spent on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DevelopScreen {
    pub target: Entity,
    pub respec: bool,
}

impl DevelopScreen {
    pub fn mode(&self) -> Mode {
        if self.respec {
            Mode::RespecTalentsConfirm
        } else {
            Mode::DevelopProgram
        }
    }
}
