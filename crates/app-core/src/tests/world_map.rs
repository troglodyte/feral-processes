//! `Mode::WorldMap`: pan with the arrows, Tab to the place list where the
//! arrows pick, or click, `C` to steer the compass, `P` to come back, Esc to close.

use super::support::*;
use crate::*;
use feral_processes_engine::views::WorldMapMarkKind;

fn open(seed: u32) -> App {
    let mut app = test_app(seed);
    app.handle_key(GameKey::Char('g'));
    assert_eq!(app.mode(), Mode::WorldMap);
    app
}

fn party_chunk(app: &mut App) -> (i32, i32) {
    app.game_mut().unwrap().world_map((0, 0), 0).unwrap().party
}

#[test]
fn opening_centres_on_the_party_chunk() {
    let mut app = open(910);
    let party = party_chunk(&mut app);
    assert_eq!(app.run.as_mut().unwrap().world_map_center, party);
    assert_eq!(app.menu_selected, 0);
}

#[test]
fn arrows_pan_and_p_recentres() {
    let mut app = open(911);
    let home = app.run.as_mut().unwrap().world_map_center;
    app.handle_key(GameKey::Right);
    app.handle_key(GameKey::Down);
    assert_eq!(
        app.run.as_mut().unwrap().world_map_center,
        (home.0 + 1, home.1 + 1)
    );
    app.handle_key(GameKey::Left);
    app.handle_key(GameKey::Up);
    app.handle_key(GameKey::Up);
    assert_eq!(
        app.run.as_mut().unwrap().world_map_center,
        (home.0, home.1 - 1)
    );
    app.handle_key(GameKey::Char('P'));
    assert_eq!(app.run.as_mut().unwrap().world_map_center, home);
    assert_eq!(app.mode(), Mode::WorldMap);
}

#[test]
fn esc_returns_to_playing() {
    let mut app = open(912);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Playing);
}

#[test]
fn world_map_opens_with_map_focus_and_arrows_pan() {
    let mut app = open(913);
    assert!(!app.run.as_mut().unwrap().world_map_list_focused);
    assert!(app.world_map_marks().len() >= 2, "home and a town at least");
    let home = app.run.as_mut().unwrap().world_map_center;
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 0, "Down pans, it does not move the row");
    assert_eq!(
        app.run.as_mut().unwrap().world_map_center,
        (home.0, home.1 + 1)
    );
}

#[test]
fn tab_moves_focus_to_the_list_where_up_down_move_the_highlight_and_the_centre_stays() {
    let mut app = open(918);
    assert!(app.world_map_marks().len() >= 2);
    let home = app.run.as_mut().unwrap().world_map_center;
    app.handle_key(GameKey::Tab);
    assert!(app.run.as_mut().unwrap().world_map_list_focused);
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 1);
    app.handle_key(GameKey::Up);
    app.handle_key(GameKey::Up);
    let last = app.world_map_marks().len() - 1;
    assert_eq!(app.menu_selected, last, "wraps");
    assert_eq!(app.run.as_mut().unwrap().world_map_center, home);
    assert_eq!(app.mode(), Mode::WorldMap);
}

#[test]
fn shift_tab_moves_focus_like_tab_off_a_hub() {
    let mut app = open(922);
    app.handle_key(GameKey::ShiftTab);
    assert!(app.run.as_mut().unwrap().world_map_list_focused);
    app.handle_key(GameKey::ShiftTab);
    assert!(!app.run.as_mut().unwrap().world_map_list_focused);
}

#[test]
fn tab_again_returns_arrows_to_panning() {
    let mut app = open(919);
    let home = app.run.as_mut().unwrap().world_map_center;
    app.handle_key(GameKey::Tab);
    app.handle_key(GameKey::Tab);
    assert!(!app.run.as_mut().unwrap().world_map_list_focused);
    app.handle_key(GameKey::Right);
    assert_eq!(
        app.run.as_mut().unwrap().world_map_center,
        (home.0 + 1, home.1)
    );
    assert_eq!(app.menu_selected, 0);
}

#[test]
fn clicking_a_list_row_lights_it_even_when_the_map_had_focus() {
    let mut app = open(921);
    assert!(!app.run.as_mut().unwrap().world_map_list_focused);
    app.pick_world_map_row(1);
    assert_eq!(app.menu_selected, 1);
    assert!(
        app.run.as_mut().unwrap().world_map_list_focused,
        "the row drawn lit is the row clicked"
    );
}

#[test]
fn reopening_the_map_starts_on_the_map() {
    let mut app = open(920);
    app.handle_key(GameKey::Tab);
    app.handle_key(GameKey::Esc);
    app.handle_key(GameKey::Char('g'));
    assert!(!app.run.as_mut().unwrap().world_map_list_focused);
}

#[test]
fn c_points_at_the_highlighted_place_under_either_focus() {
    for focused in [false, true] {
        let mut app = open(921);
        let marks = app.world_map_marks();
        let (idx, target) = marks
            .iter()
            .enumerate()
            .find_map(|(i, m)| m.target.clone().map(|t| (i, t)))
            .expect("a mark with a target");
        app.menu_selected = idx;
        if focused {
            app.handle_key(GameKey::Tab);
        }
        app.handle_key(GameKey::Char('C'));
        assert_eq!(
            app.game_mut().unwrap().compass_bearing().map(|r| r.target),
            Some(target),
            "focused={focused}"
        );
    }
}

#[test]
fn letters_pick_no_place() {
    let mut app = open(913);
    for focused in [false, true] {
        if focused {
            app.handle_key(GameKey::Tab);
        }
        for c in ['2', '1', 'a', 'b'] {
            app.handle_key(GameKey::Char(c));
            assert_eq!(app.menu_selected, 0, "[{c}] picked a place");
        }
    }
}

#[test]
fn enter_is_inert_on_the_map() {
    let mut app = open(922);
    let home = app.run.as_mut().unwrap().world_map_center;
    app.handle_key(GameKey::Tab);
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::WorldMap);
    assert_eq!(app.menu_selected, 1);
    assert_eq!(app.run.as_mut().unwrap().world_map_center, home);
}

#[test]
fn an_empty_list_survives_tab_up_down_enter_c() {
    let mut app = open(923);
    // Panned far past anything walked: nothing is in view, so the list is empty.
    app.run.as_mut().unwrap().world_map_center = (10_000, 10_000);
    assert!(app.world_map_marks().is_empty());
    let home = app.run.as_mut().unwrap().world_map_center;
    app.handle_key(GameKey::Tab);
    for k in [
        GameKey::Up,
        GameKey::Down,
        GameKey::Enter,
        GameKey::Char('C'),
    ] {
        app.handle_key(k);
    }
    assert_eq!(app.run.as_mut().unwrap().world_map_center, home);
    assert_eq!(app.menu_selected, 0);
    assert_eq!(app.mode(), Mode::WorldMap);
}

#[test]
fn c_on_a_target_row_sets_the_compass() {
    let mut app = open(914);
    let marks = app.world_map_marks();
    let (idx, target) = marks
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.target.clone().map(|t| (i, t)))
        .expect("a mark with a target");
    app.menu_selected = idx;
    app.handle_key(GameKey::Char('C'));
    assert_eq!(
        app.game_mut().unwrap().compass_bearing().map(|r| r.target),
        Some(target)
    );
    assert_eq!(app.mode(), Mode::WorldMap);
}

#[test]
fn c_on_a_nest_refuses_and_leaves_the_bearing() {
    let mut app = open(915);
    let before = app.game_mut().unwrap().compass_bearing().map(|r| r.target);
    let nest = WorldMapMark {
        chunk: (0, 0),
        kind: WorldMapMarkKind::Nest,
        label: "a nest".into(),
        target: None,
    };
    app.steer_compass_at(&nest);
    assert_eq!(
        app.game_mut().unwrap().compass_bearing().map(|r| r.target),
        before
    );
    assert!(app.status_line.as_deref().unwrap_or("").contains("nest"));
}

#[test]
fn clicking_a_marked_chunk_selects_its_row() {
    let mut app = open(916);
    let marks = app.world_map_marks();
    let last = marks.len() - 1;
    app.pick_world_map_chunk(marks[last].chunk);
    assert_eq!(
        app.world_map_marks()[app.menu_selected].chunk,
        marks[last].chunk
    );
    assert_eq!(app.mode(), Mode::WorldMap);
}

#[test]
fn clicking_an_empty_chunk_keeps_the_row() {
    let mut app = open(917);
    app.menu_selected = 1;
    let marks = app.world_map_marks();
    let empty = (i32::MIN / 2, i32::MIN / 2);
    assert!(marks.iter().all(|m| m.chunk != empty));
    app.pick_world_map_chunk(empty);
    assert_eq!(app.menu_selected, 1);
}

#[test]
fn clicking_a_shared_chunk_again_steps_through_its_marks() {
    let mut app = open(901);
    let marks = app.world_map_marks();
    let chunk = marks[0].chunk;
    let shared: Vec<usize> = (0..marks.len())
        .filter(|&i| marks[i].chunk == chunk)
        .collect();
    assert!(shared.len() >= 2, "seed 901 stacks marks on home's chunk");
    let mut seen = Vec::new();
    for _ in 0..shared.len() {
        app.pick_world_map_chunk(chunk);
        seen.push(app.menu_selected);
    }
    seen.sort_unstable();
    assert_eq!(seen, shared, "each mark on the chunk once per lap");
}

#[test]
fn clicking_a_row_selects_it_and_past_the_list_does_nothing() {
    let mut app = open(919);
    let len = app.world_map_marks().len();
    app.pick_world_map_row(len - 1);
    assert_eq!(app.menu_selected, len - 1);
    app.pick_world_map_row(len);
    assert_eq!(app.menu_selected, len - 1);
}
