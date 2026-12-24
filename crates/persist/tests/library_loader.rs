//! Library loader contract (T-164): the example league boots from real
//! fixture bytes, and every documented refusal refuses with its
//! field-path and its fix. Collect-all is asserted, not assumed — a
//! loader that stops at the first error hides half the truth from the
//! author editing the file.

use content::library::ValidationError;
use content::library::profile::UmpireMode;
use persist::library::{load_league_file, load_library};
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicUsize, Ordering};

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/example-league")
}

/// Self-cleaning scratch dir (std-only; unique per test process+counter).
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "t164-{}-{tag}-{}",
            process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap_or_else(|e| panic!("scratch {}: {e}", path.display()));
        Self { path }
    }

    fn copy_fixture(&self) {
        for entry in fs::read_dir(fixture_dir()).unwrap_or_else(|e| panic!("fixture dir: {e}")) {
            let entry = entry.unwrap_or_else(|e| panic!("fixture entry: {e}"));
            if entry.path().is_file() {
                let dest = self.path.join(entry.file_name());
                fs::copy(entry.path(), dest).unwrap_or_else(|e| panic!("fixture copy: {e}"));
            }
        }
    }

    fn tamper(&self, file: &str, find: &str, repl: &str) {
        let path = self.path.join(file);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {file}: {e}"));
        let hit = text.matches(find).count();
        assert!(hit >= 1, "tamper target {find:?} not present in {file}");
        fs::write(&path, text.replace(find, repl)).unwrap_or_else(|e| panic!("write {file}: {e}"));
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn err_haystack(errs: &[ValidationError]) -> String {
    errs.iter()
        .map(|e| format!("{}: {}", e.path, e.message))
        .collect::<Vec<_>>()
        .join("\n")
}

fn load_expect_errs(scratch: &Scratch) -> Vec<ValidationError> {
    match load_library(&scratch.path) {
        Ok(lib) => panic!("loader ACCEPTED a bad library: {:?}", lib.leagues.len()),
        Err(e) => e,
    }
}

// ---- positives ----

#[test]
fn example_league_boots() {
    let lib = match load_library(&fixture_dir()) {
        Ok(l) => l,
        Err(e) => panic!("example league must load clean, got:\n{}", err_haystack(&e)),
    };
    assert_eq!(lib.leagues.len(), 1, "README/extra files must be ignored");
    assert_eq!(lib.teams.len(), 2, "two standalone team objects");
    assert_eq!(lib.profiles.len(), 1, "one profile object");

    let lg = match lib.leagues.first() {
        Some(l) => l,
        None => panic!("guaranteed above"),
    };
    assert_eq!(lg.id.as_str(), "lg.tidewater");
    assert_eq!(lg.teams.len(), 2);
    assert!(lg.teams.iter().all(|t| t.roster.players.len() == 13));
    assert_eq!(lg.profile.regulation_innings, 9);
    assert_eq!(lg.profile.umpire_mode, UmpireMode::Canonical);
    assert_eq!(
        lg.profile.gameday_roster_size,
        lg.profile.active_roster_size
    );
    // Pin-by-value visible at the model level: team ids live inside the
    // league's own data, not as dangling references.
    assert_eq!(lg.teams[0].id.as_str(), "t.rustbirds");
}

#[test]
fn load_league_file_smoke() {
    let path = fixture_dir().join("league.json");
    let lg = load_league_file(&path)
        .unwrap_or_else(|e| panic!("league.json must load clean:\n{}", err_haystack(&e)));
    assert_eq!(lg.teams.len(), 2);
}

#[test]
fn rosters_below_cap_are_legal() {
    // 13-man under a 26 cap is content, not a warning: the degenerate
    // MVP stance is caps, not quotas (ADR-0024).
    let lib = load_library(&fixture_dir()).unwrap_or_else(|e| panic!("{}", err_haystack(&e)));
    assert!(lib.leagues[0].validate().is_empty());
}

// ---- negatives: envelope ----

#[test]
fn unknown_field_refuses() {
    let s = Scratch::new("unknown-field");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"name\": \"Tidewater League\",",
        "\"name\": \"Tidewater League\", \"designated_forger\": 7,",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("unknown field"),
        "serde must name the intruder: {h}"
    );
}

#[test]
fn format_version_bump_refuses() {
    let s = Scratch::new("version");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"format_version\": 1",
        "\"format_version\": 2",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("declares v2") && h.contains("v1 only"),
        "explicit-bump doctrine message: {h}"
    );
}

#[test]
fn kind_mismatch_refuses() {
    let s = Scratch::new("kind");
    s.copy_fixture();
    s.tamper("league.json", "\"kind\": \"league\"", "\"kind\": \"team\"");
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("loaded as a league"),
        "kind report says what it wanted: {h}"
    );
}

#[test]
fn missing_league_refuses() {
    let s = Scratch::new("missing");
    s.copy_fixture();
    fs::remove_file(s.path.join("league.json")).unwrap_or_else(|e| panic!("rm: {e}"));
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("required file missing"),
        "required-means-required: {h}"
    );
}

// ---- negatives: tokens & ids ----

#[test]
fn unknown_bats_token_refuses() {
    let s = Scratch::new("bats");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"bats\": \"switch\"",
        "\"bats\": \"platoons\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("unknown bats") && h.contains("platoons"),
        "token + knowns listed: {h}"
    );
    assert!(
        h.contains("players[2]"),
        "dot-path points at the switch-hitter slot: {h}"
    );
}

#[test]
fn unknown_position_token_refuses() {
    let s = Scratch::new("position");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"primary\": \"shortstop\", \"secondary\"",
        "\"primary\": \"goalkeeper\", \"secondary\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("unknown position") && h.contains("goalkeeper"),
        "{h}"
    );
}

#[test]
fn bad_id_charset_refuses() {
    let s = Scratch::new("charset");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"id\": \"t.rustbirds\"",
        "\"id\": \"t/rustbirds\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("outside [A-Za-z0-9._-]"),
        "charset rule quoted: {h}"
    );
}

// ---- negatives: rules with paths ----

#[test]
fn gameday_above_active_refuses_with_path() {
    let s = Scratch::new("gameday");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"gameday_roster_size\": 26",
        "\"gameday_roster_size\": 28",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(h.contains("gameday <= active"), "rule named: {h}");
    assert!(
        h.contains("profile.gameday_roster_size"),
        "path rooted at the author's file: {h}"
    );
    // Roster sizes became implemented knobs with T-007 (M2-2), so 28
    // trips only the gameday <= active rule now — the declared-knob
    // axis is exercised honestly by the umpire_mode test below.
    assert!(
        !h.contains("not in this build"),
        "implemented knobs must not refuse off-default values: {h}"
    );
}

#[test]
fn declared_knob_off_default_refuses() {
    let s = Scratch::new("declared");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"umpire_mode\": \"canonical\"",
        "\"umpire_mode\": \"human\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("not in this build"),
        "honest superset refuses silently-unimplemented knobs: {h}"
    );
    assert!(h.contains("profile.umpire_mode"), "{h}");
}

#[test]
fn roster_above_cap_refuses() {
    let s = Scratch::new("oversize");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"active_roster_size\": 26",
        "\"active_roster_size\": 5",
    );
    s.tamper(
        "league.json",
        "\"gameday_roster_size\": 26",
        "\"gameday_roster_size\": 5",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert_eq!(
        h.matches("caps active rosters at 5").count(),
        2,
        "both teams reported:\n{h}"
    );
}

// ---- negatives: collisions & collect-all ----

#[test]
fn duplicate_team_within_league_refuses() {
    let s = Scratch::new("dup-league");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"id\": \"t.dockyard\"",
        "\"id\": \"t.rustbirds\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(h.contains("repeats in this league"), "{h}");
}

#[test]
fn duplicate_object_ids_across_files_refuse() {
    let s = Scratch::new("dup-objects");
    s.copy_fixture();
    fs::copy(
        s.path.join("team.rustbirds.json"),
        s.path.join("team.rustbirds-clone.json"),
    )
    .unwrap_or_else(|e| panic!("clone: {e}"));
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("more than one file"),
        "006: nothing overwrites anything: {h}"
    );
}

#[test]
fn two_defects_report_together() {
    let s = Scratch::new("collect-all");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"gameday_roster_size\": 26",
        "\"gameday_roster_size\": 28",
    );
    s.tamper(
        "league.json",
        "\"bats\": \"switch\"",
        "\"bats\": \"platoons\"",
    );
    let errs = load_expect_errs(&s);
    let h = err_haystack(&errs);
    assert!(
        h.contains("gameday <= active") && h.contains("unknown bats"),
        "collect-all both findings:\n{h}"
    );
    assert!(
        errs.len() >= 3,
        "ordering + declared + bats at minimum:\n{h}"
    );
}
