//! T2 property tier — vendored-rng harness (maintainer ruling 2026-12-23:
//! property tests drive the sim's own xoroshiro stream, not a new dev
//! dependency: deterministic by construction, quarantine stays pristine,
//! no regressions files because there are no floating draws anywhere in
//! the rules layer).
//!
//! Properties, over 48 fixed-seed random games (both DH modes):
//! 1. **Legal play never violates invariants** — conservation of runs
//!    (the harness counts expected runs independently), out/count bounds,
//!    roster containment, nine distinct batters and fielders, base
//!    occupancy sanity.
//! 2. **Rejection purity** — every refused event leaves the state
//!    digest byte-identical.
//! 3. **Replay determinism** — the same seed yields the identical
//!    checkpoint trail and final digest, twice, in-process.
//!
//! Seeded corpus, zero retries: a failure here is a bug, not weather.

use sim::game::{
    AdvanceCause, Base, GameEvent, GameSetup, GameState, OutCause, PlayerRef, Status, TeamIndex,
    TeamSetup,
};
use sim::rng::{Rng, derive_seed};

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
    GameSetup {
        regulation_innings: if seed.is_multiple_of(3) { 7 } else { 9 },
        designated_hitter: seed.is_multiple_of(2),
        away: team(0, seed.is_multiple_of(2)),
        home: team(100, seed.is_multiple_of(2)),
    }
}

fn occupied(t: &sim::game::TeamState) -> usize {
    t.bases().iter().filter(|b| b.is_some()).count()
}

fn loaded(t: &sim::game::TeamState) -> bool {
    occupied(t) == 3
}

/// Every event legal in the current state (for the batting side, plus
/// a substitution from it), chosen against public accessors only — the
/// same view a future tape driver would have.
fn legal_events(g: &GameState) -> Vec<GameEvent> {
    let bat = g.batting_side();
    let t = g.team(bat);
    let mut out = vec![
        GameEvent::Ball,
        GameEvent::Ball,
        GameEvent::CalledStrike,
        GameEvent::SwingAndMiss,
        GameEvent::Foul,
        GameEvent::Foul,
        GameEvent::BatterPutOut,
        GameEvent::HomeRun,
        GameEvent::HitByPitch,
    ];
    // Walk and HBP force only the chain from first (OBR 5.06(b)(3)(B)) —
    // always applicable, so always offered.
    for base in Base::OCCUPIABLE {
        let Some(bs) = base.slot() else { continue };
        if t.bases()[bs].is_none() {
            out.push(GameEvent::BatterSafe { base });
        }
    }
    for from in Base::OCCUPIABLE {
        let Some(fs) = from.slot() else { continue };
        if t.bases()[fs].is_none() {
            continue;
        }
        for to in [Base::Second, Base::Third, Base::Home] {
            if to.order() > from.order() && to.slot().is_none_or(|ts| t.bases()[ts].is_none()) {
                out.push(GameEvent::RunnerAdvance {
                    from,
                    to,
                    cause: AdvanceCause::OnHit,
                });
            }
        }
        out.push(GameEvent::RunnerPutOut {
            runner: from,
            cause: OutCause::CaughtStealing,
        });
    }
    // A fresh-body substitution from the batting side, when one exists.
    if let (Some(out_p), Some(fresh)) = (
        t.participants().first().copied(),
        t.game_day().iter().copied().find(|p| {
            !t.participants().contains(p) && !t.retired().contains(p) && !is_opponent(g, *p)
        }),
    ) {
        out.push(GameEvent::Substitute {
            out: out_p,
            r#in: fresh,
        });
    }
    out
}

fn is_opponent(g: &GameState, p: PlayerRef) -> bool {
    let opp = g.batting_side().other();
    g.team(opp).game_day().contains(&p)
}

/// One always-available illegal event for the purity probe.
fn illegal_event(g: &GameState) -> GameEvent {
    let t = g.team(g.batting_side());
    if t.bases()[0].is_some() {
        GameEvent::BatterSafe { base: Base::First }
    } else {
        GameEvent::RunnerAdvance {
            from: Base::First,
            to: Base::Home,
            cause: AdvanceCause::Steal,
        }
    }
}

fn check_invariants(g: &GameState) {
    for side in TeamIndex::ALL {
        let t = g.team(side);
        // Nine distinct batters, pointer in range.
        let mut seen: Vec<PlayerRef> = Vec::new();
        for b in t.batting() {
            assert!(!seen.contains(b), "duplicate batter {b:?}");
            seen.push(*b);
        }
        assert!(usize::from(t.batter_ptr()) < 9);
        // Nine distinct fielders, none retired.
        let mut seen: Vec<PlayerRef> = Vec::new();
        for d in t.defense() {
            assert!(!seen.contains(d), "duplicate fielder {d:?}");
            assert!(
                !t.retired().contains(d),
                "retired player {d:?} still fielding"
            );
            seen.push(*d);
        }
        // Nobody retired holds a batting slot; containment everywhere.
        for b in t.batting() {
            assert!(
                !t.retired().contains(b),
                "retired player {b:?} still in the order"
            );
            assert!(
                t.game_day().contains(b),
                "batter {b:?} off the game-day roster"
            );
        }
        for d in t.defense() {
            assert!(
                t.game_day().contains(d),
                "fielder {d:?} off the game-day roster"
            );
        }
        for r in t.retired() {
            assert!(t.game_day().contains(r), "retired {r:?} off the roster");
            assert!(
                !t.participants().contains(r),
                "{r:?} both retired and active"
            );
        }
        // Count and out bounds.
        assert!(t.outs() <= 2, "three outs must transition the half");
        assert!(t.balls() <= 3);
        assert!(t.strikes() <= 2);
        // Base occupancy distinct.
        let mut on: Vec<PlayerRef> = Vec::new();
        for b in t.bases().iter().flatten() {
            assert!(!on.contains(b), "two runners on one base ({b:?})");
            assert!(
                t.participants().contains(b),
                "runner {b:?} not a participant"
            );
            on.push(*b);
        }
    }
    assert!(g.inning() >= 1);
    if let Status::Final { result } = g.status() {
        let (away, home) = (
            g.team(TeamIndex::Away).runs(),
            g.team(TeamIndex::Home).runs(),
        );
        match result {
            sim::game::FinalResult::Away => assert!(away > home),
            sim::game::FinalResult::Home => assert!(home > away),
            sim::game::FinalResult::Tie => unreachable!("no tie profile exists yet"),
        }
    }
}

/// Run one seeded game; return its trail + final fingerprint.
fn play(seed: u64) -> RunRecord {
    let mut rng = Rng::new(derive_seed(seed, 0xC0FFEE));
    let mut g = GameState::new(&setup(seed)).unwrap_or_else(|e| panic!("template setup: {e:?}"));
    let mut expected_runs = [0u32; 2];
    let mut substitutions = 0usize;
    let mut boundaries = 0usize;
    let mut steps = 0usize;

    while g.status() == Status::Live {
        steps += 1;
        assert!(
            steps < 500_000,
            "seed {seed}: random legal play must terminate"
        );

        // Rejection purity: probe one always-illegal fact per step.
        let before = g.state_digest();
        let bad = illegal_event(&g);
        assert!(
            g.apply(bad).is_err(),
            "seed {seed}: illegal event accepted: {bad:?}"
        );
        assert_eq!(
            g.state_digest(),
            before,
            "seed {seed}: rejection mutated state"
        );

        let options = legal_events(&g);
        assert!(!options.is_empty(), "dead state: no legal events");
        let idx = usize::try_from(
            rng.next_u64() % u64::try_from(options.len()).unwrap_or_else(|e| panic!("len: {e}")),
        )
        .unwrap_or_else(|e| panic!("props: {e}"));
        let ev = options[idx];

        // Independent run accounting for conservation checks.
        let bat_side = g.batting_side();
        let bat = bat_side.index();
        let side = g.team(bat_side);
        let side_outs = side.outs();
        let delta: u32 = match ev {
            GameEvent::HomeRun => {
                1 + u32::try_from(occupied(side)).unwrap_or_else(|e| panic!("count: {e}"))
            }
            GameEvent::RunnerAdvance { to: Base::Home, .. } => 1,
            GameEvent::Ball if side.balls() >= 3 && loaded(side) => 1,
            GameEvent::HitByPitch if loaded(side) => 1,
            _ => 0,
        };
        expected_runs[bat] += delta;
        if matches!(ev, GameEvent::Substitute { .. }) {
            substitutions += 1;
        }

        g.apply(ev)
            .unwrap_or_else(|e| panic!("seed {seed}: legal event refused: {e} / {ev:?}"));
        check_invariants(&g);

        // Independent boundary count: the third out of a half is exactly
        // when the machine records a checkpoint (2 outs before, 0 after —
        // end_half resets; nothing else can do that).
        if side_outs == 2 && g.team(bat_side).outs() == 0 {
            boundaries += 1;
        }
        assert_eq!(
            g.checkpoints().len(),
            boundaries,
            "seed {seed}: checkpoint trail lost a boundary"
        );
    }

    RunRecord {
        trail: g.checkpoints().iter().map(|c| c.digest_hex()).collect(),
        final_digest: g.state_digest(),
        runs: [
            g.team(TeamIndex::Away).runs(),
            g.team(TeamIndex::Home).runs(),
        ],
        expected_runs,
        steps,
        substitutions,
        max_inning: g.inning(),
    }
}

struct RunRecord {
    trail: Vec<String>,
    final_digest: [u8; 32],
    runs: [u16; 2],
    expected_runs: [u32; 2],
    steps: usize,
    substitutions: usize,
    max_inning: u32,
}

#[test]
fn seeded_corpus_games_honor_every_invariant() {
    let mut finished = 0usize;
    let mut subs = 0usize;
    let mut deepest = 0u32;
    let mut walked_off = 0usize;
    for seed in 0..48u64 {
        let r = play(seed);
        // Conservation: independently counted runs must match the board.
        assert_eq!(
            u32::from(r.runs[0]),
            r.expected_runs[0],
            "seed {seed} away runs"
        );
        assert_eq!(
            u32::from(r.runs[1]),
            r.expected_runs[1],
            "seed {seed} home runs"
        );
        assert!(r.runs[0] > 0 || r.runs[1] > 0 || r.max_inning > 9);
        if r.steps > 0 {
            finished += 1;
        }
        subs += r.substitutions;
        deepest = deepest.max(r.max_inning);
        if r.max_inning > 9 {
            walked_off += 1;
        }
    }
    assert_eq!(finished, 48, "every game terminates");
    assert!(subs > 48, "the corpus exercised substitutions: {subs}");
    assert!(
        deepest > 9 || walked_off > 0,
        "extras get played by the corpus"
    );
}

#[test]
fn same_seed_same_tape_same_truth() {
    // Replay determinism of the *machine* (whole-game double-run lives
    // in the CI gate; this is the per-seed in-process twin).
    for seed in [0u64, 7, 13, 41] {
        let a = play(seed);
        let b = play(seed);
        assert_eq!(a.trail, b.trail, "seed {seed}: checkpoint trail diverged");
        assert_eq!(
            a.final_digest, b.final_digest,
            "seed {seed}: final state diverged"
        );
        assert_eq!(a.runs, b.runs);
    }
}
