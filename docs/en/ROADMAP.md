# Roadmap and open work — 2026-12-30

[Italiano](../ROADMAP.md) · **English**

Tracked facts only: open GitHub issues, pending checks and declared leftovers. P1/P2/P3
priorities come from the issues. The Italian page also keeps the detail of what Block 5
delivered.

## Awaiting approval (blocks closing)

- **Visual and audio review** of blocks 1-5 and the UI restyle: panels, shell, saves,
  audio, map and globe, HUD, treaty negotiator, modals. The approver declares "done".
- **Test on real audio hardware**, and of the 3 display modes and F11.
- **Opening the repository in Antigravity**: Settings → Customizations with `AGENTS.md`,
  6 skills and 7 rules loaded.

## Open GitHub issues

Read from `andreimariocojocaru/GeoNexus` on 2026-12-30: 15 issues.

**To do**

| Issue | Priority | Topic |
|---|---|---|
| #84 | P1, bug | Negative cash is reset every month, so sovereign default never triggers |
| #85 | P1, bug | The scenarios' starting effects vanish on day 1 |
| #86 | P1, bug | AI data centres do not really load the power grid |
| #87 | P1, bug | Promises and objectives complete without any player action |
| #88 | P1, bug | No AI nation declares war or changes alliance |
| #89 | P1 | Objectives, rivalries and ultimatums for AI nations |
| #90 | P1 | Monthly decision cycle, explained causes, end of the legislature |
| #91 | P2 | Playable tutorial, autosave, English version of the game |
| #92 | P2 | Documentation: identity, art direction, origin of the portraits |

**Implemented, issue still open** (awaiting checks or closing)

- #28 2D map, #30 3D globe, #32 peacetime defence, budget package and audio stingers;
- #58, #59, #60: globe↔map transition, cabinet trade-offs, quarterly report (PR #72).

**Umbrella:** #18, features still missing from the game.

## Declared leftovers

- Concepts marked `non applicabile` (not applicable), with the reason, in the
  [migration track](../TRACK-MIGRAZIONE-NATIVA.md).
- From Block 5: CO2 is not shown, so Energy displays the electricity price instead; some
  hardcoded colours and 3 ComboBoxes remain; the rail has no alerts for State and
  Intelligence.
- Runtime checks of paths without automated tests: modals, province hover, display modes,
  migration of a real `slot.json`.
