# Piano — Scheletro repo Rust-first, reparto documentazione, skill agenti e gestione dipendenze

Data: 2026-12-24
Stato: eseguito il 2026-12-24 (scheletro, docs, skill, bot, release nativa e commit su `main` upstream su richiesta di Nicholas).

## Primary goal

Rendere GeoNexus un repository Rust-first leggibile in un colpo solo da un agente
(OpenCode o Antigravity): struttura, regole vincolanti, documentazione condivisa
che fotografa lo stato reale del motore nativo, skill pronte all'uso, dipendenze
controllate da bot e una via sicura per congelare e poi rimuovere TypeScript senza
fermare il gioco.

## Contesto verificato (2026-12-24, sessione di pianificazione)

- `git`: branch `main`, HEAD `de7edab` ("feat(native): restyle menus, buttons and
  embed real portraits"). `upstream/main == main`; `origin/main` (fork Never-lab)
  è indietro di 36 commit. Nessun commit/push fatto in questa sessione.
- Lavoro concorrente NON nostro e da non toccare: `native/src/audio.rs` modificato
  (21:45, WIP musica procedurale) e `docs/track/ui-audit-2026-12-24.md` untracked.
  A causa del WIP `cargo fmt --check`, `cargo clippy` e `cargo test` ora falliscono
  in `audio.rs` (simboli mancanti `DRONE_LOOP_HZ`, `synth_music_base`,
  `synth_music_tension`). La baseline verde va riverificata quando il WIP è chiuso.
- Memoria (claude-mem): Blocchi 1-4 portati e passati in code review del lead
  (PASS con fix); 250 test verdi prima del WIP `audio.rs`; verifica visiva/uditiva
  di Nicholas ancora in attesa. Aperti i residui dichiarati nel track (es. verifica
  a vista, persistenza news già fatta, ecc.).
- Documentazione attuale: `docs/ARCHITECTURE.md`, `README.md`, `docs/BUILD.md`
  descrivono ancora l'app React/Vite/Electron; `docs/TRACK-MIGRAZIONE-NATIVA.md`
  (186 KB) è il registro 1-1 del porting; `docs/GRAFICA-STATO-2026-12-24.md`,
  `docs/UI-NATIVE-2026-12-24.md`, `docs/AUDIT-2026-12-22.md`,
  `docs/BACKLOG-2026-12-22.md`, `docs/GUERRA-STATO-2026-12-22.md` sono datati o
  storici. `docs/apprendimenti/` (12 note) è locale e gitignored.
- Dipendenze Rust (`native/Cargo.toml`): `bevy 0.20.1`, `bevy_egui 0.43.2`,
  `geo 0.34.0`, `geojson 1.0.0`, `serde 1.0.230`, `serde_json 1.0.157`. Verificato
  su crates.io il 2026-12-24: tutte già alla latest stable (nessun bump da fare).
  Manca `rust-toolchain.toml`; `rust-version = "1.97.1"`, locale `rustc 1.99.1`,
  CI usa `dtolnay/rust-toolchain@stable`. `Cargo.lock` presente.
- CI: `.github/workflows/native.yml` (fmt, clippy -D warnings, test, release build,
  solo path `native/**`, windows-latest). `.github/workflows/build-windows.yml`
  continua a buildare e pubblicare gli EXE Electron/TypeScript su main/PR/tag.
  Nessun `dependabot.yml`, nessun workflow release nativo, nessun job sicurezza.
- Issue GitHub aperte rilevate (`gh issue list`): #42, #38, #37, #36, #32, #30,
  #28, #22, #20, #19.
- Antigravity (docs ufficiali, lette il 2026-12-24):
  - customizzazioni workspace in `.agents/` + `AGENTS.md`/`GEMINI.md` alla radice;
  - regole in `.agents/rules/*.md` con YAML frontmatter `trigger` obbligatorio
    (`always_on | model_decision | glob | manual`), `description`, `globs`;
  - skill in `.agents/skills/<nome>/SKILL.md` con frontmatter `name` + `description`
    (standard agentskills.io: name lowercase/hyphen, match cartella, desc ≤1024);
  - manifest `.agents/skills.json` / `rules.json`: `{ "entries": [{ "path": "..." }] }`
    per caricare cartelle fuori dalle posizioni standard (es. `docs/skills`,
    `docs/rules`). I manifest si sommano alle cartelle standard.
- Bots dipendenze: Dependabot (GitHub nativo) supporta `cargo` e `github-actions`
  con `.github/dependabot.yml` v2 (schedule, groups, open-pull-requests-limit);
  Renovate è l'alternativa con dashboard. Scelta proposta: Dependabot.
- Ecosistema: `bevy-inspector-egui 0.38.0` dichiara supporto `bevy 0.20` /
  `bevy_egui 0.43` / `egui 0.36` (candidato debug-only, non ancora aggiunto);
  `bevy_egui 0.43` ↔ Bevy 0.20; Bevy 0.20 uscito il 2026-10-08.

### Assunzioni da confermare

1. "docx" = cartella `docs/`; "Rast" = motore Rust in `native/`.
2. "i Bot" = bot di manutenzione repository: Dependabot per Cargo + GitHub Actions
   (eventuali bot PR/review si valutano dopo, non in questa ondata).
3. Le skill restano canoniche in `docs/skills/` e vengono caricate da Antigravity
   tramite `.agents/skills.json`; le regole in `docs/rules/` via `.agents/rules.json`.
4. TypeScript si congela subito (docs + regole + niente bot npm); la rimozione
   fisica di `src/`, `electron/` e file npm avviene solo dopo release nativa verde
   e ok esplicito di Nicholas.
5. Repo canonico per i bot: quello dove viene mergiato `main` (oggi `upstream`);
   `origin` (Never-lab) è indietro e va allineato solo su richiesta.

---

## Phase 0 — Documentation Discovery

**Come serve il primary goal:** fissa le fonti e i vincoli veri (API Antigravity,
schema Dependabot, stato reale del repo, WIP concorrente) prima di toccare file.

Fonti consultate: file elencati nel contesto sopra; `claude-mem` (work state
`geonexus-4-blocchi-migrazione`, `geonexus-main-graphify-rust`, `bevy-native`,
`native-world-migration`, `sagome-rotte-fix`, `release-1.1.0`, osservazioni
#48-#55); `gh run list`/`gh issue list`; crates.io API.
Docs web: `antigravity.google/docs/customization-discovery/`,
`antigravity.google/docs/rules/`, `antigravity.google/docs/skills/`,
`agentskills.io/specification`, GitHub Docs Dependabot reference,
`docs.renovatebot.com/rust/`, `bevy.org/assets/`, release Bevy 0.20,
crates.io `bevy-inspector-egui`/`bevy_egui`.

API consentite / riferimenti:
- Antigravity: solo `.agents/` (non `.agent/` per nuovi file), manifest
  `skills.json`/`rules.json` con `entries[].path`, frontmatter regole con
  `trigger` valido, skill una cartella sotto `skills` (o via manifest).
- Dependabot: `version: 2`, `updates[]` con `package-ecosystem`, `directory`/
  `directories`, `schedule.interval`, `groups`, `labels`, `open-pull-requests-limit`.
- Rust: comandi già in CI (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, `cargo build --release`).
- Docs: `docs/TRACK-MIGRAZIONE-NATIVA.md` come registro storico, non riscritto in massa.

Anti-pattern da evitare:
- Non fidarsi del "verde" dichiarato: oggi il WIP `audio.rs` rompe i gate.
- Non mettere regole in sottocartelle di `.agents/rules/` né omettere `trigger`
  (Antigravity le scarta in silenzio); non inventare chiavi manifest.
- Non toccare `native/src/audio.rs` né `docs/track/ui-audit-2026-12-24.md`.
- Non aggiungere bot npm su codice congelato; non fare `npm audit fix`.
- Non aggiornare Bevy/crate già latest senza evidenza e ok.
- Non dichiarare "fatto" o "verificato a vista" senza Nicholas.

---

## Phase 1 — Scheletro Rust-first e bot di repository

**Come serve il primary goal:** dà al repo una spina dorsale Rust-first con
dipendenze sorvegliate e CI coerente, senza ancora cancellare nulla.

Cosa implementare:
1. `rust-toolchain.toml` alla radice (`channel = "1.99.1"` o `stable`, componenti
   `rustfmt`, `clippy`) allineato a locale/CI; verificare che `cargo` da `native/`
   lo legga. Non cambiare `rust-version` in `Cargo.toml` (MSRV 1.97.1).
2. `.github/dependabot.yml`:
   - `cargo` su `/native`, weekly, gruppi patch+minor e major, label
     `dependencies`, `open-pull-requests-limit` contenuto;
   - `github-actions` su `/`, monthly, gruppo unico;
   - nessun `npm` (TypeScript congelato).
3. CI `.github/workflows/native.yml`: aggiungere (o workflow security separato)
   `cargo deny`/advisory check su push/PR e schedule settimanale, più check che
   i manifest agenti siano JSON validi e i path esistano. Verificare la versione
   corrente dell'action cargo-deny prima dell'uso; pin a major verificata.
4. `deny.toml` con policy licenze (MIT/Apache-2.0/BSD compatibili), advisories,
   bans duplicate; nessuna nuova dipendenza runtime.
5. Skeleton di supporto: `.github/pull_request_template.md` (gate Rust, TS non
   toccato, riga track per porting, verifica Nicholas) e `.editorconfig`.

Riferimenti: `.github/workflows/native.yml:1-46`,
`.github/workflows/build-windows.yml:1-126`, `native/Cargo.toml:1-25`,
GitHub Docs Dependabot options reference, `antigravity.google/docs/customization-discovery`.

Verifica:
- YAML/JSON parsati con un parser disponibile; path e campi coerenti con la doc.
- `cargo metadata --no-deps` da `native/` e dalla radice (toolchain letta).
- `git diff --name-only` limitato a file nuovi di configurazione (nessun file `src/`).

Anti-pattern: niente segreti, niente auto-merge cieco, niente bot npm, niente
nuove dipendenze, non modificare `native/Cargo.toml`/`Cargo.lock` in questa fase.

---

## Phase 2 — Reparto documentazione e ricostruzione stato attuale

**Come serve il primary goal:** sostituisce la documentazione TS-centrica con
un'unica fonte di verità condivisa sullo stato reale del motore Rust.

Cosa implementare:
1. `docs/README.md`: indice del reparto (mappa dei documenti, quale è canonico,
   quale storico, regole di aggiornamento, glossario breve).
2. `docs/STATUS.md`: fotografia al 2026-12-24 (HEAD `de7edab` + WIP dichiarato):
   motore Rust, sistemi presenti (economia, energia, politica/leggi/parlamento,
   gabinetto/missioni, diplomazia/intel, guerra, mappa/globo/UI, audio, salvataggi),
   stato Blocchi 1-4 e review, test (numero verificato quando il WIP è chiuso),
   release, issue aperte, limite "verifica visiva/uditiva Nicholas in attesa".
3. `docs/ARCHITECTURE.md` riscritto: architettura Rust/Bevy/egui — mappa dei moduli
   `native/src/*.rs`, flusso di gioco (game loop, economy, politics/laws/cabinet,
   foreign/diplomacy/intel, war, save/news/audio), rendering mappa/globo,
   asset embedded vs file, formato salvataggio. Sezione "Legacy TypeScript"
   di una riga con link a `docs/LEGACY-TYPESCRIPT.md`.
4. `docs/BUILD.md` riscritto: prerequisiti Rust su Windows, comandi da `native/`,
   `cargo run`, `cargo build --release`, gate CI, workflow nativi; legacy TS solo
   come nota storica congelata.
5. `docs/CONTRIBUTING.md`: flusso issue (italiano) → branch → PR → gate →
   verifica; regola porting 1-1 con riga nel track; "fatto" lo dichiara Nicholas;
   no commit/push senza richiesta; come aggiornare STATUS/track.
6. `docs/DEPENDENCIES.md`: matrice dipendenze Cargo con versioni verificate il
   2026-12-24 (tutte latest), politica nuove dipendenze (scopo, licenza,
   compatibilità Bevy 0.20, manutenzione, peso; ok Nicholas), policy lockfile.
7. `docs/ROADMAP.md`: solo fatti (issue aperte + residui track + verifica Nicholas),
   nessuna priorità inventata.
8. `docs/LEGACY-TYPESCRIPT.md`: cosa è congelato (`src/`, `electron/`, `package*.json`,
   `vite.config.ts`, `tsconfig.json`, `index.html`, `scripts/*.mjs/.ps1` TS-only),
   perché, criteri di rimozione, cosa resta come riferimento storico.
9. `docs/adr/0001-rust-only-typescript-frozen.md` (decisione) e
   `docs/adr/0002-antigravity-agent-assets.md` (formato skill/regole).
10. Banner "STATO: storico" in testa ai doc datati (`AUDIT-2026-12-22.md`,
    `BACKLOG-2026-12-22.md`, `GUERRA-STATO-2026-12-22.md`,
    `GRAFICA-STATO-2026-12-24.md`, `UI-NATIVE-2026-12-24.md`); nessuna
    cancellazione. `TRACK-MIGRAZIONE-NATIVA.md` resta registro storico e va
    solo annotato in indice.
11. `README.md` riscritto: cos'è il gioco ora, avvio/compilazione Rust, rimando a
    docs, stato sintetico; nota legacy.
12. Assorbire in docs tracciati la conoscenza di `docs/apprendimenti/` (locale,
    gitignored) e i fatti claude-mem/git history senza citare segreti.

Fonti per la ricostruzione: git log fino a `de7edab`; claude-mem work state e
osservazioni #48-#55; `docs/TRACK-MIGRAZIONE-NATIVA.md` (tail e sezioni review);
`docs/GRAFICA-STATO-2026-12-24.md`; `docs/UI-NATIVE-*.md`; `docs/apprendimenti/*.md`;
`gh issue list`; `docs/track/ui-audit-2026-12-24.md` (solo lettura, è WIP altrui).

Verifica: ogni claim ha fonte (file/commit/memoria); link relativi validi;
nessuna affermazione "verificato a vista"; numeri test solo da run reale.

Anti-pattern: non presentare l'architettura React come attuale; non copiare
numeri non verificati; non toccare il track 186 KB se non per annotazione.

---

## Phase 3 — Skill e regole agenti (Antigravity + OpenCode)

**Come serve il primary goal:** il collega su Antigravity (e qualsiasi altro
agente) trova regole non negoziabili e skill operative dentro `docs/`, caricate
automaticamente, senza doverle ripetere nel prompt.

Cosa implementare:
1. `AGENTS.md` alla radice (canonico, always-on per Antigravity/OpenCode/Claude):
   - GeoNexus è un simulatore geopolitico Rust/Bevy/egui in `native/`;
   - solo lavoro Rust; TypeScript congelato, nessuna modifica a `src/`/`electron/`/
     file npm senza ok esplicito;
   - gate obbligatori: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
     `cargo test` in `native/`;
   - porting 1-1: concetto web → riga nel track + test Rust, nessun file web toccato;
   - docs: aggiornare `docs/STATUS.md` e il track quando cambia lo stato;
   - nessun commit/push/PR senza richiesta; risposta in italiano, codice in inglese;
   - "fatto" e verifica visiva li dichiara solo Nicholas;
   - puntatori a `docs/README.md`, `docs/skills/`, `docs/rules/`.
2. `docs/rules/` (regole con frontmatter YAML):
   - `frozen-typescript.md` — `trigger: always_on` (regola dura, breve);
   - `rust-gates.md` — `trigger: glob`, globs su `native/**/*.rs, native/Cargo.toml`;
   - `dependencies-policy.md` — `trigger: glob` su `native/Cargo.toml, native/Cargo.lock`;
   - `docs-truth.md` — `trigger: model_decision` su aggiornamenti doc/STATUS/track;
   - `ui-theme-tokens.md` — `trigger: glob` su `native/src/ui.rs, native/src/theme.rs`.
3. `docs/skills/` (SKILL.md con frontmatter `name` = nome cartella, `description`):
   - `rust-native-dev` — build/test/run, mappa moduli, rubriche comuni Bevy/egui 0.20/0.36;
   - `port-web-to-native` — come usare il sorgente TS congelato come riferimento,
     riga inventario 1-1, test di parità, gate;
   - `visual-qa` — avvio exe, scenari, screenshot in `docs/`, cosa si può dichiarare;
   - `docs-keeper` — aggiornare STATUS/track/ADR/indice senza gonfiare;
   - `dependency-radar` — valutare crate/repo GitHub (licenza, compatibilità Bevy 0.20,
     manutenzione, alternative) e registrare in DEPENDENCIES.md;
   - `issue-pr-flow` — issue in italiano, branch, PR template, verifica.
4. `.agents/skills.json` = `{ "entries": [{ "path": "docs/skills" }] }` e
   `.agents/rules.json` = `{ "entries": [{ "path": "docs/rules" }] }`.
5. `docs/AGENT-SETUP.md`: guida per il collega (Antigravity): cosa carica, dove
   vedere Skills/Rules nelle impostazioni, come invocare una skill, comandi gate,
   cosa fare se una regola non compare.
6. `.github/ISSUE_TEMPLATE/` minimo (bug/feature in italiano) se non crea rumore.

Riferimenti: Antigravity docs (customization discovery, rules, skills),
agentskills.io spec (name/description limiti, cartella), skills locali già usate
da Nicholas solo come stile (non copiare contenuti personali).

Verifica:
- manifest JSON validi e path esistenti;
- ogni `SKILL.md` ha `name` uguale alla cartella, `description` non vuota ≤1024;
- ogni regola ha `trigger` in `{always_on, model_decision, glob, manual}` e
  `description` (e `globs` se `glob`);
- nessuna skill annidata oltre un livello; controllo statico con script one-shot
  senza nuove dipendenze;
- checklist manuale per Antigravity (apertura progetto, Settings → Customizations).

Anti-pattern: niente regole duplicate in 5 posti; `AGENTS.md` corto (< ~120 righe),
dettaglio in skill/rules; non usare `.agent/` legacy; niente skill giganti
(rimandano a docs).

---

## Phase 4 — Dipendenze, ricerca ecosistema e transizione Rust-only

**Come serve il primary goal:** chiude il debito TypeScript e verifica che il
motore Rust e le sue dipendenze siano supportati nel tempo, con strumenti scelti
su evidenza e non a sensazione.

Cosa implementare:
1. Report ricerca `docs/research/2026-12-24-ecosystem-tools.md` (web/GitHub):
   - tooling Rust: `cargo-deny`, `cargo-audit`, `cargo-nextest`, `typos`, `release-plz`
     (solo valutazione, nessuna adozione automatica);
   - debug/grafica Bevy 0.20: `bevy-inspector-egui 0.38` (dev-only), `bevy_console`,
     eventuali altre crate verificate compatibili 0.20; riportare per ciascuna
     repository GitHub, licenza, ultimo aggiornamento, compatibilità, costo (peso build);
   - code già scartate/rimandate (es. `bevy_atmosphere` non compatibile,
     `bevy_water` costo L) da `docs/GRAFICA-STATO-2026-12-24.md`;
   - verdetto: adottare ora / valutare dopo / scartare. Nessuna aggiunta al
     `Cargo.toml` senza ok di Nicholas.
2. Aggiornare `docs/DEPENDENCIES.md` con esito ricerca e data; confermare che le
   sei dipendenze dirette sono latest (già verificato) e che `Cargo.lock` resta committato.
3. Pipeline release nativa `.github/workflows/native-release.yml`:
   - check che l'exe release nativo sia autosufficiente (asset portrait/world
     embedded o archiviati insieme — da verificare nel codice);
   - build `cargo build --release` su windows-latest, packaging artifact
     (exe + eventuali asset), upload artifact; su tag `v*` coerente con la versione
     scelta (allineare `native/Cargo.toml`/`package.json` o documento decisione)
     pubblicare la GitHub Release con l'artefatto nativo;
   - niente crates.io, niente segreti extra.
4. Congelamento TypeScript attivo:
   - regola/docs già in Phase 2-3;
   - decidere con Nicholas quando spegnere `build-windows.yml` (dopo release
     nativa verde e verifica manuale) e solo allora rimuovere `src/`, `electron/`,
     `package.json`, `package-lock.json`, `vite.config.ts`, `tsconfig.json`,
     `index.html`, script TS-only;
   - rimozione = passo separato con ok esplicito; il track di migrazione resta
     come archivio storico.
5. Aggiornare README/STATUS/BUILD dopo l'eventuale rimozione (nessun link morto).

Verifica:
- `cargo build --release` in `native/` verde (quando WIP `audio.rs` è risolto);
- workflow YAML valido; simulazione logica tag/versione;
- `git status` senza modifiche in `src/`/`electron/`;
- report ricerca con URL e date verificabili; nessuna nuova dipendenza non approvata.

Anti-pattern: non aggiornare npm/Electron (codice congelato); non rimuovere TS
prima che il pacchetto Rust si avvii da solo; non pubblicare artifact senza
smoke/verifica; non aggiungere crate "per comodità" senza report e ok.

---

## Phase 5 — Verifica finale

**Come serve il primary goal:** prova che scheletro, docs, skill e bot sono
coerenti e che nulla del WIP altrui o del motore è stato rotto.

1. Gate Rust in `native/` (dopo che il WIP `audio.rs` è chiuso o segnalando
   esplicitamente lo stato): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` (riportare conteggio reale), `cargo build --release` se richiesto.
2. Controlli file: `git status --short`; nessuna modifica a `native/src/audio.rs`
   e `docs/track/ui-audit-2026-12-24.md` da parte nostra; nessun file `src/` o
   `electron/` toccato; solo file previsti dal piano.
3. Validazione manifest agenti (JSON + frontmatter), YAML Dependabot/workflow,
   link relativi dei doc nuovi, assenza di claim "verificato" non supportati.
4. Controllo anti-pattern con grep: npm bot assente, `trigger` presente in ogni
   regola, nessuna skill annidata, nessun segreto.
5. Checklist per Nicholas: apertura su Antigravity del collega con
   Skills/Rules visibili; verifica visiva/uditiva giochi; decisione su rimozione
   TS e su adozione crate debug; autorizzazione commit/push.

Esito ammesso: "verificato da me" solo per ciò che ho eseguito in sessione;
tutto il resto resta "in attesa di Nicholas".

---

## Fuori scope ora (non fare)

- Commit, push, PR, tag o release senza richiesta esplicita di Nicholas.
- Cancellazione di `src/`/`electron/`/file npm prima di pipeline nativa verde e ok.
- Aggiornamenti dipendenze npm/Electron o aggiunta di nuove crate runtime.
- Riscrittura del track 186 KB o dei doc storici (solo banner/indice).
- Modifica del WIP `native/src/audio.rs` / audit UI altrui.
- Approvazione PR upstream o chiusura issue GitHub.
