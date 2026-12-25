## Cosa cambia

<!-- Una frase sul risultato per il giocatore/agente. -->

## Tipo

- [ ] `feat` — nuova funzione di gioco/strumento
- [ ] `fix` — correzione
- [ ] `docs` — solo documentazione/skill/regole
- [ ] `chore` — build, CI, dipendenze, repository

## Verifica

- [ ] `cargo fmt --check` (in `native/`)
- [ ] `cargo clippy --all-targets -- -D warnings` (in `native/`)
- [ ] `cargo test` (in `native/`) — risultato: `___ passed, ___ failed`
- [ ] Test/esito runtime allegato se tocca UI, mappa, audio o risparmi (screenshot in `docs/`)

## Regole GeoNexus

- [ ] Solo lavoro sul motore Rust in `native/`; nessun file `src/`, `electron/` o npm toccato (TypeScript congelato)
- [ ] Porting web: concetto registrato nel track di migrazione + test Rust
- [ ] `docs/STATUS.md` / `docs/TRACK-MIGRAZIONE-NATIVA.md` aggiornati se cambia lo stato
- [ ] Nessuna nuova dipendenza senza ok esplicito e riga in `docs/DEPENDENCIES.md`
- [ ] La dichiarazione "fatto" e la verifica visiva restano a chi approva
