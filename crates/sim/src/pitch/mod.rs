//! The pitch pipeline — spec 001 §4 steps 1–5 at **placeholder uniform
//! probabilities** (T-008, M2-3). This is the *producer* end of the
//! [`crate::game`] seam (maintainer ruling 2026-12-23): it reads game
//! state, draws from the game's RNG stream, and emits the atomic
//! [`GameEvent`]s the machine applies — each one wrapped, on the tape,
//! in its [`Adjudicated`] triple (T-140 rides here).
//!
//! # What is placeholder
//!
//! Steps 1–4 run for real in shape, not in numbers:
//!
//! * **Selection** draws a pitch type uniformly from the three-pitch
//!   default arsenal (spec 001 §7's `FF + breaking + offspeed`) and an
//!   intended [`ZoneCell`] uniformly over the [`ZONE_EDGE`]-square grid.
//! * **Execution** is identity scatter — control error is a P3 curve.
//! * **Decision** is a uniform swing/take coin (plate discipline is P3).
//! * **Contact & outcome** resolves through a fixed decision tree whose
//!   branches are uniform-coin/ternary/five-way draws from
//!   [`PitchTables::placeholder`].
//!
//! The placeholder rates are deliberately **uniform indifference**:
//! league aggregates out of these games are farcical (run rates, HR
//! rates, HBP rates). Read nothing into them — that is P4's
//! calibration gate's job, and P3's curves replace this whole table set
//! with a deliberate golden re-bless (HISTORY "M2 build order ruled").
//! What IS real: determinism (fixed draw ledger), the adjudication
//! triples, the OBR call-kind splits (foul family, K type), and the
//! machine-alphabet legality of every emitted event sequence.
//!
//! # Ball-in-play arm (the T-009 seam)
//!
//! Step 5 (running & fielding judgment) is T-009's resolver. Until it
//! exists, the in-play arm runs the **uniform mechanical ride**: every
//! runner rides exactly as many bases as the batter took, capped at
//! home — a triple scores everyone, a single carries first→second and
//! third→home. This is the simplest base-running with correct
//! *baseball shape* (review round 1, 2026-12-24: an earlier legality-
//! only vacate left runners standing on first while the batter
//! doubled — legal occupancy, wrong baseball). Advances stay
//! lead-runner-first, the order T-009 will keep; every discretionary
//! act — holding on a throw, tagging up, scoring from second on a
//! single, advance on the throw — is judgment and arrives with the
//! resolver. The typed contact class survives on the tape as
//! adjudication verdicts, which is exactly what T-009 consumes when it
//! replaces this arm (appendix cross-cutting deviations 3–4).
//!
//! # Walk-off mid-play (the driver's truncation rule)
//!
//! A pitch's event list is applied through [`drive`] (or a loop with
//! the same discipline): when a ride advance scores the winning run
//! the machine ends the game *between* the pitch's events, and the
//! remaining calls — the batter's arrival at the base he was running
//! to — fall outside the record. Rejection purity (M2-2) keeps the
//! machine refusing post-final events; the truncation is the driver's
//! job, never a producer rule-semantics duplication.
//!
//! # Draw ledger (determinism identity)
//!
//! Draws are consumed in a fixed order per pitch, data-dependently
//! (some branches draw nothing): selection (3 `u64` draws), swing
//! (`f64`), then — for a taken pitch out of the zone — the HBP split;
//! for a swung pitch: contact, fair/foul, then foul-kind (5-way) or,
//! for fair balls, contact-type (3-way), fielded/catch result, and for
//! hits the base assignment (4-way). A stream replays its exact tree;
//! the ledger is the pitch-side mirror of the replay encoder's
//! order-sensitivity contract (ADR-0005).

pub mod reveal;

// The adjudication triple's home is the top-level [`crate::adjudication`]
// module (T-009: play resolution produces `PLAY_TYPE` verdicts beside
// the pitch calls, so the substrate is tape-wide, not pitch-private).
// `pitch` keeps a facade re-export — the public path T-008 shipped on.
pub use crate::adjudication::{Adjudicated, CallKind, UmpireMode, Verdict};

use crate::game::{Base, GameEvent, GameState, PlayerRef, TeamIndex};
use crate::rng::Rng;

/// One pitch in the default placeholder arsenal (spec 001 §7's default
/// list: fastball + breaking + offspeed). Real arsenals are pitcher
/// *data* with velocity/movement/command components (P3/T-011); this
/// enum is the placeholder's whole pitch taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PitchType {
    /// Four-seam heat.
    Fastball,
    /// Curve/slider family.
    Breaking,
    /// Changeup splitter family.
    Offspeed,
}

impl PitchType {
    /// The placeholder arsenal, draw order.
    pub const ARSENAL: [PitchType; 3] = [Self::Fastball, Self::Breaking, Self::Offspeed];

    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fastball => "fastball",
            Self::Breaking => "breaking",
            Self::Offspeed => "offspeed",
        }
    }
}

/// Grid edge length of the placeholder **Zone Grid** (GLOSSARY: the 2D
/// partition every pitch targets and lands in). The middle
/// [`ZONE_INNER`]-square is the strike zone; the surrounding ring is
/// ball space. Placeholder geometry — real zone shape is a P3/P4
/// calibration input, but the *cell type* is format-level from day one
/// because pitch records will carry cells.
pub const ZONE_EDGE: u8 = 7;

/// Side length of the strike-zone core inside the grid.
pub const ZONE_INNER: u8 = 3;

/// One Zone Grid cell, `(col, row)` with origin at the catcher's left
/// as seen by the pitcher; `0..ZONE_EDGE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneCell {
    /// Column, `0..ZONE_EDGE`.
    pub col: u8,
    /// Row, `0..ZONE_EDGE`.
    pub row: u8,
}

impl ZoneCell {
    /// Is this cell in the strike-zone core?
    #[must_use]
    pub const fn in_zone(self) -> bool {
        let lo = (ZONE_EDGE - ZONE_INNER) / 2;
        let hi = lo + ZONE_INNER - 1;
        self.col >= lo && self.col <= hi && self.row >= lo && self.row <= hi
    }
}

/// Step 1+2 record: what was selected and where it actually landed.
/// Execution scatter is identity at placeholder rates, so `actual`
/// always equals `intended` today — the two fields exist because the
/// tape format never changes when control error arrives (P3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PitchPlan {
    /// The selected pitch type.
    pub pitch: PitchType,
    /// The intended cell.
    pub intended: ZoneCell,
    /// The actual cell after execution (identity until P3).
    pub actual: ZoneCell,
}

/// One pitch resolved: its plan, its adjudications in tape order, and
/// the machine events the *calls* produce in apply order. Every
/// adjudicated fact of the pitch appears in `adjudications` — pitch
/// call, foul-family split when contact was foul, catch adjudication
/// for flies, the boundary check for home runs, and the batter's
/// safe/out adjudication for every fair ball (T-140: always both
/// fields; canonical mode makes truth = call).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchOutcome {
    /// Selection/execution record.
    pub plan: PitchPlan,
    /// Adjudication triples in emission (tape) order.
    pub adjudications: Vec<Adjudicated>,
    /// Events to apply, already in machine order (advances before the
    /// `BatterSafe`/terminal fact that needs them).
    pub events: Vec<GameEvent>,
}

/// The producer's probability table set. Plain data, injectable: P3
/// replaces the placeholder draw sites with attribute-driven curves
/// fed by content (T-011); until then every draw consults this. The
/// Tuning Hash does not cover table *values* yet — sim semver already
/// witnesses code-level probability changes, and the `ATTR_MODEL`
/// kind stays pinned-empty until P3 lands the real model (T-006
/// doctrine).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitchTables {
    /// P(batter swings) — uniform indifference.
    pub swing_rate: f64,
    /// P(the pitch, if swung at, is contacted).
    pub contact_rate: f64,
    /// P(contact is fair, else the foul family).
    pub fair_rate: f64,
    /// P(a taken pitch outside the zone hits the batter).
    pub hbp_rate: f64,
    /// P(a fair fly ball is caught for an out).
    pub fly_caught_rate: f64,
    /// P(a ground ball retires the batter).
    pub ground_out_rate: f64,
    /// P(a batted line drive is caught for an out).
    pub line_caught_rate: f64,
}

impl PitchTables {
    /// The canonical placeholder table: uniform indifference on every
    /// binary branch (`0.5` — no invented baseball flavor), the ternary
    /// and n-way branches drawing uniformly in the pipeline itself.
    /// Absurd aggregates are the point: P4's bands, not taste, own
    /// realism.
    #[must_use]
    pub const fn placeholder() -> Self {
        Self {
            swing_rate: 0.5,
            contact_rate: 0.5,
            fair_rate: 0.5,
            hbp_rate: 0.5,
            fly_caught_rate: 0.5,
            ground_out_rate: 0.5,
            line_caught_rate: 0.5,
        }
    }
}

/// Why a pipeline refuses to exist. The declared-knob trick at the
/// engine's front door: a regime whose error model is unimplemented
/// cannot produce events, so it is refused rather than approximated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeRefused {
    /// The mode that was asked for.
    pub mode: UmpireMode,
    /// Human-readable refusal (the repo's "not in this build" family).
    pub reason: &'static str,
}

impl core::fmt::Display for ModeRefused {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "umpire_mode {} is {}, not in this build",
            self.mode.as_str(),
            self.reason
        )
    }
}

impl std::error::Error for ModeRefused {}

/// The pitch producer: tables in, events out, umpire regime checked at
/// the constructor.
#[derive(Debug, Clone)]
pub struct Pipeline {
    tables: PitchTables,
    mode: UmpireMode,
}

impl Pipeline {
    /// Build a producer. Canonical mode is the only implemented regime
    /// (ADR-0021 MVP); anything else refuses with "declared" — the same
    /// reject-path posture as a declared Rules Profile knob.
    ///
    /// # Errors
    ///
    /// [`ModeRefused`] when `mode` is not [`UmpireMode::Canonical`].
    pub fn new(tables: PitchTables, mode: UmpireMode) -> Result<Self, ModeRefused> {
        match mode {
            UmpireMode::Canonical => Ok(Self { tables, mode }),
            other => Err(ModeRefused {
                mode: other,
                reason: "declared",
            }),
        }
    }

    /// The regime this producer runs under.
    #[must_use]
    pub const fn mode(&self) -> UmpireMode {
        self.mode
    }

    /// Resolve one pitch against the current state, drawing from the
    /// game's RNG stream. Pure with respect to `state` — the caller
    /// applies [`PitchOutcome::events`]; applying them is the machine's
    /// job, so producer-side legality is asserted, never self-granted.
    ///
    /// Returns `None` when the state is not live — a finished game
    /// pitches nothing, and no fake pitch record is fabricated for the
    /// tape.
    #[must_use]
    pub fn pitch(&self, state: &GameState, rng: &mut Rng) -> Option<PitchOutcome> {
        if state.status() != crate::game::Status::Live {
            return None;
        }

        // ---- Step 1: Selection (uniform over arsenal × grid) ----
        let pitch = PitchType::ARSENAL[usize::try_from(rng.next_u64() % 3).unwrap_or(0)];
        let intended = ZoneCell {
            col: u8::try_from(rng.next_u64() % u64::from(ZONE_EDGE)).unwrap_or(0),
            row: u8::try_from(rng.next_u64() % u64::from(ZONE_EDGE)).unwrap_or(0),
        };
        // ---- Step 2: Execution (placeholder: zero scatter) ----
        let actual = intended;
        let plan = PitchPlan {
            pitch,
            intended,
            actual,
        };
        let in_zone = actual.in_zone();

        let mut out = PitchOutcome {
            plan,
            adjudications: Vec::new(),
            events: Vec::new(),
        };

        // ---- Step 3: Decision (uniform swing/take) ----
        let swing = rng.next_f64() < self.tables.swing_rate;

        if !swing {
            // Taken pitch: called strike in zone; out of zone, the
            // HBP/ball coin (placeholder indifference — 6.08(b) truth
            // is a P3 zone-judgment curve).
            let verdict = if in_zone {
                Verdict::CalledStrike
            } else if rng.next_f64() < self.tables.hbp_rate {
                Verdict::HitByPitch
            } else {
                Verdict::Ball
            };
            push_adjudicated(&mut out, verdict);
            return Some(out);
        }

        // ---- Step 4: Contact & outcome ----
        if rng.next_f64() >= self.tables.contact_rate {
            push_adjudicated(&mut out, Verdict::SwingingStrike);
            return Some(out);
        }

        let fair = rng.next_f64() < self.tables.fair_rate;
        if !fair {
            // Foul family — five-way uniform indifference over the
            // OBR call kinds (appendix deviation 2; the machine-event
            // table in adjudication.rs carries each one's semantics).
            let foul = match rng.next_u64() % 5 {
                0 => Verdict::FoulGround,
                1 => Verdict::FoulFlyCaught,
                2 => Verdict::FoulTipCaught,
                3 => Verdict::FoulTipUncaught,
                _ => Verdict::BuntFoul,
            };
            push_adjudicated(&mut out, foul);
            return Some(out);
        }

        // Fair contact: the FAIR_FOUL call precedes the play.
        push_adjudicated(&mut out, Verdict::FairBall);

        // Contact type: ground / line / fly (uniform; spray and type
        // curves are P3/P4).
        let bat = state.batting_side();
        match rng.next_u64() % 3 {
            0 => {
                // Ground ball: retired or reaches.
                if rng.next_f64() < self.tables.ground_out_rate {
                    push_adjudicated(&mut out, Verdict::Out);
                    out.events.push(GameEvent::BatterPutOut);
                } else {
                    Self::hit(&mut out, state, bat, rng);
                }
            }
            1 => {
                // Line drive: caught or drops.
                if rng.next_f64() < self.tables.line_caught_rate {
                    push_adjudicated(&mut out, Verdict::Caught);
                    push_adjudicated(&mut out, Verdict::Out);
                    out.events.push(GameEvent::BatterPutOut);
                } else {
                    push_adjudicated(&mut out, Verdict::NoCatch);
                    Self::hit(&mut out, state, bat, rng);
                }
            }
            _ => {
                // Fly ball: caught or drops.
                if rng.next_f64() < self.tables.fly_caught_rate {
                    push_adjudicated(&mut out, Verdict::Caught);
                    push_adjudicated(&mut out, Verdict::Out);
                    out.events.push(GameEvent::BatterPutOut);
                } else {
                    push_adjudicated(&mut out, Verdict::NoCatch);
                    Self::hit(&mut out, state, bat, rng);
                }
            }
        }
        Some(out)
    }

    /// The hit arm: boundary check, then base assignment, then the
    /// uniform mechanical ride, then the batter's arrival. Placeholder
    /// semantics: uniform indifference over {single, double, triple,
    /// home run}; every runner rides the same base count, capped at
    /// home (T-009 owns every discretionary act).
    fn hit(out: &mut PitchOutcome, state: &GameState, bat: TeamIndex, rng: &mut Rng) {
        let base_kind = rng.next_u64() % 4;
        if base_kind == 3 {
            // Over the fence: the only event is the machine's compound
            // scoring fact.
            push_adjudicated(out, Verdict::HomeRun);
            push_adjudicated(out, Verdict::Safe);
            out.events.push(GameEvent::HomeRun);
            return;
        }
        push_adjudicated(out, Verdict::InPlay);
        push_adjudicated(out, Verdict::Safe);
        let (target, bases_taken) = match base_kind {
            0 => (Base::First, 1u8),
            1 => (Base::Second, 2),
            _ => (Base::Third, 3),
        };
        // Uniform ride (lead-runner-first, so every destination is
        // empty when its advance applies), then the batter lands.
        out.events
            .extend(mechanical_ride(state.team(bat).bases(), bases_taken));
        out.events.push(GameEvent::BatterSafe { base: target });
    }
}

/// Push an adjudicated fact and its machine event (if the call maps
/// 1:1) as a pair, keeping tape and event lists in lockstep.
fn push_adjudicated(out: &mut PitchOutcome, verdict: Verdict) {
    let adj = Adjudicated::canonical(verdict);
    if let Some(ev) = adj.call_event() {
        out.events.push(ev);
    }
    out.adjudications.push(adj);
}

/// The uniform mechanical ride a hit produces at placeholder semantics:
/// every runner advances exactly `bases_taken` (`1..=3`) bases, capped
/// at home (reaching or passing home scores — [`Base::Home`] is the
/// machine's sink). Emitted **lead-runner-first** (descending slots),
/// so a runner's destination is always empty when its advance applies:
/// the mapping `s ↦ s + k` is strictly increasing, and everything
/// capped is consumed as a run.
///
/// This is mechanical *shape*, not judgment: T-009 replaces it with
/// fielded-ball resolution (hold on the throw, tag-up, advance on the
/// play).
fn mechanical_ride(bases: &[Option<PlayerRef>; 3], bases_taken: u8) -> Vec<GameEvent> {
    let mut evs = Vec::with_capacity(3);
    for (slot, occupant) in bases.iter().enumerate().rev() {
        if occupant.is_none() {
            continue;
        }
        // slot < 3, bases_taken <= 3: sum ≤ 5 in usize — no truncation
        // anywhere in this walk.
        let arrived = slot + bases_taken as usize;
        let to = if arrived >= 3 {
            Base::Home
        } else {
            Base::OCCUPIABLE[arrived]
        };
        evs.push(GameEvent::RunnerAdvance {
            from: Base::OCCUPIABLE[slot],
            to,
            cause: crate::game::AdvanceCause::OnHit,
        });
    }
    evs
}

/// Drive a whole game: resolve pitches and apply their calls until the
/// machine ends the game, or a runaway guard trips. The pitch-loop the
/// property harness (and later T-010's headless game) drives.
///
/// Walk-off semantics (review round 1, 2026-12-24): a play can score
/// the winning run *mid-list* (a ride advance homes the go-ahead run,
/// then the pitch's `BatterSafe` would follow). The machine ends the
/// game the instant that run scores and — by M2-2 rejection purity —
/// refuses every later event. That is baseball truth, not a producer
/// bug: the record stops at the winning run, so the driver stops
/// applying the pitch's remaining calls and reports the game Final.
/// A producer that pre-trimmed its own lists would duplicate the
/// machine's walk-off law upstream; truncation lives here, at the
/// apply seam.
///
/// # Errors
///
/// Returns [`DriveStopped::Machine`] if the machine refuses any emitted
/// event while the game was still live — a producer bug (the pipeline
/// must otherwise only emit legal sequences; refusal is a bug report,
/// never a retry), or [`DriveStopped::Runaway`] if `max_pitches`
/// elapses without a final.
pub fn drive(
    state: &mut GameState,
    pipeline: &Pipeline,
    rng: &mut Rng,
    max_pitches: u32,
) -> Result<DriveReport, DriveStopped> {
    let mut pitches = 0u32;
    loop {
        if state.status() != crate::game::Status::Live {
            return Ok(DriveReport { pitches });
        }
        if pitches >= max_pitches {
            return Err(DriveStopped::Runaway { max_pitches });
        }
        let Some(outcome) = pipeline.pitch(state, rng) else {
            // drive checked already; None here means a final landed.
            return Ok(DriveReport { pitches });
        };
        for ev in outcome.events {
            if state.status() != crate::game::Status::Live {
                // Walk-off scored mid-play: the remaining calls of
                // this pitch are outside the record (see docs).
                return Ok(DriveReport {
                    pitches: pitches + 1,
                });
            }
            state.apply(ev).map_err(|e| DriveStopped::Machine {
                event: ev,
                reason: e,
            })?;
        }
        pitches += 1;
    }
}

/// A completed drive: how many pitches were resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveReport {
    /// Pitches resolved and applied.
    pub pitches: u32,
}

/// Why a drive stopped short of a final.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveStopped {
    /// The machine refused a produced event: a producer bug, reported
    /// with the offending event and the rule.
    Machine {
        /// The refused event.
        event: GameEvent,
        /// The rule that refused it.
        reason: crate::game::ApplyError,
    },
    /// The runaway guard tripped before the game ended.
    Runaway {
        /// The cap that was reached.
        max_pitches: u32,
    },
}

impl core::fmt::Display for DriveStopped {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Machine { event, reason } => {
                write!(f, "producer emitted an illegal event {event:?}: {reason}")
            }
            Self::Runaway { max_pitches } => {
                write!(f, "no final within {max_pitches} pitches")
            }
        }
    }
}

impl std::error::Error for DriveStopped {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_core_is_the_middle_square() {
        // 7×7 with a 3×3 core: cells 2..=4 on both axes.
        assert!(ZoneCell { col: 2, row: 2 }.in_zone());
        assert!(ZoneCell { col: 4, row: 4 }.in_zone());
        assert!(!ZoneCell { col: 1, row: 2 }.in_zone());
        assert!(!ZoneCell { col: 2, row: 5 }.in_zone());
        assert!(!ZoneCell { col: 0, row: 0 }.in_zone());
        let edge = ZONE_EDGE - 1;
        assert!(
            !ZoneCell {
                col: edge,
                row: edge
            }
            .in_zone()
        );
    }

    #[test]
    fn mechanical_ride_carries_every_runner_with_the_batter() {
        use Base::{First, Home, Second, Third};
        let b = |f, s, t| [f, s, t];
        let r = |i| Some(PlayerRef(i));
        // Single with runners on first and third: both ride — third
        // scores (capped), first takes second. Lead runner first.
        let evs = mechanical_ride(&b(r(1), None, r(3)), 1);
        assert_eq!(
            evs,
            vec![
                GameEvent::RunnerAdvance {
                    from: Third,
                    to: Home,
                    cause: crate::game::AdvanceCause::OnHit
                },
                GameEvent::RunnerAdvance {
                    from: First,
                    to: Second,
                    cause: crate::game::AdvanceCause::OnHit
                },
            ]
        );
        // Double, bases loaded: second and third score (capped), the
        // first-base runner rides two to third.
        let evs = mechanical_ride(&b(r(1), r(2), r(3)), 2);
        assert_eq!(
            evs,
            vec![
                GameEvent::RunnerAdvance {
                    from: Third,
                    to: Home,
                    cause: crate::game::AdvanceCause::OnHit
                },
                GameEvent::RunnerAdvance {
                    from: Second,
                    to: Home,
                    cause: crate::game::AdvanceCause::OnHit
                },
                GameEvent::RunnerAdvance {
                    from: First,
                    to: Third,
                    cause: crate::game::AdvanceCause::OnHit
                },
            ]
        );
        // Triple with runners on first and second: everyone scores
        // (review round 1's named case).
        let evs = mechanical_ride(&b(r(1), r(2), None), 3);
        assert_eq!(
            evs,
            vec![
                GameEvent::RunnerAdvance {
                    from: Second,
                    to: Home,
                    cause: crate::game::AdvanceCause::OnHit
                },
                GameEvent::RunnerAdvance {
                    from: First,
                    to: Home,
                    cause: crate::game::AdvanceCause::OnHit
                },
            ]
        );
        // Bases empty: nobody rides.
        assert_eq!(
            mechanical_ride(&b(None, None, None), 2),
            [] as [GameEvent; 0]
        );
    }

    #[test]
    fn non_canonical_umpire_modes_refuse_at_the_front_door() {
        for m in [UmpireMode::Human, UmpireMode::Abs, UmpireMode::Hybrid] {
            let r = Pipeline::new(PitchTables::placeholder(), m);
            let Err(refused) = r else {
                panic!("mode {} must refuse", m.as_str());
            };
            assert_eq!(refused.mode, m);
            assert!(
                refused.to_string().contains("not in this build"),
                "refusal wording: {refused}"
            );
        }
        assert!(Pipeline::new(PitchTables::placeholder(), UmpireMode::Canonical).is_ok());
    }

    #[test]
    fn live_state_produces_a_canonical_pitch() {
        // The Option contract on the live side; the dead side (None)
        // is exercised by drive() reaching Final in the integration
        // harness.
        let setup = crate::game::GameSetup {
            regulation_innings: 3,
            designated_hitter: false,
            away: test_team(0),
            home: test_team(100),
        };
        let g = GameState::new(&setup).unwrap_or_else(|e| panic!("fixture: {e:?}"));
        let p = Pipeline::new(PitchTables::placeholder(), UmpireMode::Canonical)
            .unwrap_or_else(|e| panic!("canonical builds: {e}"));
        let mut rng = Rng::new(1);
        let out = p.pitch(&g, &mut rng);
        let Some(out) = out else {
            panic!("live state must produce a pitch");
        };
        assert_ne!(out.adjudications, [] as [Adjudicated; 0]);
        assert_eq!(out.adjudications[0].truth, out.adjudications[0].call);
    }

    fn test_team(o: u16) -> crate::game::TeamSetup {
        let p = |i: u16| PlayerRef(o + i);
        crate::game::TeamSetup {
            game_day: (0..12).map(p).collect(),
            batting: [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(0)],
            defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
        }
    }
}
