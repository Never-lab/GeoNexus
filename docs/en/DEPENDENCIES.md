# Dependencies and supply chain

[Italiano](../DEPENDENCIES.md) · **English**

## Direct Cargo dependencies (`native/Cargo.toml`)

Checked on crates.io on 2026-12-24: **all were at the latest stable version**.

| Crate | Version | Licence | Used for | Repository |
|---|---|---|---|---|
| `bevy` (only `3d`, `audio`, `bevy_anti_alias`) | 0.20.1 | MIT OR Apache-2.0 | ECS, wgpu rendering, window, assets, audio | https://github.com/bevyengine/bevy |
| `bevy_egui` | 0.43.2 | MIT | egui 0.36 integration in Bevy 0.20 | https://github.com/vladbat00/bevy_egui |
| `geo` | 0.34.0 | MIT OR Apache-2.0 | Polygon geometry (earcut, triangulation) | https://github.com/georust/geo |
| `geojson` | 1.0.0 | MIT/Apache-2.0 | Parsing the embedded 50m borders | https://github.com/georust/geojson |
| `serde` (derive) | 1.0.230 | MIT OR Apache-2.0 | Serialising saves and state | https://github.com/serde-rs/serde |
| `serde_json` (feature `float_roundtrip`) | 1.0.157 | MIT OR Apache-2.0 | World JSON, saves, settings | https://github.com/serde-rs/json |

Notes:

- `bevy` and `bevy_egui` go together: the `bevy_egui` compatibility table pairs Bevy 0.20
  with `bevy_egui` 0.43. Never update one without the other.
- `native/Cargo.lock` is committed and CI builds use `--locked` where needed.
- `serde_json/float_roundtrip` (#103): reads back every decimal exactly as written, so a
  loaded save equals the original. No extra crate.
- `bevy` has no default features (#112): the 2D and UI plugins are no longer registered,
  because the interface is egui. `bevy_ui`, `bevy_ui_render` and `bevy_sprite_render` are
  still compiled: `bevy_egui` asks for them. Only `bevy_ui_widgets` goes away.
- `bevy/dynamic_linking` is available only behind the `dev` feature, for local rebuilds.
- `bevy/trace_tracy` is available only behind the `tracy` feature, off by default (#111).
  It adds `tracing-tracy`, `tracy-client`, `tracy-client-sys`, `tracing-error` and
  `profiling-procmacros` to `Cargo.lock` (MIT or Apache-2.0, the C++ client BSD-3-Clause);
  they are not part of the normal build nor of the distributed licence list.
- `cargo-deny` needs `[licenses.private] ignore = true` for the private crate
  `geonexus-native` (`publish = false`).

## Repository tooling (not runtime dependencies)

| Tool | Version/action | Role |
|---|---|---|
| `rust-toolchain.toml` | 1.99.1 (rustfmt, clippy) | Working toolchain; crate MSRV 1.97.1, checked by the `msrv` job |
| `cargo-deny` / `EmbarkStudios/cargo-deny-action@v2` | policy in `deny.toml` | RustSec advisories, SPDX licences, bans, sources |
| Dependabot | `.github/dependabot.yml` | Weekly Cargo PRs (minor/patch and major groups), monthly GitHub Actions PRs |
| `cargo test` / fmt / clippy | CI `native.yml` | Blocking gates |
| `scripts/validate-agent-assets.py` | Python stdlib | Checks agent manifests and frontmatter in CI |

The bot is **Dependabot** (built into GitHub, no infrastructure). Renovate remains a
documented alternative, not configured. Bot PRs are not merged automatically: they go
through the gates and, for a major Bevy/egui bump, need a compatibility check and explicit
approval.

There is no npm bot: `package.json` and `package-lock.json` were removed with the legacy
stack ([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## `deny.toml` policy

- **advisories**: deny (no exceptions as of 2026-12-24).
- **licenses**: SPDX allowlist: MIT, MIT-0, Apache-2.0, Apache-2.0 WITH LLVM-exception,
  BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0, Unicode-DFS-2016, MPL-2.0, CC0-1.0,
  BSL-1.0, OFL-1.1, Ubuntu-font-1.0; the private crate is ignored.
- **bans**: wildcards forbidden, multiple versions reported (warn).
- **sources**: crates.io only, no external git sources.

Local result on 2026-12-24 (`cargo-deny 0.22.3`, from `native/`):
`advisories ok, bans ok, licenses ok, sources ok` (exit 0).

## Distributed licence notices

The crates' licence texts are included in the executable (`Crediti` tab). After every
change to `Cargo.lock`, from `native/`:

```powershell
python tools/generate_third_party_licenses.py
```

The image generators `tools/generate_portraits.py` and `tools/generate_scenes.py` are
development tools and do not ship with the game. They use Pillow; the scenes also need
Edge/Chrome, the portraits the local crate `tools/portrait_studio` (zero dependencies,
outside `native/Cargo.toml`).

Rivers and lakes come from Natural Earth 1:10m 5.0.0 (`ne_10m_rivers_lake_centerlines`,
`ne_10m_lakes`), [public domain](https://www.naturalearthdata.com/about/terms-of-use/).
`tools/build_rivers.py` uses only the Python standard library, accepts only the archives with
the expected SHA-256 and rewrites `assets/rivers_lakes.bin`. From `native/`:

```powershell
python -I tools/build_rivers.py <ne_10m_rivers_lake_centerlines.zip> <ne_10m_lakes.zip>
```

## Policy for new dependencies

Before adding a crate or a tool that enters the repository:

1. write down its purpose and the simplest alternative (often existing code is enough);
2. check that the licence fits the allowlist and that it supports **Bevy 0.20** (for Bevy
   crates) or toolchain 1.99.1;
3. check the GitHub repository: last push, maintenance issues, archived state, releases;
4. estimate build cost, binary size and the minimum set of features;
5. add a row here or in a `docs/research/` report;
6. get explicit approval before touching `native/Cargo.toml`.

## Ecosystem research

The report
[research/2026-12-24-ecosystem-tools.md](../research/2026-12-24-ecosystem-tools.md)
(Italian) lists the candidates evaluated for debugging, graphics and tooling, with licence,
Bevy 0.20 compatibility and verdict. As of 2026-12-24 none was adopted automatically; only
`cargo-deny` runs in CI, as a repository tool.
