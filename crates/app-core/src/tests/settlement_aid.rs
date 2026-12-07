//! The two aid verbs and the keys that reach them — `[G]` and `[T]` on the
//! town page, `[T]` on the site pages' Status tab.
//!
//! The fixtures are `tests/dispatch.rs`'s, reused rather than rebuilt: both
//! verbs need a Relay standing, and the engine exposes no way to hand-place
//! a structure from outside the crate, so a save round trip is the only way
//! in either file.

use super::dispatch::{app_at_a_relay, register_a_known_settlement};
use super::support::*;
use crate::*;
use feral_processes_engine::items::ItemId;
use feral_processes_engine::resources::Locale;
use feral_processes_engine::save;
use feral_processes_engine::settlements::SettlementKey;
use feral_processes_engine::tuning::SETTLEMENT_ALLIED_STANDING;

/// Puts `key` at `standing` through a save round trip — app-core cannot
/// reach `Game::adjust_standing`, which is `pub(crate)` on purpose.
pub(super) fn set_standing(app: &mut App, key: SettlementKey, standing: i32) {
    let assets_dir = test_assets_dir();
    let path = scratch_path("aid_standing", standing.unsigned_abs());
    let game = app.game_mut().unwrap();
    game.save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.standings.0.insert(
        key,
        feral_processes_engine::settlements::relations::Relation {
            standing,
            ..Default::default()
        },
    );
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Some(Game::load(&path, &assets_dir).unwrap()));
    let _ = std::fs::remove_file(&path);
}

/// A Relay standing, the party out on the surface at the anchor, and an
/// Allied town on the tile beside them — the one arrangement in which both
/// aid verbs are legal.
fn app_at_an_allied_town(seed: u32) -> (App, SettlementKey) {
    let mut app = app_at_a_relay(seed, &ItemId::from("cache_grain"), 10);
    let key = SettlementKey { rx: 6, ry: 6 };
    register_a_known_settlement(&mut app, key, (0, 0));

    // Standing on the anchor, with the town just past the base's floor.
    let assets_dir = test_assets_dir();
    let path = scratch_path("aid_surface", seed);
    app.game_mut().unwrap().save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    let anchor = data.anchor.expect("the fixture founded a base");
    data.locale = Locale::Surface;
    // The town stands well clear of the base, and the party beside it, so
    // the walk home is a real trip.
    let town = (anchor.0 + 30, anchor.1);
    data.settlements.0.get_mut(&key).unwrap().tile = town;
    data.player.position = (town.0, town.1 - 1);
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Some(Game::load(&path, &assets_dir).unwrap()));
    let _ = std::fs::remove_file(&path);

    set_standing(&mut app, key, SETTLEMENT_ALLIED_STANDING);
    app.run.as_mut().unwrap().pending_settlement = Some(key);
    app.set_mode_for_test(Mode::Settlement);
    (app, key)
}

fn roster_size(app: &App) -> usize {
    app.game().unwrap().player_status().pet_count
}

#[test]
fn g_asks_the_town_for_a_program() {
    let (mut app, _key) = app_at_an_allied_town(7301);
    let before = roster_size(&app);

    app.handle_key(GameKey::Char('G'));

    assert_eq!(
        roster_size(&app),
        before + 1,
        "no program arrived: {:?}",
        app.status_line
    );
    assert_eq!(app.status_line, None, "a granted gift refused");
}

/// The reach check `[M]` and `[J]` already make, for their reason: `x`
/// opens this page from anywhere inside `EXAMINE_RANGE_TILES`, and a town
/// read from across the map must not be asked for a favour.
#[test]
fn g_from_across_the_map_refuses_and_grants_nothing() {
    let (mut app, key) = app_at_an_allied_town(7302);
    let assets_dir = test_assets_dir();
    let path = scratch_path("aid_far", 7302);
    app.game_mut().unwrap().save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.settlements.0.get_mut(&key).unwrap().tile = (400, 400);
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Some(Game::load(&path, &assets_dir).unwrap()));
    let _ = std::fs::remove_file(&path);
    let before = roster_size(&app);

    app.handle_key(GameKey::Char('G'));

    assert_eq!(roster_size(&app), before, "a distant town gifted anyway");
    assert!(
        app.status_line.is_some(),
        "the refusal never reached the screen"
    );
}

/// A refusal is one sentence on two surfaces — `App::refuse` is the door.
#[test]
fn a_refused_gift_reaches_both_the_screen_and_the_log() {
    let (mut app, key) = app_at_an_allied_town(7303);
    set_standing(&mut app, key, 0);

    app.handle_key(GameKey::Char('G'));

    let line = app.status_line.clone().expect("a refusal on the screen");
    let logged = app
        .game_mut()
        .unwrap()
        .message_history(200)
        .into_iter()
        .any(|row| row.text.contains(line.trim_end_matches('.')));
    assert!(logged, "the refusal never reached the log: {line}");
}

#[test]
fn t_on_the_town_page_sends_you_home_and_closes_the_page() {
    let (mut app, _key) = app_at_an_allied_town(7304);
    let anchor = app.game_mut().unwrap().anchor_position().unwrap();

    app.handle_key(GameKey::Char('T'));

    let at = app.game().unwrap().player_status().position;
    // The Home stands on the anchor tile, so the walk home ends beside it.
    assert!(
        (at.0 - anchor.0).abs() <= 1 && (at.1 - anchor.1).abs() <= 1,
        "{at:?} is not home ({anchor:?})"
    );
    assert_eq!(
        app.mode(),
        Mode::Playing,
        "the page stayed open describing a town that is now far away"
    );
    assert_eq!(app.run.as_mut().unwrap().pending_settlement, None);
}

#[test]
fn t_on_the_town_page_refuses_below_allied_and_stays_put() {
    let (mut app, key) = app_at_an_allied_town(7305);
    set_standing(&mut app, key, 0);
    let before = app.game().unwrap().player_status().position;

    app.handle_key(GameKey::Char('T'));

    assert_eq!(app.game().unwrap().player_status().position, before);
    assert_eq!(app.mode(), Mode::Settlement, "a refusal closed the page");
    assert!(app.status_line.is_some());
}

// ---------------------------------------------------------------------------
// `[T]` on the hub — the outbound half
// ---------------------------------------------------------------------------
