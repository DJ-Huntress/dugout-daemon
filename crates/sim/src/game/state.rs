//! [`GameState`]: the whole truth of a game in progress (ADR-0001 —
//! presentation owns zero gameplay truth; it will subscribe to the
//! events this machine accepts).
//!
//! Determinism notes: fixed-order arrays and insertion-ordered `Vec`s
//! only — there is not a single hash-ordered container on any path here,
//! and the rules layer touches no floats at all, so the libm gate has
//! nothing to police inside this module (ADR-0002 stays armed anyway).

use super::events::{Base, GameEvent};
use super::setup::{GameSetup, PlayerRef, SetupProblem, TeamSetup};

/// A defensive post, indexed by [`Field::index`]. Mirrors the content
/// crate's `Position` by *number*, deliberately: the sim cannot import
/// content types (dependency arrow, see [`super::setup`]), and the byte
/// wall hashes these indices, so both enums are free to grow
/// independently as long as this table does not reorder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// The mound.
    Pitcher,
    /// Behind the plate.
    Catcher,
    /// First base.
    FirstBase,
    /// Second base.
    SecondBase,
    /// Third base.
    ThirdBase,
    /// Shortstop.
    Shortstop,
    /// Left field.
    LeftField,
    /// Center field.
    CenterField,
    /// Right field.
    RightField,
}

impl Field {
    /// Every post, in index order.
    pub const ALL: [Field; 9] = [
        Self::Pitcher,
        Self::Catcher,
        Self::FirstBase,
        Self::SecondBase,
        Self::ThirdBase,
        Self::Shortstop,
        Self::LeftField,
        Self::CenterField,
        Self::RightField,
    ];

    /// Position of this post in [`Field::ALL`] — the defense array's
    /// index. (The mound is [`Field::Pitcher`]` .index()`; there is no
    /// second spelling of it.)
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Pitcher => 0,
            Self::Catcher => 1,
            Self::FirstBase => 2,
            Self::SecondBase => 3,
            Self::ThirdBase => 4,
            Self::Shortstop => 5,
            Self::LeftField => 6,
            Self::CenterField => 7,
            Self::RightField => 8,
        }
    }

    /// Stable wire token (shares the content crate's spelling so the
    /// adapter's mapping is table-simple).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pitcher => "pitcher",
            Self::Catcher => "catcher",
            Self::FirstBase => "first_base",
            Self::SecondBase => "second_base",
            Self::ThirdBase => "third_base",
            Self::Shortstop => "shortstop",
            Self::LeftField => "left_field",
            Self::CenterField => "center_field",
            Self::RightField => "right_field",
        }
    }
}

/// Which half of an inning is being played.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Half {
    /// Away team bats.
    Top,
    /// Home team bats.
    Bottom,
}

impl Half {
    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// Which side a fact belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TeamIndex {
    /// The visiting team (bats in the top half).
    Away,
    /// The home team (bats in the bottom half).
    Home,
}

impl TeamIndex {
    /// Both sides, fixed order.
    pub const ALL: [TeamIndex; 2] = [Self::Away, Self::Home];

    /// Index into the two-team array.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Away => 0,
            Self::Home => 1,
        }
    }

    /// The other side.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Away => Self::Home,
            Self::Home => Self::Away,
        }
    }

    /// Which half this team bats in.
    #[must_use]
    pub const fn half(self) -> Half {
        match self {
            Self::Away => Half::Top,
            Self::Home => Half::Bottom,
        }
    }
}

/// How the game ended (or that it hasn't). A tie is unreachable by play
/// while `tie_after_innings` stays declared: extras run until a winner
/// (spec §6), so `Tie` exists only for the day a tie profile lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FinalResult {
    /// Away team led when the game concluded.
    Away,
    /// Home team led (or walked off) when the game concluded.
    Home,
    /// A tie finished the game — unreachable until a tie-enabled rules
    /// profile is implemented; declared for format honesty.
    Tie,
}

/// Live-or-over state of the contest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// The game can accept events.
    Live,
    /// The game is over with this result.
    Final {
        /// Who won (or that a tie did).
        result: FinalResult,
    },
}

/// One refused event, with the rule that refused it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    /// The game is over; nothing more happens.
    GameFinished,
    /// The event named a base no runner occupies.
    BaseUnoccupied {
        /// The empty base.
        base: Base,
    },
    /// The event's destination base already has a runner (the resolver
    /// must move the occupant first — order is the resolver's job).
    BaseOccupied {
        /// The occupied base.
        base: Base,
    },
    /// An advance aimed backward or at the runner's own base.
    AdvanceBackward {
        /// Origin.
        from: Base,
        /// (Attempted) destination.
        to: Base,
    },
    /// An advance targeting first/second/third jumped home plate — use
    /// `RunnerAdvance { to: Home }` to score (ordering sanity, not a
    /// rules claim).
    AdvanceSkipsHome,
    /// The substitute is not on the game-day roster (strict containment,
    /// ADR-0024).
    NotOnGameDay {
        /// The offending player.
        player: PlayerRef,
    },
    /// The substitute already took part (active or retired) — every
    /// game-day body enters exactly once (no re-entry in this build).
    AlreadyParticipated {
        /// The offending player.
        player: PlayerRef,
    },
    /// The departure target is not a current participant (nothing to
    /// inherit).
    NotAParticipant {
        /// The would-be departee.
        player: PlayerRef,
    },
    /// A player would occupy two slots at once via a bad substitution
    /// topology (e.g. replacing a participant with another current
    /// participant's own handle).
    SamePlayer,
}

impl core::fmt::Display for ApplyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::GameFinished => f.write_str("the game is finished; no further events"),
            Self::BaseUnoccupied { base } => {
                write!(f, "no runner occupies {}", base.as_str())
            }
            Self::BaseOccupied { base } => {
                write!(
                    f,
                    "{} is already occupied; advance the runner there first",
                    base.as_str()
                )
            }
            Self::AdvanceBackward { from, to } => write!(
                f,
                "advance {} -> {} runs backward or in place; runners advance toward home only",
                from.as_str(),
                to.as_str()
            ),
            Self::AdvanceSkipsHome => f.write_str("advance passes home plate"),
            Self::NotOnGameDay { player } => {
                write!(f, "player {} is not on the game-day roster", player.0)
            }
            Self::AlreadyParticipated { player } => write!(
                f,
                "player {} has already participated; re-entry is not in this build",
                player.0
            ),
            Self::NotAParticipant { player } => {
                write!(f, "player {} is not a current participant", player.0)
            }
            Self::SamePlayer => f.write_str("a substitution needs two different players"),
        }
    }
}

impl std::error::Error for ApplyError {}

/// One team's live half-inning truth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamState {
    /// Runs scored.
    pub(crate) runs: u16,
    /// Outs in the current half (the machine never lets this reach 3:
    /// the third out transitions the half).
    pub(crate) outs: u8,
    /// Count of the current batter.
    pub(crate) balls: u8,
    /// See [`TeamState::balls`].
    pub(crate) strikes: u8,
    /// Batting order, slots 0..=8.
    pub(crate) batting: [PlayerRef; 9],
    /// Next batter's slot.
    pub(crate) batter_ptr: u8,
    /// Defense, indexed by [`Field::index`].
    pub(crate) defense: [PlayerRef; 9],
    /// Runner aboard each occupiable base.
    pub(crate) bases: [Option<PlayerRef>; 3],
    /// Every player who has taken part and is not retired.
    pub(crate) participants: Vec<PlayerRef>,
    /// Retired-for-the-game players, in order of departure.
    pub(crate) retired: Vec<PlayerRef>,
    /// The locked game-day roster (order preserved for the digest).
    pub(crate) game_day: Vec<PlayerRef>,
}

impl TeamState {
    fn from_setup(t: &TeamSetup) -> Self {
        let mut participants: Vec<PlayerRef> = Vec::with_capacity(t.batting.len());
        for p in t.batting.iter().copied().chain(t.defense.iter().copied()) {
            if !participants.contains(&p) {
                participants.push(p);
            }
        }
        Self {
            runs: 0,
            outs: 0,
            balls: 0,
            strikes: 0,
            batting: t.batting,
            batter_ptr: 0,
            defense: t.defense,
            bases: [None; 3],
            participants,
            retired: Vec::new(),
            game_day: t.game_day.clone(),
        }
    }

    /// Slots `p` currently holds: batting slot and defensive post.
    fn slots_of(&self, p: PlayerRef) -> (Option<usize>, Option<usize>) {
        (
            self.batting.iter().position(|x| *x == p),
            self.defense.iter().position(|x| *x == p),
        )
    }

    /// Runs scored.
    #[must_use]
    pub const fn runs(&self) -> u16 {
        self.runs
    }

    /// Outs in the current half (never 3: the third out transitions).
    #[must_use]
    pub const fn outs(&self) -> u8 {
        self.outs
    }

    /// Current batter's ball count.
    #[must_use]
    pub const fn balls(&self) -> u8 {
        self.balls
    }

    /// Current batter's strike count.
    #[must_use]
    pub const fn strikes(&self) -> u8 {
        self.strikes
    }

    /// The batting order, slot order.
    #[must_use]
    pub const fn batting(&self) -> &[PlayerRef; 9] {
        &self.batting
    }

    /// Slot of the next batter.
    #[must_use]
    pub const fn batter_ptr(&self) -> u8 {
        self.batter_ptr
    }

    /// The defense, indexed by [`Field::index`].
    #[must_use]
    pub const fn defense(&self) -> &[PlayerRef; 9] {
        &self.defense
    }

    /// Runner aboard each occupiable base (index 0 = first).
    #[must_use]
    pub const fn bases(&self) -> &[Option<PlayerRef>; 3] {
        &self.bases
    }

    /// Game-day roster, authored order.
    #[must_use]
    pub fn game_day(&self) -> &[PlayerRef] {
        &self.game_day
    }

    /// Current participants (unretired players who have taken part).
    #[must_use]
    pub fn participants(&self) -> &[PlayerRef] {
        &self.participants
    }

    /// Retired-for-the-game players, departure order.
    #[must_use]
    pub fn retired(&self) -> &[PlayerRef] {
        &self.retired
    }
}

/// The whole game. Construct with [`GameState::new`]; advance with
/// [`GameState::apply`]; read through the accessors. Checkpoints
/// accumulate per completed half-inning
/// ([`GameState::checkpoints`](Self::checkpoints)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    pub(crate) teams: [TeamState; 2],
    pub(crate) inning: u32,
    pub(crate) half: Half,
    pub(crate) status: Status,
    pub(crate) regulation_innings: u32,
    pub(crate) universal_dh: bool,
    pub(crate) checkpoints: Vec<super::checkpoint::StateCheckpoint>,
}

impl GameState {
    /// Start a game from a legal setup, or return **every** setup
    /// problem found (collect-all, loader doctrine).
    ///
    /// # Errors
    ///
    /// Returns every setup-legality finding (duplicate batters,
    /// containment violations, DH/pitcher contradictions, zero
    /// regulation innings) when the matchup is not playable.
    pub fn new(setup: &GameSetup) -> Result<Self, Vec<SetupProblem>> {
        let problems = setup.validate();
        if !problems.is_empty() {
            return Err(problems);
        }
        Ok(Self {
            teams: [
                TeamState::from_setup(&setup.away),
                TeamState::from_setup(&setup.home),
            ],
            inning: 1,
            half: Half::Top,
            status: Status::Live,
            regulation_innings: u32::from(setup.regulation_innings),
            universal_dh: setup.universal_dh,
            checkpoints: Vec::new(),
        })
    }

    /// Innings currently completed and played to (1-based while live).
    #[must_use]
    pub const fn inning(&self) -> u32 {
        self.inning
    }

    /// Current half.
    #[must_use]
    pub const fn half(&self) -> Half {
        self.half
    }

    /// Live or final.
    #[must_use]
    pub const fn status(&self) -> Status {
        self.status
    }

    /// The team that bats this half.
    #[must_use]
    pub const fn batting_side(&self) -> TeamIndex {
        match self.half {
            Half::Top => TeamIndex::Away,
            Half::Bottom => TeamIndex::Home,
        }
    }

    /// One team's live truth.
    #[must_use]
    pub fn team(&self, side: TeamIndex) -> &TeamState {
        &self.teams[side.index()]
    }

    /// The checkpoint trail, oldest first — one entry per completed
    /// half-inning (a walk-off ends the game *between* boundaries, so
    /// the final checkpoint is the last half fully played).
    #[must_use]
    pub fn checkpoints(&self) -> &[super::checkpoint::StateCheckpoint] {
        &self.checkpoints
    }

    /// Is this a DH game for both sides? Name mirrors the Rules Profile
    /// wire knob `universal_dh` (ADR-0025: profile serialization never
    /// churns, and the machine's field is that knob's engine-side
    /// mirror — one spelling across format, loader, and engine).
    /// Borrowed from MLB's "universal DH" — both *leagues* using the DH
    /// (the NL adopted it under the 2022–26 CBA, after a one-season
    /// exception in 2020; the AL has had it since 1973). Our knob
    /// scopes that league-level idea one level down: both clubs bat a
    /// DH this game.
    #[must_use]
    pub const fn universal_dh(&self) -> bool {
        self.universal_dh
    }

    /// Regulation length (implemented knob, echoed back).
    #[must_use]
    pub const fn regulation_innings(&self) -> u32 {
        self.regulation_innings
    }

    /// SHA-256 over the full live state (the checkpoint preimage at the
    /// *current* boundary frame). The harness uses it to assert drift
    /// mid-game; the property tests use it as the rejection-purity
    /// fingerprint.
    #[must_use]
    pub fn state_digest(&self) -> [u8; 32] {
        crate::game::checkpoint::state_digest(self)
    }

    /// Apply one atomic event. An illegal event is refused with the
    /// rule named, and the state is provably untouched (rejection
    /// purity — every mutation in this module happens only after all
    /// legality for that event has passed).
    ///
    /// # Errors
    ///
    /// One [`ApplyError`] naming the rule that refused the event:
    /// finished-game, base occupancy, backward advance, or substitution
    /// containment/participation.
    pub fn apply(&mut self, ev: GameEvent) -> Result<(), ApplyError> {
        if self.status != Status::Live {
            return Err(ApplyError::GameFinished);
        }
        let bat = self.batting_side();
        let other = bat.other();
        match ev {
            GameEvent::Ball => {
                let walked = {
                    let t = &mut self.teams[bat.index()];
                    if t.balls >= 3 {
                        Self::force_to_first(t)
                    } else {
                        t.balls += 1;
                        false
                    }
                };
                // A full-house walk can score — including the winning
                // run: the walk-off walk is real baseball.
                if walked {
                    self.maybe_walk_off();
                }
            }
            GameEvent::CalledStrike | GameEvent::SwingAndMiss => {
                let t = &mut self.teams[bat.index()];
                if t.strikes >= 2 {
                    Self::finish_at_bat_out(t);
                } else {
                    t.strikes += 1;
                }
            }
            GameEvent::Foul => {
                let t = &mut self.teams[bat.index()];
                if t.strikes < 2 {
                    t.strikes += 1;
                }
            }
            GameEvent::HitByPitch => {
                let scored = {
                    let t = &mut self.teams[bat.index()];
                    Self::force_to_first(t)
                };
                if scored {
                    self.maybe_walk_off();
                }
            }
            GameEvent::BatterSafe { base } => {
                let Some(slot) = base.slot() else {
                    // A batter cannot "reach" home safely; that is a
                    // home run or an advance sequence.
                    return Err(ApplyError::AdvanceSkipsHome);
                };
                let t = &mut self.teams[bat.index()];
                if t.bases[slot].is_some() {
                    return Err(ApplyError::BaseOccupied { base });
                }
                let batter = t.batting[usize::from(t.batter_ptr)];
                t.bases[slot] = Some(batter);
                Self::finish_at_bat(t);
            }
            GameEvent::HomeRun => {
                self.apply_home_run(bat);
            }
            GameEvent::BatterPutOut => {
                let t = &mut self.teams[bat.index()];
                Self::finish_at_bat_out(t);
            }
            GameEvent::RunnerPutOut { runner } => {
                let Some(slot) = runner.slot() else {
                    return Err(ApplyError::BaseUnoccupied { base: runner });
                };
                let t = &mut self.teams[bat.index()];
                if t.bases[slot].is_none() {
                    return Err(ApplyError::BaseUnoccupied { base: runner });
                }
                t.bases[slot] = None;
                Self::record_out(t);
            }
            GameEvent::RunnerAdvance { from, to } => {
                self.apply_advance(bat, from, to)?;
            }
            GameEvent::Substitute { out, r#in } => {
                self.apply_substitution(bat, other, out, r#in)?;
            }
        }
        // Outs were only incremented in paths that also checked for a
        // half transition; finish_at_bat_out/record_out leave outs at
        // their post-value, so a single sweep here decides the boundary.
        if self.status == Status::Live && self.teams[bat.index()].outs >= 3 {
            self.end_half(bat);
        }
        Ok(())
    }

    /// Home run: clear the bases scoring everyone, then the batter.
    fn apply_home_run(&mut self, bat: TeamIndex) {
        let t = &mut self.teams[bat.index()];
        for base in &mut t.bases {
            if base.take().is_some() {
                t.runs = t.runs.saturating_add(1);
            }
        }
        t.runs = t.runs.saturating_add(1); // the batter
        Self::finish_at_bat(t);
        self.maybe_walk_off();
    }

    /// One explicit runner advance; home is the sink (score and remove).
    fn apply_advance(&mut self, bat: TeamIndex, from: Base, to: Base) -> Result<(), ApplyError> {
        let Some(from_slot) = from.slot() else {
            return Err(ApplyError::BaseUnoccupied { base: from });
        };
        if to.order() <= from.order() {
            return Err(ApplyError::AdvanceBackward { from, to });
        }
        let t = &mut self.teams[bat.index()];
        if t.bases[from_slot].is_none() {
            return Err(ApplyError::BaseUnoccupied { base: from });
        }
        let mut scored = false;
        match to.slot() {
            None => {
                // Home: the sink — runner is consumed, run in.
                t.bases[from_slot] = None;
                t.runs = t.runs.saturating_add(1);
                scored = true;
            }
            Some(to_slot) => {
                if t.bases[to_slot].is_some() {
                    return Err(ApplyError::BaseOccupied { base: to });
                }
                t.bases[to_slot] = t.bases[from_slot].take();
            }
        }
        if scored {
            self.maybe_walk_off();
        }
        Ok(())
    }

    /// The home team taking (or holding) a lead in the bottom of the
    /// last regulation inning or later ends the game at once.
    fn maybe_walk_off(&mut self) {
        if self.half == Half::Bottom && self.inning >= self.regulation_innings {
            let (away, home) = (self.teams[0].runs, self.teams[1].runs);
            if home > away {
                self.status = Status::Final {
                    result: FinalResult::Home,
                };
            }
        }
    }

    fn apply_substitution(
        &mut self,
        bat: TeamIndex,
        pitching: TeamIndex,
        out: PlayerRef,
        r#in: PlayerRef,
    ) -> Result<(), ApplyError> {
        // The substitution applies to the batting side's participants
        // and to the defense of the other side: a live game has one
        // team batting, and defensive subs replace fielders on the
        // fielding team. MVP scope: substitutions are validated against
        // both teams' rosters independently — `out` must be a
        // participant of exactly one side, and the sub replaces that
        // player on that side (offense, defense, or both slots).
        if out == r#in {
            return Err(ApplyError::SamePlayer);
        }
        // Find the side that claims `out`.
        let side = [bat, pitching]
            .into_iter()
            .find(|s| self.teams[s.index()].participants.contains(&out));
        let Some(side) = side else {
            return Err(ApplyError::NotAParticipant { player: out });
        };
        let t = &mut self.teams[side.index()];
        if !t.game_day.contains(&r#in) {
            return Err(ApplyError::NotOnGameDay { player: r#in });
        }
        if t.participants.contains(&r#in) || t.retired.contains(&r#in) {
            return Err(ApplyError::AlreadyParticipated { player: r#in });
        }
        let (bat_slot, def_slot) = t.slots_of(out);
        // Retire `out` from every slot it holds; `in` inherits.
        if let Some(s) = bat_slot {
            t.batting[s] = r#in;
        }
        if let Some(s) = def_slot {
            t.defense[s] = r#in;
        }
        if let Some(base) = t.bases.iter().position(|b| *b == Some(out)) {
            t.bases[base] = Some(r#in);
        }
        t.participants.retain(|p| *p != out);
        t.participants.push(r#in);
        t.retired.push(out);
        Ok(())
    }

    /// Walk/HBP mechanics (OBR 5.06(b)(3)(B)): the batter's entitlement
    /// to first forces *the chain that starts at first* — the first-
    /// base runner always vacates, and each further runner vacates only
    /// while the base behind him was also occupied. A third-base runner
    /// with an empty second behind him stays put; a full house sends
    /// the run home. Infallible: the cascade always finds room. Returns
    /// whether a run scored (the full-house chain only).
    fn force_to_first(t: &mut TeamState) -> bool {
        let mut scored = false;
        if t.bases[0].is_some() {
            if t.bases[1].is_some() {
                if t.bases[2].is_some() {
                    t.bases[2] = None;
                    t.runs = t.runs.saturating_add(1);
                    scored = true;
                }
                t.bases[2] = t.bases[1].take();
            }
            t.bases[1] = t.bases[0].take();
        }
        let batter = t.batting[usize::from(t.batter_ptr)];
        t.bases[0] = Some(batter);
        Self::finish_at_bat(t);
        scored
    }

    /// At-bat over, batter reached: reset the count, advance the order.
    fn finish_at_bat(t: &mut TeamState) {
        t.balls = 0;
        t.strikes = 0;
        // ptr is always 0..=8, so the increment cannot overflow u8.
        t.batter_ptr = (t.batter_ptr + 1) % 9;
    }

    /// At-bat over with the batter out: same reset, plus the out.
    fn finish_at_bat_out(t: &mut TeamState) {
        Self::finish_at_bat(t);
        Self::record_out(t);
    }

    fn record_out(t: &mut TeamState) {
        // Deliberately does NOT touch the count: a runner out (caught
        // stealing, picked off) leaves the at-bat and its count alone.
        // Batter-out paths reset via finish_at_bat before calling this.
        if t.outs < 3 {
            t.outs += 1;
        }
    }

    /// The third out. Clean the half, decide the boundary, then record
    /// the checkpoint for the half that just *ended* (the digest is of
    /// the state as the next half is about to begin — HISTORY T-004
    /// note: the checkpoint is the boundary witness, not the final out's
    /// frame).
    fn end_half(&mut self, bat: TeamIndex) {
        // The boundary identity is captured *before* any transition:
        // this half, here, just ended — including on a final out.
        let ended_inning = self.inning;
        let ended_half = self.half;
        let t = &mut self.teams[bat.index()];
        t.outs = 0;
        t.balls = 0;
        t.strikes = 0;
        t.bases = [None; 3];
        match self.half {
            Half::Top => {
                // OBR: a home team holding a lead when the final
                // regulation frame begins does not bat — the game ends
                // here, bottom half never played. (During extras this
                // condition is unreachable: a home lead there ended
                // the game on contact.)
                let away = self.teams[TeamIndex::Away.index()].runs;
                let home = self.teams[TeamIndex::Home.index()].runs;
                if self.inning >= self.regulation_innings && home > away {
                    self.status = Status::Final {
                        result: FinalResult::Home,
                    };
                } else {
                    self.half = Half::Bottom;
                }
            }
            Half::Bottom => {
                let away = self.teams[TeamIndex::Away.index()].runs;
                let home = self.teams[TeamIndex::Home.index()].runs;
                if self.inning >= self.regulation_innings && away > home {
                    // A home lead cannot exist on this edge: either
                    // `maybe_walk_off` ended the game on the go-ahead
                    // run, or the after-top rule ended it earlier.
                    self.status = Status::Final {
                        result: FinalResult::Away,
                    };
                } else {
                    // Regulation (or extras) finished tied: onward —
                    // spec §6 runs games until a winner. Tie-enabled
                    // profiles (declared knobs) will end here someday.
                    self.inning += 1;
                    self.half = Half::Top;
                }
            }
        }
        let cp = super::checkpoint::StateCheckpoint::from_state(self, ended_inning, ended_half);
        self.checkpoints.push(cp);
    }
}
