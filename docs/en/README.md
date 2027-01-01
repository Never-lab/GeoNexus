# GeoNexus documentation

[Italiano](../README.md) · **English**

These pages translate the Italian documents. **If the two versions differ, the Italian
one is right.** Anyone who changes an Italian document listed here updates its
translation in the same PR.

## Core documents

| Document | Contents |
|---|---|
| [STATUS.md](STATUS.md) | Current state: what works, what awaits checks, limits (summary) |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Rust/Bevy/egui engine: modules, data, flows, saves |
| [BUILD.md](BUILD.md) | Requirements, local commands, CI, native release, troubleshooting |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Working rules, issue/branch/PR flow, required gates |
| [DEPENDENCIES.md](DEPENDENCIES.md) | Cargo dependencies, tooling, update and security policy |
| [ROADMAP.md](ROADMAP.md) | Open issues, pending checks, next steps |
| [LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md) | What was removed, why, and how to read it |
| [BLENDER-ASSETS-GUIDE.md](BLENDER-ASSETS-GUIDE.md) | Replacing the 3D models with your own `.glb` files |
| [GRAPH.md](GRAPH.md) | Rebuilding and querying the project graph |
| [AGENT-SETUP.md](AGENT-SETUP.md) | How Antigravity and other agents load skills and rules |

## Available in Italian only

- [`AGENTS.md`](../../AGENTS.md), [rules](../rules/) and [skills](../skills/) for agents,
  including the [performance and memory rules](../rules/performance.md) and the
  [rules for 3D models in the engine](../rules/asset-e-motore.md)
- [Art direction](../ART-DIRECTION.md)
- [3D asset process and census](../../native/assets/authoring/README.md)
- [Migration track](../TRACK-MIGRAZIONE-NATIVA.md) and [inventories](../track/): the
  one-to-one record of the web → Rust port
- [Decision records (ADR)](../adr/), [plans](../plans/), [research](../research/)
- Interface specs: [map](../UI-NATIVE-MAP-SPEC.md), [shell](../UI-NATIVE-SHELL-SPEC.md)
- Historical documents, listed in the [Italian index](../README.md)

## Glossary

The interface and part of the code use Italian terms.

| Italian | English |
|---|---|
| Stato, Governo, Economia, Energia | State, Government, Economy, Energy (tabs) |
| Politica, Mondo, Guerra, Notizie | Politics, World, War, News (tabs) |
| Manovra di Bilancio | Budget package (taxes and spending confirmed together) |
| Credibilità | Credibility (0–100 reputation KPI; replaced Political Capital in `#266`–`#275`) |
| franchi tiratori | defectors who vote against their own party in secret |
| Dottrina Nazionale | National Doctrine |
| Telefono Rosso | Red Phone (leader-to-leader crisis call) |
| Governo Subito / All'Opposizione | Start in government / start in opposition |
| Promesse di Legislatura | Legislature promises |
| Rapporto Trimestrale | Quarterly report |
