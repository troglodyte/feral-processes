//! The Workbench's weapon-crafting pages: Build weapon and Salvage, and the Weapons research tab.

use super::support::*;
use crate::*;
use feral_processes_engine::gear_craft::weapon::{Category, Frame, WeaponPart};
use feral_processes_engine::gear_craft::{FitError, GearCraftRefusal};
use feral_processes_engine::items::ItemId;
use feral_processes_engine::routine_craft::{StatusKind, Version};

fn edge() -> WeaponPart {
    WeaponPart::Frame(Frame::Edge, Version::V1)
}

fn bleed() -> WeaponPart {
    WeaponPart::Rider(StatusKind::Bleed)
}

fn forge_app(seed: u32) -> App {
    let mut app = app_at_a_workbench(seed);
    let game = app.game_mut().unwrap();
    for id in [
        "weapon_bench".to_string(),
        edge().node_id(),
        bleed().node_id(),
    ] {
        let _ = game.dev_unlock_research(&id);
    }
    assert!(game.weapon_tree_open());
    app
}

fn open_page(app: &mut App, target: Mode) {
    app.handle_key(GameKey::Char('c'));
    for _ in 0..16 {
        if app.mode() == target {
            break;
        }
        app.handle_key(GameKey::Tab);
    }
    assert_eq!(app.mode(), target, "the tabs reach {target:?}");
    app.handle_key(GameKey::Right);
    assert_eq!(app.mode(), target);
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        app.handle_key(GameKey::Char(c));
    }
}

fn row_of(category: Category) -> usize {
    if category == Category::Frame {
        return 0;
    }
    1 + Category::MODIFIERS
        .iter()
        .position(|c| *c == category)
        .unwrap()
}

/// Opens the part list for the row and picks `part` from it.
fn choose(app: &mut App, row: usize, part: WeaponPart) {
    pick_row(app, row);
    assert_eq!(app.mode(), Mode::WeaponBuildPick);
    let game = app.game().unwrap();
    let options = game.design_part_options(
        part.category(),
        &app.run.as_ref().unwrap().design_draft.parts,
        app.run.as_ref().unwrap().design_draft.affixes.len(),
    );
    let at = options.iter().position(|o| o.part == part).unwrap();
    pick_row(app, at);
    assert_eq!(app.mode(), Mode::WeaponBuild);
}

/// Gives the pack what compiling `parts` takes: each part and the frame's
/// bill.
fn fund(app: &mut App, parts: &[WeaponPart]) {
    let game = app.game_mut().unwrap();
    for part in parts {
        game.dev_give_item(&ItemId::weapon_part(*part), 1).unwrap();
        if let WeaponPart::Frame(frame, version) = part {
            let (item, count) =
                feral_processes_engine::gear_craft::weapon::frame_bill(*frame, *version);
            game.dev_give_item(&item, count).unwrap();
        }
    }
}

/// Built weapons in the pack.
fn built_weapons(app: &App) -> u32 {
    app.game()
        .unwrap()
        .player_status()
        .inventory
        .iter()
        .filter(|row| row.copy.item.crafted_gear_of().is_some())
        .map(|row| row.qty)
        .sum()
}

#[test]
fn a_workbench_hub_has_the_weapon_pages_only_once_weapon_bench_is_researched() {
    let mut app = app_at_a_workbench(81_001);
    app.handle_key(GameKey::Char('c'));
    assert!(!held_beside(&app).pages.contains(&StructurePage::Weapon));
    let mut app = forge_app(81_002);
    app.handle_key(GameKey::Char('c'));
    let pages = &held_beside(&app).pages;
    for page in [StructurePage::Weapon, StructurePage::Salvage] {
        assert!(pages.contains(&page), "{page:?} in {pages:?}");
    }
    let titles: Vec<&str> = pages
        .iter()
        .map(|p| crate::app::structure_hub::structure_page(*p).title)
        .collect();
    assert!(titles.contains(&"Build weapon"), "{titles:?}");
    assert!(!titles.contains(&"Forge") && !titles.contains(&"New design"));
}

#[test]
fn compiling_a_weapon_puts_one_in_the_pack_and_clears_the_draft() {
    let mut app = forge_app(81_003);
    open_page(&mut app, Mode::WeaponBuild);
    choose(&mut app, row_of(Category::Frame), edge());
    choose(&mut app, row_of(Category::Rider), bleed());
    assert_eq!(
        app.run.as_mut().unwrap().design_draft.parts,
        vec![edge(), bleed()]
    );

    pick_row(&mut app, DESIGN_NAME_ROW);
    assert_eq!(app.mode(), Mode::WeaponBuildName);
    type_text(&mut app, "Leaker");
    app.handle_key(GameKey::Enter);
    assert_eq!(app.mode(), Mode::WeaponBuild);

    fund(&mut app, &[edge(), bleed()]);
    pick_row(&mut app, DESIGN_COMPILE_ROW);
    assert_eq!(app.status_line, None);
    assert!(
        app.run.as_mut().unwrap().design_draft.parts.is_empty(),
        "the draft resets"
    );
    assert_eq!(
        app.run.as_mut().unwrap().design_draft.row,
        DESIGN_COMPILE_ROW
    );
    assert_eq!(built_weapons(&app), 1);
}

#[test]
fn a_refused_compile_keeps_the_draft_and_says_why() {
    let mut app = forge_app(81_014);
    open_page(&mut app, Mode::WeaponBuild);
    app.run.as_mut().unwrap().design_draft.parts = vec![edge()];
    pick_row(&mut app, DESIGN_COMPILE_ROW);
    assert_eq!(app.status_line.as_deref(), Some("Give the design a name."));
    assert_eq!(app.run.as_mut().unwrap().design_draft.parts, vec![edge()]);
    assert_eq!(built_weapons(&app), 0);
}

#[test]
fn a_greyed_part_refuses_with_its_reason_and_the_list_stays_open() {
    let mut app = forge_app(81_005);
    let whip = WeaponPart::Frame(Frame::Launcher, Version::V1);
    let game = app.game_mut().unwrap();
    let _ = game.dev_unlock_research(&whip.node_id());
    let _ = game.dev_unlock_research(&WeaponPart::Extend.node_id());
    open_page(&mut app, Mode::WeaponBuild);
    app.run.as_mut().unwrap().design_draft.parts = vec![whip];
    // A Launcher already swings at full range, so Extend is listed but greyed.
    pick_row(&mut app, row_of(Category::Range));
    assert_eq!(app.mode(), Mode::WeaponBuildPick);
    pick_row(&mut app, 0);
    assert_eq!(app.mode(), Mode::WeaponBuildPick);
    assert!(app.status_line.as_deref().unwrap().contains("full range"));
}

#[test]
fn the_part_picker_filters_by_typing_and_esc_clears_before_leaving() {
    let mut app = forge_app(81_006);
    let lance = WeaponPart::Frame(Frame::Lance, Version::V1);
    let _ = app
        .game_mut()
        .unwrap()
        .dev_unlock_research(&lance.node_id());
    open_page(&mut app, Mode::WeaponBuild);
    pick_row(&mut app, row_of(Category::Frame));
    let all = design_pick_visible(
        app.game().unwrap(),
        &app.run.as_ref().unwrap().design_draft,
        app.filter_text(),
    )
    .len();
    type_text(&mut app, "edge");
    let visible = design_pick_visible(
        app.game().unwrap(),
        &app.run.as_ref().unwrap().design_draft,
        app.filter_text(),
    );
    assert!(!visible.is_empty() && visible.len() < all, "{visible:?}");
    app.handle_key(GameKey::Esc);
    assert_eq!(
        app.mode(),
        Mode::WeaponBuildPick,
        "first Esc clears the filter"
    );
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::WeaponBuild);
}

#[test]
fn changing_the_frame_drops_a_modifier_the_new_frame_refuses() {
    let mut app = forge_app(81_007);
    let whip = WeaponPart::Frame(Frame::Whip, Version::V1);
    let _ = app.game_mut().unwrap().dev_unlock_research(&whip.node_id());
    app.run.as_mut().unwrap().design_draft.parts = vec![edge(), WeaponPart::Extend];
    let _ = app
        .game_mut()
        .unwrap()
        .dev_unlock_research(&WeaponPart::Extend.node_id());
    // Whip already swings at the longest range, so Extend cannot stay.
    open_page(&mut app, Mode::WeaponBuild);
    choose(&mut app, row_of(Category::Frame), whip);
    assert_eq!(app.run.as_mut().unwrap().design_draft.parts, vec![whip]);
}

#[test]
fn every_refusal_has_a_plain_sentence() {
    let app = forge_app(81_011);
    let game = app.game().unwrap();
    let refusals = vec![
        GearCraftRefusal::Busy,
        GearCraftRefusal::NoWorkbench,
        GearCraftRefusal::PartNotResearched(edge()),
        GearCraftRefusal::ShortOf {
            item: ItemId::from("core_fragment"),
            need: 3,
            held: 1,
        },
        GearCraftRefusal::NameEmpty,
        GearCraftRefusal::NameTooLong { max: 24 },
        GearCraftRefusal::Fit(FitError::NoFrame),
        GearCraftRefusal::Fit(FitError::TwoFrames),
        GearCraftRefusal::Fit(FitError::CategoryTaken(Category::Rider)),
        GearCraftRefusal::Fit(FitError::OverCap { cap: 2 }),
        GearCraftRefusal::Fit(FitError::RangeAtMax(Frame::Whip)),
        GearCraftRefusal::Fit(FitError::StunRider),
        GearCraftRefusal::AffixNotKnown("honed".into()),
        GearCraftRefusal::WeaponTreeClosed,
        GearCraftRefusal::NoCopyHeld,
        GearCraftRefusal::NotSalvageable,
        GearCraftRefusal::SalvageOnly(edge()),
    ];
    for r in refusals {
        let line = gear_craft_refusal_line(game, &r);
        assert!(line.ends_with('.'), "{r:?} -> {line}");
        assert!(!line.to_lowercase().contains("tick"), "{line}");
    }
}

#[test]
fn the_salvage_page_takes_a_pack_weapon_apart() {
    let mut app = forge_app(81_012);
    open_page(&mut app, Mode::WeaponSalvage);
    assert!(app.game().unwrap().salvage_rows().is_empty());
    put_in_pack(&mut app, "ragged_edge", 1);
    assert_eq!(app.game().unwrap().salvage_rows().len(), 1);
    pick_row(&mut app, 0);
    assert_eq!(app.status_line, None);
    assert!(app.game().unwrap().salvage_rows().is_empty());
}

#[test]
fn the_weapons_research_tab_opens_from_the_research_page() {
    let mut app = forge_app(81_013);
    open_command(&mut app, "Weapon research");
    assert_eq!(app.mode(), Mode::WeaponResearch);
    leave_the_research_tree_view(&mut app);
    app.handle_key(GameKey::Esc);
    assert!(app.hub_on_rail, "Esc on the tab goes to the rail");
}

#[test]
fn leaving_a_part_list_or_the_name_field_keeps_the_highlight_on_its_row() {
    let mut app = forge_app(81_020);
    open_page(&mut app, Mode::WeaponBuild);
    choose(&mut app, row_of(Category::Frame), edge());
    let rider = row_of(Category::Rider);
    choose(&mut app, rider, bleed());
    assert_eq!(app.menu_selected, rider, "a pick comes back to its row");
    pick_row(&mut app, rider);
    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::WeaponBuild);
    assert_eq!(app.menu_selected, rider, "Esc comes back to its row");
    pick_row(&mut app, DESIGN_NAME_ROW);
    app.handle_key(GameKey::Enter);
    assert_eq!(app.menu_selected, DESIGN_NAME_ROW);
}

#[test]
fn the_design_name_field_edits_where_the_cursor_is() {
    let mut app = forge_app(81_021);
    open_page(&mut app, Mode::WeaponBuild);
    choose(&mut app, 0, edge());
    pick_row(&mut app, DESIGN_NAME_ROW);
    for _ in 0..4 {
        app.handle_key(GameKey::Left);
    }
    app.handle_key(GameKey::Right);
    app.handle_key(GameKey::Backspace);
    type_text(&mut app, "L");
    assert_eq!(app.run.as_mut().unwrap().design_draft.name.as_str(), "Ldge");
    assert_eq!(app.mode(), Mode::WeaponBuildName, "Left stays in the field");
}

#[test]
fn the_name_follows_the_frame_until_the_player_types_one() {
    let mut app = forge_app(81_021);
    let lance = WeaponPart::Frame(Frame::Lance, Version::V1);
    let _ = app
        .game_mut()
        .unwrap()
        .dev_unlock_research(&lance.node_id());
    open_page(&mut app, Mode::WeaponBuild);
    choose(&mut app, 0, edge());
    assert_eq!(app.run.as_mut().unwrap().design_draft.name.as_str(), "Edge");
    choose(&mut app, 0, lance);
    assert_eq!(
        app.run.as_mut().unwrap().design_draft.name.as_str(),
        "Lance",
        "a new Frame renames it"
    );
    pick_row(&mut app, DESIGN_NAME_ROW);
    type_text(&mut app, "r");
    app.handle_key(GameKey::Enter);
    choose(&mut app, 0, edge());
    assert_eq!(
        app.run.as_mut().unwrap().design_draft.name.as_str(),
        "Lancer",
        "a typed name stays"
    );
}
