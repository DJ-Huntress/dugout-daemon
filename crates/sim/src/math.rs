//! The sole transcendental door for the sim tree (ADR-0002 / T-005).
//!
//! Every non-exact float function used by sim/content/harness goes through
//! this module. The `libm` dependency is compile-visible to `sim`, but by
//! the float-gate contract it may be called ONLY here: clippy
//! `disallowed-methods` (repo `clippy.toml`, deny-leveled in the crate
//! attributes) bans std's platform-libm-backed methods, and the CI grep
//! net bans reaching around this door (`libm::` outside this file).
//!
//! Determinism basis: `libm` 0.2.6 computes in pure software — identical
//! instruction sequences on every target, no host libm, no FMA, no
//! hardware transcendental unit. The pinned expected-bit tests below are
//! the value-stability wall: a bump of this dependency that changes any
//! output bit is a Tuning-Hash-visible format event.

/// Sine. Input in radians.
#[must_use]
pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

/// Cosine. Input in radians.
#[must_use]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

/// Tangent. Input in radians.
#[must_use]
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

/// Arcsine, output in radians.
#[must_use]
pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}

/// Arccosine, output in radians.
#[must_use]
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

/// Arctangent, output in radians.
#[must_use]
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}

/// Four-quadrant arctangent `y/x`, output in radians.
#[must_use]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// Hyperbolic sine.
#[must_use]
pub fn sinh(x: f64) -> f64 {
    libm::sinh(x)
}

/// Hyperbolic cosine.
#[must_use]
pub fn cosh(x: f64) -> f64 {
    libm::cosh(x)
}

/// Hyperbolic tangent.
#[must_use]
pub fn tanh(x: f64) -> f64 {
    libm::tanh(x)
}

/// Inverse hyperbolic sine.
#[must_use]
pub fn asinh(x: f64) -> f64 {
    libm::asinh(x)
}

/// Inverse hyperbolic cosine.
#[must_use]
pub fn acosh(x: f64) -> f64 {
    libm::acosh(x)
}

/// Inverse hyperbolic tangent.
#[must_use]
pub fn atanh(x: f64) -> f64 {
    libm::atanh(x)
}

/// Exponential, base *e*.
#[must_use]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

/// Exponential, base 2 (exponent form).
#[must_use]
pub fn exp2(x: f64) -> f64 {
    libm::exp2(x)
}

/// Natural logarithm.
/// (libm 0.2.6 spells this `log`; a later pin may expose `ln` directly.)
#[must_use]
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

/// Natural logarithm of `1 + x`, accurate near zero.
#[must_use]
pub fn log1p(x: f64) -> f64 {
    libm::log1p(x)
}

// `log(x, base)` (arbitrary base) is INTENTIONALLY ABSENT: libm 0.2.6
// provides only the natural log. A base-conversion helper would be a
// reviewed addition (T-007+ if a consumer appears), not a silent one.

/// Logarithm, base 2.
#[must_use]
pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}

/// Logarithm, base 10.
#[must_use]
pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}

/// `x` raised to the real power `y`.
#[must_use]
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// `x` raised to the integer power `n`.
/// (libm has no `powi` and never will: it ports MUSL, and C has no
/// `powi` — verified across every release 0.2.6→0.2.16 and the merged
/// compiler-builtins tree; HISTORY 2026-12-21. This shim is bit-stable
/// across targets but ≤2 ulp from repeated multiplication. If a feature
/// ever needs exponentiation-by-squaring exactly, the door grows a
/// binary-exponentiation helper (plain f64 mults, vendored-PRNG
/// doctrine) — never a dependency change.)
#[must_use]
pub fn powi(x: f64, n: i32) -> f64 {
    libm::pow(x, f64::from(n))
}

/// Cube root.
#[must_use]
pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}

/// Hypotenuse `sqrt(x*x + y*y)` without spurious overflow.
#[must_use]
pub fn hypot(x: f64, y: f64) -> f64 {
    libm::hypot(x, y)
}

/// Floating-point remainder of `x/y` (C `fmod` semantics).
#[must_use]
pub fn fmod(x: f64, y: f64) -> f64 {
    libm::fmod(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "capture-only: rerun with --ignored --nocapture when bumping libm"]
    fn capture_bits() {
        let cases: &[(&str, f64)] = &[
            ("sin_1", sin(1.0)),
            ("cos_1", cos(1.0)),
            ("tan_1", tan(1.0)),
            ("asin_half", asin(0.5)),
            ("acos_1", acos(1.0)),
            ("atan_1", atan(1.0)),
            ("atan2_34", atan2(3.0, 4.0)),
            ("sinh_1", sinh(1.0)),
            ("cosh_1", cosh(1.0)),
            ("tanh_1", tanh(1.0)),
            ("asinh_1", asinh(1.0)),
            ("acosh_2", acosh(2.0)),
            ("atanh_half", atanh(0.5)),
            ("exp_1", exp(1.0)),
            ("exp2_10", exp2(10.0)),
            ("ln_e", ln(core::f64::consts::E)),
            ("log1p_tiny", log1p(1e-9)),
            ("log2_1024", log2(1024.0)),
            ("log10_1e6", log10(1_000_000.0)),
            ("pow_3_2p5", pow(3.0, 2.5)),
            ("powi_7_13", powi(7.0, 13)),
            ("cbrt_27", cbrt(27.0)),
            ("hypot_34", hypot(3.0, 4.0)),
            ("fmod_7_2", fmod(7.0, 2.0)),
        ];
        for (name, x) in cases {
            eprintln!("BIT {name} {:#018x}", x.to_bits());
        }
    }

    #[test]
    fn libm_026_value_stability_bits() {
        // Value-stability wall. Constants captured from libm 0.2.6 (the
        // network-audited pin) and sanity-anchored: ln(e), exp2(10),
        // hypot(3,4), cbrt(27), log10(1e6), fmod(7,2), acos(1) all land on
        // their exact mathematical values. A dependency bump that changes
        // any bit must fail here; if the change is intentional, these
        // constants move in the same commit as the Tuning-Hash bump —
        // format events become explicit in review, never silent.
        let cases: &[(&str, f64, u64)] = &[
            ("sin_1", sin(1.0), 0x3FEA_ED54_8F09_0CEE),
            ("cos_1", cos(1.0), 0x3FE1_4A28_0FB5_068C),
            ("tan_1", tan(1.0), 0x3FF8_EB24_5CBE_E3A6),
            ("asin_half", asin(0.5), 0x3FE0_C152_382D_7366),
            ("acos_1", acos(1.0), 0x0000_0000_0000_0000),
            ("atan_1", atan(1.0), 0x3FE9_21FB_5444_2D18),
            ("atan2_34", atan2(3.0, 4.0), 0x3FE4_978F_A326_9EE1),
            ("sinh_1", sinh(1.0), 0x3FF2_CD9F_C44E_B982),
            ("cosh_1", cosh(1.0), 0x3FF8_B075_51D9_F551),
            ("tanh_1", tanh(1.0), 0x3FE8_5EFA_B514_F394),
            ("asinh_1", asinh(1.0), 0x3FEC_3436_6179_D427),
            ("acosh_2", acosh(2.0), 0x3FF5_1242_7198_0434),
            ("atanh_half", atanh(0.5), 0x3FE1_93EA_7AAD_030A),
            ("exp_1", exp(1.0), 0x4005_BF0A_8B14_576A),
            ("exp2_10", exp2(10.0), 0x4090_0000_0000_0000),
            ("ln_e", ln(core::f64::consts::E), 0x3FF0_0000_0000_0000),
            ("log1p_tiny", log1p(1e-9), 0x3E11_2E0B_E801_F1D9),
            ("log2_1024", log2(1024.0), 0x4024_0000_0000_0000),
            ("log10_1e6", log10(1_000_000.0), 0x4018_0000_0000_0000),
            ("pow_3_2p5", pow(3.0, 2.5), 0x402F_2D4A_4563_5640),
            ("powi_7_13", powi(7.0, 13), 0x4236_8F08_F8E7_0000),
            ("cbrt_27", cbrt(27.0), 0x4008_0000_0000_0000),
            ("hypot_34", hypot(3.0, 4.0), 0x4014_0000_0000_0000),
            ("fmod_7_2", fmod(7.0, 2.0), 0x3FF0_0000_0000_0000),
        ];
        for (name, got, want) in cases {
            assert_eq!(got.to_bits(), *want, "{name}");
        }
    }
}
