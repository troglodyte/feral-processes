# Architecture decision records

This directory is where architecture and coding decisions are recorded.
A decision is written here before code builds on it.

One file per decision, numbered in the order written, never renumbered.
Records are never deleted: a rejected idea stays on file so it is not re-proposed from scratch.
Backlogs and question lists never get a number; open cleanups live in [backlog.md](backlog.md).

## Statuses

| Status | Meaning |
| --- | --- |
| Proposed | Written, awaiting the user's OK. No code may build on it. |
| Agreed | The user approved it, or left the call to Claude; not built yet. |
| Accepted | Landed. Names the release, or "standing" for a rule backfilled from `CLAUDE.md`. |
| Rejected | Turned down; the record says why. |
| Superseded | Replaced; links to the record that replaced it. |
| Withdrawn | Not an architecture decision; its content moved to [backlog.md](backlog.md). |

[0012](0012-open-questions-from-the-review.md) is marked Closed, a status used by no other record.
It predates the rule that question lists get no number and is kept so links to it hold.

## Record shape

Every record opens with a header list:

- `Status:` one of the statuses above.
- `Decided by:` `user`, `user (CLAUDE.md)`, `Claude — proposed, awaiting the user`, `Claude — proposed, never agreed` (superseded before the user ruled), `user, on Claude's proposal`, or `Claude, delegated by the user` (the user left the call to Claude).
- `Date:` when it was written or decided.
- `Pattern:` the named design pattern it uses, or `—`.
- `Depends on:` other records, when there are any.

The body has five sections: Context, Decision, Alternatives considered, Consequences, Evidence.
Records from the first review that are Withdrawn, Superseded, Closed, or a list of items (0002, 0006, 0010, 0011, 0012) keep their original shape.
Context says what is true now and what it costs.
Decision gives the shape of the change, not its code.
Alternatives considered names the options turned down and why.
Consequences says what it unlocks and what it breaks.
Evidence cites symbols and paths (`Mode::ALL`, `Game::effective_atk`, `crates/gui/src/paint.rs`), never line numbers, which rot within days.

One decision per record.
Most records are 20 to 45 lines.

## When an ADR is required

Before writing code, any of these needs a record:

1. **Data or Rust.** A new `assets/<kind>/`, or new fields on existing `.ron` files.
2. **A new pattern or abstraction** not already in the pattern index below.
3. **Crate or module boundaries.** A new crate, a new subsystem directory, or code moving between crates.
4. **Bending a standing record.** A change that contradicts or stretches an Agreed or Accepted record.

Code structure is Claude's call (the user, 2026-12-07): Claude writes the record as Agreed, builds it, and says what was chosen.
It stays Proposed, and waits for the user's OK, when it changes gameplay, makes saves stop loading, or reverses a decision the user made.
Between two sound structures, take the better long-term foundation even when it is somewhat more work.
A spec links to the ADR rather than burying the decision in a bullet.

## Where things live

| Place | Holds |
| --- | --- |
| `CLAUDE.md` | The one-line rule, with a link to its ADR. |
| An ADR | The reasoning and the alternatives turned down. |
| `.claude/rules/`, the `seams` skill, memory graph `seam:<slug>` | The traps on one specific seam. |

Do not duplicate between them; point instead.

## Index

| ADR | Title | Status | Decided by | Pattern |
| --- | --- | --- | --- | --- |
| [0001](0001-engine-test-executor-matches-the-gate.md) | Engine test build uses the same executor as the gate | Agreed | user, on Claude's proposal | — |
| [0002](0002-no-debuginfo-for-dependencies.md) | No debuginfo for dependencies | Withdrawn | user | — |
| [0003](0003-headless-dev-bins-without-bevy.md) | Headless dev bins build without bevy | Rejected | user, on Claude's proposal | — |
| [0004](0004-content-loads-once-as-a-value.md) | Content loads once, as a value | Agreed | Claude, delegated by the user | Ports and adapters |
| [0005](0005-engine-queries-take-self-not-mut-self.md) | Engine queries take `&self` | Agreed | Claude, delegated by the user | Command-query separation |
| [0006](0006-per-screen-state-and-a-per-run-struct.md) | Per-screen state structs and a per-run struct on `App` | Superseded by 0013, 0014 | Claude — proposed, never agreed | — |
| [0007](0007-navigation-is-a-stack.md) | Back-navigation is a stack | Agreed | Claude, delegated by the user | Navigation stack |
| [0008](0008-shared-derivations-as-world-functions.md) | Shared derivations are functions of `&World` | Agreed | Claude, delegated by the user | Shared pure function |
| [0009](0009-layout-separate-from-paint.md) | Screen layout is separable from paint | Agreed | Claude, delegated by the user | Functional core, imperative shell |
| [0010](0010-hygiene-backlog.md) | Hygiene backlog | Superseded by backlog.md | Claude — proposed, never agreed | — |
| [0011](0011-restructurings-considered-and-rejected.md) | Restructurings considered and rejected | Accepted (2026-10-16) | user, on Claude's proposal | — |
| [0012](0012-open-questions-from-the-review.md) | Open questions from the review | Closed | user | — |
| [0013](0013-a-run-struct-on-app.md) | A `Run` struct on `App` | Accepted (0.21.61) | Claude, delegated by the user | Aggregate with one lifetime |
| [0014](0014-per-screen-state-and-one-screen-table.md) | Per-screen state and one exhaustive screen table | Accepted (next release) | Claude, delegated by the user | State; table-driven dispatch |
| [0015](0015-engine-reads-no-environment.md) | The engine reads no environment variables | Agreed | Claude, delegated by the user | Parameter object |
| [0016](0016-shipped-assets-deny-unknown-fields.md) | Shipped asset kinds deny unknown fields | Agreed | user | — |
| [0017](0017-game-is-the-entire-api.md) | `Game` is the entire API | Accepted (standing) | user (CLAUDE.md) | Facade |
| [0018](0018-only-paint-names-a-graphics-library.md) | Only `paint.rs` names a graphics library | Accepted (standing) | user (CLAUDE.md) | Adapter (port) |
| [0019](0019-content-defaults-to-rust.md) | New content defaults to Rust | Accepted (standing) | user (CLAUDE.md) | — |
| [0020](0020-functional-core-imperative-shell.md) | Functional core, imperative shell for `impl Game` | Accepted (standing) | user (CLAUDE.md) | Functional core, imperative shell |
| [0021](0021-plain-rust-over-ecs-for-discrete-logic.md) | Plain Rust over ECS for discrete logic | Accepted (standing) | user (CLAUDE.md) | — |
| [0022](0022-rng-never-depends-on-query-order.md) | RNG never depends on query order | Accepted (standing) | user (CLAUDE.md) | Deterministic ordering |
| [0023](0023-saves-are-field-named-ron.md) | Saves are field-named RON | Accepted (standing) | user (CLAUDE.md) | Tolerant reader |
| [0024](0024-code-is-organized-by-domain.md) | Code is organized by domain | Accepted (standing) | user (CLAUDE.md) | Module per domain; Strategy |
| [0025](0025-the-debug-build-is-playable.md) | The debug build is playable | Accepted (standing) | user (CLAUDE.md) | — |
| [0026](0026-no-ci-manual-releases.md) | No CI; releases are manual per platform | Accepted (standing) | user (CLAUDE.md) | — |
| [0027](0027-refusals-are-typed-per-feature.md) | Refusals are typed per feature | Agreed | Claude, delegated by the user | Refusal enum |
| [0028](0028-announcements-fire-on-a-crossing.md) | Announcements fire on a crossing | Agreed | Claude, delegated by the user | Edge trigger |
| [0029](0029-player-routines-are-compiled-from-a-rust-part-catalogue.md) | Player routines are compiled from a Rust part catalogue | Accepted (0.20.0) | the user, 2026-10-24 | Builder |
| [0030](0030-player-sprites-override-shipped-art-per-name.md) | Player sprites override shipped art, per name, from the data folder | Accepted | user, on Claude's proposal | Layered lookup |
| [0031](0031-player-gear-is-built-from-designs-over-a-slot-generic-frame.md) | Player gear is built from designs over a slot-generic frame | Accepted (0.20.8) | the user, 2026-10-26 | Builder; Strategy per slot |
| [0032](0032-base-returns-to-the-field.md) | The base returns to the field; a breach re-tiers the field in place | Agreed | user, on Claude's proposal | — |
| [0033](0033-founding-floor-grows-around-rock.md) | Founding floor grows around rock | Agreed | user | — |
| [0034](0034-google-rust-style-guide-as-reference.md) | Google's Rust style guide is the reference, with listed exceptions | Accepted (0.21.6) | user, on Claude's proposal | — |
| [0035](0035-shields-cover-a-radius.md) | A Shield covers a radius that grows with its tier | Accepted (0.21.7) | user, on Claude's proposal | — |
| [0036](0036-patch-nodes-cover-a-radius.md) | A Patch Node repairs a radius that grows with its tier | Accepted (0.21.8) | user, on Claude's proposal | — |
| [0037](0037-batteries-store-spare-grid-supply.md) | A Battery stores the Grid's spare supply and spends it when supply falls short | Accepted (0.21.9) | user, on Claude's proposal | — |
| [0038](0038-tamed-programs-carry-practised-skills.md) | Tamed programs carry practised skills, in a subsystem that knows nothing about work | Accepted | user, on Claude's proposal | Module per domain; Functional core, imperative shell |
| [0039](0039-species-carry-starting-skill-levels.md) | Species carry starting skill levels | Accepted | user, on Claude's proposal | — |
| [0040](0040-combat-skills-and-the-figure-pipeline.md) | Combat skills, and a figure pipeline that programs' attributes can join later | Accepted | user, on Claude's proposal | Module per domain; Functional core, imperative shell |
| [0041](0041-routine-parts-are-found-before-they-are-researched.md) | Routine parts are found before they are researched | Accepted | user, on Claude's proposal | — |
| [0042](0042-storylines-are-plain-rust-arcs-owned-by-game.md) | Storylines are plain Rust arcs owned by Game | Agreed | user, on Claude's proposal | Plain structs owned in one place; Functional core, imperative shell |
| [0043](0043-a-hub-rail-is-runtime-data-and-its-page-is-held.md) | A hub's rail is runtime data and its page is held, not derived | Agreed | user, on Claude's proposal | Strategy (`HubKind`, reshaped) |
| [0044](0044-a-bounty-is-a-rust-rolled-contract-that-owns-its-quarry.md) | A bounty is a Rust-rolled contract that owns its quarry | Agreed | user, on Claude's proposal | Plain structs owned in one place; Functional core, imperative shell; Tolerant reader |
| [0045](0045-two-hubs-split-by-subject-and-tab-switches-tabs.md) | Two hubs split by subject, and Tab switches tabs | Agreed | user, on Claude's proposal | Strategy (`HubKind`) |
| [0046](0046-pointer-targets-are-registered-while-drawing.md) | Pointer targets are registered while drawing, and a hit is a key | Agreed | user, on Claude's proposal | Adapter (port); Immediate-mode hit list |

## Pattern index

The design patterns the codebase uses, where each is decided, and one place to see it.
A pattern not listed here, or listed only as (Proposed), is not yet agreed: it needs an Agreed or Accepted ADR before code uses it.

| Pattern | ADRs | Example in code |
| --- | --- | --- |
| Facade | [0017](0017-game-is-the-entire-api.md) | `Game` in `crates/engine/src/lib.rs` |
| Adapter (port) | [0018](0018-only-paint-names-a-graphics-library.md) | `paint::Painter` in `crates/gui/src/paint.rs` |
| Ports and adapters | [0004](0004-content-loads-once-as-a-value.md) | none yet (proposed `Content`) |
| Functional core, imperative shell | [0020](0020-functional-core-imperative-shell.md), [0009](0009-layout-separate-from-paint.md) | `spawning::roll_summon_tier`, `render::popup::popup_layout` |
| Shared pure function ("mirrors must be a call") | [0008](0008-shared-derivations-as-world-functions.md), [0020](0020-functional-core-imperative-shell.md) | `power::ledger`, `battle::expected_damage` |
| Plain structs owned in one place | [0021](0021-plain-rust-over-ecs-for-discrete-logic.md) | `tactical::TacticalBattle` |
| Deterministic ordering | [0022](0022-rng-never-depends-on-query-order.md) | `TacticalBattle`'s `bodies` `Vec`; `components::ProgramId` |
| Tolerant reader | [0023](0023-saves-are-field-named-ron.md) | `save::SaveData`, `save::SAVE_FORMAT_VERSION` |
| Strategy (one impl per variant) | [0024](0024-code-is-organized-by-domain.md), [0014](0014-per-screen-state-and-one-screen-table.md) | `app::hub::HubKind`, `App::handle_hub_nav` |
| Module per domain | [0024](0024-code-is-organized-by-domain.md) | `crates/engine/src/tactical/`, `crates/engine/src/settlements/` |
| Loader that skips and warns | [0016](0016-shipped-assets-deny-unknown-fields.md), [0019](0019-content-defaults-to-rust.md) | `SpeciesDb::load_dir` |
| Command-query separation | [0005](0005-engine-queries-take-self-not-mut-self.md) | `World::try_query` in `Game` floor and farm reads |
| Parameter object | [0015](0015-engine-reads-no-environment.md) | none yet (proposed `DevFlags`) |
| Aggregate with one lifetime | [0013](0013-a-run-struct-on-app.md) | `Run` in `crates/app-core/src/run.rs` |
| State, data travels with the mode | [0014](0014-per-screen-state-and-one-screen-table.md) | `RigToolScreen`, `DepotFilterScreen` |
| Navigation stack | [0007](0007-navigation-is-a-stack.md) | none yet |
| Refusal enum | [0027](0027-refusals-are-typed-per-feature.md) | `SortieRefusal`, `ContractRefusal` |
| Edge trigger | [0028](0028-announcements-fire-on-a-crossing.md) | `Outpost::announced` (latch form) |
| Builder, parts compiled into a value | [0029](0029-player-routines-are-compiled-from-a-rust-part-catalogue.md) | none yet (proposed `routine_craft::compile`) |
| Layered lookup (user over shipped, per name) | [0030](0030-player-sprites-override-shipped-art-per-name.md) | `crates/gui/src/sprite_layers.rs` |
| Immediate-mode hit list | [0046](0046-pointer-targets-are-registered-while-drawing.md) | none yet (proposed `Painter::target`, `gui::pointer`) |
