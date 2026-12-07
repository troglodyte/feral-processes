//! `App::go` and `App::enter`: a screen that holds data is opened with its
//! data, and leaves with it.

use super::support::*;
use crate::app::screen::landing;
use crate::*;
use feral_processes_engine::items::ids;

fn a_sample(mode: Mode) -> ScreenState {
    // A town page reads a settlement and an outpost page an outpost, so each
    // is sampled beside one, on the surface where they stand.
    let mut app = match mode {
        Mode::Settlement | Mode::SettlementMarket | Mode::SettlementBoard => {
            let mut app = test_app(7100);
            place_settlement_east_of_player(&mut app);
            app
        }
        Mode::OutpostVisit | Mode::OutpostPost | Mode::OutpostName | Mode::RouteCargo => {
            let mut app = test_app(7100);
            place_outpost_east_of_player(&mut app);
            app
        }
        Mode::SortieSquad => super::dispatch::app_at_a_relay(7100, &ids::CORE_FRAGMENT.into(), 1),
        _ => app_in_base_with_programs(7100, 2),
    };
    sample_state(mode, app.game_mut().unwrap()).expect("a held mode has a sample")
}

#[test]
fn enter_opens_the_mode_the_state_names() {
    let mut app = test_app(7101);
    app.enter(a_sample(Mode::RigTool));
    assert_eq!(app.mode(), Mode::RigTool);
    assert!(app.rig_tool().is_some());
}

#[test]
fn go_drops_what_the_last_screen_held() {
    let mut app = test_app(7102);
    app.enter(a_sample(Mode::RigTool));
    app.go(Mode::Playing);
    assert_eq!(app.mode(), Mode::Playing);
    assert!(app.rig_tool().is_none());
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "holds state")]
fn go_refuses_a_screen_that_holds_data() {
    let mut app = test_app(7103);
    app.go(Mode::RigTool);
}

/// Every mode whose row says it holds state, so a mode marked in the table
/// without a `ScreenState` variant (or the reverse) fails here.
const HELD: &[Mode] = &[
    Mode::RigTool,
    Mode::DepotFilter,
    Mode::MachineRecipe,
    Mode::MachineRecipeConfirm,
    Mode::SpliceRig,
    Mode::Siphon,
    Mode::FuseSecond,
    Mode::FuseName,
    Mode::BreedSecond,
    Mode::BreedConfirm,
    Mode::RenamePet,
    Mode::Routines,
    Mode::RoutineInstall,
    Mode::RefactorItem,
    Mode::DevelopProgram,
    Mode::RespecTalentsConfirm,
    Mode::ExtractPick,
    Mode::ExtractConfirm,
    Mode::FieldRoutineAlly,
    Mode::FieldRoutineCell,
    Mode::ItemDescribe,
    Mode::InventoryItemAction,
    Mode::EraseQuantity,
    Mode::ModCopy,
    Mode::ModPickAffix,
    Mode::RefitCopy,
    Mode::EquipSwap,
    Mode::CompanionEquip,
    Mode::TradeAction,
    Mode::TradeQuantity,
    Mode::TradeProgramConfirm,
    Mode::CraftQuantity,
    Mode::Compiling,
    Mode::WorkOrderQuantity,
    Mode::Transfer,
    Mode::Direction,
    Mode::BuildProgram,
    Mode::RemoveConfirm,
    Mode::StructureAssign,
    Mode::Excavate,
    Mode::ExcavateBrush,
    Mode::Stockpile,
    Mode::WallBox,
    Mode::FarmRecipe,
    Mode::Settlement,
    Mode::SettlementMarket,
    Mode::SettlementBoard,
    Mode::OutpostVisit,
    Mode::OutpostPost,
    Mode::OutpostName,
    Mode::SortieSquad,
    Mode::RouteCargo,
    Mode::WorldMap,
    Mode::Notification,
    Mode::LevelUp,
    Mode::PerkBought,
    Mode::Ending,
    Mode::BattleTarget,
    Mode::BattleAlly,
    Mode::BattleEmulate,
    Mode::TacticalAim,
    Mode::TacticalEmulate,
    Mode::AllocateStats,
    Mode::StructureManifest,
    Mode::Manifest,
    Mode::Dossier,
    Mode::CompanionMemories,
    Mode::CellDescribe,
];

/// Modes that open on a bare `go` and may also be handed state.
const MAY_HOLD: &[Mode] = &[
    Mode::Breed,
    Mode::DownedPrograms,
    Mode::Trade,
    Mode::Caravan,
];

#[test]
fn the_table_marks_exactly_the_screens_that_hold_state() {
    for mode in Mode::ALL {
        assert_eq!(
            screen(*mode).holds_state,
            HELD.contains(mode),
            "{mode:?}'s row and `HELD` disagree"
        );
        assert_eq!(
            screen(*mode).may_hold_state,
            MAY_HOLD.contains(mode),
            "{mode:?}'s row and `MAY_HOLD` disagree"
        );
    }
}

#[test]
fn a_state_names_a_mode_whose_row_holds_state() {
    let states = [
        a_sample(Mode::RigTool),
        a_sample(Mode::DepotFilter),
        a_sample(Mode::MachineRecipeConfirm),
        a_sample(Mode::MachineRecipe),
        a_sample(Mode::SpliceRig),
        a_sample(Mode::Siphon),
        a_sample(Mode::FuseSecond),
        a_sample(Mode::FuseName),
        a_sample(Mode::Breed),
        a_sample(Mode::DownedPrograms),
        a_sample(Mode::BreedSecond),
        a_sample(Mode::BreedConfirm),
        a_sample(Mode::RenamePet),
        a_sample(Mode::Routines),
        a_sample(Mode::RoutineInstall),
        a_sample(Mode::RefactorItem),
        a_sample(Mode::DevelopProgram),
        a_sample(Mode::RespecTalentsConfirm),
        a_sample(Mode::ExtractPick),
        a_sample(Mode::ExtractConfirm),
        a_sample(Mode::FieldRoutineAlly),
        a_sample(Mode::FieldRoutineCell),
        a_sample(Mode::ItemDescribe),
        a_sample(Mode::InventoryItemAction),
        a_sample(Mode::EraseQuantity),
        a_sample(Mode::ModCopy),
        a_sample(Mode::ModPickAffix),
        a_sample(Mode::RefitCopy),
        a_sample(Mode::EquipSwap),
        a_sample(Mode::CompanionEquip),
        a_sample(Mode::Direction),
        a_sample(Mode::BuildProgram),
        a_sample(Mode::RemoveConfirm),
        a_sample(Mode::StructureAssign),
        a_sample(Mode::Excavate),
        a_sample(Mode::ExcavateBrush),
        a_sample(Mode::Stockpile),
        a_sample(Mode::WallBox),
        a_sample(Mode::FarmRecipe),
        a_sample(Mode::Settlement),
        a_sample(Mode::SettlementMarket),
        a_sample(Mode::SettlementBoard),
        a_sample(Mode::OutpostVisit),
        a_sample(Mode::OutpostPost),
        a_sample(Mode::OutpostName),
        a_sample(Mode::SortieSquad),
        a_sample(Mode::RouteCargo),
        a_sample(Mode::WorldMap),
        a_sample(Mode::Notification),
        a_sample(Mode::LevelUp),
        a_sample(Mode::PerkBought),
        a_sample(Mode::Ending),
        a_sample(Mode::BattleTarget),
        a_sample(Mode::BattleAlly),
        a_sample(Mode::BattleEmulate),
        a_sample(Mode::TacticalAim),
        a_sample(Mode::TacticalEmulate),
        a_sample(Mode::AllocateStats),
        a_sample(Mode::StructureManifest),
        a_sample(Mode::Manifest),
        a_sample(Mode::Dossier),
        a_sample(Mode::CompanionMemories),
        a_sample(Mode::CellDescribe),
    ];
    for state in states {
        let mode = state.mode().expect("a held state names its screen");
        assert!(
            screen(mode).holds_state || screen(mode).may_hold_state,
            "{mode:?}"
        );
    }
}

#[test]
fn the_tool_holder_does_not_survive_a_turn_away_and_back() {
    let mut app = app_beside_a_teardown_rig_holding(7104, Vec::new());
    app.handle_key(GameKey::Char('c'));
    assert_eq!(app.mode(), Mode::RigTool);
    app.handle_key(GameKey::Tab);
    assert_ne!(app.mode(), Mode::RigTool, "Tab turned to another page");
    assert!(app.rig_tool().is_none(), "the page's data went with it");
    app.handle_key(GameKey::ShiftTab);
    assert_eq!(app.mode(), Mode::RigTool);
    assert!(app.rig_tool().is_some(), "and the way back re-reads it");
}

#[test]
fn a_remembered_tool_holder_reopens_with_its_data() {
    let mut app = app_beside_a_teardown_rig_holding(7105, Vec::new());
    app.handle_key(GameKey::Char('c'));
    assert_eq!(app.mode(), Mode::RigTool);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Playing);

    app.open_hub(Hub::Inventory);

    assert_eq!(app.mode(), Mode::RigTool, "the hub reopens where it was");
    assert!(app.rig_tool().is_some(), "through the page's own opener");
}

#[test]
fn the_filter_does_not_survive_a_turn_away_and_back() {
    let mut app = app_beside_depots(7106, 1, 6, &[("core_fragment", 4)]);
    open_structure_page(&mut app);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.mode(), Mode::DepotFilter);
    assert!(app.depot_filter().is_some());
    app.handle_key(GameKey::ShiftTab);
    assert_ne!(app.mode(), Mode::DepotFilter);
    assert!(app.depot_filter().is_none(), "the page's data went with it");
    app.handle_key(GameKey::Tab);
    assert_eq!(app.mode(), Mode::DepotFilter);
    assert!(app.depot_filter().is_some(), "and the way back re-reads it");
}

#[test]
fn a_recipe_screen_is_its_confirm_while_a_pick_is_pending() {
    let mut app = test_app(7107);
    app.enter(a_sample(Mode::MachineRecipeConfirm));
    assert_eq!(app.mode(), Mode::MachineRecipeConfirm);
    app.enter(a_sample(Mode::MachineRecipe));
    assert_eq!(app.mode(), Mode::MachineRecipe);
}

#[test]
fn the_recipe_page_does_not_survive_a_turn_away_and_back() {
    let mut app = app_beside_a_machine(7108, "factory", None);
    open_structure_page(&mut app);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.mode(), Mode::MachineRecipe);
    assert!(app.machine_recipe().is_some());
    app.handle_key(GameKey::ShiftTab);
    assert!(
        app.machine_recipe().is_none(),
        "the page's data went with it"
    );
    app.handle_key(GameKey::Tab);
    assert_eq!(app.mode(), Mode::MachineRecipe);
    assert!(
        app.machine_recipe().is_some(),
        "and the way back re-reads it"
    );
}

#[test]
fn the_splice_page_does_not_survive_a_turn_away_and_back() {
    let mut app = app_beside_a_splice_rig_carrying(7109, &[("core_fragment", 1)]);
    open_structure_page(&mut app);
    assert_eq!(app.mode(), Mode::SpliceRig);
    assert!(app.splice_rig().is_some());
    app.handle_key(GameKey::Tab);
    assert_ne!(app.mode(), Mode::SpliceRig);
    assert!(app.splice_rig().is_none(), "the page's data went with it");
    app.handle_key(GameKey::ShiftTab);
    assert_eq!(app.mode(), Mode::SpliceRig);
    assert!(app.splice_rig().is_some(), "and the way back re-reads it");
}

#[test]
fn the_siphon_page_does_not_survive_a_turn_away_and_back() {
    let mut app = app_owning_a_program_and_a_station_of("siphon", "power_siphon", 7111);
    stand_beside_the_extractor(&mut app);
    open_structure_page(&mut app);
    assert_eq!(app.mode(), Mode::Siphon);
    assert!(app.siphon().is_some());
    app.handle_key(GameKey::Tab);
    assert_ne!(app.mode(), Mode::Siphon);
    assert!(app.siphon().is_none(), "the page's data went with it");
    app.handle_key(GameKey::ShiftTab);
    assert_eq!(app.mode(), Mode::Siphon);
    assert!(app.siphon().is_some(), "and the way back re-reads it");
}

/// `settle_hub` moves a vanished entry's hold only when it remembers the rail
/// it saw; without that it leaves the page where it was, which for a page
/// that holds data must not be a gone structure's last read.
#[test]
fn a_held_page_the_hub_cannot_move_off_closes_when_its_structure_goes() {
    let mut app = app_owning_a_program_and_a_station_of("siphon", "power_siphon", 7112);
    stand_beside_the_extractor(&mut app);
    open_structure_page(&mut app);
    assert_eq!(app.mode(), Mode::Siphon);
    app.hub_rail_seen = None;

    stand_in_base_at(&mut app, 40, 40);
    app.refresh_beside();

    assert!(app.siphon().is_none());
    assert_eq!(app.mode(), Mode::Playing);
}

/// A compile at a bench can start a fight or end the run. The engine then
/// lists no structures beside the party, so the bench the hub still holds
/// reads as gone; closing it must not close the fight.
#[test]
fn a_held_structure_reading_as_gone_leaves_a_fight_or_an_ended_run_on_screen() {
    for mode in [Mode::Battle, Mode::TacticalBattle, Mode::GameOver] {
        let mut app = app_at_a_workbench(7121);
        open_structure_page(&mut app);
        assert!(app.held_structure().is_some(), "the bench should be held");
        app.go(mode);

        stand_in_base_at(&mut app, 40, 40);
        app.set_mode_for_test(mode);
        app.refresh_beside();

        assert_eq!(app.mode(), mode);
    }
}

#[test]
fn a_screen_that_holds_data_has_a_sample_and_the_rest_have_none() {
    let mut app = app_in_base_with_programs(7113, 2);
    // The trade pages read a post's stock, so they are sampled beside one.
    let mut trader = app_at_a_trading_post(7117, &[(ids::CORE_FRAGMENT, 5)]);
    let mut town = test_app(7118);
    place_settlement_east_of_player(&mut town);
    let mut post = test_app(7119);
    place_outpost_east_of_player(&mut post);
    let mut relay = super::dispatch::app_at_a_relay(7120, &ids::CORE_FRAGMENT.into(), 1);
    for &mode in Mode::ALL {
        let at_a_post = matches!(
            mode,
            Mode::TradeAction | Mode::TradeQuantity | Mode::TradeProgramConfirm
        );
        let game = if at_a_post {
            trader.game_mut().unwrap()
        } else if matches!(
            mode,
            Mode::Settlement | Mode::SettlementMarket | Mode::SettlementBoard
        ) {
            town.game_mut().unwrap()
        } else if matches!(
            mode,
            Mode::OutpostVisit | Mode::OutpostPost | Mode::OutpostName | Mode::RouteCargo
        ) {
            post.game_mut().unwrap()
        } else if mode == Mode::SortieSquad {
            relay.game_mut().unwrap()
        } else {
            app.game_mut().unwrap()
        };
        assert_eq!(
            sample_state(mode, game).is_some(),
            screen(mode).holds_state || screen(mode).may_hold_state,
            "{mode:?}"
        );
    }
}

#[test]
#[should_panic(expected = "holds state")]
fn set_mode_for_test_refuses_a_screen_that_holds_data() {
    test_app(7114).set_mode_for_test(Mode::Siphon);
}

#[test]
fn a_go_to_a_screen_that_holds_data_lands_somewhere_safe() {
    assert_eq!(landing(Mode::Siphon, Mode::Playing), Mode::Playing);
    assert_eq!(landing(Mode::Siphon, Mode::MainMenu), Mode::MainMenu);
    assert_eq!(landing(Mode::Help, Mode::Playing), Mode::Help);
}

/// A side trip returns to the screen it left with what that screen held, so
/// a page that `go` would refuse (it needs its data) comes back whole.
#[test]
fn a_gear_look_returns_to_a_screen_that_holds_data_as_it_left_it() {
    let mut app = app_in_base_with_programs(7115, 2);
    app.enter(a_sample(Mode::BreedConfirm));
    let before = app.breed().cloned();
    assert!(before.is_some());

    app.open_gear_inspect(GearCopy::plain(ItemId::from("crash_handler")), None);
    assert_eq!(app.mode(), Mode::ItemDescribe);
    assert!(app.breed().is_none(), "the look holds it, not the app");
    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::BreedConfirm);
    assert_eq!(app.breed().cloned(), before);
}

#[test]
fn a_gear_look_returns_to_a_screen_that_holds_nothing_with_a_plain_go() {
    let mut app = app_in_base_with_programs(7116, 2);
    app.set_mode_for_test(Mode::Inventory);
    app.open_gear_inspect(GearCopy::plain(ItemId::from("crash_handler")), None);
    assert_eq!(app.mode(), Mode::ItemDescribe);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Inventory);
}

#[test]
fn the_info_page_does_not_survive_a_turn_away_and_back() {
    let mut app = app_beside_a_machine(7121, "factory", None);
    open_structure_page(&mut app);
    for _ in 0..8 {
        if app.mode() == Mode::StructureManifest {
            break;
        }
        app.handle_key(GameKey::Tab);
    }
    assert_eq!(app.mode(), Mode::StructureManifest);
    assert!(app.structure_manifest_screen().is_some());
    app.handle_key(GameKey::ShiftTab);
    assert_ne!(app.mode(), Mode::StructureManifest);
    assert!(
        app.structure_manifest_screen().is_none(),
        "the page's data went with it"
    );
    app.handle_key(GameKey::Tab);
    assert_eq!(app.mode(), Mode::StructureManifest);
    assert!(
        app.structure_manifest_screen().is_some(),
        "and the way back names the structure again"
    );
}

/// A side trip holds the whole sheet, so Esc re-opens it as it was: the
/// subject, the face and where the sheet's own Esc goes.
#[test]
fn the_dossier_and_the_memories_page_return_to_the_sheet_as_it_was() {
    let mut app = app_owning_distant_programs(7130, 2);
    let programs: Vec<Entity> = app
        .game_mut()
        .unwrap()
        .owned_pets()
        .iter()
        .map(|p| p.entity)
        .collect();
    let sheet = ManifestScreen {
        subject: programs[1],
        tab: ManifestTab::Social,
        origin: ManifestOrigin::Roster,
    };
    app.enter(ScreenState::Manifest(sheet));

    app.handle_key(GameKey::Char('D'));
    assert_eq!(app.mode(), Mode::Dossier);
    assert!(
        app.manifest_screen().is_none(),
        "the dossier holds the sheet now"
    );
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Manifest);
    assert_eq!(app.manifest_sheet(), Some(&sheet));

    app.handle_key(GameKey::Char('R'));
    assert_eq!(app.mode(), Mode::CompanionMemories);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Manifest);
    assert_eq!(app.manifest_sheet(), Some(&sheet));
}

/// The perks page a reopened level-up report opens returns to the sheet it
/// came from through `menu_origin`, which names a mode and so cannot carry
/// the sheet itself.
#[test]
fn the_perks_page_opened_from_a_sheet_returns_to_that_sheet() {
    let mut app = app_owning_distant_programs(7131, 1);
    let player = app.game().unwrap().player_entity();
    let sheet = ManifestScreen {
        subject: player,
        tab: ManifestTab::Stats,
        origin: ManifestOrigin::Menu,
    };
    app.open_level_up_perks(LevelUpOrigin::Manifest(sheet));
    assert_eq!(app.mode(), Mode::Perks);

    app.close_screen();

    assert_eq!(app.mode(), Mode::Manifest);
    assert_eq!(app.manifest_sheet(), Some(&sheet));
}
