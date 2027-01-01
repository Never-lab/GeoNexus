# GeoNexus 2026 — Global Geopolitical Simulator

[Italiano](README.md) · **English**

A geopolitical, economic, energy and parliamentary simulator set in 2026, with a
selectable **flat strategic map** and **3D cartographic globe**. The engine is a
**Rust** desktop app (Bevy 0.20.1 + bevy_egui 0.43.2) in `native/`. The old TypeScript
frontend was removed on 2026-12-27 and lives on only in the git history.

The game interface is in Italian. The Italian documentation is the reference; this is
its translation.

## At a glance

- 173 sovereign states of the 2026 world, simulated day by day with a monthly close
  (economy, energy, climate, politics, laws, cabinet, diplomacy, intelligence, war,
  events).
- Porting blocks 1-5 are implemented; **visual and audio checks are still pending**.
- Latest release: `v1.4.0` (2026-12-29).
- Assets (world, provinces, borders, portraits, 3D models, shaders) are embedded in the
  binary: the release EXE is self-contained.
- Full details: [docs/en/STATUS.md](docs/en/STATUS.md) · documentation index:
  [docs/en/README.md](docs/en/README.md).

## Running from source (Windows, Rust)

You need [rustup](https://rustup.rs/) with the toolchain set in `rust-toolchain.toml`
(1.99.1, installed automatically). Node/npm are not needed.

```powershell
cd native
cargo run
```

For the standalone EXE:

```powershell
cd native
cargo build --release --locked
# output: native/target/release/geonexus-native.exe
```

During development, saves and settings live in `native/saves/` and `native/_userdata/`;
in the release build they live in `saves/` and `_userdata/` next to the executable
(portable).

## Checks

```powershell
cd native
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test -- <prefixes>   # impacted tests only: see AGENTS.md
```

Other commands (cargo-deny, agent skill validation, CI, releases) are in
[docs/en/BUILD.md](docs/en/BUILD.md).

## Agents (OpenCode, Antigravity, Claude)

- Always-on rules: [AGENTS.md](AGENTS.md) (Italian)
- Skills: [docs/skills/](docs/skills/), loaded by Antigravity through
  `.agents/skills.json`
- Triggered rules: [docs/rules/](docs/rules/)
- Antigravity setup: [docs/en/AGENT-SETUP.md](docs/en/AGENT-SETUP.md)

## Documentation

- [Status](docs/en/STATUS.md) · [Architecture](docs/en/ARCHITECTURE.md) ·
  [Build/CI/release](docs/en/BUILD.md) · [Contributing](docs/en/CONTRIBUTING.md)
- [Dependencies](docs/en/DEPENDENCIES.md) · [Roadmap](docs/en/ROADMAP.md) ·
  [Migration track](docs/TRACK-MIGRAZIONE-NATIVA.md) (Italian)
- [Legacy TypeScript](docs/en/LEGACY-TYPESCRIPT.md): removed, and how to read it.
