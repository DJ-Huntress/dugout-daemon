//! Vendored SHA-256 — the sim-tree sole door for digesting (T-006).
//!
//! SHA-256 is the trust-witness digest of the project: it is the same
//! digest family as the golden manifests (`sha256sum` is law there), and
//! the Tuning Hash ([`crate`] docs, spec 001 §3) is built on it. The
//! `sha2` crate stays outside the determinism quarantine (ADR-0020:
//! {sim, content, libm, std}), so the construction lives here instead —
//! transcribed from the published standard, not invented:
//!
//! - **FIPS 180-4 §4.1–4.3** (padding, message schedule, compression)
//!   and **§5.3.3** (initial hash values). The standard is the reference
//!   implementation; any reviewer can diff this module against it.
//! - **Verifiability over trust:** every expected digest below is
//!   re-derivable on any machine with one shell command —
//!   `printf 'abc' | sha256sum` — i.e. against GNU coreutils, the very
//!   tool the golden-manifest gate already trusts. The length-sweep
//!   vectors were cross-checked twice (coreutils + an independent
//!   implementation) before being pinned here.
//!
//! Determinism notes: pure integer arithmetic only (no floats, no libm,
//! no I/O); SHA-256's own word parsing is big-endian **by the standard's
//! definition** — that is the hash's internal rule and does not touch
//! the little-endian preimage doctrine of `sim::replay`/`content::tuning`.
//!
//! # Examples
//!
//! ```
//! use sim::hash::sha256;
//! // The FIPS 180-4 canonical "abc" digest, first four bytes.
//! assert_eq!(&sha256(b"abc")[..4], &[0xba, 0x78, 0x16, 0xbf]);
//! ```

/// Initial hash values H(0), FIPS 180-4 §5.3.3 (first 32 bits of the
/// fractional parts of the square roots of the first 8 primes).
const H0: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

/// Round constants K, FIPS 180-4 §4.2.2 (first 32 bits of the fractional
/// parts of the cube roots of the first 64 primes).
const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

#[inline]
fn be_u32(b: &[u8], i: usize) -> u32 {
    u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// SHA-256 per FIPS 180-4 §6.2.2: one 512-bit block through the 64-round
/// compression function, adding back into the chaining variables (§6.2,
/// steps 4–6). Caller guarantees `block.len() == 64` (all reads below are
/// in-bounds for exactly that length).
// Transcription fidelity: a–h are the standard's own working-variable
// names (§6.2.2); matching the spec line-for-line beats renaming.
#[allow(clippy::many_single_char_names)]
fn compress(h: &mut [u32; 8], block: &[u8]) {
    // §4.2.2 message schedule: 16 words from the block, then extended.
    let mut w = [0u32; 64];
    for (t, word) in w.iter_mut().enumerate().take(16) {
        *word = be_u32(block, t * 4);
    }
    for t in 16..64 {
        let s0 = w[t - 15].rotate_right(7) ^ w[t - 15].rotate_right(18) ^ (w[t - 15] >> 3);
        // σ1(x) = ROTR17 ⊕ ROTR19 ⊕ SHR10 — no bare-x term (that's Σ1's
        // round-shape, not the schedule's; caught by the pinned vectors).
        let s1 = w[t - 2].rotate_right(17) ^ w[t - 2].rotate_right(19) ^ (w[t - 2] >> 10);
        w[t] = w[t - 16]
            .wrapping_add(s0)
            .wrapping_add(w[t - 7])
            .wrapping_add(s1);
    }

    // §6.2.2 rounds 0..64.
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for t in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ (!e & g);
        let temp1 = hh
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K[t])
            .wrapping_add(w[t]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);
        hh = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }

    // §6.2 steps 5–6: chaining-value addition, big-endian output below.
    for (slot, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
        *slot = slot.wrapping_add(v);
    }
}

/// The digest of `data`: SHA-256, 32 bytes, big-endian words per the
/// standard (this is the byte order `sha256sum` prints as hex).
///
/// # Examples
///
/// ```
/// use sim::hash::sha256;
/// assert_eq!(sha256(b""), {
///     let mut want = [0u8; 32];
///     // e3b0c442… — the empty-message digest, FIPS-pinned below.
///     want.copy_from_slice(&[
///         0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
///         0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
///         0x78, 0x52, 0xb8, 0x55,
///     ]);
///     want
/// });
/// ```
#[must_use]
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h = H0;

    // Whole 64-byte blocks go straight through (§4.1).
    let (blocks, rem) = data.as_chunks::<64>();
    for block in blocks {
        compress(&mut h, block);
    }

    // §4.1 padding: 0x80, then zeros, then the 64-bit big-endian bit
    // length — spilling into a second block when the remainder exceeds
    // 55 bytes. Bit length of any realizable input fits u64 with room to
    // spare (>2^61 bytes is unreachable), so the cast cannot truncate.
    #[allow(clippy::cast_possible_truncation)] // bit length: inputs are far
    // below 2^61 bytes; see note above.
    let bit_len = ((data.len() as u64) << 3).to_be_bytes();
    let pad_blocks = if rem.len() <= 55 { 64 } else { 128 };
    let mut tail = [0u8; 128];
    tail[..rem.len()].copy_from_slice(rem);
    tail[rem.len()] = 0x80;
    tail[pad_blocks - 8..pad_blocks].copy_from_slice(&bit_len);
    let (tail_blocks, _) = tail[..pad_blocks].as_chunks::<64>();
    for block in tail_blocks {
        compress(&mut h, block);
    }

    let mut out = [0u8; 32];
    let (words, _) = out.as_chunks_mut::<4>();
    for (word, slot) in h.iter().zip(words) {
        *slot = word.to_be_bytes();
    }
    out
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::sha256;

    /// Fixed byte pattern for the boundary sweep: LCG
    /// x ← x·6364136223846793005 + 1442695040888963407 (Knuth MMIX),
    /// taking bits 33..40 of each output. Machine-independent integers;
    /// the digests below pin both the pattern and the hash.
    fn pat(n: usize) -> Vec<u8> {
        let mut x = 0x243F_6A88_85A3_08D3u64;
        (0..n)
            .map(|_| {
                x = x
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((x >> 33) & 0xFF) as u8
            })
            .collect()
    }

    fn hex(d: &[u8; 32]) -> String {
        let mut s = String::with_capacity(64);
        for b in d {
            let _ = write!(s, "{b:02x}");
        }
        s
    }

    #[test]
    fn fips180_4_canonical_examples() {
        // The FIPS 180-4 / NIST published example digests — the vectors a
        // reviewer can re-check with `printf 'abc' | sha256sum`.
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // The 'a' x 1,000,000 example (two-block-per-chunk streaming path).
        let million = vec![b'a'; 1_000_000];
        assert_eq!(
            hex(&sha256(&million)),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn boundary_sweep_matches_external_oracles() {
        // Lengths straddle every padding boundary (55/56/57 = one vs two
        // pad blocks; 63/64/65 = block edge). Every expected digest was
        // produced by TWO independent implementations (GNU coreutils
        // sha256sum and Python hashlib) agreeing before it was pinned.
        // Re-derive any row: build pat(n), pipe it to `sha256sum`.
        const VECTORS: &[(usize, &str)] = &[
            (
                0,
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                1,
                "9be3799f24592e94e1f7991e5f312648a509ce2fb1edbafa50a66b65c916539a",
            ),
            (
                2,
                "479f672aae1c11e6bf25475acd6ca26b29bc09b449c4eee8cd552ffda031c9c4",
            ),
            (
                3,
                "f5fc150d8bcc8a216be1a0e94cc65937a18a00f3e71f83f3ad0578eef10865e6",
            ),
            (
                55,
                "779bb3bf4fc098bec7b2fdc12941d67fcf57da48f1cc77d2c5e5f9404d1b110f",
            ),
            (
                56,
                "7c4ea02d510c8688dd904b5e2fdd606edd5e4826f51bf1072c0bcd1c8b2fbdd1",
            ),
            (
                57,
                "65f88628a72571cf988ff2e982de2de5d8a37e85de37bfa617bcd55581bcef82",
            ),
            (
                63,
                "9ffa32347d2af865472a3d6365df53b003237f51318c1cc83369d72e3a10b7b7",
            ),
            (
                64,
                "0a8276948ec171aa939cc5621227d5d2f67226c3fffdd8e0ce03b4c789ee9075",
            ),
            (
                65,
                "8e6909515ff5393fb13676ad021a9adb7fd79675e7cf58a4cb05f856fe565017",
            ),
            (
                66,
                "b17f5c69af682b2532197d67fa5301f8f89635a962e34d4848e2df7a892c5fa6",
            ),
            (
                119,
                "e0cf1017e86b3dd06aa763c77717a5cf30540f9c962831ccb50c4a4dfad603e6",
            ),
            (
                120,
                "07ff4adb343bba9c53ff8a30d66b5e2c74c5b2c11a9ac55282403a554f737bf3",
            ),
            (
                121,
                "8969eb6ec2a5a373a83f1f01c441d9e29d34954c243ace607bd1f16e005201b4",
            ),
            (
                127,
                "1e2c2ab44db0a29bd0eb3d7f12153e3909c60e7340e473a08f130725251b1d9e",
            ),
            (
                128,
                "dff7595ba9a6825504fbe8939ceef8c54e81e734f588b01234edc8447c036e74",
            ),
            (
                129,
                "bb9c09025f56bf40eee74895f668c7f6bb3e49b9c2d511e47981df701a210f8c",
            ),
            (
                130,
                "b990c39b81119f1065f1e1c0f8af7ec0863f6d1804dcf796a5b662ae51fd5626",
            ),
            (
                135,
                "064197512c0e08dbd3d740c169e6939e4229b58ef6a73210e2361d60f992ef02",
            ),
        ];
        for (n, want) in VECTORS {
            assert_eq!(hex(&sha256(&pat(*n))), *want, "sweep length {n}");
        }
    }
}
