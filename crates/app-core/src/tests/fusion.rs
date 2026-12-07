//! The three-page program fusion flow.

use super::support::*;
use crate::*;

/// `Game::fuse_companions` asks only that you own both programs — there is
/// no distance requirement anywhere in it — so the picker must offer the
/// whole roster, exactly as the party screen does. It used to scan
/// `MENU_SCAN_RADIUS` tiles instead, which quietly hid every program parked
/// away from the player and reported "no compiled programs nearby".
#[test]
fn the_fuse_picker_offers_owned_programs_parked_far_from_the_player() {
    let mut app = app_owning_distant_programs(740, 2);
    mark_researched(&mut app, "program_refactoring");
    assert_eq!(
        app.game_mut().unwrap().owned_pets().len(),
        2,
        "fixture should hand the player exactly two programs to fuse"
    );

    open_via_menu(&mut app, 'p', "Fuse two programs");
    assert_eq!(app.mode(), Mode::Fuse, "'f' should open the fuse picker");

    pick_row(&mut app, 0);
    assert_eq!(
        app.mode(),
        Mode::FuseSecond,
        "picking a distant program should advance to the second page"
    );

    pick_row(&mut app, 0);
    assert_eq!(
        app.mode(),
        Mode::FuseName,
        "the second page should offer the other distant program"
    );

    app.handle_key(GameKey::Enter);
    assert_eq!(app.status_line, None, "the fusion should not be refused");
    assert_eq!(app.mode(), Mode::Playing);
    assert_eq!(
        app.game_mut().unwrap().owned_pets().len(),
        1,
        "both inputs are consumed and one fused program remains"
    );
}

/// Esc on the naming page steps back to the second pick, and the first
/// parent is still held there: the page's text is dropped, the pick is not.
#[test]
fn escape_from_the_naming_page_keeps_the_first_parent() {
    let mut app = app_owning_distant_programs(741, 2);
    mark_researched(&mut app, "program_refactoring");
    open_via_menu(&mut app, 'p', "Fuse two programs");
    pick_row(&mut app, 0);
    let first = app
        .fuse()
        .expect("the second page holds the first pick")
        .first;
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::FuseName);
    app.handle_key(GameKey::Char('a'));
    app.handle_key(GameKey::Char('b'));
    assert_eq!(app.fuse().unwrap().name, "ab");

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::FuseSecond);
    let held = app.fuse().expect("the second page still holds its parent");
    assert_eq!((held.first, held.second), (first, None));
    assert!(held.name.is_empty());
    app.handle_key(GameKey::Esc);
    assert_eq!(
        app.mode(),
        Mode::PartyPrograms,
        "Esc on the second page leaves"
    );
    assert!(app.fuse().is_none());
}

#[test]
fn a_typed_name_names_the_fused_program() {
    let mut app = app_owning_distant_programs(742, 2);
    mark_researched(&mut app, "program_refactoring");
    open_via_menu(&mut app, 'p', "Fuse two programs");
    pick_row(&mut app, 0);
    pick_row(&mut app, 0);
    for c in "Zed".chars() {
        app.handle_key(GameKey::Char(c));
    }
    app.handle_key(GameKey::Backspace);
    app.handle_key(GameKey::Char('x'));
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Playing);
    let pets = app.game_mut().unwrap().owned_pets();
    assert_eq!(pets.len(), 1);
    assert!(pets[0].name.contains("Zex"), "{}", pets[0].name);
}
