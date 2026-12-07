use bevy_ecs::prelude::{Entity, Resource};
use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::battle::{AttackOutcome, BattleAction, Combatant, EnemyGroup};
use crate::components::GlyphColor;
use crate::items::GearCopy;
use crate::stack::{Dir, Frame};
use crate::structures::StructureId;

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DifficultyMode {
    Permadeath,
    Forgiving,
}

/// How much harder than the shipped curve this run's wild programs are.
///
/// **Every band is at or above `Standard`, and `Standard` is exactly the
/// game as it shipped.** The ladder only climbs — there is deliberately no
/// rung below the floor — so turning the knob can never be mistaken for a
/// way to make a stuck run easy, and a save that never named a band plays
/// identically to the day it was written.
///
/// A band is worth `tuning::ENEMY_STRENGTH_BAND_STEP` **zone steps**, not a
/// flat multiplier on stats; that constant carries the argument. Read in
/// exactly two places, both of them a caller computing a
/// `SpawnEscalation::stat_mult` — `Game::rolled_field_stat_mult` on the surface and
/// `Game::stack_depth_multiplier` underground — so the invariant that a
/// spawn's stats come from its escalation and never from its tile is
/// untouched.
///
/// Saved behind a `#[serde(default)]`, so an existing save loads at
/// `Standard`. Additive, so it costs no `SAVE_FORMAT_VERSION` bump.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EnemyStrength {
    #[default]
    Standard,
    Elevated,
    High,
    Severe,
    Critical,
}

impl EnemyStrength {
    /// Every band, in ladder order. The census the ordering tests read, and
    /// what `next` cycles through.
    pub fn all() -> [Self; 5] {
        [
            Self::Standard,
            Self::Elevated,
            Self::High,
            Self::Severe,
            Self::Critical,
        ]
    }

    /// How far up the zone curve this band sits, in zone steps.
    ///
    /// Derived from the band's rung rather than authored per variant, so the
    /// ladder cannot develop a gap or a rung out of order — and so the one
    /// knob worth turning is `ENEMY_STRENGTH_BAND_STEP`.
    pub fn zone_steps(self) -> f32 {
        self.ordinal() as f32 * crate::tuning::ENEMY_STRENGTH_BAND_STEP
    }

    /// What the player is told the band is called.
    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Elevated => "Elevated",
            Self::High => "High",
            Self::Severe => "Severe",
            Self::Critical => "Critical",
        }
    }

    /// The next band up, wrapping back to the floor at the top — one
    /// gesture reaches every rung, which is what lets the dev console spend
    /// a single row on this.
    pub fn next(self) -> Self {
        let all = Self::all();
        all[(self.ordinal() + 1) % all.len()]
    }

    /// Position on the ladder. An exhaustive match rather than `as usize`,
    /// `cell_mark`'s rule: a sixth band with no rung fails to compile
    /// instead of silently landing on the floor.
    pub fn ordinal(self) -> usize {
        match self {
            Self::Standard => 0,
            Self::Elevated => 1,
            Self::High => 2,
            Self::Severe => 3,
            Self::Critical => 4,
        }
    }
}

#[derive(Resource, Default, Clone, Copy, Serialize, Deserialize)]
pub struct GameClock {
    pub tick: u64,
}

/// Whether the player's own step into solid field rock is a swing or a
/// refusal.
///
/// **Off when a run starts.** A step into rock used to be a swing
/// unconditionally, which meant a developed player navigating their own base
/// demolished it a corner at a time — you clip a wall on the way past and the
/// wall is gone. The excavation plan (`m`) already exists for deliberate
/// digging, so this is the player's own bump asking to be armed first.
///
/// **It governs the player's bump and nothing else.** `Game::run_dig_crew`
/// never reads it: a marked cell is dug by whoever is posted to it whether
/// the player's mining is armed or not, because the mark *is* the
/// instruction and disarming a tool you are holding says nothing about a job
/// the base was already given.
///
/// Saved behind a `#[serde(default)]`, so an existing save loads with mining
/// off — which is both the new default and the safe reading of a save that
/// never expressed a preference. Additive, so it costs no
/// `SAVE_FORMAT_VERSION` bump.
/// Present only in an arena-staged `Game`: XP awards are dropped, so no one
/// levels mid-fight. A level-up refills HP, and kill XP grows as the
/// player's Atk shrinks, so a fight that could level would score a weaker
/// build as a stronger one — the arena measures the build it staged.
#[derive(Resource, Default, Clone, Copy)]
pub struct LevellingFrozen;

#[derive(Resource, Default, Clone, Copy, Serialize, Deserialize)]
pub struct MiningMode(pub bool);

/// Which `StructureDef::first_free` structures this run has already had for
/// nothing. Written by `Game::spawn_structure` — the one place a structure's
/// component list is written, and so the one moment a freebie is genuinely
/// spent rather than merely asked for. A filed request that is cancelled, or
/// wiped with the cell it stood on, costs the run nothing.
///
/// Not wiped in `Game::enter_next_zone`: the base travels through a breach
/// and the Broker standing in it travels too, so a freebie that reset per
/// zone would be one per breach rather than one per run.
///
/// A `BTreeSet` for `KnownRoutines`' reason — the save writes it out, and a
/// `HashSet`'s iteration order would make the encoded bytes differ run to
/// run. Additive behind a `#[serde(default)]`, so it costs no
/// `SAVE_FORMAT_VERSION` bump and a save written before it existed loads
/// with its freebies unspent.
#[derive(Resource, Default, Clone, Serialize, Deserialize)]
pub struct FreeBuilds(pub std::collections::BTreeSet<crate::structures::StructureId>);

/// What a run did that the world no longer shows, plus how much of its score
/// is already in the profile. Read by `Game::score_card` beside live state.
///
/// Each field is written directly at its one site (not through a queue), so
/// `RunFeats`' one-drainer rule is untouched. Additive behind a
/// `#[serde(default)]`: an older save starts the tally at zero.
#[derive(Resource, Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunTally {
    /// Sum of `Game::ability_user_level` over every foe killed.
    pub foe_levels: u64,
    pub bosses: u32,
    /// Programs decompiled, including ones since lost or sold.
    pub compiled: u32,
    /// Achievements earned this run, not the profile's lifetime count.
    pub achievements: u32,
    /// High-water mark of Stack depth; an ascent does not lower it.
    pub deepest_depth: u32,
    /// The part of this run's total already added to the profile.
    pub banked: u64,
}

#[derive(Resource)]
pub struct GameRng(pub StdRng);

/// Which research nodes the player has unlocked (see `research::ResearchDb`).
/// Empty at the start of a run — every node in the tree begins locked.
#[derive(Resource, Default)]
pub struct Research(pub std::collections::HashSet<crate::research::ResearchId>);

/// The one research project the base is working, and how far every node the
/// player has ever put work into has got.
///
/// **Progress is per node, not just for the active one.** Abandoning a
/// 540-cost project to take a cheap one and coming back is not destructive —
/// the entry stays until the node completes, which is the only thing that
/// removes it. Progress is in units of the research currency, the same
/// denomination `research::ResearchDef::cost` is in, so the two compare
/// directly with no conversion anywhere.
#[derive(Resource, Default)]
pub struct ActiveResearch {
    pub id: Option<crate::research::ResearchId>,
    pub progress: std::collections::HashMap<crate::research::ResearchId, u32>,
    /// Research currency banked toward the next study attempt — where a
    /// Research Station's payout lands while `id` is `None`.
    ///
    /// **A field here rather than a resource of its own.** `ActiveResearch`
    /// is already the answer to *where research currency lands*, so this is
    /// a second place it can land rather than a second type to ask:
    /// `systems::deliver_payout`'s signature does not change, neither of its
    /// two `SystemParam` bundles gains a parameter, and the world gains one
    /// resource instead of two — one shift in bevy's iteration order rather
    /// than a self-inflicted second.
    ///
    /// Capped at a single attempt (`tuning::STUDY_ATTEMPT_DATA`), so a
    /// Station studying with an empty pen banks one attempt and holds rather
    /// than stockpiling.
    pub study: u32,
    /// What has been carried to a Research Station and consumed into each
    /// node's material bill — `progress`'s rule exactly: per node, kept
    /// through an abandon, never refunded, and removed only when the node
    /// completes. A `BTreeMap` per node for `Stock`'s reason: the save
    /// encoding must not depend on hash order.
    pub delivered:
        std::collections::HashMap<crate::research::ResearchId, BTreeMap<crate::items::ItemId, u32>>,
    /// The running project's reach, recomputed once a tick — see
    /// `research::ResearchReach`. A field here rather than a resource of its
    /// own for `study`'s reason: a new resource shifts bevy's iteration
    /// order. Not saved; `SaveData` never carries it.
    pub(crate) reach: crate::research::ResearchReach,
}

impl ActiveResearch {
    /// What `id`'s bill still wants carried — see `research::outstanding_bill`.
    pub(crate) fn outstanding(
        &self,
        id: &str,
        materials: &[(crate::items::ItemId, u32)],
    ) -> Vec<(crate::items::ItemId, u32)> {
        crate::research::outstanding_bill(materials, self.delivered.get(id))
    }

    /// Credits `amount` units of the research currency to the active
    /// project, saturating at `cap`, and reports what landed.
    ///
    /// `0` when nothing is active, which is the "landed nowhere" figure a
    /// full `Stock` already answers with — see `systems::deliver_payout`.
    pub(crate) fn credit(&mut self, amount: u32, cap: u32) -> u32 {
        let Some(id) = self.id.clone() else {
            return 0;
        };
        let held = self.progress.entry(id).or_default();
        let landed = amount.min(cap.saturating_sub(*held));
        *held += landed;
        landed
    }

    /// Banks `amount` toward the next study attempt, saturating at `cap`.
    ///
    /// `credit`'s arithmetic with a different destination. It reports
    /// nothing because nothing consumes the figure: `deliver_payout`'s study
    /// branch returns `0` so `systems::cycle_line` stays silent, and the
    /// study speaks for itself through `Game::settle_study`.
    pub(crate) fn credit_study(&mut self, amount: u32, cap: u32) {
        self.study += amount.min(cap.saturating_sub(self.study));
    }
}

/// The routines the player has built (ADR 0029) and where they stand.
///
/// `built` is every routine that exists, slotted or not; `unslotted` is the
/// ids among them waiting on the Built routines page. A built routine is in
/// exactly one place, and `Game::sync_crafted` rebuilds `AbilityDb`'s
/// crafted tier from `built` after every change. `next_id` only grows, so an
/// id (`crafted/<n>`) is never reused for a different routine.
///
/// Which Subroutines are known and how many parts a routine may hold are
/// both derived from `Research` (`Game::subroutine_known`,
/// `Game::part_cap`), so neither has a second copy here to drift.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct CraftedRoutines {
    pub built: Vec<crate::routine_craft::CraftedRoutine>,
    pub unslotted: Vec<crate::abilities::AbilityId>,
    /// The last id minted; the next design is `next_id + 1`.
    pub next_id: u32,
}

/// The weapon designs the player has made (ADR 0031).
///
/// `designs` is every design that exists; `Game::sync_crafted_gear` rebuilds
/// `ItemDb`'s crafted tier from it after every change and on load, so no
/// def outlives its design. `next_id` only grows: a `crafted_gear/<n>` id is
/// never reused for a different design.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct GearDesigns {
    pub designs: Vec<crate::gear_craft::GearDesign>,
    pub next_id: u32,
}

/// Affixes the player may put in a design without having researched them:
/// the ones salvaged off a copy that carried them. A `BTreeSet` so the save
/// writes them in a stable order.
#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct KnownAffixes(pub BTreeSet<crate::affixes::AffixId>);

/// Which tools the player has researched and may forge — `KnownRoutines`'
/// own rung of the tool acquisition chain (spec decision 6). Written by
/// exactly one thing, `Game::grant_research_knowledge` (a node's `unlocks_tools`).
/// Knowledge is permanent; forging spends materials, never the knowledge.
///
/// **Never holds `tuning::STARTER_TOOL_ID`.** The starter is known
/// unconditionally — `tools::Game::known_tool_ids` derives that answer on
/// every read instead of it being granted in here, so pulling the starter
/// out of its slot can never strand it with no door back in. Storing the
/// grant here would also need a `Game::load` migration for every save
/// written before this field existed; deriving it needs none.
///
/// A `BTreeSet` for `KnownRoutines`'s own reason: the save writes this set
/// out, and a `HashSet`'s iteration order would make the encoded bytes
/// differ run to run.
#[derive(Resource, Default)]
pub struct KnownTools(pub BTreeSet<crate::tools::ToolId>);

/// Which research nodes the base has discovered — see
/// `research::ResearchDef::discoverable` and `Game::settle_study`. A node in
/// here is listed in the base tree and buyable; one that is `discoverable`
/// and not in here is invisible.
///
/// **The extension point.** This is a set of ids and is innocent of study:
/// a second discovery source — a Stack find, a contract reward, a schematic
/// on a settlement's shelf — is a new caller of `Game::discover_research`,
/// not a new field, a new gate or a save change. `DiscoveredRoutines` above
/// is shaped this way already.
///
/// A `BTreeSet` for `KnownRoutines`' own reason: the save writes this set
/// out, and a `HashSet`'s iteration order would make the encoded bytes
/// differ run to run.
#[derive(Resource, Default)]
pub struct DiscoveredResearch(pub BTreeSet<crate::research::ResearchId>);

/// How many lines the log holds before dropping its oldest.
///
/// Public because it is the whole of the history screen's reach: asking
/// `Game::message_log` for this many is asking for everything still kept,
/// where any other number would be a frontend guessing at the engine's
/// bound.
pub const MESSAGE_LOG_CAP: usize = 100;

/// How a log line should be presented — a display hint set by whatever
/// engine code produced the line, not derived from the text itself, so
/// frontends don't need to pattern-match message strings to style them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageKind {
    #[default]
    Info,
    Loot,
    LevelUp,
    Raid,
    /// Marks where one resolved battle round ends and the next begins. The
    /// battle screen's log pane is continuous, so without this the narration
    /// of six rounds reads as one undifferentiated block.
    Round,
    /// A line that is a *result* of a battle rather than narration of it —
    /// the kill, the XP, the decompile verdict, the jack-out.
    /// `MessageLog::retain_outcomes_since_battle` keeps these alongside
    /// `Loot`, `LevelUp`, `Raid` and `Complete` when a battle ends, which is
    /// what stops the blow-by-blow following the player onto the map.
    Outcome,
    /// A party member landing damage on a hostile group.
    PartyDamage,
    /// A hostile program landing a plain damage-only move.
    EnemyAttack,
    /// A hostile program doing something other than a plain swing: a move
    /// that also inflicts a status condition, the line naming that
    /// condition, or a carrier spending its round on an installed routine
    /// (see `Game::wild_routine_ready`).
    EnemySpecial,
    /// Integrity restored to the *party* — deliberately not to a hostile,
    /// which mends itself under `EnemySpecial` like its other routines,
    /// since a kind is read as whose news a line is and not as what
    /// mechanically happened. Narration rather than a result, so
    /// `retain_outcomes_since_battle` drops it with the rest of the
    /// blow-by-blow when the fight ends.
    Heal,
    /// A job the base set itself has finished — currently a work order
    /// reaching its target. Its own kind rather than `Outcome` or `Loot`
    /// because the colour table is the only thing distinguishing it from
    /// the filing and cancellation lines that share its wording, and
    /// neither of those is green. Kept by
    /// `retain_outcomes_since_battle` for the reason `Raid` is: an order
    /// that lands mid-fight has to survive the prune or the player never
    /// learns it finished.
    Complete,
    /// Why an action the player just asked for was refused — the line
    /// `Game::note_refusal` pushes and `App::refuse` is the only caller of.
    ///
    /// Its own kind rather than `Info` so the colour table can say what it
    /// is, and deliberately *absent* from
    /// `MessageLog::retain_outcomes_since_battle`'s keep-set: a refusal is
    /// news about a keypress, not a result, and has no business following
    /// the player out of a fight.
    Refusal,
    /// One base program has rounded on another — `game::base::tantrum`.
    ///
    /// **Its own kind rather than `Raid`.** Reusing `Raid` would buy the
    /// log-pane border flash for free and file a scuffle between two staff as
    /// a GC Entropy Sweep, which is a lie to the player and a lie to
    /// `retain_outcomes_since_battle`, whose keep-list includes `Raid`. A
    /// tantrum is base news and is pruned like base news.
    Tantrum,
}

impl MessageKind {
    /// Whether a line of this kind outlives the end of a fight — see
    /// `MessageLog::retain_outcomes_since_battle`, which prunes by it, and
    /// `MessageLog::outcomes_since_battle`, which lists by it.
    pub fn survives_battle_prune(self) -> bool {
        matches!(
            self,
            MessageKind::Outcome
                | MessageKind::Loot
                | MessageKind::LevelUp
                | MessageKind::Raid
                | MessageKind::Complete
        )
    }
}

/// Which of the two things the player is doing produced a line: running the
/// base, or being out in the world. Deliberately a second axis rather than
/// more `MessageKind` variants — kind is read by three consumers that mean
/// different things by it (the colour table, `retain_outcomes_since_battle`'s
/// prune, and `condense`'s notion of line identity), and a raid alert has to
/// stay `MessageKind::Raid` for the first two while still being base news.
///
/// `Field` is the default so that a `log` call which predates the split keeps
/// meaning what it did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageSource {
    #[default]
    Field,
    /// Production, construction and the base coming under attack. Keeps
    /// accumulating while the party is underground — the base runs whether
    /// or not anyone is standing in it.
    Base,
}

/// Which of `battle::resolve_attack`'s four bands landed, for the one line
/// that narrates a swing. Stripped down to the band alone — no damage
/// figure, no `battle::FumbleRung` — because the only reader is a per-swing
/// sound cue picking one of a handful of clips; the damage and the rung are
/// already in the line's own `text` for anyone reading that.
///
/// A third axis on `LogLine`, beside `kind` and `source`, rather than a
/// parallel record keyed by line index (a second `BattleTimeline`, say):
/// `Game::battle_log` already returns lines in the raw order
/// `App::advance_reveal` counts through to pace the reveal, so keying the
/// cue to the line it describes costs nothing extra to keep in sync — a
/// parallel structure would have to agree with `MessageLog`'s own drops and
/// drains on every index by hand. `None` for every line that isn't swing
/// narration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwingOutcome {
    Crit,
    Hit,
    Miss,
    Fumble,
}

impl From<AttackOutcome> for SwingOutcome {
    fn from(outcome: AttackOutcome) -> Self {
        match outcome {
            AttackOutcome::Crit { .. } => SwingOutcome::Crit,
            AttackOutcome::Hit { .. } => SwingOutcome::Hit,
            AttackOutcome::Miss => SwingOutcome::Miss,
            AttackOutcome::Fumble(_) => SwingOutcome::Fumble,
        }
    }
}

/// What one narrated line did to whom, for a renderer that wants to show it
/// rather than read it. One per line, so a killing swing carries `Damage` or
/// `Crit` on the swing line and `Kill` on the kill line: after the swing for a
/// group, but before it for a companion, whose death is announced from inside
/// `lower_hp`. No line is added to carry it, which keeps reveal pacing and `condense` unmoved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Impact {
    pub target: ImpactTarget,
    pub kind: ImpactKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ImpactTarget {
    /// A `BattleState::planned` slot; slots cannot reorder mid-battle.
    Party(usize),
    Group(crate::battle::GroupId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactKind {
    Damage(i32),
    Crit(i32),
    Heal(i32),
    Miss,
    Fumble,
    Kill,
}

impl From<AttackOutcome> for ImpactKind {
    fn from(outcome: AttackOutcome) -> Self {
        match outcome {
            AttackOutcome::Crit { dmg, .. } => ImpactKind::Crit(dmg),
            AttackOutcome::Hit { dmg, .. } => ImpactKind::Damage(dmg),
            AttackOutcome::Miss => ImpactKind::Miss,
            AttackOutcome::Fumble(_) => ImpactKind::Fumble,
        }
    }
}

/// One line as stored. A struct rather than the `(kind, text)` tuple it grew
/// from: with a third field the positional form stops reading, and every
/// consumer already wanted to name what it was reaching for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub kind: MessageKind,
    pub source: MessageSource,
    pub text: String,
    pub outcome: Option<SwingOutcome>,
    /// `None` for every line with no target: a round header, a status
    /// expiry, anything that is not narrating a blow, heal or fall.
    pub impact: Option<Impact>,
}

/// Where a battle's narration begins, as a count of lines ever pushed.
///
/// Deliberately not an index into `MessageLog::lines`: the log drains its
/// oldest entries once past `MESSAGE_LOG_CAP`, so an index would come to
/// point at the wrong line in any battle long enough to overflow it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MessageMark(u64);

#[derive(Resource, Default)]
pub struct MessageLog {
    pub lines: Vec<LogLine>,
    /// Suppresses `retain_outcomes_since_battle` entirely. Set only by
    /// `arena`, and only because the prune exists to keep a *map pane*
    /// readable — an arena run has no pane and no player scrolling it, and
    /// the blow-by-blow the prune drops is the whole point of a report.
    ///
    /// It has to be a flag rather than the arena reading the log more
    /// carefully: the prune deletes the lines outright, and it runs inside
    /// `battle_resolve_round`, so the round that ends a fight is
    /// unreachable from outside no matter when the caller looks.
    pub(crate) keep_battle_narration: bool,
    /// Lines ever pushed, including those since dropped. Marks are minted
    /// from this, and `pushed - dropped == lines.len()` is the invariant
    /// that converts a mark back into an index — every mutation of `lines`
    /// has to keep it.
    pushed: u64,
    /// Lines dropped off the front by the cap. Counted rather than derived
    /// from `pushed - lines.len()`: `retain_outcomes_since_battle` removes
    /// lines from the middle too, which a derived figure would mistake for
    /// front-drops and slide every mark backwards past its own range.
    dropped: u64,
    /// Where the current — or most recently ended — battle's narration
    /// begins. `None` until the first battle: a run that has never fought
    /// has no narration, and defaulting to mark 0 would instead make the
    /// whole log read as one endless battle.
    ///
    /// Deliberately not cleared when a battle ends: the frontend is still
    /// scrolling that battle's results in after the fact and needs the range
    /// to slice. The next `open_battle` replaces it.
    battle_start: Option<MessageMark>,
    /// Where the current round's narration begins. The pane shows one round
    /// at a time, so a resolved round replaces the last rather than piling
    /// on top of it.
    round_start: Option<MessageMark>,
    /// Bumped every time the pane's range resets — a new round or a new
    /// battle — so a frontend pacing the narration can tell it has a fresh
    /// range to scroll rather than comparing text. A per-*battle* counter
    /// is not enough: consecutive rounds are much the same length, so a
    /// reveal that carried its count across one would find the new range
    /// already covered and show it whole.
    generation: u64,
}

impl MessageLog {
    pub fn push(&mut self, line: impl Into<String>) {
        self.push_kind(MessageKind::Info, line);
    }

    pub fn push_kind(&mut self, kind: MessageKind, line: impl Into<String>) {
        self.push_line(kind, MessageSource::Field, None, None, line);
    }

    /// News from the base rather than from wherever the party is standing.
    pub fn push_base(&mut self, line: impl Into<String>) {
        self.push_line(MessageKind::Info, MessageSource::Base, None, None, line);
    }

    pub fn push_base_kind(&mut self, kind: MessageKind, line: impl Into<String>) {
        self.push_line(kind, MessageSource::Base, None, None, line);
    }

    /// Narrates one resolved swing, tagging the line with the band it
    /// landed on — see `SwingOutcome`. Always `MessageSource::Field`: base
    /// production never swings at anything.
    pub fn push_swing(
        &mut self,
        kind: MessageKind,
        outcome: SwingOutcome,
        impact: Option<Impact>,
        line: impl Into<String>,
    ) {
        self.push_line(kind, MessageSource::Field, Some(outcome), impact, line);
    }

    /// Narrates something that landed on a body without being a swing: a
    /// heal, a status tick, a fall. The same `impact` slot `push_swing`
    /// fills, so a renderer reads both through one field.
    pub fn push_impact(&mut self, kind: MessageKind, impact: Impact, line: impl Into<String>) {
        self.push_line(kind, MessageSource::Field, None, Some(impact), line);
    }

    fn push_line(
        &mut self,
        kind: MessageKind,
        source: MessageSource,
        outcome: Option<SwingOutcome>,
        impact: Option<Impact>,
        text: impl Into<String>,
    ) {
        self.lines.push(LogLine {
            kind,
            source,
            text: text.into(),
            outcome,
            impact,
        });
        self.pushed += 1;
        if self.lines.len() > MESSAGE_LOG_CAP {
            let excess = self.lines.len() - MESSAGE_LOG_CAP;
            self.lines.drain(0..excess);
            self.dropped += excess as u64;
        }
    }

    pub fn recent(&self, n: usize) -> &[LogLine] {
        let start = self.lines.len().saturating_sub(n);
        &self.lines[start..]
    }

    /// Opens a new battle's narration range at the next line pushed, and
    /// its first round with it.
    pub fn open_battle(&mut self) {
        self.battle_start = Some(MessageMark(self.pushed));
        self.open_round();
    }

    /// Opens a new round's range at the next line pushed. The pane shows one
    /// round at a time, so this is what clears it between them.
    pub fn open_round(&mut self) {
        self.round_start = Some(MessageMark(self.pushed));
        self.generation += 1;
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Where `mark` sits in `lines` right now. Clamped: once the mark has
    /// been dropped past, every line still held is younger than it, so all
    /// of them belong to the range.
    fn index_of(&self, mark: Option<MessageMark>) -> Option<usize> {
        let mark = mark?;
        let start = mark.0.saturating_sub(self.dropped) as usize;
        Some(start.min(self.lines.len()))
    }

    /// The current round's lines, oldest first — what the battle pane shows.
    /// Empty before the run's first battle.
    pub fn since_round(&self) -> &[LogLine] {
        match self.index_of(self.round_start) {
            Some(start) => &self.lines[start..],
            None => &[],
        }
    }

    /// The lines `retain_outcomes_since_battle` would keep from the last
    /// battle's range, read without pruning anything — what a tactical
    /// fight's results popup lists while the map's log pane still holds the
    /// blow-by-blow under it. Empty before the run's first battle.
    pub fn outcomes_since_battle(&self) -> Vec<LogLine> {
        let Some(start) = self.index_of(self.battle_start) else {
            return Vec::new();
        };
        self.lines[start..]
            .iter()
            .filter(|line| line.kind.survives_battle_prune())
            .cloned()
            .collect()
    }

    /// Drops the blow-by-blow from the battle range, keeping what the player
    /// should still be reading once the map is back: the battle's results,
    /// and any world news that landed mid-fight. `Raid` is kept because the
    /// background systems in `systems.rs` and `difficulty.rs` write to this
    /// log directly, so a raid alert can arrive inside a battle's range
    /// without being any part of that battle.
    pub fn retain_outcomes_since_battle(&mut self) {
        if self.keep_battle_narration {
            return;
        }
        let Some(start) = self.index_of(self.battle_start) else {
            return;
        };
        let mut index = 0;
        self.lines.retain(|line| {
            let keep = index < start || line.kind.survives_battle_prune();
            index += 1;
            keep
        });
        // Restores `pushed - dropped == lines.len()`. Without this the lines
        // just removed would read as front-drops and drag every mark back
        // past its own range.
        self.pushed = self.dropped + self.lines.len() as u64;
        // What survived is the results, and they are what the map's pane
        // scrolls in — so the round range has to cover them, not the point
        // the final round happened to start at.
        self.round_start = Some(MessageMark(self.dropped + start as u64));
    }
}

/// One row of the history screen: a log line, and how many identical lines
/// it stands for. `repeats` is 1 for a line that stands alone, so a consumer
/// never has an uncollapsed path to special-case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub kind: MessageKind,
    pub source: MessageSource,
    pub text: String,
    pub repeats: usize,
}

/// How far back a repeated line looks for an entry to fold into, counted in
/// already-emitted entries rather than raw lines. That unit is the whole
/// design: an unbroken run collapses however long it gets, because each copy
/// finds its anchor as the newest entry; two or three cronjobs interleaving
/// their yields each cycle still collapse, because their anchors stay inside
/// the window; and the same warning again three hundred ticks later falls
/// outside it, so two starvation events read as two events.
///
/// Not in `tuning/`: that file is how hard the game is, and this is how the
/// screen reads.
pub const CONDENSE_LOOKBACK: usize = 4;

/// Folds repeated lines together for every screen that draws the log: the
/// history screen (`L`), the map's pane and the battle pane.
///
/// Deliberately a view over the stored log rather than a collapse in
/// `MessageLog::push_kind`: storage carries the mark arithmetic that
/// `since_round` and `retain_outcomes_since_battle` slice with, and merging a
/// new round's first line backwards across `open_round` would drop it out of
/// the battle pane's range entirely.
///
/// A view is also what keeps the battle pane's reveal intact. Pacing counts
/// *raw* lines — `App::hidden_log_lines` chops the same figure off the map
/// pane's tail, and `Game::battle_view_at` replays the timeline by it — so
/// the fold has to land after that arithmetic, on the rows about to be
/// drawn. A round that kills seven programs still takes seven beats to
/// scroll in; what it no longer does is say the same sentence seven times.
///
/// Lives here rather than in a frontend because both consumers have to agree
/// on the row count — app-core scrolls the screen (`App::handle_history_key`)
/// while the renderer draws it, so a fold applied only while drawing would
/// leave the highlight indexing rows that no longer exist.
///
/// `kind` is part of the match: the same sentence pushed as `Info` and as
/// `Outcome` is styled differently and means something different. `source` is
/// part of it for the same reason — the two channels are read separately, so
/// identical text from the base and from the field is two events.
pub fn condense(lines: &[LogLine]) -> Vec<LogEntry> {
    let mut entries: Vec<LogEntry> = Vec::new();
    for line in lines {
        let window = entries.len().saturating_sub(CONDENSE_LOOKBACK);
        match entries[window..]
            .iter_mut()
            .find(|e| e.kind == line.kind && e.source == line.source && e.text == line.text)
        {
            Some(entry) => entry.repeats += 1,
            None => entries.push(LogEntry {
                kind: line.kind,
                source: line.source,
                text: line.text.clone(),
                repeats: 1,
            }),
        }
    }
    entries
}

/// How many effects the queue holds before dropping its oldest — a
/// backstop for a frontend that never calls `Game::take_effects`, matching
/// the cap `MessageLog` puts on lines.
pub const EFFECT_QUEUE_CAP: usize = 32;

/// What happened to a structure a raid picked, for frontends that want to
/// show it on the map. `Deflected` covers both no-damage outcomes — the
/// shield network zeroing the damage out, and a cronjob worker fully
/// mitigating it — since neither changes any state a renderer could
/// otherwise observe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Hit,
    Deflected,
    Destroyed,
    /// A blow landed in a staff tantrum. **Draws identically to `Hit`** — the
    /// same sparks, the same duration, the same red — and exists only so gui
    /// can fire a sound cue for it. Teaching gui to sound every field
    /// `Hit` instead would be less code and would also give raids audio they
    /// have never had, which is a change to a shipped feature nobody asked
    /// for.
    Brawl,
    /// A swing landed on field rock — the player's bump or a posted
    /// digger's cycle alike, since both go through `Game::strike_rock`.
    ///
    /// **Draws nothing**, which makes it the one kind here that is purely a
    /// sound. The struck cell already reports itself: it wears a progress
    /// bar for as long as there is anything left to cut, and a flash on top
    /// of a bar that is already moving is noise. `effect_duration` returning
    /// zero for this is what enforces it — `Fx::begin_frame`'s own retain
    /// drops the flash on the frame it was pushed.
    ///
    /// It rides this queue rather than a sound queue of its own because this
    /// is the one channel the engine already has for a tick-driven
    /// field cue, and a new `Resource` beside it would shift bevy's
    /// query iteration order for the sake of one clip.
    Mine,
    /// A Shield softened a hit; its `pos` is the Shield's anchor, and
    /// `radius` is its circle, so the renderer can flash the circle.
    Shielded {
        radius: u32,
    },
    /// A Patch Node's circle mended the structure at `pos` by `amount`
    /// Durability, so the renderer can float a green `+`. Never pushed for
    /// a structure already full, or one only Failover or a Medic mended.
    Patched {
        amount: u32,
    },
}

/// One open fight between two base programs.
///
/// Holds `Entity` rather than `ProgramId` precisely because it is **not
/// saved**: a brawl lasts four to eight ticks and damage is applied as it
/// goes, so a save mid-fight loses nothing but the summary lines, and entity
/// ids are stable for the whole lifetime this record has.
#[derive(Clone, Copy, Debug)]
pub struct Brawl {
    pub aggressor: Entity,
    pub victim: Entity,
    pub ticks_left: u32,
    /// Cumulative, aggressor -> victim, after mitigation.
    pub dealt: i32,
    /// Cumulative, victim -> aggressor.
    pub taken: i32,
}

/// Every fight currently open in the field, and who is too recently out of
/// one to start another.
///
/// Deliberately not serialized, `EffectQueue`'s reason. The cooldown is
/// stored here rather than derived from the aggressor's own `vented` memory
/// — which would be free and would survive a save — because that would make
/// an install with `assets/memories/` deleted brawl without any bound at
/// all, and an empty catalogue is a supported install.
#[derive(Resource, Default)]
pub struct Brawls {
    pub open: Vec<Brawl>,
    /// The tick each program last came out of a fight.
    pub cooled_at: std::collections::HashMap<Entity, u64>,
}

/// A transient "something happened here" cue, in world coordinates so a
/// frontend can keep it pinned to its tile as the player moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisualEffect {
    pub pos: (i32, i32),
    pub kind: EffectKind,
}

/// Effects queued since the last `Game::take_effects`. Deliberately not
/// serialized — a cue mid-flight has nothing to say to a reloaded save.
#[derive(Resource, Default)]
pub struct EffectQueue {
    effects: Vec<VisualEffect>,
}

impl EffectQueue {
    pub fn push(&mut self, pos: (i32, i32), kind: EffectKind) {
        self.effects.push(VisualEffect { pos, kind });
        if self.effects.len() > EFFECT_QUEUE_CAP {
            let excess = self.effects.len() - EFFECT_QUEUE_CAP;
            self.effects.drain(0..excess);
        }
    }

    pub fn take(&mut self) -> Vec<VisualEffect> {
        std::mem::take(&mut self.effects)
    }
}

/// A program walking from one field cell to another, for a frontend to
/// animate.
///
/// **Purely cosmetic.** Nothing in the simulation is standing at any of
/// these cells: by the time this is queued the walk has already happened as
/// far as the engine is concerned, and the body is either away on a sortie
/// or home and idle. A frontend that ignores these draws the game exactly as
/// it did before they existed.
///
/// A separate value from `VisualEffect` rather than a fourth `EffectKind`,
/// because that one's whole shape is a *tile* — "something happened here",
/// pinned to one cell — and this is a path over time carrying the glyph to
/// walk along it. The glyph is carried because the walker cannot be looked
/// up: a departing program is `ProgramRole::Sortie` the moment the record is
/// pushed, and every view drops it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitCue {
    pub glyph: char,
    pub color: GlyphColor,
    /// Cell by cell, origin first and destination last. Never empty, and
    /// every consecutive pair are neighbours — a frontend interpolates
    /// between them and would slide across the map if they were not.
    pub path: Vec<(i32, i32)>,
}

/// Walks queued since the last `Game::take_transits` — `EffectQueue`'s
/// counterpart, capped and drained the same way, and deliberately not
/// serialized for the same reason: a body mid-walk has nothing to say to a
/// reloaded save.
#[derive(Resource, Default)]
pub struct TransitQueue {
    cues: Vec<TransitCue>,
}

impl TransitQueue {
    pub(crate) fn push(&mut self, cue: TransitCue) {
        self.cues.push(cue);
        if self.cues.len() > EFFECT_QUEUE_CAP {
            let excess = self.cues.len() - EFFECT_QUEUE_CAP;
            self.cues.drain(0..excess);
        }
    }

    pub fn take(&mut self) -> Vec<TransitCue> {
        std::mem::take(&mut self.cues)
    }
}

/// A conversation that fired, for a frontend to mark over the speaker. In
/// field cells, like `TransitCue`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechCue {
    pub cell: (i32, i32),
}

/// Cues queued since the last `Game::take_speech` — `TransitQueue`'s shape:
/// capped, oldest dropped, drained on read and never saved.
#[derive(Resource, Default)]
pub struct SpeechQueue {
    cues: Vec<SpeechCue>,
}

impl SpeechQueue {
    pub(crate) fn push(&mut self, cue: SpeechCue) {
        self.cues.push(cue);
        if self.cues.len() > EFFECT_QUEUE_CAP {
            let excess = self.cues.len() - EFFECT_QUEUE_CAP;
            self.cues.drain(0..excess);
        }
    }

    pub fn take(&mut self) -> Vec<SpeechCue> {
        std::mem::take(&mut self.cues)
    }
}

/// A blow travelling from the body that swung it to the body it landed on,
/// for a frontend to draw as a streak.
///
/// **In `TacticalBattle` cells and not world coordinates**, which is why
/// this is its own value rather than a fifth `EffectKind`: `VisualEffect`'s
/// whole shape is a *world* tile, and pushing a board cell into that queue
/// would pin a flash to an unrelated tile out in the zone — exactly the
/// convenience the `Position` seam refuses.
///
/// **No kind field; `fx` names a library effect by id.** The cue says where
/// a blow travels and the renderer's effect library (`assets/effects/`) says
/// what it looks like. The engine copies the id from the weapon and never
/// reads it, so the renderer keeps no melee threshold to choose between
/// draws, and each travel primitive still finishes inside one turn beat.
///
/// The colour is carried because it is the swinger's, and the swinger may be
/// dead by the time this is drawn: a fumble's Recoil rung can kill the body
/// that swung, and a lookup would then have nothing to ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoltCue {
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub color: GlyphColor,
    pub fx: Option<String>,
}

/// A routine cast on a battle map, queued before its effect resolves —
/// `BoltCue`'s counterpart for an aimed shape rather than one blow.
///
/// Travel is drawn `from` the caster's cell to `aim`, and an area effect
/// covers `cells`, the same `reach::shape_cells` list the routine's
/// recipients are read off. `color` is the caster's, read up front for
/// `BoltCue`'s reason. `fx` names a library effect and is never read here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoutineCue {
    pub from: (i32, i32),
    pub aim: (i32, i32),
    pub cells: Vec<(i32, i32)>,
    pub color: GlyphColor,
    pub fx: Option<String>,
}

/// Bolts queued since the last `Game::take_bolts` — `TransitQueue`'s
/// counterpart on a battle map, capped and drained the same way, and
/// **deliberately not serialized**: a blow in flight has nothing to say to a
/// reloaded save.
#[derive(Resource, Default)]
pub struct BoltQueue {
    cues: Vec<BoltCue>,
    // A second list in this resource rather than a new `Resource`, which
    // would shift query iteration order for every seeded test.
    routines: Vec<RoutineCue>,
}

impl BoltQueue {
    pub(crate) fn push(&mut self, cue: BoltCue) {
        self.cues.push(cue);
        if self.cues.len() > EFFECT_QUEUE_CAP {
            let excess = self.cues.len() - EFFECT_QUEUE_CAP;
            self.cues.drain(0..excess);
        }
    }

    pub fn take(&mut self) -> Vec<BoltCue> {
        std::mem::take(&mut self.cues)
    }

    pub(crate) fn push_routine(&mut self, cue: RoutineCue) {
        self.routines.push(cue);
        if self.routines.len() > EFFECT_QUEUE_CAP {
            let excess = self.routines.len() - EFFECT_QUEUE_CAP;
            self.routines.drain(0..excess);
        }
    }

    pub fn take_routines(&mut self) -> Vec<RoutineCue> {
        std::mem::take(&mut self.routines)
    }
}

/// A body took Integrity damage on a tactical battle map, or had it
/// restored, cued at its own `TacticalBattle` cell — `BoltCue`'s reason for
/// living outside `VisualEffect`: that one's whole shape is a *world* tile,
/// and pushing a board cell into it would pin a flash to an unrelated tile
/// out in the zone.
///
/// **A `kind` field, where `BoltCue` has none.** A hit and a heal draw
/// nothing alike — a red wash with a spark burst against a green mark —
/// so folding the two into one shapeless cue would only hand the
/// renderer back the branch this field already is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TacticalFxKind {
    /// What actually came off, after mitigation — the `-N` the board floats.
    Hit(i32),
    /// What actually landed under the cap — the `+N` the board floats.
    Heal(i32),
    /// A body took an opportunity swing, cued at the *reactor's* cell
    /// before the blow — the swing itself sounds and streaks like any
    /// other, so this is the one thing that says it was an interrupt.
    Reaction,
    /// A drop trooper landed on this cell (`Game::call_reinforcement`).
    Landing,
    /// A prop on this cell was destroyed; `volatile` ones also blast, which
    /// the renderer draws bigger.
    PropDestroyed { volatile: bool },
    /// A Shield softened a hit; the cue's `pos` is the Shield's board
    /// anchor, and `radius` is its circle in tiles.
    Shielded { radius: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TacticalFxCue {
    pub pos: (i32, i32),
    pub kind: TacticalFxKind,
}

/// Cues queued since the last `Game::take_tactical_fx` — `BoltQueue`'s
/// counterpart for a body's own hit or heal rather than a blow in flight
/// between two cells, capped and drained the same way. **Deliberately not
/// serialized**: a flash or a bounce mid-frame has nothing to say to a
/// reloaded save, `BoltQueue`'s reason exactly.
#[derive(Resource, Default)]
pub struct TacticalFxQueue {
    cues: Vec<TacticalFxCue>,
}

impl TacticalFxQueue {
    pub(crate) fn push(&mut self, pos: (i32, i32), kind: TacticalFxKind) {
        self.cues.push(TacticalFxCue { pos, kind });
        if self.cues.len() > EFFECT_QUEUE_CAP {
            let excess = self.cues.len() - EFFECT_QUEUE_CAP;
            self.cues.drain(0..excess);
        }
    }

    pub fn take(&mut self) -> Vec<TacticalFxCue> {
        std::mem::take(&mut self.cues)
    }
}

/// The band each swing on a battle map landed on, queued as it resolves —
/// the sound half of `BoltCue`, with no cell because a cue is heard rather
/// than drawn. Capped and drained the same way, and **deliberately not
/// serialized** for `BoltQueue`'s reason.
///
/// **A queue and not the log** because the group model's way of hearing a
/// swing — `App::advance_reveal` stepping through `Game::battle_log` by
/// position — has nothing to step through on a battle map: that model never
/// opens a round, so the range is the whole fight, and once
/// `MESSAGE_LOG_CAP` drops lines off its front its length stops moving and
/// every cue after that is silent. Filled by `Game::log_swing` only while a
/// `TacticalBattle` is open, so the group model is never heard twice.
#[derive(Resource, Default)]
pub struct SwingCueQueue {
    cues: Vec<SwingOutcome>,
}

impl SwingCueQueue {
    pub(crate) fn push(&mut self, outcome: SwingOutcome) {
        self.cues.push(outcome);
        if self.cues.len() > EFFECT_QUEUE_CAP {
            let excess = self.cues.len() - EFFECT_QUEUE_CAP;
            self.cues.drain(0..excess);
        }
    }

    pub fn take(&mut self) -> Vec<SwingOutcome> {
        std::mem::take(&mut self.cues)
    }
}

#[derive(Resource, Default)]
pub struct GameOver {
    pub reason: Option<String>,
}

/// Feats this run has performed that an achievement might care about but no
/// counter can be polled for. Today that is exactly one thing: bosses that
/// actually died.
///
/// A **per-tick drain queue**, not an accumulator. `Game::award_loot` pushes
/// a species id and does nothing else — no achievement lookup, no reward, no
/// profile write — and `game::achievements::achievement_system` drains it in
/// the same tick, unconditionally, earned or not. So there is still exactly
/// one place that decides what has been earned, and the kill site cannot
/// drift from it. Forget the drain and one kill re-earns forever.
///
/// **Not saved**, and that is only sound because every authored boss trigger
/// names a single species: the trigger is satisfied by the kill itself, and
/// the thing that accumulates is `achievements::Profile`, which is written to
/// disk the moment a rung is earned. A "kill N bosses in one run" trigger
/// would need real saved run state and a `SAVE_FORMAT_VERSION` bump — it is
/// not the small addition it looks like.
#[derive(Resource, Default)]
pub struct RunFeats {
    pub bosses_defeated: Vec<String>,
    /// The species id of every creature killed this tick, for a contract's
    /// `Objective::Terminate`. Written beside `bosses_defeated` in `award_loot`,
    /// so the two records cannot drift about what counts as a kill.
    ///
    /// A **separate field**, drained by `game::contracts::contract_system`
    /// and by nothing else. Each field having exactly one drainer is what
    /// removes any ordering dependency between the two systems: both are
    /// registered unchained, and a shared queue would silently make that
    /// unsound the moment one ate the other's events.
    pub kills: Vec<String>,
    /// Every `contracts::Deed` the player performed this tick, for a
    /// contract's `Objective::Perform`.
    ///
    /// A **third field**, not a widening of `kills`, for the reason the
    /// second one exists: each field having exactly one drainer is what
    /// removes any ordering dependency between the systems that read them,
    /// and a shared queue would make that unsound the moment one ate the
    /// other's events. This one's single drainer is
    /// `game::contracts::contract_system`.
    pub deeds: Vec<crate::contracts::Deed>,
}

/// The player's state the instant a level-up began, for the level-up
/// summary page to read back against their state now — see
/// `Game::take_level_up_report`.
///
/// `combatant` is the resolved `battle::Combatant` `combatant_profile`
/// built at that moment (the attacker side of the player's own swing, its
/// `evasion` field serving the defender side too — see
/// `Game::snapshot_player`), stored rather than re-derived at the old
/// level: a re-derivation would be a second copy of `combatant_profile`
/// with a level parameter, and the copy is what drifts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LevelSnapshot {
    pub level: u32,
    pub max_hp: i32,
    pub mitigation: i32,
    pub perk_points: u32,
    pub stat_points: u32,
    pub combatant: Combatant,
}

/// The level-up summary page's whole state machine: `None` until a level
/// lands, holding the "before" snapshot until `Game::take_level_up_report`
/// drains it.
///
/// **Not saved**, `RunFeats`' precedent: quitting between the level-up and
/// the page loses the page, never the level itself — `Experience` and
/// `Stats` already carry the real gain to disk. Inserted at both `Game`
/// constructors anyway, `PowerGrid`'s reason, so a reader that runs before
/// the first tick finds an empty resource rather than a missing one.
#[derive(Resource, Default)]
pub struct PendingLevelUp(pub Option<LevelSnapshot>);

/// Present from the player's step onto the Basin Exit until the frontend
/// answers with `Game::escape_basin` or ignores it (`take_basin_exit_prompt`
/// removes it). **Not saved**, `PendingLevelUp`'s reason, and inserted on
/// demand rather than at the constructors, `HandCraft`'s way: a resource
/// registered at construction shifts every `ComponentId` after it and with
/// them query iteration order.
#[derive(Resource)]
pub struct PendingBasinExit;

/// The hand-compile the player is currently standing over — the item, how
/// much of the batch is left, and how far into the unit in flight they are.
///
/// **Not saved**, on `RunFeats`' precedent above, and sound for a different
/// reason: `Mode::Compiling` is a blocking screen with exactly two exits and
/// no save inside it, so a resource that only exists between them cannot
/// outlive a session. It is inserted by `Game::begin_hand_craft` and removed
/// by `Game::abort_hand_craft`, rather than living at both constructors, so
/// a run that never compiles by hand carries nothing.
#[derive(Resource)]
pub struct HandCraft {
    pub item: crate::items::ItemId,
    /// Batch size, for the screen's `unit / units`.
    pub units: u32,
    /// Units still owed, the one in flight included.
    pub remaining: u32,
    /// Ticks spent inside the unit in flight.
    pub ticks_done: u32,
    /// Whether the unit in flight has had its ingredients taken — what an
    /// abort refunds. Set at the unit's start, cleared when it is granted.
    pub spent: bool,
    /// Units already granted, so the batch is announced once with the
    /// number that actually came out of it.
    pub completed: u32,
    pub careful: bool,
    /// The floor a gear copy off this batch rolls from, or `None` for
    /// anything that stacks in `Inventory` and so spends no quality draw.
    ///
    /// Resolved once, in `Game::begin_hand_craft`, because a `CraftOrder`
    /// is the batch's and not the unit's — `careful` already is — and
    /// because that is the one call that has the recipe in hand.
    pub quality_floor: Option<u8>,
}

/// What `Game::advance_hand_craft` reports back: enough to draw the bar
/// without the screen knowing anything about how the loop is driven.
///
/// `ticks_total` is `Game::hand_craft_ticks`' own answer rather than a
/// second multiplication of the constant, so the figure on screen and the
/// time the loop spends cannot disagree.
#[derive(Clone, Debug)]
pub struct HandCraftProgress {
    pub item: crate::items::ItemId,
    /// 1-based: which unit of the batch is in flight, or the last one once
    /// `finished`.
    pub unit: u32,
    pub units: u32,
    pub ticks_done: u32,
    pub ticks_total: u32,
    /// The batch is over — completed, aborted or interrupted — and the
    /// resource is gone.
    pub finished: bool,
}

/// Which ground conditions this **session** has already described.
///
/// Not saved, on `RunFeats`' precedent above: a reload re-announces a
/// condition's description, and that is cheaper than a save field for
/// flavour text nothing else depends on.
#[derive(Resource, Default)]
pub struct SeenConditions(pub Vec<crate::environment::GroundCondition>);

/// This tick's answer to "what does the base supply, what do its machines
/// draw, and which of them lost the cut" — `game::base::power::ledger`'s
/// result, parked where the systems downstream of it can read it.
///
/// A **per-tick derived cache**, rewritten from scratch by
/// `systems::power_grid_system` at the head of the base chain and read by the
/// three systems behind it. Nothing else recomputes the rule: `ledger` is the
/// single expression of "is this machine dark", and this resource is how the
/// one call it gets per tick reaches its readers.
///
/// **Not saved**, and that is sound because there is nothing in it a load
/// could get wrong: every field is a pure function of the structures standing
/// on the map, which the save does restore, so the first tick after a load
/// recomputes it exactly. Saving it would be storing an answer next to its
/// own question. `MachineStatus` is left out of the save for the same reason
/// and lands back on its `Running` default, so a base that loads over
/// capacity announces itself dark once — which is information the player
/// wants.
///
/// Inserted at both `Game` constructors anyway, the way `RunFeats` is, so a
/// reader that runs before the first tick — the base pane's grid header
/// (Task 5) draws on the frame a load finishes — sees an empty grid rather
/// than a missing resource.
#[derive(Resource, Default)]
pub struct PowerGrid {
    pub supply: u32,
    pub draw: u32,
    pub dark: std::collections::HashSet<Entity>,
}

impl PowerGrid {
    /// Whether `machine` lost this tick's cut. The one question the three
    /// base systems ask of the grid — asked through a method rather than by
    /// reaching into `dark` so no caller is tempted to re-derive the rule
    /// from `supply` and `draw`, which are the base-wide totals and cannot
    /// answer it.
    pub fn is_dark(&self, machine: Entity) -> bool {
        self.dark.contains(&machine)
    }
}

/// One contract the run has taken on, and how far along it is.
///
/// Holds the **whole resolved `ContractDef`**, not an id plus parameters, for
/// the argument `EquippedItem` stores an entire `GearCopy`: forgetting a
/// property must not be expressible, and a contract file edited or deleted
/// mid-run must not strand or silently rewrite one already accepted. A save
/// naming a contract whose file is gone still finishes and still pays.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ActiveContract {
    pub def: crate::contracts::ContractDef,
    /// Counted against `Objective::target()`. Written by
    /// `game::contracts::contract_system` and, for a `Deliver`, by
    /// `Game::deliver_to_contract` — nothing else raises it.
    pub progress: u32,
    pub accepted_tick: u64,
    /// Which town posted it, or `None` for the run's own Broker. The whole
    /// vocabulary of Phase 5: it is what decides where the job may be
    /// delivered, whose standing its completion moves, and whose board it
    /// counts against. Additive behind `#[serde(default)]`, so no
    /// `SAVE_FORMAT_VERSION` bump — a save written before towns posted work
    /// loads every held contract as the Broker's, which is what it was.
    #[serde(default)]
    pub issuer: Option<crate::settlements::SettlementKey>,
}

/// What the run is holding and what it has finished.
///
/// Saved, unlike `RunFeats` — this *is* the accumulator that a per-tick drain
/// queue feeds. `done` is what keeps a finished non-repeatable contract off
/// the board for the rest of the run.
#[derive(Resource, Default)]
pub struct ActiveContracts {
    pub active: Vec<ActiveContract>,
    pub done: Vec<crate::contracts::ContractId>,
    /// Rolled bounty ids the quarry got away from, so a failed bounty is not
    /// re-offered by the same epoch's board. Pruned to the current epoch's
    /// roll whenever the board is read, so it never outgrows one entry.
    pub failed: Vec<crate::contracts::ContractId>,
}

/// What the base has been told to hold, front-first.
///
/// One order at a time, worked to completion, then the next — splitting
/// staff across several live orders makes it impossible to read why a
/// machine is idle. An order that has become unfillable is *skipped*
/// rather than blocking the queue behind it, and stays listed so the
/// status screen can say which machine went missing.
#[derive(Resource, Default)]
pub struct WorkOrders(pub Vec<crate::game::base::work_orders::WorkOrder>);

/// How many posts the queue asked for last tick, against how many staff the
/// base had to fill them.
///
/// **Cached rather than derived on demand**, for `Platform`'s radius reason:
/// both figures live inside `schedule_base_labour`, which is `&mut self` and
/// has side effects — `settle_orders` drops a completed order and announces
/// a stall — so a screen cannot ask for them by calling it. It is written
/// once a tick, after the matching, and read from `&self`.
///
/// Not saved: it is rewritten on the next tick either way, and a figure
/// restored from a save would describe a base that has since changed.
#[derive(Resource, Default, Clone, Debug)]
pub struct LabourDemand {
    /// Posts the queue, the standing jobs and the dig plan asked for
    /// together — what the scheduler wanted, whether or not it found a body
    /// for each.
    pub wanted: usize,
    pub staff: usize,
    /// The wants the matching found no body for, under the column that
    /// admits each. Short of bodies and short of *eligible* bodies land here
    /// alike — this is what a restriction that leaves work undone looks like
    /// on the Base staff screen.
    pub unworked: std::collections::BTreeMap<crate::duties::Duty, usize>,
}

impl LabourDemand {
    /// How many bodies short the base is, and the one definition of it — the
    /// screen draws its header off this rather than subtracting the two
    /// fields itself.
    pub fn shortfall(&self) -> usize {
        self.wanted.saturating_sub(self.staff)
    }
}

/// Achievements earned since the last time anyone wrote `profile.ron`.
///
/// The engine decides what has been earned and app-core owns the path, so
/// this is the handoff between them: `achievement_system` pushes, app-core
/// drains after each tick and writes. It accumulates rather than being
/// per-tick like `RunFeats`, because a failed or skipped drain must not lose
/// the earn.
///
/// **Two reasons the profile can be dirty, one resource.** An FTUE opt-out
/// or guidance switch change is flagged beside `earned` rather than getting
/// a second resource of its own — two resources meaning "the profile
/// changed" is two things app-core has to remember to drain, and the one
/// that drifts is the one nobody runs.
#[derive(Resource, Default)]
pub struct PendingProfileWrites {
    pub earned: Vec<crate::achievements::AchievementId>,
    /// The FTUE opt-outs or switch changed.
    pub ftue: bool,
}

impl PendingProfileWrites {
    pub fn is_empty(&self) -> bool {
        self.earned.is_empty() && !self.ftue
    }
}

/// Notifications waiting to take the screen, oldest first.
///
/// A **session-only queue**, `RunFeats`' precedent and for a stronger
/// reason: a notification is news about a moment, and a player reloading has
/// already left the moment. Nothing here is saved, so `SAVE_FORMAT_VERSION`
/// is untouched.
///
/// It holds **resolved** `Notification` values rather than ids —
/// `ActiveContract`'s rule and `Sortie`'s — so a `.ron` file edited or
/// deleted between the push and the draw cannot strand or silently rewrite
/// something already queued.
///
/// `Game::notify` is the only thing that pushes and `Game::take_notification`
/// the only thing that pops. A frontend that draws none must still call the
/// drain or the queue grows for the life of the run, which is
/// `take_effects`' contract.
#[derive(Resource, Default)]
pub struct Notifications {
    pending: std::collections::VecDeque<crate::notifications::Notification>,
}

impl Notifications {
    pub fn push(&mut self, notification: crate::notifications::Notification) {
        self.pending.push_back(notification);
    }

    pub fn pop(&mut self) -> Option<crate::notifications::Notification> {
        self.pending.pop_front()
    }

    /// Drops every queued notice filed under `slug` — "don't show again"
    /// reaches the ones already waiting, not only the next queue-in.
    pub fn retain_unsilenced(&mut self, slug: &str) {
        self.pending.retain(|n| n.silence_key != Some(slug));
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

/// Battle records waiting for app-core to write them out, and the one bool
/// that decides whether any are built at all.
///
/// The `PendingProfileWrites` shape: the engine knows what happened, app-core
/// owns the path and does the IO. Deliberately **not saved** — this is dev
/// output, not run state, so `SAVE_FORMAT_VERSION` is untouched.
///
/// `on` is set once at startup from `FERAL_DEV_LOG` and never read from the
/// environment again; `Game::record` tests it before doing anything else.
#[derive(Resource, Default)]
pub struct BattleTelemetry {
    pub on: bool,
    pub(crate) records: Vec<crate::telemetry::Record>,
    /// The fight the emission seams are currently tagging records with.
    pub(crate) fight: u64,
    /// Counts up within the process, so many fights in one session separate
    /// cleanly in the file.
    pub(crate) next_fight: u64,
}

/// The single player-controlled entity. Kept as a resource (rather than
/// re-queried with a `With<Player>` filter each time) since lookups happen
/// on almost every action.
#[derive(Resource, Clone, Copy)]
pub struct PlayerEntity(pub Entity);

/// The single `components::BaseAnchor` entity. Kept as a resource for the
/// same reason `PlayerEntity` is: `Game::anchor_position` is `&self` and
/// reads far more often than the anchor moves, so a cached handle is what
/// lets it look the position up without a `World`-mutating query.
#[derive(Resource, Clone, Copy)]
pub struct AnchorEntity(pub Entity);

/// The stack lair a fight was roused from: which frame it is, and the
/// program the lair was built around.
///
/// Recorded by `Game::rouse_lair` as the fight opens rather than derived at
/// teardown, because the two moments are not the same one and a Forgiving
/// reboot can land between them: the guardian falls, its escort flatlines
/// the player, and `difficulty::death_handling_system` surfaces the party
/// inside the trailing `tick` — so by the time the fight ends there is no
/// `Locale::Stack` left to read a frame off, and the stack would survive
/// with a cleared lair as a dud the player could re-enter forever.
///
/// **Naming the guardian is what keeps an escort's death out of it.**
/// `Game::award_loot` fires for every hostile in the game that goes down,
/// and past the first frame most of a lair's pack is escort rather than
/// guardian (`spawn_pack`). A lair spent by "something died while the party
/// stood on it" was spent by cutting one escort down and jacking out, which
/// collapsed the whole stack with the guardian still standing in it.
#[derive(Clone, Copy)]
pub(crate) struct LairFight {
    /// The frame the lair is in — `Game::collapse_stack` needs its entrance,
    /// and `FrameMemory` is keyed by that and the depth.
    pub(crate) pos: crate::game::stack::StackPos,
    /// The program the lair was built around: the biome's boss, or the
    /// toughest ordinary program where it fields none (`pick_lair_species`).
    pub(crate) guardian: Entity,
}

/// Active turn-based encounter between the player's party and one or more
/// wild species groups (see `battle::EnemyGroup`), partitioned out of the
/// pack `Game::gather_pack` collected. Groups 0 and 1 are engaged and can
/// melee; anything further back needs a move flagged `ranged` to reach the
/// party. Removing this resource ends the battle.
#[derive(Resource)]
pub struct BattleState {
    pub player: Entity,
    pub groups: Vec<EnemyGroup>,
    pub round: u32,
    /// This round's chosen action per party slot — index 0 is the player,
    /// 1.. are party members in roster order. `None` means "not yet
    /// chosen"; a round resolves only once every slot is `Some`.
    pub planned: Vec<Option<BattleAction>>,
    pub finished: bool,
    pub player_won: bool,
    /// How many decompiles have already been attempted against each target,
    /// which `taming::capture_chance` reads to make each attempt raise the
    /// odds of the next one against that same program.
    ///
    /// It lives here, on the battle, rather than as a component on the
    /// creature or a saved resource, because that is exactly the lifetime
    /// the mechanic wants: removing this resource ends the battle and takes
    /// the counter with it, so a program the party fled from is met fresh
    /// and no teardown code has to remember to clear anything. Battles are
    /// never serialised, so this needs no `SAVE_FORMAT_VERSION` bump.
    ///
    /// Keying by `Entity` is safe against `finish_member`'s mid-round
    /// despawns: an `Entity` carries a generation, so a recycled index is a
    /// different `Entity` and a stale key can never alias a live target.
    pub decompile_attempts: HashMap<Entity, u32>,
    /// What the fight has paid out so far, held back until it ends — see
    /// `BattleRewards`.
    pub rewards: BattleRewards,
    /// The stack lair this fight was roused from, if it was one — see
    /// `LairFight`. `Game::end_battle` reads it back to decide whether the
    /// stack comes down on the way out.
    ///
    /// Same lifetime argument as `decompile_attempts` and `rewards`, and the
    /// same payoff: battles are never serialised, so this needs no
    /// `SAVE_FORMAT_VERSION` bump.
    pub(crate) lair: Option<LairFight>,
    /// Each group's members as they stood when this round's plan was made,
    /// in the order the plan indexes them.
    ///
    /// A `BattleAction::Attack { group }` stores a plain index, but an
    /// emptied group is dropped from `groups` mid-round (`remove_member`),
    /// re-lettering everything behind it — so by the time a slower party
    /// member acts, the index it planned against may name a *different*
    /// group. This is what lets `Game::retarget` answer the question the
    /// plan actually asked: it looks up the member set the player aimed at
    /// and finds where that group is standing now, or `None` if it has
    /// fallen. Members only ever leave a group, so any survivor identifies
    /// it.
    ///
    /// Refreshed at the top of every round rather than tracked
    /// incrementally: derived from the live groups, it cannot drift out of
    /// step with them. Same lifetime argument as `decompile_attempts` —
    /// battles are never serialised, so this needs no `SAVE_FORMAT_VERSION`
    /// bump.
    pub round_targets: Vec<Vec<Entity>>,
    /// Whether the hostiles outweighed the party at the opening round, by
    /// summed `Stats::power()`.
    ///
    /// **A snapshot, because the question is unanswerable later.** It is what
    /// `Game::form_victory_memories` reads to decide whether a win was
    /// `hard_won`, and by the time a fight is won its hostiles are dead by
    /// definition — there is nothing left at teardown to weigh. Taken in
    /// `begin_battle`, so `arena`'s authored compositions are judged by the
    /// same rule the world's packs are.
    ///
    /// It stores the **verdict** rather than the two sums: nothing else has a
    /// use for the figures, and a stored pair invites a second reader deriving
    /// its own threshold from them. Same lifetime argument as
    /// `decompile_attempts` and `lair` — battles are never serialised, so this
    /// needs no `SAVE_FORMAT_VERSION` bump.
    pub(crate) outmatched: bool,
    /// Whether the Dead Man's Switch has already fired this fight. Lives
    /// here, not on the player, so removing the resource ends the battle and
    /// resets it with no teardown; not saved, like the rest of the battle.
    pub(crate) dead_mans_switch_spent: bool,
}

/// A fight's payout, accumulated per kill and announced once, by
/// `Game::settle_rewards` at the top of `end_battle`.
///
/// **Only the announcement waits.** Every reward here has already been
/// granted by the time it is recorded: a level-up full-heals inside
/// `progression::add_xp` and the killing blow is usually the level, so
/// deferring the award itself would move fight outcomes and every arena and
/// `balance_sim` number with them. What this removes is a loot line and an
/// XP line landing between every pair of blows.
///
/// It is a field on each combat model's own resource — `BattleState` here,
/// `TacticalBattle` in `tactical` — for the lifetime `decompile_attempts`
/// wants and for the same two payoffs: battles are never serialised, so it
/// costs no `SAVE_FORMAT_VERSION` bump, and it is not a `Resource` of its
/// own, so it cannot shift bevy's query iteration order under an unrelated
/// test. `Game::fight_rewards_mut` is the one door onto whichever of the two
/// is holding the fight, and `Game::settle_rewards` takes it out before the
/// resource is dropped — which is what makes a win and a jack-out, in either
/// model, pay through one path.
#[derive(Default)]
pub struct BattleRewards {
    /// Every copy that dropped, merged by copy. Held in the order things
    /// fell and sorted by `settle_rewards` on the way out, so the same haul
    /// reads the same way however the kills happened to order it.
    ///
    /// `(GearCopy, u32)` is `BuybackLedger`'s shape and carries its argument:
    /// two copies that differ are not two of a thing, so an Overclocked
    /// weapon is tallied apart from a plain one rather than summed into it.
    /// A material is a `GearCopy::plain`, which is what lets salvage and gear
    /// share one row format.
    pub drops: Vec<(crate::items::GearCopy, u32)>,
    pub player: XpTally,
    /// Keyed by entity rather than by name: a companion that died winning the
    /// fight is still in `Party` when `settle_rewards` runs and is gone by
    /// the time `end_battle` returns, so the name is resolved at flush.
    pub companions: Vec<(Entity, XpTally)>,
    /// The most recent failed decompile, as the line the pane already showed.
    ///
    /// The odd one out here — nothing was granted, and what waits is the
    /// *only* copy rather than a tally of copies already announced. It is
    /// here anyway because the shape is the same one: a refusal repeats once
    /// per catalyst spent and is narration while the fight is on (the pane
    /// shows every kind), but `retain_outcomes_since_battle` keeps whole
    /// kinds, so six attempts left six near-identical refusals on the
    /// results screen. Only the newest still says anything — it is the one
    /// that knows whether the fraying has hit `DECOMPILE_ATTEMPT_BONUS_CAP`.
    ///
    /// The finished string rather than the attempt count, so the live line
    /// and the summary cannot word the same verdict differently. Cleared by
    /// a capture: the breach line is pushed live and survives the prune in
    /// place, so a refusal flushed afterwards would sit *below* it and read
    /// as a failure that came after the program was already yours.
    pub decompile_verdict: Option<String>,
}

/// Level-ups a bevy system earned for seated programs, waiting for `Game` to
/// place the points. `task_progress_system` has no `&mut Game`, and
/// `Game::apply_program_levels` needs one, so the gain is queued and
/// `Game::tick` drains it right after the schedule runs. Never saved: it is
/// empty at every tick boundary.
#[derive(Resource, Default)]
pub struct PendingProgramLevels(pub Vec<(Entity, crate::progression::LevelGain)>);

/// Skill levels earned at a work site: the program, the skill and the level it
/// reached. Collected by `game::base::skill_scale::work_tick`; the shell that
/// announces them drains it. Never saved.
#[derive(Resource, Default)]
pub struct PendingSkillLevels(pub Vec<(Entity, crate::skills::Skill, u32)>);

/// One fighter's experience over a whole fight.
///
/// The deltas sum because `progression::LevelGain::stat_rows` recovers each
/// row's "before" by subtracting the delta from the stats as they stand *now*
/// — hand it the whole fight's delta and it reports the whole fight's range,
/// with nothing snapshotted at the start of the battle.
#[derive(Clone, Default)]
pub struct XpTally {
    pub xp: u32,
    pub gain: crate::progression::LevelGain,
    /// Perk Points are the player's alone, and nothing `add_xp` computes -
    /// see `Game::award_player_xp`. `stat_points` mirrors `gain.stat_points`
    /// for the player, so a tally row can name what was banked.
    pub perk_points: u32,
    pub stat_points: u32,
}

impl XpTally {
    /// Folds one kill's experience into a fight's running total.
    pub fn absorb(&mut self, other: &XpTally) {
        self.xp += other.xp;
        self.gain.absorb(other.gain);
        self.perk_points += other.perk_points;
        self.stat_points += other.stat_points;
    }

    pub fn is_empty(&self) -> bool {
        self.xp == 0 && self.gain.levels == 0
    }
}

/// What the battle roster looked like at one point in the current round's
/// narration — see `BattleTimeline`.
pub struct RosterFrame {
    /// `Game::battle_log().len()` when this was taken. A count rather than
    /// an index, because the trailing `tick` in `battle_resolve_round` lets
    /// background systems push lines nothing took a frame for; the lookup
    /// takes the last frame at or under the revealed count, so an unframed
    /// line simply holds the previous frame on screen.
    pub lines: usize,
    pub groups: Vec<crate::views::EnemyGroupView>,
    pub party: Vec<crate::views::PartySlotView>,
    /// Resolved when the frame is taken rather than at replay, so a body
    /// that dies or despawns later in the round still replays as it looked.
    pub portrait: Option<crate::views::PortraitView>,
}

/// The current round's roster, recorded once per narrated line.
///
/// `battle_resolve_round` resolves the whole round in one call while a
/// frontend scrolls the narration in over a second or two, so without this
/// every HP bar has already dropped to its end-of-round value before the
/// first line is legible. `Game::battle_view_at` reads it to answer what
/// the roster looked like when a given line landed.
///
/// It stores *rendered rows* rather than entities and HP numbers, because
/// two things about a round are not recoverable from a dead entity:
/// `finish_member` despawns a victim mid-round, and a group emptied
/// mid-round is dropped from `BattleState::groups`, which re-letters every
/// group behind it. Rows make deaths, counts, letters and decompile odds
/// all rewind together for free.
///
/// Transient presentation state, deliberately not saved — the same
/// category as app-core's reveal counter. A loaded game resumes with an
/// empty timeline, which reads as "nothing pending" rather than as a
/// rewind to somewhere the round never was.
#[derive(Resource, Default)]
pub struct BattleTimeline {
    pub frames: Vec<RosterFrame>,
    /// The whole roster as the fight ended, so the battle screen can keep
    /// drawing itself while the results scroll into its own log pane.
    /// `None` before the first fight of a run.
    ///
    /// Captured at the top of `end_battle`, before `dissolve_tamed_program`
    /// drops the dead out of `Party` and despawns them — a companion that
    /// died winning the fight is the single thing the screen most needs to
    /// say, and one line later there is nothing left to read it off.
    ///
    /// The hostile half comes out **empty on a win**, because
    /// `finish_member` only calls `end_battle` once `remove_member` has
    /// emptied the last group. That is the intended reading: the pane
    /// clearing is what winning looks like. A jack-out leaves it populated,
    /// which is equally the point — you can see what you ran from.
    pub closing: Option<ClosingRoster>,
    /// The body whose turn is being narrated, so every line of that turn —
    /// a swing, a stall, an ability's follow-ups — frames the same
    /// portrait. Set and cleared by the initiative loops; `None` between
    /// turns.
    pub acting: Option<Entity>,
}

/// The battle screen's state at the moment a fight ended — see
/// `BattleTimeline::closing`.
pub struct ClosingRoster {
    pub groups: Vec<crate::views::EnemyGroupView>,
    pub party: Vec<crate::views::PartySlotView>,
    pub round: u32,
    pub player_decompiler: i32,
    /// The battle map as the fight ended, when it was a tactical one — what
    /// the results popup is drawn over. `None` for a group fight, and
    /// rebuilt with the rest of the roster every fight, so a group fight
    /// after a tactical one cannot draw the old board.
    pub board: Option<crate::tactical::view::TacticalView>,
    /// The first in line as the fight ended — `None` on a win, for the
    /// reason the hostile half is empty then.
    pub portrait: Option<crate::views::PortraitView>,
}

impl BattleTimeline {
    /// The roster as of `revealed` narrated lines, or `None` when no frame
    /// covers that far back — an empty timeline, or a count of zero, which
    /// is the frame before the round header itself.
    pub fn frame_at(&self, revealed: usize) -> Option<&RosterFrame> {
        self.frames.iter().rev().find(|f| f.lines <= revealed)
    }
}

/// The player's active battle party: up to `MAX_PARTY_SIZE` tamed programs
/// that fight alongside them and can be commanded to attack during an
/// intrusion. Membership is mutually exclusive with an active cronjob
/// `Task` on the same entity — a program is either working a structure or
/// fighting beside the player, never both at once.
///
/// The order is the battle line and is mechanically meaningful: the player
/// is aggro slot 0 and members follow in this order, so a front member draws
/// more fire (see `battle::slot_aggro_weight`). `Game::move_party_member` is
/// the only thing that reorders it.
#[derive(Resource, Default, Clone)]
pub struct Party(pub Vec<Entity>);

/// Where the player has been standing in the field and for how many
/// consecutive ticks, so the Refit Bench can tell a stop from a walk past.
/// Not a save field: the wait is two ticks and a load restarts it harmlessly.
#[derive(Resource, Default, Clone, Debug)]
pub struct RefitStand {
    pub cell: Option<(i32, i32)>,
    pub ticks: u32,
    /// Whether the last tick mended a copy. The map's mark reads it, because
    /// after the tick that mends the last worn copy there is nothing left
    /// for `refit_bench_serving` to find.
    pub mended: bool,
}

/// The tamed program currently equipped as the player's weapon, if any.
///
/// Deliberately not a field on `components::Equipment`: that slot holds an
/// `EquippedItem` — an `ItemId` plus the level and fusion tier captured at
/// equip time — and an entity is none of those things. The bonus it lends
/// is computed live by `Game::wielded_stat_bonus` rather than baked into
/// the player's `Stats`, because a program can be sold, extracted, fused
/// away or killed, and a bonus welded in by an equip that can never be
/// matched by an unequip is permanent free stats with no record of where
/// they came from.
///
/// Read through `Game::wielded_program`, never directly: that accessor
/// drops an entity that no longer exists, which is what makes every
/// destruction path correct without knowing this feature exists.
#[derive(Resource, Default, Clone)]
pub struct WieldedProgram(pub Option<Entity>);

/// Which way along the battle line `Game::move_party_member` shifts a
/// member — toward the player (`Forward`, drawing more fire) or away from
/// them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotShift {
    Forward,
    Back,
}

/// What each trading post has bought off the player and will sell back to
/// them — see `Game::buyback_options` and `Game::buy_back`.
///
/// Keyed by `(structure kind, tile)` rather than by `Entity` because a shelf
/// has to outlive the building standing on it: a raid that levels the Market
/// must not erase what the player sold it, and the tile is the only identity
/// a rebuilt structure shares with the one it replaced. Rebuilding on the
/// same footprint therefore reopens the same store, and two Markets in one
/// zone keep separate shelves. The kind is part of the key so a different
/// structure raised on a dead trader's tile inherits nothing.
///
/// Entries for tiles that no longer hold a trader are kept, not pruned —
/// that is the whole point — and are bounded by the tiles built on in one
/// zone before `Game::enter_next_zone` clears the lot.
///
/// `BTreeMap` rather than `HashMap` so save bytes don't depend on hash
/// order; the inner `Vec` stays in insertion order, which is player-driven
/// and gives the trade screen a stable row order.
///
/// A shelf row is `(copy, qty)`, keyed on the whole `items::GearCopy` and
/// not on the item. That is not decoration: a shelf keyed on the item alone
/// would hand a mis-sold T3 back as an ordinary copy and silently delete
/// eight base copies of work — and now that a copy also carries a rare tier,
/// it would hand back an ordinary Arc Lance for the Bare-Metal one that was
/// just sold by mistake. The unit price is deliberately the same at every
/// tier (`Game::item_value` is untouched), so being able to buy the *same
/// copy* back is the only thing that makes a mis-sale recoverable.
/// See `components::GearCopies`.
#[derive(Resource, Default, Clone)]
pub struct BuybackLedger(pub BTreeMap<ShelfKey, Vec<(GearCopy, u32)>>);

/// Which of the visiting caravan's own rows it has already sold.
///
/// **Keyed by visit index, which is what makes it self-clearing.** When the
/// schedule's index moves on, `visit` no longer matches and the set reads as
/// empty — so there is no reset call anywhere and no way for a stale entry to
/// make next month's trader arrive already sold out.
///
/// Deliberately **not** a `BuybackLedger`: what the player sells a caravan is
/// gone, exactly as at a Stack market. A trader that would sell it back is a
/// shop the party can walk to, and a caravan's whole shape is that it cannot
/// be walked back to.
///
/// Survives a breach, along with the wagon it remembers. It was wiped by
/// name in `Game::enter_next_zone` while a breach rebuilt the world, since
/// a caravan's journey is defined against an anchor tile in a sector that
/// was about to stop existing — the sector does not stop existing now.
#[derive(Resource, Default, Clone, Debug, PartialEq, Eq)]
pub struct CaravanMemory {
    /// The visit this memory is about, or `None` before any trader has been
    /// walked in this sector.
    ///
    /// An `Option` rather than a bare `u64` because it carries **two** facts
    /// and zero is a real visit index: which visit `bought` belongs to, and
    /// that this visit has already been walked at all. The second is what
    /// stops a trader that gave up on the way in from being spawned again on
    /// the next tick, and again for the rest of its window.
    pub visit: Option<u64>,
    pub bought: BTreeSet<usize>,
}

/// Which shelf: the trader's kind and the tile it stands on — see
/// `BuybackLedger` for why those two and not an `Entity`.
pub type ShelfKey = (StructureId, (i32, i32));

/// Which zone sector the player is currently breached into. Starts at 1
/// (the sector the run begins in); breaching a zone portal increments it.
/// Deeper zones regenerate their terrain from a different seed and spawn
/// wild programs with stats scaled by `stat_multiplier` — there's no way
/// back down once you've breached forward.
#[derive(Resource, Clone, Copy, Serialize, Deserialize)]
pub struct ZoneLevel(pub u32);

impl Default for ZoneLevel {
    fn default() -> Self {
        ZoneLevel(1)
    }
}

impl ZoneLevel {
    /// Flat stat multiplier applied to wild programs spawned in this zone:
    /// rises by `ZONE_STAT_STEP` per zone level (level 1 = x1, level 2 = x2,
    /// level 3 = x3, ...).
    ///
    /// **Linear, and that is the whole of what keeps a deep zone reachable.**
    /// It used to double. The player's own offence rises by `ATK_PER_LEVEL`
    /// per level and a flat point or two per item, so a doubling enemy curve
    /// is a geometric quantity racing a linear one — a race the geometric
    /// side always eventually wins, whatever the coefficients. Damage is
    /// a positive expected value against any mitigation, so "eventually wins"
    /// means every swing lands on the floor and no amount of levelling, gear
    /// or roster moves it. Measured before the change: a zone-3 Stack
    /// guardian was unbeatable at level 90 in the best gear in the game.
    ///
    /// Linear does not remove difficulty, it makes it *fundable*: the levels
    /// needed to keep pace then grow by a roughly constant amount per zone
    /// forever, instead of doubling per zone until no reachable level is
    /// enough. `GEAR_LEVEL_STEP` is matched to this for the same reason it
    /// was matched to the old base.
    pub fn stat_multiplier(self) -> i32 {
        1 + crate::tuning::ZONE_STAT_STEP * (self.0 as i32 - 1)
    }

    /// `stat` moved from tier `from` to `from + 1` — the step
    /// `Game::refactor_companion`'s zone bump applies.
    ///
    /// Applies the step rather than returning it, because on a linear curve
    /// the step is a *ratio* (tier 2 to 3 is 3/2) and an `i32` multiplier
    /// cannot hold one: it truncated to 1, silently making a Recompile
    /// Kernel's zone bump a no-op from tier 2 up. Multiplying before
    /// dividing keeps the arithmetic exact without reaching for a float.
    ///
    /// Derived from `stat_multiplier` rather than reaching for
    /// `ZONE_STAT_STEP` directly, because "one zone tier" has to keep
    /// meaning the same thing on both sides. A Recompile Kernel is sold to
    /// the player as catching a companion up with the ground the spawner
    /// scales to, so a bump that kept its own copy of the curve would be
    /// paying for a tier the spawner no longer grants.
    pub fn raised_a_tier(stat: i32, from: u32) -> i32 {
        stat * ZoneLevel(from + 1).stat_multiplier() / ZoneLevel(from).stat_multiplier()
    }
}

/// Which of the two spaces the player is standing in — the field, or down
/// inside the Stack — and where in it. The base is on the field (ADR 0032).
///
/// The Stack coordinates live *here* rather than on the player's
/// `Position` component, and that is the load-bearing decision of the whole
/// Stack layer. `Position` is the shared coordinate space that structures,
/// wild programs, nests, cronjob targets, raid pathing, the build radius and
/// `Game::view_entities` all live in. Moving the player into Stack
/// coordinates through it would put them on a surface tile that means
/// something else entirely, and every one of those systems would quietly
/// misbehave.
///
/// So while underground the player's `Position` stays pinned to `entrance`
/// — the surface tile they walked in through. Nothing on the surface has to
/// know the Stack exists, and the consequences are the right ones for
/// free: the base is where it was left, cronjobs keep paying out, and a raid
/// can land while the player is four frames down.
///
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Locale {
    #[default]
    Surface,
    Stack {
        /// 1 at the first frame below the surface, counting up as you
        /// descend. Part of the `stack::FrameSpec` the frame regenerates
        /// from.
        depth: u32,
        /// How many frames this stack runs before it bottoms out. Carried
        /// rather than recomputed from `entrance` because it is also part
        /// of the frame spec — the bottom frame is generated without a way
        /// down — and a stack that changed length underneath the party
        /// would strand them.
        frames: u32,
        x: i32,
        y: i32,
        facing: Dir,
        /// The surface tile of the entrance walked in through — where the
        /// player's `Position` is pinned, and where they pop out on
        /// climbing back up from depth 1.
        entrance: (i32, i32),
    },
}

/// How loud the party has been in the stack they are currently in.
///
/// A resource rather than a field on the `Locale::Stack` variant, which is
/// where it looks like it belongs. `Game::descend_to` and `Game::ascend_to`
/// each *construct* a fresh variant rather than mutating the live one, so a
/// field there would be silently zeroed on every frame change — exactly when
/// Trace is supposed to be accumulating. As a resource it survives frame
/// changes for free and resets in one place, `Game::clear_stack`, which is
/// already the single door out of the Stack that even `use_symlink` goes
/// through rather than around.
///
/// `u32` rather than a float: bands compare exactly, save bytes are exact,
/// and a long dive accumulates no rounding error.
///
/// Saved. Without persistence, saving mid-dive would be a free Trace reset.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trace(pub u32);

/// How close the base is to its next GC Entropy Sweep.
///
/// **A clock and not a coin.** The sweep this meter fires used to be a
/// `random_bool` every tick, which made raids frequent, evenly distributed
/// and completely unanticipatable — the player could neither prepare for one
/// nor tell a quiet stretch from a lucky one. Pressure accrues instead, so a
/// sweep can be *seen coming*, and preparing for it is the whole feature.
///
/// `next_at` is an `Option` rather than a `u32` with a zero sentinel, for
/// `BattleCell::movement_cost`'s reason: `None` is "no threshold has been
/// drawn yet" and is a different state from any number. It is drawn lazily,
/// on the first tick that accrues, so `Game::new` spends no `GameRng` draw
/// on a meter most of whose runs never reach sector 2 — and cleared on every
/// sweep, so each interval is jittered independently.
///
/// `warned` latches the approach line for one cycle. Without it the warning
/// is a per-tick read of the same inequality and fires twice a second.
///
/// Saved. Without persistence, saving before a sweep and reloading would be
/// a free reset — `Trace`'s exploit one subsystem over.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaidPressure {
    pub level: u32,
    pub next_at: Option<u32>,
    pub warned: bool,
}

/// How close the base is to its next siege — `RaidPressure`'s shape, built
/// the same way and for the same reason, and deliberately **not** that
/// resource: a siege is a separate event with its own clock, so a sweep and
/// a siege can each be mid-interval at once without one resetting the
/// other. See `Game::siege_check` (`game/siege/clock.rs`).
///
/// `next_at` is drawn lazily on the first tick that accrues, for
/// `RaidPressure::next_at`'s reason: `Game::new` spends no `GameRng` draw on
/// a meter most runs never reach sector 2 for.
///
/// `warned` latches the approach line for one interval, `RaidPressure`'s
/// reason: read fresh it is a per-tick inequality and fires twice a second.
///
/// Saved, `RaidPressure`'s reason: without persistence, saving in front of a
/// siege and reloading would be a free reset.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiegePressure {
    pub level: u32,
    pub next_at: Option<u32>,
    pub warned: bool,
}

/// A structure `Game::damage_structure` destroyed that has not been filed as
/// a rebuild yet. See `Game::file_ruins`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruin {
    pub kind: crate::structures::StructureId,
    pub x: i32,
    pub y: i32,
    /// What a wrecked machine was set to, so its rebuild stands set again:
    /// the player's own choice is restored, not made.
    pub recipe: Option<crate::items::ItemId>,
}

/// Wrecks waiting for the base to be quiet enough to file their rebuilds.
///
/// Recorded by `Game::damage_structure` and never by `remove_structure`: a
/// demolish is the player's choice and a wreck is a loss. Drained by
/// `Game::file_ruins` once no siege is running, so one call site serves
/// whatever ended the siege. Saved — a ruin recorded just before a save
/// would otherwise be a free replacement — and not part of the rebuild
/// itself, which is an ordinary `BuildSite`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ruins(pub Vec<Ruin>);

/// A dev override of whether the siege clock runs, set by
/// `Game::dev_set_sieges`. Never saved and never inserted by `Game::new` or
/// `load`: absent means "ask `FERAL_DEV_NO_SIEGES`", so inserting it eagerly
/// would also turn the environment switch off for a bench that never asked.
#[derive(Resource, Clone, Copy, Debug)]
pub struct DevSieges(pub bool);

/// A dev toggle: while `true`, a build costs no materials and stands the
/// moment it is placed (`Game::dev_set_free_build`). Never saved and never
/// inserted by `Game::new` or `load` — a captured save must not carry it —
/// so absent means off.
#[derive(Resource, Clone, Copy, Debug)]
pub struct DevFreeBuild(pub bool);

/// The next `components::ProgramId` to hand out. Advanced by
/// `Game::roster_parts`, which is the only thing that mints one.
///
/// **No `Default`.** A derived default of `0` would hand the first program
/// the unassigned sentinel, which is the one value that must never belong to
/// a real program — `START` is 1 and `Game::new` inserts it explicitly.
///
/// Saved, because an id that is reused after a reload names two different
/// programs. `Game::load` sets it past the highest id in the file rather
/// than trusting the saved counter alone: a hand-edited or savetool-packed
/// save can carry ids the counter has never seen.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct NextProgramId(pub u32);

impl NextProgramId {
    pub const START: NextProgramId = NextProgramId(1);
}

/// How many times the party has been goaded into speech (`Game::taunt`),
/// which is what picks the next line so repeated presses cycle rather than
/// repeat.
///
/// **A counter and not a `GameRng` draw**, deliberately: a cosmetic key a
/// player might press twenty times in a fight is the worst possible place
/// to advance the shared stream, since every later roll in the run would
/// shift with it.
///
/// **Not saved, and not inserted by either constructor** — `Game::taunt`
/// defaults it in place, the way `ProfileRewardsPaid` exists only once
/// something has happened. A resource is persisted by being an explicit
/// field in `save/`, so leaving it out of that struct is the whole of
/// what keeps it transient, and there is nothing here for a
/// `SAVE_FORMAT_VERSION` bump to be about.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub struct TauntCount(pub u32);

/// The four named readings of `Trace`, and the only form the player ever
/// sees it in — a threat readout rather than a progress bar, since a visible
/// integer invites playing to the threshold instead of to the risk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceBand {
    Quiet,
    Noticed,
    Traced,
    Hunted,
}

impl TraceBand {
    pub fn label(self) -> &'static str {
        match self {
            TraceBand::Quiet => "Quiet",
            TraceBand::Noticed => "Noticed",
            TraceBand::Traced => "Traced",
            TraceBand::Hunted => "Hunted",
        }
    }

    /// Indexes the per-band multiplier tables in `tuning` — `TRACE_*_MULT`
    /// are all `[_; 4]` in this order, so a band added here without a column
    /// added there is a compile error rather than a silent wrong lookup.
    pub(crate) fn index(self) -> usize {
        match self {
            TraceBand::Quiet => 0,
            TraceBand::Noticed => 1,
            TraceBand::Traced => 2,
            TraceBand::Hunted => 3,
        }
    }
}

/// Which frame of which stack a `FrameMemory` belongs to.
///
/// Keyed by the link's surface tile rather than by anything about the
/// frame, because that tile is what makes a stack itself — it is already
/// half of `stack::FrameSpec`. Two links in a sector therefore keep
/// separate maps of their separate depth-3s.
pub type FrameKey = ((i32, i32), u32);

/// What the party learned about one Stack frame by walking it.
///
/// This is the only Stack state that is saved rather than regenerated.
/// The frame itself is a pure function of its `stack::FrameSpec`, but what
/// the player has *seen* of it is not — that is the run's history, and
/// losing it on load would hand back a blank map of a frame already walked.
///
/// `BTreeSet` rather than `HashSet` so the encoded save bytes don't depend
/// on hash order.
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct FrameMemory {
    /// Every cell the party has had in view — see `view_cone`, which
    /// both this and the first-person view are filled from.
    pub seen: BTreeSet<(i32, i32)>,
    /// Cells whose cache has been emptied.
    pub looted: BTreeSet<(i32, i32)>,
    /// Sealed doors that have been opened, which stay open.
    pub opened: BTreeSet<(i32, i32)>,
    /// Whether this frame's lair has been cleared. Only ever true on the
    /// bottom frame of a stack, which is the only frame that has one.
    pub cleared: bool,
    /// Where the party was jumped. Kept for the map alone: a corridor that
    /// has cost you something is worth marking, and it is the one landmark
    /// the frame's own layout can't tell you about.
    pub fights: BTreeSet<(i32, i32)>,
    /// Breakpoints already jacked into. A used one has nothing left to show
    /// — the frame it maps is already mapped — so both views drop it back to
    /// plain floor, exactly as an emptied cache stops being advertised.
    ///
    /// A set rather than the `bool` `cleared` uses, even though
    /// `STACK_BREAKPOINTS_PER_FRAME` is 1: raising that constant is a
    /// plausible outcome of playtest, and a `bool` would silently spend every
    /// breakpoint in the frame the moment one was used.
    ///
    /// `#[serde(default)]` so the field-named RON that `dev-saves/`
    /// templates are written in keeps parsing without re-capture — the
    /// positional bincode save is what the version bump is for.
    #[serde(default)]
    pub jacked: BTreeSet<(i32, i32)>,
    /// Orphaned processes already adopted. The dead end they were sitting
    /// in has nothing left in it, so both views drop it back to plain
    /// floor — the same argument as `jacked` and `looted`.
    ///
    /// A set for the same reason `jacked` is one, and `#[serde(default)]`
    /// for the same reason too: the field-named RON that `dev-saves/`
    /// templates are written in keeps parsing without re-capture, and the
    /// positional bincode save is what the version bump is for.
    #[serde(default)]
    pub adopted: BTreeSet<(i32, i32)>,
    /// Rows of this frame's market that have already been bought, by their
    /// index in `Game::market_offers` — which is derived from the frame
    /// spec and so hands back the same shelf in the same order after a
    /// save and load.
    ///
    /// Keyed by index rather than by cell, unlike every set above, because
    /// a market is spent a row at a time: the frame has one stall and the
    /// question is which of its seven rows are gone. A market with every
    /// row bought reads as plain floor in both views, exactly as an emptied
    /// cache does, and that is the whole of what makes a trader down here
    /// ephemeral — see `Game::market_live`.
    ///
    /// `#[serde(default)]` so a save written before markets existed loads
    /// with an empty shelf history rather than needing a
    /// `SAVE_FORMAT_VERSION` bump: the payload is field-named RON, so an
    /// added field costs nothing.
    #[serde(default)]
    pub bought: BTreeSet<usize>,
}

/// Everything the party has learned about every Stack frame at this tier.
///
/// **Not** self-clearing: it is wiped by name in `Game::enter_next_zone`,
/// and the reason changed when the world became persistent. An entrance
/// used to be despawned at a breach, so a stale entry would draw the last
/// sector's walked corridors onto a fresh link that happened to land on a
/// matching tile. Entrances survive now — but `FrameSpec` folds in the
/// tier, so the frame behind a surviving entrance is re-carved, and every
/// record here describes a frame that no longer exists.
#[derive(Resource, Clone, Default, Debug, Serialize, Deserialize)]
pub struct StackMemory(pub BTreeMap<FrameKey, FrameMemory>);

/// The tier each Stack link was first entered at, keyed by the link's
/// surface tile.
///
/// Survives the `StackMemory` wipe in `Game::enter_next_zone` on purpose:
/// that wipe is what lets a link re-tier, and this is what exempts the
/// links the party has already walked. `Game::frame_spec` reads
/// `entered_tier.unwrap_or(zone)`, so a link never entered carves at the
/// current tier and an entered one keeps its maze. Keyed per link rather
/// than per frame, so a deeper frame first walked after a breach still
/// belongs to the stack the party entered.
#[derive(Resource, Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnteredTiers(pub BTreeMap<(i32, i32), u32>);

/// Which world chunks have had their wild population placed — see
/// `Game::ensure_local_population`. A chunk in here is one the sector has
/// already stocked; a chunk absent from it is ground nothing has ever lived
/// on, and will be stocked the first time the player comes within a chunk of
/// it.
///
/// This is what makes the wild population a property of *place* rather than
/// a record of where the player has stood. The map is unbounded and
/// generated a chunk at a time (see `world::WorldMap::ensure_chunk`), so
/// there is no finite area a one-time seed could cover; population has to
/// follow terrain and arrive on demand.
///
/// A `BTreeSet` rather than a `HashSet` for the reason `Stock` keys by
/// `BTreeMap`: this is serialized, and a hash set would make the save
/// encoding differ between runs holding identical state.
///
/// Wiped **by name** in `Game::enter_next_zone`, and that line is the
/// mechanism rather than a leftover: clearing the marks sends
/// `Game::ensure_local_population` back over ground it has already covered
/// to re-stock it at the new tier, which is the whole visible effect of a
/// breach now that the map is never rebuilt.
#[derive(Resource, Default, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PopulatedChunks(pub BTreeSet<(i32, i32)>);

/// Every surface chunk the party has been near, for the world map's fog.
///
/// **Stores only where the party walked; derived reveals are never
/// stored.** The base, each outpost and each route corridor are revealed by
/// the view from `Outposts` and `Routes`, which already own that state.
/// Unlike `PopulatedChunks` it is never wiped: a breach raises a tier and
/// does not rebuild the map, so ground already seen stays seen.
///
/// Written only by `Game::mark_explored_chunks`, on the surface.
#[derive(Resource, Default, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ExploredChunks(pub BTreeSet<(i32, i32)>);

/// One surface chunk's worth of remembered tiles: a bit per tile,
/// `CHUNK_SIZE` squared of them, row-major in chunk-local coordinates.
pub type ChunkSeen = [u64; 16];

/// Every surface tile the player has had inside their Perception radius, for
/// the tile map's fog. Keyed by chunk so the save stays small and, with
/// sorted keys, deterministic.
///
/// **Per tile, not per chunk** (`ExploredChunks` is the chunk-scale
/// overview's own fog): seeding it from chunks would mark whole blocks the
/// player never saw. Written only by `Game::mark_seen_tiles`, on the surface;
/// read through `Game::sight_at`, never directly.
#[derive(Resource, Default, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SeenTiles(pub BTreeMap<(i32, i32), ChunkSeen>);

impl SeenTiles {
    fn slot((x, y): (i32, i32)) -> ((i32, i32), usize, u64) {
        use crate::world::CHUNK_SIZE;
        let chunk = (x.div_euclid(CHUNK_SIZE), y.div_euclid(CHUNK_SIZE));
        let bit = (y.rem_euclid(CHUNK_SIZE) * CHUNK_SIZE + x.rem_euclid(CHUNK_SIZE)) as usize;
        (chunk, bit / 64, 1u64 << (bit % 64))
    }

    pub fn mark(&mut self, tile: (i32, i32)) {
        let (chunk, word, mask) = Self::slot(tile);
        self.0.entry(chunk).or_default()[word] |= mask;
    }

    pub fn contains(&self, tile: (i32, i32)) -> bool {
        let (chunk, word, mask) = Self::slot(tile);
        self.0.get(&chunk).is_some_and(|c| c[word] & mask != 0)
    }
}

/// Every settlement the party has reached, keyed by its region.
///
/// **Keyed by `SettlementKey`, not by `Entity`** — `party_slot`'s reason,
/// one level out: entity ids are not stable across a save, and a region's
/// coordinates are the one name for this place that cannot drift.
///
/// **Stores the whole resolved `SettlementDef`**, following `ActiveContract`
/// and `SortieSave`. A catalogue file edited or deleted mid-run must not
/// strand or rewrite a town the party has already walked to and, from Phase
/// 4, earned standing with — the derivation says which entry *would* stand
/// in a region, and this says which one does.
///
/// A `BTreeMap` rather than a `HashMap` for the reason `Stock` keys by one:
/// this is serialized, and a hash map would make the save encoding differ
/// between runs holding identical state.
#[derive(Resource, Default, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Settlements(pub BTreeMap<crate::settlements::SettlementKey, KnownSettlement>);

/// Every outpost currently standing, keyed by its zone-surface tile — see
/// `outposts::Outpost`. A `BTreeMap` rather than a `HashMap`, `Settlements`'
/// reason and `Stock`'s precedent: the production roll (Phase 2) and the
/// save encoding both have to walk it in `(x, y)` order, not whatever a hash
/// happens to iterate in.
///
/// Persisted through `save::SaveData::outposts` (`Vec<OutpostSave>`) rather
/// than derived `Serialize`/`Deserialize` on this type directly —
/// `Game::save`/`restore_outposts` are the one door each way.
#[derive(Resource, Default)]
pub struct Outposts(pub BTreeMap<(i32, i32), crate::outposts::Outpost>);

/// What a town thinks of the party, and how the run has changed it.
///
/// **A second map beside `Settlements` rather than a field on
/// `KnownSettlement`**, and the split is the point: that record is the
/// town's *identity* — which entry stands here, on which tile — and is
/// written once at materialization and never again. This is the
/// relationship, written all run long. Keeping them apart is also what
/// leaves room for a relation with a town the party has not walked to yet
/// — which routes needed, and which settlement growth relies on outright:
/// a town that has merely materialized nearby settles its commerce drift
/// like any other, so an entry here does *not* mean the party has ever
/// dealt with the place. `Relation::traded` is the flag that does.
///
/// **One door per axis, not one door for the map.** `Relation::standing` is
/// written only by `Game::adjust_standing`, `Relation::commerce` only by
/// `Game::adjust_commerce`, and `Relation::grown` only by
/// `Game::latch_growth`. Each door owns its own clamp; what is refused is a
/// write beside one of them, not a second axis.
///
/// A `BTreeMap` for `Settlements`' own reason: it is serialized, and a hash
/// map would make the save encoding differ between runs holding identical
/// state.
#[derive(Resource, Default, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Standings(pub BTreeMap<crate::settlements::SettlementKey, crate::settlements::Relation>);

impl KnownSettlement {
    /// What the compass and the world map call this town: its name once the
    /// party has walked there, a generic noun before that.
    pub fn compass_label(&self) -> String {
        if self.visited {
            self.def.name.clone()
        } else {
            "a settlement".to_string()
        }
    }
}

/// A settlement that has been materialized onto the map.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct KnownSettlement {
    /// The tile it actually stands on.
    ///
    /// Recorded rather than re-derived. `settlement_at` answers with a
    /// *candidate* cell — the derivation cannot see the ground — and
    /// materialization walks out from it for somewhere standable. That walk
    /// is deterministic, since the map is permanent and itself a pure
    /// function of the seed, but recording the answer means a later change
    /// to how the walk breaks ties cannot move a town the party already
    /// knows.
    pub tile: (i32, i32),
    pub def: crate::settlements::SettlementDef,
    /// Whether the party has actually walked to it.
    ///
    /// Written on the arm of `Game::move_player` that already queues
    /// `PendingVisit`, and deliberately not derived from `Standings`: that
    /// resource allows a standing with a town the party has never reached,
    /// which routes need, so it is the wrong proxy. Additive behind
    /// `#[serde(default)]` — an older save simply carries every known town
    /// unvisited, which costs its compass row a name and a distance until
    /// the party walks back.
    #[serde(default)]
    pub visited: bool,
}

/// Where the player pointed the compass, or `None` when nothing is selected
/// — which `Game::compass_bearing` reads as home.
///
/// Serialized behind `#[serde(default)]`, so an older save loads pointing
/// home — which is where a new run starts anyway. No
/// `SAVE_FORMAT_VERSION` bump.
///
/// A target that stops existing needs no cleanup hook: a selection that is
/// not among `Game::compass_targets`' rows — a link `Game::collapse_stack`
/// took the way out with — is simply dropped by the derivation, and the
/// compass falls back to home.
#[derive(Resource, Default, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CompassBearing(pub Option<crate::settlements::CompassTarget>);

/// A landmark the player's last step bumped into, waiting for a frontend to
/// open its screen — a settlement or an outpost, the outposts plan's second
/// extension point (design spec §10 "Beachhead (D)").
///
/// `Outpost` deliberately carries the tile rather than a lookup into
/// `resources::Outposts`: unlike a `SettlementKey`, a zone-surface tile is
/// already the outpost's own identity, so a second key would just be a copy
/// of the `PendingVisit` value itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Visit {
    Settlement(crate::settlements::SettlementKey),
    Outpost((i32, i32)),
}

/// The landmark the player's last step bumped into, waiting for a frontend
/// to open its screen.
///
/// Deliberately not serialized, `CurrentStack`'s reason: this is a cue about
/// *this instant*, not a fact about the world, and a save that restored one
/// would reopen a screen the moment the file loaded rather than on the step
/// that actually asked for it. `Game::take_visit` is the one door that reads
/// it, and reading it clears it — `EffectQueue`/`TransitQueue`'s shape — so
/// a keypress the player spends walking away from the tile does not find
/// the screen reopening under it.
#[derive(Resource, Default)]
pub struct PendingVisit(pub Option<Visit>);

/// The images the player has learned — `Game::emulation_options()`'s
/// source, and the "no images known" half of `ability_unavailable`'s
/// `AbilityEffect::Emulate` refusal (todo #100 Task 4). Written by
/// `Game::extract_image_from_program`, the `Image` tool category's own door
/// (todo #100 Task 5). Saved as `SaveData::emulation_images`, a sorted
/// `Vec` behind `#[serde(default)]` — a `BTreeSet` for the same reason
/// `KnownTools`/`KnownRoutines` are, so the encoded bytes never depend on
/// set iteration order.
#[derive(Resource, Default, Clone)]
pub struct EmulationImages(pub BTreeSet<crate::species::SpeciesId>);

/// The image an in-flight `AbilityEffect::Emulate` invocation is installing.
///
/// `Game::use_ability` is the one door every routine shares, so widening its
/// signature to carry this for one effect would touch every other caller —
/// this resource is the smaller threading instead (constraints.md decision
/// 8). `Game::resolve_one_action`'s Special branch and `Game::
/// tactical_emulate` each set it immediately before the call that can reach
/// `use_ability`'s `Emulate` arm, which reads and clears it in the same
/// `mem::take` — so a successful invocation cannot leave a stale value.
///
/// **A refusal cannot leave one either**, because both callers only set it
/// after every refusal of their own has already passed. What can — and
/// once did — is a *fizzle*: `run_tactical_routine`'s reactor/provoke check
/// sits between the set and `use_ability`, and only `Decompile` is exempt
/// from it, so an adjacent hostile's reaction can cut Emulate off before
/// `use_ability` is ever reached. `tactical_emulate` clears this
/// unconditionally right after calling `run_tactical_routine` for exactly
/// that path — the group model has no equivalent gap, since `resolve_one_
/// action` does not provoke a reaction between the set and the call.
#[derive(Resource, Default)]
pub struct PendingEmulateImage(pub Option<crate::species::SpeciesId>);

/// The body a `Teleport` is about to relocate, set by
/// `Game::tactical_teleport` immediately before the one call that reads it
/// and cleared unconditionally on the way out.
///
/// **`PendingEmulateImage`'s shape, and its reason.** A relocation needs
/// two cells and `Game::run_tactical_routine` takes one `aim`; the aim is
/// the destination, so the subject travels here rather than widening a
/// signature four other effects have no use for.
///
/// Deliberately not serialized: it is live only for the length of one call
/// inside an open fight, which is why `Cloaked`'s argument applies and no
/// `SAVE_FORMAT_VERSION` bump is owed.
#[derive(Resource, Default)]
pub struct PendingTeleportSubject(pub Option<bevy_ecs::prelude::Entity>);

/// The frame the player is currently standing in, or `None` on the surface.
///
/// Deliberately not serialized: it regenerates from `(WorldMap::seed,
/// Locale::depth)` on load, exactly as terrain regenerates from the world
/// seed. See `stack::generate`.
#[derive(Resource, Default)]
pub struct CurrentStack(pub Option<Frame>);

/// Where the player materialized on breaching into the current zone sector
/// (set alongside `ZoneLevel` in `Game::new`/`Game::enter_next_zone`) — the
/// origin wild spawns measure distance from to scale stats further out, on
/// top of `ZoneLevel::stat_multiplier` — see `Game::distance_stat_multiplier`.
#[derive(Resource, Clone, Copy, Serialize, Deserialize)]
pub struct ZoneSpawnPoint {
    pub x: i32,
    pub y: i32,
}

/// The trained enemy battle policy, if `assets/policies/enemy_battle.ron`
/// is installed. `None` is an ordinary state, not a failure: it is what
/// every save and every mod that ships no policy plays with, and it means
/// the uniform move roll and slot-weighted target roll the game had before
/// this existed.
///
/// Not saved. Weights are an asset, like a species file — a run picks up
/// whatever is installed when it loads, so retraining reaches saves in
/// flight without a `SAVE_FORMAT_VERSION` bump.
#[derive(Resource, Default)]
pub struct EnemyPolicy(pub Option<crate::policy::PolicyWeights>);

/// The tactical behaviour profiles, `assets/behaviours/`. Not saved: a
/// profile is an asset, looked up through the body's species at decision
/// time, so retuning one reaches saves in flight.
#[derive(Resource)]
pub struct Behaviours(pub crate::behaviours::BehaviourDb);

/// A squad of base staff currently away from the base.
///
/// **The site is stored resolved, never as an id or a board index.** A
/// board that rotates while the squad is out, or an `assets/sorties/` file
/// edited between sessions, must not be able to rewrite or strand a trip
/// already in flight — `ActiveContract` stores a whole `ContractDef` for
/// exactly this reason.
///
/// Not `Serialize`: the save form is `save::SortieSave`, which carries no
/// member list at all. Entity ids are not stable across a save, so
/// membership rides `CreatureSave::sortie_index` from the creature side,
/// which is `party_slot`'s precedent.
#[derive(Clone, Debug)]
pub struct Sortie {
    pub site: crate::sorties::SortieDef,
    /// Steps above the zone baseline this site was offered at. Kept beside
    /// the def because the board is what applies it, and because a def
    /// reloaded from an edited file must not be able to change what a trip
    /// already in flight is fighting.
    pub risk: u32,
    pub members: Vec<Entity>,
    pub ticks_total: u64,
    pub ticks_elapsed: u64,
    pub battles_total: u32,
    pub battles_done: u32,
    /// Set when a member goes down. Remaining battles are skipped; the
    /// return travel still runs, because the countdown was always going to
    /// take that long and there is no teleport home.
    pub aborted: bool,
    /// Always empty — see `save::SortieSave::loot`, which this field
    /// round-trips through unchanged. Nothing writes it and `return_sortie`
    /// no longer reads it; kept only so a save written before `programs`
    /// existed still parses.
    pub loot: Vec<(crate::items::ItemId, u32)>,
    /// Downed programs the squad is carrying home — banked at the kill and
    /// delivered by `return_sortie`, never written to the player's store
    /// mid-trip. A sortie is travel: a kill six screens away appearing in
    /// the pack the instant it lands would make the trip telemetry rather
    /// than a journey, and would let the store's own cap be hit by
    /// something the player was not present for.
    pub programs: Vec<crate::items::DownedProgram>,
    pub xp: u32,
    pub kills: u32,
    /// Who did not come back, named at the moment they fell — a Permadeath
    /// casualty's entity is gone by the time the report is drawn.
    pub casualties: Vec<String>,
}

/// Every sortie currently away. Saved; see `save::SortieSave`.
#[derive(Resource, Default, Clone, Debug)]
pub struct Sorties(pub Vec<Sortie>);

impl Sorties {
    /// Whether `creature` is away. The one accessor the feature needs:
    /// `party::role_of` asks it, and everything else about an away program
    /// falls out of the role by omission.
    pub(crate) fn contains(&self, creature: Entity) -> bool {
        self.0.iter().any(|s| s.members.contains(&creature))
    }
}

#[cfg(test)]
impl Sortie {
    /// A minimal in-flight record for tests that only care about
    /// membership. Goes through the real struct so a new field is a compile
    /// error here rather than a silently unset default — `work_node_parts`'
    /// rule.
    pub(crate) fn test_stub(members: Vec<Entity>) -> Self {
        Self {
            site: crate::sorties::SortieDef::test_stub(),
            risk: 0,
            members,
            ticks_total: 100,
            ticks_elapsed: 0,
            battles_total: 1,
            battles_done: 0,
            aborted: false,
            loot: Vec::new(),
            programs: Vec::new(),
            xp: 0,
            kills: 0,
            casualties: Vec::new(),
        }
    }
}

/// Every caravan route currently in flight, dispatched or standing. Saved;
/// see `save::RouteSave`. `Sorties`' shape — see `routes::Route`'s doc for
/// why it needs no membership scheme.
#[derive(Resource, Default, Clone, Debug)]
pub struct Routes(pub Vec<crate::routes::Route>);

#[cfg(test)]
mod bolt_queue_tests {
    use super::*;

    #[test]
    fn push_routine_drops_the_oldest_past_the_cap() {
        let mut queue = BoltQueue::default();
        for i in 0..EFFECT_QUEUE_CAP + 5 {
            queue.push_routine(RoutineCue {
                from: (i as i32, 0),
                aim: (0, 0),
                cells: Vec::new(),
                color: GlyphColor::Cyan,
                fx: None,
            });
        }
        let kept = queue.take_routines();
        assert_eq!(kept.len(), EFFECT_QUEUE_CAP);
        assert_eq!(kept[0].from, (5, 0), "the oldest cues should be dropped");
    }
}
