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
//! # Ball-in-play arm → `crate::play` (the T-009 resolver)
//!
//! Step 5 (running & fielding judgment) is the [`crate::play`] module:
//! every fair-contact resolution (hits with judged rides, errors,
//! fielder's choice, double plays, sac flies and tag-ups) and every
//! live-pitch arm (steals, wild pitches/passed balls, the dropped-K
//! composition, foul-tip jeopardy) lives there, typing each fact per
//! appendix deviations 3–4. This module produces steps 1–4 and hands
//! the tree to the resolver the moment contact truth exists; the
//! placeholder mechanical ride of T-008 is gone.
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
//! for fair balls, contact-type (3-way) — and the resolver ledger the
//! rest of the pitch (see [`crate::play`] for its documented order).
//! The third-strike arms (called or swung) route to the resolver's
//! handling draw instead of a bare count push; live non-terminal
//! pitches run the steal/handling arm. A stream replays its exact
//! tree; the ledger is the pitch-side mirror of the replay encoder's
//! order-sensitivity contract (ADR-0005).

pub mod reveal;

// The adjudication triple's home is the top-level [`crate::adjudication`]
// module (T-009: play resolution produces `PLAY_TYPE` verdicts beside
// the pitch calls, so the substrate is tape-wide, not pitch-private).
// `pitch` keeps a facade re-export — the public path T-008 shipped on.
pub use crate::adjudication::{Adjudicated, CallKind, UmpireMode, Verdict};

use crate::game::{Field, GameEvent, GameState, PlayerRef, TeamIndex};
use crate::play::{self, PlayTables};
use crate::rng::Rng;

/// One pitch **variant** in the game's closed taxonomy (spec 001 §7).
/// The T-013 grill (2026-12-31) lifted the family-level three-enum to
/// variants in place: `Fastball/Breaking/Offspeed` became
/// `FourSeam/Slider/Changeup` (discriminants kept), `TwoSeam` and
/// `Curve` appended. This enum is the whole pitch taxonomy for both
/// the placeholder pipeline and the pitcher *data* **Arsenal Entry**
/// (T-011 grill: one taxonomy, no content-level tag to drift). The
/// three families survive as the derived [`PitchFamily`] grouping —
/// display and future curve-input context — never stored kinds.
///
/// Taxonomy law: **append-only, never reorder, never renumber** (the
/// discriminants below are the wire-order discipline; `as_str` tokens
/// are corpus law — the tamper battery retires `fastball` as its
/// refused-unknown exemplar). Exotica (slurve, knucklecurve, knuckle,
/// spitter…) joins when an era profile or content consumer asks;
/// every variant earns its row by being thrown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PitchType {
    /// Four-seam heat. (Was `Fastball` — renamed in place, T-013.)
    FourSeam = 0,
    /// Slider — short, late, bite. (Was `Breaking` — T-013.)
    Slider = 1,
    /// Changeup — the offspeed workhorse. (Was `Offspeed` — T-013.)
    Changeup = 2,
    /// Two-seam — arm-side run, ground-ball pitch. (Appended, T-013.)
    TwoSeam = 3,
    /// Curve — big vertical break. (Appended, T-013.)
    Curve = 4,
}

/// The variant taxonomy's derived grouping: which **family** a pitch
/// belongs to. Never stored, never on the wire — a lens on
/// [`PitchType`] for display and (later) curve-input context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PitchFamily {
    /// Four-seam, two-seam.
    Fastball,
    /// Slider, curve.
    Breaking,
    /// Changeup — and every offspeed variant to come.
    Offspeed,
}

impl PitchType {
    /// The placeholder arsenal, draw order — the renamed original
    /// three, so the pipeline's `% 3` draw over discriminants 0/1/2
    /// is byte-identical to the pre-T-013 tree. That discipline is
    /// why the rename moved zero goldens (HISTORY "T-013 grill").
    /// Deliberately NOT the full taxonomy: the placeholder stays
    /// three-wide whatever the taxonomy grows to (ADR-0033 — the sim
    /// reads no content arsenals until T-016).
    pub const ARSENAL: [PitchType; 3] = [Self::FourSeam, Self::Slider, Self::Changeup];

    /// The full taxonomy in wire order — what known-token listings and
    /// distribution code iterate deterministically.
    pub const ALL: [PitchType; 5] = [
        Self::FourSeam,
        Self::Slider,
        Self::Changeup,
        Self::TwoSeam,
        Self::Curve,
    ];

    /// This variant's family — derived grouping, total and static.
    #[must_use]
    pub const fn family(self) -> PitchFamily {
        match self {
            Self::FourSeam | Self::TwoSeam => PitchFamily::Fastball,
            Self::Slider | Self::Curve => PitchFamily::Breaking,
            Self::Changeup => PitchFamily::Offspeed,
        }
    }

    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FourSeam => "four_seam",
            Self::Slider => "slider",
            Self::Changeup => "changeup",
            Self::TwoSeam => "two_seam",
            Self::Curve => "curve",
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
    /// Index into the pitcher's **ordered arsenal** — the slot the
    /// pitch was drawn from (T-014 game-bytes law: every pitch
    /// identifies WHICH entry, taxonomy-agnostic; HISTORY "T-014
    /// grill"). Placeholder era: the index into [`PitchType::ARSENAL`]
    /// selection consumed; T-016: the content arsenal's own order.
    pub slot: u8,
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

/// The producer's probability table set (pitch-phase only, T-009:
/// fielding rates live in [`PlayTables`]). Plain data, injectable: P3
/// replaces the placeholder draw sites with attribute-driven curves
/// fed by content (T-011); until then every pitch-phase draw consults
/// this. The Tuning Hash does not cover table *values* yet — sim semver
/// already witnesses code-level probability changes, and the
/// `ATTR_MODEL` kind stays pinned-empty until P3 (T-006 doctrine).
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
/// the constructor. The resolver's fielding tables ride beside the
/// pitch's (T-009 seam split).
#[derive(Debug, Clone)]
pub struct Pipeline {
    tables: PitchTables,
    play_tables: PlayTables,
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
    pub fn new(
        tables: PitchTables,
        play_tables: PlayTables,
        mode: UmpireMode,
    ) -> Result<Self, ModeRefused> {
        match mode {
            UmpireMode::Canonical => Ok(Self {
                tables,
                play_tables,
                mode,
            }),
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
        // The draw order is golden-frozen: slot draw first (it IS the
        // old `% 3` pitch draw), then col, then row (T-013 discipline:
        // the slot field renames nothing about the stream).
        let slot = u8::try_from(rng.next_u64() % 3).unwrap_or(0);
        let pitch = PitchType::ARSENAL[usize::from(slot)];
        let intended = ZoneCell {
            col: u8::try_from(rng.next_u64() % u64::from(ZONE_EDGE)).unwrap_or(0),
            row: u8::try_from(rng.next_u64() % u64::from(ZONE_EDGE)).unwrap_or(0),
        };
        // ---- Step 2: Execution (placeholder: zero scatter) ----
        let actual = intended;
        let plan = PitchPlan {
            slot,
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
        let bat = state.batting_side();
        let side = state.team(bat);
        let outs = side.outs();
        let two_strikes = side.strikes() == 2;

        if !swing {
            if in_zone {
                // The called third strike is the resolver's handling
                // limb; lesser strikes are plain calls with the live-
                // pitch arm (steals) behind them.
                if two_strikes {
                    self.third_strike(state, bat, rng, &mut out, Verdict::CalledStrike);
                } else {
                    push_adjudicated(&mut out, Verdict::CalledStrike);
                    self.live_pitch(state, bat, rng, &mut out);
                }
                return Some(out);
            }
            // Out of zone: the HBP/ball coin (placeholder indifference
            // — 6.08(b) truth is a P3 zone-judgment curve). HBP is
            // dead; the ball that completes a walk is dead on arrival
            // (the machine's compound); a live ball short of four runs
            // the resolver's arm.
            let verdict = if rng.next_f64() < self.tables.hbp_rate {
                Verdict::HitByPitch
            } else {
                Verdict::Ball
            };
            push_adjudicated(&mut out, verdict);
            if verdict == Verdict::Ball && side.balls() < 3 {
                self.live_pitch(state, bat, rng, &mut out);
            }
            return Some(out);
        }

        // ---- Step 4: Contact ----
        if rng.next_f64() >= self.tables.contact_rate {
            if two_strikes {
                self.third_strike(state, bat, rng, &mut out, Verdict::SwingingStrike);
            } else {
                push_adjudicated(&mut out, Verdict::SwingingStrike);
                self.live_pitch(state, bat, rng, &mut out);
            }
            return Some(out);
        }

        let fair = rng.next_f64() < self.tables.fair_rate;
        if !fair {
            // Foul family — five-way uniform indifference over the OBR
            // call kinds (appendix deviation 2; the machine-event table
            // in [`crate::adjudication`] carries each one's semantics).
            // Two shapes are live-ball after their call: the caught
            // foul fly (tag-up aftermath) and the caught tip (runner
            // jeopardy, the named T-009 limb).
            let foul = match rng.next_u64() % 5 {
                0 => Verdict::FoulGround,
                1 => Verdict::FoulFlyCaught,
                2 => Verdict::FoulTipCaught,
                3 => Verdict::FoulTipUncaught,
                _ => Verdict::BuntFoul,
            };
            match foul {
                Verdict::FoulFlyCaught => {
                    push_adjudicated(&mut out, foul);
                    // The catch is a landed out: the walk enters one
                    // out later, and never runs when it was the third.
                    if outs < 2 {
                        after_catch(state, bat, outs + 1, rng, &mut out);
                    }
                }
                Verdict::FoulTipCaught => {
                    push_adjudicated(&mut out, foul);
                    let outs_after = u8::from(two_strikes).saturating_add(outs);
                    if outs_after < 3 {
                        tip_jeopardy(state, bat, outs_after, rng, &mut out);
                    }
                }
                other => push_adjudicated(&mut out, other),
            }
            return Some(out);
        }

        // ---- Step 5: fair contact — the resolver owns the play ----
        // The FAIR_FOUL call precedes the play; everything after it
        // (valuation, classification, rides, throws) is `crate::play`.
        push_adjudicated(&mut out, Verdict::FairBall);
        let mut res = play::Resolution::new(outs);
        match rng.next_u64() % 3 {
            0 => play::ground_ball(state, bat, &self.play_tables, rng, &mut res),
            1 => play::line_ball(state, bat, &self.play_tables, rng, &mut res),
            _ => play::fly_ball(state, bat, &self.play_tables, rng, &mut res),
        }
        res.merge(&mut out.adjudications, &mut out.events);
        Some(out)
    }

    /// The resolver's third-strike limb (held K → the machine's count
    /// arm; dropped → the live-ball composition, 5.05(a)(2)).
    fn third_strike(
        &self,
        state: &GameState,
        bat: TeamIndex,
        rng: &mut Rng,
        out: &mut PitchOutcome,
        k: Verdict,
    ) {
        let mut res = play::Resolution::new(state.team(bat).outs());
        play::third_strike(state, bat, &self.play_tables, rng, &mut res, k);
        res.merge(&mut out.adjudications, &mut out.events);
    }

    /// The resolver's live-pitch arm (steals, wild/passed handling),
    /// run only when somebody can use it: an empty diamond consumes no
    /// draws (ledger law, [`crate::play`]).
    fn live_pitch(&self, state: &GameState, bat: TeamIndex, rng: &mut Rng, out: &mut PitchOutcome) {
        if !state.team(bat).bases().iter().any(Option::is_some) {
            return;
        }
        let mut res = play::Resolution::new(state.team(bat).outs());
        play::live_pitch(state, bat, &self.play_tables, rng, &mut res);
        res.merge(&mut out.adjudications, &mut out.events);
    }
}

/// Tag-up walk after a caught foul fly (no sac credit — 9.08 names
/// the fair fly). `outs` carries the catch.
fn after_catch(state: &GameState, bat: TeamIndex, outs: u8, rng: &mut Rng, out: &mut PitchOutcome) {
    let mut res = play::Resolution::new(outs);
    play::after_caught_foul_fly(state, bat, &mut res, rng);
    res.merge(&mut out.adjudications, &mut out.events);
}

/// Caught-foul-tip runner jeopardy (2.00 "Foul Tip": live ball).
fn tip_jeopardy(
    state: &GameState,
    bat: TeamIndex,
    outs: u8,
    rng: &mut Rng,
    out: &mut PitchOutcome,
) {
    let mut res = play::Resolution::new(outs);
    play::caught_tip_jeopardy(state, bat, &mut res, rng);
    res.merge(&mut out.adjudications, &mut out.events);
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
/// The drive also carries the tape-side witness: every pitch's full
/// verdict set rides out in [`DriveReport::trail`] (T-010 — the golden
/// game walls pin it), including pitches the walk-off cut mid-list:
/// the trail records what the producer decided, `truncated` records
/// where the apply seam stopped applying it. Tape is truth; the
/// record is the machine; the trail tells both stories per pitch.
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
    let mut trail: Vec<PitchTrail> = Vec::new();
    loop {
        if state.status() != crate::game::Status::Live {
            return Ok(DriveReport { pitches, trail });
        }
        if pitches >= max_pitches {
            return Err(DriveStopped::Runaway { max_pitches });
        }
        let Some(outcome) = pipeline.pitch(state, rng) else {
            // drive checked already; None here means a final landed.
            return Ok(DriveReport { pitches, trail });
        };
        // The principals are captured from the state the producer
        // just saw (T-014): batter and mound as of this pitch, before
        // any of its events move anyone.
        let bat = state.batting_side();
        let batter = state.team(bat).batting()[usize::from(state.team(bat).batter_ptr())];
        let mound = state.team(bat.other()).defense()[Field::Pitcher.index()];
        let PitchOutcome {
            plan,
            adjudications,
            events,
        } = outcome;
        let mut applied_all = true;
        let mut applied_events: Vec<GameEvent> = Vec::new();
        for ev in events {
            if state.status() != crate::game::Status::Live {
                // Walk-off scored mid-play: the remaining calls of
                // this pitch are outside the record (see docs).
                applied_all = false;
                break;
            }
            state.apply(ev).map_err(|e| DriveStopped::Machine {
                event: ev,
                reason: e,
            })?;
            applied_events.push(ev);
        }
        trail.push(PitchTrail {
            plan,
            batter,
            pitcher: mound,
            adjudications,
            applied_events,
            truncated: !applied_all,
        });
        pitches += 1;
        if !applied_all {
            return Ok(DriveReport { pitches, trail });
        }
    }
}

/// One produced pitch as the trail records it (T-010 wall payload;
/// T-014 widened: the plan, the two principals, and the applied
/// events now ride along so the game-bytes record can be lossless —
/// the DUGWALL1 renderer never prints them, so the wall is unchanged,
/// and nothing here reaches a checkpoint digest; HISTORY "T-014
/// grill" witness audit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchTrail {
    /// Selection/execution record of this pitch (slot, variant,
    /// cells) — the plan the producer resolved with.
    pub plan: PitchPlan,
    /// The batter at the plate when this pitch was produced.
    pub batter: PlayerRef,
    /// The pitcher on the mound when this pitch was produced
    /// (`Field::Pitcher`'s holder at pitch time — the slot indexes
    /// THIS player's arsenal).
    pub pitcher: PlayerRef,
    /// The pitch's full verdict set in emission (tape) order — the
    /// producer's whole story, even when the walk-off left part of it
    /// outside the machine's record.
    pub adjudications: Vec<Adjudicated>,
    /// The machine events actually applied for this pitch, in apply
    /// order (a truncated pitch's unapplied tail is not here — it is
    /// outside the record, exactly as `truncated` says).
    pub applied_events: Vec<GameEvent>,
    /// Set when a walk-off cut this pitch's remaining events: every
    /// call after the winning run scored is outside the record.
    pub truncated: bool,
}

/// A completed drive: how many pitches were resolved, and the trail
/// those pitches left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveReport {
    /// Pitches resolved and applied (a walk-off pitch counts once,
    /// even when its tail was truncated).
    pub pitches: u32,
    /// Per-pitch verdict trail in play order (see [`PitchTrail`]).
    pub trail: Vec<PitchTrail>,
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
    use crate::game::PlayerRef;

    #[test]
    fn taxonomy_wire_order_is_append_only() {
        // T-013 grill law: discriminants 0/1/2 are the original family
        // enum's slots, preserved by the rename-in-place; new variants
        // only append. A reorder/renumber here is wire tampering and
        // must die in this test, not in someone's tape.
        assert_eq!(PitchType::FourSeam as u32, 0);
        assert_eq!(PitchType::Slider as u32, 1);
        assert_eq!(PitchType::Changeup as u32, 2);
        assert_eq!(PitchType::TwoSeam as u32, 3);
        assert_eq!(PitchType::Curve as u32, 4);
        let tokens: Vec<&str> = PitchType::ALL.iter().map(|p| p.as_str()).collect();
        assert_eq!(
            tokens,
            ["four_seam", "slider", "changeup", "two_seam", "curve"]
        );
        // Placeholder draw discipline: the trio is the OLD draw space
        // (discriminants 0/1/2) — the `% 3` tree never moved.
        assert_eq!(
            PitchType::ARSENAL,
            [PitchType::FourSeam, PitchType::Slider, PitchType::Changeup]
        );
        // Families are derived and total over the taxonomy.
        assert_eq!(PitchType::FourSeam.family(), PitchFamily::Fastball);
        assert_eq!(PitchType::TwoSeam.family(), PitchFamily::Fastball);
        assert_eq!(PitchType::Slider.family(), PitchFamily::Breaking);
        assert_eq!(PitchType::Curve.family(), PitchFamily::Breaking);
        assert_eq!(PitchType::Changeup.family(), PitchFamily::Offspeed);
    }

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

    // The ride's semantics (lead-runner-first, capped at home, judged
    // over-advances) are owned and tested by `crate::play` since the
    // T-009 resolver replaced the placeholder ride.

    #[test]
    fn non_canonical_umpire_modes_refuse_at_the_front_door() {
        for m in [UmpireMode::Human, UmpireMode::Abs, UmpireMode::Hybrid] {
            let r = Pipeline::new(PitchTables::placeholder(), PlayTables::placeholder(), m);
            let Err(refused) = r else {
                panic!("mode {} must refuse", m.as_str());
            };
            assert_eq!(refused.mode, m);
            assert!(
                refused.to_string().contains("not in this build"),
                "refusal wording: {refused}"
            );
        }
        assert!(
            Pipeline::new(
                PitchTables::placeholder(),
                PlayTables::placeholder(),
                UmpireMode::Canonical
            )
            .is_ok()
        );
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
        let p = Pipeline::new(
            PitchTables::placeholder(),
            PlayTables::placeholder(),
            UmpireMode::Canonical,
        )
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
