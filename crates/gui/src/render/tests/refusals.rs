use super::*;

pub(super) const CENSUS_REFUSAL: &str = "Requires Zone 3 first.";

/// The modes the census cannot draw, because they need a *world* a fixture
/// does not build rather than a pick `sample_state` can name: a held hub
/// member or site, a Workbench entry's frame, a fight in progress, an armed
/// compile. Each draws nothing here, so the census can say where a refusal
/// must *not* appear on them but not where it must. Their `draw_popup` calls
/// are threaded the same way every other one is.
const NEEDS_A_PLACE: [Mode; 16] = [
    // A member's page needs a held member, which a fresh run has not got.
    Mode::PartyMember,
    // The Sites tabs are shared by every site, so `settle_hub` cannot adopt
    // one without a held key; `sites::every_sites_tab_draws_a_refusal_once`
    // drives them held instead.
    Mode::SiteStatus,
    Mode::SiteGoods,
    Mode::SiteRoutes,
    Mode::SiteJobs,
    Mode::SiteLog,
    Mode::OutpostStatus,
    Mode::OutpostCrew,
    Mode::OutpostStock,
    // The Workbench pages are drawn only inside a BESIDE YOU entry's frame,
    // which the census app never opens.
    Mode::RoutineBuild,
    Mode::BuiltRoutines,
    Mode::WeaponBuild,
    Mode::WeaponSalvage,
    // These two draw over a battle the census never starts.
    Mode::BattleTarget,
    Mode::BattleSpecial,
    // Nothing is armed in the census fixture: `Mode::Compiling` is only
    // entered right after `begin_hand_craft` succeeds, and this app never
    // commits a compile.
    Mode::Compiling,
];

/// The modes that draw no refusal at all, even with a world in hand: the box
/// tools are drawn on the map with no popup and no banner and nothing in them
/// raises a refusal; a real manifest sheet and dossier fill the window and
/// report a refusal in the status banner, a popup only for a vanished
/// subject; the market is a hub page the census cannot open.
const DRAWS_NO_REFUSAL: [Mode; 6] = [
    Mode::Excavate,
    Mode::Stockpile,
    Mode::WallBox,
    Mode::StackMarket,
    Mode::Manifest,
    Mode::Dossier,
];

/// `b`'s site pages: they draw only when the rail holds a site,
/// which is the map's doing and not the census's.
pub(super) const SITE_PAGES: [Mode; 5] = [
    Mode::SiteStatus,
    Mode::SiteGoods,
    Mode::SiteRoutes,
    Mode::SiteJobs,
    Mode::SiteLog,
];

/// How many times `mode` paints `CENSUS_REFUSAL` with it set.
fn refusals_drawn(app: &mut feral_processes_app_core::App, fx: &mut Fx, mode: Mode) -> usize {
    app.open_for_test(mode);
    app.settle_hub();
    app.status_line = Some(CENSUS_REFUSAL.to_string());
    let (_, shapes) = crate::paint::with_painter(|p| draw(app, fx, p, false, false));
    crate::paint::painted_text(&shapes)
        .iter()
        .filter(|t| t.contains(CENSUS_REFUSAL))
        .count()
}

/// **The census this whole change rests on.** `draw_popup` takes its
/// refusal as an argument, so a *new* call site cannot forget it — it
/// will not compile without one — but nothing stops a caller passing
/// `None`, and nothing stops two stacked popups both passing `Some`.
/// This drives every `Mode` through `draw` and counts what was actually
/// painted, which is the only way to tell either apart from a screen
/// that simply looks right.
///
/// Both halves matter and both have caught a real defect: `Playing`
/// fell into the arm that hands the map `None` and showed the message
/// nowhere, and `ArenaSave` drew it on the prompt *and* on the builder
/// underneath it.
#[test]
fn every_screen_draws_a_refusal_exactly_once() {
    let mut app = census_app();
    // A fresh run owns no programs, so a screen that names two of them is
    // opened on a run that does.
    let mut owner = crate::render::test_support::playing_app_around(
        crate::render::test_support::game_with_a_free_and_a_wielded_program(CENSUS_SEED),
    );
    // The trade pages read a post's stock and the program it would buy.
    let mut trader = crate::render::test_support::playing_app_around(
        crate::render::test_support::game_beside_a_trading_post(CENSUS_SEED),
    );
    // The town and outpost pages read a place standing near the party.
    let mut town = crate::render::test_support::playing_app_around(
        crate::render::test_support::game_beside_a_town_and_an_outpost(CENSUS_SEED),
    );
    let mut fx = Fx::new();
    let sampled = |app: &mut feral_processes_app_core::App, mode: Mode| {
        app.game_mut()
            .and_then(|g| feral_processes_app_core::sample_state(mode, g))
            .is_some()
    };
    for &mode in Mode::ALL {
        let holds = feral_processes_app_core::screen(mode).holds_state;
        // The first app whose game can name what the screen holds: the fresh
        // run, then the one that owns programs, then the one beside a post.
        let target = if !holds || sampled(&mut app, mode) {
            &mut app
        } else if sampled(&mut owner, mode) {
            &mut owner
        } else if sampled(&mut trader, mode) {
            &mut trader
        } else {
            &mut town
        };
        let drawn = refusals_drawn(target, &mut fx, mode);
        if SITE_PAGES.contains(&mode) {
            // Which site pages have a site to draw depends on the map: a
            // seed with a town on the rail draws the refusal, one without
            // draws nothing. Twice is the defect; once with a site on the
            // rail is pinned by `sites::every_site_page_draws_a_refusal_once`.
            assert!(drawn <= 1, "{mode:?} painted the refusal {drawn} times");
        } else if NEEDS_A_PLACE.contains(&mode) || DRAWS_NO_REFUSAL.contains(&mode) {
            assert_eq!(drawn, 0, "{mode:?} draws nothing here, so it cannot say it");
        } else {
            assert_eq!(
                drawn, 1,
                "{mode:?} painted the refusal {drawn} times, not once"
            );
        }
    }
}

/// **Where** it lands, which is the whole point: under the title and
/// above the first row, not on a strip along an edge the player is not
/// looking at. `painted_text` comes back in paint order, so the row
/// order on screen is the order in that list.
#[test]
fn a_refusal_sits_between_the_title_and_the_first_row() {
    let mut app = census_app();
    let mut fx = Fx::new();
    app.set_mode_for_test(Mode::Research);
    // The list's popup: the graph draws no highlighted rows.
    app.research_graph_view = false;
    app.status_line = Some(CENSUS_REFUSAL.to_string());
    let (_, shapes) = crate::paint::with_painter(|p| draw(&mut app, &mut fx, p, false, false));
    let drawn = crate::paint::painted_text(&shapes);

    let at = |want: &str| drawn.iter().position(|t| t.contains(want));
    let title = at("Research").expect("the popup drew its title");
    let refusal = at(CENSUS_REFUSAL).expect("the popup drew the refusal");
    let first_row = drawn
        .iter()
        .position(|t| t.starts_with("> "))
        .expect("the popup drew a highlighted option");

    assert!(title < refusal, "the refusal was drawn above the title");
    assert!(
        refusal < first_row,
        "the refusal was drawn below the first option instead of over it"
    );
}

/// The tree view lives in the hub's content rect, and a refusal costs that
/// rect a line: with the rail resting on Research the sentence is drawn once,
/// above the tree's own header, never over it.
#[test]
fn a_refusal_over_the_tree_in_the_hub_is_drawn_once_above_the_tree() {
    let mut app = census_app();
    let mut fx = Fx::new();
    app.set_mode_for_test(Mode::Research);
    app.research_graph_view = true;
    app.hub_on_rail = true;
    app.status_line = Some(CENSUS_REFUSAL.to_string());
    let (_, shapes) = crate::paint::with_painter(|p| draw(&mut app, &mut fx, p, false, false));
    let drawn = crate::paint::painted_text(&shapes);
    let count = drawn.iter().filter(|t| t.contains(CENSUS_REFUSAL)).count();
    assert_eq!(count, 1, "the refusal is painted once");
    let at = |want: &str| drawn.iter().position(|t| t.contains(want));
    let refusal = at(CENSUS_REFUSAL).unwrap();
    let header = at("research project").expect("the tree drew its header");
    assert!(refusal < header, "the refusal sits above the tree");
}

/// **The empty program picker, painted.** A fresh run owns no programs,
/// so a build order that reached this screen would land on a box with no
/// rows — `App::selected_index` returns `None` for a zero-length list —
/// with Esc as the only exit and, before this, nothing on screen saying
/// why. The engine's own sentence for that case is unreachable from this
/// frontend: app-core passes `None` to `place_structure` only for Home,
/// and Home is exempt.
///
/// Painted rather than asserted on the rows, because that is the half a
/// row test cannot see: the sentence goes out through `draw_popup`'s
/// refusal argument, and this says it arrives on the surface. The title
/// is checked in the same breath — a `Mode` missing from the draw match
/// falls into `_ => {}` and ships a blank screen that compiles clean.
#[test]
fn an_empty_program_picker_says_why_it_is_empty() {
    let mut app = census_app();
    let mut fx = Fx::new();
    app.enter(feral_processes_app_core::ScreenState::BuildProgram(
        feral_processes_app_core::BuildProgramScreen {
            pending: feral_processes_app_core::PendingBuild::Deploy {
                structure: "extractor".to_string(),
                dx: 1,
                dy: 0,
            },
        },
    ));
    app.status_line = None;
    let (_, shapes) = crate::paint::with_painter(|p| draw(&mut app, &mut fx, p, false, false));
    let drawn = crate::paint::painted_text(&shapes);

    let says = |want: &str| drawn.iter().any(|t| t.contains(want));
    assert!(
        says("Commit a program"),
        "the picker drew no title: {drawn:?}"
    );
    assert!(
        says("Extractor"),
        "the prompt names the structure the order is for: {drawn:?}"
    );
    assert!(
        says("permanently"),
        "and says what committing a program costs: {drawn:?}"
    );
    assert!(
        says("No program on your roster is free to spend on this."),
        "an empty picker is silent about why it is empty: {drawn:?}"
    );
}

/// **The upgrade arm, painted.** `building::build_commit`'s
/// `PendingBuild::Upgrade` branch resolves its label off
/// `App::upgradeable_structures().find(|s| s.entity == structure)` — a
/// re-scan, not a stored name — and before this test nothing in this
/// crate drove it through the real `draw` path: every pure test in
/// `building.rs` builds a `BuildCommit` straight from a literal label,
/// which cannot catch that `.find` missing and falling back to the
/// generic `"structure"` noun (`building::UNNAMED_BUILD_TARGET`). A
/// prior review round named this gap alongside the empty-picker one
/// above.
///
/// `app_in_base_with_an_extractor` (`render/test_support.rs`) gives this a
/// real, scan-reachable Extractor to upgrade: `App::upgradeable_structures`
/// finds the same `Entity` this test then hands `PendingBuild::Upgrade`,
/// so the prompt painted here is the one a genuine upgrade order would
/// show, not a fabricated stand-in the `.find` could never have matched.
#[test]
fn an_upgrade_prompt_names_the_real_structure_it_would_spend_a_program_on() {
    let mut app = test_support::app_in_base_with_an_extractor(4002);
    let mut fx = Fx::new();
    let structure = app
        .upgradeable_structures()
        .into_iter()
        .find(|s| s.label.starts_with("Extractor"))
        .expect("the fixture placed an Extractor within scan range")
        .entity;
    app.enter(feral_processes_app_core::ScreenState::BuildProgram(
        feral_processes_app_core::BuildProgramScreen {
            pending: feral_processes_app_core::PendingBuild::Upgrade {
                structure,
                to_tier: 2,
            },
        },
    ));
    app.status_line = None;
    let (_, shapes) = crate::paint::with_painter(|p| draw(&mut app, &mut fx, p, false, false));
    let drawn = crate::paint::painted_text(&shapes);
    let says = |want: &str| drawn.iter().any(|t| t.contains(want));
    assert!(
        says("Upgrading the Extractor (Core Fragment) to Mk2"),
        "the real structure's own name, not the generic fallback: {drawn:?}"
    );
    assert!(
        !says("Upgrading the structure to Mk2"),
        "a `.find` that missed its target would fall back to the generic noun: {drawn:?}"
    );
}

/// Nothing is drawn where nothing was refused — the popup grows a line
/// only when there is one, so a screen's layout is unchanged the rest of
/// the time.
#[test]
fn a_screen_with_nothing_refused_draws_no_refusal() {
    let mut app = census_app();
    let mut fx = Fx::new();
    for mode in [Mode::Playing, Mode::Research, Mode::Inventory, Mode::Battle] {
        app.set_mode_for_test(mode);
        app.status_line = None;
        let (_, shapes) = crate::paint::with_painter(|p| draw(&mut app, &mut fx, p, false, false));
        assert!(
            !crate::paint::painted_text(&shapes)
                .iter()
                .any(|t| t.contains(CENSUS_REFUSAL)),
            "{mode:?} painted a refusal that was never raised"
        );
    }
}
