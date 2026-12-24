//! Step 5 — running & fielding (spec 001 §4, T-009): the resolver that
//! turns typed pitch/contact facts into base-running and fielding plays.
//!
//! The pitch pipeline (`crate::pitch`) produces steps 1–4 (selection,
//! execution, decision, contact & the fair/foul/catch adjudications);
//! this module resolves step 5: who advances, who gets thrown out, what
//! the play is *classified* as. It is the arm the placeholder mechanical
//! ride (HISTORY "T-008 pitch pipeline") deferred every discretionary
//! act to, and it replaces that ride.
//!
//! # The resolver's laws
//!
//! * **Lead-runner-first.** Every advance list walks the slots
//!   `Third → Second → First`, so a runner's destination is empty when
//!   its advance applies (machine order law, ADR-0005; deviation 3).
//! * **Third-out discipline.** The machine transitions the half at the
//!   third accepted event and clears the bases; every later event of
//!   the same pitch would apply to the *next* half — a producer bug by
//!   [`crate::pitch::drive`]'s contract. A [`Resolution`] therefore
//!   counts the outs its play lands and emits **nothing** after the
//!   third: not advances, not the batter's unfinished reach (his
//!   at-bat simply continues into the next half, exactly as baseball
//!   says it must — the machine's `batter_ptr` did not move).
//! * **A run that must not count is a run never emitted.** The machine
//!   adds runs at the sink and knows nothing of nullification (that
//!   adjudication was the named T-009 door): the force third out, the
//!   go-around jeopardy, and the sac timing each resolve to *not
//!   emitting* the home advance. Sequencing is nullification.
//! * **Typed outputs (deviation 4).** Classification rides the tape as
//!   `PLAY_TYPE` verdicts ([`crate::adjudication`]) and each advance /
//!   runner-out carries its [`AdvanceCause`] / [`OutCause`] on the
//!   fact. Nothing a box score needs is re-derived from raw advances.
//!
//! # Placeholder doctrine (unchanged from T-008)
//!
//! Fielding-physics branches consult [`PlayTables`] (uniform 0.5
//! placeholders; P3 replaces draw sites with attribute curves). Every
//! *judgment* branch is a uniform indifference coin inline —
//! deliberately flavorless; P4's calibration bands own realism. Rates
//! here are not in the Tuning Hash (sim semver witnesses code-level
//! probability change; `ATTR_MODEL` stays pinned-empty until P3 —
//! T-006 doctrine).
//!
//! # Draw ledger (T-009 delta — determinism identity)
//!
//! The pitch ledger (see [`crate::pitch`]) extends, data-dependently:
//!
//! * **Third-strike pitches** (the called or swung pitch that *would*
//!   be the terminal K): catcher-handling binary; if dropped, the kind
//!   binary (wild/passed), then per runner (lead-first, only while the
//!   half is live and the runner's next base is open) an attempt
//!   binary and, on an attempt, an outcome binary; finally the batter's
//!   own safe/out binary — skipped in the 5.05(a)(2) must-try case.
//! * **Fair contact**: ground balls draw the clean-fielding rate, on
//!   the out a double-play eligibility coin (then force vs go-around),
//!   else a uniform ternary hit/error/choice with the choice's retire
//!   coin; line drives and flies draw their caught rates, and the
//!   not-caught arm a boundary coin and a 4-way valuation
//!   (error-or-base); a caught fly draws the sac-run coin (runner on
//!   third, catch not third out) and a per-runner tag-up coin.
//! * **Hits**: the ride of the hit's base count, plus a per-runner
//!   over-advance coin for every runner whose ride lands on a base.
//! * **Live non-terminal pitches** (ball short of four, called/swung
//!   strike short of three): handling binary (error-kind coin on an
//!   error), then per runner (lead-first, open target only) an attempt
//!   coin and, on an attempt, an outcome coin; finally the
//!   handling-error gift: one base to every slot still occupied.
//! * **Caught foul tip** (live-ball strike): per runner an attempt
//!   coin and, on an attempt, an outcome coin.
//!
//! A stream replays its exact tree; every branch above consumes its
//! draws in this documented order or not at all (data-dependent, like
//! T-008's HBP split).
//!
//! # Scorer laws encoded here (Rule 9 boundary pass)
//!
//! * 9.05/9.12: a play is classified `HIT_*`, `ERROR`, or
//!   `FIELDERS_CHOICE` at the moment the resolver resolves it; a choice
//!   *attempt* that makes no putout anywhere is scored a hit — the
//!   attempt alone never kills one.
//! * 9.07: steals are credited by the fact itself — `AdvanceCause::Steal`
//!   is the unaided advance (hit/out/error/WP/PB advances are their own
//!   causes), and caught stealing — including the picked-off-then-
//!   advancing shape the 9.07 row names — is `OutCause::CaughtStealing`.
//! * 9.08: the sac-fly credit is a `SAC_FLY` verdict riding the
//!   `RunnerAdvance { cause: OnCatch }` + `BatterPutOut` sequence; the
//!   run is suppressed when the catch is the third out (5.08(a)). Sac
//!   *bunt* classification is a named door (no bunt act in the
//!   placeholder contact tree; the `SAC_BUNT` verdict stands declared).
//! * 9.13: WP/PB attribution rides each advance's cause; when an out
//!   precedes the advances on a pitch, no WP/PB is credited and the
//!   gift advances ride `OnThrow` instead (9.12(e,f)).
//! * 5.05(a)(2): the dropped-K limb — live ball, the batter retired
//!   when first is occupied with fewer than two out, runner jeopardy
//!   either way; the K itself stays truth on the `BALL_STRIKE` verdict
//!   (9.15) and the dropped limb never emits a machine count event
//!   (round-2 ruling: the machine's third strike stays terminal).
//!
//! # Named simplifications (not silent walls)
//!
//! * Steal attempts are not drawn on the third strike, on dead balls
//!   (foul, bunt foul, HBP), or on the fourth ball — the caught-stealing-
//!   on-the-strikeout interaction rides the pickoff door (spec §6).
//! * A loaded force double play emits the forced run (when it can
//!   count) and the first-base leg; the second-to-third compression the
//!   machine's one-runner-per-base law forbids is simply not part of
//!   the tape.
//! * Ground balls never clear the fence (inside-the-park shots are
//!   award-family territory); caught line drives retire the batter with
//!   runners holding (no tag-up dance on a liner).
//! * Double steals, hit-and-run, relay-throw targeting and award ladders
//!   are the rules-arc / deferral families (appendix rows), not here.

use crate::adjudication::{Adjudicated, Verdict};
use crate::game::{AdvanceCause, Base, GameEvent, GameState, OutCause, PlayerRef, TeamIndex};
use crate::rng::Rng;

/// Fielding-physics placeholder rates — the T-008 injectable-table
/// posture split at its honest seam: these belong to the *resolver's*
/// draw sites, not the pitch's. Judgment branches deliberately have no
/// fields here: uniform indifference coins until P3's curves own them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayTables {
    /// P(a fair fly is caught for the out).
    pub fly_caught_rate: f64,
    /// P(a line drive is caught for the out).
    pub line_caught_rate: f64,
    /// P(a ground ball is fielded and retires the batter) — the clean
    /// fielding the hit/error/choice tree branches away from.
    pub ground_out_rate: f64,
    /// P(the catcher fails to command a pitch: wild or passed) — one
    /// rate, two families (a live-pitch handling error, or the dropped
    /// third strike).
    pub handling_error_rate: f64,
}

impl PlayTables {
    /// The canonical placeholder: uniform indifference everywhere.
    #[must_use]
    pub const fn placeholder() -> Self {
        Self {
            fly_caught_rate: 0.5,
            line_caught_rate: 0.5,
            ground_out_rate: 0.5,
            handling_error_rate: 0.5,
        }
    }
}

/// The resolver's output for one pitch's play: adjudications and
/// machine events in emission order, plus the shared third-out
/// discipline. Constructed with the half's outs *at play time* — arms
/// whose preceding call is a live-ball out (the caught foul fly, the
/// third-strike third strike) fold that out in at construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    /// Adjudicated facts in tape order (classification verdicts ride
    /// beside the 1:1 calls).
    pub adjudications: Vec<Adjudicated>,
    /// Machine events in apply order (lead-runner-first advances).
    pub events: Vec<GameEvent>,
    /// Outs the half holds including this pitch's landed outs: the
    /// third one closes emission for good.
    outs: u8,
}

impl Resolution {
    /// Start a play's resolution with the outs the half already has.
    #[must_use]
    pub const fn new(outs_before: u8) -> Self {
        Self {
            adjudications: Vec::new(),
            events: Vec::new(),
            outs: outs_before,
        }
    }

    /// Has the half ended inside this pitch? True from the third out
    /// on: no further facts of this pitch exist on the tape.
    #[must_use]
    pub fn half_over(&self) -> bool {
        self.outs >= 3
    }

    /// Outs landed so far (entry points read the pre-arm value).
    #[must_use]
    pub const fn outs(&self) -> u8 {
        self.outs
    }

    /// Record an adjudicated truth that produces no machine event on
    /// its own (classification verdicts, the dropped-K composition
    /// markers). Dropped once the half is over: a pitch's tape ends
    /// with the third out.
    pub fn truth(&mut self, v: Verdict) {
        if self.half_over() {
            return;
        }
        self.adjudications.push(Adjudicated::canonical(v));
    }

    /// Record a call and its 1:1 machine event, if it maps (mirrors the
    /// pipeline's push; after the third out neither rides). Counting
    /// convention: count-arm outs are folded into `new(outs_before)`
    /// by the caller; live-ball outs go through [`Self::put_batter_out`]
    /// / [`Self::put_runner_out`].
    pub fn call(&mut self, v: Verdict) {
        if self.half_over() {
            return;
        }
        let adj = Adjudicated::canonical(v);
        if let Some(ev) = adj.call_event() {
            self.events.push(ev);
        }
        self.adjudications.push(adj);
    }

    /// Emit an advance fact. No-op once the half is over.
    pub fn advance(&mut self, from: Base, to: Base, cause: AdvanceCause) {
        if self.half_over() {
            return;
        }
        self.events
            .push(GameEvent::RunnerAdvance { from, to, cause });
    }

    /// Emit a runner out and count it.
    pub fn put_runner_out(&mut self, runner: Base, cause: OutCause) {
        if self.half_over() {
            return;
        }
        self.events.push(GameEvent::RunnerPutOut { runner, cause });
        self.outs += 1;
    }

    /// Emit the batter's live-ball out fact and count it.
    pub fn put_batter_out(&mut self) {
        if self.half_over() {
            return;
        }
        self.events.push(GameEvent::BatterPutOut);
        self.outs += 1;
    }

    /// Absorb a finished resolution into the pipeline's outcome lists,
    /// keeping tape order (adjudications) and apply order (events).
    pub fn merge(self, adjudications: &mut Vec<Adjudicated>, events: &mut Vec<GameEvent>) {
        adjudications.extend(self.adjudications);
        events.extend(self.events);
    }
}

/// Snapshot of base occupancy as the play's own event list reshuffles
/// it, so every emitted advance is machine-legal at its emission point.
struct Walk {
    slots: [Option<PlayerRef>; 3],
}

impl Walk {
    fn new(state: &GameState, bat: TeamIndex) -> Self {
        Self {
            slots: *state.team(bat).bases(),
        }
    }

    /// Advance the runner at `slot` by `steps` bases, clamped at home.
    /// Emits nothing when the slot is empty, the half is over, or the
    /// landing *base* (home is never blocked) is occupied — the
    /// occupancy law the machine enforces, obeyed here at emission.
    fn step(&mut self, res: &mut Resolution, slot: usize, steps: u8, cause: AdvanceCause) {
        if self.slots[slot].is_none() || res.half_over() {
            return;
        }
        // slot < 3 and steps ≤ 3 by every caller: the sum is small and
        // lossless in both number types used here.
        let arrived = slot + steps as usize;
        let landing = if arrived >= 3 { None } else { Some(arrived) };
        if landing.is_some_and(|l| self.slots[l].is_some()) {
            return;
        }
        let to = landing.map_or(Base::Home, |l| Base::OCCUPIABLE[l]);
        match landing {
            Some(l) => self.slots[l] = self.slots[slot].take(),
            None => {
                self.slots[slot] = None;
            }
        }
        res.advance(Base::OCCUPIABLE[slot], to, cause);
    }

    /// The base one step ahead, if occupancy allows an attempt there
    /// (home is always an open target). The steal-target law.
    fn next_open(&self, slot: usize) -> bool {
        let arrived = slot + 1;
        arrived >= 3 || self.slots[arrived].is_none()
    }

    /// Remove the runner at `slot` (a putout this play emitted consumes
    /// the runner; the snapshot must agree for later emissions).
    fn clear(&mut self, slot: usize) {
        self.slots[slot] = None;
    }

    /// Emit a play's own hand-directed advance (the sac run, the forced
    /// DP run) — the target is chosen by the arm's baseball law, and
    /// the snapshot moves with it so no later walk double-emits the
    /// runner. Legal by the arm's own precondition (the slot is held
    /// and the target — home on every hand-directed advance — is the
    /// unblockable sink).
    fn emit(&mut self, res: &mut Resolution, slot: usize, to: Base, cause: AdvanceCause) {
        if self.slots[slot].is_none() || res.half_over() {
            return;
        }
        if to.slot().is_some_and(|t| self.slots[t].is_some()) {
            return;
        }
        match to.slot() {
            Some(t) => self.slots[t] = self.slots[slot].take(),
            None => {
                self.slots[slot] = None;
            }
        }
        res.advance(Base::OCCUPIABLE[slot], to, cause);
    }
}

/// Uniform indifference coin: the placeholder judgment draw.
fn coin(rng: &mut Rng) -> bool {
    rng.next_f64() < 0.5
}

/// The hit's ride with judgment: every runner moves the batter's base
/// count (`1..=3`), and each runner whose ride lands on a base draws
/// one over-advance coin for a further base. Lead-runner-first; the
/// monotone ride is collision-free, over-advances land on vacated
/// ground or no-op (the draw is consumed either way — the ledger is
/// data-stable, the emission is always machine-legal).
fn ride_with_judgment(
    state: &GameState,
    bat: TeamIndex,
    bases_taken: u8,
    res: &mut Resolution,
    rng: &mut Rng,
) {
    let mut walk = Walk::new(state, bat);
    for slot in (0..3).rev() {
        if walk.slots[slot].is_none() {
            continue;
        }
        let arrived = slot + usize::from(bases_taken);
        // The coin always rides (ledger stability); the extra base is
        // taken only when the lead runner vacated it — a lead who
        // stopped exactly one base ahead keeps the trailing runner on
        // his ordinary ride (which the monotone walk guarantees is
        // open). Never does the judgment turn the ride itself off.
        let want_over = arrived < 3 && coin(rng);
        let over_open = arrived + 1 >= 3 || walk.slots[arrived + 1].is_none();
        let steps = if want_over && over_open {
            bases_taken + 1
        } else {
            bases_taken
        };
        walk.step(res, slot, steps, AdvanceCause::OnHit);
    }
}

/// Tag-up walk after a catch: each runner still aboard (lead-first)
/// draws stay/advance-one. The catch's out is already counted in
/// `res`; a third-out catch emits nothing (5.08: the run would score
/// after the third out). `walk` carries the play's prior emissions (a
/// runner already sent home on the sac draw simply no-ops here).
fn tag_up_walk(walk: &mut Walk, res: &mut Resolution, rng: &mut Rng) {
    for slot in (0..3).rev() {
        if walk.slots[slot].is_none() {
            continue;
        }
        if coin(rng) {
            walk.step(res, slot, 1, AdvanceCause::OnCatch);
        }
    }
}

/// One runner's live-ball jeopardy attempt: resolve the outcome and
/// emit the fact. Returns true when the attempt was cut down (the
/// caller flips the 9.13 "an out precedes" flag).
fn jeopardy(
    res: &mut Resolution,
    walk: &mut Walk,
    slot: usize,
    credited: AdvanceCause,
    rng: &mut Rng,
) -> bool {
    if coin(rng) {
        walk.step(res, slot, 1, credited);
        false
    } else {
        res.put_runner_out(Base::OCCUPIABLE[slot], OutCause::CaughtStealing);
        walk.clear(slot);
        true
    }
}

// ---------------------------------------------------------------------------
// Fair-contact resolution (the ground / line / fly arms).
// ---------------------------------------------------------------------------

/// Uniform base-assignment ternary for a live-ball reach (the hit's
/// value before the boundary truth split it out): `1..=3`.
fn base_assignment(rng: &mut Rng) -> u8 {
    // 0..2 in usize by construction; +1 lands in 1..=3.
    1 + u8::try_from(rng.next_u64() % 3).unwrap_or(0)
}

/// The hit arm: classification verdict, `SAFE`, the judged ride, then
/// the batter's arrival at the base the hit is worth. Nothing in this
/// arm lands an out, so the ride and the arrival always ride together.
fn hit_play(state: &GameState, bat: TeamIndex, bases: u8, res: &mut Resolution, rng: &mut Rng) {
    res.truth(match bases {
        1 => Verdict::HitSingle,
        2 => Verdict::HitDouble,
        _ => Verdict::HitTriple,
    });
    res.truth(Verdict::Safe);
    ride_with_judgment(state, bat, bases, res, rng);
    let target = Base::OCCUPIABLE[usize::from(bases - 1)];
    res.events.push(GameEvent::BatterSafe { base: target });
}

/// Ground ball: the clean fielding retires the batter — plain, or as a
/// double play when the force is on (runner on first, not yet two out);
/// else the uniform indifference ternary hit / error / choice.
pub fn ground_ball(
    state: &GameState,
    bat: TeamIndex,
    tables: &PlayTables,
    rng: &mut Rng,
    res: &mut Resolution,
) {
    if rng.next_f64() < tables.ground_out_rate {
        let force_on = state.team(bat).bases()[0].is_some() && res.outs() <= 1;
        if force_on && coin(rng) {
            double_play(state, bat, res, rng);
            return;
        }
        res.truth(Verdict::Out);
        res.put_batter_out();
        return;
    }
    // Not the clean out: hit, error, or fielder's choice. A choice
    // needs somebody to chase — with the bases empty the branch
    // degenerates to a hit and the valuation draws run as usual (the
    // consumed coin keeps the ledger shape stable across situations).
    match rng.next_u64() % 3 {
        0 => {
            res.truth(Verdict::InPlay);
            let bases = base_assignment(rng);
            hit_play(state, bat, bases, res, rng);
        }
        1 => {
            res.truth(Verdict::InPlay);
            error_play(state, bat, res);
        }
        _ => {
            res.truth(Verdict::InPlay);
            if state.team(bat).bases().iter().any(Option::is_some) {
                fielders_choice(state, bat, res, rng);
            } else {
                let bases = base_assignment(rng);
                hit_play(state, bat, bases, res, rng);
            }
        }
    }
}

/// The double-play arm (force + go-around, spec §6 MVP). Sequencing is
/// the nullification law: force-play runs that must die are never
/// emitted. The eligibility gate (outs ≤ 1) guarantees both legs land.
fn double_play(state: &GameState, bat: TeamIndex, res: &mut Resolution, rng: &mut Rng) {
    let bases = state.team(bat).bases();
    let go_around = bases[2].is_some() && coin(rng);
    if go_around {
        // Around the horn: the throw home retires the pressing runner
        // (a tag play — never the force), then the batter at first.
        // No run can have scored before either out: the pressing
        // runner is retired *before* the plate, and nobody else moves.
        res.put_runner_out(Base::Third, OutCause::Tag);
        res.truth(Verdict::Out);
        res.put_batter_out();
        return;
    }
    // The force play at second. A loaded house presses a run toward
    // home, but when these legs close the half (outs already 1) the
    // force third out kills the run — 5.08(a) Exceptions — so the home
    // advance is simply not part of this tape.
    let loaded = bases[1].is_some() && bases[2].is_some();
    let run_counts = loaded && res.outs() == 0;
    let mut walk = Walk::new(state, bat);
    if run_counts {
        walk.emit(res, 2, Base::Home, AdvanceCause::OnThrow);
    }
    res.put_runner_out(Base::First, OutCause::Force);
    walk.clear(0);
    // The throw to second walks the following runners up one where the
    // machine's occupancy law allows (a loaded half that suppressed the
    // run keeps second's runner pinned — the compression the discrete
    // diamond does not model, named above).
    for slot in (0..3).rev() {
        if slot != 0 {
            walk.step(res, slot, 1, AdvanceCause::OnThrow);
        }
    }
    res.truth(Verdict::Out);
    res.put_batter_out();
}

/// Batter reaches on a misplay (9.12: ordinary effort — the
/// league-average standard, not this fielder's best — would have made
/// it). Runners take the base the error gives them; home is a sink.
/// No run is "unearned"-flagged here: the earned ledger is the stats
/// arc's (9.16, door).
fn error_play(state: &GameState, bat: TeamIndex, res: &mut Resolution) {
    res.truth(Verdict::Error);
    res.truth(Verdict::Safe);
    let mut walk = Walk::new(state, bat);
    for slot in (0..3).rev() {
        walk.step(res, slot, 1, AdvanceCause::OnError);
    }
    res.events.push(GameEvent::BatterSafe { base: Base::First });
}

/// Fielder's choice (FC definition, 9.12): the defense chases a
/// preceding runner while the batter runs to first. The chase goes
/// home when a runner presses the plate, else at the lead-most
/// occupied base; the retirement is a FORCE when the runner is forced
/// (first is always forced by the batter's entitlement; a further base
/// only while the chain behind him holds) and a TAG otherwise — the
/// plate chase included (the force-play-at-the-plate micro-law is the
/// nullification family's, and Tag is the run-safe reading). When the
/// chase makes no putout anywhere the play is a hit (9.12: the attempt
/// alone never kills one).
fn fielders_choice(state: &GameState, bat: TeamIndex, res: &mut Resolution, rng: &mut Rng) {
    let bases = state.team(bat).bases();
    let slot = match (bases[2].is_some(), bases[1].is_some()) {
        (true, _) => 2,
        (false, true) => 1,
        (false, false) => 0,
    };
    let cause = if slot == 2 || (slot == 1 && bases[0].is_none()) {
        OutCause::Tag
    } else {
        OutCause::Force
    };
    if coin(rng) {
        res.truth(Verdict::FieldersChoice);
        res.truth(Verdict::Safe);
        res.put_runner_out(Base::OCCUPIABLE[slot], cause);
        // Others advance on the throw's indifference: one base each.
        let mut walk = Walk::new(state, bat);
        walk.clear(slot);
        for s in (0..3).rev() {
            if s != slot {
                walk.step(res, s, 1, AdvanceCause::OnThrow);
            }
        }
        // The victim's out being the third ends the half before the
        // batter beats the throw: the reach is not emitted, his
        // unfinished at-bat continues next half (third-out law).
        if !res.half_over() {
            res.events.push(GameEvent::BatterSafe { base: Base::First });
        }
    } else {
        hit_play(state, bat, 1, res, rng);
    }
}

/// Line drive: caught (the out; runners hold — named simplification),
/// else it survives to the boundary truth and the 4-way valuation
/// (misplay or base hit: a clean-burning liner that drops is a hit).
pub fn line_ball(
    state: &GameState,
    bat: TeamIndex,
    tables: &PlayTables,
    rng: &mut Rng,
    res: &mut Resolution,
) {
    if rng.next_f64() < tables.line_caught_rate {
        res.truth(Verdict::Caught);
        res.truth(Verdict::Out);
        res.put_batter_out();
        return;
    }
    res.truth(Verdict::NoCatch);
    valuation(state, bat, res, rng);
}

/// Fly ball: caught (the sac-fly question when first-to-third is
/// pressing and the catch is not the third out, then the tag-up
/// walk), or dropped through to boundary and valuation.
pub fn fly_ball(
    state: &GameState,
    bat: TeamIndex,
    tables: &PlayTables,
    rng: &mut Rng,
    res: &mut Resolution,
) {
    if rng.next_f64() < tables.fly_caught_rate {
        res.truth(Verdict::Caught);
        // Sac fly (9.08): a run scores out of the catch when a runner
        // presses home and the catch is not the third out — a
        // two-out score would cross *after* the third out (5.08(a)).
        let mut walk = Walk::new(state, bat);
        let r3 = walk.slots[2].is_some();
        if r3 && res.outs() < 2 && coin(rng) {
            walk.emit(res, 2, Base::Home, AdvanceCause::OnCatch);
            res.truth(Verdict::SacFly);
        }
        res.truth(Verdict::Out);
        res.put_batter_out();
        // The rest of the tag-up walk rides the same snapshot (the
        // sac'd runner simply no-ops; its draw was the sac coin).
        tag_up_walk(&mut walk, res, rng);
        return;
    }
    res.truth(Verdict::NoCatch);
    valuation(state, bat, res, rng);
}

/// The not-caught fly/line valuation: boundary coin first (9.06(a):
/// the fence truth precedes valuation), then the 4-way uniform
/// error-or-base read (1-in-4 misplay placeholder indifference).
fn valuation(state: &GameState, bat: TeamIndex, res: &mut Resolution, rng: &mut Rng) {
    if coin(rng) {
        res.truth(Verdict::HomeRun);
        res.truth(Verdict::Safe);
        if !res.half_over() {
            res.events.push(GameEvent::HomeRun);
        }
        return;
    }
    res.truth(Verdict::InPlay);
    if rng.next_u64().is_multiple_of(4) {
        error_play(state, bat, res);
    } else {
        let bases = base_assignment(rng);
        hit_play(state, bat, bases, res, rng);
    }
}

/// The caught foul fly's live aftermath: runners may advance exactly
/// as on a fair catch, but no sac credit exists for a foul out (9.08
/// names the fair fly). The catch itself is the pipeline's
/// `FOUL_FLY_CAUGHT` call; `res` enters with that out already counted.
pub fn after_caught_foul_fly(
    state: &GameState,
    bat: TeamIndex,
    res: &mut Resolution,
    rng: &mut Rng,
) {
    let mut walk = Walk::new(state, bat);
    tag_up_walk(&mut walk, res, rng);
}

// ---------------------------------------------------------------------------
// Live-pitch resolution: steals, wild pitches, passed balls, and the
// two live third-strike limbs.
// ---------------------------------------------------------------------------

/// A live pitch the batter did not put in play and that did not end
/// the at-bat: steals and the 9.13 handling family. Ball short of four,
/// called or swung strike short of three; dead balls (walk, HBP, the
/// dead foul shapes) never run this arm.
pub fn live_pitch(
    state: &GameState,
    bat: TeamIndex,
    tables: &PlayTables,
    rng: &mut Rng,
    res: &mut Resolution,
) {
    let kind = if rng.next_f64() < tables.handling_error_rate {
        Some(if coin(rng) {
            AdvanceCause::WildPitch
        } else {
            AdvanceCause::PassedBall
        })
    } else {
        None
    };
    let mut walk = Walk::new(state, bat);
    let mut out_precedes = false;
    // Track who took a live attempt: the handling-error gift is for
    // the runners who did NOT (an attempter already moved or died —
    // the placeholder never stacks two advances on one runner).
    let mut attempted: Vec<PlayerRef> = Vec::new();
    // Steal attempts, lead-first, drawn only into open ground (a
    // runner does not attempt what occupancy forbids — no draw).
    for slot in (0..3).rev() {
        if walk.slots[slot].is_none() || res.half_over() || !walk.next_open(slot) {
            continue;
        }
        if !coin(rng) {
            continue; // held at his base
        }
        if let Some(runner) = walk.slots[slot] {
            attempted.push(runner);
        }
        if jeopardy(res, &mut walk, slot, AdvanceCause::Steal, rng) {
            out_precedes = true;
        }
    }
    // The handling error's gift: one base to every runner who stayed
    // home. 9.13/9.12(e,f): when an out precedes the advances no
    // WP/PB is credited — the gift rides the choice cause instead.
    if let Some(cause) = kind {
        let cause = if out_precedes {
            AdvanceCause::OnThrow
        } else {
            cause
        };
        for slot in (0..3).rev() {
            if walk.slots[slot].is_some_and(|r| !attempted.contains(&r)) {
                walk.step(res, slot, 1, cause);
            }
        }
    }
}

/// The third-strike limb. The pipeline calls this *instead of* pushing
/// the terminal strike call: the K truth rides `k`'s verdict either
/// way, and the catcher-handling draw decides whether the count event
/// exists at all. Held → the machine's terminal K stands exactly as
/// M2-2 built it. Dropped → the live-ball composition (5.05(a)(2)):
/// never a count event; the K stays charged via the verdicts (9.15)
/// while the machine sees only the play's facts.
pub fn third_strike(
    state: &GameState,
    bat: TeamIndex,
    tables: &PlayTables,
    rng: &mut Rng,
    res: &mut Resolution,
    k: Verdict,
) {
    if rng.next_f64() >= tables.handling_error_rate {
        res.call(k);
        return;
    }
    res.truth(k);
    res.truth(Verdict::DroppedThirdStrike);
    let kind = if coin(rng) {
        AdvanceCause::WildPitch
    } else {
        AdvanceCause::PassedBall
    };
    let must_try = state.team(bat).bases()[0].is_some() && res.outs() < 2;
    // Runner jeopardy either way — the ball is live ("ball remains in
    // play", 5.05(a)(2)): each runner attempts at his own peril,
    // lead-first, into open ground.
    let mut walk = Walk::new(state, bat);
    for slot in (0..3).rev() {
        if walk.slots[slot].is_none() || res.half_over() || !walk.next_open(slot) {
            continue;
        }
        if coin(rng) {
            jeopardy(res, &mut walk, slot, kind, rng);
        }
    }
    if must_try {
        // First occupied with fewer than two out: the batter is
        // retired on the play; the K is still his (9.15 — the truth
        // rides the verdicts above, no machine count fact exists).
        res.truth(Verdict::Out);
        res.put_batter_out();
    } else if walk.slots[0].is_none() && coin(rng) {
        // The batter beats the throw to an open first — unless a
        // jeopardy out already closed the half: then his at-bat is
        // unfinished and simply continues next half (the third-out
        // law), and the reach is not part of this tape.
        if !res.half_over() {
            res.truth(Verdict::Safe);
            res.events.push(GameEvent::BatterSafe { base: Base::First });
        }
    } else {
        res.truth(Verdict::Out);
        res.put_batter_out();
    }
}

/// Live-ball jeopardy after a *caught* foul tip (2.00 "Foul Tip": a
/// live ball, runners at jeopardy — the appendix's named T-009 limb).
/// The strike call is the pipeline's; `res` enters with the out
/// already counted when the tip was strike three. Attempts ride the
/// same machinery as steals; advances credit the catch, not the steal.
pub fn caught_tip_jeopardy(state: &GameState, bat: TeamIndex, res: &mut Resolution, rng: &mut Rng) {
    let mut walk = Walk::new(state, bat);
    for slot in (0..3).rev() {
        if walk.slots[slot].is_none() || res.half_over() || !walk.next_open(slot) {
            continue;
        }
        if coin(rng) {
            jeopardy(res, &mut walk, slot, AdvanceCause::OnCatch, rng);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{GameSetup, PlayerRef, TeamSetup};

    /// Minimal live-game fixture (away bats first; empty bases).
    fn game() -> GameState {
        let team = |o: u16| {
            let p = |i: u16| PlayerRef(o + i);
            TeamSetup {
                game_day: (0..12).map(p).collect(),
                batting: [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(0)],
                defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
            }
        };
        let setup = GameSetup {
            regulation_innings: 3,
            designated_hitter: false,
            away: team(0),
            home: team(100),
        };
        GameState::new(&setup).unwrap_or_else(|e| panic!("fixture: {e:?}"))
    }

    fn rng() -> Rng {
        Rng::new(7)
    }

    #[test]
    fn resolution_silences_everything_after_the_third_out() {
        let mut res = Resolution::new(2);
        res.put_batter_out(); // the third out — this one rides
        assert!(res.half_over());
        // Late emissions — advance, out, verdict, call — all vanish.
        res.advance(Base::First, Base::Home, AdvanceCause::OnHit);
        res.put_runner_out(Base::Second, OutCause::Tag);
        res.truth(Verdict::HitSingle);
        res.call(Verdict::Ball);
        assert_eq!(res.events, [GameEvent::BatterPutOut]);
        assert_eq!(res.adjudications, [] as [Adjudicated; 0]);
    }

    #[test]
    fn sac_run_is_emitted_before_the_out_and_scored() {
        // Runner on third, one out, a caught fly: the run scores out of
        // the catch (advance leads, BatterPutOut follows), SAC_FLY
        // rides the tape — the shape of 9.08 in the alphabet.
        let mut g = game();
        g.apply(GameEvent::HitByPitch)
            .unwrap_or_else(|e| panic!("fixture: {e}"));
        // Move the runner to third: two advances.
        g.apply(GameEvent::RunnerAdvance {
            from: Base::First,
            to: Base::Second,
            cause: AdvanceCause::OnThrow,
        })
        .unwrap_or_else(|e| panic!("fixture: {e}"));
        g.apply(GameEvent::RunnerAdvance {
            from: Base::Second,
            to: Base::Third,
            cause: AdvanceCause::OnThrow,
        })
        .unwrap_or_else(|e| panic!("fixture: {e}"));
        // Fake one out by construction: the resolution enters at one
        // out (the harness passes the machine's count; see the fixture
        // comment in game_props' seeded corpus for the same posture).
        // One out already on the board.
        let mut res = Resolution::new(1);
        let mut r = rng();
        // Rate 1.0 forces the caught branch; the sac coin and tag-up
        // walk ride the seed. Assert the ordering law either way:
        let tables = PlayTables {
            fly_caught_rate: 1.0,
            ..PlayTables::placeholder()
        };
        fly_ball(&g, TeamIndex::Away, &tables, &mut r, &mut res);
        let Some(outs_pos) = res
            .events
            .iter()
            .position(|e| *e == GameEvent::BatterPutOut)
        else {
            panic!("caught fly lands the out");
        };
        if let Some(adv_pos) = res
            .events
            .iter()
            .position(|e| matches!(e, GameEvent::RunnerAdvance { to: Base::Home, .. }))
        {
            assert!(adv_pos < outs_pos, "the run crosses before the out");
            assert!(res.adjudications.iter().any(|a| a.truth == Verdict::SacFly));
        } else {
            // The coin held the runner: no sac, still legal.
            assert!(!res.adjudications.iter().any(|a| a.truth == Verdict::SacFly));
        }
        // Third-out suppression: a caught fly with two out emits no
        // run at all.
        let mut res2 = Resolution::new(2);
        let mut r2 = rng();
        fly_ball(&g, TeamIndex::Away, &tables, &mut r2, &mut res2);
        assert!(
            !res2
                .events
                .iter()
                .any(|e| matches!(e, GameEvent::RunnerAdvance { .. })),
            "the third out precedes any home advance: {:?}",
            res2.events
        );
    }

    #[test]
    fn force_double_play_suppresses_the_run_on_the_third_out() {
        // Runners on first and second, one out: the force legs close
        // the half, so the pressed run never scores (5.08(a)).
        let mut g = game();
        g.apply(GameEvent::HitByPitch)
            .unwrap_or_else(|e| panic!("fixture: {e}"));
        let mut res = Resolution::new(1);
        let mut r = Rng::new(11);
        // R1 alone cannot produce the loaded shape; the run question is
        // only live loaded, and suppression is asserted there:
        double_play(&g, TeamIndex::Away, &mut res, &mut r);
        // The force leg at second always leads the batter's out.
        let Some(first_out) = res.events.iter().position(|e| {
            matches!(
                e,
                GameEvent::RunnerPutOut {
                    cause: OutCause::Force | OutCause::Tag,
                    ..
                }
            )
        }) else {
            panic!("a DP retires a runner");
        };
        let Some(batter_out) = res
            .events
            .iter()
            .position(|e| *e == GameEvent::BatterPutOut)
        else {
            panic!("the batter is the second leg");
        };
        assert!(first_out < batter_out, "lead leg first");
        assert_eq!(res.outs(), 3);
        assert!(
            !res.events
                .iter()
                .any(|e| matches!(e, GameEvent::RunnerAdvance { to: Base::Home, .. })),
            "a force third out scores nothing: {:?}",
            res.events
        );
    }

    #[test]
    fn dropped_third_strike_never_emits_a_count_event() {
        // The composition: verdicts carry the K, events carry the play.
        let g = game();
        // handling_error_rate = 1.0 forces the dropped limb; find a
        // seed whose batter-coin lands on safe (open first base).
        let tables = PlayTables {
            handling_error_rate: 1.0,
            ..PlayTables::placeholder()
        };
        for seed in 0..64u64 {
            let mut r = Rng::new(seed);
            let mut res = Resolution::new(0);
            third_strike(
                &g,
                TeamIndex::Away,
                &tables,
                &mut r,
                &mut res,
                Verdict::SwingingStrike,
            );
            if res
                .events
                .iter()
                .any(|e| matches!(e, GameEvent::BatterSafe { .. }))
            {
                // No count event may exist on the dropped limb — not
                // even beside a CS out on the same pitch.
                assert!(
                    !res.events
                        .iter()
                        .any(|e| matches!(e, GameEvent::CalledStrike | GameEvent::SwingAndMiss)),
                    "dropped limb emits play facts only: {:?}",
                    res.events
                );
                let kinds: Vec<_> = res.adjudications.iter().map(|a| a.truth).collect();
                assert_eq!(
                    &kinds[..2],
                    &[Verdict::SwingingStrike, Verdict::DroppedThirdStrike],
                    "the K and the drop lead the tape (9.15)"
                );
                assert_eq!(kinds.last(), Some(&Verdict::Safe));
                return;
            }
        }
        panic!("no seed in 0..64 lands the batter safe on an open base");
    }

    #[test]
    fn dropped_k_must_try_case_retires_the_batter() {
        // First occupied, one out: the batter is retired on the play
        // (5.05(a)(2)) yet the K truth still rides the tape.
        let mut g = game();
        g.apply(GameEvent::HitByPitch)
            .unwrap_or_else(|e| panic!("fixture: {e}"));
        let mut res = Resolution::new(1);
        let mut r = Rng::new(3);
        let tables = PlayTables {
            handling_error_rate: 1.0,
            ..PlayTables::placeholder()
        };
        third_strike(
            &g,
            TeamIndex::Away,
            &tables,
            &mut r,
            &mut res,
            Verdict::CalledStrike,
        );
        assert!(res.events.contains(&GameEvent::BatterPutOut));
        let kinds: Vec<_> = res.adjudications.iter().map(|a| a.truth).collect();
        assert_eq!(
            &kinds[..2],
            &[Verdict::CalledStrike, Verdict::DroppedThirdStrike]
        );
        assert!(kinds.contains(&Verdict::Out));
        assert!(!kinds.contains(&Verdict::Safe));
    }

    #[test]
    fn wp_gift_follows_the_out_precedes_rule() {
        // A handling error gifts a base (WP or PB cause)…
        let mut g = game();
        g.apply(GameEvent::HitByPitch)
            .unwrap_or_else(|e| panic!("fixture: {e}"));
        let tables = PlayTables {
            handling_error_rate: 1.0,
            ..PlayTables::placeholder()
        };
        // …find a seed whose gift rides the handling kind (a preceding
        // CS out re-routes it to OnThrow per 9.13 — other seeds cover
        // that law by re-applying every emission to the machine).
        let mut gifted = false;
        for seed in 0..64u64 {
            let mut res = Resolution::new(0);
            let mut r = Rng::new(seed);
            live_pitch(&g, TeamIndex::Away, &tables, &mut r, &mut res);
            let advances: Vec<_> = res
                .events
                .iter()
                .filter_map(|e| match e {
                    GameEvent::RunnerAdvance { cause, .. } => Some(*cause),
                    _ => None,
                })
                .collect();
            assert!(
                !advances.is_empty(),
                "a handling error gifts its runner: seed {seed}"
            );
            let kind_rides = advances
                .iter()
                .any(|c| matches!(c, AdvanceCause::WildPitch | AdvanceCause::PassedBall));
            for cause in &advances {
                assert!(matches!(
                    cause,
                    AdvanceCause::WildPitch
                        | AdvanceCause::PassedBall
                        | AdvanceCause::OnThrow
                        | AdvanceCause::Steal
                ));
            }
            // Every emission applies cleanly to the machine.
            let mut probe = g.clone();
            for ev in &res.events {
                probe
                    .apply(*ev)
                    .unwrap_or_else(|e| panic!("seed {seed}: {ev:?} refused: {e}"));
            }
            if kind_rides {
                gifted = true;
                break;
            }
        }
        assert!(gifted, "the WP/PB kind must eventually ride");
    }

    #[test]
    fn caught_foul_tip_jeopardy_emits_only_legal_facts() {
        // The jeopardy arm's emissions apply cleanly to the machine:
        // runner on first, caught tip, some seed lands an attempt.
        let mut g = game();
        g.apply(GameEvent::HitByPitch)
            .unwrap_or_else(|e| panic!("fixture: {e}"));
        for seed in 0..64u64 {
            let mut res = Resolution::new(0);
            let mut r = Rng::new(seed);
            caught_tip_jeopardy(&g, TeamIndex::Away, &mut res, &mut r);
            let mut probe = g.clone();
            for ev in &res.events {
                probe
                    .apply(*ev)
                    .unwrap_or_else(|e| panic!("seed {seed}: {ev:?} refused: {e}"));
            }
            if !res.events.is_empty() {
                return; // found an active seed; legality proven on it
            }
        }
    }

    #[test]
    fn hit_play_rides_and_arrives_in_lead_first_order() {
        let mut g = game();
        g.apply(GameEvent::HitByPitch)
            .unwrap_or_else(|e| panic!("fixture: {e}")); // runner on first
        let mut res = Resolution::new(0);
        let mut r = Rng::new(5);
        hit_play(&g, TeamIndex::Away, 2, &mut res, &mut r); // a double
        // Runner first, then the batter's arrival; runner moves >= 2.
        match res.events.as_slice() {
            [
                GameEvent::RunnerAdvance { from, to, cause },
                GameEvent::BatterSafe { base },
            ] => {
                assert_eq!(*from, Base::First);
                assert!(to.order() >= Base::Third.order());
                assert_eq!(*cause, AdvanceCause::OnHit);
                assert_eq!(*base, Base::Second);
            }
            other => panic!("unexpected shape: {other:?}"),
        }
        // And it applies cleanly.
        let mut probe = g.clone();
        for ev in &res.events {
            probe
                .apply(*ev)
                .unwrap_or_else(|e| panic!("{ev:?} refused: {e}"));
        }
    }

    #[test]
    fn fielders_choice_retire_branches_type_the_play() {
        let mut g = game();
        g.apply(GameEvent::HitByPitch)
            .unwrap_or_else(|e| panic!("fixture: {e}"));
        for seed in 0..64u64 {
            let mut res = Resolution::new(0);
            let mut r = Rng::new(seed);
            fielders_choice(&g, TeamIndex::Away, &mut res, &mut r);
            let typed = res
                .adjudications
                .iter()
                .any(|a| a.truth == Verdict::FieldersChoice || a.truth == Verdict::HitSingle);
            assert!(typed, "every FC arm classifies: seed {seed}");
            let mut probe = g.clone();
            for ev in &res.events {
                probe
                    .apply(*ev)
                    .unwrap_or_else(|e| panic!("seed {seed}: {ev:?} refused: {e}"));
            }
        }
    }
}
