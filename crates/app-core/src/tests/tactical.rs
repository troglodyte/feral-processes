//! The three screens a tactical fight is fought through, and the loop that
//! paces the wild side.

use super::support::{
    app_with_companions_in_the_party, click_tile, hover_tile, install_player_routines, learn_image,
    pick_row, test_app, walk,
};
use crate::{
    App, GameKey, Mode, PointerButton, SoundEvent, TACTICAL_HANDOVER_SECONDS,
    TACTICAL_STEPS_PER_SECOND, TACTICAL_TURNS_PER_SECOND, TacticalIntent, TargetMark,
};
use feral_processes_engine::resources::DifficultyMode;
use feral_processes_engine::tactical::reach;
use feral_processes_engine::{Game, MESSAGE_LOG_CAP, MessageKind};

/// An app standing in a fight opened by walking into a lone wild program.
///
/// `battling_app_with`'s sweep, and deliberately the same one: the bump is
/// the real path into `Game::start_battle`, so what this opens is what
/// walking into a pack opens. `tactical` says which model to ask for.
fn fighting_app(tactical: bool) -> App {
    for seed in 0..200u32 {
        let mut app = test_app(seed);
        if tactical {
            app.profile.tactical_battles = true;
            let mut game = app
                .run
                .take()
                .map(|run| run.game)
                .expect("the fixture has a game");
            game.install_profile(app.profile.clone());
            app.set_game_for_test(Some(game));
        }
        let game = app.game_mut().expect("the fixture has a game");
        let player = game.player_status().position;
        let target = game
            .view_entities(12, 12)
            .into_iter()
            .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
            .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1);
        let Some(target) = target else { continue };
        walk(
            &mut app,
            match (target.pos.0 - player.0, target.pos.1 - player.1) {
                (1, 0) => GameKey::Right,
                (-1, 0) => GameKey::Left,
                (0, 1) => GameKey::Down,
                _ => GameKey::Up,
            },
        );
        let opened = if tactical {
            app.mode() == Mode::TacticalBattle
        } else {
            app.mode() == Mode::Battle
        };
        if opened {
            let _ = app.take_sounds();
            return app;
        }
    }
    panic!("no seed under 200 put a lone wild program next to the player");
}

pub(super) fn fighting(_seed: u32) -> App {
    fighting_app(true)
}

/// `fighting_app(true)`, with the player already knowing Emulate and one
/// learned image — todo #100 Task 6's fixture for the battle map's own
/// picker. Both are written before the walk into battle: `learn_image`'s
/// save round trip never persists a fight in progress, so editing the save
/// afterward would silently drop the fight rather than teach the image.
fn emulating_tactical_app() -> App {
    for seed in 0..200u32 {
        let mut app = test_app(seed);
        app.profile.tactical_battles = true;
        let mut game = app
            .run
            .take()
            .map(|run| run.game)
            .expect("the fixture has a game");
        game.install_profile(app.profile.clone());
        app.set_game_for_test(Some(game));
        let species = app
            .game()
            .unwrap()
            .species_defs()
            .into_iter()
            .find(|d| !d.is_hybrid())
            .expect("at least one species ships")
            .id;
        install_player_routines(&mut app, &["emulate"]);
        learn_image(&mut app, &species);
        // Both round trips above load a fresh `Game` that has never had
        // `install_profile` called on it — that only happens where app-core
        // itself does, never inside `Game::load` — so the tactical-battles
        // toggle set above would otherwise be lost and every fight here
        // would open the group model instead.
        let mut game = app
            .run
            .take()
            .map(|run| run.game)
            .expect("the fixture has a game");
        game.install_profile(app.profile.clone());
        app.set_game_for_test(Some(game));

        let game = app.game_mut().unwrap();
        let player = game.player_status().position;
        let target = game
            .view_entities(12, 12)
            .into_iter()
            .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
            .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1);
        let Some(target) = target else { continue };
        walk(
            &mut app,
            match (target.pos.0 - player.0, target.pos.1 - player.1) {
                (1, 0) => GameKey::Right,
                (-1, 0) => GameKey::Left,
                (0, 1) => GameKey::Down,
                _ => GameKey::Up,
            },
        );
        if app.mode() == Mode::TacticalBattle {
            let _ = app.take_sounds();
            wait_for_the_player(&mut app);
            return app;
        }
    }
    panic!("no seed under 200 put a lone wild program next to the player");
}

/// A battle-map fight whose player holds the charge routine and has started
/// it on the adjacent hostile, then waited for their turn to come round: the
/// acting body is a charger.
fn charging_app() -> App {
    charging_app_in(true)
}

fn charging_app_in(tactical: bool) -> App {
    let assets = super::support::test_assets_dir();
    for seed in 0..200u32 {
        let mut app = test_app(seed);
        app.profile.tactical_battles = tactical;
        let mut game = Game::new(seed, DifficultyMode::Forgiving, &assets).unwrap();
        while game.take_notification().is_some() {}
        app.set_game_for_test(Some(game));
        install_player_routines(&mut app, &["haymaker"]);
        let mut game = app.run.take().map(|run| run.game).unwrap();
        game.install_profile(app.profile.clone());
        app.set_game_for_test(Some(game));

        let game = app.game_mut().unwrap();
        let player = game.player_status().position;
        let Some(target) = game
            .view_entities(12, 12)
            .into_iter()
            .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
            .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1)
        else {
            continue;
        };
        walk(
            &mut app,
            match (target.pos.0 - player.0, target.pos.1 - player.1) {
                (1, 0) => GameKey::Right,
                (-1, 0) => GameKey::Left,
                (0, 1) => GameKey::Down,
                _ => GameKey::Up,
            },
        );
        if !tactical {
            if app.mode() != Mode::Battle {
                continue;
            }
            let game = app.game_mut().unwrap();
            let special = game.battle_special_options(0)[0].index;
            let action = feral_processes_engine::battle::BattleAction::Special {
                ability: special,
                target: feral_processes_engine::battle::SpecialTarget::EnemyGroup { group: 0 },
                image: None,
            };
            app.commit_battle_action(0, action);
            return app;
        }
        if app.mode() != Mode::TacticalBattle {
            continue;
        }
        wait_for_the_player(&mut app);
        // The lone party body is the player; the other body is the hostile.
        let view = app.game_mut().unwrap().tactical_view().unwrap();
        let acting = view.order[view.active.unwrap()].entity;
        // Haymaker reaches one cell and a fight rarely opens with a hostile
        // that close, so the wind-up is aimed at the winder's own cell: the
        // aim locks either way, and this is about the charge, not the hit.
        let Some(cell) = view
            .bodies
            .iter()
            .find(|b| b.entity == acting)
            .map(|b| b.cell)
        else {
            continue;
        };
        if !app.game_mut().unwrap().tactical_use_routine(0, cell) {
            continue;
        }
        wait_for_the_player(&mut app);
        return app;
    }
    panic!("no seed under 200 put the player in a charge");
}

fn acting_body_charge(app: &mut App) -> Option<(u32, u32)> {
    let view = app.game_mut()?.tactical_view()?;
    let acting = view.order[view.active?].entity;
    view.bodies.iter().find(|b| b.entity == acting)?.charge
}

#[test]
fn a_charging_slot_in_the_group_model_offers_only_hold_and_release() {
    let mut app = charging_app_in(false);
    let game = app.game_mut().unwrap();
    let keys: Vec<char> = game
        .battle_action_options(0)
        .iter()
        .map(|o| o.key)
        .collect();
    assert_eq!(keys, vec!['h', 'x']);
    app.handle_key(GameKey::Char('h'));
    assert!(app.status_line.is_none(), "{:?}", app.status_line);
}

#[test]
fn h_holds_a_charge_on_the_battle_map() {
    let mut app = charging_app();
    let (k, n) = acting_body_charge(&mut app).expect("the acting body is charging");
    app.handle_key(GameKey::Char('H'));
    wait_for_the_player(&mut app);
    let (k2, n2) = acting_body_charge(&mut app).expect("still charging");
    assert_eq!((k2, n2), (k + 1, n));
}

#[test]
fn x_releases_a_charge_on_the_battle_map() {
    let mut app = charging_app();
    app.handle_key(GameKey::Char('X'));
    wait_for_the_player(&mut app);
    assert_eq!(acting_body_charge(&mut app), None);
}

#[test]
fn a_charger_refuses_a_step_and_other_actions() {
    let mut app = charging_app();
    let before = acting_body_charge(&mut app);
    let cell = acting_cell(&mut app);
    for key in [
        GameKey::Right,
        GameKey::Left,
        GameKey::Char('a'),
        GameKey::Char('d'),
        GameKey::Char('s'),
        GameKey::Char('U'),
        GameKey::Char('V'),
    ] {
        app.status_line = None;
        app.handle_key(key);
        assert_eq!(app.mode(), Mode::TacticalBattle, "{key:?}");
        assert!(app.status_line.is_some(), "{key:?} was not refused aloud");
        assert_eq!(acting_cell(&mut app), cell, "{key:?}");
        assert_eq!(acting_body_charge(&mut app), before, "{key:?}");
    }
}

#[test]
fn h_and_x_refuse_when_nothing_is_charging() {
    let mut app = fighting(9102);
    wait_for_the_player(&mut app);
    for key in [GameKey::Char('H'), GameKey::Char('X')] {
        app.status_line = None;
        app.handle_key(key);
        assert_eq!(app.status_line.as_deref(), Some("Not charging."));
    }
}

#[test]
fn walking_into_a_pack_with_the_toggle_on_opens_the_battle_map() {
    let app = fighting(9101);
    assert_eq!(app.mode(), Mode::TacticalBattle);
    assert!(
        app.game()
            .expect("the fixture has a game")
            .in_tactical_battle()
    );
}

#[test]
fn the_toggle_off_still_opens_the_abstract_screen() {
    let app = fighting_app(false);
    assert_eq!(app.mode(), Mode::Battle);
    assert!(
        !app.game()
            .expect("the fixture has a game")
            .in_tactical_battle()
    );
}

/// A tactical fight narrates as it resolves, so none of the reveal's
/// machinery may hold its lines back — and a key pressed on the battle map
/// must act rather than being eaten by `handle_key`'s skip.
#[test]
fn a_tactical_fight_is_not_a_reveal() {
    let app = fighting(9103);
    assert!(
        !app.mode().is_battle(),
        "the reveal gate would pace the map"
    );
    assert!(!app.is_revealing());
}

/// The cursor opens on the acting body's own cell, never on a hostile: a
/// `Radius` centred on the caster is a legal aim, and a cursor the player
/// did not put there is how a blast lands on the party.
#[test]
fn the_aim_cursor_opens_on_the_acting_body() {
    let mut app = fighting(9104);
    wait_for_the_player(&mut app);
    let acting = acting_cell(&mut app);

    app.handle_key(GameKey::Char('a'));

    assert_eq!(app.mode(), Mode::TacticalAim);
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, Some(acting));
    assert_eq!(
        app.run.as_ref().unwrap().pending_tactical,
        Some(TacticalIntent::Swing)
    );
}

#[test]
fn escape_takes_the_cursor_back_without_spending_the_action() {
    let mut app = fighting(9105);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::TacticalAim);

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::TacticalBattle);
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, None);
    assert_eq!(app.run.as_ref().unwrap().pending_tactical, None);
    assert!(
        !app.game_mut()
            .expect("the fixture has a game")
            .tactical_view()
            .expect("the fight is open")
            .acted,
        "backing out of the cursor spent the turn"
    );
}

/// The cursor is held on the board, so a commit always names a cell the
/// engine can answer about.
#[test]
fn the_cursor_stays_on_the_board() {
    let mut app = fighting(9106);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('a'));
    let side = app
        .game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open")
        .board
        .side;

    for _ in 0..(side * 2) {
        app.handle_key(GameKey::Left);
        app.handle_key(GameKey::Up);
    }
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, Some((0, 0)));

    for _ in 0..(side * 2) {
        app.handle_key(GameKey::Right);
        app.handle_key(GameKey::Down);
    }
    assert_eq!(
        app.run.as_ref().unwrap().tactical_cursor,
        Some((side - 1, side - 1))
    );
}

/// `[E]` is uppercase because lowercase letters are row selectors, and it
/// hands the turn on without spending the action.
#[test]
fn end_turn_hands_the_turn_on() {
    let mut app = fighting(9107);
    wait_for_the_player(&mut app);
    assert!(app.tactical_player_turn());

    app.handle_key(GameKey::Char('E'));

    assert!(
        !app.tactical_player_turn(),
        "[E] left the turn where it was"
    );
}

/// The wild side is paced against `dt` and not against the frame — one beat
/// per beat's worth of seconds, whatever the machine renders at.
#[test]
fn the_wild_side_is_paced_against_the_clock() {
    let mut app = fighting(9108);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('E'));
    assert!(!app.tactical_player_turn(), "a wild body is up");

    let before = acting_cell(&mut app);
    // A frame far too short to owe a beat.
    app.advance_tactical(0.001);
    assert_eq!(
        acting_cell(&mut app),
        before,
        "a beat was spent inside a frame that had not paid for one"
    );

    // The hand-over and not the turn beat: this body has just been handed
    // the turn and has spent nothing, which is the wait the camera's hold
    // and pan live inside. The turn beat is what it will owe between
    // arriving and striking.
    app.advance_tactical(TACTICAL_HANDOVER_SECONDS);
    assert_ne!(
        acting_cell(&mut app),
        before,
        "a full hand-over spent nothing at all"
    );
}

/// **The regression the whole seam exists for.** A hostile used to cross its
/// entire allowance in the frame its turn came up in, which read as a
/// teleport; one beat now buys exactly one cell.
///
/// Driven **from the bell** rather than after the order has come round: by
/// then the first hostile is already standing next to somebody and has
/// nothing left to walk, so the fixture would prove nothing.
#[test]
fn one_beat_moves_a_wild_body_exactly_one_cell() {
    let mut app = fighting(9111);
    open_on_a_wild_turn(&mut app);

    let before = acting_cell(&mut app);
    app.advance_tactical(TACTICAL_HANDOVER_SECONDS);
    let after = acting_cell(&mut app);

    assert_eq!(
        (after.0 - before.0).abs().max((after.1 - before.1).abs()),
        1,
        "one beat carried the body from {before:?} to {after:?}"
    );
}

/// The hand-over is its own wait, and a turn beat is not one.
///
/// **The third rate, and the one the camera lives in.** gui holds the view
/// on the body that just acted for long enough to read the blow and then
/// pans to whoever is next, and both have to land before that body moves —
/// `the_hold_and_the_pan_both_fit_inside_the_hand_over` is the other half of
/// this, measured against the real easing. Stretching
/// `TACTICAL_TURNS_PER_SECOND` to buy the room would have charged for it
/// twice, since every wild turn spends a hand-over *and* a beat between
/// arriving and striking.
///
/// Both halves, because "the hand-over is enough" passes against a
/// hand-over that has quietly become the turn beat again. That the two are
/// ordered at all is a `const` assertion beside the constant, so it cannot
/// be a test that somebody deletes.
#[test]
fn a_freshly_handed_turn_waits_the_hand_over_and_not_a_turn_beat() {
    let mut app = fighting(9111);
    open_on_a_wild_turn(&mut app);
    let before = acting_cell(&mut app);

    app.advance_tactical(1.0 / TACTICAL_TURNS_PER_SECOND);
    assert_eq!(
        acting_cell(&mut app),
        before,
        "a body that had just been handed the turn set off on a turn beat"
    );

    // The carry accumulates, so this is the remainder of the hand-over and
    // not a second full one.
    app.advance_tactical(TACTICAL_HANDOVER_SECONDS - 1.0 / TACTICAL_TURNS_PER_SECOND + 0.001);
    assert_ne!(
        acting_cell(&mut app),
        before,
        "a full hand-over spent nothing at all"
    );
}

/// A body mid-walk is paced against the faster of the two rates, so a long
/// approach does not take five seconds — and a body that has not set off yet
/// waits the whole hand-over, which is what makes the handover legible.
#[test]
fn a_walking_body_steps_at_the_step_rate_and_not_the_turn_rate() {
    let mut app = fighting(9112);
    open_on_a_wild_turn(&mut app);

    let start = acting_cell(&mut app);
    // Not enough for a turn beat: a body that has chosen nothing yet waits.
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    assert_eq!(
        acting_cell(&mut app),
        start,
        "the first step went before the turn beat that announces it"
    );

    // A frame at a time until the body is genuinely part-way through its
    // approach — the window is narrower than a turn beat, which is the whole
    // point of there being a second rate.
    let mut walking = false;
    for _ in 0..600 {
        walking = app
            .game()
            .expect("the fixture has a game")
            .tactical_walking();
        if walking || app.tactical_player_turn() {
            break;
        }
        app.advance_tactical(1.0 / 60.0);
    }
    assert!(walking, "no body took an approach long enough to test");

    let mid = acting_cell(&mut app);
    // A hair over a step, so an accumulated float remainder cannot make this
    // flake; still four times inside a turn beat, which is what is being
    // asserted.
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND + 0.001);
    assert_ne!(
        acting_cell(&mut app),
        mid,
        "a body mid-walk was made to wait a whole turn beat for its next cell"
    );
}

/// Hands the turn on once if the player has it, so the fight is sitting on a
/// wild body that has its whole approach still to walk.
fn open_on_a_wild_turn(app: &mut App) {
    if app.tactical_player_turn() {
        app.handle_key(GameKey::Char('E'));
    }
    assert!(!app.tactical_player_turn(), "a wild body is up");
}

/// Nothing paces while the player is the one being waited on, and the carry
/// is held at zero rather than accumulated so the first wild body after a
/// player's turn waits a full beat.
#[test]
fn the_clock_does_not_run_on_the_players_own_turn() {
    let mut app = fighting(9109);
    wait_for_the_player(&mut app);

    app.advance_tactical(10.0);

    assert!(app.tactical_player_turn(), "the player's turn was spent");
    assert_eq!(app.run.as_ref().unwrap().tactical_carry, 0.0);
}

#[test]
fn nothing_paces_outside_a_tactical_screen() {
    let mut app = fighting(9110);
    app.set_mode_for_test(Mode::Playing);

    app.advance_tactical(10.0);

    assert_eq!(app.run.as_ref().unwrap().tactical_carry, 0.0);
}

/// Hands turns on until the player's comes round.
pub(super) fn wait_for_the_player(app: &mut App) {
    for _ in 0..64 {
        if app.tactical_player_turn() {
            return;
        }
        let ran = app
            .game_mut()
            .expect("the fixture has a game")
            .tactical_ai_turn();
        assert!(ran, "nobody is acting and it is not the player");
    }
    panic!("the turn never came round to the player");
}

fn acting_entity(app: &mut App) -> Option<feral_processes_engine::Entity> {
    let view = app.game_mut()?.tactical_view()?;
    Some(view.order[view.active?].entity)
}

fn acting_cell(app: &mut App) -> (i32, i32) {
    let view = app
        .game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open");
    let acting = view.order[view.active.expect("somebody is acting")].entity;
    view.bodies
        .iter()
        .find(|b| b.entity == acting)
        .expect("the acting body is on the board")
        .cell
}

/// **The board's own reach already includes the diagonals** — `walk_field`
/// is Chebyshev, so `movement_field` offers them and the wild side's AI
/// walks them. Until the numpad landed, the player was the one body on the
/// board that could not, which is a manoeuvring advantage handed to the
/// hostiles for no reason anyone chose.
#[test]
fn a_diagonal_the_engine_calls_reachable_is_reachable_by_a_key() {
    let mut app = fighting(9120);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);
    let reachable = app
        .game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open")
        .reachable;

    let diagonals = [
        ((-1, -1), GameKey::UpLeft),
        ((1, -1), GameKey::UpRight),
        ((-1, 1), GameKey::DownLeft),
        ((1, 1), GameKey::DownRight),
    ];
    let (delta, key) = diagonals
        .into_iter()
        .find(|((dx, dy), _)| reachable.contains(&(from.0 + dx, from.1 + dy)))
        .expect("no diagonal neighbour of the acting body was reachable at all");

    app.handle_key(key);

    assert_eq!(
        acting_cell(&mut app),
        (from.0 + delta.0, from.1 + delta.1),
        "{key:?} did not take the body to the diagonal the engine offered it"
    );
}

/// The abstract fight has called this `[s]pecial` since long before there
/// was a board to fight on, and one fight model teaching a key the other
/// refuses is the whole of the cost.
#[test]
fn the_special_key_is_s_the_way_it_is_in_an_abstract_fight() {
    let mut app = fighting(9121);
    wait_for_the_player(&mut app);
    assert!(
        !app.tactical_routine_rows().is_empty(),
        "the acting body can run nothing, so this would pass on the refusal"
    );

    app.handle_key(GameKey::Char('s'));

    assert_eq!(app.mode(), Mode::TacticalRoutine);
}

#[test]
fn r_is_not_a_second_way_into_the_picker() {
    let mut app = fighting(9122);
    wait_for_the_player(&mut app);

    app.handle_key(GameKey::Char('r'));

    assert_eq!(app.mode(), Mode::TacticalBattle);
    assert_eq!(app.status_line, None);
}

/// `[R]`, uppercase, plays the fight out to its end with no pacing — the
/// battle-map door onto `App::auto_resolve`, same as the group roster's.
///
/// `test_app` is always `DifficultyMode::Forgiving` (see `support::test_app`),
/// so `Mode::GameOver` is not a reachable answer here — asserting it anyway
/// only loosens what this pins down.
#[test]
fn r_on_the_players_turn_opens_the_results() {
    let mut app = fighting(9133);
    wait_for_the_player(&mut app);

    app.handle_key(GameKey::Char('R'));

    assert_eq!(app.mode(), Mode::TacticalResult, "{:?}", app.status_line);
}

/// Choosing Emulate from the routine list opens its own image picker
/// rather than the cell cursor — `SpecialTargeting::Image`, todo #100
/// Task 6. Emulate has no cell to aim, so this never reaches
/// `Mode::TacticalAim`.
#[test]
fn choosing_emulate_on_the_battle_map_opens_the_image_picker() {
    use feral_processes_engine::battle::SpecialTargeting;

    let mut app = emulating_tactical_app();
    let options = app.tactical_routine_rows();
    let idx = options
        .iter()
        .position(|o| o.targeting == SpecialTargeting::Image)
        .expect("the fixture installed Emulate");

    app.set_mode_for_test(Mode::TacticalRoutine);
    app.menu_selected = idx;
    app.handle_key(GameKey::Enter);

    assert_eq!(app.mode(), Mode::TacticalEmulate);
    assert_eq!(
        app.run.as_ref().unwrap().pending_tactical_emulate,
        Some(options[idx].index)
    );
}

/// Esc from the image picker returns to the routine list, spending
/// nothing — no action taken, no round spent.
#[test]
fn esc_from_the_tactical_image_picker_returns_to_the_routine_list_spending_nothing() {
    use feral_processes_engine::battle::SpecialTargeting;

    let mut app = emulating_tactical_app();
    let options = app.tactical_routine_rows();
    let idx = options
        .iter()
        .position(|o| o.targeting == SpecialTargeting::Image)
        .expect("the fixture installed Emulate");
    app.set_mode_for_test(Mode::TacticalEmulate);
    app.run.as_mut().unwrap().pending_tactical_emulate = Some(options[idx].index);
    let allowance_before = app.game_mut().unwrap().tactical_view().unwrap().allowance;

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::TacticalRoutine);
    assert_eq!(app.run.as_ref().unwrap().pending_tactical_emulate, None);
    assert_eq!(
        app.game_mut().unwrap().tactical_view().unwrap().allowance,
        allowance_before,
        "cancelling the picker must spend no movement or action"
    );
    assert!(
        !app.game_mut()
            .unwrap()
            .tactical_view()
            .unwrap()
            .bodies
            .iter()
            .any(|b| b.is_player && b.form.is_some()),
        "cancelling the picker must not have invoked anything"
    );
}

/// Picking the row (`emulation_options()` has one here) both selects the
/// image and commits it through `Game::tactical_emulate`, which has no
/// separate confirm step.
#[test]
fn a_row_in_the_tactical_image_picker_invokes_it() {
    use feral_processes_engine::battle::SpecialTargeting;

    let mut app = emulating_tactical_app();
    let options = app.tactical_routine_rows();
    let idx = options
        .iter()
        .position(|o| o.targeting == SpecialTargeting::Image)
        .expect("the fixture installed Emulate");
    app.set_mode_for_test(Mode::TacticalEmulate);
    app.run.as_mut().unwrap().pending_tactical_emulate = Some(options[idx].index);

    pick_row(&mut app, 0);

    assert_eq!(app.mode(), Mode::TacticalBattle);
    assert_eq!(app.run.as_ref().unwrap().pending_tactical_emulate, None);
    assert!(
        app.game_mut()
            .unwrap()
            .tactical_view()
            .unwrap()
            .bodies
            .iter()
            .any(|b| b.is_player && b.form.is_some()),
        "the image must have been invoked"
    );
}

/// Revert is uppercase (`V`) and does nothing while nothing is emulating —
/// `r_is_not_a_second_way_into_the_picker`'s own shape, and the negative
/// half of `v_drops_the_image`.
#[test]
fn v_is_a_no_op_while_not_emulating() {
    let mut app = fighting(9134);
    wait_for_the_player(&mut app);
    let allowance_before = app.game_mut().unwrap().tactical_view().unwrap().allowance;

    app.handle_key(GameKey::Char('V'));

    assert_eq!(app.mode(), Mode::TacticalBattle);
    assert_eq!(
        app.game_mut().unwrap().tactical_view().unwrap().allowance,
        allowance_before,
        "a refused revert must spend nothing"
    );
}

/// `V` drops the image once one is active — `Game::tactical_revert`'s own
/// door, engine-tested for its Power and turn cost
/// (`tactical_revert_removes_emulation_and_costs_no_power`); this pins the
/// key binding that reaches it.
#[test]
fn v_drops_the_image() {
    use feral_processes_engine::battle::SpecialTargeting;

    let mut app = emulating_tactical_app();
    let options = app.tactical_routine_rows();
    let idx = options
        .iter()
        .position(|o| o.targeting == SpecialTargeting::Image)
        .expect("the fixture installed Emulate");
    app.set_mode_for_test(Mode::TacticalEmulate);
    app.run.as_mut().unwrap().pending_tactical_emulate = Some(options[idx].index);
    pick_row(&mut app, 0);
    assert_eq!(
        app.mode(),
        Mode::TacticalBattle,
        "the image must be invoked first"
    );
    wait_for_the_player(&mut app);

    app.handle_key(GameKey::Char('V'));

    assert!(
        !app.game_mut()
            .unwrap()
            .tactical_view()
            .unwrap()
            .bodies
            .iter()
            .any(|b| b.is_player && b.form.is_some()),
        "reverting must drop the image"
    );
}

/// `[R]`'s regression: the whole fight plays out inside one `handle_key`,
/// so every swing pushed its own cue into `SwingCueQueue` — up to
/// `EFFECT_QUEUE_CAP` of them — and the next frame started every one of
/// them at once, a stacked burst rather than the single blow a paced fight
/// sounds. Seed 9136 was checked by hand to take over twenty swings before
/// it ends, so a single surviving cue here is the fix, not a fight too
/// short to tell counted-right from counted-flooded apart.
#[test]
fn pressing_r_plays_at_most_one_swing_cue() {
    let mut app = fighting(9136);
    wait_for_the_player(&mut app);

    app.handle_key(GameKey::Char('R'));

    let sounds = app.take_sounds();
    let swings = sounds.iter().filter(|c| is_swing_cue(c)).count();
    assert!(
        swings <= 1,
        "an auto-resolved tactical fight dumped more than one swing cue into a single frame: {sounds:?}"
    );
    let game = app.game_mut().expect("the fixture has a game");
    assert!(
        game.take_bolts().is_empty(),
        "auto-resolve must drain the bolt queue itself, not leave it for the next frame"
    );
    assert!(
        game.take_tactical_fx().is_empty(),
        "auto-resolve must drain the hit-flash queue itself, not leave it for the next frame"
    );
}

/// Auto-attack's "any key stops it" rule sits above every action, `[R]`
/// included: it only stops the robot, it does not also resolve the fight.
#[test]
fn r_while_auto_attack_runs_only_stops_it() {
    let mut app = fighting(9134);
    open_on_a_wild_turn(&mut app);
    app.handle_key(GameKey::Char('A'));
    assert!(
        app.run.as_ref().unwrap().tactical_auto,
        "[A] did not arm on a wild body's turn"
    );

    app.handle_key(GameKey::Char('R'));

    assert!(
        !app.run.as_ref().unwrap().tactical_auto,
        "[R] did not stop auto-attack"
    );
    assert_eq!(app.mode(), Mode::TacticalBattle);
    assert!(
        app.game().unwrap().has_active_battle(),
        "the fight must still be open — [R] only stopped auto-attack"
    );
}

/// The cursor takes the same eight directions the body walks: a numpad that
/// steers a body but not the cursor it aims with reads as one of the two
/// being broken.
#[test]
fn the_aim_cursor_moves_diagonally_too() {
    let mut app = fighting(9123);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('a'));
    let (cx, cy) = app
        .run
        .as_ref()
        .unwrap()
        .tactical_cursor
        .expect("the cursor is open");

    app.handle_key(GameKey::DownRight);

    assert_eq!(
        app.run.as_ref().unwrap().tactical_cursor,
        Some((cx + 1, cy + 1)),
        "the cursor ignored a diagonal the body would have walked"
    );
}

/// Whether anything in the log says so.
fn log_has(app: &App, needle: &str) -> bool {
    app.game()
        .expect("the fixture has a game")
        .message_log(64)
        .into_iter()
        .any(|line| line.text.contains(needle))
}

/// `d`, because that is the letter `Game::battle_action_options` has bound
/// to Defend since long before there was a board to fight on — the same
/// shared-letter argument `a` and `s` already make here.
#[test]
fn d_hardens_the_acting_body_and_hands_the_turn_on() {
    let mut app = fighting(9110);
    wait_for_the_player(&mut app);
    let acting = acting_entity(&mut app);
    assert!(
        !log_has(&app, "hardens"),
        "fixture: nobody has hardened yet"
    );

    app.handle_key(GameKey::Char('d'));

    assert!(log_has(&app, "hardens"), "[d] hardened nobody");
    assert_ne!(
        acting_entity(&mut app),
        acting,
        "[d] left the turn where it was"
    );
}

/// A key pressed into a wild body's turn would act for a body that is not
/// the player's — the handler's own early return, and a brace is a third
/// action it has to hold for.
#[test]
fn d_does_nothing_on_a_wild_bodys_turn() {
    let mut app = fighting(9111);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('E'));
    assert!(
        !app.tactical_player_turn(),
        "fixture: the wild side must hold the turn"
    );
    let acting = acting_entity(&mut app);

    app.handle_key(GameKey::Char('d'));

    assert!(!log_has(&app, "braces"), "[d] braced a wild body");
    assert_eq!(
        acting_entity(&mut app),
        acting,
        "[d] spent a turn that was not the player's"
    );
}

/// The round a fight is in, or `None` once it has closed.
fn tactical_round(app: &mut App) -> Option<u32> {
    Some(app.game_mut()?.tactical_view()?.round)
}

/// What the acting body has left to spend, for a test asserting that a key
/// spent nothing.
fn tactical_allowance(app: &mut App) -> u32 {
    app.game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open")
        .allowance
}

/// The whole feature: a whole round goes by with no key pressed.
///
/// `the_clock_does_not_run_on_the_players_own_turn` is the other half — the
/// same advance without `[A]` leaves the player's turn exactly where it was,
/// so this cannot be passing on a clock that would have run anyway.
#[test]
fn auto_attack_spends_the_partys_own_turn_without_a_keypress() {
    let mut app = fighting(9130);
    wait_for_the_player(&mut app);
    let opened = tactical_round(&mut app).expect("the fight is open");

    app.handle_key(GameKey::Char('A'));

    let mut moved_on = false;
    for _ in 0..64 {
        app.advance_tactical(TACTICAL_HANDOVER_SECONDS);
        moved_on = tactical_round(&mut app).is_none_or(|round| round > opened);
        if moved_on {
            break;
        }
    }
    assert!(
        moved_on,
        "the round never turned over, so the party's turn was never spent"
    );
}

/// **The stop is read before the wait, not after it.** A player reaching for
/// the keyboard while a hostile is mid-walk means to take over, and the wait
/// that swallows keys during a wild turn would otherwise swallow that too —
/// leaving the only way to stop auto-attack a key pressed inside a window the
/// player cannot see the boundaries of.
#[test]
fn auto_attack_arms_and_stops_while_the_wild_side_is_moving() {
    let mut app = fighting(9131);
    open_on_a_wild_turn(&mut app);

    app.handle_key(GameKey::Char('A'));
    assert!(
        app.run.as_ref().unwrap().tactical_auto,
        "[A] did not arm on a wild body's turn"
    );

    app.handle_key(GameKey::Char('A'));
    assert!(
        !app.run.as_ref().unwrap().tactical_auto,
        "a key did not stop it"
    );
}

/// The key that stops the robot must not also move the body it was driving.
#[test]
fn the_key_that_stops_auto_attack_spends_nothing() {
    let mut app = fighting(9132);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('A'));
    let cell = acting_cell(&mut app);
    let allowance = tactical_allowance(&mut app);

    app.handle_key(GameKey::Left);

    assert!(
        !app.run.as_ref().unwrap().tactical_auto,
        "a direction key did not stop it"
    );
    assert_eq!(
        acting_cell(&mut app),
        cell,
        "the stopping key walked a body"
    );
    assert_eq!(
        tactical_allowance(&mut app),
        allowance,
        "the stopping key spent movement"
    );
    assert!(
        app.tactical_player_turn(),
        "the stopping key gave the turn away"
    );
}

/// Runs the fight to its end with auto-attack, as the player would by
/// arming it and watching.
fn finish_by_auto(app: &mut App) {
    wait_for_the_player(app);
    app.handle_key(GameKey::Char('A'));
    for _ in 0..200 {
        if app.mode() != Mode::TacticalBattle {
            break;
        }
        // A frame long enough to owe many beats: the loop spends every one it
        // has paid for, so this runs the fight rather than watching it.
        app.advance_tactical(100.0);
    }
}

fn is_swing_cue(cue: &SoundEvent) -> bool {
    matches!(cue, SoundEvent::Hit | SoundEvent::Crit | SoundEvent::Miss)
}

/// Runs auto-attack a beat at a time until a swing is heard, never calling
/// `advance_reveal`, and says whether one was.
fn auto_until_a_swing(app: &mut App) -> bool {
    wait_for_the_player(app);
    app.handle_key(GameKey::Char('A'));
    for _ in 0..400 {
        if app.mode() != Mode::TacticalBattle {
            return false;
        }
        app.advance_tactical(TACTICAL_HANDOVER_SECONDS);
        if app.take_sounds().iter().any(is_swing_cue) {
            return true;
        }
    }
    false
}

/// A blow on a battle map sounds when it lands, off the engine's own queue —
/// not whenever the group model's narration pacing reaches its line, which
/// is how a long fight went silent once the log hit its cap.
#[test]
fn a_battle_map_swing_is_heard_without_the_reveal() {
    let mut app = fighting(9134);
    assert!(auto_until_a_swing(&mut app), "no swing was ever heard");
}

/// The reveal's cues belong to the group model's screens. On a battle map it
/// would sound every blow a second time, late.
#[test]
fn the_reveal_is_silent_on_a_battle_map() {
    let mut app = fighting(9135);
    assert!(auto_until_a_swing(&mut app), "no swing was ever heard");
    assert_eq!(app.mode(), Mode::TacticalBattle, "the fight ended too soon");

    app.advance_reveal(100.0);

    let late = app.take_sounds();
    assert!(
        !late.iter().any(is_swing_cue),
        "the reveal sounded blows already heard: {late:?}"
    );
}

/// Per fight, so the next one starts hands-on however the last one ended.
#[test]
fn auto_attack_is_off_once_the_fight_is_over() {
    let mut app = fighting(9133);
    finish_by_auto(&mut app);

    assert_eq!(
        app.mode(),
        Mode::TacticalResult,
        "the auto fight never resolved"
    );
    assert!(
        !app.run.as_ref().unwrap().tactical_auto,
        "auto-attack outlived the fight"
    );
}

/// A tactical fight ends in a popup over the board it was fought on, never
/// on the group model's battle screen.
#[test]
fn a_finished_tactical_fight_opens_its_results_over_the_board() {
    let mut app = fighting(9134);
    finish_by_auto(&mut app);

    assert_eq!(app.mode(), Mode::TacticalResult);
    let game = app.game().expect("the run is still live");
    assert!(
        game.tactical_result_view().is_some(),
        "the results have no board to be drawn over"
    );
    assert!(
        !game.battle_outcomes().is_empty(),
        "the results popup has nothing to list"
    );
    // Its lines were narrated as the fight resolved, so nothing is held back
    // to swallow the key that dismisses it.
    assert!(
        !app.is_revealing(),
        "the results are paced like a group fight's"
    );
}

/// Any key leaves for the map, and leaving is what prunes the blow-by-blow —
/// the one thing every exit from a results screen owes it.
#[test]
fn any_key_leaves_the_tactical_results_and_drops_the_blows() {
    let mut app = fighting(9135);
    finish_by_auto(&mut app);
    assert_eq!(app.mode(), Mode::TacticalResult);
    assert!(
        log_kinds(&app).contains(&MessageKind::PartyDamage),
        "no swing was logged, so the prune has nothing to prove"
    );

    app.handle_key(GameKey::Char(' '));

    assert_eq!(app.mode(), Mode::Playing);
    let kinds = log_kinds(&app);
    assert!(
        !kinds.contains(&MessageKind::PartyDamage),
        "the blow-by-blow followed the player onto the map"
    );
    assert!(
        kinds.contains(&MessageKind::Outcome),
        "the results were pruned with the narration"
    );
}

fn log_kinds(app: &App) -> Vec<MessageKind> {
    app.game()
        .expect("the run is still live")
        .message_log(MESSAGE_LOG_CAP)
        .iter()
        .map(|line| line.kind)
        .collect()
}

/// A tactical fight with a companion in the party and the player carrying
/// `heat_injection` as its only routine — `fighting_app`'s bump-into-a-lone-
/// wild-program sweep, on top of `app_with_companions_in_the_party` rather
/// than a bare `test_app`, since what this fixture is for needs both.
fn taken_over_ready_app(start_seed: u32) -> App {
    for seed in start_seed..start_seed + 200 {
        let mut app = app_with_companions_in_the_party(seed, 1);
        install_player_routines(&mut app, &["built:inject"]);
        // `fighting_app`'s own toggle, applied last so neither save round
        // trip above undoes it.
        app.profile.tactical_battles = true;
        let mut game = app
            .run
            .take()
            .map(|run| run.game)
            .expect("the fixture has a game");
        game.install_profile(app.profile.clone());
        app.set_game_for_test(Some(game));

        let game = app.game_mut().expect("the fixture has a game");
        let player = game.player_status().position;
        let target = game
            .view_entities(12, 12)
            .into_iter()
            .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
            .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1);
        let Some(target) = target else { continue };
        walk(
            &mut app,
            match (target.pos.0 - player.0, target.pos.1 - player.1) {
                (1, 0) => GameKey::Right,
                (-1, 0) => GameKey::Left,
                (0, 1) => GameKey::Down,
                _ => GameKey::Up,
            },
        );
        if app.mode() == Mode::TacticalBattle {
            let _ = app.take_sounds();
            return app;
        }
    }
    panic!("no seed put a lone wild program next to a companion-carrying player");
}

/// Spec test 10's app-core half: `advance_tactical` already beats with
/// `tactical_ai_beat` whenever `tactical_player_turn()` is false, so a
/// taken-over companion needs no change there — this is the confirmation.
/// The player runs Heat Injection at its own cell, catching the companion
/// standing beside it (`deploy::plan` seats a two-body party one cell
/// apart), and with `tactical_auto` off `advance_tactical` still plays the
/// tampered companion's turn on a bare `dt`.
#[test]
fn a_taken_over_companion_plays_without_a_key() {
    let mut app = taken_over_ready_app(9840);
    wait_for_the_player(&mut app);
    let player = {
        let view = app
            .game_mut()
            .expect("the fixture has a game")
            .tactical_view()
            .expect("the fight is open");
        view.bodies
            .iter()
            .find(|b| b.is_player)
            .expect("the player is seated")
            .entity
    };
    // `wait_for_the_player` stops at any body awaiting a key, and the
    // companion is one too: when it wins initiative, pass its turn so the
    // routine below is the player's own.
    for _ in 0..64 {
        if acting_entity(&mut app) == Some(player) {
            break;
        }
        let game = app.game_mut().expect("the fixture has a game");
        if !game.tactical_ai_turn() {
            game.tactical_end_turn();
        }
    }
    assert_eq!(
        acting_entity(&mut app),
        Some(player),
        "the turn never came round to the player's own body"
    );
    let companion = {
        let view = app
            .game_mut()
            .expect("the fixture has a game")
            .tactical_view()
            .expect("the fight is open");
        view.bodies
            .iter()
            .find(|b| !b.is_player && !b.is_hostile)
            .expect("a companion is seated")
            .entity
    };

    // The player's Inject, aimed at the companion beside them.
    let companion_cell = app
        .game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open")
        .bodies
        .iter()
        .find(|b| b.entity == companion)
        .expect("the companion is seated")
        .cell;
    assert!(
        app.game_mut()
            .expect("the fixture has a game")
            .tactical_use_routine(0, companion_cell),
        "Inject aimed at the companion must land"
    );

    for _ in 0..64 {
        match acting_entity(&mut app) {
            Some(actor) if actor == companion => break,
            Some(_) => {
                if !app
                    .game_mut()
                    .expect("the fixture has a game")
                    .tactical_ai_turn()
                {
                    app.game_mut()
                        .expect("the fixture has a game")
                        .tactical_end_turn();
                }
            }
            None => panic!("the fight ended before the companion's turn came round"),
        }
    }
    assert_eq!(
        acting_entity(&mut app),
        Some(companion),
        "the turn never came round to the companion"
    );
    assert!(
        !app.tactical_player_turn(),
        "a taken-over companion must not await a key"
    );

    app.advance_tactical(10.0);

    assert_ne!(
        acting_entity(&mut app),
        Some(companion),
        "advance_tactical must play the companion's turn on dt alone, with no key pressed for it"
    );
}

/// How many of `item` the player is carrying, for a test asserting a pack
/// count before and after a spend.
fn held(app: &App, item: &feral_processes_engine::items::ItemId) -> u32 {
    app.game()
        .expect("the fixture has a game")
        .player_status()
        .inventory
        .iter()
        .find(|r| &r.copy.item == item)
        .map(|r| r.qty)
        .unwrap_or(0)
}

/// `[U]` then a row spends one action — the turn moves on, `d_hardens_
/// the_acting_body_and_hands_the_turn_on`'s own signal — and one unit of
/// whatever the row named, straight out of the shared pack.
#[test]
fn u_then_a_row_spends_one_action_and_one_cell() {
    let mut app = fighting(9140);
    wait_for_the_player(&mut app);
    let target = app.game().unwrap().battle_usable_items()[0].clone();
    let before = held(&app, &target);
    assert!(before > 0, "fixture: the starting kit should hold one");
    let acting = acting_entity(&mut app);

    app.handle_key(GameKey::Char('U'));
    assert_eq!(app.mode(), Mode::TacticalItem);
    pick_row(&mut app, 0);

    assert_eq!(held(&app, &target), before - 1, "[U] spent the wrong count");
    assert_ne!(
        acting_entity(&mut app),
        acting,
        "[U] left the turn where it was"
    );
}

/// Esc backs out of the picker exactly as the routine list's own Esc does —
/// spending nothing and handing the turn to nobody.
#[test]
fn escaping_the_item_picker_spends_nothing() {
    let mut app = fighting(9141);
    wait_for_the_player(&mut app);
    let target = app.game().unwrap().battle_usable_items()[0].clone();
    let before = held(&app, &target);
    let acting = acting_entity(&mut app);

    app.handle_key(GameKey::Char('U'));
    app.handle_key(GameKey::Esc);

    assert_eq!(
        app.mode(),
        Mode::TacticalBattle,
        "Esc did not return to the board"
    );
    assert_eq!(held(&app, &target), before, "Esc spent a pack item");
    assert_eq!(acting_entity(&mut app), acting, "Esc spent the turn");
}

/// A row the engine goes on to refuse must not strand the player on a
/// picker with nothing left to press but Esc — `a_failed_commit_still_
/// returns_to_the_roster`'s shape one combat model over. Reached by
/// spending the acting body's own action out from under the still-open
/// picker: `fighting` seats no companion, so the only body in `Party` is
/// the player, and handing the turn on lands it on a hostile —
/// `tactical_use_item`'s "neither the player nor in `Party`" refusal —
/// since every row on this list is drawn from `battle_usable_items` and so
/// can never itself be an unheld item.
#[test]
fn a_refused_item_spends_nothing_and_leaves_the_mode_sane() {
    let mut app = fighting(9142);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('U'));
    assert_eq!(app.mode(), Mode::TacticalItem);
    let target = app.game().unwrap().battle_usable_items()[0].clone();
    let before = held(&app, &target);
    assert!(app.game_mut().unwrap().tactical_defend());
    assert!(
        !app.tactical_player_turn(),
        "fixture: defending should have handed the turn to the wild side"
    );

    pick_row(&mut app, 0);

    assert_eq!(
        held(&app, &target),
        before,
        "a refused item spent something"
    );
    assert_eq!(
        app.mode(),
        Mode::TacticalBattle,
        "a refusal must not strand the player on the picker"
    );
    assert!(
        app.status_line.is_some(),
        "the refusal must reach the player"
    );
}

/// A relocation aims twice, and the first cell commits nothing.
///
/// `emulating_tactical_app`'s shape one routine over: the routine has to be
/// installed through a save round trip *before* the walk into battle, since
/// the round trip never persists a fight in progress.
mod teleport {
    use super::*;

    /// Row one of the routine picker, which opens on it.
    const PICK: GameKey = GameKey::Enter;

    fn relocating_app() -> App {
        for seed in 0..200u32 {
            let mut app = test_app(seed);
            app.profile.tactical_battles = true;
            install_player_routines(&mut app, &["built:teleport"]);
            // `Game::load` never calls `install_profile`, so the toggle has
            // to be re-applied after the round trip or the bump below opens
            // the group model — `emulating_tactical_app`'s own note.
            let mut game = app
                .run
                .take()
                .map(|run| run.game)
                .expect("the fixture has a game");
            game.install_profile(app.profile.clone());
            app.set_game_for_test(Some(game));

            let game = app.game_mut().unwrap();
            let player = game.player_status().position;
            let target = game
                .view_entities(12, 12)
                .into_iter()
                .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
                .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1);
            let Some(target) = target else { continue };
            walk(
                &mut app,
                match (target.pos.0 - player.0, target.pos.1 - player.1) {
                    (1, 0) => GameKey::Right,
                    (-1, 0) => GameKey::Left,
                    (0, 1) => GameKey::Down,
                    _ => GameKey::Up,
                },
            );
            if app.mode() == Mode::TacticalBattle {
                let _ = app.take_sounds();
                wait_for_the_player(&mut app);
                return app;
            }
        }
        panic!("no seed under 200 put a lone wild program next to the player");
    }

    /// Picking the routine opens the *subject* cursor, not the ordinary
    /// one-aim routine cursor.
    #[test]
    fn choosing_a_relocation_opens_the_subject_cursor() {
        let mut app = relocating_app();
        app.handle_key(GameKey::Char('s'));
        assert_eq!(app.mode(), Mode::TacticalRoutine);
        app.handle_key(PICK);

        assert_eq!(app.mode(), Mode::TacticalAim);
        assert!(
            matches!(
                app.run.as_ref().unwrap().pending_tactical,
                Some(TacticalIntent::TeleportSubject(_))
            ),
            "a relocation opened the single-aim cursor: {:?}",
            app.run.as_ref().unwrap().pending_tactical
        );
    }

    /// Committing the first cell names the subject and re-opens the cursor
    /// on it — the turn is still the player's and nothing has been charged.
    #[test]
    fn the_first_cell_names_the_subject_and_spends_nothing() {
        let mut app = relocating_app();
        let before = app
            .game()
            .unwrap()
            .tactical_actor()
            .expect("somebody is acting");
        app.handle_key(GameKey::Char('s'));
        app.handle_key(PICK);
        // The cursor opens on the acting body's own cell, which is always a
        // legal subject: relocating yourself is the routine's common case.
        let on = app
            .run
            .as_ref()
            .unwrap()
            .tactical_cursor
            .expect("the cursor is up");
        app.handle_key(GameKey::Enter);

        assert_eq!(app.mode(), Mode::TacticalAim, "the cursor closed");
        assert_eq!(
            app.run.as_ref().unwrap().pending_tactical,
            Some(TacticalIntent::TeleportTo {
                index: 0,
                subject: on
            }),
            "the first cell did not become the subject"
        );
        assert_eq!(
            app.game().unwrap().tactical_actor(),
            Some(before),
            "naming a subject spent the turn"
        );
    }

    /// And the second cell commits it: the player stands somewhere else and
    /// the turn is gone.
    #[test]
    fn the_second_cell_relocates_the_subject_and_ends_the_turn() {
        let mut app = relocating_app();
        let player = app
            .game()
            .unwrap()
            .tactical_actor()
            .expect("somebody is acting");
        app.handle_key(GameKey::Char('s'));
        app.handle_key(PICK);
        let from = app
            .run
            .as_ref()
            .unwrap()
            .tactical_cursor
            .expect("the cursor is up");
        app.handle_key(GameKey::Enter);

        // One step off the subject's own cell, which the outline offers at
        // every reach — the floor is 1.
        let to = app
            .game()
            .unwrap()
            .teleport_destinations(from)
            .into_iter()
            .find(|&cell| cell != from)
            .expect("the outline offered nowhere to go");
        app.run.as_mut().unwrap().tactical_cursor = Some(to);
        app.handle_key(GameKey::Enter);

        assert_eq!(app.mode(), Mode::TacticalBattle, "the cursor stayed up");
        let game = app.game().unwrap();
        assert_ne!(
            game.tactical_actor(),
            Some(player),
            "the relocation ran and the player kept the turn"
        );
        assert_eq!(
            game.tactical_occupant(to),
            Some(player),
            "the player did not move"
        );
    }

    /// Esc at either stage spends nothing — a cancelled aim's shape, which
    /// the chained cursor must not break at the join.
    #[test]
    fn escaping_the_second_cursor_spends_nothing() {
        let mut app = relocating_app();
        let player = app
            .game()
            .unwrap()
            .tactical_actor()
            .expect("somebody is acting");
        app.handle_key(GameKey::Char('s'));
        app.handle_key(PICK);
        let from = app
            .run
            .as_ref()
            .unwrap()
            .tactical_cursor
            .expect("the cursor is up");
        app.handle_key(GameKey::Enter);
        app.handle_key(GameKey::Esc);

        assert_eq!(app.mode(), Mode::TacticalBattle);
        assert_eq!(
            app.run.as_ref().unwrap().pending_tactical,
            None,
            "the intent outlived the cursor"
        );
        let game = app.game().unwrap();
        assert_eq!(
            game.tactical_actor(),
            Some(player),
            "a cancelled relocation spent the turn"
        );
        assert_eq!(
            game.tactical_occupant(from),
            Some(player),
            "a cancelled relocation moved the player"
        );
    }
}

fn prop(
    name: &str,
    hp: Option<u32>,
    volatile: bool,
) -> feral_processes_engine::tactical::view::PropView {
    feral_processes_engine::tactical::view::PropView {
        cell: (0, 0),
        name: name.into(),
        sprite: format!("prop_{}", name.replace(' ', "_")),
        hp,
        max_hp: hp,
        volatile,
        decoration: hp.is_none(),
    }
}

#[test]
fn a_volatile_props_readout_carries_hp_and_the_explosive_tag() {
    let line = crate::prop_readout(&prop("power cell", Some(8), true));
    assert_eq!(line, "power cell 8/8 explosive");
    assert_eq!(
        crate::prop_readout(&prop("cable run", None, false)),
        "cable run"
    );
}

/// An empty cell is not a target: the swing is refused with the status line
/// and the action is not spent.
#[test]
fn a_swing_aimed_at_an_empty_cell_is_refused_and_spends_nothing() {
    let mut app = fighting(9130);
    wait_for_the_player(&mut app);
    let view = app
        .game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open");
    let empty = (0..view.board.side)
        .flat_map(|y| (0..view.board.side).map(move |x| (x, y)))
        .find(|&c| {
            !view.bodies.iter().any(|b| b.cell == c) && !view.props.iter().any(|p| p.cell == c)
        })
        .expect("a board has an empty cell");

    app.handle_key(GameKey::Char('a'));
    app.run.as_mut().unwrap().tactical_cursor = Some(empty);
    app.handle_key(GameKey::Enter);

    assert!(app.status_line.is_some(), "a refused swing says so");
    assert!(
        !app.game_mut().unwrap().tactical_view().unwrap().acted,
        "a swing at nothing spent the action"
    );
}

/// A cell the acting body can reach at least two steps off, so the walk to
/// it has more than one cell in it. Sorted first so the pick is stable.
fn reachable_cell_two_away(app: &mut App) -> (i32, i32) {
    let from = acting_cell(app);
    let mut reachable = app
        .game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open")
        .reachable;
    reachable.sort_by_key(|&(x, y)| (y, x));
    reachable
        .into_iter()
        .find(|&cell| reach::distance(from, cell) >= 2)
        .expect("the acting body can reach a cell two steps off")
}

fn acted(app: &mut App) -> bool {
    app.game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open")
        .acted
}

fn walking(app: &App) -> bool {
    app.game()
        .expect("the fixture has a game")
        .tactical_walking()
}

#[test]
fn walking_to_a_cell_moves_one_step_a_beat_and_spends_no_action() {
    let mut app = fighting(9130);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);
    let to = reachable_cell_two_away(&mut app);
    let path_len = app.game().unwrap().tactical_path_to(to).len();

    app.tactical_walk_to(to);
    assert!(walking(&app), "the click committed no walk");
    assert_eq!(acting_cell(&mut app), from, "the walk was spent at once");

    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    let after_one = acting_cell(&mut app);
    assert_eq!(reach::distance(from, after_one), 1, "one beat is one cell");

    let mut beats = 1;
    while walking(&app) {
        app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
        beats += 1;
        assert!(beats <= path_len + 1, "the walk never arrived");
    }
    assert_eq!(acting_cell(&mut app), to);
    assert!(!acted(&mut app), "arriving spent the action");
    assert!(app.tactical_player_turn(), "arriving handed the turn on");
}

#[test]
fn walking_to_an_unreachable_cell_refuses_aloud() {
    let mut app = fighting(9131);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);

    app.tactical_walk_to((-1, -1));

    assert_eq!(app.status_line.as_deref(), Some("Out of reach."));
    assert_eq!(acting_cell(&mut app), from);
    assert!(!walking(&app));
}

#[test]
fn a_click_on_the_acting_bodys_own_cell_is_silent() {
    let mut app = fighting(9134);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);

    app.tactical_walk_to(from);

    assert_eq!(app.status_line, None);
    assert!(!walking(&app));
}

#[test]
fn a_key_during_the_walk_stops_it_and_is_swallowed() {
    let mut app = fighting(9132);
    wait_for_the_player(&mut app);
    let to = reachable_cell_two_away(&mut app);
    app.tactical_walk_to(to);
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    let stood = acting_cell(&mut app);
    assert!(walking(&app), "the walk ended before the key");

    app.handle_key(GameKey::Char('a'));

    assert_eq!(app.mode(), Mode::TacticalBattle, "the key opened the aim");
    assert!(!walking(&app), "the key did not stop the walk");
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    assert_eq!(acting_cell(&mut app), stood, "a stopped walk kept walking");
}

/// The first hostile on the board and where it stands.
fn hostile_body(app: &mut App) -> (feral_processes_engine::Entity, (i32, i32)) {
    let view = app
        .game_mut()
        .expect("the fixture has a game")
        .tactical_view()
        .expect("the fight is open");
    let body = view
        .bodies
        .iter()
        .find(|b| b.is_hostile)
        .expect("a hostile is seated");
    (body.entity, body.cell)
}

fn marked(app: &App) -> Option<feral_processes_engine::Entity> {
    app.run.as_ref().unwrap().tactical_target.map(|m| m.target)
}

#[test]
fn a_click_on_a_hostile_marks_it_and_a_second_click_swings_or_refuses() {
    let mut app = fighting(9140);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);
    let (hostile, cell) = hostile_body(&mut app);

    click_tile(&mut app, cell, PointerButton::Primary);
    assert_eq!(marked(&app), Some(hostile));
    assert!(!acted(&mut app), "marking spent the action");

    click_tile(&mut app, cell, PointerButton::Primary);
    if reach::distance(from, cell) <= 1 {
        assert!(
            acted(&mut app) || !app.tactical_player_turn(),
            "the second click did not swing"
        );
        assert_eq!(marked(&app), None, "a landed swing kept the mark");
    } else {
        assert_eq!(app.status_line.as_deref(), Some("Not from here."));
        assert_eq!(
            marked(&app),
            Some(hostile),
            "a refused swing dropped the mark"
        );
    }
}

#[test]
fn a_click_elsewhere_clears_the_mark_and_walks() {
    let mut app = fighting(9141);
    wait_for_the_player(&mut app);
    let (hostile, cell) = hostile_body(&mut app);
    click_tile(&mut app, cell, PointerButton::Primary);
    assert_eq!(marked(&app), Some(hostile));
    let to = reachable_cell_two_away(&mut app);

    click_tile(&mut app, to, PointerButton::Primary);

    assert_eq!(marked(&app), None);
    assert!(
        walking(&app),
        "the click that cleared the mark did not walk"
    );
}

#[test]
fn a_secondary_click_clears_the_mark() {
    let mut app = fighting(9142);
    wait_for_the_player(&mut app);
    let (hostile, cell) = hostile_body(&mut app);
    click_tile(&mut app, cell, PointerButton::Primary);
    assert_eq!(marked(&app), Some(hostile));

    click_tile(&mut app, cell, PointerButton::Secondary);

    assert_eq!(marked(&app), None);
    assert!(!acted(&mut app), "a secondary click spent the action");
}

#[test]
fn esc_clears_the_mark() {
    let mut app = fighting(9143);
    wait_for_the_player(&mut app);
    let (hostile, cell) = hostile_body(&mut app);
    click_tile(&mut app, cell, PointerButton::Primary);
    assert_eq!(marked(&app), Some(hostile));

    app.handle_key(GameKey::Esc);

    assert_eq!(marked(&app), None);
    assert_eq!(app.mode(), Mode::TacticalBattle);
}

/// The mark is read against the live board whenever it is used or drawn,
/// so a body that is no longer on it never reaches `tactical_attack`. The
/// fixture's one hostile cannot leave without ending the fight, so the
/// rule is pinned by a mark naming a body the board never held.
#[test]
fn the_mark_is_dropped_when_its_body_is_gone() {
    let mut app = fighting(9144);
    wait_for_the_player(&mut app);
    let (hostile, cell) = hostile_body(&mut app);
    click_tile(&mut app, cell, PointerButton::Primary);
    assert_eq!(marked(&app), Some(hostile));
    let mark = app.run.as_ref().unwrap().tactical_target.unwrap();
    app.run.as_mut().unwrap().tactical_target = Some(TargetMark {
        target: feral_processes_engine::Entity::PLACEHOLDER,
        ..mark
    });

    assert_eq!(app.tactical_target_cell(), None);
    assert_eq!(app.run.as_ref().unwrap().tactical_target, None);
}

#[test]
fn a_mark_does_not_outlive_the_turn() {
    let mut app = fighting(9145);
    wait_for_the_player(&mut app);
    let (hostile, cell) = hostile_body(&mut app);
    click_tile(&mut app, cell, PointerButton::Primary);
    assert_eq!(marked(&app), Some(hostile));

    app.handle_key(GameKey::Char('E'));
    wait_for_the_player(&mut app);

    assert_eq!(app.tactical_target_cell(), None);
    assert_eq!(app.run.as_ref().unwrap().tactical_target, None);
}

#[test]
fn a_click_on_the_wild_sides_turn_does_nothing() {
    let mut app = fighting(9146);
    open_on_a_wild_turn(&mut app);
    let from = acting_cell(&mut app);
    let (_, cell) = hostile_body(&mut app);
    let to = reachable_cell_two_away(&mut app);

    click_tile(&mut app, cell, PointerButton::Primary);
    click_tile(&mut app, to, PointerButton::Primary);

    assert_eq!(acting_cell(&mut app), from);
    assert_eq!(marked(&app), None);
    assert_eq!(app.status_line, None);
    assert!(!walking(&app));
}

#[test]
fn hovering_a_reachable_cell_answers_the_path_and_nothing_else_does() {
    let mut app = fighting(9147);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);
    let to = reachable_cell_two_away(&mut app);

    hover_tile(&mut app, Some(to));
    let path = app.tactical_hover_path();
    assert_eq!(path.last(), Some(&to));
    assert!(path.len() >= 2);

    hover_tile(&mut app, Some(from));
    assert!(app.tactical_hover_path().is_empty());
    hover_tile(&mut app, None);
    assert!(app.tactical_hover_path().is_empty());
    assert_eq!(app.pointer_hover, None);
}

#[test]
fn in_aim_mode_the_cursor_follows_a_cell_change_and_a_click_commits() {
    let mut app = fighting(9148);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);
    let (_, hostile_cell) = hostile_body(&mut app);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::TacticalAim);
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, Some(from));

    let c1 = (0, 0);
    hover_tile(&mut app, Some(c1));
    assert_eq!(
        app.run.as_ref().unwrap().tactical_cursor,
        Some(c1),
        "the cursor did not follow the pointer"
    );

    app.handle_key(GameKey::Right);
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, Some((1, 0)));
    hover_tile(&mut app, Some(c1));
    assert_eq!(
        app.run.as_ref().unwrap().tactical_cursor,
        Some((1, 0)),
        "a parked pointer snapped the cursor back"
    );

    let c2 = (2, 2);
    hover_tile(&mut app, Some(c2));
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, Some(c2));

    click_tile(&mut app, hostile_cell, PointerButton::Primary);
    assert_eq!(app.mode(), Mode::TacticalBattle);
    if reach::distance(from, hostile_cell) <= 1 {
        assert!(
            acted(&mut app) || !app.tactical_player_turn(),
            "the click did not swing"
        );
    } else {
        assert_eq!(app.status_line.as_deref(), Some("Not from here."));
    }
}

#[test]
fn in_aim_mode_a_secondary_click_is_esc() {
    let mut app = fighting(9149);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::TacticalAim);

    click_tile(&mut app, (0, 0), PointerButton::Secondary);

    assert_eq!(app.mode(), Mode::TacticalBattle);
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, None);
    assert!(!acted(&mut app), "a secondary click spent the action");
}

/// Spends auto-attack's beats until a party body is part-way through a
/// walk of the robot's own planning.
fn advance_until_a_party_body_walks(app: &mut App) {
    for _ in 0..256 {
        if walking(app) && app.tactical_player_turn() {
            return;
        }
        app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    }
    panic!("no party body set off on a walk under auto-attack");
}

/// The key that stops the robot stops the body too: the walk auto-attack
/// planned is not finished by the player's own walk beat.
#[test]
fn a_key_during_auto_attack_stops_the_body_where_it_stands() {
    let mut app = fighting(9150);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('A'));
    assert!(app.run.as_ref().unwrap().tactical_auto);
    advance_until_a_party_body_walks(&mut app);
    let stood = acting_cell(&mut app);

    app.handle_key(GameKey::Char('x'));

    assert!(!app.run.as_ref().unwrap().tactical_auto);
    assert!(!walking(&app), "the key left the robot's walk live");
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    assert_eq!(acting_cell(&mut app), stood, "the body kept walking");
}

#[test]
fn a_click_during_auto_attack_stops_the_body_where_it_stands() {
    let mut app = fighting(9151);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('A'));
    advance_until_a_party_body_walks(&mut app);
    let stood = acting_cell(&mut app);

    click_tile(&mut app, stood, PointerButton::Primary);

    assert!(!app.run.as_ref().unwrap().tactical_auto);
    assert!(!walking(&app), "the click left the robot's walk live");
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    assert_eq!(acting_cell(&mut app), stood, "the body kept walking");
}

#[test]
fn a_click_during_the_walk_stops_it_and_is_swallowed() {
    let mut app = fighting(9152);
    wait_for_the_player(&mut app);
    let (hostile, cell) = hostile_body(&mut app);
    click_tile(&mut app, cell, PointerButton::Primary);
    assert_eq!(marked(&app), Some(hostile));
    let to = reachable_cell_two_away(&mut app);
    app.tactical_walk_to(to);
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    let stood = acting_cell(&mut app);
    assert!(walking(&app), "the walk ended before the click");

    click_tile(&mut app, to, PointerButton::Primary);

    assert!(!walking(&app), "the click did not stop the walk");
    assert_eq!(marked(&app), Some(hostile), "the click was not swallowed");
    app.advance_tactical(1.0 / TACTICAL_STEPS_PER_SECOND);
    assert_eq!(acting_cell(&mut app), stood, "a stopped walk kept walking");
}

#[test]
fn in_aim_mode_an_off_board_hover_leaves_the_cursor_where_it_was() {
    let mut app = fighting(9153);
    wait_for_the_player(&mut app);
    let from = acting_cell(&mut app);
    let side = app.game_mut().unwrap().tactical_view().unwrap().board.side;
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.run.as_ref().unwrap().tactical_cursor, Some(from));

    hover_tile(&mut app, Some((-1, 0)));
    assert_eq!(
        app.run.as_ref().unwrap().tactical_cursor,
        Some(from),
        "a cell past the edge moved the cursor"
    );
    hover_tile(&mut app, Some((side, side)));
    assert_eq!(
        app.run.as_ref().unwrap().tactical_cursor,
        Some(from),
        "a cell past the far edge moved the cursor"
    );
}

#[test]
fn in_aim_mode_an_off_board_click_is_ignored() {
    let mut app = fighting(9154);
    wait_for_the_player(&mut app);
    app.handle_key(GameKey::Char('a'));
    assert_eq!(app.mode(), Mode::TacticalAim);

    click_tile(&mut app, (-1, -1), PointerButton::Primary);

    assert_eq!(
        app.mode(),
        Mode::TacticalAim,
        "an off-board click spent the aim"
    );
    assert!(app.run.as_ref().unwrap().pending_tactical.is_some());
    assert_eq!(app.status_line, None);
}

#[test]
fn the_walk_pauses_the_carry_only_while_it_is_the_players_turn() {
    let mut app = fighting(9133);
    open_on_a_wild_turn(&mut app);
    let cell = reachable_cell_two_away(&mut app);
    let from = acting_cell(&mut app);

    app.tactical_walk_to(cell);

    assert_eq!(app.status_line, None);
    assert!(!walking(&app), "a click planned the wild side's walk");
    assert_eq!(acting_cell(&mut app), from);
}
