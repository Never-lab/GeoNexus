# Build, CI and release

[Italiano](../BUILD.md) · **English**

The active build is the Rust engine in `native/`. The game no longer needs Node/npm: the
TypeScript frontend was removed ([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## Requirements

- Windows x64 for the desktop EXE (Bevy uses wgpu/DirectX; CI uses `windows-latest`).
- A Rust toolchain through `rustup`. The working version is pinned in
  `rust-toolchain.toml` at the root (`1.99.1`, with `rustfmt` and `clippy`); the crate's
  MSRV stays `rust-version = "1.97.1"` in `native/Cargo.toml`.
- The first time you use `cargo` in the repository, `rustup` downloads the toolchain if it
  is missing.
- No external assets: the 2026 world, provinces, borders, portraits, illustrations and 3D
  models are embedded in the binary.

## Local commands (from `native/`)

```powershell
cd native
cargo run                        # debug run
cargo run --features dev         # debug run with dynamic linking (faster rebuilds)
cargo fmt --check                # formatting
cargo clippy --all-targets -- -D warnings
cargo test -- <prefixes>          # impacted tests only; full suite runs on GitHub (see AGENTS.md)
cargo build --release --locked   # standalone EXE: target/release/geonexus-native.exe
```

To check dependencies (external tool, not a crate dependency):

```powershell
cargo install cargo-deny --locked   # once, or use the prebuilt binary
cargo deny check                    # from native/ or the root; reads deny.toml
```

To validate agent skills and rules:

```powershell
python scripts/validate-agent-assets.py
```

### Faster local builds (optional)

Already active with no setup:

- aliases from `.cargo/config.toml` at the root: `cargo check-fast` (check without
  codegen/link) and `cargo run-dev` / `cargo build-dev` (Bevy dynamic linking: changes to
  our crate do not relink all of Bevy);
- dev profiles in `native/Cargo.toml`: opt-level 1 for the crate, 3 for dependencies;
- keep `target/` on an SSD; if rebuilds are slow, exclude `native/target` from Defender's
  real-time scans.

Optional accelerators go only in your own `~/.cargo/config.toml`, never in the repository,
where they would break the build for anyone without the tools:

```toml
[build]
rustc-wrapper = "sccache"

[target.x86_64-pc-windows-msvc]
rustflags = ["-C", "linker=lld-link"]  # needs LLVM with lld-link.exe in PATH
```

Install with `cargo install sccache --locked`; for LLVM use the official Windows package
and add `C:\Program Files\LLVM\bin` to PATH.

To measure the real bottlenecks before optimising, `cargo build --timings` from `native/`
writes `native/target/cargo-timing.html`.

## Executable and writable files

- `cargo build --release --locked` produces `native/target/release/geonexus-native.exe`.
- Release profile (#112): `lto = "thin"` and `codegen-units = 1`.
  Measured on 2026-12-30: Ryzen 5 9600X, clean builds with 4 jobs, FPS in `--bench map-war`
  (three alternated runs, median of the medians):

  | Build | EXE | Time | Median | p95 |
  |---|---|---|---|---|
  | before | 214.8 MB | 524 s | 6.8 ms | 9.4 ms |
  | Bevy without default features | 203.6 MB | 498 s | 6.5 ms | 9.2 ms |
  | plus LTO and one codegen unit | 188.9 MB | 551 s | 6.3 ms | 8.7 ms |

- No `strip`: on Windows the symbols are in `geonexus_native.pdb`, not in the EXE. The
  release publishes only the EXE.
- The release EXE is self-contained: embedded assets, no `assets` folder needed.
- Runtime paths:
  - debug: `native/saves/`, `native/_userdata/`;
  - release: `saves/` and `_userdata/` next to the EXE (portable). Extract the EXE to a
    writable folder.
- Nothing in `native/target/` is committed (already in `.gitignore`).

## GitHub Actions CI

### `.github/workflows/native.yml` — Native Rust

Triggers: pushes to `main` and pull requests touching `native/**`, the toolchain,
`deny.toml`, the workflows and actions (including `native-release.yml`), agent manifests,
skills and rules; plus `workflow_dispatch`. On a PR a new push cancels the previous run;
on `main` every commit keeps its own, because the release reuses its result.

The CI toolchain is pinned to `1.99.1`, matching `rust-toolchain.toml`. Never use
`@stable`: it would install the latest stable instead of the pinned version. If you update
`rust-toolchain.toml`, also update `.github/actions/rust-setup/action.yml` and the
`format` job in `native.yml`. The `rust-setup` action is the single setup for the Windows
jobs: toolchain, `sccache`, `lld-link` (MSVC `link.exe` if the runner lacks it) and the
dependency cache. Only `main` saves the cache; PRs and tags read it.

The gates run in parallel, one job each: the total time is that of the slowest.

| Job | Runner | What it does |
|---|---|---|
| `Format` | ubuntu-latest | `cargo fmt --check` |
| `Clippy` | windows-latest | `cargo clippy --locked --all-targets -- -D warnings` |
| `Tests` | windows-latest | Compiles the tests once, then one step per area: HUD, UI, map/globe/3D, game loop and economy, domestic politics, war and diplomacy, saves, audio and everything else |
| `Release build` | windows-latest | `cargo build --release --locked` |
| `msrv` | windows-latest | `cargo +1.97.1 check --locked`: the oldest Rust declared in `native/Cargo.toml` |
| `deny` | ubuntu-latest | `cargo deny` (`EmbarkStudios/cargo-deny-action@v2`, manifest `native/Cargo.toml`, no `--all-features`, as in `deny.toml`): advisories, bans, licenses, sources |
| `agent-assets` | ubuntu-latest | `python3 scripts/validate-agent-assets.py`: `.agents/*.json` manifests, `SKILL.md` and rule frontmatter |

Test areas are steps, not jobs, because there is a single crate: compiling it takes
minutes, running every test about half a minute. The filters are the `TESTS_*` variables
in `native.yml`; a module that is not listed falls into the last step, so no test is left
out.

### `.github/workflows/native-release.yml` — Native Release

Triggers: `v*` tags and `workflow_dispatch` (build only, nothing published). Runs are
never cancelled halfway (`concurrency`, `cancel-in-progress: false`). The gates are not
repeated.

1. `Main CI is green`: the tag must be `v<version in native/Cargo.toml>` and the
   `Native Rust` run on `main` for that same commit must be green. If it is in progress,
   the job waits; if it is red, cancelled or missing, the release stops. In that case
   rerun the `main` run first, then the failed release jobs.
2. `Build`, next to the check: compiles `native/target/release/geonexus-native.exe` with
   `--locked` and uploads it as the `GeoNexus` artefact (kept for 14 days).
3. `Publish`, only if both are green: publishes `GeoNexus-v<version>.exe` to the GitHub
   Release `GeoNexus v<version>`, creating it if missing or updating the asset otherwise.
   Release notes live in `docs/release-notes/<tag>.md`, written before tagging; without
   the file, GitHub's generated notes are used.

### Retired workflow

`build-windows.yml` (Electron/TypeScript) was removed on 2026-12-24. Releases now go
through the native pipeline.

## Automated dependency updates

- `.github/dependabot.yml`: Cargo in `/native` weekly (minor/patch and major groups kept
  apart, limit 5 PRs), GitHub Actions monthly; no npm.
- `deny.toml`: licence policy (SPDX allowlist), RustSec advisories, crates.io as the only
  source, wildcards forbidden, duplicates reported.
- Details and criteria in [DEPENDENCIES.md](DEPENDENCIES.md).

## Benchmark

```powershell
cargo build --release --locked
target/release/geonexus-native.exe --bench map-war > map-war.json
```

It opens a 1600×900 window on the second monitor, if there is one, loads for 10 seconds,
measures for 30 and exits after writing the JSON to stdout. An unknown scene exits with
code 2.

| Scene | What it shows | Speed |
|---|---|---|
| `globe-political` | Full turn around the political globe | 1x |
| `globe-satellite` | Same path in the satellite view | 1x |
| `map-war` | Map on the Ukrainian front | 1x |
| `map-front`, `globe-front` | Ukrainian front moving 2 points per second up to 90 | 1x |
| `map-8x` | Map over Europe and the Middle East, with one month end | 8x |

- Fixed: Russia in government, seed 2026, camera path, high quality, muted audio, no FPS
  cap. Saved settings are neither read nor written.
- `frame_ms` and `entities` come from Bevy's diagnostics; `tick_ms` is the wall time of
  each simulated day. Percentiles use the nearest rank.
- The number of frames changes between runs: the duration is what stays fixed.
- To compare two builds, alternate them, repeat at least three times and report the
  spread. First measurement:
  [research/2026-12-30-bench-reference.md](../research/2026-12-30-bench-reference.md).

To see which systems are expensive, the [Tracy](https://github.com/wolfpld/tracy) viewer
(external, installed separately) connects to a build with the `tracy` feature:

```powershell
cargo run --release --features tracy -- --bench map-war
```

The feature is off by default and is not part of the distributed executable.

## Manual checks and smoke test

There is no automated smoke test for the native UI. After changes to UI, map, globe, audio
or saves:

1. run `cargo run` (or the release EXE);
2. check start screen → start simulation → tabs/panels → map/globe;
3. save and load a slot, and look at `saves/` and `_userdata/`;
4. if the change is visible, save a screenshot in `docs/` and mention it in the PR.

Visual and audio checks, and the "done" statement, belong to the approver.

## Troubleshooting

- **The toolchain does not start**: run `rustup show` in the repository; it must report
  `1.99.1` because of `rust-toolchain.toml`.
- **`cargo deny` not found**: it is a development tool; install it with
  `cargo install cargo-deny --locked` or use the prebuilt binary from the
  EmbarkStudios/cargo-deny release.
- **Saves in an unexpected place**: in debug they are in `native/saves/`, in release next
  to the EXE; the label in the Save/Load window shows the real path.
- **Slow first build**: Bevy compiles many crates; use `Swatinem/rust-cache` in CI and
  `cargo run --features dev` locally.
