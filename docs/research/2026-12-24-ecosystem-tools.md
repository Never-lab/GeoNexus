# Ricerca ecosistema — crate, tooling e supporto grafico (2026-12-24)

Metodo: API crates.io e GitHub consultate il 2026-12-24; pagine/asset Bevy e note
della sessione grafica del 2026-12-24. Scopo: capire cosa può aiutare il motore
Rust senza aggiungere peso o rischio a caso. **Nessuna dipendenza runtime è stata
aggiunta in questo giro** (`native/Cargo.toml` e `Cargo.lock` invariati).

## 1. Dipendenze runtime già in uso

Verifica crates.io: tutte le sei dirette sono già alla latest stable (dettaglio in
[DEPENDENCIES.md](../DEPENDENCIES.md)). Nota di compatibilità: `bevy_egui` 0.43 ↔
Bevy 0.20; la coppia va aggiornata insieme.

## 2. Candidate per debug, grafica e strumenti Bevy 0.20

| Crate | Ultima | Licenza | Segnali repo | Compatibilità | Verdetto |
|---|---|---|---|---|---|
| `bevy-inspector-egui` | 0.38.0 (2026-10-17) | MIT OR Apache-2.0 | `jakobhellermann/bevy-inspector-egui`, 1661 stelle, push 2026-10-17 | Dipende da crate Bevy `^0.20`, `bevy_egui ^0.43`, `egui ^0.36` | **Candidata dev-only** (feature opzionale futura) per ispezionare risorse/entità; non aggiunta ora: va decisa con Nicholas e misurata sul peso build |
| `bevy_console` | 0.19.0 (2026-10-10) | MIT | `RichoDemus/bevy-console`, 357 stelle, push 2026-10-10 | `bevy ^0.20`, `bevy_egui ^0.43` | **Valutare dopo**: comoda per comandi debug/cheat; non necessaria ora |
| `bevy_mod_debugdump` | 0.17.0 (2026-10-17) | MIT OR Apache-2.0 | `jakobhellermann/bevy_mod_debugdump`, 343 stelle, push 2026-10-17 | Crate Bevy `^0.20` | **Bassa priorità**: solo per diagrammi di schedule/render graph |
| `iyes_perf_ui` | 0.5.0 (2025-05-20) | MIT OR Apache-2.0 | repo non risolto con il path usato; crate ferma a maggio 2025 | Richiede `bevy ^0.16` | **Scartata**: incompatibile con 0.20; il progetto ha già FPS badge/meter in `settings.rs` |
| `bevy_atmosphere` | — | — | — | Incompatibile con 0.20 (già verificato nello stato grafica 2026-12-24) | **Scartata**: atmosfera Fresnel custom già in `globe.rs` + `shaders/atmosphere.wgsl` |
| `bevy_water` | — | — | — | Esiste per 0.20 ma adattamento sfera/costo L (nota grafica 2026-12-24) | **Rimandata**: tema HOI4 piatto, non urgente |

Fonte crates.io per le versioni: `https://crates.io/api/v1/crates/<nome>`; per le
dipendenze Bevy: `https://crates.io/api/v1/crates/<nome>/<versione>/dependencies`.
Fonte repo/stelle: API GitHub `repos/<owner>/<repo>`.

## 3. Tooling di repository e qualità

| Strumento | Ultima | Licenza | Verdetto |
|---|---|---|---|
| `cargo-deny` (EmbarkStudios) | 0.22.3 (2026-12-08) | Apache-2.0 | **Adottato in CI** (action `v2`, ultima 2.1.5): advisories, licenze, ban, sorgenti. Policy `deny.toml` |
| `cargo-audit` (RustSec) | 0.23.0 (2026-11-10) | Apache-2.0 OR MIT | **Non aggiunto**: advisories già coperte da `cargo-deny`; evitare doppione |
| `cargo-nextest` | 0.9.154 (2026-12-14) | Apache-2.0 OR MIT | **Rimandato**: la suite attuale (≈255 test) gira in pochi secondi con `cargo test` |
| `typos` | 0.10.45 (2026-12-01) | MIT OR Apache-2.0 | **Candidato dopo**: spell-check su codice/doc; non prioritario ora |
| `release-plz` | 0.5.0 (2026-12-03) | MIT OR Apache-2.0 | **Scartato qui**: è pensato per pubblicare crate su registry/changelog; GeoNexus è un'app privata con release EXE via workflow dedicato |

Fonte: crates.io API e repo GitHub (`EmbarkStudios/cargo-deny`,
`rustsec/rustsec`, `nextest-rs/nextest`, `crate-ci/typos`,
`release-plz/release-plz`).

## 4. Bot dipendenze

- **Dependabot** (scelto): integrato in GitHub, `.github/dependabot.yml`, supporta
  `cargo` e `github-actions`, gruppi e limiti PR. Zero app da installare.
- **Renovate** (alternativa documentata): dashboard e più ecosistemi, ma richiede
  installare l'app/self-host. Non configurato.

## 5. Grafica e asset esterni

- Già in uso: Natural Earth / world-atlas 50m (confini filtrati a 173 ISO),
  admin-1 ricavato da Natural Earth 10m, palette HOI4, shader Fresnel custom.
- Opzione futura se si lascia il tema piatto HOI4: texture NASA Blue Marble o Solar
  System Scope (CC BY, attribuzione richiesta) per oceano/specular. Non scaricate:
  il tema attuale è piatto e non le richiede.
- Iceberg/particelle/audio esterni: non necessari; l'audio procedurale in memoria è
  già nel crate.

## 6. Sintesi decisionale

| Azione | Elementi |
|---|---|
| Adottare ora (tool repo) | `cargo-deny` in CI, Dependabot Cargo/Actions |
| Tenere in lista d'attesa (dev-only, con ok Nicholas) | `bevy-inspector-egui`, `bevy_console`, `bevy_mod_debugdump`, `typos` |
| Rimandare | `cargo-nextest`, `bevy_water`, texture fotorealistiche |
| Scartare come inutili/incompatibili | `iyes_perf_ui` (Bevy 0.16), `bevy_atmosphere` (non 0.20), `cargo-audit` (ridondante), `release-plz` (non è un crate da pubblicare) |
