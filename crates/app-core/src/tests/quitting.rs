//! Leaving a run, and closing the process.

use super::support::*;
use crate::*;

/// A run with a real save slot behind it, so save-and-quit has somewhere to
/// write. `test_app` leaves `current_save_path` unset, which would make every
/// save a silent no-op.
fn app_with_a_save_slot(name: &str) -> App {
    let assets_dir = test_assets_dir();
    let saves_dir = std::env::temp_dir().join(format!(
        "feral_processes_appcore_quit_{name}_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&saves_dir);
    std::fs::create_dir_all(&saves_dir).unwrap();
    let history_path = std::env::temp_dir().join(format!(
        "feral_processes_appcore_quit_{name}_{}.log",
        std::process::id()
    ));
    let profile_path = std::env::temp_dir().join(format!(
        "feral_processes_appcore_quit_{name}_{}_profile.ron",
        std::process::id()
    ));
    let mut app = App::new(
        assets_dir,
        saves_dir,
        history_path,
        profile_path,
        super::support::arenas_dir(),
        std::env::temp_dir().join("feral_processes_quitting_telemetry.jsonl"),
    );
    app.start_new_game(DifficultyMode::Forgiving, &CharacterChoice::default());
    // A new run queues the onboarding chain's first briefing, which surfaces
    // on the first tick — so it would take the screen out from under the
    // very keypress these tests are about. Drained rather than dismissed,
    // because it reaches the screen *after* a key this test has already
    // spent. `test_app` does the same for the same reason.
    if let Some(game) = app.game_mut() {
        while game.take_notification().is_some() {}
    }
    app
}

/// Opens the menu on the Save & quit page with the cursor on its first row.
fn on_save_page(app: &mut App) {
    app.handle_key(GameKey::Esc);
    while app.mode() != Mode::QuitRunConfirm {
        app.handle_key(GameKey::Char(']'));
    }
    app.handle_key(GameKey::Enter);
    app.menu_selected = 0;
}

/// The whole point of the page: no single key throws the run away. `q` on
/// the map is retired, and the menu's quit row asks again.
#[test]
fn quitting_without_saving_needs_the_confirm() {
    let mut app = test_app(701);
    on_save_page(&mut app);

    pick_row(&mut app, 2);

    assert_eq!(app.mode(), Mode::QuitRunConfirm);
    assert!(app.quit_unsaved_pending());
    assert!(
        app.game().is_some(),
        "the run lives while the question is up"
    );
}

/// The keybar follows the question: the arrows pick a row until the yes/no
/// is up, and then only y/n answer.
#[test]
fn the_keybar_names_y_and_n_while_the_confirm_is_up() {
    let mut app = test_app(703);
    on_save_page(&mut app);
    let keys = |app: &App| Hub::GameMenu.kind().extra_keys(app);
    assert_eq!(keys(&app), vec![("Enter", "pick")]);

    pick_row(&mut app, 2);

    assert_eq!(keys(&app), vec![("y", "quit"), ("n", "stay")]);
}

#[test]
fn declining_the_confirm_stays_in_the_menu_with_the_run() {
    for decline in [GameKey::Esc, GameKey::Char('n'), GameKey::Enter] {
        let mut app = test_app(702);
        on_save_page(&mut app);
        pick_row(&mut app, 2);

        app.handle_key(decline);

        assert_eq!(app.mode(), Mode::QuitRunConfirm, "{decline:?}");
        assert!(!app.quit_unsaved_pending(), "{decline:?}");
        assert!(!app.hub_on_rail, "{decline:?} left the page");
        assert!(app.game().is_some());
    }
}

#[test]
fn confirming_drops_the_run_and_returns_to_the_menu() {
    let mut app = test_app(703);
    on_save_page(&mut app);
    pick_row(&mut app, 2);

    app.handle_key(GameKey::Char('y'));

    assert_eq!(app.mode(), Mode::MainMenu);
    assert!(app.game().is_none(), "quitting should release the run");
    assert!(!app.quit_unsaved_pending());
}

/// Save keeps the player in the menu, with the run.
#[test]
fn save_writes_and_stays() {
    let mut app = app_with_a_save_slot("saveonly");
    app.handle_key(GameKey::Char('.'));
    on_save_page(&mut app);

    pick_row(&mut app, 0);

    assert_eq!(app.mode(), Mode::QuitRunConfirm);
    assert!(app.game().is_some());
    assert_eq!(app.list_saves().len(), 1);
}

/// Save-and-quit has to actually write before it leaves, or it is just the
/// discard path with a friendlier label.
#[test]
fn save_and_quit_writes_the_run_before_leaving() {
    let mut app = app_with_a_save_slot("saveandquit");
    // Move first, so the state on disk would differ from the state at the
    // last autosave if the save were skipped.
    app.handle_key(GameKey::Char('.'));
    let tick_before = app.game().unwrap().current_tick();
    // Without this the test could pass on an autosave having already written
    // this tick, proving nothing about save-and-quit. The clock has to be
    // ahead of the last autosave for the assertion below to have teeth.
    assert!(
        app.run.as_ref().unwrap().last_autosave_tick < tick_before,
        "an autosave already covered tick {tick_before}, so this test cannot \
         tell a real save-and-quit from a skipped one"
    );

    on_save_page(&mut app);
    pick_row(&mut app, 1);

    assert_eq!(
        app.mode(),
        Mode::MainMenu,
        "save-and-quit should leave the run"
    );
    assert!(app.game().is_none());

    let saves = app.list_saves();
    assert_eq!(saves.len(), 1, "the run should have left exactly one save");
    app.set_mode_for_test(Mode::MainMenu);
    app.handle_key(GameKey::Char('l'));
    pick_row(&mut app, 0);
    app.handle_key(GameKey::Char('l'));
    assert_eq!(
        app.mode(),
        Mode::Playing,
        "the written save should load back"
    );
    assert_eq!(
        app.game().unwrap().current_tick(),
        tick_before,
        "save-and-quit wrote a save from before the last action"
    );
}

/// A save that fails holds the player on the page rather than leaving
/// anyway. Leaving would discard the run right after being asked to preserve
/// it.
#[test]
fn a_failed_save_does_not_quit() {
    let mut app = app_with_a_save_slot("failedsave");
    // A path under a *file* rather than a directory: the write cannot
    // succeed, and nothing about the run itself has to be broken to arrange
    // it.
    let blocker = std::env::temp_dir().join(format!(
        "feral_processes_appcore_quit_blocker_{}",
        std::process::id()
    ));
    std::fs::write(&blocker, b"not a directory").unwrap();
    app.run.as_mut().unwrap().current_save_path = Some(blocker.join("save.bin"));

    on_save_page(&mut app);
    pick_row(&mut app, 1);

    assert_eq!(
        app.mode(),
        Mode::QuitRunConfirm,
        "a failed save must not be treated as a successful one"
    );
    assert!(app.game().is_some(), "the run has to survive a failed save");
    assert!(
        app.status_line
            .as_deref()
            .is_some_and(|s| s.contains("Save failed")),
        "the player has to be told why they are still here, got {:?}",
        app.status_line
    );
}

/// The main menu's `q` ends the process, so it asks too — it sits one key
/// from `n` and `l`.
#[test]
fn q_at_the_main_menu_asks_before_closing_the_process() {
    let mut app = test_app(704);
    app.set_game_for_test(None);
    app.set_mode_for_test(Mode::MainMenu);

    app.handle_key(GameKey::Char('q'));

    assert_eq!(app.mode(), Mode::QuitAppConfirm);
    assert!(!app.quit, "the question must not have answered itself");

    app.handle_key(GameKey::Char('y'));
    assert!(app.quit, "'y' should close the process");
}

#[test]
fn declining_the_app_quit_confirm_returns_to_the_main_menu() {
    for decline in [GameKey::Esc, GameKey::Char('n')] {
        let mut app = test_app(705);
        app.set_game_for_test(None);
        app.set_mode_for_test(Mode::MainMenu);
        app.handle_key(GameKey::Char('q'));

        app.handle_key(decline);

        assert_eq!(
            app.mode(),
            Mode::MainMenu,
            "{decline:?} should cancel the quit"
        );
        assert!(!app.quit, "{decline:?} must not close the process");
    }
}

/// The app-quit confirm is reachable by arrow keys and Enter as well as by
/// its letters, the same as every other menu.
#[test]
fn the_app_quit_confirm_takes_arrows_and_enter() {
    let mut app = test_app(706);
    app.set_game_for_test(None);
    app.set_mode_for_test(Mode::MainMenu);
    app.handle_key(GameKey::Char('q'));
    // Row 1 is "No, stay".
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::MainMenu);
    assert!(!app.quit);
}

/// Esc on the main menu asks the same question `q` does rather than doing
/// nothing; the answer is still the player's.
#[test]
fn esc_on_the_main_menu_opens_the_quit_confirm() {
    let mut app = test_app(9200);
    app.set_mode_for_test(Mode::MainMenu);

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::QuitAppConfirm);
    assert!(!app.quit, "asking is not quitting");
}
