//! The field-routine flow: `Mode::FieldRoutine` and `Mode::FieldRoutineAlly` — see
//! `Game::field_routines`/`Game::run_field_routine`.

use super::support::*;
use crate::*;

#[test]
fn a_from_playing_opens_field_routine() {
    let mut app = test_app(70);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
}

#[test]
fn a_whole_party_routine_casts_immediately_and_returns_to_playing() {
    let mut app = app_with_player_routines(71, &["built:field_regen+group"], 100.0);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    pick_row(&mut app, 0);
    assert_eq!(
        app.status_line, None,
        "invocation was refused with: {:?}",
        app.status_line
    );
    assert_eq!(app.mode(), Mode::Playing);

    let buffs = app.game_mut().unwrap().active_buffs();
    assert!(
        buffs.iter().any(|b| b.name == "field_regen+group"),
        "the buff should now be running"
    );
}

#[test]
fn a_one_ally_routine_opens_the_ally_picker_then_casts_on_the_pick() {
    let mut app = app_with_player_routines(72, &["built:field_mitigation"], 100.0);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    pick_row(&mut app, 0);
    assert_eq!(
        app.mode(),
        Mode::FieldRoutineAlly,
        "a OneAlly routine needs a target before it can run"
    );
    assert_eq!(app.run.as_ref().unwrap().pending_field_routine, Some(0));

    pick_row(&mut app, 0); // "You" — the only holder, and the only ally
    assert_eq!(
        app.status_line, None,
        "invocation was refused with: {:?}",
        app.status_line
    );
    assert_eq!(app.mode(), Mode::Playing);
    assert_eq!(app.run.as_ref().unwrap().pending_field_routine, None);

    let buffs = app.game_mut().unwrap().active_buffs();
    assert!(
        buffs.iter().any(|b| b.name == "field_mitigation"),
        "the buff should now be running on the player"
    );
}

#[test]
fn escape_backs_out_of_field_routine_without_casting_anything() {
    let mut app = app_with_player_routines(73, &["built:field_regen+group"], 100.0);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Playing);

    let buffs = app.game_mut().unwrap().active_buffs();
    assert!(buffs.is_empty(), "escaping must not have run anything");
}

#[test]
fn escape_backs_out_of_the_ally_picker_to_field_routine_without_casting_anything() {
    let mut app = app_with_player_routines(74, &["built:field_mitigation"], 100.0);
    app.handle_key(GameKey::Char('a'));
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::FieldRoutineAlly);

    app.handle_key(GameKey::Esc);
    assert_eq!(
        app.mode(),
        Mode::FieldRoutine,
        "backs out one step, same as BattleAlly -> BattleSpecial"
    );
    assert_eq!(app.run.as_ref().unwrap().pending_field_routine, None);

    let buffs = app.game_mut().unwrap().active_buffs();
    assert!(buffs.is_empty(), "escaping must not have run anything");

    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Playing);
}

#[test]
fn an_unaffordable_routine_is_refused_and_does_not_change_mode() {
    // A Field Mitigation costs more Power than 5.0 covers.
    let mut app = app_with_player_routines(75, &["built:field_mitigation"], 5.0);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    pick_row(&mut app, 0);

    assert_eq!(
        app.mode(),
        Mode::FieldRoutine,
        "a refused run must not advance to the ally picker or back to Playing"
    );
    assert!(app.status_line.is_some(), "the refusal should be reported");

    let buffs = app.game_mut().unwrap().active_buffs();
    assert!(buffs.is_empty(), "nothing should have been armed");
}

#[test]
fn the_ally_picker_offers_only_the_player_and_the_active_party() {
    let mut app = app_with_owned_and_wild_neighbors(76, &["built:field_mitigation"]);
    app.handle_key(GameKey::Char('a'));
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::FieldRoutineAlly);

    // Just "You": the fixture's owned program is never added to the party
    // (`party_slot: None`), and a `Creature`-scoped buff only ever ticks on
    // the player and the party (`Game::tick_field_buffs`) — offering a
    // benched program here used to let an invocation pay Power for a buff that
    // ticked nowhere, same bug as offering the wild neighbor would be.
    let offered = app.field_ally_options(0);
    assert_eq!(
        offered.len(),
        1,
        "only the player should be offered, found {} rows",
        offered.len()
    );
    assert_eq!(offered[0].name, "You");

    // Through the roster rather than `view_entities`, which is a window onto
    // the map and refuses a `Tamed` program out here: an owned program
    // stands in base space, and its `Position` on the open grid is the tile
    // it was beaten on (see `Game::stands_inside_the_base`).
    let owned = app
        .game_mut()
        .unwrap()
        .owned_program_views()
        .into_iter()
        .find(|e| !e.is_player && e.is_tamed)
        .expect("the fixture placed one owned, non-party program");
    assert!(
        offered.iter().all(|o| o.entity != owned.entity),
        "an owned program that isn't in the active party must not be offered"
    );

    let wild = app
        .game_mut()
        .unwrap()
        .view_entities(50, 50)
        .into_iter()
        .find(|e| !e.is_player && !e.is_tamed)
        .expect("the fixture placed one wild neighbor");
    assert!(
        offered.iter().all(|o| o.entity != wild.entity),
        "the wild neighbor must never be offered as an invocation target"
    );

    // Down past the end of the (player-only) list lands on the same row — proof the
    // picker has no second row to select.
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 0, "Down wraps back onto the one row");
    assert_eq!(app.mode(), Mode::FieldRoutineAlly);

    // The one real row, "You", still runs fine.
    pick_row(&mut app, 0);
    assert_eq!(
        app.status_line, None,
        "invocation was refused with: {:?}",
        app.status_line
    );
    assert_eq!(app.mode(), Mode::Playing);

    let buffs = app.game_mut().unwrap().active_buffs();
    assert!(
        buffs.iter().any(|b| b.name == "field_mitigation"),
        "the buff should now be running on the player"
    );
}

/// The cell picker (`Mode::FieldRoutineCell`) opens only for a routine whose
/// `FieldRoutineView::second_pick` asks for one.
#[test]
fn only_a_cell_routine_opens_the_cell_picker() {
    let mut app = app_underground_with_routines(90, &["built:jump"]);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::FieldRoutineCell);
    assert_eq!(app.run.as_ref().unwrap().pending_field_routine, Some(0));
    assert_eq!(
        app.run.as_ref().unwrap().field_cursor,
        app.game().unwrap().stack_pos_xy(),
        "the cursor opens on the party's own cell"
    );

    // Buffer Overrun needs no second pick and commits from the list.
    let mut app = app_underground_with_routines(91, &["built:phase"]);
    app.handle_key(GameKey::Char('a'));
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::Playing);
    assert_eq!(app.run.as_ref().unwrap().field_cursor, None);
}

/// An out-of-bounds coordinate is unreachable rather than lethal — the
/// engine refuses one anyway, but the player must never be able to aim at
/// one in the first place.
#[test]
fn the_cursor_clamps_to_the_frame_bounds() {
    let mut app = app_underground_with_routines(92, &["built:jump"]);
    let (w, h) = app.game().unwrap().frame_bounds().unwrap();
    app.handle_key(GameKey::Char('a'));
    pick_row(&mut app, 0);

    for _ in 0..(w + h + 10) {
        app.handle_key(GameKey::Left);
        app.handle_key(GameKey::Up);
    }
    assert_eq!(app.run.as_ref().unwrap().field_cursor, Some((0, 0)));

    for _ in 0..(w + h + 10) {
        app.handle_key(GameKey::Right);
        app.handle_key(GameKey::Down);
    }
    assert_eq!(app.run.as_ref().unwrap().field_cursor, Some((w - 1, h - 1)));
}

/// Esc backs out spending nothing, matching every other second pick.
#[test]
fn esc_backs_out_of_the_cell_picker_spending_nothing() {
    let mut app = app_underground_with_routines(93, &["built:jump"]);
    let before = app.game().unwrap().stack_pos_xy();
    app.handle_key(GameKey::Char('a'));
    pick_row(&mut app, 0);
    app.handle_key(GameKey::Right);
    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::FieldRoutine, "Esc steps back one screen");
    assert_eq!(app.run.as_ref().unwrap().pending_field_routine, None);
    assert_eq!(app.run.as_ref().unwrap().field_cursor, None);
    assert_eq!(
        app.game().unwrap().stack_pos_xy(),
        before,
        "backing out of the picker moved the party"
    );
}

/// Enter commits the jump the cursor is on. Aimed at the party's own cell,
/// which is walkable and reachable by definition, so this asserts the
/// *plumbing* rather than any of the engine's landing rules.
#[test]
fn enter_commits_the_jump_the_cursor_is_aimed_at() {
    let mut app = app_underground_with_routines(94, &["built:jump"]);
    app.handle_key(GameKey::Char('a'));
    pick_row(&mut app, 0);
    app.handle_key(GameKey::Enter);

    assert_eq!(
        app.status_line, None,
        "the jump was refused with: {:?}",
        app.status_line
    );
    assert_eq!(app.mode(), Mode::Playing);
    assert_eq!(app.run.as_ref().unwrap().field_cursor, None);
    assert_eq!(app.run.as_ref().unwrap().pending_field_routine, None);
}

/// On open grid both movement routines are greyed with the reason the
/// engine wrote, and picking one says so rather than running.
#[test]
fn the_movement_routines_are_greyed_on_the_surface() {
    let mut app = app_with_player_routines(95, &["built:jump"], 100.0);
    app.handle_key(GameKey::Char('a'));
    pick_row(&mut app, 0);
    assert_eq!(
        app.mode(),
        Mode::FieldRoutine,
        "it must not open the cell picker"
    );
    assert_eq!(
        app.status_line.as_deref(),
        Some("Can't run jump — only in the Stack.")
    );
}

#[test]
fn capital_a_toggles_auto_recast_on_the_highlighted_row_and_stays() {
    let mut app = app_with_player_routines(75, &["built:field_regen+group"], 100.0);
    app.handle_key(GameKey::Char('a'));
    app.handle_key(GameKey::Char('A'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    assert_eq!(
        app.status_line.as_deref(),
        Some("Auto-recast on for field_regen+group.")
    );
    let rows = app.game_mut().unwrap().field_routines();
    assert_eq!(rows[0].auto_recast, Some(true));

    app.handle_key(GameKey::Char('A'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    assert_eq!(
        app.status_line.as_deref(),
        Some("Auto-recast off for field_regen+group.")
    );
    let rows = app.game_mut().unwrap().field_routines();
    assert_eq!(rows[0].auto_recast, Some(false));
}

#[test]
fn auto_recast_on_an_ineligible_row_refuses() {
    let mut app = app_with_player_routines(76, &["built:field_mitigation"], 100.0);
    app.handle_key(GameKey::Char('a'));
    app.handle_key(GameKey::Char('A'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    assert!(
        app.status_line
            .as_deref()
            .is_some_and(|s| s.contains("doesn't run out")),
        "{:?}",
        app.status_line
    );
}

#[test]
fn toggling_auto_recast_does_not_move_the_highlight() {
    let mut app = app_with_player_routines(
        77,
        &["built:field_regen+group", "built:field_mitigation"],
        100.0,
    );
    app.handle_key(GameKey::Char('a'));
    highlight_row(&mut app, 1);
    let before = app.menu_selected;
    app.handle_key(GameKey::Char('A'));
    assert_eq!(app.menu_selected, before);
    assert_eq!(app.mode(), Mode::FieldRoutine);
}

#[test]
fn auto_recast_on_an_empty_list_does_nothing() {
    let mut app = app_with_player_routines(78, &[], 100.0);
    app.handle_key(GameKey::Char('a'));
    app.handle_key(GameKey::Char('A'));
    assert_eq!(app.mode(), Mode::FieldRoutine);
    assert_eq!(app.status_line, None);
}
