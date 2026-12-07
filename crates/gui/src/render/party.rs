//! The companion roster and the three-page fusion flow.

use super::inventory::equipped_row;
use super::popup::*;
use super::*;
use feral_processes_app_core::{FuseScreen, ProgramRole};

/// The roster's keys, as the hub's keybar names them.
///
/// **They deliberately say nothing about wielding a program as a weapon.**
/// That command is an easter egg: it is reachable, it changes the run, and
/// nothing in the game's text points at it. Kept as a table so
/// `the_companion_screen_never_advertises_the_hidden_key` can read it -- a
/// later helpful edit then fails a test rather than quietly spoiling it.
/// It also cannot name the slot a wielded program fills, because that word
/// starts with the capital letter the census forbids anywhere in the table.
///
/// `U` sits beside `E` because it is that same errand run backwards, and it
/// has to be named: the picker's own `(Unequip)` row is a keypress and a slot
/// choice away and only ever empties the one slot, so a player who never
/// finds this key never learns the screen can undress a program in one press
/// at all. `P` is the one thing this screen is *for*: since Enter does not
/// toggle membership, nothing else points at the key.
pub(super) const ROSTER_KEYS: [(&str, &str); 7] = [
    ("P", "party"),
    ("< >", "order"),
    ("N", "rename"),
    ("E", "gear"),
    ("U", "strip gear"),
    ("M", "manifest"),
    ("R", "memories"),
];

/// The line over the roster. The front slot's cost is the one rule the keys
/// cannot carry.
fn roster_note() -> String {
    format!("Up to {MAX_PARTY_SIZE} programs fight beside you; the front slot draws the most fire.")
}

/// One program's three equipment slots — the same three rows the inventory
/// leads with, through the same formatter, for a program rather than for the
/// player.
///
/// The decompiler line is a standing note rather than a per-item warning:
/// ten shipped items carry the stat, `components::Decompiler` is player-only,
/// and a program simply never attempts a capture. Saying so once here is
/// what keeps that from being something a player discovers by wasting a
/// module on it.
pub(super) fn draw_companion_equip(
    game: &mut Game,
    program: Option<Entity>,
    selected: usize,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let name = program.and_then(|p| {
        game.owned_pets()
            .into_iter()
            .find(|row| row.entity == p)
            .map(|row| row.name)
    });
    let (Some(program), Some(name)) = (program, name) else {
        draw_popup(
            "Program gear",
            PopupSize::Small,
            &[text_row("That program is gone.")],
            refusal,
            painter,
            m,
        );
        return;
    };
    let mut rows = vec![
        Row::TextColored(format!("{name}'s gear"), CYAN),
        text_row("Gear comes out of your cargo and goes back to it."),
        text_row("A Decompiler bonus does nothing on a program - only you attempt a capture."),
        text_row(""),
    ];
    for (i, slot) in EquipmentSlot::ALL.into_iter().enumerate() {
        rows.push(equipped_row(
            slot,
            game.worn(program, slot),
            i == selected,
            game,
        ));
    }
    rows.push(text_row(""));
    rows.push(text_row(key_hints(&[
        "Enter swap or unequip",
        "[A] autofit",
        "[I] inspect",
        "Esc back",
    ])));
    draw_popup("Program gear", PopupSize::Large, &rows, refusal, painter, m);
}

/// What one program remembers — `R` from the roster.
///
/// **Every figure comes out of `Game::memory_report` and `Game::morale`**,
/// `draw_gear_inspect`'s rule: a renderer that weighed a memory itself would
/// be the fourth screen in this repo to keep a private copy of a formula the
/// engine already owns, and the subject of a row cannot be named here at all
/// — a species needs `SpeciesDb` and a destroyed program needs the name the
/// record captured when it was written.
///
/// **The page scrolls the way the history screen does**: its entries are
/// `Row::Item` rows, which `draw_popup` pages, and the highlight is the
/// scroll position (`App::handle_companion_memories_key`, Up/Down), not a
/// selection. A full store plus every thought at once is taller than the
/// popup at the tightest window, so `the_tallest_memory_page_is_reachable`
/// holds that the last row can be scrolled to.
pub(super) fn draw_companion_memories(
    game: &mut Game,
    program: Option<Entity>,
    selected: usize,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let name = program.and_then(|p| {
        game.owned_pets()
            .into_iter()
            .find(|row| row.entity == p)
            .map(|row| row.name)
    });
    let (Some(program), Some(name)) = (program, name) else {
        draw_popup(
            "Memories",
            PopupSize::Small,
            &[text_row("That program is gone.")],
            refusal,
            painter,
            m,
        );
        return;
    };
    let rows = memory_page_rows(
        &name,
        game.morale(program),
        &game.memory_report(program),
        selected,
    );
    draw_popup("Memories", PopupSize::Large, &rows, refusal, painter, m);
}

/// The page's rows, out of the two engine calls above rather than out of a
/// `Game` — the split `fuse_candidate_rows` makes, and for its reason: the
/// height and width censuses have to measure the page at its **worst** case,
/// and a store holding `MEMORY_CAP_PER_PROGRAM` of the widest shipped def is
/// a state a fixture can state and a `Game` would have to be played into.
pub(super) fn memory_page_rows(
    name: &str,
    morale: f32,
    entries: &[MemoryRow],
    selected: usize,
) -> Vec<Row> {
    let mut rows = vec![
        Row::TextColored(format!("{name}'s memories"), CYAN),
        // The one derived figure the whole store adds up to, and the reason
        // the page has a header at all. Coloured by sign rather than by
        // band: what a player wants off a glance is whether this program is
        // carrying more scar than bond, and the hue is a claim about
        // direction, which is all a signed sum supports.
        //
        // **"Mood", and the same word the manifest's box uses**, with the
        // same band from the same `views::morale_band` call. This page said
        // "Morale" and the sheet would have said "Mood" — one number under
        // two names on two screens reads as two different numbers, which is
        // the drift this repo has already paid for four times. The word the
        // player sees is "Mood"; `Game::morale` keeps its name, because the
        // engine's vocabulary is not the screen's.
        Row::TextColored(
            format!("Mood {} ({})", morale_band(morale), strength(morale)),
            morale_color(morale),
        ),
        text_row(""),
    ];

    if entries.is_empty() {
        // Also what an install with `assets/memories/` deleted draws, which
        // is the supported way to play without this feature at all.
        rows.push(text_row("Nothing has happened to this one yet."));
    }
    // The blurb is a property of the *kind*, so it is said once and the
    // repeats are left bare: a store holds several entries of one def — three
    // corners of the base that strand a worker, four species that have nearly
    // ended it — and printing one sentence of flavour verbatim four times down
    // a page is worse than not printing it at all. Rows arrive strongest
    // first, so the copy that keeps it is the one that characterises the
    // program.
    let mut said: Vec<&str> = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        let subject = match &entry.subject {
            Some(subject) => format!("{} — {subject}", entry.name),
            None => entry.name.clone(),
        };
        let head = format!("{subject}  ({}, {})", strength(entry.intensity), entry.age);
        let line = if said.contains(&entry.name.as_str()) {
            head
        } else {
            said.push(&entry.name);
            format!("{head}  {}", entry.blurb)
        };
        rows.push(annotated_item_row(
            line,
            None,
            i == selected,
            morale_color(entry.intensity),
        ));
    }

    rows.push(text_row(""));
    rows.push(text_row(key_hints(&["Up/Down scroll", "Esc back"])));
    rows
}

/// Grudge, bond, or neither. `TEXT` at zero rather than a third hue: a
/// program with nothing to say about anything is not a state worth a colour.
fn morale_color(value: f32) -> Color {
    if value > 0.0 {
        GREEN
    } else if value < 0.0 {
        RED
    } else {
        TEXT
    }
}

/// A memory's weight, as the row prints it: signed, so a bond and a grudge
/// of the same size are visibly opposite, and rounded to whole points —
/// the fractional part is decay, which the age beside it already says.
///
/// Rounded *before* formatting, and `+ 0.0` after: a small grudge rounds to
/// `-0.0`, which `{:+.0}` prints as "-0" — a sign on nothing. Adding zero
/// is IEEE's way to turn `-0.0` into `+0.0` and changes no other value.
/// Shared with the manifest's MEMORIES box, whose Mood line is the case
/// that showed it.
pub(super) fn strength(intensity: f32) -> String {
    format!("{:+.0}", intensity.round() + 0.0)
}

/// One program's lines on the roster: the identity and stats, then whichever
/// of its six optional tags still fit, the rest shed onto indented
/// continuations by `wrapped_row_lines`.
///
/// The `w|a|m` loadout cell sits directly after the stats and ahead of every
/// optional tag, so it holds one column down the list: quality, fusion depth,
/// the wield mark and the activity all come and go per row, and a cell placed
/// after any of them would only line up with rows carrying the same ones.
/// That is also why the head ends there and the tags are handed over as
/// separate segments: the shed has to fall on a boundary between two tags,
/// and the head is exactly the part every row carries.
///
/// Six tags at their widest run a roster row 382px past a `PopupSize::Large`
/// body, and nothing clamps a row horizontally — so before this the tail ran
/// off the right edge, taking the activity and CRITICAL with it. Those are
/// the two tags the list is most often being read for, which is why the fix
/// wraps rather than chopping: a chop deletes exactly them.
fn companion_row_lines(p: &PetInfo, extra: &[String], columns: usize) -> Vec<String> {
    let slot = p
        .party_slot
        .map(|s| format!("#{} ", s + 1))
        .unwrap_or_default();
    let head = format!(
        "{slot}{} Lv{} - HP {}/{}  ATK {}  MIT {}%  PWR {}  {}",
        p.name, p.level, p.hp, p.max_hp, p.atk, p.mitigation, p.power, p.gear,
    );
    let tags = [
        p.quality
            .as_ref()
            .map(|q| format!(" [{q}]"))
            .unwrap_or_default(),
        fusion_tag(p.fusions),
        if p.wielded { " (WEP)" } else { "" }.to_string(),
        activity_tag(&p.activity),
        if hp_critical(p.hp, p.max_hp) {
            " - CRITICAL"
        } else {
            ""
        }
        .to_string(),
        // Appended after the existing five, so they are the first to shed —
        // and two separate tags rather than one, so `wrapped_row_lines` can
        // put one on a continuation without dragging the other with it.
        p.assembly
            .as_ref()
            .map(|a| format!(" [Assembly: {a}]"))
            .unwrap_or_default(),
        p.extraction
            .as_ref()
            .map(|e| format!(" [Extraction: {e}]"))
            .unwrap_or_default(),
    ];
    let tags: Vec<String> = tags.into_iter().chain(extra.iter().cloned()).collect();
    wrapped_row_lines_within(head, &tags, columns)
}

/// What a run of one role is called on the roster.
///
/// Exhaustive on `ProgramRole`, `cell_mark`'s rule: a fifth role reaching a
/// fallback here would be listed under whichever heading sorted in front of
/// it. `Wielded` is named because the heading only ever appears for a player
/// who has already found the key — the easter egg is the key, and it is
/// `ROSTER_KEYS` that is held to never printing it.
fn role_heading(role: ProgramRole) -> &'static str {
    match role {
        ProgramRole::InParty => "In your party",
        ProgramRole::Wielded => "Carried as your weapon",
        ProgramRole::Sortie => "Away on a sortie",
        ProgramRole::Outpost => "Posted at an outpost",
        ProgramRole::UnderStudy => "Under study",
        ProgramRole::Jailed => "Held in a Holding Cell",
        ProgramRole::Siphoned => "Held in Power Siphon",
        ProgramRole::BaseAi => "Base AI",
        ProgramRole::Visiting => "Visiting the bay",
        ProgramRole::Staff => "Bench",
    }
}

/// The roster proper: a heading per run of one role, then that role's
/// programs.
///
/// `Game::owned_pets` is already sorted into a run per `ProgramRole`, so the
/// heading is emitted **on the change** rather than counted up front —
/// `draw_caravan`'s rule, and for its reason: a run of one still gets its
/// heading and the list needs no second walk. They are `Row::TextColored`,
/// so `i` — which is what app-core's pick indexes through — never sees them.
///
/// Split out of `draw_companion_menu` so the grouping is measurable without
/// a window; the drawing half needs a `Game` and this half does not.
///
/// `pub(super)` because the build-program picker draws the same list: that
/// screen spends a program off this roster, so it has to show the same stat
/// line, the same tier colours and the same CRITICAL warning the roster
/// does. A second row format for the one keypress that *deletes* a program
/// would be the place the two drifted.
pub(super) fn companion_page_rows(pets: &[PetInfo], selected: usize, columns: usize) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut run: Option<ProgramRole> = None;
    for (i, p) in pets.iter().enumerate() {
        if run != Some(p.role) {
            rows.push(Row::TextColored(role_heading(p.role).to_string(), TEXT));
            run = Some(p.role);
        }
        if p.role == ProgramRole::Staff {
            rows.push(bench_row(p, i == selected));
        } else {
            rows.extend(companion_rows(p, i == selected, &[], columns));
        }
    }
    rows
}

/// A base-staff program on the roster: one line, no detail. The jobs and
/// potentials that fill its full rows are on the Status and Staff pages;
/// here the bench is only for choosing who joins the party.
fn bench_row(p: &PetInfo, selected: bool) -> Row {
    let text = format!("{} Lv{}  HP {}/{}", p.name, p.level, p.hp, p.max_hp);
    let row = if hp_critical(p.hp, p.max_hp) {
        critical_item_row(text, selected)
    } else {
        tier_row(text, selected, p.fusions, p.rarity)
    };
    with_icon(row, p.glyph, glyph_color(p.color))
}

/// One program's rows in the roster's own format — the identity line and its
/// shed continuations — with `extra` tags appended after the roster's own.
///
/// Split out of `companion_page_rows` for the build picker, which draws the
/// same rows but **no headings**: that list is sorted best-first by the roll
/// the build reads, so it interleaves roles and a heading emitted on the
/// change would fire repeatedly and mean nothing. What the headings carried —
/// "spending this also empties a job" — stays on the row as `PetInfo::
/// activity`, which is one of the tags already.
pub(super) fn companion_rows(
    p: &PetInfo,
    selected: bool,
    extra: &[String],
    columns: usize,
) -> Vec<Row> {
    let mut rows = Vec::new();
    // No row colour of its own: `fusion_row` already loses to CRITICAL
    // below, and a third meaning on that axis makes all three unreadable.
    let critical = hp_critical(p.hp, p.max_hp);
    // CRITICAL outranks both the fusion colour and the rare tier: one is
    // a state to act on this turn, the others are permanent properties
    // to read at leisure. `tier_color` settles those two against each
    // other, so this only has to know about the loud one.
    let colored = |text: String, selected: bool| {
        if critical {
            critical_item_row(text, selected)
        } else {
            tier_row(text, selected, p.fusions, p.rarity)
        }
    };
    let mut lines = companion_row_lines(p, extra, columns).into_iter();
    let head = lines
        .next()
        .expect("companion_row_lines always emits the identity row");
    rows.push(with_icon(
        colored(head, selected),
        p.glyph,
        glyph_color(p.color),
    ));
    // A continuation carries this row's own tail rather than a second
    // kind of information, so it keeps the row's colour instead of the
    // dim the fuse picker gives a candidate's routines. Only the head is
    // ever `selected`: the highlight belongs on the line carrying the
    // row's name, and the popup's scroll anchor is the first selected
    // `Item`, so these cannot disturb it.
    for line in lines {
        rows.push(as_detail(colored(line, false)));
    }
    rows
}

/// The Manifests page: what Enter on its rail entry opens. Hand-wrapped
/// into short lines, `options_page_rows`' reason.
pub(super) fn manifest_intro_rows() -> Vec<Row> {
    vec![
        text_row(""),
        text_row("The full stat sheet for you and every program"),
        text_row("you own: fight, skills, gear and history."),
        text_row(""),
        text_row("Left and Right page between subjects; Tab"),
        text_row("turns to the other faces of the sheet."),
    ]
}

/// The Companions page: the note, then the roster. Its keys live on the
/// hub's keybar, not in a footer here.
pub(super) fn roster_rows(game: &mut Game, selected: usize) -> Vec<Row> {
    let pets = game.owned_pets();
    let mut rows = vec![text_row(roster_note())];
    if pets.is_empty() {
        rows.push(text_row("(you don't have any compiled programs yet)"));
    }
    rows.extend(companion_page_rows(&pets, selected, HUB_WRAP_COLUMNS));
    rows
}

/// A member's page: their roster row and its continuation lines as plain
/// text, since nothing on the page is picked (the member is the page's key,
/// not a highlight, so an `Item` here would claim an ordinal the cursor
/// never has).
pub(super) fn member_rows(game: &mut Game, member: Option<Entity>) -> Vec<Row> {
    let pets = game.owned_pets();
    let Some(pet) = pets.iter().find(|p| Some(p.entity) == member) else {
        return vec![text_row("That program is gone.")];
    };
    companion_rows(pet, false, &[], HUB_WRAP_COLUMNS)
        .into_iter()
        .map(|row| match row {
            Row::Item { text, color, .. } => Row::TextColored(text, color),
            other => other,
        })
        .collect()
}

/// Formats one fuse-candidate row with the full stat line a fusion
/// decision depends on.
fn fuse_candidate_label(p: &PetInfo) -> String {
    let fused = fusion_tag(p.fusions);
    let activity = activity_tag(&p.activity);
    format!(
        "{} Lv{} - HP {}/{}  ATK {}  MIT {}%  PWR {}{fused}{activity}",
        p.name, p.level, p.hp, p.max_hp, p.atk, p.mitigation, p.power
    )
}

/// One fuse candidate's lines: the stat row the highlight lands on, then the
/// routines it is carrying underneath.
///
/// Fusion derives the result's kit fresh from its species, so a candidate's
/// installed routines are exactly what picking it puts at risk — the naming
/// page says so at the end of the flow, and this is that answer while both
/// picks are still free.
///
/// They shed onto their own lines through `continuation_lines` rather than
/// joining the stat row, for the reason `craft_rows` states: `draw_row`
/// clamps a row vertically and nothing clamps it horizontally, and six slots
/// of shipped routine names run well past the popup's edge. A program
/// carrying nothing gets no line at all, which is what wrapping an empty
/// list already returns.
///
/// Returns the lines rather than drawing them so their width is measurable
/// without a window — see `the_widest_shipped_routine_kit_fits_the_fuse_picker`.
/// The stat row is always present, so a caller may take it unconditionally.
fn fuse_candidate_rows(p: &PetInfo, routines: &[String]) -> Vec<String> {
    std::iter::once(fuse_candidate_label(p))
        .chain(continuation_lines(&routines.join(", ")))
        .collect()
}

/// The names filling `program`'s routine slots, empty ones dropped. One
/// definition for both fuse pages, which have no reason to describe the same
/// program's kit two ways.
fn installed_routines(game: &Game, program: Entity) -> Vec<String> {
    game.routine_view(program)
        .into_iter()
        .filter(|s| s.ability.is_some())
        .map(|s| s.name)
        .collect()
}

/// Pushes one candidate's rows: the selectable stat row, then its routines as
/// dim unselected continuations — the same shape `draw_craft_menu` gives a
/// recipe and its cost, and for the same reason. The highlight belongs on the
/// line carrying the name, and the popup's scroll anchor is the *first*
/// selected `Item`, so these cannot disturb it.
fn push_fuse_candidate(rows: &mut Vec<Row>, game: &Game, p: &PetInfo, selected: bool) {
    let mut lines = fuse_candidate_rows(p, &installed_routines(game, p.entity)).into_iter();
    let head = lines
        .next()
        .expect("fuse_candidate_rows always emits the stat row");
    rows.push(with_icon(
        tier_row(head, selected, p.fusions, p.rarity),
        p.glyph,
        glyph_color(p.color),
    ));
    for line in lines {
        rows.push(colored_item_row(line, false, TEXT_DIM));
    }
}

pub(super) fn draw_fuse_menu(
    game: &mut Game,
    selected: usize,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let candidates = game.owned_pets();
    let mut rows = vec![text_row("Fuse which program? Pick the first of two.")];
    if candidates.is_empty() {
        rows.push(text_row("(you have no compiled programs)"));
    }
    for (i, p) in candidates.iter().enumerate() {
        push_fuse_candidate(&mut rows, game, p, i == selected);
    }
    push_key_footer(&mut rows, &["Enter choose", "Esc cancel"]);
    draw_popup("Fuse", PopupSize::Large, &rows, refusal, painter, m);
}

pub(super) fn draw_fuse_second_menu(
    game: &mut Game,
    first: Entity,
    selected: usize,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let pets = game.owned_pets();
    let first_label = pets
        .iter()
        .find(|p| p.entity == first)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "it".to_string());
    let candidates: Vec<_> = pets.into_iter().filter(|p| p.entity != first).collect();
    let mut rows = vec![text_row(format!(
        "Fuse {first_label} with which program? Both are consumed."
    ))];
    if candidates.is_empty() {
        rows.push(text_row("(you have no other compiled programs)"));
    }
    for (i, p) in candidates.iter().enumerate() {
        push_fuse_candidate(&mut rows, game, p, i == selected);
    }
    push_key_footer(&mut rows, &["Enter choose", "Esc cancel"]);
    draw_popup("Fuse", PopupSize::Large, &rows, refusal, painter, m);
}

/// Free-text naming page shown after both fuse candidates are picked.
/// Blank and Enter keeps the default species name.
pub(super) fn draw_fuse_name_menu(
    game: &mut Game,
    fuse: &FuseScreen,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let FuseScreen {
        first,
        second: Some(second),
        name: name_input,
    } = fuse
    else {
        return;
    };
    let (first, second) = (*first, *second);
    let pets = game.owned_pets();
    let label_of = |e: Entity| {
        pets.iter()
            .find(|p| p.entity == e)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "it".to_string())
    };
    let mut rows = vec![
        text_row(format!(
            "Fusing {} and {}.",
            label_of(first),
            label_of(second)
        )),
        text_row(""),
        item_row(
            format!(
                "Name it (optional, {} max): {name_input}",
                feral_processes_engine::MAX_CUSTOM_NAME_LEN
            ),
            true,
        ),
        text_row(""),
    ];
    // The result's kit is derived fresh from its species, not merged from
    // its parents' — anything installed manually on either one (research,
    // extraction, a swap) does not survive, so this is the last screen where
    // backing out with Esc still saves it.
    let losses = game.fusion_routine_losses(first, second);
    if !losses.is_empty() {
        let names: Vec<&str> = losses.iter().map(|a| a.name.as_str()).collect();
        rows.push(text_row(format!(
            "This may lose: {} (anything not innate to the result).",
            names.join(", ")
        )));
        rows.push(text_row(""));
    }
    rows.push(text_row("A blank name keeps the default."));
    rows.push(text_row(key_hints(&[
        "Type a name",
        "Enter fuse",
        "Esc back",
    ])));
    draw_popup("Fuse", PopupSize::Small, &rows, refusal, painter, m);
}

/// The rename page's two footer lines, extracted so
/// `the_rename_footer_fits_its_popup` can measure them — this page is
/// `PopupSize::Small`, which is half the window, and these are the widest
/// thing on it by a wide margin.
fn rename_help() -> [String; 2] {
    [
        "Clear the field to go back to the species name.".to_string(),
        key_hints(&["Enter confirm", "Esc cancel"]),
    ]
}

/// Free-text naming page for a program already on the roster, opened with
/// `N`. Seeded with the name it already carries, so the field is empty only
/// when the player has emptied it — which is what clears the name.
pub(super) fn draw_rename_menu(
    game: &mut Game,
    target: Option<Entity>,
    name_input: &str,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let Some(target) = target else {
        return;
    };
    let pets = game.owned_pets();
    let subject = pets
        .iter()
        .find(|p| p.entity == target)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "it".to_string());
    let mut rows = vec![
        text_row(format!("Renaming {subject}.")),
        text_row(""),
        item_row(
            format!(
                "Name ({} max): {name_input}",
                feral_processes_engine::MAX_CUSTOM_NAME_LEN
            ),
            true,
        ),
        text_row(""),
    ];
    rows.extend(rename_help().map(text_row));
    draw_popup("Rename", PopupSize::Small, &rows, refusal, painter, m);
}

/// Page one of the refactor flow: which program to upgrade.
///
/// The zone tag is already spelled into `PetInfo::name` by
/// `Game::creature_label`, which is exactly the number this screen is about —
/// so a player choosing between two programs can see which one is behind
/// without opening a manifest for each.
pub(super) fn draw_refactor(
    game: &mut Game,
    selected: usize,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let zone = game.player_status().zone;
    let programs = game.owned_pets();
    let mut rows = vec![
        text_row("Refactor which program? An upgrade is permanent and cannot be taken back off."),
        text_row(format!("You are in zone {zone}.")),
    ];
    for (i, p) in programs.iter().enumerate() {
        rows.push(with_icon(
            tier_row(
                format!(
                    "{} Lv{}{}{}",
                    p.name,
                    p.level,
                    fusion_tag(p.fusions),
                    refactor_tag(p.refactors)
                ),
                i == selected,
                p.fusions,
                p.rarity,
            ),
            p.glyph,
            glyph_color(p.color),
        ));
    }
    push_key_footer(&mut rows, &["Enter choose", "Esc cancel"]);
    draw_popup("Refactor", PopupSize::Large, &rows, refusal, painter, m);
}

/// Page two: what to spend on it.
///
/// The rows come from `Game::companion_upgrades`, which lists cargo only, so
/// this page cannot offer something the engine would then refuse for want of
/// the item. Every other refusal is about the program and lands in the status
/// line instead.
pub(super) fn draw_refactor_item(
    game: &mut Game,
    target: Option<Entity>,
    selected: usize,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let Some(target) = target else {
        return;
    };
    let subject = game
        .owned_pets()
        .into_iter()
        .find(|p| p.entity == target)
        .map(|p| (p.name, p.refactors));
    let offered = game.companion_upgrades();

    let mut rows = Vec::new();
    if let Some((name, refactors)) = &subject {
        rows.push(text_row(format!("Refactoring {name}.")));
        rows.push(text_row(format!(
            "Upgrade slots: {refactors}/{MAX_COMPANION_REFACTORS} spent. A zone rebuild costs none."
        )));
    }
    for (i, u) in offered.iter().enumerate() {
        rows.push(item_row(
            format!(
                "{}{}  x{}",
                u.name,
                if u.zone_bump { " (zone rebuild)" } else { "" },
                u.qty
            ),
            i == selected,
        ));
        rows.push(text_row(format!("    {}", u.description)));
    }
    push_key_footer(&mut rows, &["Enter choose", "Esc cancel"]);
    draw_popup("Refactor", PopupSize::Large, &rows, refusal, painter, m);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::with_painter;
    use crate::text::ui_metrics;

    /// A weight that rounds to nothing reads as unsigned nothing, never
    /// "-0" — the manifest's Mood line printed `even (-0)`.
    #[test]
    fn a_weight_that_rounds_to_zero_has_no_minus_sign() {
        assert_eq!(strength(-0.2), "+0");
        assert_eq!(strength(-0.0), "+0");
        assert_eq!(strength(-0.6), "-1");
        assert_eq!(strength(3.4), "+3");
    }

    /// One heading per run of a role, and — the thing that can silently
    /// break — the highlight on the *n*th program still lands on row `n`.
    ///
    /// The headings are `Row::TextColored` and must never touch the counter
    /// app-core's pick indexes through. Off by one, Enter renames what the
    /// row above names and nothing anywhere fails.
    #[test]
    fn the_roster_heads_each_role_without_moving_the_highlight() {
        let pet = |name: &str, role: ProgramRole| PetInfo {
            role,
            party_slot: matches!(role, ProgramRole::InParty).then_some(0),
            ..test_pet(name, "w|a|m")
        };
        // In `owned_pets`' order: the party leads, staff is what is left.
        let pets = vec![
            pet("aa", ProgramRole::InParty),
            pet("bb", ProgramRole::InParty),
            pet("cc", ProgramRole::Staff),
        ];
        let rows = companion_page_rows(&pets, 0, ROW_WRAP_COLUMNS);

        let headings: Vec<&str> = rows
            .iter()
            .filter_map(|r| match r {
                Row::TextColored(t, _) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            headings,
            vec!["In your party", "Bench"],
            "one heading per run, and never one per row"
        );

        for (k, pet) in pets.iter().enumerate() {
            let rows = companion_page_rows(&pets, k, ROW_WRAP_COLUMNS);
            let lit: Vec<&str> = rows
                .iter()
                .filter_map(|r| match r {
                    Row::Item {
                        text,
                        selected: true,
                        ..
                    } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(lit.len(), 1, "one highlighted row at {k}: {lit:?}");
            assert!(
                lit[0].contains(&pet.name),
                "a heading moved the highlight off the program it belongs to: {lit:?}"
            );
        }
    }

    fn bench_fixture() -> Vec<PetInfo> {
        let pet = |name: &str, role: ProgramRole| PetInfo {
            role,
            party_slot: matches!(role, ProgramRole::InParty).then_some(0),
            ..test_pet(name, "w|a|m")
        };
        vec![
            pet("aa", ProgramRole::InParty),
            pet("cc", ProgramRole::Staff),
            pet("dd", ProgramRole::Staff),
        ]
    }

    #[test]
    fn staff_render_as_one_bench_line_each() {
        let pets = bench_fixture();
        let rows = companion_page_rows(&pets, 0, ROW_WRAP_COLUMNS);
        let headings: Vec<&str> = rows
            .iter()
            .filter_map(|r| match r {
                Row::TextColored(t, _) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(headings, vec!["In your party", "Bench"]);
        let bench_at = rows
            .iter()
            .position(|r| matches!(r, Row::TextColored(t, _) if t == "Bench"))
            .unwrap();
        let bench = &rows[bench_at + 1..];
        assert_eq!(bench.len(), 2, "one row per bench program, no detail lines");
        for (row, name) in bench.iter().zip(["cc", "dd"]) {
            let Row::Item { text, .. } = row else {
                panic!("a bench row is an item");
            };
            assert!(text.contains(name) && text.contains("HP"), "{text}");
            for detail in ["Assembly:", "Extraction:", "potential"] {
                assert!(!text.contains(detail), "{text}");
            }
        }
    }

    #[test]
    fn bench_selection_ordinals_match_owned_pets() {
        let pets = bench_fixture();
        let rows = companion_page_rows(&pets, 2, ROW_WRAP_COLUMNS);
        let items: Vec<(&str, bool)> = rows
            .iter()
            .filter_map(|r| match r {
                Row::Item { text, selected, .. } => Some((text.as_str(), *selected)),
                _ => None,
            })
            .collect();
        assert_eq!(items.len(), pets.len(), "one Item per pet");
        assert!(items[2].1 && items[2].0.contains("dd"), "{items:?}");
        assert_eq!(items.iter().filter(|i| i.1).count(), 1);
    }

    /// The fifth role, `role_heading`'s own arm — Task 4's census that the
    /// new variant answers rather than falling into a fallback that would
    /// file it under whichever heading happened to sort in front of it.
    #[test]
    fn under_study_gets_its_own_heading_between_sortie_and_staff() {
        let pet = |name: &str, role: ProgramRole| PetInfo {
            role,
            party_slot: None,
            ..test_pet(name, "w|a|m")
        };
        let pets = vec![
            pet("aa", ProgramRole::Sortie),
            pet("bb", ProgramRole::UnderStudy),
            pet("cc", ProgramRole::Siphoned),
            pet("cd", ProgramRole::BaseAi),
            pet("dd", ProgramRole::Staff),
        ];
        let rows = companion_page_rows(&pets, 0, ROW_WRAP_COLUMNS);
        let headings: Vec<&str> = rows
            .iter()
            .filter_map(|r| match r {
                Row::TextColored(t, _) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            headings,
            vec![
                "Away on a sortie",
                "Under study",
                "Held in Power Siphon",
                "Base AI",
                "Bench"
            ],
            "the pinned run needs its own heading between the other two"
        );
    }

    /// `draw_row` clamps a row vertically and nothing clamps it
    /// horizontally, so a footer wider than its popup silently runs off the
    /// right edge. The rename page is `PopupSize::Small` — half the window,
    /// where the fusion pages that inspired it are `Large` — so its footers
    /// have meaningfully less room than they look like they do.
    #[test]
    fn the_rename_footer_fits_its_popup() {
        with_painter(|p| {
            let m = ui_metrics(900.0);
            // 0.5 is `PopupSize::Small`'s width fraction; 1440x900 is the
            // geometry `ui_metrics` is calibrated against.
            let room = 1440.0 * 0.5 - m.pad * 2.0;
            for line in rename_help() {
                let drawn = p.measure_ui_advance(&line, m.font_size);
                assert!(
                    drawn <= room,
                    "the rename footer overflows its popup by {:.0}px \
                     ({drawn:.0} drawn into {room:.0} of room):\n{line}",
                    drawn - room
                );
            }
        });
    }

    /// The refactor picker prints an upgrade item's own authored `.ron`
    /// description under each row, and those are the longest descriptions in
    /// the item set — an upgrade has to say what it does, because its
    /// magnitudes are data and there is nothing else on screen to read them
    /// off. Same hazard the rename footer above documents: nothing clamps a
    /// row horizontally, so an over-long line runs off the popup's right
    /// edge rather than wrapping.
    ///
    /// Measured against the shipped assets rather than a literal, so an
    /// author lengthening one of the eight fails this rather than shipping a
    /// line that runs off the box.
    #[test]
    fn every_upgrade_items_description_fits_the_refactor_picker() {
        // Straight off the item files rather than through a `Game`: the
        // picker lists cargo, and a census wants every shipped upgrade
        // whether or not a player is carrying it.
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let (abilities, _) =
            feral_processes_engine::abilities::AbilityDb::load_dir(&assets.join("abilities"))
                .expect("the abilities load");
        let (items, warnings) =
            feral_processes_engine::items_db::ItemDb::load_dir(&assets.join("items"), &abilities)
                .expect("the items load");
        assert!(warnings.is_empty(), "{warnings:?}");
        let described: Vec<String> = items
            .all()
            .filter(|d| d.upgrade.is_some())
            .map(|d| format!("    {}", d.description))
            .collect();
        assert!(
            described.len() >= 7,
            "the census found {} upgrade items, so it is measuring nothing",
            described.len()
        );
        with_painter(|p| {
            let m = ui_metrics(900.0);
            // 0.88 is `PopupSize::Large`'s width fraction, against the
            // 1440x900 geometry `ui_metrics` is calibrated for.
            let room = 1440.0 * 0.88 - m.pad * 2.0;
            for line in &described {
                let drawn = p.measure_ui_advance(line, m.font_size);
                assert!(
                    drawn <= room,
                    "an upgrade description overflows the picker by {:.0}px \
                     ({drawn:.0} drawn into {room:.0} of room):\n{line}",
                    drawn - room
                );
            }
        });
    }

    use super::super::test_pet as pet;

    /// The widest roster row the game can put on screen, as `(lines, why)`.
    ///
    /// Enumerated rather than reasoned about: several of the seven optional
    /// tags exclude each other (a party member's activity is "in party", a
    /// wielded program is stood down from the party), and picking the worst
    /// case by argument is how a census ends up measuring a row nobody can
    /// reach while the reachable one overflows.
    ///
    /// The ingredients are the real ceilings — `MAX_CUSTOM_NAME_LEN`,
    /// `MAX_FUSIONS`, the longest shipped structure name behind an activity,
    /// the widest quality label, `Rarity::Gold`'s "Overclocked" — because the
    /// name half is capped in characters and the UI face is monospace, so the
    /// row *is* bounded even though half of it is player-authored.
    fn widest_roster_rows(columns: usize) -> Vec<(Vec<String>, String)> {
        // 12 characters, `MAX_CUSTOM_NAME_LEN`, plus the rare tier's word in
        // front and the zone tag behind, which `creature_label` appends to a
        // custom name exactly as it does to a species name.
        let name = format!(
            "Overclocked {} 10",
            "M".repeat(feral_processes_engine::MAX_CUSTOM_NAME_LEN)
        );
        // "Below Average" and "Above Average" tie for the widest label.
        let quality = "Below Average (100%)".to_string();
        let mut out = Vec::new();
        for (slot, activity, why) in [
            (Some(0), "in party", "a front-slot party member"),
            (None, "guarding Contract Broker", "a posted guard"),
            (None, "equipped as weapon", "the wielded program"),
        ] {
            let mut p = pet(&name, "w|a|m");
            p.party_slot = slot;
            p.activity = activity.to_string();
            p.quality = Some(quality.clone());
            // The widest of the five rungs `Potential::roll_label` speaks,
            // on both axes at once — they are independent draws, so a
            // program really can be the worst at both.
            p.assembly = Some("Below Average".to_string());
            p.extraction = Some("Below Average".to_string());
            p.fusions = MAX_FUSIONS;
            p.wielded = activity == "equipped as weapon";
            // Four digits apiece: a refactored, fused, geared program's bar
            // and power both reach them, and the column is not padded.
            p.level = 6;
            p.hp = 1;
            p.max_hp = 1234;
            p.power = 1234;
            // Nothing caps attack, so it takes the same four digits the bar
            // and the power scalar do. Mitigation is capped by
            // `Game::effective_mitigation` at `MAX_MITIGATION_PERCENT`, so
            // its widest reachable reading is that constant and not a
            // guess.
            p.atk = 1234;
            p.mitigation = feral_processes_engine::tuning::MAX_MITIGATION_PERCENT;
            out.push((companion_row_lines(&p, &[], columns), why.to_string()));
        }
        out
    }

    /// Both build rolls reach the roster row, and a program with no
    /// `Potential` at all draws exactly the line it drew before — the two
    /// tags are `Option`s for `quality`'s reason.
    #[test]
    fn a_roster_row_names_both_build_rolls() {
        let mut p = pet("Testmon", "");
        let without = companion_row_lines(&p, &[], ROW_WRAP_COLUMNS).join(" ");
        assert!(
            !without.contains("Assembly") && !without.contains("Extraction"),
            "a program with no Potential drew a build tag: {without}"
        );

        p.assembly = Some("Excellent".to_string());
        p.extraction = Some("Poor".to_string());
        let with = companion_row_lines(&p, &[], ROW_WRAP_COLUMNS).join(" ");
        assert!(
            with.contains("[Assembly: Excellent]"),
            "the assembly rung is missing: {with}"
        );
        assert!(
            with.contains("[Extraction: Poor]"),
            "the extraction rung is missing: {with}"
        );
    }

    /// Nothing clamps a popup row horizontally (see `continuation_lines`), so
    /// a roster row wider than the Party popup's body runs off its right edge
    /// and takes its tail with it — the activity and CRITICAL, which are the
    /// two tags a player is most likely to be reading the list for.
    ///
    /// Measured against the real font rather than counted in characters,
    /// because `ROW_WRAP_COLUMNS` is a budget in cells and the question here
    /// is whether that budget is still the right one — a wrap that packs to
    /// 100 cells is no defence if the body only has room for 90.
    #[test]
    fn no_roster_row_overflows_its_popup() {
        with_painter(|p| {
            let m = ui_metrics(900.0);
            // 0.88 is `PopupSize::Large`'s width fraction, against the
            // 1440x900 geometry `ui_metrics` is calibrated for.
            let room = 1440.0 * 0.88 - m.pad * 2.0;
            for (lines, why) in widest_roster_rows(ROW_WRAP_COLUMNS) {
                for (i, line) in lines.iter().enumerate() {
                    // The head draws through `with_icon`, so its label carries
                    // the selection prefix *and* the glyph's reserved slot;
                    // a continuation is a plain row and reserves no slot.
                    let prefix = if i == 0 { "     " } else { "  " };
                    let drawn = p.measure_ui_advance(format!("{prefix}{line}"), m.font_size);
                    assert!(
                        drawn <= room,
                        "line {i} of the widest roster row ({why}) overflows \
                         the Party popup by {:.0}px ({drawn:.0} into {room:.0}):\n{line}",
                        drawn - room
                    );
                }
            }
        });
    }

    /// The Companions page draws in the hub's content rect, which has the rail
    /// to its left, so the popup census above proves nothing about it. Held at
    /// every supported window, with the head's icon slot included.
    #[test]
    fn no_roster_row_overflows_the_hub_content_rect() {
        let rows: Vec<Row> = widest_roster_rows(HUB_WRAP_COLUMNS)
            .into_iter()
            .flat_map(|(lines, _)| {
                lines.into_iter().enumerate().map(|(i, line)| {
                    if i == 0 {
                        with_icon(item_row(line, false), 'p', TEXT)
                    } else {
                        item_row(line, false)
                    }
                })
            })
            .collect();
        super::super::base_report::assert_rows_fit(&rows, "Companions");
    }

    /// The wrap may not silently drop a tag: a row that sheds its tail is
    /// only better than one that runs off the edge if the tail is still on
    /// screen. Asserted on the *joined* lines so it holds however the six
    /// tags happen to be distributed.
    #[test]
    fn a_wrapped_roster_row_keeps_every_tag() {
        for (lines, why) in widest_roster_rows(HUB_WRAP_COLUMNS) {
            assert!(lines.len() > 1, "{why} is the case that needs wrapping");
            let joined = lines.join(" ");
            for tag in [
                "Below Average (100%)",
                "fused 3/3 - maxed",
                "CRITICAL",
                "[Assembly: Below Average]",
                "[Extraction: Below Average]",
            ] {
                assert!(joined.contains(tag), "{why} lost {tag:?}:\n{lines:#?}");
            }
        }
    }

    /// The roster is where a program's gear is *fitted*, so it is also where
    /// the player is deciding which one to fit next — and the list is the
    /// only screen that can answer "which of these is still bare" without
    /// three keypresses per program.
    /// The roster is the screen a player compares programs on — which one
    /// goes in the party, which one gets the gear — so it carries the two
    /// figures a fight turns on and not only the two meters. `MIT` is
    /// percentage points, the same unit and the same word the fuse picker
    /// and the field-routine picker already use for it.
    #[test]
    fn a_roster_row_carries_the_combat_figures() {
        let mut p = pet("Kestrel", "w|a|m");
        p.atk = 8;
        p.mitigation = 5;
        let head = companion_row_lines(&p, &[], ROW_WRAP_COLUMNS).remove(0);
        assert!(head.contains("ATK 8"), "{head}");
        assert!(head.contains("MIT 5%"), "{head}");
    }

    #[test]
    fn a_roster_row_carries_the_loadout_cell() {
        let head = |p: &PetInfo| companion_row_lines(p, &[], ROW_WRAP_COLUMNS).remove(0);
        assert!(head(&pet("Kestrel", "w|a|m")).contains("w|a|m"));
        let bare = head(&pet("Nine", ".|.|."));
        assert!(bare.contains(".|.|."), "{bare}");
    }

    /// An ordinary program spends one line. The wrap is for the extreme row
    /// the census above measures, and a list that put every program on two
    /// lines would halve how many the popup can show to fix a row most bases
    /// never field.
    #[test]
    fn an_ordinary_roster_row_stays_on_one_line() {
        let mut p = pet("Kestrel", "w|a|m");
        p.quality = Some("Average (54%)".to_string());
        assert_eq!(companion_row_lines(&p, &[], ROW_WRAP_COLUMNS).len(), 1);
    }

    /// The cell sits ahead of the tags that come and go — quality, fusion,
    /// the wield mark, the activity — because a column that only lines up on
    /// rows carrying the same optional tags lines up nowhere.
    #[test]
    fn the_loadout_cell_precedes_the_optional_tags() {
        let mut p = pet("Kestrel", "w|.|.");
        p.quality = Some("Excellent (94%)".to_string());
        p.wielded = true;
        let row = companion_row_lines(&p, &[], ROW_WRAP_COLUMNS).join(" ");
        let cell = row.find("w|.|.").expect("the cell is drawn");
        assert!(cell < row.find("Excellent").unwrap(), "{row}");
        assert!(cell < row.find("WEP").unwrap(), "{row}");
        assert!(cell < row.find("in party").unwrap(), "{row}");
    }

    /// The gear key is the opposite of the one below: it has a screen, it
    /// costs cargo, and a player who never finds it never equips a program
    /// at all. So the help has to name it.
    #[test]
    fn the_companion_screen_names_the_gear_key() {
        assert!(
            ROSTER_KEYS.iter().any(|(key, _)| *key == "E"),
            "the roster must say which key opens a program's gear: {:?}",
            ROSTER_KEYS
        );
    }

    /// `U` is the only way to empty a program's three slots without walking
    /// the picker once per slot, and nothing on the roster hints that it
    /// exists — the gear cell reads `w|a|m` whether or not that is
    /// reversible. So the line naming it is the whole affordance.
    #[test]
    fn the_companion_screen_names_the_strip_key() {
        assert!(
            ROSTER_KEYS.iter().any(|(key, _)| *key == "U"),
            "the roster must say which key takes a program's gear back off: {:?}",
            ROSTER_KEYS
        );
    }

    /// Party membership is the one thing this screen is *for*, and since Enter
    /// does not toggle it there is nothing but this line to
    /// point at the key. A player who never finds it never fields a party.
    #[test]
    fn the_companion_screen_names_the_party_key() {
        assert!(
            ROSTER_KEYS.iter().any(|(key, _)| *key == "P"),
            "the roster must say which key stands a program in the party: {:?}",
            ROSTER_KEYS
        );
    }

    /// The manifest is the one screen that states a program's potential
    /// rolls, affinities, growth and base job — none of which the roster's own
    /// stat row carries. Reached from the Programs page's picker as well, so a
    /// player who never finds this key is not locked out of anything; what the
    /// line buys is that comparing two programs' full sheets doesn't mean
    /// backing all the way out to a menu between each one.
    #[test]
    fn the_companion_screen_names_the_manifest_key() {
        assert!(
            ROSTER_KEYS.iter().any(|(key, _)| *key == "M"),
            "the roster must say which key opens a program's manifest: {:?}",
            ROSTER_KEYS
        );
    }

    /// Fusion derives the result's kit fresh from its species, so what a
    /// candidate is carrying is exactly what picking it puts at risk. The
    /// naming page already says so; this is that answer two keypresses
    /// earlier, while both picks are still free.
    #[test]
    fn a_fuse_candidate_lists_its_routines_under_its_stat_row() {
        let lines = fuse_candidate_rows(
            &pet("Kestrel", "w|a|m"),
            &["Sandbox".to_string(), "Hyperthread Single v1.0".to_string()],
        );
        assert!(lines[0].contains("Kestrel"), "{lines:?}");
        assert!(
            !lines[0].contains("Sandbox"),
            "the stat row stays the row the eye scans: {lines:?}"
        );
        let under = lines[1..].join(" ");
        assert!(
            under.contains("Sandbox") && under.contains("Hyperthread Single v1.0"),
            "every installed routine is named underneath: {lines:?}"
        );
    }

    /// Same hazard the two censuses above document: `draw_row` clamps a row
    /// vertically and nothing clamps it horizontally. A full level curve
    /// (`ROUTINE_SLOT_CAP`) of the widest shipped routine names run
    /// well past a `PopupSize::Large` body on one line, so they have to shed
    /// onto continuation lines rather than off the right edge.
    ///
    /// Measured against the real ability set at its worst case rather than a
    /// literal, so an author naming a routine longer fails this instead of
    /// shipping a line that runs off the box.
    #[test]
    fn the_widest_shipped_routine_kit_fits_the_fuse_picker() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/abilities");
        let (db, warnings) = feral_processes_engine::abilities::AbilityDb::load_dir(&dir)
            .expect("the abilities load");
        assert!(warnings.is_empty(), "{warnings:?}");
        let mut names: Vec<String> = db.all().map(|d| d.name.clone()).collect();
        names.sort_by_key(|n| std::cmp::Reverse(n.chars().count()));
        names.truncate(feral_processes_engine::tuning::ROUTINE_SLOT_CAP as usize);
        assert!(
            names.len() > 1,
            "the census found {} routines, so it is measuring nothing",
            names.len()
        );
        let lines = fuse_candidate_rows(&pet("Kestrel", "w|a|m"), &names);
        with_painter(|p| {
            let m = ui_metrics(900.0);
            // 0.88 is `PopupSize::Large`'s width fraction, against the
            // 1440x900 geometry `ui_metrics` is calibrated for.
            let room = 1440.0 * 0.88 - m.pad * 2.0;
            for line in &lines {
                let drawn = p.measure_ui_advance(line, m.font_size);
                assert!(
                    drawn <= room,
                    "a fuse candidate's line overflows the picker by {:.0}px \
                     ({drawn:.0} drawn into {room:.0} of room):\n{line}",
                    drawn - room
                );
            }
        });
    }

    /// A `MemoryRow` differing only in the fields a test cares about.
    fn memory(name: &str, subject: Option<&str>, intensity: f32) -> MemoryRow {
        MemoryRow {
            name: name.to_string(),
            blurb: "It stayed with me.".to_string(),
            subject: subject.map(str::to_string),
            intensity,
            age: "recently".to_string(),
        }
    }

    /// The one derived figure the page exists to head itself with. Two
    /// programs with opposite stores must not draw the same header — a test
    /// that only checked a number was *present* passes against a hardcoded
    /// zero, which is exactly what a header reading `morale` off nothing
    /// would be.
    ///
    /// **The word and the number, and both out of the engine**: this page and
    /// the manifest's MEMORIES box say the same thing about the same figure,
    /// so the band comes from `views::morale_band` at both and the header is
    /// held to carrying it rather than only to carrying the digits.
    #[test]
    fn the_page_heads_itself_with_the_mood_figure() {
        let sour = memory_page_rows(
            "Kestrel",
            -14.0,
            &[memory("Mauled by", Some("Glitch"), -14.0)],
            0,
        );
        let sweet = memory_page_rows(
            "Kestrel",
            9.0,
            &[memory("Fought beside", Some("Vex"), 9.0)],
            0,
        );

        let header = |rows: &[Row]| match &rows[1] {
            Row::Text(t) | Row::TextColored(t, _) => t.clone(),
            _ => panic!("the second row is the header"),
        };
        assert_eq!(header(&sour), format!("Mood {} (-14)", morale_band(-14.0)));
        assert_eq!(header(&sweet), format!("Mood {} (+9)", morale_band(9.0)));
        let even = memory_page_rows("Kestrel", -0.2, &[], 0);
        assert_eq!(
            header(&even),
            format!("Mood {} (+0)", morale_band(-0.2)),
            "a figure that rounds to nothing carries no minus sign"
        );
        assert_ne!(
            morale_band(-14.0),
            morale_band(9.0),
            "the band has to separate these two, or the header is only a number"
        );
    }

    /// A row has to say what the memory is *about*, or two maulings by
    /// different things are one indistinguishable row repeated. The subject
    /// is the half the renderer cannot derive.
    #[test]
    fn a_row_names_its_def_and_its_subject() {
        let rows = memory_page_rows(
            "Kestrel",
            -8.0,
            &[memory("Mauled by", Some("Zero-Day"), -8.0)],
            0,
        );
        let text = joined(&rows);

        assert!(text.contains("Mauled by"), "{text}");
        assert!(text.contains("Zero-Day"), "{text}");
    }

    /// A memory about nothing in particular names the def alone. The row
    /// must not print a separator with nothing after it.
    #[test]
    fn a_subjectless_row_names_the_def_alone() {
        let rows = memory_page_rows(
            "Kestrel",
            5.0,
            &[memory("Won against the odds", None, 5.0)],
            0,
        );
        let entry = match &rows[3] {
            Row::Item { text, .. } => text.clone(),
            _ => panic!("the first entry row is an item row"),
        };

        assert!(entry.contains("Won against the odds"), "{entry}");
        assert!(
            !entry.contains(" — "),
            "an em-dash with nothing after it is a subject the row does not have: {entry}"
        );
    }

    /// `MemoryDef::blurb` is authored, censused for being non-empty, and
    /// until this page had no reader at all. Without this the field is dead
    /// content the shipped catalogue is nonetheless held to.
    #[test]
    fn the_blurb_reaches_the_page() {
        let rows = memory_page_rows(
            "Kestrel",
            5.0,
            &[memory("Won against the odds", None, 5.0)],
            0,
        );

        assert!(
            joined(&rows).contains("It stayed with me."),
            "{:?}",
            joined(&rows)
        );
    }

    /// An empty store says so. It is also what an install with
    /// `assets/memories/` deleted draws — the supported way to play without
    /// this feature — so a blank box would be the whole of what that player
    /// ever sees of this screen.
    #[test]
    fn an_empty_store_says_so_rather_than_drawing_a_blank_box() {
        let rows = memory_page_rows("Kestrel", 0.0, &[], 0);
        let text = joined(&rows);

        assert!(text.contains("Nothing has happened"), "{text}");
    }

    fn joined(rows: &[Row]) -> String {
        rows.iter()
            .map(|r| match r {
                Row::Text(t)
                | Row::TextColored(t, _)
                | Row::Detail(t, _)
                | Row::TextEntry { text: t, .. }
                | Row::Keys(t) => t.clone(),
                Row::Item { text, .. } => text.clone(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The memories page is the one thing on the roster with no other way
    /// in: it is not reachable from the Programs page, from the map, or from a
    /// manifest, so a player who never finds this key never sees the
    /// feature at all.
    #[test]
    fn the_companion_screen_names_the_memories_key() {
        assert!(
            ROSTER_KEYS.iter().any(|(key, _)| *key == "R"),
            "the roster must say which key opens a program's memories: {:?}",
            ROSTER_KEYS
        );
    }

    /// The worst page this screen can ever build, out of the **real**
    /// catalogue: `MEMORY_CAP_PER_PROGRAM` entries, each as wide as the
    /// widest shipped def and each carrying its own blurb.
    ///
    /// A census and not a fixture — the worst case is a property of the
    /// assets *and* of how the page packs them, so a def authored longer, a
    /// subject rendered longer, or a second line added per entry has to fail
    /// here rather than be caught by eye.
    ///
    /// **Every name is distinct** and two characters wider than any real
    /// one, so the blurb is never deduped away and the row measured is a
    /// little wider than one the game can build. Over-measuring is the safe
    /// direction for a fit census; deduped, this would measure eleven rows
    /// that carry no blurb at all and pass against a page that overflows.
    fn tallest_memory_page(selected: usize) -> Vec<Row> {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let (db, warnings) =
            feral_processes_engine::memories::MemoryDb::load_dir(&assets.join("memories"))
                .expect("the catalogue loads");
        assert!(warnings.is_empty(), "{warnings:?}");
        let widest = db
            .all()
            .max_by_key(|def| def.name.chars().count() + def.blurb.chars().count())
            .expect("the census must walk a real catalogue");

        let subject = widest_subject(&assets);
        let mut entries: Vec<MemoryRow> = (0
            ..feral_processes_engine::tuning::MEMORY_CAP_PER_PROGRAM)
            .map(|i| MemoryRow {
                name: format!("{}{i:02}", widest.name),
                blurb: widest.blurb.clone(),
                subject: Some(subject.clone()),
                intensity: -widest.valence.abs() * widest.strike_cap as f32,
                age: "a while ago".to_string(),
            })
            .collect();
        // Plus every situational thought at once: `Game::memory_report`
        // appends one subjectless "now" row per trigger the program is
        // under, and they coexist (a rival beside and a friend
        // beside are different neighbours).
        let (thoughts, warnings) =
            feral_processes_engine::situations::ThoughtDb::load_dir(&assets.join("thoughts"))
                .expect("the thoughts load");
        assert!(warnings.is_empty(), "{warnings:?}");
        // `assess` makes each group below exclusive, so the widest of a group
        // is the most a page can carry: the two machine thoughts, and the
        // three room bands.
        use feral_processes_engine::situations::Trigger;
        let width = |t: Trigger| {
            let def = thoughts.get(t).expect("every trigger ships a def");
            def.name.chars().count() + def.blurb.chars().count()
        };
        let groups: [&[Trigger]; 2] = [
            &[Trigger::Unpowered, Trigger::MachineRunning],
            &[Trigger::CrampedRoom, Trigger::FineRoom, Trigger::SuperbRoom],
        ];
        let widest: Vec<Trigger> = groups
            .iter()
            .map(|g| *g.iter().max_by_key(|t| width(**t)).expect("a group"))
            .collect();
        let worst = Trigger::ALL
            .into_iter()
            .filter(|t| !groups.iter().any(|g| g.contains(t)) || widest.contains(t));
        for trigger in worst {
            let def = thoughts.get(trigger).expect("every trigger ships a def");
            entries.push(MemoryRow {
                name: def.name.clone(),
                blurb: def.blurb.clone(),
                subject: None,
                intensity: -def.intensity.abs(),
                age: "now".to_string(),
            });
        }
        memory_page_rows(&subject, -99.0, &entries, selected)
    }

    /// The widest a row's subject can print, built through
    /// `Game::creature_short_label` on real tamed creatures rather than a
    /// second copy of its format.
    ///
    /// **What this checks, and what it does not.** It spawns two real
    /// companions at the widest inputs `creature_short_label` takes — a
    /// handle and a maxed `CustomName` — saves, reloads and reads each back
    /// through `owned_pets()[i].short_name`. That is `creature_short_label`
    /// itself, the formula `Game::remembered_name` (`game/memories.rs`)
    /// calls to stamp a memory's subject at write time — but this fixture
    /// never calls `remembered_name`, so it cannot catch that call site
    /// regressing to `creature_label` (the tier-and-species-prefixed form)
    /// instead. That regression is the engine's own to guard, in
    /// `tests/memories.rs`. What this census owns is purely the layout
    /// question: does the widest *string the formula can produce* still fit
    /// the page.
    ///
    /// Two candidates, not one, because the widest is no longer always the
    /// handle. A `CustomName` prints in place of the handle with no species
    /// suffix (`creature_name`), so a maxed one — `MAX_CUSTOM_NAME_LEN`
    /// (12) characters, the rename screen's own cap — plus a two-digit zone
    /// tag is three characters wider than `handle::of`'s fixed 8 plus the
    /// same zone tag. Picking the max of the two rather than asserting
    /// which one wins is what keeps this census honest if either width
    /// changes later.
    fn widest_subject(assets: &std::path::Path) -> String {
        let (abilities, _) =
            feral_processes_engine::abilities::AbilityDb::load_dir(&assets.join("abilities"))
                .expect("the abilities load");
        let (species, warnings) = feral_processes_engine::species::SpeciesDb::load_dir(
            &assets.join("species"),
            &abilities,
        )
        .expect("the species load");
        assert!(warnings.is_empty(), "{warnings:?}");
        let longest = species
            .all()
            .max_by_key(|def| def.name.chars().count())
            .expect("the census must walk a real roster");

        let seed = 901;
        let mut game = feral_processes_engine::Game::new(
            seed,
            feral_processes_engine::DifficultyMode::Forgiving,
            assets,
        )
        .expect("the shipped asset tree builds a fresh game");
        let path = crate::render::test_support::scratch_path("widest_memory_subject", seed);
        let _cleanup = crate::render::test_support::RemoveOnDrop(&path);
        game.save(&path).unwrap();

        let mut data = feral_processes_engine::save::load_from_file(&path).unwrap();
        let (px, py) = data.player.position;
        let base = feral_processes_engine::save::CreatureSave {
            sortie_index: None,
            boss: false,
            species: longest.id.clone(),
            position: (px, py),
            hp: 10,
            max_hp: 10,
            atk: 3,
            mitigation: 2,
            tamed: true,
            power: 100.0,
            level: 1,
            xp: 0,
            xp_to_next: 10,
            cronjob: None,
            party_slot: None,
            wielded: false,
            zone: 12,
            custom_name: None,
            hp_roll: 1.0,
            atk_roll: 1.0,
            def_roll: 1.0,
            growth_roll: 1.0,
            assembly_roll: 1.0,
            extraction_roll: 1.0,
            fusions: 0,
            refactors: 0,
            purchased_tiers: 0,
            ring: 0,
            talents: Vec::new(),
            bought_stats: Default::default(),
            routines: vec![feral_processes_engine::abilities::FALLBACK_ABILITY_ID.to_string()],
            field_buffs: Vec::new(),
            auto_recast: Vec::new(),
            nest_position: None,
            patrol_position: None,
            study_station: None,
            breeding_visit: None,
            outpost: None,
            siphon: None,
            jailed: None,
            pursuing: false,
            carrying: None,
            carrying_program: None,
            tidying: None,
            clearing: false,
            rarity: feral_processes_engine::components::Rarity::Prismatic,
            nemesis_grudges: 0,
            nemesis_muster_ticks: 0,
            nemesis_home: None,
            nemesis_band: None,
            equipment: Vec::new(),
            program_id: 1,
            disposition: None,
            disgruntled: None,
            disgruntled_stranded: false,
            memories: Vec::new(),
            conversations: Vec::new(),
            needs: Default::default(),
            attributes: Default::default(),
            off_shift: None,
            staff: false,
            downed: false,
            siege_cell: None,
            siege_order: None,
            besieger: false,
            stolen_from: None,
            off_duties: Vec::new(),
            skills: Vec::new(),
            staff_rank: None,
            drop_trooper: false,
            base: crate::render::test_support::tamed_base(),
            stat_points: 0,
            hold_points: false,
            generation: 0,
            breed_ready_at: 0,
        };
        // The handle candidate, and its `CustomName` counterpart — a maxed
        // rename replaces the handle outright (`creature_name`), so it is a
        // second, independent worst case rather than a wider version of the
        // first.
        let mut named = base.clone();
        named.custom_name = Some("x".repeat(feral_processes_engine::MAX_CUSTOM_NAME_LEN));
        named.program_id = 2;
        data.creatures.push(base);
        data.creatures.push(named);
        feral_processes_engine::save::save_to_file(&path, &data).unwrap();

        let mut loaded = feral_processes_engine::Game::load(&path, assets).unwrap();
        loaded
            .owned_pets()
            .iter()
            .max_by_key(|p| p.short_name.chars().count())
            .expect("both candidates were just spawned")
            .short_name
            .clone()
    }

    /// **Every row of the tallest page can be scrolled to.** The page is taller
    /// than the popup at the tightest window, so what holds it is that
    /// `popup_layout` pages its `Row::Item` entries: with the highlight on the
    /// last entry the last one is on screen, and with it on the first, the
    /// first is.
    ///
    /// Swept rather than measured at one window, for the gear page's reason:
    /// `ui_metrics` clamps the font at both ends, so below the clamp the box
    /// keeps shrinking while the line height stops and the tightest window
    /// is the smallest one. The refusal's lines are reserved, as on every
    /// page.
    #[test]
    fn the_tallest_memory_page_is_reachable() {
        let items = |rows: &[Row]| {
            rows.iter()
                .filter_map(|r| match r {
                    Row::Item { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let count = items(&tallest_memory_page(0)).len();
        assert!(count > 1, "the census must page a real store");
        for h in (600..=2160).step_by(60) {
            let m = ui_metrics(h as f32);
            for at in [0, count - 1] {
                let rows = tallest_memory_page(at);
                let all = items(&rows);
                let shown = popup_visible_items(
                    h as f32,
                    PopupSize::Large,
                    &rows,
                    Some(&"x".repeat(REFUSAL_MAX_LINES * 10)),
                    &m,
                );
                assert!(
                    shown.contains(&all[at]),
                    "entry {at} of {count} is not on screen at {h}px"
                );
            }
        }
    }

    /// The other axis, and the one nothing clamps at all: `draw_row` clips a
    /// row vertically and never horizontally, so a line past the right edge
    /// is simply lost. On this page the tail of a row is the strength and
    /// the age — the two figures the row is read for.
    #[test]
    fn no_memory_row_overflows_its_popup() {
        let rows = tallest_memory_page(0);
        with_painter(|p| {
            let m = ui_metrics(900.0);
            // 0.88 is `PopupSize::Large`'s width fraction, against the
            // 1440x900 geometry `ui_metrics` is calibrated for.
            let room = 1440.0 * 0.88 - m.pad * 2.0;
            for row in &rows {
                let line = match row {
                    Row::Text(t)
                    | Row::TextColored(t, _)
                    | Row::Detail(t, _)
                    | Row::TextEntry { text: t, .. }
                    | Row::Keys(t) => t,
                    Row::Item { text, .. } => text,
                };
                let drawn = p.measure_ui_advance(line, m.font_size);
                assert!(
                    drawn <= room,
                    "a memory row overflows the page by {:.0}px \
                     ({drawn:.0} drawn into {room:.0} of room):\n{line}",
                    drawn - room
                );
            }
        });
    }

    /// The easter-egg census. Wielding a program as your weapon is
    /// deliberately undocumented in-game, and the roster's keys are
    /// one place a well-meaning edit would give it away.
    #[test]
    fn the_companion_screen_never_advertises_the_hidden_key() {
        for (key, label) in ROSTER_KEYS {
            let line = format!("{key} {label}");
            let lower = line.to_lowercase();
            assert!(
                !lower.contains("weapon"),
                "the help must not name what the key does: {line:?}"
            );
            assert!(!lower.contains("wield"), "nor the verb for it: {line:?}");
            assert!(
                !line.contains('W'),
                "nor press the key in front of the player: {line:?}"
            );
        }
    }
}
