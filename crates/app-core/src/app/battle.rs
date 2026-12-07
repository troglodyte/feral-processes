//! The intrusion screens: the action roster and the pickers layered over
//! it, from a key press to a committed `BattleAction`.

use crate::app::input::shortcut_row;
use crate::run::{game_of, game_of_mut};
use crate::*;

impl App {
    /// The classic battle screen's row picker: its lists still show
    /// `menu_shortcut` labels, so a digit or lowercase letter names a row
    /// here, and every other key is the shared highlight + Enter.
    pub(crate) fn battle_row(&mut self, key: GameKey, len: usize) -> Option<usize> {
        if let GameKey::Char(c) = key
            && let Some(row) = shortcut_row(c, len)
        {
            return Some(row);
        }
        self.selected_index(key, len)
    }

    /// Shared tail of every battle-turn key handler: queues an immediate cue
    /// for the action just taken — `None` for a plain swing, which now earns
    /// its cue from `App::advance_reveal` as its own narration line scrolls
    /// in rather than the instant the round resolves — then, once
    /// `check_game_over` has had a chance to move `self.mode` to
    /// `Mode::GameOver`, queues whichever outcome sound actually applies. A
    /// `Flee` action never gets a `Victory` sound layered on top of it even
    /// though it also ends the battle, since jacking out isn't a win.
    fn push_battle_outcome_sounds(&mut self, action_sound: Option<SoundEvent>, still_active: bool) {
        if let Some(sound) = action_sound {
            self.pending_sounds.push(sound);
        }
        self.check_game_over();
        if self.mode == Mode::GameOver {
            self.pending_sounds.push(SoundEvent::Defeat);
        } else if !still_active && action_sound != Some(SoundEvent::Flee) {
            self.pending_sounds.push(SoundEvent::Victory);
        }
    }

    /// Chooses this round's action for the active party slot, or runs a
    /// party-level command. Every key comes from `Game::battle_action_options`
    /// or `Game::battle_party_commands`, so adding a battle action needs no
    /// change here and the two renderers cannot drift apart.
    pub(crate) fn handle_battle_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.battle_back_up();
            return;
        }
        // Ahead of the `Char` guard below, which is what every action on this
        // screen comes through — so the two arrows cost no battle key.
        if self.scroll_battle_pane(key) {
            return;
        }
        let GameKey::Char(raw) = key else { return };

        // Undocumented on purpose — see `crates/engine/EASTER_EGGS.md`.
        // Intercepted here, ahead of everything, and matched on the raw char
        // rather than the folded one, exactly as `W` rides ahead of
        // `selected_index` on the companion screen. Both stages below were
        // checked rather than assumed to be free: party commands are
        // `A`/`D`/`R`/`j` and per-slot actions are `a`/`d`/`s`/`u`, so neither
        // `T` nor the `t` the case-folding retry would look for hits
        // anything. The refusal is unreachable — this handler only runs in
        // `Mode::Battle` — so there is nothing to put on the status line.
        if raw == 'T' {
            if let Some(game) = game_of_mut(&mut self.run) {
                let _ = game.taunt();
            }
            return;
        }

        // Party-wide commands are matched on the raw char first, so uppercase
        // `A`/`D`/`R` stay distinct from the lowercase per-slot Attack/Defend.
        // The lowercase retry is what lets a shifted `J` still jack out;
        // `a`/`d` can't match it, so they fall through to the per-slot menu
        // below.
        let party = self
            .game()
            .map(|g| g.battle_party_commands())
            .unwrap_or_default();
        if let Some(command) = party
            .iter()
            .find(|c| c.key == raw)
            .or_else(|| party.iter().find(|c| c.key == raw.to_ascii_lowercase()))
        {
            self.run_party_command(command.kind, command.needs_target);
            return;
        }

        // Every other battle key folds case: the prompt's bracketed letter is
        // lowercase, so a shifted press is a slip, and swallowing it would
        // cost the player a round.
        let c = raw.to_ascii_lowercase();

        let Some(game) = game_of(&self.run) else {
            return;
        };
        let Some(slot) = game.battle_active_slot() else {
            return;
        };
        let Some(option) = game
            .battle_action_options(slot)
            .into_iter()
            .find(|o| o.key == c)
        else {
            return;
        };
        if let Some(reason) = option.unavailable {
            self.refuse(format!("Can't do that — {reason}."));
            return;
        }
        match option.target {
            TargetSpec::None => {
                if let Some(action) = action_from(option.kind, Collected::default()) {
                    self.commit_battle_action(slot, action);
                }
            }
            TargetSpec::EnemyGroup => {
                if let Some(run) = &mut self.run {
                    run.pending_battle_action = Some(option.kind);
                }
                self.menu_selected = 0;
                self.mode = Mode::BattleTarget;
            }
            TargetSpec::SpecialAbility => {
                if let Some(run) = &mut self.run {
                    run.pending_battle_action = Some(option.kind);
                }
                if let Some(run) = &mut self.run {
                    run.pending_special_ability = None;
                }
                self.menu_selected = 0;
                self.mode = Mode::BattleSpecial;
            }
            TargetSpec::InventoryItem => {
                if let Some(run) = &mut self.run {
                    run.pending_battle_action = Some(option.kind);
                }
                self.menu_selected = 0;
                self.mode = Mode::BattleItem;
            }
        }
    }

    /// Runs a party-level command: jacking out, or planning every open slot
    /// at once. All-attack defers to `Mode::BattleTarget` when the engine
    /// says there is more than one group to choose between.
    fn run_party_command(&mut self, kind: PartyCommandKind, needs_target: bool) {
        match kind {
            PartyCommandKind::JackOut => {
                // Bound inside the arm, not before the match: the other two
                // arms call `&mut self` methods, and a `game` borrow held
                // across the match would collide with them.
                let Some(game) = game_of_mut(&mut self.run) else {
                    return;
                };
                let escaped = game.battle_flee();
                let still_active = game.has_active_battle();
                // Unconditionally: a *refused* flee still resolves a round
                // (`battle_flee` retaliates, bumps `round` and ticks), so
                // the tail has to see it. Harmless while the battle is
                // live — the mode is already `Mode::Battle` and the reveal
                // restart is guarded on the fight being over.
                self.settle_after_round(still_active);
                // A pinned attempt is not an escape: what the player hears
                // is the retaliation it drew, and that retaliation is real
                // swing narration (`Game::battle_flee` calls
                // `all_wild_retaliate` on a refusal) — so it earns its cue
                // the same way any other round's swings do, from
                // `advance_reveal` as each line scrolls in, and there is
                // nothing immediate to queue here. The engine logs why the
                // escape failed, so there's nothing to add to the status
                // line either.
                let sound = escaped.then_some(SoundEvent::Flee);
                self.push_battle_outcome_sounds(sound, still_active);
            }
            PartyCommandKind::AllDefend => self.plan_every_slot(BattleAction::Defend),
            PartyCommandKind::AutoResolve => self.auto_resolve(),
            PartyCommandKind::AllAttack => {
                if needs_target {
                    if let Some(run) = &mut self.run {
                        run.pending_party_attack = true;
                    }
                    self.menu_selected = 0;
                    self.mode = Mode::BattleTarget;
                } else {
                    self.plan_every_slot(BattleAction::Attack { group: 0 });
                }
            }
        }
    }

    /// Plans every open slot with `action` and resolves the round. The
    /// resolve-and-transition tail matches `commit_battle_action`'s, since a
    /// full party is a full party however it got there.
    fn plan_every_slot(&mut self, action: BattleAction) {
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        if let Err(reason) = game.battle_plan_remaining(action) {
            self.refuse(reason);
            return;
        }
        if !game.battle_round_ready() {
            self.mode = Mode::Battle;
            return;
        }
        game.battle_resolve_round();
        let still_active = game.has_active_battle();
        self.settle_after_round(still_active);
        self.push_battle_outcome_sounds(None, still_active);
    }

    /// Plays the open fight out to its end with no pacing — `[R]` on either
    /// battle screen — whichever combat model holds it.
    ///
    /// **Which model is read off `self.mode` before calling the engine**,
    /// not after: a fight that closes takes both `BattleState` and
    /// `TacticalBattle` with it, so nothing is left behind afterward to ask.
    ///
    /// **An open arena session's `Watch` is fed through the engine's own
    /// per-round hook**, never through `settle_after_round`'s usual
    /// `observe_arena_round` — the whole fight resolves inside this one
    /// engine call, so a single observation taken afterward would read
    /// every round the fight actually took as one. `settle_after_round_
    /// without_observing` is `settle_after_round`'s tail with that single
    /// call held out, so the rounds the hook already fed the `Watch` are
    /// not recorded a second time.
    pub(crate) fn auto_resolve(&mut self) {
        let tactical = self.mode == Mode::TacticalBattle;
        let App { run, arena, .. } = self;
        let Some(game) = game_of_mut(run) else { return };
        let outcome = game.auto_resolve_battle_with(|g| {
            if let Some(watch) = arena.as_mut().and_then(|s| s.watch.as_mut()) {
                watch.observe(g);
            }
        });
        // Every tactical arm, `Stalled` included — a stalled resolve always
        // fills `SwingCueQueue` to its cap, the same flood a finished one
        // produces.
        if tactical {
            self.drain_tactical_auto_resolve_cues();
        }
        match outcome {
            AutoResolve::Stalled => {
                self.refuse("Couldn't settle it — finish by hand.");
            }
            AutoResolve::Finished if tactical => {
                // `settle_tactical_end` no-ops when `has_active_battle()`
                // still answers true, which a `Finished` result can leave
                // behind: `is_game_over` alone can end the loop with the
                // `TacticalBattle` resource still standing (see engine's
                // `Game::battle_auto_round` doc). `check_game_over` is what
                // actually moves the mode in that case.
                if !self.settle_tactical_end() {
                    self.check_game_over();
                }
            }
            AutoResolve::Finished => {
                // Order matters: `settle_after_round_without_observing`
                // restarts the reveal, which `finish_reveal` then completes
                // so the results appear at once instead of scrolling in;
                // the sounds call runs `check_game_over`. `false` rather
                // than a re-read of `has_active_battle` — `Finished`
                // already means the fight is closed.
                self.settle_after_round_without_observing(false);
                self.finish_reveal();
                self.push_battle_outcome_sounds(None, false);
            }
        }
    }

    /// After a tactical `[R]` plays a whole fight inside one engine call,
    /// every swing in it queued a cue in the engine's own per-frame
    /// queues — `SwingCueQueue`, `BoltQueue` and `TacticalFxQueue`, each
    /// capped at `EFFECT_QUEUE_CAP` — and the next frame would otherwise
    /// start every one of them at once: up to thirty-two clips stacked in a
    /// single frame, plus that many bolts and hit flashes drawn over a
    /// results popup with no board left standing under them.
    ///
    /// **Collapsed to the loudest swing cue**, `skip_reveal`'s rule for a
    /// skipped stretch of narration — the fight's own end still earns a
    /// sound, just one rather than thirty-two. The bolts and hit flashes
    /// are discarded outright rather than collapsed: they are cosmetic, and
    /// there is nothing left on screen for even one of them to land on by
    /// the time the results popup opens.
    fn drain_tactical_auto_resolve_cues(&mut self) {
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let cues = game.take_swing_cues();
        game.take_bolts();
        game.take_routine_cues();
        game.take_tactical_fx();
        if let Some(loudest) = cues
            .into_iter()
            .max_by_key(|&outcome| crate::app::input::cue_rank(outcome))
        {
            self.pending_sounds
                .push(crate::app::input::swing_sound(loudest));
        }
    }

    /// Picks which enemy group the action chosen in `Mode::Battle` hits —
    /// either one slot's, or the party-wide `[A]ll attack`.
    pub(crate) fn handle_battle_target_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            // A Special got here through the ability picker, so backing out
            // returns there rather than discarding both choices at once.
            if self
                .run
                .as_mut()
                .and_then(|run| run.pending_special_ability.take())
                .is_some()
            {
                self.menu_selected = 0;
                self.mode = Mode::BattleSpecial;
                return;
            }
            if let Some(run) = &mut self.run {
                run.pending_battle_action = None;
            }
            if let Some(run) = &mut self.run {
                run.pending_party_attack = false;
            }
            self.mode = Mode::Battle;
            return;
        }
        let Some(game) = game_of(&self.run) else {
            return;
        };
        let Some(view) = game.battle_view() else {
            return;
        };
        let active_slot = view.active_slot;
        let group_count = view.groups.len();
        // Groups are addressed by letter on screen, so accept the letter as
        // well as the row number `battle_row` already handles.
        let picked = match key {
            GameKey::Char(c) if c.is_ascii_alphabetic() => {
                let idx = (c.to_ascii_lowercase() as u8 - b'a') as usize;
                (idx < group_count).then_some(idx)
            }
            other => self.battle_row(other, group_count),
        };
        let Some(group) = picked else { return };
        // Checked before `active_slot`: a party-wide fill plans every open
        // slot, so it has no one slot to be waiting on.
        if self
            .run
            .as_ref()
            .is_some_and(|run| run.pending_party_attack)
        {
            if let Some(run) = &mut self.run {
                run.pending_party_attack = false;
            }
            self.plan_every_slot(BattleAction::Attack { group });
            return;
        }
        let Some(slot) = active_slot else { return };
        let Some(kind) = self.run.as_ref().and_then(|run| run.pending_battle_action) else {
            return;
        };
        let Some(action) = action_from(
            kind,
            Collected {
                group: Some(group),
                ability: self
                    .run
                    .as_ref()
                    .and_then(|run| run.pending_special_ability),
                ..Collected::default()
            },
        ) else {
            return;
        };
        if let Some(run) = &mut self.run {
            run.pending_battle_action = None;
        }
        if let Some(run) = &mut self.run {
            run.pending_special_ability = None;
        }
        self.commit_battle_action(slot, action);
    }

    /// Title for the target picker, naming the action being aimed — e.g.
    /// `Pick a target (Heal)`. Lives here rather than in either renderer so
    /// the two can't drift, and reads every name out of the engine's own
    /// option lists rather than authoring one.
    pub fn battle_target_title(&self) -> String {
        let plain = || "Pick a target".to_string();
        let (Some(game), Some(kind)) = (
            game_of(&self.run),
            self.run.as_ref().and_then(|run| run.pending_battle_action),
        ) else {
            return plain();
        };
        let Some(slot) = game.battle_active_slot() else {
            return plain();
        };
        // A Special is named by the ability picked a step earlier, not by
        // the generic "[s]pecial" the action menu shows.
        let name = if kind == ActionKind::Special {
            self.run
                .as_ref()
                .and_then(|run| run.pending_special_ability)
                .and_then(|i| {
                    game.battle_special_options(slot)
                        .into_iter()
                        .find(|o| o.index == i)
                        .map(|o| o.name)
                })
        } else {
            game.battle_action_options(slot)
                .into_iter()
                .find(|o| o.kind == kind)
                .map(|o| o.label.replace(['[', ']'], ""))
        };
        match name {
            Some(name) => format!("Pick a target ({name})"),
            None => plain(),
        }
    }

    /// Picks which of the acting member's abilities a Special spends, then
    /// hands off to `Mode::BattleTarget` for who it lands on.
    pub(crate) fn handle_battle_special_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_battle_action = None;
            }
            if let Some(run) = &mut self.run {
                run.pending_special_ability = None;
            }
            self.mode = Mode::Battle;
            return;
        }
        let Some(game) = game_of(&self.run) else {
            return;
        };
        let Some(slot) = game.battle_active_slot() else {
            return;
        };
        let options = game.battle_special_options(slot);
        let Some(idx) = self.battle_row(key, options.len()) else {
            return;
        };
        let chosen = &options[idx];
        // The engine already wrote the reason onto the row it greyed, so this
        // refuses on the same sentence the player is looking at — same shape
        // as the action menu's `ActionOption::unavailable` check. Without it
        // the picker took the press and asked for a target for a routine that
        // could only be discarded once committed.
        if let Some(reason) = &chosen.unavailable {
            let line = format!("Can't use {} — {reason}.", chosen.name);
            self.refuse(line);
            return;
        }
        // Which picker comes next is the ability's own business, read off the
        // engine's option rather than decided here.
        if let Some(run) = &mut self.run {
            run.pending_special_ability = Some(chosen.index);
        }
        self.menu_selected = 0;
        match chosen.targeting {
            SpecialTargeting::Ally => self.mode = Mode::BattleAlly,
            SpecialTargeting::Enemy => self.mode = Mode::BattleTarget,
            // Emulate's own picker — todo #100 Task 6. An image, not an
            // ally or a group, so it gets a mode of its own rather than
            // `Mode::BattleAlly`'s list of party members.
            SpecialTargeting::Image => self.mode = Mode::BattleEmulate,
            // Unreachable: a relocation is `AbilityEffect::tactical_only`,
            // so `battle_special_options` never puts one on this picker.
            // A refusal rather than an `unreachable!` because this is an
            // input handler — `use_ability` may panic on first hit to turn
            // a hole in that filter into a crash, but a key press that
            // crashes the game costs a run, and there is no board here to
            // aim a relocation at whatever the filter did.
            SpecialTargeting::Relocate => {
                if let Some(run) = &mut self.run {
                    run.pending_battle_action = None;
                }
                if let Some(run) = &mut self.run {
                    run.pending_special_ability = None;
                }
                self.refuse(format!("{} needs a battle map.", chosen.name));
            }
            // Nothing left to choose — commit the action now rather than
            // opening a picker with one meaningless row. Which side it
            // sweeps is the engine's answer, not a guess made here.
            SpecialTargeting::None => {
                let target = if chosen.sweeps_party {
                    SpecialTarget::WholeParty
                } else {
                    SpecialTarget::AllEnemies
                };
                let action = BattleAction::Special {
                    ability: chosen.index,
                    target,
                    image: None,
                };
                if let Some(run) = &mut self.run {
                    run.pending_battle_action = None;
                }
                if let Some(run) = &mut self.run {
                    run.pending_special_ability = None;
                }
                self.commit_battle_action(slot, action);
            }
        }
    }

    /// Picks which party member a buff or heal lands on, completing a
    /// party-facing Special.
    pub(crate) fn handle_battle_ally_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_special_ability = None;
            }
            self.menu_selected = 0;
            self.mode = Mode::BattleSpecial;
            return;
        }
        let Some(game) = game_of(&self.run) else {
            return;
        };
        let Some(slot) = game.battle_active_slot() else {
            return;
        };
        let allies = game.battle_ally_options();
        let Some(idx) = self.battle_row(key, allies.len()) else {
            return;
        };
        let Some(kind) = self.run.as_ref().and_then(|run| run.pending_battle_action) else {
            return;
        };
        let Some(action) = action_from(
            kind,
            Collected {
                ability: self
                    .run
                    .as_ref()
                    .and_then(|run| run.pending_special_ability),
                ally: Some(allies[idx].slot),
                ..Collected::default()
            },
        ) else {
            return;
        };
        if let Some(run) = &mut self.run {
            run.pending_battle_action = None;
        }
        if let Some(run) = &mut self.run {
            run.pending_special_ability = None;
        }
        self.commit_battle_action(slot, action);
    }

    /// Picks which learned image the Emulate routine chosen in
    /// `Mode::BattleSpecial` invokes, completing the Special — todo #100
    /// Task 6. `handle_battle_ally_key`'s shape one target-kind over:
    /// Emulate sweeps the whole party (`SpecialTarget::WholeParty`) with no
    /// choice of *who*, so this picker fills `image` instead of `ally`, and
    /// `action_from` is bypassed the way `SpecialTargeting::None`'s own
    /// commit already is, rather than widening `Collected` for one field
    /// only this door ever sets.
    pub(crate) fn handle_battle_emulate_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_special_ability = None;
            }
            self.menu_selected = 0;
            self.mode = Mode::BattleSpecial;
            return;
        }
        let Some(game) = game_of(&self.run) else {
            return;
        };
        let Some(slot) = game.battle_active_slot() else {
            return;
        };
        let options = game.emulation_options();
        let Some(idx) = self.battle_row(key, options.len()) else {
            return;
        };
        let Some(ability) = self
            .run
            .as_ref()
            .and_then(|run| run.pending_special_ability)
        else {
            return;
        };
        let action = BattleAction::Special {
            ability,
            target: SpecialTarget::WholeParty,
            image: Some(options[idx].species.clone()),
        };
        if let Some(run) = &mut self.run {
            run.pending_battle_action = None;
        }
        if let Some(run) = &mut self.run {
            run.pending_special_ability = None;
        }
        self.commit_battle_action(slot, action);
    }

    /// Picks which consumable the action chosen in `Mode::Battle` spends.
    pub(crate) fn handle_battle_item_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            if let Some(run) = &mut self.run {
                run.pending_battle_action = None;
            }
            self.mode = Mode::Battle;
            return;
        }
        let Some(game) = game_of(&self.run) else {
            return;
        };
        let Some(slot) = game.battle_active_slot() else {
            return;
        };
        let items = game.battle_usable_items();

        // Undocumented on purpose — see `crates/engine/EASTER_EGGS.md`.
        // Ahead of `battle_row`, which rejects every non-lowercase char so a
        // screen action can own the uppercase space, however long the list
        // grows. Sharing the letter with the roster's taunt is intended —
        // the two handlers can never both fire, and one letter meaning "do
        // the reckless thing" on both battle screens is easier to remember
        // than two.
        if key == GameKey::Char('T') {
            let thrown = items.get(self.menu_selected.min(items.len().saturating_sub(1)));
            let thrown = thrown.cloned();
            if let Some(run) = &mut self.run {
                run.pending_battle_action = None;
            }
            self.mode = Mode::Battle;
            if let (Some(item), Some(game)) = (thrown, game_of_mut(&mut self.run))
                && let Err(reason) = game.throw_item(&item)
            {
                self.refuse(reason);
            }
            return;
        }

        let Some(idx) = self.battle_row(key, items.len()) else {
            return;
        };
        let Some(kind) = self.run.as_ref().and_then(|run| run.pending_battle_action) else {
            return;
        };
        let Some(action) = action_from(
            kind,
            Collected {
                item: Some(items[idx].clone()),
                ..Collected::default()
            },
        ) else {
            return;
        };
        if let Some(run) = &mut self.run {
            run.pending_battle_action = None;
        }
        self.commit_battle_action(slot, action);
    }

    /// Records `action` for `slot`, and resolves the round once every slot
    /// has one.
    pub(crate) fn commit_battle_action(&mut self, slot: usize, action: BattleAction) {
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        if let Err(reason) = game.battle_set_action(slot, action) {
            self.refuse(reason);
            // Back to the roster even on failure. Whichever picker led here
            // cleared its pending action before calling, so leaving the
            // popup up strands the player: every row bails on the missing
            // pending state, making Esc the only way out.
            self.mode = Mode::Battle;
            return;
        }
        self.mode = Mode::Battle;
        if !game.battle_round_ready() {
            return;
        }
        game.battle_resolve_round();
        let still_active = game.has_active_battle();
        self.settle_after_round(still_active);
        self.push_battle_outcome_sounds(None, still_active);
    }

    /// The shared tail of every action that can end a battle.
    ///
    /// A battle that just ended has had its log pruned to results by the
    /// engine, so the reveal restarts and those results scroll into the map's
    /// log pane rather than appearing whole.
    ///
    /// It is also the one hook an arena fight is read through: the round is
    /// handed to the session's `Watch` here, so the played fight and the
    /// headless one share the same answer to what a fight cost.
    fn settle_after_round(&mut self, still_active: bool) {
        self.observe_arena_round();
        self.settle_after_round_without_observing(still_active);
    }

    /// `settle_after_round`'s tail, without the `Watch` call at its front —
    /// for `auto_resolve`'s group arm, whose per-round hook has already fed
    /// an open arena session's `Watch` everything `observe_arena_round`
    /// would, so a second call here would double-count the fight's last
    /// round.
    fn settle_after_round_without_observing(&mut self, still_active: bool) {
        if !still_active && self.in_arena() {
            self.finish_arena_fight();
            return;
        }
        self.mode = if still_active {
            Mode::Battle
        } else {
            Mode::BattleResult
        };
        if !still_active {
            self.restart_reveal();
        }
    }

    /// Any key but the two arrows leaves the results page for the map.
    /// Deliberately not a menu: there is nothing to choose, and a key pressed
    /// while the results are still scrolling in has already been spent
    /// skipping the reveal by `handle_key`'s own guard — so the player reads
    /// them either way and never dismisses loot they never saw.
    ///
    /// The arrows are carved out because this is the screen most likely to
    /// overflow its pane: `settle_rewards` puts the salvage tally, a row per
    /// distinct `GearCopy` and an XP line per fighter into the range that the
    /// decisive round's narration is already in.
    ///
    /// Leaving is also what prunes the fight's blow-by-blow — see
    /// `Game::prune_battle_narration`. It is deferred to here rather than run
    /// at `end_battle` because the decisive round has not been revealed yet
    /// when the fight ends; pruned there, the results appeared to follow the
    /// kill with no swings in between.
    pub(crate) fn handle_battle_result_key(&mut self, key: GameKey) {
        if self.scroll_battle_pane(key) {
            return;
        }
        self.leave_battle_result();
        self.mode = Mode::Playing;
    }

    /// Drops the finished fight's narration, keeping its results. The one
    /// thing every exit from `Mode::BattleResult` and `Mode::TacticalResult`
    /// owes the map, so all of them call this rather than the engine
    /// directly.
    pub(crate) fn leave_battle_result(&mut self) {
        if let Some(game) = game_of_mut(&mut self.run) {
            game.prune_battle_narration();
        }
    }

    /// Backs the planning cursor up one slot, so a misclick can be undone.
    /// Clearing a slot also clears every slot after it — the player chose
    /// those in light of the choice they're now taking back.
    fn battle_back_up(&mut self) {
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let Some(slot) = game.battle_active_slot() else {
            return;
        };
        if slot == 0 {
            self.refuse("Nothing to undo — pick an action, or [j]ack out.");
            return;
        }
        game.battle_clear_action(slot - 1);
    }
}
