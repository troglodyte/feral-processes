//! What each screen is, in one exhaustive table.
//!
//! `Mode` is a plain id; the facts about a screen that used to be spread over
//! five hand lists (`is_battle`'s match, the renderer's status-banner list,
//! the Shift/Ctrl fold list, `Screen::filter_home`, `popup_parent`) are one
//! row each here. `screen` has no `_` arm, so a new mode is a compile error
//! until it has a row; most share one with their kin.

use crate::{
    AllocationScreen, App, BattlePickScreen, BoxScreen, BreedScreen, BuildProgramScreen,
    CaravanScreen, CellDescribeScreen, CompanionEquipScreen, CompilingScreen, CraftQuantityScreen,
    DepotFilterScreen, DevelopScreen, DirectionScreen, DownedScreen, EndingPages, EquipSwapScreen,
    EraseScreen, ExtractScreen, FarmRecipeScreen, FieldRoutineScreen, FuseScreen, ItemActionScreen,
    ItemDescribeScreen, LevelUpScreen, MachineRecipeScreen, ManifestScreen, MemoriesScreen,
    ModCopyScreen, Mode, NotificationScreen, OutpostScreen, PerkBoughtScreen, RefactorScreen,
    RefitCopyScreen, RemoveConfirmScreen, RenameScreen, RigToolScreen, RouteCargoScreen,
    RoutinesScreen, SettlementScreen, SiphonScreen, SortieSquadScreen, SpliceRigScreen,
    StaffScreen, StructureManifestScreen, TacticalAimScreen, TacticalEmulateScreen, TradeScreen,
    TransferScreen, WorkOrderScreen, WorldMapScreen,
};

/// The data a screen holds while it is open. A mode that holds nothing is
/// `Legacy`: its data still lives on `Run`, and migrates here one family at a
/// time (ADR 0014). A family may share one variant, its struct deriving the
/// `Mode` from its own fields (`MachineRecipeScreen`).
#[derive(Debug, Clone, Default)]
pub enum ScreenState {
    #[default]
    Legacy,
    RigTool(RigToolScreen),
    DepotFilter(DepotFilterScreen),
    MachineRecipe(MachineRecipeScreen),
    SpliceRig(SpliceRigScreen),
    Siphon(SiphonScreen),
    Fuse(FuseScreen),
    Breed(BreedScreen),
    Rename(RenameScreen),
    Routines(RoutinesScreen),
    Refactor(RefactorScreen),
    Develop(DevelopScreen),
    Extract(ExtractScreen),
    FieldRoutine(FieldRoutineScreen),
    Downed(DownedScreen),
    ItemDescribe(ItemDescribeScreen),
    ItemAction(ItemActionScreen),
    Erase(EraseScreen),
    ModCopy(ModCopyScreen),
    RefitCopy(RefitCopyScreen),
    EquipSwap(EquipSwapScreen),
    CompanionEquip(CompanionEquipScreen),
    Trade(TradeScreen),
    CraftQuantity(CraftQuantityScreen),
    Compiling(CompilingScreen),
    WorkOrder(WorkOrderScreen),
    Transfer(TransferScreen),
    Caravan(CaravanScreen),
    Direction(DirectionScreen),
    BuildProgram(BuildProgramScreen),
    RemoveConfirm(RemoveConfirmScreen),
    Staff(StaffScreen),
    Box(BoxScreen),
    FarmRecipe(FarmRecipeScreen),
    Settlement(SettlementScreen),
    Outpost(OutpostScreen),
    SortieSquad(SortieSquadScreen),
    RouteCargo(RouteCargoScreen),
    WorldMap(WorldMapScreen),
    Notification(NotificationScreen),
    LevelUp(LevelUpScreen),
    PerkBought(PerkBoughtScreen),
    Ending(EndingPages),
    BattlePick(BattlePickScreen),
    TacticalAim(TacticalAimScreen),
    TacticalEmulate(TacticalEmulateScreen),
    Allocation(Box<AllocationScreen>),
    StructureManifest(StructureManifestScreen),
    Manifest(ManifestScreen),
    Dossier(ManifestScreen),
    Memories(MemoriesScreen),
    CellDescribe(CellDescribeScreen),
}

impl ScreenState {
    /// The screen this state is, `None` for `Legacy`.
    pub fn mode(&self) -> Option<Mode> {
        match self {
            ScreenState::Legacy => None,
            ScreenState::RigTool(_) => Some(Mode::RigTool),
            ScreenState::DepotFilter(_) => Some(Mode::DepotFilter),
            ScreenState::MachineRecipe(s) => Some(s.mode()),
            ScreenState::SpliceRig(_) => Some(Mode::SpliceRig),
            ScreenState::Siphon(_) => Some(Mode::Siphon),
            ScreenState::Fuse(s) => Some(s.mode()),
            ScreenState::Breed(s) => Some(s.mode()),
            ScreenState::Rename(_) => Some(Mode::RenamePet),
            ScreenState::Routines(s) => Some(s.mode()),
            ScreenState::Refactor(_) => Some(Mode::RefactorItem),
            ScreenState::Develop(s) => Some(s.mode()),
            ScreenState::Extract(s) => Some(s.mode()),
            ScreenState::FieldRoutine(s) => Some(s.mode()),
            ScreenState::Downed(_) => Some(Mode::DownedPrograms),
            ScreenState::ItemDescribe(_) => Some(Mode::ItemDescribe),
            ScreenState::ItemAction(_) => Some(Mode::InventoryItemAction),
            ScreenState::Erase(_) => Some(Mode::EraseQuantity),
            ScreenState::ModCopy(s) => Some(s.mode()),
            ScreenState::RefitCopy(_) => Some(Mode::RefitCopy),
            ScreenState::EquipSwap(_) => Some(Mode::EquipSwap),
            ScreenState::CompanionEquip(_) => Some(Mode::CompanionEquip),
            ScreenState::Trade(s) => Some(s.mode()),
            ScreenState::CraftQuantity(_) => Some(Mode::CraftQuantity),
            ScreenState::Compiling(_) => Some(Mode::Compiling),
            ScreenState::WorkOrder(_) => Some(Mode::WorkOrderQuantity),
            ScreenState::Transfer(_) => Some(Mode::Transfer),
            ScreenState::Caravan(_) => Some(Mode::Caravan),
            ScreenState::Direction(_) => Some(Mode::Direction),
            ScreenState::BuildProgram(_) => Some(Mode::BuildProgram),
            ScreenState::RemoveConfirm(_) => Some(Mode::RemoveConfirm),
            ScreenState::Staff(_) => Some(Mode::StructureAssign),
            ScreenState::Box(s) => Some(s.mode()),
            ScreenState::FarmRecipe(_) => Some(Mode::FarmRecipe),
            ScreenState::Settlement(s) => Some(s.mode()),
            ScreenState::Outpost(s) => Some(s.mode()),
            ScreenState::SortieSquad(_) => Some(Mode::SortieSquad),
            ScreenState::RouteCargo(_) => Some(Mode::RouteCargo),
            ScreenState::WorldMap(_) => Some(Mode::WorldMap),
            ScreenState::Notification(_) => Some(Mode::Notification),
            ScreenState::LevelUp(_) => Some(Mode::LevelUp),
            ScreenState::PerkBought(_) => Some(Mode::PerkBought),
            ScreenState::Ending(_) => Some(Mode::Ending),
            ScreenState::BattlePick(s) => Some(s.mode()),
            ScreenState::TacticalAim(_) => Some(Mode::TacticalAim),
            ScreenState::TacticalEmulate(_) => Some(Mode::TacticalEmulate),
            ScreenState::Allocation(_) => Some(Mode::AllocateStats),
            ScreenState::StructureManifest(_) => Some(Mode::StructureManifest),
            ScreenState::Manifest(_) => Some(Mode::Manifest),
            ScreenState::Dossier(_) => Some(Mode::Dossier),
            ScreenState::Memories(_) => Some(Mode::CompanionMemories),
            ScreenState::CellDescribe(_) => Some(Mode::CellDescribe),
        }
    }
}

/// The open screen: which mode, and the data it holds. Both fields are
/// private to this module, so `App::go` and `App::enter` are the only
/// writers and a screen that holds data cannot be open without it.
///
/// Handlers reach their state through `App::place` rather than a `&mut self`
/// method, so a borrow of it and a borrow of `self.run` are disjoint fields:
/// `self.place.rig_tool_mut()` beside `self.run.as_mut()` compiles.
#[derive(Debug, Clone)]
pub struct Place {
    mode: Mode,
    state: ScreenState,
}

impl Place {
    pub(crate) fn new(mode: Mode) -> Self {
        Self {
            mode,
            state: ScreenState::Legacy,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// What this screen holds, for a side trip to return to it by value; `None`
    /// for a screen that holds nothing, which a plain `go` reopens.
    pub(crate) fn snapshot(&self) -> Option<Box<ScreenState>> {
        (!matches!(self.state, ScreenState::Legacy)).then(|| Box::new(self.state.clone()))
    }

    /// `App::go` on the field alone, for a handler that holds a borrow of
    /// `self.run` and so cannot call a `&mut self` method.
    ///
    /// A handler holding a `run` borrow has a run, so a missed door lands on
    /// the map.
    pub(crate) fn go(&mut self, mode: Mode) {
        self.go_or(mode, Mode::Playing);
    }

    /// `go`, landing on `fallback` if `mode` holds state. A debug build
    /// panics there; a release build must not strand the player on a screen
    /// with no data, whose handler returns early and takes Esc with it. This
    /// is the one recovery path, so a handler carries no go-back branch of
    /// its own for missing state.
    pub(crate) fn go_or(&mut self, mode: Mode, fallback: Mode) {
        debug_assert!(
            !screen(mode).holds_state,
            "{mode:?} holds state: open it with `enter`"
        );
        *self = Self::new(landing(mode, fallback));
    }

    /// `App::enter` on the field alone.
    pub(crate) fn enter(&mut self, state: ScreenState) {
        let mode = state
            .mode()
            .expect("`enter` takes the state of a screen that holds data");
        debug_assert!(
            screen(mode).holds_state || screen(mode).may_hold_state,
            "{mode:?} has no row marked `holds_state` or `may_hold_state`"
        );
        *self = Self { mode, state };
    }

    /// Re-derives the mode from the held state, after an in-place write that
    /// moved a family between its screens (a recipe asking its confirm).
    pub(crate) fn resync(&mut self) {
        if let Some(mode) = self.state.mode() {
            self.mode = mode;
        }
    }
}

/// Where `go` to `mode` lands: `mode`, unless it holds data that `go` cannot
/// supply.
pub(crate) fn landing(mode: Mode, fallback: Mode) -> Mode {
    if screen(mode).holds_state {
        fallback
    } else {
        mode
    }
}

/// One `Option<&T>` reader per `ScreenState` variant, on `Place` for a
/// handler that holds a borrow of `run`, and on `App` for the renderer and the
/// tests.
macro_rules! held {
    ($($variant:ident($ty:ty): $get:ident;)*) => {
        impl Place {
            $(
                pub(crate) fn $get(&self) -> Option<&$ty> {
                    match &self.state {
                        ScreenState::$variant(s) => Some(s),
                        _ => None,
                    }
                }
            )*
        }

        impl App {
            $(
                pub fn $get(&self) -> Option<&$ty> {
                    self.place.$get()
                }
            )*
        }
    };
}

/// The in-place writers, for the screens that re-read or edit what they hold.
/// A write that changes which `Mode` the state is calls `Place::resync`.
macro_rules! held_mut {
    ($($variant:ident($ty:ty): $get_mut:ident;)*) => {
        impl Place {
            $(
                pub(crate) fn $get_mut(&mut self) -> Option<&mut $ty> {
                    match &mut self.state {
                        ScreenState::$variant(s) => Some(s),
                        _ => None,
                    }
                }
            )*
        }
    };
}

held! {
    RigTool(RigToolScreen): rig_tool;
    DepotFilter(DepotFilterScreen): depot_filter;
    MachineRecipe(MachineRecipeScreen): machine_recipe;
    SpliceRig(SpliceRigScreen): splice_rig;
    Siphon(SiphonScreen): siphon;
    Fuse(FuseScreen): fuse;
    Breed(BreedScreen): breed;
    Rename(RenameScreen): rename;
    Routines(RoutinesScreen): routines;
    Refactor(RefactorScreen): refactor;
    Develop(DevelopScreen): develop;
    Extract(ExtractScreen): extract;
    FieldRoutine(FieldRoutineScreen): field_routine;
    Downed(DownedScreen): downed;
    ItemDescribe(ItemDescribeScreen): item_describe;
    ItemAction(ItemActionScreen): item_action;
    Erase(EraseScreen): erase;
    ModCopy(ModCopyScreen): mod_copy;
    RefitCopy(RefitCopyScreen): refit_copy;
    EquipSwap(EquipSwapScreen): equip_swap;
    CompanionEquip(CompanionEquipScreen): companion_equip;
    Trade(TradeScreen): trade;
    CraftQuantity(CraftQuantityScreen): craft_quantity;
    Compiling(CompilingScreen): compiling;
    WorkOrder(WorkOrderScreen): work_order;
    Transfer(TransferScreen): transfer;
    Caravan(CaravanScreen): caravan;
    Direction(DirectionScreen): direction;
    BuildProgram(BuildProgramScreen): build_program;
    RemoveConfirm(RemoveConfirmScreen): remove_confirm;
    Staff(StaffScreen): staff;
    Box(BoxScreen): box_screen;
    FarmRecipe(FarmRecipeScreen): farm_recipe;
    Settlement(SettlementScreen): settlement;
    Outpost(OutpostScreen): outpost;
    SortieSquad(SortieSquadScreen): sortie_squad;
    RouteCargo(RouteCargoScreen): route_cargo;
    WorldMap(WorldMapScreen): world_map_screen;
    Notification(NotificationScreen): notification;
    LevelUp(LevelUpScreen): level_up;
    PerkBought(PerkBoughtScreen): perk_bought;
    Ending(EndingPages): ending;
    BattlePick(BattlePickScreen): battle_pick;
    TacticalAim(TacticalAimScreen): tactical_aim;
    TacticalEmulate(TacticalEmulateScreen): tactical_emulate;
    Allocation(Box<AllocationScreen>): allocation;
    StructureManifest(StructureManifestScreen): structure_manifest_screen;
    Manifest(ManifestScreen): manifest_screen;
    Dossier(ManifestScreen): dossier_screen;
    Memories(MemoriesScreen): memories;
    CellDescribe(CellDescribeScreen): cell_describe;
}

held_mut! {
    RigTool(RigToolScreen): rig_tool_mut;
    DepotFilter(DepotFilterScreen): depot_filter_mut;
    MachineRecipe(MachineRecipeScreen): machine_recipe_mut;
    SpliceRig(SpliceRigScreen): splice_rig_mut;
    Fuse(FuseScreen): fuse_mut;
    Breed(BreedScreen): breed_mut;
    Rename(RenameScreen): rename_mut;
    Routines(RoutinesScreen): routines_mut;
    Develop(DevelopScreen): develop_mut;
    Extract(ExtractScreen): extract_mut;
    FieldRoutine(FieldRoutineScreen): field_routine_mut;
    Erase(EraseScreen): erase_mut;
    ModCopy(ModCopyScreen): mod_copy_mut;
    Trade(TradeScreen): trade_mut;
    CraftQuantity(CraftQuantityScreen): craft_quantity_mut;
    Compiling(CompilingScreen): compiling_mut;
    WorkOrder(WorkOrderScreen): work_order_mut;
    Transfer(TransferScreen): transfer_mut;
    Caravan(CaravanScreen): caravan_mut;
    Box(BoxScreen): box_screen_mut;
    Settlement(SettlementScreen): settlement_mut;
    Outpost(OutpostScreen): outpost_mut;
    SortieSquad(SortieSquadScreen): sortie_squad_mut;
    RouteCargo(RouteCargoScreen): route_cargo_mut;
    WorldMap(WorldMapScreen): world_map_mut;
    Ending(EndingPages): ending_mut;
    TacticalAim(TacticalAimScreen): tactical_aim_mut;
    Allocation(Box<AllocationScreen>): allocation_mut;
}

impl Place {
    /// The sheet on show, on the manifest or on its dossier: one subject,
    /// one face, paged by the same keys.
    pub(crate) fn manifest_sheet(&self) -> Option<&ManifestScreen> {
        match &self.state {
            ScreenState::Manifest(s) | ScreenState::Dossier(s) => Some(s),
            _ => None,
        }
    }

    pub(crate) fn manifest_sheet_mut(&mut self) -> Option<&mut ManifestScreen> {
        match &mut self.state {
            ScreenState::Manifest(s) | ScreenState::Dossier(s) => Some(s),
            _ => None,
        }
    }
}

impl App {
    /// The sheet on show, on the manifest or on its dossier.
    pub fn manifest_sheet(&self) -> Option<&ManifestScreen> {
        self.place.manifest_sheet()
    }
}

impl App {
    pub fn mode(&self) -> Mode {
        self.place.mode
    }

    /// Opens a screen that needs no data, and drops whatever the last one
    /// held.
    pub fn go(&mut self, mode: Mode) {
        let fallback = if self.run.is_some() {
            Mode::Playing
        } else {
            Mode::MainMenu
        };
        self.place.go_or(mode, fallback);
    }

    /// Opens a screen that holds data: the only way to one.
    pub fn enter(&mut self, state: ScreenState) {
        self.place.enter(state);
    }

    /// Puts the app on a screen that holds no data without going through its
    /// door. A screen that does hold data needs `enter` with a state (see
    /// `open_for_test`), or it would be open with none. Production code calls
    /// `go` or `enter`.
    #[doc(hidden)]
    pub fn set_mode_for_test(&mut self, mode: Mode) {
        assert!(
            !screen(mode).holds_state,
            "{mode:?} holds state: `enter` it with a sample (`open_for_test`)"
        );
        self.place = Place::new(mode);
    }
}

/// What draws beneath a screen, before the screen's own painter runs.
/// The renderer's outer match names the painter (app-core cannot, ADR 0018);
/// this is the part of that choice a rule elsewhere also needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Under {
    /// The screen paints the whole window itself.
    Nothing,
    /// The surface map, drawn first.
    Map,
    /// The battle roster.
    Battle,
    MainMenu,
    ArenaBuilder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    /// A refusal raised on this screen has no popup of its own to land in,
    /// so the renderer draws it on a strip along the bottom edge. **This
    /// is the exception rather than the rule**: every mode that draws a popup
    /// shows a refusal inside it, under the title, where the player is
    /// already looking. What is left is the surfaces that are not popups: the map, which draws it over its log
    /// pane, the full-pane maps, the notices drawn over the map with no
    /// `draw_popup`, the battle roster (a refusal raised in a fight is the
    /// only one the log never keeps, so the strip is the whole of how it
    /// reaches the player), and the two Sprite Forge screens.
    pub banner: bool,
    /// Part of an intrusion, or a picker over one. `Mode::is_battle` reads
    /// it, and it gates the reveal.
    ///
    /// **The tactical modes are deliberately not battle modes**, though they
    /// are fights: a tactical fight narrates as it resolves rather than
    /// holding lines back, so gated in here every line a body's turn logged
    /// would be paced out at `REVEAL_LINES_PER_SECOND` and would swallow a
    /// keypress each. It also routes `Fx` to the battle screen's layer, and
    /// a tactical fight is drawn on the map. `BattleResult` *is* one: the
    /// closing roster's bars are still settling as the last lines scroll in,
    /// so wiping the ghost trail would cut the animation off.
    pub battle: bool,
    /// Takes Shift/Ctrl+arrow, as the transfer picker, the caravan basket,
    /// the creation wizard's Points step and `AllocateStats` do (they share
    /// the basket's key idiom). Every other screen has the four modified
    /// arrows folded to bare `Left`/`Right` before its handler sees them, so
    /// the frontend can always send the modified form and Shift+Left still
    /// walks the player west on the map. **Miss one here and its modified
    /// arrows silently become plain steps**; nothing fails anywhere.
    pub modified_arrows: bool,
    /// Takes typed filter text. See `list_filter`.
    pub filter_home: bool,
    /// The row a freshly opened screen highlights, where it is fixed. A
    /// confirm for something irreversible opens on its "No" row. Screens
    /// whose row depends on state are answered by `App::opening_row`.
    pub opens_on: usize,
    /// The hub screen this popup is a child of: the hub's frame stays up
    /// behind it, though the nav never sees its keys.
    pub popup_parent: Option<Mode>,
    /// Its data lives in a `ScreenState` variant, so `App::enter` opens it
    /// and `App::go` refuses to.
    pub holds_state: bool,
    /// It opens on a bare `go` as well, and `enter` may hand it state: a
    /// page that is a hub page with no data of its own, or with a pick made
    /// elsewhere (the Breed page, the Downed Programs list and its drill-down).
    /// Reached by a hub's page turn it holds nothing and reads the world.
    pub may_hold_state: bool,
    pub under: Under,
}

/// A screen that paints the whole window and has no special rule.
const OWN: Screen = Screen {
    banner: false,
    battle: false,
    modified_arrows: false,
    filter_home: false,
    opens_on: 0,
    popup_parent: None,
    holds_state: false,
    may_hold_state: false,
    under: Under::Nothing,
};

/// A popup over the map, with no special rule.
const MAP: Screen = Screen {
    under: Under::Map,
    ..OWN
};

pub fn screen(mode: Mode) -> Screen {
    match mode {
        Mode::MainMenu
        | Mode::Achievements
        | Mode::GameplayOptions
        | Mode::AudioOptions
        | Mode::GraphicsOptions
        | Mode::SpriteOptions
        | Mode::ManualOptions
        | Mode::QuitRunConfirm
        | Mode::LoadGame
        | Mode::SaveAction
        | Mode::GameOver
        | Mode::ArenaBuilder
        | Mode::ArenaLoad
        | Mode::ArenaPick
        | Mode::ArenaResult => OWN,
        Mode::FieldRoutineCell => Screen {
            banner: true,
            holds_state: true,
            ..OWN
        },
        Mode::FrameMap | Mode::SpritePicker | Mode::SpriteEditor => Screen {
            banner: true,
            ..OWN
        },
        Mode::WorldMap => Screen {
            banner: true,
            holds_state: true,
            ..OWN
        },
        Mode::CreateCharacter => Screen {
            modified_arrows: true,
            ..OWN
        },
        Mode::Battle => Screen {
            battle: true,
            banner: true,
            ..OWN
        },
        Mode::BattleResult => Screen {
            battle: true,
            banner: true,
            ..OWN
        },
        Mode::BattleItem | Mode::BattleSpecial => Screen {
            battle: true,
            under: Under::Battle,
            ..OWN
        },
        Mode::BattleTarget | Mode::BattleAlly | Mode::BattleEmulate => Screen {
            battle: true,
            holds_state: true,
            under: Under::Battle,
            ..OWN
        },
        Mode::QuitAppConfirm => Screen {
            under: Under::MainMenu,
            ..OWN
        },
        Mode::ArenaSave => Screen {
            under: Under::ArenaBuilder,
            ..OWN
        },
        Mode::TacticalBattle => Screen {
            banner: true,
            ..MAP
        },
        Mode::TacticalAim => Screen {
            banner: true,
            holds_state: true,
            ..MAP
        },
        Mode::TacticalEmulate => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::Notification | Mode::LevelUp | Mode::PerkBought | Mode::Ending => Screen {
            banner: true,
            holds_state: true,
            ..MAP
        },
        Mode::DevItemPicker
        | Mode::Inventory
        | Mode::StackMarket
        | Mode::Craft
        | Mode::PutDown
        | Mode::TacticalItem => Screen {
            filter_home: true,
            ..MAP
        },
        Mode::WeaponBuildPick => Screen {
            filter_home: true,
            popup_parent: Some(Mode::WeaponBuild),
            ..MAP
        },
        Mode::Transfer => Screen {
            modified_arrows: true,
            holds_state: true,
            ..MAP
        },
        Mode::Caravan => Screen {
            modified_arrows: true,
            may_hold_state: true,
            ..MAP
        },
        Mode::SettlementMarket => Screen {
            modified_arrows: true,
            holds_state: true,
            ..MAP
        },
        Mode::Settlement
        | Mode::SettlementBoard
        | Mode::OutpostVisit
        | Mode::OutpostPost
        | Mode::OutpostName => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::RouteCargo => Screen {
            modified_arrows: true,
            holds_state: true,
            ..MAP
        },
        Mode::SortieSquad => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::AllocateStats => Screen {
            modified_arrows: true,
            holds_state: true,
            ..MAP
        },
        Mode::CraftQuantity => Screen {
            modified_arrows: true,
            popup_parent: Some(Mode::Craft),
            holds_state: true,
            ..MAP
        },
        Mode::TradeProgramConfirm => Screen {
            opens_on: 1,
            holds_state: true,
            ..MAP
        },
        Mode::RespecPerksConfirm => Screen { opens_on: 1, ..MAP },
        Mode::TradeAction => Screen {
            filter_home: true,
            holds_state: true,
            ..MAP
        },
        Mode::TradeQuantity => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::Trade => Screen {
            may_hold_state: true,
            ..MAP
        },
        Mode::RespecTalentsConfirm | Mode::ExtractConfirm => Screen {
            opens_on: 1,
            holds_state: true,
            ..MAP
        },
        Mode::RenamePet
        | Mode::FieldRoutineAlly
        | Mode::RefactorItem
        | Mode::DevelopProgram
        | Mode::ExtractPick
        | Mode::Routines
        | Mode::RoutineInstall => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::WorkOrderPick => Screen {
            popup_parent: Some(Mode::WorkOrders),
            ..MAP
        },
        Mode::WorkOrderQuantity => Screen {
            popup_parent: Some(Mode::WorkOrders),
            holds_state: true,
            ..MAP
        },
        Mode::StructureAssign => Screen {
            popup_parent: Some(Mode::Structures),
            holds_state: true,
            ..MAP
        },
        Mode::Direction
        | Mode::BuildProgram
        | Mode::Excavate
        | Mode::ExcavateBrush
        | Mode::Stockpile
        | Mode::WallBox
        | Mode::FarmRecipe => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::Manifest
        | Mode::Dossier
        | Mode::CompanionMemories
        | Mode::CellDescribe
        | Mode::StructureManifest => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::RemoveConfirm => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::MachineRecipeConfirm => Screen {
            popup_parent: Some(Mode::MachineRecipe),
            holds_state: true,
            ..MAP
        },
        Mode::RigTool
        | Mode::DepotFilter
        | Mode::MachineRecipe
        | Mode::SpliceRig
        | Mode::Siphon => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::ItemDescribe
        | Mode::InventoryItemAction
        | Mode::EraseQuantity
        | Mode::ModCopy
        | Mode::ModPickAffix
        | Mode::RefitCopy
        | Mode::CompanionEquip => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::EquipSwap => Screen {
            filter_home: true,
            holds_state: true,
            ..MAP
        },
        Mode::FuseSecond | Mode::FuseName => Screen {
            holds_state: true,
            ..MAP
        },
        Mode::RoutineBuildPick | Mode::RoutineBuildName => Screen {
            popup_parent: Some(Mode::RoutineBuild),
            ..MAP
        },
        Mode::WeaponBuildName => Screen {
            popup_parent: Some(Mode::WeaponBuild),
            ..MAP
        },
        Mode::Compiling => Screen {
            popup_parent: Some(Mode::Craft),
            holds_state: true,
            ..MAP
        },
        Mode::BreedSecond | Mode::BreedConfirm => Screen {
            popup_parent: Some(Mode::Breed),
            holds_state: true,
            ..MAP
        },
        Mode::Breed | Mode::DownedPrograms => Screen {
            may_hold_state: true,
            ..MAP
        },
        Mode::Playing
        | Mode::TacticalRoutine
        | Mode::TacticalResult
        | Mode::Build
        | Mode::PinSubject
        | Mode::PinPrisoner
        | Mode::RoutineBuild
        | Mode::BuiltRoutines
        | Mode::WeaponBuild
        | Mode::WeaponSalvage
        | Mode::DevConsole
        | Mode::DevZonePicker
        | Mode::WorkOrders
        | Mode::BaseStaff
        | Mode::PhaseKeys
        | Mode::Tools
        | Mode::Companion
        | Mode::Fuse
        | Mode::RoutineTarget
        | Mode::FieldRoutine
        | Mode::Refactor
        | Mode::Develop
        | Mode::Extract
        | Mode::Dispatch
        | Mode::Perks
        | Mode::Research
        | Mode::RoutineResearch
        | Mode::AffixResearch
        | Mode::WeaponResearch
        | Mode::ContractsHeld
        | Mode::Contracts
        | Mode::Alerts
        | Mode::History
        | Mode::Compass
        | Mode::Structures
        | Mode::BaseOutput
        | Mode::BaseOverview
        | Mode::PartyPrograms
        | Mode::PartyRoutines
        | Mode::PartyMember
        | Mode::StaffWellbeing
        | Mode::StaffCoverage
        | Mode::StaffDiscontent
        | Mode::BaseMachines
        | Mode::BasePower
        | Mode::BaseStock
        | Mode::SiteStatus
        | Mode::SiteGoods
        | Mode::SiteRoutes
        | Mode::SiteJobs
        | Mode::SiteLog
        | Mode::OutpostStatus
        | Mode::OutpostCrew
        | Mode::OutpostStock
        | Mode::CaravanSchedule
        | Mode::RoutesInFlight
        | Mode::BuildOrders
        | Mode::DigOrders
        | Mode::FloorOrders
        | Mode::Recipes
        | Mode::Help
        | Mode::HelpPage
        | Mode::BasinExitConfirm
        | Mode::Escaped
        | Mode::ManifestIntro => MAP,
    }
}
