//! Determinism spine: the game RNG stream (ADR-0003/ADR-0005 — Sim-side
//! randomness, golden-replay grade). xoroshiro128++ as the stream,
//! splitmix64 as the seeder — the pairing splitmix64 was designed for.
//! Pure integer arithmetic only: bit-deterministic on every IEEE-754
//! compliant target by construction (no transcendentals, no FMA, no
//! platform libm on this path).
//!
//! Provenance: both generators are translated from Blackman & Vigna's
//! public-domain reference C (`xoroshiro128plusplus.c`, `splitmix64.c`).
//! The committed vectors match the reference runs published with the
//! upstream `rand_xoshiro` translation; the full stream was cross-checked
//! against `rand_xoshiro` 0.8.2 over multiple seeds at authoring time
//! (2026-12-13) and independently reproduced by a second, hand-written
//! Python implementation of the same reference C. Ported into this repo
//! review-first (not blind-copied) from the project's second-attempt
//! archive via the M1 reuse queue (HISTORY 2026-12-19); arithmetic is
//! byte-identical to the reviewed original by obligation, not accident —
//! any change to the stream is a format break. The dependency stays out
//! of our graph on purpose: `cargo vet` gates every dependency, and the
//! stream needs none.

/// splitmix64 — the seed decorrelator. Translated from the reference C
/// `splitmix64.c` (Blackman & Vigna, public domain).
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// The game RNG stream: xoroshiro128++, translated from the reference C
/// `xoroshiro128plusplus.c` (Blackman & Vigna, public domain).
///
/// A stream is fully described by the `u64` seed it was created from, so
/// Game Records store seeds, never states: replay constructs an identical
/// stream from the seed.
///
/// # Examples
///
/// ```
/// use sim::rng::Rng;
///
/// let mut first = Rng::new(0x5EED);
/// let mut replay = Rng::new(0x5EED);
/// for _ in 0..64 {
///     assert_eq!(first.next_u64(), replay.next_u64());
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rng {
    s0: u64,
    s1: u64,
}

impl Rng {
    /// Direct state injection. All-zero state is xoroshiro's fixed point;
    /// [`Rng::new`] can never produce it (splitmix64 outputs are a bijection
    /// of state, and its first two outputs can never both be zero), and
    /// only a corrupt save-state restore could reach this with `[0, 0]`.
    fn from_state(state: [u64; 2]) -> Self {
        Self {
            s0: state[0],
            s1: state[1],
        }
    }

    /// Seed the stream with one `u64`: a splitmix64 run fills `s0` then
    /// `s1` with consecutive outputs (the reference C's recommended
    /// seeding, and the pairing splitmix64 was designed for).
    ///
    /// # Examples
    ///
    /// ```
    /// use sim::rng::Rng;
    ///
    /// // The canonical splitmix64(0) first output seeds s0.
    /// let mut rng = Rng::new(0);
    /// let _ = rng.next_u64();
    /// ```
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut sm = SplitMix64::new(seed);
        Self::from_state([sm.next(), sm.next()])
    }

    /// Next 64-bit output of the stream.
    pub fn next_u64(&mut self) -> u64 {
        let s0 = self.s0;
        let mut s1 = self.s1;
        let result = s0.wrapping_add(s1).rotate_left(17).wrapping_add(s0);
        s1 ^= s0;
        self.s0 = s0.rotate_left(49) ^ s1 ^ (s1 << 21);
        self.s1 = s1.rotate_left(28);
        result
    }

    /// Uniform in `[0, 1)` with a 53-bit payload: the high 53 bits scaled
    /// by 2⁻⁵³. Integer shift plus one exact float multiply — the bit
    /// pattern of every output is platform-stable (`as f64` is exact here:
    /// the shifted value is below 2⁵³).
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // The shifted operand is u64 >> 11,
    // hence < 2^53: this specific `as f64` is EXACT, and clippy's loss
    // warning is structurally inapplicable. The exact multiply is the
    // platform-stable float contract (TESTING-CI §5 justified allow).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (9_007_199_254_740_992.0))
    }
}

/// Derive a child stream seed: the first splitmix64 output of
/// `parent_seed ^ stream_id`. One call per stream owner (game, inning,
/// each RNG consumer); keep `(parent, stream_id)` in Game Records so the
/// whole tree is reconstructible from the league seed.
///
/// # Examples
///
/// ```
/// use sim::rng::{derive_seed, Rng};
///
/// let game_seed = derive_seed(0xBEEF_1EA6, 1);
/// let inning_seed = derive_seed(game_seed, 3);
/// let mut inning = Rng::new(inning_seed);
/// let _ = inning.next_u64();
/// ```
#[must_use]
pub fn derive_seed(parent_seed: u64, stream_id: u64) -> u64 {
    SplitMix64::new(parent_seed ^ stream_id).next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_first_output_matches_known_constant() {
        // The canonical splitmix64(0) first output, from the reference
        // implementation (state advances by the golden gamma BEFORE mixing).
        assert_eq!(SplitMix64::new(0).next(), 0xE220_A839_7B1D_CDAF);
    }

    #[test]
    fn splitmix64_matches_reference_vectors() {
        // First 10 values of the reference-vector run published in
        // rand_xoshiro 0.8.2 (produced with splitmix64.c, the reference).
        let expected = [
            1_985_237_415_132_408_290u64,
            2_979_275_885_539_914_483,
            13_511_426_838_097_143_398,
            8_488_337_342_461_049_707,
            15_141_737_807_933_549_159,
            17_093_170_987_380_407_015,
            16_389_528_042_912_955_399,
            13_177_319_091_862_933_652,
            10_841_969_400_225_389_492,
            17_094_824_097_954_834_098,
        ];
        let mut sm = SplitMix64::new(1_477_776_061_723_855_037);
        for &e in &expected {
            assert_eq!(sm.next(), e);
        }
    }

    #[test]
    fn xoroshiro128plusplus_matches_reference_vectors() {
        // State (s0, s1) = (1, 2); the first 10 outputs of the reference
        // vector published with the upstream translation of
        // xoroshiro128plusplus.c ("produced with the reference C version").
        let expected = [
            393_217u64,
            669_327_710_093_319,
            1_732_421_326_133_921_491,
            11_394_790_081_659_126_983,
            9_555_452_776_773_192_676,
            3_586_421_180_005_889_563,
            1_691_397_964_866_707_553,
            10_735_626_796_753_111_697,
            15_216_282_715_349_408_991,
            14_247_243_556_711_267_923,
        ];
        let mut rng = Rng::from_state([1, 2]);
        for &e in &expected {
            assert_eq!(rng.next_u64(), e);
        }
    }

    #[test]
    fn seed_fills_state_with_two_splitmix64_outputs() {
        // Seeding contract (reference C: "seed a splitmix64 generator and
        // use its output to fill s"): s0 then s1, consecutive outputs.
        let mut sm = SplitMix64::new(42);
        let a = sm.next();
        let b = sm.next();
        let mut seeded = Rng::new(42);
        let mut explicit = Rng::from_state([a, b]);
        for _ in 0..8 {
            assert_eq!(seeded.next_u64(), explicit.next_u64());
        }
    }

    #[test]
    fn derive_seed_matches_spec_formula() {
        // child_seed = splitmix64(parent_seed ^ stream_id), first output.
        let parent = 0x1234_ABCDu64;
        let stream_id = 7u64;
        let mut sm = SplitMix64::new(parent ^ stream_id);
        assert_eq!(derive_seed(parent, stream_id), sm.next());
    }

    #[test]
    fn derive_seed_is_deterministic_and_id_dependent() {
        assert_eq!(derive_seed(9, 1), derive_seed(9, 1));
        assert_ne!(derive_seed(9, 1), derive_seed(9, 2));
        assert_ne!(derive_seed(9, 1), derive_seed(10, 1));
    }

    #[test]
    fn next_f64_is_in_unit_interval() {
        let mut rng = Rng::new(0xC0_FFEE);
        for _ in 0..1000 {
            let x = rng.next_f64();
            assert!((0.0..1.0).contains(&x), "out of [0,1): {x}");
        }
    }

    #[test]
    fn value_stability_golden_stream() {
        // B.9 byte-stability guard: any accidental change to the stream,
        // seeding, or the f64 conversion must fail this test. Correctness
        // is established by the reference-vector tests and the
        // rand_xoshiro cross-check; these bytes only freeze the result
        // (independently reproduced by a second, hand-written Python
        // implementation of the same reference C, 2026-12-13).
        const SEED: u64 = 0xADDA_B105_F00D_CAFE;
        const GOLDEN_U64: [u64; 16] = [
            0xEF8A_4DE5_050B_C6B2,
            0xCD07_5D02_CA93_86EF,
            0xD0F8_3E91_A55E_2CD3,
            0x56CE_1495_A169_DF20,
            0x2E5B_E933_1625_DD4C,
            0x12A7_22A3_D3FA_B944,
            0x40F3_4F36_71FF_2DAA,
            0x33AD_F82B_8055_1616,
            0xC099_CD0D_51CF_DB32,
            0x2115_303B_D4E7_1B38,
            0xE6BE_DA18_8243_7796,
            0x5AE4_A4EE_2978_3145,
            0x89F3_1DA1_B82D_EB1E,
            0xC6ED_9CDC_4810_E780,
            0x1CFD_DD52_A46D_EA55,
            0x0BE4_60F4_3618_390C,
        ];
        const GOLDEN_F64_BITS: [u64; 4] = [
            0x3FED_F149_BCA0_A178,
            0x3FE9_A0EB_A059_5270,
            0x3FEA_1F07_D234_ABC5,
            0x3FD5_B385_2568_5A76,
        ];

        let mut rng = Rng::new(SEED);
        for (i, &g) in GOLDEN_U64.iter().enumerate() {
            assert_eq!(rng.next_u64(), g, "u64 stream at {i}");
        }
        let mut rng = Rng::new(SEED);
        for (i, &g) in GOLDEN_F64_BITS.iter().enumerate() {
            assert_eq!(rng.next_f64().to_bits(), g, "f64 stream at {i}");
        }
    }
}
