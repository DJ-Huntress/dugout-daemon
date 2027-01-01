//! Library loader contract (T-164): the example league boots from real
//! fixture bytes, and every documented refusal refuses with its
//! field-path and its fix. Collect-all is asserted, not assumed — a
//! loader that stops at the first error hides half the truth from the
//! author editing the file.

use content::library::ValidationError;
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
fn generated_pool_round_trips_through_the_loader_bytes() {
    // T-013 grill: generated content is authored content. The pool
    // must survive write -> load -> write at the byte level, and the
    // loaded value must equal the generated one exactly — the loss
    // proof for the whole "one gauntlet" posture.
    use content::generator::generate_pool;
    use persist::library::league_to_json;
    let pool = match generate_pool(0xC0FFEE, 4) {
        Ok(p) => p,
        Err(e) => panic!("generator self-refused:\n{}", err_haystack(&e)),
    };
    let json = match league_to_json(&pool) {
        Ok(j) => j,
        Err(e) => panic!("generated pool must serialize:\n{}", err_haystack(&e)),
    };
    let s = Scratch::new("gen-pool");
    let file = s.path.join("league.json");
    fs::write(&file, &json).unwrap_or_else(|e| panic!("write generated pool: {e}"));
    let loaded = match load_league_file(&file) {
        Ok(l) => l,
        Err(e) => panic!("generated pool must load clean:\n{}", err_haystack(&e)),
    };
    assert_eq!(
        loaded, pool,
        "loader must return the generator's exact value"
    );
    let again = match league_to_json(&loaded) {
        Ok(j) => j,
        Err(e) => panic!("loaded pool must re-serialize:\n{}", err_haystack(&e)),
    };
    assert_eq!(
        again, json,
        "write -> load -> write is byte-identical (one schema, no drift)"
    );
}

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

// ---- attrs inline (T-012, review ruling 2026-12-30): a player is one
// object — hitting schema-mandatory, pitching elective — plus the
// tuned corpus and its authoring refusals. ----

/// The join is gone; this is just lookup for assertions.
fn player_attrs<'a>(team: &'a Team, id: &str) -> &'a content::attr::PlayerAttrs {
    let p = team
        .roster
        .players
        .iter()
        .find(|p| p.id.as_str() == id)
        .unwrap_or_else(|| panic!("no player {id:?} on {}", team.id.as_str()));
    &p.attrs
}

fn hsum(team: &Team, pick: fn(&content::attr::HitterAttrs) -> u8) -> u32 {
    team.roster
        .players
        .iter()
        .map(|p| u32::from(pick(&p.attrs.hitting)))
        .sum()
}

#[test]
fn pitching_blocks_follow_the_demo_shape() {
    // Grill ruling 2026-12-30: demo pitching scope is pitchers only;
    // arsenals ship the §7 default order on the variant taxonomy
    // (four_seam, slider, changeup — T-013 grill retoken).
    let lib = match load_library(&fixture_dir()) {
        Ok(l) => l,
        Err(e) => panic!("example league must load clean:\n{}", err_haystack(&e)),
    };
    for team in lib.leagues[0].teams.iter().chain(lib.teams.iter()) {
        for p in &team.roster.players {
            if p.primary == Position::Pitcher {
                let pitching = p.attrs.pitching.as_ref().unwrap_or_else(|| {
                    panic!("{} is listed as a pitcher without a block", p.id.as_str())
                });
                let kinds: Vec<&str> = pitching.arsenal.iter().map(|a| a.kind.as_str()).collect();
                assert_eq!(
                    kinds,
                    ["four_seam", "slider", "changeup"],
                    "{}: the §7 default arsenal",
                    p.id.as_str()
                );
            } else {
                assert!(
                    p.attrs.pitching.is_none(),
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
        for p in &team.roster.players {
            let h = &p.attrs.hitting;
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
                    p.id.as_str()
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
        player_attrs(rb, "p.rb.cf").hitting.speed,
        82,
        "Sil Marlow is the burner"
    );
    let ace = player_attrs(dy, "p.dy.p1")
        .pitching
        .clone()
        .unwrap_or_else(|| panic!("the ace carries a block"));
    assert_eq!(ace.command, 76, "Kestrel Nash commands the zone");
    assert_eq!(ace.arsenal[0].velo, 72, "and her heat plays up");
    assert!(
        player_attrs(rb, "p.rb.c1").pitching.is_none(),
        "Maggie Torr never pitches"
    );
}

#[test]
fn missing_hitting_block_refuses() {
    // The universality ruling is a schema law now: a player without
    // the hitting block is not a parseable player, whoever they are.
    let s = Scratch::new("missing-hitting");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"hitting\": { \"contact\": 68, \"power\": 42, \"eye\": 66, \"discipline\": 70, \"speed\": 44, \"baserunning\": 52, \"fielding\": 72, \"arm\": 64 }",
        "\"hitting\": { \"contact\": 68 }",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("missing field"),
        "schema law refuses the half-block: {h}"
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
    assert!(h.contains("hitting.arm"), "path rooted at the player: {h}");
}

#[test]
fn scale_findings_across_players_still_collect_all() {
    // Inline shape changed WHERE a player lives, not how findings
    // gather: two offenders, two rooted reports.
    let s = Scratch::new("collect-scale");
    s.copy_fixture();
    s.tamper("league.json", "\"arm\": 80", "\"arm\": 101");
    s.tamper("league.json", "\"arm\": 72", "\"arm\": 102");
    let errs = load_expect_errs(&s);
    let h = err_haystack(&errs);
    assert_eq!(
        errs.iter()
            .filter(|e| e.message.contains("exceeds the 0-100 scale"))
            .count(),
        2,
        "both offenders reported:\n{h}"
    );
}

#[test]
fn unknown_pitch_kind_refuses() {
    let s = Scratch::new("pitch-kind");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"kind\": \"slider\"",
        "\"kind\": \"screwballer\"",
    );
    let errs = load_expect_errs(&s);
    let h = err_haystack(&errs);
    assert!(
        h.contains("unknown pitch kind") && h.contains("screwballer"),
        "token + offender named: {h}"
    );
    assert!(
        h.contains("four_seam, slider, changeup, two_seam, curve"),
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
fn unknown_field_in_a_players_hitting_refuses() {
    let s = Scratch::new("hitting-unknown-field");
    s.copy_fixture();
    s.tamper(
        "league.json",
        "\"power\": 76,",
        "\"power\": 76, \"launch_angle\": 12,",
    );
    let h = err_haystack(&load_expect_errs(&s));
    assert!(
        h.contains("unknown field") && h.contains("launch_angle"),
        "strictness extends into the inline blocks: {h}"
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
