//! Library loader contract (T-164): the example league boots from real
//! fixture bytes, and every documented refusal refuses with its
//! field-path and its fix. Collect-all is asserted, not assumed — a
//! loader that stops at the first error hides half the truth from the
//! author editing the file.

use content::attr::HitterAttrs;
use content::library::ValidationError;
use content::library::attrs::AttrsEntry;
use content::library::profile::UmpireMode;
use content::library::roster::Position;
use content::library::team::Team;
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

// ---- attrs (T-012): join law, tuned corpus, authoring refusals ----

/// The join the loader law guarantees: one entry addressed by id.
fn attrs_for<'a>(team: &'a Team, id: &str) -> &'a AttrsEntry {
    team.attrs
        .iter()
        .find(|e| e.player.as_str() == id)
        .unwrap_or_else(|| panic!("no attrs entry for {id:?}"))
}

fn hsum(team: &Team, pick: fn(&HitterAttrs) -> u8) -> u32 {
    team.attrs
        .iter()
        .map(|e| u32::from(pick(&e.attrs.hitting)))
        .sum()
}

#[test]
fn attrs_cover_every_player_on_every_team() {
    let lib = match load_library(&fixture_dir()) {
        Ok(l) => l,
        Err(e) => panic!("example league must load clean:\n{}", err_haystack(&e)),
    };
    let all = lib.leagues[0].teams.iter().chain(lib.teams.iter());
    for team in all {
        assert_eq!(
            team.attrs.len(),
            team.roster.players.len(),
            "{}: one attrs entry per roster player",
            team.id.as_str()
        );
        for p in &team.roster.players {
            let n = team.attrs.iter().filter(|e| e.player == p.id).count();
            assert_eq!(n, 1, "{} covered exactly once", p.id.as_str());
        }
    }
}

#[test]
fn pitching_blocks_follow_the_demo_shape() {
    // Grill ruling 2026-12-30: demo pitching scope is pitchers only;
    // arsenals ship the §7 default order (fastball, breaking, offspeed).
    let lib = match load_library(&fixture_dir()) {
        Ok(l) => l,
        Err(e) => panic!("example league must load clean:\n{}", err_haystack(&e)),
    };
    for team in &lib.leagues[0].teams {
        for p in &team.roster.players {
            let e = attrs_for(team, p.id.as_str());
            if p.primary == Position::Pitcher {
                let pitching = e.attrs.pitching.as_ref().unwrap_or_else(|| {
                    panic!("{} is listed as a pitcher without a block", p.id.as_str())
                });
                let kinds: Vec<&str> = pitching.arsenal.iter().map(|a| a.kind.as_str()).collect();
                assert_eq!(
                    kinds,
                    ["fastball", "breaking", "offspeed"],
                    "{}: the §7 default arsenal",
                    p.id.as_str()
                );
            } else {
                assert!(
                    e.attrs.pitching.is_none(),
                    "{}: position players carry honest absence",
                    p.id.as_str()
                );
            }
        }
    }
}

#[test]
fn tuned_identity_reads_across_the_rosters() {
    // The corpus README's story, asserted: Rustbirds are the speed
    // club, Dockyard the power club. Integer sums — no float reaches
    // content tests (T-005 discipline).
    let lib = match load_library(&fixture_dir()) {
        Ok(l) => l,
        Err(e) => panic!("example league must load clean:\n{}", err_haystack(&e)),
    };
    let rb = &lib.leagues[0].teams[0];
    let dy = &lib.leagues[0].teams[1];
    assert!(
        hsum(rb, |h| h.speed) > hsum(dy, |h| h.speed),
        "Rustbirds: speed club"
    );
    assert!(
        hsum(dy, |h| h.power) > hsum(rb, |h| h.power),
        "Dockyard: power club"
    );
    // Plausible bands: no 99s, no single digits on a major-league card.
    for team in &lib.leagues[0].teams {
        for e in &team.attrs {
            let h = &e.attrs.hitting;
            for v in [
                h.contact,
                h.power,
                h.eye,
                h.discipline,
                h.speed,
                h.baserunning,
                h.fielding,
                h.arm,
            ] {
                assert!(
                    (25..=85).contains(&v),
                    "{}: hitting value {v} outside the demo band",
                    e.player.as_str()
                );
            }
        }
    }
}

#[test]
fn corpus_spot_values_are_pinned() {
    // Law corpus means drift trips something: a few exact values hold
    // the bytes to their documented meaning (the README names these).
    let lib = match load_library(&fixture_dir()) {
        Ok(l) => l,
        Err(e) => panic!("example league must load clean:\n{}", err_haystack(&e)),
    };
    let rb = &lib.leagues[0].teams[0];
    let dy = &lib.leagues[0].teams[1];
    assert_eq!(
        attrs_for(rb, "p.rb.cf").attrs.hitting.speed,
        82,
        "Sil Marlow is the burner"
    );
    let ace = attrs_for(dy, "p.dy.p1")
        .attrs
        .pitching
        .clone()
        .unwrap_or_else(|| panic!("the ace carries a block"));
    assert_eq!(ace.command, 76, "Kestrel Nash commands the zone");
    assert_eq!(ace.arsenal[0].velo, 72, "and her heat plays up");
    assert!(
        attrs_for(rb, "p.rb.c1").attrs.pitching.is_none(),
        "Maggie Torr never pitches"
    );
}

#[test]
fn attr_above_scale_refuses() {
    let s = Scratch::new("attr-scale");
    s.copy_fixture();
    s.tamper("league.json", "\"arm\": 80", "\"arm\": 101");
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("exceeds the 0-100 scale"),
        "scale law quoted: {h}"
    );
    assert!(h.contains("hitting.arm"), "path rooted at the field: {h}");
}

#[test]
fn unknown_pitch_kind_refuses() {
    let s = Scratch::new("pitch-kind");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"kind\": \"breaking\"",
        "\"kind\": \"screwballer\"",
    );
    let errs = load_expect_errs(&s);
    let h = err_haystack(&errs);
    assert!(
        h.contains("unknown pitch kind") && h.contains("screwballer"),
        "token + offender named: {h}"
    );
    assert!(
        h.contains("fastball, breaking, offspeed"),
        "known tokens listed: {h}"
    );
    assert!(h.contains("arsenal[1].kind"), "path reaches the entry: {h}");
    assert_eq!(
        errs.iter()
            .filter(|e| e.message.contains("unknown pitch kind"))
            .count(),
        4,
        "every arsenal reports its own slot (collect-all):\n{h}"
    );
}

#[test]
fn orphan_attrs_refuses_and_the_dropped_player_reports_too() {
    let s = Scratch::new("attrs-orphan");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"player\": \"p.rb.cf\"",
        "\"player\": \"p.rb.nobody\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("not on this roster") && h.contains("p.rb.nobody"),
        "orphan named at its entry: {h}"
    );
    assert!(
        h.contains("has no attrs entry") && h.contains("Sil Marlow"),
        "the uncovered player speaks in the same report: {h}"
    );
}

#[test]
fn duplicate_attrs_refuses_at_the_second_claim() {
    let s = Scratch::new("attrs-dup");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"player\": \"p.dy.c2\"",
        "\"player\": \"p.dy.i1\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("already has an attrs entry"),
        "first claim stays, second refuses: {h}"
    );
    assert!(
        h.contains("has no attrs entry") && h.contains("Vera Lindqvist"),
        "the newly uncovered player is reported too: {h}"
    );
}

#[test]
fn unknown_field_inside_attrs_refuses() {
    let s = Scratch::new("attrs-unknown-field");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"power\": 76,",
        "\"power\": 76, \"launch_angle\": 12,",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("unknown field") && h.contains("launch_angle"),
        "strictness extends into attrs: {h}"
    );
}

#[test]
fn primary_pitcher_without_pitching_block_refuses() {
    let s = Scratch::new("pitcher-role");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"name\": \"Maggie Torr\", \"bats\": \"right\", \"throws\": \"right\", \"primary\": \"catcher\"",
        "\"name\": \"Maggie Torr\", \"bats\": \"right\", \"throws\": \"right\", \"primary\": \"pitcher\"",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("no pitching block") && h.contains("Maggie Torr"),
        "role sanity names the arm that cannot throw: {h}"
    );
}

#[test]
fn team_object_without_attrs_refuses_per_player() {
    // A freshly authored team object with no attrs block at all: the
    // coverage law speaks for every player, not one serde abort.
    let s = Scratch::new("bare-team");
    s.copy_fixture();
    fs::write(
        s.path.join("team.bare.json"),
        r#"{
  "format_version": 1,
  "kind": "team",
  "id": "t.bare",
  "name": "Bare Club",
  "players": [
    { "id": "p.bare.1", "name": "Una Swift", "bats": "right", "throws": "right", "primary": "left_field" },
    { "id": "p.bare.2", "name": "Orin Pike", "bats": "left", "throws": "left", "primary": "pitcher" }
  ]
}"#,
    )
    .unwrap_or_else(|e| panic!("write bare: {e}"));
    let h = err_haystack(&load_expect_errs(&s));
    assert_eq!(
        h.matches("has no attrs entry").count(),
        2,
        "both bare-club players reported:\n{h}"
    );
    assert!(
        h.contains("Una Swift") && h.contains("Orin Pike"),
        "findings name the players: {h}"
    );
}
