//! The Shield and Patch Node circles `App::reach_circles` hands the renderer.

use super::support::*;
use crate::*;

/// A base at zone 2 with a Mk1 Shield one tile east of the party.
pub(crate) fn app_beside_a_shield(seed: u32) -> App {
    let mut app = app_in_base_with_programs(seed, 2);
    let game = app.game_mut().unwrap();
    game.dev_unlock_research(&"fortification".into())
        .expect("Fortification unlocks the Shield");
    game.dev_set_free_build(true);
    game.place_structure("shield", 1, 0, None)
        .expect("a Shield deploys beside the party");
    game.dev_set_free_build(false);
    game.warp_to_zone(2).expect("the breach opens zone 2");
    drain_notifications(&mut app);
    app
}

fn shield_anchor(app: &mut App) -> (i32, i32) {
    let shields = app.game_mut().unwrap().view_shields();
    assert_eq!(shields.len(), 1, "one Shield stands");
    shields[0].anchor
}

#[test]
fn hovering_a_shield_returns_its_circle() {
    let mut app = app_beside_a_shield(6101);
    let anchor = shield_anchor(&mut app);

    hover_tile(&mut app, Some(anchor));
    assert_eq!(
        app.reach_circles(),
        vec![ReachCircle {
            anchor,
            radius: 4,
            style: ReachCircleStyle::Hover,
            kind: ReachKind::Shield
        }]
    );

    hover_tile(&mut app, Some((anchor.0 + 1, anchor.1)));
    assert!(app.reach_circles().is_empty());
}

#[test]
fn deploying_a_shield_previews_four_circles() {
    let mut app = app_beside_a_shield(6102);
    let (px, py) = app.game().unwrap().field_pos().unwrap();
    app.enter(ScreenState::Direction(DirectionScreen::Build {
        structure: "shield".into(),
    }));

    let mut anchors: Vec<_> = app
        .reach_circles()
        .into_iter()
        .inspect(|c| {
            assert_eq!((c.radius, c.style), (4, ReachCircleStyle::Preview));
        })
        .map(|c| c.anchor)
        .collect();
    anchors.sort();
    let mut want = vec![(px, py - 1), (px, py + 1), (px - 1, py), (px + 1, py)];
    want.sort();
    assert_eq!(anchors, want);

    app.enter(ScreenState::Direction(DirectionScreen::Build {
        structure: "depot".into(),
    }));
    assert!(app.reach_circles().is_empty(), "a depot has no circle");
}

/// The Info tab of a Shield's or Patch Node's BESIDE YOU entry draws the
/// circle it has now and, faint beside it, the one the next tier would.
fn assert_info_tab_shows(app: &mut App, anchor: (i32, i32), kind: ReachKind, now: u32, next: u32) {
    assert_eq!(app.mode(), Mode::StructureManifest);
    let circle = |radius, style| ReachCircle {
        anchor,
        radius,
        style,
        kind,
    };
    assert_eq!(
        app.reach_circles(),
        vec![
            circle(now, ReachCircleStyle::Hover),
            circle(next, ReachCircleStyle::Preview)
        ]
    );
}

#[test]
fn a_shields_info_tab_previews_the_next_radius() {
    let mut app = app_beside_a_shield(6103);
    let anchor = shield_anchor(&mut app);
    assert!(app.reach_circles().is_empty(), "nothing on the plain map");
    on_the_info_tab_of(&mut app, "Shield");
    assert_info_tab_shows(&mut app, anchor, ReachKind::Shield, 4, 6);
}

#[test]
fn a_tier_1_patch_nodes_info_tab_previews_radius_6() {
    let mut app = app_beside_a_patch_node(6113);
    let anchor = app.game_mut().unwrap().view_patch_nodes()[0].anchor;
    on_the_info_tab_of(&mut app, "Patch Node");
    assert_info_tab_shows(&mut app, anchor, ReachKind::Patch, 4, 6);
}

#[test]
fn another_structures_info_tab_draws_no_circle() {
    // A Shield stands in reach of the party, so a circle that was not
    // filtered to the held entry would be drawn for the Depot's tab.
    let mut app = app_beside_a_shield(6115);
    let game = app.game_mut().unwrap();
    game.dev_set_free_build(true);
    game.place_structure("depot", -1, 0, None)
        .expect("a Depot deploys on the party's other side");
    game.dev_set_free_build(false);
    assert_eq!(app.game_mut().unwrap().view_shields().len(), 1);
    on_the_info_tab_of(&mut app, "Depot");
    assert!(app.reach_circles().is_empty());
}

#[test]
fn a_shield_upgrade_skips_the_program_picker() {
    let mut app = app_beside_a_shield(6104);
    on_the_info_tab_of(&mut app, "Shield");

    app.handle_key(GameKey::Char('U'));

    assert_ne!(app.mode(), Mode::BuildProgram);
    assert!(
        app.game_mut().unwrap().adjacent_build_site(1, 0).is_some(),
        "the upgrade is filed by the key alone"
    );
}

#[test]
fn board_hover_circle_is_in_board_cells() {
    let mut app = app_beside_a_shield(6105);
    let anchor = shield_anchor(&mut app);
    let game = app.game_mut().unwrap();
    game.dev_set_sieges(true);
    game.dev_force_siege();
    let origin = game.tactical_view().expect("the siege opened").siege_origin;
    app.set_mode_for_test(Mode::TacticalBattle);
    let cell = (anchor.0 - origin.0, anchor.1 - origin.1);

    hover_tile(&mut app, Some(cell));
    let circles = app.reach_circles();

    assert_eq!(circles.len(), 1);
    assert_eq!(circles[0].anchor, cell);
    assert_eq!(circles[0].radius, 4);
}

/// A base at zone 2 with a Patch Node one tile east of the party.
pub(crate) fn app_beside_a_patch_node(seed: u32) -> App {
    let mut app = app_in_base_with_programs(seed, 2);
    let game = app.game_mut().unwrap();
    game.dev_unlock_research(&"fortification".into())
        .expect("Fortification unlocks the Patch Node");
    game.dev_set_free_build(true);
    game.place_structure("patch_node", 1, 0, None)
        .expect("a Patch Node deploys beside the party");
    game.dev_set_free_build(false);
    game.warp_to_zone(2).expect("the breach opens zone 2");
    drain_notifications(&mut app);
    app
}

#[test]
fn hovering_a_patch_node_shows_a_patch_circle() {
    let mut app = app_beside_a_patch_node(6111);
    let anchor = app.game_mut().unwrap().view_patch_nodes()[0].anchor;

    hover_tile(&mut app, Some(anchor));

    assert_eq!(
        app.reach_circles(),
        vec![ReachCircle {
            anchor,
            radius: 4,
            style: ReachCircleStyle::Hover,
            kind: ReachKind::Patch
        }]
    );
}

#[test]
fn deploy_preview_of_a_patch_node_shows_radius_4() {
    let mut app = app_beside_a_patch_node(6112);
    app.enter(ScreenState::Direction(DirectionScreen::Build {
        structure: "patch_node".into(),
    }));

    let circles = app.reach_circles();

    assert_eq!(circles.len(), 4);
    assert!(circles.iter().all(|c| {
        (c.radius, c.style, c.kind) == (4, ReachCircleStyle::Preview, ReachKind::Patch)
    }));
}

#[test]
fn a_shield_circle_is_still_kind_shield() {
    let mut app = app_beside_a_shield(6114);
    let anchor = shield_anchor(&mut app);
    hover_tile(&mut app, Some(anchor));

    assert_eq!(app.reach_circles()[0].kind, ReachKind::Shield);
}
