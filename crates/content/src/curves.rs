//! Probability **Curve Table** machinery (spec 001 §7's "explicit,
//! data-tunable curves", T-011 grill rulings) — pure data plus a pure
//! evaluator. No draw site consults any of this yet: every draw is
//! placeholder-uniform until T-016 swaps the curve-live seam, and the
//! Tuning Hash slots fill at that moment, not here (ADR-0033). The
//! product [`CurveSet`] ships **empty** — "P4's bands, not taste, own
//! realism" (T-008 doctrine), so this module ships machinery and the
//! canonical byte format, with test fixtures as the only data.
//!
//! # Shape rulings (ADR-0033)
//!
//! * **Piecewise-multilinear over breakpoints** (rulings 3/7): each axis
//!   is a strictly increasing knot vector; between knots the surface is
//!   multilinear; outside the domain the output **clamps** flat. A
//!   one-knot axis is a constant. Exactness law: evaluating exactly at
//!   a knot (or a corner of knots) returns the table value *exactly* —
//!   zero-weight corners contribute `0.0` and unit corners multiply by
//!   `1.0`, so knot probes are safe in tests and tuning.
//! * **Closed slot registry** (ruling 6): [`CurveSlot`] mirrors the
//!   seams' existing rate fields — the four `pitch::PitchTables` rates
//!   and the four `play::PlayTables` rates. Discriminants are permanent
//!   wire ids: **append-only, never renumber**. A §4.4 contact-quality
//!   slot appends the day a draw consumes one.
//! * **Canonical bytes** (ruling 9): raw IEEE-754 `f64` little-endian
//!   bit patterns, strict field order, [`CurveSet::canonical_bytes`].
//!   The payload rides the tuning preimage *unwitnessed* until T-016,
//!   so the format itself is still cheap to evolve — the magic digit is
//!   the pre-paid bump path if it ever isn't.
//! * **Float posture** (ADR-0002): evaluation is pure `+ - * /` — no
//!   door calls needed, and `sim::math` stays unimported here; the
//!   summation order is fixed (ascending corner index), so the
//!   evaluator is deterministic on every target by construction.

use crate::library::ValidationError;

/// Payload format identity, replay-style (mirrors `TUNING_MAGIC`): a
/// format bump turns old bytes into a legible mismatch downstream.
pub const CURVE_MAGIC: &[u8; 8] = b"BSIMCTB1";

/// Canonical-encoding guards: config-sized tables are far under these;
/// anything larger is a bug or an attack, and `u32` length prefixes
/// must never silently truncate.
const MAX_AXES: usize = 8;
const MAX_KNOTS_PER_AXIS: usize = 64;
const MAX_VALUES: usize = 1 << 16;

/// A curve's permanent wire id — the closed registry (ADR-0033
/// ruling 6): one slot per existing seam rate field. Additive growth
/// rule: new draws append new ids; existing ids are frozen, so canonical
/// bytes and future tape stay interpretable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u32)]
pub enum CurveSlot {
    /// `PitchTables::swing_rate` — P(batter swings).
    Swing = 1,
    /// `PitchTables::contact_rate` — P(contact | swung at).
    Contact = 2,
    /// `PitchTables::fair_rate` — P(fair | contact).
    Fair = 3,
    /// `PitchTables::hbp_rate` — P(HBP | taken, out of zone).
    Hbp = 4,
    /// `PlayTables::fly_caught_rate` — P(caught | fair fly).
    FlyCaught = 5,
    /// `PlayTables::line_caught_rate` — P(caught | line drive).
    LineCaught = 6,
    /// `PlayTables::ground_out_rate` — P(retired on fielding | GB).
    GroundOut = 7,
    /// `PlayTables::handling_error_rate` — P(catcher handling error).
    HandlingError = 8,
}

impl CurveSlot {
    /// Stable wire token (registry documentation and loader errors).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Swing => "swing",
            Self::Contact => "contact",
            Self::Fair => "fair",
            Self::Hbp => "hbp",
            Self::FlyCaught => "fly_caught",
            Self::LineCaught => "line_caught",
            Self::GroundOut => "ground_out",
            Self::HandlingError => "handling_error",
        }
    }

    /// Permanent wire id, as encoded (u32 LE in canonical bytes).
    #[must_use]
    pub const fn id(self) -> u32 {
        self as u32
    }
}

/// One input axis of a curve: its strictly increasing **Breakpoint**
/// knot vector, `f64` to accept any numeric the wiring may feed
/// (attribute probes, zone distances — attributes arrive widened from
/// `u8` by the caller, ruling 8).
#[derive(Debug, Clone, PartialEq)]
pub struct CurveAxis {
    /// Strictly increasing knots, 1..=`MAX_KNOTS_PER_AXIS` long. One
    /// knot is legal and means: this axis is constant.
    pub knots: Vec<f64>,
}

/// A curve **Curve Table**: an `n`-axis knot grid plus row-major values
/// (last axis fastest). Values are probabilities and must lie in
/// `[0, 1]` — the surface is then a convex combination of them, so the
/// output is too.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveTable {
    /// The axes, outermost first; `1..=MAX_AXES` of them (a zero-axis
    /// table is a constant expressed as a value list — express it as
    /// one knot per the 1-axis law instead, so arity is never 0).
    pub axes: Vec<CurveAxis>,
    /// Row-major surface values, `∏ axis.knots.len()` of them, each in
    /// `[0, 1]`.
    pub values: Vec<f64>,
}

impl CurveTable {
    /// Structural validation: axis/knot/value counts in canonical
    /// bounds, knots strictly increasing and finite, values finite and
    /// probabilic. Paths are `CurveSet`-relative (e.g. `swing.axes[0]`).
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        let mut out = Vec::new();
        if self.axes.is_empty() || self.axes.len() > MAX_AXES {
            out.push(ValidationError::new(
                format!("{path}.axes"),
                format!("axis count must be 1..={MAX_AXES}"),
            ));
        }
        let mut product: usize = 1;
        let mut arity_ok = self.axes.len() <= MAX_AXES && !self.axes.is_empty();
        for (a, axis) in self.axes.iter().enumerate() {
            let apath = format!("{path}.axes[{a}]");
            if axis.knots.is_empty() || axis.knots.len() > MAX_KNOTS_PER_AXIS {
                out.push(ValidationError::new(
                    apath,
                    format!("knot count must be 1..={MAX_KNOTS_PER_AXIS}"),
                ));
                arity_ok = false;
                continue;
            }
            for (i, w) in axis.knots.windows(2).enumerate() {
                // partial_cmp, not `<`: a NaN pair is "not Less", which
                // is exactly the finding we want to report.
                if !matches!(w[0].partial_cmp(&w[1]), Some(core::cmp::Ordering::Less))
                    || !w[1].is_finite()
                {
                    out.push(ValidationError::new(
                        apath.clone(),
                        format!(
                            "knots[{i}]..knots[{}] must be strictly increasing and finite",
                            i + 1
                        ),
                    ));
                    break;
                }
            }
            if !axis.knots[0].is_finite() {
                out.push(ValidationError::new(
                    apath.clone(),
                    "knots[0] must be finite",
                ));
            }
            if let Some(next) = product.checked_mul(axis.knots.len()) {
                product = next;
            } else {
                out.push(ValidationError::new(
                    apath,
                    "axis lengths overflow a value index",
                ));
                arity_ok = false;
            }
        }
        if self.values.len() > MAX_VALUES {
            out.push(ValidationError::new(
                format!("{path}.values"),
                format!("value count must not exceed {MAX_VALUES}"),
            ));
            arity_ok = false;
        }
        if arity_ok && self.values.len() != product {
            out.push(ValidationError::new(
                format!("{path}.values"),
                format!(
                    "value count {} does not match the axis grid ({product})",
                    self.values.len()
                ),
            ));
        }
        for (i, v) in self.values.iter().enumerate() {
            if !(0.0..=1.0).contains(v) {
                // Covers NaN and out-of-range in one law: probabilities
                // are [0,1], nothing else is representable.
                out.push(ValidationError::new(
                    format!("{path}.values[{i}]"),
                    format!("value {v} is not a probability in [0, 1]"),
                ));
            }
        }
        out
    }

    /// The arity this table's inputs must match.
    #[must_use]
    pub fn arity(&self) -> usize {
        self.axes.len()
    }

    /// Multilinear evaluation with flat clamping outside the domain.
    ///
    /// Determinism: per-axis interval location is a binary search (a
    /// total order on strictly increasing knots), and the corner
    /// summation runs in fixed ascending corner order — same inputs,
    /// same bits, every target (ADR-0002 posture without touching a
    /// door function: `+ - * /` only).
    fn evaluate(&self, inputs: &[f64]) -> Result<f64, CurveEvalError> {
        if inputs.len() != self.axes.len() {
            return Err(CurveEvalError::ArityMismatch {
                expected: self.axes.len(),
                got: inputs.len(),
            });
        }
        // The corner sum shifts `1 << axes.len()`; MAX_AXES bounds it
        // even for a table that skipped validate (evaluate defends).
        if self.axes.len() > MAX_AXES {
            return Err(CurveEvalError::InvalidTable);
        }
        // Per axis: the bracketing knot pair (lo, hi) and the blend t.
        // Outside the domain the axis collapses onto the end knot
        // (lo == hi, t = 0): the end face is evaluated exactly, which
        // IS the flat clamp. A knot-exact input lands with t = 0 at a
        // left knot or t = 1 at the right end, and the corner weights
        // then reproduce table values exactly (weight 1.0 / 0.0 law).
        let mut locs: Vec<(usize, usize, f64)> = Vec::with_capacity(self.axes.len());
        for (a, (&x, axis)) in inputs.iter().zip(&self.axes).enumerate() {
            if !x.is_finite() {
                return Err(CurveEvalError::NonFiniteInput { axis: a });
            }
            if axis.knots.is_empty() {
                return Err(CurveEvalError::InvalidTable);
            }
            locs.push(locate(&axis.knots, x));
        }
        // Row-major strides, last axis fastest.
        let mut strides = vec![0usize; self.axes.len()];
        let mut stride = 1usize;
        let mut total = 1usize;
        for (a, axis) in self.axes.iter().enumerate().rev() {
            strides[a] = stride;
            stride = stride.saturating_mul(axis.knots.len());
            total = total.saturating_mul(axis.knots.len());
        }
        if self.values.len() != total {
            return Err(CurveEvalError::InvalidTable);
        }
        // Corner sum: 2^n corners, fixed ascending order. Index picks
        // lo or hi per axis; weight is (1 - t) or t.
        let corners = 1usize << self.axes.len();
        let mut acc = 0.0f64;
        for corner in 0..corners {
            let mut idx = 0usize;
            let mut w = 1.0f64;
            for (a, &(lo, hi, t)) in locs.iter().enumerate() {
                if corner & (1 << a) == 0 {
                    idx += lo * strides[a];
                    w *= 1.0 - t;
                } else {
                    idx += hi * strides[a];
                    w *= t;
                }
            }
            // Zero-weight corners contribute exactly 0.0 (values are
            // finite), which is what keeps knot/cornerness probes
            // bit-exact.
            acc += w * self.values[idx];
        }
        Ok(acc)
    }
}

/// Locate `x` on one strictly increasing, finite knot vector: the
/// bracketing indices and the blend. Outside the domain collapses onto
/// the end knot (`lo == hi`, `t = 0`) — the exact-face clamp; a single
/// knot is a constant axis, collapsed by the same law.
fn locate(k: &[f64], x: f64) -> (usize, usize, f64) {
    let n = k.len();
    if n == 1 || x <= k[0] {
        return (0, 0, 0.0);
    }
    if x >= k[n - 1] {
        return (n - 1, n - 1, 0.0);
    }
    // Interior: largest lo with k[lo] <= x (binary search; strictly
    // increasing knots make it unique).
    let mut lo = 0usize;
    let mut hi = n - 1;
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if k[mid] <= x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo, lo + 1, (x - k[lo]) / (k[lo + 1] - k[lo]))
}

/// Why an evaluation refused. Absent tables are not an error — the
/// product state is empty, and wiring decides its own default (ruling
/// 10: no product taste until T-016).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveEvalError {
    /// Input vector length differs from the table's arity — caller bug.
    ArityMismatch { expected: usize, got: usize },
    /// An input is NaN or infinite.
    NonFiniteInput { axis: usize },
    /// The table is structurally inconsistent (lengths disagree) —
    /// data that skipped [`CurveTable::validate`].
    InvalidTable,
}

impl core::fmt::Display for CurveEvalError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ArityMismatch { expected, got } => {
                write!(f, "curve arity {expected}, got {got} inputs")
            }
            Self::NonFiniteInput { axis } => {
                write!(f, "curve input on axis {axis} is not finite")
            }
            Self::InvalidTable => write!(f, "curve table is structurally inconsistent"),
        }
    }
}

impl std::error::Error for CurveEvalError {}

/// A **Curve Set**: at most one table per slot. `BTreeMap` so
/// canonical-byte order is the slot-id order by construction, never
/// by hash luck (the nondeterminism-finder's favorite trap).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CurveSet {
    /// Tables by slot; empty is the shipped product state (ADR-0033
    /// ruling 10).
    pub tables: std::collections::BTreeMap<CurveSlot, CurveTable>,
}

impl CurveSet {
    /// The shipped product state: no curves. Every draw rides its
    /// placeholder until T-016 wires the seam (the "P4's bands, not
    /// taste" law — there is nothing calibrated to ship yet).
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            tables: std::collections::BTreeMap::new(),
        }
    }

    /// Collect structural findings for every table, slot-tagged path.
    #[must_use]
    pub fn validate(&self) -> Vec<ValidationError> {
        let mut out = Vec::new();
        for (slot, table) in &self.tables {
            out.extend(table.validate(slot.as_str()));
        }
        out
    }

    /// Evaluate a slot: `Ok(None)` when no table is present (the
    /// product state answers nothing — wiring picks the default),
    /// `Ok(Some(p))` through the table.
    ///
    /// # Errors
    ///
    /// [`CurveEvalError::ArityMismatch`] when `inputs` length differs
    /// from the table's arity; [`CurveEvalError::NonFiniteInput`] on a
    /// NaN/infinite input; [`CurveEvalError::InvalidTable`] when the
    /// table's lengths disagree (data that skipped `validate`).
    pub fn evaluate(&self, slot: CurveSlot, inputs: &[f64]) -> Result<Option<f64>, CurveEvalError> {
        match self.tables.get(&slot) {
            None => Ok(None),
            Some(table) => table.evaluate(inputs).map(Some),
        }
    }

    /// The canonical `CURVE_TABLES` payload bytes (ADR-0033 ruling 9):
    /// raw IEEE-754 `f64` LE, strict order —
    ///
    /// | bytes | field                                        |
    /// |-------|----------------------------------------------|
    /// | 8     | [`CURVE_MAGIC`]                                |
    /// | 4     | entry count `u32` LE                           |
    /// | var   | per entry, ascending slot id:                   |
    /// |       | · slot id `u32` LE                             |
    /// |       | · axis count `u32` LE                          |
    /// |       | · per axis: knot count `u32` LE + knots f64 LE |
    /// |       | · value count `u32` LE + values f64 LE         |
    ///
    /// The unwitnessed-until-T-016 posture is what keeps this format
    /// revisitable; once a witness exists, a bump goes through the
    /// magic digit like every recipe before it.
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        // One pass to size exactly: entries are small, and a canonical
        // encoder that pre-counts beats one that guesses capacity.
        let mut out = Vec::with_capacity(8 + 4 + self.tables.len() * 64);
        out.extend_from_slice(CURVE_MAGIC);
        // Lengths « 2^32 by the MAX_* guards validate() enforces; the
        // same posture as tuning.rs's length casts.
        #[allow(clippy::cast_possible_truncation)] // config-sized; see note
        out.extend_from_slice(&(self.tables.len() as u32).to_le_bytes());
        for (slot, table) in &self.tables {
            out.extend_from_slice(&slot.id().to_le_bytes());
            #[allow(clippy::cast_possible_truncation)] // ≤ MAX_AXES
            out.extend_from_slice(&(table.axes.len() as u32).to_le_bytes());
            for axis in &table.axes {
                #[allow(clippy::cast_possible_truncation)] // ≤ MAX_KNOTS…
                out.extend_from_slice(&(axis.knots.len() as u32).to_le_bytes());
                for k in &axis.knots {
                    out.extend_from_slice(&k.to_le_bytes());
                }
            }
            #[allow(clippy::cast_possible_truncation)] // ≤ MAX_VALUES
            out.extend_from_slice(&(table.values.len() as u32).to_le_bytes());
            for v in &table.values {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis(knots: &[f64]) -> CurveAxis {
        CurveAxis {
            knots: knots.to_vec(),
        }
    }

    fn line(knots: &[f64], values: &[f64]) -> CurveTable {
        CurveTable {
            axes: vec![axis(knots)],
            values: values.to_vec(),
        }
    }

    fn set(slot: CurveSlot, table: CurveTable) -> CurveSet {
        CurveSet {
            tables: [(slot, table)].into_iter().collect(),
        }
    }

    /// The house test voice for the evaluator: a probability out, or a
    /// legible panic (workspace lints deny unwrap/expect — tests too).
    fn ev(s: &CurveSet, slot: CurveSlot, inputs: &[f64]) -> f64 {
        match s.evaluate(slot, inputs) {
            Ok(Some(v)) => v,
            other => panic!(
                "expected a probability for slot {} at {inputs:?}, got {other:?}",
                slot.as_str()
            ),
        }
    }

    #[test]
    fn slot_ids_are_the_frozen_registry() {
        // Wire-id law: append-only. This test is the tripwire against
        // silent renumbering — a renumber rewrites history bytes.
        let ids: Vec<(CurveSlot, u32)> = [
            CurveSlot::Swing,
            CurveSlot::Contact,
            CurveSlot::Fair,
            CurveSlot::Hbp,
            CurveSlot::FlyCaught,
            CurveSlot::LineCaught,
            CurveSlot::GroundOut,
            CurveSlot::HandlingError,
        ]
        .into_iter()
        .map(|s| (s, s.id()))
        .collect();
        let want: Vec<(&str, u32)> = vec![
            ("swing", 1),
            ("contact", 2),
            ("fair", 3),
            ("hbp", 4),
            ("fly_caught", 5),
            ("line_caught", 6),
            ("ground_out", 7),
            ("handling_error", 8),
        ];
        let got: Vec<(&str, u32)> = ids.iter().map(|(s, i)| (s.as_str(), *i)).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn evaluation_is_exact_at_every_knot() {
        let s = set(
            CurveSlot::Swing,
            line(&[0.0, 25.0, 50.0, 100.0], &[0.2, 0.3, 0.55, 0.9]),
        );
        for (x, want) in [(0.0, 0.2), (25.0, 0.3), (50.0, 0.55), (100.0, 0.9)] {
            assert_eq!(
                ev(&s, CurveSlot::Swing, &[x]),
                want,
                "knot {x} must return its table value exactly"
            );
        }
    }

    #[test]
    fn between_knots_is_linear_and_outside_clamps_flat() {
        let s = set(CurveSlot::Contact, line(&[0.0, 100.0], &[0.25, 0.75]));
        // Halfway: 0.25 + 0.5 * 0.5 — exact bits (0.5 is a power of two).
        assert_eq!(ev(&s, CurveSlot::Contact, &[50.0]), 0.25 + 0.5 * 0.5);
        // Clamped: flat beyond the end knots, on both sides.
        assert_eq!(ev(&s, CurveSlot::Contact, &[-10.0]), 0.25);
        assert_eq!(ev(&s, CurveSlot::Contact, &[1e9]), 0.75);
    }

    #[test]
    fn single_knot_axis_is_constant() {
        let s = set(CurveSlot::Fair, line(&[42.0], &[0.6]));
        for x in [-100.0, 0.0, 42.0, 1e6] {
            assert_eq!(ev(&s, CurveSlot::Fair, &[x]), 0.6);
        }
    }

    #[test]
    fn two_dimensional_corners_are_exact_and_center_is_quarterly() {
        // axes = [contact, eye]; row-major, eye fastest.
        let table = CurveTable {
            axes: vec![axis(&[0.0, 100.0]), axis(&[0.0, 100.0])],
            values: vec![0.1, 0.2, 0.3, 0.4],
        };
        let s = set(CurveSlot::Hbp, table);
        let e = |c: f64, ey: f64| ev(&s, CurveSlot::Hbp, &[c, ey]);
        assert_eq!(e(0.0, 0.0), 0.1);
        assert_eq!(e(0.0, 100.0), 0.2);
        assert_eq!(e(100.0, 0.0), 0.3);
        assert_eq!(e(100.0, 100.0), 0.4);
        // Center: quarter of each corner, summed in the evaluator's
        // corner order (0b00, 0b01=axis0-hi, 0b10=axis1-hi, 0b11) —
        // float addition is non-associative, so the order IS the law.
        assert_eq!(e(50.0, 50.0), 0.025 + 0.075 + 0.05 + 0.1);
        // Edge midpoints: linear along one axis, exact on the other.
        assert_eq!(e(0.0, 50.0), 0.1 + 0.5 * (0.2 - 0.1));
    }

    #[test]
    fn missing_slot_says_nothing_and_arity_mismatch_refuses() {
        let s = CurveSet::empty();
        assert!(matches!(s.evaluate(CurveSlot::Swing, &[50.0]), Ok(None)));
        let s2 = set(CurveSlot::Swing, line(&[0.0, 100.0], &[0.5, 0.6]));
        assert_eq!(
            s2.evaluate(CurveSlot::Swing, &[50.0, 60.0]),
            Err(CurveEvalError::ArityMismatch {
                expected: 1,
                got: 2
            })
        );
    }

    #[test]
    fn non_finite_inputs_refuse() {
        let s = set(CurveSlot::Swing, line(&[0.0, 100.0], &[0.5, 0.6]));
        assert_eq!(
            s.evaluate(CurveSlot::Swing, &[f64::NAN]),
            Err(CurveEvalError::NonFiniteInput { axis: 0 })
        );
        assert_eq!(
            s.evaluate(CurveSlot::Swing, &[f64::INFINITY]),
            Err(CurveEvalError::NonFiniteInput { axis: 0 })
        );
    }

    #[test]
    fn inconsistent_table_refuses_instead_of_reaching() {
        // values shorter than the axis grid: evaluate must refuse, not
        // index out of bounds. (Construction would have caught this;
        // evaluate defends anyway.)
        let bad = line(&[0.0, 50.0, 100.0], &[0.5]);
        let s = set(CurveSlot::Swing, bad);
        assert_eq!(
            s.evaluate(CurveSlot::Swing, &[50.0]),
            Err(CurveEvalError::InvalidTable)
        );
    }

    #[test]
    fn validation_collects_shape_findings() {
        let mut bad_axes = vec![axis(&[10.0, 5.0])]; // decreasing
        bad_axes.push(axis(&[])); // empty
        let t = CurveTable {
            axes: bad_axes,
            values: vec![0.5, f64::NAN, 1.5],
        };
        let findings = t.validate("swing");
        let paths: Vec<&str> = findings.iter().map(|f| f.path.as_str()).collect();
        assert!(paths.contains(&"swing.axes[0]"), "got {paths:?}");
        assert!(paths.contains(&"swing.axes[1]"), "got {paths:?}");
        assert!(paths.contains(&"swing.values[1]"), "got {paths:?}");
        assert!(paths.contains(&"swing.values[2]"), "got {paths:?}");
    }

    #[test]
    fn validation_flags_grid_mismatch() {
        let t = CurveTable {
            axes: vec![axis(&[0.0, 1.0]), axis(&[0.0, 1.0])],
            values: vec![0.5; 3], // grid wants 4
        };
        let findings = t.validate("contact");
        assert_eq!(findings.len(), 1);
        assert!(findings[0].message.contains("grid"), "{findings:?}");
    }

    #[test]
    fn empty_set_validates_and_encodes_the_bare_frame() {
        let s = CurveSet::empty();
        assert_eq!(s.validate(), Vec::new());
        let mut want = Vec::new();
        want.extend_from_slice(CURVE_MAGIC);
        want.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(s.canonical_bytes(), want);
    }

    #[test]
    fn canonical_bytes_match_hand_built_layout() {
        // Hand-built golden: the format table in canonical_bytes' doc,
        // byte for byte — the strongest witness a one-way encoder gets.
        let s = set(CurveSlot::GroundOut, line(&[0.0, 100.0], &[0.25, 0.75]));
        let mut want = Vec::new();
        want.extend_from_slice(CURVE_MAGIC);
        want.extend_from_slice(&1u32.to_le_bytes()); // one entry
        want.extend_from_slice(&CurveSlot::GroundOut.id().to_le_bytes());
        want.extend_from_slice(&1u32.to_le_bytes()); // one axis
        want.extend_from_slice(&2u32.to_le_bytes()); // two knots
        want.extend_from_slice(&0.0f64.to_le_bytes());
        want.extend_from_slice(&100.0f64.to_le_bytes());
        want.extend_from_slice(&2u32.to_le_bytes()); // two values
        want.extend_from_slice(&0.25f64.to_le_bytes());
        want.extend_from_slice(&0.75f64.to_le_bytes());
        assert_eq!(s.canonical_bytes(), want);
    }

    #[test]
    fn canonical_bytes_order_is_slot_id_order_not_insertion_order() {
        let mut tables = std::collections::BTreeMap::new();
        tables.insert(CurveSlot::HandlingError, line(&[0.0], &[0.5]));
        tables.insert(CurveSlot::Swing, line(&[0.0], &[0.5]));
        let s = CurveSet { tables };
        let b = s.canonical_bytes();
        // Entries must read Swing(1) before HandlingError(8) regardless
        // of insertion order: BTreeMap orders by Ord = discriminant.
        let swing_pos = b
            .windows(4)
            .position(|w| w == CurveSlot::Swing.id().to_le_bytes())
            .unwrap_or(usize::MAX);
        let handling_pos = b
            .windows(4)
            .position(|w| w == CurveSlot::HandlingError.id().to_le_bytes())
            .unwrap_or(usize::MAX);
        // MAX on a miss keeps the assert the single honest verdict.
        assert!(swing_pos < handling_pos);
    }
}
