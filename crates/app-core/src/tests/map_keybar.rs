//! `App::map_keybar`: the map's bottom bar follows what the arrows and
//! `Esc` mean right now, and names only the keys that work where the party
//! stands.

use super::stack_market::app_at_a_market;
use super::support::*;
use crate::*;

fn keys(app: &App) -> Vec<String> {
    app.map_keybar()
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
        .collect()
}

fn label(app: &App, key: &str) -> Option<String> {
    app.map_keybar()
        .into_iter()
        .flatten()
        .find(|(k, _)| k == key)
        .map(|(_, l)| l)
}

fn app_in_base(seed: u32) -> App {
    let mut app = test_app(seed);
    found_the_base(&mut app);
    stand_in_base(&mut app);
    app
}

#[test]
fn the_field_offers_mining_and_trade() {
    let mut app = test_app(5101);
    found_the_base(&mut app);
    stand_in_base_at(&mut app, 40, 40);
    let keys = keys(&app);
    for key in ["b", "c", "n", "t", "s"] {
        assert!(keys.contains(&key.to_string()), "{key} missing: {keys:?}");
    }
    for stack_only in ["< >", "g"] {
        assert!(!keys.contains(&stack_only.to_string()), "{keys:?}");
    }
}

/// `v` can succeed only on floor or beside it, so only the Base locale
/// names it.
#[test]
fn v_lay_tile_shows_only_in_reach_of_the_base() {
    let app = app_in_base(5109);
    assert_eq!(label(&app, "v").as_deref(), Some("lay tile"));

    let mut away = test_app(5110);
    found_the_base(&mut away);
    stand_in_base_at(&mut away, 40, 40);
    assert_eq!(label(&away, "v"), None, "{:?}", keys(&away));

    for market in [false, true] {
        let bar = locale_keybar(MapLocale::Stack { market }, false);
        assert!(bar.iter().flatten().all(|(k, _)| k != "v"));
    }
}

/// `n` is a toggle, so its label says which way it is set — the excavate
/// bar's `plot (on)` convention.
#[test]
fn the_mine_label_says_when_mining_is_on() {
    let mut app = app_in_base(5102);
    assert_eq!(label(&app, "n").as_deref(), Some("mine"));
    app.handle_key(GameKey::Char('n'));
    assert!(app.game().unwrap().mining());
    assert_eq!(label(&app, "n").as_deref(), Some("mine (on)"));
}

/// `c` is unbound underground and `n` refuses; `g` and `o` are the Stack's
/// own and nothing else on the screen names them.
#[test]
fn the_stack_names_its_own_keys_and_drops_the_dead_ones() {
    let app = app_underground(5104);
    let keys = keys(&app);
    for dead in ["c", "n", "t"] {
        assert!(!keys.contains(&dead.to_string()), "{dead}: {keys:?}");
    }
    assert_eq!(label(&app, "g").as_deref(), Some("map"));
    assert_eq!(label(&app, "o").as_deref(), Some("adopt"));
}

#[test]
fn a_stack_market_brings_trade_back() {
    let app = app_at_a_market(0);
    assert_eq!(label(&app, "t").as_deref(), Some("trade"));
}

/// While the camera follows a program the arrows and `Esc` hand it back,
/// so the bar says that rather than listing verbs.
#[test]
fn watching_a_program_takes_over_the_bar() {
    let mut app = app_owning_distant_programs(5105, 1);
    found_the_base(&mut app);
    stand_in_base(&mut app);
    for _ in 0..4 {
        app.handle_key(GameKey::Char('.'));
    }
    let staff = app.game().unwrap().base_staff()[0];
    app.run.as_mut().unwrap().watching = Some(staff);
    assert!(app.watch_center().is_some(), "fixture is not watching");

    assert_eq!(keys(&app), ["?", "↑↓←→", "Esc", "Space", ","]);
    assert_eq!(label(&app, "Esc").as_deref(), Some("stop watching"));

    app.handle_key(GameKey::Esc);
    assert!(keys(&app).contains(&"b".to_string()), "bar not handed back");
}

/// A popup over the map takes `Esc` for itself, so the watch bar's "Esc
/// stop watching" would be a lie there; the camera is still held for when
/// the map is the screen again.
#[test]
fn a_popup_over_a_watched_map_does_not_offer_to_stop_watching() {
    let mut app = app_owning_distant_programs(5108, 1);
    found_the_base(&mut app);
    stand_in_base(&mut app);
    for _ in 0..4 {
        app.handle_key(GameKey::Char('.'));
    }
    let staff = app.game().unwrap().base_staff()[0];
    app.run.as_mut().unwrap().watching = Some(staff);
    assert!(app.watch_center().is_some(), "fixture is not watching");

    app.handle_key(GameKey::Char('i'));
    assert_ne!(app.mode(), Mode::Playing);
    assert_eq!(
        app.run.as_ref().unwrap().watching,
        Some(staff),
        "the popup released the camera"
    );
    assert!(keys(&app).contains(&"b".to_string()), "{:?}", keys(&app));
}

/// Any key but a step or the clock's cancels a walk, and the clock keys are
/// the ones that matter while it runs — a travel set while paused waits on
/// Space.
#[test]
fn a_walk_in_progress_takes_over_the_bar() {
    let mut app = test_app(5106);
    clear_the_area_around_player(&mut app);
    let (x, y) = app.game().unwrap().player_status().position;
    app.paused = true;
    app.travel_to(x + 3, y);

    assert_eq!(keys(&app), ["?", "Esc", "Space", ","]);
    assert_eq!(label(&app, "Esc").as_deref(), Some("stop walking"));
    assert_eq!(label(&app, "Space").as_deref(), Some("resume"));

    app.handle_key(GameKey::Char(' '));
    assert_eq!(label(&app, "Space").as_deref(), Some("pause"));
    app.handle_key(GameKey::Esc);
    assert!(app.run.as_ref().unwrap().walk.is_none());
    assert!(keys(&app).contains(&"b".to_string()), "bar not handed back");
}

/// The plan's bar still outranks the map's, as one group.
#[test]
fn the_excavate_plan_keeps_its_own_bar() {
    let mut app = app_in_base(5107);
    app.handle_key(GameKey::Char('m'));
    assert_eq!(app.mode(), Mode::Excavate);
    assert_eq!(app.map_keybar(), vec![app.plan_keybar().unwrap()]);
}

/// Every locale's bar leads with `?` (the cut takes segments from the end,
/// so it goes last), then the screens, which is what
/// `the_keybar_fits_the_log_pane` measures the cut against.
#[test]
fn every_locale_bar_leads_with_the_key_list_then_the_screens() {
    for locale in [
        MapLocale::Field,
        MapLocale::Base,
        MapLocale::Stack { market: false },
        MapLocale::Stack { market: true },
    ] {
        for mining in [false, true] {
            let bar = locale_keybar(locale, mining);
            let flat: Vec<&str> = bar.iter().flatten().map(|(k, _)| k.as_str()).collect();
            assert_eq!(flat[0], "?", "{locale:?}");
            let screens: Vec<&str> = bar
                .iter()
                .find(|g| g.iter().any(|(k, _)| k == "b"))
                .unwrap()
                .iter()
                .map(|(k, _)| k.as_str())
                .filter(|k| *k != "?")
                .collect();
            assert_eq!(screens, ["b", "i", "D", "Esc"], "{locale:?}");
            if matches!(locale, MapLocale::Stack { .. }) {
                assert_eq!(bar[0][1], ("< >".into(), "ascend/descend".into()));
            }
        }
    }
}
