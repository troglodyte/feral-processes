//! Companion inspection and the three-page program fusion flow.

use crate::*;

impl App {
    /// Lists every tamed program you own, wherever it is. **The page is
    /// always on the rail, not `Locality::Base`**, though the join and the
    /// stand-down behind `P` are decided at home: hidden off-base it would
    /// take reading your own programs away four frames down along with the
    /// one thing that needed guarding. `add_companion` and
    /// `stand_down_companion` carry `require_field` themselves and refuse onto
    /// the status line, which is a sentence the player can act on rather than
    /// a row that is simply gone. See
    /// `seam:require-surface-used-to-mean-not-in-the-stack-and-ten-of` guard
    /// table.
    ///
    /// Every action on this screen acts on the highlight — `P` adds the
    /// highlighted program to the party or stands it down again, `<` and `>` shift it along the
    /// battle line, `N`/`E`/`W` rename, gear and wield it, `U` takes all of
    /// that gear back off, `M` reads its manifest — so a row's number or
    /// letter *only* moves the highlight.
    ///
    /// It used to toggle party membership on the spot, which meant a stray
    /// digit, or an Enter aimed at a screen that has never had one, stood a
    /// party member down with nothing to undo it but noticing.
    pub(crate) fn handle_companion_key(&mut self, key: GameKey) {
        if self.companion_action(key) {
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let rows = game.owned_pets().len();
        // Highlight only. Enter resolves to `menu_selected.min(len - 1)`, so
        // it reassigns the highlight to itself — inert, which is what this
        // screen wants it to be.
        if let Some(idx) = self.selected_index(key, rows) {
            self.menu_selected = idx;
        }
    }

    /// A member's page: the roster's keys, aimed at the member the page is
    /// held for. Up/Down pick nothing, since there is one program here.
    pub(crate) fn handle_party_member_key(&mut self, key: GameKey) {
        if let Some(HubPageKey::Member(member)) = self.hub_page().cloned() {
            self.select_member(member);
        }
        self.companion_action(key);
    }

    /// Puts the roster highlight on `member`, which is what every action
    /// key reads. Run on turning to a member's page and before each key, so
    /// a reorder or another page's highlight cannot aim a key elsewhere.
    pub(crate) fn select_member(&mut self, member: Entity) {
        let Some(game) = self.game_mut() else { return };
        if let Some(row) = game.owned_pets().iter().position(|p| p.entity == member) {
            self.menu_selected = row;
        }
    }

    /// The party member the held page names, `None` on any other page or
    /// outside the hub.
    pub fn held_member(&self) -> Option<Entity> {
        match self.hub_page()? {
            HubPageKey::Member(member) => Some(*member),
            _ => None,
        }
    }

    /// The screen the roster's side trips come back to: the held member's
    /// page when one is held, else the roster.
    pub(crate) fn roster_mode(&self) -> Mode {
        match self.hub_place.as_ref().map(|p| &p.key) {
            Some(HubPageKey::Member(_)) => Mode::PartyMember,
            _ => Mode::Companion,
        }
    }

    /// The keys that act on the highlighted program, from either screen.
    /// Answers whether it took the key.
    fn companion_action(&mut self, key: GameKey) -> bool {
        let shift = match key {
            GameKey::Char('<') | GameKey::Char(',') => Some(SlotShift::Forward),
            GameKey::Char('>') | GameKey::Char('.') => Some(SlotShift::Back),
            _ => None,
        };
        if let Some(shift) = shift {
            self.shift_party_slot(shift);
            return true;
        }
        match key {
            GameKey::Char('W') => self.toggle_wield(),
            GameKey::Char('N') => self.begin_rename(),
            GameKey::Char('E') => self.open_companion_equip(),
            GameKey::Char('P') => self.toggle_party_member(),
            GameKey::Char('M') => self.open_companion_manifest(),
            GameKey::Char('R') => self.open_companion_memories(),
            GameKey::Char('U') => self.strip_highlighted(),
            _ => return false,
        }
        true
    }

    /// Takes every piece of gear back off the highlighted program in one
    /// press, into your own cargo.
    ///
    /// A loop over `Game::unequip` rather than an engine verb of its own.
    /// Each slot is an independent removal that already logs its own line
    /// and spends its own tick, so stripping three slots here and stripping
    /// them one at a time through `E` and the picker cost the player exactly
    /// the same — an `unequip_all` in the engine would be a second variant
    /// of `unequip` with a different clock, and nothing outside this key
    /// would ever want it.
    ///
    /// The empty-slot refusal is **dropped**: over three slots it is the
    /// ordinary case rather than news, and `unequip` states it one slot at a
    /// time in a voice written for the picker. A program wearing nothing at
    /// all is the one case with something to say — three silent refusals
    /// leave no log line anywhere, so without this the key reads as broken.
    /// Any *other* refusal is surfaced as it comes and stops the sweep,
    /// since a game that has just said no to one slot will say no to the
    /// next two as well.
    fn strip_highlighted(&mut self) {
        let row = self.menu_selected;
        let Some(game) = self.game_mut() else { return };
        let Some((program, name)) = game
            .owned_pets()
            .get(row)
            .map(|p| (p.entity, p.name.clone()))
        else {
            return;
        };
        let mut stripped = 0;
        let mut refusal = None;
        for slot in EquipmentSlot::ALL {
            if game.worn(program, slot).is_none() {
                continue;
            }
            match game.unequip(program, slot) {
                Ok(()) => stripped += 1,
                Err(e) => {
                    refusal = Some(e);
                    break;
                }
            }
        }
        self.status_line = match (stripped, refusal) {
            (_, Some(e)) => Some(e),
            (0, None) => Some(format!("{name} isn't wearing anything.")),
            _ => None,
        };
    }

    /// Stands the highlighted program in the party, or stands it down if it
    /// is already there. Bound to an uppercase key for the reason `W`, `N`
    /// and `E` are: uppercase reaches app-core as a distinct key, so it can
    /// never be set off by a stray lowercase letter.
    ///
    /// Standing down is never refused; joining is, once the party is full,
    /// and that refusal is the one thing on this screen with something to
    /// say, so it goes to the status line.
    fn toggle_party_member(&mut self) {
        let row = self.menu_selected;
        let Some(game) = self.game_mut() else { return };
        let Some((entity, member)) = game
            .owned_pets()
            .get(row)
            .map(|p| (p.entity, p.party_slot.is_some()))
        else {
            return;
        };
        if member {
            // The guarded verb, not the mover: `remove_companion` is what
            // `wield_program` calls internally, and a guard inside it would
            // refuse wielding in the field.
            let outcome = game.stand_down_companion(entity);
            self.report(outcome);
        } else {
            let outcome = game.add_companion(entity);
            self.report(outcome);
        }
    }

    /// Types a new display name for the program picked with `N`; Enter
    /// commits it and blank clears back to the species name. Esc backs into
    /// the roster leaving the name alone.
    ///
    /// The entity comes from `pending_rename` rather than from
    /// `menu_selected`: `owned_pets` is not ordered by name today, but
    /// re-reading the highlight on Enter would silently rename whatever row
    /// happened to be under it if that ever changed.
    pub(crate) fn handle_rename_pet_key(&mut self, key: GameKey) {
        match key {
            GameKey::Esc => {
                if let Some(run) = &mut self.run {
                    run.pending_rename = None;
                }
                if let Some(run) = &mut self.run {
                    run.rename_input.clear();
                }
                self.mode = self.roster_mode();
            }
            GameKey::Backspace => {
                if let Some(run) = &mut self.run {
                    run.rename_input.pop();
                }
            }
            GameKey::Char(c)
                if !c.is_control()
                    && self.run.as_ref().is_some_and(|run| {
                        run.rename_input.chars().count()
                            < feral_processes_engine::MAX_CUSTOM_NAME_LEN
                    }) =>
            {
                if let Some(run) = &mut self.run {
                    run.rename_input.push(c);
                }
            }
            GameKey::Enter => {
                let name = self
                    .run
                    .as_mut()
                    .map(|run| std::mem::take(&mut run.rename_input))
                    .unwrap_or_default();
                let Some(entity) = self.run.as_mut().and_then(|run| run.pending_rename.take())
                else {
                    self.mode = self.roster_mode();
                    return;
                };
                let Some(game) = self.game_mut() else { return };
                // Always `Some`, even when empty: the engine reads a blank
                // as "drop the override", which is the only way back to the
                // species name. `None` here would mean "leave it alone".
                let outcome = game.rename_companion(entity, Some(name));
                self.report(outcome);
                self.mode = self.roster_mode();
            }
            _ => {}
        }
    }

    /// Opens the naming page for the highlighted program, seeded with the
    /// name it already carries so a small correction isn't a retype.
    ///
    /// Bound to an uppercase key for the reason `W` is. Unlike `W`, this one
    /// is advertised in the roster's help text.
    /// Opens the highlighted program's three equipment slots.
    ///
    /// Bound to an uppercase key for the reason `toggle_wield` gives:
    /// uppercase reaches app-core as a distinct key.
    fn open_companion_equip(&mut self) {
        let row = self.menu_selected;
        let Some(game) = self.game_mut() else { return };
        let Some(program) = game.owned_pets().get(row).map(|p| p.entity) else {
            return;
        };
        if let Some(run) = &mut self.run {
            run.pending_equip_program = Some(program);
        }
        self.status_line = None;
        // The roster's highlight indexes a different list from the three
        // slots, and can sit well past their end.
        self.menu_selected = 0;
        self.mode = Mode::CompanionEquip;
    }

    /// Opens the highlighted program's stat sheet — the same manifest the
    /// Programs page's picker and the map's `x` open, reached from the screen
    /// the player is already comparing programs on.
    ///
    /// Handled before `selected_index` and bound to an uppercase key for the
    /// reason `open_companion_equip` gives. Unlike that one it leaves
    /// `menu_selected` alone: the manifest indexes nothing with it, and the
    /// parked row is what Esc comes back to when ←/→ has paged the sheet onto
    /// the player, who has no roster row of their own.
    fn open_companion_manifest(&mut self) {
        let row = self.menu_selected;
        let Some(game) = self.game_mut() else { return };
        let Some(program) = game.owned_pets().get(row).map(|p| p.entity) else {
            return;
        };
        if let Some(run) = &mut self.run {
            run.pending_manifest = Some(program);
        }
        if let Some(run) = &mut self.run {
            run.manifest_origin = ManifestOrigin::Roster;
        }
        self.status_line = None;
        self.mode = Mode::Manifest;
    }

    /// Opens what the highlighted program remembers.
    ///
    /// Handled before `selected_index` and bound to an uppercase key for the
    /// reason `open_companion_equip` gives. Like `open_companion_manifest`
    /// and unlike that one it **leaves `menu_selected` alone**: the page
    /// indexes nothing with it, and the parked row is what Esc comes back to.
    fn open_companion_memories(&mut self) {
        let row = self.menu_selected;
        let origin = self.roster_mode();
        let Some(run) = &mut self.run else { return };
        let Some(program) = run.game.owned_pets().get(row).map(|p| p.entity) else {
            return;
        };
        run.pending_memory_program = Some(program);
        run.memories_origin = origin;
        run.memories_return_row = row;
        self.status_line = None;
        self.mode = Mode::CompanionMemories;
    }

    /// What `pending_memory_program` remembers. Nothing on it is picked, so
    /// Esc and scrolling are its only keys: Up/Down move `menu_selected`,
    /// which the page draws as its scroll position exactly as the history
    /// screen does. The roster's row is parked in `memories_return_row` for
    /// the page's duration and restored on Esc.
    pub(crate) fn handle_companion_memories_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_memory_program = None;
            }
            self.status_line = None;
            self.menu_selected = self.run.as_ref().map_or(0, |run| run.memories_return_row);
            self.mode = self
                .run
                .as_ref()
                .map_or(Mode::Companion, |run| run.memories_origin);
            return;
        }
        // The rows the renderer draws, `memory_report`'s own count: a
        // highlight past the last entry would scroll to nothing.
        let rows = match (
            self.game(),
            self.run.as_ref().and_then(|run| run.pending_memory_program),
        ) {
            (Some(game), Some(program)) => game.memory_report(program).len(),
            _ => 0,
        };
        self.scroll(key, rows);
    }

    /// The slot page for `pending_equip_program`: three rows, each opening
    /// the same `Mode::EquipSwap` picker the inventory uses, with the target
    /// set so the swap lands on the program rather than the player.
    pub(crate) fn handle_companion_equip_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_equip_program = None;
            }
            self.status_line = None;
            self.mode = self.roster_mode();
            return;
        }
        let Some(program) = self.run.as_ref().and_then(|run| run.pending_equip_program) else {
            self.mode = self.roster_mode();
            return;
        };
        // The same three rows the inventory leads with, so they answer `[I]`
        // the same way — about the program wearing them, not the player.
        if key == GameKey::Char('I') {
            let slot = EquipmentSlot::ALL[self.menu_selected.min(EquipmentSlot::ALL.len() - 1)];
            self.inspect_worn(Some(program), slot, Mode::CompanionEquip);
            return;
        }
        // Before `selected_index`, which would read the letter as a row pick.
        if key == GameKey::Char('A') {
            self.autofit(program);
            return;
        }
        let Some(idx) = self.selected_index(key, EquipmentSlot::ALL.len()) else {
            return;
        };
        let slot = EquipmentSlot::ALL[idx];
        let Some(game) = self.game_mut() else { return };
        let name = game
            .owned_pets()
            .into_iter()
            .find(|p| p.entity == program)
            .map(|p| p.name)
            .unwrap_or_else(|| "That program".to_string());
        // An occupied slot always offers to be emptied, so an empty picker
        // only arises for a bare slot with nothing in cargo that fits — a
        // dead end, reported here the way the player's own picker reports it.
        if equip_swap_rows(game, program, slot).is_empty() {
            let line = format!("Nothing in cargo fits {name}'s {} slot.", slot.label());
            self.refuse(line);
            return;
        }
        if let Some(run) = &mut self.run {
            run.pending_swap_slot = Some(slot);
        }
        if let Some(run) = &mut self.run {
            run.pending_swap_target = Some(program);
        }
        self.menu_selected = 0;
        self.mode = Mode::EquipSwap;
    }

    fn begin_rename(&mut self) {
        let row = self.menu_selected;
        let Some(run) = &mut self.run else { return };
        let Some(pet) = run.game.owned_pets().get(row).map(|p| p.entity) else {
            return;
        };
        run.rename_input = run.game.custom_name(pet).unwrap_or_default();
        run.pending_rename = Some(pet);
        self.mode = Mode::RenamePet;
    }

    /// Takes the highlighted program in hand as a weapon, or puts it down if
    /// it is the one already there.
    ///
    /// Handled before `selected_index` the way `<` and `>` are, and bound to
    /// an uppercase key on purpose: uppercase reaches app-core as a distinct
    /// key and is already used that way elsewhere.
    ///
    /// **Nothing on the screen names this key.** That omission is the whole
    /// feature — see `render::party`'s `ROSTER_KEYS`, which a gui test
    /// holds to it.
    fn toggle_wield(&mut self) {
        let row = self.menu_selected;
        let Some(game) = self.game_mut() else { return };
        let Some(pet) = game.owned_pets().get(row).map(|p| (p.entity, p.wielded)) else {
            return;
        };
        let result = if pet.1 {
            game.unwield_program()
        } else {
            game.wield_program(pet.0)
        };
        self.status_line = result.err();
    }

    /// Shifts the highlighted program one slot along the battle line, and
    /// moves the highlight with it — so repeated presses walk one member to
    /// the front rather than swapping the same pair back and forth. Safe to
    /// compute the new row arithmetically: `owned_pets` leads with the party
    /// in slot order, and the swap stays inside that prefix.
    fn shift_party_slot(&mut self, shift: SlotShift) {
        let row = self.menu_selected;
        let Some(game) = self.game_mut() else { return };
        let Some(entity) = game.owned_pets().get(row).map(|p| p.entity) else {
            return;
        };
        match game.move_party_member(entity, shift) {
            Ok(()) => {
                self.status_line = None;
                self.menu_selected = match shift {
                    SlotShift::Forward => row.saturating_sub(1),
                    SlotShift::Back => row + 1,
                };
            }
            Err(e) => self.status_line = Some(e),
        }
    }

    /// Picks the first of two tamed programs to fuse together. Draws from
    /// the whole roster rather than what's within `MENU_SCAN_RADIUS`:
    /// `Game::fuse_companions` has no distance requirement, so scanning by
    /// distance only hid programs left working across the map.
    pub(crate) fn handle_fuse_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let candidates = game.owned_pets();
        if let Some(idx) = self.selected_index(key, candidates.len()) {
            if let Some(run) = &mut self.run {
                run.pending_fuse_first = Some(candidates[idx].entity);
            }
            self.mode = Mode::FuseSecond;
        }
    }

    /// Picks which program to develop, then goes on to the one page that
    /// spends on it. Two pages for the same reason the refactor flow has two:
    /// which program is a separate decision from what to do to it.
    pub(crate) fn handle_develop_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let programs = game.owned_pets();
        if let Some(idx) = self.selected_index(key, programs.len()) {
            if let Some(run) = &mut self.run {
                run.pending_develop_target = Some(programs[idx].entity);
            }
            self.mode = Mode::DevelopProgram;
        }
    }

    /// Opens the next Kernel Ring on the chosen program and stays on this
    /// page, the way `handle_refactor_item_key` does: a player opening two
    /// rings in a row should not be sent back to pick the program again, and
    /// the page is where the ceiling it bought is shown. A refusal lands in
    /// the status line and the page holds.
    /// Confirms or backs out of a full talent refund on the program held in
    /// `pending_develop_target`.
    ///
    /// Backing out returns to `Mode::DevelopProgram` rather than
    /// `Mode::Develop`: the player was looking at one program's ladder and a
    /// declined confirmation should leave them there.
    pub(crate) fn handle_respec_talents_confirm_key(&mut self, key: GameKey) {
        let confirmed = match key {
            GameKey::Esc => Some(false),
            _ => self.yes_no(key),
        };
        match confirmed {
            Some(true) => {
                if let Some(target) = self.run.as_ref().and_then(|run| run.pending_develop_target)
                    && let Some(game) = self.game_mut()
                {
                    let outcome = game.respec_talents(target);
                    self.report(outcome);
                }
                self.mode = Mode::DevelopProgram;
            }
            Some(false) => self.mode = Mode::DevelopProgram,
            None => {}
        }
    }

    pub(crate) fn handle_develop_program_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_develop_target = None;
            }
            self.mode = Mode::Develop;
            return;
        }
        let Some(target) = self.run.as_ref().and_then(|run| run.pending_develop_target) else {
            self.mode = Mode::Develop;
            return;
        };
        if matches!(key, GameKey::Char('r') | GameKey::Char('R')) {
            let Some(game) = self.game_mut() else { return };
            let outcome = game.open_kernel_ring(target);
            self.report(outcome);
            return;
        }
        // Uppercase for `handle_perks_key`'s reason — lowercase letters label
        // rows — and not `R`, which the kernel ring above already holds.
        if key == GameKey::Char('X') {
            self.mode = Mode::RespecTalentsConfirm;
            return;
        }
        // The ladder's pickable rows are the next untaken tier's choices —
        // the same rows the screen draws — so the row the player is looking at
        // and the row this buys cannot disagree. Whether they can *afford* one
        // is deliberately not asked here: `take_talent` refuses and says where
        // points come from, and a second copy of that sentence in app-core is
        // the drift `ability_unavailable`'s row fragments already cost once.
        let rows = self
            .game_mut()
            .map(|g| g.talent_options(target))
            .unwrap_or_default();
        let next_tier = rows
            .iter()
            .map(|r| r.tier)
            .find(|tier| !rows.iter().any(|r| r.tier == *tier && r.taken));
        let offered: Vec<_> = rows
            .into_iter()
            .filter(|r| Some(r.tier) == next_tier)
            .map(|r| r.id)
            .collect();
        if let Some(idx) = self.selected_index(key, offered.len()) {
            let Some(game) = self.game_mut() else { return };
            let outcome = game.take_talent(target, &offered[idx]);
            self.report(outcome);
            // The list the highlight was drawn against just moved on to the
            // next tier, and the mode has not changed, so `handle_key`'s own
            // reset never fires — the same trap `handle_refactor_item_key`
            // clamps for, and a talent is just as permanent as an upgrade.
            self.menu_selected = 0;
        }
    }

    /// Picks which program to permanently upgrade, then goes on to what to
    /// spend on it. Two pages rather than one, mirroring the routine install
    /// flow: which program and which upgrade are separate decisions, and the
    /// second list is short enough to read only once the first is made.
    pub(crate) fn handle_refactor_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.close_screen();
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let programs = game.owned_pets();
        if let Some(idx) = self.selected_index(key, programs.len()) {
            if let Some(run) = &mut self.run {
                run.pending_refactor_target = Some(programs[idx].entity);
            }
            self.mode = Mode::RefactorItem;
        }
    }

    /// Spends the chosen upgrade and stays on this page, so a player working
    /// through five slots on one program is not sent back to pick it again
    /// each time. A refusal lands in the status line and the page holds.
    pub(crate) fn handle_refactor_item_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_refactor_target = None;
            }
            self.mode = Mode::Refactor;
            return;
        }
        let Some(target) = self
            .run
            .as_ref()
            .and_then(|run| run.pending_refactor_target)
        else {
            self.mode = Mode::Refactor;
            return;
        };
        let Some(offered) = self.game().map(|g| g.companion_upgrades()) else {
            return;
        };
        if let Some(idx) = self.selected_index(key, offered.len()) {
            let item = offered[idx].item.clone();
            let Some(game) = self.game_mut() else { return };
            let outcome = game.refactor_companion(target, &item);
            self.report(outcome);
            let left = self
                .game()
                .map(|g| g.companion_upgrades().len())
                .unwrap_or(0);
            if left == 0 {
                // Nothing left to pick anywhere in the flow. Backing out one
                // page looks safe and is not: the program picker is still
                // fully populated, and every row on it opens this page with
                // no rows on it — the blank screen backing out was meant to
                // avoid.
                if let Some(run) = &mut self.run {
                    run.pending_refactor_target = None;
                }
                self.close_screen();
            } else {
                // The list just shrank under the highlight. `selected_index`
                // resolves Enter to `menu_selected.min(len - 1)` and the mode
                // has not changed, so `handle_key`'s own reset never fires —
                // a highlight left past the end means the next Enter spends a
                // permanent, irreversible upgrade the player was not looking
                // at. `handle_trade_key` clamps for the same reason.
                self.menu_selected = self.menu_selected.min(left - 1);
            }
        }
    }

    /// Picks the second program to fuse with the one from `handle_fuse_key`,
    /// then actually runs the fusion.
    pub(crate) fn handle_fuse_second_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_fuse_first = None;
            }
            self.close_screen();
            return;
        }
        let Some(first) = self.run.as_ref().and_then(|run| run.pending_fuse_first) else {
            self.mode = Mode::Playing;
            return;
        };
        let Some(game) = self.game_mut() else { return };
        let candidates: Vec<_> = game
            .owned_pets()
            .into_iter()
            .filter(|p| p.entity != first)
            .collect();
        if let Some(idx) = self.selected_index(key, candidates.len()) {
            if let Some(run) = &mut self.run {
                run.pending_fuse_second = Some(candidates[idx].entity);
            }
            if let Some(run) = &mut self.run {
                run.fuse_name_input.clear();
            }
            self.mode = Mode::FuseName;
        }
    }

    /// Types a name (up to `feral_processes_engine::MAX_CUSTOM_NAME_LEN`
    /// characters) for the program that'll result from fusing
    /// `pending_fuse_first`/`pending_fuse_second`; Enter runs the fusion
    /// (blank keeps the default species name). Esc backs up one step to
    /// re-pick the second program, rather than aborting the whole fusion —
    /// the first pick is still good.
    pub(crate) fn handle_fuse_name_key(&mut self, key: GameKey) {
        match key {
            GameKey::Esc => {
                if let Some(run) = &mut self.run {
                    run.pending_fuse_second = None;
                }
                if let Some(run) = &mut self.run {
                    run.fuse_name_input.clear();
                }
                self.mode = Mode::FuseSecond;
            }
            GameKey::Backspace => {
                if let Some(run) = &mut self.run {
                    run.fuse_name_input.pop();
                }
            }
            GameKey::Char(c)
                if !c.is_control()
                    && self.run.as_ref().is_some_and(|run| {
                        run.fuse_name_input.chars().count()
                            < feral_processes_engine::MAX_CUSTOM_NAME_LEN
                    }) =>
            {
                if let Some(run) = &mut self.run {
                    run.fuse_name_input.push(c);
                }
            }
            GameKey::Enter => {
                let (Some(first), Some(second)) = (
                    self.run
                        .as_mut()
                        .and_then(|run| run.pending_fuse_first.take()),
                    self.run
                        .as_mut()
                        .and_then(|run| run.pending_fuse_second.take()),
                ) else {
                    self.mode = Mode::Playing;
                    return;
                };
                let name = self
                    .run
                    .as_ref()
                    .map(|run| &run.fuse_name_input)
                    .filter(|name| !name.is_empty())
                    .cloned();
                if let Some(run) = &mut self.run {
                    run.fuse_name_input.clear();
                }
                let Some(game) = self.game_mut() else { return };
                let outcome = game.fuse_companions(first, second, name);
                self.report(outcome);
                self.mode = Mode::Playing;
            }
            _ => {}
        }
    }
}
