//! The three screens a tactical fight is fought through.
//!
//! `Mode::TacticalBattle` is the map screen with a different tile source;
//! `Mode::TacticalRoutine` is its routine picker; `Mode::TacticalAim` is the
//! cell cursor both a swing and a shaped routine commit through.
//!
//! **The wild side is paced, not instant.** A fight resolving one body at a
//! time in front of the player is a different concept from the abstract
//! model's round narration, so none of `BattleReveal`'s machinery is reused:
//! there are no table rows to rewind and nothing is held back from the log.
//! What this holds instead is a carry against `dt` — `advance_compile`'s
//! rule, and for its reason — so the pace is the same on any machine.
//!
//! **A body's walk is paced too, and faster than its turn.** The engine
//! spends a hostile's turn one `AiBeat` at a time; this decides how long
//! each one is on screen, and a cell of an approach is not worth as long as
//! the blow at the end of it.
//!
//! **And the hand-over is paced separately again**, because what has to fit
//! inside it is not a reading time but the camera: the blow held on screen
//! long enough to read, then the pan to whoever is next. See
//! `TACTICAL_HANDOVER_SECONDS`.

use crate::{
    App, GameKey, Mode, ScreenState, TACTICAL_HANDOVER_SECONDS, TACTICAL_STEPS_PER_SECOND,
    TACTICAL_TURNS_PER_SECOND, TacticalIntent,
};
use feral_processes_engine::battle::{SpecialOption, SpecialTargeting};
use feral_processes_engine::tactical::ai::AiBeat;
use feral_processes_engine::tactical::turn::StepOutcome;
use feral_processes_engine::tactical::view::PropView;

/// `Mode::TacticalAim`: where the cell cursor is, in **battle map**
/// coordinates (a separate space from the Stack's frame cursor and the
/// map's field coordinates), and what it will commit to. Dropped by the
/// `go` that commits or cancels it, so a second Enter has nothing to spend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TacticalAimScreen {
    pub cursor: (i32, i32),
    pub intent: TacticalIntent,
}

/// `Mode::TacticalEmulate`: the routine index (a position in
/// `actor_abilities`, `TacticalIntent::Routine`'s own reading) awaiting an
/// image. Emulate has no cell to aim, so it never becomes a
/// `TacticalIntent`, which would carry a cell `commit_tactical_aim` never
/// has anything to fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TacticalEmulateScreen {
    pub index: usize,
}

/// What the aim cursor says about the prop under it: its name, what is left
/// of it, and a tag when a blow sets it off. Decoration and indestructible
/// pieces carry no hit points, so they read as bare names.
pub fn prop_readout(prop: &PropView) -> String {
    let mut line = prop.name.clone();
    if let (Some(hp), Some(max)) = (prop.hp, prop.max_hp) {
        line.push_str(&format!(" {hp}/{max}"));
    }
    if prop.volatile {
        line.push_str(" explosive");
    }
    line
}

/// Indices into `Game::battle_usable_items` that `filter` leaves, by item
/// name. The handler and the gui both read the picker through it.
pub fn tactical_items_visible(game: &feral_processes_engine::Game, filter: &str) -> Vec<usize> {
    let names: Vec<String> = game
        .battle_usable_items()
        .iter()
        .map(|id| game.item_name(id).to_string())
        .collect();
    crate::app::list_filter::filter_matches(names.iter().map(String::as_str), filter)
}

impl App {
    /// Arrows and the numpad step the acting body; a lowercase letter picks
    /// an action; `[E]` hands the turn on without spending it.
    ///
    /// **The diagonals are not a new rule, they are the missing keys for a
    /// rule already in force.** `game::pursuit::walk_field` is Chebyshev, so
    /// `reach::movement_field` already offers diagonal cells and the wild
    /// side already walks them; the player was the one body on the board
    /// that could not.
    pub(crate) fn handle_tactical_key(&mut self, key: GameKey) {
        // **Above the wait below, and above every action.** Auto-attack is a
        // mode rather than an action, so arming and stopping it are the two
        // things this screen answers whoever holds the turn — a stop that only
        // landed on the player's own turn would have the player hunting for a
        // window they cannot see the edges of, and an `[A]` that did the same
        // would read as the key being broken.
        //
        // The stopping key is **swallowed**: it is the key that stops a robot
        // mid-swing, and spending it as a step would walk the body the player
        // was reaching in to save.
        if self.run.as_ref().is_some_and(|run| run.tactical_auto) {
            if let Some(run) = &mut self.run {
                run.tactical_auto = false;
            }
            self.status_line = Some("Auto-attack off.".to_string());
            // The robot's own walk goes with it, or the party's walk beat
            // would finish the route the player just reached in to stop.
            self.stop_player_walk();
            return;
        }
        // A walk the player committed by a click is stopped by any key, and
        // the key is swallowed for auto-attack's reason: it is the key that
        // stops a body walking into something the player just saw.
        if self.stop_player_walk() {
            return;
        }
        if key == GameKey::Char('A') {
            if let Some(run) = &mut self.run {
                run.tactical_auto = true;
            }
            self.status_line = Some("Auto-attack on. Any key stops it.".to_string());
            return;
        }
        // A wild body is mid-turn. Its turns are the pacing loop's to
        // spend, and a key pressed into one would act for a body that is
        // not the player's — so the whole handler waits.
        if !self.tactical_player_turn() {
            return;
        }
        // A charger's turn is a decision (hold or release), not an action
        // to pick: the engine refuses everything else for it, and saying so
        // here keeps the refusal on the status line instead of silent.
        if self.tactical_acting_charges()
            && matches!(
                key,
                GameKey::Up
                    | GameKey::Down
                    | GameKey::Left
                    | GameKey::Right
                    | GameKey::UpLeft
                    | GameKey::UpRight
                    | GameKey::DownLeft
                    | GameKey::DownRight
                    | GameKey::Char('a' | 's' | 'U' | 'd' | 'V')
            )
        {
            self.refuse("Charging: [H] hold or [X] release.");
            return;
        }
        match key {
            GameKey::Up => self.tactical_step((0, -1)),
            GameKey::Down => self.tactical_step((0, 1)),
            GameKey::Left => self.tactical_step((-1, 0)),
            GameKey::Right => self.tactical_step((1, 0)),
            GameKey::UpLeft => self.tactical_step((-1, -1)),
            GameKey::UpRight => self.tactical_step((1, -1)),
            GameKey::DownLeft => self.tactical_step((-1, 1)),
            GameKey::DownRight => self.tactical_step((1, 1)),
            GameKey::Char('a') => self.open_tactical_aim(TacticalIntent::Swing),
            // `s`, because the abstract fight has called this `[s]pecial`
            // since long before there was a board to fight on — one model
            // teaching a key the other refuses is what the shared letter
            // buys. Free here: this handler is the only reader of a key in
            // `Mode::TacticalBattle`, so nothing fell through to the map's
            // own `s`.
            GameKey::Char('s') => {
                if self.tactical_routine_rows().is_empty() {
                    self.refuse("Nothing to run.");
                    return;
                }
                self.menu_selected = 0;
                self.go(Mode::TacticalRoutine);
            }
            // Uppercase, `E`'s reason: the group model's own item picker is
            // opened with lowercase `u` because it is a row on
            // `battle_action_options`'s list, and this screen has no such
            // list — `d`'s and `s`'s own reason for being lowercase, upside
            // down. Hidden rather than greyed, the picker's own row that
            // never gets built: `battle_usable_items` empty means there is
            // nothing to show, not a row that refuses on commit.
            GameKey::Char('U') => {
                let Some(game) = self.game() else { return };
                if game.battle_usable_items().is_empty() {
                    self.refuse("Nothing to use.");
                    return;
                }
                self.menu_selected = 0;
                self.go(Mode::TacticalItem);
            }
            // `d`, the letter `Game::battle_action_options` has bound to
            // Defend since long before there was a board — `s`'s argument
            // again, and lowercase for the same reason `a` and `s` are:
            // this screen is the map with a different tile source, not a
            // list of rows.
            GameKey::Char('d') => {
                if let Some(game) = self.game_mut() {
                    game.tactical_defend();
                }
                self.after_tactical_action();
            }
            // Uppercase, because lowercase letters are row selectors.
            GameKey::Char('E') => {
                if let Some(game) = self.game_mut() {
                    game.tactical_end_turn();
                }
                self.after_tactical_action();
            }
            // Uppercase, `E`'s reason — and free here: `r` already backs out
            // of nothing on this screen (`r_is_not_a_second_way_into_the_
            // picker`), so the shift-slip costs nothing either.
            GameKey::Char('R') => self.auto_resolve(),
            // The one thing this screen has to back out of: the hostile a
            // click marked for a second click to swing at.
            GameKey::Esc => self.clear_tactical_target(),
            // Uppercase, `E`'s reason again — `Game::tactical_revert`'s own
            // refusal while nothing is emulating is silent here exactly as
            // `d`'s is: `d` above never checks its own bool either, and a
            // key with no submenu to open follows that shape rather than
            // `s`'s, which refuses aloud only because it is deciding whether
            // to open one. `V` and not the group model's lowercase `r`: that
            // letter already selects a row on the routine list one screen
            // over, and `battle_action_options` itself made Revert's key
            // lowercase only because it is a row in an action *list* — this
            // screen has no such list, `d`'s and `s`'s own reason for being
            // lowercase.
            GameKey::Char('V') => {
                if let Some(game) = self.game_mut() {
                    game.tactical_revert();
                }
                self.after_tactical_action();
            }
            // Uppercase, `E`'s reason. `h` and `x` are the group model's
            // lowercase rows for the same two choices.
            GameKey::Char('H') => {
                let held = self.game_mut().is_some_and(|g| g.tactical_charge_hold());
                if !held {
                    self.refuse("Not charging.");
                }
                self.after_tactical_action();
            }
            GameKey::Char('X') => {
                let released = self.game_mut().is_some_and(|g| g.tactical_charge_release());
                if !released {
                    self.refuse("Not charging.");
                }
                self.after_tactical_action();
            }
            _ => {}
        }
    }

    /// Whether the body whose turn it is is winding up a charge.
    fn tactical_acting_charges(&self) -> bool {
        self.game().is_some_and(|g| g.tactical_actor_charging())
    }

    /// Picks which consumable the acting body spends — `handle_battle_
    /// item_key`'s shape, and the same pool, `battle_usable_items`.
    ///
    /// The mode is left for the board **before** the engine is asked,
    /// `commit_battle_action`'s own "back to the roster even on failure":
    /// every row here bails on the now-missing pending state, so a picker
    /// left up after a refusal would strand the player with nothing left
    /// to press but Esc.
    pub(crate) fn handle_tactical_item_key(&mut self, key: GameKey) {
        if self.take_filter_key(key) {
            return;
        }
        if key == GameKey::Esc {
            self.go(Mode::TacticalBattle);
            return;
        }
        let Some(game) = self.game() else { return };
        let items = game.battle_usable_items();
        let visible = tactical_items_visible(game, self.filter_text());
        let Some(pos) = self.selected_index(key, visible.len()) else {
            return;
        };
        let id = items[visible[pos]].clone();
        self.go(Mode::TacticalBattle);
        let Some(game) = self.game_mut() else { return };
        if !game.tactical_use_item(&id) {
            self.refuse("Couldn't use that.");
            return;
        }
        self.after_tactical_action();
    }

    /// Picks the routine the acting body will run, then aims it.
    pub(crate) fn handle_tactical_routine_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.go(Mode::TacticalBattle);
            return;
        }
        let rows = self.tactical_routine_rows();
        let Some(row) = self.selected_index(key, rows.len()) else {
            return;
        };
        let Some(option) = rows.get(row) else { return };
        if let Some(why) = option.unavailable.clone() {
            self.refuse(why);
            return;
        }
        // Emulate has no cell to aim — `Game::tactical_emulate` is its own
        // door — so it leaves here for `Mode::TacticalEmulate` instead of
        // `Mode::TacticalAim`, todo #100 Task 6.
        if option.targeting == SpecialTargeting::Image {
            self.menu_selected = 0;
            self.enter(ScreenState::TacticalEmulate(TacticalEmulateScreen {
                index: option.index,
            }));
            return;
        }
        // `SpecialOption::index` is a position in `actor_abilities`, which
        // is what `tactical_use_routine` indexes — never the row.
        // A relocation aims twice — a body at arm's length, then a cell to
        // send it to — so it opens the cursor on the first of the two and
        // `commit_tactical_aim` re-opens it on the second. Routed off the
        // engine's own `targeting`, `SpecialTargeting::Image` one line up.
        if option.targeting == SpecialTargeting::Relocate {
            self.open_tactical_aim(TacticalIntent::TeleportSubject(option.index));
            return;
        }
        self.open_tactical_aim(TacticalIntent::Routine(option.index));
    }

    /// Picks which learned image the routine chosen in
    /// `Mode::TacticalRoutine` invokes, then commits straight through
    /// `Game::tactical_emulate` — todo #100 Task 6. Esc returns to the
    /// routine list, spending nothing, the same shape a cancelled aim has.
    pub(crate) fn handle_tactical_emulate_key(&mut self, key: GameKey) {
        let Some(&TacticalEmulateScreen { index }) = self.place.tactical_emulate() else {
            return;
        };
        if key == GameKey::Esc {
            self.go(Mode::TacticalRoutine);
            return;
        }
        let Some(game) = self.game() else { return };
        let options = game.emulation_options();
        let Some(idx) = self.selected_index(key, options.len()) else {
            return;
        };
        let species = options[idx].species.clone();
        self.go(Mode::TacticalBattle);
        let Some(game) = self.game_mut() else { return };
        if !game.tactical_emulate(index, &species) {
            self.refuse("Couldn't emulate that.");
        }
        self.after_tactical_action();
    }

    /// Moves the cell cursor and commits what was chosen to it.
    ///
    /// `handle_field_routine_cell_key`'s shape, and clamped the same way:
    /// the cursor is held on the board, so a commit always names a cell the
    /// engine can answer about.
    pub(crate) fn handle_tactical_aim_key(&mut self, key: GameKey) {
        let Some(&TacticalAimScreen { cursor, .. }) = self.place.tactical_aim() else {
            return;
        };
        if key == GameKey::Esc {
            self.go(Mode::TacticalBattle);
            return;
        }
        let Some(run) = &mut self.run else { return };
        let Some(view) = run.game.tactical_view() else {
            self.go(Mode::Playing);
            return;
        };
        let side = view.board.side;
        let (cx, cy) = cursor;
        let (dx, dy) = match key {
            GameKey::Up => (0, -1),
            GameKey::Down => (0, 1),
            GameKey::Left => (-1, 0),
            GameKey::Right => (1, 0),
            // The same eight the body walks. A numpad that steers a body but
            // not the cursor it aims with reads as one of the two being
            // broken.
            GameKey::UpLeft => (-1, -1),
            GameKey::UpRight => (1, -1),
            GameKey::DownLeft => (-1, 1),
            GameKey::DownRight => (1, 1),
            GameKey::Enter => {
                self.commit_tactical_aim((cx, cy));
                return;
            }
            _ => return,
        };
        if let Some(aim) = self.place.tactical_aim_mut() {
            aim.cursor = ((cx + dx).clamp(0, side - 1), (cy + dy).clamp(0, side - 1));
        }
    }

    /// Which screen the fight that just opened belongs on.
    ///
    /// **The engine decided the model; this only reads which one it chose.**
    /// `Game::start_battle` is the router — a per-call-site decision here
    /// would have to re-derive its three gates, and the pursuit path that
    /// opens a fight against a guardian and against a town patrol is one
    /// call site for both.
    pub(crate) fn opened_battle_mode(&self) -> Mode {
        match self.game().is_some_and(|g| g.in_tactical_battle()) {
            true => Mode::TacticalBattle,
            false => Mode::Battle,
        }
    }

    /// The routines the acting body may run, as picker rows.
    pub fn tactical_routine_rows(&self) -> Vec<SpecialOption> {
        self.game()
            .map(|g| g.tactical_routine_options())
            .unwrap_or_default()
    }

    /// Whether the fight is waiting on a key rather than on the pacing loop.
    ///
    /// **Every party body is the player's to command**, companions
    /// included, so this is not "is the player acting".
    pub fn tactical_player_turn(&self) -> bool {
        self.game().is_some_and(|g| g.tactical_awaits_input())
    }

    /// Spends the wild side's turn a beat at a time: a cell of a walk every
    /// `TACTICAL_STEPS_PER_SECOND`, an action every
    /// `TACTICAL_TURNS_PER_SECOND`.
    ///
    /// `advance_reveal`'s sibling and its counterpart in the second combat
    /// model, called every frame from the same place. The carry is what
    /// makes the pace independent of the frame rate, and the loop spends
    /// every beat a long frame owes rather than dropping the surplus.
    ///
    /// **The wait is derived from the fight rather than remembered**, so
    /// there is no second piece of pacing state to hold in step with the
    /// first: `Game::tactical_walking` is true exactly between a body's
    /// first step and its last, which is the same span that owes the faster
    /// rate. The player's own turn owes a beat only while it is walking —
    /// a click committed the walk, and this loop spends it a cell at a
    /// time through the door a hostile's walk is spent through.
    pub fn advance_tactical(&mut self, dt: f32) {
        if !matches!(
            self.mode(),
            Mode::TacticalBattle | Mode::TacticalRoutine | Mode::TacticalAim
        ) {
            if let Some(run) = &mut self.run {
                run.tactical_carry = 0.0;
            }
            return;
        }
        let player_turn = self.tactical_player_turn();
        let walking = self.game().is_some_and(|g| g.tactical_walking());
        let Some(run) = &mut self.run else { return };
        if player_turn && !run.tactical_auto && !walking {
            // Held at zero rather than accumulated, so the first wild body
            // to act after the player's turn waits a full beat and the
            // handover is legible.
            run.tactical_carry = 0.0;
            return;
        }
        run.tactical_carry += dt;
        // Read before the loop's `self.game_mut()` borrow.
        let auto = run.tactical_auto;
        loop {
            let beat = self.tactical_beat();
            let Some(run) = &mut self.run else { return };
            if run.tactical_carry < beat {
                return;
            }
            run.tactical_carry -= beat;
            // **The flag picks the door, not whose turn it is.** Auto-attack
            // means one door for the whole board, so the party's turns are
            // paced by the three waits the wild side's already are and a round
            // reads at one speed. The narrower door stays for the fight the
            // player is fighting, where a party body's turn is theirs and this
            // loop touches only the walk the player committed.
            let spent = self
                .game_mut()
                .map(|g| match (auto, player_turn) {
                    (true, _) => g.tactical_auto_beat(),
                    (false, true) => g.tactical_walk_beat(),
                    (false, false) => g.tactical_ai_beat(),
                })
                .unwrap_or(AiBeat::Idle);
            if spent == AiBeat::Idle {
                return;
            }
            if self.settle_tactical_end() {
                return;
            }
        }
    }

    /// How long the wild side waits before its next beat.
    ///
    /// Three waits, each derived from the fight rather than remembered — a
    /// cell of a walk, the hand-over before a body has spent anything, and
    /// the pause between arriving and striking. The middle one is the one
    /// the camera lives in: `Game::tactical_turn_opening` is true exactly
    /// between one body's action and the next body's first beat, which is
    /// the span `Fx::battle_center` holds the blow on screen and pans out of.
    fn tactical_beat(&self) -> f32 {
        let Some(game) = self.game() else {
            return 1.0 / TACTICAL_TURNS_PER_SECOND;
        };
        if game.tactical_walking() {
            return 1.0 / TACTICAL_STEPS_PER_SECOND;
        }
        if game.tactical_turn_opening() {
            return TACTICAL_HANDOVER_SECONDS;
        }
        1.0 / TACTICAL_TURNS_PER_SECOND
    }

    /// One press of a direction.
    ///
    /// Four outcomes and nothing to choose between them: a step, a departure
    /// that closed the fight, a swing at whatever stood in the way, and a
    /// refusal all owe the same settle — which is what
    /// `after_tactical_action` is. The match is kept rather than dropped
    /// because `StepOutcome` is exhaustive here, so a fifth answer has to be
    /// read by somebody before it compiles.
    fn tactical_step(&mut self, dir: (i32, i32)) {
        let Some(game) = self.game_mut() else { return };
        match game.tactical_step(dir) {
            StepOutcome::Moved => {}
            StepOutcome::Departed | StepOutcome::Struck | StepOutcome::Refused => {}
        }
        self.after_tactical_action();
    }

    /// Stops a party body's live walk where it stands, answering whether
    /// there was one to stop — the one door a key, a click and switching
    /// auto-attack off all go through. Only on the player's turn: a wild
    /// body's walk is the pacing loop's, and clearing it would have the AI
    /// plan a fresh one from wherever it stood.
    pub(crate) fn stop_player_walk(&mut self) -> bool {
        if !self.tactical_player_turn() {
            return false;
        }
        let Some(game) = self.game_mut() else {
            return false;
        };
        if !game.tactical_walking() {
            return false;
        }
        game.tactical_stop_walk();
        true
    }

    /// Commits the acting body to walking to `cell`, to be spent a cell a
    /// beat by `advance_tactical` — what a click on the board means on the
    /// player's turn.
    ///
    /// The engine plans the path and refuses a cell it cannot reach; the
    /// body's own cell is silently nothing, because the engine's empty path
    /// would otherwise read as out of reach. Nothing on the wild side's turn:
    /// `Game::tactical_walk_to` refuses it, and saying so would blame the
    /// player for a click the pacing loop owns.
    pub fn tactical_walk_to(&mut self, cell: (i32, i32)) {
        if self.mode() != Mode::TacticalBattle || !self.tactical_player_turn() {
            return;
        }
        let Some(game) = self.game_mut() else { return };
        if game
            .tactical_occupant(cell)
            .is_some_and(|body| Some(body) == game.tactical_actor())
        {
            return;
        }
        if !game.tactical_walk_to(cell) {
            self.refuse("Out of reach.");
        }
    }

    /// Opens the cell cursor on the acting body's own cell.
    ///
    /// Its own cell and not the nearest hostile: a `Radius` centred on the
    /// caster is a legal aim, and starting the cursor somewhere the player
    /// did not choose is how a blast lands on the party.
    fn open_tactical_aim(&mut self, intent: TacticalIntent) {
        let Some(run) = &mut self.run else { return };
        let Some(view) = run.game.tactical_view() else {
            return;
        };
        let Some(active) = view.active else { return };
        let acting = view.order[active].entity;
        let Some(body) = view.bodies.iter().find(|b| b.entity == acting) else {
            return;
        };
        let cursor = body.cell;
        self.enter(ScreenState::TacticalAim(TacticalAimScreen {
            cursor,
            intent,
        }));
    }

    /// Spends the chosen action on the cell the cursor is over.
    pub(crate) fn commit_tactical_aim(&mut self, aim: (i32, i32)) {
        let Some(&TacticalAimScreen { intent, .. }) = self.place.tactical_aim() else {
            return;
        };
        // Dropped before anything is spent, so a second Enter finds no aim.
        self.place.go(Mode::TacticalBattle);
        let Some(run) = &mut self.run else { return };
        let game = &mut run.game;
        let landed = match intent {
            // A body outranks a prop on the same cell; the engine refuses a
            // prop that cannot be broken, so no check is repeated here.
            TacticalIntent::Swing => match game.tactical_occupant(aim) {
                Some(target) => game.tactical_attack(target),
                None => game.tactical_attack_prop(aim),
            },
            TacticalIntent::Routine(index) => game.tactical_use_routine(index, aim),
            // The first of a relocation's two cells spends nothing and
            // commits nothing: it re-opens the cursor on the body it just
            // named. Refused here rather than at the engine's door so the
            // player gets the message while the cursor is still up —
            // `Game::tactical_teleport` would refuse the same cell, but a
            // turn spent walking back to the routine list to find out is
            // not what the other intents do.
            TacticalIntent::TeleportSubject(index) => {
                if game.teleport_subjects().contains(&aim) {
                    self.open_tactical_aim(TacticalIntent::TeleportTo {
                        index,
                        subject: aim,
                    });
                    if let Some(open) = self.place.tactical_aim_mut() {
                        open.cursor = aim;
                    }
                    return;
                }
                false
            }
            TacticalIntent::TeleportTo { index, subject } => {
                game.tactical_teleport(index, subject, aim)
            }
        };
        if !landed {
            self.refuse("Not from here.");
        }
        self.after_tactical_action();
    }

    /// What every tactical action owes: the fight may have ended inside it.
    pub(crate) fn after_tactical_action(&mut self) {
        self.settle_tactical_end();
    }

    /// Leaves for the results popup if the fight is over, and reports
    /// whether it did.
    ///
    /// **`has_active_battle` and not the tactical resource alone.** A fight
    /// that ended took `TacticalBattle` with it, and the board the popup is
    /// drawn over is the copy `Game::tactical_result_view` kept.
    pub(crate) fn settle_tactical_end(&mut self) -> bool {
        let over = self.game().is_some_and(|g| !g.has_active_battle());
        if !over {
            return false;
        }
        if let Some(run) = &mut self.run {
            run.tactical_target = None;
            run.tactical_carry = 0.0;
            // Per fight: the next one opens hands-on however this one ended.
            run.tactical_auto = false;
        }
        self.go(Mode::TacticalResult);
        self.check_game_over();
        true
    }

    /// Any key leaves the results popup for the map. No arrow carve-out, as
    /// `handle_battle_result_key` has: that screen scrolls a log pane, and
    /// this one lists results alone.
    pub(crate) fn handle_tactical_result_key(&mut self) {
        self.leave_battle_result();
        self.go(Mode::Playing);
    }
}
