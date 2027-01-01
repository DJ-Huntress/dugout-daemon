//! Content Library files (T-164, format per ADR-0030): the JSON DTO
//! seam and the import loader. Layout is directory-of-objects —
//! `league.json` (self-contained: profile + teams pinned by value),
//! optional `profile.json` and `team.<slug>.json` library objects.
//!
//! Postures that are load-bearing, not style:
//! * **Unknown fields refuse** (`deny_unknown_fields`) — a format that
//!   silently swallows new keys is a format that lies to old readers.
//!   Evolution is an explicit `format_version` bump, never drift.
//!   (Consequence: no `#[serde(flatten)]` anywhere — serde refuses the
//!   combination, and the nested `profile` object keeps the strictness.)
//! * **A player is one object** (T-012 review ruling 2026-12-30): the
//!   §7 hitting block is schema-mandatory on every player entry, the
//!   pitching block elective. Structure loss (a missing `hitting`) is
//!   a serde refusal naming the file; every law ABOVE structure —
//!   values, tokens, role sanity — stays collect-all.
//! * **Validation is collect-all** with dot-paths (the content model's
//!   doctrine continues through the DTO seam).
//! * **Every author-facing mistake names its field and its fix** — the
//!   loader output is editor copy in embryo.

use content::attr::{ArsenalEntry, HitterAttrs, PitchType, PitchingAttrs, PlayerAttrs};
use content::library::ValidationError;
use content::library::ids::ContentId;
use content::library::league::League;
use content::library::profile::{RulesProfile, UmpireMode};
use content::library::roster::{Bats, Player, Position, Roster, Throws};
use content::library::team::Team;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Format version this loader reads, and the only value any file may
/// carry. Bumping the wire format means a new reader path, not this one
/// relaxing (ADR-0030).
pub const FORMAT_VERSION: u32 = 1;

// ---- DTOs: exact field lists, strict on the seam ----

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProfileDto {
    regulation_innings: u8,
    auto_runner: bool,
    tie_after_innings: Option<u8>,
    pitch_clock_secs: Option<u8>,
    shift_restriction: bool,
    mound_visit_limit: Option<u8>,
    designated_hitter: bool,
    active_roster_size: u16,
    gameday_roster_size: u16,
    umpire_mode: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PlayerDto {
    id: String,
    name: String,
    bats: String,
    throws: String,
    primary: String,
    #[serde(default)]
    secondary: Option<String>,
    /// The §7 hitting block — schema-mandatory (the universality ruling
    /// is a format law: the mound bat must always be drawable). Absent
    /// is a serde refusal naming the file; the collect-all law
    /// continues for value and role findings inside.
    hitting: HittingDto,
    /// The §7 pitching side — elective, like pitching itself.
    #[serde(default)]
    pitching: Option<PitchingDto>,
}

// ---- attrs DTOs (T-012, inline since the 2026-12-30 review ruling):
// field names mirror §7 / content::attr so a content diff reads like
// the spec. ----

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct HittingDto {
    contact: u8,
    power: u8,
    eye: u8,
    discipline: u8,
    speed: u8,
    baserunning: u8,
    fielding: u8,
    arm: u8,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ArsenalEntryDto {
    kind: String,
    velo: u8,
    movement: u8,
    command: u8,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PitchingDto {
    command: u8,
    stamina: u8,
    pickoff: u8,
    arsenal: Vec<ArsenalEntryDto>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TeamDto {
    id: String,
    name: String,
    players: Vec<PlayerDto>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct LeagueDto {
    format_version: u32,
    kind: String,
    id: String,
    name: String,
    profile: ProfileDto,
    teams: Vec<TeamDto>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TeamObjectDto {
    format_version: u32,
    kind: String,
    id: String,
    name: String,
    players: Vec<PlayerDto>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileObjectDto {
    format_version: u32,
    kind: String,
    id: String,
    name: String,
    /// Nested knobs — the same object shape `league.json` pins, so one
    /// authoring mental model serves both files.
    profile: ProfileDto,
}

// ---- A loaded library (the in-memory store downstream layers consume) ----

/// Everything a library directory yielded. Vectors keep authored order:
/// loader output is content, and content is hashed by the byte wall —
/// no hash iteration may ever reach it.
#[derive(Debug, Default)]
pub struct LoadedLibrary {
    /// The league(s) found, file order.
    pub leagues: Vec<League>,
    /// Standalone team objects, file order.
    pub teams: Vec<Team>,
    /// Standalone profile objects (`id`, display name, value), file order.
    pub profiles: Vec<(ContentId, String, RulesProfile)>,
}

/// Import a library directory. `league.json` is required;
/// `profile.json` and `team.*.json` are optional library objects.
///
/// # Errors
///
/// Collect-all [`ValidationError`]s: unreadable/unparsable files, wrong
/// `format_version`/`kind`, unknown tokens, id collisions across object
/// files, and every content-model rule violation with its dot-path.
pub fn load_library(dir: &Path) -> Result<LoadedLibrary, Vec<ValidationError>> {
    let mut errs = Vec::new();
    let mut out = LoadedLibrary::default();

    let mut entries: Vec<_> = match std::fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(Result::ok).map(|e| e.path()).collect(),
        Err(e) => {
            errs.push(ValidationError::new(
                "library",
                format!("directory unreadable: {e}"),
            ));
            return Err(errs);
        }
    };
    // readdir luck must never decide content order.
    entries.sort();

    let mut seen_team_ids: Vec<String> = Vec::new();
    let mut league_seen = false;

    for path in entries {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".json") {
            continue;
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                errs.push(ValidationError::new(name, format!("unreadable: {e}")));
                continue;
            }
        };

        let res: Result<(), Vec<ValidationError>> = if name == "league.json" {
            league_seen = true;
            load_league_text(&text).map(|l| out.leagues.push(l))
        } else if name == "profile.json" {
            load_profile_object(&text).map(|kp| out.profiles.push(kp))
        } else if name.starts_with("team.") {
            match load_team_object(&text) {
                Ok(t) => {
                    // Library uniqueness (006: nothing overwrites
                    // anything): one id in two object files is a
                    // collision to refuse, not arbitrate.
                    if seen_team_ids.iter().any(|s| s == t.id.as_str()) {
                        Err(vec![ValidationError::new(
                            name.to_owned(),
                            format!(
                                "team object id {:?} appears in more than one file",
                                t.id.as_str()
                            ),
                        )])
                    } else {
                        seen_team_ids.push(t.id.as_str().to_owned());
                        out.teams.push(t);
                        Ok(())
                    }
                }
                Err(e) => Err(e),
            }
        } else {
            continue; // not a library file (READMEs, editor scratch, …)
        };

        if let Err(mut e) = res {
            for v in &mut e {
                if v.path == name {
                    continue; // already file-rooted (collision reports)
                }
                v.path = format!("{name}:{}", v.path);
            }
            errs.extend(e);
        }
    }

    if !league_seen {
        errs.push(ValidationError::new("league.json", "required file missing"));
    }
    if errs.is_empty() { Ok(out) } else { Err(errs) }
}

/// Import one league file (the smoke path callers use directly).
///
/// # Errors
///
/// Collect-all [`ValidationError`]s, as [`load_library`].
pub fn load_league_file(path: &Path) -> Result<League, Vec<ValidationError>> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        vec![ValidationError::new(
            "league.json",
            format!("unreadable: {e}"),
        )]
    })?;
    load_league_text(&text)
}

// ---- the write path (T-013): league -> bytes ----

/// Serialize a league to `league.json` library bytes — the write-side
/// mirror of the loader, so generator pools (and later, editor
/// exports) pass the same T-164 gauntlet as authored corpus files
/// (T-013 grill 2026-12-31: generated content is authored content).
///
/// # Errors
///
/// One [`ValidationError`] if serde refuses the DTO shape —
/// effectively unreachable (every field is a plain integer or
/// string), but a failure is REPORTED, never crashed on: game-
/// adjacent code does not crash to desktop (PR #43 review ruling,
/// 2027-01-01).
pub fn league_to_json(league: &League) -> Result<String, Vec<ValidationError>> {
    let dto = LeagueDto {
        format_version: FORMAT_VERSION,
        kind: "league".to_owned(),
        id: league.id.as_str().to_owned(),
        name: league.name.clone(),
        profile: profile_to_dto(&league.profile),
        teams: league.teams.iter().map(team_to_dto).collect(),
    };
    serde_json::to_string_pretty(&dto).map_err(|e| {
        vec![ValidationError::new(
            "league",
            format!("serialization refused: {e}"),
        )]
    })
}

fn profile_to_dto(p: &RulesProfile) -> ProfileDto {
    ProfileDto {
        regulation_innings: p.regulation_innings,
        auto_runner: p.auto_runner,
        tie_after_innings: p.tie_after_innings,
        pitch_clock_secs: p.pitch_clock_secs,
        shift_restriction: p.shift_restriction,
        mound_visit_limit: p.mound_visit_limit,
        designated_hitter: p.designated_hitter,
        active_roster_size: p.active_roster_size,
        gameday_roster_size: p.gameday_roster_size,
        umpire_mode: p.umpire_mode.as_str().to_owned(),
    }
}

fn team_to_dto(t: &Team) -> TeamDto {
    TeamDto {
        id: t.id.as_str().to_owned(),
        name: t.name.clone(),
        players: t.roster.players.iter().map(player_to_dto).collect(),
    }
}

fn player_to_dto(p: &Player) -> PlayerDto {
    let h = &p.attrs.hitting;
    PlayerDto {
        id: p.id.as_str().to_owned(),
        name: p.name.clone(),
        bats: p.bats.as_str().to_owned(),
        throws: p.throws.as_str().to_owned(),
        primary: p.primary.as_str().to_owned(),
        secondary: p.secondary.map(|s| s.as_str().to_owned()),
        hitting: HittingDto {
            contact: h.contact,
            power: h.power,
            eye: h.eye,
            discipline: h.discipline,
            speed: h.speed,
            baserunning: h.baserunning,
            fielding: h.fielding,
            arm: h.arm,
        },
        pitching: p.attrs.pitching.as_ref().map(pitching_to_dto),
    }
}

fn pitching_to_dto(p: &PitchingAttrs) -> PitchingDto {
    PitchingDto {
        command: p.command,
        stamina: p.stamina,
        pickoff: p.pickoff,
        arsenal: p
            .arsenal
            .iter()
            .map(|a| ArsenalEntryDto {
                kind: a.kind.as_str().to_owned(),
                velo: a.velo,
                movement: a.movement,
                command: a.command,
            })
            .collect(),
    }
}

// ---- shared conversion plumbing ----

fn parse<T: for<'de> Deserialize<'de>>(text: &str, who: &str) -> Result<T, Vec<ValidationError>> {
    serde_json::from_str(text)
        .map_err(|e| vec![ValidationError::new(who, format!("invalid JSON: {e}"))])
}

fn check_envelope(version: &u32, kind: &str, want: &str, errs: &mut Vec<ValidationError>) {
    if *version != FORMAT_VERSION {
        errs.push(ValidationError::new(
            "format_version",
            format!(
                "file declares v{version}; this build reads v{FORMAT_VERSION} only (explicit bumps, never drift — ADR-0030)"
            ),
        ));
    }
    if kind != want {
        errs.push(ValidationError::new(
            "kind",
            format!("kind {kind:?} but this file is loaded as a {want}"),
        ));
    }
}

fn cid_field(errs: &mut Vec<ValidationError>, path: &str, raw: &str) -> ContentId {
    match ContentId::new(raw) {
        Ok(v) => v,
        Err(e) => {
            errs.push(ValidationError::new(path.to_owned(), e.message));
            // Placeholder (charset-legal) id so collection continues;
            // the recorded error already refuses the file.
            ContentId::new("err.placeholder").unwrap_or_else(|_| {
                ContentId::new("err0").unwrap_or_else(|e| panic!("loader invariant: {}", e.message))
            })
        }
    }
}

fn profile_from_dto(d: ProfileDto, root: &str, errs: &mut Vec<ValidationError>) -> RulesProfile {
    let path = |k: &str| {
        if root.is_empty() {
            k.to_owned()
        } else {
            format!("{root}.{k}")
        }
    };
    let umpire_mode = match d.umpire_mode.as_str() {
        "canonical" => UmpireMode::Canonical,
        "human" => UmpireMode::Human,
        "abs" => UmpireMode::Abs,
        "hybrid" => UmpireMode::Hybrid,
        other => {
            errs.push(ValidationError::new(
                path("umpire_mode"),
                format!("unknown umpire_mode {other:?} (known: canonical, human, abs, hybrid)"),
            ));
            UmpireMode::Canonical
        }
    };
    let profile = RulesProfile {
        regulation_innings: d.regulation_innings,
        auto_runner: d.auto_runner,
        tie_after_innings: d.tie_after_innings,
        pitch_clock_secs: d.pitch_clock_secs,
        shift_restriction: d.shift_restriction,
        mound_visit_limit: d.mound_visit_limit,
        designated_hitter: d.designated_hitter,
        active_roster_size: d.active_roster_size,
        gameday_roster_size: d.gameday_roster_size,
        umpire_mode,
    };
    // Profile rules report at `profile.<knob>`; remap onto the
    // DTO-rooted path the author sees in their own file.
    for e in profile.validate() {
        let remapped = match e.path.strip_prefix("profile.") {
            Some(rest) => path(rest),
            None => path(&e.path),
        };
        errs.push(ValidationError::new(remapped, e.message));
    }
    profile
}

fn roster_from_dtos(players: &[PlayerDto], root: &str, errs: &mut Vec<ValidationError>) -> Roster {
    let base = if root.is_empty() {
        String::new()
    } else {
        format!("{root}.")
    };
    let mut out = Vec::with_capacity(players.len());
    for (i, d) in players.iter().enumerate() {
        let path = format!("{base}players[{i}]");
        let id = cid_field(errs, &format!("{path}.id"), &d.id);
        let bats = match d.bats.as_str() {
            "right" => Bats::Right,
            "left" => Bats::Left,
            "switch" => Bats::Switch,
            other => {
                errs.push(ValidationError::new(
                    format!("{path}.bats"),
                    format!("unknown bats {other:?} (known: right, left, switch)"),
                ));
                Bats::Right
            }
        };
        let throws = match d.throws.as_str() {
            "right" => Throws::Right,
            "left" => Throws::Left,
            other => {
                errs.push(ValidationError::new(
                    format!("{path}.throws"),
                    format!("unknown throws {other:?} (known: right, left)"),
                ));
                Throws::Right
            }
        };
        let primary = match position_token(&d.primary) {
            Some(pos) => pos,
            None => {
                errs.push(ValidationError::new(
                    format!("{path}.primary"),
                    format!("unknown position {:?} (known: pitcher, catcher, first_base, second_base, third_base, shortstop, left_field, center_field, right_field — defensive positions only; the DH is a lineup slot, not a roster position)", d.primary),
                ));
                Position::Pitcher
            }
        };
        let secondary = match d.secondary.as_deref() {
            None => None,
            Some(tok) => match position_token(tok) {
                Some(pos) => Some(pos),
                None => {
                    errs.push(ValidationError::new(
                        format!("{path}.secondary"),
                        format!("unknown position {tok:?}"),
                    ));
                    None
                }
            },
        };
        let h = &d.hitting;
        let attrs = PlayerAttrs {
            hitting: HitterAttrs {
                contact: h.contact,
                power: h.power,
                eye: h.eye,
                discipline: h.discipline,
                speed: h.speed,
                baserunning: h.baserunning,
                fielding: h.fielding,
                arm: h.arm,
            },
            pitching: d
                .pitching
                .as_ref()
                .map(|p| pitching_from_dto(p, &path, errs)),
        };
        out.push(Player {
            id,
            name: d.name.clone(),
            bats,
            throws,
            primary,
            secondary,
            attrs,
        });
    }
    Roster { players: out }
}

/// Token law for one pitching block lives here (unknown pitch kind
/// names its field and lists the knowns, as bats/throws do); value law
/// (scale, arsenal shape) and role sanity run at the model level, so
/// one wording serves files and memory alike. `path` is the owning
/// player's path.
fn pitching_from_dto(
    d: &PitchingDto,
    path: &str,
    errs: &mut Vec<ValidationError>,
) -> PitchingAttrs {
    let mut arsenal = Vec::with_capacity(d.arsenal.len());
    for (j, a) in d.arsenal.iter().enumerate() {
        let kind = match a.kind.as_str() {
            "four_seam" => PitchType::FourSeam,
            "slider" => PitchType::Slider,
            "changeup" => PitchType::Changeup,
            "two_seam" => PitchType::TwoSeam,
            "curve" => PitchType::Curve,
            other => {
                errs.push(ValidationError::new(
                    format!("{path}.pitching.arsenal[{j}].kind"),
                    format!(
                        "unknown pitch kind {other:?} (known: four_seam, slider, changeup, two_seam, curve)"
                    ),
                ));
                PitchType::FourSeam
            }
        };
        arsenal.push(ArsenalEntry {
            kind,
            velo: a.velo,
            movement: a.movement,
            command: a.command,
        });
    }
    PitchingAttrs {
        command: d.command,
        stamina: d.stamina,
        pickoff: d.pickoff,
        arsenal,
    }
}

fn position_token(tok: &str) -> Option<Position> {
    [
        Position::Pitcher,
        Position::Catcher,
        Position::FirstBase,
        Position::SecondBase,
        Position::ThirdBase,
        Position::Shortstop,
        Position::LeftField,
        Position::CenterField,
        Position::RightField,
    ]
    .into_iter()
    .find(|pos| pos.as_str() == tok)
}

// ---- text-level entry points (file wrappers pass their own name) ----

fn load_league_text(text: &str) -> Result<League, Vec<ValidationError>> {
    let dto: LeagueDto = parse(text, "league.json")?;
    let mut errs = Vec::new();
    check_envelope(&dto.format_version, &dto.kind, "league", &mut errs);
    let id = cid_field(&mut errs, "id", &dto.id);
    let profile = profile_from_dto(dto.profile, "profile", &mut errs);
    let mut teams = Vec::with_capacity(dto.teams.len());
    let mut seen: Vec<String> = Vec::new();
    for (i, t) in dto.teams.iter().enumerate() {
        let path = format!("teams[{i}]");
        let tid = cid_field(&mut errs, &format!("{path}.id"), &t.id);
        if seen.contains(&t.id) {
            errs.push(ValidationError::new(
                format!("{path}.id"),
                format!("team id {:?} repeats in this league", t.id),
            ));
        }
        seen.push(t.id.clone());
        let roster = roster_from_dtos(&t.players, &path, &mut errs);
        teams.push(Team {
            id: tid,
            name: t.name.clone(),
            roster,
        });
    }
    let league = League {
        id,
        name: dto.name,
        profile,
        teams,
    };
    // Full-model pass: sizes vs THIS league's pinned profile, blank
    // names, structure — every content rule, collect-all.
    errs.extend(league.validate());
    if errs.is_empty() {
        Ok(league)
    } else {
        Err(errs)
    }
}

fn load_team_object(text: &str) -> Result<Team, Vec<ValidationError>> {
    let dto: TeamObjectDto = parse(text, "team.json")?;
    let mut errs = Vec::new();
    check_envelope(&dto.format_version, &dto.kind, "team", &mut errs);
    let id = cid_field(&mut errs, "id", &dto.id);
    let roster = roster_from_dtos(&dto.players, "", &mut errs);
    errs.extend(roster.validate());
    let team = Team {
        id,
        name: dto.name,
        roster,
    };
    // Standalone objects carry the same attrs law as pinned copies.
    errs.extend(team.validate_attrs(""));
    if errs.is_empty() { Ok(team) } else { Err(errs) }
}

fn load_profile_object(
    text: &str,
) -> Result<(ContentId, String, RulesProfile), Vec<ValidationError>> {
    let dto: ProfileObjectDto = parse(text, "profile.json")?;
    let mut errs = Vec::new();
    check_envelope(&dto.format_version, &dto.kind, "profile", &mut errs);
    let id = cid_field(&mut errs, "id", &dto.id);
    let profile = profile_from_dto(dto.profile, "profile", &mut errs);
    if errs.is_empty() {
        Ok((id, dto.name, profile))
    } else {
        Err(errs)
    }
}
