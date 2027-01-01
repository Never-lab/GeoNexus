# Build, CI e release

**Italiano** · [English](en/BUILD.md)

Il build attivo è quello del motore Rust in `native/`. Node/npm non servono più per
il gioco: il frontend TypeScript è stato rimosso ([LEGACY-TYPESCRIPT.md](LEGACY-TYPESCRIPT.md)).

## Requisiti

- Windows x64 per l'EXE desktop (Bevy usa wgpu/DirectX; la CI usa `windows-latest`).
- Toolchain Rust via `rustup`. La versione di lavoro è fissata in
  `rust-toolchain.toml` alla radice (`1.99.1`, con `rustfmt` e `clippy`); la MSRV del
  crate resta `rust-version = "1.97.1"` in `native/Cargo.toml`.
- Al primo uso di `cargo` nella repo, `rustup` scarica la toolchain indicata se manca.
- Non servono asset esterni: mondo 2026, province, confini, ritratti, illustrazioni e
  modelli 3D sono inclusi nel binario.

## Comandi locali (da `native/`)

```powershell
cd native
cargo run                        # avvio debug
cargo run --features dev         # avvio debug con dynamic linking (rebuild più rapidi)
cargo fmt --check                # formattazione
cargo clippy --all-targets -- -D warnings
cargo test -- <prefissi>          # solo i test impattati; batteria completa su GitHub (vedi AGENTS.md)
cargo build --release --locked   # EXE standalone: target/release/geonexus-native.exe
```

Per verificare le dipendenze (tool esterno, non è una dipendenza del crate):

```powershell
cargo install cargo-deny --locked   # una volta, oppure usa il binario prebuilt
cargo deny check                    # da native/ o dalla radice; legge deny.toml
```

Per validare skill e regole agenti:

```powershell
python scripts/validate-agent-assets.py
```

### Build più veloci in locale (opzionale)

Già attivo senza configurare nulla:

- alias da `.cargo/config.toml` in radice: `cargo check-fast` (check senza
  codegen/link) e `cargo run-dev` / `cargo build-dev` (dynamic linking Bevy:
  le modifiche al crate proprio non ri-linkano tutto Bevy);
- profili dev in `native/Cargo.toml`: opt-level 1 per il crate, 3 per le
  dipendenze;
- `target/` su SSD; se i rebuild sono lenti, escludi `native/target` dalle
  scansioni in tempo reale di Defender.

Acceleratori opzionali, solo nel tuo `~/.cargo/config.toml` utente (mai in repo:
romperebbero la build di chi non ha i tool installati):

```toml
[build]
rustc-wrapper = "sccache"

[target.x86_64-pc-windows-msvc]
rustflags = ["-C", "linker=lld-link"]  # richiede LLVM con lld-link.exe in PATH
```

Installazione: `cargo install sccache --locked`; per LLVM usa il pacchetto
Windows ufficiale e aggiungi `C:\Program Files\LLVM\bin` al PATH.

Per misurare i colli reali prima di ottimizzare: `cargo build --timings` da
`native/` genera `native/target/cargo-timing.html`.

## Eseguibile e file scrivibili

- `cargo build --release --locked` produce `native/target/release/geonexus-native.exe`.
- Profilo release (#112): `lto = "thin"` e `codegen-units = 1`.
  Misure del 2026-12-30: Ryzen 5 9600X, build da zero con 4 job, FPS in `--bench map-war`
  (tre avvii alternati, mediana delle mediane):

  | Build | EXE | Durata | Mediana | p95 |
  |---|---|---|---|---|
  | prima | 214,8 MB | 524 s | 6,8 ms | 9,4 ms |
  | Bevy senza feature di default | 203,6 MB | 498 s | 6,5 ms | 9,2 ms |
  | più LTO e un codegen unit | 188,9 MB | 551 s | 6,3 ms | 8,7 ms |

- Niente `strip`: su Windows i simboli stanno nel file `geonexus_native.pdb`, non nell'EXE.
  La release pubblica solo l'EXE.
- L'EXE release è autonomo: asset embedded, nessuna cartella `assets` richiesta.
- Percorsi in esecuzione:
  - debug: `native/saves/`, `native/_userdata/` (comportamento storico);
  - release: `saves/` e `_userdata/` accanto all'EXE (portable). Estrarre l'EXE in
    una cartella scrivibile.
- In `native/target/` non va committato nulla (già in `.gitignore`).

## CI GitHub Actions

### `.github/workflows/native.yml` — Native Rust

Trigger: push su `main` e pull request sui path `native/**`, toolchain, `deny.toml`,
workflow e action (inclusa `native-release.yml`), manifest agenti e skill/regole; più
`workflow_dispatch`. In una PR un nuovo push annulla il run precedente; su `main` ogni
commit conserva il proprio, perché la release ne riusa l'esito.

La toolchain CI è pinnata a `1.99.1`, allineata a `rust-toolchain.toml`: mai `@stable`,
che installerebbe l'ultima stable invece della versione fissata. Se aggiorni
`rust-toolchain.toml`, aggiorna anche `.github/actions/rust-setup/action.yml` e il job
`format` di `native.yml`. L'action `rust-setup` è il setup unico dei job Windows:
toolchain, `sccache`, `lld-link` (se manca nel runner si ricade su `link.exe` MSVC) e
cache delle dipendenze. La cache la salva solo `main`; PR e tag la leggono.

I gate girano in parallelo, un job ciascuno: la durata totale è quella del più lento.

| Job | Runner | Cosa fa |
|---|---|---|
| `Format` | ubuntu-latest | `cargo fmt --check` |
| `Clippy` | windows-latest | `cargo clippy --locked --all-targets -- -D warnings` |
| `Tests` | windows-latest | Compila i test una volta, poi uno step per area: HUD, UI, mappa/globo/3D, ciclo di gioco ed economia, politica interna, guerra e diplomazia, salvataggi, audio e tutto il resto |
| `Release build` | windows-latest | `cargo build --release --locked` |
| `msrv` | windows-latest | `cargo +1.97.1 check --locked`: la versione minima di Rust dichiarata in `native/Cargo.toml` |
| `deny` | ubuntu-latest | `cargo deny` (`EmbarkStudios/cargo-deny-action@v2`, manifest `native/Cargo.toml`, nessun `--all-features` come in `deny.toml`): advisories, bans, licenses, sources |
| `agent-assets` | ubuntu-latest | `python3 scripts/validate-agent-assets.py`: manifest `.agents/*.json`, frontmatter `SKILL.md` e regole |

Le aree dei test sono step e non job perché il crate è uno solo: compilarlo richiede
minuti, eseguire tutti i test circa mezzo minuto. I filtri sono nelle variabili `TESTS_*`
di `native.yml`; un modulo non elencato finisce nell'ultimo step, quindi nessun test
resta fuori.

### `.github/workflows/native-release.yml` — Native Release

Trigger: tag `v*` e `workflow_dispatch` (solo build, senza pubblicare). Run mai annullati
a metà (`concurrency`, `cancel-in-progress: false`). I gate non vengono ripetuti.

1. `Main CI is green`: il tag deve essere `v<versione di native/Cargo.toml>` e il run
   `Native Rust` su `main` di quello stesso commit deve essere verde. Se è in corso,
   aspetta; se è rosso, annullato o assente, la release si ferma. In quel caso rilancia
   prima il run su `main`, poi i job falliti della release.
2. `Build`, in parallelo al controllo: compila `native/target/release/geonexus-native.exe`
   con `--locked` e lo carica come artefatto `GeoNexus` (conservazione 14 giorni).
3. `Publish`, solo se entrambi sono verdi: pubblica `GeoNexus-v<versione>.exe` nella
   GitHub Release `GeoNexus v<versione>` (la crea se manca, altrimenti aggiorna l'asset).
   Le note di release sono in `docs/release-notes/<tag>.md`, da scrivere prima del tag:
   senza file si usano le note generate da GitHub.

### Workflow ritirato

`build-windows.yml` (Electron/TypeScript) è stato rimosso il 2026-12-24: il
frontend TypeScript è stato poi rimosso e la pubblicazione delle release passa alla
pipeline nativa.

## Dipendenze automatiche

- `.github/dependabot.yml`: Cargo in `/native` settimanale (gruppi minor/patch e
  major separati, limite 5 PR), GitHub Actions mensile; nessun npm.
- `deny.toml`: policy licenze (allowlist SPDX), advisory RustSec, sorgenti solo
  crates.io, wildcard vietate, duplicati segnalati.
- Dettaglio e criteri in [DEPENDENCIES.md](DEPENDENCIES.md).

## Banco di misura

```powershell
cargo build --release --locked
target/release/geonexus-native.exe --bench map-war > map-war.json
```

Apre una finestra 1600×900 sul secondo monitor, se c'è, carica per 10 secondi, misura
per 30 ed esce scrivendo il JSON su stdout. Una scena sconosciuta esce con codice 2.

| Scena | Cosa mostra | Velocità |
|---|---|---|
| `globe-political` | Giro completo del globo politico | 1x |
| `globe-satellite` | Stesso percorso in vista satellite | 1x |
| `map-war` | Mappa sul fronte ucraino | 1x |
| `map-front`, `globe-front` | Fronte ucraino che si sposta di 2 punti al secondo fino a 90 | 1x |
| `map-8x` | Mappa su Europa e Medio Oriente, con una chiusura mensile | 8x |

- Fissi: Russia al governo, seme 2026, percorso della camera, qualità alta, audio muto,
  nessun limite di FPS. Le impostazioni salvate non vengono lette né scritte.
- `frame_ms` ed `entities` vengono dai diagnostici di Bevy; `tick_ms` è il tempo reale
  di ogni giorno simulato. Percentili con il metodo del rango più vicino.
- Il numero di frame cambia da un'esecuzione all'altra: a restare fissa è la durata.
- Per un confronto alterna le due build, ripeti almeno tre volte e riporta la
  variabilità. Prima misura:
  [research/2026-12-30-bench-reference.md](research/2026-12-30-bench-reference.md).

Per vedere quali sistemi costano, il visore [Tracy](https://github.com/wolfpld/tracy)
(esterno, da installare a parte) si collega a una build con la feature `tracy`:

```powershell
cargo run --release --features tracy -- --bench map-war
```

La feature è spenta di default e non entra nell'eseguibile distribuito.

## Verifica manuale e smoke

Non esiste uno smoke test automatico della UI nativa. Dopo le modifiche a UI, mappa,
globo, audio o salvataggi:

1. avvia `cargo run` (o l'EXE release);
2. verifica schermata iniziale → Inizia simulazione → tab/pannelli → mappa/globo;
3. salva/carica uno slot e controlla `saves/`/`_userdata/`;
4. salva uno screenshot in `docs/` se il cambiamento è visibile e riportalo nella PR.

La verifica visiva/uditiva e la dichiarazione "fatto" spettano a chi approva.

## Troubleshooting

- **La toolchain non parte**: esegui `rustup show` nella repo; deve risultare
  `1.99.1` per effetto di `rust-toolchain.toml`.
- **`cargo deny` non trovato**: è un tool di sviluppo; installalo con
  `cargo install cargo-deny --locked` oppure usa il binario prebuilt della release
  EmbarkStudios/cargo-deny.
- **Salvataggi in posto inatteso**: in debug stanno in `native/saves/`, in release
  accanto all'EXE; l'etichetta nella modale Salva/Carica mostra il percorso reale.
- **Build lenta la prima volta**: Bevy compila molti crate; usa
  `Swatinem/rust-cache` in CI e `cargo run --features dev` in locale.
