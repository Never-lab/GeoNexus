# GeoNexus status — 2026-12-30

[Italiano](../STATUS.md) · **English**

Summary of the native Rust engine, based on `main` at `0935ae8`. The Italian page also
keeps the session-by-session log, with test counts and evidence for each change.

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
| Politics | Bills take 15–30 days, with defectors, negotiation with single parties and coalition cohesion; elections and campaign; 30-day sustained legislature promises with causal news (`#87`); playable opposition with monthly CP recovery and 90-day outcome grace; debt crisis with GDP-scaled bailouts; optional quarterly report; 9 ministries |
| Diplomacy and intelligence | 11 diplomatic actions; treaties to propose, renew and revoke; official summits on 6 tracks; alliances; trade, finance and energy sanctions; operational intelligence agency for all 173 playable nations with GDP-scaled covert budget floor |
| Strategic layer | 5 playable 2026 scenarios calibrated per nation, GDP-scaled National Doctrine tree, sovereign AI data centres, 6 strategic straits, Red Phone |
| War | Active fronts, peacetime defence, co-belligerent allies, directives and reinforcement priorities, capitulation treaties up to full annexation, live AI geopolitics (`#88`) with bloc shifts and capped regional wars |
| Map and globe | Flat map that tilts to 2.5D on zoom, with sculpted relief; 3D globe; Political and Satellite presentation; 6 colour modes; Italian labels |
| 3D world | 20 embedded models for plants, cities, port, ships, aircraft and armies, with blackout, standby, construction and smoke states; animated ocean; seasonal clouds |
| Interface | HUD with 5 KPIs and their breakdown, rail, drawer, foreign inspector, news ticker, 103 invented portraits, 173 vector flags |
| Audio | Two 96-second procedural stems with crossfade on war and crisis, plus sound effects; no audio files |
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
  vanish the next day.
- KPI breakdowns show data centres, doctrines and scenario shocks.
- `sim.rs` holds the full game day, used by the clock and by multi-year tests.

Known limit: with no action the United States defaults on day 120, because of the deficit
in the opening data.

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
- CI runs fmt, clippy, tests, the release build, cargo-deny and agent asset validation.
  See [BUILD.md](BUILD.md).
- Development and CI happen on `andreimariocojocaru/GeoNexus`; `Never-lab/GeoNexus` is a
  fork that hosts working branches.
- There is no written licence agreement between the repository authors yet.
