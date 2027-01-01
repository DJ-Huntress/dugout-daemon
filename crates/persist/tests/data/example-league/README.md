# Example league (T-164 seed + T-012 tuned demo teams)

CI-boot smoke fixture: two fictional teams (ADR-0007 — no real names),
baseline-default profile with the degenerate 26/26 roster pair, 13-man
rosters under the cap. The extra README.md on purpose: the loader must
ignore non-library files in the directory.

## Attrs (T-012): one object per player

Each player entry is inline-complete (review ruling 2026-12-30):
identity, hands, positions — plus the §7 `hitting` block (every
player: the universality ruling is schema law) and, for pitchers, the
elective `pitching` block. There is no separate attrs list; a player
copies, moves, and extracts as one object.

**Team identity (hand-tuned, readable at a glance):**

- **Rustbirds — the speed/contact club.** Burner switch-hitting CF
  (Sil Marlow, speed 82), a glove-first SS slap-hitter (Jo Vantine,
  fielding 80 / power 30), the league's best eyes top of the card; one
  power exception at RF (Duke Ferren, power 76) to prove the shape.
- **Dockyard Workers — the power/arms club.** Shipyard bats: power
  72–80 up the corner spots, the league's best arms (Gil Renfrew,
  arm 80), slower legs across the card.

**Bands:** every value 25–85 — no 99s, no single digits. Pitchers'
hitting numbers sit lowest because they are pitchers, not as filler:
the hitting block is universal, and the no-DH game nobody anticipated
must find drawable numbers.

**Pitching shape (grill ruling 2026-12-30; variant tokens per the T-013
grill 2026-12-31):** only the four listed pitchers carry pitching
blocks. Each staff pairs a finesse lefty
(Iris Vale: command 72 over velo 48) with a power righty (Hank Soper:
velo 78 over command 52; Ole Sandvik the workhorse; Kestrel Nash the
complete ace, command 76). Arsenals ship the §7 default order on the
variant taxonomy: four_seam, slider, changeup.

**Pinned spot values** (loader tests hold these bytes to their
documented meaning): `p.rb.cf` speed 82; `p.dy.p1` pitching
command 76, four_seam velo 72.

Calibration is NOT done here: T-016 tunes curves, not players. These
values are demo-quality tuning, unwitnessed until the sim reads them
(ADR-0033).
