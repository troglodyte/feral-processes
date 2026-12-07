//! Fixtures for `render/`'s own tests that need a `Game` or `App` state no
//! public constructor reaches directly — a tamed program, or a structure
//! standing that costs nothing to place.
//!
//! `Game`'s ECS `World` is private to the engine crate, so — same as every
//! analogous fixture in app-core's own `tests/support/`
//! (`crates/app-core/src/tests/support/`, see `tame_program_at_zone` and
//! `app_owning_a_program_and_an_extractor_deep`) — the only door onto a tamed
//! `Creature` or a hand-placed structure from outside that crate is a save
//! round trip: write the game out, edit the `SaveData` by hand, load it back
//! in. app-core's own versions of these fixtures are `pub(crate)` to that
//! crate and so cannot be imported here, but every piece the trick is built
//! from — `Game::save`/`Game::load`, `save::{load_from_file, save_to_file,
//! CreatureSave, StructureSave}` — is `pub`, so the pattern ports without
//! needing anything app-core-only. This module is gui's first use of it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use feral_processes_app_core::App;
use feral_processes_engine::resources::Locale;
use feral_processes_engine::save::{self, CreatureSave};
use feral_processes_engine::{DifficultyMode, Game};

pub(super) fn test_assets_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

/// The longest name any shipped ability carries, so a width census measures
/// the catalogue rather than a literal that drifts from it.
pub(super) fn longest_ability_name() -> String {
    let (abilities, _) = feral_processes_engine::abilities::AbilityDb::load_dir(
        &test_assets_dir().join("abilities"),
    )
    .expect("the abilities load");
    abilities
        .all()
        .map(|a| a.name.clone())
        .max_by_key(|n| n.chars().count())
        .expect("a shipped ability")
}

pub(super) fn arenas_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../dev-arenas")
}

/// A scratch save path no other fixture call can be using — the `gui`-side
/// twin of app-core's own `scratch_path`, with a crate-specific prefix so
/// the two crates' test binaries — which can run at once — never share a
/// filename.
///
/// Counted rather than keyed only on `(fixture, seed)`: this crate's tests
/// run their cases as concurrent threads too, and app-core's doc comment on
/// its own version of this function records the race that shape already
/// caused there (`a_full_party_is_asked_slot_by_slot_and_only_then_resolves`
/// failed in the suite while passing alone). No reason to assume gui's test
/// binary is safe from the same trap just because it hasn't hit it yet.
pub(super) fn scratch_path(fixture: &str, seed: u32) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("feral_processes_gui_{fixture}_{seed}_{unique}.sav"))
}

/// Deletes the scratch file it guards when it drops, unwind included — the
/// same guard app-core's `stand_in_base_at` uses, and for the same reason:
/// `save`, `load_from_file`, `save_to_file` and `Game::load` all sit between
/// this guard's construction and the plain `remove_file` a straight-line
/// version would use at the end, and every one of them can panic. This repo
/// has a recorded history of `/tmp` inode exhaustion from exactly that shape
/// of leak, so cleanup has to survive a panic partway through the fixture,
/// not just the happy path.
pub(super) struct RemoveOnDrop<'a>(pub &'a Path);

impl Drop for RemoveOnDrop<'_> {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0);
    }
}

/// A freshly created `Game`, the way `App::new` + `Game::new` build one in
/// production — no character-creation wizard, since these fixtures are not
/// testing the wizard and `render::tests::census_app` already covers that
/// path. Mirrors app-core's own `test_app`.
fn new_game(seed: u32) -> Game {
    let assets_dir = test_assets_dir();
    Game::new(seed, DifficultyMode::Forgiving, &assets_dir)
        .expect("the shipped asset tree builds a fresh game")
}

/// A `Game` carrying two tamed programs at zone 1, named for what each is
/// standing in for: one free to spend, one wielded.
///
/// **Why one is wielded rather than simply absent.** The picker's own
/// wiring — `Game::programs_for_build`, handed straight to
/// `party::companion_page_rows` in `building::draw_build_program` — is not
/// the roster's full membership; a fixture carrying only a *qualifying*
/// program cannot tell `programs_for_build` apart from `Game::owned_pets`,
/// since both would draw it. `programs_for_build` drops a wielded program
/// (`crates/engine/src/game/party.rs`'s `!p.wielded` filter); `owned_pets`
/// does not. Carrying one program only one of the two derivations keeps is
/// what makes a test built on this fixture able to catch the picker reading
/// the wrong one.
pub(super) fn game_with_a_free_and_a_wielded_program(seed: u32) -> Game {
    game_with_programs(
        "build_program_candidates",
        seed,
        &[(false, "Free Sparkgrub"), (true, "Wielded Sparkgrub")],
    )
}

/// A `Game` carrying exactly **one** tamed program at zone 1, free by every
/// other rule — the state a run sits in from its first tamed program until
/// its second, and the one the roster floor is about.
///
/// `Game::programs_for_build` offers nothing at all here (see that
/// function), so a screen built on this fixture is a screen a player who has
/// just tamed their first program actually sees.
pub(super) fn game_with_a_single_program(seed: u32) -> Game {
    game_with_programs("last_program", seed, &[(false, "Lone Sparkgrub")])
}

/// A `Game` with one tamed program and a Black Market standing beside the
/// party, so the trade pages have a post to read: its stock, and a program it
/// would buy. The post is written into the save for `app_in_base_with_an_extractor`'s
/// reason, and the party stands on the field because a trader is a deployed
/// structure in base space.
pub(super) fn game_beside_a_trading_post(seed: u32) -> Game {
    let mut game = game_with_a_single_program(seed);
    let path = scratch_path("trading_post", seed);
    let _cleanup = RemoveOnDrop(&path);
    game.save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.locale = Locale::Surface;
    data.player.position = (0, 0);
    data.structures.push(save::StructureSave {
        recipe: None,
        kind: "market".to_string(),
        position: (1, 0),
        durability: None,
        tier: None,
        stock_input: Vec::new(),
        stock_output: Vec::new(),
        standing_work: false,
        standing_guard: false,
        denied_items: Vec::new(),
        power_fuel: feral_processes_engine::tuning::POWER_UPKEEP_TICKS,
        build_quality: 1.0,
        racked: Vec::new(),
        hopper: Vec::new(),
        hopper_progress: 0,
        standing_tool: None,
        pod_charged: None,
        battery_charge: 0,
        refit_charge: 0,
        incubating: Vec::new(),
        study_yield: None,
    });
    save::save_to_file(&path, &data).unwrap();
    Game::load(&path, &test_assets_dir()).unwrap()
}

/// A `Game` with a town, an outpost and a Relay standing near the party, so
/// the settlement, outpost and dispatch pages have a place to read. Both are written into
/// the save, `game_beside_a_trading_post`'s reason: the engine offers no
/// cheaper way to stand either up from outside its crate.
pub(super) fn game_beside_a_town_and_an_outpost(seed: u32) -> Game {
    let mut game = new_game(seed);
    let path = scratch_path("town_and_outpost", seed);
    let _cleanup = RemoveOnDrop(&path);
    game.save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.locale = Locale::Surface;
    data.player.position = (0, 0);
    let town = (2, 0);
    let outpost = (-1, 0);
    let near = |(x, y): (i32, i32), at: (i32, i32)| (x - at.0).abs().max((y - at.1).abs()) <= 2;
    data.creatures
        .retain(|c| !near(c.position, town) && !near(c.position, outpost));
    data.nests
        .retain(|n| !near(n.position, town) && !near(n.position, outpost));
    data.link_sites
        .retain(|&site| !near(site, town) && !near(site, outpost));
    data.settlements.0.insert(
        feral_processes_engine::settlements::SettlementKey { rx: 0, ry: 0 },
        feral_processes_engine::resources::KnownSettlement {
            tile: town,
            def: feral_processes_engine::settlements::SettlementDef {
                id: "test_settlement".to_string(),
                name: "Test Settlement".to_string(),
                blurb: "A settlement placed for a test.".to_string(),
                kind: feral_processes_engine::settlements::SettlementKind::Server,
                specialty: feral_processes_engine::settlements::Specialty::Materials,
                temperament: feral_processes_engine::settlements::Temperament::Open,
            },
            visited: false,
        },
    );
    data.outposts.push(save::OutpostSave {
        name: String::new(),
        tile: outpost,
        biome: feral_processes_engine::world::Biome::Deadlock,
        growth: 0,
        integrity: feral_processes_engine::tuning::OUTPOST_MAX_INTEGRITY,
        stock: Vec::new(),
        stale_ticks: 0,
        cycle_progress: 0,
    });
    data.structures.push(save::StructureSave {
        recipe: None,
        kind: "relay".to_string(),
        position: (0, 1),
        durability: None,
        tier: None,
        stock_input: Vec::new(),
        stock_output: Vec::new(),
        standing_work: false,
        standing_guard: false,
        denied_items: Vec::new(),
        power_fuel: feral_processes_engine::tuning::POWER_UPKEEP_TICKS,
        build_quality: 1.0,
        racked: Vec::new(),
        hopper: Vec::new(),
        hopper_progress: 0,
        standing_tool: None,
        pod_charged: None,
        battery_charge: 0,
        refit_charge: 0,
        incubating: Vec::new(),
        study_yield: None,
    });
    save::save_to_file(&path, &data).unwrap();
    Game::load(&path, &test_assets_dir()).unwrap()
}

/// A `Game` carrying one tamed program already in party slot 0, at `rarity`.
///
/// The only route to a rare-tier *party member*: `Game::adopt_program`
/// spawns a fresh companion on the player's own tile, and `Game::roll_rarity`
/// refuses to roll above `Ordinary` inside the opening ring — every fresh
/// run's own spawn point. Splicing the tier into the save, the way
/// `party.rs`'s `widest_subject` does for a non-party creature, is what gets
/// a rare tag in front of a renderer at all.
pub(super) fn game_with_a_rare_party_companion(
    seed: u32,
    rarity: feral_processes_engine::components::Rarity,
) -> Game {
    let mut game = new_game(seed);
    let path = scratch_path("rare_party_companion", seed);
    let _cleanup = RemoveOnDrop(&path);
    let species = game
        .species_defs()
        .into_iter()
        .find(|d| !d.is_hybrid())
        .unwrap()
        .id
        .clone();
    game.save(&path).unwrap();

    let mut data = save::load_from_file(&path).unwrap();
    let (px, py) = data.player.position;
    data.creatures.push(CreatureSave {
        sortie_index: None,
        boss: false,
        species,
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
        party_slot: Some(0),
        wielded: false,
        zone: 1,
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
        rarity,
        nemesis_grudges: 0,
        nemesis_muster_ticks: 0,
        nemesis_home: None,
        nemesis_band: None,
        equipment: Vec::new(),
        program_id: 0,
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
        base: tamed_base(),
        stat_points: 0,
        hold_points: false,
        generation: 0,
        breed_ready_at: 0,
    });
    save::save_to_file(&path, &data).unwrap();
    Game::load(&path, &test_assets_dir()).unwrap()
}

/// The save-round-trip body both fixtures above share: write the fresh game
/// out, push one `CreatureSave` per `(wielded, name)` pair, load it back.
///
/// One builder rather than two, because the interesting difference between
/// the fixtures is the *roster* and nothing else — a second hand-written
/// 45-field `CreatureSave` literal beside the first would drift from it on
/// the next save field, and a fixture short a field reads as the feature
/// being broken (`tests/support/field_fixtures.rs`'s `spawn_tamed` records the same rule).
fn game_with_programs(fixture: &str, seed: u32, programs: &[(bool, &str)]) -> Game {
    game_with_tweaked_programs(fixture, seed, programs, |_| {})
}

/// `game_with_programs`, each `CreatureSave` handed to `tweak` before it is
/// pushed — for a fixture that needs one field off its default and not a
/// second 45-field literal.
pub(super) fn game_with_tweaked_programs(
    fixture: &str,
    seed: u32,
    programs: &[(bool, &str)],
    tweak: impl Fn(&mut CreatureSave),
) -> Game {
    let mut game = new_game(seed);
    let path = scratch_path(fixture, seed);
    let _cleanup = RemoveOnDrop(&path);
    let species = game
        .species_defs()
        .into_iter()
        .find(|d| !d.is_hybrid())
        .unwrap()
        .id
        .clone();
    game.save(&path).unwrap();

    let mut data = save::load_from_file(&path).unwrap();
    let (px, py) = data.player.position;
    let program = |wielded: bool, name: &str| CreatureSave {
        sortie_index: None,
        boss: false,
        species: species.clone(),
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
        wielded,
        zone: 1,
        custom_name: Some(name.to_string()),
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
        rarity: Default::default(),
        nemesis_grudges: 0,
        nemesis_muster_ticks: 0,
        nemesis_home: None,
        nemesis_band: None,
        equipment: Vec::new(),
        program_id: 0,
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
        base: tamed_base(),
        stat_points: 0,
        hold_points: false,
        generation: 0,
        breed_ready_at: 0,
    };
    for &(wielded, name) in programs {
        let mut save = program(wielded, name);
        tweak(&mut save);
        data.creatures.push(save);
    }
    save::save_to_file(&path, &data).unwrap();
    Game::load(&path, &test_assets_dir()).unwrap()
}

/// An `App` with a founded base and an Extractor standing two cells east of
/// it, the party in base space beside it — a real, scan-reachable structure
/// for `App::upgradeable_structures` to find. Exists so a test can drive
/// `Mode::BuildProgram` off a genuine `PendingBuild::Upgrade`, and so
/// `building::build_commit`'s upgrade arm resolves a name off a real
/// `EntityView` rather than one its own `.find` could never have matched.
///
/// Home is founded through `Game::place_structure` — the same real call
/// `App::handle_build_direction_key` makes for it. The Extractor is written
/// straight into the save instead, the way app-core's
/// `app_owning_a_program_and_an_extractor_deep` places one:
/// `Game::place_structure` would spend a program this fixture has no need to
/// own, and the engine exposes no cheaper way to stand a structure up from
/// outside its own crate.
pub(super) fn app_in_base_with_an_extractor(seed: u32) -> App {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    let assets_dir = test_assets_dir();
    let tmp = std::env::temp_dir().join(format!(
        "feral_processes_gui_upgrade_fixture_{seed}_{unique}"
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let mut app = App::new(
        assets_dir.clone(),
        tmp.join("saves"),
        tmp.join("history.log"),
        tmp.join("profile.ron"),
        arenas_dir(),
        tmp.join("telemetry.jsonl"),
    );
    app.set_game_for_test(Some(new_game(seed)));
    {
        let game = app.game_mut().expect("just set");
        game.place_structure("home", 0, 0, None)
            .expect("a fresh run can afford its first Home");
        while game.take_notification().is_some() {}
    }

    let path = scratch_path("upgrade_extractor", seed);
    let _cleanup = RemoveOnDrop(&path);
    app.game_mut().expect("just set").save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.structures.push(save::StructureSave {
        recipe: Some("core_fragment".into()),
        kind: "extractor".to_string(),
        // Base space, two cells east of the Home the fixture just founded —
        // within `MENU_SCAN_RADIUS` of the party this edit also parks there.
        position: (2, 0),
        durability: None,
        tier: None,
        stock_input: Vec::new(),
        stock_output: Vec::new(),
        standing_work: false,
        standing_guard: false,
        denied_items: Vec::new(),
        power_fuel: feral_processes_engine::tuning::POWER_UPKEEP_TICKS,
        build_quality: 1.0,
        racked: Vec::new(),
        hopper: Vec::new(),
        hopper_progress: 0,
        standing_tool: None,
        pod_charged: None,
        battery_charge: 0,
        refit_charge: 0,
        incubating: Vec::new(),
        study_yield: None,
    });
    save::save_to_file(&path, &data).unwrap();
    app.set_game_for_test(Some(Game::load(&path, &assets_dir).unwrap()));
    app
}

/// The item `game_with_base_stock` shelves, and the name the map should
/// print for it.
pub(super) const STOCKED_ITEM: &str = "bytecode_block";
pub(super) const STOCKED_NAME: &str = "Bytecode Block";
/// How many downed programs `game_with_base_stock` leaves the player
/// holding. Two rather than one so a readout that prints a bare `1` where
/// the figure should be `2/10` cannot pass.
pub(super) const HELD_PROGRAMS: usize = 2;

/// Where `game_with_base_stock` leaves the party standing.
pub(super) enum StandingIn {
    /// A founded base, the party parked on its anchor.
    Base,
    /// The first frame of the Stack under the party's surface tile.
    Stack,
    /// Wherever a fresh run starts, on the zone surface.
    Surface,
}

/// A game whose base is holding something: a Depot with `STOCKED_ITEM` on
/// its output shelf and an idle Research Node, written into the save for
/// `app_in_base_with_an_extractor`'s reason — nothing public stands one up
/// and fills it.
///
/// `HELD_PROGRAMS` downed programs ride the same edit, because the corner
/// block they are read out in is the one the stock and the research line
/// share: a test asking where that block is drawn wants all three sections
/// populated, or two of its three negatives pass on an empty store.
///
/// The locale is part of the same edit so a test comparing two places reads
/// the *same* stock in each, which is what keeps "not drawn here" from
/// passing on a base that simply holds nothing.
pub(super) fn game_with_base_stock(seed: u32, standing: StandingIn) -> Game {
    let assets_dir = test_assets_dir();
    let mut game = new_game(seed);
    if matches!(standing, StandingIn::Base) {
        game.place_structure("home", 0, 0, None)
            .expect("a fresh run can afford its first Home");
        while game.take_notification().is_some() {}
    }
    let path = scratch_path("base_stock", seed);
    let _cleanup = RemoveOnDrop(&path);
    game.save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    match standing {
        StandingIn::Base => {}
        StandingIn::Stack => {
            let entrance = data.player.position;
            data.locale = Locale::Stack {
                depth: 1,
                frames: 2,
                x: 0,
                y: 0,
                facing: feral_processes_engine::stack::Dir::North,
                entrance,
            };
        }
        StandingIn::Surface => {}
    }
    data.player.downed_programs = (0..HELD_PROGRAMS)
        .map(|i| feral_processes_engine::items::DownedProgram {
            species: "scrapper".to_string(),
            level: 4 + i as u32,
            rarity: feral_processes_engine::components::Rarity::Ordinary,
            boss: false,
            condition: 70,
            carried: None,
        })
        .collect();
    data.structures.push(save::StructureSave {
        recipe: None,
        kind: "depot".to_string(),
        position: (3, 0),
        durability: None,
        tier: None,
        stock_input: Vec::new(),
        stock_output: vec![(STOCKED_ITEM.into(), 140)],
        standing_work: false,
        standing_guard: false,
        denied_items: Vec::new(),
        power_fuel: feral_processes_engine::tuning::POWER_UPKEEP_TICKS,
        build_quality: 1.0,
        racked: Vec::new(),
        hopper: Vec::new(),
        hopper_progress: 0,
        standing_tool: None,
        pod_charged: None,
        battery_charge: 0,
        refit_charge: 0,
        incubating: Vec::new(),
        study_yield: None,
    });
    // And a Research Node with no project, so the same corner has a research
    // line to hide in the two places it is not drawn.
    data.structures.push(save::StructureSave {
        recipe: None,
        kind: "research_node".to_string(),
        position: (5, 0),
        durability: None,
        tier: None,
        stock_input: Vec::new(),
        stock_output: Vec::new(),
        standing_work: false,
        standing_guard: false,
        denied_items: Vec::new(),
        power_fuel: feral_processes_engine::tuning::POWER_UPKEEP_TICKS,
        build_quality: 1.0,
        racked: Vec::new(),
        hopper: Vec::new(),
        hopper_progress: 0,
        standing_tool: None,
        pod_charged: None,
        battery_charge: 0,
        refit_charge: 0,
        incubating: Vec::new(),
        study_yield: None,
    });
    save::save_to_file(&path, &data).unwrap();
    Game::load(&path, &assets_dir).unwrap()
}

/// An `App` in `Mode::Playing` around `game`, with scratch paths no other
/// fixture shares.
pub(super) fn playing_app_around(game: Game) -> App {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let unique = NEXT.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("feral_processes_gui_around_{unique}"));
    let mut app = App::new(
        test_assets_dir(),
        tmp.join("saves"),
        tmp.join("history.log"),
        tmp.join("profile.ron"),
        arenas_dir(),
        tmp.join("telemetry.jsonl"),
    );
    app.set_game_for_test(Some(game));
    app.set_mode_for_test(feral_processes_app_core::Mode::Playing);
    app
}

/// The `base` every hand-written tamed record here needs: `Game::load`
/// refuses an owned program without one. Matches the 10 / 3 / 2 figures
/// the records carry.
pub(crate) fn tamed_base() -> Option<feral_processes_engine::progression::DerivedBase> {
    Some(feral_processes_engine::progression::DerivedBase {
        max_hp: 10,
        atk: 3,
        mitigation: 2,
        ..feral_processes_engine::progression::DerivedBase::player()
    })
}

/// Where `with_creature_within_sight` puts the creature, relative to the
/// player: inside any class's starting sight (4.67 tiles and up).
pub(super) const WITHIN_SIGHT: (i32, i32) = (2, 0);

/// `game` with the creature standing at `at` moved to `WITHIN_SIGHT` of the
/// player, round-tripped through a save. A test that draws or aims at a wild
/// creature needs it inside the fog's circle, and the fog has no bypass to
/// reach for; moving the creature is the honest fix. The creature is then
/// the one at the returned position.
pub(super) fn with_creature_within_sight(mut game: Game, at: (i32, i32)) -> (Game, (i32, i32)) {
    let path = scratch_path("creature_within_sight", 0);
    let _cleanup = RemoveOnDrop(&path);
    game.save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    let (px, py) = data.player.position;
    let moved = (px + WITHIN_SIGHT.0, py + WITHIN_SIGHT.1);
    let creature = data
        .creatures
        .iter_mut()
        .find(|c| c.position == at)
        .expect("a creature stands at the given tile");
    creature.position = moved;
    save::save_to_file(&path, &data).unwrap();
    (Game::load(&path, &test_assets_dir()).unwrap(), moved)
}

/// A founded base with a Workbench standing in it and `designs` saved at the
/// Forge — the state the weapon-crafting pages show real bills in. The
/// Workbench and the designs ride the save edit for
/// `app_in_base_with_an_extractor`'s reason: nothing public stands one up.
pub(super) fn game_with_a_workbench_and_designs(
    seed: u32,
    designs: Vec<feral_processes_engine::gear_craft::GearDesign>,
) -> Game {
    let assets_dir = test_assets_dir();
    let mut game = new_game(seed);
    game.place_structure("home", 0, 0, None)
        .expect("a fresh run can afford its first Home");
    while game.take_notification().is_some() {}
    let path = scratch_path("workbench_designs", seed);
    let _cleanup = RemoveOnDrop(&path);
    game.save(&path).unwrap();
    let mut data = save::load_from_file(&path).unwrap();
    data.gear_designs = designs;
    data.structures.push(save::StructureSave {
        recipe: None,
        kind: "workbench".to_string(),
        position: (1, 0),
        durability: None,
        tier: None,
        stock_input: Vec::new(),
        stock_output: Vec::new(),
        standing_work: false,
        standing_guard: false,
        denied_items: Vec::new(),
        power_fuel: feral_processes_engine::tuning::POWER_UPKEEP_TICKS,
        build_quality: 1.0,
        racked: Vec::new(),
        hopper: Vec::new(),
        hopper_progress: 0,
        standing_tool: None,
        pod_charged: None,
        battery_charge: 0,
        refit_charge: 0,
        incubating: Vec::new(),
        study_yield: None,
    });
    save::save_to_file(&path, &data).unwrap();
    Game::load(&path, &assets_dir).unwrap()
}
