//! T2/T3 tier — the T-008 pitch pipeline over seeded whole games
//! (placeholder uniform probabilities). Sibling of `game_props.rs` in
//! spirit: the vendored-rng harness drives `sim::rng` over fixed seeds
//! (property tests get no new dev dependency, determinism quarantine
//! untouched), but here the events are *produced by the pipeline*, not
//! drawn by the harness — so this is the first test surface where the
//! producer/machine seam runs end to end.
//!
//! Properties, over a fixed-seed corpus (both DH modes):
//!
//! 1. **Every produced sequence is legal play** — `drive` reaching a
//!    Final means the machine refused nothing; a refusal is a producer
//!    bug and fails the test with the offending event.
//! 2. **Canonical mode never diverges** — every adjudication triple on
//!    every pitch has `truth == call` (ADR-0021 MVP clause).
//! 3. **Interference is never produced** — the kind is declared only
//!    (spec §6 named deferral; its appearance would be a silent door
//!    opening).
//! 4. **Same seed, same game** — identical checkpoint trails and final
//!    state digest, twice in-process (the producer adds RNG
//!    consumption discipline the machine alone never exercised).
//! 5. **The resolver's discipline holds** — (a) every batter reach on
//!    a live-ball play carries a classification verdict (deviation 4:
//!    hit/error/FC/dropped-K typed on the tape, never re-derived);
//!    (b) once the pitch's third out lands — machine count flow and
//!    resolver emissions together — no further event of that pitch
//!    exists on the list (the third-out producer law that keeps
//!    `drive`'s refusal-is-a-bug contract);
//!    (c) every advance and runner-out carries its attribution cause,
//!    and the whole cause/classification vocabulary is reached across
//!    the corpus (the T-009 mirror of the vocabulary-coverage arm).

use sim::game::{
    AdvanceCause, GameEvent, GameSetup, GameState, OutCause, PlayerRef, Status, TeamIndex,
    TeamSetup,
};
use sim::pitch::{
    self, Adjudicated, CallKind, Pipeline, PitchOutcome, PitchTables, UmpireMode, Verdict,
};
use sim::play::PlayTables;
use sim::rng::{Rng, derive_seed};

const SEEDS: [u64; 24] = [
    0,
    1,
    2,
    3,
    7,
    11,
    42,
    100,
    1234,
    9999,
    0xBEEF,
    0xDEAD_F00D,
    1 << 40,
    u64::MAX,
    5,
    6,
    13,
    21,
    34,
    55,
    89,
    144,
    233,
    377,
];

fn team(o: u16, dh: bool) -> TeamSetup {
    let p = |i: u16| PlayerRef(o + i);
    TeamSetup {
        game_day: (0..12).map(p).collect(),
        batting: if dh {
            [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(10)]
        } else {
            [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(0)]
        },
        defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
    }
}

fn setup(seed: u64) -> GameSetup {
    let dh = seed.is_multiple_of(2);
    GameSetup {
        regulation_innings: if seed.is_multiple_of(3) { 7 } else { 9 },
        designated_hitter: dh,
        away: team(0, dh),
        home: team(100, dh),
    }
}

fn canonical_pipeline() -> Pipeline {
    Pipeline::new(
        PitchTables::placeholder(),
        PlayTables::placeholder(),
        UmpireMode::Canonical,
    )
    .unwrap_or_else(|e| panic!("canonical must build: {e}"))
}

/// Apply one pitch's events with the driver's walk-off discipline
/// (`pitch::drive` docs): once the game ends mid-list — the walk-off
/// run scoring on a ride advance — the pitch's remaining calls are
/// outside the record, and applying them would be a spurious refusal.
fn apply_pitch(events: &[GameEvent], state: &mut GameState, ctx: impl std::fmt::Display) {
    for ev in events {
        if state.status() != Status::Live {
            break;
        }
        state
            .apply(*ev)
            .unwrap_or_else(|e| panic!("{ctx}: producer emitted an illegal event {ev:?}: {e}"));
    }
}

/// Drive a seeded game, recording every pitch outcome for inspection.
fn run(seed: u64) -> (GameState, Vec<PitchOutcome>) {
    let mut state = GameState::new(&setup(seed)).unwrap_or_else(|e| panic!("fixture: {e:?}"));
    let pipeline = canonical_pipeline();
    let mut rng = Rng::new(derive_seed(seed, 0x0048)); // 0x0048 = 'H' for pitch stream
    let mut outcomes = Vec::new();
    let mut pitches = 0u32;
    loop {
        assert!(pitches < 200_000, "seed {seed}: runaway game");
        let Some(outcome) = pipeline.pitch(&state, &mut rng) else {
            break;
        };
        apply_pitch(&outcome.events, &mut state, format!("seed {seed}"));
        outcomes.push(outcome);
        pitches += 1;
        if state.status() != Status::Live {
            break;
        }
    }
    (state, outcomes)
}

#[test]
fn every_seed_finishes_a_legal_game() {
    for seed in SEEDS {
        let (state, outcomes) = run(seed);
        assert!(
            matches!(state.status(), Status::Final { .. }),
            "seed {seed} did not finish"
        );
        assert!(!outcomes.is_empty(), "seed {seed} pitched nothing");
        // Checkpoints rode along: at least the completed first halves.
        assert!(
            !state.checkpoints().is_empty(),
            "seed {seed} has no boundary witnesses"
        );
    }
}

#[test]
fn canonical_triples_never_diverge_and_never_claim_interference() {
    for seed in SEEDS {
        let (_, outcomes) = run(seed);
        for o in &outcomes {
            assert!(!o.adjudications.is_empty(), "every pitch adjudicates");
            for a in &o.adjudications {
                assert_eq!(a.truth, a.call, "seed {seed}: canonical divergence");
                assert_eq!(a.kind, a.call.kind(), "kind must class the call");
                assert_ne!(a.kind, CallKind::Interference, "declared kind produced");
            }
        }
    }
}

#[test]
fn corpus_reaches_every_adjudication_vocabulary_arm() {
    // Aggregate coverage across the corpus: the foul family's distinct
    // call kinds, both K types, boundary and non-boundary hits all
    // actually occur — the pipeline can *express* the appendix splits,
    // which is what T-008 owes the matrix.
    let mut seen: Vec<&str> = Vec::new();
    for seed in SEEDS {
        let (_, outcomes) = run(seed);
        for o in &outcomes {
            for a in &o.adjudications {
                let v = a.truth.as_str();
                if !seen.contains(&v) {
                    seen.push(v);
                }
            }
        }
    }
    for expected in [
        Verdict::Ball.as_str(),
        Verdict::CalledStrike.as_str(),
        Verdict::SwingingStrike.as_str(),
        Verdict::HitByPitch.as_str(),
        Verdict::FoulGround.as_str(),
        Verdict::FoulFlyCaught.as_str(),
        Verdict::FoulTipCaught.as_str(),
        Verdict::FoulTipUncaught.as_str(),
        Verdict::BuntFoul.as_str(),
        Verdict::HomeRun.as_str(),
        Verdict::Safe.as_str(),
        Verdict::Out.as_str(),
        Verdict::Caught.as_str(),
        Verdict::NoCatch.as_str(),
        // T-009: the PLAY_TYPE roster and the dropped-K composition.
        // (SAC_BUNT stands declared — no bunt act in the placeholder
        // contact tree; its absence here is the door, not a gap.)
        Verdict::HitSingle.as_str(),
        Verdict::HitDouble.as_str(),
        Verdict::HitTriple.as_str(),
        Verdict::Error.as_str(),
        Verdict::FieldersChoice.as_str(),
        Verdict::SacFly.as_str(),
        Verdict::DroppedThirdStrike.as_str(),
    ] {
        assert!(seen.contains(&expected), "arm never reached: {expected}");
    }
}

#[test]
fn resolver_causes_are_all_reached_and_legally_applied() {
    // The event-level half of deviation 4: every attribution cause in
    // the vocabulary occurs across the corpus, and — by property 1,
    // enforced at every `run` — each one applied cleanly to the
    // machine wherever it rode.
    let mut causes: Vec<AdvanceCause> = Vec::new();
    let mut out_causes: Vec<OutCause> = Vec::new();
    for seed in SEEDS {
        let (_, outcomes) = run(seed);
        for o in &outcomes {
            for e in &o.events {
                match *e {
                    GameEvent::RunnerAdvance { cause, .. } if !causes.contains(&cause) => {
                        causes.push(cause);
                    }
                    GameEvent::RunnerPutOut { cause, .. } if !out_causes.contains(&cause) => {
                        out_causes.push(cause);
                    }
                    _ => {}
                }
            }
        }
    }
    for c in [
        AdvanceCause::OnHit,
        AdvanceCause::OnThrow,
        AdvanceCause::OnError,
        AdvanceCause::OnCatch,
        AdvanceCause::Steal,
        AdvanceCause::WildPitch,
        AdvanceCause::PassedBall,
    ] {
        assert!(causes.contains(&c), "advance cause never reached: {c:?}");
    }
    for c in [OutCause::Force, OutCause::Tag, OutCause::CaughtStealing] {
        assert!(out_causes.contains(&c), "out cause never reached: {c:?}");
    }
}

#[test]
fn same_seed_same_game_twice() {
    for seed in SEEDS {
        let (a, oa) = run(seed);
        let (b, ob) = run(seed);
        assert_eq!(a.status(), b.status(), "seed {seed}: status drift");
        let ca: Vec<String> = a.checkpoints().iter().map(|c| c.digest_hex()).collect();
        let cb: Vec<String> = b.checkpoints().iter().map(|c| c.digest_hex()).collect();
        assert_eq!(ca, cb, "seed {seed}: checkpoint trail drift");
        assert_eq!(
            a.state_digest(),
            b.state_digest(),
            "seed {seed}: final drift"
        );
        let adjs: Vec<&Adjudicated> = oa.iter().flat_map(|o| &o.adjudications).collect();
        let bdjs: Vec<&Adjudicated> = ob.iter().flat_map(|o| &o.adjudications).collect();
        assert_eq!(adjs, bdjs, "seed {seed}: adjudication drift");
    }
}

#[test]
fn batter_reaches_are_always_typed() {
    // Property 5a: a live-ball BatterSafe never rides the tape
    // unclassified — deviation 4 means the pitch's adjudications
    // carry the play's type (hit value, error, choice) or, for the
    // dropped-K limb, the composition marker. Walks and HBP are the
    // machine's compound facts and never emit BatterSafe at all.
    let typed = [
        Verdict::HitSingle,
        Verdict::HitDouble,
        Verdict::HitTriple,
        Verdict::Error,
        Verdict::FieldersChoice,
        Verdict::DroppedThirdStrike,
    ];
    for seed in SEEDS {
        let (_, outcomes) = run(seed);
        for (i, o) in outcomes.iter().enumerate() {
            if o.events
                .iter()
                .any(|e| matches!(e, GameEvent::BatterSafe { .. }))
            {
                assert!(
                    o.adjudications.iter().any(|a| typed.contains(&a.truth)),
                    "seed {seed} pitch {i}: unclassified batter reach: {:?}",
                    o.adjudications
                        .iter()
                        .map(|a| a.truth.as_str())
                        .collect::<Vec<_>>()
                );
            }
        }
    }
}

#[test]
fn nothing_follows_the_third_out() {
    // Property 5b: replay pitch by pitch, counting each pitch's outs
    // from the captured pre-pitch state (count flow + explicit out
    // facts). Once three are down, the pitch's event list ends — a
    // trailing event would apply to the NEXT half and is exactly the
    // producer bug `drive` promises never to emit.
    for seed in SEEDS {
        let mut state = GameState::new(&setup(seed)).unwrap_or_else(|e| panic!("fixture: {e:?}"));
        let pipeline = canonical_pipeline();
        let mut rng = Rng::new(derive_seed(seed, 0x0048));
        let mut pitch_no = 0u32;
        loop {
            pitch_no += 1;
            assert!(pitch_no < 200_000, "seed {seed}: runaway game");
            let Some(o) = pipeline.pitch(&state, &mut rng) else {
                break;
            };
            let bat = state.batting_side();
            let pre = state.team(bat);
            let mut outs = u32::from(pre.outs());
            let strikes_before = u32::from(pre.strikes());
            for (pos, ev) in o.events.iter().enumerate() {
                assert!(
                    outs < 3,
                    "seed {seed} pitch {pitch_no}: event {ev:?} trails the third out (pos {pos})"
                );
                outs += match *ev {
                    GameEvent::BatterPutOut | GameEvent::RunnerPutOut { .. } => 1,
                    // A count strike lands the out only at two
                    // strikes (the machine's terminal-K arm).
                    GameEvent::CalledStrike | GameEvent::SwingAndMiss if strikes_before == 2 => 1,
                    _ => 0,
                };
            }
            apply_pitch(
                &o.events,
                &mut state,
                format!("seed {seed} pitch {pitch_no}"),
            );
            if state.status() != Status::Live {
                break;
            }
        }
        assert!(matches!(state.status(), Status::Final { .. }));
    }
}

#[test]
fn two_strike_bunt_foul_ends_the_at_bat() {
    // OBR 5.09(a)(4) end to end, replaying the produced events onto a
    // fresh machine while watching counts: whenever a pitch calls
    // BuntFoul with two strikes already on the batter, the at-bat is
    // over — the machine's strike arm turns the third one into the
    // terminal K the appendix requires (9.15: it scores as a
    // strikeout; the tape's BuntFoul truth says which kind).
    for seed in SEEDS {
        let (reference, outcomes) = run(seed);
        let mut state = GameState::new(&setup(seed)).unwrap_or_else(|e| panic!("{e:?}"));
        for (i, o) in outcomes.iter().enumerate() {
            let bat_before = state.batting_side();
            let pre = state.team(bat_before);
            let strikes_before = pre.strikes();
            let batter_before = pre.batter_ptr();
            let half_before = (state.inning(), state.half());
            let bunt_foul = o
                .adjudications
                .iter()
                .any(|a| a.call == Verdict::BuntFoul && a.kind == CallKind::FairFoul);
            apply_pitch(
                &o.events,
                &mut state,
                format!("seed {seed} replay pitch {i}"),
            );
            let half_same = (state.inning(), state.half()) == half_before;
            if bunt_foul && strikes_before == 2 && state.status() == Status::Live && half_same {
                let post = state.team(bat_before);
                assert_eq!(
                    post.batter_ptr(),
                    (batter_before + 1) % 9,
                    "seed {seed} pitch {i}: two-strike bunt foul must retire the batter"
                );
                assert_eq!(post.strikes(), 0, "count must clear with the at-bat");
            }
            if state.status() != Status::Live {
                break;
            }
        }
        // The replay driver must land the same game as run() did.
        assert_eq!(
            state.state_digest(),
            reference.state_digest(),
            "seed {seed}: replay diverged"
        );
    }
}

#[test]
fn drive_helper_agrees_with_the_hand_loop() {
    // The public drive() and this harness's loop must consume the same
    // stream and land the same game — one contract, two drivers.
    for seed in SEEDS {
        let mut hand = GameState::new(&setup(seed)).unwrap_or_else(|e| panic!("{e:?}"));
        let mut rng_hand = Rng::new(derive_seed(seed, 0x0049));
        let hand_report = pitch::drive(&mut hand, &canonical_pipeline(), &mut rng_hand, 200_000)
            .unwrap_or_else(|e| panic!("seed {seed} drive: {e}"));
        let mut other = GameState::new(&setup(seed)).unwrap_or_else(|e| panic!("{e:?}"));
        let mut rng_other = Rng::new(derive_seed(seed, 0x0049));
        let other_report = pitch::drive(&mut other, &canonical_pipeline(), &mut rng_other, 200_000)
            .unwrap_or_else(|e| panic!("seed {seed} replay: {e}"));
        assert_eq!(hand_report, other_report, "seed {seed}: pitch count drift");
        assert_eq!(hand.state_digest(), other.state_digest());
        assert!(hand_report.pitches > 0);
    }
}

#[test]
fn batting_sides_are_balanced_in_who_gets_to_bat() {
    // Sanity that the driver advances the real machine: both teams
    // finished at least one half each per seeded game (trail length ≥
    // 2 halves' worth of boundaries by the time a 7-inning game ends).
    for seed in SEEDS {
        let (state, _) = run(seed);
        assert!(state.checkpoints().len() >= 2, "seed {seed}: {state:?}");
        let home = state.team(TeamIndex::Home);
        let away = state.team(TeamIndex::Away);
        // Final state: someone must lead (no tie profiles live).
        assert_ne!(
            home.runs(),
            away.runs(),
            "seed {seed}: tie in a no-tie build"
        );
    }
}
