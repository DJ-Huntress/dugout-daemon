//! Game bytes (T-014, grill rulings 2027-01-01): the canonical LE
//! encoding of one played game — the artifact pitch-level splits key
//! on, the record box scores reconstruct from, the tape family ratchet
//! ② will one day freeze. HISTORY "T-014 grill".
//!
//! Postures that are load-bearing, not style:
//! * **`persist` owns the format; `sim` owns the facts.** These DTOs
//!   mirror the sim's machine alphabet as plain wire values — the
//!   dependency arrow never points at `sim` (determinism quarantine,
//!   ADR-0020). The harness-side mapping is an exhaustive `match`, so
//!   an alphabet change in `sim` is a compile error at the boundary,
//!   not a silently wrong tape.
//! * **Canonical by construction.** Fixed-width little-endian fields,
//!   one legal encoding per value (booleans refuse anything but 0/1,
//!   trailing bytes refuse), so two encoders cannot disagree and a
//!   byte diff is always a fact diff.
//! * **Wire codes are the format law, not the sim's declaration
//!   order.** [`codes`] is the table of record; sim discriminants
//!   ride today by the harness mapping, but renumbering the wire is
//!   a version bump, and appending is append-only (the T-013
//!   taxonomy law, inherited by every enum here).
//! * **Unwitnessed until ratchet ②.** These bytes are in nobody's
//!   hands yet: format churn before then is legal and rides a version
//!   bump; the magic+version header (the `BSIM*1` family law) is what
//!   makes a stale reader refuse loudly instead of misreading.
//! * **Decode refuses junk** — unknown codes, forged lengths that
//!   exceed the buffer, out-of-domain values, `ContentId`-illegal
//!   bytes. A malformed record is a refusal naming its offset, never
//!   a placeholder-bearing partial value.

use content::library::ids::ContentId;

/// Format magic — the replay-style identity bytes (mirrors
/// `BSIMRPY1`/`BSIMCHK1`/`BSIMTUN1`).
pub const GAME_MAGIC: &[u8; 8] = b"BSIMGAME";

/// The only schema version this codec writes or reads. Bumping the
/// wire means a new reader path, not this one relaxing (ADR-0030
/// doctrine, inherited).
pub const GAME_FORMAT_VERSION: u32 = 1;

/// The stable wire-code table. **Law:** a code, once assigned, is
/// forever; new variants append. The `harness` mapping from the sim's
/// enums is the compile-checked consumer (exhaustive `match`); these
/// constants are the format's own vocabulary.
pub mod codes {
    /// Wire domain: variant codes are `0..=MAX_VARIANT`.
    pub const MAX_VARIANT: u8 = 4;
    /// Pitch variants (mirrors the T-013 taxonomy).
    pub const VARIANT_FOUR_SEAM: u8 = 0;
    /// Wire code.
    pub const VARIANT_SLIDER: u8 = 1;
    /// Wire code.
    pub const VARIANT_CHANGEUP: u8 = 2;
    /// Wire code.
    pub const VARIANT_TWO_SEAM: u8 = 3;
    /// Wire code.
    pub const VARIANT_CURVE: u8 = 4;

    /// Wire domain: verdict codes are `0..=MAX_VERDICT`.
    pub const MAX_VERDICT: u8 = 25;
    /// Wire code (see [`super::GAME_FORMAT_VERSION`] for the law).
    pub const VERDICT_BALL: u8 = 0;
    /// Wire code.
    pub const VERDICT_CALLED_STRIKE: u8 = 1;
    /// Wire code.
    pub const VERDICT_SWINGING_STRIKE: u8 = 2;
    /// Wire code.
    pub const VERDICT_HIT_BY_PITCH: u8 = 3;
    /// Wire code.
    pub const VERDICT_FAIR_BALL: u8 = 4;
    /// Wire code.
    pub const VERDICT_FOUL_GROUND: u8 = 5;
    /// Wire code.
    pub const VERDICT_FOUL_FLY_CAUGHT: u8 = 6;
    /// Wire code.
    pub const VERDICT_FOUL_TIP_CAUGHT: u8 = 7;
    /// Wire code.
    pub const VERDICT_FOUL_TIP_UNCAUGHT: u8 = 8;
    /// Wire code.
    pub const VERDICT_BUNT_FOUL: u8 = 9;
    /// Wire code.
    pub const VERDICT_SAFE: u8 = 10;
    /// Wire code.
    pub const VERDICT_OUT: u8 = 11;
    /// Wire code.
    pub const VERDICT_CAUGHT: u8 = 12;
    /// Wire code.
    pub const VERDICT_NO_CATCH: u8 = 13;
    /// Wire code.
    pub const VERDICT_HOME_RUN: u8 = 14;
    /// Wire code.
    pub const VERDICT_IN_PLAY: u8 = 15;
    /// Wire code.
    pub const VERDICT_NO_INTERFERENCE: u8 = 16;
    /// Wire code.
    pub const VERDICT_INTERFERENCE: u8 = 17;
    /// Wire code.
    pub const VERDICT_HIT_SINGLE: u8 = 18;
    /// Wire code.
    pub const VERDICT_HIT_DOUBLE: u8 = 19;
    /// Wire code.
    pub const VERDICT_HIT_TRIPLE: u8 = 20;
    /// Wire code.
    pub const VERDICT_ERROR: u8 = 21;
    /// Wire code.
    pub const VERDICT_FIELDERS_CHOICE: u8 = 22;
    /// Wire code.
    pub const VERDICT_SAC_FLY: u8 = 23;
    /// Wire code.
    pub const VERDICT_SAC_BUNT: u8 = 24;
    /// Wire code.
    pub const VERDICT_DROPPED_THIRD_STRIKE: u8 = 25;

    /// Wire domain: call-kind codes are `0..=MAX_CALL_KIND`.
    pub const MAX_CALL_KIND: u8 = 6;
    /// Wire code.
    pub const KIND_BALL_STRIKE: u8 = 0;
    /// Wire code.
    pub const KIND_SAFE_OUT: u8 = 1;
    /// Wire code.
    pub const KIND_CATCH_NO_CATCH: u8 = 2;
    /// Wire code.
    pub const KIND_FAIR_FOUL: u8 = 3;
    /// Wire code.
    pub const KIND_HR_BOUNDARY: u8 = 4;
    /// Wire code.
    pub const KIND_INTERFERENCE: u8 = 5;
    /// Wire code (the scorer's classification, T-009).
    pub const KIND_PLAY_TYPE: u8 = 6;

    /// Wire domain: base codes for occupied bases are `0..=2`; home
    /// (`3`) is legal only as an advance target.
    pub const BASE_FIRST: u8 = 0;
    /// Wire code.
    pub const BASE_SECOND: u8 = 1;
    /// Wire code.
    pub const BASE_THIRD: u8 = 2;
    /// Wire code.
    pub const BASE_HOME: u8 = 3;

    /// Wire domain: advance-cause codes are `0..=MAX_ADVANCE_CAUSE`.
    pub const MAX_ADVANCE_CAUSE: u8 = 6;
    /// Wire code: advance with the batter safe on a batted ball.
    pub const CAUSE_ON_HIT: u8 = 0;
    /// Wire code: advance while the defense plays elsewhere.
    pub const CAUSE_ON_THROW: u8 = 1;
    /// Wire code: advance on a misplay.
    pub const CAUSE_ON_ERROR: u8 = 2;
    /// Wire code: tag-up advance after a catch.
    pub const CAUSE_ON_CATCH: u8 = 3;
    /// Wire code: stolen base (splits and SB metrics key on it).
    pub const CAUSE_STEAL: u8 = 4;
    /// Wire code: advance on a wild pitch.
    pub const CAUSE_WILD_PITCH: u8 = 5;
    /// Wire code: advance on a passed ball.
    pub const CAUSE_PASSED_BALL: u8 = 6;

    /// Wire domain: out-cause codes are `0..=MAX_OUT_CAUSE`.
    pub const MAX_OUT_CAUSE: u8 = 2;
    /// Wire code: retired on a force play.
    pub const OUT_CAUSE_FORCE: u8 = 0;
    /// Wire code: retired on a tag play.
    pub const OUT_CAUSE_TAG: u8 = 1;
    /// Wire code: caught stealing (an SB attempt that failed).
    pub const OUT_CAUSE_CAUGHT_STEALING: u8 = 2;

    /// Wire domain: the header's winner byte is `0..=2`.
    pub const WINNER_AWAY: u8 = 0;
    /// Wire code.
    pub const WINNER_HOME: u8 = 1;
    /// Wire code (reserved from day one so the header law never
    /// changes when ties land).
    pub const WINNER_TIE: u8 = 2;

    /// Event tags (the alphabet's emission-agnostic identity).
    pub const EV_BALL: u8 = 0;
    /// Tag.
    pub const EV_CALLED_STRIKE: u8 = 1;
    /// Tag.
    pub const EV_SWING_AND_MISS: u8 = 2;
    /// Tag.
    pub const EV_FOUL: u8 = 3;
    /// Tag.
    pub const EV_HIT_BY_PITCH: u8 = 4;
    /// Tag (payload: base `0..=2`).
    pub const EV_BATTER_SAFE: u8 = 5;
    /// Tag.
    pub const EV_HOME_RUN: u8 = 6;
    /// Tag.
    pub const EV_BATTER_PUT_OUT: u8 = 7;
    /// Tag (payload: runner base, out cause).
    pub const EV_RUNNER_PUT_OUT: u8 = 8;
    /// Tag (payload: from, to, advance cause).
    pub const EV_RUNNER_ADVANCE: u8 = 9;
    /// Tag (payload: out ref, in ref).
    pub const EV_SUBSTITUTE: u8 = 10;
    /// Wire domain: event tags are `0..=MAX_EVENT_TAG`.
    pub const MAX_EVENT_TAG: u8 = 10;
}

/// Who won, per the record's own declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winner {
    /// Away team finished ahead.
    Away,
    /// Home team finished ahead.
    Home,
    /// A tie-enabled profile ended a level game (T-157 era; the code
    /// is reserved from day one so the header law never changes).
    Tie,
}

/// One adjudication as wire values (kind, truth, call) — the T-140
/// triple, kept in full (canonical mode makes truth = call, but the
/// format never bakes that equivalence in: umpire-error eras fill
/// the pair with different codes and the wire does not move).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WireAdjudication {
    /// [`codes`] kind code, `0..=MAX_CALL_KIND`.
    pub kind: u8,
    /// Truth verdict code, `0..=MAX_VERDICT`.
    pub truth: u8,
    /// Call verdict code, `0..=MAX_VERDICT`.
    pub call: u8,
}

/// One machine event as a wire value — the sim's alphabet mirrored
/// with plain fields (see module docs for why the DTO mirrors instead
/// of importing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireEvent {
    /// Ball.
    Ball,
    /// Called strike.
    CalledStrike,
    /// Swing and miss.
    SwingAndMiss,
    /// Foul ball.
    Foul,
    /// Hit by pitch.
    HitByPitch,
    /// Batter reaches a base (`base` is `0..=2`; a home run is its own
    /// event, matching the sim's alphabet law).
    BatterSafe {
        /// Base code.
        base: u8,
    },
    /// Home run.
    HomeRun,
    /// Batter put out.
    BatterPutOut,
    /// Runner put out.
    RunnerPutOut {
        /// Occupied-base code (`0..=2`).
        runner: u8,
        /// Out-cause code.
        cause: u8,
    },
    /// Runner advance.
    RunnerAdvance {
        /// From-base code (`0..=2`).
        from: u8,
        /// To-base code (`0..=3`, home scores).
        to: u8,
        /// Advance-cause code.
        cause: u8,
    },
    /// Slot-inheritance substitution.
    Substitute {
        /// Departing player ref.
        out: u16,
        /// Incoming player ref.
        in_player: u16,
    },
}

/// One pitch, lossless (T-014 grill): the principals, the slot-
/// granular plan, and the machine's whole story for the pitch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchRecord {
    /// The batter at the plate.
    pub batter: u16,
    /// The pitcher on the mound — whose ordered arsenal `slot`
    /// indexes (a slot points at nothing without a pitcher).
    pub pitcher: u16,
    /// Index into the pitcher's ordered arsenal (T-013 deadline
    /// clause, met).
    pub slot: u8,
    /// Variant code ([`codes`]).
    pub variant: u8,
    /// Intended zone cell (col, row).
    pub intended: (u8, u8),
    /// Actual zone cell (col, row).
    pub actual: (u8, u8),
    /// Adjudications in tape order.
    pub adjudications: Vec<WireAdjudication>,
    /// Applied events in apply order (a truncated pitch's unapplied
    /// tail is absent, exactly as `truncated` says).
    pub events: Vec<WireEvent>,
    /// Walk-off cut this pitch's tail.
    pub truncated: bool,
}

/// One played game, self-describing (the §11 `games`-row precedent:
/// a lone record says what game it is without any external join).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRecord {
    /// The game's raw seed (the `GAME_STREAM` derivation law lives
    /// where games are played; the record witnesses the input).
    pub seed: u64,
    /// The Tuning Hash in force (content::tuning's 32 bytes).
    pub tuning_hash: [u8; 32],
    /// Away club's stable library id.
    pub away_id: ContentId,
    /// Home club's stable library id.
    pub home_id: ContentId,
    /// Regulation innings of the pinned profile.
    pub regulation_innings: u8,
    /// Inning the game ended in (`> regulation` proves extras).
    pub final_inning: u32,
    /// Away runs.
    pub away_runs: u16,
    /// Home runs.
    pub home_runs: u16,
    /// Winner.
    pub winner: Winner,
    /// Every pitch in play order.
    pub pitches: Vec<PitchRecord>,
}

/// Why an encode or decode refused. One refusal type, offset-naming.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordError(pub String);

impl core::fmt::Display for RecordError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for RecordError {}

/// Minimum on-wire bytes of one pitch record (all counts empty):
/// 2+2+1+1+4+2+2+1. Decode uses this to refuse lengths the buffer
/// cannot possibly hold — no arbitrary per-game constant, just the
/// buffer's own arithmetic.
const MIN_PITCH_BYTES: usize = 15;
/// Minimum on-wire bytes of one adjudication triple.
const MIN_ADJ_BYTES: usize = 3;
/// Minimum on-wire bytes of one event (bare tag).
const MIN_EVENT_BYTES: usize = 1;

/// Encode a game record to canonical bytes. The only refusals are
/// structurally impossible-to-encode values: id over the content
/// charset law's own cap can't exist (ContentId enforces), so today
/// this refuses nothing — but it stays fallible by doctrine (a future
/// field with a real domain gets its check here, not a panic).
///
/// # Errors
///
/// [`RecordError`] if any length exceeds its wire field (`u32` pitch
/// count, `u16` per-pitch counts, id length `u8`).
pub fn encode(record: &GameRecord) -> Result<Vec<u8>, RecordError> {
    let mut out = Vec::new();
    out.extend_from_slice(GAME_MAGIC);
    out.extend_from_slice(&GAME_FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&record.seed.to_le_bytes());
    out.extend_from_slice(&record.tuning_hash);
    push_id(&mut out, &record.away_id)?;
    push_id(&mut out, &record.home_id)?;
    out.push(record.regulation_innings);
    out.extend_from_slice(&record.final_inning.to_le_bytes());
    out.extend_from_slice(&record.away_runs.to_le_bytes());
    out.extend_from_slice(&record.home_runs.to_le_bytes());
    let winner = match record.winner {
        Winner::Away => codes::WINNER_AWAY,
        Winner::Home => codes::WINNER_HOME,
        Winner::Tie => codes::WINNER_TIE,
    };
    out.push(winner);
    let count = u32::try_from(record.pitches.len())
        .map_err(|_| RecordError("pitch count exceeds u32".to_owned()))?;
    out.extend_from_slice(&count.to_le_bytes());
    for pitch in &record.pitches {
        encode_pitch(&mut out, pitch)?;
    }
    Ok(out)
}

fn push_id(out: &mut Vec<u8>, id: &ContentId) -> Result<(), RecordError> {
    let bytes = id.as_str().as_bytes();
    let len = u8::try_from(bytes.len())
        .map_err(|_| RecordError(format!("id {:?} exceeds the wire length cap", id.as_str())))?;
    out.push(len);
    out.extend_from_slice(bytes);
    Ok(())
}

fn encode_pitch(out: &mut Vec<u8>, p: &PitchRecord) -> Result<(), RecordError> {
    out.extend_from_slice(&p.batter.to_le_bytes());
    out.extend_from_slice(&p.pitcher.to_le_bytes());
    out.push(p.slot);
    out.push(p.variant);
    out.push(p.intended.0);
    out.push(p.intended.1);
    out.push(p.actual.0);
    out.push(p.actual.1);
    let adj = u16::try_from(p.adjudications.len())
        .map_err(|_| RecordError("adjudication count exceeds u16".to_owned()))?;
    out.extend_from_slice(&adj.to_le_bytes());
    for a in &p.adjudications {
        out.push(a.kind);
        out.push(a.truth);
        out.push(a.call);
    }
    let evs = u16::try_from(p.events.len())
        .map_err(|_| RecordError("event count exceeds u16".to_owned()))?;
    out.extend_from_slice(&evs.to_le_bytes());
    for e in &p.events {
        encode_event(out, e);
    }
    out.push(u8::from(p.truncated));
    Ok(())
}

fn encode_event(out: &mut Vec<u8>, e: &WireEvent) {
    use codes::*;
    match e {
        WireEvent::Ball => out.push(EV_BALL),
        WireEvent::CalledStrike => out.push(EV_CALLED_STRIKE),
        WireEvent::SwingAndMiss => out.push(EV_SWING_AND_MISS),
        WireEvent::Foul => out.push(EV_FOUL),
        WireEvent::HitByPitch => out.push(EV_HIT_BY_PITCH),
        WireEvent::BatterSafe { base } => {
            out.push(EV_BATTER_SAFE);
            out.push(*base);
        }
        WireEvent::HomeRun => out.push(EV_HOME_RUN),
        WireEvent::BatterPutOut => out.push(EV_BATTER_PUT_OUT),
        WireEvent::RunnerPutOut { runner, cause } => {
            out.push(EV_RUNNER_PUT_OUT);
            out.push(*runner);
            out.push(*cause);
        }
        WireEvent::RunnerAdvance { from, to, cause } => {
            out.push(EV_RUNNER_ADVANCE);
            out.push(*from);
            out.push(*to);
            out.push(*cause);
        }
        WireEvent::Substitute { out: o, in_player } => {
            out.push(EV_SUBSTITUTE);
            out.extend_from_slice(&o.to_le_bytes());
            out.extend_from_slice(&in_player.to_le_bytes());
        }
    }
}

/// The decoder cursor: every read names its byte offset on refusal.
struct Read<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Read<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], RecordError> {
        let end = self
            .at
            .checked_add(n)
            .ok_or_else(|| self.err("length overflow"))?;
        if end > self.bytes.len() {
            return Err(self.err("input ends mid-field"));
        }
        let s = &self.bytes[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, RecordError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, RecordError> {
        let mut b = [0u8; 2];
        b.copy_from_slice(self.take(2)?);
        Ok(u16::from_le_bytes(b))
    }
    fn u32(&mut self) -> Result<u32, RecordError> {
        let mut b = [0u8; 4];
        b.copy_from_slice(self.take(4)?);
        Ok(u32::from_le_bytes(b))
    }
    fn u64(&mut self) -> Result<u64, RecordError> {
        let mut b = [0u8; 8];
        b.copy_from_slice(self.take(8)?);
        Ok(u64::from_le_bytes(b))
    }
    fn err(&self, what: &str) -> RecordError {
        RecordError(format!("offset {}: {what}", self.at))
    }
    /// Remaining bytes — the yardstick for refusing forged counts.
    fn rest(&self) -> usize {
        self.bytes.len() - self.at
    }
}

/// Decode canonical game bytes. Every junk shape refuses: bad magic,
/// wrong version, unknown wire code, out-of-domain value,
/// non-canonical boolean, length the buffer cannot hold, trailing
/// bytes, `ContentId`-illegal id text.
///
/// # Errors
///
/// [`RecordError`] naming the byte offset and the refusal.
pub fn decode(bytes: &[u8]) -> Result<GameRecord, RecordError> {
    let mut r = Read { bytes, at: 0 };
    if r.take(8)? != GAME_MAGIC {
        return Err(RecordError(
            "offset 0: not game bytes (magic mismatch)".to_owned(),
        ));
    }
    let version = r.u32()?;
    if version != GAME_FORMAT_VERSION {
        return Err(RecordError(format!(
            "offset 8: unsupported game format version {version} \
             (this build speaks {GAME_FORMAT_VERSION}; refusing to guess)"
        )));
    }
    let seed = r.u64()?;
    let mut tuning_hash = [0u8; 32];
    tuning_hash.copy_from_slice(r.take(32)?);
    let away_id = read_id(&mut r, "away_id")?;
    let home_id = read_id(&mut r, "home_id")?;
    let regulation_innings = r.u8()?;
    let final_inning = r.u32()?;
    let away_runs = r.u16()?;
    let home_runs = r.u16()?;
    let winner = match r.u8()? {
        codes::WINNER_AWAY => Winner::Away,
        codes::WINNER_HOME => Winner::Home,
        codes::WINNER_TIE => Winner::Tie,
        other => return Err(r.err(&format!("winner code {other} is not a winner"))),
    };
    let pitches_len = r.u32()? as usize;
    if pitches_len > r.rest() / MIN_PITCH_BYTES {
        return Err(r.err("pitch count exceeds what the buffer can hold"));
    }
    let mut pitches = Vec::new();
    for _ in 0..pitches_len {
        pitches.push(decode_pitch(&mut r)?);
    }
    if r.rest() != 0 {
        return Err(r.err("trailing bytes after the last pitch (not canonical)"));
    }
    Ok(GameRecord {
        seed,
        tuning_hash,
        away_id,
        home_id,
        regulation_innings,
        final_inning,
        away_runs,
        home_runs,
        winner,
        pitches,
    })
}

fn read_id(r: &mut Read<'_>, field: &str) -> Result<ContentId, RecordError> {
    let len = r.u8()? as usize;
    let raw = r.take(len)?;
    let text = core::str::from_utf8(raw).map_err(|_| r.err(&format!("{field} is not UTF-8")))?;
    ContentId::new(text).map_err(|e| r.err(&format!("{field}: {}", e.message)))
}

fn decode_pitch(r: &mut Read<'_>) -> Result<PitchRecord, RecordError> {
    use codes::*;
    let batter = r.u16()?;
    let pitcher = r.u16()?;
    let slot = r.u8()?;
    let variant = r.u8()?;
    if variant > MAX_VARIANT {
        return Err(r.err(&format!("variant code {variant} is unknown")));
    }
    let i_col = r.u8()?;
    let i_row = r.u8()?;
    let a_col = r.u8()?;
    let a_row = r.u8()?;
    let adj_n = r.u16()? as usize;
    if adj_n > r.rest() / MIN_ADJ_BYTES {
        return Err(r.err("adjudication count exceeds the buffer"));
    }
    let mut adjudications = Vec::new();
    for _ in 0..adj_n {
        let kind = r.u8()?;
        let truth = r.u8()?;
        let call = r.u8()?;
        if kind > MAX_CALL_KIND {
            return Err(r.err(&format!("call-kind code {kind} is unknown")));
        }
        if truth > MAX_VERDICT || call > MAX_VERDICT {
            return Err(r.err("verdict code is unknown"));
        }
        adjudications.push(WireAdjudication { kind, truth, call });
    }
    let ev_n = r.u16()? as usize;
    if ev_n > r.rest() / MIN_EVENT_BYTES {
        return Err(r.err("event count exceeds the buffer"));
    }
    let mut events = Vec::new();
    for _ in 0..ev_n {
        let tag = r.u8()?;
        let event = match tag {
            EV_BALL => WireEvent::Ball,
            EV_CALLED_STRIKE => WireEvent::CalledStrike,
            EV_SWING_AND_MISS => WireEvent::SwingAndMiss,
            EV_FOUL => WireEvent::Foul,
            EV_HIT_BY_PITCH => WireEvent::HitByPitch,
            EV_BATTER_SAFE => {
                let base = r.u8()?;
                if base >= BASE_HOME {
                    return Err(r.err("BatterSafe target must be an occupied base"));
                }
                WireEvent::BatterSafe { base }
            }
            EV_HOME_RUN => WireEvent::HomeRun,
            EV_BATTER_PUT_OUT => WireEvent::BatterPutOut,
            EV_RUNNER_PUT_OUT => {
                let runner = r.u8()?;
                let cause = r.u8()?;
                if runner >= BASE_HOME {
                    return Err(r.err("RunnerPutOut base must be occupiable"));
                }
                if cause > MAX_OUT_CAUSE {
                    return Err(r.err(&format!("out-cause code {cause} is unknown")));
                }
                WireEvent::RunnerPutOut { runner, cause }
            }
            EV_RUNNER_ADVANCE => {
                let from = r.u8()?;
                let to = r.u8()?;
                let cause = r.u8()?;
                if from >= BASE_HOME || to > BASE_HOME {
                    return Err(r.err("RunnerAdvance endpoints out of domain"));
                }
                if cause > MAX_ADVANCE_CAUSE {
                    return Err(r.err(&format!("advance-cause code {cause} is unknown")));
                }
                WireEvent::RunnerAdvance { from, to, cause }
            }
            EV_SUBSTITUTE => WireEvent::Substitute {
                out: r.u16()?,
                in_player: r.u16()?,
            },
            other => return Err(r.err(&format!("event tag {other} is unknown"))),
        };
        events.push(event);
    }
    let truncated = match r.u8()? {
        0 => false,
        1 => true,
        _ => return Err(r.err("truncated flag must be 0 or 1 (canonical booleans)")),
    };
    Ok(PitchRecord {
        batter,
        pitcher,
        slot,
        variant,
        intended: (i_col, i_row),
        actual: (a_col, a_row),
        adjudications,
        events,
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(raw: &str) -> ContentId {
        ContentId::new(raw).unwrap_or_else(|e| panic!("fixture id {raw:?}: {}", e.message))
    }

    /// A record that touches every wire shape: all event tags, both
    /// adjudication slots of the triple, the truncated flag, tie
    /// winner.
    fn fixture() -> GameRecord {
        GameRecord {
            seed: 0xDEAD_BEEF_0000_0007,
            tuning_hash: [0x5A; 32],
            away_id: id("t.rustbirds"),
            home_id: id("t.dockyard"),
            regulation_innings: 9,
            final_inning: 11,
            away_runs: 4,
            home_runs: 5,
            winner: Winner::Home,
            pitches: vec![
                PitchRecord {
                    batter: 3,
                    pitcher: 100,
                    slot: 2,
                    variant: codes::VARIANT_CHANGEUP,
                    intended: (3, 4),
                    actual: (3, 4),
                    adjudications: vec![WireAdjudication {
                        kind: codes::KIND_BALL_STRIKE,
                        truth: codes::VERDICT_BALL,
                        call: codes::VERDICT_BALL,
                    }],
                    events: vec![WireEvent::Ball],
                    truncated: false,
                },
                PitchRecord {
                    batter: 4,
                    pitcher: 100,
                    slot: 0,
                    variant: codes::VARIANT_FOUR_SEAM,
                    intended: (2, 2),
                    actual: (2, 2),
                    adjudications: vec![
                        WireAdjudication {
                            kind: codes::KIND_FAIR_FOUL,
                            truth: codes::VERDICT_FAIR_BALL,
                            call: codes::VERDICT_FAIR_BALL,
                        },
                        WireAdjudication {
                            kind: codes::KIND_PLAY_TYPE,
                            truth: codes::VERDICT_HOME_RUN,
                            call: codes::VERDICT_HOME_RUN,
                        },
                    ],
                    events: vec![
                        WireEvent::RunnerAdvance {
                            from: 1,
                            to: codes::BASE_HOME,
                            cause: codes::CAUSE_STEAL,
                        },
                        WireEvent::RunnerPutOut {
                            runner: 0,
                            cause: codes::OUT_CAUSE_CAUGHT_STEALING,
                        },
                        WireEvent::BatterSafe { base: 2 },
                        WireEvent::HomeRun,
                        WireEvent::Ball,
                        WireEvent::CalledStrike,
                        WireEvent::SwingAndMiss,
                        WireEvent::Foul,
                        WireEvent::HitByPitch,
                        WireEvent::BatterPutOut,
                        WireEvent::Substitute {
                            out: 10,
                            in_player: 12,
                        },
                    ],
                    truncated: true,
                },
            ],
        }
    }

    #[test]
    fn fixture_round_trips_and_reencodes_identically() {
        let want = fixture();
        let bytes = encode(&want).unwrap_or_else(|e| panic!("fixture encodes: {e}"));
        let got = decode(&bytes).unwrap_or_else(|e| panic!("fixture decodes: {e}"));
        assert_eq!(got, want);
        let again = encode(&got).unwrap_or_else(|e| panic!("re-encode: {e}"));
        assert_eq!(again, bytes, "canonical: byte-identical round-trip");
        assert_eq!(&bytes[..8], GAME_MAGIC, "opens on the format magic");
    }

    #[test]
    fn empty_games_encode_and_decode() {
        let mut g = fixture();
        g.pitches.clear();
        g.winner = Winner::Tie;
        let bytes = encode(&g).unwrap_or_else(|e| panic!("encode: {e}"));
        assert_eq!(decode(&bytes).unwrap_or_else(|e| panic!("decode: {e}")), g);
    }

    #[test]
    fn the_negative_battery_refuses_every_junk_shape() {
        let good = encode(&fixture()).unwrap_or_else(|e| panic!("encodes: {e}"));

        // 1. Magic and version refusals name the offset.
        let mut bad_magic = good.clone();
        bad_magic[0] = b'X';
        assert!(decode(&bad_magic).is_err(), "wrong magic must refuse");
        let mut bad_version = good.clone();
        bad_version[8] = GAME_FORMAT_VERSION as u8 + 1;
        let Err(e) = decode(&bad_version) else {
            panic!("future version must refuse loudly");
        };
        assert!(e.0.contains("version"), "refusal names the reason: {e}");

        // 2. Every truncation refuses (input never ends mid-nothing).
        for cut in 0..good.len() {
            assert!(
                decode(&good[..cut]).is_err(),
                "prefix of length {cut} must refuse"
            );
        }

        // 3. Trailing garbage refuses (canonical = one encoding).
        let mut trailing = good.clone();
        trailing.push(0);
        assert!(decode(&trailing).is_err(), "trailing bytes must refuse");

        // 4. Forged pitch count: claim the max the buffer cannot hold.
        let mut forged = good.clone();
        // pitch count sits right after the winner byte:
        // 8 magic + 4 ver + 8 seed + 32 hash + 1+11 away id + 1+10
        // home id + 1 reg + 4 inning + 2 + 2 runs + 1 winner = 84
        let pc = 8 + 4 + 8 + 32 + 12 + 11 + 1 + 4 + 2 + 2 + 1;
        assert_eq!(pc, 85, "offset arithmetic is the test's own claim");
        assert_eq!(
            &forged[pc..pc + 4],
            &2u32.to_le_bytes(),
            "fixture shape moved — re-derive the offset"
        );
        forged[pc..pc + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode(&forged).is_err(), "forged length must refuse");
    }

    #[test]
    fn code_domain_probes_refuse() {
        // A bare pitch record: 2+2+1+1+4 cells +2 adj +2 ev +1 flag.
        let mut p = [0u8; 15];
        decode_pitch_bytes(&p).unwrap_or_else(|e| panic!("bare legal pitch: {e}"));
        p[5] = codes::MAX_VARIANT + 1;
        assert!(
            decode_pitch_bytes(&p).is_err(),
            "unknown variant must refuse"
        );
        p[5] = 0;
        p[14] = 2; // truncated flag = 2
        assert!(
            decode_pitch_bytes(&p).is_err(),
            "non-canonical bool must refuse"
        );
        // Unknown event tag inside a one-event pitch.
        let mut q = [0u8; 15 + 1];
        q[12] = 1; // event count = 1
        q[14] = codes::MAX_EVENT_TAG + 1;
        assert!(
            decode_pitch_bytes(&q).is_err(),
            "unknown event tag must refuse"
        );
        // BatterSafe aimed at home violates the alphabet law.
        let mut h = [0u8; 15 + 2];
        h[12] = 1; // event count = 1
        h[14] = codes::EV_BATTER_SAFE;
        h[15] = codes::BASE_HOME;
        assert!(
            decode_pitch_bytes(&h).is_err(),
            "BatterSafe must refuse home"
        );
        // Winner code 3 does not exist at the header.
        let good = encode(&fixture()).unwrap_or_else(|e| panic!("encodes: {e}"));
        let mut bad_winner = good;
        bad_winner[84] = 3; // winner byte (see offset arithmetic above)
        assert!(decode(&bad_winner).is_err(), "unknown winner must refuse");
    }

    fn decode_pitch_bytes(bytes: &[u8]) -> Result<PitchRecord, RecordError> {
        let mut r = Read { bytes, at: 0 };
        decode_pitch(&mut r)
    }
}
