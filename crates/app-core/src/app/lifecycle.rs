//! Starting, saving, loading and ending a session.

use crate::run::game_of_mut;
use crate::*;
use feral_processes_engine::notifications::NotificationSubject;

impl App {
    /// Where the game's content tree was resolved to, for a frontend that
    /// needs to load an asset of its own.
    ///
    /// Exposed rather than re-derived: `crates/launcher/src/paths.rs` is the
    /// one place a runtime path is decided, and this is already the value it
    /// handed over. A frontend resolving `assets/` for itself works on the
    /// build machine and nowhere else.
    pub fn assets_dir(&self) -> &Path {
        &self.assets_dir
    }

    /// The live run's `Game`, for a caller that touches nothing else on
    /// `App`. One that also needs another field borrows `self.run`
    /// directly: this borrows all of `App`.
    pub fn game(&self) -> Option<&Game> {
        crate::run::game_of(&self.run)
    }

    /// `game`'s mutable twin, with the same borrow caveat.
    pub fn game_mut(&mut self) -> Option<&mut Game> {
        crate::run::game_of_mut(&mut self.run)
    }

    /// Puts `game` in a fresh run, or drops the run for `None`, for a
    /// fixture that builds its own `Game`. Skips `install_game`'s
    /// telemetry and tab sync, as the field assignment it replaces did.
    /// Public and hidden because `#[cfg(test)]` does not cross crates and
    /// gui's tests need it too.
    #[doc(hidden)]
    pub fn set_game_for_test(&mut self, game: Option<Game>) {
        self.run = game.map(Run::new);
    }

    pub fn new(
        assets_dir: PathBuf,
        saves_dir: PathBuf,
        history_path: PathBuf,
        profile_path: PathBuf,
        arenas_dir: PathBuf,
        telemetry_path: PathBuf,
    ) -> Self {
        let (profile, profile_warning) = Profile::load(&profile_path);
        // A failed load leaves an empty ladder and an empty screen rather
        // than refusing to start — the same warn-and-carry-on contract every
        // asset db has. `Game::new` reports the per-file warnings itself.
        let (achievement_db, _) =
            AchievementDb::load_dir(&assets_dir.join("achievements")).unwrap_or_default();
        // Same contract: a missing directory leaves an empty index rather
        // than a failed start.
        let (help_db, _) = HelpDb::load_dir(&assets_dir.join("help")).unwrap_or_default();
        // Same warn-and-carry-on contract: an asset tree that will not load
        // leaves the creation wizard offering no class and no starter
        // routine — the pre-creation game — rather than refusing to start
        // the app.
        let creation_catalogue = CreationCatalogue::load(&assets_dir).unwrap_or_default();
        Self {
            depot_filter: None,
            rig_tool: None,
            machine_recipe: None,
            splice_rig: None,
            siphon: None,
            routine_draft: RoutineDraft::default(),
            design_draft: DesignDraft::default(),
            mode: Mode::MainMenu,
            run: None,
            status_line: profile_warning,
            log_filter: LogFilter::default(),
            info_tab: InfoTab::default(),
            last_on_base_floor: false,
            history_written: false,
            assets_dir,
            saves_dir,
            save_cache: std::sync::Mutex::default(),
            current_save_path: None,
            pending_save: None,
            history_path,
            profile_path,
            profile,
            achievement_db,
            help_db,
            help_stack: Vec::new(),
            quit: false,
            pending_structure: None,
            build_category: None,
            pending_trap: None,
            pending_build: None,
            pending_post_structure: None,
            menu_origin: None,
            hub_last: [const { None }; Hub::ALL.len()],
            hub_place: None,
            hub_rail_seen: None,
            site_return: None,
            quit_unsaved_pending: false,
            game_menu_in_run: false,
            command_return_row: None,
            dev_console_row: 0,
            hub_on_rail: true,
            pending_remove_structure: None,
            watching: None,
            pending_manifest: None,
            manifest_tab: ManifestTab::default(),
            pending_structure_manifest: None,
            pending_description: None,
            pending_notification: None,
            pending_level_up: None,
            last_level_up: None,
            level_up_origin: LevelUpOrigin::default(),
            stat_allocation: None,
            allocation_duel: None,
            perk_previews: Vec::new(),
            pending_perk_report: None,
            ending_screens: Vec::new(),
            ending_page: 0,
            allocation_spent: Default::default(),
            allocation_origin: AllocationOrigin::default(),
            manifest_origin: ManifestOrigin::default(),
            pending_fuse_first: None,
            pending_fuse_second: None,
            pending_breed_bay: None,
            pending_breed_first: None,
            pending_breed_second: None,
            fuse_name_input: String::new(),
            pending_rename: None,
            rename_input: String::new(),
            pending_routine_holder: None,
            pending_refactor_target: None,
            pending_develop_target: None,
            pending_extract_program: None,
            pending_extract_index: None,
            pending_field_routine: None,
            field_cursor: None,
            tactical_cursor: None,
            pointer_hover: None,
            pointer_stroke: None,
            picker_clicked: None,
            tactical_target: None,
            pending_tactical: None,
            pending_tactical_emulate: None,
            tactical_carry: 0.0,
            tactical_auto: false,
            excavate_cursor: None,
            excavate_anchor: None,
            excavate_brush: None,
            excavate_plot: false,
            pending_plot: None,
            pending_battle_action: None,
            pending_party_attack: false,
            pending_special_ability: None,
            pending_inventory_item: None,
            mod_copy: None,
            refit_copy: None,
            pending_inspect: None,
            pending_swap_slot: None,
            pending_swap_target: None,
            pending_equip_program: None,
            pending_memory_program: None,
            memories_origin: Mode::Companion,
            memories_return_row: 0,
            pending_settlement: None,
            pending_outpost: None,
            outpost_name: TextField::default(),
            pending_erase: None,
            erase_quantity_input: String::new(),
            pending_downed_program_index: None,
            basket_rows: Vec::new(),
            basket_rack_room: 0,
            basket_amounts: Vec::new(),
            caravan_amounts: Vec::new(),
            settlement_amounts: Vec::new(),
            pending_dispatch_site: None,
            dispatch_squad: Vec::new(),
            pending_dispatch_destination: None,
            route_cargo_amounts: Vec::new(),
            route_standing: false,
            basket_room: None,
            transfer_source: TransferSource::Base(TransferAt::PackOnly),
            pending_craft: None,
            craft_quantity_input: String::new(),
            careful_craft: false,
            compile_progress: None,
            compile_ticks_carry: 0.0,
            pending_order: None,
            order_quantity_input: String::new(),
            standing_order: false,
            pending_trade_structure: None,
            pending_trade_choice: None,
            trade_origin: TradeOrigin::Trader,
            pending_trade_program: None,
            trade_quantity_input: String::new(),
            zoom: 2,
            stack_zoom: STACK_MAP_MIN_ZOOM,
            log_expanded: false,
            paused: false,
            world_speed: WorldSpeed::Fast,
            walk: None,
            drag_ticks_owed: 0,
            menu_selected: 0,
            list_filters: Vec::new(),
            work_column: 0,
            world_map_center: (0, 0),
            world_map_list_focused: false,
            help_links_focused: false,
            help_link_selected: 0,
            research_graph_view: true,
            last_autosave_tick: 0,
            pending_sounds: Vec::new(),
            pending_impacts: Vec::new(),
            reveal: BattleReveal::default(),
            status_age: 0.0,
            realtime_ticks_carry: 0.0,
            arenas_dir,
            arena: None,
            pending_arena_pick: None,
            arena_save_input: String::new(),
            arena_enabled: crate::app::arena::dev_arena_enabled(),
            telemetry_enabled: crate::app::dev_console::dev_flag("FERAL_DEV_LOG"),
            telemetry_path,
            dev_console: crate::app::dev_console::dev_console_enabled(),
            dev_templates: None,
            creation_step: CreationStep::Difficulty,
            creation_choice: CharacterChoice::default(),
            creation_difficulty: None,
            creation_catalogue,
            creation_icon_editor: None,
            creation_icon_seeded: false,
            new_game_seed: None,
            user_sprite_dir: None,
            sprite_library: HashMap::new(),
            sprite_disabled: HashMap::new(),
            sprite_edited: HashSet::new(),
            pending_sprite_revert: None,
            sprite_static_subjects: None,
            sprite_editor: None,
            pending_sprite_writes: Vec::new(),
        }
    }

    /// Drains every `SoundEvent` queued since the last call — a frontend
    /// with audio calls this once per frame and plays whatever comes back;
    /// one without can just drop the result.
    ///
    /// **A battle map's blows are drained here too**, off the engine's own
    /// queue rather than the reveal, so each is heard in the frame it lands —
    /// see `SwingCueQueue` for why the reveal could not carry them. First,
    /// because a blow comes before whatever it settled.
    pub fn take_sounds(&mut self) -> Vec<SoundEvent> {
        let mut sounds: Vec<SoundEvent> = self
            .game_mut()
            .map(|game| game.take_swing_cues())
            .unwrap_or_default()
            .into_iter()
            .map(crate::app::input::swing_sound)
            .collect();
        sounds.append(&mut self.pending_sounds);
        sounds
    }

    /// Drains the impacts the reveal has released since the last call, in
    /// line order. `take_sounds`'s pattern: app-core queues, the frontend
    /// drains once a frame. Outside a battle mode the queue is emptied and
    /// nothing returned: a key can leave the fight in the frame the reveal
    /// queued a blow, and group ids restart at 0 per fight, so a survivor
    /// would land on the next fight's rows.
    pub fn take_pending_impacts(&mut self) -> Vec<Impact> {
        let impacts = std::mem::take(&mut self.pending_impacts);
        if self.mode.is_battle() {
            impacts
        } else {
            Vec::new()
        }
    }

    /// Every `*.bin` file in the saves directory, newest first. Missing
    /// directory reads as no saves rather than an error — nothing to show
    /// on a first run before anything's ever been saved.
    ///
    /// The directory is listed on every call but a file is parsed only when
    /// its size or modification time moved since the last one, through
    /// `save_cache`; a file gone from the directory leaves the cache too.
    pub fn list_saves(&self) -> Vec<SaveEntry> {
        let Ok(entries) = std::fs::read_dir(&self.saves_dir) else {
            return Vec::new();
        };
        // A panic mid-listing poisons the lock, but every insert is whole,
        // so what it guards is still a set of complete entries.
        let mut cache = self
            .save_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut seen = std::collections::HashSet::new();
        let mut saves: Vec<(SystemTime, SaveEntry)> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|ext| ext == "bin"))
            .map(|e| {
                let path = e.path();
                let meta = e.metadata().ok();
                let modified = meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .unwrap_or(UNIX_EPOCH);
                let len = meta.as_ref().map_or(0, |m| m.len());
                let cached = cache
                    .entry(path.clone())
                    .and_modify(|c| {
                        if c.modified != modified || c.len != len {
                            *c = CachedSave::read(&path, modified, len);
                        }
                    })
                    .or_insert_with(|| CachedSave::read(&path, modified, len));
                let entry = SaveEntry {
                    path: path.clone(),
                    name: cached.name.clone(),
                    summary: cached.summary.clone(),
                };
                seen.insert(path);
                (modified, entry)
            })
            .collect();
        cache.retain(|path, _| seen.contains(path));
        saves.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
        saves.into_iter().map(|(_, entry)| entry).collect()
    }

    /// Fixes the world seed of the next run started from the wizard.
    pub fn seed_next_game(&mut self, seed: u32) {
        self.new_game_seed = Some(seed);
    }

    /// A fresh, filesystem-safe save filename for a just-started game —
    /// unique enough for one-per-second play sessions, which is the only
    /// case that matters here.
    fn new_save_path(&self) -> PathBuf {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.saves_dir.join(format!("save_{ts}.bin"))
    }

    /// Starts a run from a finished `CharacterChoice` — the creation
    /// wizard's commit, and the only caller. `Game::new_with` is what
    /// applies the choice; `Game::new` keeps its own signature and is what
    /// the ~1,600 test call sites use.
    pub(crate) fn start_new_game(&mut self, difficulty: DifficultyMode, choice: &CharacterChoice) {
        let seed = self.new_game_seed.take().unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs() as u32)
                .unwrap_or(1)
        });
        match Game::new_with(seed, difficulty, &self.assets_dir, choice) {
            Ok(mut game) => {
                // Re-read rather than trusting the copy loaded at startup:
                // an earlier run this session will have written to it.
                let (mut profile, warning) = Profile::load(&self.profile_path);
                profile.keep_settings_from(&self.profile);
                self.profile = profile;
                // The wizard's own write to the cross-run profile.
                //
                // **Only a drawing writes it.** `player_icon` is the last
                // thing *drawn*, which is what makes it survive into the
                // next run; a character who wears one of the five presets
                // simply has no icon in their save, and the art the player
                // made stays where it is. Writing `choice.icon` through
                // unconditionally erased it, permanently and with no undo,
                // the first time anyone picked a glyph.
                //
                // Through `Profile::save` rather than the pending-write
                // queue `flush_profile_writes` drains: that queue is fed by
                // `Game::take_pending_profile_writes`, and an icon chosen
                // before the run exists has no `Game` to queue it. The
                // write sits before `install_profile` so a failure still
                // reports through the same `status_line`.
                let mut icon_write_error = None;
                if let Some(icon) = choice.icon.as_ref() {
                    self.profile.player_icon = Some(icon.encode());
                    icon_write_error = self.profile.save(&self.profile_path).err();
                }
                game.install_profile(self.profile.clone());
                // The one place a profile is ever paid out. `load_game`
                // deliberately does not do this — see the comment there.
                game.grant_profile_rewards();
                self.last_autosave_tick = game.current_tick();
                self.install_game(game);
                self.current_save_path = Some(self.new_save_path());
                self.history_written = false;
                self.status_line = icon_write_error
                    .map(|e| format!("Could not write profile: {e}"))
                    .or(warning);
                self.mode = Mode::Playing;
                // Save immediately so the new slot shows up in the load
                // list (and survives a crash) even before the first
                // autosave interval elapses.
                self.save_game();
            }
            Err(e) => self.status_line = Some(format!("Failed to start game: {e}")),
        }
    }

    /// Public for the launcher's `--template` flag, which boots straight
    /// into a generated save rather than by way of the load menu. A failure
    /// leaves the app on the main menu with the reason in the status line,
    /// which is what that path wants too — a bad template should drop you
    /// into the game you could have started anyway, not kill the process.
    pub fn load_game(&mut self, path: PathBuf) {
        match Game::load(&path, &self.assets_dir) {
            Ok(mut game) => {
                let (mut profile, warning) = Profile::load(&self.profile_path);
                profile.keep_settings_from(&self.profile);
                self.profile = profile;
                game.install_profile(self.profile.clone());
                // `grant_profile_rewards` is deliberately NOT called here,
                // and the omission is the whole of the never-on-load rule:
                // this save's stats and Perk Points already hold what the
                // profile paid when the run started, so paying again would
                // double them on every single reload. Installing is still
                // needed, or `achievement_system` would re-earn every rung
                // the profile already holds.
                self.last_autosave_tick = game.current_tick();
                self.install_game(game);
                self.current_save_path = Some(path);
                self.history_written = false;
                self.status_line = warning;
                self.mode = Mode::Playing;
            }
            Err(e) => self.status_line = Some(format!("Failed to load game: {e}")),
        }
    }

    /// Writes the run to its slot, reporting whether it landed. The bool is
    /// there for the Save & quit page, which must not throw
    /// the run away on the strength of a save that failed.
    pub(crate) fn save_game(&mut self) -> bool {
        let Some(path) = &self.current_save_path else {
            return false;
        };
        let Some(game) = game_of_mut(&mut self.run) else {
            return false;
        };
        match game.save(path) {
            Ok(()) => {
                self.status_line = Some("Game saved.".to_string());
                true
            }
            Err(e) => {
                self.status_line = Some(format!("Save failed: {e}"));
                false
            }
        }
    }

    /// Drops the run and returns to the main menu. Reached from the game
    /// menu's Save & quit page and from the game-over screen.
    pub(crate) fn leave_run(&mut self) {
        self.run = None;
        self.watching = None;
        self.status_line = None;
        self.mode = Mode::MainMenu;
    }

    pub(crate) fn handle_quit_app_confirm_key(&mut self, key: GameKey) {
        if key == GameKey::Esc {
            self.mode = Mode::MainMenu;
            return;
        }
        match self.yes_no(key) {
            Some(true) => self.quit = true,
            Some(false) => self.mode = Mode::MainMenu,
            _ => {}
        }
    }

    /// Silently saves to the same slot `s` does, once at least
    /// `AUTOSAVE_INTERVAL_TICKS` game ticks have passed since the last one —
    /// checked after every keypress so it fires no matter which action
    /// (movement, rest, a cronjob cycle, ...) advanced the clock. Doesn't
    /// touch `status_line` on success so it doesn't cover up a more useful
    /// message from whatever the player just did; a failure does surface,
    /// since silently failing to protect their progress would be worse.
    pub(crate) fn maybe_autosave(&mut self) {
        let Some(path) = self.current_save_path.clone() else {
            return;
        };
        let Some(game) = game_of_mut(&mut self.run) else {
            return;
        };
        let current = game.current_tick();
        if current.saturating_sub(self.last_autosave_tick) < AUTOSAVE_INTERVAL_TICKS {
            return;
        }
        self.last_autosave_tick = current;
        if let Err(e) = game.save(&path) {
            self.status_line = Some(format!("Autosave failed: {e}"));
        }
    }

    /// The cross-run profile as last read from or written to disk. The
    /// achievements screen reads this rather than the running `Game`'s copy,
    /// because it is reachable from the main menu where there is no run.
    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    /// The achievements screen's rows — every authored rung, earned or not.
    ///
    /// The one source of both the row count this scrolls against and the rows
    /// gui draws, per the read-only-screen rule: a renderer that rebuilt the
    /// list could scroll to a row that isn't drawn.
    pub fn achievement_rows(&self) -> Vec<AchievementRow> {
        feral_processes_engine::achievements::report(&self.achievement_db, &self.profile)
    }

    /// Everything that has to happen after the world may have ticked, in one
    /// place so a third tick site cannot pick up one half and miss the other.
    ///
    /// **An arena session returns before any of it.** Both callees write to
    /// disk, and an arena fight is not a run: an autosave would need a slot
    /// this session deliberately has none of, and a rung earned here would
    /// land in the real `profile.ron` and then be paid out to every future
    /// new game by `grant_profile_rewards`. One guard covers both precisely
    /// because this function is the one place they happen.
    pub(crate) fn after_tick(&mut self) {
        // Deliberately above the arena guard too: this is UI bookkeeping,
        // not a disk write, so an arena fight is not a reason to skip it.
        self.sync_info_tab_to_locale(false);
        // **Deliberately above the guard, and the exception is the point.**
        // The rule below exists so a tester's fight cannot corrupt a save or
        // pay a real profile reward; a dev-only file under `dev-logs/` does
        // neither, and the arena is the single place a recorded fight is
        // most wanted. `an_arena_fight_still_writes_telemetry` is what stops
        // this being folded back inside for tidiness.
        self.flush_battle_telemetry();
        self.refresh_beside();
        if self.in_arena() {
            return;
        }
        self.flush_profile_writes();
        self.maybe_autosave();
        self.show_next_notification();
    }

    /// Takes the screen for the next queued notification, if the player is
    /// somewhere it is safe to.
    ///
    /// **`Mode::Playing` and nothing else**, which is the whole of the
    /// timing rule: a fight, any picker and text entry all keep the queue
    /// waiting rather than being interrupted. Nothing is dropped — the
    /// engine holds the queue and this is its only reader, so a notification
    /// raised four frames down is still there when the party surfaces.
    ///
    /// The **one writer** of `pending_notification` — and, ahead of it, of
    /// `pending_level_up`.
    ///
    /// The level-up check sits here rather than beside it so it inherits
    /// this door's whole gate for free: `Mode::Playing` only, and — since
    /// this is `after_tick`'s tail, called after the `in_arena()` early
    /// return above it — never during a staged arena fight. Checked first,
    /// so a level earned in the same fight a notification queued shows its
    /// own page before the notification does, and the notification is not
    /// dropped, only delayed one screen further.
    pub(crate) fn show_next_notification(&mut self) {
        if self.mode != Mode::Playing {
            return;
        }
        let Some(game) = self.game_mut() else { return };
        if let Some(report) = game.take_level_up_report() {
            self.pending_level_up = Some(report);
            self.level_up_origin = LevelUpOrigin::Map;
            self.mode = Mode::LevelUp;
            return;
        }
        let Some(next) = game.take_notification() else {
            return;
        };
        self.pending_notification = Some(next);
        self.mode = Mode::Notification;
    }

    /// Only Esc or Enter dismisses — any key used to, and an incidental
    /// keypress was blowing past a notification before it was read. Enter is
    /// the other deliberate key: the one a player reaches for to say "got it". The next one takes
    /// the screen straight away if there is one, so a burst arrives one at
    /// a time rather than being collapsed into the last of them — which is
    /// why this pops here rather than falling back to `Mode::Playing` and
    /// waiting a tick for `after_tick`, a tick that does not come until the
    /// player acts.
    pub(crate) fn handle_notification_key(&mut self, key: GameKey) {
        match key {
            GameKey::Esc | GameKey::Enter => {}
            GameKey::Char(c) if c.eq_ignore_ascii_case(&'w') => {
                if !self.watch_notification_subject() {
                    return;
                }
            }
            GameKey::Char(c) if matches!(c.to_ascii_lowercase(), 'd' | 't') => {
                if !self.opt_out_of_notification(c.eq_ignore_ascii_case(&'d')) {
                    return;
                }
            }
            _ => return,
        }
        self.pending_notification = None;
        self.mode = Mode::Playing;
        let next = self.game_mut().and_then(|game| game.take_notification());
        if let Some(next) = next {
            self.pending_notification = Some(next);
            self.mode = Mode::Notification;
        }
    }

    /// Where the map's camera should centre while a notice with a subject is
    /// up, or `None` for the ordinary centred panel. Resolved every call,
    /// `watch_center`'s way: the queue waits on the player, and a program can
    /// move or vanish meanwhile.
    pub fn notification_focus(&self) -> Option<(i32, i32)> {
        let subject = self.pending_notification.as_ref()?.subject.as_ref()?;
        self.game()?.subject_position(subject)
    }

    /// The program `W` would follow, if the open notice names one the engine
    /// can place — the same gate the manifest's `W` uses. The one definition
    /// both the key and the hint line ask, so the hint offers `W` exactly
    /// when the key does something.
    fn notification_watch_target(&self) -> Option<Entity> {
        let NotificationSubject::Entity(entity) =
            *self.pending_notification.as_ref()?.subject.as_ref()?
        else {
            return None;
        };
        self.game()?.watch_position(entity)?;
        Some(entity)
    }

    /// Whether the open notice offers `[W] Watch`.
    pub fn notification_watchable(&self) -> bool {
        self.notification_watch_target().is_some()
    }

    /// `W` on a notice: follow its program once the notice closes. Inert,
    /// `false`, when `notification_watch_target` has nothing.
    fn watch_notification_subject(&mut self) -> bool {
        let Some(entity) = self.notification_watch_target() else {
            return false;
        };
        self.watching = Some(entity);
        true
    }

    /// `D` ("don't show again") or `T` (guidance off) on a notice. `false`
    /// when the notice offers neither. A guidance popup's own key goes first
    /// and unchanged; a repeating milestone's `silence_key` is the second
    /// route, `D` only.
    fn opt_out_of_notification(&mut self, is_d: bool) -> bool {
        let Some(note) = self.pending_notification.as_ref() else {
            return false;
        };
        let ftue_key = note.ftue_key.clone();
        let silence_key = note.silence_key;
        let Some(game) = game_of_mut(&mut self.run) else {
            return false;
        };
        if let Some(ftue_key) = ftue_key {
            if is_d {
                game.ftue_never(&ftue_key);
            } else {
                game.set_guidance(false);
            }
        } else if let (true, Some(slug)) = (is_d, silence_key) {
            game.silence_notification(slug);
        } else {
            return false;
        }
        // Now rather than at the next tick: nothing about dismissing a
        // popup is guaranteed to reach `after_tick`.
        self.flush_profile_writes();
        true
    }

    /// The one door a `Game` becomes the live run through — a new game, a
    /// load, or an arena staging.
    ///
    /// It exists so telemetry is armed *before* the game can tick. Arming
    /// inside `flush_battle_telemetry` instead would leave the first
    /// `idle_tick` of a session — which can open a nest fight on its own —
    /// unrecorded, and a fourth install site added later would silently
    /// collect nothing at all.
    pub(crate) fn install_game(&mut self, mut game: Game) {
        if self.telemetry_enabled {
            game.enable_telemetry();
        }
        self.run = Some(Run::new(game));
        // A walk is intent aimed at the run that queued it — a fresh or
        // just-loaded one has no route in progress to resume, and a stale
        // `Travel` surviving the swap would send the party wherever that
        // tile ended up meaning in the new run.
        self.walk = None;
        self.drag_ticks_owed = 0;
        // The replaced run's `Entity`, which names some other body here.
        self.watching = None;
        // Forced: a fresh or just-loaded run has no prior side to compare
        // against, so it must open on the true tab rather than wait for a
        // crossing that, from this run's point of view, already happened
        // before it existed.
        self.sync_info_tab_to_locale(true);
    }

    /// Keeps `info_tab` in step with whether the party stands on the base's
    /// floor: CREW off it, BASE on it — the bare field and the Stack read as
    /// the same "outside" here, matching `Game::on_base_floor`.
    ///
    /// One writer for the whole tab, `Game::attention`'s reason: `after_tick`
    /// calls this with `force: false` on every tick, so walking out, walking
    /// back in, and a zone breach — which changes the locale without any
    /// locale-specific verb of its own — all reach it through the one hook
    /// that already runs after anything able to move the party, rather than
    /// each verb setting the tab itself.
    ///
    /// `force` is why `install_game` shares this function instead of
    /// duplicating the "which tab does this state want" mapping: it writes
    /// unconditionally, where the tick path only writes on an actual change
    /// of side. That difference is also what leaves a manual `1`/`2`/`3`/`4`
    /// press alone — those keys `return` before `after_tick` is ever
    /// reached, and this only overwrites `info_tab` when `last_on_base_floor`
    /// disagrees with where the party now stands.
    pub(crate) fn sync_info_tab_to_locale(&mut self, force: bool) {
        let Some(game) = self.game() else { return };
        let on_floor = game.on_base_floor();
        if force || on_floor != self.last_on_base_floor {
            self.info_tab = if on_floor {
                InfoTab::Base
            } else {
                InfoTab::Crew
            };
        }
        self.last_on_base_floor = on_floor;
    }

    /// Appends everything the engine recorded since the last tick, one JSON
    /// object per line.
    ///
    /// Every tick rather than at battle end: appending is cheap, and a
    /// crash mid-session should not cost the fight that caused it.
    ///
    /// A failed write reports on the status line and the run carries on —
    /// the contract `flush_profile_writes` keeps, and for the same reason: a
    /// dev log must never take a run down with it.
    fn flush_battle_telemetry(&mut self) {
        if !self.telemetry_enabled {
            return;
        }
        let Some(game) = self.game_mut() else { return };
        let records = game.take_telemetry();
        if records.is_empty() {
            return;
        }
        if let Err(e) = crate::app::telemetry::append_records(&self.telemetry_path, &records) {
            self.status_line = Some(format!("Could not write telemetry: {e}"));
        }
    }

    /// Banks the run's score into the profile file: the engine computes the
    /// delta, this copy adds it and writes. Written here and now rather than
    /// through `PendingProfileWrites`, because `after_tick` is not reached
    /// on the game-over path.
    pub(crate) fn bank_run_score(&mut self) {
        let Some(game) = self.game_mut() else { return };
        let delta = game.bank_run_score();
        if delta == 0 {
            return;
        }
        self.profile.lifetime_score += delta;
        if let Err(e) = self.profile.save(&self.profile_path) {
            self.status_line = Some(format!("Could not write profile: {e}"));
        }
    }

    /// Writes `profile.ron` if this tick earned anything.
    ///
    /// Immediately, not at run end: a permadeath run that ends badly must not
    /// lose what it proved. A failed write costs the profile update and
    /// nothing else — it must never take the run down with it.
    pub(crate) fn flush_profile_writes(&mut self) {
        let Some(game) = self.game_mut() else { return };
        if !game.take_pending_profile_writes() {
            return;
        }
        // The engine's copy knows what was earned but not a volume changed
        // since it was installed.
        let mut fresh = game.profile().clone();
        fresh.keep_settings_from(&self.profile);
        self.profile = fresh;
        if let Err(e) = self.profile.save(&self.profile_path) {
            self.status_line = Some(format!("Could not write profile: {e}"));
        }
    }

    /// Writes the ended run back over its own slot, so the flatline reaches
    /// disk. `SaveData::game_over` is what `Game::load` refuses on, and
    /// without this the file is still the last autosave — a run with no
    /// record of the death and at most `AUTOSAVE_INTERVAL_TICKS` behind it,
    /// which is what let a Permadeath player reload out of one.
    ///
    /// Under the same latch as the history line and below `check_game_over`'s
    /// arena return, for that call's own reason: an arena session touches no
    /// disk, and a fight lost against a Permadeath save is not the run.
    ///
    /// Also the escape's save: it banks the card, and a reload of the
    /// pre-escape file would otherwise bank it again.
    ///
    /// A failed write is surfaced rather than swallowed — it is the one
    /// failure that hands the run back — and it is `flush_profile_writes`'
    /// wording because it is the same kind of news.
    pub(crate) fn seal_run(&mut self) {
        let Some(path) = self.current_save_path.clone() else {
            return;
        };
        let Some(game) = self.game_mut() else { return };
        if let Err(e) = game.save(&path) {
            self.status_line = Some(format!("Could not seal the run: {e}"));
        }
    }

    /// Guarded separately from `after_tick` rather than folded into it,
    /// because it is not a post-tick concern and is not called from there:
    /// its three callers are the battle tail, the trade screen and the map,
    /// each asking whether the run has just ended.
    ///
    /// An arena fight can reach it — a `Save` player source carries its own
    /// difficulty in, so a lost fight against a Permadeath save *is* a
    /// game over — and what must not follow is a `run_history.log` entry
    /// for a fight that was never a run.
    pub(crate) fn check_game_over(&mut self) {
        let over = self
            .game()
            .map(|g| g.is_game_over().is_some())
            .unwrap_or(false);
        if !over {
            return;
        }
        if self.in_arena() {
            self.finish_arena_fight();
            return;
        }
        if !self.history_written {
            if let Some(game) = game_of_mut(&mut self.run) {
                let _ = game.write_history(&self.history_path);
            }
            self.history_written = true;
            // Before `seal_run`, so the sealed save carries `banked`.
            self.bank_run_score();
            self.seal_run();
        }
        // The other exit from both results screens: a run that ends on the
        // losing round never gets a key press on the results screen, so
        // without this the fight's blow-by-blow would sit in the log the
        // history screen reads.
        if matches!(self.mode, Mode::BattleResult | Mode::TacticalResult) {
            self.leave_battle_result();
        }
        self.mode = Mode::GameOver;
    }
}

impl CachedSave {
    fn read(path: &Path, modified: SystemTime, len: u64) -> Self {
        let (name, summary) = read_save_entry(path);
        Self {
            modified,
            len,
            name,
            summary,
        }
    }
}

/// A save's name and one-line summary for the load list, parsed from the
/// file. The summary is `None` when the file does not read under the
/// current `save::SAVE_FORMAT_VERSION`.
fn read_save_entry(path: &Path) -> (String, Option<String>) {
    let data = feral_processes_engine::save::load_from_file(path).ok();
    // The player's own name, which is most of why the creation wizard's
    // Name step is worth having. A save from before it — or one whose
    // player left the field blank — falls back to the filename, which is
    // what every save used to show.
    let name = data
        .as_ref()
        .map(|d| d.player.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| {
            path.file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_string_lossy().into_owned())
        });
    let summary = data.map(|data| {
        // A run that ended says so in place of its clock: the tick it
        // stopped at is the one figure that cannot help anyone here, and
        // the slot is not loadable.
        let state = match data.game_over {
            Some(_) => "FLATLINED".to_string(),
            None => format!("tick {}", data.tick),
        };
        format!(
            "Lv{} · Zone {} · {:?} · {state}",
            data.player.level, data.zone, data.difficulty
        )
    });
    (name, summary)
}
