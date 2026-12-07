//! The Compile flow: picking a recipe, choosing a quantity, the
//! careful-compile toggle that decides what the batch is worth, and
//! `Mode::Compiling`, the screen that spends `Game::hand_craft_ticks`.

use feral_processes_engine::save;

use super::support::*;
use crate::*;

/// Drives `Mode::Compiling` to completion (or an abort) and back to
/// `Mode::Playing`, the way `advance_compile` is driven every frame by a
/// real frontend. One call with an oversized `dt` drains the whole batch —
/// `advance_compile`'s loop keeps spending ticks until it either runs out of
/// accumulated time or the batch reports `finished`, so a large enough `dt`
/// always reaches the latter first for anything a test fixture affords.
///
/// A batch is hundreds of ticks and `advance_compile` owes `after_tick` for
/// them, so the compile that ends can be the moment a queued notification
/// takes the screen — the low-Power notice most of all, since the ticks that
/// raise it are the ones this just spent. Dismissed here rather than asserted
/// against: which notice is waiting is not what any caller of this is about.
pub(crate) fn drain_compile(app: &mut App) {
    assert_eq!(app.mode(), Mode::Compiling, "nothing is compiling to drain");
    // The hub page the compile was opened from, read while it is held.
    let home = if app.hub_for(Mode::Craft).is_some() {
        Mode::Craft
    } else {
        Mode::Playing
    };
    app.advance_compile(3600.0);
    while app.mode() == Mode::Notification {
        app.handle_key(GameKey::Esc);
    }
    assert_eq!(app.mode(), home, "a drained compile should have gone home");
}

/// An app with a base founded and enough material to compile a batch.
fn stocked_app(seed: u32) -> App {
    app_owning_a_program_and_an_extractor_with_cargo(seed, &[], &[("core_fragment", 200)])
}

/// Opens Compile and picks `item`'s row by name — the recipe list is sorted
/// by category, so a hardcoded digit picks whatever happens to sort first.
fn open_compile_of(app: &mut App, item: &str) {
    open_command(app, "Compile an item");
    let idx = app
        .game()
        .unwrap()
        .craft_recipes()
        .iter()
        .position(|r| r.result == ItemId::from(item))
        .unwrap_or_else(|| panic!("{item} should be compilable in this fixture"));
    pick_row(app, idx);
    assert_eq!(
        app.mode(),
        Mode::CraftQuantity,
        "a recipe should be pending"
    );
}

/// What the quantity page is offering: an empty buffer reads as one.
fn quantity_on_the_page(app: &App) -> u32 {
    app.craft_quantity()
        .expect("the quantity page is open")
        .input
        .value()
}

/// Opens Compile and picks the first recipe, leaving the app on the
/// quantity page with something pending.
fn open_quantity_page(app: &mut App) {
    open_command(app, "Compile an item");
    pick_row(app, 0);
    assert_eq!(
        app.mode(),
        Mode::CraftQuantity,
        "a recipe should be pending"
    );
}

/// The toggle is the page's, and it does not outlive the page.
///
/// A flag that survived would be the worst kind of leak here: the next
/// compile would silently charge half again for a floor the player did not
/// ask for, on a screen that had gone back to saying nothing about it.
#[test]
fn careful_compiling_toggles_on_the_quantity_page_and_never_leaks() {
    let mut app = test_app(700);
    open_quantity_page(&mut app);
    assert!(
        !app.craft_quantity().is_some_and(|s| s.careful),
        "a page opens uncareful"
    );

    app.handle_key(GameKey::Char('c'));
    assert!(
        app.craft_quantity().is_some_and(|s| s.careful),
        "[C] turns it on"
    );
    app.handle_key(GameKey::Char('c'));
    assert!(
        !app.craft_quantity().is_some_and(|s| s.careful),
        "and off again"
    );

    app.handle_key(GameKey::Char('c'));
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Craft);
    app.handle_key(GameKey::Esc);
    assert!(app.hub_on_rail, "Esc on the Compile tab goes to the rail");
    open_quantity_page(&mut app);
    assert!(
        !app.craft_quantity().is_some_and(|s| s.careful),
        "the next compile starts from the same place the last one did"
    );
}

/// Every one of the three ways to commit a batch passes the toggle, which
/// is the whole of the flag being worth having.
///
/// The observable is the pair (material spent, copies made), because the
/// three paths differ in which half moves: at a fixed quantity a careful
/// batch costs more for the same number of copies, while `[M]` spends the
/// same pile either way and comes back with fewer.
#[test]
fn every_commit_path_charges_the_careful_price() {
    fn ledger(app: &App, item: &ItemId) -> (u32, u32) {
        let status = app.game().unwrap().player_status();
        let of = |id: &ItemId| -> u32 {
            status
                .inventory
                .iter()
                .filter(|row| &row.copy.item == id)
                .map(|row| row.qty)
                .sum()
        };
        (of(&ItemId::from("core_fragment")), of(item))
    }

    let edge = ItemId::from("packet_buffer");
    for key in [GameKey::Enter, GameKey::Char('f'), GameKey::Char('m')] {
        let mut plain = app_at_a_stocked_bench(702);
        let mut careful = app_at_a_stocked_bench(702);
        for app in [&mut plain, &mut careful] {
            open_bench_compile(app);
            let row = picks_in_bench_list(app, "packet_buffer");
            pick_row(app, row);
        }
        careful.handle_key(GameKey::Char('c'));

        let before = ledger(&plain, &edge);
        plain.handle_key(key);
        careful.handle_key(key);
        drain_compile(&mut plain);
        drain_compile(&mut careful);
        let (plain_now, careful_now) = (ledger(&plain, &edge), ledger(&careful, &edge));

        assert!(
            plain_now.1 > before.1 && careful_now.1 > before.1,
            "{key:?} compiled nothing on one side ({plain_now:?} against \
             {careful_now:?}) — a quoted maximum the batch cannot afford is \
             a refusal, not a careful compile"
        );
        assert_ne!(
            plain_now, careful_now,
            "{key:?} spent the same and made the same, so the toggle never \
             reached the engine"
        );
    }
}

/// The arrows are the quantity, the gesture the transfer picker and the
/// caravan already use for a number: Right increases, Left decreases.
///
/// The page opens on an empty buffer that *reads* as one, so the first
/// Right has to land on two — an arrow that stepped the parsed zero instead
/// would print the number the screen was already showing and read as a
/// dropped keypress.
#[test]
fn arrows_step_the_compile_quantity() {
    let mut app = test_app(700);
    open_quantity_page(&mut app);
    assert_eq!(quantity_on_the_page(&app), 1, "a page opens on one");

    app.handle_key(GameKey::Right);
    app.handle_key(GameKey::Right);
    assert_eq!(quantity_on_the_page(&app), 3, "Right increases");

    app.handle_key(GameKey::Left);
    assert_eq!(quantity_on_the_page(&app), 2, "Left decreases");

    for _ in 0..5 {
        app.handle_key(GameKey::Left);
    }
    assert_eq!(
        quantity_on_the_page(&app),
        0,
        "and stops at zero rather than wrapping"
    );
}

/// Shift is a *target* and Ctrl a *step*, `app/basket.rs`' split, and the
/// end they head for is the max this batch can afford.
///
/// Both have to survive `App::handle_key`'s modifier fold, which turns them
/// into bare arrows on every screen not named in it — miss the name and
/// this test sees a one-unit step where it asked for a jump.
#[test]
fn shift_and_ctrl_reach_the_max_affordable_compile() {
    let mut app = stocked_app(701);
    open_compile_of(&mut app, "ice_breaker");
    let max = app
        .game()
        .unwrap()
        .max_craftable(&ItemId::from("ice_breaker"), false);
    assert!(max >= 4, "the fixture should afford a batch worth halving");

    app.handle_key(GameKey::ShiftRight);
    assert_eq!(quantity_on_the_page(&app), max, "Shift lands on the end");

    app.handle_key(GameKey::ShiftLeft);
    assert_eq!(quantity_on_the_page(&app), 0, "and on the other one");

    app.handle_key(GameKey::CtrlRight);
    assert_eq!(
        quantity_on_the_page(&app),
        max.div_ceil(2),
        "Ctrl closes half the gap to it"
    );
    app.handle_key(GameKey::CtrlLeft);
    assert_eq!(
        quantity_on_the_page(&app),
        max.div_ceil(2) / 2,
        "and half the gap back to zero"
    );
}

/// The number the arrows walk is the number Enter spends, and a typed
/// batch is still typed: one expression answers all three.
#[test]
fn an_arrow_and_a_typed_batch_are_the_same_quantity() {
    let mut app = stocked_app(703);
    open_compile_of(&mut app, "ice_breaker");
    // Two digits, but a small number: a hand-compile burns Power a tick and
    // `tuning::HAND_CRAFT_POWER_FLOOR` refuses a batch past the reserve, so
    // the thirteen this used to type is now a refusal rather than a batch.
    app.handle_key(GameKey::Char('0'));
    app.handle_key(GameKey::Char('5'));
    assert_eq!(
        quantity_on_the_page(&app),
        5,
        "digits still type a quantity"
    );

    app.handle_key(GameKey::Right);
    assert_eq!(
        quantity_on_the_page(&app),
        6,
        "and an arrow steps what was typed"
    );

    let before = held(&app, "ice_breaker");
    app.handle_key(GameKey::Enter);
    drain_compile(&mut app);
    assert_eq!(
        held(&app, "ice_breaker"),
        before + 6,
        "Enter compiles the quantity the arrows left"
    );
}

/// Committing a batch arms the loop and opens the screen; it does not drain
/// it in place the way `Game::craft` used to be called synchronously —
/// that's the whole of what `Mode::Compiling` changes about this flow.
#[test]
fn committing_a_craft_opens_the_compiling_screen_rather_than_finishing_at_once() {
    let mut app = stocked_app(710);
    open_compile_of(&mut app, "ice_breaker");
    let before = held(&app, "ice_breaker");

    app.handle_key(GameKey::Enter);

    assert_eq!(
        app.mode(),
        Mode::Compiling,
        "a committed batch should open the compiling screen"
    );
    assert!(
        app.game().unwrap().hand_craft_in_progress(),
        "the engine should have a compile armed"
    );
    assert_eq!(
        held(&app, "ice_breaker"),
        before,
        "nothing is granted on the frame that opens the screen"
    );
}

/// The spec's answer: "bar fills, and any key aborts." No key is special —
/// there is nothing to page through on this screen, so even Esc just aborts
/// like every other key would.
#[test]
fn a_key_during_compiling_aborts_and_returns_to_the_compile_tab() {
    let mut app = stocked_app(711);
    open_compile_of(&mut app, "ice_breaker");
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Compiling);
    // A tick or two in, but nowhere near finished. Sized in whole seconds
    // because the bar runs at the world's own rate: a tenth
    // of a second buys no tick at all, so the abort would be tested against
    // a batch that had not started.
    app.advance_compile(1.0);

    app.handle_key(GameKey::Char('q'));

    assert_eq!(app.mode(), Mode::Craft, "any key aborts back to the tab");
    assert!(app.hub_at().is_some());
    assert!(
        !app.game().unwrap().hand_craft_in_progress(),
        "an abort should clear the engine's in-flight compile"
    );
}

/// The bar spends ticks at the speed the player picked with `,`, not at
/// `Normal` whatever the setting — a fast-forwarded base compiles on the
/// same fast clock it was already running on.
#[test]
fn a_compile_fills_at_the_selected_world_speed() {
    // Half a second, because Fastest finishes an Ice Breaker inside one.
    let ticks_after_half_a_second = |speed: WorldSpeed| {
        let mut app = stocked_app(713);
        app.world_speed = speed;
        open_compile_of(&mut app, "ice_breaker");
        app.handle_key(GameKey::Enter);
        app.advance_compile(0.5);
        assert_eq!(
            app.mode(),
            Mode::Compiling,
            "the batch should still be running"
        );
        app.compiling()
            .unwrap()
            .progress
            .as_ref()
            .unwrap()
            .ticks_done
    };

    let normal = ticks_after_half_a_second(WorldSpeed::Normal);
    assert_eq!(normal, (WorldSpeed::Normal.ticks_per_second() / 2.0) as u32);
    assert_eq!(
        ticks_after_half_a_second(WorldSpeed::Fastest),
        normal * WorldSpeed::Fastest.multiple(),
        "Fastest should fill the bar four times as fast"
    );
}

/// Advancing to completion is what `drain_compile` already exercises for
/// every other test in this file; this test is the dedicated one for the
/// outcome itself — the mode change and the fact that nothing is left
/// standing over the map as a refusal.
#[test]
fn advancing_to_completion_returns_to_the_compile_tab_and_reports_the_outcome() {
    let mut app = stocked_app(712);
    open_compile_of(&mut app, "ice_breaker");
    let before = held(&app, "ice_breaker");
    app.handle_key(GameKey::Enter);
    let quantity = 1;

    drain_compile(&mut app);

    assert_eq!(
        app.mode(),
        Mode::Craft,
        "back on the tab it was opened from"
    );
    assert!(app.hub_at().is_some());
    assert_eq!(
        held(&app, "ice_breaker"),
        before + quantity,
        "the finished batch should have granted its result"
    );
    assert_eq!(app.status_line, None, "a finished compile is not a refusal");
}

/// How many of `item` the player is holding, across both stores — a
/// compile rolls per unit, so a batch can land in either.
fn held(app: &App, item: &str) -> u32 {
    let id = ItemId::from(item);
    app.game()
        .unwrap()
        .player_status()
        .inventory
        .iter()
        .filter(|row| row.copy.item == id)
        .map(|row| row.qty)
        .sum()
}

/// A compile spends the world's ticks at the world's own pace.
///
/// `Mode::Compiling` is the only screen that spends ticks against `dt`
/// rather than against a keypress, so its rate is the one place the world
/// can be made to sprint while the player just watches. At the 60/sec it
/// shipped with, a batch ran the clock thirty times faster than standing
/// still did — needs decay, base production, raid pressure and wild spawns
/// all with it — and the only tell was that the bar looked good.
#[test]
fn a_compile_advances_the_world_at_the_idle_tick_rate() {
    let mut app = stocked_app(722);
    // `WORLD_SPEED_MULTIPLIER` is the `Normal` rate, not the one a run opens at.
    app.world_speed = WorldSpeed::Normal;
    open_compile_of(&mut app, "ice_breaker");
    // A batch long enough that one second of it is nowhere near the end,
    // so what this measures is the pace and not a batch running out.
    app.handle_key(GameKey::Char('5'));
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Compiling, "the batch should have armed");
    let before = app.game().unwrap().current_tick();

    app.advance_compile(1.0);

    assert_eq!(
        app.game().unwrap().current_tick() - before,
        u64::from(WORLD_SPEED_MULTIPLIER),
        "one real second of compiling should move the clock exactly as far \
         as one real second of standing on the map touching nothing"
    );
}

/// A path that spends ticks owes `after_tick()`.
///
/// `handle_key`'s tail and `update_realtime` both end in it; `advance_compile`
/// spends ticks in a loop and did not, so a twelve-shell batch was 3,600
/// ticks with the autosave, the profile flush and the notification queue all
/// suspended for the duration. It self-heals on the next idle tick, so what
/// this pins is the window, not permanent loss — and the next tick-spending
/// path added here has something to fail against.
#[test]
fn a_compile_that_spends_ticks_autosaves_like_any_other_span_of_them() {
    let mut app = stocked_app(720);
    let path = scratch_path("compile_autosave", 720);
    let _ = std::fs::remove_file(&path);
    app.run.as_mut().unwrap().current_save_path = Some(path.clone());
    app.run.as_mut().unwrap().last_autosave_tick = app.game().unwrap().current_tick();

    open_compile_of(&mut app, "ice_breaker");
    // Sized against the interval rather than trusting one unit to clear it:
    // `hand_craft_ticks` is a machine's cycle and a cheap recipe's is well
    // under fifty ticks, so a one-unit batch would pass this test without
    // ever reaching an autosave.
    let per_unit = app
        .game()
        .unwrap()
        .hand_craft_ticks(&ItemId::from("ice_breaker"));
    let quantity = crate::AUTOSAVE_INTERVAL_TICKS as u32 / per_unit + 1;
    for c in quantity.to_string().chars() {
        app.handle_key(GameKey::Char(c));
    }
    assert!(
        quantity * per_unit > crate::AUTOSAVE_INTERVAL_TICKS as u32,
        "the batch has to outlast the autosave interval or this proves nothing"
    );
    app.handle_key(GameKey::Enter);
    drain_compile(&mut app);

    assert!(
        path.exists(),
        "a batch longer than the autosave interval left no autosave behind"
    );
    let _ = std::fs::remove_file(&path);
}

/// A run that ends on a compile tick reaches the game-over screen with the
/// same cue every other ending has.
///
/// `finish_compile` copied `after_world_action`'s two checks and not its
/// third line, so the defeat sound was silently dropped on exactly one of
/// the ways a run can end.
#[test]
fn a_run_that_ends_mid_compile_still_gets_its_defeat_cue() {
    let mut app = stocked_app(721);

    // Through the save, which is the only door app-core has onto the
    // engine's `World`: a run on the difficulty that ends rather than
    // reboots, with the player already at zero. Nothing has ticked yet, so
    // `death_handling_system` has not seen it and the compile still arms.
    let path = scratch_path("compile_gameover", 721);
    app.game_mut().unwrap().save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.difficulty = DifficultyMode::Permadeath;
    data.player.hp = 0;
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Some(Game::load(&path, &test_assets_dir()).unwrap()));

    open_compile_of(&mut app, "ice_breaker");
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Compiling, "the batch should have armed");
    let _ = app.take_sounds();

    app.advance_compile(3600.0);

    assert_eq!(
        app.mode(),
        Mode::GameOver,
        "the first tick should end the run"
    );
    assert!(
        app.take_sounds().contains(&SoundEvent::Defeat),
        "a run that ends on a compile tick ends as silently as one that does not"
    );
    let _ = std::fs::remove_file(&path);
}

/// `stocked_app` with the player's reserve lowered to `power` through the
/// save, `app_with_player_routines`' route in.
fn stocked_app_at_power(seed: u32, power: f32) -> App {
    let mut app = stocked_app(seed);
    let path = scratch_path("craft_power", seed);
    app.game_mut().unwrap().save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.player.power = power;
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Game::load(&path, &test_assets_dir()).ok());
    let _ = std::fs::remove_file(&path);
    app.set_mode_for_test(Mode::Playing);
    app
}

/// `[M]` with nothing affordable says *why* — the reserve, when the pack
/// could pay. It used to answer "Not enough resources" for both, which sent
/// a player with a full pack and a flat reserve looking for materials.
#[test]
fn compiling_the_most_with_a_flat_reserve_names_power_not_materials() {
    let mut app = stocked_app_at_power(711, 1.0);
    open_compile_of(&mut app, "ice_breaker");
    assert_eq!(
        app.game()
            .unwrap()
            .max_craftable(&ItemId::from("ice_breaker"), false),
        0,
        "the fixture must leave nothing affordable"
    );

    app.handle_key(GameKey::Char('M'));

    let said = app.status_line.clone().unwrap_or_default();
    assert!(said.contains("Power"), "should name the reserve: {said:?}");
    assert!(!said.contains("resources"), "and not the pack: {said:?}");
    assert_eq!(app.mode(), Mode::Craft, "refused back onto the Compile tab");
}

/// The four gear recipes that name a Workbench (weapons are designed, not
/// recipes).
const BENCH_ONLY: [&str; 4] = [
    "scrap_ward",
    "packet_buffer",
    "probe_service",
    "handshake_forge",
];
/// The field recipes (`outpost_kit` among them, behind research this fixture
/// has not done).
const FIELD: [&str; 3] = ["ice_breaker", "outlet", "power_cell"];

/// A Workbench beside the party and material to spend.
fn app_at_a_stocked_bench(seed: u32) -> App {
    let mut app = app_at_a_workbench(seed);
    let game = app.game_mut().unwrap();
    game.dev_give_item(&ItemId::from("core_fragment"), 200)
        .unwrap();
    app
}

/// `c`, down the rail to the Compile page, and Right onto it.
fn open_bench_compile(app: &mut App) {
    app.handle_key(GameKey::Char('c'));
    for _ in 0..12 {
        if app.mode() == Mode::Craft {
            break;
        }
        app.handle_key(GameKey::Tab);
    }
    assert_eq!(app.mode(), Mode::Craft, "the tabs reach the Compile page");
    app.handle_key(GameKey::Right);
}

fn picks_in_bench_list(app: &App, item: &str) -> usize {
    let game = app.game().unwrap();
    craft_list(true, game)
        .iter()
        .position(|r| r.result == ItemId::from(item))
        .unwrap_or_else(|| panic!("{item} should be offered at the bench"))
}

#[test]
fn the_base_menu_beside_a_workbench_lists_only_field_recipes() {
    let mut app = app_at_a_stocked_bench(710);
    open_command(&mut app, "Compile an item");
    let game = app.game().unwrap();
    let listed: Vec<String> = craft_list(app.craft_at_bench(), game)
        .iter()
        .map(|r| r.result.to_string())
        .collect();
    for item in BENCH_ONLY {
        assert!(!listed.iter().any(|l| l == item), "{item} in {listed:?}");
    }
    for item in FIELD {
        assert!(listed.iter().any(|l| l == item), "{item} in {listed:?}");
    }
    assert_eq!(
        craft_visible(false, game, "").len(),
        listed.len(),
        "the handler and the screen read one list"
    );
}

#[test]
fn the_bench_page_lists_the_bench_recipes_too() {
    let mut app = app_at_a_stocked_bench(711);
    open_bench_compile(&mut app);
    for item in BENCH_ONLY {
        picks_in_bench_list(&app, item);
    }
}

#[test]
fn compile_off_the_bench_is_the_production_pages_tab() {
    let mut app = stocked_app(712);
    open_command(&mut app, "Compile an item");
    assert_eq!(app.mode(), Mode::Craft);
    assert!(app.held_structure().is_none());
    assert!(!app.craft_at_bench(), "the field list, not the bench's");
    assert_eq!(app.hub_page(), Some(&HubPageKey::Named("Production")));
}

#[test]
fn compiling_from_the_bench_page_returns_to_the_page_not_the_map() {
    let mut app = app_at_a_stocked_bench(713);
    open_bench_compile(&mut app);
    let row = picks_in_bench_list(&app, "packet_buffer");
    pick_row(&mut app, row);
    assert_eq!(app.mode(), Mode::CraftQuantity);
    assert_eq!(screen(Mode::CraftQuantity).popup_parent, Some(Mode::Craft));
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Compiling);
    assert_eq!(screen(Mode::Compiling).popup_parent, Some(Mode::Craft));
    app.advance_compile(3600.0);
    while app.mode() == Mode::Notification {
        app.handle_key(GameKey::Esc);
    }
    assert_eq!(app.mode(), Mode::Craft);
    assert!(app.held_structure().is_some(), "the hub stays open");
}

#[test]
fn aborting_a_bench_compile_returns_to_the_page() {
    let mut app = app_at_a_stocked_bench(714);
    open_bench_compile(&mut app);
    let row = picks_in_bench_list(&app, "packet_buffer");
    pick_row(&mut app, row);
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Compiling);
    app.handle_key(GameKey::Char('x'));
    assert_eq!(app.mode(), Mode::Craft);
    assert!(app.held_structure().is_some());
}

/// `refresh_beside` runs inside `after_tick` while compiling; a bench
/// that leaves the cycle must not strand the armed batch, whose in-flight
/// unit's material would otherwise be lost to the next arm.
#[test]
fn losing_the_bench_mid_compile_aborts_the_batch() {
    let mut app = app_at_a_stocked_bench(717);
    open_bench_compile(&mut app);
    let row = picks_in_bench_list(&app, "packet_buffer");
    pick_row(&mut app, row);
    app.handle_key(GameKey::Char('3'));
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Compiling);
    assert!(app.game().unwrap().hand_craft_in_progress());

    let bench = app.held_structure().unwrap();
    app.game_mut().unwrap().remove_structure(bench).unwrap();
    app.advance_compile(1.0);

    assert_ne!(
        app.mode(),
        Mode::Compiling,
        "the hub closed under the batch"
    );
    assert!(
        !app.game().unwrap().hand_craft_in_progress(),
        "leaving Compiling must disarm the batch and refund the unit in flight"
    );
}

#[test]
fn a_zero_or_refused_bench_compile_returns_to_the_page() {
    // Zero is a silent no-op.
    let mut app = app_at_a_stocked_bench(715);
    open_bench_compile(&mut app);
    let row = picks_in_bench_list(&app, "packet_buffer");
    pick_row(&mut app, row);
    app.handle_key(GameKey::Char('0'));
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Craft);
    assert!(app.held_structure().is_some());

    // No material: the engine refuses to arm the batch.
    let mut app = app_at_a_workbench(716);
    open_bench_compile(&mut app);
    let row = picks_in_bench_list(&app, "packet_buffer");
    pick_row(&mut app, row);
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::Craft);
    assert!(app.held_structure().is_some());
}

/// Picks `packet_buffer` on the bench page and types `quantity`.
fn at_packet_buffer_quantity(seed: u32, quantity: &str) -> App {
    let mut app = app_at_a_stocked_bench(seed);
    open_bench_compile(&mut app);
    let row = picks_in_bench_list(&app, "packet_buffer");
    pick_row(&mut app, row);
    for c in quantity.chars() {
        app.handle_key(GameKey::Char(c));
    }
    app
}

#[test]
fn ordering_missing_with_nothing_missing_is_refused_on_the_page() {
    let mut app = at_packet_buffer_quantity(720, "1");
    app.handle_key(GameKey::Char('o'));
    assert_eq!(app.mode(), Mode::CraftQuantity);
    assert_eq!(app.status_line.as_deref(), Some("Nothing is missing."));
    assert!(app.game().unwrap().work_orders().is_empty());
}

#[test]
fn ordering_what_the_base_cannot_make_names_it_and_files_nothing() {
    let mut app = at_packet_buffer_quantity(721, "9999");
    app.handle_key(GameKey::Char('O'));
    assert_eq!(app.mode(), Mode::CraftQuantity);
    let line = app.status_line.clone().expect("the refusal is shown");
    assert!(line.starts_with("Can't order "), "got: {line}");
    assert!(app.game().unwrap().work_orders().is_empty());
}
