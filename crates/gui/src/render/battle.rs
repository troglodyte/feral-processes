//! The intrusion screen: the aligned roster table, the party bars, and
//! the pickers layered over them.

use super::bars::*;
use super::field::draw_battle_buffs;
use super::popup::*;
use super::*;
use crate::fx::{KO_STAMP_DIVISOR, PortraitReaction};
use feral_processes_engine::battle::{ActionOption, PartyCommand, SpecialOption};
use feral_processes_engine::{BattleView, ChargeTag, ImpactTarget, PortraitView, StatusTagView};

/// Where every roster row sits, keyed by what an impact names it by.
/// Worked out before either roster is drawn so a blow can land on its row
/// (and a row can be tinted) in the same frame the line is revealed.
struct RosterLayout {
    /// `Rect.y` is the row's top, one label's ascent above `bar_y`.
    groups: Vec<(ImpactTarget, Rect)>,
    party: Vec<(ImpactTarget, Rect)>,
    party_top: f32,
    /// Where the hostile block ends and the log pane begins.
    groups_end: f32,
}

impl RosterLayout {
    /// `y` is the top of the first hostile row; `log_bottom` is the line the
    /// bottom-anchored party block rests on.
    fn of(view: &BattleView, y: f32, log_bottom: f32, margin: f32, w: f32, m: &Metrics) -> Self {
        let stride = bar_row_height(m);
        let row_w = w - margin * 2.0;
        let row = |top: f32, target| {
            (
                target,
                Rect::new(
                    margin,
                    top - m.label() as f32,
                    row_w,
                    stride - m.inset + m.label() as f32,
                ),
            )
        };
        let groups: Vec<_> = view
            .groups
            .iter()
            .enumerate()
            .map(|(i, g)| row(y + i as f32 * stride, ImpactTarget::Group(g.id)))
            .collect();
        let groups_end = y + view.groups.len() as f32 * stride + m.inset;
        // Two line heights, not one: the block's title *and* its column
        // header sit above the first bar. Getting this wrong shifts the whole
        // party block, since it is bottom-anchored off this figure.
        let party_height = m.line_height * 2.0 + view.party.len() as f32 * stride + m.inset;
        let party_top = (log_bottom - party_height).max(groups_end);
        let first_party = party_top + m.line_height * 2.0;
        let party = view
            .party
            .iter()
            .enumerate()
            .map(|(i, p)| row(first_party + i as f32 * stride, ImpactTarget::Party(p.slot)))
            .collect();
        Self {
            groups,
            party,
            party_top,
            groups_end,
        }
    }
}

/// The label baseline a row's bar is drawn from.
fn row_bar_y(row: Rect, m: &Metrics) -> f32 {
    row.y + m.label() as f32
}

/// Tints a row's background under its label and bar while an impact's
/// flash is live.
fn draw_row_flash(fx: &Fx, target: ImpactTarget, row: Rect, painter: &Painter) {
    if let Some((c, alpha)) = fx.row_flash(target) {
        painter.rect(row.x, row.y, row.w, row.h, Color::new(c.r, c.g, c.b, alpha));
    }
}

/// The bar drawn at the foot of the roster once narration has finished
/// revealing and the fight is still open — every offered action, then every
/// party command, joined exactly as `draw_battle` shows them.
///
/// Extracted so `the_group_action_bar_fits_the_screen` measures what the
/// screen actually draws instead of a second copy of this line — the same
/// reason the tactical screen's `action_bar` is its own function.
pub(super) fn action_bar_line(options: &[ActionOption], party_commands: &[PartyCommand]) -> String {
    // Bare `[?]` and a two-space join: the worst-case line already filled the
    // screen, and `the_group_action_bar_fits_the_screen` is the bound.
    let mut actions: Vec<String> = vec!["[?]".to_string()];
    actions.extend(options.iter().map(|o| match &o.unavailable {
        None => o.label.clone(),
        Some(reason) => format!("{} ({reason})", o.label),
    }));
    actions.extend(party_commands.iter().map(|c| c.label.clone()));
    actions.join("  ")
}

/// One status as drawn: its tag, with the stack count only once there is
/// more than one, then the rounds left — `BLD (2)` then `PSN×3 (2)`.
pub(super) fn status_tag_text(status: &StatusTagView) -> String {
    if status.stacks > 1 {
        format!("{}×{} ({})", status.tag, status.stacks, status.remaining)
    } else {
        format!("{} ({})", status.tag, status.remaining)
    }
}

/// `status_tag_text` without the rounds left — `BLD`, `PSN×3` — for the
/// battle map, where a body's footprint has no room for the `(2)`.
pub(super) fn status_tag_compact_text(status: &StatusTagView) -> String {
    if status.stacks > 1 {
        format!("{}×{}", status.tag, status.stacks)
    } else {
        status.tag.to_string()
    }
}

/// Every status on a body in the compact form, space-separated; empty for
/// none.
pub(super) fn status_tags_compact_text(statuses: &[StatusTagView]) -> String {
    statuses
        .iter()
        .map(status_tag_compact_text)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every status on a body, space-separated; empty for none.
pub(super) fn status_tags_text(statuses: &[StatusTagView]) -> String {
    statuses
        .iter()
        .map(status_tag_text)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A charge as a roster row words it: `charging k/N → <target>`.
///
/// The hostile ledger's status cell is a fixed 13 wide, so it takes the
/// short `chg` form, which keeps the progress ahead of the truncation.
fn charge_text(tag: &ChargeTag, short: bool) -> String {
    format!(
        "{} {}/{} → {}",
        if short { "chg" } else { "charging" },
        tag.k,
        tag.n,
        tag.target
    )
}

fn status_tag(statuses: &[StatusTagView]) -> String {
    if statuses.is_empty() {
        String::new()
    } else {
        format!(" [{}]", status_tags_text(statuses))
    }
}

/// Pads `s` to exactly `width` monospace cells, truncating with `…` when it
/// overruns. Exactness is the contract, not a suggestion: the header row and
/// every roster row are assembled from these, so a cell that comes out the
/// wrong width shifts every column after it and the ledger stops lining up.
///
/// Chars, not bytes — a species name carries a zone tag and a companion name
/// is player-chosen, so either can hold multi-byte glyphs that byte slicing
/// would panic on. The UI font advances `…` exactly like every other glyph;
/// `tests/font_rasterization.rs` checks that.
///
/// `pub(super)`, like `right` below it: the buff panel (`render/field.rs`)
/// clips a routine name to a fixed column the same way a roster clips a
/// species name, and it's the same algorithm either way.
pub(super) fn cell(s: &str, width: usize) -> String {
    if s.chars().count() > width {
        s.chars()
            .take(width.saturating_sub(1))
            .chain(std::iter::once('…'))
            .collect()
    } else {
        format!("{s:<width$}")
    }
}

/// `cell`, but flushed right. Numeric columns align on their last digit so a
/// column of them can be compared by scanning down it.
pub(super) fn right(s: &str, width: usize) -> String {
    if s.chars().count() > width {
        cell(s, width)
    } else {
        format!("{s:>width$}")
    }
}

/// Column widths for both battle rosters, in monospace cells. Constants here
/// rather than in `app-core`: there is one renderer to serve, so there is
/// nothing to share them with and nothing to drift against.
const MARK_W: usize = 3;
const NAME_W: usize = 18;
/// `hp/max` is one cell, so a single `HP` header can sit over the pair.
/// Nine fits `9999/9999`; deep-zone stat scaling doubles per zone, so four
/// digits a side is already well past anything reachable.
const HP_W: usize = 9;
const STAT_W: usize = 3;
/// Widest value is `ENGAGED`.
const REACH_W: usize = 7;
/// Room for one stacked tag (`PSN×3 (2)`) — see `Game::status_tags`.
/// Anything longer clips rather than shifting DECOMP.
const STATUS_W: usize = 13;
/// `DECOMP` itself is the widest thing in the column; `100%` fits under it.
const DECOMP_W: usize = 6;
/// `100/100` is the widest thing in the column — wider than the `POWER`
/// header over it, which right-aligns inside the same seven cells. Pinned by
/// `the_power_column_holds_its_place`.
const POWER_W: usize = 7;
/// `w|a|m` — three slot marks and the two separators between them. Fixed by
/// construction, since `Game::gear_tag` holds an empty slot open with a dot.
const GEAR_W: usize = 5;
/// The one line shape both rosters and both headers are built from, so a
/// column cannot move in a row without moving in its header too.
fn roster_line(
    mark: &str,
    name: &str,
    hp: &str,
    atk: &str,
    def: &str,
    reach: &str,
    tail: &str,
) -> String {
    format!(
        "{}{} {} {} {} {} {}",
        cell(mark, MARK_W),
        cell(name, NAME_W),
        cell(hp, HP_W),
        right(atk, STAT_W),
        right(def, STAT_W),
        cell(reach, REACH_W),
        tail,
    )
}

/// The hostile roster's ragged last column is really two more fixed cells —
/// STATUS then DECOMP — so it is composed here rather than at each call site,
/// for the same reason `roster_line` exists: the header and every row are
/// built from one set of widths or they drift.
fn hostile_tail(status: &str, decomp: &str) -> String {
    format!("{} {}", cell(status, STATUS_W), right(decomp, DECOMP_W))
}

/// The party roster's counterpart: a fixed GEAR cell, a fixed POWER cell,
/// then the ragged ACTION column. Composed here for the reason `hostile_tail`
/// is — the header and every row are built from one set of widths or they
/// drift.
fn party_tail(gear: &str, power: &str, action: &str) -> String {
    format!(
        "{} {} {}",
        cell(gear, GEAR_W),
        right(power, POWER_W),
        action
    )
}

/// The party roster's NAME cell: `Game::creature_short_label` (`p.name`,
/// `game/party.rs`) with the tier trailing it as `rarity_tag`'s own text,
/// the mirror of the hostile roster's `format!("{name}{}{}", …,
/// rarity_tag(g.front_rarity))` above `draw_battle`. Extracted rather than
/// inlined at the one call site — the hostile roster's version is not —
/// because a party row's tier tag is the fix a review caught missing
/// entirely: `p.name` drawn bare, with no tag at all, is the regression
/// `a_party_roster_row_carries_its_rarity_tag` exists to catch, and it can
/// only catch a call site that forgets to call this.
fn party_name_cell(name: &str, rarity: Rarity) -> String {
    format!("{name}{}", rarity_tag(rarity))
}

/// The POWER cell: what this member has left to spend on routines, or a dash
/// for one holding no reserve at all. A dash rather than a copy of the
/// player's number, which would read as five slots drawing on one pool.
fn power_cell(power: Option<f32>, max_power: f32) -> String {
    match power {
        Some(f) => format!("{f:.0}/{max_power:.0}"),
        None => "—".to_string(),
    }
}

/// The DECOMP cell: the engine's odds against *this* group, or a dash when no
/// taming catalyst is held and there is nothing to quote. Not `0%`, which
/// would read as an allowed-but-hopeless attempt when the action isn't
/// available at all. Why it's blank belongs to the action bar, which already
/// prints the engine's own `no taming catalyst` reason — a second copy of
/// that wording here is exactly how the two would drift.
fn odds_cell(chance: Option<f32>) -> String {
    match chance {
        Some(c) => format!("{:.0}%", c * 100.0),
        None => "—".to_string(),
    }
}

/// `RANGE` because a hostile group's third column is its reach, not a
/// front/back rank the player chose.
fn hostile_header() -> String {
    roster_line(
        "   ",
        "GROUP",
        "INTEG",
        "ATK",
        "MIT",
        "RANGE",
        &hostile_tail("STATUS", "DECOMP"),
    )
}

fn party_header() -> String {
    roster_line(
        "   ",
        "NAME",
        "INTEG",
        "ATK",
        "MIT",
        "POS",
        &party_tail("GEAR", "POWER", "ACTION"),
    )
}

/// `roster_line` with the two stat columns taken as the numbers they are.
fn roster_row(
    mark: &str,
    name: &str,
    hp: &str,
    atk: i32,
    def: i32,
    reach: &str,
    tail: &str,
) -> String {
    roster_line(
        mark,
        name,
        hp,
        &atk.to_string(),
        &def.to_string(),
        reach,
        tail,
    )
}

/// What the log pane says about the narration it is not showing, or `None`
/// when it is showing all of it.
///
/// Both directions are named, and the key is named with them: what scrolled
/// off the top of this pane is gone from every screen in the game — a new
/// round replaces the range and `retain_outcomes_since_battle` deletes the
/// blow-by-blow at the end of the fight — so "there is more up there" is
/// only useful next to the way to reach it.
fn scroll_hint(pane: &BattlePane) -> Option<String> {
    match (pane.above, pane.below) {
        (0, 0) => None,
        (above, 0) => Some(format!("Up/Down — {above} more above")),
        (0, below) => Some(format!("Up/Down — {below} more below")),
        (above, below) => Some(format!("Up/Down — {above} above, {below} below")),
    }
}

pub(super) fn draw_battle(app: &mut App, fx: &mut Fx, painter: &Painter, m: &Metrics) {
    // Read before the `game` borrow below.
    let revealing = app.is_revealing();
    // A finished fight keeps this screen rather than handing off to a
    // summary page — same roster, same log pane, results scrolling into it.
    // All that changes is the bar at the bottom.
    let finished = app.mode() == Mode::BattleResult;
    // `App::battle_view`, not `Game::battle_view`: the roster steps with the
    // narration, so a bar drops as the line describing the hit lands rather
    // than a second before the player can read any of it. Once `finished`
    // it answers from the closing roster, `BattleState` being gone.
    let Some(view) = app.battle_view() else {
        return;
    };
    // Both of these hand back owned data, and both are read here rather than
    // over a borrow held for the rest of the function: `App::battle_pane`
    // below needs `&mut App`, because the pane's height is what clamps the
    // scroll and only this side knows it.
    let (buffs, party_commands) = {
        let Some(game) = app.game_mut() else { return };
        // A field buff run before the fight keeps ticking through it (see
        // `Game::active_buffs`), so the panel has to survive the transition
        // from the map screen rather than being a `Mode::Playing`-only
        // readout.
        (game.active_buffs(), game.battle_party_commands())
    };

    let w = painter.screen_w();
    // The battle screen sits straight on the window instead of inside a
    // panel, so it holds off the edges by more than panel content does.
    let margin = m.inset * 2.0;
    let mut y = margin;
    let dt = painter.delta();

    painter.ui(
        format!("Hostile programs — round {}", view.round),
        margin,
        y,
        m.font_size,
        TEXT,
    );
    y += m.line_height;
    painter.ui(hostile_header(), margin, y, m.label(), TEXT_DIM);
    y += m.line_height;

    // Before either roster is drawn, so a row's flash sits under it and a
    // blow lands on the row the same frame its line is revealed. Impacts
    // name rows by id, so this is also where a re-letter stops mattering.
    let log_bottom = painter.screen_h() - m.line_height * 2.0;
    let layout = RosterLayout::of(&view, y, log_bottom, margin, w, m);
    for (target, rect) in layout.groups.iter().chain(&layout.party) {
        fx.note_row(*target, *rect);
    }
    for impact in app.take_pending_impacts() {
        fx.land(impact);
    }

    for (g, &(target, row)) in view.groups.iter().zip(&layout.groups) {
        draw_row_flash(fx, target, row, painter);
        let bar = BarGeometry {
            x: margin,
            y: row_bar_y(row, m),
            w: row.w,
        };
        let ghost = fx.bar_ghost(target, g.front_hp, dt);
        let name = if g.count > 1 {
            format!("{} {}s", g.count, g.species_name)
        } else {
            g.species_name.clone()
        };
        // Back groups are desaturated so the reach rule is legible at a
        // glance, rather than something to infer from the log.
        let color = if !g.engaged {
            desaturate(RED)
        } else if g.is_boss {
            MAGENTA
        } else {
            RED
        };
        draw_bar(
            bar,
            &roster_row(
                &format!("{}  ", g.letter),
                // Both tags sit *after* the fixed-width name cell, so
                // neither eats into `NAME_W` or shifts the columns behind
                // it. That is why the roster carries a short tier tag
                // rather than the "Overclocked " prefix the rest of the
                // game shows — see `Game::creature_label`.
                &format!(
                    "{name}{}{}",
                    if g.is_boss { " [BOSS]" } else { "" },
                    rarity_tag(g.front_rarity),
                ),
                &format!("{}/{}", g.front_hp, g.front_max_hp),
                g.atk,
                g.mitigation,
                if g.engaged { "ENGAGED" } else { "BACK" },
                &hostile_tail(
                    // The tags are the status defs' own; this renderer
                    // defines no vocabulary of its own. `OK` rather than
                    // blank, because an empty cell in a ledger reads as
                    // missing data.
                    &match (&g.charge, g.statuses.is_empty()) {
                        (Some(tag), true) => charge_text(tag, true),
                        (Some(tag), false) => {
                            format!(
                                "{} {}",
                                charge_text(tag, true),
                                status_tags_text(&g.statuses)
                            )
                        }
                        (None, true) => "OK".to_string(),
                        (None, false) => status_tags_text(&g.statuses),
                    },
                    &odds_cell(g.decompile_chance),
                ),
            ),
            g.front_hp as f32,
            g.front_max_hp.max(1) as f32,
            BarStyle::plain(color),
            painter,
            m,
        );
        draw_ghost_band(
            bar,
            g.front_hp as f32,
            ghost.ghost,
            g.front_max_hp.max(1) as f32,
            color,
            painter,
            m,
        );
    }

    y = layout.groups_end;

    // Hostiles on top, your party on the bottom, with the log between them —
    // the two rosters read as opposing sides with the narration of what
    // passed between them in the middle. The party block is bottom-anchored
    // above the action bar so the log can take exactly the slack left over,
    // which is why its height has to be computed rather than accumulated.
    let party_top = layout.party_top;

    // The party title is drawn on its baseline at `party_top`, so its ink
    // rises a line into whatever is above; the pane stops short of it or its
    // border strikes through the title.
    let pane_bottom = (party_top - m.line_height).max(y);
    let log_height = pane_bottom - y;
    let log_w = w - margin * 2.0;
    painter.rect(margin, y, log_w, log_height, PANEL_BG);
    painter.rect_lines(margin, y, log_w, log_height, 2.0, BORDER);
    // Cut from the narration's left edge, Bard's Tale's picture window: the
    // log is the one region with slack to give, and both rosters keep the
    // full width their columns are measured against.
    let mut text_x = margin + m.inset;
    if let Some(portrait) = &view.portrait
        && let Some(side) = portrait_side(log_w, log_height, m.line_height)
    {
        let log = Rect::new(margin, y, log_w, log_height);
        let split = split_log(log, side, m);
        draw_battle_portrait(
            portrait,
            split.picture_x,
            split.picture_y,
            side,
            fx.portrait_reaction(),
            painter,
            m,
        );
        // The pane border's own weight, so the rule reads as the frame
        // continuing rather than something drawn inside it.
        painter.line(
            split.divider_x,
            y,
            split.divider_x,
            y + log_height,
            2.0,
            BORDER,
        );
        text_x = split.text_x;
    }
    // Floors at 0, not 1. On a window too short to seat both rosters this
    // pane collapses to nothing, and forcing a line into it drew narration
    // at the party block's first row — which the party header then painted
    // over.
    let capacity = ((log_height - margin) / m.line_height).max(0.0) as usize;
    // The window app-core picked, which is the tail unless the player has
    // walked it back with the arrows — see `App::battle_pane`. The capacity
    // travels *into* that call because it is derived from these pixels, and
    // it is also what bounds the scroll.
    let pane = app.battle_pane(capacity);
    draw_battle_narration(
        &pane.rows,
        text_x,
        y + margin,
        margin + log_w - text_x,
        pane_bottom,
        painter,
        m,
    );
    // Only when there is something out of sight: a pane showing the whole
    // round has nothing to say, and a hint standing there permanently would
    // be one more thing to read past on a screen that is already dense.
    if let Some(hint) = scroll_hint(&pane) {
        let width = painter.measure_ui(&hint, m.small()).width;
        painter.ui(
            &hint,
            w - margin - m.inset - width,
            pane_bottom - m.inset,
            m.small(),
            TEXT_DIM,
        );
    }
    // Anchored to the narration pane's own top-right corner and drawn over
    // it last: that pane is flavor text, not tactical data, so occasionally
    // covering a line of it costs far less than putting this over either
    // roster's HP/DECOMP columns, which is everywhere else on this screen.
    draw_battle_buffs(&buffs, w - margin, y, painter, m);

    y = party_top;
    painter.ui(
        format!("Your party — DECOMP {}", view.player_decompiler),
        margin,
        y,
        m.font_size,
        TEXT,
    );
    y += m.line_height;
    painter.ui(party_header(), margin, y, m.label(), TEXT_DIM);

    for (p, &(target, row)) in view.party.iter().zip(&layout.party) {
        draw_row_flash(fx, target, row, painter);
        let bar = BarGeometry {
            x: margin,
            y: row_bar_y(row, m),
            w: row.w,
        };
        let ghost = fx.bar_ghost(target, p.hp, dt);
        let active = view.active_slot == Some(p.slot);
        // Danger outranks the active-slot cue: the `>` prefix and the bold
        // face already mark who is acting, and nothing else on this screen
        // says "one more hit and this is gone".
        let color = if hp_critical(p.hp, p.max_hp) {
            RED
        } else if active {
            CYAN
        } else {
            GREEN
        };
        draw_bar(
            bar,
            &roster_row(
                &format!("{}{} ", if active { ">" } else { " " }, p.slot + 1),
                // The tier tag trails the name rather than prefixing it —
                // `p.name` (`Game::creature_short_label`) is already
                // `handle zone`, and clipping lands on the tag first, never
                // on the handle.
                &party_name_cell(&p.name, p.rarity),
                &format!("{}/{}", p.hp, p.max_hp),
                p.atk,
                p.mitigation,
                if p.front { "FRONT" } else { "BACK" },
                // A member's own condition rides in the ACTION column
                // rather than getting a fixed cell of its own that would be
                // empty on almost every row.
                &party_tail(
                    &p.gear,
                    &power_cell(p.power, p.max_power),
                    &format!(
                        "{}{}",
                        p.charge
                            .as_ref()
                            .map(|tag| charge_text(tag, false))
                            .or_else(|| p.planned.clone())
                            .unwrap_or_else(|| "—".to_string()),
                        status_tag(&p.statuses),
                    ),
                ),
            ),
            p.hp as f32,
            p.max_hp.max(1) as f32,
            BarStyle {
                color,
                bold: active,
            },
            painter,
            m,
        );
        draw_ghost_band(
            bar,
            p.hp as f32,
            ghost.ghost,
            p.max_hp.max(1) as f32,
            color,
            painter,
            m,
        );
    }

    // Hidden while narration is still scrolling in: a key pressed then
    // skips the reveal rather than acting, so offering either of these
    // would be advertising a key that doesn't do what it says.
    if !revealing {
        // The fight is over and the screen is being held so its results can
        // be read (see `Mode::BattleResult`), so the bar says how to leave
        // rather than offering actions there is no battle left to spend.
        let bar = if finished {
            "[any key] continue".to_string()
        } else {
            // The action bar is drawn from whatever the engine offers, never
            // from strings authored here — so a new action reaches both
            // renderers without either being touched. Party-level commands
            // come from the engine too, so the two renderers cannot drift on
            // them either.
            action_bar_line(&view.options, &party_commands)
        };
        painter.ui(
            bar,
            margin,
            painter.screen_h() - m.font_size as f32,
            m.font_size,
            TEXT,
        );
    }

    fx.draw_floats(painter, m);
}

/// Which of the acting member's abilities does the Special spend? Rows come
/// from the engine, same contract as the action bar.
pub(super) fn draw_battle_special_menu(
    app: &mut App,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let selected = app.menu_selected;
    let Some(game) = app.game_mut() else { return };
    let Some(slot) = game.battle_active_slot() else {
        return;
    };
    let mut rows = vec![text_row("Which ability?")];
    for (i, o) in game.battle_special_options(slot).into_iter().enumerate() {
        let label = special_row(i, &o);
        // Greyed rather than hidden, and still selectable: the engine refuses
        // it again on commit, and a row that vanished would leave the player
        // wondering where a routine they installed went.
        rows.push(match o.unavailable {
            Some(_) => spent_item_row(label, i == selected),
            None => creature_row(label, i == selected),
        });
    }
    draw_popup(
        "Pick a special",
        PopupSize::Large,
        &rows,
        refusal,
        painter,
        m,
    );
}

/// One row of that picker: the routine, how many rounds spending it locks it
/// away for, what it does, and — greyed — why it can't be run right now.
///
/// The cooldown is shown because it is the entire price of a Special — no
/// need is charged for one — so without it a player choosing between two
/// ready routines has nothing to weigh them by. It reads as `2 rd` rather
/// than repeating the refusal's "2 more rounds": one is what the routine
/// will cost, the other what it is still costing.
fn special_row(index: usize, option: &SpecialOption) -> String {
    let reason = option
        .unavailable
        .as_deref()
        .map(|r| format!(" ({r})"))
        .unwrap_or_default();
    let price = match option.cooldown {
        0 => String::new(),
        rounds => format!("{rounds} rd — "),
    };
    // The second price, and beside the first for that reason: invoking
    // beside an enemy is swung at, and a player choosing between two ready
    // routines is choosing what this turn costs. Zero on every row in the
    // group model, which has nothing to provoke, so no row there moves.
    let provokes = match option.provokes {
        0 => String::new(),
        n => format!("provokes {n} — "),
    };
    format!(
        "[{}] {} — {price}{provokes}{}{reason}",
        index + 1,
        option.name,
        option.detail,
    )
}

/// Who does this buff or heal land on? Lists you and every standing
/// companion — the whole point of aiming one.
pub(super) fn draw_battle_ally_menu(
    app: &mut App,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let selected = app.menu_selected;
    let title = app.battle_target_title();
    let Some(game) = app.game_mut() else { return };
    let mut rows = vec![text_row("Apply to whom?")];
    for (i, a) in game.battle_ally_options().into_iter().enumerate() {
        rows.push(creature_row(
            format!("[{}] {} — {}", i + 1, a.name, a.detail),
            i == selected,
        ));
    }
    draw_popup(&title, PopupSize::Large, &rows, refusal, painter, m);
}

/// Which learned image does Emulate invoke? `draw_battle_ally_menu`'s shape
/// one target-kind over — todo #100 Task 6. The figures shown are
/// `Game::emulation_options`'s own `atk`/`mitigation`, a call rather than a
/// second formula, so this can never quote a number invoking the row
/// installs a different one from.
pub(super) fn draw_battle_emulate_menu(
    app: &mut App,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let selected = app.menu_selected;
    let Some(game) = app.game_mut() else { return };
    let mut rows = vec![text_row("Invoke which image?")];
    for (i, o) in game.emulation_options().into_iter().enumerate() {
        rows.push(creature_row(
            emulation_row_label(i, &o, true),
            i == selected,
        ));
    }
    draw_popup(
        "Invoke an image",
        PopupSize::Large,
        &rows,
        refusal,
        painter,
        m,
    );
}

/// Which group does the pending action hit? Shows per-group decompile odds,
/// since that's the one action where the choice of target is a real gamble
/// rather than a preference.
pub(super) fn draw_battle_target_menu(
    app: &mut App,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let selected = app.menu_selected;
    let title = app.battle_target_title();
    let Some(game) = app.game_mut() else { return };
    // Deliberately the live view, unlike `draw_battle` above: these letters
    // are what `battle_target_key` resolves against `BattleState::groups`,
    // so a rewound row here would offer a target that no longer exists.
    let Some(view) = game.battle_view() else {
        return;
    };
    let mut rows = vec![text_row("Target which group?")];
    for (i, g) in view.groups.iter().enumerate() {
        let odds = match g.decompile_chance {
            Some(c) => format!(" — decompile {:.0}%", c * 100.0),
            None => String::new(),
        };
        rows.push(creature_row(
            format!(
                "[{}] {} x{} — {}/{} HP {}{}",
                g.letter,
                g.species_name,
                g.count,
                g.front_hp,
                g.front_max_hp,
                if g.engaged { "<engaged>" } else { "<back>" },
                odds,
            ),
            i == selected,
        ));
    }
    draw_popup(&title, PopupSize::Large, &rows, refusal, painter, m);
}

/// Which consumable does this slot spend? Lists only what's actually
/// usable — the action is greyed out with a reason before it gets here.
pub(super) fn draw_battle_item_menu(
    app: &mut App,
    refusal: Option<&str>,
    painter: &Painter,
    m: &Metrics,
) {
    let selected = app.menu_selected;
    let Some(game) = app.game_mut() else { return };
    let items = game.battle_usable_items();
    let mut rows = vec![text_row(
        "Use which item? It costs this member their round.",
    )];
    for (i, item) in items.iter().enumerate() {
        rows.push(item_row(
            format!("[{}] {}", menu_shortcut(i), game.item_name(item)),
            i == selected,
        ));
    }
    draw_popup("Use an item", PopupSize::Large, &rows, refusal, painter, m);
}

/// Sprites are 16px art drawn nearest-sampled; a portrait sized to a whole
/// multiple keeps every source pixel the same size on screen.
const SPRITE_PX: f32 = 16.0;
/// Twelve source pixels to one: past this the picture stops reading as a
/// character and starts eating narration the round is still telling.
const PORTRAIT_MAX: f32 = SPRITE_PX * 12.0;
/// The narrowest the narration may get before the portrait gives up its
/// column. Narration is clipped, not wrapped, so under this most swing
/// lines are cut before they name their damage.
const PORTRAIT_MIN_LOG_W: f32 = 480.0;

/// The portrait's side in a log pane of `log_w` x `log_h`, leaving one
/// `line_height` under it for the caption — or `None` when the pane cannot
/// spare a square without starving the narration beside it.
fn portrait_side(log_w: f32, log_h: f32, line_height: f32) -> Option<f32> {
    let room = (log_h - line_height * 2.0).min(PORTRAIT_MAX);
    let side = (room / SPRITE_PX).floor() * SPRITE_PX;
    (side >= SPRITE_PX && log_w - side >= PORTRAIT_MIN_LOG_W).then_some(side)
}

/// Where the picture, the rule after its column and the narration sit in a
/// log pane split around a `side`-square portrait.
#[derive(Debug, PartialEq)]
struct LogSplit {
    picture_x: f32,
    picture_y: f32,
    divider_x: f32,
    text_x: f32,
}

/// The portrait gets a column of its own, one inset either side, and sits
/// centred down it with its caption — a picture pinned to the top corner
/// read as an afterthought next to the narration.
fn split_log(log: Rect, side: f32, m: &Metrics) -> LogSplit {
    let divider_x = log.x + side + m.inset * 2.0;
    let block_h = side + caption_height(m);
    LogSplit {
        picture_x: log.x + m.inset,
        picture_y: log.y + ((log.h - block_h) / 2.0).max(m.inset),
        divider_x,
        text_x: divider_x + m.inset,
    }
}

/// The band under the portrait its caption is clipped to.
fn caption_height(m: &Metrics) -> f32 {
    m.line_height * 1.5
}

/// The round's narration, one entry per line from `y` down to `bottom`, in a
/// column `w` wide starting at `x`.
fn draw_battle_narration(
    rows: &[LogEntry],
    x: f32,
    y: f32,
    w: f32,
    bottom: f32,
    painter: &Painter,
    m: &Metrics,
) {
    // Clipped because nothing here wraps: with the portrait taking the left
    // of the pane, a long swing line would otherwise run over the border.
    painter.clipped(x, y - m.line_height, w, bottom - y + m.line_height, |p| {
        let mut ly = y;
        for e in rows {
            if ly + m.line_height > bottom {
                break;
            }
            draw_message_line(e, x, ly, p, m);
            ly += m.line_height;
        }
    });
}

/// The picture window: one body, drawn the way the map draws it. The glyph
/// is only the fallback for a body with no art — it is never drawn beside
/// a sprite, and whether one was drawn is read off `Painter::sprite`'s
/// answer rather than guessed from the name.
fn draw_battle_portrait(
    portrait: &PortraitView,
    x: f32,
    y: f32,
    side: f32,
    reaction: PortraitReaction,
    painter: &Painter,
    m: &Metrics,
) {
    let color = hud::palette::glyph(portrait.color);
    // The nudge moves the body only; the frame, caption and tint stay put so
    // the window reads as a picture being jolted rather than a pane moving.
    let body_x = x + reaction.nudge_x;
    // The drawn icon is the one untinted sprite — see `drawing-seam.md`.
    let drew_sprite = (portrait.drawn_icon
        && painter.sprite(crate::sprites::DRAWN_ICON_KEY, body_x, y, side, WHITE, 0))
        || portrait
            .sprite
            .as_deref()
            .is_some_and(|name| painter.sprite(name, body_x, y, side, color, 0));
    if !drew_sprite {
        let glyph = portrait.glyph.to_string();
        let size = side as u16;
        let dims = painter.measure_map(&glyph, size);
        painter.map(
            &glyph,
            body_x + (side - dims.width) / 2.0,
            y + (side + dims.height) / 2.0,
            size,
            color,
        );
    }
    if let Some((c, alpha)) = reaction.flash {
        painter.rect(x, y, side, side, Color::new(c.r, c.g, c.b, alpha));
    }
    if let Some(alpha) = reaction.ko {
        let size = side as u16 / KO_STAMP_DIVISOR;
        let dims = painter.measure_ui("KO", size);
        painter.ui_bold(
            "KO",
            x + (side - dims.width) / 2.0,
            y + (side + dims.height) / 2.0,
            size,
            Color::new(RED.r, RED.g, RED.b, alpha),
        );
    }
    // Centred when it fits; a longer name keeps its start and is cut at the
    // picture's edge rather than running into the narration beside it.
    let width = painter.measure_ui(&portrait.name, m.small()).width;
    let cx = x + ((side - width) / 2.0).max(0.0);
    painter.clipped(x, y + side, side, caption_height(m), |p| {
        p.ui(
            &portrait.name,
            cx,
            y + side + m.line_height,
            m.small(),
            TEXT,
        );
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_charge_reads_progress_then_target() {
        let tag = ChargeTag {
            k: 2,
            n: 3,
            target: "B".to_string(),
        };
        assert_eq!(charge_text(&tag, false), "charging 2/3 → B");
        assert_eq!(charge_text(&tag, true), "chg 2/3 → B");
    }

    use super::*;
    use crate::paint::SpriteTable;
    use bevy_egui::egui;
    use feral_processes_engine::components::GlyphColor;
    use feral_processes_engine::components::POWER_MAX;

    fn a_portrait(drawn_icon: bool) -> PortraitView {
        PortraitView {
            sprite: Some("scrapper".into()),
            glyph: 'S',
            color: GlyphColor::Red,
            name: "Scrapper".into(),
            drawn_icon,
        }
    }

    fn draw_portrait_with(
        table: SpriteTable,
        portrait: &PortraitView,
    ) -> Vec<egui::epaint::ClippedShape> {
        let m = ui_metrics(900.0);
        let (_, shapes) = crate::paint::with_sprites(table, |p| {
            draw_battle_portrait(
                portrait,
                20.0,
                40.0,
                128.0,
                PortraitReaction::default(),
                p,
                &m,
            )
        });
        shapes
    }

    /// Narration is moved right by the portrait and nothing wraps it, so
    /// a long swing line has to be cut at the log's own right border.
    #[test]
    fn long_narration_is_clipped_to_its_column() {
        let m = ui_metrics(900.0);
        let entry = LogEntry {
            kind: MessageKind::Info,
            source: feral_processes_engine::MessageSource::Field,
            text: "x".repeat(400),
            repeats: 1,
        };
        let (_, shapes) = crate::paint::with_painter(|p| {
            draw_battle_narration(&[entry], 100.0, 40.0, 200.0, 300.0, p, &m)
        });
        assert!(!shapes.is_empty());
        for shape in &shapes {
            assert!(shape.clip_rect.max.x <= 300.0, "{:?}", shape.clip_rect);
        }
    }

    #[test]
    fn a_long_caption_stays_under_its_picture() {
        let mut portrait = a_portrait(false);
        portrait.name = "Overclocked Kx-77 Null Daemon (Z3)".into();
        let shapes = draw_portrait_with(SpriteTable::default(), &portrait);
        let texts = crate::paint::painted_text_boxes(&shapes);
        let (index, _, _) = texts
            .iter()
            .find(|(_, t, _)| t.starts_with("Overclocked"))
            .expect("the caption is painted");
        let clip = shapes[*index].clip_rect;
        assert!(clip.min.x >= 20.0 && clip.max.x <= 20.0 + 128.0, "{clip:?}");
    }

    #[test]
    fn the_portrait_is_a_whole_multiple_of_the_sprite_grid() {
        let side = portrait_side(900.0, 300.0, 18.0).expect("room for a portrait");
        assert_eq!(side % 16.0, 0.0);
        assert!(side <= 300.0 - 18.0);
    }

    #[test]
    fn the_portrait_stops_growing_at_its_cap() {
        assert_eq!(portrait_side(2000.0, 2000.0, 18.0), Some(PORTRAIT_MAX));
    }

    #[test]
    fn a_narrow_log_keeps_its_whole_width() {
        assert_eq!(portrait_side(PORTRAIT_MIN_LOG_W + 40.0, 300.0, 18.0), None);
    }

    #[test]
    fn a_short_log_has_no_room_for_a_portrait() {
        assert_eq!(portrait_side(900.0, 30.0, 18.0), None);
    }

    #[test]
    fn the_portrait_has_its_own_column_left_of_the_rule() {
        let m = ui_metrics(900.0);
        let log = Rect::new(10.0, 100.0, 900.0, 400.0);
        let split = split_log(log, 128.0, &m);
        assert_eq!(split.picture_x - log.x, m.inset);
        assert_eq!(split.divider_x - (split.picture_x + 128.0), m.inset);
        assert!(split.text_x > split.divider_x);
    }

    #[test]
    fn the_portrait_is_centred_down_its_column() {
        let m = ui_metrics(900.0);
        let log = Rect::new(10.0, 100.0, 900.0, 400.0);
        let split = split_log(log, 128.0, &m);
        let above = split.picture_y - log.y;
        let below = log.y + log.h - (split.picture_y + 128.0 + caption_height(&m));
        assert!((above - below).abs() < 0.01, "{above} above, {below} below");
    }

    #[test]
    fn a_tight_pane_keeps_the_portrait_off_its_top_border() {
        let m = ui_metrics(900.0);
        let log = Rect::new(10.0, 100.0, 900.0, 128.0);
        assert_eq!(split_log(log, 128.0, &m).picture_y, log.y + m.inset);
    }

    #[test]
    fn a_portrait_with_art_paints_the_sprite_and_not_the_glyph() {
        let mut table = SpriteTable::default();
        table.insert_still("scrapper", egui::TextureId::User(9));
        let shapes = draw_portrait_with(table, &a_portrait(false));
        let images = crate::paint::painted_images(&shapes);
        let (_, rect, _) = images
            .iter()
            .find(|(id, _, _)| *id == egui::TextureId::User(9))
            .expect("the sprite should be painted");
        assert_eq!(rect.width(), 128.0);
        assert!(!crate::paint::painted_text(&shapes).iter().any(|t| t == "S"));
    }

    #[test]
    fn a_portrait_without_art_paints_its_glyph() {
        let shapes = draw_portrait_with(SpriteTable::default(), &a_portrait(false));
        assert!(crate::paint::painted_images(&shapes).is_empty());
        assert!(crate::paint::painted_text(&shapes).iter().any(|t| t == "S"));
    }

    #[test]
    fn the_player_portrait_prefers_the_drawn_icon() {
        let mut table = SpriteTable::default();
        table.insert_still("scrapper", egui::TextureId::User(9));
        table.insert_still(crate::sprites::DRAWN_ICON_KEY, egui::TextureId::User(4));
        let shapes = draw_portrait_with(table, &a_portrait(true));
        let ids: Vec<_> = crate::paint::painted_images(&shapes)
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();
        assert_eq!(ids, vec![egui::TextureId::User(4)]);
    }

    #[test]
    fn the_portrait_is_captioned_with_its_name() {
        let shapes = draw_portrait_with(SpriteTable::default(), &a_portrait(false));
        assert!(
            crate::paint::painted_text(&shapes)
                .iter()
                .any(|t| t == "Scrapper")
        );
    }

    fn tag(tag: &str, stacks: u32) -> StatusTagView {
        StatusTagView {
            tag: tag.into(),
            stacks,
            remaining: 2,
        }
    }

    #[test]
    fn a_status_tag_shows_its_stack_count_only_above_one() {
        assert_eq!(status_tag_text(&tag("PSN", 1)), "PSN (2)");
        assert_eq!(status_tag_text(&tag("PSN", 3)), "PSN×3 (2)");
        assert_eq!(
            status_tags_text(&[tag("PSN", 3), tag("STN", 1)]),
            "PSN×3 (2) STN (2)"
        );
        assert_eq!(status_tags_text(&[]), "");
    }

    #[test]
    fn the_compact_status_tag_drops_the_rounds_and_keeps_the_stacks() {
        assert_eq!(status_tag_compact_text(&tag("BLD", 1)), "BLD");
        assert_eq!(status_tag_compact_text(&tag("PSN", 3)), "PSN×3");
        assert_eq!(
            status_tags_compact_text(&[tag("PSN", 3), tag("STN", 1)]),
            "PSN×3 STN"
        );
        assert_eq!(status_tags_compact_text(&[]), "");
    }

    /// A refused menu pick ("Requires Automation first.") only reaches the
    /// player through `App::status_line`, and every gameplay menu draws a
    /// popup over the log pane that used to be the sole place it appeared —
    /// which made a refusal indistinguishable from a dead keypress.
    /// Where the ragged last column must start: every fixed cell plus the
    /// single space separating each pair. Spelled out here rather than in
    /// the layout itself, so it is an independent expectation the tests hold
    /// `roster_line` to — if the format string gains or loses a separator,
    /// these tests fail instead of quietly agreeing with it.
    const TAIL_COL: usize = MARK_W + NAME_W + 1 + HP_W + 1 + STAT_W + 1 + STAT_W + 1 + REACH_W + 1;

    /// Reads `line` from char offset `col` — the rows are monospace, so a
    /// char offset *is* a screen column.
    fn at(line: &str, col: usize) -> String {
        line.chars().skip(col).collect()
    }

    /// The header and every row are assembled from one set of widths, so the
    /// ragged last column begins at the same offset on every line of a
    /// roster block. That alignment is the whole ledger effect — asserted
    /// rather than left to two format strings staying in step by hand.
    #[test]
    fn every_roster_line_puts_its_tail_at_the_same_column() {
        let lines = [
            hostile_header(),
            roster_row(
                "A  ",
                "4 Null Daemons",
                "18/30",
                9,
                4,
                "ENGAGED",
                &hostile_tail("LEAKING (2)", &odds_cell(Some(0.62))),
            ),
            roster_row(
                "B  ",
                "Warden Process",
                "44/44",
                14,
                9,
                "BACK",
                &hostile_tail("OK", &odds_cell(Some(0.18))),
            ),
            party_header(),
            roster_row(
                ">1 ",
                "You",
                "21/30",
                11,
                6,
                "FRONT",
                &party_tail("w|a|m", &power_cell(Some(62.0), POWER_MAX), "Attack A"),
            ),
            roster_row(
                " 2 ",
                "Sparkgrub",
                "18/18",
                7,
                3,
                "FRONT",
                &party_tail("w|.|.", &power_cell(None, POWER_MAX), "Defend"),
            ),
        ];
        for line in &lines {
            assert_eq!(
                line.chars().take(TAIL_COL).count(),
                TAIL_COL,
                "{line:?} is shorter than the fixed columns"
            );
        }
        assert!(at(&lines[0], TAIL_COL).starts_with("STATUS"));
        assert!(at(&lines[1], TAIL_COL).starts_with("LEAKING"));
        assert!(at(&lines[3], TAIL_COL).starts_with("GEAR"));
        assert!(at(&lines[4], TAIL_COL).starts_with("w|a|m"));
    }

    /// A whole roster block, character-exact. The other tests assert the
    /// invariants; this one shows what the screen actually reads like, so a
    /// change to any width is reviewable as a diff of the output rather than
    /// of arithmetic.
    #[test]
    fn a_hostile_block_reads_as_an_aligned_table() {
        let block = [
            hostile_header(),
            roster_row(
                "A  ",
                "4 Null Daemons",
                "18/30",
                9,
                4,
                "ENGAGED",
                &hostile_tail("LEAKING (2)", &odds_cell(Some(0.62))),
            ),
            roster_row(
                "B  ",
                "Warden Process",
                "44/44",
                14,
                9,
                "BACK",
                &hostile_tail("OK", &odds_cell(Some(0.18))),
            ),
            roster_row(
                "C  ",
                "Sentinel [BOSS]",
                "120/120",
                22,
                15,
                "BACK",
                &hostile_tail("OK", &odds_cell(None)),
            ),
        ]
        .join("\n");
        assert_eq!(
            block,
            "   GROUP              INTEG     ATK MIT RANGE   STATUS        DECOMP\n\
             A  4 Null Daemons     18/30       9   4 ENGAGED LEAKING (2)      62%\n\
             B  Warden Process     44/44      14   9 BACK    OK               18%\n\
             C  Sentinel [BOSS]    120/120    22  15 BACK    OK                 —"
        );
    }

    /// The party block, character-exact for the same reason — and this one is
    /// the diagram `docs/manual.md` prints under "Both sides are listed as a
    /// stat table", which is copied from here rather than aligned by hand.
    #[test]
    fn a_party_block_reads_as_an_aligned_table() {
        let block = [
            party_header(),
            roster_row(
                ">1 ",
                "You",
                "21/30",
                11,
                6,
                "FRONT",
                &party_tail("w|a|m", &power_cell(Some(62.0), POWER_MAX), "Attack A"),
            ),
            roster_row(
                " 2 ",
                "Sparkgrub",
                "18/18",
                7,
                3,
                "FRONT",
                &party_tail("w|.|.", &power_cell(None, POWER_MAX), "Defend"),
            ),
        ]
        .join("\n");
        assert_eq!(
            block,
            "   NAME               INTEG     ATK MIT POS     GEAR    POWER ACTION\n\
             >1 You                21/30      11   6 FRONT   w|a|m  62/100 Attack A\n\
             \u{20}2 Sparkgrub          18/18       7   3 FRONT   w|.|.       — Defend"
        );
    }

    /// DECOMP is a fixed cell inside the hostile tail, not something appended
    /// after a condition — so it sits under its header whatever the engine
    /// words the condition as. `LEAKING (12)` is the widest one there is.
    #[test]
    fn the_decompile_odds_column_holds_its_place() {
        const DECOMP_COL: usize = TAIL_COL + STATUS_W + 1;
        let bleeding = roster_row(
            "A  ",
            "4 Null Daemons",
            "18/30",
            9,
            4,
            "ENGAGED",
            &hostile_tail("LEAKING (12)", &odds_cell(Some(0.62))),
        );
        let ok = roster_row(
            "B  ",
            "Glitch",
            "8/8",
            3,
            1,
            "ENGAGED",
            &hostile_tail("OK", &odds_cell(Some(1.0))),
        );
        assert!(at(&hostile_header(), DECOMP_COL).starts_with("DECOMP"));
        assert_eq!(at(&bleeding, DECOMP_COL), "   62%");
        assert_eq!(at(&ok, DECOMP_COL), "  100%");
    }

    /// With no taming catalyst there are no odds to quote — a decompile can't
    /// be attempted at all — so the cell holds a dash rather than a `0%` that
    /// would read as an allowed attempt that never lands.
    #[test]
    fn the_odds_cell_is_a_dash_without_a_catalyst() {
        assert_eq!(odds_cell(None), "—");
        let row = roster_row(
            "A  ",
            "Glitch",
            "8/8",
            3,
            1,
            "ENGAGED",
            &hostile_tail("OK", &odds_cell(None)),
        );
        assert_eq!(at(&row, TAIL_COL + STATUS_W + 1), "     —");
    }

    /// Where POWER begins: the party tail leads with the fixed GEAR cell,
    /// so everything behind it is offset by that cell and its separator.
    const POWER_COL: usize = TAIL_COL + GEAR_W + 1;

    /// And each header label sits over the column it names.
    #[test]
    fn the_header_labels_sit_over_their_columns() {
        let h = party_header();
        assert!(at(&h, MARK_W).starts_with("NAME"));
        assert!(at(&h, MARK_W + NAME_W + 1).starts_with("INTEG"));
        assert!(at(&h, TAIL_COL).starts_with("GEAR"));
        // Right-aligned in its cell, like the numbers under it — `POWER` is
        // two cells narrower than the `100/100` that sets the width, so it
        // does not start at the column edge the way `GEAR` does.
        assert_eq!(
            at(&h, POWER_COL).chars().take(POWER_W).collect::<String>(),
            "  POWER"
        );
        assert!(at(&h, POWER_COL + POWER_W + 1).starts_with("ACTION"));
    }

    /// The loadout cell is fixed-width, so a member wearing nothing holds
    /// the same three marks open as one in full gear and POWER does not
    /// shift between the two rows. Fully worn and fully bare are the two
    /// extremes; there is nothing wider than either.
    #[test]
    fn the_gear_column_holds_its_place() {
        let geared = roster_row(
            ">1 ",
            "You",
            "21/30",
            11,
            6,
            "FRONT",
            &party_tail("w|a|m", &power_cell(Some(62.0), POWER_MAX), "Attack A"),
        );
        let bare = roster_row(
            " 2 ",
            "Sparkgrub",
            "18/18",
            7,
            3,
            "FRONT",
            &party_tail(".|.|.", &power_cell(None, POWER_MAX), "Defend"),
        );
        assert_eq!(
            at(&geared, TAIL_COL)
                .chars()
                .take(GEAR_W)
                .collect::<String>(),
            "w|a|m"
        );
        assert_eq!(
            at(&bare, TAIL_COL).chars().take(GEAR_W).collect::<String>(),
            ".|.|."
        );
        assert!(at(&geared, POWER_COL).starts_with(" 62/100"));
        assert!(at(&bare, POWER_COL).starts_with("      —"));
    }

    /// POWER is a fixed cell in the party tail, so ACTION starts at the
    /// same column whether the row is the player's or a companion's — and
    /// `100/100`, the widest reading there is, fits under the header without
    /// widening it.
    #[test]
    fn the_power_column_holds_its_place() {
        const ACTION_COL: usize = POWER_COL + POWER_W + 1;
        let you = roster_row(
            ">1 ",
            "You",
            "21/30",
            11,
            6,
            "FRONT",
            &party_tail(
                "w|a|m",
                &power_cell(Some(POWER_MAX), POWER_MAX),
                "Special: Null Route",
            ),
        );
        let pet = roster_row(
            " 2 ",
            "Sparkgrub",
            "18/18",
            7,
            3,
            "FRONT",
            &party_tail("w|.|.", &power_cell(None, POWER_MAX), "Defend"),
        );
        assert_eq!(
            power_cell(Some(POWER_MAX), POWER_MAX).chars().count(),
            POWER_W
        );
        assert_eq!(
            at(&you, POWER_COL)
                .chars()
                .take(POWER_W)
                .collect::<String>(),
            "100/100"
        );
        assert_eq!(
            at(&pet, POWER_COL)
                .chars()
                .take(POWER_W)
                .collect::<String>(),
            "      —"
        );
        assert!(at(&you, ACTION_COL).starts_with("Special: Null Route"));
        assert!(at(&pet, ACTION_COL).starts_with("Defend"));
    }

    /// The picker prices each routine against the POWER column behind it,
    /// and an unaffordable one still says what it would have cost — the
    /// number the engine's refusal is talking about.
    #[test]
    fn a_special_row_prices_the_routine_and_carries_its_refusal() {
        fn option(cooldown: u32, unavailable: Option<&str>) -> SpecialOption {
            SpecialOption {
                index: 0,
                name: "Cascade Overflow".to_string(),
                detail: "Damage a whole group".to_string(),
                targeting: feral_processes_engine::battle::SpecialTargeting::Enemy,
                sweeps_party: false,
                unavailable: unavailable.map(str::to_string),
                cooldown,
                provokes: 0,
                range: None,
            }
        }

        assert_eq!(
            special_row(0, &option(2, None)),
            "[1] Cascade Overflow — 2 rd — Damage a whole group"
        );
        assert_eq!(
            special_row(2, &option(2, Some("2 more rounds"))),
            "[3] Cascade Overflow — 2 rd — Damage a whole group (2 more rounds)"
        );
        // The second price, and only on a battle map: the group model
        // leaves `provokes` at zero, so no row there gains a column.
        assert_eq!(
            special_row(
                0,
                &SpecialOption {
                    provokes: 2,
                    ..option(2, None)
                }
            ),
            "[1] Cascade Overflow — 2 rd — provokes 2 — Damage a whole group"
        );
        // Decompile is the one battle routine that arms nothing, and a
        // price of zero is worse than no price at all — it reads as a
        // number the player should be weighing.
        assert_eq!(
            special_row(0, &option(0, None)),
            "[1] Cascade Overflow — Damage a whole group"
        );
    }

    /// **Every roster member now shows a number**, companions included —
    /// each holds its own `PowerReserve` and pays for its own Specials, which
    /// is the whole of what this column exists to make visible.
    ///
    /// The dash case survives on purpose rather than being deleted with the
    /// behaviour it used to describe. A companion joins the roster at four
    /// sites and nothing about `world.spawn` fails to compile when one of
    /// them omits a component, so a dash in this column is the visible
    /// symptom of a door that skipped `Game::roster_parts`.
    #[test]
    fn the_power_cell_reads_the_members_own_maximum() {
        assert_eq!(power_cell(Some(74.0), 130.0), "74/130");
    }

    #[test]
    fn a_companions_power_cell_shows_its_own_reserve() {
        assert_eq!(power_cell(Some(74.0), POWER_MAX), "74/100");
        assert_eq!(power_cell(Some(0.0), POWER_MAX), "0/100");
        assert_eq!(
            power_cell(None, POWER_MAX),
            "—",
            "a dash is now a bug report, not a companion"
        );
        // Rounded, not truncated toward a reading the player can't act on:
        // decay leaves fractions, and `4.6` left of a 5.0-cost routine is
        // nearer 5 than 4.
        assert_eq!(power_cell(Some(61.5), POWER_MAX), "62/100");
    }

    /// An over-long name is clipped rather than allowed to shove the stats
    /// rightward — the failure this whole design exists to prevent.
    #[test]
    fn a_long_name_does_not_shift_the_columns_after_it() {
        let long = roster_row(
            "A  ",
            "4 Corrupted Null Daemons of Yendor",
            "8/8",
            3,
            1,
            "ENGAGED",
            "OK",
        );
        assert_eq!(long.chars().take(TAIL_COL).count(), TAIL_COL);
        assert!(long.contains('…'), "the clipped name has to show it");
        assert!(at(&long, TAIL_COL).starts_with("OK"));
    }

    /// Numbers right-align so a column of them can be compared by scanning
    /// down it, which is the reason for having columns at all.
    #[test]
    fn stat_columns_are_right_aligned() {
        let row = roster_row("A  ", "Glitch", "8/8", 3, 1, "ENGAGED", "OK");
        let atk = MARK_W + NAME_W + 1 + HP_W + 1;
        assert_eq!(
            row.chars().skip(atk).take(STAT_W).collect::<String>(),
            "  3"
        );
        assert_eq!(
            row.chars()
                .skip(atk + STAT_W + 1)
                .take(STAT_W)
                .collect::<String>(),
            "  1"
        );
    }

    #[test]
    fn cell_pads_short_content_to_exactly_the_column_width() {
        assert_eq!(cell("You", 8), "You     ");
        assert_eq!(cell("", 3), "   ");
        assert_eq!(cell("exact", 5), "exact");
    }

    /// A name longer than its column has to lose its tail. Letting it
    /// through would push every column after it right, which defeats the
    /// entire point of a ledger.
    #[test]
    fn cell_truncates_over_width_content_and_marks_it() {
        let out = cell("4 Corrupted Null Daemons", 12);
        assert_eq!(out.chars().count(), 12);
        assert!(
            out.ends_with('…'),
            "a clipped cell has to show that it was clipped, got {out:?}"
        );
    }

    /// Counted in chars, not bytes: `zone_tagged_name` and a player-chosen
    /// companion name can both hold multi-byte glyphs, and slicing one
    /// mid-glyph would panic.
    #[test]
    fn cell_counts_characters_not_bytes() {
        assert_eq!(cell("Ünïcödé", 7).chars().count(), 7);
        assert_eq!(cell("Ünïcödé", 4).chars().count(), 4);
        assert_eq!(cell("Ünïcödé", 9).chars().count(), 9);
    }

    /// `creature_short_label` (`game/party.rs`) dropped its tier prefix —
    /// it is name and zone only, `"0x435eaD 12"` at its widest — and the
    /// party row appends `rarity_tag` after it instead, the way the hostile
    /// roster's `rarity_tag(g.front_rarity)` trails a group's name above.
    /// Combined that still overruns `NAME_W`, but clipping now lands on the
    /// *tag*: the identity a handle exists to give two Overclocked
    /// companions survives whole, and only the decorative tier word after
    /// it is cut. `cell`'s contract is a character count, not a pixel one,
    /// so what actually protects the columns after NAME_W is that the UI
    /// font advances every character a handle can print — hex digits, `0x`,
    /// and the `…` a clipped tag leaves behind — by the same width as any
    /// other monospace glyph. `font_rasterization.rs` proves that for `…`
    /// alone; this proves it holds for a real overlong row, so a clipped
    /// row reserves exactly what a short one does and nothing drifts. The
    /// handle comes from `handles::of`, never a pasted literal — see
    /// `handles_count_up_from_zero` for the one test allowed to do that.
    #[test]
    fn a_clipped_tier_tag_never_clips_the_handle_it_trails() {
        use feral_processes_engine::components::{ProgramId, Rarity};
        use feral_processes_engine::handles;

        let name = format!("{} 12", handles::of(ProgramId(1)));
        // `party_name_cell`, not a hand-built format string: this is the
        // exact call `draw_battle`'s party loop makes, so a call site that
        // regressed to drawing `p.name` bare — the bug this test exists
        // for — would fail here, not just the isolated `cell`/`rarity_tag`
        // math.
        let widest = party_name_cell(&name, Rarity::Gold);
        let clipped = cell(&widest, NAME_W);
        assert!(
            clipped.ends_with('…'),
            "the widest realistic row (handle, zone and a tier tag) should \
             still overrun and clip: {clipped:?}"
        );
        assert!(
            clipped.starts_with(&name),
            "the handle and zone must survive whole — only the trailing tag \
             may clip: {clipped:?}"
        );

        let m = ui_metrics(900.0);
        crate::paint::with_painter(|p| {
            let short_w = p.measure_ui_advance(cell("You", NAME_W), m.label());
            let clipped_w = p.measure_ui_advance(clipped, m.label());
            assert_eq!(
                short_w, clipped_w,
                "a clipped row must reserve exactly the pixel width a short \
                 one does, or every column after NAME_W drifts"
            );
        });
    }

    /// The regression `party_name_cell` was extracted to make impossible at
    /// its one call site: a rare-tier companion drawing with no tag at all,
    /// which is what `draw_battle` did before this fix — it passed `p.name`
    /// straight through and never called `rarity_tag`.
    #[test]
    fn a_party_roster_row_carries_its_rarity_tag() {
        use feral_processes_engine::components::Rarity;

        assert_eq!(
            party_name_cell("Glitch", Rarity::Ordinary),
            "Glitch",
            "an ordinary companion spends no tag"
        );
        let tagged = party_name_cell("Glitch", Rarity::Gold);
        assert_ne!(tagged, "Glitch", "a rare tier must show up somewhere");
        assert!(
            tagged.contains(&Rarity::Gold.label().unwrap().to_uppercase()),
            "expected the player-facing tier word in {tagged:?}"
        );
        assert!(
            tagged.starts_with("Glitch"),
            "the tag trails the name, never prefixes it: {tagged:?}"
        );
    }

    /// A real fight opened by walking into a seeded hostile, with a rare
    /// companion in the party.
    fn a_battling_app() -> feral_processes_app_core::App {
        use feral_processes_app_core::{GameKey, Mode};
        use feral_processes_engine::components::Rarity;
        use feral_processes_engine::{DifficultyMode, Game};

        // Which way, if any, a lone wild program sits next to the player —
        // `crates/app-core/src/tests/battle.rs`'s `battling_app_with` runs
        // the same search over the same range for the same reason: a fresh
        // seed's habitat spawn is not guaranteed to land one adjacent.
        fn adjacent_hostile(game: &mut Game) -> Option<GameKey> {
            let player = game.player_status().position;
            game.view_entities(12, 12)
                .into_iter()
                .filter(|e| e.is_hostile && !e.is_tamed && !e.is_structure)
                .find(|e| (e.pos.0 - player.0).abs() + (e.pos.1 - player.1).abs() == 1)
                .map(|e| match (e.pos.0 - player.0, e.pos.1 - player.1) {
                    (1, 0) => GameKey::Right,
                    (-1, 0) => GameKey::Left,
                    (0, 1) => GameKey::Down,
                    _ => GameKey::Up,
                })
        }

        let assets_dir = crate::render::test_support::test_assets_dir();
        let (seed, direction) = (0..200u32)
            .find_map(|seed| {
                let mut game = Game::new(seed, DifficultyMode::Forgiving, &assets_dir).ok()?;
                adjacent_hostile(&mut game).map(|dir| (seed, dir))
            })
            .expect("no seed under 200 put a wild program next to the player");

        let game =
            crate::render::test_support::game_with_a_rare_party_companion(seed, Rarity::Gold);
        let mut app = crate::render::test_support::playing_app_around(game);
        // An unpaused arrow only queues a step now (`travel-on-the-clock`);
        // `update_realtime` is what spends the tick that actually bumps
        // the hostile and opens the fight.
        app.handle_key(direction);
        app.update_realtime(1.0 / app.world_speed.ticks_per_second());
        assert_eq!(
            app.mode(),
            Mode::Battle,
            "the seeded hostile did not open a fight"
        );
        app
    }

    /// A view of the live fight with its hostile groups replaced by clones
    /// carrying the given ids, lettered in order.
    fn view_with_group_ids(base: &BattleView, ids: &[u32]) -> BattleView {
        let template = base.groups[0].clone();
        BattleView {
            groups: ids
                .iter()
                .zip('A'..)
                .map(|(&id, letter)| {
                    let mut g = template.clone();
                    g.id = feral_processes_engine::battle::GroupId::new(id);
                    g.letter = letter;
                    g
                })
                .collect(),
            party: base.party.clone(),
            active_slot: base.active_slot,
            options: base.options.clone(),
            round: base.round,
            player_decompiler: base.player_decompiler,
            portrait: base.portrait.clone(),
        }
    }

    fn a_group(id: u32) -> ImpactTarget {
        ImpactTarget::Group(feral_processes_engine::battle::GroupId::new(id))
    }

    fn layout_for(view: &BattleView, m: &Metrics) -> RosterLayout {
        RosterLayout::of(view, 80.0, 800.0, m.inset * 2.0, 1000.0, m)
    }

    fn blow(
        target: ImpactTarget,
        kind: feral_processes_engine::ImpactKind,
    ) -> feral_processes_engine::Impact {
        feral_processes_engine::Impact { target, kind }
    }

    /// Rows are named by id, not by letter or index: when the front group
    /// dies and the rest re-letter, a blow on group 5 still lands on group
    /// 5's row, and a blow on the dead group lands where its row was.
    #[test]
    fn a_float_lands_on_the_row_its_target_names_after_a_re_letter() {
        use feral_processes_engine::ImpactKind;
        let m = ui_metrics(900.0);
        let base = a_battling_app().battle_view().expect("a fight is open");
        let mut fx = crate::fx::Fx::new();
        fx.begin_frame(0.0, crate::fx::FrameCues::default(), true);

        // Ids deliberately out of index order.
        let before = view_with_group_ids(&base, &[7, 2, 5]);
        let layout = layout_for(&before, &m);
        let row_of = |layout: &RosterLayout, id: u32| {
            layout
                .groups
                .iter()
                .find(|(t, _)| *t == a_group(id))
                .expect("row present")
                .1
        };
        for (t, r) in &layout.groups {
            fx.note_row(*t, *r);
        }
        fx.land(blow(a_group(5), ImpactKind::Damage(3)));
        let first = row_of(&layout, 5);
        assert_eq!(fx.float_anchors()[0].2, first.y + first.h / 2.0);

        // Group 7 dies; 2 and 5 become A and B.
        let after = view_with_group_ids(&base, &[2, 5]);
        let relaid = layout_for(&after, &m);
        for (t, r) in &relaid.groups {
            fx.note_row(*t, *r);
        }
        let moved = row_of(&relaid, 5);
        assert_ne!(first.y, moved.y, "the re-letter must move group 5's row");
        fx.land(blow(a_group(5), ImpactKind::Miss));
        // The dead group's blows, in either order, fall back to its last rect.
        fx.land(blow(a_group(7), ImpactKind::Kill));
        fx.land(blow(a_group(7), ImpactKind::Damage(9)));
        let ys: Vec<f32> = fx.float_anchors().iter().map(|a| a.2).collect();
        let dead = row_of(&layout, 7);
        assert_eq!(ys[1], moved.y + moved.h / 2.0);
        assert_eq!(ys[2], dead.y + dead.h / 2.0);
        assert_eq!(ys[3], dead.y + dead.h / 2.0);
    }

    /// The window is drawn by `draw_battle` itself, for the body the engine
    /// put on display — not only by the helper in isolation.
    #[test]
    fn draw_battle_paints_the_front_hostiles_portrait() {
        let mut app = a_battling_app();
        let portrait = app
            .battle_view()
            .and_then(|v| v.portrait)
            .expect("a live fight has someone to show");
        let name = portrait
            .sprite
            .clone()
            .expect("a hostile has a sprite name");
        let mut table = SpriteTable::default();
        table.insert_still(name, egui::TextureId::User(9));
        let mut fx = crate::fx::Fx::new();
        let m = ui_metrics(900.0);

        let (_, shapes) =
            crate::paint::with_sprites(table, |p| draw_battle(&mut app, &mut fx, p, &m));

        assert!(
            crate::paint::painted_images(&shapes)
                .iter()
                .any(|(id, _, _)| *id == egui::TextureId::User(9)),
            "the battle screen should paint the portrait's sprite"
        );
        assert!(
            crate::paint::painted_text(&shapes).contains(&portrait.name),
            "the portrait should carry its caption"
        );
        assert_eq!(
            crate::paint::painted_line_count_in(&shapes, BORDER),
            1,
            "a rule should divide the portrait from the narration"
        );
    }

    /// The party title is drawn on a baseline, so its ink rises *above*
    /// `party_top` — a pane ending on that line had its border struck
    /// through the title.
    #[test]
    fn the_party_title_sits_below_the_log_pane() {
        let mut app = a_battling_app();
        let mut fx = crate::fx::Fx::new();
        let m = ui_metrics(900.0);

        let (_, shapes) = crate::paint::with_painter(|p| draw_battle(&mut app, &mut fx, p, &m));

        let pane = crate::paint::painted_rect_stroke_boxes(&shapes, BORDER)
            .into_iter()
            .max_by(|a, b| a.height().total_cmp(&b.height()))
            .expect("the log pane is outlined");
        let (_, _, title) = crate::paint::painted_text_boxes(&shapes)
            .into_iter()
            .find(|(_, t, _)| t.starts_with("Your party"))
            .expect("the party title is painted");
        assert!(
            title.y > pane.max.y,
            "title ink starts at {} inside a pane ending at {}",
            title.y,
            pane.max.y
        );
    }

    /// The gap `party_name_cell`'s own unit tests above cannot close:
    /// nothing stops `draw_battle`'s call site reverting to bare `p.name`
    /// while `party_name_cell` itself stays correct and its tests stay
    /// green. This drives a real fight through `draw_battle` and reads the
    /// painted text back, so a call site that regresses to `&p.name` fails
    /// here — confirmed by reverting that one line locally and re-running
    /// this test before writing the fix back.
    #[test]
    fn draw_battle_paints_a_rare_partys_tier_tag() {
        let mut app = a_battling_app();

        let mut fx = crate::fx::Fx::new();
        let m = ui_metrics(900.0);
        let (_, shapes) = crate::paint::with_painter(|p| draw_battle(&mut app, &mut fx, p, &m));
        let texts = crate::paint::painted_text(&shapes);
        // "[OVERC…", not the whole word: `NAME_W` clips the tag before it
        // clips the handle (`a_clipped_tier_tag_never_clips_the_handle_it_
        // trails` above), and a real handle plus zone already spends most
        // of the cell. The fragment is still unambiguous — bare `p.name`
        // prints none of it.
        assert!(
            texts.iter().any(|t| t.contains("[OVERC")),
            "the party roster row should carry its rarity tag: {texts:?}"
        );
    }

    /// The group action bar is one unbroken line drawn with no wrap and no
    /// clip (unlike the tactical bar's `strip::fitting`), so a longer row —
    /// `[R]esolve` added roughly twelve cells to it — is a measured question
    /// rather than a hope. Built through `action_bar_line`, the same
    /// function `draw_battle` calls, so this measures what is actually
    /// drawn.
    ///
    /// **The worst case, built directly** rather than fished for with a
    /// seed search: `action_bar_line` is pure, and a seeded fight always
    /// carries usable items, so `[u]se item (no usable items)` — the only
    /// `unavailable` reason `battle_action_options` can produce, and the
    /// widest row on the bar — was never measured before. Five options and
    /// four party commands, every one of them advertised at once, which is
    /// the actual ceiling this line can reach. `[r]evert` is the fifth
    /// (todo #100 Task 6): `battle_action_options` offers it beside
    /// `[s]pecial` rather than instead of it, so an emulating party member
    /// with abilities shows both at once.
    #[test]
    fn the_group_action_bar_fits_the_screen() {
        use feral_processes_engine::battle::{ActionKind, PartyCommandKind, TargetSpec};

        let option = |kind, key, label: &str, target, unavailable: Option<&str>| ActionOption {
            kind,
            key,
            label: label.to_string(),
            detail: String::new(),
            target,
            unavailable: unavailable.map(str::to_string),
        };
        let options = vec![
            option(
                ActionKind::Attack,
                'a',
                "[a]ttack",
                TargetSpec::EnemyGroup,
                None,
            ),
            option(ActionKind::Defend, 'd', "[d]efend", TargetSpec::None, None),
            option(
                ActionKind::Special,
                's',
                "[s]pecial",
                TargetSpec::SpecialAbility,
                None,
            ),
            option(
                ActionKind::UseItem,
                'u',
                "[u]se item",
                TargetSpec::InventoryItem,
                Some("no usable items"),
            ),
            option(ActionKind::Revert, 'r', "[r]evert", TargetSpec::None, None),
        ];
        let command = |kind, key, label: &str, needs_target| PartyCommand {
            kind,
            key,
            label: label.to_string(),
            needs_target,
        };
        let party_commands = vec![
            command(PartyCommandKind::AllAttack, 'A', "[A]ll attack", false),
            command(PartyCommandKind::AllDefend, 'D', "[D] all defend", false),
            command(PartyCommandKind::AutoResolve, 'R', "[R]esolve", false),
            command(PartyCommandKind::JackOut, 'j', "[j]ack out", false),
        ];
        let line = action_bar_line(&options, &party_commands);

        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            let m = ui_metrics(h);
            let margin = m.inset * 2.0;
            let avail = w - margin * 2.0;
            crate::paint::with_painter(|p| {
                let taken = p.measure_ui_advance(&line, m.font_size);
                assert!(
                    taken <= avail,
                    "the group action bar overhangs its screen by {:.1}px at \
                     {w}x{h}: {line:?}",
                    taken - avail
                );
            });
        }
    }

    /// Every key the group fight's bar names is on the `?` sheet. The keys
    /// are read out of the bar's own `[k]` brackets (`[D] all defend` and
    /// `[x] release` are the irregular spellings), so a label that stops
    /// bracketing its key makes this fail rather than skip it. Party
    /// commands are the engine's own (`battle_party_commands`); the option
    /// labels are copies of what `battle_action_options` and
    /// `charge_action_options` author.
    #[test]
    fn every_key_on_the_group_bar_is_on_the_sheet() {
        use feral_processes_app_core::{ShortcutArea, shortcut_sheet_for};
        use feral_processes_engine::battle::{ActionKind, TargetSpec};

        let assets_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let game = feral_processes_engine::Game::new(
            0,
            feral_processes_engine::DifficultyMode::Forgiving,
            &assets_dir,
        )
        .expect("the assets parse");
        let option = |kind, key, label: &str| ActionOption {
            kind,
            key,
            label: label.to_string(),
            detail: String::new(),
            target: TargetSpec::None,
            unavailable: None,
        };
        let options = vec![
            option(ActionKind::Attack, 'a', "[a]ttack"),
            option(ActionKind::Defend, 'd', "[d]efend"),
            option(ActionKind::Special, 's', "[s]pecial"),
            option(ActionKind::UseItem, 'u', "[u]se item"),
            option(ActionKind::Revert, 'r', "[r]evert"),
            option(ActionKind::ChargeHold, 'h', "[h]old"),
            option(ActionKind::ChargeRelease, 'x', "[x] release"),
        ];
        let line = action_bar_line(&options, &game.battle_party_commands());
        let sheet = shortcut_sheet_for(ShortcutArea::ClassicBattle);

        let keys: Vec<&str> = line
            .split('[')
            .skip(1)
            .filter_map(|rest| rest.split_once(']').map(|(k, _)| k))
            .collect();
        assert_eq!(keys.len(), 12, "a bracketed key went missing: {line:?}");
        assert_eq!(keys[0], "?", "`?` leads the bar: {line:?}");
        for key in keys {
            assert!(
                sheet.lists(key),
                "the bar names [{key}], which the sheet does not list: {line:?}"
            );
        }
    }

    /// A `Game` that has learned every shipped species as an image —
    /// `resources::EmulationImages` has no public writer short of a real
    /// extraction, so this writes the whole census straight into
    /// `save::SaveData::emulation_images` and reloads, `savetool`'s own
    /// dump-edit-pack shape, entirely through public `save::` functions.
    fn game_with_every_image() -> feral_processes_engine::Game {
        use feral_processes_engine::save;
        use feral_processes_engine::{DifficultyMode, Game};

        let assets_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut game =
            Game::new(0, DifficultyMode::Forgiving, &assets_dir).expect("the assets parse");
        let species: Vec<String> = game.species_defs().into_iter().map(|d| d.id).collect();

        let tmp =
            std::env::temp_dir().join(format!("fp_gui_every_image_{}.bin", std::process::id()));
        game.save(&tmp).expect("the fixture must save");
        let mut data = save::load_from_file(&tmp).expect("the fixture save must load back");
        data.emulation_images = species;
        save::save_to_file(&tmp, &data).expect("the edited save must write back");
        let game = Game::load(&tmp, &assets_dir).expect("the edited save must load");
        let _ = std::fs::remove_file(&tmp);
        game
    }

    /// This popup does not scroll (`Mode::BattleEmulate`/`Mode::
    /// TacticalEmulate`, todo #100 Task 6): a full image library — every
    /// shipped species, the ceiling `emulation_options()` can reach since
    /// nothing caps it — must still fit a 1280x720 `PopupSize::Large`
    /// popup's row count, and the widest row (`draw_battle_emulate_menu`'s
    /// and `draw_tactical_emulate`'s shared format) its body width.
    #[test]
    fn a_full_image_library_fits_the_picker_popup_at_1280x720() {
        let game = game_with_every_image();
        let options = game.emulation_options();
        assert!(
            !options.is_empty(),
            "test premise: the fixture must learn something"
        );
        let m = ui_metrics(720.0);
        let cap = popup_max_rows(720.0, PopupSize::Large, &m);
        // `< cap` rather than `+ 1 <= cap`: the title row both draw
        // functions prepend is the `+ 1`, folded into the strict
        // inequality per clippy's `int_plus_one`.
        assert!(
            options.len() < cap,
            "a full image library is {} rows plus a title into a {cap}-row \
             popup at 1280x720",
            options.len()
        );

        let body = popup_body_width(1280.0, PopupSize::Large, &m);
        crate::paint::with_painter(|p| {
            for (i, o) in options.iter().enumerate() {
                // Built through the same function `draw_battle_emulate_menu`
                // and `draw_tactical_emulate` both call, not a copy of the
                // format string — a copy measured whatever it happened to
                // build rather than what the picker actually draws, which
                // is how `[10]`..`[17]` (unreachable through any keypress
                // past `DIGIT_ROWS`) passed this census once already.
                let label = super::emulation_row_label(i, o, true);
                assert!(
                    label.starts_with(&format!("[{}]", menu_shortcut(i))),
                    "row {i} must be labelled with the key that actually \
                     selects it, `menu_shortcut({i})` — not a bare index — \
                     or the 10th-and-later image reads a number no keypress \
                     reaches: {label:?}"
                );
                let width = p.measure_ui_advance(&label, m.font_size);
                assert!(
                    width <= body,
                    "an image row draws {width}px into a {body}px body at \
                     1280x720: {label:?}"
                );
            }
        });
    }
}

#[cfg(test)]
mod scroll_hint_tests {
    use super::*;

    /// A pane showing the whole round says nothing — the hint is drawn over
    /// the pane's own last row, and one standing there permanently would
    /// cost a line of narration on every fight to say "nothing is hidden".
    #[test]
    fn a_pane_showing_everything_has_no_hint() {
        let pane = BattlePane {
            rows: Vec::new(),
            above: 0,
            below: 0,
        };
        assert_eq!(scroll_hint(&pane), None);
    }

    /// The count is what makes the hint worth the pixels: "there is more"
    /// leaves the player guessing whether one line or twenty scrolled past,
    /// and it is gone from every screen in the game either way.
    #[test]
    fn each_direction_is_named_with_its_count_and_its_key() {
        let above_only = BattlePane {
            rows: Vec::new(),
            above: 4,
            below: 0,
        };
        let hint = scroll_hint(&above_only).expect("hidden lines should raise a hint");
        assert!(hint.contains('4'), "the count is missing from {hint:?}");
        assert!(hint.contains("Up/Down"), "the key is missing from {hint:?}");

        let both = BattlePane {
            rows: Vec::new(),
            above: 4,
            below: 2,
        };
        let hint = scroll_hint(&both).expect("hidden lines should raise a hint");
        assert!(
            hint.contains('4') && hint.contains('2'),
            "a window with narration on both sides should name both: {hint:?}"
        );
    }
}

#[cfg(test)]
mod reveal_tests {
    /// Both log panes show the *tail* of what they are given, not the head:
    /// once narration outgrows the pane, new lines have to push old ones up
    /// and out. Taking the head instead would freeze the pane on the
    /// opening lines and never show the round the player just fought.
    #[test]
    fn a_pane_shows_the_newest_lines_once_it_overflows() {
        let revealed: Vec<String> = (0..10).map(|i| format!("line {i}")).collect();
        let capacity = 3;

        let shown: Vec<&String> = revealed
            .iter()
            .skip(revealed.len().saturating_sub(capacity))
            .collect();

        assert_eq!(shown, vec!["line 7", "line 8", "line 9"]);
    }

    /// Fewer lines than the pane holds must all be drawn — `saturating_sub`
    /// rather than a subtraction that would underflow to a huge skip and
    /// draw nothing at all.
    #[test]
    fn a_pane_that_is_not_full_shows_everything() {
        let revealed = ["line 0", "line 1"];
        let capacity = 10;

        let shown: Vec<&&str> = revealed
            .iter()
            .skip(revealed.len().saturating_sub(capacity))
            .collect();

        assert_eq!(shown.len(), 2);
    }
}
