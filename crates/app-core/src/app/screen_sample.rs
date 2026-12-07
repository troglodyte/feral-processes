//! One sample state per screen that holds data, for the tests and the gui's
//! census to `enter`, so neither keeps its own copy and a new `ScreenState`
//! variant is named in one place.

use crate::{
    AllocationFor, AllocationOrigin, AllocationScreen, App, BattlePickScreen, BoxScreen, BoxTool,
    BreedScreen, BuildProgramScreen, CaravanScreen, CellDescribeScreen, CompanionEquipScreen,
    CompilingScreen, CraftQuantityScreen, DepotFilterScreen, DevelopScreen, DirectionScreen,
    DownedScreen, EndingPages, Entity, EquipSwapScreen, EraseScreen, ExtractScreen,
    FarmRecipeScreen, FieldRoutineScreen, FuseScreen, Game, GearCopy, GearInspect,
    ItemActionScreen, ItemDescribeScreen, LevelUpOrigin, LevelUpScreen, MENU_SCAN_RADIUS,
    MachineRecipeScreen, ManifestOrigin, ManifestScreen, MemoriesOrigin, MemoriesScreen,
    ModCopyScreen, Mode, NotificationScreen, OutpostScreen, PendingBuild, PerkBoughtScreen,
    QuantityInput, RefactorScreen, RefitCopyScreen, RemoveConfirmScreen, RenameScreen,
    RigToolScreen, RouteCargoScreen, RouteDestinationId, RoutinesScreen, ScreenState,
    SettlementScreen, SiphonScreen, SortieSquadScreen, SpliceRigScreen, StaffScreen,
    StatAllocation, StructureManifestScreen, TacticalAimScreen, TacticalEmulateScreen,
    TacticalIntent, TargetAim, TextField, TradeChoice, TradeOrigin, TradeScreen, TransferScreen,
    WorkOrderScreen, WorldMapScreen, screen,
};
use feral_processes_engine::StatOwner;
use feral_processes_engine::items::{EquipmentSlot, ItemId};
use feral_processes_engine::notifications::Notification;
use feral_processes_engine::views::{DepotFilterView, MachineRecipeView, RigToolView};
use feral_processes_engine::views::{DuelComparison, LevelUpReport, PerkPreview, PerkReport};

/// The state a screen that holds data opens with, drawn from `game`.
/// Entities are `PLACEHOLDER`s where a painter reads only the view, and real
/// ones where it looks the entity up: a screen that names programs takes them
/// from the game's own roster, so `None` is a mode that holds nothing *or* a
/// game that owns too few to name. A census needing the second answer puts
/// programs in the game rather than a dangling entity in the state.
#[doc(hidden)]
pub fn sample_state(mode: Mode, game: &mut Game) -> Option<ScreenState> {
    let pets: Vec<Entity> = game.owned_pets().iter().map(|p| p.entity).collect();
    let recipe = |pending| {
        ScreenState::MachineRecipe(MachineRecipeScreen {
            machine: Entity::PLACEHOLDER,
            view: MachineRecipeView {
                tile: (1, 1),
                name: "machine".into(),
                current: None,
                held: 0,
                rows: Vec::new(),
            },
            pending,
        })
    };
    Some(match mode {
        Mode::RigTool => ScreenState::RigTool(RigToolScreen {
            rig: Entity::PLACEHOLDER,
            view: RigToolView {
                tile: (1, 1),
                name: "rig".into(),
                installed: None,
                candidates: Vec::new(),
                built_in: false,
            },
        }),
        Mode::DepotFilter => ScreenState::DepotFilter(DepotFilterScreen {
            depot: Entity::PLACEHOLDER,
            view: DepotFilterView {
                tile: (1, 1),
                room: 3,
                rows: Vec::new(),
            },
        }),
        Mode::MachineRecipe => recipe(None),
        Mode::MachineRecipeConfirm => recipe(Some(ItemId::from("core_fragment"))),
        Mode::SpliceRig => ScreenState::SpliceRig(SpliceRigScreen {
            view: game.implant_view(),
            confirm: None,
        }),
        Mode::Siphon => ScreenState::Siphon(SiphonScreen {
            siphon: Entity::PLACEHOLDER,
        }),
        Mode::FuseSecond | Mode::FuseName => ScreenState::Fuse(FuseScreen {
            first: *pets.first()?,
            second: if mode == Mode::FuseName {
                Some(*pets.get(1)?)
            } else {
                None
            },
            name: String::new(),
        }),
        Mode::Breed | Mode::BreedSecond | Mode::BreedConfirm => {
            let first = (mode != Mode::Breed)
                .then(|| pets.first().copied())
                .flatten();
            let second = (mode == Mode::BreedConfirm)
                .then(|| pets.get(1).copied())
                .flatten();
            if (mode != Mode::Breed && first.is_none())
                || (mode == Mode::BreedConfirm && second.is_none())
            {
                return None;
            }
            ScreenState::Breed(BreedScreen {
                bay: None,
                first,
                second,
            })
        }
        Mode::RenamePet => ScreenState::Rename(RenameScreen {
            pet: *pets.first()?,
            input: String::new(),
        }),
        Mode::Routines | Mode::RoutineInstall => ScreenState::Routines(RoutinesScreen {
            holder: *pets.first()?,
            installing: mode == Mode::RoutineInstall,
        }),
        Mode::RefactorItem => ScreenState::Refactor(RefactorScreen {
            target: *pets.first()?,
        }),
        Mode::DevelopProgram | Mode::RespecTalentsConfirm => ScreenState::Develop(DevelopScreen {
            target: *pets.first()?,
            respec: mode == Mode::RespecTalentsConfirm,
        }),
        Mode::ExtractPick | Mode::ExtractConfirm => ScreenState::Extract(ExtractScreen {
            program: *pets.first()?,
            index: (mode == Mode::ExtractConfirm).then_some(0),
        }),
        Mode::FieldRoutineAlly | Mode::FieldRoutineCell => {
            ScreenState::FieldRoutine(FieldRoutineScreen {
                index: 0,
                cursor: (mode == Mode::FieldRoutineCell).then_some((0, 0)),
            })
        }
        Mode::DownedPrograms => ScreenState::Downed(DownedScreen { program: 0 }),
        Mode::InventoryItemAction => ScreenState::ItemAction(ItemActionScreen {
            copy: GearCopy::plain(ItemId::from("crash_handler")),
        }),
        Mode::EraseQuantity => ScreenState::Erase(EraseScreen {
            copy: GearCopy::plain(ItemId::from("crash_handler")),
            input: QuantityInput::default(),
        }),
        Mode::ModCopy | Mode::ModPickAffix => {
            let mut screen = ModCopyScreen::new(GearCopy::plain(ItemId::from("nullsteel_plate")));
            screen.picking = mode == Mode::ModPickAffix;
            ScreenState::ModCopy(screen)
        }
        Mode::RefitCopy => ScreenState::RefitCopy(RefitCopyScreen {
            copy: GearCopy::plain(ItemId::from("nullsteel_plate")),
        }),
        Mode::EquipSwap => ScreenState::EquipSwap(EquipSwapScreen {
            slot: EquipmentSlot::Weapon,
            target: None,
        }),
        Mode::CompanionEquip => ScreenState::CompanionEquip(CompanionEquipScreen {
            program: *pets.first()?,
        }),
        Mode::Trade => ScreenState::Trade(TradeScreen::Picker {
            choice: None,
            origin: TradeOrigin::Trader,
        }),
        Mode::TradeAction | Mode::TradeQuantity | Mode::TradeProgramConfirm => {
            // A real post in range: the pages read its stock, so a dangling
            // entity would draw nothing and say nothing.
            let structure = game
                .view_entities(MENU_SCAN_RADIUS, MENU_SCAN_RADIUS)
                .into_iter()
                .find(|e| e.can_trade)?
                .entity;
            ScreenState::Trade(match mode {
                Mode::TradeAction => TradeScreen::Action { structure },
                Mode::TradeQuantity => TradeScreen::Quantity {
                    structure,
                    choice: TradeChoice::Sell(GearCopy::plain(ItemId::from("core_fragment"))),
                    origin: TradeOrigin::Trader,
                    input: QuantityInput::default(),
                },
                _ => TradeScreen::ProgramConfirm {
                    structure,
                    option: game.program_sale_options(structure).into_iter().next()?,
                },
            })
        }
        Mode::CraftQuantity => {
            ScreenState::CraftQuantity(CraftQuantityScreen::new(ItemId::from("ice_breaker")))
        }
        Mode::Compiling => ScreenState::Compiling(CompilingScreen::default()),
        Mode::WorkOrderQuantity => {
            ScreenState::WorkOrder(WorkOrderScreen::new(ItemId::from("ice_breaker")))
        }
        Mode::Transfer => ScreenState::Transfer(TransferScreen {
            rows: Vec::new(),
            amounts: Vec::new(),
            room: None,
            rack_room: 0,
            source: crate::TransferSource::Base(feral_processes_engine::TransferAt::PackOnly),
        }),
        Mode::Caravan => ScreenState::Caravan(CaravanScreen::default()),
        Mode::Excavate | Mode::ExcavateBrush | Mode::Stockpile | Mode::WallBox => {
            let tool = match mode {
                Mode::Stockpile => BoxTool::Stockpile,
                Mode::WallBox => BoxTool::WallBox,
                _ => BoxTool::Excavate,
            };
            let mut state = BoxScreen::new(tool, game.field_pos().unwrap_or((0, 0)));
            state.picking_brush = mode == Mode::ExcavateBrush;
            ScreenState::Box(state)
        }
        Mode::FarmRecipe => ScreenState::FarmRecipe(FarmRecipeScreen {
            plot: game.structure_report().into_iter().next()?.entity,
        }),
        Mode::Settlement | Mode::SettlementMarket | Mode::SettlementBoard => {
            // A real town in range: the pages read its record, and the report
            // refuses a key it does not know.
            let entities: Vec<Entity> = game
                .view_entities(MENU_SCAN_RADIUS, MENU_SCAN_RADIUS)
                .into_iter()
                .map(|e| e.entity)
                .collect();
            let key = entities.into_iter().find_map(|e| game.settlement_key(e))?;
            match mode {
                Mode::Settlement => SettlementScreen::page(key),
                Mode::SettlementMarket => SettlementScreen::market(key),
                _ => SettlementScreen::board(key),
            }
        }
        Mode::OutpostVisit | Mode::OutpostPost | Mode::OutpostName => {
            let tile = game.outpost_marks().first()?.tile;
            ScreenState::Outpost(match mode {
                Mode::OutpostVisit => OutpostScreen::Visit { tile },
                Mode::OutpostPost => OutpostScreen::Post { tile },
                _ => {
                    let mut name = TextField::default();
                    name.set(game.outpost_destination_name(tile));
                    OutpostScreen::Name { tile, name }
                }
            })
        }
        Mode::SortieSquad => ScreenState::SortieSquad(SortieSquadScreen {
            site: game.sortie_board()?.into_iter().next()?.id,
            squad: Vec::new(),
        }),
        Mode::RouteCargo => ScreenState::RouteCargo(RouteCargoScreen::new(
            RouteDestinationId::Outpost(game.outpost_marks().first()?.tile),
        )),
        Mode::WorldMap => ScreenState::WorldMap(WorldMapScreen {
            center: game.world_map((0, 0), 0).map_or((0, 0), |v| v.party),
            list_focused: false,
        }),
        Mode::Direction => ScreenState::Direction(DirectionScreen::Build {
            structure: "extractor".into(),
        }),
        Mode::BuildProgram => ScreenState::BuildProgram(BuildProgramScreen {
            pending: PendingBuild::Deploy {
                structure: "extractor".into(),
                dx: 1,
                dy: 0,
            },
        }),
        Mode::RemoveConfirm | Mode::StructureAssign => {
            // A real structure: the staffing page reads its report row.
            let structure = game.structure_report().into_iter().next()?.entity;
            if mode == Mode::StructureAssign {
                ScreenState::Staff(StaffScreen { structure })
            } else {
                ScreenState::RemoveConfirm(RemoveConfirmScreen { home: structure })
            }
        }
        Mode::ItemDescribe => ScreenState::ItemDescribe(ItemDescribeScreen {
            inspect: GearInspect {
                copy: GearCopy::plain(ItemId::from("crash_handler")),
                wearer: None,
                from: Mode::Inventory,
            },
            origin: None,
        }),
        Mode::Notification => ScreenState::Notification(NotificationScreen {
            note: Notification {
                title: "A notice".into(),
                body: "Something happened.".into(),
                sprite: None,
                glyph: '!',
                color: feral_processes_engine::components::GlyphColor::Yellow,
                category: None,
                detail: None,
                ftue_key: None,
                subject: None,
                silence_key: None,
            },
        }),
        Mode::LevelUp => ScreenState::LevelUp(LevelUpScreen {
            report: LevelUpReport {
                from_level: 1,
                to_level: 2,
                stats: Vec::new(),
                duel: sample_duel(),
                perk_points_gained: 1,
                perk_points_unspent: 1,
                stat_points_gained: 1,
                stat_points_unspent: 1,
            },
            origin: LevelUpOrigin::Map,
        }),
        Mode::PerkBought => ScreenState::PerkBought(PerkBoughtScreen {
            report: PerkReport {
                name: "A perk".into(),
                level: 1,
                description: "It helps.".into(),
                preview: PerkPreview {
                    stats: Vec::new(),
                    duel: sample_duel(),
                },
            },
        }),
        Mode::Ending => ScreenState::Ending(EndingPages {
            screens: game.ending_screens(),
            page: 0,
        }),
        Mode::BattleTarget => ScreenState::BattlePick(BattlePickScreen::Target(TargetAim::Party)),
        Mode::BattleAlly => ScreenState::BattlePick(BattlePickScreen::Ally { ability: 0 }),
        Mode::BattleEmulate => ScreenState::BattlePick(BattlePickScreen::Emulate { ability: 0 }),
        Mode::TacticalAim => ScreenState::TacticalAim(TacticalAimScreen {
            cursor: (0, 0),
            intent: TacticalIntent::Swing,
        }),
        Mode::TacticalEmulate => ScreenState::TacticalEmulate(TacticalEmulateScreen { index: 0 }),
        Mode::AllocateStats => {
            // The player's own banked points, whether or not any are banked:
            // the page draws from the allocation it is handed.
            let player = game.player_entity();
            ScreenState::Allocation(Box::new(AllocationScreen {
                allocation: StatAllocation::new(
                    AllocationFor::Owned(StatOwner::Player),
                    3,
                    game.derived_base(player),
                    game.attribute_db(),
                    game.attributes_of(player),
                ),
                spent: Default::default(),
                duel: None,
                origin: AllocationOrigin::default(),
            }))
        }
        Mode::StructureManifest => {
            // A real structure: the sheet reads its report.
            ScreenState::StructureManifest(StructureManifestScreen {
                structure: game.structure_report().into_iter().next()?.entity,
            })
        }
        Mode::Manifest | Mode::Dossier => {
            // The player's own sheet: always there to read.
            let sheet = ManifestScreen::new(game.player_entity(), ManifestOrigin::Map);
            if mode == Mode::Dossier {
                ScreenState::Dossier(sheet)
            } else {
                ScreenState::Manifest(sheet)
            }
        }
        Mode::CompanionMemories => ScreenState::Memories(MemoriesScreen {
            program: *pets.first()?,
            origin: MemoriesOrigin::Roster(Mode::Companion),
            return_row: 0,
        }),
        Mode::CellDescribe => ScreenState::CellDescribe(CellDescribeScreen {
            text: Some("You see a wall.".into()),
        }),
        _ => return None,
    })
}

fn sample_duel() -> DuelComparison {
    DuelComparison {
        zone: 1,
        hit_chance: (0.5, 0.6),
        per_swing: (4.0, 5.0),
        swings_to_win: (4, 3),
        swings_to_down_you: (6, 7),
    }
}

impl App {
    /// Opens `mode` the way a test or a gui fixture should: `go` for a screen
    /// that holds nothing, `enter` with its sample for one that does.
    #[doc(hidden)]
    pub fn open_for_test(&mut self, mode: Mode) {
        if !screen(mode).holds_state {
            self.set_mode_for_test(mode);
            return;
        }
        let game = self
            .run
            .as_mut()
            .map(|run| &mut run.game)
            .expect("a screen that holds data is sampled from a run");
        let state = sample_state(mode, game)
            .unwrap_or_else(|| panic!("{mode:?} has no sample in this game"));
        self.enter(state);
    }
}
