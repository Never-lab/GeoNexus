# Piano — Upgrade visivo nativo GeoNexus

Data: 2026-12-24
Stato aggiornato 2026-12-25: approvato da Nicholas; branch
`feat/native-visual-upgrade` rebased su `e5deb6b`, modifiche non committate.
Gate Rust indipendenti passati; verifica visiva/runtime di Nicholas ancora in attesa.

## Primary goal

Portare GeoNexus a un’estetica da grand-strategy premium, con un globo d’impatto,
asset 3D riconoscibili e una mappa/UI curate, mantenendo la simulazione e la
leggibilità politica attuali.

## Stato verificato

- Il motore attivo è Rust + Bevy 0.20.1; il rendering e la simulazione sono in
  `native/`. Il TypeScript resta congelato.
- Alla discovery del 2026-12-24 la scena era in gran parte procedurale: globo e
  mappa erano mesh Rust, l’atmosfera usava WGSL Fresnel e nel set esaminato non
  c’erano `.glb`, `.gltf` o `.blend`. Il branch feature ora usa il GLB e la PNG
  embedded descritti sotto; `.blend` resta solo un formato di authoring, non runtime.
- Le nazioni sul globo usano soprattutto materiali unlit e le mesh dei paesi non
  hanno UV. La mappa piatta ha una texture procedurale 1024×482 con biomi, noise,
  hillshade e batimetria.
- Esistono profili Alta/Bilanciata/Prestazioni; oggi regolano soprattutto
  anti-aliasing, atmosfera e stelle, non la qualità degli asset.
- Il Bloom globale è già stato provato e rimosso perché sbiadiva i colori piatti
  delle nazioni. Non ripeterlo come effetto generale.
- Gli screenshot `docs/rust-fresnel-2026-12-24.png`,
  `docs/rust-batch1-globo-2026-12-24.png` e `docs/rust-mappa-2026-12-24.png`
  sono riferimenti storici, non una verifica runtime di questo piano.
- Il branch feature attuale è basato su `e5deb6b` ed è ancora non committato. Il
  runtime usa asset embedded: non carica file `.blend` né richiede Blender.
- Alla discovery la dependency tree non mostrava `bevy_image/jpeg`; per le texture del
  gioco preferire PNG già supportati ed evitare di abilitare feature Cargo senza
  approvazione.

## Assunzioni e decisioni da confermare

1. Direzione proposta: grand-strategy cinematografica e leggibile, non simulazione
   fotorealistica; colori politici e confini devono restare chiari.
2. Il lavoro è visivo: non riscrive simulazione, diplomazia o regole di gioco.
   Gli eventuali gap funzionali restano un piano separato.
3. Blender è uno strumento di authoring, non un formato runtime: i modelli
   verrebbero esportati in `.glb`. Se Blender non è installato o non viene fornito
   un modello, non lo installo senza approvazione; posso intanto lavorare sugli
   shader e sulle mesh native.
4. Sono autorizzati asset originali e asset reperiti su GitHub, purché fonte,
   licenza e attribuzione siano verificate e registrate. Per il globo è stato
   verificato un candidato Blue Marble PNG sotto i termini dell’immagine NASA;
   la licenza MIT del repo ospitante non copre questa immagine.
5. Hardware target e risoluzione non sono ancora specificati: misuro la build
   prima/dopo e mantengo i profili esistenti, senza promettere un frame rate non
   provato.

Asset adottato per la prima prova: `ship_cargo_a.glb` dal Kenney Watercraft Kit,
mirror GitHub al commit
`77343cac874f06b73d16ad0063339df7c9ca254c`, licenza CC0 1.0; 106.856 byte e
1.060 triangoli. Il pack raccomanda il credito facoltativo “Watercraft Kit by
Kenney”. I byte esatti del GLB sono stati trovati nell’EXE release; visibilità e
resa a schermo non sono state verificate da Nicholas.

Texture adottata nella Phase 2: `world.topo.bathy.200401.3x5400x2700.png`,
5400×2700, 15.413.132 byte, da `vvanhee/earth-wallpaper` al commit
`87509eafd7e4e16fdbfc6aaad1a548f3de9a6a77`. Il README la identifica come NASA
Blue Marble gennaio 2004 e fornisce credito a Reto Stöckli / NASA Earth
Observatory; è materiale NASA in pubblico dominio e la PNG è una texture a
rilievo ombreggiato, non una height map. I byte esatti sono stati trovati
nell’EXE release. `bevy_image/png` è già attivo, quindi non serve modificare Cargo.

## Phase 0 — Documentation Discovery e baseline

**Come serve il primary goal:** fissa il target estetico, la pipeline asset e le
condizioni di prestazione prima di cambiare il rendering.

Fonti consultate:

- Repo: `AGENTS.md`; `docs/STATUS.md`; `docs/ARCHITECTURE.md`;
  `docs/ROADMAP.md`; `docs/track/ui-audit-2026-12-24.md`;
  `docs/GRAFICA-STATO-2026-12-24.md` (storico); `docs/BUILD.md`;
  `docs/DEPENDENCIES.md`; `docs/skills/rust-native-dev/SKILL.md`;
  `docs/skills/visual-qa/SKILL.md`.
- Rendering nativo: `native/src/main.rs`, `camera.rs`, `globe.rs`,
  `countries.rs`, `map.rs`, `view.rs`, `settings.rs`, `ships.rs`, `planes.rs`,
  `icon_mesh.rs`, `portraits.rs`, `native/src/shaders/atmosphere.wgsl`.
- Bevy 0.20.1: `examples/gltf/load_gltf.rs` (import scena con
  `AssetServer`, `GltfAssetLabel::Scene(0)` e `WorldAssetRoot`),
  `examples/3d/atmosphere.rs` (asset `.glb`), `examples/3d/pbr.rs`,
  `examples/asset/embedded_asset.rs`.
- Blender: manuale ufficiale glTF 2.0, sezione “glTF Binary (`.glb`)”:
  un GLB può contenere mesh, texture e dati in un singolo file.
- Asset cartografico: pagina NASA Blue Marble, linee guida NASA per immagini e
  README del repo che distribuisce la PNG; credito NASA/Reto Stöckli mantenuto.

API e pattern consentiti per il prototipo:

- Pattern già nel progetto: `Assets<Mesh>`, `Assets<StandardMaterial>`,
  `Mesh3d`, `MeshMaterial3d`, handle condivisi per le mesh di navi/aerei,
  materiale custom `AtmosphereMaterial` e WGSL incorporato via `embedded_asset!`.
- Bevy 0.20.1 documenta l’import glTF con
  `WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(...)))`.
  La repo inizialmente non lo usava; Phase 1 ha aggiunto il caricamento embedded
  del cargo GLB e verificato che i byte finiscano nell’EXE release. Il caricamento
  e la resa della scena a runtime restano da verificare a schermo.
- I preset da estendere, se necessario, sono `GraphicsQuality`,
  `GraphicsProfile` e `graphics_profile()` in `settings.rs`; non creare un
  secondo sistema qualità.
- API Bevy da verificare sugli esempi versionati: `StandardMaterial`,
  `DirectionalLight`, `EnvironmentMapLight`, `Tonemapping` e le impostazioni
  camera. Nessun parametro di versioni più recenti va assunto.

Anti-pattern:

- Non modificare `src/`, `electron/`, gli script legacy o i file npm.
- Non aggiungere crate e non modificare `native/Cargo.toml`/`Cargo.lock` senza
  approvazione esplicita.
- Non caricare `.blend` a runtime: usare `.glb` esportati e testati.
- Non applicare texture direttamente alle mesh paese senza progettare prima gli
  UV; oggi non ci sono.
- Non attivare Bloom su tutta la mappa politica; non creare mesh/materiali a
  ogni frame; non includere asset senza fonte e diritti verificati.

Baseline verificata il 2026-12-24 in `native/` sul working tree esistente:
`cargo fmt --check` → exit 0; `cargo clippy --all-targets -- -D warnings` →
exit 0; `cargo test` → 288 passati, 0 falliti. Il runner non ha modificato
sorgenti. Non sono stati verificati runtime, screenshot nuovi o FPS.

Verifica ancora necessaria prima/durante il lavoro: acquisire una baseline
runtime di screenshot e FPS, se disponibile. Se una verifica successiva è rossa,
registrare il fallimento senza correggere o sovrascrivere il WIP altrui.

## Phase 1 — Prova pipeline asset e primo vertical slice

**Come serve il primary goal:** dimostra che un asset authored può apparire nel
gioco e nella release senza rompere la mappa o rendere l’EXE dipendente da file
esterni.

Cosa implementare:

1. Integrare come prova singola la nave cargo `ship_cargo_a.glb` selezionata
   sopra: stile low-poly, dimensioni ridotte e licenza CC0 verificata.
2. Se Blender è disponibile, conservare la sorgente authoring secondo la
   decisione di Nicholas ed esportare un `.glb`; altrimenti usare un `.glb`
   fornito o un asset nativo Bevy, senza installare strumenti.
3. Integrare l’asset nel percorso esistente di `ships.rs` o `planes.rs`, usando
   handle condivisi e la gerarchia di entità corrente. Mantenere traiettoria,
   orientamento, visibilità per vista e marker/picking.
4. Verificare a runtime il percorso di caricamento embedded, oltre al controllo
   già eseguito che l’EXE autonomo contenga la scena GLTF.

Riferimenti: `native/src/ships.rs`, `planes.rs`, `icon_mesh.rs`,
`globe.rs:50-71`; esempio Bevy 0.20.1
[`load_gltf.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/gltf/load_gltf.rs),
[`atmosphere.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/atmosphere.rs);
manuale Blender glTF 2.0.

Verifica:

- Avvio debug: asset visibile su una rotta reale, senza cambiare la logica della
  rotta né coprire nazioni/etichette a zoom regionale.
- Avvio release: asset caricato dall’EXE portabile, senza cartella asset
  obbligatoria accanto all’eseguibile.
- Confronto screenshot prima/dopo e controllo di dimensione del pacchetto.

Anti-pattern: non rimuovere i prismi di fallback finché caricamento e release
non sono verificati; non importare scene o luci superflue; non affidarsi a un
percorso `AssetServer` non incorporato.

Checkpoint intermedio Phase 1, precedente alla rebase e all’integrazione finale:
asset embedded, fallback e selezione delle rotte integrati; gate Rust verdi e
266 test. Il conteggio è storico: per i gate più recenti sul branch rebased vedi
Phase 4. La GUI, la visibilità a schermo e gli FPS non sono verificati da Nicholas.

## Phase 2 — Globo hero e resa geografica

**Come serve il primary goal:** trasforma la vista più rappresentativa in una
scena d’impatto, mantenendo il livello politico utilizzabile durante la partita.

Cosa implementare:

1. Aggiungere uno stato di presentazione del globo separato da `MapMode`:
   politica (default) e geografica. Mostrare il selettore solo quando è attiva la
   vista Globo; lasciare `MapMode::ALL` e la mappa piatta invariati.
2. Nella modalità geografica, sostituire la sfera oceano/gradiente con una sfera
   UV texturizzata Blue Marble. Mantenere paesi, confini ed etichette sopra la
   superficie con fill traslucido: i valori RGB dei modi colore non cambiano.
3. Orientare la texture e verificare la cucitura a ±180°; usare alpha blend solo
   sui fill delle nazioni del globo. Le mesh restano visibili e pickabili;
   l’entità oceano conserva il ruolo di deselezione.
4. Usare l’immagine come rilievo ombreggiato, non come height map o terreno 3D.
   Nessuna luce notturna o nuvole in questo slice.
5. Riusare i profili grafici esistenti senza caricare copie duplicate della
   texture; niente post-processing globale che lavi la palette.

Riferimenti: `native/src/globe.rs`, `countries.rs`, `view.rs`, `settings.rs`,
`native/src/shaders/atmosphere.wgsl`; esempi Bevy 0.20.1
[`pbr.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/pbr.rs)
e `examples/3d/atmosphere.rs`; `docs/GRAFICA-STATO-2026-12-24.md:71-86`.

Verifica:

- Verificare orientamento con latitudini/longitudini note e continuità della
  texture ai bordi U=0/1 e sulle coste.
- Picking, hover, confini, selezione, click oceano/deselezione e tutti i modi
  colore restano funzionanti in entrambe le presentazioni del Globo.
- Passare a Mappa mentre la presentazione geografica è attiva: nessuna texture
  Blue Marble deve trapelare nella vista piatta.
- Confronto Alta/Bilanciata/Prestazioni e misura FPS/memoria sul PC target.

Anti-pattern: non aggiungere una voce geografica a `MapMode`; non cambiare UV o
materiali della mappa piatta; non trattare l’immagine come height map; niente
crate atmosfera/acqua nuove, niente Bloom globale.

Checkpoint intermedio Phase 2, precedente alla rebase e all’integrazione finale:
`GlobePresentation` separata da `MapMode`, default Politica; presentazione
geografica con fill globo ad alpha 0.52 e mappa piatta invariata. In quel
checkpoint `cargo test` riportava 272 passati e la PNG era presente nell’EXE;
sono risultati storici, sostituiti dai gate consolidati in Phase 4. Orientamento,
cucitura, interazioni, FPS e memoria restano da verificare a runtime da Nicholas.

## Phase 3 — Mappa strategica e shell war-room

**Come serve il primary goal:** rende coerente la qualità della scena con i
pannelli e preserva la leggibilità strategica a tutte le scale.

Aggiornamento 2026-12-25: il branch è rebased su `e5deb6b`. I pass UI A/B/C1/C2
già presenti nella base (HUD, rail, dock, drawer, inspector, ticker e pannelli)
sono mantenuti; il selettore `GlobePresentation` è integrato nel dock flottante
ed è mostrato solo in vista Globo. Le modifiche della feature restano non committate.

Stato implementazione:

1. Il fit iniziale usa rettangoli logici validi di `ShellPointerBlock`, anche
   flottanti, e dimensioni logiche della viewport per ricavare l’area libera.
2. Il fit avviene una volta, con margine del 10%, clamp nell’area sicura e tetto
   `MAP_MAX_HEIGHT = 820`; pan e zoom successivi restano all’utente.
3. I sei valori di `MapMode` e il percorso della mappa piatta restano invariati;
   la presentazione Geografica e la texture Blue Marble riguardano il globo.
4. Il fit con drawer e inspector richiede circa 598 unità a 1600×900 e 801 a
   1280×720. A 1200×720 ne servono circa 1033: il tetto 820 può lasciare il mondo
   ritagliato, quindi non si garantisce un fit universale.

Riferimenti: `native/src/camera.rs:36-39,89-109,143-249,338-356,463-467`,
`native/src/picking.rs:52-64`, `native/src/map.rs:204-226,265-273`,
`native/src/ui.rs:833-845,972-998`; UI pass già pubblicati in `e5deb6b` e
`docs/ROADMAP.md:25-26`.

Verifica automatica del fit: casi con shell flottante, drawer+inspector a
1600×900 e 1280×720, e crop documentato a 1200×720; il pan/zoom dell’utente non
viene resettato. Verifica manuale ancora pendente: screenshot della Mappa intera,
drawer aperto e chiuso, inspector aperto, zoom/pan, selezione/hover e picking
provincia.

Anti-pattern: niente modifiche TypeScript; non usare un offset pixel fisso
1600×900/390px; non applicare il fit ogni frame; non sovrascrivere pan/zoom;
niente restyling globale della shell o widget che riducano contrasto/click target.

## Phase 4 — Profili, packaging e verifica finale

**Come serve il primary goal:** consegna una grafica migliore che resta
utilizzabile su più prestazioni e si distribuisce ancora come app nativa
portabile.

Stato implementazione:

1. Restano riusati i profili grafici esistenti e la nave conserva il fallback
   procedurale.
2. GLB Kenney e PNG Blue Marble sono embedded; fonte, licenza e attribuzione sono
   riportate in `native/src/assets/ships/CREDITS.md` e
   `native/src/assets/earth/CREDITS.md`.
3. Non sono state aggiunte dipendenze Cargo; `docs/STATUS.md` e questa fotografia
   del piano riportano il branch rebased e i gate aggiornati.

Riferimenti: `native/src/settings.rs:36-90,248-282,402-422`,
`native/src/view.rs:10-87`, `docs/ARCHITECTURE.md:98-112`,
`docs/BUILD.md:41-49`, `docs/DEPENDENCIES.md`.

Gate indipendenti più recenti sul branch `feat/native-visual-upgrade` basato su
`e5deb6b` (2026-12-25). Il risultato storico di 304 test appartiene al checkpoint
`e5deb6b`; il branch rebased riporta 325:

- `cargo fmt --check` → exit 0
- `cargo clippy --all-targets -- -D warnings` → exit 0
- `cargo test` → 325 passed, 0 failed, 0 ignored
- `cargo build --release --locked` → exit 0; EXE release di 140.395.008 byte
- Verificatore indipendente: byte esatti del GLB (106.856 byte) e della PNG
  (15.413.132 byte) trovati nell’EXE.
- Se si cambia configurazione/dipendenze: anche `cargo deny check`, solo dopo
  approvazione.
- Avvio manuale dell’EXE e screenshot dei percorsi indicati nella skill
  `visual-qa`, oltre a misure FPS/memoria, restano in attesa di Nicholas: GUI,
  passaggio Globo↔Mappa, orientamento/cucitura, picking, FPS e memoria non sono
  stati verificati a schermo o a runtime. Build verde non equivale ad accettazione.

Anti-pattern: non dichiarare “fatto” al posto di Nicholas; non committare,
pushare o pubblicare senza richiesta; non rimuovere o ripristinare il WIP esistente.

## Stima iniziale

Prima passata visuale: circa 20–40 ore, esclusi installazione/configurazione di
Blender, produzione/approvazione degli asset e ulteriori giri di direzione
artistica. La stima si restringe dopo aver scelto stile e hardware target.

## Fuori scope

- Motore diverso da Bevy o modifica della simulazione economica/politica.
- Modifiche a TypeScript o agli script legacy.
- Nuove crate o installazione automatica di Blender.
- Asset di terze parti senza licenza/fonte verificata.
- Commit, push, PR, tag o release.
