//! The Workbench's routine-crafting pages: Build routine and Built
//! routines, and installing what they make.

use super::support::*;
use crate::*;
use feral_processes_engine::routine_craft::{AreaKind, Core, Subroutine, Version};
use feral_processes_engine::routine_tree::part_node_id;

fn heal() -> Subroutine {
    Subroutine::Core(Core::Heal, Version::V1)
}

fn group() -> Subroutine {
    Subroutine::Area(AreaKind::Group)
}

fn know(app: &mut App, part: &Subroutine) {
    let game = app.game_mut().unwrap();
    let _ = game.dev_unlock_research(&part_node_id(part));
}

fn hold(app: &mut App, part: &Subroutine, n: u32) {
    let game = app.game_mut().unwrap();
    game.dev_give_item(&feral_processes_engine::items::ItemId::part(part), n)
        .unwrap();
}

/// `c`, down the rail to the page that shows `target`, and Right onto it.
fn open_page(app: &mut App, target: Mode) {
    app.handle_key(GameKey::Char('c'));
    for _ in 0..12 {
        if app.mode() == target {
            break;
        }
        app.handle_key(GameKey::Down);
    }
    assert_eq!(app.mode(), target, "the rail reaches {target:?}");
    app.handle_key(GameKey::Right);
    assert_eq!(app.mode(), target);
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        app.handle_key(GameKey::Char(c));
    }
}

#[test]
fn a_workbench_hub_has_the_routine_pages() {
    let mut app = app_at_a_workbench(80_001);
    app.handle_key(GameKey::Char('c'));
    let pages = &held_beside(&app).pages;
    for page in [StructurePage::Build, StructurePage::Built] {
        assert!(pages.contains(&page), "{page:?} in {pages:?}");
    }
}

#[test]
fn building_a_routine_through_the_screen_compiles_and_installs_it() {
    let mut app = app_at_a_workbench(80_002);
    for part in [heal(), group()] {
        know(&mut app, &part);
        hold(&mut app, &part, 1);
    }
    open_page(&mut app, Mode::RoutineBuild);

    // Core row -> pick Heal v1.0 (first option that is Heal).
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::RoutineBuildPick);
    let options = app
        .game()
        .unwrap()
        .build_part_options("Core", &app.run.as_ref().unwrap().routine_draft.parts);
    let at = options.iter().position(|o| o.part == heal()).unwrap();
    pick_row(&mut app, at);
    assert_eq!(app.mode(), Mode::RoutineBuild);
    assert_eq!(app.run.as_mut().unwrap().routine_draft.parts, vec![heal()]);

    // Area row -> Group.
    pick_row(&mut app, 2);
    let options = app
        .game()
        .unwrap()
        .build_part_options("Area", &app.run.as_ref().unwrap().routine_draft.parts);
    let at = options.iter().position(|o| o.part == group()).unwrap();
    pick_row(&mut app, at);
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.parts,
        vec![heal(), group()]
    );

    // Name row, type, Enter back.
    pick_row(&mut app, NAME_ROW);
    assert_eq!(app.mode(), Mode::RoutineBuildName);
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.name.as_str(),
        "Heal",
        "the Core's name is the default"
    );
    for _ in 0.."Heal".len() {
        app.handle_key(GameKey::Backspace);
    }
    type_text(&mut app, "Mend All");
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::RoutineBuild);
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.name.as_str(),
        "Mend All"
    );

    pick_row(&mut app, COMPILE_ROW);
    assert!(
        app.run.as_mut().unwrap().routine_draft.parts.is_empty(),
        "the draft resets"
    );
    let game = app.game_mut().unwrap();
    let built = game.built_routine_rows();
    assert_eq!(built.len(), 1);
    assert_eq!(built[0].name, "Mend All");
    assert_eq!(game.parts_held(&heal()), 0, "the parts are spent");
}

#[test]
fn a_row_the_core_does_not_take_refuses_with_the_reason() {
    let mut app = app_at_a_workbench(80_003);
    open_page(&mut app, Mode::RoutineBuild);
    pick_row(&mut app, 1);
    assert_eq!(app.mode(), Mode::RoutineBuild, "no list opens");
    assert_eq!(app.status_line.as_deref(), Some("Pick a Core first."));
}

#[test]
fn compiling_an_unfinished_build_is_refused_and_keeps_the_draft() {
    let mut app = app_at_a_workbench(80_004);
    open_page(&mut app, Mode::RoutineBuild);
    app.run.as_mut().unwrap().routine_draft.parts = vec![heal()];
    pick_row(&mut app, COMPILE_ROW);
    assert!(app.status_line.is_some());
    assert_eq!(app.run.as_mut().unwrap().routine_draft.parts, vec![heal()]);
}

#[test]
fn the_name_field_stops_at_its_limit_and_backspace_deletes() {
    let mut app = app_at_a_workbench(80_005);
    open_page(&mut app, Mode::RoutineBuild);
    pick_row(&mut app, NAME_ROW);
    type_text(&mut app, &"x".repeat(40));
    assert_eq!(
        app.run
            .as_mut()
            .unwrap()
            .routine_draft
            .name
            .as_str()
            .chars()
            .count(),
        ROUTINE_NAME_MAX
    );
    app.handle_key(GameKey::Backspace);
    assert_eq!(
        app.run
            .as_mut()
            .unwrap()
            .routine_draft
            .name
            .as_str()
            .chars()
            .count(),
        ROUTINE_NAME_MAX - 1
    );
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::RoutineBuild);
}

#[test]
fn the_name_field_edits_where_the_cursor_is() {
    let mut app = app_at_a_workbench(80_005);
    open_page(&mut app, Mode::RoutineBuild);
    pick_row(&mut app, NAME_ROW);
    type_text(&mut app, "Mnd");
    app.handle_key(GameKey::Left);
    app.handle_key(GameKey::Left);
    type_text(&mut app, "e");
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.name.as_str(),
        "Mend"
    );
    assert_eq!(
        app.mode(),
        Mode::RoutineBuildName,
        "Left stays in the field"
    );
}

#[test]
fn compile_crafts_a_missing_part_from_disks_and_materials() {
    let mut app = app_at_a_workbench(80_006);
    know(&mut app, &heal());
    let disk = feral_processes_engine::items::ItemId::from(
        feral_processes_engine::items::ids::ROUTINE_DISK,
    );
    let game = app.game_mut().unwrap();
    game.dev_give_item(&disk, 1).unwrap();
    let (mat, n) = feral_processes_engine::routine_craft::material(&heal());
    game.dev_give_item(&mat, n).unwrap();
    assert_eq!(game.parts_held(&heal()), 0);
    open_page(&mut app, Mode::RoutineBuild);
    app.run.as_mut().unwrap().routine_draft.parts = vec![heal()];
    app.run.as_mut().unwrap().routine_draft.name = "Mender".into();

    pick_row(&mut app, COMPILE_ROW);

    let game = app.game().unwrap();
    let built = game.built_routine_rows();
    assert_eq!(built.len(), 1, "{:?}", app.status_line);
    assert_eq!(built[0].name, "Mender");
    assert_eq!(game.blank_disks_held(), 0, "the disk is spent");
    assert_eq!(game.parts_held(&heal()), 0, "the crafted part went in");
}

#[test]
fn the_install_list_offers_built_routines_and_installs_one() {
    let mut app = app_at_a_workbench(80_008);
    know(&mut app, &heal());
    hold(&mut app, &heal(), 1);
    let game = app.game_mut().unwrap();
    // Free a slot: the starter Patch is in slot 2, so pop it out first.
    let id = game.build_routine("Spare", &[heal()]).unwrap();
    app.handle_key(GameKey::Esc);
    app.set_mode_for_test(Mode::Playing);
    open_via_menu(&mut app, 'p', "Install a routine");
    pick_row(&mut app, 0); // You
    let game = app.game_mut().unwrap();
    let player = game.routine_holders()[0].entity;
    let filled = game
        .routine_view(player)
        .iter()
        .position(|s| s.ability.is_some() && !s.fixed);
    if let Some(slot) = filled {
        pick_row(&mut app, slot); // pop out
    }
    let game = app.game_mut().unwrap();
    let free = game
        .routine_view(player)
        .iter()
        .position(|s| s.ability.is_none())
        .expect("a free slot");
    pick_row(&mut app, free);
    assert_eq!(app.mode(), Mode::RoutineInstall);
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::Routines);
    let game = app.game_mut().unwrap();
    assert!(
        game.routine_view(player)
            .iter()
            .any(|s| s.ability.as_deref() == Some(id.as_str()))
    );
    assert!(game.built_routine_rows().is_empty());
}

#[test]
fn the_part_list_and_name_field_keep_the_workbench_hub_open() {
    let mut app = app_at_a_workbench(80_010);
    open_page(&mut app, Mode::RoutineBuild);
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::RoutineBuildPick);
    assert!(app.held_structure().is_some(), "the list keeps the hub");
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::RoutineBuild);
    assert!(app.hub_at().is_some(), "back on a live hub page");

    pick_row(&mut app, NAME_ROW);
    assert_eq!(app.mode(), Mode::RoutineBuildName);
    assert!(
        app.held_structure().is_some(),
        "the name field keeps the hub"
    );
    app.handle_key(GameKey::Enter);
    assert!(app.hub_at().is_some(), "back on a live hub page");
}

fn damage() -> Subroutine {
    Subroutine::Core(Core::Damage, Version::V1)
}

/// Opens `row`'s part list and picks `part` from it.
fn choose(app: &mut App, row: usize, part: Subroutine) {
    pick_row(app, row);
    assert_eq!(app.mode(), Mode::RoutineBuildPick);
    let options = app
        .game()
        .unwrap()
        .build_part_options(part.slot(), &app.run.as_ref().unwrap().routine_draft.parts);
    let at = options.iter().position(|o| o.part == part).unwrap();
    pick_row(app, at);
    assert_eq!(app.mode(), Mode::RoutineBuild);
}

#[test]
fn leaving_a_part_list_or_the_name_field_keeps_the_highlight_on_its_row() {
    let mut app = app_at_a_workbench(80_011);
    for part in [heal(), group()] {
        know(&mut app, &part);
    }
    open_page(&mut app, Mode::RoutineBuild);
    choose(&mut app, 0, heal());
    choose(&mut app, 2, group());
    assert_eq!(app.menu_selected, 2, "a pick comes back to its row");
    pick_row(&mut app, 2);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::RoutineBuild);
    assert_eq!(app.menu_selected, 2, "Esc comes back to its row");
    pick_row(&mut app, NAME_ROW);
    app.handle_key(GameKey::Enter);
    assert_eq!(app.menu_selected, NAME_ROW);
}

#[test]
fn the_name_follows_the_core_until_the_player_types_one() {
    let mut app = app_at_a_workbench(80_012);
    for part in [heal(), damage()] {
        know(&mut app, &part);
    }
    open_page(&mut app, Mode::RoutineBuild);
    choose(&mut app, 0, heal());
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.name.as_str(),
        "Heal"
    );
    choose(&mut app, 0, damage());
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.name.as_str(),
        "Damage",
        "a new Core renames it"
    );
    pick_row(&mut app, 0);
    let clear = app
        .game()
        .unwrap()
        .build_part_options("Core", &app.run.as_ref().unwrap().routine_draft.parts)
        .len();
    pick_row(&mut app, clear);
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.name.as_str(),
        "",
        "clearing the Core clears it"
    );

    choose(&mut app, 0, heal());
    pick_row(&mut app, NAME_ROW);
    type_text(&mut app, "s");
    app.handle_key(GameKey::Enter);
    choose(&mut app, 0, damage());
    assert_eq!(
        app.run.as_mut().unwrap().routine_draft.name.as_str(),
        "Heals",
        "a typed name stays"
    );
}
