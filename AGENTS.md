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
   Questi file sono stati rimossi (`20ecc39`): non reintrodurli. Si leggono dalla
   storia git solo come riferimento 1-1 (`docs/LEGACY-TYPESCRIPT.md`).
3. **MUST** in locale: `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings`
   in `native/`, più **solo i test impattati** dalla modifica. La batteria completa
   gira **solo su GitHub**: vedi «Test: locale e GitHub». Se tocchi dipendenze/config:
   anche `cargo deny check`.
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
   inglese. UI e documentazione in italiano; `docs/en/` è la versione inglese e va
   aggiornata insieme all'originale (fa fede l'italiano).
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
12. **MUST** rispettare `docs/rules/performance.md` per sistemi per frame, tick,
    memoria, asset e I/O: niente lavoro invisibile o copie ingiustificate; ogni
    ottimizzazione performance-sensitive richiede misure prima/dopo nei casi previsti.

## Comandi rapidi (da `native/`)

```powershell
cargo run
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test -- <prefissi impattati>   # solo i test impattati, vedi sotto: mai `cargo test` senza filtro
cargo build --release --locked
```

Validazione risorse agenti (dalla radice): `python scripts/validate-agent-assets.py`.

## Test: locale e GitHub (vincolo)

Regola insormontabile, uguale per ogni agente (Claude, OpenCode, Antigravity, altri)
e per ogni persona che lavora sul repo.

- **In locale non si lancia mai la batteria completa** (`cargo test` senza filtro).
  Sono oltre 480 test: lanciarli a ogni modifica rallenta il lavoro senza aggiungere sicurezza.
- **La batteria completa gira solo su GitHub**, nel workflow `native.yml`, job Tests: su
  ogni PR che tocca `native/` e su ogni push su `main`. Non si lancia in locale «per sicurezza».
- In locale restano solo: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  (compila i test ma non li esegue) e i **test impattati** dalla modifica.

### Come trovare i test impattati

1. Elenca i file Rust cambiati rispetto alla base della PR:
   `git diff --name-only upstream/main -- native/src` (se non c'è `upstream`, usa `origin/main`).
2. Prefisso del modulo = nome del file senza `.rs`, più `::`. Esempi: `economy.rs` → `economy::`;
   `ui/hud.rs` → `ui::` (per una sottocartella conta la cartella).
3. Da `native/` lancia i prefissi in un solo comando: `cargo test -- save:: economy::`.
   Più prefissi sono supportati.
4. Se il modulo è usato da un'altra area, aggiungi i suoi prefissi dalla tabella sotto.
5. Se non sei sicuro quali test toccare, lancia tutta l'area della tabella che contiene il file.

Tabella delle aree: è la stessa divisione della CI (`TESTS_*` in `.github/workflows/native.yml`).

| Area | Prefissi |
|---|---|
| HUD | `hud` |
| Interfaccia | `ui:: theme:: overlay:: modals:: settings:: tutorial:: portraits:: flags:: icons:: news::` |
| Mappa, globo e 3D | `map:: globe:: camera:: picking:: world3d:: render_headless:: routes:: planes:: ships:: sea:: terrain:: water:: hdri:: cities:: icon_mesh:: vfx_smoke::` |
| Ciclo di gioco ed economia | `economy:: sim:: game:: events:: nexus:: rng:: steady_state_tests:: scaled_amounts_tests::` |
| Politica interna | `mandate:: politicians:: politics:: cabinet:: council:: laws:: campaign::` |
| Guerra e diplomazia | `war:: diplomacy:: foreign:: intel:: blocs:: countries::` |
| Salvataggi | `save::` |

### Nella PR e in caso di CI rossa

- Scrivi i comandi lanciati in locale e il loro esito. Se hai lanciato solo un sottoinsieme,
  dillo: non scrivere «tutti i test passano».
- Documentazione e regole senza codice Rust: nessun `cargo test` in locale.
- Se la CI su GitHub è rossa, leggi il log del job Tests e correggi. Per riprodurre un singolo
  test fallito lancia solo quel nome, per esempio `cargo test -- nome_del_test --exact`.
  Non lanciare la batteria completa in locale per «controllare».

## CI: copertura completa dei test (invalicabile)

Regola invalicabile, uguale per ogni agente e per ogni persona che lavora sul repo.
Ogni test di `native/` deve essere eseguito su GitHub, in `native.yml` e nella release.

1. **Nessun test fuori dal workflow.** I gruppi `TESTS_*` di `native.yml` coprono le aree
   note. Il gruppo «Audio and everything else» esegue tutto il resto: ogni test che non
   matcha un'area gira comunque.
2. **Test nuovi.** Un test nuovo entra nel workflow senza azioni da parte tua. Se nasce
   un'area nuova, aggiungila alla tabella in AGENTS e a `TESTS_*` in `native.yml`. Se non
   lo fai, il gruppo residuo lo esegue comunque.
3. **Release uguale a main.** Il job `verify` di `native-release.yml` pubblica solo se
   `native.yml` è verde sullo stesso commit su `main`. Quindi ogni release ha eseguito su
   GitHub tutti i test che sono in `main`. Con test rossi o non eseguiti la release non esce.
4. **Nessun test `#[ignore]` senza job.** Un test `#[ignore]` non gira mai: è vietato, a meno
   che un job CI lo lanci esplicitamente (`cargo test -- --ignored`). Oggi non ce ne sono.
5. **La copertura non si restringe.** Non si tolgono gruppi, non si aggiungono `--skip` fuori
   dal residuo, non si cambia il gruppo residuo senza verificare la copertura.
6. **Verifica prima del merge di modifiche a `native.yml`.** Ogni test di
   `cargo test -- --list` deve ricadere in almeno un gruppo o nel residuo. Su `main` il
   controllo ha dato 481 su 481.

## Worktree: svuotamento obbligatorio (invalicabile)

Regola invalicabile per ogni agente (Claude, OpenCode, Antigravity, altri) e per ogni
persona. Un worktree di build pesa fino a 10 GB in `native/target`: se non si svuota,
il disco si riempie e il computer si blocca.

1. **Lo svuota chi l'ha creato, a fine lavoro.** Quando il lavoro è committato e pushato,
   prima di chiudere la sessione:
   `python scripts/worktree_clean.py --path <tuo worktree> --apply`
   Per un worktree già unito: `python scripts/worktree_clean.py --apply` svuota tutti quelli
   puliti e uniti. Senza `--apply` è solo un'anteprima.
2. **Cosa lo script svuota.** Solo `native/target`, con `cargo clean`, e solo se il worktree è
   sotto `.claude/worktrees/`, non ha modifiche non committate e il suo HEAD è già in
   `upstream/main`. Il worktree, il branch e i commit restano.
3. **Mai**: svuotare un worktree con modifiche non committate o commit non ancora nella base;
   svuotare la cartella principale (`native/target` della radice resta, se serve chiedilo);
   condividere una sola `target` fra worktree (`CARGO_TARGET_DIR`); svuotare il build di una
   sessione che sta compilando o lavorando in quel momento.
4. **Spazio prima di partire.** Sotto 40 GB liberi su D: avvisa e prima svuota; sotto 15 GB
   fermati. Compila al massimo due worktree insieme.
5. **Dopo la PR unita**, il worktree si può anche rimuovere con `git worktree remove`, ma
   solo se è pulito e senza dati utili (es. `saves/` di prova). Nel dubbio non rimuoverlo.

## Processo asset 3D (obbligatorio per ogni asset)

Vale per **qualsiasi** modello 3D/2.5D del progetto, sia nuovo sia da rivedere,
controllare o modificare. Le fasi si eseguono in quest'ordine e non si saltano:

1. **Planimetria CAD** — CADCraft: pianta 100×100 (più la sezione, se servono le
   altezze) su layer nominati. Output: `<slot>_site_plan.dxf` e `.png`.
2. **Geometria Python** — script in `native/tools/` che **legge le quote dal DXF**
   e genera il GLB. Se cambia la forma, si cambia prima la planimetria.
3. **Tre giri di pulizia**, ognuno con render prima/dopo, guardando anche il retro:
   (1) silhouette e proporzioni; (2) poligoni, normali, raccordi e
   compenetrazioni; (3) leggibilità alla scala della mappa e budget triangoli.
4. **Texture** — TextureCraft (MaterialCraft se serve un materiale procedurale):
   UV, materiali PBR, AO. Solo a geometria chiusa. Il `.tcraft` resta locale:
   si rigenera con `texture`.
5. **Import in gioco** — GLB finale in `native/src/assets/models/<slot>.glb`,
   registrato in `main.rs` e `world3d/models.rs`; poi gate Rust e avvio reale.

Regole:

- **MUST** aggiornare la riga dell'asset in `native/assets/authoring/README.md`
  (censimento: cosa c'è, cosa manca, priorità, fase raggiunta).
- **MUST** conservare gli stati di gioco che il modello sostituisce: pale che
  girano, vapore/fumo, blackout, amico/nemico, cantiere. L'export TextureCraft
  fonde i nodi: le parti mobili vanno riseparate (nodi `rotor_*`) e testate.
- **MUST NOT** partire dalla texture o fermarsi perché «manca la mesh»: la mesh
  si genera in Python dalla planimetria.
- **MUST NOT** sostituire un asset senza conservare la versione precedente.
- Un asset alla volta. L'approvazione estetica in gioco resta a Nicholas.

Tool: TextureCraft, MaterialCraft e AniCraft in `opencode.json` (locale, contiene
percorsi della macchina: non si committa); CADCraft nella
configurazione globale di OpenCode. Dettagli, budget e comandi:
`native/assets/authoring/README.md`.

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
  - `docs/rules/asset-e-motore.md`: misure, limiti di peso e uso dei modelli 3D nel motore.
- Manifest: `.agents/skills.json`, `.agents/rules.json`.

## File chiave

| Cosa | File |
|---|---|
| Stato attuale | `docs/STATUS.md` |
| Direzione artistica | `docs/ART-DIRECTION.md` |
| Processo e censimento asset 3D | `native/assets/authoring/README.md` |
| Architettura | `docs/ARCHITECTURE.md` |
| Build/CI/release | `docs/BUILD.md` |
| Regole di contribuzione | `docs/CONTRIBUTING.md` |
| Dipendenze e ricerca | `docs/DEPENDENCIES.md`, `docs/research/` |
| Legacy congelato | `docs/LEGACY-TYPESCRIPT.md` |
| Track porting | `docs/TRACK-MIGRAZIONE-NATIVA.md` |
| Setup Antigravity | `docs/AGENT-SETUP.md` |
