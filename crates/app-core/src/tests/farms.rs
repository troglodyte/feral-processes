//! Farm plots from the player's side: `[P]` in the Excavation plan marks
//! them, `[c]` beside one picks what it grows.

use super::support::*;
use crate::*;

fn app_at_the_frontier(seed: u32) -> App {
    let mut app = test_app(seed);
    found_the_base(&mut app);
    stand_in_base_at(&mut app, TEST_POCKET_HALF_WIDTH, 0);
    app
}

fn tick(app: &App) -> u64 {
    app.game().unwrap().current_tick()
}

/// `m`, `P`, then a one-cell box on the cell west of the party.
fn mark_a_plot(app: &mut App) {
    for k in ['m', 'P', 'h', ' ', ' '] {
        app.handle_key(GameKey::Char(k));
    }
    app.handle_key(GameKey::Esc);
}

fn plot_label(app: &App) -> Option<String> {
    app.plan_keybar()?
        .into_iter()
        .find(|(k, _)| k == "P")
        .map(|(_, l)| l)
}

fn tiles(app: &App) -> Vec<feral_processes_engine::views::FarmTileView> {
    app.game().unwrap().farm_tiles()
}

#[test]
fn p_toggles_the_plot_tool_and_a_box_marks_a_plot() {
    let mut app = app_at_the_frontier(6001);
    let marks_before = app.game().unwrap().marked_cells();
    app.handle_key(GameKey::Char('m'));
    app.handle_key(GameKey::Char('P'));
    assert_eq!(plot_label(&app).as_deref(), Some("plot (on)"));
    for k in ['h', ' ', 'h', ' '] {
        app.handle_key(GameKey::Char(k));
    }
    assert!(!tiles(&app).is_empty());
    assert_eq!(app.game().unwrap().marked_cells(), marks_before);
    app.handle_key(GameKey::Char('P'));
    assert_eq!(plot_label(&app).as_deref(), Some("plot"));
}

#[test]
fn marking_a_plot_never_ticks_the_game() {
    let mut app = app_at_the_frontier(6002);
    let before = tick(&app);
    mark_a_plot(&mut app);
    assert!(!tiles(&app).is_empty());
    assert_eq!(tick(&app), before);
}

fn app_beside_a_plot(seed: u32) -> App {
    let mut app = app_at_the_frontier(seed);
    mark_a_plot(&mut app);
    assert_eq!(app.mode(), Mode::Playing);
    app
}

#[test]
fn c_beside_a_plot_opens_the_recipe_picker_and_a_row_sows_it() {
    let mut app = app_beside_a_plot(6003);
    open_structure_page(&mut app);
    assert_eq!(app.mode(), Mode::FarmRecipe);
    let before = tick(&app);
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::Playing);
    assert!(app.farm_recipe().is_none());
    assert_eq!(
        tick(&app),
        before,
        "choosing a recipe is a plan, not a turn"
    );
    assert!(tiles(&app).iter().all(|t| t.crop.is_some()));
}

#[test]
fn esc_leaves_the_recipe_picker_without_sowing() {
    let mut app = app_beside_a_plot(6004);
    open_structure_page(&mut app);
    app.handle_key(GameKey::Esc);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Playing);
    assert!(app.farm_recipe().is_none());
    assert!(tiles(&app).iter().all(|t| t.crop.is_none()));
}

#[test]
fn the_picker_opens_on_the_current_recipe() {
    let mut app = app_beside_a_plot(6005);
    open_structure_page(&mut app);
    assert_eq!(app.farm_recipe_row(), 0);
    let rows = app.farm_recipe_rows();
    assert!(!rows.is_empty());
    let last = rows.len() - 1;
    pick_row(&mut app, last);
    open_structure_page(&mut app);
    assert_eq!(app.mode(), Mode::FarmRecipe);
    assert_eq!(app.farm_recipe_row(), last);
}

#[test]
fn c_aims_at_a_plot_from_any_side_holding_one_of_its_tiles() {
    let mut app = app_at_the_frontier(6006);
    let (px, py) = app.game().unwrap().field_pos().unwrap();
    let game = app.game_mut().unwrap();
    // One box over the party's own cell, the cell west and the cell north,
    // so the plot sits on two sides; a second plot south makes `[c]` ask.
    game.toggle_plot_box((px - 1, py - 1), (px, py));
    game.toggle_plot_box((px, py + 1), (px, py + 1));
    let plot = game
        .farm_tiles()
        .into_iter()
        .find(|t| t.pos == (px - 1, py))
        .unwrap()
        .plot;
    let cycle = game.adjacent_structures();
    assert_eq!(cycle.len(), 2, "{cycle:?}");

    open_structure_page(&mut app);
    if app.held_structure().unwrap() != plot {
        app.handle_key(GameKey::Tab);
    }

    assert_eq!(app.mode(), Mode::FarmRecipe);
    assert_eq!(app.farm_recipe().map(|s| s.plot), Some(plot));
}

#[test]
fn a_brush_pick_turns_the_plot_tool_off() {
    let mut app = app_at_the_frontier(6007);
    app.handle_key(GameKey::Char('m'));
    app.handle_key(GameKey::Char('P'));
    assert!(app.box_screen().is_some_and(|s| s.plot));
    app.handle_key(GameKey::Char('F'));
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::Excavate);
    assert!(!app.box_screen().is_some_and(|s| s.plot));
}

#[test]
fn leaving_the_brush_picker_by_esc_keeps_the_plot_tool_and_the_box() {
    let mut app = app_at_the_frontier(6011);
    app.handle_key(GameKey::Char('m'));
    app.handle_key(GameKey::Char('P'));
    app.handle_key(GameKey::Char(' '));
    let anchor = app.box_screen().and_then(|s| s.anchor);
    app.handle_key(GameKey::Char('F'));
    assert_eq!(app.mode(), Mode::ExcavateBrush);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Excavate);
    assert!(app.box_screen().is_some_and(|s| s.plot));
    assert_eq!(app.box_screen().and_then(|s| s.anchor), anchor);
}

#[test]
fn reopening_the_plan_starts_with_the_plot_tool_off() {
    let mut app = app_at_the_frontier(6008);
    app.handle_key(GameKey::Char('m'));
    app.handle_key(GameKey::Char('P'));
    assert!(app.box_screen().is_some_and(|s| s.plot));
    app.handle_key(GameKey::Esc);
    app.handle_key(GameKey::Char('m'));
    assert!(!app.box_screen().is_some_and(|s| s.plot));
}

#[test]
fn the_header_advertises_the_plot_tool_before_it_is_picked() {
    let mut app = app_at_the_frontier(6009);
    app.handle_key(GameKey::Char('m'));
    assert_eq!(plot_label(&app).as_deref(), Some("plot"));
}

#[test]
fn the_stockpile_box_never_marks_a_plot_and_its_p_and_f_are_inert() {
    let mut app = app_at_the_frontier(6010);
    app.handle_key(GameKey::Char('m'));
    app.handle_key(GameKey::Char('P'));
    assert!(app.box_screen().is_some_and(|s| s.plot));
    app.handle_key(GameKey::Esc);
    app.handle_key(GameKey::Char('z'));
    for k in ['P', 'F'] {
        app.handle_key(GameKey::Char(k));
        assert_eq!(app.mode(), Mode::Stockpile, "{k} opens nothing over a zone");
    }
    for k in ['h', ' ', ' '] {
        app.handle_key(GameKey::Char(k));
    }
    assert!(tiles(&app).is_empty(), "a zone box marks no plot");
    assert!(!app.game().unwrap().stockpile_cells().is_empty());
}
