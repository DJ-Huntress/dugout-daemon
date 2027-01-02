//! The record consumer (T-014): plate-appearance reconstruction and
//! the §9 aggregate metrics, computed from DECODED game bytes only
//! (the grill ruling: the codec sits inside the wall — aggregates
//! never see in-memory outcomes; HISTORY "T-014 grill").
//!
//! This is a CONSUMER view, not a second machine: the count law here
//! (balls, strikes, two-strike foul protection) mirrors what the
//! machine did, because a box score is exactly that — a reader's
//! re-derivation from facts. Where baseball scoring has a genuine
//! choice, the law is documented at the branch and its name says it.

use persist::game_record::{GameRecord, PitchRecord, WireEvent, codes};
use persist::preset::Metric;

/// Running totals across every game of a batch (integer counts; the
/// §9 metrics are exact quotients of these — one float law, at the
/// display boundary). `u32` by decision: a batch is capped
/// (20 000 games), so every count sits far below 2^52 and the f64
/// conversion at the metric boundary is lossless — no precision
/// cast, no allow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Games folded.
    pub games: u32,
    /// Total runs both teams (from the self-describing header).
    pub total_runs: u32,
    /// Plate appearances.
    pub pa: u32,
    /// At bats.
    pub ab: u32,
    /// Hits.
    pub h: u32,
    /// Total bases.
    pub tb: u32,
    /// Walks.
    pub bb: u32,
    /// Hit by pitch.
    pub hbp: u32,
    /// Sac flies.
    pub sf: u32,
    /// Sac bunts.
    pub sac_bunt: u32,
    /// Strikeouts.
    pub k: u32,
    /// Home runs.
    pub hr: u32,
    /// Fly-ball outs and caught line drives (excludes sac flies).
    pub flyouts: u32,
    /// Stolen-base attempts (stood or caught).
    pub sb_attempts: u32,
}

/// Infallible honest +1 (saturating: a crash is not an option, and
/// the ceiling is a fact of the batch cap, not a hope).
fn increment(x: &mut u32) {
    *x = x.saturating_add(1);
}

impl Tally {
    /// The §9 metric value for one band, per the preset scale law.
    #[must_use]
    pub fn metric(&self, m: Metric) -> f64 {
        let q = |n: u32, d: u32| {
            if d == 0 {
                0.0
            } else {
                f64::from(n) / f64::from(d)
            }
        };
        let add = |xs: &[u32]| xs.iter().fold(0u32, |acc, x| acc.saturating_add(*x));
        match m {
            Metric::RunsPerGame => q(self.total_runs, self.games),
            Metric::Avg => q(self.h, self.ab),
            Metric::Obp => q(
                add(&[self.h, self.bb, self.hbp]),
                add(&[self.ab, self.bb, self.hbp, self.sf]),
            ),
            Metric::Slg => q(self.tb, self.ab),
            Metric::Kpct => 100.0 * q(self.k, self.pa),
            Metric::BbPct => 100.0 * q(self.bb, self.pa),
            // HR/FB law: denominator is every fly ball that left the
            // bat — homers, flyouts, and sac flies alike.
            Metric::HrFb => q(self.hr, add(&[self.hr, self.flyouts, self.sf])),
            Metric::SbAttemptPct => 100.0 * q(self.sb_attempts, self.pa),
        }
    }
}

/// One plate appearance's count state (the reader's mirror of the
/// machine's count flow; every pitch the game recorded is fed in
/// order and the PA finalizes at its terminal fact).
#[derive(Debug, Default)]
struct Pa {
    balls: u8,
    strikes: u8,
    /// Terminal outcome of this PA, if one landed.
    done: Option<PaOutcome>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaOutcome {
    Walk,
    Strikeout { reached: bool },
    Hit { bases: u8 },
    HomeRun,
    HitByPitch,
    Out(OutKind),
}

/// What kind of batter-out ended the PA (one enum, never a bool
/// bundle: the categories are mutually exclusive by scoring law).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutKind {
    /// Fly ball or caught line drive (the FB denominator).
    Fly,
    /// Sac fly (out for the team, not an AB).
    SacFly,
    /// Sac bunt (out for the team, not an AB).
    SacBunt,
    /// Groundout or any other non-fly, non-sac retirement.
    Ground,
}

/// Fold one decoded game into the tally: header facts plus a pitch
/// walk. Caller MUST only hand decoded records (the batch wall's
/// law); nothing here reads the sim.
pub fn fold_game(record: &GameRecord, tally: &mut Tally) {
    increment(&mut tally.games);
    tally.total_runs = tally
        .total_runs
        .saturating_add(u32::from(record.away_runs).saturating_add(u32::from(record.home_runs)));
    let mut pa = Pa::default();
    for pitch in &record.pitches {
        fold_pitch(pitch, &mut pa, tally);
        if pa.done.is_some() {
            increment(&mut tally.pa);
            apply_outcome(pa.done, tally);
            pa = Pa::default();
        }
    }
}

fn apply_outcome(o: Option<PaOutcome>, t: &mut Tally) {
    match o {
        None => {}
        Some(PaOutcome::Walk) => increment(&mut t.bb),
        Some(PaOutcome::Strikeout { .. }) => {
            increment(&mut t.k);
            increment(&mut t.ab);
        }
        Some(PaOutcome::Hit { bases }) => {
            increment(&mut t.ab);
            increment(&mut t.h);
            t.tb = t.tb.saturating_add(u32::from(bases));
        }
        Some(PaOutcome::HomeRun) => {
            increment(&mut t.ab);
            increment(&mut t.h);
            t.tb = t.tb.saturating_add(4);
            increment(&mut t.hr);
        }
        Some(PaOutcome::HitByPitch) => increment(&mut t.hbp),
        Some(PaOutcome::Out(kind)) => match kind {
            OutKind::Fly => {
                increment(&mut t.ab);
                increment(&mut t.flyouts);
            }
            OutKind::SacFly => increment(&mut t.sf),
            OutKind::SacBunt => increment(&mut t.sac_bunt),
            OutKind::Ground => increment(&mut t.ab),
        },
    }
}

fn has_verdict(pitch: &PitchRecord, code: u8) -> bool {
    pitch
        .adjudications
        .iter()
        .any(|a| a.truth == code || a.call == code)
}

fn fold_pitch(pitch: &PitchRecord, pa: &mut Pa, t: &mut Tally) {
    // Steal attempts are runner facts, independent of the PA's fate.
    for e in &pitch.events {
        match *e {
            WireEvent::RunnerAdvance {
                cause: codes::CAUSE_STEAL,
                ..
            }
            | WireEvent::RunnerPutOut {
                cause: codes::OUT_CAUSE_CAUGHT_STEALING,
                ..
            } => t.sb_attempts = t.sb_attempts.saturating_add(1),
            _ => {}
        }
    }
    let caught = has_verdict(pitch, codes::VERDICT_CAUGHT);
    let sac_fly = has_verdict(pitch, codes::VERDICT_SAC_FLY);
    let sac_bunt = has_verdict(pitch, codes::VERDICT_SAC_BUNT);
    let hit_bases = [
        (codes::VERDICT_HIT_TRIPLE, 3u8),
        (codes::VERDICT_HIT_DOUBLE, 2),
        (codes::VERDICT_HIT_SINGLE, 1),
    ]
    .into_iter()
    .find(|(code, _)| has_verdict(pitch, *code))
    .map_or(0, |(_, b)| b);
    let dropped = has_verdict(pitch, codes::VERDICT_DROPPED_THIRD_STRIKE);

    for e in &pitch.events {
        match *e {
            WireEvent::Ball => {
                pa.balls += 1;
                if pa.balls >= 4 && pa.done.is_none() {
                    pa.done = Some(PaOutcome::Walk);
                }
            }
            WireEvent::CalledStrike | WireEvent::SwingAndMiss => {
                pa.strikes += 1;
                if pa.strikes >= 3 && pa.done.is_none() {
                    pa.done = Some(PaOutcome::Strikeout { reached: false });
                }
            }
            WireEvent::Foul => {
                // Two-strike protection, the machine's own law read
                // back: a foul with two strikes changes nothing.
                if pa.strikes < 2 {
                    pa.strikes += 1;
                }
            }
            WireEvent::HitByPitch if pa.done.is_none() => pa.done = Some(PaOutcome::HitByPitch),
            WireEvent::HomeRun if pa.done.is_none() => pa.done = Some(PaOutcome::HomeRun),
            WireEvent::BatterSafe { .. } => {
                if pa.done.is_none() {
                    pa.done = Some(if hit_bases > 0 {
                        PaOutcome::Hit { bases: hit_bases }
                    } else {
                        // Reach without a hit verdict: error or
                        // fielder's choice — an at-bat, not a hit.
                        PaOutcome::Out(OutKind::Ground)
                    });
                } else if matches!(pa.done, Some(PaOutcome::Strikeout { reached: false }))
                    && dropped
                {
                    // Dropped third strike: the K stands, the batter
                    // reached (not a hit; the AB already counts).
                    pa.done = Some(PaOutcome::Strikeout { reached: true });
                }
            }
            WireEvent::BatterPutOut if pa.done.is_none() => {
                // A caught foul tip is NOT an arm here: the machine's
                // law (adjudication::machine_event) encodes it as a
                // SwingAndMiss strike, so the strike arm owns the tip
                // and its at-two-strikes K — this arm never sees a
                // tip-bearing BatterPutOut.
                pa.done = Some(PaOutcome::Out(if sac_fly {
                    OutKind::SacFly
                } else if sac_bunt {
                    OutKind::SacBunt
                } else if caught {
                    // Fly-out law: a caught batted ball (fly or line)
                    // is the FB denominator (see Tally::metric).
                    OutKind::Fly
                } else {
                    OutKind::Ground
                }));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use content::library::ids::ContentId;
    use persist::game_record::WireAdjudication;

    fn pitch(events: Vec<WireEvent>, truths: &[u8]) -> PitchRecord {
        PitchRecord {
            batter: 1,
            pitcher: 100,
            slot: 0,
            variant: 0,
            intended: (3, 3),
            actual: (3, 3),
            adjudications: truths
                .iter()
                .map(|v| WireAdjudication {
                    kind: 0,
                    truth: *v,
                    call: *v,
                })
                .collect(),
            events,
            truncated: false,
        }
    }

    fn game(pitches: Vec<PitchRecord>) -> GameRecord {
        GameRecord {
            seed: 1,
            tuning_hash: [0u8; 32],
            away_id: ContentId::new("t.a").unwrap_or_else(|e| panic!("{}", e.message)),
            home_id: ContentId::new("t.h").unwrap_or_else(|e| panic!("{}", e.message)),
            regulation_innings: 9,
            final_inning: 9,
            away_runs: 2,
            home_runs: 3,
            winner: persist::game_record::Winner::Home,
            pitches,
        }
    }

    #[test]
    fn walk_strikeout_homer_and_steal_fold() {
        let g = game(vec![
            pitch(vec![WireEvent::Ball], &[]),
            pitch(vec![WireEvent::Ball], &[]),
            pitch(vec![WireEvent::Ball], &[]),
            pitch(vec![WireEvent::Ball], &[]),
            pitch(vec![WireEvent::CalledStrike], &[]),
            pitch(vec![WireEvent::SwingAndMiss], &[]),
            pitch(vec![WireEvent::Foul], &[]),
            pitch(vec![WireEvent::SwingAndMiss], &[]),
            pitch(
                vec![WireEvent::RunnerAdvance {
                    from: 0,
                    to: 1,
                    cause: codes::CAUSE_STEAL,
                }],
                &[],
            ),
            pitch(vec![WireEvent::HomeRun], &[codes::VERDICT_HOME_RUN]),
        ]);
        let mut t = Tally::default();
        fold_game(&g, &mut t);
        assert_eq!(
            (
                t.games,
                t.total_runs,
                t.pa,
                t.ab,
                t.h,
                t.tb,
                t.bb,
                t.k,
                t.hr,
                t.sb_attempts
            ),
            (1, 5, 3, 2, 1, 4, 1, 1, 1, 1),
            "walk / K / steal+HR fold (the steal pitch belongs to the HR batter's PA)"
        );
        assert!((t.metric(Metric::Avg) - 0.5).abs() < 1e-12);
        assert!((t.metric(Metric::Kpct) - 100.0 / 3.0).abs() < 1e-12);
        assert!((t.metric(Metric::HrFb) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn foul_protection_and_error_reach_fold() {
        // Foul with two strikes must not finalize the PA.
        let g = game(vec![
            pitch(vec![WireEvent::CalledStrike], &[]),
            pitch(vec![WireEvent::Foul], &[]),
            pitch(vec![WireEvent::Foul], &[]),
            pitch(vec![WireEvent::Foul], &[]),
            pitch(
                vec![WireEvent::BatterSafe { base: 0 }],
                &[codes::VERDICT_ERROR],
            ),
        ]);
        let mut t = Tally::default();
        fold_game(&g, &mut t);
        assert_eq!((t.pa, t.ab, t.h), (1, 1, 0), "reach on error: AB, not hit");
        assert_eq!(t.k, 0, "three fouls are not a strikeout");
    }

    #[test]
    fn sac_fly_and_foul_tip_fold() {
        // The machine's own encodings (adjudication::machine_event
        // law): a caught foul tip is a SwingAndMiss strike — the
        // terminal K at two strikes — never a Foul + BatterPutOut
        // (a foul ball cannot put the batter out; a caught FOUL FLY
        // can, and that rides BatterPutOut without a tip verdict).
        let g = game(vec![
            pitch(vec![WireEvent::CalledStrike], &[]),
            pitch(vec![WireEvent::CalledStrike], &[]),
            pitch(
                vec![WireEvent::SwingAndMiss],
                &[codes::VERDICT_FOUL_TIP_CAUGHT],
            ),
            pitch(
                vec![WireEvent::BatterPutOut],
                &[
                    codes::VERDICT_CAUGHT,
                    codes::VERDICT_OUT,
                    codes::VERDICT_SAC_FLY,
                ],
            ),
        ]);
        let mut t = Tally::default();
        fold_game(&g, &mut t);
        assert_eq!((t.pa, t.k, t.ab, t.sf, t.flyouts), (2, 1, 1, 1, 0));
        assert!((t.metric(Metric::HrFb) - 0.0).abs() < 1e-12, "no HR");
    }

    #[test]
    fn dropped_third_strike_folds_as_k_with_reach() {
        // 5.05(a)(2): an uncaught third strike — swung at OR called
        // — is live; the machine marks the composition with the
        // DROPPED_THIRD_STRIKE verdict beside the strike and the
        // reach. The K and the AB stand; it is no hit.
        let g = game(vec![
            pitch(vec![WireEvent::CalledStrike], &[]),
            pitch(vec![WireEvent::CalledStrike], &[]),
            pitch(
                vec![WireEvent::SwingAndMiss, WireEvent::BatterSafe { base: 0 }],
                &[
                    codes::VERDICT_SWINGING_STRIKE,
                    codes::VERDICT_DROPPED_THIRD_STRIKE,
                ],
            ),
        ]);
        let mut t = Tally::default();
        fold_game(&g, &mut t);
        assert_eq!(
            (t.pa, t.k, t.ab, t.h),
            (1, 1, 1, 0),
            "K stands, batter reached, no hit"
        );
    }
}
