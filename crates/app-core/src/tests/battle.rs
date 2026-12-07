//! Driving an intrusion from key presses to a resolved round.

use super::support::*;
use crate::app::input::loudest_cue;
use crate::*;
use feral_processes_engine::save;
use feral_processes_engine::{MESSAGE_LOG_CAP, MessageKind};

/// Scans seeds until one puts a wild program next to the player, then
/// bumps it to open a battle. Returns the app sitting in `Mode::Battle`
/// with the entry sounds already drained, so a caller can attribute
/// anything it observes afterwards to the key it pressed.
///
/// Seeds whose bump gathers more than one species are skipped: a pack may
/// now carry `MAX_ENEMY_GROUPS` groups even where each holds a single
/// member, and several tests below are about what the UI does with exactly
/// one group. Multi-group behaviour belongs to the engine's own tests,
/// which can build a pack directly instead of fishing for a seed.
pub(super) fn battling_app() -> App {
    battling_app_with(|_| {})
}

/// Same seed search as `battling_app`, but `setup` runs on the fresh app
/// before anything walks toward battle — the only window some engine calls
/// (like `uninstall_routine`) allow, since they refuse once a battle is
/// active.
///
/// Takes the whole `App` rather than its `Game` so a setup may go through a
/// save round trip (`clear_player_routines`), which replaces the `Game`
/// outright and cannot be done through a `&mut Game`.
fn battling_app_with(setup: impl Fn(&mut App)) -> App {
    for seed in 0..200u32 {
        let mut app = test_app(seed);
        setup(&mut app);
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
        let single_group = app
            .game()
            .and_then(|g| g.battle_view())
            .is_some_and(|v| v.groups.len() == 1);
        if app.mode() == Mode::Battle && single_group {
            let _ = app.take_sounds();
            // The opening narration is scrolling in, and a key pressed
            // during that skips rather than acting. Drain it so a caller's
            // first key is its own test's input, not a skip.
            app.finish_reveal();
            return app;
        }
    }
    panic!(
        "no seed under 200 put a lone wild program next to the player — encounter setup changed"
    );
}

/// `battling_app`, with the player already knowing Emulate and one learned
/// image — todo #100 Task 6's fixture for the group model's own picker.
fn battling_app_with_emulate() -> App {
    battling_app_with(|app| {
        let species = app
            .game()
            .expect("the fixture has a game")
            .species_defs()
            .into_iter()
            .find(|d| !d.is_hybrid())
            .expect("at least one species ships")
            .id;
        install_player_routines(app, &["emulate"]);
        learn_image(app, &species);
    })
}

/// `battling_app_with_emulate`, having learned every shipped species —
/// `App::selected_index` labels rows `1`-`9` before it hands the alphabet
/// to letters (`DIGIT_ROWS`), so a single-row fixture could only ever
/// exercise the digit branch and never prove a letter commits the right
/// row. **Learned before the fight opens**: `Game::save`/`load`, which
/// `learn_image` round-trips through, never persists a battle in
/// progress, so editing the save after `battling_app_with` has already
/// walked into one would silently drop the fight instead of the image.
fn battling_app_with_full_image_library() -> App {
    battling_app_with(|app| {
        let all_species: Vec<String> = app
            .game()
            .expect("the fixture has a game")
            .species_defs()
            .into_iter()
            .map(|d| d.id)
            .collect();
        install_player_routines(app, &["emulate"]);
        for species in &all_species {
            learn_image(app, species);
        }
    })
}

/// Weakens every wild program the world already spawned to `hp`/`max_hp`,
/// leaving `atk` alone — a `[R]` setup that certainly resolves in one round
/// rather than one that merely usually does. Through the save, the only
/// door app-core has onto the engine's `World` (see
/// `place_wild_program_east`); called from inside `battling_app_with`'s
/// `setup`, ahead of its adjacency scan, so whichever hostile that scan
/// finds is already this weak.
fn weaken_every_wild(app: &mut App, hp: i32) {
    let assets_dir = test_assets_dir();
    let path = scratch_path("auto_resolve_weaken", 0);
    app.game_mut().unwrap().save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    for creature in data.creatures.iter_mut().filter(|c| !c.tamed) {
        creature.hp = hp;
        creature.max_hp = hp;
    }
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Some(Game::load(&path, &assets_dir).unwrap()));
    let _ = std::fs::remove_file(&path);
}

/// The stall fixture: both sides made unkillable, `auto_resolve.rs`'s own
/// engine-level setup (`a_fight_nobody_can_end_stalls_at_the_cap_with_the_
/// fight_open`) through the save instead of a direct `Stats` write.
fn make_both_sides_unkillable(app: &mut App) {
    let assets_dir = test_assets_dir();
    let path = scratch_path("auto_resolve_unkillable", 0);
    app.game_mut().unwrap().save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    // Stats are derived on load, so the player's size is raised through the
    // attribute that feeds it: 90 + 6 * (parity - 50) is just over ten
    // million.
    data.player.hp = 10_000_000;
    data.player.attributes.insert(
        feral_processes_engine::attributes::AttributeId::from("parity"),
        1_666_700,
    );
    for creature in data.creatures.iter_mut().filter(|c| !c.tamed) {
        creature.hp = 10_000_000;
        creature.max_hp = 10_000_000;
        creature.atk = 0;
    }
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Some(Game::load(&path, &assets_dir).unwrap()));
    let _ = std::fs::remove_file(&path);
}

/// `[R]` plays a group fight out to its end with no pacing and opens the
/// results at once, with nothing left scrolling in.
///
/// `test_app` is always `DifficultyMode::Forgiving` (see `support::
/// test_app`), so `Mode::GameOver` is not a reachable answer here —
/// asserting it anyway only loosens what this pins down.
#[test]
fn r_resolves_the_fight_and_opens_the_results_with_nothing_unrevealed() {
    let mut app = battling_app_with(|app| weaken_every_wild(app, 1));

    app.handle_key(GameKey::Char('R'));

    assert_eq!(app.mode(), Mode::BattleResult, "{:?}", app.status_line);
    assert!(
        !app.is_revealing(),
        "[R] should have released every line at once"
    );
    assert!(
        !app.game().unwrap().has_active_battle(),
        "a finished fight must not stay open behind the results"
    );
}

/// A fight `[R]` cannot settle within the round cap leaves the roster open
/// and says so, rather than silently doing nothing.
#[test]
fn a_stalled_resolve_stays_on_the_roster_and_says_so() {
    let mut app = battling_app_with(make_both_sides_unkillable);

    app.handle_key(GameKey::Char('R'));

    assert_eq!(app.mode(), Mode::Battle);
    assert_eq!(
        app.status_line,
        Some("Couldn't settle it — finish by hand.".to_string())
    );
}

/// The action set lives in the engine. If app-core or a renderer
/// hardcoded a key, the two frontends would drift the moment an action
/// was added — which is the exact failure this indirection exists to
/// prevent. So the keys under test are read from the engine rather
/// than written here.
///
/// Case handling is deliberately split. The per-slot prompts are
/// lowercase (`[a]ttack`, `[d]efend`), and uppercase `A`/`D` are the
/// party-wide commands — so those two must NOT fold. Every other battle
/// key still folds, since a shifted keypress there is a slip, and
/// swallowing it costs the player a round.
///
/// Asserts only that each key was routed at all — which action it
/// resolves to is the engine's business, and depends on the gear and
/// party the seed happens to hand out.
#[test]
fn battle_action_keys_come_from_the_engine_with_only_the_party_commands_case_sensitive() {
    let probe = battling_app();
    let game = probe.game().unwrap();
    let per_slot: Vec<char> = game
        .battle_action_options(0)
        .iter()
        .map(|o| o.key)
        .collect();
    assert!(
        per_slot.contains(&'a') && per_slot.contains(&'d'),
        "the engine should always offer at least Attack and Defend, got {per_slot:?}"
    );
    let party: Vec<char> = game.battle_party_commands().iter().map(|c| c.key).collect();
    assert_eq!(party, vec!['A', 'D', 'R', 'j']);

    // Every key the engine advertises must route as pressed, and the
    // shifted form of each lowercase one must route too.
    let mut probes: Vec<char> = per_slot.clone();
    probes.extend(per_slot.iter().map(|k| k.to_ascii_uppercase()));
    probes.extend(party.iter().copied());
    probes.push('J');

    for key in probes {
        let mut app = battling_app();
        app.handle_key(GameKey::Char(key));
        // `is_revealing` stands in for "a round resolved" now that a plain
        // swing earns its sound from `advance_reveal` as its own line scrolls
        // in rather than immediately: a resolved round always has fresh,
        // unrevealed narration the instant it exists (the round header if
        // nothing else), even for an action — Defend, say — that queues no
        // sound of its own and neither refuses nor ends the fight.
        let acted = !app.take_sounds().is_empty()
            || app.status_line.is_some()
            || app.mode() != Mode::Battle
            || app.is_revealing();
        assert!(
            acted,
            "[{key}] is advertised by the engine, but the keypress was swallowed"
        );
    }
}

/// `R` is the party command; lowercase `r` binds nothing on the group
/// roster, the counterpart to `tests::tactical::r_is_not_a_second_way_
/// into_the_picker` on the battle map. The probe just above exercises
/// every key the engine actually advertises, and `r` is not one of them —
/// this pins the negative down directly rather than leaving it to that
/// omission alone.
#[test]
fn lowercase_r_is_not_bound_on_the_group_roster() {
    let mut app = battling_app();

    app.handle_key(GameKey::Char('r'));

    assert_eq!(app.mode(), Mode::Battle);
    assert!(app.status_line.is_none());
    assert!(
        !app.is_revealing(),
        "a lowercase r must not have planned or resolved anything"
    );
}

/// The bug this feature exists to fix: a resolved round used to queue its
/// sound the instant it existed, while the log pane was still scrolling the
/// round in line by line. Nothing should play until the reveal has actually
/// released the swing's narration.
#[test]
fn a_resolved_rounds_sound_does_not_play_before_anything_is_revealed() {
    let mut app = battling_app();
    app.commit_battle_action(0, BattleAction::Attack { group: 0 });
    assert!(
        app.take_sounds().is_empty(),
        "the round has just resolved; nothing should have played yet"
    );
    assert!(
        app.is_revealing(),
        "a resolved round always has fresh narration to scroll in"
    );
}

/// The other half: once the reveal *has* released the round, a plain swing
/// has earned one of the three per-band cues — never the old
/// `SoundEvent::Attack`, which this branch deleted along with its wav.
/// `battling_app` doesn't pin down which band the swing lands on, so this
/// checks the shape of the result rather than which of the three.
#[test]
fn a_resolved_swing_earns_one_of_the_three_band_cues_once_revealed() {
    let mut app = battling_app();
    app.commit_battle_action(0, BattleAction::Attack { group: 0 });
    let _ = app.take_sounds();

    app.advance_reveal(1_000.0);
    let sounds = app.take_sounds();
    assert!(
        sounds
            .iter()
            .any(|s| matches!(s, SoundEvent::Hit | SoundEvent::Crit | SoundEvent::Miss)),
        "a resolved swing should have played one of the three swing cues, got {sounds:?}"
    );
}

/// **Keyed to the raw line the reveal is releasing, not to the round as a
/// whole.** `Game::battle_log` is the same raw, per-line order
/// `App::advance_reveal` counts through — so the swing's cue must not play
/// on any earlier tick, only the one that actually reveals its line.
#[test]
fn a_swings_cue_fires_exactly_when_its_own_line_is_revealed() {
    let mut app = battling_app();
    app.commit_battle_action(0, BattleAction::Attack { group: 0 });
    let _ = app.take_sounds();

    let lines = app.game().unwrap().battle_log();
    let swing_index = lines
        .iter()
        .position(|l| l.outcome.is_some())
        .expect("a resolved attack always narrates at least one swing");

    for _ in 0..swing_index {
        app.advance_reveal(1.0 / REVEAL_LINES_PER_SECOND);
        assert!(
            app.take_sounds().is_empty(),
            "no swing cue should fire before its own line is revealed"
        );
    }
    app.advance_reveal(1.0 / REVEAL_LINES_PER_SECOND);
    let sounds = app.take_sounds();
    assert!(
        sounds
            .iter()
            .any(|s| matches!(s, SoundEvent::Hit | SoundEvent::Crit | SoundEvent::Miss)),
        "the swing's own line should have released its cue, got {sounds:?}"
    );
}

/// A key pressed mid-reveal dumps the rest of the narration at once — see
/// `App::handle_key`'s guard on `is_revealing` — and is heard as **one** cue,
/// not as every blow it skipped past. The gesture is the common one: the
/// player presses the action key again the moment a round resolves, well
/// inside the second or two its narration takes to scroll in, so a silent
/// skip meant a fight fought at any speed made no sound at all.
#[test]
fn skipping_a_reveal_plays_one_cue_for_the_blows_it_skipped_past() {
    let mut app = battling_app();
    app.commit_battle_action(0, BattleAction::Attack { group: 0 });
    let _ = app.take_sounds();
    assert!(app.is_revealing(), "the round should still be scrolling in");

    app.handle_key(GameKey::Esc);

    assert!(
        !app.is_revealing(),
        "the keypress should have finished the reveal"
    );
    let sounds = app.take_sounds();
    assert_eq!(
        sounds.len(),
        1,
        "a skip is one cue, never one per blow it dumped, got {sounds:?}"
    );
    assert!(
        matches!(
            sounds[0],
            SoundEvent::Hit | SoundEvent::Crit | SoundEvent::Miss
        ),
        "the skip's cue is one of the three swing bands, got {sounds:?}"
    );
}

/// The band the skip is heard as is the **loudest** one it dumped, so a round
/// that landed a crit sounds like a crit however many plain hits came with
/// it. Tested on the fold rather than through a fight, since no seed can be
/// asked for a round holding one of each band.
#[test]
fn a_skipped_round_is_heard_as_its_loudest_band() {
    let line = |outcome| LogLine {
        kind: MessageKind::Info,
        source: MessageSource::Field,
        text: String::new(),
        outcome,
        impact: None,
    };
    assert_eq!(
        loudest_cue(&[
            line(Some(SwingOutcome::Miss)),
            line(Some(SwingOutcome::Crit)),
            line(Some(SwingOutcome::Hit)),
        ]),
        Some(SoundEvent::Crit)
    );
    assert_eq!(
        loudest_cue(&[
            line(Some(SwingOutcome::Miss)),
            line(Some(SwingOutcome::Hit)),
        ]),
        Some(SoundEvent::Hit)
    );
    // A fumble is a failed swing to the ear, exactly as `swing_sound` has it.
    assert_eq!(
        loudest_cue(&[line(Some(SwingOutcome::Fumble))]),
        Some(SoundEvent::Miss)
    );
    // Narration with no swing in it — an opening line, a loot tally — is
    // skipped past in silence.
    assert_eq!(loudest_cue(&[line(None), line(None)]), None);
}

/// The cue rides the player's **gesture**, not the release: `finish_reveal`
/// is also how `finish_arena_fight` opens the result screen, and a blow
/// landing as a screen transition completes is a sound with nothing on
/// screen to explain it.
#[test]
fn releasing_a_reveal_without_the_skip_gesture_stays_silent() {
    let mut app = battling_app();
    app.commit_battle_action(0, BattleAction::Attack { group: 0 });
    let _ = app.take_sounds();
    assert!(app.is_revealing(), "the round should still be scrolling in");

    app.finish_reveal();

    assert!(
        app.take_sounds().is_empty(),
        "only the skip gesture plays a cue; the bare release must not"
    );
}

/// A pinned jack-out still resolves a round — the party's escape fails and
/// the pack retaliates — so it earns its cue the same way any other round's
/// swings do, from the reveal, rather than from the deleted
/// `SoundEvent::Attack` this case used to double up as.
#[test]
fn a_refused_jack_out_still_earns_a_swing_cue_from_the_reveal() {
    let mut app = battling_app();
    app.handle_key(GameKey::Char('J'));
    if app.mode() != Mode::Battle {
        // The escape succeeded outright — a different, valid outcome this
        // seed can roll — so there is no retaliation round to check.
        return;
    }
    let _ = app.take_sounds();
    app.advance_reveal(1_000.0);
    let sounds = app.take_sounds();
    assert!(
        sounds
            .iter()
            .any(|s| matches!(s, SoundEvent::Hit | SoundEvent::Crit | SoundEvent::Miss)),
        "a refused jack-out's retaliation should still narrate a swing with a cue, got {sounds:?}"
    );
}

/// The complaint that started this work: with one group left there is no
/// focus-fire choice to make, so all-attack must resolve on the single
/// keypress instead of stopping to ask.
#[test]
fn all_attack_with_one_group_resolves_without_opening_the_target_picker() {
    let mut app = battling_app();
    assert_eq!(
        app.game_mut().unwrap().battle_view().unwrap().groups.len(),
        1,
        "a bump battle is a single group — test premise"
    );

    app.handle_key(GameKey::Char('A'));

    assert_ne!(
        app.mode(),
        Mode::BattleTarget,
        "one group means no choice, so all-attack shouldn't open the picker"
    );
    assert!(
        app.run.as_mut().unwrap().pending_battle_action.is_none(),
        "nothing should be left pending once the round resolved"
    );
}

/// `D` is a party-wide command, not the per-slot Defend that `d` runs.
/// Both have to reach the engine.
#[test]
fn all_defend_resolves_the_round() {
    let mut app = battling_app();
    app.handle_key(GameKey::Char('D'));
    assert!(
        matches!(app.mode(), Mode::Battle | Mode::Playing | Mode::GameOver),
        "all-defend plans every slot, so the round should have resolved; got {:?}",
        app.mode()
    );
}

/// Picking an action that needs a target must not resolve the round on
/// the spot — it has to stop and ask which group.
#[test]
fn a_targeted_action_stops_to_ask_which_group() {
    let mut app = battling_app();
    app.handle_key(GameKey::Char('a'));
    assert_eq!(
        app.mode(),
        Mode::BattleTarget,
        "Attack needs a target, so it should open the group picker"
    );

    // Esc backs out without spending the round.
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Battle);
    assert!(app.run.as_mut().unwrap().pending_battle_action.is_none());
}

/// Every action the engine offers must lead somewhere that can actually
/// complete. `[u]se item` originally routed to the map's inventory
/// screen, whose flow calls `Game::use_item` — which refuses outright
/// during an intrusion. The action appeared in the menu, swallowed the
/// player's pick, and did nothing.
#[test]
fn every_offered_action_reaches_a_state_that_can_complete_it() {
    let probe = battling_app();
    let options = probe.game().unwrap().battle_action_options(0);
    assert!(
        options.iter().any(|o| o.kind == ActionKind::UseItem),
        "the starting kit holds consumables, so Use Item should be offered"
    );

    for option in options {
        if option.unavailable.is_some() {
            continue;
        }
        let mut app = battling_app();
        app.handle_key(GameKey::Char(option.key));
        assert_ne!(
            app.mode(),
            Mode::Inventory,
            "[{}] dead-ends in the map inventory, which refuses to act mid-battle",
            option.key
        );
        // Either it resolved the round outright, or it opened a picker
        // that belongs to the battle flow.
        assert!(
            matches!(
                app.mode(),
                Mode::Battle
                    | Mode::BattleTarget
                    | Mode::BattleItem
                    | Mode::BattleSpecial
                    | Mode::BattleAlly
                    | Mode::Playing
                    | Mode::GameOver
            ),
            "[{}] left the app in {:?}, which isn't part of the battle flow",
            option.key,
            app.mode()
        );
    }
}

/// A Special needs both an ability and a group, and `action_from` is the
/// one place that pairing is enforced. Tested directly because the flow
/// that produces it needs a companion in the party, which every battle
/// reachable from `battling_app` lacks — the player is slot 0 and is
/// never offered Special.
#[test]
fn a_special_is_only_built_once_both_the_ability_and_a_target_are_known() {
    assert_eq!(
        action_from(
            ActionKind::Special,
            Collected {
                group: Some(2),
                ability: Some(1),
                ..Collected::default()
            }
        ),
        Some(BattleAction::Special {
            ability: 1,
            target: SpecialTarget::EnemyGroup { group: 2 },
            image: None,
        })
    );
    assert_eq!(
        action_from(
            ActionKind::Special,
            Collected {
                ally: Some(3),
                ability: Some(0),
                ..Collected::default()
            }
        ),
        Some(BattleAction::Special {
            ability: 0,
            target: SpecialTarget::Ally { slot: 3 },
            image: None,
        }),
        "a buff aimed at a party member targets that slot, with no group involved"
    );
    assert_eq!(
        action_from(
            ActionKind::Special,
            Collected {
                group: Some(2),
                ..Collected::default()
            }
        ),
        None,
        "a target without an ability must not fall back to some default special"
    );
    assert_eq!(
        action_from(
            ActionKind::Special,
            Collected {
                ability: Some(1),
                ..Collected::default()
            }
        ),
        None,
        "an ability with nobody to land on isn't an action yet"
    );
}

/// The engine already greys a routine it would refuse — no taming
/// catalyst, still recharging, roster full — and both the action menu
/// (`handle_battle_key`) and the field routine list refuse the press with
/// that reason. The ability picker didn't: it took the press and opened
/// the group picker, so the player aimed a routine that could only be
/// thrown away once committed.
#[test]
fn an_unavailable_routine_is_refused_instead_of_opening_the_target_picker() {
    let mut app = battling_app_with(|app| {
        let game = app.game_mut().unwrap();
        // Decompile's catalyst. Gone, the row reads "no taming catalyst",
        // which is the cheapest of the three reasons to set up.
        let _ = game.erase_item(
            &gear(
                &ItemId::from(feral_processes_engine::items::ids::ICE_BREAKER),
                0,
            ),
            99,
        );
    });
    let options = app.game().unwrap().battle_special_options(0);
    let idx = options
        .iter()
        .position(|o| o.unavailable.is_some())
        .expect("with no Breach Kits the player's Decompile row should be greyed");

    app.set_mode_for_test(Mode::BattleSpecial);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.run.as_mut().unwrap().pending_special_ability = None;
    app.menu_selected = idx;
    app.handle_key(GameKey::Enter);

    assert_eq!(
        app.mode(),
        Mode::BattleSpecial,
        "an unavailable routine should leave the player on the picker it was refused from"
    );
    assert_eq!(
        app.run.as_mut().unwrap().pending_special_ability,
        None,
        "nothing was chosen, so nothing should be pending"
    );
    assert!(
        app.status_line.is_some_and(|s| s.contains("catalyst")),
        "the refusal should say why, the way the action menu's does"
    );
}

/// Backing out of the target picker for a Special returns to the ability
/// picker rather than discarding both choices — one Esc, one step.
#[test]
fn esc_from_the_target_picker_steps_back_to_the_ability_picker() {
    let mut app = battling_app();
    app.set_mode_for_test(Mode::BattleTarget);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.run.as_mut().unwrap().pending_special_ability = Some(1);

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::BattleSpecial);
    assert_eq!(
        app.run.as_mut().unwrap().pending_special_ability,
        None,
        "the ability is re-picked on the way back, not kept"
    );
    assert_eq!(
        app.run.as_mut().unwrap().pending_battle_action,
        Some(ActionKind::Special),
        "the action itself is still pending — only its ability was undone"
    );

    // A second Esc leaves the Special flow entirely.
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Battle);
    assert_eq!(app.run.as_mut().unwrap().pending_battle_action, None);
}

/// The ally picker is the other second step, and backs out the same way.
#[test]
fn esc_from_the_ally_picker_steps_back_to_the_ability_picker() {
    let mut app = battling_app();
    app.set_mode_for_test(Mode::BattleAlly);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.run.as_mut().unwrap().pending_special_ability = Some(0);

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::BattleSpecial);
    assert_eq!(app.run.as_mut().unwrap().pending_special_ability, None);
    assert_eq!(
        app.run.as_mut().unwrap().pending_battle_action,
        Some(ActionKind::Special),
        "only the ability was undone, not the whole action"
    );
}

/// Choosing Emulate from the ability picker opens its own image picker
/// rather than the ally list — `SpecialTargeting::Image`, todo #100 Task 6.
#[test]
fn choosing_emulate_opens_the_image_picker() {
    let mut app = battling_app_with_emulate();
    let options = app.game().unwrap().battle_special_options(0);
    let idx = options
        .iter()
        .position(|o| o.name == "Emulate")
        .expect("the fixture installed Emulate");

    app.set_mode_for_test(Mode::BattleSpecial);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.menu_selected = idx;
    app.handle_key(GameKey::Enter);

    assert_eq!(app.mode(), Mode::BattleEmulate);
    assert_eq!(app.run.as_mut().unwrap().pending_special_ability, Some(idx));
}

/// The image picker's rows are `Game::emulation_options()`, and a lowercase
/// letter both selects a row and commits it — no separate confirm step,
/// `Mode::BattleAlly`'s own shape.
///
/// **Learns every shipped species**, not just one: `App::selected_index`
/// labels rows `1`-`9` before it hands the alphabet to letters
/// (`DIGIT_ROWS`), so a single-row fixture could only ever exercise the
/// digit branch and never prove the letter one commits the right row.
#[test]
fn a_lowercase_letter_invokes_the_image_it_names() {
    let mut app = battling_app_with_full_image_library();
    let options = app.game().unwrap().battle_special_options(0);
    let ability_idx = options
        .iter()
        .position(|o| o.name == "Emulate")
        .expect("the fixture installed Emulate");
    app.set_mode_for_test(Mode::BattleEmulate);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.run.as_mut().unwrap().pending_special_ability = Some(ability_idx);
    let row = 9; // `Char('a')`, the first row past the nine digit rows.
    let chosen = app.game().unwrap().emulation_options()[row].species.clone();

    app.handle_key(GameKey::Char('a'));

    assert_eq!(
        app.mode(),
        Mode::Battle,
        "committing an action returns to the roster, same as any other Special"
    );
    assert_eq!(app.run.as_mut().unwrap().pending_special_ability, None);
    // Only reachable while `components::Emulation` is present — the row
    // both proves the invocation landed and doubles as
    // `revert_is_only_offered_while_emulating`'s positive half.
    assert!(
        app.game()
            .unwrap()
            .battle_action_options(0)
            .iter()
            .any(|o| o.kind == ActionKind::Revert),
        "Revert must be offered once the image is invoked"
    );
    let name = app.game().unwrap().species_name(&chosen).to_string();
    assert!(
        app.game()
            .unwrap()
            .message_history(20)
            .iter()
            .any(|line| line.text.contains(&name)),
        "the row the letter named ({name}) must be the image the engine \
         logged invoking"
    );
}

/// The classic battle screen keeps its row labels, so every picker on it
/// still takes a digit or letter for a row. This pins that across the removal
/// of the same keys from `selected_index`, and is the mutation check for
/// `App::battle_row`.
#[test]
fn battle_pickers_take_digits_and_letters() {
    // Special: the digit names the same row the picker labels.
    let mut app = battling_app();
    let options = app.game().unwrap().battle_special_options(0);
    let idx = options
        .iter()
        .position(|o| o.unavailable.is_none() && o.index != 0)
        .or_else(|| options.iter().position(|o| o.unavailable.is_none()))
        .expect("an installed routine is on offer");
    app.set_mode_for_test(Mode::BattleSpecial);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.handle_key(GameKey::Char(menu_shortcut(idx)));
    assert_eq!(
        app.run.as_mut().unwrap().pending_special_ability,
        Some(options[idx].index),
        "the special picker takes its row's digit"
    );

    // Ally: a digit commits and leaves the picker.
    let mut app = battling_app();
    app.set_mode_for_test(Mode::BattleAlly);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.run.as_mut().unwrap().pending_special_ability = Some(0);
    app.handle_key(GameKey::Char('1'));
    assert_ne!(
        app.mode(),
        Mode::BattleAlly,
        "the ally picker takes a digit"
    );

    // Item: `2` picks row 1 when the kit has one, else `1` picks row 0.
    let mut app = battling_app();
    let items = app.game().unwrap().battle_usable_items();
    let row = usize::from(items.len() > 1);
    let target = items[row].clone();
    let held = |app: &App| -> u32 {
        app.game()
            .unwrap()
            .player_status()
            .inventory
            .iter()
            .find(|r| r.copy.item == target)
            .map(|r| r.qty)
            .unwrap_or(0)
    };
    let before = held(&app);
    app.handle_key(GameKey::Char('u'));
    assert_eq!(app.mode(), Mode::BattleItem);
    app.handle_key(GameKey::Char(menu_shortcut(row)));
    assert_eq!(held(&app), before - 1, "the item picker takes a digit");

    // Target: group letters and digits both name a group.
    for key in ['a', '1'] {
        let mut app = battling_app();
        app.handle_key(GameKey::Char('a'));
        assert_eq!(app.mode(), Mode::BattleTarget);
        app.handle_key(GameKey::Char(key));
        assert_ne!(app.mode(), Mode::BattleTarget, "[{key}] picks group 0");
    }

    // Emulate: a digit and a letter row, with enough images for both.
    for (key, row) in [('2', 1), ('a', 9)] {
        let mut app = battling_app_with_full_image_library();
        let options = app.game().unwrap().battle_special_options(0);
        let ability = options
            .iter()
            .position(|o| o.name == "Emulate")
            .expect("the fixture installed Emulate");
        app.set_mode_for_test(Mode::BattleEmulate);
        app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
        app.run.as_mut().unwrap().pending_special_ability = Some(ability);
        let chosen = app.game().unwrap().emulation_options()[row].species.clone();
        app.handle_key(GameKey::Char(key));
        let name = app.game().unwrap().species_name(&chosen).to_string();
        assert!(
            app.game()
                .unwrap()
                .message_history(20)
                .iter()
                .any(|line| line.text.contains(&name)),
            "[{key}] must invoke the image on row {row} ({name})"
        );
    }
}

/// Esc from the image picker returns to the ability picker, spending
/// nothing — `esc_from_the_ally_picker_steps_back_to_the_ability_picker`'s
/// own shape.
#[test]
fn esc_from_the_image_picker_steps_back_to_the_ability_picker_spending_nothing() {
    let mut app = battling_app_with_emulate();
    let options = app.game().unwrap().battle_special_options(0);
    let idx = options
        .iter()
        .position(|o| o.name == "Emulate")
        .expect("the fixture installed Emulate");
    app.set_mode_for_test(Mode::BattleEmulate);
    app.run.as_mut().unwrap().pending_battle_action = Some(ActionKind::Special);
    app.run.as_mut().unwrap().pending_special_ability = Some(idx);

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::BattleSpecial);
    assert_eq!(app.run.as_mut().unwrap().pending_special_ability, None);
    assert_eq!(
        app.run.as_mut().unwrap().pending_battle_action,
        Some(ActionKind::Special),
        "only the ability was undone, not the whole action"
    );
    assert!(
        !app.game()
            .unwrap()
            .battle_action_options(0)
            .iter()
            .any(|o| o.kind == ActionKind::Revert),
        "cancelling the picker must not have invoked anything"
    );
}

/// Revert is hidden while nothing is emulating — the row's own negative
/// half, `a_lowercase_letter_invokes_the_image_it_names`'s positive one.
#[test]
fn revert_is_only_offered_while_emulating() {
    let app = battling_app();
    assert!(
        !app.game()
            .unwrap()
            .battle_action_options(0)
            .iter()
            .any(|o| o.kind == ActionKind::Revert),
        "a party member not emulating has nothing to revert"
    );
}

/// Every picker layered over the battle roster has to count as being in
/// a battle, or the renderer discards battle-only state the moment one
/// opens. Pinned as a test as well as an exhaustive match, so the intent
/// survives someone "simplifying" the match into a wildcard.
#[test]
fn every_battle_screen_counts_as_being_in_a_battle() {
    for mode in [
        Mode::Battle,
        Mode::BattleTarget,
        Mode::BattleItem,
        Mode::BattleSpecial,
        Mode::BattleAlly,
        Mode::BattleEmulate,
    ] {
        assert!(mode.is_battle(), "{mode:?} is drawn over the battle roster");
    }
    for mode in [Mode::Playing, Mode::Inventory, Mode::Trade, Mode::GameOver] {
        assert!(!mode.is_battle(), "{mode:?} is not part of an intrusion");
    }
}

/// A picker that fails to commit must still close. Every picker clears
/// its pending action *before* calling `commit_battle_action`, so a
/// popup left up after a rejected action is inert — its rows all bail
/// on the now-missing pending state, leaving Esc as the only way out.
///
/// Called directly rather than driven through `handle_key`: the engine
/// never ends a battle on its own, so the only way to reach the error
/// branch from a keypress would be a rejection the pickers cannot
/// currently produce. The branch is the contract being pinned here.
#[test]
fn a_failed_commit_still_returns_to_the_roster() {
    let mut app = battling_app();
    app.set_mode_for_test(Mode::BattleAlly);
    // The state each picker leaves behind before it commits.
    app.run.as_mut().unwrap().pending_battle_action = None;
    app.run.as_mut().unwrap().pending_special_ability = None;
    app.game_mut().unwrap().battle_flee();

    app.commit_battle_action(0, BattleAction::Defend);

    assert_eq!(
        app.mode(),
        Mode::Battle,
        "the ally picker must not be left on screen after a failed commit"
    );
    assert!(
        app.status_line.is_some(),
        "and the player has to be told why"
    );
}

/// Following the item picker through to a pick must actually spend the
/// item and resolve the round, not just look like it did.
#[test]
fn using_an_item_in_battle_spends_it_and_costs_the_round() {
    let mut app = battling_app();
    // The first row of the picker is what pressing `1` selects.
    let target = app.game().unwrap().battle_usable_items()[0].clone();
    let held = |app: &App| -> u32 {
        app.game()
            .unwrap()
            .player_status()
            .inventory
            .iter()
            .find(|r| r.copy.item == target)
            .map(|r| r.qty)
            .unwrap_or(0)
    };
    let before = held(&app);
    assert!(before > 0, "the starting kit should hold a consumable");

    app.handle_key(GameKey::Char('u'));
    assert_eq!(app.mode(), Mode::BattleItem);
    app.handle_key(GameKey::Char('1'));

    assert!(
        app.run.as_mut().unwrap().pending_battle_action.is_none(),
        "the pending action should have been consumed, not left dangling"
    );
    assert_eq!(
        held(&app),
        before - 1,
        "exactly one {target:?} should have been spent"
    );
    assert!(
        matches!(app.mode(), Mode::Battle | Mode::Playing | Mode::GameOver),
        "the only slot was planned, so the round should have resolved straight \
         back into planning; got {:?}",
        app.mode()
    );
}

/// `T` in the item picker throws the highlighted row instead of falling
/// through to the row shortcuts, and commits no `UseItem` for the slot.
/// Named by nothing on screen — see `crates/engine/EASTER_EGGS.md`.
#[test]
fn shift_t_in_the_item_picker_throws_rather_than_picking_a_row() {
    let mut app = battling_app();
    let target = app.game().unwrap().battle_usable_items()[0].clone();
    let held = |app: &App| -> u32 {
        app.game()
            .unwrap()
            .player_status()
            .inventory
            .iter()
            .find(|r| r.copy.item == target)
            .map(|r| r.qty)
            .unwrap_or(0)
    };
    let before = held(&app);
    let slot = app.game().unwrap().battle_active_slot();
    let round = app.game().unwrap().battle_view().unwrap().round;

    app.handle_key(GameKey::Char('u'));
    assert_eq!(app.mode(), Mode::BattleItem);
    app.handle_key(GameKey::Char('T'));

    assert_eq!(held(&app), before - 1, "the highlighted row was not thrown");
    let game = app.game().unwrap();
    assert_eq!(
        game.battle_active_slot(),
        slot,
        "throwing committed the slot's action"
    );
    assert_eq!(
        game.battle_view().unwrap().round,
        round,
        "throwing resolved the round"
    );
    assert_eq!(
        app.mode(),
        Mode::Battle,
        "the picker should close back onto the roster, as Esc does"
    );
    assert!(
        app.run.as_mut().unwrap().pending_battle_action.is_none(),
        "a pending UseItem left dangling would strand the next picker"
    );
}

/// A solo player is a one-slot party, so choosing an untargeted action
/// completes the round immediately and drops straight back into planning.
/// No narration page in between: the battle screen's log pane already
/// shows what happened.
#[test]
fn completing_every_slot_resolves_the_round_without_a_narration_page() {
    let mut app = battling_app();
    let slots = app.game().unwrap().battle_view().unwrap().party.len();
    assert_eq!(slots, 1, "the test seed's player starts with no companions");

    app.handle_key(GameKey::Char('d'));

    assert!(
        matches!(app.mode(), Mode::Battle | Mode::Playing | Mode::GameOver),
        "the only slot was planned, so the round should have resolved straight \
         back into planning; got {:?}",
        app.mode()
    );
}

/// The player's Special row is hidden entirely once nothing is installed —
/// a fresh game pre-installs decompile, so this empties the kit first. If
/// the row silently reappeared, pressing `s` would plan a Special against an
/// empty ability list and silently cost the player their round.
///
/// Emptied through the save (`clear_player_routines`) rather than by popping
/// decompile out: it is welded into its slot, so an empty player kit is now
/// only reachable as the state an older save can carry.
#[test]
fn pressing_special_with_nothing_installed_does_nothing() {
    let mut app = battling_app_with(clear_player_routines);
    assert!(
        app.game()
            .unwrap()
            .battle_action_options(0)
            .into_iter()
            .all(|o| o.kind != ActionKind::Special),
        "an empty kit should hide the row"
    );

    app.handle_key(GameKey::Char('s'));

    assert_eq!(app.mode(), Mode::Battle, "no picker should have opened");
    assert!(app.run.as_mut().unwrap().pending_battle_action.is_none());
}

/// The reveal must be driven by an injected delta, never a wall clock —
/// otherwise this test would need a sleep, which the suite forbids.
#[test]
fn lines_are_released_in_proportion_to_the_elapsed_time() {
    let mut app = battling_app();
    app.restart_reveal();

    app.advance_reveal(0.0);
    assert_eq!(
        app.revealed_battle_log().len(),
        0,
        "a zero delta released a line"
    );

    app.advance_reveal(1.0 / REVEAL_LINES_PER_SECOND);
    assert_eq!(
        app.revealed_battle_log().len(),
        1,
        "one line's worth of time released something other than one line"
    );
}

/// A frame covering less than a whole line must not lose the fraction: two
/// half-line frames make a line. Truncating instead would stall the reveal
/// completely on a fast enough frame rate.
#[test]
fn the_fractional_carry_does_not_lose_a_line() {
    let mut app = battling_app();
    app.restart_reveal();

    let half = 0.5 / REVEAL_LINES_PER_SECOND;
    app.advance_reveal(half);
    assert_eq!(app.revealed_battle_log().len(), 0);
    app.advance_reveal(half);
    assert_eq!(
        app.revealed_battle_log().len(),
        1,
        "the sub-line carry was dropped between frames"
    );
}

#[test]
fn the_reveal_stops_at_the_last_line_and_reports_done() {
    let mut app = battling_app();
    app.restart_reveal();
    let total = app.game().unwrap().battle_log().len();
    assert!(total > 0, "the fixture produced no narration to reveal");

    app.advance_reveal(1_000.0);

    assert_eq!(app.revealed_battle_log().len(), total);
    assert!(
        !app.is_revealing(),
        "still reporting a reveal in progress with every line out"
    );
    assert_eq!(app.hidden_log_lines(), 0);
}

/// The pane shows this battle's lines and nothing older, so what the reveal
/// paces is scoped to the fight the player is actually in.
#[test]
fn the_revealed_log_never_runs_past_this_battle() {
    let mut app = battling_app();
    app.restart_reveal();
    app.advance_reveal(1_000.0);

    let revealed = app.revealed_battle_log();
    let battle = app.game().unwrap().battle_log();
    assert_eq!(
        revealed.len(),
        battle.len(),
        "the pane and the engine disagree on what this battle logged"
    );
}

#[test]
fn a_key_pressed_mid_reveal_skips_instead_of_acting() {
    let mut app = battling_app();
    app.restart_reveal();
    app.advance_reveal(0.0);
    let mode_before = app.mode();
    assert!(app.is_revealing(), "the fixture left nothing to reveal");

    app.handle_key(GameKey::Esc);

    assert!(!app.is_revealing(), "the key did not finish the reveal");
    assert_eq!(
        app.mode(),
        mode_before,
        "the skip key was acted on as well as skipping"
    );
}

/// The reported bug: on the map, a key sometimes did nothing at all.
///
/// `MessageLog::round_start` is never closed once the run's first battle has
/// opened it, so `since_round` — and with it `is_revealing` — goes on growing
/// with ordinary map and base news for the rest of the run. `handle_key`'s
/// skip is unconditional, so every one of those lines bought the player a
/// swallowed keypress on a screen with no narration to skip.
#[test]
fn a_key_pressed_while_map_news_scrolls_in_still_acts() {
    let mut app = escaped_app();
    app.advance_reveal(1_000.0);
    assert!(!app.is_revealing(), "the fixture did not settle");

    // Any map action that logs will do. Draining a Power Cell is the one
    // that neither ticks the world nor depends on where the player is
    // standing — and, unlike a rest, cannot open a battle: a charged field
    // rest rolls `REST_AMBUSH_CHANCE`, so `r` stopped being a one-line
    // action the moment that shipped.
    app.handle_key(GameKey::Char('e'));
    assert_eq!(app.mode(), Mode::Playing, "the fixture left the map");
    app.advance_reveal(0.0);

    app.handle_key(GameKey::Char('x'));

    assert!(
        matches!(app.direction(), Some(DirectionScreen::Inspect)),
        "the key was eaten by the map log's reveal"
    );
}

/// The other half of the same leak: the map's pane chopped that unrevealed
/// tail off, so news from a running base arrived at four lines a second
/// however much of it there was.
#[test]
fn map_news_reaches_the_pane_without_waiting_for_a_reveal() {
    let mut app = escaped_app();
    app.advance_reveal(1_000.0);
    let before = app.visible_log(40).len();

    // `e` rather than `r` for the reason given in
    // `a_key_pressed_while_map_news_scrolls_in_still_acts`: a field rest can
    // now be interrupted, and an interrupted one opens a battle.
    app.handle_key(GameKey::Char('e'));
    app.advance_reveal(0.0);

    assert_eq!(app.hidden_log_lines(), 0, "the map pane held a line back");
    assert!(
        app.visible_log(40).len() > before,
        "the line never reached the pane"
    );
}

/// A game back on the map with a finished battle behind it, which is what
/// leaves `round_start` open.
fn escaped_app() -> App {
    let mut app = battling_app();
    app.advance_reveal(1_000.0);
    for _ in 0..200 {
        if app.mode() == Mode::Playing {
            return app;
        }
        app.handle_key(GameKey::Char('j'));
        app.advance_reveal(1_000.0);
    }
    panic!("could not get back to the map");
}

#[test]
fn a_key_pressed_after_the_reveal_acts_normally() {
    let mut app = battling_app();
    app.advance_reveal(1_000.0);
    assert!(!app.is_revealing());

    app.handle_key(GameKey::Char('j'));

    assert!(
        !app.take_sounds().is_empty() || app.mode() != Mode::Battle,
        "jacking out did nothing once the reveal was done"
    );
}

/// A won battle has had its log pruned to results by the engine. Those
/// results are what the map's log pane shows, and they scroll in there at
/// the same pace rather than appearing whole.
#[test]
fn ending_a_battle_restarts_the_reveal_for_the_results() {
    let mut app = battling_app();
    app.advance_reveal(1_000.0);
    assert!(!app.is_revealing());

    // Jack out — the one battle ending reachable from a single key press
    // regardless of how the fight is going.
    app.handle_key(GameKey::Char('j'));
    if app.game().is_some_and(|g| g.has_active_battle()) {
        // The jack-out roll can fail; the battle is still on, so there is
        // no ended-battle handoff to assert about.
        return;
    }

    assert_eq!(
        app.revealed_battle_log().len(),
        0,
        "the results were shown whole instead of scrolling in"
    );
}

/// The roster the screen draws steps with the narration rather than
/// snapping to the end of the round — `App::battle_view` is the seam that
/// hands the engine the revealed-line count, and a renderer reading
/// `Game::battle_view` directly would bypass it.
///
/// Defending is what makes the fixture work: the player deals no damage,
/// so however many rounds this takes the fight stays live, and the only
/// thing that can move a bar is the enemy's own swing.
#[test]
fn the_roster_the_screen_draws_steps_with_the_reveal() {
    let mut app = battling_app();

    for _ in 0..40 {
        let before = app.battle_view().expect("still in the fight").party[0].hp;
        app.handle_key(GameKey::Char('d'));
        let Some(live) = app.game().and_then(|g| g.battle_view()) else {
            break;
        };
        if live.party[0].hp >= before {
            // The swing missed, was absorbed, or the player levelled and
            // healed — nothing to observe this round.
            app.finish_reveal();
            continue;
        }
        assert_eq!(
            app.battle_view().expect("still in the fight").party[0].hp,
            before,
            "the bar dropped before the line describing the hit was on screen"
        );
        app.finish_reveal();
        assert_eq!(
            app.battle_view().expect("still in the fight").party[0].hp,
            live.party[0].hp,
            "the bar never caught up to the engine once the reveal finished"
        );
        return;
    }
    panic!("forty defended rounds landed no enemy damage — encounter setup changed");
}

/// Attacks until the fight ends, and returns the app sitting on whatever
/// screen that produced. Attacking rather than jacking out because the roll
/// to jack out can fail, and a fight the player is winning is the ending
/// the results page is most about.
fn app_with_a_finished_fight() -> App {
    let mut app = battling_app();
    for _ in 0..60 {
        if !app.game().is_some_and(|g| g.has_active_battle()) {
            return app;
        }
        app.handle_key(GameKey::Char('a'));
        app.finish_reveal();
    }
    panic!("sixty rounds did not finish a single-program fight — combat setup changed");
}

#[test]
fn a_finished_fight_holds_the_battle_screen_rather_than_dropping_to_the_map() {
    let app = app_with_a_finished_fight();

    assert_eq!(
        app.mode(),
        Mode::BattleResult,
        "the fight ended straight onto the map instead of stopping to report"
    );
}

/// The whole point: the loot and XP the engine pruned the log down to
/// arrive in the battle screen's own pane, not sliding past on the map.
#[test]
fn the_results_arrive_while_the_battle_screen_is_still_up() {
    let mut app = app_with_a_finished_fight();
    app.finish_reveal();

    let lines = app.revealed_battle_log();
    assert!(
        !lines.is_empty(),
        "a won fight reported nothing — the prune left no results to show"
    );
}

#[test]
fn a_key_leaves_the_finished_battle_screen_for_the_map() {
    let mut app = app_with_a_finished_fight();
    app.finish_reveal();
    assert_eq!(app.mode(), Mode::BattleResult);

    app.handle_key(GameKey::Char(' '));

    assert_eq!(app.mode(), Mode::Playing, "the page did not dismiss");
}

/// The final round's blow-by-blow is what the results screen opens with —
/// the fight used to jump from the kill straight to the salvage, because the
/// prune ran inside the round that ended it.
#[test]
fn the_results_screen_opens_with_the_final_rounds_blows() {
    let mut app = app_with_a_finished_fight();
    app.finish_reveal();

    let kinds: Vec<MessageKind> = app.revealed_battle_log().iter().map(|r| r.kind).collect();
    assert!(
        kinds.contains(&MessageKind::PartyDamage),
        "no swing survived onto the results screen: {:#?}",
        app.revealed_battle_log()
            .iter()
            .map(|r| (r.text.clone(), r.kind))
            .collect::<Vec<_>>()
    );
}

/// ...and leaving the screen is what takes it back off, so the map's pane
/// still gets the results alone.
#[test]
fn leaving_the_results_screen_drops_the_blows_but_keeps_the_results() {
    let mut app = app_with_a_finished_fight();
    app.finish_reveal();

    app.handle_key(GameKey::Char(' '));
    assert_eq!(app.mode(), Mode::Playing);

    let log = app
        .game()
        .expect("the run is still live")
        .message_log(MESSAGE_LOG_CAP);
    assert!(
        !log.iter().any(|l| l.kind == MessageKind::PartyDamage),
        "the blow-by-blow followed the player onto the map: {:#?}",
        log.iter()
            .map(|l| (l.text.clone(), l.kind))
            .collect::<Vec<_>>()
    );
    assert!(
        log.iter().any(|l| l.kind == MessageKind::Outcome),
        "the results were pruned away with the narration: {:#?}",
        log.iter()
            .map(|l| (l.text.clone(), l.kind))
            .collect::<Vec<_>>()
    );
}

/// The first key is spent skipping, so loot cannot be dismissed unread.
#[test]
fn a_key_pressed_while_the_results_scroll_skips_rather_than_leaving() {
    let mut app = app_with_a_finished_fight();
    app.restart_reveal();
    app.advance_reveal(0.0);
    assert!(app.is_revealing(), "the fixture left nothing to scroll");

    app.handle_key(GameKey::Char(' '));

    assert_eq!(
        app.mode(),
        Mode::BattleResult,
        "the page dismissed on the key that should have released the narration"
    );
    assert!(!app.is_revealing(), "the key did not finish the reveal");

    app.handle_key(GameKey::Char(' '));
    assert_eq!(app.mode(), Mode::Playing, "the second key did not dismiss");
}

/// The battle screen stays up on a finished fight, so `App::battle_view`
/// has to keep answering after `end_battle` has removed `BattleState` and
/// `Game::battle_view` has gone `None`. Without the fallback the renderer
/// returns early and the player sees the map — which is the behaviour this
/// replaced.
#[test]
fn the_screen_still_has_a_roster_to_draw_once_the_fight_is_over() {
    let app = app_with_a_finished_fight();

    assert!(
        app.game().unwrap().battle_view().is_none(),
        "test premise: the live view is gone once the fight ends"
    );
    let view = app
        .battle_view()
        .expect("the screen has nothing to draw, so it would fall back to the map");
    assert!(!view.party.is_empty(), "the party roster came back empty");
    assert!(
        view.options.is_empty(),
        "a finished fight should offer no actions to spend"
    );
}

/// The fallback is scoped to the results screen, so a stale roster cannot
/// surface once the player is back on the map.
#[test]
fn the_closing_roster_does_not_leak_onto_the_map() {
    let mut app = app_with_a_finished_fight();
    app.finish_reveal();
    app.handle_key(GameKey::Char(' '));
    assert_eq!(app.mode(), Mode::Playing);

    assert!(
        app.battle_view().is_none(),
        "the finished fight's roster followed the player onto the map"
    );
}

/// A refusal is drawn over the action bar, so leaving it up hides the menu
/// the player needs in order to press a different key.
#[test]
fn a_refusal_clears_itself_so_the_action_bar_comes_back() {
    let mut app = battling_app();
    app.status_line = Some("that ability isn't ready".to_string());

    app.advance_status(STATUS_LINE_SECONDS / 2.0);
    assert!(
        app.status_line.is_some(),
        "the message vanished before it could be read"
    );

    app.advance_status(STATUS_LINE_SECONDS / 2.0);
    assert!(
        app.status_line.is_none(),
        "the message outstayed its welcome and is still covering the menu"
    );
}

/// The window belongs to the newest message. Without the reset, a refusal
/// raised just as an older one aged out would flash and vanish.
///
/// Raised through a real key rather than by writing the field, because that
/// is now what tells a fresh message from a carried one — see
/// `a_standing_refusal_ages_out_while_the_player_keeps_planning`.
#[test]
fn a_new_refusal_gets_a_window_of_its_own() {
    let mut app = battling_app();
    app.status_line = Some("stale".to_string());
    app.advance_status(STATUS_LINE_SECONDS * 0.9);

    // Esc on the first slot has nothing to back up to, so it refuses.
    app.handle_key(GameKey::Esc);
    assert!(
        app.status_line.as_deref() != Some("stale"),
        "Esc on slot 0 should have raised a refusal of its own"
    );
    app.advance_status(STATUS_LINE_SECONDS * 0.5);

    assert!(
        app.status_line.is_some(),
        "the new message inherited the old one's remaining time"
    );
}

/// Nothing in a battle clears a refusal on the way *out* — unlike the map
/// menus, which clear it on every success — so the window is the only thing
/// that takes it down. Restarting that window on every key press meant a
/// player planning a round kept "Can't do that — 3 more rounds." on screen
/// for as long as they went on pressing keys, over the action bar it is
/// drawn on top of.
#[test]
fn a_standing_refusal_ages_out_while_the_player_keeps_planning() {
    let mut app = battling_app();
    app.status_line = Some("Can't do that — 3 more rounds.".to_string());
    app.advance_status(STATUS_LINE_SECONDS * 0.6);

    // An arrow is not an action in `Mode::Battle`: it raises nothing, so it
    // has nothing to say and no claim on the screen.
    app.handle_key(GameKey::Down);
    app.advance_status(STATUS_LINE_SECONDS * 0.6);

    assert_eq!(
        app.status_line, None,
        "the refusal was handed a fresh window by a key that said nothing, \
         and is still covering the action bar"
    );
}

/// Each round clears the pane, so the reveal has to restart with it.
/// Resetting only when the *battle* changes leaves `revealed` holding the
/// previous round's count — which already covers the new round's equally
/// short range, so `revealed >= total` short-circuits and the whole round
/// lands at once with no scrolling at all.
///
/// Resolves two rounds deliberately: the first round's carried count is
/// only the opening line, so the bug shows up in full from the second.
#[test]
fn every_round_restarts_the_reveal_instead_of_landing_whole() {
    let mut app = battling_app();
    // Adopt the current generation and drain the opening line, so what this
    // asserts afterwards is about the round and not about a stale reset.
    app.advance_reveal(1_000.0);

    for round in 0..2 {
        assert!(
            app.game().is_some_and(|g| g.has_active_battle()),
            "the fight ended after {round} rounds — this needs one that continues"
        );
        // All-defend resolves the round without stopping to pick a target.
        app.handle_key(GameKey::Char('D'));
        app.advance_reveal(0.0);

        assert_eq!(
            app.revealed_battle_log().len(),
            0,
            "round {round} was already on screen before any time had passed"
        );
        assert!(
            app.is_revealing(),
            "round {round} has narration, so it should still be scrolling in"
        );
        app.advance_reveal(1_000.0);
    }
}

/// Every round has to actually take time on screen, not just the first.
///
/// Two separate bugs made rounds after the first land whole. The counter
/// was keyed on the battle rather than the round, so a carried-over count
/// already covered the next round's equally short range; and `is_revealing`
/// read the raw count, so between a round resolving and the next frame's
/// `advance_reveal` every reader still saw the finished round's total. This
/// walks real frames, which is what catches the second one — the reveal
/// looked fine to a test that reset it by hand first.
#[test]
fn every_round_takes_real_time_to_scroll_in() {
    let mut app = battling_app();
    app.advance_reveal(1_000.0);
    let frame = 1.0 / 60.0;

    for round in 0..3 {
        assert!(
            app.game().is_some_and(|g| g.has_active_battle()),
            "the fight ended after {round} rounds — this needs one that continues"
        );
        // All-defend resolves the round without stopping to pick a target.
        app.handle_key(GameKey::Char('D'));

        let total = app.game().unwrap().battle_log().len();
        assert!(total > 1, "round {round} narrated too little to pace");
        assert_eq!(
            app.revealed_battle_log().len(),
            0,
            "round {round} was on screen before a frame had passed"
        );

        let mut frames = 0;
        while app.is_revealing() && frames < 10_000 {
            app.advance_reveal(frame);
            frames += 1;
        }
        let seconds = frames as f32 * frame;
        let expected = total as f32 / REVEAL_LINES_PER_SECOND;
        assert!(
            (seconds - expected).abs() < 0.1,
            "round {round}: {total} lines took {seconds:.2}s, expected about {expected:.2}s"
        );
    }
}

/// The reported bug: one `a` appeared to command the whole party. Every
/// other fixture in this file fights with an empty `Party`, where a single
/// slot really is the whole round — so nothing here had ever driven a
/// two-slot battle from key presses.
#[test]
fn attack_plans_only_the_active_slot_when_a_companion_is_in_the_party() {
    let mut app = None;
    for seed in 0..200u32 {
        let mut candidate = app_with_companions_in_the_party(seed, 1);
        let game = candidate.game_mut().unwrap();
        let player = game.player_status().position;
        let target = game
            .view_entities(12, 12)
            .into_iter()
            .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
            .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1);
        let Some(target) = target else { continue };
        walk(
            &mut candidate,
            match (target.pos.0 - player.0, target.pos.1 - player.1) {
                (1, 0) => GameKey::Right,
                (-1, 0) => GameKey::Left,
                (0, 1) => GameKey::Down,
                _ => GameKey::Up,
            },
        );
        let single_group = candidate
            .game()
            .and_then(|g| g.battle_view())
            .is_some_and(|v| v.groups.len() == 1);
        if candidate.mode() == Mode::Battle && single_group {
            let _ = candidate.take_sounds();
            candidate.finish_reveal();
            app = Some(candidate);
            break;
        }
    }
    let mut app = app.expect("no seed under 200 opened a lone-group battle with a companion");

    assert_eq!(
        app.game().unwrap().battle_active_slot(),
        Some(0),
        "the player picks first"
    );

    app.handle_key(GameKey::Char('a'));
    assert_eq!(
        app.mode(),
        Mode::BattleTarget,
        "attack always asks which group, even when there is only one"
    );
    app.handle_key(GameKey::Char('a')); // group A

    assert_eq!(
        app.mode(),
        Mode::Battle,
        "one slot's attack must not resolve the round"
    );
    assert_eq!(
        app.game().unwrap().battle_active_slot(),
        Some(1),
        "the companion's slot is now the one awaiting an action"
    );
}

/// The reported shape: a full party of three, each slot asked in turn. One
/// companion could pass by luck — a three-slot round is what "everyone
/// attacks off one key" would actually have to break.
#[test]
fn a_full_party_is_asked_slot_by_slot_and_only_then_resolves() {
    let mut app = None;
    for seed in 0..200u32 {
        let mut candidate = app_with_companions_in_the_party(seed, 3);
        let game = candidate.game_mut().unwrap();
        let player = game.player_status().position;
        let target = game
            .view_entities(12, 12)
            .into_iter()
            .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
            .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1);
        let Some(target) = target else { continue };
        walk(
            &mut candidate,
            match (target.pos.0 - player.0, target.pos.1 - player.1) {
                (1, 0) => GameKey::Right,
                (-1, 0) => GameKey::Left,
                (0, 1) => GameKey::Down,
                _ => GameKey::Up,
            },
        );
        if candidate.mode() == Mode::Battle {
            let _ = candidate.take_sounds();
            candidate.finish_reveal();
            app = Some(candidate);
            break;
        }
    }
    let mut app = app.expect("no seed under 200 opened a battle with a full party");

    for slot in 0..4 {
        assert_eq!(
            app.game().unwrap().battle_active_slot(),
            Some(slot),
            "slot {slot} should be the one being asked"
        );
        app.handle_key(GameKey::Char('a'));
        assert_eq!(app.mode(), Mode::BattleTarget, "slot {slot} picks a group");
        app.handle_key(GameKey::Char('a'));
    }
}

/// `T` says something and nothing else: it must not commit an action for
/// the slot being asked, and must not resolve the round. Named by nothing
/// on screen — see `crates/engine/EASTER_EGGS.md`.
#[test]
fn shift_t_taunts_without_spending_the_slots_action() {
    let mut app = battling_app();
    let (slot, round, logged) = {
        let game = app.game().unwrap();
        (
            game.battle_active_slot(),
            game.battle_view().unwrap().round,
            game.message_log(usize::MAX).len(),
        )
    };

    app.handle_key(GameKey::Char('T'));

    assert_eq!(app.mode(), Mode::Battle, "'T' must not open a picker");
    let game = app.game().unwrap();
    assert_eq!(
        game.battle_active_slot(),
        slot,
        "taunting committed the slot's action"
    );
    assert_eq!(
        game.battle_view().unwrap().round,
        round,
        "taunting resolved the round"
    );
    assert_eq!(
        game.message_log(usize::MAX).len(),
        logged + 1,
        "the taunt should log exactly one line"
    );
}

/// A battle whose pane holds several lines: the opening range is a header
/// and little else, and a window has to have something to walk back through.
/// Resolving one round is what fills it — which may also finish the fight,
/// so the caller must not assume `Mode::Battle`.
fn app_with_narration() -> App {
    let mut app = battling_app();
    // All-attack, not the per-slot `a`: with one group there is no target to
    // pick, so this resolves the round instead of opening the picker.
    app.handle_key(GameKey::Char('A'));
    app.advance_reveal(1_000.0);
    assert!(
        app.revealed_battle_log().len() >= 2,
        "one resolved round produced too little narration to scroll"
    );
    app
}

/// The battle pane is a *window* on the round's narration rather than the
/// whole of it. Measured with the arena (`dev-arenas/full-group.ron`, 50
/// reps): a round runs to 18 lines, against a pane that seats about 15 in a
/// four-group fight — and `Game::battle_log` is `since_round`, so the next
/// round replaces the range outright and `retain_outcomes_since_battle`
/// deletes the blow-by-blow when the fight ends. What scrolls off the top is
/// therefore gone from every screen in the game, which is why the window has
/// to be walkable rather than pinned to the newest line.
#[test]
fn scrolling_up_walks_the_battle_pane_back_through_the_round() {
    let mut app = app_with_narration();
    let capacity = app.revealed_battle_log().len() - 1;

    let pinned = app.battle_pane(capacity);
    assert_eq!(
        pinned.above, 1,
        "the pane should start pinned to the newest line"
    );

    app.handle_key(GameKey::Up);
    let scrolled = app.battle_pane(capacity);

    assert_eq!(
        scrolled.above, 0,
        "scrolling up left lines hidden above the window"
    );
    assert_eq!(
        scrolled.below, 1,
        "the newest line should have moved below the window"
    );
    assert_eq!(
        scrolled.rows.first().map(|l| l.text.clone()),
        app.revealed_battle_log().first().map(|l| l.text.clone()),
        "scrolling up did not reach the round's opening line"
    );
}

/// Down is the way back, and the pane pins to the newest line rather than
/// running past it — that is the position every other reader assumes.
#[test]
fn scrolling_down_returns_the_pane_to_the_newest_line() {
    let mut app = app_with_narration();
    let capacity = app.revealed_battle_log().len() - 1;

    app.handle_key(GameKey::Up);
    app.battle_pane(capacity);
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Down);

    let pane = app.battle_pane(capacity);
    assert_eq!(
        pane.below, 0,
        "the pane did not come back to the newest line"
    );
}

/// The window stops at the oldest revealed line instead of walking off the
/// top into a shrinking pane — scrolling past the start would otherwise draw
/// fewer and fewer rows against a pane that has not changed size.
#[test]
fn the_scroll_stops_at_the_oldest_revealed_line() {
    let mut app = app_with_narration();
    let lines = app.revealed_battle_log().len();
    let capacity = lines - 1;

    for _ in 0..50 {
        app.handle_key(GameKey::Up);
        app.battle_pane(capacity);
    }

    let pane = app.battle_pane(capacity);
    assert_eq!(pane.above, 0, "walked past the oldest line");
    assert_eq!(
        pane.rows.len(),
        capacity,
        "the window shrank instead of stopping"
    );
}

/// A pane holding everything it is given has nothing to scroll, and must not
/// let a stray arrow key move it off the newest line anyway.
#[test]
fn a_pane_with_room_to_spare_does_not_scroll() {
    let mut app = app_with_narration();
    let capacity = app.revealed_battle_log().len() + 10;

    app.handle_key(GameKey::Up);
    let pane = app.battle_pane(capacity);

    assert_eq!(pane.above, 0);
    assert_eq!(pane.below, 0);
    assert_eq!(pane.rows.len(), app.revealed_battle_log().len());
}

/// A resolved round replaces the pane's whole range, so a scroll position
/// held over from the last one would point into narration that no longer
/// exists. `BattleReveal` is reset wholesale on a generation change, which
/// is what makes this come free rather than needing its own clear.
#[test]
fn a_new_round_snaps_the_pane_back_to_the_newest_line() {
    let mut app = app_with_narration();
    let capacity = app.revealed_battle_log().len() - 1;

    app.handle_key(GameKey::Up);
    app.battle_pane(capacity);

    // Resolves the round, which opens a fresh range.
    app.handle_key(GameKey::Char('A'));
    app.advance_reveal(1_000.0);

    let pane = app.battle_pane(capacity);
    assert_eq!(
        pane.below, 0,
        "the new round opened part-way up its own narration"
    );
}

/// The results page is where the tally and the XP lines land, so it is the
/// screen most likely to overflow — but every key there dismissed it. The
/// two arrows now scroll instead; everything else still leaves.
#[test]
fn an_arrow_on_the_results_page_scrolls_instead_of_dismissing_it() {
    let mut app = battling_app();
    while app.mode() == Mode::Battle {
        app.handle_key(GameKey::Char('A'));
        app.advance_reveal(1_000.0);
    }
    assert_eq!(
        app.mode(),
        Mode::BattleResult,
        "the fixture never finished the fight"
    );

    app.handle_key(GameKey::Up);

    assert_eq!(
        app.mode(),
        Mode::BattleResult,
        "an arrow dismissed the results"
    );
}

#[test]
fn any_other_key_still_dismisses_the_results_page() {
    let mut app = battling_app();
    while app.mode() == Mode::Battle {
        app.handle_key(GameKey::Char('A'));
        app.advance_reveal(1_000.0);
    }

    app.handle_key(GameKey::Enter);

    assert_eq!(
        app.mode(),
        Mode::Playing,
        "the results page stopped being dismissable"
    );
}

/// A refusal raised inside a fight reaches the player on the status line
/// and stops there. `MessageLog::since_round` slices the battle pane by
/// position and the reveal paces it by counting raw lines, so logging one
/// mid-fight would draw it as narration and swallow a keypress —
/// `Game::note_refusal` owns that rule and `App::refuse` inherits it.
#[test]
fn a_refusal_inside_a_fight_stays_off_the_log() {
    let mut app = battling_app();
    let before = app
        .game()
        .unwrap()
        .message_log(crate::MESSAGE_LOG_CAP)
        .len();

    // Esc on the first slot has nothing to back up to, so it refuses.
    app.handle_key(GameKey::Esc);

    assert!(app.status_line.is_some(), "the refusal reached the player");
    assert_eq!(
        app.game()
            .unwrap()
            .message_log(crate::MESSAGE_LOG_CAP)
            .len(),
        before,
        "a refusal must not enter the log mid-fight"
    );
}

/// The impacts of every raw log line, in order, skipping lines with none.
fn logged_impacts(app: &App) -> Vec<Impact> {
    app.game()
        .unwrap()
        .battle_log()
        .iter()
        .filter_map(|l| l.impact)
        .collect()
}

/// A battle whose just-committed round carries `min` or more impacts,
/// found by fighting rounds through (the first often holds only one blow).
fn impacts_battle_with(min: usize) -> App {
    let mut app = battling_app();
    for _ in 0..40 {
        app.commit_battle_action(0, BattleAction::Attack { group: 0 });
        if logged_impacts(&app).len() >= min {
            let _ = app.take_pending_impacts();
            return app;
        }
        assert!(app.mode().is_battle(), "fight ended before {min} impacts");
        app.finish_reveal();
    }
    panic!("no round carried {min} impacts");
}

fn impacts_battle() -> App {
    impacts_battle_with(1)
}

#[test]
fn an_impact_arrives_when_its_own_line_is_revealed() {
    let mut app = impacts_battle();
    let lines = app.game().unwrap().battle_log();
    let first = lines
        .iter()
        .position(|l| l.impact.is_some())
        .expect("a resolved attack always carries an impact");
    let expected = lines[first].impact.unwrap();

    for _ in 0..first {
        app.advance_reveal(1.0 / REVEAL_LINES_PER_SECOND);
        assert!(app.take_pending_impacts().is_empty(), "released early");
    }
    app.advance_reveal(1.0 / REVEAL_LINES_PER_SECOND);
    assert_eq!(app.take_pending_impacts(), vec![expected]);
    assert!(app.take_pending_impacts().is_empty(), "take must drain");
}

#[test]
fn skipping_a_reveal_releases_every_skipped_impact_in_order() {
    let mut app = impacts_battle_with(2);
    let expected = logged_impacts(&app);

    app.handle_key(GameKey::Esc);

    assert_eq!(app.take_pending_impacts(), expected);
}

#[test]
fn a_partly_revealed_round_skips_only_the_remaining_impacts() {
    let mut app = impacts_battle_with(2);
    app.advance_reveal(1.0 / REVEAL_LINES_PER_SECOND);
    let first = app.take_pending_impacts();
    let all = logged_impacts(&app);
    app.handle_key(GameKey::Esc);
    let mut got = first;
    got.extend(app.take_pending_impacts());
    assert_eq!(got, all);
}

#[test]
fn releasing_a_reveal_without_the_skip_gesture_releases_no_impacts() {
    let mut app = impacts_battle();
    app.finish_reveal();
    assert!(app.take_pending_impacts().is_empty());
}

#[test]
fn no_impacts_are_released_outside_a_battle_mode() {
    let mut app = impacts_battle();
    app.set_mode_for_test(Mode::Playing);
    app.advance_reveal(1_000.0);
    app.skip_reveal();
    assert!(app.take_pending_impacts().is_empty());
}

#[test]
fn impacts_queued_in_the_frame_a_fight_ends_do_not_survive_it() {
    let mut app = impacts_battle();
    app.handle_key(GameKey::Esc);
    assert!(
        !app.run.as_ref().unwrap().pending_impacts.is_empty(),
        "nothing queued to go stale"
    );
    app.set_mode_for_test(Mode::Playing);
    assert!(app.take_pending_impacts().is_empty());

    app.set_mode_for_test(Mode::Battle);
    assert!(
        app.take_pending_impacts().is_empty(),
        "a stale impact reached the next fight"
    );
}
