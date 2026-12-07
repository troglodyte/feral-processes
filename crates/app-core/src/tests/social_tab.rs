//! `Tab` on a manifest: STATS, SOCIAL and TALK for programs you own, STATS
//! and SCORE for the player.

use super::support::*;
use crate::*;

fn open(app: &mut App, subject: Entity) {
    app.run.as_mut().unwrap().pending_manifest = Some(subject);
    app.run.as_mut().unwrap().manifest_origin = ManifestOrigin::Map;
    app.set_mode_for_test(Mode::Manifest);
}

fn owned_pair(seed: u32) -> (App, Entity, Entity) {
    let mut app = app_owning_distant_programs(seed, 2);
    let subjects = app.manifest_subjects();
    let programs: Vec<Entity> = subjects
        .iter()
        .copied()
        .filter(|&e| app.game().unwrap().social(e).is_some())
        .collect();
    assert!(programs.len() >= 2, "fixture must own two programs");
    (app, programs[0], programs[1])
}

#[test]
fn tab_cycles_stats_social_talk_on_an_owned_program() {
    let (mut app, a, _) = owned_pair(7401);
    open(&mut app, a);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Talk);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
}

/// Off a hub there is one Tab: Shift+Tab is folded to it, not dropped.
#[test]
fn shift_tab_toggles_the_face_like_tab_off_a_hub() {
    let (mut app, a, _) = owned_pair(7402);
    open(&mut app, a);
    app.handle_key(GameKey::ShiftTab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
    app.handle_key(GameKey::ShiftTab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Talk);
}

#[test]
fn leaving_from_the_talk_tab_resets_it() {
    let (mut app, a, _) = owned_pair(7407);
    open(&mut app, a);
    app.handle_key(GameKey::Tab);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Talk);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
}

#[test]
fn paging_keeps_the_tab() {
    let (mut app, a, b) = owned_pair(7402);
    open(&mut app, a);
    app.handle_key(GameKey::Tab);
    app.handle_key(GameKey::Right);
    assert_ne!(app.run.as_ref().unwrap().pending_manifest, Some(a));
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
    let _ = b;
}

#[test]
fn leaving_the_manifest_resets_the_tab() {
    let (mut app, a, _) = owned_pair(7403);
    open(&mut app, a);
    app.handle_key(GameKey::Tab);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
}

#[test]
fn tab_is_a_no_op_on_a_wild_program() {
    let (mut app, _, _) = owned_pair(7405);
    let wild = place_wild_program_east(&mut app, 3);
    open(&mut app, wild);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
}

#[test]
fn watching_from_the_social_tab_resets_it() {
    let mut app = app_owning_distant_programs(7406, 1);
    found_the_base(&mut app);
    stand_in_base(&mut app);
    for _ in 0..4 {
        app.handle_key(GameKey::Char('.'));
    }
    let staff = app
        .game()
        .unwrap()
        .base_staff()
        .first()
        .copied()
        .expect("the fixture owns a staff program");
    open(&mut app, staff);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
    app.handle_key(GameKey::Char('W'));
    assert_eq!(
        app.run.as_ref().unwrap().watching,
        Some(staff),
        "the watch must have started"
    );
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
}

#[test]
fn tab_toggles_stats_and_score_on_the_players_own_sheet() {
    let (mut app, a, _) = owned_pair(7411);
    let me = app.game().unwrap().player_entity();
    open(&mut app, me);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Score);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
    // A program's cycle is unchanged.
    open(&mut app, a);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
}

#[test]
fn the_score_face_does_not_answer_the_stats_keys() {
    let (mut app, _, _) = owned_pair(7412);
    let me = app.game().unwrap().player_entity();
    open(&mut app, me);
    app.handle_key(GameKey::Tab);
    app.handle_key(GameKey::Char('S'));
    assert_eq!(app.mode(), Mode::Manifest, "S is a Stats-face key");
}

#[test]
fn paging_from_the_score_face_to_a_program_falls_back_to_stats() {
    let (mut app, _, _) = owned_pair(7413);
    let me = app.game().unwrap().player_entity();
    open(&mut app, me);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Score);
    app.handle_key(GameKey::Right);
    assert_ne!(app.run.as_ref().unwrap().pending_manifest, Some(me));
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
}

#[test]
fn paging_from_the_social_face_to_the_player_falls_back_to_stats() {
    let (mut app, a, _) = owned_pair(7414);
    let me = app.game().unwrap().player_entity();
    open(&mut app, a);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
    for _ in 0..app.manifest_subjects().len() {
        app.handle_key(GameKey::Right);
        if app.run.as_ref().unwrap().pending_manifest == Some(me) {
            break;
        }
    }
    assert_eq!(
        app.run.as_ref().unwrap().pending_manifest,
        Some(me),
        "paging reaches the player"
    );
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
}

#[test]
fn the_map_manifest_is_off_every_hub_so_it_keeps_tab() {
    let (mut app, a, _) = owned_pair(7410);
    open(&mut app, a);
    assert_eq!(app.hub_at(), None);
    app.handle_key(GameKey::Tab);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
}

/// The arrows' job when the manifest is a hub tab (phase 3 puts it on a
/// page): step toward the last face and stop, never wrap.
#[test]
fn stepping_faces_stops_at_both_ends() {
    let (mut app, a, _) = owned_pair(7411);
    open(&mut app, a);
    app.step_manifest_face(-1);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Stats);
    for want in [ManifestTab::Social, ManifestTab::Talk, ManifestTab::Talk] {
        app.step_manifest_face(1);
        assert_eq!(app.run.as_ref().unwrap().manifest_tab, want);
    }
    app.step_manifest_face(-1);
    assert_eq!(app.run.as_ref().unwrap().manifest_tab, ManifestTab::Social);
}
