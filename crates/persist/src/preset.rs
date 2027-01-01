//! Calibration Presets (T-014 mechanism; spec 001 §9; grill ruling
//! 2027-01-01): the REAL preset schema ships now with clearly-labelled
//! placeholder numbers — T-015 lands the modern-MLB values and CI
//! green touching data only, and no throwaway tolerance table ever
//! exists to migrate. HISTORY "T-014 grill".
//!
//! Scale law (documented, not implied): rate metrics (`avg`, `obp`,
//! `slg`, `hr_fb`) are fractions in `0..=1`; percentage metrics
//! (`k_pct`, `bb_pct`, `sb_attempt_pct`) are on the `0..=100` scale;
//! `runs_per_game` is a non-negative rate. Presets and the batch's
//! aggregates must speak one scale or the bands mean nothing.
//!
//! The schema is strict where JSON is sloppy (the T-164 doctrine,
//! inherited): unknown fields and unknown metrics refuse — a preset
//! that silently ignores a misspelled key is a gate that passes
//! vacuously.

use content::library::ValidationError;
use serde::{Deserialize, Serialize};

/// The only preset schema version in circulation.
pub const PRESET_FORMAT_VERSION: u32 = 1;

/// The eight §9 metrics, fixed reporting order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    /// Runs per game.
    RunsPerGame,
    /// Batting average.
    Avg,
    /// On-base percentage.
    Obp,
    /// Slugging percentage.
    Slg,
    /// Strikeout percentage of plate appearances.
    Kpct,
    /// Walk percentage of plate appearances.
    BbPct,
    /// Home runs per fly ball (HR / (HR + flyouts incl. sac flies)).
    HrFb,
    /// Stolen-base attempt percentage of plate appearances.
    SbAttemptPct,
}

impl Metric {
    /// Every metric, the order reports walk in.
    pub const ALL: [Metric; 8] = [
        Metric::RunsPerGame,
        Metric::Avg,
        Metric::Obp,
        Metric::Slg,
        Metric::Kpct,
        Metric::BbPct,
        Metric::HrFb,
        Metric::SbAttemptPct,
    ];

    /// Index into a preset's band array — total by construction
    /// (the closed enum indexes itself; no lookup that can miss).
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Metric::RunsPerGame => 0,
            Metric::Avg => 1,
            Metric::Obp => 2,
            Metric::Slg => 3,
            Metric::Kpct => 4,
            Metric::BbPct => 5,
            Metric::HrFb => 6,
            Metric::SbAttemptPct => 7,
        }
    }

    /// The JSON key (also the report label).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Metric::RunsPerGame => "runs_per_game",
            Metric::Avg => "avg",
            Metric::Obp => "obp",
            Metric::Slg => "slg",
            Metric::Kpct => "k_pct",
            Metric::BbPct => "bb_pct",
            Metric::HrFb => "hr_fb",
            Metric::SbAttemptPct => "sb_attempt_pct",
        }
    }
}

/// One inclusive target band, per the scale law in the module docs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    /// Inclusive lower bound.
    pub lo: f64,
    /// Inclusive upper bound.
    pub hi: f64,
}

impl Band {
    /// Does the measured value sit inside the band?
    #[must_use]
    pub fn contains(self, v: f64) -> bool {
        v >= self.lo && v <= self.hi
    }
}

/// A named preset: one target band per §9 metric.
#[derive(Debug, Clone, PartialEq)]
pub struct CalibrationPreset {
    /// Preset name (report identity).
    pub name: String,
    /// Band per metric, in [`Metric::ALL`] order.
    pub bands: [Band; 8],
}

impl CalibrationPreset {
    /// The band for one metric.
    #[must_use]
    pub fn band(&self, m: Metric) -> Band {
        self.bands[m.index()]
    }
}

// ---- DTO: exact field list, strict on the seam (T-164 posture) ----

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct BandsDto {
    runs_per_game: [f64; 2],
    avg: [f64; 2],
    obp: [f64; 2],
    slg: [f64; 2],
    k_pct: [f64; 2],
    bb_pct: [f64; 2],
    hr_fb: [f64; 2],
    sb_attempt_pct: [f64; 2],
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PresetDto {
    format_version: u32,
    name: String,
    bands: BandsDto,
}

/// Parse a preset from JSON text. Validation is collect-all: every
/// domain finding names its metric.
///
/// # Errors
///
/// [`ValidationError`]s for malformed JSON, unknown fields, a wrong
/// `format_version`, non-finite or negative bounds, `lo > hi`, and
/// rate/percentage bounds outside their declared scale.
pub fn preset_from_json(text: &str) -> Result<CalibrationPreset, Vec<ValidationError>> {
    let mut errs: Vec<ValidationError> = Vec::new();
    let dto: PresetDto = match serde_json::from_str(text) {
        Ok(dto) => dto,
        Err(e) => {
            errs.push(ValidationError::new(
                "preset",
                format!("preset JSON refused: {e}"),
            ));
            return Err(errs);
        }
    };
    if dto.format_version != PRESET_FORMAT_VERSION {
        errs.push(ValidationError::new(
            "format_version",
            format!(
                "preset format_version {} is not readable (this build speaks {PRESET_FORMAT_VERSION})",
                dto.format_version
            ),
        ));
    }
    if dto.name.is_empty() {
        errs.push(ValidationError::new("name", "preset name is empty"));
    }
    let dto_bands = [
        (Metric::RunsPerGame, dto.bands.runs_per_game),
        (Metric::Avg, dto.bands.avg),
        (Metric::Obp, dto.bands.obp),
        (Metric::Slg, dto.bands.slg),
        (Metric::Kpct, dto.bands.k_pct),
        (Metric::BbPct, dto.bands.bb_pct),
        (Metric::HrFb, dto.bands.hr_fb),
        (Metric::SbAttemptPct, dto.bands.sb_attempt_pct),
    ];
    let mut bands: Vec<Band> = Vec::new();
    for (metric, [lo, hi]) in dto_bands {
        let path = format!("bands.{}", metric.key());
        if !lo.is_finite() || !hi.is_finite() {
            errs.push(ValidationError::new(
                &path,
                "band bounds must be finite numbers",
            ));
            continue;
        }
        if lo < 0.0 {
            errs.push(ValidationError::new(
                &path,
                "band bounds are non-negative (no negative baseball rates)",
            ));
        }
        if lo > hi {
            errs.push(ValidationError::new(
                &path,
                format!("band is inverted: lo {lo} > hi {hi}"),
            ));
        }
        let cap: f64 = match metric {
            Metric::Avg | Metric::Obp | Metric::Slg | Metric::HrFb => 1.0,
            Metric::Kpct | Metric::BbPct | Metric::SbAttemptPct => 100.0,
            // Runs per game is the one §9 metric with no scale ceiling
            // — finiteness and non-negativity still hold.
            Metric::RunsPerGame => f64::INFINITY,
        };
        if hi > cap {
            errs.push(ValidationError::new(
                &path,
                format!("metric is on the 0..={cap} scale; bound {hi} exceeds it"),
            ));
        }
        bands.push(Band { lo, hi });
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let bands: [Band; 8] = bands.try_into().unwrap_or_else(|v: Vec<Band>| {
        // Unreachable while errs is empty (one push per metric unless
        // skipped by a finding — and findings return above). Built
        // infallible by declaration, per the no-panic doctrine:
        // length is structural, not validated-then-panicked.
        let mut fixed = [Band { lo: 0.0, hi: 0.0 }; 8];
        for (slot, value) in fixed.iter_mut().zip(v) {
            *slot = value;
        }
        fixed
    });
    Ok(CalibrationPreset {
        name: dto.name,
        bands,
    })
}

/// Render a preset back to canonical JSON (round-trip witness for
/// T-015-authored data; key order is serde's field order — stable).
///
/// # Errors
///
/// [`ValidationError`] if serialization fails (values are all JSON-
/// legal by the read path's guarantees; fallible by doctrine).
pub fn preset_to_json(preset: &CalibrationPreset) -> Result<String, Vec<ValidationError>> {
    let band = |b: Band| [b.lo, b.hi];
    let dto = PresetDto {
        format_version: PRESET_FORMAT_VERSION,
        name: preset.name.clone(),
        bands: BandsDto {
            runs_per_game: band(preset.band(Metric::RunsPerGame)),
            avg: band(preset.band(Metric::Avg)),
            obp: band(preset.band(Metric::Obp)),
            slg: band(preset.band(Metric::Slg)),
            k_pct: band(preset.band(Metric::Kpct)),
            bb_pct: band(preset.band(Metric::BbPct)),
            hr_fb: band(preset.band(Metric::HrFb)),
            sb_attempt_pct: band(preset.band(Metric::SbAttemptPct)),
        },
    };
    serde_json::to_string_pretty(&dto).map_err(|e| {
        vec![ValidationError::new(
            "preset",
            format!("preset serialization refused: {e}"),
        )]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_json(version: u32, hr_fb: &str) -> String {
        format!(
            r#"{{"format_version":{version},"name":"unit",
            "bands":{{"runs_per_game":[4,5],"avg":[0.24,0.27],
            "obp":[0.31,0.34],"slg":[0.40,0.44],
            "k_pct":[21,25],"bb_pct":[7,10],"hr_fb":{hr_fb},
            "sb_attempt_pct":[8,14]}}}}"#
        )
    }

    #[test]
    fn a_legal_preset_reads_and_round_trips() {
        let p = preset_from_json(&sample_json(1, "[0.10,0.15]"))
            .unwrap_or_else(|e| panic!("legal preset: {e:?}"));
        assert_eq!(p.name, "unit");
        assert!(p.band(Metric::Avg).contains(0.25));
        assert!(!p.band(Metric::Avg).contains(0.30));
        let again = preset_to_json(&p).unwrap_or_else(|e| panic!("render: {e:?}"));
        let p2 = preset_from_json(&again).unwrap_or_else(|e| panic!("re-read: {e:?}"));
        assert_eq!(p2.bands, p.bands);
    }

    #[test]
    fn the_negative_battery_refuses() {
        // Wrong version.
        assert!(preset_from_json(&sample_json(2, "[0.1,0.2]")).is_err());
        // Inverted band.
        assert!(preset_from_json(&sample_json(1, "[0.5,0.1]")).is_err());
        // Scale violation: a rate above 1.
        assert!(preset_from_json(&sample_json(1, "[0.1,1.5]")).is_err());
        // Unknown field.
        let with_extra = sample_json(1, "[0.1,0.2]").replacen(
            "\"name\":\"unit\"",
            "\"name\":\"unit\",\"bogus\":1",
            1,
        );
        assert!(preset_from_json(&with_extra).is_err());
        // Unknown metric.
        let extra_metric =
            sample_json(1, "[0.1,0.2]").replacen("\"avg\"", "\"avg\":[0.2,0.3],\"wrc\":1,", 1);
        assert!(preset_from_json(&extra_metric).is_err());
        // Percent-scale violation (k_pct on the 0..=100 scale).
        let bad_k =
            sample_json(1, "[0.1,0.2]").replacen("\"k_pct\":[21,25]", "\"k_pct\":[21,125]", 1);
        assert!(preset_from_json(&bad_k).is_err());
        // Negative bound.
        let neg =
            sample_json(1, "[0.1,0.2]").replacen("\"slg\":[0.40,0.44]", "\"slg\":[-1.0,0.44]", 1);
        assert!(preset_from_json(&neg).is_err());
        // Garbage text.
        assert!(preset_from_json("not json").is_err());
    }
}
