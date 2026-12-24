---
name: dependency-radar
description: "Evaluate Cargo crates, tools and GitHub repositories for GeoNexus (license, Bevy 0.20/egui 0.36 compatibility, maintenance, cost) and record the verdict in docs/DEPENDENCIES.md or docs/research/. Use before adding or updating dependencies."
---

# Radar dipendenze e strumenti

## Quando usarla

Prima di proporre o aggiungere una crate/strumento, o quando Dependabot apre una PR
su Cargo/GitHub Actions.

## Procedura

1. Definire il bisogno e l'alternativa senza dipendenza (spesso basta il codice o
   una feature Bevy già presente).
2. Per una crate candidata raccogliere con fonte e data:
   - crates.io: ultima versione, licenza, ultimo aggiornamento
     (`https://crates.io/api/v1/crates/<nome>`);
   - dipendenze Bevy/egui (`https://crates.io/api/v1/crates/<nome>/<ver>/dependencies`):
     deve supportare **Bevy 0.20.1** e **bevy_egui 0.43.2 / egui 0.36**;
   - GitHub: repo, stelle, ultimo push, archivio/manutenzione;
   - peso: feature minime, impatto build/dimensione EXE, eventuali rischi.
3. Scrivere una riga/tabella in `docs/research/AAAA-MM-GG-<tema>.md` e, se adottata,
   in `docs/DEPENDENCIES.md`; verdetto: adottare ora / valutare dopo / scartare con
   motivo.
4. Per aggiornamenti:
   - Cargo: non aggiornare Bevy e bevy_egui separatamente; aggiorna `Cargo.lock` con
     Cargo, poi `cargo deny check` e gate Rust completi;
   - major: verifica changelog/migrazione e compatibilità; niente merge automatico.
5. `deny.toml` permette solo licenze in allowlist e solo crates.io; wildcard vietate.

## Regole

- Nessuna modifica a `native/Cargo.toml` senza ok esplicito di Nicholas.
- Nessun bus npm: il legacy TypeScript è congelato.
- Non dichiarare "adottato" senza CI/test verdi e senza la riga in docs.
