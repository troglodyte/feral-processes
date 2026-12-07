//! Reordering the battle line from the party screen.

use super::support::*;
use crate::*;

fn roster(app: &mut App) -> Vec<feral_processes_engine::Entity> {
    app.game_mut()
        .unwrap()
        .owned_pets()
        .iter()
        .map(|p| p.entity)
        .collect()
}

#[test]
fn the_angle_keys_reorder_the_party_and_the_highlight_follows_the_member() {
    let mut app = app_with_companions_in_the_party(760, 2);
    let before = roster(&mut app);

    open_via_menu(&mut app, 'p', "Companions");
    assert_eq!(app.mode(), Mode::Companion);
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 1, "the second slot is highlighted");

    app.handle_key(GameKey::Char('<'));

    assert_eq!(
        roster(&mut app),
        vec![before[1], before[0]],
        "'<' takes the slot ahead"
    );
    assert_eq!(app.status_line, None, "the move should not be refused");
    assert_eq!(
        app.mode(),
        Mode::Companion,
        "reordering leaves the screen open to keep shuffling"
    );
    assert_eq!(
        app.menu_selected, 0,
        "the highlight rides the member it moved, so a second press keeps \
         pushing the same program rather than the one it displaced"
    );

    app.handle_key(GameKey::Char('>'));
    assert_eq!(roster(&mut app), before, "'>' puts it back");
    assert_eq!(app.menu_selected, 1);
}

#[test]
fn the_lead_member_cannot_be_pushed_off_the_front_of_the_line() {
    let mut app = app_with_companions_in_the_party(761, 2);
    let before = roster(&mut app);

    open_via_menu(&mut app, 'p', "Companions");
    app.handle_key(GameKey::Char('<'));

    assert!(
        app.status_line.is_some(),
        "the refusal is reported rather than swallowed"
    );
    assert_eq!(roster(&mut app), before, "and the order is untouched");
    assert_eq!(app.menu_selected, 0, "the highlight stays put on a refusal");
}

/// The wielded row, if any — `PetInfo::wielded` is what the `(WEP)` tag is
/// drawn from, so app-core can assert the state without a renderer.
fn wielded_row(app: &mut App) -> Option<feral_processes_engine::Entity> {
    app.game_mut()
        .unwrap()
        .owned_pets()
        .into_iter()
        .find(|p| p.wielded)
        .map(|p| p.entity)
}

#[test]
fn the_hidden_key_wields_the_highlighted_program() {
    let mut app = app_with_companions_in_the_party(770, 2);
    let before = roster(&mut app);
    open_via_menu(&mut app, 'p', "Companions");
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 1);

    app.handle_key(GameKey::Char('W'));

    assert_eq!(app.status_line, None, "the wield should not be refused");
    assert_eq!(
        wielded_row(&mut app),
        Some(before[1]),
        "the highlighted program goes in hand"
    );
    assert_eq!(
        app.mode(),
        Mode::Companion,
        "the screen stays open the way reordering does"
    );
}

#[test]
fn the_hidden_key_unwields_when_pressed_on_the_program_already_in_hand() {
    let mut app = app_with_companions_in_the_party(771, 2);
    open_via_menu(&mut app, 'p', "Companions");
    app.handle_key(GameKey::Char('W'));
    let wielded = wielded_row(&mut app).expect("the first press wields");

    // Wielding stands the program down from the party, so `owned_pets`
    // reorders — find the row it moved to rather than assuming it stayed.
    let row = app
        .game_mut()
        .unwrap()
        .owned_pets()
        .iter()
        .position(|p| p.entity == wielded)
        .unwrap();
    app.menu_selected = row;
    app.handle_key(GameKey::Char('W'));

    assert_eq!(app.status_line, None);
    assert_eq!(wielded_row(&mut app), None, "the second press puts it down");
}

#[test]
fn the_hidden_key_is_ignored_on_an_empty_roster() {
    let mut app = test_app(772);
    // Set directly: with no programs the party pages hide the row entirely,
    // so the screen is unreachable through it — which is the point. The key
    // still must not panic if the screen is somehow open on nothing.
    app.set_mode_for_test(Mode::Companion);

    app.handle_key(GameKey::Char('W'));

    assert_eq!(app.status_line, None, "no roster, nothing to say about it");
    assert_eq!(app.mode(), Mode::Companion);
}

/// The display name of the highlighted roster row.
fn name_of(app: &mut App, row: usize) -> String {
    app.game_mut().unwrap().owned_pets()[row].name.clone()
}

fn type_name(app: &mut App, text: &str) {
    for c in text.chars() {
        app.handle_key(GameKey::Char(c));
    }
}

#[test]
fn n_renames_the_highlighted_program() {
    let mut app = app_with_companions_in_the_party(770, 2);
    open_via_menu(&mut app, 'p', "Companions");
    app.handle_key(GameKey::Down);

    app.handle_key(GameKey::Char('N'));
    assert_eq!(app.mode(), Mode::RenamePet, "'N' opens the naming page");

    type_name(&mut app, "Hexed");
    app.handle_key(GameKey::Enter);

    assert_eq!(app.mode(), Mode::Companion, "Enter returns to the roster");
    // `PetInfo::name` is zone-tagged ("Hexed 1"), so match the prefix — the
    // engine's own tests pin the exact stored name; what this one is for is
    // that the key reaches it at all.
    assert!(
        name_of(&mut app, 1).starts_with("Hexed"),
        "got {:?}",
        name_of(&mut app, 1)
    );
}

#[test]
fn esc_leaves_a_rename_without_changing_the_name() {
    let mut app = app_with_companions_in_the_party(771, 2);
    open_via_menu(&mut app, 'p', "Companions");
    let before = name_of(&mut app, 0);

    app.handle_key(GameKey::Char('N'));
    type_name(&mut app, "Hexed");
    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::Companion, "Esc backs into the roster");
    assert_eq!(name_of(&mut app, 0), before, "the typed name is discarded");
    assert!(
        app.run.as_ref().unwrap().rename_input.is_empty(),
        "the buffer must not survive into the next rename"
    );
}

#[test]
fn an_empty_rename_puts_the_species_name_back() {
    let mut app = app_with_companions_in_the_party(772, 2);
    open_via_menu(&mut app, 'p', "Companions");
    let species_name = name_of(&mut app, 0);

    app.handle_key(GameKey::Char('N'));
    type_name(&mut app, "Hexed");
    app.handle_key(GameKey::Enter);
    assert!(name_of(&mut app, 0).starts_with("Hexed"));

    app.handle_key(GameKey::Char('N'));
    assert_eq!(
        app.run.as_ref().unwrap().rename_input,
        "Hexed",
        "the page opens on the name it already has, so a correction is not a retype"
    );
    for _ in 0.."Hexed".len() {
        app.handle_key(GameKey::Backspace);
    }
    app.handle_key(GameKey::Enter);

    assert_eq!(
        name_of(&mut app, 0),
        species_name,
        "clearing the field is the way back to the species name"
    );
}

// --- Party membership ----------------------------------------------------

/// Whether `entity` is standing in the active party right now.
fn in_party(app: &mut App, entity: feral_processes_engine::Entity) -> bool {
    app.game_mut()
        .unwrap()
        .owned_pets()
        .into_iter()
        .find(|p| p.entity == entity)
        .expect("the program is still owned")
        .party_slot
        .is_some()
}

#[test]
fn p_stands_the_highlighted_member_down_and_puts_it_back() {
    let mut app = app_with_companions_in_the_party(780, 2);
    // Who is in your party is decided at home now, so the fixture stands
    // where the player has to stand to decide it.
    stand_inside_the_base(&mut app);
    let before = roster(&mut app);
    open_via_menu(&mut app, 'p', "Companions");
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 1);

    app.handle_key(GameKey::Char('P'));

    assert_eq!(
        app.status_line, None,
        "standing a member down at base is never refused"
    );
    assert!(
        !in_party(&mut app, before[1]),
        "the highlighted member steps out"
    );
    assert!(
        in_party(&mut app, before[0]),
        "and the other one is left alone"
    );
    assert_eq!(
        app.mode(),
        Mode::Companion,
        "the screen stays open the way reordering does"
    );

    // Standing down reorders `owned_pets` — the party leads it — so find the
    // row it moved to rather than assuming the highlight still names it.
    let row = app
        .game_mut()
        .unwrap()
        .owned_pets()
        .iter()
        .position(|p| p.entity == before[1])
        .unwrap();
    app.menu_selected = row;
    app.handle_key(GameKey::Char('P'));

    assert_eq!(app.status_line, None, "and there is room to come back");
    assert!(
        in_party(&mut app, before[1]),
        "the second press puts it back"
    );
}

/// The whole of TODO 14: every action on this screen acts on the highlight,
/// so moving the highlight only moves it. Before this change a stray digit
/// stood a party member down on the spot.
#[test]
fn moving_the_highlight_changes_nobodys_party_membership() {
    let mut app = app_with_companions_in_the_party(781, 2);
    let before = roster(&mut app);
    open_via_menu(&mut app, 'p', "Companions");

    highlight_row(&mut app, 1);

    assert_eq!(app.menu_selected, 1, "the highlight moved");
    assert!(
        in_party(&mut app, before[0]) && in_party(&mut app, before[1]),
        "and changes nothing about who is standing in the party"
    );
}

#[test]
fn enter_does_nothing_on_the_roster() {
    let mut app = app_with_companions_in_the_party(782, 2);
    let before = roster(&mut app);
    open_via_menu(&mut app, 'p', "Companions");

    app.handle_key(GameKey::Enter);

    assert_eq!(app.menu_selected, 0, "the highlight stays put");
    assert!(
        in_party(&mut app, before[0]) && in_party(&mut app, before[1]),
        "and the party is untouched"
    );
    assert_eq!(app.mode(), Mode::Companion, "Enter is not a way out either");
    assert_eq!(app.status_line, None);
}

#[test]
fn p_is_ignored_on_an_empty_roster() {
    let mut app = test_app(783);
    // Set directly, for the reason `the_hidden_key_is_ignored_on_an_empty_
    // roster` gives: the party pages hide the row when there is nothing on it.
    app.set_mode_for_test(Mode::Companion);

    app.handle_key(GameKey::Char('P'));

    assert_eq!(app.status_line, None, "no roster, nothing to say about it");
    assert_eq!(app.mode(), Mode::Companion);
}

// --- Companion equipment -------------------------------------------------

/// Opens the roster and puts the highlight on the first program.
fn open_roster(app: &mut App) {
    open_via_menu(app, 'p', "Companions");
    assert_eq!(app.mode(), Mode::Companion);
}

fn companion_atk(app: &mut App) -> i32 {
    app.game_mut().unwrap().owned_pets()[0].atk
}

#[test]
fn e_on_the_roster_opens_the_highlighted_programs_slots_and_esc_backs_out() {
    let mut app = app_with_companions_and_cargo(770, 1, &[("overclock_core", 1)]);
    let program = roster(&mut app)[0];
    open_roster(&mut app);

    app.handle_key(GameKey::Char('E'));

    assert_eq!(app.mode(), Mode::CompanionEquip);
    assert_eq!(
        app.run.as_mut().unwrap().pending_equip_program,
        Some(program),
        "the page is about the program under the highlight"
    );

    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Companion, "Esc backs into the roster");
}

#[test]
fn picking_a_slot_opens_the_picker_for_the_program_and_esc_returns_to_its_slots() {
    let mut app = app_with_companions_and_cargo(771, 1, &[("overclock_core", 1)]);
    let program = roster(&mut app)[0];
    open_roster(&mut app);
    app.handle_key(GameKey::Char('E'));

    pick_row(&mut app, 0);

    assert_eq!(app.mode(), Mode::EquipSwap);
    assert_eq!(
        app.run.as_mut().unwrap().pending_swap_slot,
        Some(EquipmentSlot::Weapon)
    );
    assert_eq!(
        app.run.as_mut().unwrap().pending_swap_target,
        Some(program),
        "the picker has to know whose slot it is filling"
    );

    app.handle_key(GameKey::Esc);
    assert_eq!(
        app.mode(),
        Mode::CompanionEquip,
        "Esc returns where the picker was opened from, not to the inventory"
    );
    assert_eq!(
        app.run.as_mut().unwrap().pending_swap_target,
        None,
        "every exit from the picker clears the target"
    );
}

#[test]
fn choosing_a_row_equips_the_program_and_not_the_player() {
    let mut app = app_with_companions_and_cargo(772, 1, &[("overclock_core", 1)]);
    let player_atk_before = app.game().unwrap().player_status().atk;
    let companion_atk_before = companion_atk(&mut app);
    open_roster(&mut app);
    app.handle_key(GameKey::Char('E'));
    pick_row(&mut app, 0);

    pick_row(&mut app, 0);

    assert_eq!(
        companion_atk(&mut app),
        companion_atk_before + 3,
        "the weapon goes on the program"
    );
    assert_eq!(
        app.game().unwrap().player_status().atk,
        player_atk_before,
        "and not on the player"
    );
    assert_eq!(
        app.mode(),
        Mode::CompanionEquip,
        "back to the program's slots"
    );
    assert_eq!(app.run.as_mut().unwrap().pending_swap_target, None);
}

#[test]
fn the_pickers_rows_are_measured_against_the_programs_own_worn_copy() {
    // Two copies of one weapon: the program wears one, the player the other,
    // so the only thing that can make the two row sets differ is which
    // wearer the picker measured against.
    let mut app = app_with_companions_and_cargo(773, 1, &[("overclock_core", 3)]);
    let program = roster(&mut app)[0];
    let (game, player) = {
        let game = app.game_mut().unwrap();
        let player = game.player_entity();
        (game, player)
    };
    game.equip(program, &gear(&ItemId::from("overclock_core"), 0))
        .unwrap();

    let program_rows: Vec<String> =
        equip_swap_rows(app.game().unwrap(), program, EquipmentSlot::Weapon)
            .into_iter()
            .map(|r| r.label)
            .collect();
    let player_rows: Vec<String> =
        equip_swap_rows(app.game().unwrap(), player, EquipmentSlot::Weapon)
            .into_iter()
            .map(|r| r.label)
            .collect();

    assert_ne!(
        program_rows, player_rows,
        "a geared program and a bare player must not see the same rows"
    );
    assert!(
        program_rows.iter().any(|l| l.contains("Unequip")),
        "the program's picker offers to empty the slot it has filled: {program_rows:?}"
    );
    assert!(
        !player_rows.iter().any(|l| l.contains("Unequip")),
        "the player's does not, because the player is wearing nothing: {player_rows:?}"
    );
}

#[test]
fn a_slot_with_nothing_to_fit_it_reports_that_instead_of_an_empty_picker() {
    let mut app = app_with_companions_and_cargo(774, 1, &[("overclock_core", 1)]);
    open_roster(&mut app);
    app.handle_key(GameKey::Char('E'));

    // Row 2 is Armor, and the only gear in cargo is a weapon.
    pick_row(&mut app, 1);

    assert_eq!(
        app.mode(),
        Mode::CompanionEquip,
        "a dead-end picker should not open at all"
    );
    assert!(
        app.status_line
            .as_deref()
            .is_some_and(|s| s.contains("Armor")),
        "the refusal names the slot: {:?}",
        app.status_line
    );
}

/// `M` on the roster opens the sheet for the row under the highlight, and Esc
/// comes back to the roster with that row still highlighted — the roster is
/// where a player compares two programs, so reading one's numbers must not
/// cost the place they were reading from.
#[test]
fn m_reads_the_highlighted_programs_manifest_and_esc_returns_to_the_roster() {
    let mut app = app_with_companions_in_the_party(775, 2);
    let roster = roster(&mut app);
    open_roster(&mut app);
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 1, "the second program is highlighted");

    app.handle_key(GameKey::Char('M'));

    assert_eq!(app.mode(), Mode::Manifest);
    assert_eq!(
        app.run.as_ref().unwrap().pending_manifest,
        Some(roster[1]),
        "the sheet is the highlighted program's, not the first row's"
    );

    app.handle_key(GameKey::Esc);

    assert_eq!(
        app.mode(),
        Mode::Companion,
        "Esc backs into the roster rather than out to the map"
    );
    assert_eq!(
        app.menu_selected, 1,
        "and lands back on the row the sheet was opened from"
    );
}

/// Paging the sheet with ←/→ and then leaving lands the roster's highlight on
/// whoever was on screen, the same rule every list follows: the list
/// should agree with the sheet just left.
#[test]
fn paging_the_sheet_moves_the_rosters_highlight_to_match() {
    let mut app = app_with_companions_in_the_party(776, 2);
    let roster = roster(&mut app);
    open_roster(&mut app);
    app.handle_key(GameKey::Char('M'));
    assert_eq!(app.run.as_ref().unwrap().pending_manifest, Some(roster[0]));

    // The subjects are the player first, then the roster — so two steps
    // forward from the first program is the second one.
    let subjects = app.manifest_subjects();
    let from = subjects.iter().position(|&s| s == roster[0]).unwrap();
    let steps = (subjects.iter().position(|&s| s == roster[1]).unwrap() + subjects.len() - from)
        % subjects.len();
    for _ in 0..steps {
        app.handle_key(GameKey::Right);
    }
    assert_eq!(app.run.as_ref().unwrap().pending_manifest, Some(roster[1]));

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::Companion);
    assert_eq!(
        app.menu_selected, 1,
        "the highlight follows the sheet, not the row M was pressed on"
    );
}

/// The roster has no row for the player, so a sheet paged onto them leaves the
/// highlight standing where it was rather than snapping to the top. The parked
/// row is what `keeps_highlight` carries across the side trip; without it this
/// returns to row 0 and the player loses their place by reading their own
/// stats.
#[test]
fn paging_onto_the_player_leaves_the_rosters_highlight_alone() {
    let mut app = app_with_companions_in_the_party(777, 2);
    open_roster(&mut app);
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Char('M'));

    let player = app.game_mut().unwrap().manifest_subjects()[0];
    while app.run.as_ref().unwrap().pending_manifest != Some(player) {
        app.handle_key(GameKey::Right);
    }

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::Companion);
    assert_eq!(
        app.menu_selected, 1,
        "the row M was pressed on is still highlighted"
    );
}

// --- What a program remembers --------------------------------------------

/// The page is about the program **under the highlight**, so the roster is
/// opened onto a second one first: read off `owned_pets()[0]` instead, this
/// passes against a page that always shows the first program on the list.
#[test]
fn r_on_the_roster_opens_the_highlighted_programs_memories() {
    let mut app = app_with_companions_in_the_party(780, 2);
    let programs = roster(&mut app);
    open_roster(&mut app);
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 1);

    app.handle_key(GameKey::Char('R'));

    assert_eq!(app.mode(), Mode::CompanionMemories);
    assert_eq!(
        app.run.as_mut().unwrap().pending_memory_program,
        Some(programs[1])
    );
}

/// Esc backs into the roster and leaves the highlight where it was — the
/// page never moved it, and the row the player was reading down the list is
/// what they come back to.
#[test]
fn esc_backs_out_of_the_memories_page_and_keeps_the_highlight() {
    let mut app = app_with_companions_in_the_party(781, 2);
    open_roster(&mut app);
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Char('R'));

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::Companion);
    assert_eq!(
        app.run.as_mut().unwrap().pending_memory_program,
        None,
        "the subject is released"
    );
    assert_eq!(app.menu_selected, 1, "and the roster is where it was left");
}

/// The page scrolls with the highlight, so the roster's row is parked while
/// it does and comes back on Esc: a page that left the scroll position in
/// `menu_selected` would drop the player on the wrong program.
#[test]
fn the_memories_page_scrolls_without_losing_the_rosters_row() {
    let mut app = app_with_remembering_companions(782, 2);
    open_roster(&mut app);
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Char('R'));
    assert_eq!(app.menu_selected, 0, "the page starts at the top");

    let rows = {
        let game = app.game().unwrap();
        game.memory_report(app.run.as_ref().unwrap().pending_memory_program.unwrap())
            .len()
    };
    assert!(
        rows >= 3,
        "precondition: room to scroll off row 0 and row 1"
    );
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Down);
    assert_eq!(
        app.menu_selected, 2,
        "the page scrolled to a row of its own"
    );

    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Companion);
    assert_eq!(app.menu_selected, 1, "the roster's row, not the page's");
}

/// `R` with the highlight past the end of the roster has no program to be
/// about, and must leave the mode alone rather than open a page with no
/// subject. Reached by writing the highlight rather than by emptying the
/// roster: with nobody owned the party pages do not offer the row at all,
/// so there is no way in to test from.
#[test]
fn r_with_the_highlight_past_the_roster_opens_nothing() {
    let mut app = app_with_companions_in_the_party(782, 1);
    open_roster(&mut app);
    app.menu_selected = 9;

    app.handle_key(GameKey::Char('R'));

    assert_eq!(app.mode(), Mode::Companion);
    assert_eq!(app.run.as_mut().unwrap().pending_memory_program, None);
}

/// The two subjects are independent — `GearInspect`'s rule, at the one place
/// two pages off the same roster could have shared a field. Sharing one, the
/// second key opened the first page's subject and neither failed to compile.
#[test]
fn the_memories_page_and_the_gear_page_hold_separate_subjects() {
    let mut app = app_with_companions_in_the_party(783, 2);
    let programs = roster(&mut app);
    open_roster(&mut app);

    app.handle_key(GameKey::Char('E'));
    assert_eq!(
        app.run.as_mut().unwrap().pending_equip_program,
        Some(programs[0])
    );
    assert_eq!(
        app.run.as_mut().unwrap().pending_memory_program,
        None,
        "gear sets only its own"
    );
    app.handle_key(GameKey::Esc);

    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Char('R'));
    assert_eq!(
        app.run.as_mut().unwrap().pending_memory_program,
        Some(programs[1])
    );
    assert_eq!(
        app.run.as_mut().unwrap().pending_equip_program,
        None,
        "and the gear page's subject was released by its own Esc"
    );
}

/// `R` on a program's manifest opens that program's memories — the MEMORIES
/// box there names two, and this page is where the rest are read — and Esc
/// comes back to the sheet rather than out to the roster, with the row the
/// roster parked on the sheet still where it was.
#[test]
fn r_on_a_manifest_opens_its_memories_and_esc_returns_to_the_sheet() {
    let mut app = app_with_companions_in_the_party(784, 2);
    let programs = roster(&mut app);
    open_roster(&mut app);
    app.handle_key(GameKey::Down);
    app.handle_key(GameKey::Char('M'));
    assert_eq!(app.mode(), Mode::Manifest);

    app.handle_key(GameKey::Char('R'));
    assert_eq!(app.mode(), Mode::CompanionMemories);
    assert_eq!(
        app.run.as_mut().unwrap().pending_memory_program,
        Some(programs[1])
    );

    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Manifest, "back to the sheet it came from");
    assert_eq!(
        app.run.as_ref().unwrap().pending_manifest,
        Some(programs[1])
    );
    assert_eq!(
        app.run.as_mut().unwrap().pending_memory_program,
        None,
        "the subject is released"
    );

    app.handle_key(GameKey::Esc);
    assert_eq!(app.mode(), Mode::Companion);
    assert_eq!(app.menu_selected, 1, "the roster row survived the trip");
}

/// The player carries no memories, so `R` on their own sheet has no page to
/// open — and says so rather than swallowing the press.
#[test]
fn r_on_the_players_manifest_is_refused() {
    let mut app = app_with_companions_in_the_party(785, 1);
    app.run.as_mut().unwrap().pending_manifest = Some(app.game().unwrap().player_entity());
    app.run.as_mut().unwrap().manifest_origin = ManifestOrigin::Map;
    app.set_mode_for_test(Mode::Manifest);

    app.handle_key(GameKey::Char('R'));

    assert_eq!(app.mode(), Mode::Manifest);
    assert_eq!(app.run.as_mut().unwrap().pending_memory_program, None);
    assert!(app.status_line.is_some(), "the refusal is a sentence");
}

/// `U` on the roster empties every slot the highlighted program has filled,
/// in one press, with the gear landing back in your cargo — the same three
/// removals `E` and the picker already offer, without the three trips.
#[test]
fn u_takes_every_piece_of_gear_off_the_highlighted_program() {
    let worn = ["overclock_core", "scrap_ward", "probe_service"];
    let mut app = app_with_companions_and_cargo(
        780,
        1,
        &[
            ("overclock_core", 1),
            ("scrap_ward", 1),
            ("probe_service", 1),
        ],
    );
    let program = roster(&mut app)[0];
    {
        let game = app.game_mut().unwrap();
        for item in worn {
            game.equip(program, &gear(&ItemId::from(item), 0)).unwrap();
        }
    }
    let atk_before = companion_atk(&mut app);
    open_roster(&mut app);

    app.handle_key(GameKey::Char('U'));

    let game = app.game().unwrap();
    for slot in EquipmentSlot::ALL {
        assert!(
            game.worn(program, slot).is_none(),
            "{slot:?} should be empty"
        );
    }
    for item in worn {
        assert_eq!(
            game.banked(&ItemId::from(item)),
            1,
            "{item} is back in cargo"
        );
    }
    assert_ne!(
        companion_atk(&mut app),
        atk_before,
        "the weapon's bonus comes off with it"
    );
    assert_eq!(app.mode(), Mode::Companion, "the roster stays open");
}

/// The key acts on the highlight, like every other key on this screen.
#[test]
fn u_leaves_the_programs_it_is_not_highlighting_dressed() {
    let mut app = app_with_companions_and_cargo(781, 2, &[("overclock_core", 2)]);
    let programs = roster(&mut app);
    {
        let game = app.game_mut().unwrap();
        for program in &programs {
            game.equip(*program, &gear(&ItemId::from("overclock_core"), 0))
                .unwrap();
        }
    }
    open_roster(&mut app);
    app.handle_key(GameKey::Down);
    assert_eq!(app.menu_selected, 1);

    app.handle_key(GameKey::Char('U'));

    let game = app.game().unwrap();
    assert!(
        game.worn(programs[1], EquipmentSlot::Weapon).is_none(),
        "the highlighted program is stripped"
    );
    assert!(
        game.worn(programs[0], EquipmentSlot::Weapon).is_some(),
        "and the one above it is not"
    );
}

/// A program wearing nothing is the one case with something to say: an empty
/// slot is refused silently, so three of them produce no line anywhere and
/// the key reads as broken.
#[test]
fn u_on_a_bare_program_says_so_rather_than_going_quiet() {
    let mut app = app_with_companions_and_cargo(782, 1, &[]);
    open_roster(&mut app);

    app.handle_key(GameKey::Char('U'));

    assert!(
        app.status_line.is_some(),
        "a bare program's refusal reaches the status line"
    );
}

/// The roster screen itself stays reachable everywhere — gear, memories and
/// the manifest are worth reading four frames down — and it is the *verb*
/// that refuses. A row that simply vanished would take all of that with it
/// and tell the player nothing.
#[test]
fn standing_a_member_down_underground_refuses_onto_the_status_line() {
    let mut app = app_with_companions_in_the_party(781, 2);
    go_underground(&mut app);
    let before = roster(&mut app);
    open_via_menu(&mut app, 'p', "Companions");
    assert_eq!(
        app.mode(),
        Mode::Companion,
        "the roster is still readable down here"
    );

    app.handle_key(GameKey::Char('P'));

    assert!(
        app.status_line.is_some(),
        "the refusal has to be said, not silently swallowed"
    );
    assert!(
        in_party(&mut app, before[0]) && in_party(&mut app, before[1]),
        "and the party is untouched"
    );
}

#[test]
fn capital_a_on_a_programs_slots_autofits_that_program() {
    let mut app = app_with_companions_and_cargo(773, 1, &[("overclock_core", 1)]);
    let player_atk_before = app.game().unwrap().player_status().atk;
    let companion_atk_before = companion_atk(&mut app);
    open_roster(&mut app);
    app.handle_key(GameKey::Char('E'));

    app.handle_key(GameKey::Char('A'));

    assert_eq!(companion_atk(&mut app), companion_atk_before + 3);
    assert_eq!(
        app.game().unwrap().player_status().atk,
        player_atk_before,
        "the program is fitted, not the player"
    );
    assert_eq!(
        app.mode(),
        Mode::CompanionEquip,
        "A is not read as a row pick"
    );
}

#[test]
fn an_autofit_refusal_reaches_the_status_line() {
    let mut app = app_with_companions_and_cargo(774, 1, &[("overclock_core", 1)]);
    open_roster(&mut app);
    app.handle_key(GameKey::Char('E'));
    // A wearer the player does not own: `check_wearer` refuses it.
    app.run.as_mut().unwrap().pending_equip_program =
        Some(feral_processes_engine::Entity::PLACEHOLDER);

    app.handle_key(GameKey::Char('A'));

    assert!(
        app.status_line
            .as_deref()
            .is_some_and(|s| s.contains("programs you own")),
        "{:?}",
        app.status_line
    );
}
