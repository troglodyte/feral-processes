//! `Mode::WallBox` — picking the Wall from the build menu paints a box of
//! wall requests with the Excavation plan's cursor.

use super::support::*;
use crate::*;

fn app_in_the_base(seed: u32) -> App {
    let mut app = test_app(seed);
    found_the_base(&mut app);
    stand_in_base_at(&mut app, 3, 1);
    app
}

/// Opens the build menu and picks `id` out of its category.
fn pick_structure(app: &mut App, id: &str) {
    open_command(app, "Deploy a structure");
    let menu = app.build_menu().expect("the build menu is open");
    let category = menu
        .defs
        .iter()
        .find(|d| d.id == id)
        .unwrap_or_else(|| panic!("{id} is buildable"))
        .category();
    let row = menu
        .rows
        .iter()
        .position(|r| *r == BuildRow::Category(category))
        .expect("the structure's category is listed");
    pick_row(app, row);
    let menu = app.build_menu().expect("the category is open");
    let row = menu
        .rows
        .iter()
        .position(|r| matches!(r, BuildRow::Structure(i) if menu.defs[*i].id == id))
        .expect("the structure is listed in its category");
    pick_row(app, row);
}

fn filed_walls(app: &App) -> usize {
    app.game()
        .unwrap()
        .build_order_report()
        .iter()
        .filter(|o| o.structure == "Wall")
        .count()
}

#[test]
fn picking_the_wall_opens_the_box_cursor_on_the_party() {
    let mut app = app_in_the_base(6301);
    // A plan left standing from an earlier visit.
    let mut stale = BoxScreen::new(BoxTool::WallBox, (9, 9));
    stale.anchor = Some((9, 9));
    app.enter(ScreenState::Box(stale));
    app.go(Mode::Playing);

    pick_structure(&mut app, "wall");

    assert_eq!(app.mode(), Mode::WallBox);
    assert_eq!(app.box_screen().map(|s| s.cursor), Some((3, 1)));
    assert_eq!(app.box_screen().and_then(|s| s.anchor), None);
}

#[test]
fn two_spaces_file_a_row_of_walls_and_spend_no_tick() {
    let mut app = app_in_the_base(6302);
    let before = app.game().unwrap().current_tick();
    pick_structure(&mut app, "wall");

    app.handle_key(GameKey::Char(' '));
    app.handle_key(GameKey::Right);
    app.handle_key(GameKey::Right);
    app.handle_key(GameKey::Char(' '));

    // Three cells, less the party's own.
    assert_eq!(filed_walls(&app), 2);
    assert_eq!(app.mode(), Mode::WallBox, "the mode stays open");
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Build);
    assert_eq!(app.game().unwrap().current_tick(), before);
}

/// Picked from the Deploy tab, the box goes back to it: Esc takes a dropped
/// anchor first, then the mode, landing on the tab it came from.
#[test]
fn esc_from_the_wall_box_returns_to_the_deploy_tab() {
    let mut app = app_in_the_base(6304);
    pick_structure(&mut app, "wall");
    app.handle_key(GameKey::Char(' '));
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::WallBox, "the first Esc lifts the anchor");
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Build);
    assert_eq!(app.hub_at().map(|(hub, ..)| hub), Some(Hub::Base));
}

#[test]
fn a_door_still_asks_for_a_direction() {
    let mut app = app_in_the_base(6303);

    pick_structure(&mut app, "door");

    assert!(matches!(
        app.direction(),
        Some(DirectionScreen::Build { .. })
    ));
}
