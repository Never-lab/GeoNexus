---
name: rust-native-dev
description: "Build, test, lint and navigate the GeoNexus native Rust engine (Bevy 0.20 + egui 0.36 in native/). Use when developing, debugging or verifying Rust code in this repository."
---

# Sviluppo motore Rust nativo

## Quando usarla

Qualsiasi modifica a `native/`: simulazione, economia, politica, diplomazia, guerra,
mappa/globo, UI egui, audio, salvataggi, test, CI Rust.

## Checklist rapida

1. Leggi `AGENTS.md` e `docs/STATUS.md`; per l'architettura `docs/ARCHITECTURE.md`.
2. Lavora solo in `native/`. Non toccare `src/`, `electron/` o file npm (congelati).
3. Modifica minima e mirata; niente refactor fuori perimetro.
4. Da `native/` esegui e riporta:
   - `cargo fmt --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test -- <prefissi>` con i soli test impattati (vedi AGENTS.md, «Test: locale e GitHub»); la batteria completa gira su GitHub
   - se tocchi release/dipendenze: `cargo build --release --locked` e `cargo deny check`.
5. Se cambia lo stato aggiorna `docs/STATUS.md` (e il track se è un porting).

## Comandi utili

```powershell
cd native
cargo check
cargo test <filtro> -- --nocapture
cargo run
cargo run --features dev   # dynamic linking, rebuild più rapidi
cargo build --release --locked
```

## Mappa moduli (sintesi)

- Ingresso: `main.rs` (plugin Bevy, finestra, tema). Clock/tempo: `game.rs`.
- Mondo/economia: `economy.rs` (`advance_world`, `NationEconomy`, `GlobalMarket`,
  `ClimateState`), `blocs.rs`, `events.rs`, `news.rs`.
- Politica: `politics.rs`, `laws.rs`, `cabinet.rs`, `mandate.rs`, `campaign.rs`,
  `politicians.rs`, `politician_pools.rs`, `portraits.rs`.
- Estero/guerra: `diplomacy.rs`, `foreign.rs`, `intel.rs`, `war.rs`.
- Geo/rendering: `countries.rs`, `map.rs`, `globe.rs`, `camera.rs`, `picking.rs`,
  `view.rs`, `sea.rs`, `ships.rs`, `planes.rs`, `routes.rs`, `icon_mesh.rs`,
  `shaders/atmosphere.wgsl`.
- UI/media/save: `ui.rs` (shell monolite), `theme.rs`, `modals.rs`, `overlay.rs`,
  `icons.rs`, `audio.rs`, `settings.rs`, `save.rs`.

## Trappole note

- Bevy 0.20 ↔ `bevy_egui` 0.43 ↔ egui 0.36: non aggiornare uno senza l'altro.
- `ui.rs` disegna HUD, dock, rail, drawer e ticker su una `Ui` di sfondo: i rect
  vanno registrati in `ShellPointerBlock` (`picking.rs`), altrimenti i click passano
  alla mappa; vedi `docs/apprendimenti/` (locale) o i test `picking`.
- Non creare materiali/mesh per frame; il recolor usa `NationPaint`/`Changed<NationEconomy>`.
- Asset mondo/province/confini/ritratti sono embedded (`include_str!`/`include_bytes!`):
  l'EXE release non legge `native/assets` a runtime.
- Percorsi scrivibili: `save::runtime_base_dir()` (debug = cartella crate, release =
  cartella EXE).
- `audio.rs` e `settings.rs` devono degradare senza panico se manca un device audio.
- Alcuni test usano stato globale (`player_iso`, `OnceLock`): se un test fallisce solo
  in parallelo, riprovalo da solo con `cargo test <nome> -- --nocapture` e verifica
  se dipende da ordine/statici; non mascherare il fallimento.
- Nessun test automatico di rendering/audio: la verifica a schermo è manuale.

## Regole

- Non dichiarare "fatto": solo chi approva. Riporta comandi + esito reale.
- Niente commit/push/PR senza richiesta esplicita.
