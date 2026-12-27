# AGENTS.md — GeoNexus (regole sempre attive)

Valide per ogni agente (OpenCode, Antigravity, Claude, altri). In caso di conflitto
con regole personali, vince questo file per il lavoro sul repo. Documentazione e
dettagli: `docs/README.md`.

## Progetto

GeoNexus 2026 è un simulatore geopolitico, economico ed energetico in **Rust**:
Bevy 0.20.1 + bevy_egui 0.43.2 (egui 0.36) in `native/`. Non c'è server: lo stato
vive nel processo, si salva in JSON e avanza con un clock giornaliero.

## Regole non negoziabili (MUST / MUST NOT)

1. **MUST** lavorare solo sul motore Rust in `native/`.
2. **MUST NOT** modificare il TypeScript congelato: `src/`, `electron/`,
   `package.json`, `package-lock.json`, `vite.config.ts`, `tsconfig.json`,
   `index.html`, `scripts/*.mjs`/`*.ps1` legacy. Nessun npm install/update/fix.
   Il TypeScript si legge solo come riferimento storico 1-1.
3. **MUST** eseguire e riportare i gate prima di dire che una modifica è pronta:
   in `native/` → `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`. Se tocchi dipendenze/config: anche `cargo deny check`.
4. **MUST** aggiornare `docs/STATUS.md` quando cambia lo stato e, per un porting dal
   web, la riga corrispondente in `docs/TRACK-MIGRAZIONE-NATIVA.md` (concetto web →
   comportamento → implementazione nativa → test → stato).
5. **MUST NOT** aggiungere o aggiornare dipendenze in `native/Cargo.toml` senza ok
   esplicito e senza una riga in `docs/DEPENDENCIES.md`/`docs/research/`.
   `Cargo.lock` è committato; Bevy e bevy_egui si aggiornano insieme.
6. **MUST NOT** fare commit, push, PR, tag o release senza richiesta esplicita.
   Niente `Co-authored-by: Cursor` o trailer non richiesti.
7. **MUST NOT** dichiarare "fatto", "verificato a vista" o "testato a schermo"
   al posto di chi ha eseguito il lavoro: ciò che non è stato eseguito in
   sessione non è verificato.
   Build verde ≠ testato. La verifica visiva/uditiva è manuale.
8. **MUST** rispondere in italiano; codice, nomi file, commit e PR in
   inglese. UI e documentazione in italiano.
9. **MUST NOT** committare `native/target/`, `saves/`, `_userdata/`, `_cache/`,
   `release/`, `dist/`, `node_modules/`, segreti o `.env`.
10. **MUST** cambiare poco e in modo veritiero: niente refactor fuori perimetro,
    niente dati inventati, niente claim senza fonte o comando reale.
11. **MUST** a fine sessione: chiudi le liste di lavoro aperte in `claude-mem`
    (`work_state_write` con `status: done` per i task completati e allega i
    `work_product` con link ai PR/file prodotti). Se il task ha insegnato
    qualcosa di non ovvio sul progetto, scrivi una nota in
    `docs/apprendimenti/YYYY-MM-DD-<tema>.md` (solo locale, non committare,
    non pushare).

## Comandi rapidi (da `native/`)

```powershell
cargo run
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --locked
```

Validazione risorse agenti (dalla radice): `python scripts/validate-agent-assets.py`.

## Skill e regole

- Skill operative: `docs/skills/<nome>/SKILL.md` (indice: `docs/AGENT-SETUP.md`).
  Usa `rust-native-dev` per lo sviluppo Rust, `port-web-to-native` per i porting,
  `visual-qa` per la verifica a schermo, `docs-keeper` per la documentazione,
  `dependency-radar` per valutare crate/repo, `issue-pr-flow` per issue/PR.
- Regole con trigger Antigravity: `docs/rules/*.md`, caricate via
  `.agents/rules.json`. Non violarle e non duplicarle altrove.
  - `docs/rules/illustrazioni-arte.md`: direzione artistica unica per tutte le
    illustrazioni, banner e loghi (stile War Room 2026, palette da `theme.rs`,
    gestione unica via `artwork.rs`). Vincolante su `native/assets/art_rgba/`
    e `native/src/artwork.rs`.
- Manifest: `.agents/skills.json`, `.agents/rules.json`.

## File chiave

| Cosa | File |
|---|---|
| Stato attuale | `docs/STATUS.md` |
| Direzione artistica | `docs/ART-DIRECTION.md` |
| Architettura | `docs/ARCHITECTURE.md` |
| Build/CI/release | `docs/BUILD.md` |
| Regole di contribuzione | `docs/CONTRIBUTING.md` |
| Dipendenze e ricerca | `docs/DEPENDENCIES.md`, `docs/research/` |
| Legacy congelato | `docs/LEGACY-TYPESCRIPT.md` |
| Track porting | `docs/TRACK-MIGRAZIONE-NATIVA.md` |
| Setup Antigravity | `docs/AGENT-SETUP.md` |
