//! `Run`: what a run owns dies with it, and what `App` owns outlives it
//! (ADR 0013).

use super::support::*;
use crate::app::travel::Walk;
use crate::*;
use feral_processes_engine::{ImpactKind, ImpactTarget};

/// A second save on disk, written from a fresh game, for a load to swap in.
fn second_save(tag: &str, seed: u32) -> PathBuf {
    let mut source = test_app(seed);
    let path = scratch_path(tag, seed);
    source.game_mut().unwrap().save(&path).unwrap();
    path
}

/// Every run field set to something a fresh run never starts at.
fn dirty_the_run(app: &mut App) {
    let run = app.run.as_mut().unwrap();
    run.history_written = true;
    run.last_autosave_tick = 99_999;
    run.watching = Some(Entity::PLACEHOLDER);
    run.walk = Some(Walk::Step(1, 0));
    run.drag_ticks_owed = 3;
    run.info_tab = InfoTab::Contracts;
    run.last_on_base_floor = !run.game.on_base_floor();
    run.realtime_ticks_carry = 0.75;
    run.reveal.revealed = 5;
    run.reveal.scroll = 2;
    run.pending_impacts.push(Impact {
        target: ImpactTarget::Party(0),
        kind: ImpactKind::Damage(4),
    });
    run.compile_progress = Some(HandCraftProgress {
        item: ItemId::from("core_fragment"),
        unit: 1,
        units: 2,
        ticks_done: 3,
        ticks_total: 9,
        finished: false,
    });
    run.compile_ticks_carry = 0.5;
    run.tactical_cursor = Some((2, 3));
    run.tactical_target = Some(TargetMark {
        actor: Entity::PLACEHOLDER,
        round: 1,
        target: Entity::PLACEHOLDER,
    });
    run.pending_tactical = Some(TacticalIntent::Swing);
    run.pending_tactical_emulate = Some(1);
    run.tactical_carry = 0.25;
    run.tactical_auto = true;
    dirty_the_screens(run);
    app.enter(ScreenState::RigTool(RigToolScreen {
        rig: Entity::PLACEHOLDER,
        view: feral_processes_engine::views::RigToolView {
            tile: (1, 1),
            name: "rig".into(),
            installed: None,
            candidates: Vec::new(),
            built_in: false,
        },
    }));
}

/// The per-screen state the player leaves half-filled, every field set to
/// something a fresh run never starts at.
fn dirty_the_screens(run: &mut Run) {
    run.pending_fuse_first = Some(Entity::PLACEHOLDER);
    run.pending_fuse_second = Some(Entity::PLACEHOLDER);
    run.fuse_name_input = "half a name".into();
    run.pending_rename = Some(Entity::PLACEHOLDER);
    run.rename_input = "half a name".into();
    run.pending_routine_holder = Some(Entity::PLACEHOLDER);
    run.pending_refactor_target = Some(Entity::PLACEHOLDER);
    run.pending_develop_target = Some(Entity::PLACEHOLDER);
    run.pending_extract_program = Some(Entity::PLACEHOLDER);
    run.pending_extract_index = Some(1);
    run.pending_field_routine = Some(1);
    run.field_cursor = Some((1, 1));
    run.pending_breed_bay = Some(Entity::PLACEHOLDER);
    run.pending_breed_first = Some(Entity::PLACEHOLDER);
    run.pending_breed_second = Some(Entity::PLACEHOLDER);
    run.pending_manifest = Some(Entity::PLACEHOLDER);
    run.manifest_tab = ManifestTab::Score;
    run.manifest_origin = ManifestOrigin::Menu;
    run.pending_structure_manifest = Some(Entity::PLACEHOLDER);
    run.pending_description = Some("a description".into());
    run.level_up_origin = LevelUpOrigin::Manifest;
    run.allocation_origin = AllocationOrigin::Perks;
    run.allocation_spent.insert("parity".into(), 2);
    run.perk_previews.push(None);
    run.ending_screens
        .push(feral_processes_engine::story::EndingScreen {
            title: "t".into(),
            body: Vec::new(),
        });
    run.ending_page = 1;
    run.build_category = Some(feral_processes_engine::structures::StructureCategory::Home);
    run.work_column = 2;
    run.world_map_center = (7, 8);
    run.world_map_list_focused = true;
    run.hub_last[Hub::Base.slot()] = Some((HubPageKey::Named("Breed"), Mode::Breed));
    run.site_return = Some((HubPageKey::Named("Breed"), Mode::Breed));
    run.command_return_row = Some(3);
    run.pending_trade_structure = Some(Entity::PLACEHOLDER);
    run.pending_trade_choice = Some(TradeChoice::Buy(ItemId::from("core_fragment")));
    run.trade_origin = TradeOrigin::Inventory;
    run.pending_trade_program = Some(ProgramSaleOption {
        entity: Entity::PLACEHOLDER,
        name: "Sparkgrub".to_string(),
        level: 4,
        power: 62,
        payout: 6,
        fusions: 0,
        rarity: Default::default(),
        activity: "in party".to_string(),
        detaches: Vec::new(),
    });
    run.trade_quantity_input = "12".into();
    run.pending_craft = Some(ItemId::from("core_fragment"));
    run.craft_quantity_input = "12".into();
    run.careful_craft = true;
    run.pending_order = Some(ItemId::from("core_fragment"));
    run.order_quantity_input = "12".into();
    run.standing_order = true;
    run.caravan_amounts.push(2);
    run.settlement_amounts.push(2);
    run.pending_dispatch_site = Some(SortieId("a site".into()));
    run.dispatch_squad.push(Entity::PLACEHOLDER);
    run.pending_dispatch_destination = Some(RouteDestinationId::Outpost((1, 1)));
    run.route_cargo_amounts.push(2);
    run.route_standing = true;
    run.depot_filter = Some(DepotFilterScreen {
        depot: Entity::PLACEHOLDER,
        view: feral_processes_engine::views::DepotFilterView {
            tile: (1, 1),
            room: 3,
            rows: Vec::new(),
        },
    });
    run.machine_recipe = Some(MachineRecipeScreen {
        machine: Entity::PLACEHOLDER,
        view: feral_processes_engine::views::MachineRecipeView {
            tile: (1, 1),
            name: "machine".into(),
            current: None,
            held: 0,
            rows: Vec::new(),
        },
        pending: Some(ItemId::from("core_fragment")),
    });
    run.splice_rig = Some(SpliceRigScreen {
        view: run.game.implant_view(),
        confirm: Some(ItemId::from("core_fragment")),
    });
    run.siphon = Some(Entity::PLACEHOLDER);
    run.routine_draft.name.set("half a name");
    run.routine_draft.row = 3;
    run.design_draft.name.set("half a name");
    run.design_draft.row = 3;
    run.basket_rows.push(TransferEntry::Item(TransferRow {
        item: ItemId::from("core_fragment"),
        on_shelves: 1,
        carried: 1,
        can_put: 1,
    }));
    run.basket_amounts.push(-1);
    run.basket_room = Some(7);
    run.transfer_source = TransferSource::Outpost((1, 1));
    run.basket_rack_room = 3;
    run.pending_settlement = Some(SettlementKey { rx: 5, ry: 5 });
    run.pending_outpost = Some((3, 4));
    run.outpost_name.set("half a name");
    let copy = GearCopy::plain(ItemId::from("core_fragment"));
    run.pending_inventory_item = Some(copy.clone());
    run.mod_copy = Some(copy.clone());
    run.refit_copy = Some(copy.clone());
    run.pending_inspect = Some(GearInspect {
        copy: copy.clone(),
        wearer: Some(Entity::PLACEHOLDER),
        from: Mode::Caravan,
    });
    run.pending_swap_slot = Some(EquipmentSlot::Weapon);
    run.pending_swap_target = Some(Entity::PLACEHOLDER);
    run.pending_equip_program = Some(Entity::PLACEHOLDER);
    run.pending_memory_program = Some(Entity::PLACEHOLDER);
    run.memories_origin = Mode::Manifest;
    run.memories_return_row = 4;
    run.pending_erase = Some(copy);
    run.erase_quantity_input = "12".into();
    run.pending_downed_program_index = Some(1);
    run.pending_battle_action = Some(ActionKind::Special);
    run.pending_party_attack = true;
    run.pending_special_ability = Some(1);
    run.excavate_cursor = Some((4, 5));
    run.excavate_anchor = Some((1, 2));
    run.excavate_brush = Some(FinishOrder::Strip);
    run.excavate_plot = true;
    run.pending_plot = Some(Entity::PLACEHOLDER);
    run.pending_structure = Some("wall".into());
    run.pending_trap = Some(ItemId::from("core_fragment"));
    run.pending_build = Some(PendingBuild::Upgrade {
        structure: Entity::PLACEHOLDER,
        to_tier: 2,
    });
    run.pending_post_structure = Some(Entity::PLACEHOLDER);
    run.pending_remove_structure = Some(Entity::PLACEHOLDER);
}

fn assert_screens_start_clean(run: &Run) {
    assert_eq!(run.pending_fuse_first, None);
    assert_eq!(run.pending_fuse_second, None);
    assert!(run.fuse_name_input.is_empty());
    assert_eq!(run.pending_rename, None);
    assert!(run.rename_input.is_empty());
    assert_eq!(run.pending_routine_holder, None);
    assert_eq!(run.pending_refactor_target, None);
    assert_eq!(run.pending_develop_target, None);
    assert_eq!(run.pending_extract_program, None);
    assert_eq!(run.pending_extract_index, None);
    assert_eq!(run.pending_field_routine, None);
    assert_eq!(run.field_cursor, None);
    assert_eq!(run.pending_breed_bay, None);
    assert_eq!(run.pending_breed_first, None);
    assert_eq!(run.pending_breed_second, None);
    assert_eq!(run.pending_manifest, None);
    assert_eq!(run.manifest_tab, ManifestTab::default());
    assert_eq!(run.manifest_origin, ManifestOrigin::default());
    assert_eq!(run.pending_structure_manifest, None);
    assert_eq!(run.pending_description, None);
    assert!(run.pending_notification.is_none());
    assert!(run.pending_level_up.is_none());
    assert!(run.last_level_up.is_none());
    assert_eq!(run.level_up_origin, LevelUpOrigin::default());
    assert!(run.stat_allocation.is_none());
    assert!(run.allocation_duel.is_none());
    assert_eq!(run.allocation_origin, AllocationOrigin::default());
    assert!(run.allocation_spent.is_empty());
    assert!(run.perk_previews.is_empty());
    assert!(run.pending_perk_report.is_none());
    assert!(run.ending_screens.is_empty());
    assert_eq!(run.ending_page, 0);
    assert_eq!(run.build_category, None);
    assert_eq!(run.work_column, 0);
    assert_eq!(run.world_map_center, (0, 0));
    assert!(!run.world_map_list_focused);
    assert!(run.hub_last.iter().all(Option::is_none));
    assert_eq!(run.site_return, None);
    assert_eq!(run.command_return_row, None);
    assert_eq!(run.pending_trade_structure, None);
    assert!(run.pending_trade_choice.is_none());
    assert_eq!(run.trade_origin, TradeOrigin::Trader);
    assert!(run.pending_trade_program.is_none());
    assert!(run.trade_quantity_input.is_empty());
    assert_eq!(run.pending_craft, None);
    assert!(run.craft_quantity_input.is_empty());
    assert!(!run.careful_craft);
    assert_eq!(run.pending_order, None);
    assert!(run.order_quantity_input.is_empty());
    assert!(!run.standing_order);
    assert!(run.caravan_amounts.is_empty());
    assert!(run.settlement_amounts.is_empty());
    assert_eq!(run.pending_dispatch_site, None);
    assert!(run.dispatch_squad.is_empty());
    assert_eq!(run.pending_dispatch_destination, None);
    assert!(run.route_cargo_amounts.is_empty());
    assert!(!run.route_standing);
    assert!(run.depot_filter.is_none());
    assert!(run.machine_recipe.is_none());
    assert!(run.splice_rig.is_none());
    assert_eq!(run.siphon, None);
    assert_eq!(run.routine_draft, RoutineDraft::default());
    assert_eq!(run.design_draft, DesignDraft::default());
    assert!(run.basket_rows.is_empty());
    assert!(run.basket_amounts.is_empty());
    assert_eq!(run.basket_room, None);
    assert_eq!(
        run.transfer_source,
        TransferSource::Base(TransferAt::PackOnly)
    );
    assert_eq!(run.basket_rack_room, 0);
    assert_eq!(run.pending_settlement, None);
    assert_eq!(run.pending_outpost, None);
    assert_eq!(run.outpost_name.as_str(), "");
    assert_eq!(run.pending_inventory_item, None);
    assert_eq!(run.mod_copy, None);
    assert_eq!(run.refit_copy, None);
    assert_eq!(run.pending_inspect, None);
    assert_eq!(run.pending_swap_slot, None);
    assert_eq!(run.pending_swap_target, None);
    assert_eq!(run.pending_equip_program, None);
    assert_eq!(run.pending_memory_program, None);
    assert_eq!(run.memories_origin, Mode::Companion);
    assert_eq!(run.memories_return_row, 0);
    assert_eq!(run.pending_erase, None);
    assert!(run.erase_quantity_input.is_empty());
    assert_eq!(run.pending_downed_program_index, None);
    assert_eq!(run.pending_battle_action, None);
    assert!(!run.pending_party_attack);
    assert_eq!(run.pending_special_ability, None);
    assert_eq!(run.excavate_cursor, None);
    assert_eq!(run.excavate_anchor, None);
    assert_eq!(run.excavate_brush, None);
    assert!(!run.excavate_plot);
    assert_eq!(run.pending_plot, None);
    assert_eq!(run.pending_structure, None);
    assert_eq!(run.pending_trap, None);
    assert!(run.pending_build.is_none());
    assert_eq!(run.pending_post_structure, None);
    assert_eq!(run.pending_remove_structure, None);
}

#[test]
fn loading_a_second_save_leaves_the_run_bookkeeping_at_its_start() {
    let path = second_save("run_load_second", 2711);
    let mut app = test_app(2711);
    dirty_the_run(&mut app);

    app.load_game(path.clone());
    let _ = std::fs::remove_file(&path);

    let run = app.run.as_ref().expect("the load took");
    assert!(!run.history_written);
    assert_eq!(run.last_autosave_tick, run.game.current_tick());
    assert_eq!(run.watching, None);
    assert_eq!(run.walk, None);
    assert_eq!(run.drag_ticks_owed, 0);
    assert_eq!(run.info_tab, InfoTab::for_floor(run.game.on_base_floor()));
    assert_eq!(run.last_on_base_floor, run.game.on_base_floor());
    assert_eq!(run.realtime_ticks_carry, 0.0);
    assert_eq!(run.reveal.revealed, 0);
    assert_eq!(run.reveal.scroll, 0);
    assert!(run.pending_impacts.is_empty());
    assert!(run.compile_progress.is_none());
    assert_eq!(run.compile_ticks_carry, 0.0);
    assert_eq!(run.tactical_cursor, None);
    assert_eq!(run.tactical_target, None);
    assert_eq!(run.pending_tactical, None);
    assert_eq!(run.pending_tactical_emulate, None);
    assert_eq!(run.tactical_carry, 0.0);
    assert!(!run.tactical_auto);
    assert_screens_start_clean(run);
    assert_eq!(app.mode(), Mode::Playing);
    assert!(
        app.rig_tool().is_none(),
        "the load dropped the open screen's data"
    );
}

/// The slot a run saves to is the file it was loaded from, and the next
/// load's file replaces it. A stale path here would write one save over
/// another.
#[test]
fn a_load_points_the_save_slot_at_the_file_it_read() {
    let first = second_save("run_slot_first", 2711);
    let second = second_save("run_slot_second", 2712);
    let mut app = test_app(2711);

    app.load_game(first.clone());
    assert_eq!(
        app.run.as_ref().unwrap().current_save_path.as_ref(),
        Some(&first)
    );
    app.load_game(second.clone());
    assert_eq!(
        app.run.as_ref().unwrap().current_save_path.as_ref(),
        Some(&second)
    );

    let _ = std::fs::remove_file(&first);
    let _ = std::fs::remove_file(&second);
}

#[test]
fn a_new_game_after_leaving_a_run_starts_at_the_same_values() {
    let mut app = test_app(2711);
    dirty_the_run(&mut app);

    app.leave_run();
    assert!(app.run.is_none(), "leaving drops the run whole");
    assert!(app.rig_tool().is_none(), "and the screen it had open");
    assert_eq!(app.mode(), Mode::MainMenu);
    std::fs::create_dir_all(&app.saves_dir).unwrap();
    app.start_new_game(DifficultyMode::Forgiving, &CharacterChoice::default());

    let run = app.run.as_ref().unwrap();
    assert_eq!(run.watching, None);
    assert_eq!(run.walk, None);
    assert_eq!(run.drag_ticks_owed, 0);
    assert_eq!(run.realtime_ticks_carry, 0.0);
    assert_eq!(run.reveal.revealed, 0);
    assert!(run.pending_impacts.is_empty());
    assert!(run.compile_progress.is_none());
    assert_eq!(run.tactical_cursor, None);
    assert!(!run.tactical_auto);
    assert_screens_start_clean(run);
    assert!(
        app.rig_tool().is_none(),
        "the new run opens no screen's data"
    );
    // Its own slot, claimed by the immediate save: not the old run's.
    let slot = run
        .current_save_path
        .clone()
        .expect("a new run owns a slot");
    assert!(slot.exists(), "the new run wrote its slot");
    let _ = std::fs::remove_file(slot);
}

/// A run with no slot has nowhere to save, so neither the key nor the
/// autosave nor the seal can reach a file that belonged to an earlier run.
#[test]
fn a_run_installed_without_a_slot_writes_no_save() {
    let mut app = test_app(2711);
    let slot = scratch_path("run_no_slot", 2711);
    app.run.as_mut().unwrap().current_save_path = Some(slot.clone());

    let replacement = {
        let mut other = test_app(2712);
        let path = scratch_path("run_no_slot_src", 2712);
        other.game_mut().unwrap().save(&path).unwrap();
        let g = Game::load(&path, &test_assets_dir()).unwrap();
        let _ = std::fs::remove_file(&path);
        g
    };
    app.install_game(replacement, None);

    assert!(app.run.as_ref().unwrap().current_save_path.is_none());
    assert!(!app.save_game(), "no slot, no save");
    app.run.as_mut().unwrap().last_autosave_tick = 0;
    app.maybe_autosave();
    app.seal_run();
    assert!(!slot.exists(), "the earlier run's slot was written to");
}

/// What the player set up on `App` is theirs and not the run's: a load must
/// leave it exactly where it was.
#[test]
fn preferences_that_stay_on_app_survive_a_load() {
    let path = second_save("run_prefs", 2711);
    let mut app = test_app(2711);
    app.zoom = 3;
    app.stack_zoom = STACK_MAP_MIN_ZOOM + 1;
    app.log_filter = LogFilter::Field;
    app.world_speed = WorldSpeed::Fastest;
    app.research_graph_view = false;
    app.paused = true;

    app.load_game(path.clone());
    let _ = std::fs::remove_file(&path);

    assert_eq!(app.zoom, 3);
    assert_eq!(app.stack_zoom, STACK_MAP_MIN_ZOOM + 1);
    assert_eq!(app.log_filter, LogFilter::Field);
    assert_eq!(app.world_speed, WorldSpeed::Fastest);
    assert!(!app.research_graph_view);
    assert!(app.paused);
}

/// The arena stages its fights as runs, and the session that staged them is
/// what ends them: nothing of the last fight is left behind the main menu.
#[test]
fn leaving_the_arena_drops_the_run_it_staged() {
    let mut app = test_app(2711);
    app.open_arena();
    assert!(app.run.is_some());

    app.handle_key(GameKey::Esc);

    assert_eq!(app.mode(), Mode::MainMenu);
    assert!(app.run.is_none());
}
