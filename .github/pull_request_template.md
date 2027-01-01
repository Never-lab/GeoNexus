## Cosa cambia

<!-- Una frase sul risultato per il giocatore/agente. -->

## Issue

<!-- `Closes #n` per ogni issue con tutti i criteri verificati (ripeti la parola: `Closes #n, closes #m`).
     `Refs #n` per quelle parziali, scrivendo cosa manca. -->

## Tipo

- [ ] `feat` — nuova funzione di gioco/strumento
- [ ] `fix` — correzione
- [ ] `docs` — solo documentazione/skill/regole
- [ ] `chore` — build, CI, dipendenze, repository

## Verifica

- [ ] `cargo fmt --check` (in `native/`)
- [ ] `cargo clippy --all-targets -- -D warnings` (in `native/`)
- [ ] Test impattati lanciati (in `native/`, `cargo test -- <prefissi>`): comandi ed esito
- [ ] Batteria completa: su GitHub (CI `native.yml`), non in locale
- [ ] Test/esito runtime allegato se tocca UI, mappa, audio o risparmi (screenshot in `docs/`)

## Performance (per sistemi per frame, tick, save/load, asset, shader o build)

- [ ] Conforme a `docs/rules/performance.md`: niente lavoro invisibile, asset per frame o copie ingiustificate
- [ ] Prima/dopo allegati con build, hardware, scenario e percentili; RAM/VRAM incluse se pertinenti
- [ ] Se una misura manca: `skipped: ___ , add when ___` (nessun miglioramento dichiarato senza dati)

## Regole GeoNexus

- [ ] Solo lavoro sul motore Rust in `native/`; nessun file `src/`, `electron/` o npm toccato (TypeScript congelato)
- [ ] Porting web: concetto registrato nel track di migrazione + test Rust
- [ ] `docs/STATUS.md` / `docs/TRACK-MIGRAZIONE-NATIVA.md` aggiornati se cambia lo stato
- [ ] Nessuna nuova dipendenza senza ok esplicito e riga in `docs/DEPENDENCIES.md`
- [ ] La dichiarazione "fatto" e la verifica visiva restano a chi approva
