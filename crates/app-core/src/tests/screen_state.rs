//! `App::go` and `App::enter`: a screen that holds data is opened with its
//! data, and leaves with it.

use super::support::*;
use crate::*;
use feral_processes_engine::items::ItemId;
use feral_processes_engine::views::{DepotFilterView, MachineRecipeView, RigToolView};

fn a_rig_screen() -> ScreenState {
    ScreenState::RigTool(RigToolScreen {
        rig: Entity::PLACEHOLDER,
        view: RigToolView {
            tile: (1, 1),
            name: "rig".into(),
            installed: None,
            candidates: Vec::new(),
            built_in: false,
        },
    })
}

fn a_filter_screen() -> ScreenState {
    ScreenState::DepotFilter(DepotFilterScreen {
        depot: Entity::PLACEHOLDER,
        view: DepotFilterView {
            tile: (1, 1),
            room: 3,
            rows: Vec::new(),
        },
    })
}

fn a_recipe_screen(pending: Option<ItemId>) -> ScreenState {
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
}

fn a_splice_screen(app: &App) -> ScreenState {
    ScreenState::SpliceRig(SpliceRigScreen {
        view: app.game().unwrap().implant_view(),
        confirm: None,
    })
}

#[test]
fn enter_opens_the_mode_the_state_names() {
    let mut app = test_app(7101);
    app.enter(a_rig_screen());
    assert_eq!(app.mode(), Mode::RigTool);
    assert!(app.rig_tool().is_some());
}

#[test]
fn go_drops_what_the_last_screen_held() {
    let mut app = test_app(7102);
    app.enter(a_rig_screen());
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
];

#[test]
fn the_table_marks_exactly_the_screens_that_hold_state() {
    for mode in Mode::ALL {
        assert_eq!(
            screen(*mode).holds_state,
            HELD.contains(mode),
            "{mode:?}'s row and `HELD` disagree"
        );
    }
}

#[test]
fn a_state_names_a_mode_whose_row_holds_state() {
    let (asking, idle) = (
        a_recipe_screen(Some(ItemId::from("core_fragment"))),
        a_recipe_screen(None),
    );
    let states = [
        a_rig_screen(),
        a_filter_screen(),
        asking,
        idle,
        a_splice_screen(&test_app(7110)),
        ScreenState::Siphon(SiphonScreen {
            siphon: Entity::PLACEHOLDER,
        }),
    ];
    for state in states {
        let mode = state.mode().expect("a held state names its screen");
        assert!(screen(mode).holds_state, "{mode:?}");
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
    app.enter(a_recipe_screen(Some(ItemId::from("core_fragment"))));
    assert_eq!(app.mode(), Mode::MachineRecipeConfirm);
    app.enter(a_recipe_screen(None));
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
