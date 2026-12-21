I want to create a 3d baseball simulation. The gameplay would be solely AI vs AI with no player input, except as specified in here, developed in Rust, with the graphical display in Bevy.

It should use the 2024 Rust edition.

It should use Bevy 0.20.

It should be MIT licensed.

It should be cross-platform, working on Windows, Mac, and Linux, being fully deterministic and repeatable across OS and CPU.

It should be as realistic as possible, with the physics being simulated as accurately as feasible.

Features:
- Recording games to video, can be offline, at a customisable resolution and frame rate, with a default of 1080p60.
- Persistence as a SQLite file.
  - Store JSON in the database as SQLite's JSONB format - there's a crate called `serde-sqlite-jsonb` - benchmark that against `serde_json` for performance when we have our schema.
- Customisable weather, temperature, wind, gusts, rain, humidity, etc, that can change during a game.
- Three game display modes:
  - Instant: used for headless rendering/simulation
  - Condensed: skipping downtime between plays
  - Full: The full game, broadcast-style.
- Baseball plays:
  - Balks (all types)
  - Illegal pitch
  - Wild pitch, passed ball
  - Hit by pitch
  - Intentional walk
  - Sacrifice bunt, sacrifice fly
  - double plays, triple plays
  - runner interference, catcher interference, obstruction
  - pickoffs
  - mound visits
  - pitching changes, batting substitutions
- Customisable rulesets, including:
  - DH on/off
  - Pitch clock on/off, with customisable values
  - Shift restrictions (e.g. 2026 MLB), with customisable values and on/off
  - Mound visit limits, count, or disabled
  - Automatic runner, inning it starts from, and customisable base, or off
  - Ties after a specified number of innings
  - Number of innings to be played in a game
  - Automatic/ground rule doubles
- Single game exhibition with selectable ruleset
- League
  - League has conferences, at least one
  - Conference has divisions, at least one
  - Ruleset selectable per conference - must have same number of innings in every conference
  - Drafts
    - Fantasy draft
    - Regular draft
  - Free agents
  - GMs (with their own ratings)
  - Trades
  - Minor leagues
  - Progression (automatic or manually applied, at any point in the season)
  - Customisable season schedules
    - Number of games
    - Number of divisional games
    - Number of interdivisional games and number of interdivisional opponents
    - Number of interconference games and number of interconference opponents
    - a "rival" feature like the real MLB
  - Playoffs
    - A tournament mode after the season concludes?
- Tournaments
  - Customisable formats (round robin, double round robin, single elimination, double elimination, round robin with playoffs, etc)
  - No ties should be allowed in elimination formats, but allowed in round robins
  - Customisable series lengths in elimination series.
- Manager mode - player taking over the AI slot for management decisions
  - Lineups
  - Substitutions
  - Strategy instructions that bias the AI (baserunning aggressiveness, hitting aggressiveness, bullpen rest, shifts, protect lead)
  - Per pitch instructions (bunt, hit and run, intentional walk)
  - Should have a web client for manager mode built in pure HTML/CSS/JS (as TS for type safety), using axum as the server.
  - The user should host it via (in order of preference) Cloudflare tunnels, Tailscale, port forwarding. Make a task to add a small guide to each in the README.md
- Customisable ball parameters (within reason), use MLB ball as default parameters.
- Calibrate values vs real values for physics and stats.
- Umpires
  - Customisable strike zones and accuracy
  - Allow changing strike zone size by count.
- Do not include any default players, leagues, teams, umpires, but include a way to generate them for users.
- Start with a capsule for players, but move to rigged humanoids eventually.
- Broadcast view
  - Different camera angle options
  - Customisable score bug
  - Customisable batter and pitcher card
  - pitch readout (type, spin, speed)
  - batted ball readout (exit velocity, angle, distance)
  - Play ticker (last 2 or 3 plays)
- Ballpark editor
  - Customisable walls including foul ground, position and height
  - Elevation
  - Surface zones (dirt/grass)
  - Roof
  - Ground rules
  - Weather
  - Wind
- Debug UI/god mode
  - Change speed
  - Force pitcher to throw specific pitch
  - Other things?
- Sim speed multipliers (1x, 2x), and slow-mo (0.25x, 0.5x)
- Instant replays, with slow mo options and alternate camera angles
- A "what-if" mode where you can change a decision or stats, and see how it plays out.
- Statcast style analytics
  - Win probability
  - Hit probability
  - heatmaps
  - Spray charts
  - Output stats to HTML
- Awards
  - Game
    - Three stars (top three players)
  - Season/tournament
    - MVP per conference
    - Pitcher of the season per conference
    - Rookie of the season per conference (if applicable)
    - Manager of the season per conference
    - All-league team (like all-MLB team in real life)
    - Gold glove per position (best defender)
    - Silver Slugger per position (best hitter)
    - Hitter of the season (per conference)
    - MVPs per tournament stage
    - Reliever of the season (per conference)
    - DH of the season (per conference that uses it)
    - Player of the week/month (per conference)
    - All awards should be able to be enabled or disabled per league config and the winner able to be selected manually or automatically.
- Day/night games as well as weather selection
- Two way players (like Shohei Ohtani)
- All Star Game (manually/automatically selected)
- Rare event theatre (clips of rare/crazy events)
- Spectator assist - quality of life features like a ball trajectory line
- Radio mode - an audio only mode for listening to games
- Stadium free walk mode
- Player achievements/milestones
  - X home runs, X strikeouts, etc
  - Triple crown, etc
- Stat tracking
  - As many stats as possible, with leaderboards where possible
  - Baseball Reference, Fangraphs, Statcast
- Machine learning for batter/pitcher/manager AI eventually based on stats?
- UI
  - Main menu
  - Exhibition/league/tournament mode setup
  - Ballpark editor (see above)
  - Player editor
  - Umpire editor
  - Team/roster editor
  - App settings

Everything that is editable should be versioned for ease of repeatability.

Review all of the ideas in here, and suggest additional features or extensions to requested features. Ask before committing them to the spec so I can review them.

Turn the design in to a specification. Include enough detail where possible for an agent to start building. Include relevant tests for the features where possible. Do not assume anything, if you're not sure about something, ask all relevant questions, don't worry about asking too many. Include a build order for everything to build from the ground up. This is a large scope project, so feel free to split it in to v1, v2, v3, and so on where it makes sense.

Crates should follow the naming convention `baseball-*`.

This folder is a git repo, write the spec to docs/SPEC.md
