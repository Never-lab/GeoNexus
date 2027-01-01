# Contributing — regole di lavoro GeoNexus

**Italiano** · [English](en/CONTRIBUTING.md)

Queste regole valgono per tutti (umani e agenti). Le regole sempre attive per gli
agenti sono in [`../AGENTS.md`](../AGENTS.md); le regole con trigger Antigravity in
`docs/rules/` e le skill in `docs/skills/`.

## Regole non negoziabili

1. **Solo motore Rust**: sviluppo, fix, refactor e nuove funzioni si fanno in
   `native/` (Rust/Bevy/egui). Il TypeScript di `src/` ed `electron/` è stato rimosso
   e non va reintrodotto ([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)): niente Node,
   niente npm.
2. **Porting 1-1**: se una funzione viene dal web, va registrata con una riga nel
   [track di migrazione](TRACK-MIGRAZIONE-NATIVA.md) (concetto web → comportamento →
   implementazione nativa → test → stato) e coperta da test Rust.
3. **Gate obbligatori** in `native/`: `cargo fmt --check`,
   `cargo clippy --all-targets -- -D warnings` e i **test impattati** dalla modifica.
   La batteria completa non si lancia in locale: gira su GitHub (regola e tabella in
   [AGENTS.md](../AGENTS.md#test-locale-e-github-vincolo)). Se tocchi
   dipendenze/config: anche `cargo deny check`. Nessuna PR senza esito riportato.
4. **Dipendenze**: nessuna nuova crate senza ok esplicito e senza una voce in
   [DEPENDENCIES.md](DEPENDENCIES.md) (scopo, licenza, compatibilità Bevy 0.20,
   manutenzione, alternativa). `Cargo.lock` resta committato.
5. **Niente commit, push, PR, tag o release senza richiesta esplicita**.
   Non aggiungere `Co-authored-by: Cursor` o altri trailer non richiesti.
6. **"Fatto" lo dichiara chi ha approvato**. Un agente riporta solo ciò che ha
   eseguito in sessione (comandi + esito); build verde ≠ testato; la
   verifica visiva/uditiva a schermo resta manuale.
7. **Lingua**: UI, documentazione e issue in italiano; codice, nomi file, commit e
   PR in inglese. I documenti elencati in [README.md](README.md) hanno una versione
   inglese in `docs/en/`, da aggiornare nella stessa PR; fa fede l'italiano.
8. **Documentazione viva**: se cambia lo stato, aggiorna [STATUS.md](STATUS.md); se
   è un porting, aggiorna il track; niente numeri o "verificato" inventati.
9. **Performance e memoria**: segui [rules/performance.md](rules/performance.md).
   Per sistemi per frame, tick, save/load, asset e shader evita lavoro invisibile e
   copie ingiustificate; allega misure prima/dopo secondo i budget e i casi previsti.

## Flusso di lavoro

1. **Issue** (italiano): usa i template in `.github/ISSUE_TEMPLATE/`. Una issue =
   un pezzo di lavoro verificabile. Le issue scritte per il vecchio stack TS vanno
   prima riadattate al nativo.
2. **Branch**: `feat/<nome>`, `fix/<nome>`, `docs/<nome>` da `main` aggiornato.
3. **Sviluppo**: modifica minima e mirata (`ponytail`), niente refactor fuori
   perimetro. Privilegia logica pura testabile fuori da Bevy dove possibile.
4. **Verifica locale**: esegui i gate e, se il cambiamento è visibile, avvia il gioco
   e allega screenshot/descrizione. Riporta il conteggio test reale.
5. **PR**: titolo in inglese con prefisso convenzionale (`feat`, `fix`, `docs`,
   `chore`); compila il template (gate, TS non toccato, track, stato docs). Il
   merge e il push li decide chi ha approvato le modifiche.
6. **Chiusura**: aggiorna `STATUS.md`/track/ADR; la dichiarazione "fatto" e la
   verifica visiva restano a chi ha approvato le modifiche.

## Dove scrivere le cose

| Cosa | Dove |
|---|---|
| Stato attuale | `docs/STATUS.md` |
| Architettura | `docs/ARCHITECTURE.md` |
| Build/CI/release | `docs/BUILD.md` |
| Dipendenze e ricerca crate | `docs/DEPENDENCIES.md`, `docs/research/` |
| Decisioni | `docs/adr/NNNN-titolo.md` |
| Porting e inventari | `docs/TRACK-MIGRAZIONE-NATIVA.md`, `docs/track/` |
| Spec grafiche | `docs/UI-NATIVE-*.md` |
| Skill agenti | `docs/skills/<nome>/SKILL.md` + `.agents/skills.json` |
| Regole agenti | `AGENTS.md`, `docs/rules/*.md` + `.agents/rules.json` |
| Versione inglese | `docs/en/` |
| Issue/PR | GitHub, template in `.github/` |

## Igiene repository

- Non committare `_cache/`, `_userdata/`, `native/target/`, `native/saves/`,
  `saves/`, `release/`, `dist/`, `node_modules/` né segreti/env.
- `native/assets/` resta la sorgente degli asset embedded; `world_2026.json` e
  `admin1.json` venivano generati da script TypeScript, ora solo nella storia git.
- I documenti datati non si cancellano: banner "STATO: storico" e indice.
