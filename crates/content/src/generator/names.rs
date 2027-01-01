//! Fictional name pools (ADR-0007: fictional names only, clearly
//! non-MLB). Composed here, auditable by eyeball, deterministic in
//! selection: `first × last` and `place × mascot` combinatorics with
//! a linear probe for pool-wide uniqueness.
//!
//! Editing these lists is content tuning, never law: growth is
//! append-friendly, and the uniqueness probe absorbs any order change
//! by moving on to the next free combination. The capacity invariant
//! (combinations ≫ max pool size) is asserted in tests, so shrinking
//! a list into unsafety dies here rather than looping forever in a
//! generated-pool run.

use sim::rng::Rng;

/// Fictional given names. No real ballplayer is a plausible read;
/// the demo corpus avoided these surnames too, so pools stay
/// distinguishable at a glance.
const FIRST_NAMES: &[&str] = &[
    "Ada", "Alba", "Alder", "Ambrose", "Ansel", "Arlo", "Auda", "Bex", "Bo", "Bram", "Callum",
    "Cass", "Cleo", "Cora", "Cyrus", "Dex", "Dora", "Echo", "Edie", "Ellis", "Elmer", "Fern",
    "Felix", "Flint", "Gale", "Gil", "Gus", "Hallie", "Hattie", "Hollis", "Ida", "Izzy", "Joel",
    "Junie", "Kit", "Lark", "Lucy", "Maben", "Marrow", "Merle", "Mo", "Nessa", "Nixie", "Nova",
    "Oda", "Ole", "Ona", "Orin", "Pearl", "Penny", "Quill", "Ramsy", "Remy", "Rex", "Riven", "Rue",
    "Russ", "Sadie", "Sable", "Sid", "Sloane", "Spence", "Tally", "Tess", "Theo", "Vada", "Vance",
    "Viv", "Wende", "Wren", "Xan", "Yules", "Zeb", "Zora",
];

/// Fictional surnames.
const LAST_NAMES: &[&str] = &[
    "Amberg",
    "Ashcombe",
    "Baxley",
    "Beckett",
    "Belfry",
    "Berwick",
    "Braddock",
    "Brightwater",
    "Brindle",
    "Brix",
    "Bullard",
    "Calloway",
    "Carrow",
    "Chase",
    "Clapper",
    "Corliss",
    "Cortland",
    "Craddock",
    "Crosby",
    "Darrow",
    "Delacroix",
    "Doran",
    "Dusk",
    "Eastwick",
    "Ellery",
    "Fairweather",
    "Fallow",
    "Fanning",
    "Fell",
    "Finch",
    "Frayne",
    "Gallows",
    "Garland",
    "Grieve",
    "Halloway",
    "Harkness",
    "Haskill",
    "Haven",
    "Hollowell",
    "Ives",
    "Jarrow",
    "Joad",
    "Kellaway",
    "Kiefer",
    "Kirkbride",
    "Lacy",
    "Langtry",
    "Larkin",
    "Latch",
    "Lowder",
    "Merrick",
    "Meridian",
    "Munday",
    "Neale",
    "Norwood",
    "Oakes",
    "Oddy",
    "Ormond",
    "Paxton",
    "Pell",
    "Pennywhistle",
    "Quaid",
    "Ransley",
    "Rider",
    "Rook",
    "Rowan",
    "Rune",
    "Sadler",
    "Salt",
    "Sayer",
    "Selby",
    "Sharpe",
    "Spindle",
    "Stirling",
    "Stone",
    "Swann",
    "Tantle",
    "Thistle",
    "Thorne",
    "Tolliver",
    "Umber",
    "Vick",
    "Wexler",
    "Winslow",
    "Wold",
    "Wraith",
    "Yeardley",
    "Zeller",
];

/// Club place names.
const CLUB_PLACES: &[&str] = &[
    "Ashport",
    "Bellow Bay",
    "Brackwater",
    "Candle Quay",
    "Cinder Fork",
    "Copper Hollow",
    "Dagger Point",
    "Draymoor",
    "Ember Flats",
    "Fallowfield",
    "Glassport",
    "Grimsby Docks",
    "Hollowmere",
    "Ironvale",
    "Juniper Flats",
    "Kettle Harbor",
    "Larkspur",
    "Millhaven",
    "Nettleford",
    "Northgate",
    "Old Foundry",
    "Oxbox",
    "Piermont",
    "Pinehole",
    "Quill City",
    "Redhollow",
    "Rookery Bay",
    "Sable Ridge",
    "Saltworks",
    "Siltbury",
    "Tarrow Heights",
    "Undertow",
    "Vesper Bay",
    "Warren Mills",
    "Yarrow City",
];

/// Club mascots — fictional-industrial flavor, none of them an MLB
/// team name.
const CLUB_MASCOTS: &[&str] = &[
    "Albacores",
    "Anchors",
    "Bellows",
    "Boltworks",
    "Brickyards",
    "Cannery",
    "Comets",
    "Coppersmiths",
    "Corksaws",
    "Cutlasses",
    "Derricks",
    "Dockhands",
    "Dynamo",
    "Eels",
    "Foundrymen",
    "Gannets",
    "Herons",
    "Ironsides",
    "Kettlemen",
    "Locomotives",
    "Mallards",
    "Mangles",
    "Millwrights",
    "Nailbirds",
    "Ospreys",
    "Otters",
    "Pilchards",
    "Pistons",
    "Quahogs",
    "Rigsaws",
    "Riveters",
    "Sawhorses",
    "Sirens",
    "Tacklers",
    "Turnstiles",
    "Wheelwrights",
];

/// Pick a unique `First Last` from the pools. Uniqueness is pool-wide
/// (tracked by the caller's `used` list): two clubs sharing a player
/// display name is a bug a human would see, so the probe is a content
/// law, not a rarity hedge — with the combination space dwarfling
/// demand it usually advances zero steps, but the expected ~11
/// birthday collisions per full charter pool are exactly what it
/// absorbs.
pub(super) fn pick_player_name(rng: &mut Rng, used: &mut Vec<String>) -> String {
    pick_unique(rng, used, FIRST_NAMES, LAST_NAMES)
}

/// Pick a unique `Place Mascots` club name the same way.
pub(super) fn pick_club_name(rng: &mut Rng, used: &mut Vec<String>) -> String {
    pick_unique(rng, used, CLUB_PLACES, CLUB_MASCOTS)
}

fn pick_unique(rng: &mut Rng, used: &mut Vec<String>, firsts: &[&str], lasts: &[&str]) -> String {
    // max(1): an emptied pool would divide by zero — the capacity
    // test catches that at test time, and compose's documented
    // fallbacks make it merely-degenerate at runtime (panic-pass
    // micro-guard, 2027-01-01).
    let combos =
        (u64::try_from(firsts.len()).unwrap_or(1) * u64::try_from(lasts.len()).unwrap_or(1)).max(1);
    let base = rng.next_u64() % combos;
    // One linear lap from a seeded start: under the tested capacity
    // invariant (combinations >> demand) a free combination always
    // exists, so the first lap always returns.
    for step in 0..combos {
        let name = compose(firsts, lasts, (base + step) % combos);
        if !used.contains(&name) {
            used.push(name.clone());
            return name;
        }
    }
    // Unreachable under that invariant — kept total anyway with a
    // deterministic numeric suffix (terminates; no re-roll loop;
    // PR #43 review simplification, 2027-01-01).
    let root = compose(firsts, lasts, base);
    let mut n = 2u32;
    loop {
        let candidate = format!("{root} {n}");
        if !used.contains(&candidate) {
            used.push(candidate.clone());
            return candidate;
        }
        n += 1;
    }
}

/// Deterministic combination for an index; the fallbacks are
/// unreachable under the capacity test and exist so indexing cannot
/// panic on the library surface (2027-01-01 review ruling).
fn compose(firsts: &[&str], lasts: &[&str], idx: u64) -> String {
    let l = u64::try_from(lasts.len()).unwrap_or(1);
    let f = firsts
        .get(usize::try_from(idx / l).unwrap_or(0))
        .copied()
        .unwrap_or("Nameless");
    let last = lasts
        .get(usize::try_from(idx % l).unwrap_or(0))
        .copied()
        .unwrap_or("Absent");
    format!("{f} {last}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity_clears_the_charter_max_with_room() {
        // 30 clubs × 13 players = 390 (charter max). The probe
        // assumes the combination space dwarfs demand — ten-fold
        // headroom is the floor this test defends against shrinkage.
        let players = FIRST_NAMES.len() * LAST_NAMES.len();
        let clubs = CLUB_PLACES.len() * CLUB_MASCOTS.len();
        assert!(players >= 10 * 390, "player space too tight: {players}");
        assert!(clubs >= 10 * 30, "club space too tight: {clubs}");
    }

    #[test]
    fn picks_are_unique_and_replayable() {
        let mut rng = Rng::new(3);
        let mut used: Vec<String> = Vec::new();
        let a: Vec<String> = (0..200)
            .map(|_| pick_player_name(&mut rng, &mut used))
            .collect();
        let mut sorted = a.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 200, "200 draws, 200 unique names");
        let mut rng2 = Rng::new(3);
        let mut used2: Vec<String> = Vec::new();
        let b: Vec<String> = (0..200)
            .map(|_| pick_player_name(&mut rng2, &mut used2))
            .collect();
        assert_eq!(a, b, "same seed, same names");
        for n in &a {
            assert!(n.contains(' '), "composed name expected: {n}");
        }
    }
}
