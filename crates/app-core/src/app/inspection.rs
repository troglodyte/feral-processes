//! Aiming the inspector at a tile, and the manifest screen it opens.

use crate::app::sites_hub::{WALK_TO_BOARD, WALK_TO_TRADE};
use crate::*;
use feral_processes_engine::tuning::EXAMINE_RANGE_TILES;
use feral_processes_engine::{
    ExamineDir, InspectTarget, ManifestSubject, ProgramPoints, StatOwner,
};

/// `Mode::StructureManifest`: the structure whose sheet is on show, whatever
/// the inspector found in the direction pointed, or the BESIDE YOU entry's
/// Info page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructureManifestScreen {
    pub structure: Entity,
}

/// `Mode::Manifest`, and `Mode::Dossier` over the same subject: whose sheet
/// is on show, which face of it, and which screen opened it, so Esc knows
/// where it goes back to. `Copy`, so a side trip (the dossier, the memories
/// page, the Points screen, the level-up report) can hold the whole sheet
/// by value and re-open it on Esc, where `go` could not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManifestScreen {
    /// The player, a program you own, or the wild one `x` just found.
    pub subject: Entity,
    /// Reset by leaving the sheet; paging between subjects keeps it.
    pub tab: ManifestTab,
    pub origin: ManifestOrigin,
}

impl ManifestScreen {
    pub fn new(subject: Entity, origin: ManifestOrigin) -> Self {
        Self {
            subject,
            tab: ManifestTab::default(),
            origin,
        }
    }
}

/// `Mode::CellDescribe`: the paragraph on show. Held rather than re-derived
/// per frame because it is a function of the party's *facing* at the moment
/// `x` was pressed, and the popup must not change under the player if
/// something later moves them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellDescribeScreen {
    pub text: Option<String>,
}

impl App {
    /// Picks a direction (arrows/hjkl) and inspects the first creature the
    /// engine finds stepping that way from the player, rather than picking
    /// from a numbered list of grid coordinates.
    pub(crate) fn handle_inspect_direction_key(&mut self, key: GameKey) {
        let Some(run) = &mut self.run else { return };
        let game = &mut run.game;
        // Underground the four keys are read in view space and describe a
        // cell, because `Position` is pinned to the surface entrance tile
        // down there and a scan of it would report the base as lying that
        // way. `Game::find_target_in_direction` refuses underground for the
        // same reason.
        if game.is_underground() {
            let dir = match key {
                GameKey::Up | GameKey::Char('k') => ExamineDir::Ahead,
                GameKey::Down | GameKey::Char('j') => ExamineDir::Underfoot,
                GameKey::Left | GameKey::Char('h') => ExamineDir::Left,
                GameKey::Right | GameKey::Char('l') => ExamineDir::Right,
                _ => return,
            };
            let text = game.describe_view_direction(dir);
            self.status_line = None;
            self.enter(ScreenState::CellDescribe(CellDescribeScreen { text }));
            return;
        }
        let dir = match key {
            GameKey::Up | GameKey::Char('k') => Some((0, -1)),
            GameKey::Down | GameKey::Char('j') => Some((0, 1)),
            GameKey::Left | GameKey::Char('h') => Some((-1, 0)),
            GameKey::Right | GameKey::Char('l') => Some((1, 0)),
            _ => None,
        };
        let Some((dx, dy)) = dir else { return };
        match game.find_target_in_direction(dx, dy, EXAMINE_RANGE_TILES) {
            Some(InspectTarget::Creature(entity)) => {
                self.status_line = None;
                self.enter(ScreenState::Manifest(ManifestScreen::new(
                    entity,
                    ManifestOrigin::Map,
                )));
            }
            Some(InspectTarget::Structure(entity)) => {
                self.status_line = None;
                self.enter(ScreenState::StructureManifest(StructureManifestScreen {
                    structure: entity,
                }));
            }
            // A trader gets its own line rather than a manifest: it has no
            // `Stats` for a sheet to draw and nothing may target one as a
            // combat participant. `Mode::CellDescribe` is already the screen
            // for "here is what that is", which is why this needs no mode of
            // its own.
            Some(InspectTarget::Caravan(entity)) => {
                let text = game.caravan_blurb(entity);
                self.status_line = None;
                self.enter(ScreenState::CellDescribe(CellDescribeScreen { text }));
            }
            // A build site takes the caravan's shape and for the caravan's
            // reason: there is no structure standing there yet, so a
            // structure sheet would draw a machine with no stock, no status
            // and no tier. What the player wants is what is still to be
            // carried to it, which is one line.
            Some(InspectTarget::BuildSite(entity)) => {
                let text = game.build_site_blurb(entity);
                self.status_line = None;
                self.enter(ScreenState::CellDescribe(CellDescribeScreen { text }));
            }
            // A settlement gets the shape `Caravan` and `BuildSite` above
            // don't: it has a page of its own, `Mode::Settlement`, the same
            // one a bump opens — `Game::settlement_key` is the one bridge
            // from the `Entity` `InspectTarget` carries to the key both
            // doors render through, so the bump and `x` cannot drift into
            // two derivations of the same town.
            Some(InspectTarget::Settlement(entity)) => {
                let key = game.settlement_key(entity);
                self.status_line = None;
                match key {
                    Some(key) => self.enter(SettlementScreen::page(key)),
                    None => self.go(Mode::Playing),
                }
            }
            // An outpost takes `Settlement`'s own shape one fixture over —
            // its own page, `Mode::OutpostVisit`, the same one a bump opens.
            // `InspectTarget::Outpost` already carries the tile, so there is
            // no entity-to-key bridge to reach through here.
            Some(InspectTarget::Outpost(tile)) => {
                self.status_line = None;
                self.enter(OutpostScreen::visit(tile));
            }
            // Nothing standing there — but on the field the ray may still
            // have run into a wall, and a wall is now something with a name.
            // Asked only after the creature and structure arms, because a
            // program standing in front of a seam is the more interesting
            // answer.
            // Bound before the match rather than matched on directly:
            // `App::refuse` wants the whole of `self`, so the `game` borrow
            // has to have ended by the time the empty arm reports.
            None => {
                let described = game.describe_base_rock(dx, dy, EXAMINE_RANGE_TILES);
                match described {
                    Some(text) => {
                        self.status_line = None;
                        self.enter(ScreenState::CellDescribe(CellDescribeScreen {
                            text: Some(text),
                        }));
                    }
                    None => {
                        self.refuse("Nothing in that direction.");
                        self.go(Mode::Playing);
                    }
                }
            }
        }
    }

    /// The structure sheet is read-only and reached only from the map, so
    /// there is no list to page through and no origin to return to — unlike
    /// `Mode::Manifest`, whose ←/→ exist because it has `manifest_subjects`.
    /// Any key leaves, the way a plain popup does.
    pub(crate) fn handle_structure_manifest_key(&mut self, key: GameKey) {
        // `B` is uppercase because lowercase letters select rows; a sheet
        // with no row to select is no excuse to break that for the next one.
        let Some(&StructureManifestScreen { structure: bay }) =
            self.place.structure_manifest_screen()
        else {
            return;
        };
        if key == GameKey::Char('B')
            && self
                .game()
                .is_some_and(|g| super::breeding::bay_has_room(g, bay))
        {
            // A standing bay puts this page on the base report's rail, so
            // the cursor starts in the page, not on a rail it never saw.
            self.hub_on_rail = false;
            self.enter(ScreenState::Breed(BreedScreen::at_bay(bay)));
            return;
        }
        // The hub's Info page is left by the hub's own keys, not by any key.
        if self.hub_at().is_some() {
            self.structure_verb(key);
            return;
        }
        self.close_screen();
    }

    /// The structure verbs on a BESIDE YOU entry's Info tab: work it, upgrade
    /// it, demolish it. Each is the door the old Structures launcher called
    /// (`Game::work_structure`, the upgrade and demolish flows), aimed at
    /// this entry's structure, so a refusal is that door's own sentence.
    fn structure_verb(&mut self, key: GameKey) {
        let GameKey::Char(verb @ ('W' | 'U' | 'X')) = key else {
            return;
        };
        let Some(entity) = self.held_structure() else {
            return;
        };
        let Some(game) = self.game_mut() else { return };
        // The entry's entity, not a re-look by direction: that lookup matches
        // only a structure's anchor tile, so a wide one touched elsewhere is
        // "nothing there".
        let Some(found) = game.structure_view(entity) else {
            return;
        };
        match verb {
            'W' => {
                let outcome = game.work_structure(entity);
                self.report(outcome);
                self.go(Mode::Playing);
            }
            'U' => self.upgrade_found(found),
            _ => self.demolish_found(found),
        }
        // Every verb ends outside the hub: on the map, or on a picker (the
        // upgrade's program, a Home's demolish confirmation) that is not one
        // of this structure's tabs. Holding the entry on would have
        // `refresh_beside` read the picker's mode as a tab the structure no
        // longer offers and pull the player back to its first page.
        self.hub_place = None;
        self.hub_rail_seen = None;
    }

    /// The cell description is read-only and reached only from the corridor
    /// view, so there is nothing to page through and no origin to return to.
    /// Any key leaves, the way a plain popup does.
    pub(crate) fn handle_cell_describe_key(&mut self, _key: GameKey) {
        self.close_screen();
    }

    /// The settlement page: `Mode::CompanionMemories`'s shape, Esc plus one
    /// more key now that Phase 3 ships the market, rather than
    /// `Mode::CellDescribe`'s "any key leaves" above. A settlement page is
    /// reached by walking into the tile as often as by examining it, and a
    /// bump opens it on the same keypress that moved the player — a
    /// direction key still held down must not double as the dismissal the
    /// way it would if any key closed the screen.
    ///
    /// `[M]`, uppercase, for `lowercase-letters-are-row-selectors`'s reason
    /// even though this page has no rows to select — a modder's `blurb` is
    /// free text and a lowercase key would collide with a letter the prose
    /// happens to start a line with, if this page ever grows rows of its
    /// own.
    pub(crate) fn handle_settlement_key(&mut self, key: GameKey) {
        let town = self.place.settlement().map(SettlementScreen::key);
        match key {
            GameKey::Esc => {
                self.status_line = None;
                self.go(Mode::Playing);
            }
            // The reach check is asked *here* rather than left to the
            // screen, because `x` opens this page from anywhere inside
            // `EXAMINE_RANGE_TILES` while `Game::settlement_reach` is
            // Chebyshev 1 — so a town read from across the map would open a
            // market whose `settlement_view` is `None`, which
            // `draw_settlement_market` draws as nothing at all.
            // `Game::broker_reach`'s split, one vendor over: reading a
            // board and trading at it are two questions.
            GameKey::Char('M') => {
                let reachable = self.run.as_mut().is_some_and(|run| {
                    town.is_some_and(|key| run.game.settlement_view(key).is_some())
                });
                let Some(key) = town.filter(|_| reachable) else {
                    self.refuse(WALK_TO_TRADE);
                    return;
                };
                if let Some(game) = self.game_mut() {
                    game.record_shelf_seen(key);
                }
                self.enter(SettlementScreen::market(key));
            }
            // `[J]` for jobs, and the same reach check for the same reason:
            // `Game::settlement_board` answers `None` from across the map,
            // which the screen would draw as a board with nothing on it.
            GameKey::Char('J') => {
                let reachable = self.run.as_mut().is_some_and(|run| {
                    town.is_some_and(|key| run.game.settlement_board(key).is_some())
                });
                let Some(key) = town.filter(|_| reachable) else {
                    self.refuse(WALK_TO_BOARD);
                    return;
                };
                self.menu_selected = 0;
                self.enter(SettlementScreen::board(key));
            }
            // `[G]` for a gift, and **no reach check of its own**, unlike
            // `[M]` and `[J]` above. Those two open a *screen* whose view
            // answers `None` from across the map, which would draw as an
            // empty market; this calls a door that refuses in its own words
            // and puts the reach rule in one place rather than two.
            GameKey::Char('G') => {
                let Some(key) = town else {
                    return;
                };
                let outcome = match self.game_mut() {
                    Some(game) => game.request_program_gift(key),
                    None => return,
                };
                self.report(outcome);
            }
            // `[T]` for travel. On success the page **must** close: the
            // party is no longer standing there, and a page left open would
            // be describing a town on the other side of the map.
            GameKey::Char('T') => {
                let Some(key) = town else {
                    return;
                };
                let outcome = match self.game_mut() {
                    Some(game) => game.travel_to_anchor(key),
                    None => return,
                };
                let went = outcome.is_ok();
                self.report(outcome);
                if went {
                    self.go(Mode::Playing);
                    // **`after_world_action` itself, not a copy of it** —
                    // `finish_compile`'s rule, and travel is the same kind
                    // of path: its ticks are ordinary game ticks and can
                    // open a fight or end the run exactly as a move's can.
                    // Without this the map is drawn over a live battle
                    // until the player's next world action, and a
                    // notification can take the screen mid-fight.
                    self.after_world_action(true, false, 0);
                }
            }
            _ => {}
        }
    }

    /// You, then every program you own — everyone the manifest can page
    /// through with ←/→. A wild program reached via `x` is deliberately not
    /// in here: it is not yours to page to, and paging away from it would be
    /// a one-way trip.
    pub fn manifest_subjects(&mut self) -> Vec<Entity> {
        self.game_mut()
            .map(|game| game.manifest_subjects())
            .unwrap_or_default()
    }

    /// The Programs page's "Read a manifest" row: the sheet opens on subject 0,
    /// which is you, and ←/→ or a row key reaches everyone else.
    pub(crate) fn open_menu_manifest(&mut self) {
        let Some(&first) = self.manifest_subjects().first() else {
            return;
        };
        self.status_line = None;
        self.enter(ScreenState::Manifest(ManifestScreen::new(
            first,
            ManifestOrigin::Menu,
        )));
    }

    /// Unlike the popup this replaced, the manifest doesn't close on any key
    /// — ←/→ page between subjects, so only Esc leaves.
    pub(crate) fn handle_manifest_key(&mut self, key: GameKey) {
        let Some(&sheet) = self.place.manifest_screen() else {
            return;
        };
        if key == GameKey::Char('W') {
            self.start_watching();
            return;
        }
        // Uppercase, because a lowercase letter is a row selector on every
        // screen in this game. The dossier holds the sheet itself, so the
        // two cannot be about two different bodies.
        if key == GameKey::Char('D') {
            self.status_line = None;
            self.enter(ScreenState::Dossier(sheet));
            return;
        }
        if key == GameKey::Char('R') {
            self.open_manifest_memories();
            return;
        }
        // Off a hub the sheet owns Tab; on one the hub does, and the arrows
        // walk the faces instead.
        let in_hub = self.hub_at().is_some();
        if key == GameKey::Tab && !in_hub {
            self.toggle_manifest_tab();
            return;
        }
        if in_hub && matches!(key, GameKey::Left | GameKey::Right) {
            self.step_manifest_face(if key == GameKey::Right { 1 } else { -1 });
            return;
        }
        if self.manifest_tab() == ManifestTab::Stats {
            if key == GameKey::Char('L') && self.manifest_is_own() {
                self.reopen_level_up();
                return;
            }
            if key == GameKey::Char('H') {
                self.toggle_hold_points();
                return;
            }
            if key == GameKey::Char('S') {
                self.open_manifest_points();
                return;
            }
        }
        if key == GameKey::Esc {
            self.leave_manifest();
            return;
        }
        self.manifest_nav_key(key);
    }

    /// The keys that move the sheet along the rail, shared by the manifest
    /// and the dossier so the two cannot disagree about them. ↑/↓ and ←/→
    /// page.
    ///
    /// The arrows are matched here and never reach `selected_index`, which
    /// would also move `menu_selected` — the roster's parked row.
    pub(crate) fn manifest_nav_key(&mut self, key: GameKey) {
        match key {
            GameKey::Left | GameKey::Up => self.page_manifest(-1),
            GameKey::Right | GameKey::Down => self.page_manifest(1),
            _ => {}
        }
    }

    /// Steps the sheet `step` subjects along the rail, wrapping. A wild
    /// program isn't on the rail, so there is nothing to step from.
    pub(crate) fn page_manifest(&mut self, step: isize) {
        let subjects = self.manifest_subjects();
        let Some(current) = self.manifest_rail_position(&subjects) else {
            return;
        };
        let next = (current as isize + step).rem_euclid(subjects.len() as isize) as usize;
        self.show_manifest_subject(subjects[next]);
    }

    fn manifest_rail_position(&self, subjects: &[Entity]) -> Option<usize> {
        let subject = self.place.manifest_sheet()?.subject;
        subjects.iter().position(|&s| s == subject)
    }

    fn show_manifest_subject(&mut self, subject: Entity) {
        if let Some(sheet) = self.place.manifest_sheet_mut() {
            sheet.subject = subject;
        }
        self.fit_manifest_tab();
    }

    /// Paging crosses between the player and programs, which do not share
    /// faces: a tab the new subject lacks would draw with no tab lit and
    /// leave the Stats keys unbound, so it falls back to Stats.
    fn fit_manifest_tab(&mut self) {
        let owned = self
            .manifest_subject()
            .is_some_and(|e| self.game().is_some_and(|g| g.is_owned_program(e)));
        let has_face = match self.manifest_tab() {
            ManifestTab::Stats => true,
            ManifestTab::Social | ManifestTab::Talk => owned,
            ManifestTab::Score => self.manifest_is_own(),
        };
        if !has_face && let Some(sheet) = self.place.manifest_sheet_mut() {
            sheet.tab = ManifestTab::Stats;
        }
    }

    /// Whether the sheet is the player's own, the one face `L` answers on.
    pub fn manifest_is_own(&self) -> bool {
        self.game().is_some_and(|g| {
            self.place.manifest_sheet().map(|s| s.subject) == Some(g.player_entity())
        })
    }

    /// Only an owned program has SOCIAL and TALK faces, and only the player a
    /// SCORE face; on anyone else the key is
    /// not bound, so the tab can never be left pointing at nothing.
    fn toggle_manifest_tab(&mut self) {
        let faces = self.manifest_faces();
        let at = faces.iter().position(|&f| f == self.manifest_tab());
        if let Some(sheet) = self.place.manifest_sheet_mut() {
            sheet.tab = faces[at.map_or(0, |i| (i + 1) % faces.len())];
        }
    }

    /// The faces the sheet has, in order: an owned program's Stats, Social
    /// and Talk, the player's Stats and Score, and Stats alone for anyone
    /// else.
    fn manifest_faces(&self) -> Vec<ManifestTab> {
        let owned = self
            .manifest_subject()
            .is_some_and(|e| self.game().is_some_and(|g| g.is_owned_program(e)));
        if owned {
            vec![ManifestTab::Stats, ManifestTab::Social, ManifestTab::Talk]
        } else if self.manifest_is_own() {
            vec![ManifestTab::Stats, ManifestTab::Score]
        } else {
            vec![ManifestTab::Stats]
        }
    }

    /// Inside a hub the sheet's faces are the page's own cursor, so
    /// `Tab` is the hub's and `→` steps toward the last face, stopping
    /// there; `←` steps back and, off the first face, is the hub's and
    /// returns to the rail (`App::screen_claims`).
    pub(crate) fn step_manifest_face(&mut self, step: isize) {
        let faces = self.manifest_faces();
        let at = faces
            .iter()
            .position(|&f| f == self.manifest_tab())
            .unwrap_or(0);
        let to = (at as isize + step).clamp(0, faces.len() as isize - 1);
        if let Some(sheet) = self.place.manifest_sheet_mut() {
            sheet.tab = faces[to as usize];
        }
    }

    /// The sheet's program, when it is one with points to hold and spend: a
    /// seated program. `H` and `S` are not bound on anyone else.
    fn pointed_program(&self) -> Option<(Entity, ProgramPoints)> {
        let entity = self.place.manifest_sheet()?.subject;
        match self.game()?.manifest(entity)?.subject {
            ManifestSubject::Program(p) => p.points.map(|points| (entity, points)),
            ManifestSubject::Player(_) => None,
        }
    }

    /// `H` on a Stats tab: bank this program's level-ups instead of spending
    /// them, or spend the bank and go back to spending as it levels.
    fn toggle_hold_points(&mut self) {
        let Some((program, points)) = self.pointed_program() else {
            return;
        };
        let Some(game) = self.game_mut() else { return };
        match game.set_hold_points(program, !points.holding) {
            Ok(()) => self.status_line = None,
            Err(why) => self.refuse(format!("Cannot change that: {why:?}.")),
        }
    }

    /// `S` on a Stats tab: the Points screen for this program, which
    /// `open_stat_allocation` refuses at no points.
    fn open_manifest_points(&mut self) {
        let Some((program, _)) = self.pointed_program() else {
            return;
        };
        let Some(&sheet) = self.place.manifest_screen() else {
            return;
        };
        let parked = self.menu_selected;
        self.open_stat_allocation(
            StatOwner::Program(program),
            AllocationOrigin::Manifest { parked, sheet },
        );
    }

    /// `R` on a sheet: the whole memories page behind its MEMORIES box.
    /// Esc comes back here, so the page holds the sheet.
    fn open_manifest_memories(&mut self) {
        let Some(&sheet) = self.place.manifest_screen() else {
            return;
        };
        let remembers = self
            .game()
            .and_then(|g| g.manifest(sheet.subject))
            .is_some_and(|v| v.remembers());
        if !remembers {
            self.refuse("Only a program you own carries memories.");
            return;
        }
        self.status_line = None;
        self.enter(ScreenState::Memories(MemoriesScreen {
            program: sheet.subject,
            origin: MemoriesOrigin::Sheet(sheet),
            return_row: self.menu_selected,
        }));
    }

    /// The dossier is a page, not a menu: Esc and the rail keys are bound, and
    /// Esc steps back to the manifest it was opened from rather than out to
    /// wherever that manifest came from — `leave_manifest`'s job stays
    /// `leave_manifest`'s.
    pub(crate) fn handle_dossier_key(&mut self, key: GameKey) {
        let Some(&sheet) = self.place.dossier_screen() else {
            return;
        };
        if key == GameKey::Esc {
            self.status_line = None;
            self.enter(ScreenState::Manifest(sheet));
            return;
        }
        self.manifest_nav_key(key);
    }

    /// `W` on a manifest: put the map's camera on this program and go watch
    /// it.
    ///
    /// **Drops the whole sheet rather than backing into the list it was
    /// opened from**, which is where the roster route reaches this. Watching
    /// happens on the map, so `leave_manifest`'s return-to-your-list rule is
    /// the wrong one here — there would be nothing to see behind the list.
    ///
    /// `Game::watch_position` is the one gate. The footer offers `W` exactly
    /// when it answers `Some`, so this refusal is only ever reached by a
    /// player pressing a key the screen did not advertise — but it is a
    /// sentence rather than a swallowed press, because a key that does
    /// nothing at all reads as the feature being broken.
    fn start_watching(&mut self) {
        let Some(subject) = self.place.manifest_sheet().map(|s| s.subject) else {
            return;
        };
        let watchable = self
            .game()
            .is_some_and(|g| g.watch_position(subject).is_some());
        if !watchable {
            self.refuse(
                "You can only watch a program the base is working — one in \
                 the party, in your hand, away on a sortie or standing guard \
                 isn't somewhere you can look.",
            );
            return;
        }
        if let Some(run) = &mut self.run {
            run.watching = Some(subject);
        }
        self.status_line = None;
        self.go(Mode::Playing);
    }

    /// Where the map's camera is centred, or `None` when it is on the party.
    ///
    /// **The read is also the release.** Asking `Game::watch_position` every
    /// frame and dropping `Run::watching` the moment it answers `None` is
    /// what makes "the program was dissolved / dispatched / taken into the
    /// party / the party went underground" one rule instead of a list of
    /// endings that grows a case short. The engine's door already knows all
    /// of them; nothing here restates any.
    pub fn watch_center(&mut self) -> Option<(i32, i32)> {
        let run = self.run.as_mut()?;
        let entity = run.watching?;
        let at = run.game.watch_position(entity);
        if at.is_none() {
            run.watching = None;
        }
        at
    }

    /// Esc from the manifest: back to the screen it was opened from — the
    /// Programs page, the roster, or the map.
    ///
    /// The roster re-highlights whoever the sheet was *showing* rather than
    /// the row originally picked — after paging with ←/→ those differ. It
    /// holds programs only, so a sheet paged onto the *player* has no row
    /// there, and the highlight is left standing where it was rather than
    /// snapped to the top — which is what `keeps_highlight` parks it for
    /// across the side trip.
    fn leave_manifest(&mut self) {
        let Some(&ManifestScreen {
            subject, origin, ..
        }) = self.place.manifest_screen()
        else {
            return;
        };
        match origin {
            ManifestOrigin::Map => self.go(Mode::Playing),
            ManifestOrigin::Menu => self.close_screen(),
            ManifestOrigin::Roster => {
                if let Some(row) = self.roster_row_of(Some(subject)) {
                    self.menu_selected = row;
                }
                self.go(self.roster_mode());
            }
        }
    }

    /// Where `entity` sits in the roster `Mode::Companion` lists, if it is in
    /// it at all. Read through `owned_pets` rather than `manifest_subjects`
    /// because those are two different lists — the roster has no player row,
    /// so their indices agree only by luck.
    fn roster_row_of(&mut self, entity: Option<Entity>) -> Option<usize> {
        let entity = entity?;
        self.game_mut()?
            .owned_pets()
            .iter()
            .position(|p| p.entity == entity)
    }
}
