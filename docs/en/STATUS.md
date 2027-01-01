# GeoNexus status — 2026-12-30

[Italiano](../STATUS.md) · **English**

Summary of the native Rust engine, based on `main` at `0935ae8`. The Italian page also
keeps the session-by-session log, with test counts and evidence for each change.

**Political Capital (CP) removal — local changes (`#266`–`#276`, Option A, 2027-01-01):**
implemented locally in the Rust engine with no new dependencies and no commit/push (see [ADR-rimozione-capitale-politico.md](../adr/ADR-rimozione-capitale-politico.md)):
- `#266`–`#269`, `#272` Removed `political_capital` and `cab_political_capital` from `NationEconomy` and `SeedNation` (JSON backward compatibility verified in `save.rs`: older saves load cleanly and drop obsolete fields on re-save); replaced CP costs with cash/relations where meaningful, per-action cooldowns, and credibility/approval as consequences.
- `#270` One active sanction package per nation pair (additional packages are rejected until the active one is lifted).
- `#271`, `#273` Every crisis choice remains selectable without CP gates (`required_cp = 0.0`); event pacing slowed to `EVENT_MIN_INTERVAL_DAYS = 75` and `CRISIS_REPEAT_COOLDOWN_DAYS = 180`.
- `#274` Explicit clock-blocking policy table documented in `native/src/ui/clock.rs` (`DecisionWindow`).
- `#275` Replaced `HudKpi::PoliticalCapital` with `HudKpi::Credibility` (`Credibilità`, `campaign.credibility` / 100) in the HUD; removed all visible `CP`/`Capitale Politico` strings from `native/src/ui/`.
Before/after HUD screenshots (`#275`) and the 2027–2036 manual playtest (`#277`) remain manual.

**Milestone v1.14.0 — local changes (11 standalone issues: `#190`, `#191`, `#194`, `#196`, `#197`, `#204`, `#205`, `#215`, `#216`, `#224`, `#225`, 2027-01-01):**
implemented locally in the Rust engine with no new dependencies and no commit/push:
- `#215` In opposition, kept/broken promises shift the player party's polls instead of the rival government's approval, with explicit news text.
- `#191` Non-EU spread emergency choice (`FMI`), non-Italian business association phrasing outside Italy, supercomputer news gated on operational AI data centers, and fixed `crisis_briefing_ministry` keyword matching (rent crisis → Economy).
- `#216` Active scandals no longer shield the cabinet from new ones (cap 3); ignored scandals escalate at 3 months and force resignation at 6 months; "Scandali nel Governo" separated from "Consenso squadra di Governo".
- `#190` Chokepoint flare-ups moved off fixed 135-day dates onto a saved `chokepoint_seed`, domestic ownership handling, subsea phrasing for `BalticSpine`, and "riaprire" restricted to `Blockaded` straits.
- `#205` Shared 90-day cooldown (plus closing matching `CrisisAlert`s) between Red Phone and urgent energy/spread crises, referencing the prior choice.
- `#197` Council aligned with crisis debt-financing (`events::funding_for`), only interrupts when at least one proposal is actionable, and warns when bill concessions push cash below zero.
- `#196` "Mandato compiuto" modal lists reached objectives and clarifies the run continues until elections; added a `consolidation` follow-up objective.
- `#204` Polls track approval throughout the legislature (no free drift for passive opposition), diminishing returns on clustered campaign actions, `PiazzaRally` capped at 4.8, and rival pushback.
- `#194` Negative cash, high spread, war and strikes weigh on player government elections; closing balance flags relapsed objectives and reports party votes/seats.
- `#224` / `#225` Year-3+ structural pressures softened for fragile states, caretaker government monthly deficit trimming with news, and political defeat after 3 government falls.
Visual and audio verification on screen has not been performed (remains manual).

**Milestone v1.13.0 — local changes (`#184`, `#186`, `#187`, `#203`, `#221`, `#247`, 2027-01-01):**
implemented locally in the Rust engine with no new dependencies and no commit/push:
- `#187` Consistent Italian terminology: `pb` instead of `bps` in player-facing text, `Abilità`/`Furtività` on recruitment messages, `Scala risoluzione` instead of `DPR`, `Kiev`/`Charkiv` place names, and duplicate city/province label suppression (`tier <= 2`).
- `#184` Saves moved to the persistent per-user data directory outside `native/target/` with non-destructive legacy migration, timestamps formatted in local system time, and exact GDP formatting shared between HUD and save cards.
- `#203` "Why it changed", quarterly reports and closing balances now surface crisis choices, Red Phone decisions, war, annexation and default; annexed power plants are excluded from newly built counts; player wars lead quarterly highlights; unexplained residuals appear as "Altro".
- `#221` Tutorial expanded to 5 steps (goal/loss overview, 3 core actions, monthly reading), reset on new games controlled by Settings, and an `Obiettivo {pct}%` chip pinned in the top bar.
- `#186` Same-day headline deduplication across `Crisi —` prefixes, front milestone news (±20/40/60/80%), deterministic named/codenamed Intelligence agents persisted in saves, and tooltips for `Ricerca` tracks and `Promesse` formulas.
- `#247` "Edizione straordinaria" breaking-news cut-in (persistent queue inside `EventState`, automatic pause via `DecisionWindow::BreakingNews`, original procedural stinger `SfxKind::BreakingNews`, Settings toggle) plus rare deterministic foreign shocks (head-of-state death, assassination attempt) preceded by a warning rumor and gated by a 180-day cooldown.
Visual and audio verification on screen has not been performed (remains manual).

**Lighting and Satellite view (`#180`, `#185`, 2026-12-31):** bloom only above an exposed
luminance threshold of 2.5 (additive composite), sun, environment map and ambient light
rebalanced, less white snow, thinner atmosphere halo and weaker sun glint on the globe,
continuous Ural chain and lower Himalaya. On the Satellite view the player's nation has a
brass frontier instead of a beige fill. Settings → Graphics gains map brightness (±0.35 EV)
and a bloom switch; older settings files still load. Compared with before/after
screenshots; aesthetic approval rests with Nicholas.

## In one sentence

GeoNexus 2026 is a client-side geopolitical, economic, energy and parliamentary
simulator, built as a Rust desktop app with Bevy 0.20.1 and bevy_egui 0.43.2: a flat
strategic map and a 3D globe, 173 sovereign states, a world simulated day by day with a
monthly economy, politics, diplomacy, intelligence, war, saves and in-memory procedural
audio.

## What the engine does today

| Area | Current state |
|---|---|
| World simulation | 173 nations seeded from `native/assets/world_2026.json`; daily tick and monthly close |
| Economy and taxes | GDP, growth, inflation, NAIRU unemployment recovery, debt, spread and GDP-scaled cash bounds; hydrocarbon royalties, financial-hub non-tax revenue and G7 domestic debt relief; GDP-proportional sovereign default thresholds with pre-default warning (`#84`) and persistent oil shocks (`#85`); 6 tax levers and 7 spending items confirmed together; bell-shaped Laffer curve; 3 selectable research programmes; AI retaliation to sanctions |
| Energy | Six plant types; real daily grid load from active AI data centres (`#86`); base load versus intermittent balance; supplier reliability; 1–10 slots per real region, expandable; interactive placement on land only; blackout protection on plant decommissioning |
| Politics | Bills take 15–30 days, with defectors, negotiation with single parties and coalition cohesion; elections and campaign; 30-day sustained legislature promises with causal news (`#87`); playable opposition with cooldown-paced actions and 90-day outcome grace; debt crisis with GDP-scaled bailouts; optional quarterly report; 9 ministries |
| Diplomacy and intelligence | 11 diplomatic actions; treaties to propose, renew and revoke; official summits on 6 tracks; alliances; trade, finance and energy sanctions; operational intelligence agency for all 173 playable nations with GDP-scaled covert budget floor |
| Strategic layer | 5 playable 2026 scenarios calibrated per nation, GDP-scaled National Doctrine tree, sovereign AI data centres, 6 strategic straits, Red Phone |
| War | Active fronts, peacetime defence with posture and modernisation effects (`#32`), co-belligerent allies, directives and reinforcement priorities, capitulation treaties up to full annexation, live AI geopolitics (`#88`) with bloc shifts and capped regional wars |
| Map and globe | Flat map that tilts to 2.5D on zoom, with sculpted relief; 3D globe; Political and Satellite presentation; 6 colour modes; Italian labels |
| 3D world | 24 embedded models for plants, cities, port, ships, aircraft and armies, with blackout, standby, construction and smoke states; animated ocean; seasonal clouds |
| Interface | HUD with 6 KPIs (including Credibilità `/100`, replacing Political Capital in `#275`), next-deadline chip and breakdowns, rail, drawer with pinned Economy maneuver dock, foreign inspector with two-step war confirm, news ticker, 103 invented portraits, 173 vector flags |
| Audio | Two 96-second procedural stems with crossfade on war and crisis, plus sound effects and stingers for votes, treaties, scandals and crises (`#32`); no audio files |
| Saves | Validated multi-slot JSON, damaged-slot diagnostics, backup export and import |

## Interface (2026-12-30, branch `feat/ui-hud-panels-refactor`)

Every screen uses one component set (`theme.rs`, `modals.rs`). Its look lives in
`native/assets/ui/` as SVG sources plus a MaterialCraft recipe; `src/skin.rs` draws the
cooked PNG files. Game rules and dependencies are unchanged. Nicholas approved the look
on 2026-12-30.

## Simulation: additions to PR #99 (2026-12-30, branch `fix/simulation-follow-up`)

They complete the fixes of PR #99 and leave its thresholds and economic balance alone.
Only automated tests have run: **there has been no on-screen check**.

- **Promises and objectives** also need a player decision taken after the mandate starts
  (`choices.rs`), named in the news. The 30 days count once per day. In a year without
  actions, over 51 major nations, goals reached drop from 44 to 0. In old saves only
  decisions taken after loading count.
- **Sovereign default** only follows a warning given at an earlier month end. Japan and
  Hungary could default without notice before.
- **Scenarios**: the straits of Energy Crisis and Global Storm stay in crisis until the
  player steps in. They used to reopen by themselves on days 360 and 320.
- **AI wars**: a crisis is announced one month before the war and can cool down.
  Non-aggression and defence pacts are respected, and the defender's allies join as in the
  player's wars. Over 5 years in 8 simulated games: 1 to 2 wars (3 to 6 before).
- **Red Phone**: spread choices last and fade by 15 bps a month. The energy ones still
  vanished the next day (fixed by `#115`, below).
- KPI breakdowns show data centres, doctrines and scenario shocks.
- `sim.rs` holds the full game day, used by the clock and by multi-year tests.

## Simulation v1.6.0, block 1 (2026-12-30, branch `fix/v1.6.0-rng-budgets-default`)

Issues #101, #114 and #117. Only automated tests have run: **there has been no on-screen
check**.

- **Random events (#101)**: every new game has its own seed (`rng.rs`), logged and saved
  with the game. Loading continues the same sequence. Older saves get a seed on load.
- **Opening budgets (#114)**: the 12 large economies open within 1 point of GDP of the IMF
  balance for 2026. A passive player does not default before day 240 (120 before). India,
  Brazil and Germany become harder. Source, method and table (in Italian):
  [research/2026-12-30-opening-budgets.md](../research/2026-12-30-opening-budgets.md).
- **Sovereign default (#117)**: the cash hole becomes debt, except for the haircut or levy
  declared in the choice. Markets ask for 200 to 300 bps more, fading by 10 a month. A second
  default soon after costs more, and the third brings the government down. The preview of
  each choice uses the same books as the engine.

## War outcomes: `#121`, `#122`, `#123` (2026-12-30, branch `fix/v1.6.0-war-outcomes`)

Checked with automated tests only: **no on-screen check has been performed**.

- **`#122` (a won war always closes)**: after the capitulation a governing player has 30 days
  to dictate the treaty, then an armistice without concessions applies. In opposition the
  incumbent government signs within 7 days, with reparations. The deadline shows in the HUD
  and in the War section. In saves that were already stuck the term starts on the first day
  played after loading (`WarFront.capitulated_day`).
- **`#123` (peace and allies)**: nobody accepts peace before 30 days; after that duration,
  exhaustion, front and who attacked all count. A refusal names the exhaustion or the front
  needed. The benefit of peace grows with duration and is full at 180 days. Attacking an
  ally means leaving every shared bloc and losing 25 relations with each other member; the
  confirmation says so first.
- **`#121` (occupied nation)**: occupation opens an outcome screen. The player goes on as a
  government in exile or ends the game. War, laws and doctrines are blocked in the engine; a
  bill under way stays suspended. Liberation takes 360 days, down to half if the occupier is
  at war, exhausted or unstable. Annexation ends the game.
- The AI no longer attacks occupied countries, and an occupied country declares no war.

## Elections from the opposition, monthly council and finale: `#90` (2026-12-30, branch `fix/passive-opposition-elections`)

Checked with the automated tests (516) and with screenshots of the running game (Italy, debt
rescue scenario): [council](../rust-consiglio-2026-12-30.png),
[why it changed](../rust-perche-cambiato-2026-12-30.png), [finale](../rust-finale-2026-12-30.png).
**Clicks and visual approval are still up to Nicholas.**

- **Elections**: the opening parliaments are not proportional (UK: 37.5% of the votes, 382 of
  650 seats), but the first simulated vote was. The majority vanished by itself, so a player in
  opposition always won with the UK and France, even when idle. Each party now keeps the ratio
  of votes to seats of its opening parliament (`opening_seat_weight`), with no exception per
  nation and no change to saves.
- Measured on all 173 nations with 4 seeds: passive opposition 0 wins, active campaign always
  wins. The test checks each nation (2 of 5 at most) and the total (12 of 60).
- **Monthly council** (`council.rs`): 1 to 3 decisions picked from the state of the country,
  none repeated within 90 days, 14 for the government and 6 for the opposition. Each has a
  face, a sure cost, an expected effect and an uncertainty (±10, 30 or 60%). When the effect
  arrives, the news names the decision. It opens by itself, or from the State tab.
- **"Why it changed"** (State tab): GDP, treasury, spread, energy and approval against the
  previous month, with the main causes and the related decisions.
- **Finale**: every scenario has a deadline (540 to 1460 days) and its goal must hold for 30
  days. Scenario and legislature close with a final balance; the game then goes on freely.
- One test wins all 5 scenarios with Italy, Germany and the USA through in-game actions; another
  loses them all by doing nothing. The sandbox now asks for 50% approval instead of 55%: Italy
  and Germany never reached 55%, even with active play.
- Tests no longer share the player: `later_elections_match_typescript_books` failed at random.

## Energy, Red Phone and national initiative: `#115`, `#116`, `#89` (2026-12-30, branch `fix/v1.6.0-red-phone-initiative`)

Only automated tests have run (507): **there has been no on-screen check**.

- **Energy effects with a duration** (`EnergyEffect`, saved): strategic stocks 60 days, spot
  imports 45, thermal plants at full load 60, energy pact 90, Energy mission 60, Energy summit
  90, cyber attack 20, drones 45. They used to vanish the next day. The duration is in the
  choice text and in the KPI breakdown. Repeating an action renews it; it does not stack.
- **"Slow the data centres"** appears only when some are active and frees their real load. The
  flat +5% reserve is gone.
- **Red Phone**: only for the government in office, 30 days between two calls opened by the
  player (the game's own calls do not count). Choices that cannot be paid for are disabled with
  the reason and refused by the engine. Every call has at least one free choice. The escort
  costs the same as the one ordered from the map. Costs in billions scale with GDP.
- **Agendas of the major nations** (`initiative.rs`): each has a goal, possibly a rival, and a
  reason, taken from stability, energy, debt, relations, blocs and sanctions. The nation card
  shows them together with the reason for its stance towards us.
- **Memory** of aid, sanctions, revoked treaties, wars and ultimatums; it fades over 5 years.
- **Disputes climb one step a month**: tension, demand, ultimatum, then a deal, sanctions or
  war. Sanctions born this way end after two years. One dispute at a time in the world and a
  year of pause for the same pair. A nation threatens to leave a bloc for a month before it
  does.
- **Ultimatum to the player** on the Red Phone: accept, negotiate or reject. Silence counts as
  a refusal; in opposition the government in office negotiates.
- Measured over 80 passive 5-year games (8 nations, 10 seeds): about 1.7 wars per game, 4 games
  without wars. Ultimatums: 1 to 2 per game for Italy, France and the USA, 5 for Russia, none
  for Turkey.
- The test on elections from the opposition now allows 25% of wins instead of 20%: over 720
  games the real rate was already 20.8% before these changes (21.3% midway through them).

## Front on map and globe: `#199`, `#207`, `#182`, `#181`, part of `#246` (2027-01-01, branch `fix/v1.12.0-front-map-globe`)

- **One front for both views (`world3d/front.rs`).** Occupied ground, line, badge, tooltip, tanks, ships and
  fighters read the same contour. The map used to have one, the units another and the globe none.
- **Painted ground (`#199`), rule decided by Nicholas:** the share of territory is `advance^1.5`. Measured in
  the tests on Russia, Slovenia and Ukraine: 3.2% at 10%, 35.4% at 50%, 100% at 100%. At +10% into Russia,
  Moscow and Saint Petersburg stay Russian; the stain used to reach the Urals.
- **Cost (`#207`):** the country losing ground is measured once, off the main thread; then every two points
  add or drop one band, at most one per frame and only in the open view.
  In the cost test a step goes from 32-58 ms to 1.4-2.6 ms, flat from 10 to 100%.
- **Measures** (Ryzen 5 9600X, RX 6650 XT, 1600×900, base `c8ebc53`, two alternating runs on the map and three on the globe, release):

  | Scene | Median | p99 | Maximum |
  |---|---|---|---|
  | `map-front` | from 6.6-7.0 to 6.6-6.7 ms | from 17-18 to 14-15 ms | from 120-123 to 40-45 ms |
  | `globe-front` | from 8.6-9.2 to 8.3-9.2 ms | from 86-93 to 16-20 ms | from 128-156 to 30-32 ms, one run 113 |

  After the change 5 frames above 33 ms remain in five runs, none right after a step. The two in
  `map-front` come about 0.09 s after a step, near 80%: a link with the front is not ruled out.
  `skipped: full comparison, add when final performance gate`.
- **Globe (`#182`):** occupation and line are there too. Tanks, fighters and shells have the same size as on
  the map at every zoom. Route arcs and planes stay inside the atmosphere: the web curve sent the longest
  ones into space.
- **Badge and tooltip (`#181`):** the badge sits next to the active line, on the side of the larger country at
  war. The tooltip of a country that is losing ground says who controls the point under the cursor.
- **Units (`#181`, `#246`):** every tank stands on its own side's ground, away from the raised borders.
  Without a land border the war stays at sea until 10%, either way; then comes the landing, and tanks appear
  only ashore.
- **Badge from afar (`#181`):** when it would cover more than 10 degrees of ground, on map and globe, only a
  red mark stays on the front; name and progress show on hover, and a click opens the War Command.
- Nicholas's aesthetic approval is still pending.

## Ship, tank and fighter models: `#246` (2026-12-31, branch `feat/v1.12.0-unified-vehicle-models`)

- `cargo_ship`, `cruise_ship`, `frigate`, `tank` and `fighter` are rebuilt with the asset process,
  in the style of the aircraft carrier and the airliner: 632 to 1,916 triangles.
- The LNG tanker has its own model (`tanker`) instead of the procedural mesh, as long as before.
- Enemy tanks and fighters have their own, meaner models (`tank_enemy`, `fighter_enemy`). Only the
  colour changed before. In wars between other countries the attacker is the enemy, as it already
  was for the colours.
- A personal `tank.glb`, `fighter.glb` or `soldier.glb` in `models/` now changes friendly units
  only: enemies need the `_enemy` files.
- New soldiers, friendly and enemy (`soldier_enemy`): 985 and 1,110 triangles instead of 9,104. On
  the map they go from 0.30 to 0.16 (`map_size::SOLDIER`), with muzzle flashes in proportion.
- Weathered textures for every war model, carrier and drone included: camouflage, plating, rust,
  chipped paint and mud (`tools/war_paint.py`).
- Friend/foe panels only change tint and stay worn; they used to turn flat.
- `tools/slim_glb.py` halves the textures that cannot be told apart in miniature.

Rust gates were run (613 tests). In the real game (Russia, Ukrainian front) tanks and soldiers show
the right camouflage, orientation and colours; ships, fighters and the drone were only checked in
renders with the new textures. Nicholas approved the models on the previews, with soldiers at 0.16.

## Site surfaces and living-map models: `#242`, `#244` (2026-12-31, branch `feat/v1.12.0-map-life-models`)

- The six power plants, `port`, `construction`, `ai_datacenter` and `city_skyline` now ship detailed
  surfaces (poured concrete, brick, sheet metal, asphalt, rock). No Rust code changed: blades, steam,
  smoke and blackout work as before. The ten files go from 17.5 to 14.5 MB.
- Models ready but **not in the engine yet**: `village`, `town`, `airport`, `pylon`, `fishing_boat`,
  three mountain pieces, `bridge`, `river_bank`, `river_rocks`.
- Surfaces are generated by `tools/surface_kit.py`; Pillow and numpy are needed only to rebuild models.

In the real game (Italy, flat map) the ten models were checked up close with steam, smoke, blades,
construction, a running and an idle data center, and a blackout in Rome. Not tried: Globe and
performance. Nicholas approved the previews; the in-game verdict is still his.

## Rivers, lakes and hydropower: `#244` (2026-12-31, branch `feat/v1.12.0-rivers-hydro`)

- **Rivers and lakes** on map and globe (`rivers.rs`), from the Natural Earth 1:10m 5.0.0 data
  (public domain), packed into `assets/rivers_lakes.bin` (317 KB) by `tools/build_rivers.py`.
  The importance of a watercourse decides from which zoom it shows; meshes are built once at
  startup and zooming shows or hides them.
- **Hydropower:** the plant must be within 25 km of a river and snaps to the nearest point. At
  sea, far from rivers or in a country with none in the data, a message says why. River mouths,
  lakes and seasonal rivers are drawn but take no dam. While choosing, rivers get brighter and a
  mark shows where the plant will stand.
- The dam model stays on the river: near a city or another site it slides along the water.
  Plants in older saves stay valid where they are.
- `--bench` measures (one pair per scene, nothing compiling), median before and after:
  `globe-political` 9.03 and 9.14 ms, `globe-satellite` 9.32 and 9.34, `map-war` 10.39 and 10.70,
  `map-8x` 11.56 and 11.54. About 130 more entities, 31-34 ms more at startup.
- **Touch-up of 2027-01-01** (branch `fix/v1.12.0-river-contrast`): lighter water with a thin dark
  rim, also looked at with the new lighting; a test checks a contrast of at least 2:1 between the
  river colour and that of every nation, lighting not included. In the mountains rivers no longer
  break on the ridges. `map-war` measures in eight pairs, partly with other builds running: median
  from 6.59 to 11.78 ms before and from 6.78 to 9.67 after, lower after in five pairs and higher
  in three. Too noisy to rule out a small cost. In three of the eight runs after the touch-up
  stalls of about 0.5 s appeared. Repeated in four pairs with nothing else running: the stalls
  show in both versions (three runs of four before, two of four after), so they do not come from
  the touch-up. The cause is still unknown.
- Seen in the game only in still pictures of map and globe: clicking to place the plant was not
  tried by hand, and aesthetic approval is up to Nicholas.

## Ports, roads, power lines and growing cities: `#242`, `#244` (2027-01-01, branch `feat/v1.12.0-ports-cities`)

- **Ports and airports** in the engine (`economy/hubs.rs`): cost, building days, upkeep, at most
  four of each kind and 100 km apart. A port must be within 25 km of the sea and opens a sea
  route; an airport brings tourism and an air route. Older saves load without them. The site is
  chosen on the map: see the next section.
- **Ports on the coast:** the quay leans on the nearest land and looks at the open sea, including
  the one of the capital that was already there. Up to two fishing boats leave each port.
- **Cities:** the growth of a nation's sectors gives birth to new towns in its regions, up to 12:
  village, town, city. On the map they carry the name of the region, because the data has no minor
  cities.
- **Roads and bridges** (`roads.rs`) between the player's cities: the course stays on land, avoids
  mountains and does not cross straits. Bridges stand where it meets a river, 14 at most. Computed
  once per game: 51 ms for Italy, 250 ms for Canada, the slowest.
- **Pylons and cables** from every working plant to the nearest city; from an island without
  cities the line stops at the shore. The line moves aside when a road runs along it.
- **Sizes:** all in `map_size` (`world3d/mod.rs`), picked by Nicholas among four sizes side by side.
  From afar villages, towns and fishing boats are not drawn.
- **Fixed sizes** (branch `feat/v1.12.0-fixed-sizes`): the game decides the size, not the file. Every
  `.glb` is measured once at startup (`world3d/fit.rs`) and brought to 1 unit, standing on the
  ground and centred; then only the size of its kind in `map_size` counts. Civil ships all share one
  size, so do civil planes, and friend and foe are equal. Capital 1.48, city 1.16, plant 1.00, civil
  ship 0.96; war units larger than the rest (tank 1.08, fighter 1.47), small pylons (0.11).
- **Thin borders** (same branch): a single dark line between countries, without the light inner line,
  a little wider from afar to stay readable; coasts, regions and the front line are thinner too.
- **Rules for 3D models** in `docs/rules/asset-e-motore.md` (Italian): sizes, weight limits and
  distances. A test fails when a model exceeds the limits of its kind.
- **Mountains:** the relief is the same as before. The trial with 3D models is parked in the branch
  `feat/v1.12.0-mountain-models`, out of this version (`#242`, `#244`).
- Roads, bridges and pylons are drawn only below a certain view height; the globe has the roads but
  not the bridges and pylons.
- Seen in the game in still pictures, with growth, ports and airport simulated: a real game up to a
  new town was not played. Aesthetic approval is up to Nicholas.

## Site choice and the same routes on map and globe: `#242`, `#244`, `#246` (2027-01-01, branch `feat/v1.12.0-hub-placement`)

- **Building ports and airports:** Economy, Sectors tab, "Porti e aeroporti". The button opens the map
  (or the globe); the cursor says whether the point is good, and why not. A port goes by itself to
  the nearest national coast, up to 120 km. The tab lists building sites, open routes and idle ports.
- **One list of routes** (`trade_routes` in `routes.rs`) for map and globe: same partners, same start
  and end points, same course. Before, the globe did not show the routes of ports and airports, and
  planes on the map flew along a different line.
- **Planes and ships on the globe** use the models and the scale of the map (`globe_unit_scale`),
  cruise ships and tankers included. The 30 world airlines are now on the globe too, whatever
  country is played.
- **Sea routes:** ships to Asia went over the North Pole, because Suez and Bab el-Mandeb were closed
  in the sea grid. They now pass there, and nobody sails beyond 72° of latitude. Routes across the
  Pacific now show on the map too.
- Landlocked partners no longer have an arc on the globe: the plane stays and, if any, the energy
  line.
- A port has no model on the globe: only its route shows. The same goes for an airport.

## Less work per frame: `#242`, `#244`, `#246` (2027-01-01, branch `feat/v1.12.0-living-map-finish`)

- **Roads and pylons:** `show_network` goes through the objects only when the view, the zoom step or the
  network changes. `sync_roads` and `sync_power_lines` also leave at once when nothing changed.
- **Planes and ships on the globe:** those over the horizon are hidden and no longer turned. The airlines
  are still 30, the same as on the map; meshes and materials are shared.
- **Cables and distances:** two cables per line instead of seven, which made a black knot up close. With the
  large models, plants look for a spot at least 0.80 degrees from cities and from each other, dams 0.50.
- `skipped: measurements, add when the final performance gate runs`.

## Scenario goals: `#188`, `#189`, `#218` (2026-12-31, branch `fix/v1.11.0-scenario-goals`)

- Every goal starts from the figures of the first day (`GoalStart`) and has a duration: 90 days
  for Sandbox and "Tempesta Globale", 180 for "Salva dal Default", 30 for the other two.
- **`#188`**: Sandbox asks for 3 doctrine tiers, decisions in 6 monthly councils and 50%
  approval. Each victory brings a new goal: GDP +3%, 6 more councils, 50% approval.
- **`#189`**: each maneuver of the last 90 days adds a full cost in political capital. Beyond 4
  points of recent rises, growth and approval suffer for months (`Stangata fiscale recente`).
- **`#218`**: the defence asked for is 10 points above the start (between 55 and 95). The escort
  to Taiwan starts 90 days of convoys before the strait reopens.
- Games started earlier keep the goal and the duration they had.

Verified with automated tests only: **no on-screen check was run**.

## Scaled amounts: `#214`, `#206`, `#219` (2026-12-31, branch `fix/v1.11.0-scaled-amounts`)

- **Doctrines and AI data centres** show the price that is charged (`doctrine_cost_b`,
  `ai_datacenter_cost_b`).
- **Laws**: costs, revenue, concessions and party deals follow GDP (`scale_treasury_b`,
  Italy as reference) and the card shows the real amount. Recovered tax evasion comes in
  12 monthly instalments and stops if the law is repealed.
- **Secret services, operations, aid, decrees, inquiries and the "Decreto Rigore"** use the
  same scale. The audit yields according to the integrity the ministers lack, so less each
  time. The co-investment fund leaves the cash of the country that offers it.

Not checked on screen.

## Shown numbers: `#222`, `#208`, `#220`, `#223` (2026-12-31, branch `fix/v1.13.0-shown-numbers`)

- **Energy (`#222`):** coverage, GW and message include the same bonuses. The tab separates own
  production, imports and bonuses; the deficit message appears only below 100%, when the simulation
  slows growth down.
- **Decommission (`#208`):** the button shows the GW lost and the expected coverage (or the refund of
  a building site) and asks for confirmation. Each tab keeps its own scroll position.
- **Rating (`#220`):** balance and treasury weigh in proportion to GDP. While markets remember a
  default (10 years) the best rating is BBB; with the treasury alarm on it is BB.
- **Maneuver and dialogue (`#223`):** the draft shows the shock and the approval cap on their own
  lines, and the sum adds up. The dialogue button states its cost and real effect, ministers
  included, in the World tab and in the country panel.
- Not checked on screen: that is left to Nicholas.

## Doctrines and AI data centres: `#142`, `#150` (2026-12-31, branch `fix/v1.9.0-doctrines-and-ai`)

- **Doctrines (`#142`)**: military strength, stability, growth, inflation, research and group
  approval are part of the nation's monthly targets (`DoctrineEffects`), so they stay as long
  as the doctrine does. The +25% research now exists. Texts state the applied value (-35% and
  -50% of blockade effects, AI index, GDP growth); the GDP breakdown has a doctrine row.
- One test reads every `effects_summary` entry of the 15 doctrines and measures it after 180
  days between twin games: a new entry that nobody measures fails the test.
- **AI data centres (`#150`)**: the scenario counts only those built and switched on. With
  centres in standby the AI index falls 2.2 points a month, down to what the active capacity
  sustains. Switching is reserved to the government: the engine refuses the opposition,
  and the Energy panel hides the controls from it.
- Whether a completed scenario stays acquired is left to `#90`.
- Old saves load: the effects are derived from the doctrines already adopted.
- Automated tests only, except what the PR says: on-screen acceptance is Nicholas's.

## War outcomes and treaties: `#193`, `#200`, `#201`, `#213`, pace of `#181` (2026-12-31, branch `fix/v1.12.0-war-outcomes`)

- **Why the front stood still (`#193`):** with Italy against Libya the panel showed 79 against 48,
  but Libya deployed 78 from the next day on. Its mobilization, which starts the day after, and its
  passive allies were missing. Sabotage had no part: the simulation showed no jump of the front.
  The panel now uses the forces that actually fight.
- **Pace (`#181`):** a front digs in between 90 and 365 days of war; after that an advance takes 30%
  of the ground, 65% with an offensive. Russia-Ukraine over 63 days goes from about +36 to less than +15 points.
- **War tab:** change over 7 and 30 days, expected pace, what slows the advance (allies, exhaustion,
  trenches, sabotage), money spent and forces lost. The ceasefire shows cost and conditions and asks
  for confirmation, in the country panel too. A summary closes the war.
- **Capitulation (`#201`):** time stops and a window tells what each treaty changes for us and for
  the loser. Occupation and Annexation ask for confirmation. After "Decidi dopo" the deadline stays
  in the bar, beside the nearest one. The bar no longer runs over the date: when room is short its
  items move closer and drop their secondary figures one at a time.
- **Reparations and occupation (`#213`):** reparations are 9% of the loser's GDP in 36 instalments,
  paid even on credit. An occupation yields a levy, costs a garrison and has a resistance that frees
  the country at 100%. The garrison can be reinforced or withdrawn.
- **Annexation (`#200`):** allies and neighbours of the annexed state worsen relations, more so if we
  started the war, and up to six major countries impose sanctions. GDP, population and plants arrive
  in instalments over 24-48 months; the garrison stays while there is resistance. A country more than
  twice as large by GDP or population cannot be annexed.
- Earlier saves still load. New module `peace.rs`.
- Windows, War tab and top bar were observed at 1600x900 in a staged game, without a mouse. A whole
  war and the clicks still need a manual check; approval is up to Nicholas.

## War orders and saves: `#202`, `#198` (2026-12-31, branch `fix/v1.11.0-war-orders-and-saves`)

Verified with automated tests only: **no on-screen check was done**.

- **`#202`**: "Tenere" (hold) strengthens the defender (`order_effects`) but wins ground
  back at a quarter of the pace. "Offensiva" costs six times the losses, plus exhaustion,
  cash and approval; High priority adds a third to exhaustion. The War tab shows the effect
  and monthly cost of every order before the click (`order_forecast`). AI nations fight
  with the neutral order, so their wars do not change.
- **`#198`**: a new game proposes a free name (`ucraina_2026-07-02`). Replacing the save of
  another game asks for confirmation with nation and date; saving your own again stays one
  click.

## Windows, alerts and messages: `#192`, `#195`, `#183` (2026-12-31, branch `fix/v1.13.0-windows-alerts`)

- **`#192`**: one decision window at a time (`next_decision`): outcome or default, crisis, Red
  Phone, report, final balance, Council. The others wait; the quarterly report is no longer lost
  when an outcome falls on the same day.
- **`#195`**: every alert shows figures, limits, days left and a remedy, read from the same table
  that raises it (`crisis_readings`). When only the treasury is short the title does not mention
  a deficit. The default risk stays in the HUD and in the State tab while it lasts.
- **`#183`**: messages to the player no longer appear inside foreign cards, but in a toast under
  the HUD. The Council drops outdated proposals and the HUD rounds political capital down like
  the other windows. "Perché sta cambiando" uses the figures of the day.

Verified with automated tests only: **no on-screen check was run**.

## Defaults and government falls: `#209`, `#210`, `#217` (2026-12-31, branch `fix/v1.11.0-defaults-and-falls`)

Verified with automated tests only: **no on-screen check was done**.

- **`#217`**: an emergency is paid with the cash available and then with debt, never twice.
  The preview shows both parts.
- **`#210`**: a default counts for ten years (`default_memory_until`) and the third brings
  the government down. The spread penalty still fades by 10 points a month.
- **`#209`**: after a fall the no-confidence motion is locked for 180 days. If the other
  parties have no majority the vote comes after 60 days instead of 180. For a year the
  party loses 2 to 6 points at the vote, by cause, and gets no new-government bonus.

## Crisis choices: `#118`, `#126` (2026-12-31, branch `fix/v1.9.0-crisis-choices`)

- **Debt crisis (`#118`)**: `debt_crisis_plan` works out everything a choice leaves behind
  (cash, debt, spread, approval, stability, unrest, Political Capital, cuts or tax rate); the
  button prints it and `resolve_debt_crisis` copies it. The total spread is declared as
  immediate, the market penalty with its duration and monthly fade. Amounts are a share of
  GDP, with no minimum in billions.
- **Emergency GW (`#126`)**: imports, mobile turbines and LNG give power for 120, 180 and 120
  days, written in the text and saved (`emergency_power`); then they go, with a news item.
  They are not plants: goals, promises and decommissioning ignore them. The two permanent
  choices of the contested site open a 140-day gas building site.
- Old saves load; emergency plants already granted stay where they are.
- Automated tests only, except what the PR says: on-screen acceptance is Nicholas's.

## Dead code: `#107` (2026-12-30, branch `chore/v1.8.0-dead-code`)

- No `#[allow(dead_code)]` left in the crate: code without callers is gone, test-only code
  is `#[cfg(test)]`, and the deliberate exceptions use `#[expect(..., reason)]`.
- Removed: ministerial missions (replaced by the officials' summits), the single-slot save
  helpers, `set_commit`, the always empty GLB catalogue with its startup system, and
  `ship_cargo_a.glb`, which nothing displayed. No gameplay change.

## The player's nation as a resource: `#108` (2026-12-30, branch `refactor/v1.8.0-player-resource`)

- The `PlayerNation` resource replaces the global variable; `advance_day` and the simulation
  functions receive the nation as a parameter. 1095 simulated days give the same final state.
- A load that fails leaves the nation and the world as they were: a test proves it in four cases.

## Bevy states and named resources: `#109` (2026-12-30, branch `refactor/v1.8.0-states-resources`)

- `PlayPhase` and `MapView` are Bevy states: `run_if` conditions, `OnExit` cleanup and the
  order `Sim` → `SyncWorld` → `Animate`. A test runs menu → game → menu → game with the real plugins.
- `WorldResources` has named fields; one condition says when a window blocks the game.
- Only visible effect: an open red phone call now also stops the KPI popover and the "Avanza"
  buttons, as the other windows already did.

## Calendar, saves and treasury v1.8.0: `#102`, `#103`, `#128` (2026-12-30, branch `fix/v1.8.0-calendar-save-treasury`)

- **Month (`#102`)**: accounts, research, cabinet, AI and council close on the last day of
  the displayed month, 12 times a year; the quarterly report at the end of March, June,
  September and December. They used to run every 30 and 90 days.
- **Saves (`#103`)**: a loaded game is identical to the saved one and stays equal for the
  next 75 days (tested with Italy, USA and Russia). The HUD hour and the full news, with
  title and nation, are kept. Older saves still load.
- **Treasury (`#128`)**: every income outside the monthly close goes through
  `NationEconomy::move_treasury`: GDP-proportional cap, never a loss.

## Advancing the day without copies: `#105` (2026-12-30, branch `feat/v1.8.0-day-without-clones`)

- The clock moves the economies out of the entities and back (`take_nations`/`put_nations`
  in `ui/actions.rs`) without cloning them. A normal day goes from 7.6 to 0.23 ms (median),
  a month end from 11.8 to 3.4 ms.
- Same final state after 1095 days with the same seed. Repeatable measure: test
  `day_cost_timing`. UI actions still clone, but only on a click.

## Aid and defence posture: `#148`, `#139` (2026-12-30, branch `fix/v1.9.0-aid-and-posture`)

- **Aid to a nation at war**: one package every 30 days per recipient, from both the War
  section and the Aid button of the diplomacy panel. Relations drop by 10 with its enemy (6 for
  financial aid) and by 3 with the enemy's allies. If the recipient is an aggressor hostile to at
  least a third of our allies, relations with them drop by 3 too and we pay 6 CP and 1.5% approval. The preview uses the
  same calculation as the delivery (`war::aid_reaction`).
- **Posture**: changing it costs 5 CP and takes 30 days; until then the old one holds. With
  Readiness, disputes against us start 25% more often, on top of the v1.7.0 values (+8% power,
  -6 points of deterrence).

## Bilateral pacts and blocs: `#129` (2026-12-31, branch `fix/v1.9.0-bilateral-pacts`)

- **Alliance**: it is a treaty between two nations (18 CP, 1080 days, relations of at least 60)
  and no longer changes the blocs of either one. The ally joins the common defence, counts as an
  ally for the reactions to aid and starts no war against us while the pact is active. If we
  attack it, the pact breaks.
- **Joining a bloc**: a separate action in the World tab (25 CP). It needs the right geographic
  area, stability of at least 50, no war, occupation or sanction with the members, no incompatible
  bloc and relations of at least +15 with every member. Accession is immediate.
- **Saves**: old ones load. A bloc obtained through the old defect stays, because it cannot be
  told apart from a legitimate membership.

## Leader trust: `#145` (2026-12-31, branch `fix/v1.9.0-leader-trust`)

- **Treaties**: trust moves the acceptance probability by up to ±25 points, listed among the
  reasons. **Summits**: up to ±15 points between a breakthrough and a stalemate.
- **Disputes**: the risk that the leader opens one against us goes from half (+100) to one and a
  half times (-100).
- **Relations**: at month end they move back, by at most 10 points, inside the limits set by trust.
  At -100 they do not stay above -20, at +100 they do not stay below +20.
- The weight is shown in the nation panel, the negotiator, the summits and the Red Phone.

## UI defects after v1.7.0 (2026-12-30, branch `fix/ui-small-defects`)

- **Saves**: the slot line wraps before the buttons, so the date stays readable.
- **Load errors**: validation reasons are in Italian and name the nation.
- **Fronts**: the `FRONTE` label is not drawn when it touches the HUD or a panel.
- Before (left) and after: `docs/rust-ui-small-defects-2026-12-30.png`.

## Release profile: `#112` (2026-12-30, branch `chore/v1.8.0-release-profile`)

- Bevy without default features (`3d`, `audio`, `bevy_anti_alias`), thin LTO and a single
  codegen unit: EXE from 214.8 to 188.9 MB, `map-war` from 6.8 to 6.3 ms ([BUILD.md](BUILD.md)).
- CI: `--locked` for clippy and tests too, and an `msrv` job that builds with Rust 1.97.1.

## Idle map and globe: `#151`, `#152`, `#153` (2026-12-30, branch `feat/v1.8.0-render-allocations`)

- **Trails and puffs** are reused (`world3d/particles.rs`): in `map-war` the entity count
  moves by 16 instead of 260.
- **The player's plants** are computed once (`PlayerPlants`) for markers, badges and models.
- **Change keys** are numbers: with nothing changing, 12 systems do not allocate (test
  `steady_state_tests`).
- Frame time does not change beyond the measurement noise.

## Benchmark: `#111` (2026-12-30, branch `feat/v1.8.0-bench`)

- `--bench <scene>` measures four fixed scenes and prints a JSON report
  ([BUILD.md](BUILD.md#benchmark)); optional `tracy` feature, off by default.
- One test compiles the three WGSL shaders in the real renderer: an error now stops CI.
- [Bevy problem register](../research/bevy-problemi.md) and
  [first reference measurement](../research/2026-12-30-bench-reference.md).

## Performance v1.7.0: `#104`, `#106` (2026-12-30, branch `fix/v1.7.0-save-list-map-mode`)

- **Save list (#104)**: it reads only version, date and metadata; full validation happens on
  load. Truncated files and incompatible versions are still reported in the list,
  out-of-range values on load. Saving, deleting and importing update only the touched entry.
- **Map colors (#106)**: `MapMode` changes only when the player picks another view.
- **Ocean (#106)**: with reduced animations the materials are not rewritten every frame.

## Directives and promises: `#59`, `#60` (2026-12-30, branch `feat/v1.7.0-directives-promises`)

- **Directives (`#59`)**: summary and effect come from one function
  (`cabinet::directive_effects`), computed on the current state: ministers under the
  thresholds, a scandal about to break, an address bound to fail, indices already at 0 or
  100. An amber confirmation shows the trade-off and the long-term consequences first.
- **Promises (`#60`)**: progress, deadline, credibility and coalition/opposition polls share
  one block, in the Government and State panels.
- **Quarterly report (`#60`)**: before opening it says why it arrived, what it is for and
  that it changes no value; it can be skipped.

## Group B and P1 UI audit: domestic politics, crises, opposition, elections and interface (2026-12-30, `main`)

Fixed 13 issues (`#119`, `#120`, `#124`, `#125`, `#127`, `#130`, `#131`, `#132`,
`#133`, `#134`, `#135`, `#137`, `#138`) in `native/`. Gates run in this session:
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
(**481 passed, 0 failed**). **On-screen visual verification has not been performed.**

- **`#119` (mandate on role/election change)**: `sync_for_role_or_election` closes the
  previous mandate without penalizing impossible promises (recording a readable summary
  in `last_closed_mandate`) and opens a fresh mandate matching the new role across
  scheduled elections, no-confidence votes and re-elections; `reconcile_loaded_mandate`
  fixes mismatched saves on load (`mandate.rs`, `save.rs`, `ui/actions.rs`,
  `ui/tabs/state.rs`).
- **`#120` (strategic choices regression)**: `acknowledge_with_transition` now receives
  live strategic choices (`choices::strategic`) on both branches so pre-existing treaties
  or doctrines do not satisfy new promises (`mandate.rs`, `ui/actions.rs`).
- **`#124` (crisis CP gate)**: `events::resolve_choice` returns `Result` and rejects
  unaffordable choices without changing state or clearing `pending`; the modal disables
  unaffordable options and warns when insufficient cash adds public debt (`events.rs`,
  `ui/crisis.rs`). Catalog test confirms every template has a 0-CP option.
- **`#125` (GDP/demand scaling for crises)**: cash deltas scale with GDP (Italy
  `$2,370B` reference) and GW with electricity demand (`48 GW` reference), updating
  previews (`$M` below `$1B`); thresholds in `gov_excessive_deficit`,
  `gov_rating_agency_warning` and `opp_shadow_budget` are relative (`events.rs`).
- **`#127` (crisis repeats)**: resolving a crisis clears matching alerts and starts a
  90-day per-template cooldown (`last_resolved_day`); `dynamic_crisis` skips active
  alerts and cooling templates. 3-year headless test across 5 nations × 3 seeds shows
  zero repeats within 90 days (`events.rs`, `sim.rs`).
- **`#130` (second half of bill CP)**: `resolve_bill` enforces the remaining CP balance
  at the final vote (0 CP rejects the bill; partial CP drains to 0 with vote and
  cohesion/stability/unrest penalties); `committed_bill_cp` displays committed CP in
  Politics, Economy and Government (`laws.rs`, `ui/tabs/`).
- **`#131` (fundraiser CP exploit)**: `FundraiserConvention` yields 0 net CP and, while
  in government, is available only within 180 days of an election or during an active
  campaign (`campaign.rs`, `ui/tabs/politics.rs`).
- **`#134` (opposition cooldowns & no-confidence vote)**: saved cooldowns per opposition
  action (`opposition_cooldowns`), 90-day diminishing returns (`100% -> 72% -> 50% ->
  35%`), and `forecast_no_confidence` seat/cohesion/defector projection shown before
  confirming; a rejected motion costs 20 CP, 4 Credibility and 3 Momentum without
  triggering elections (`politics.rs`, `campaign.rs`, `ui/tabs/politics.rs`).
- **`#137` (opposition & election balance)**: government swing clamped to `[-5, +5]`,
  opposition gains scaled by `sqrt(opp_count)`, no free positive poll drift or campaign
  boost with 0 actions, monthly AI incumbent response when the player is in opposition,
  and post-election `last_election_report`. 12-nation × 5-seed day-181 test: passive
  wins **11/60**, active wins **60/60**, active support higher **60/60**
  (`politics.rs`, `campaign.rs`, `economy.rs`, `ui/tabs/politics.rs`, `sim.rs`).
- **`#132` (blank panels on ocean/foreign selection)**: ocean clicks restore the
  player's nation (`ocean_click_selection`), drawer tabs fall back to the player
  (`effective_drawer_iso`), Politics always shows the player's Parliament, foreign
  State/Economy/Energy views show flag and explicit header, and legacy `"Economia non
  ancora portata"` placeholders are removed (`picking.rs`, `ui/shell.rs`, `ui/tabs/`,
  `ui/inspector/mod.rs`).
- **`#133` (Economy sliders, Laffer bar, pinned maneuver & leader age)**: advanced
  fiscal levers open by default, full-width sliders with `−`/`+` buttons (`0.5%` step)
  and direct `DragValue` input (`0.1%` precision), Laffer peak bar aligned to the real
  slider track, `0.1%` quick-package precision (`apply_quick_package_delta`), pinned
  Economy maneuver dock above the drawer footer, and wider leader age slider with
  `DragValue` (`ui/mod.rs`, `ui/tabs/economy.rs`, `ui/shell.rs`, `ui/start.rs`).
- **`#135` (HUD CP, trends, `pb` units, unified energy severity & next deadline)**:
  added 6th HUD KPI (`PoliticalCapital` with committed bill CP and dedicated breakdown),
  monthly balance under Treasury, consistent `pb` spread unit across HUD and tabs, GW
  margin under Energy, unified `energy_chip_state` (`< 96%` danger, `96–101%` warn,
  `>= 102%` ok) across HUD/State/Energy, and clickable `next_hud_deadline` chip
  (`economy.rs`, `ui/mod.rs`, `ui/hud.rs`, `ui/shell.rs`, `ui/tabs/energy.rs`,
  `ui/tabs/government.rs`).
- **`#138` (diplomatic/war actions, war confirmation & clean foreign inspector)**:
  separated `DeclareWar` in `Danger` style with two-step consequences confirmation
  (`war_declare_confirm`), inline costs/effects on diplomatic buttons and war aid,
  explicit `% fronte` unit on conflict progress, EU Federation card gated to EU pairs
  only, deduplicated sanctions, `Dai` / `Ricevi` / `Scadenza` lines on incoming
  proposals (`proposal_details`), and refreshed `causal_log` for non-major nations
  fixing Belarus's `107%` vs `117%` contradiction (`economy.rs`,
  `ui/inspector/diplomacy.rs`, `ui/tabs/world.rs`, `ui/tabs/war.rs`).

## Globe texture: `#110` (2026-12-30, branch `feat/v1.7.0-globe-mipmaps`)

- **Blue Marble** as KTX2: 13 BC7 mip levels, 19.5 MB of video memory instead of 58.3.
  Satellite map and globe share the same texture and filter.
- Images the CPU never reads back stay in video memory only. Meshes and picking unchanged.
- Textures generated at startup and those inside the GLBs still have no mipmaps or compression.

## Economy v1.12.0: `#240`, `#241`, `#243` (2026-12-31, branch `feat/v1.12.0-economy-sectors`)

Checked with automated tests only: **no on-screen test was run**.

- **Political capital (`#240`)**: budget maneuvers no longer cost CP. Cash and consequences
  remain (tax shock, protests). Laws and repeals made close together cost more (×1.5, ×2, ×2.5
  within 30 days), then the price goes back to normal; the Politics tab says so.
  The cabinet bonus to regeneration now stops at +1.8 (was +2.5), so Brazil recovers as much
  as Italy at equal stability.
- **Budget items (`#241`)**: pensions, family welfare, business aid and employee welfare are
  shares of the old `welfare` item: opening totals do not change and older saves load the
  standard split (60/15/10/15).
- **Energy sales**: the surplus is sold every month at market price (about $0.058B per GW per
  month, sellable surplus capped at 100% of demand) and shows up in revenue.
- **Clarity**: every moved lever states its expected effect in plain words, computed with the
  tick formulas; after the month close a summary lists what moved balance, inflation, growth and
  approval, heaviest first.
- **Sectors (`#243`)**: agriculture, manufacturing and energy with 12-month plans (0.6% of GDP,
  paid monthly), cancellable. `NationEconomy::sector_growth` exposes the growth per nation (for
  `#242` and `#244`).

## Awaiting checks

Green Rust gates do not replace manual checks. Still open:

- visual and audio review of blocks 1-5, and the approver's "done" statement;
- audio on real hardware and the three display modes;
- aesthetic approval of the 3D models and the globe;
- interactive war declaration and annexation: automated tests exist, a full on-screen
  run is not recorded.

Known bugs that affect play are listed first in [ROADMAP.md](ROADMAP.md).

## Build and releases

- `v1.4.0` was published on 2026-12-29 on `andreimariocojocaru/GeoNexus`, with the
  Windows x64 EXE built by `native-release.yml`.
- CI runs fmt, clippy, tests, the release build, cargo-deny and agent asset validation as
  parallel jobs; a tag only builds and publishes, if `main` is green on that commit.
  See [BUILD.md](BUILD.md).
- Development and CI happen on `andreimariocojocaru/GeoNexus`; `Never-lab/GeoNexus` is a
  fork that hosts working branches.
- There is no written licence agreement between the repository authors yet.
