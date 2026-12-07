//! The map's bottom key bar: what it says, decided here so the renderer only
//! draws it. The keys' meanings live in app-core, and so does which of them
//! work where the party stands.

use crate::{App, Mode, Walk};

/// One run of `(key, label)` segments; the renderer draws a divider between
/// runs.
pub type KeyGroup = Vec<(String, String)>;

/// Where the party stands, as far as the bar cares: which verbs on it can
/// do anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapLocale {
    Field,
    /// The field while the party can lay floor: on it or orthogonally
    /// beside it (`Game::in_base_reach`). Everything Field has, plus `v`.
    Base,
    Stack {
        market: bool,
    },
}

fn row(key: &str, label: &str) -> (String, String) {
    (key.to_string(), label.to_string())
}

/// The map's own bar for `locale`, in priority order — the renderer takes
/// the longest prefix that fits, so what is last here is what goes first.
///
/// What is not here is in the shortcut popup (hold `?`), the discoverable
/// home for it, and `f` and `L` sit on the filter strip on the opposite border.
///
/// **The order is priority, not reading order, and the census is why.**
/// `the_keybar_fits_the_log_pane` (gui) measures what survives at the
/// smallest supported window. So the three screens that hold the rest come
/// first (after the Stack's crossing pair, which only it has).
///
/// **`D downed` sits with the screens rather than with the verbs**: it is a
/// store screen and not a field action — `D` opens the same page from the map
/// and from the pack (`App::handle_downed_programs_key`).
///
/// **`hjkl move` and `. wait` are deliberately not here.** Arrow keys walk as
/// well as `hjkl` does, so movement is the one verb a player finds without
/// being told.
///
/// `TAB` (expand/collapse the log pane) is not here either: the bar has no
/// room to spare for it, and the `?` popup is where it is discovered.
///
/// **`?` leads every map bar** because the bar cuts from the end, so it is
/// the last segment to go.
///
/// **The verbs are filtered by locale, because a key the bar names and the
/// place refuses reads as a bug.** `n` cuts only field rock; `t` finds a
/// trader only on the field or on a live Stack stall; `c` is not bound
/// underground at all. The Stack's own `g` and `o` take the room that frees,
/// though only about three verbs survive the cut at any supported size —
/// `o` only at 1920x1080 — so the order of the verbs matters more than
/// their number.
pub fn locale_keybar(locale: MapLocale, mining: bool) -> Vec<KeyGroup> {
    // A stall is the reason to stop on this cell, and the bar has room for
    // about three verbs, so its key leads rather than queueing past the cut.
    let mut verbs = match locale {
        MapLocale::Stack { market: true } => vec![row("t", "trade")],
        _ => Vec::new(),
    };
    verbs.push(row("a", "routine"));
    let field = matches!(locale, MapLocale::Field | MapLocale::Base);
    if locale == MapLocale::Base {
        // Right after the first verb: the bar keeps only about three, and
        // `v` is the one key the player could not find.
        verbs.push(row("v", "lay tile"));
    }
    if field {
        verbs.push(row("c", "collect"));
        verbs.push(row("n", if mining { "mine (on)" } else { "mine" }));
    }
    verbs.push(row("x", "examine"));
    if let MapLocale::Stack { .. } = locale {
        verbs.push(row("g", "map"));
        verbs.push(row("o", "adopt"));
    }
    verbs.push(row("e", "drain"));
    verbs.push(row("r", "recharge"));
    if field {
        verbs.push(row("t", "trade"));
    }
    verbs.push(row("s", "save"));
    let screens = vec![
        row("b", "base"),
        row("i", "pack"),
        row("D", "downed"),
        row("Esc", "menu"),
    ];
    if let MapLocale::Stack { .. } = locale {
        vec![
            vec![row("?", "keys"), row("< >", "ascend/descend")],
            screens,
            verbs,
        ]
    } else {
        let mut lead = vec![row("?", "keys")];
        lead.extend(screens);
        vec![lead, verbs]
    }
}

impl App {
    /// The map's bottom bar, one call for every state the map can be in:
    /// the plan's box cursor, a followed camera, a walk under way, then the
    /// map's own bar for where the party stands. A fight's bar is the
    /// renderer's to put over this one.
    ///
    /// Reads `watching` as it stands, so the caller asks
    /// `App::watch_center` first — that is what releases a camera whose
    /// program stopped answering.
    pub fn map_keybar(&self) -> Vec<KeyGroup> {
        if let Some(plan) = self.plan_keybar() {
            return vec![plan];
        }
        let clock = |rows: &mut KeyGroup| {
            rows.push(row("Space", if self.paused { "resume" } else { "pause" }));
            rows.push(row(",", "speed"));
        };
        // Only while the map is the screen: a popup over it takes `Esc` for
        // itself, and the camera stays held for when the popup closes.
        let on_map = self.mode() == Mode::Playing;
        if on_map && self.run.as_ref().is_some_and(|run| run.watching.is_some()) {
            let mut rows = vec![
                row("?", "keys"),
                row("↑↓←→", "step"),
                row("Esc", "stop watching"),
            ];
            clock(&mut rows);
            return vec![rows];
        }
        if on_map && let Some(Walk::Travel { .. }) = self.run.as_ref().and_then(|run| run.walk) {
            let mut rows = vec![row("?", "keys"), row("Esc", "stop walking")];
            clock(&mut rows);
            return vec![rows];
        }
        let Some(game) = self.game() else {
            return Vec::new();
        };
        let locale = if game.is_underground() {
            MapLocale::Stack {
                market: game.market_underfoot(),
            }
        } else if game.in_base_reach() {
            MapLocale::Base
        } else {
            MapLocale::Field
        };
        locale_keybar(locale, game.mining())
    }
}
