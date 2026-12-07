//! The top-level key dispatch every screen's handler hangs off, and the
//! idle clock that keeps the world moving between key presses.

use crate::*;
use feral_processes_engine::ResearchTree;

/// Which cue a swing's band plays. Three clips, not four: `Fumble` plays
/// `Miss` rather than a fourth sound, since both are "the swing failed" to
/// the ear and the log line already carries the extra severity narration
/// (a plain miss glances off; a fumble backfires, or worse) — a distinct
/// fumble clip would be the one cue in the game keyed to something the
/// player has to read the log to tell apart from a miss by sound alone.
pub(crate) fn swing_sound(outcome: SwingOutcome) -> SoundEvent {
    match outcome {
        SwingOutcome::Crit => SoundEvent::Crit,
        SwingOutcome::Hit => SoundEvent::Hit,
        SwingOutcome::Miss | SwingOutcome::Fumble => SoundEvent::Miss,
    }
}

/// How loud a band is. Deliberately not an `Ord` derived on `SwingOutcome`:
/// the enum's own order is the four bands `battle::resolve_attack` draws,
/// and reading a ranking into it would make a reordering there silently
/// change what a skipped round, or an auto-resolved one, sounds like.
///
/// `pub(crate)` beyond `loudest_cue` alone for `App::auto_resolve`'s
/// tactical arm — see `battle::drain_tactical_auto_resolve_cues` — which
/// ranks `SwingCueQueue`'s raw `SwingOutcome`s rather than `LogLine`s.
pub(crate) fn cue_rank(outcome: SwingOutcome) -> u8 {
    match outcome {
        SwingOutcome::Crit => 2,
        SwingOutcome::Hit => 1,
        SwingOutcome::Miss | SwingOutcome::Fumble => 0,
    }
}

/// The one cue a skipped stretch of narration is heard as — the loudest band
/// among the lines it dumps, or `None` when none of them was a swing.
///
/// One, not one per line: `App::skip_reveal` releases a whole round at once,
/// and a cue per swing would be six clips inside a single frame. Loudest
/// rather than first, so a round that landed a crit sounds like a crit
/// however many plain hits it also drew.
pub(crate) fn loudest_cue(lines: &[LogLine]) -> Option<SoundEvent> {
    lines
        .iter()
        .filter_map(|line| line.outcome)
        .max_by_key(|&outcome| cue_rank(outcome))
        .map(swing_sound)
}

/// The transitions that re-enter a list the player was already in, and so
/// must not have their highlight reset to the top of it. Every other mode
/// change starts fresh — see `App::handle_key`.
///
/// The first is a screen backing out into the one that opened it, and the
/// returning handler has already put `menu_selected` on the row the
/// side-trip was about: `leave_staffing` on the structure that was staffed.
///
/// The roster's pair is the outward leg as well, which the others don't need.
/// `Mode::Manifest` indexes nothing with `menu_selected` — it pages with ←/→
/// off `pending_manifest` — so the roster's row is simply parked there for the
/// duration, and that parked value is what Esc restores when the sheet has
/// been paged onto the player, who has no roster row for `leave_manifest` to
/// find.
fn keeps_highlight(before: Mode, after: Mode) -> bool {
    matches!(
        (before, after),
        (Mode::StructureAssign, Mode::Structures)
            | (Mode::Companion, Mode::Manifest)
            | (Mode::Manifest, Mode::Companion)
            // Esc from the memories page puts back the row it parked in
            // `memories_return_row`; the page itself starts scrolled to the
            // top, so the way in is not listed.
            | (Mode::CompanionMemories, Mode::Companion)
            | (Mode::CompanionMemories, Mode::Manifest)
            // The dossier is a page of the manifest, and the manifest is
            // where the roster's row is *parked* for the duration (see this
            // function's doc). Without this pair, opening `[D]` and pressing
            // Esc twice lands back on the roster at row 0 rather than on the
            // program you were reading.
            | (Mode::Manifest, Mode::Dossier)
            | (Mode::Dossier, Mode::Manifest)
            // `S` on a program's Stats tab lends the highlight to the Points
            // screen's cursor; `leave_allocation` puts the parked row back
            // and this keeps the loop above from zeroing it again.
            | (Mode::AllocateStats, Mode::Manifest)
            // M2, final review: the picker has 49 rows and no scroll, so
            // losing the highlight on Esc from the editor means you cannot
            // edit row 30, back out, and press `t` on the same row.
            | (Mode::SpritePicker, Mode::SpriteEditor)
            | (Mode::SpriteEditor, Mode::SpritePicker)
            // `close_dev_picker` has already put the keypad's row back.
            | (Mode::DevItemPicker, Mode::DevConsole)
            | (Mode::DevZonePicker, Mode::DevConsole)
            // Buying a level opens its page and `Enter` comes back: the
            // player is buying down a list, and losing the row after each
            // level would make that key, page, scroll, key.
            | (Mode::Perks, Mode::PerkBought)
            | (Mode::PerkBought, Mode::Perks)
            // A Workbench build row's list or name field hands back to the
            // row that opened it (`leave_pick`, `leave_design_pick`), so the
            // next row is one key away rather than a walk from the top.
            | (Mode::RoutineBuildPick, Mode::RoutineBuild)
            | (Mode::RoutineBuildName, Mode::RoutineBuild)
            | (Mode::WeaponBuildPick, Mode::WeaponBuild)
            | (Mode::WeaponBuildName, Mode::WeaponBuild)
    )
}

/// The row a typed digit or lowercase letter names, if the list has one:
/// `menu_shortcut`'s labels read back. `battle_row`, the classic battle
/// screen's resolver, is its only caller.
pub(crate) fn shortcut_row(c: char, len: usize) -> Option<usize> {
    if let Some(d) = c.to_digit(10) {
        // Rows are labelled from `1` (see `menu_shortcut`), so `0`
        // labels nothing and must fall out here. Subtracting through
        // `checked_sub` rather than guarding with `d >= 1` is what
        // keeps that structural: `then_some` takes its argument by
        // value, so a guard leaves `0usize - 1` still evaluated.
        return (d as usize).checked_sub(1).filter(|&idx| idx < len);
    }
    // Lowercase only. Uppercase is reserved for screen actions —
    // `S`/`B` quick-trade a single unit off the highlighted row —
    // and a shifted letter that also picked a row would fire both
    // on one keypress, on a screen where one of them spends money.
    if !c.is_ascii_lowercase() {
        return None;
    }
    let idx = DIGIT_ROWS + (c as usize - 'a' as usize);
    (idx < len).then_some(idx)
}

impl App {
    /// Shared list handling: `len` is how many selectable rows the menu
    /// currently has. Up/Down move `menu_selected` (wrapping),
    /// PageUp/PageDown move it a page (clamped), and all return `None`;
    /// Enter resolves to whatever `menu_selected` highlights. Any other key,
    /// digits and letters included, or an empty menu, returns `None`. The
    /// classic battle screen's `battle_row` is the one place a typed digit
    /// picks a row.
    pub(crate) fn selected_index(&mut self, key: GameKey, len: usize) -> Option<usize> {
        if len == 0 {
            return None;
        }
        match key {
            GameKey::Up => {
                self.menu_selected = (self.menu_selected + len - 1) % len;
                None
            }
            GameKey::Down => {
                self.menu_selected = (self.menu_selected + 1) % len;
                None
            }
            // Clamped, not wrapped: a held page key parks at the end it was
            // paging toward instead of cycling the list.
            GameKey::PageUp => {
                self.menu_selected = self.menu_selected.saturating_sub(MENU_PAGE_ROWS);
                None
            }
            GameKey::PageDown => {
                self.menu_selected = (self.menu_selected + MENU_PAGE_ROWS).min(len - 1);
                None
            }
            GameKey::Enter => Some(self.menu_selected.min(len - 1)),
            _ => None,
        }
    }

    /// The answer to a two-row `[Yes, No]` confirm, `None` while the player
    /// has not given one. `y`/`n` answer directly, Up/Down moves the
    /// highlight and Enter answers for whichever row it is on; every other
    /// key is ignored so a stray press never settles the question. Esc is
    /// left to the caller, whose way back differs. One door for every
    /// confirm, so they cannot disagree about what Enter means.
    pub(crate) fn yes_no(&mut self, key: GameKey) -> Option<bool> {
        let options = ['y', 'n'];
        self.selected_index(key, options.len())
            .or_else(|| match key {
                GameKey::Char(c) => options.iter().position(|&o| o == c.to_ascii_lowercase()),
                _ => None,
            })
            .map(|i| i == 0)
    }

    /// Up/Down scrolling for a screen with nothing to pick: the read-only
    /// views (see `handle_history_key`) are drawn into the same popup as every
    /// menu, and its window follows the highlighted row, so moving that
    /// highlight *is* scrolling. `selected_index` already does the moving;
    /// what this adds is discarding the row it would have resolved to, in one
    /// named place rather than at each call site.
    pub(crate) fn scroll(&mut self, key: GameKey, len: usize) {
        let _ = self.selected_index(key, len);
    }

    /// Which row a freshly opened screen highlights. Every menu starts at its
    /// first, and the history starts at its last: its lines run oldest-first
    /// to match the map's pane, so the newest is at the bottom — and the line
    /// that just scrolled off that pane is the reason the screen was opened.
    fn opening_row(&self) -> usize {
        match self.mode {
            Mode::History => self
                .game()
                .map(|g| g.message_history(MESSAGE_LOG_CAP).len().saturating_sub(1))
                .unwrap_or(0),
            // A confirm for something that cannot be taken back opens on its
            // "No" row, so Enter alone never destroys anything.
            Mode::TradeProgramConfirm
            | Mode::RespecPerksConfirm
            | Mode::RespecTalentsConfirm
            | Mode::ExtractConfirm => 1,
            Mode::ExcavateBrush => self.excavate_brush_row(),
            Mode::FarmRecipe => self.farm_recipe_row(),
            _ => 0,
        }
    }

    pub fn handle_key(&mut self, key: GameKey) {
        self.settle_hub();
        // A key pressed while narration is still scrolling in dumps the rest
        // and is not acted on. Without this the pacing would be a tax on
        // anyone who reads faster than it scrolls.
        if self.is_revealing() {
            self.skip_reveal();
            return;
        }
        // Whatever this key raises gets its full time on screen rather than
        // inheriting the remainder of the previous message's — but a message
        // it leaves *standing* keeps the window it was already ageing
        // through. Restarting the window unconditionally meant that in a
        // battle, where nothing clears a refusal on success and several keys
        // go into planning a round, a refusal never aged out at all.
        // A modifier reaches exactly one screen. The frontend always sends
        // the modified form, so folding it away here is what keeps
        // Shift+Left walking the player west everywhere else — the four
        // variants are inert outside the picker rather than dead keys. A
        // second screen wanting a modifier widens this one condition; doing
        // it in the renderer instead would put "what a modifier means" on
        // the far side of the seam from the mode that decides it. The
        // The transfer picker and the caravan basket are those screens — see
        // `app/basket.rs` and `app/caravan.rs`. The creation wizard's Points
        // step is the fourth and `Mode::AllocateStats` the fifth: they borrow the
        // caravan basket's key idiom whole, so they need the same four keys
        // to reach them unfolded.
        // **Miss one here and its four modified arrows are folded to bare
        // `Left`/`Right` before its handler ever sees them**, so Shift and
        // Ctrl silently become plain steps and nothing fails anywhere.
        let key = match key {
            _ if matches!(
                self.mode,
                Mode::Transfer
                    | Mode::Caravan
                    | Mode::SettlementMarket
                    | Mode::RouteCargo
                    | Mode::CraftQuantity
                    | Mode::CreateCharacter
                    | Mode::AllocateStats
            ) =>
            {
                key
            }
            GameKey::ShiftLeft | GameKey::CtrlLeft => GameKey::Left,
            GameKey::ShiftRight | GameKey::CtrlRight => GameKey::Right,
            _ => key,
        };
        let carried = self.status_line.clone();
        let mode_before = self.mode;
        let row_before = self.menu_selected;
        let hub_took_it = self.handle_hub_nav(key);
        // Only the hub rule tells the two Tabs apart.
        let key = if key == GameKey::ShiftTab {
            GameKey::Tab
        } else {
            key
        };
        match self.mode {
            _ if hub_took_it => {}
            Mode::MainMenu => self.handle_main_menu_key(key),
            Mode::Achievements => self.handle_achievements_key(key),
            Mode::GameplayOptions | Mode::AudioOptions | Mode::GraphicsOptions => {
                self.handle_options_key(key)
            }
            // Only the hub's own keys; `GameMenu::key` opens the picker.
            Mode::SpriteOptions | Mode::ManualOptions => {}
            // Only the hub's own keys; `InventoryHub::key` opens the sheet.
            Mode::ManifestIntro => {}
            Mode::LoadGame => self.handle_load_game_key(key),
            Mode::SaveAction => self.handle_save_action_key(key),
            Mode::CreateCharacter => self.handle_creation_key(key),
            Mode::Playing => self.handle_playing_key(key),
            Mode::Transfer => self.handle_basket_key(key),
            Mode::DepotFilter => self.handle_depot_filter_key(key),
            Mode::RigTool => self.handle_rig_tool_key(key),
            Mode::MachineRecipe => self.handle_machine_recipe_key(key),
            Mode::MachineRecipeConfirm => self.handle_machine_recipe_confirm_key(key),
            Mode::SpliceRig => self.handle_splice_rig_key(key),
            Mode::Battle => self.handle_battle_key(key),
            Mode::BattleTarget => self.handle_battle_target_key(key),
            Mode::BattleItem => self.handle_battle_item_key(key),
            Mode::BattleSpecial => self.handle_battle_special_key(key),
            Mode::BattleAlly => self.handle_battle_ally_key(key),
            Mode::BattleEmulate => self.handle_battle_emulate_key(key),
            Mode::Build => self.handle_build_key(key),
            Mode::DevConsole => self.handle_dev_console_key(key),
            Mode::DevItemPicker => self.handle_dev_item_picker_key(key),
            Mode::DevZonePicker => self.handle_dev_zone_picker_key(key),
            Mode::BuildDirection => self.handle_build_direction_key(key),
            Mode::BuildProgram => self.handle_build_program_key(key),
            Mode::PinSubject => self.handle_pin_subject_key(key),
            Mode::PinPrisoner => self.handle_pin_prisoner_key(key),
            Mode::Siphon => self.handle_siphon_key(key),
            Mode::RoutineBuild => self.handle_routine_build_key(key),
            Mode::RoutineBuildPick => self.handle_routine_build_pick_key(key),
            Mode::RoutineBuildName => self.handle_routine_build_name_key(key),
            Mode::BuiltRoutines => self.handle_built_routines_key(key),
            Mode::WeaponBuild => self.handle_weapon_build_key(key),
            Mode::WeaponBuildPick => self.handle_design_pick_key(key),
            Mode::WeaponBuildName => self.handle_design_name_key(key),
            Mode::WeaponSalvage => self.handle_weapon_salvage_key(key),
            Mode::Craft => self.handle_craft_key(key),
            Mode::CraftQuantity => self.handle_craft_quantity_key(key),
            Mode::Compiling => self.handle_compiling_key(key),
            Mode::WorkOrders => self.handle_work_orders_key(key),
            Mode::WorkOrderPick => self.handle_work_order_pick_key(key),
            Mode::WorkOrderQuantity => self.handle_work_order_quantity_key(key),
            Mode::BaseStaff => self.handle_base_staff_key(key),
            Mode::RemoveConfirm => self.handle_remove_confirm_key(key),
            Mode::RemoveDirection => self.handle_remove_direction_key(key),
            Mode::TrapDirection => self.handle_trap_direction_key(key),
            Mode::TradeProgramConfirm => self.handle_trade_program_confirm_key(key),
            Mode::InspectDirection => self.handle_inspect_direction_key(key),
            Mode::StructureManifest => self.handle_structure_manifest_key(key),
            Mode::CellDescribe => self.handle_cell_describe_key(key),
            Mode::Settlement => self.handle_settlement_key(key),
            Mode::SettlementMarket => self.handle_settlement_market_key(key),
            Mode::SettlementBoard => self.handle_settlement_board_key(key),
            Mode::OutpostVisit => self.handle_outpost_visit_key(key),
            Mode::OutpostPost => self.handle_outpost_post_key(key),
            Mode::OutpostName => self.handle_outpost_name_key(key),
            Mode::Notification => self.handle_notification_key(key),
            Mode::LevelUp => self.handle_level_up_key(key),
            Mode::AllocateStats => self.handle_allocate_stats_key(key),
            Mode::Manifest => self.handle_manifest_key(key),
            Mode::Inventory => self.handle_inventory_key(key),
            Mode::PhaseKeys => self.handle_phase_keys_key(key),
            Mode::EquipSwap => self.handle_equip_swap_key(key),
            Mode::InventoryItemAction => self.handle_inventory_item_action_key(key),
            Mode::ItemDescribe => self.handle_item_describe_key(key),
            Mode::EraseQuantity => self.handle_erase_quantity_key(key),
            Mode::DownedPrograms => self.handle_downed_programs_key(key),
            Mode::Tools => self.handle_tools_key(key),
            Mode::Companion => self.handle_companion_key(key),
            Mode::PartyMember => self.handle_party_member_key(key),
            Mode::CompanionEquip => self.handle_companion_equip_key(key),
            Mode::CompanionMemories => self.handle_companion_memories_key(key),
            Mode::Dossier => self.handle_dossier_key(key),
            Mode::Fuse => self.handle_fuse_key(key),
            Mode::FuseSecond => self.handle_fuse_second_key(key),
            Mode::FuseName => self.handle_fuse_name_key(key),
            Mode::Breed => self.handle_breed_key(key),
            Mode::BreedSecond => self.handle_breed_second_key(key),
            Mode::BreedConfirm => self.handle_breed_confirm_key(key),
            Mode::RenamePet => self.handle_rename_pet_key(key),
            Mode::RoutineTarget => self.handle_routine_target_key(key),
            Mode::Routines => self.handle_routines_key(key),
            Mode::RoutineInstall => self.handle_routine_install_key(key),
            Mode::FieldRoutine => self.handle_field_routine_key(key),
            Mode::FieldRoutineAlly => self.handle_field_routine_ally_key(key),
            Mode::FieldRoutineCell => self.handle_field_routine_cell_key(key),
            Mode::TacticalBattle => self.handle_tactical_key(key),
            Mode::TacticalRoutine => self.handle_tactical_routine_key(key),
            Mode::TacticalItem => self.handle_tactical_item_key(key),
            Mode::TacticalEmulate => self.handle_tactical_emulate_key(key),
            Mode::TacticalAim => self.handle_tactical_aim_key(key),
            Mode::Excavate => self.handle_excavate_key(key),
            Mode::ExcavateBrush => self.handle_excavate_brush_key(key),
            Mode::FarmRecipe => self.handle_farm_recipe_key(key),
            Mode::Stockpile => self.handle_stockpile_key(key),
            Mode::WallBox => self.handle_wall_box_key(key),
            Mode::PutDown => self.handle_put_down_key(key),
            Mode::Refactor => self.handle_refactor_key(key),
            Mode::RefactorItem => self.handle_refactor_item_key(key),
            Mode::Develop => self.handle_develop_key(key),
            Mode::DevelopProgram => self.handle_develop_program_key(key),
            Mode::Extract => self.handle_extract_key(key),
            Mode::ExtractPick => self.handle_extract_pick_key(key),
            Mode::ExtractConfirm => self.handle_extract_confirm_key(key),
            Mode::Trade => self.handle_trade_key(key),
            Mode::TradeAction => self.handle_trade_action_key(key),
            Mode::TradeQuantity => self.handle_trade_quantity_key(key),
            Mode::StackMarket => self.handle_stack_market_key(key),
            Mode::Caravan => self.handle_caravan_key(key),
            Mode::Dispatch => self.handle_dispatch_key(key),
            Mode::SortieSquad => self.handle_sortie_squad_key(key),
            Mode::RouteCargo => self.handle_route_cargo_key(key),
            Mode::Perks => self.handle_perks_key(key),
            Mode::PerkBought => self.handle_perk_bought_key(key),
            Mode::RespecPerksConfirm => self.handle_respec_perks_confirm_key(key),
            Mode::RespecTalentsConfirm => self.handle_respec_talents_confirm_key(key),
            Mode::Research => self.handle_research_key(key, ResearchTree::Base),
            Mode::RoutineResearch => self.handle_research_key(key, ResearchTree::Routines),
            Mode::AffixResearch => self.handle_research_key(key, ResearchTree::Affixes),
            Mode::WeaponResearch => self.handle_research_key(key, ResearchTree::Weapons),
            Mode::ModCopy => self.handle_mod_copy_key(key),
            Mode::RefitCopy => self.handle_refit_copy_key(key),
            Mode::ModPickAffix => self.handle_mod_pick_affix_key(key),
            Mode::Contracts | Mode::ContractsHeld => self.handle_contracts_key(key),
            Mode::Alerts => self.handle_alerts_key(key),
            Mode::History => self.handle_history_key(key),
            Mode::Compass => self.handle_compass_key(key),
            Mode::WorldMap => self.handle_world_map_key(key),
            Mode::Structures => self.handle_structures_key(key),
            Mode::StructureAssign => self.handle_structure_assign_key(key),
            Mode::SiteStatus
            | Mode::SiteGoods
            | Mode::SiteRoutes
            | Mode::SiteJobs
            | Mode::SiteLog
            | Mode::OutpostStatus
            | Mode::OutpostCrew
            | Mode::OutpostStock
            | Mode::CaravanSchedule
            | Mode::RoutesInFlight => self.handle_sites_key(key),
            Mode::BaseOutput => {}
            Mode::BaseOverview => self.handle_base_overview_key(key),
            Mode::PartyPrograms | Mode::PartyRoutines => self.handle_command_page_key(key),
            Mode::StaffWellbeing | Mode::StaffCoverage | Mode::StaffDiscontent => {
                self.handle_staff_key(key)
            }
            Mode::BaseMachines
            | Mode::BasePower
            | Mode::BaseStock
            | Mode::BuildOrders
            | Mode::DigOrders
            | Mode::FloorOrders
            | Mode::Recipes => self.handle_base_list_key(key),
            Mode::Help => self.handle_help_key(key),
            Mode::HelpPage => self.handle_help_page_key(key),
            Mode::FrameMap => self.handle_frame_map_key(),
            Mode::GameOver => self.handle_game_over_key(),
            Mode::QuitRunConfirm => self.handle_quit_run_confirm_key(key),
            Mode::QuitAppConfirm => self.handle_quit_app_confirm_key(key),
            Mode::BasinExitConfirm => self.handle_basin_exit_confirm_key(key),
            Mode::Ending => self.handle_ending_key(key),
            Mode::Escaped => self.handle_escaped_key(key),
            Mode::ArenaBuilder => self.handle_arena_builder_key(key),
            Mode::ArenaLoad => self.handle_arena_load_key(key),
            Mode::ArenaSave => self.handle_arena_save_key(key),
            Mode::ArenaPick => self.handle_arena_pick_key(key),
            Mode::ArenaResult => self.handle_arena_result_key(key),
            Mode::BattleResult => self.handle_battle_result_key(key),
            Mode::TacticalResult => self.handle_tactical_result_key(),
            Mode::SpritePicker => self.handle_sprite_picker_key(key),
            Mode::SpriteEditor => self.handle_sprite_editor_key(key),
        }
        // Every menu's arrow-key highlight (see `selected_index`) starts
        // fresh at the top of its list, rather than carrying over whatever
        // row happened to be highlighted on a previous, unrelated menu.
        if self.mode != mode_before && !keeps_highlight(mode_before, self.mode) {
            // Esc from a command's screen puts the highlight back on the row
            // that opened it; any other way onto the page starts at the top.
            // Clamped because rows hide dynamically: the one that opened the
            // screen may be gone by the time Esc comes back.
            let parked = if crate::app::group_menu::is_command_page(self.mode) {
                let last = self
                    .command_rows(self.mode)
                    .map_or(0, |rows| rows.len().saturating_sub(1));
                self.run
                    .as_mut()
                    .and_then(|run| run.command_return_row.take())
                    .map(|row| row.min(last))
            } else {
                None
            };
            self.menu_selected = parked.unwrap_or_else(|| self.opening_row());
        }
        if self.mode != mode_before {
            self.retain_filters(mode_before, row_before);
        } else {
            self.clamp_filtered_highlight();
        }
        // Entering the board by any door is reading it — `N`, `b` onto the
        // last page, a page turn or the Overview — so the rail's `!` and the
        // status bar's badge never stay lit over the page they point at.
        if self.mode != mode_before
            && self.mode == Mode::Alerts
            && let Some(game) = self.game_mut()
        {
            game.mark_alerts_read();
        }
        // A pick belongs to the drill-down it was made in; kept past a page
        // turn it would reopen as the extraction popup over a store that may
        // have changed meanwhile.
        if self.mode != mode_before && self.mode != Mode::DownedPrograms {
            if let Some(run) = &mut self.run {
                run.pending_downed_program_index = None;
            }
        }
        // The Perks page is reached by a rail turn, `p`, and the return from
        // every sub-screen, none of which can be left to remember the
        // refresh: the one writer of `perk_previews` is here.
        if self.mode != mode_before && self.mode == Mode::Perks {
            self.refresh_perk_previews();
        }
        if self.mode != Mode::QuitRunConfirm {
            self.quit_unsaved_pending = false;
        }
        // The hub takes the Trader tab's Esc before its handler can, so the
        // basket is dropped here; a gear look returns to it and keeps it.
        let inspecting_from_caravan = self.mode == Mode::ItemDescribe
            && self
                .run
                .as_ref()
                .and_then(|run| run.pending_inspect.as_ref())
                .is_some_and(|i| i.from == Mode::Caravan);
        if self.mode != Mode::Caravan && !inspecting_from_caravan {
            if let Some(run) = &mut self.run {
                run.caravan_amounts.clear();
            }
        }
        // A hub that remembers is reopened where the player last was.
        self.settle_hub();
        if let Some((hub, ..)) = self.hub_at()
            && hub.kind().remembers()
            && let Some(place) = &self.hub_place
            && let Some(run) = &mut self.run
        {
            run.hub_last[hub.slot()] = Some((place.key, self.mode));
        }
        // The column half of `Mode::BaseStaff`'s cursor, `menu_selected`'s
        // own reset rule — no other screen reads it, so there is no
        // `keeps_highlight` pair to preserve it across.
        if self.mode != mode_before && self.mode == Mode::BaseStaff {
            if let Some(run) = &mut self.run {
                run.work_column = 0;
            }
        }
        // The Deploy tab opens on its list of categories, whichever way it
        // was reached; only its own keys open one.
        if self.mode != mode_before && self.mode == Mode::Build {
            if let Some(run) = &mut self.run {
                run.build_category = None;
            }
        }
        // A group menu's origin only outlives the screen it opened. Landing
        // on the map means the errand is over — completing an action drops
        // straight here — and an origin left standing would send some later,
        // unrelated screen's Esc back to a menu the player long since left.
        if self.mode == Mode::Playing {
            self.menu_origin = None;
            if let Some(run) = &mut self.run {
                run.command_return_row = None;
                run.site_return = None;
            }
        }
        self.after_tick();
        // Last, because `after_tick` is itself allowed to raise a message.
        if self.status_line != carried {
            self.status_age = 0.0;
        }
    }

    /// Releases battle narration into the log pane at
    /// `REVEAL_LINES_PER_SECOND`, so a resolved round reads as it arrives
    /// rather than landing as a block. A frontend calls this once a frame
    /// with that frame's delta.
    ///
    /// **Also where a per-swing sound cue fires**, one line at a time as the
    /// reveal releases it, rather than once for the whole round the instant
    /// it resolves. `revealed` is a count of *raw* lines into
    /// `Game::battle_log` — the same figure `battle_rows` truncates by and
    /// `condense` folds only *after* — so indexing `lines` with it, rather
    /// than reading a folded display row, is what keeps a wipe that condenses
    /// three kills into one row from silently dropping two cues: each raw
    /// line still gets counted here even though the pane draws it as part of
    /// someone else's row.
    ///
    /// Takes the delta rather than reading a clock: the suite forbids
    /// wall-clock dependence, and an injected `dt` is what makes the pacing
    /// testable without a sleep.
    pub fn advance_reveal(&mut self, dt: f32) {
        let Some(Run {
            game,
            reveal,
            pending_impacts,
            ..
        }) = &mut self.run
        else {
            return;
        };
        let generation = game.battle_log_generation();
        let lines = game.battle_log();
        let total = lines.len();
        if reveal.generation != generation {
            *reveal = BattleReveal {
                generation,
                ..BattleReveal::default()
            };
        }
        if reveal.revealed >= total {
            return;
        }
        reveal.accumulated += dt * REVEAL_LINES_PER_SECOND;
        while reveal.accumulated >= 1.0 && reveal.revealed < total {
            reveal.accumulated -= 1.0;
            // The group model's screens alone: a battle map hears its blows
            // off `take_sounds`, and this would sound each one again, late.
            if self.mode.is_battle() {
                let line = &lines[reveal.revealed];
                if let Some(outcome) = line.outcome {
                    self.pending_sounds.push(swing_sound(outcome));
                }
                pending_impacts.extend(line.impact);
            }
            reveal.revealed += 1;
        }
        // Credit left over once the last line is out would otherwise be
        // banked and spent the instant more lines land, dumping them whole.
        // A new round resets the whole counter anyway; this covers the case
        // where the *same* range grows — the `tick` inside a battle action
        // can have a background system log into it after the reveal caught
        // up.
        if reveal.revealed >= total {
            reveal.accumulated = 0.0;
        }
    }

    /// Says why the player's last action was refused, on both surfaces at
    /// once: `status_line`, which the screen they typed into draws at the
    /// top of its popup, and the message log, which is where they find it
    /// again after the banner has aged out.
    ///
    /// **The one door**, so the sentence the popup shows and the sentence
    /// the history screen keeps cannot drift. It holds no rule about when a
    /// refusal is worth keeping — `Game::note_refusal` owns that, chiefly
    /// the mid-fight silence — so a caller here never has to know its mode.
    ///
    /// Deliberately not used for a *confirmation* ("Game saved.") or for an
    /// IO failure the run cannot answer for: those set `status_line`
    /// directly, since the log the player scrolls back through is a record
    /// of refusals and not of everything the banner has ever said.
    pub(crate) fn refuse(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        if let Some(game) = self.game_mut() {
            game.note_refusal(msg.clone());
        }
        self.status_line = Some(msg);
    }

    /// Reports an action's verdict: a refusal through `refuse`, an `Ok` by
    /// clearing the line so the last refusal stops standing over a screen
    /// that has since done what was asked.
    ///
    /// Takes the finished `Result` rather than a closure so the `&mut
    /// self.game` borrow every caller is holding ends before `refuse` needs
    /// the whole of `self`.
    pub(crate) fn report(&mut self, outcome: Result<(), String>) {
        match outcome {
            Ok(()) => self.status_line = None,
            Err(e) => self.refuse(e),
        }
    }

    /// Ages the status line out after `STATUS_LINE_SECONDS`, so a refusal
    /// stops covering the action bar it was drawn over. A frontend calls
    /// this once a frame alongside `advance_reveal`, and for the same
    /// reason it takes the frame's delta rather than reading a clock.
    pub fn advance_status(&mut self, dt: f32) {
        if self.status_line.is_none() {
            return;
        }
        self.status_age += dt;
        if self.status_age >= STATUS_LINE_SECONDS {
            self.status_line = None;
            self.status_age = 0.0;
        }
    }

    /// Spends `Mode::Compiling`'s bar at `world_speed`'s rate against
    /// wall-clock `dt` — `advance_reveal`'s shape exactly, an accumulator
    /// rather than one call per frame, so a slow frame does not lose the
    /// tick it was owed and a fast one does not spend more than `dt` bought.
    ///
    /// **The idle clock's rate, at the speed the player picked, because a
    /// compile is not a cutscene.** The ticks this spends are ordinary world
    /// ticks — needs decay, base production, raid pressure and wild spawns
    /// all ride them — so any other rate makes the world sprint (it shipped
    /// at 60/sec and aged a base by minutes per batch) or crawl (a fixed
    /// `Normal` rate ignored a player who had fast-forwarded with `,`).
    /// `tuning::HAND_CRAFT_TICK_MULT` is the other half of the wall-clock
    /// wait: the tick price divided by this rate.
    ///
    /// **dt-scaled rather than one tick per rendered frame**: one tick a
    /// frame ties the cost the engine charges to the machine's frame rate,
    /// so the same batch would finish sooner on better hardware.
    ///
    /// **Every tick this spends is a real `Game::advance_hand_craft` call**,
    /// so what it charges the batch can never come apart from what the bar
    /// shows — the pace is presentation, chosen here, and the cost is the
    /// engine's, unchanged by how fast the bar is asked to fill. Loops
    /// rather than ticking once a frame because a large `dt` (an app
    /// resuming after being backgrounded, or a test driving straight to
    /// completion) must still land on the batch's true tick count instead
    /// of stalling one tick a frame behind it.
    ///
    /// **It ends in `after_tick`, because it spends ticks** — `handle_key`'s
    /// tail and `update_realtime` are the other two paths that do and both
    /// end there. Once per call rather than once per tick: `maybe_autosave`
    /// is keyed to the game clock and would otherwise write a save every
    /// `AUTOSAVE_INTERVAL_TICKS` of a batch that a single oversized `dt`
    /// drained in one go.
    pub fn advance_compile(&mut self, dt: f32) {
        if self.mode != Mode::Compiling {
            return;
        }
        let Some(run) = &mut self.run else { return };
        run.compile_ticks_carry += dt * self.world_speed.ticks_per_second();
        let mut spent_a_tick = false;
        while let Some(run) = &mut self.run
            && run.compile_ticks_carry >= 1.0
        {
            let Some(progress) = run.game.advance_hand_craft() else {
                // Nothing in flight — an abort or an interruption elsewhere
                // (a battle, a game over) already closed the loop and this
                // mode should not still be open, but never spin here on a
                // resource that is gone.
                run.compile_progress = None;
                self.mode = self.compile_exit_mode();
                break;
            };
            run.compile_ticks_carry -= 1.0;
            spent_a_tick = true;
            let finished = progress.finished;
            run.compile_progress = Some(progress);
            if finished {
                run.compile_progress = None;
                run.compile_ticks_carry = 0.0;
                self.finish_compile();
                break;
            }
        }
        if spent_a_tick {
            self.after_tick();
        }
    }

    /// Where a batch's `finished` transition lands — back on the map for an
    /// ordinary end, `Mode::Battle` for one a tick opened mid-batch, or
    /// `Mode::GameOver` for one a tick ended.
    ///
    /// **`after_world_action` itself, not a copy of it.** A hand-compile's
    /// ticks are ordinary game ticks and can open a fight or end the run
    /// exactly as a move's can, so the bookkeeping is the same bookkeeping —
    /// and the copy this used to be had already lost a line of it, the
    /// `SoundEvent::Defeat` a run that ends anywhere else gets. The map mode
    /// is set first because `after_world_action` only ever *overrides* the
    /// mode; `close_hand_craft` has already refunded the unit in flight by
    /// the time either runs.
    fn finish_compile(&mut self) {
        self.mode = self.compile_exit_mode();
        self.after_world_action(true, false, 0);
    }

    /// How many lines are on screen right now.
    ///
    /// A count belonging to a superseded generation reads as zero rather
    /// than as itself: the round it counted has been replaced, and the new
    /// one has shown nothing yet. `advance_reveal` is what actually resets
    /// the counter, but it runs once a frame — so between a round resolving
    /// and the next frame, every reader has to agree the pane is empty, or
    /// the finished round flashes up whole before the new one starts
    /// scrolling.
    fn revealed_count(&self) -> usize {
        let Some(run) = &self.run else { return 0 };
        if run.reveal.generation != run.game.battle_log_generation() {
            return 0;
        }
        run.reveal.revealed
    }

    /// How many lines of the round's range have yet to scroll in — the one
    /// definition of "the narration is behind", read by `is_revealing` and by
    /// `hidden_log_lines`.
    ///
    /// **Zero off a battle screen, and that gate is the whole of it.**
    /// `MessageLog::round_start` is deliberately never closed — the results
    /// are still scrolling in after the fight, so the range has to outlive it
    /// — which means `Game::battle_log` goes on growing with ordinary map and
    /// base news for the rest of the run once a fight has opened it. The
    /// battle pane is the only screen that draws any of that as narration, so
    /// ungated this paced the *map's* log pane too and, through
    /// `handle_key`'s skip, swallowed a keypress for every line a running
    /// base logged. `Mode::is_battle` rather than "a battle is live" because
    /// `Mode::BattleResult` outlives `BattleState` and is exactly when the
    /// results are scrolling in.
    fn unrevealed(&self) -> usize {
        let Some(game) = self.game() else { return 0 };
        if !self.mode.is_battle() {
            return 0;
        }
        game.battle_log()
            .len()
            .saturating_sub(self.revealed_count())
    }

    /// Whether narration is still scrolling in. While this holds, a frontend
    /// suppresses the action bar and `handle_key` skips rather than acting.
    pub fn is_revealing(&self) -> bool {
        self.unrevealed() > 0
    }

    /// The battle screen's roster, stepped to what the narration has
    /// actually shown — see `Game::battle_view_at`.
    ///
    /// **A renderer draws this one, never `Game::battle_view`.** The two
    /// disagree for the second or two a round takes to scroll in, and the
    /// live one is right for exactly one caller: `battle_target_key`, which
    /// maps a typed group letter onto `BattleState::groups` and would
    /// otherwise resolve a letter against a group that has already died.
    /// That stays safe because `handle_key` skips rather than acting while
    /// `is_revealing` holds, which is what
    /// `a_key_pressed_mid_reveal_skips_instead_of_acting` pins.
    ///
    /// On `Mode::BattleResult` it answers from the closing roster instead,
    /// because `end_battle` has removed `BattleState` and the live view is
    /// `None` — that fallback is what lets a finished fight keep its own
    /// screen while the results scroll into the pane, rather than handing
    /// the player off to a summary page. Gated on the mode rather than on
    /// "no live battle" so a stale roster can never surface on the map.
    pub fn battle_view(&self) -> Option<BattleView> {
        let game = self.game()?;
        if self.mode == Mode::BattleResult {
            return game.battle_result_view();
        }
        game.battle_view_at(self.revealed_count())
    }

    /// The battle pane's lines: this battle's narration, truncated to what
    /// has been revealed and stripped of base news — see `battle_rows`. The
    /// pane draws the tail of this once it overflows, which is what makes
    /// lines scroll up as new ones arrive.
    pub fn revealed_battle_log(&self) -> Vec<LogEntry> {
        let Some(game) = self.game() else {
            return Vec::new();
        };
        battle_rows(&game.battle_log(), self.revealed_count())
    }

    /// The battle pane's window on `revealed_battle_log`, `capacity` rows
    /// tall, walked back by however far the player has scrolled.
    ///
    /// Takes `&mut self` because it is also where the scroll is *clamped*:
    /// `capacity` is the frontend's, derived from the pixels the pane was
    /// given, so this is the only place that can tell an Up key that has run
    /// out of narration from one that has not. A frontend calls it once a
    /// frame, which is what keeps a held-down arrow from banking presses
    /// against a pane that stopped moving several of them ago.
    ///
    /// Without this the pane was pinned to the newest line and everything
    /// above it was unreachable — and unrecoverable, since a new round
    /// replaces the range (`Game::battle_log` is `since_round`) and
    /// `retain_outcomes_since_battle` deletes the blow-by-blow when the
    /// fight ends.
    pub fn battle_pane(&mut self, capacity: usize) -> BattlePane {
        let lines = self.revealed_battle_log();
        let Some(run) = &mut self.run else {
            return BattlePane {
                rows: Vec::new(),
                above: 0,
                below: 0,
            };
        };
        let slack = lines.len().saturating_sub(capacity);
        run.reveal.scroll = run.reveal.scroll.min(slack);
        let end = lines.len() - run.reveal.scroll;
        let start = end.saturating_sub(capacity);
        BattlePane {
            rows: lines[start..end].to_vec(),
            above: start,
            below: run.reveal.scroll,
        }
    }

    /// Walks the battle pane's window one line back or forward. Bounded here
    /// only by the narration itself; `battle_pane` applies the real ceiling
    /// once it knows how tall the pane is.
    pub(crate) fn scroll_battle_pane(&mut self, key: GameKey) -> bool {
        match key {
            GameKey::Up => {
                let lines = self.revealed_battle_log().len();
                if let Some(run) = &mut self.run {
                    run.reveal.scroll = (run.reveal.scroll + 1).min(lines.saturating_sub(1));
                }
                true
            }
            GameKey::Down => {
                if let Some(run) = &mut self.run {
                    run.reveal.scroll = run.reveal.scroll.saturating_sub(1);
                }
                true
            }
            _ => false,
        }
    }

    /// The map log pane's rows under the active filter, oldest first — see
    /// `pane_rows` for why the chop, the filter and the capacity cut happen in
    /// that order.
    ///
    /// Row selection lives here rather than in the renderer for the same
    /// reason the history screen's fold does: app-core owns what a read-only
    /// screen's rows *are*, and gui draws them.
    pub fn visible_log(&self, capacity: usize) -> Vec<LogEntry> {
        let Some(game) = self.game() else {
            return Vec::new();
        };
        let hidden = self.hidden_log_lines();
        pane_rows(
            &game.message_log(MESSAGE_LOG_CAP),
            hidden,
            self.log_filter,
            capacity,
        )
    }

    /// How many retained lines the pane's filter is holding back, for the
    /// header. Counted over the whole log rather than the pane's window: the
    /// point is to say that a channel you stopped watching has traffic in it.
    pub fn filtered_out_log_lines(&self) -> usize {
        let Some(game) = self.game() else { return 0 };
        filtered_out_count(&game.message_log(MESSAGE_LOG_CAP), self.log_filter)
    }

    /// How many lines the *base* screen must chop off the tail of
    /// `Game::message_log` — narration that has not scrolled in yet. Zero
    /// whenever the map is what's on screen, so the map's pane never holds a
    /// line back: see `unrevealed` for why that gate is where the pacing
    /// stops being a battle-pane concern.
    pub fn hidden_log_lines(&self) -> usize {
        self.unrevealed()
    }

    /// The skip: releases the rest of the narration and plays the loudest
    /// blow it dumped, so a round pressed straight through still sounds like
    /// something happened.
    ///
    /// **The cue rides the gesture, not the release.** `finish_reveal` is
    /// also how `finish_arena_fight` opens the result screen, which is a
    /// transition and not a player skipping past blows — a swing landing as
    /// that screen appears would be a sound with nothing on screen to
    /// explain it.
    pub(crate) fn skip_reveal(&mut self) {
        // Not `reveal.revealed`: that counts the previous round until
        // `advance_reveal` notices the new generation.
        let start = self.revealed_count();
        let cue = self
            .game()
            .and_then(|game| game.battle_log().get(start..).and_then(loudest_cue));
        if self.mode.is_battle()
            && let Some(run) = &mut self.run
            && let Some(skipped) = run.game.battle_log().get(start..)
        {
            run.pending_impacts
                .extend(skipped.iter().filter_map(|l| l.impact));
        }
        self.finish_reveal();
        if let Some(cue) = cue {
            self.pending_sounds.push(cue);
        }
    }

    /// Releases every remaining line at once, silently — see `skip_reveal`
    /// for the half of the skip that makes a sound.
    pub(crate) fn finish_reveal(&mut self) {
        let Some(run) = &mut self.run else { return };
        run.reveal = BattleReveal {
            revealed: run.game.battle_log().len(),
            accumulated: 0.0,
            generation: run.game.battle_log_generation(),
            // The skip means "show me the end", so it lands on the end.
            scroll: 0,
        };
    }

    /// Starts this battle's narration over from nothing.
    pub(crate) fn restart_reveal(&mut self) {
        let Some(run) = &mut self.run else { return };
        run.reveal = BattleReveal {
            generation: run.game.battle_log_generation(),
            ..BattleReveal::default()
        };
    }

    /// Spends idle ticks at `world_speed` against wall-clock `dt` — called
    /// every frame by a frontend's own loop (independent of `handle_key`,
    /// which only fires on input) so the world keeps moving while the player
    /// sits idle. `advance_compile`'s accumulator, capped at
    /// `MAX_IDLE_TICKS_PER_FRAME`.
    ///
    /// Only `Mode::Playing` and not `paused` runs the clock: every other mode
    /// — battle included, since entering one switches away from `Playing` —
    /// holds it, and the carry resets rather than banking, so coming back
    /// never fires a burst of catch-up ticks. The loop re-checks the mode
    /// after every tick for the same reason: a tick that opens a fight must
    /// not be followed by another under it.
    ///
    /// Ends in `after_tick` once per call, for `advance_compile`'s reason.
    pub fn update_realtime(&mut self, dt: f32) {
        let Some(run) = &mut self.run else { return };
        if self.mode != Mode::Playing {
            run.realtime_ticks_carry = 0.0;
            // A mode left `Playing` since the last call — a fight, a
            // settlement visit, any popup — so whatever the player was
            // walking toward ends with it, `travel-on-the-clock`'s own
            // rule. `App::spend_walk_tick` also clears it the instant a
            // step it spends causes that same crossing, so this is the
            // path for every *other* way `mode` leaves `Playing` — Esc out
            // of a screen the map opened, say — reaching the same result.
            //
            // **`drag_ticks_owed` is deliberately left alone here.** A walk
            // is intent aimed at the screen the player was just looking at,
            // and clearing it is correct; owed drag is an incurred cost, and
            // opening a screen must not forgive it for free.
            // dropping the run is what clears that debt.
            run.walk = None;
            return;
        }
        if self.paused {
            // **Pause is not one of the ways a walk ends.** "A travel set
            // while paused waits for the clock" — the design's own words —
            // so this resets the carry (a burst of ticks must not land the
            // instant the clock resumes) but leaves `self.walk` alone,
            // unlike the guard above.
            run.realtime_ticks_carry = 0.0;
            return;
        }
        run.realtime_ticks_carry = (run.realtime_ticks_carry
            + dt * self.world_speed.ticks_per_second())
        .min(MAX_IDLE_TICKS_PER_FRAME as f32);
        let mut spent_a_tick = false;
        while self
            .run
            .as_ref()
            .is_some_and(|run| run.realtime_ticks_carry >= 1.0)
            && self.mode == Mode::Playing
        {
            self.spend_walk_tick();
            if let Some(run) = &mut self.run {
                run.realtime_ticks_carry -= 1.0;
            }
            spent_a_tick = true;
            // `spend_walk_tick`'s own idle and drag-owed branches spend a
            // tick straight through `Game::idle_tick`, skipping
            // `after_world_action` entirely — so a `pursuit_tick`/
            // `patrol_aggro_tick` battle opened by one of *those* is only
            // caught here. Gated on `mode` still being `Playing`: a walked
            // step already ran this same switch inside `after_world_action`,
            // and calling it twice would queue a second `BattleStart` cue
            // for the one battle that started.
            if self.mode == Mode::Playing {
                self.enter_battle_if_started();
            }
            let Some(run) = &mut self.run else { break };
            if run.game.has_active_battle() || run.game.is_game_over().is_some() {
                run.realtime_ticks_carry = 0.0;
            }
        }
        if spent_a_tick {
            self.after_tick();
        }
    }
}
