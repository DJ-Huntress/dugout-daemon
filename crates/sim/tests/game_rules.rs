//! T-007 rules-layer integration tests: count flow, base occupancy,
//! substitution legality, innings and game end, checkpoints.
//!
//! Team templates (offset `o`): defense is `o+0..o+8` (pitcher `o+0`);
//! DH mode batting is `o+1..o+9` with the DH at `o+10`; no-DH batting
//! puts the pitcher at slot 8; game day carries twelve bodies so bench
//! substitutions always have a legal target at `o+11` (DH mode) and
//! `o+10`/`o+11` (no-DH).

use sim::game::{
    AdvanceCause, ApplyError, Base, Field, FinalResult, GameEvent, GameSetup, GameState, Half,
    OutCause, PlayerRef, Status, TeamIndex, TeamSetup,
};

fn team_dh(o: u16) -> TeamSetup {
    let p = |i: u16| PlayerRef(o + i);
    TeamSetup {
        game_day: (0..12).map(p).collect(),
        batting: [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(10)],
        defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
    }
}

fn team_no_dh(o: u16) -> TeamSetup {
    let p = |i: u16| PlayerRef(o + i);
    TeamSetup {
        game_day: (0..12).map(p).collect(),
        batting: [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(0)],
        defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
    }
}

fn setup(dh: bool) -> GameSetup {
    GameSetup {
        regulation_innings: 9,
        designated_hitter: dh,
        away: if dh { team_dh(0) } else { team_no_dh(0) },
        home: if dh { team_dh(100) } else { team_no_dh(100) },
    }
}

fn game(dh: bool) -> GameState {
    GameState::new(&setup(dh)).unwrap_or_else(|e| panic!("template setup: {e:?}"))
}

/// Three easy outs, batting side over.
fn three_outs(g: &mut GameState) {
    for _ in 0..3 {
        g.apply(GameEvent::BatterPutOut)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
}

/// Assert an event is refused and hand back the rule that refused it
/// (the repo denies `unwrap_err`; match-helper is the loader precedent).
fn refused(g: &mut GameState, ev: GameEvent) -> ApplyError {
    match g.apply(ev) {
        Ok(()) => panic!("expected refusal: {ev:?}"),
        Err(e) => e,
    }
}

// ---- setup legality ----

#[test]
fn setup_rejects_duplicate_batter() {
    let mut s = setup(true);
    s.away.batting[4] = s.away.batting[1];
    let errs = s.validate();
    assert!(
        errs.iter()
            .any(|e| e.path == "away.batting[4]" && e.message.contains("bats twice")),
        "{errs:?}"
    );
}

#[test]
fn setup_rejects_player_off_game_day() {
    let mut s = setup(true);
    s.home.batting[0] = PlayerRef(404);
    let errs = s.validate();
    assert!(
        errs.iter()
            .any(|e| e.path == "home.batting[0]" && e.message.contains("strict containment")),
        "{errs:?}"
    );
}

#[test]
fn dh_setup_refuses_pitcher_in_the_order() {
    let mut s = setup(true);
    s.away.batting[8] = PlayerRef(0); // pitcher takes the DH slot
    let errs = s.validate();
    assert!(
        errs.iter()
            .any(|e| e.message.contains("the DH bats in the pitcher's place")),
        "{errs:?}"
    );
}

#[test]
fn no_dh_setup_refuses_pitcher_absent_from_the_order() {
    let mut s = setup(false);
    s.away.batting[8] = PlayerRef(11); // pitcher vanishes, bench arrives
    let errs = s.validate();
    assert!(
        errs.iter()
            .any(|e| e.message.contains("the pitcher is the ninth batter")),
        "{errs:?}"
    );
}

#[test]
fn dh_setup_requires_ten_bodies() {
    let mut s = setup(true);
    s.away.game_day.truncate(9);
    s.away.batting[8] = PlayerRef(9); // keep containment while shrinking
    let errs = s.validate();
    assert!(
        errs.iter().any(|e| e.message.contains("ten bodies")),
        "{errs:?}"
    );
}

#[test]
fn zero_regulation_innings_refused() {
    let mut s = setup(true);
    s.regulation_innings = 0;
    assert!(s.validate().iter().any(|e| e.path == "regulation_innings"));
}

// ---- count flow ----

#[test]
fn fourth_ball_is_a_walk_and_two_strike_foul_holds() {
    let mut g = game(true);
    let batter = g.team(TeamIndex::Away).batting()[0];
    for _ in 0..3 {
        g.apply(GameEvent::Ball)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
    assert_eq!(g.team(TeamIndex::Away).balls(), 3);
    g.apply(GameEvent::Ball)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // the fourth is the walk itself
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.bases()[0], Some(batter));
    assert_eq!((t.balls(), t.strikes()), (0, 0));
    assert_eq!(t.batter_ptr(), 1);

    // Two strikes, then fouls: the count sticks at two…
    for _ in 0..2 {
        g.apply(GameEvent::CalledStrike)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
    for _ in 0..4 {
        g.apply(GameEvent::Foul)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
    assert_eq!(g.team(TeamIndex::Away).strikes(), 2);
    assert_eq!(g.team(TeamIndex::Away).outs(), 0);
    // …and the next swingmiss is the strikeout.
    g.apply(GameEvent::SwingAndMiss)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let t = g.team(TeamIndex::Away);
    assert_eq!((t.outs(), t.strikes()), (1, 0));
    assert_eq!(t.batter_ptr(), 2);
}

#[test]
fn walk_forces_only_the_chain_from_first() {
    // OBR 5.06(b)(3)(B): the first-base runner always vacates; further
    // runners vacate only while the chain behind them holds. Here:
    // runners on first and third (second empty) — the third-base
    // runner is NOT forced, and no run scores.
    let mut g = game(true);
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // A on first
    g.apply(GameEvent::BatterSafe { base: Base::Third })
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // B on third
    let a = g.team(TeamIndex::Away).bases()[0].unwrap_or_else(|| panic!("A aboard first"));
    let b = g.team(TeamIndex::Away).bases()[2].unwrap_or_else(|| panic!("B aboard third"));
    for _ in 0..4 {
        g.apply(GameEvent::Ball)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
    let t = g.team(TeamIndex::Away);
    let walked = t.batting()[2]; // third batter of the frame
    assert_eq!(t.bases(), &[Some(walked), Some(a), Some(b)]);
    assert_eq!(t.runs(), 0, "the unforced third-base runner stays put");
}

#[test]
fn two_runner_walk_chain_pushes_first_and_second() {
    // Chain of two: first and second occupied, third empty — both
    // forced; third base receives the second-base runner; no run.
    let mut g = game(true);
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::BatterSafe { base: Base::Second })
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let a = g.team(TeamIndex::Away).bases()[0].unwrap_or_else(|| panic!("A aboard first"));
    for _ in 0..4 {
        g.apply(GameEvent::Ball)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.bases()[1], Some(a), "first-base runner forced to second");
    assert!(t.bases()[2].is_some(), "chain extended to third");
    assert_eq!(t.runs(), 0);
}

#[test]
fn loaded_walk_forces_every_runner_up_and_scores_one() {
    let mut g = game(true);
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::BatterSafe { base: Base::Second })
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::BatterSafe { base: Base::Third })
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let first = g.team(TeamIndex::Away).bases()[0];
    let second = g.team(TeamIndex::Away).bases()[1];
    for _ in 0..4 {
        g.apply(GameEvent::Ball)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.runs(), 1);
    assert_eq!(t.bases()[1], first, "runner from first went to second");
    assert_eq!(t.bases()[2], second, "runner from second went to third");
    assert!(t.bases()[0].is_some(), "the walked batter occupies first");
}

// ---- bases and advances ----

#[test]
fn advance_legality_matrix() {
    let mut g = game(true);
    // backward / in place
    let err = refused(
        &mut g,
        GameEvent::RunnerAdvance {
            from: Base::First,
            to: Base::First,
            cause: AdvanceCause::OnHit,
        },
    );
    assert!(matches!(err, ApplyError::AdvanceBackward { .. }), "{err}");
    // from an empty base
    let err = refused(
        &mut g,
        GameEvent::RunnerAdvance {
            from: Base::Third,
            to: Base::Home,
            cause: AdvanceCause::Steal,
        },
    );
    assert!(matches!(err, ApplyError::BaseUnoccupied { .. }), "{err}");
    // into an occupied base
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let err = refused(&mut g, GameEvent::BatterSafe { base: Base::First });
    assert!(
        matches!(err, ApplyError::BaseOccupied { base: Base::First }),
        "{err}"
    );
    // batter cannot "reach" home
    let err = refused(&mut g, GameEvent::BatterSafe { base: Base::Home });
    assert!(matches!(err, ApplyError::AdvanceSkipsHome), "{err}");
    // first to second: legal, first empties as second was empty
    // (legality never consults the cause — Steal applies the same here)
    g.apply(GameEvent::RunnerAdvance {
        from: Base::First,
        to: Base::Second,
        cause: AdvanceCause::Steal,
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
}

#[test]
fn caught_stealing_is_an_out_and_the_bat_continues() {
    let mut g = game(true);
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // runner aboard, at-bat over
    g.apply(GameEvent::Ball)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // next batter's count starts
    let ptr_before = g.team(TeamIndex::Away).batter_ptr();
    g.apply(GameEvent::RunnerAdvance {
        from: Base::First,
        to: Base::Second,
        cause: AdvanceCause::Steal,
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::RunnerPutOut {
        runner: Base::Second,
        cause: OutCause::CaughtStealing,
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.outs(), 1);
    assert!(t.bases()[1].is_none());
    assert_eq!(
        t.balls(),
        1,
        "the live count rode through the caught stealing"
    );
    assert_eq!(t.batter_ptr(), ptr_before, "the at-bat was never disturbed");
}

#[test]
fn home_run_clears_and_scores_everyone_plus_batter() {
    let mut g = game(true);
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::BatterSafe { base: Base::Second })
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::BatterSafe { base: Base::Third })
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::HomeRun)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.runs(), 4);
    assert_eq!(t.bases(), &[None; 3]);
}

// ---- innings, game end, checkpoints ----

#[test]
fn third_out_transitions_the_half_and_records_a_checkpoint() {
    let mut g = game(true);
    three_outs(&mut g);
    assert_eq!(g.half(), Half::Bottom);
    assert_eq!(g.inning(), 1);
    assert_eq!(g.team(TeamIndex::Away).outs(), 0);
    let cps = g.checkpoints();
    assert_eq!(cps.len(), 1);
    assert_eq!((cps[0].inning, cps[0].half_ended), (1, Half::Top));
}

#[test]
fn tie_at_regulation_end_opens_extra_innings() {
    let mut g = game(true);
    for inning in 1..=9 {
        three_outs(&mut g); // top
        assert!(g.status() == Status::Live);
        three_outs(&mut g); // bottom
        if inning < 9 {
            assert_eq!(g.inning(), inning + 1);
            assert_eq!(g.half(), Half::Top);
        }
    }
    assert_eq!(
        g.status(),
        Status::Live,
        "scoreless games keep playing (spec §6)"
    );
    assert_eq!((g.inning(), g.half()), (10, Half::Top));
    assert_eq!(g.checkpoints().len(), 18);
}

#[test]
fn walk_off_ends_the_game_mid_half() {
    let mut g = game(true);
    for _ in 0..8 {
        three_outs(&mut g);
        three_outs(&mut g);
    }
    three_outs(&mut g); // top 9th done
    assert_eq!((g.inning(), g.half()), (9, Half::Bottom));
    g.apply(GameEvent::HomeRun)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // home leads: instant walk-off
    assert_eq!(
        g.status(),
        Status::Final {
            result: FinalResult::Home
        }
    );
    // The last checkpoint is the last completed half (top 9th).
    let cps = g.checkpoints();
    assert_eq!(cps.len(), 17);
    assert_eq!((cps[16].inning, cps[16].half_ended), (9, Half::Top));
    // A finished game refuses facts.
    let err = refused(&mut g, GameEvent::Ball);
    assert!(matches!(err, ApplyError::GameFinished), "{err}");
}

#[test]
fn away_lead_survives_the_bottom_and_wins() {
    let mut g = game(true);
    // Away scores in the top of the 9th.
    for _ in 0..8 {
        three_outs(&mut g);
        three_outs(&mut g);
    }
    g.apply(GameEvent::HomeRun)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // away 1, top 9th
    three_outs(&mut g); // top 9th done
    three_outs(&mut g); // home never answers
    assert_eq!(
        g.status(),
        Status::Final {
            result: FinalResult::Away
        }
    );
    assert_eq!(g.checkpoints().len(), 18);
    assert_eq!((g.inning(), g.half()), (9, Half::Bottom));
    assert_eq!(g.team(TeamIndex::Away).runs(), 1);
}

#[test]
fn leading_home_team_never_bats_last_frame() {
    // OBR: with a lead to keep, the home team does not bat in the
    // bottom of the final regulation frame — the game ends after top.
    let mut g = game(true);
    for _ in 0..7 {
        three_outs(&mut g);
        three_outs(&mut g);
    }
    three_outs(&mut g); // top 8th
    g.apply(GameEvent::HomeRun)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // home 1, bottom 8th
    three_outs(&mut g); // bottom 8th done -> top 9th
    assert_eq!((g.inning(), g.half()), (9, Half::Top));
    assert_eq!(g.status(), Status::Live, "a lead to keep waits for top");
    three_outs(&mut g); // top 9th done; home holds the lead
    assert_eq!(
        g.status(),
        Status::Final {
            result: FinalResult::Home
        }
    );
    // The bottom of the 9th is never played; 17 halves completed, the
    // last checkpoint being the top of the 9th itself.
    assert_eq!(g.checkpoints().len(), 17);
    let last = g
        .checkpoints()
        .last()
        .unwrap_or_else(|| panic!("trail nonempty"));
    assert_eq!((last.inning, last.half_ended), (9, Half::Top));
}

#[test]
fn walk_off_walk_is_a_real_walk_off() {
    // The full-house force can score the winning run: bases loaded,
    // one down, bottom of the 9th, tie game — the fourth ball wins it.
    let mut g = game(true);
    for _ in 0..8 {
        three_outs(&mut g);
        three_outs(&mut g);
    }
    three_outs(&mut g); // top 9th
    g.apply(GameEvent::BatterPutOut)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // one down
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::BatterSafe { base: Base::Second })
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    g.apply(GameEvent::BatterSafe { base: Base::Third })
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    for _ in 0..3 {
        g.apply(GameEvent::Ball)
            .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    }
    assert_eq!(g.status(), Status::Live, "full count, full house, tied");
    g.apply(GameEvent::Ball)
        .unwrap_or_else(|e| panic!("rules fixture: {e}")); // scores, wins
    assert_eq!(g.team(TeamIndex::Home).runs(), 1);
    assert_eq!(
        g.status(),
        Status::Final {
            result: FinalResult::Home
        }
    );
}

// ---- substitutions ----

#[test]
fn dh_mode_relief_pitching_leaves_the_order_alone() {
    let mut g = game(true);
    let pitcher = PlayerRef(0);
    let reliever = PlayerRef(11);
    g.apply(GameEvent::Substitute {
        out: pitcher,
        r#in: reliever,
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.defense()[Field::Pitcher.index()], reliever);
    assert!(
        !t.batting().contains(&reliever),
        "the DH still owns the slot"
    );
    assert_eq!(t.retired(), &[pitcher]);
    assert!(t.participants().contains(&reliever));
}

#[test]
fn no_dh_relief_pitcher_inherits_the_batting_slot() {
    let mut g = game(false);
    let pitcher = PlayerRef(0);
    let reliever = PlayerRef(11);
    g.apply(GameEvent::Substitute {
        out: pitcher,
        r#in: reliever,
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.defense()[sim::game::Field::Pitcher.index()], reliever);
    assert_eq!(
        t.batting()[8],
        reliever,
        "the ninth hitter is the new pitcher"
    );
}

#[test]
fn pinch_runner_replaces_the_aboard_runner() {
    let mut g = game(true);
    let runner = PlayerRef(1); // batting slot 0
    g.apply(GameEvent::HitByPitch)
        .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    assert_eq!(g.team(TeamIndex::Away).bases()[0], Some(runner));
    g.apply(GameEvent::Substitute {
        out: runner,
        r#in: PlayerRef(11),
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let t = g.team(TeamIndex::Away);
    assert_eq!(t.bases()[0], Some(PlayerRef(11)));
    assert_eq!(t.retired(), &[runner]);
}

#[test]
fn substitution_rejections_are_named_and_pure() {
    let mut g = game(true);
    let cases = [
        (
            GameEvent::Substitute {
                out: PlayerRef(0),
                r#in: PlayerRef(999),
            },
            true,
        ), // not on day
        (
            GameEvent::Substitute {
                out: PlayerRef(0),
                r#in: PlayerRef(0),
            },
            true,
        ), // same player
        (
            GameEvent::Substitute {
                out: PlayerRef(11),
                r#in: PlayerRef(10),
            },
            true,
        ), // out not participant
    ];
    for (ev, _) in cases {
        let before = g.state_digest();
        assert!(g.apply(ev).is_err(), "must refuse: {ev:?}");
        assert_eq!(g.state_digest(), before, "rejection purity: {ev:?}");
    }
    // Retired players never return: sub once, then try to re-insert.
    g.apply(GameEvent::Substitute {
        out: PlayerRef(0),
        r#in: PlayerRef(11),
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    let err = refused(
        &mut g,
        GameEvent::Substitute {
            out: PlayerRef(1),
            r#in: PlayerRef(0),
        },
    );
    assert!(
        matches!(err, ApplyError::AlreadyParticipated { .. }),
        "{err}"
    );
}

#[test]
fn defensive_sub_on_the_fielding_side_works_mid_half() {
    let mut g = game(true);
    three_outs(&mut g); // home is now fielding (away batted; now home bats? no — Top just ended: home bats)
    // Home defense: away is fielding this half; sub an away fielder.
    g.apply(GameEvent::Substitute {
        out: PlayerRef(1),
        r#in: PlayerRef(11),
    })
    .unwrap_or_else(|e| panic!("rules fixture: {e}"));
    // Player 1 is a participant of the AWAY team (defense), so the sub
    // found its side even though HOME is batting.
    assert!(g.team(TeamIndex::Away).retired().contains(&PlayerRef(1)));
}

// ---- checkpoint integrity ----

#[test]
fn checkpoints_are_deterministic_and_state_sensitive() {
    fn run(score: bool) -> Vec<String> {
        let mut g = game(true);
        if score {
            g.apply(GameEvent::HomeRun)
                .unwrap_or_else(|e| panic!("rules fixture: {e}"));
        }
        three_outs(&mut g);
        g.checkpoints().iter().map(|c| c.digest_hex()).collect()
    }
    let a1 = run(false);
    let a2 = run(false);
    assert_eq!(a1, a2, "same tape, same digests");
    let b = run(true);
    assert_ne!(a1, b, "a score difference must move the digest");
    assert_eq!(a1[0].len(), 64);
}

#[test]
fn golden_boundary_digest_is_pinned() {
    // Seeded byte wall for the checkpoint format: the top-of-first
    // checkpoint of the canonical three-up-three-down game, digest
    // pinned exactly. Re-blessing this digest requires bumping
    // CHECKPOINT_MAGIC (preimage semantics changed) — HISTORY, not a
    // test edit.
    let mut g = game(true);
    three_outs(&mut g);
    assert_eq!(
        g.checkpoints()[0].digest_hex(),
        "e1099f3e1812e0da72cfe7b14b080ee25af773949dcbb4a3814828c8e6851363",
        "checkpoint format drift is caught here first"
    );
}
