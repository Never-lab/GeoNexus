# GeoNexus 2026 — Simulatore Geopolitico Globale

**Italiano** · [English](README.en.md)

Simulatore geopolitico, economico, energetico e parlamentare ambientato nel 2026,
con **mappa strategica piana** e **globo 3D cartografico**
selezionabili. Il motore attuale è un'app desktop **Rust** (Bevy 0.20.1 + egui
0.43.2/bevy_egui) in `native/`. Il vecchio frontend TypeScript è stato rimosso il
2026-12-27 e resta solo nella storia git.

## Stato in breve

- 173 stati sovrani del mondo 2026, simulazione giornaliera con chiusura mensile
  (economia, energia, clima, politica, leggi, gabinetto, diplomazia, intelligence,
  guerra, eventi).
- Blocchi di porting 1-5 implementati; **verifica visiva e uditiva in attesa**.
- Ultima release pubblicata: `v1.9.0` (2026-12-31); sprint `v1.10.0` in lavorazione.
- Asset (mondo, province, confini, ritratti, modelli 3D, shader) inclusi nel binario: l'EXE
  release è autonomo.
- Dettaglio completo: [docs/STATUS.md](docs/STATUS.md) · indice documentazione:
  [docs/README.md](docs/README.md).

## Avvio da sorgente (Windows, Rust)

Serve [rustup](https://rustup.rs/) con la toolchain indicata da `rust-toolchain.toml`
(1.99.1, installata automaticamente). Node/npm non servono.

```powershell
cd native
cargo run
```

Per l'EXE standalone:

```powershell
cd native
cargo build --release --locked
# output: native/target/release/geonexus-native.exe
```

In sviluppo salvataggi e impostazioni stanno in `native/saves/` e
`native/_userdata/`; nell'EXE release stanno in `saves/` e `_userdata/` accanto
all'eseguibile (portable).

## Verifiche

```powershell
cd native
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test -- <prefissi>   # solo i test impattati: vedi AGENTS.md
```

Altri comandi (cargo-deny, validazione skill agenti, CI, release) in
[docs/BUILD.md](docs/BUILD.md).

## Agenti (OpenCode, Antigravity, Claude)

- Regole sempre attive: [AGENTS.md](AGENTS.md)
- Skill operative: [docs/skills/](docs/skills/) (caricate da Antigravity tramite
  `.agents/skills.json`)
- Regole con trigger: [docs/rules/](docs/rules/)
- Guida per il collega su Antigravity: [docs/AGENT-SETUP.md](docs/AGENT-SETUP.md)

## Documentazione e regole

- [Stato attuale](docs/STATUS.md) · [Architettura](docs/ARCHITECTURE.md) ·
  [Build/CI/release](docs/BUILD.md) · [Come contribuire](docs/CONTRIBUTING.md)
- [Dipendenze](docs/DEPENDENCIES.md) · [Roadmap](docs/ROADMAP.md) ·
  [Track migrazione](docs/TRACK-MIGRAZIONE-NATIVA.md) · [Crediti e AI](CREDITS.md)
- [Legacy TypeScript](docs/LEGACY-TYPESCRIPT.md): rimosso, come consultarlo.
- Documentazione in inglese: [docs/en/](docs/en/README.md). Fa fede l'italiano.

## Vecchio stack (solo storico)

I file in `src/`, `electron/`, `package.json` e simili non sono più nel repository
(commit `20ecc39`). Non vanno reintrodotti senza ok esplicito. Per leggerli:
[docs/LEGACY-TYPESCRIPT.md](docs/LEGACY-TYPESCRIPT.md).
