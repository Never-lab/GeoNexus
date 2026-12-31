# Dipendenze e supply chain

**Italiano** · [English](en/DEPENDENCIES.md)

## Dipendenze Cargo dirette (`native/Cargo.toml`)

Verifica su crates.io il 2026-12-24: **tutte sono già alla latest stable**, quindi
non ci sono bump da fare in questo giro.

| Crate | Versione | Licenza | Uso nel progetto | Repo |
|---|---|---|---|---|
| `bevy` (solo `3d`, `audio`, `bevy_anti_alias`) | 0.20.1 | MIT OR Apache-2.0 | ECS, rendering wgpu, finestra, asset, audio | https://github.com/bevyengine/bevy |
| `bevy_egui` | 0.43.2 | MIT | Integrazione egui 0.36 in Bevy 0.20 | https://github.com/vladbat00/bevy_egui |
| `geo` | 0.34.0 | MIT OR Apache-2.0 | Geometria poligoni (earcut, triangolazione) | https://github.com/georust/geo |
| `geojson` | 1.0.0 | MIT/Apache-2.0 | Parsing confini 50m embedded | https://github.com/georust/geojson |
| `serde` (derive) | 1.0.230 | MIT OR Apache-2.0 | Serializzazione salvataggi/stato | https://github.com/serde-rs/serde |
| `serde_json` (feature `float_roundtrip`) | 1.0.157 | MIT OR Apache-2.0 | JSON mondo, salvataggi, impostazioni | https://github.com/serde-rs/json |

Note:

- `bevy` e `bevy_egui` sono accoppiati: la tabella di compatibilità di `bevy_egui`
  indica Bevy 0.20 ↔ `bevy_egui` 0.43. Non aggiornare uno senza l'altro.
- `native/Cargo.lock` è committato e le build CI usano `--locked` dove serve.
- `serde_json/float_roundtrip` (#103): rilegge ogni decimale identico a quello scritto, così
  un salvataggio ricaricato è uguale all'originale. Nessuna crate in più.
- `bevy` è senza feature di default (#112): i plugin 2D e UI non si registrano più, perché
  l'interfaccia è egui. `bevy_ui`, `bevy_ui_render` e `bevy_sprite_render` restano compilati:
  li chiede `bevy_egui`. Esce solo `bevy_ui_widgets`.
- `bevy/dynamic_linking` è solo dietro feature `dev` per i rebuild locali.
- `bevy/trace_tracy` è solo dietro la feature `tracy`, spenta di default (#111). Aggiunge
  a `Cargo.lock` `tracing-tracy`, `tracy-client`, `tracy-client-sys`, `tracing-error` e
  `profiling-procmacros` (MIT o Apache-2.0, il client C++ BSD-3-Clause), che non entrano
  nella build normale né nell'elenco delle licenze distribuite.
- `cargo-deny` richiede `[licenses.private] ignore = true` per il crate privato
  `geonexus-native` (`publish = false`).

## Tooling di repository (non dipendenze runtime)

| Strumento | Versione/azione | Ruolo |
|---|---|---|
| `rust-toolchain.toml` | 1.99.1 (rustfmt, clippy) | Toolchain di lavoro; MSRV crate 1.97.1, controllata dal job `msrv` |
| `cargo-deny` / `EmbarkStudios/cargo-deny-action@v2` | policy in `deny.toml`; action v2 (ultima 2.1.5) | Advisory RustSec, licenze SPDX, ban, sorgenti |
| Dependabot | `.github/dependabot.yml` | PR settimanali Cargo (gruppi minor/patch e major), mensili GitHub Actions |
| `cargo test` / fmt / clippy | CI `native.yml` | Gate bloccanti |
| `scripts/validate-agent-assets.py` | stdlib Python | Controllo manifest/frontmatter agenti in CI |

Scelta bot: **Dependabot** (nativo GitHub, zero infrastruttura). Renovate resta
un'alternativa documentata ma non configurata. Le PR del bot non vanno mergiate in
automatico: passano dai gate e, se cambiano una major di Bevy/egui, richiedono
verifica di compatibilità e ok esplicito.

Nessun bot npm: `package.json`/`package-lock.json` sono stati rimossi con il legacy
([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## `deny.toml` — policy

- **advisories**: deny (nessuna eccezione al 2026-12-24).
- **licenses**: allowlist SPDX: MIT, MIT-0, Apache-2.0, Apache-2.0 WITH
  LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0,
  Unicode-DFS-2016, MPL-2.0, CC0-1.0, BSL-1.0, OFL-1.1, Ubuntu-font-1.0;
  crate privato ignorato.
- **bans**: wildcard vietate, versioni multiple segnalate (warn).
- **sources**: solo crates.io, nessun git esterno.

Esito locale 2026-12-24 (`cargo-deny 0.22.3`, da `native/`):
`advisories ok, bans ok, licenses ok, sources ok` (exit 0).

## Note di licenza distribuite

I testi delle licenze delle crate sono inclusi nell'eseguibile (scheda `Crediti`).
Dopo ogni modifica a `Cargo.lock`, da `native/`:

```powershell
python tools/generate_third_party_licenses.py
```

I generatori di immagini `tools/generate_portraits.py` e `tools/generate_scenes.py`
sono strumenti di sviluppo e non entrano nel gioco. Usano Pillow; le scene anche
Edge/Chrome, i ritratti la crate locale `tools/portrait_studio` (zero dipendenze,
fuori da `native/Cargo.toml`).

Fiumi e laghi vengono da Natural Earth 1:10m 5.0.0 (`ne_10m_rivers_lake_centerlines`,
`ne_10m_lakes`), [pubblico dominio](https://www.naturalearthdata.com/about/terms-of-use/).
`tools/build_rivers.py` usa solo la libreria standard di Python, accetta soltanto gli archivi
con l'impronta SHA-256 attesa e riscrive `assets/rivers_lakes.bin`. Da `native/`:

```powershell
python -I tools/build_rivers.py <ne_10m_rivers_lake_centerlines.zip> <ne_10m_lakes.zip>
```

## Politica per nuove dipendenze

Prima di aggiungere una crate o uno strumento che entra nel repo:

1. scrivere scopo e alternativa più semplice (spesso basta codice già presente);
2. verificare licenza compatibile con l'allowlist e supporto **Bevy 0.20** (per
   crate Bevy) o toolchain 1.99.1;
3. controllare repo GitHub: ultimo push, issue manutenzione/archivio, releases;
4. stimare peso build/dimensione binario e feature abilitate (minime);
5. aggiungere una riga in questo documento o nel report `docs/research/`;
6. ottenere ok esplicito prima di toccare `native/Cargo.toml`.

## Ricerca ecosistema

Il report [research/2026-12-24-ecosystem-tools.md](research/2026-12-24-ecosystem-tools.md)
raccoglie le candidate valutate (debug/grafica/tooling) con repo GitHub, licenza,
compatibilità Bevy 0.20 e verdetto. Stato al 2026-12-24: nessuna adozione
automatica; solo `cargo-deny` è attivo in CI perché tool di repository.
