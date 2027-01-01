---
trigger: glob
globs: "native/**/*.rs, native/Cargo.toml, native/Cargo.lock, native/assets/**, .github/workflows/*.yml"
description: "Regole obbligatorie per FPS, frame time, simulazione, memoria, asset e I/O: lavoro per frame limitato, stato senza copie, risorse bounded e misure prima/dopo."
---

# Performance, memoria e responsività

Obiettivo: interazione immediata e simulazione veloce in build release. Gli FPS medi,
una build verde o uno screenshot non bastano a dimostrare una migliore performance.

## Regole non negoziabili

1. **Misura prima di ottimizzare.** Per sistemi `Update`, tick, salvataggi, avvio,
   asset o shader registra scenario, hardware, commit, profilo e tempi prima/dopo.
   Se manca la misura scrivi `skipped: <misura>, add when <strumento/scenario>`: non
   dichiarare un miglioramento.
2. **Niente lavoro invisibile.** Un sistema non deve aggiornare entità, mesh,
   materiali o layout di una vista nascosta, di una scheda chiusa o di una fase non
   attiva. Usa run condition e change detection senza riscrivere risorse immutate.
3. **Niente asset nel frame.** Mesh, materiali, texture, font, immagini ridimensionate,
   modelli e geometrie geografiche si creano all'inizializzazione o al cambio di un
   dato, poi si riusano tramite handle. Mai crearli o decodificarli a ogni frame.
4. **Niente copie calde ingiustificate.** Nei percorsi per frame/tick evita `clone`,
   `collect`, ordinamenti e ricostruzioni di collezioni intere. Indicizza per ID invece
   di ripetere ricerche lineari annidate. La formattazione UI necessaria resta ammessa,
   ma non deve generare report o dataset completi a ogni frame.
5. **Complessità esplicita.** Loop quadratici su nazioni, province, fronti, entità o
   voci UI richiedono un limite dimostrato e una misura; altrimenti usa indici, code o
   aggiornamenti incrementali. Le collezioni live devono avere un tetto o eviction.
6. **I/O fuori dal frame critico.** Nessuna scansione di cartelle, deserializzazione
   completa, scrittura o generazione pesante nel thread di rendering. Salva/carica in
   modo atomico, valida al caricamento e usa attività asincrone quando il costo è
   percettibile. Non bloccare input e clock in attesa dell'I/O.
7. **Memoria con un solo proprietario.** Lo stato autorevole resta nell'ECS; non
   introdurre copie parallele in risorse, snapshot o buffer senza una prova di
   regressione. Separa dati freddi e caldi solo quando riduce copie o RAM misurata.
8. **Streaming al posto giusto.** Un byte/memory stream serve per persistenza e
   caricamento incrementale, non come stato casuale della simulazione. Non usare
   memory mapping, arena, slab, pool, SoA o double buffering come refactor preventivi:
   richiedono benchmark comparativo e mantenibilità almeno equivalente.
9. **Risorse bounded.** Particelle, VFX, notizie, cache, entity e handle devono avere
   limiti e pulizia verificabili. Nascondere un oggetto non equivale a liberarlo;
   controllare anche residenza CPU/GPU e dimensioni delle texture decodificate.
10. **Qualità che riduce costo reale.** Ogni profilo grafico deve modificare carichi
    misurabili (post-processing, LOD, ombre, particelle, texture o aggiornamenti), non
    solo etichette di impostazione. Il comportamento della simulazione non cambia.

Per i modelli 3D (limiti, condivisione, distanze) vale anche [`asset-e-motore.md`](asset-e-motore.md).

## Budget iniziali di accettazione

Sono obiettivi di progetto, **non misure dello stato attuale**. I confronti usano le
scene di `--bench` (`docs/BUILD.md`), più esecuzioni alternate e la variabilità dichiarata.

| Percorso | Budget iniziale |
|---|---|
| Frame release, 1600×900, GPU di riferimento GTX 1650 | p95 ≤ 16,7 ms; p99 ≤ 33,3 ms dopo warm-up |
| Risposta a un comando UI | p95 ≤ 50 ms; nessun I/O sincrono nel percorso |
| Giorno normale di simulazione | p95 ≤ 1 ms, copie comprese, seed fisso |
| Chiusura mensile | p95 ≤ 8 ms, seed e scenario fissi |
| Elenco di 10 salvataggi | < 100 ms oppure lavoro fuori dal thread principale (#104) |
| Cicli vista/menu/carica ripetuti | dopo warm-up, nessuna crescita monotona; delta RAM ≤ 5% e conteggi entity/handle di nuovo al baseline |

Una modifica non peggiora i budget esistenti senza una motivazione esplicita e una
nuova misura approvata. CPU, RAM e VRAM si riportano separatamente.

## Verifica obbligatoria nelle PR performance-sensitive

Sono performance-sensitive le modifiche a sistemi Bevy, clock/simulazione, UI per frame,
save/load, avvio, asset, shader, qualità grafica e dipendenze/build.

1. Esegui i gate Rust già richiesti da `AGENTS.md`.
2. Allega prima/dopo sulla stessa build release e scena: durata, seed, hardware,
   p50/p95/p99 del frame o del tick; per memoria indica working set/VRAM ed entità.
3. Per la simulazione dimostra parità dei risultati su almeno 360 giorni a parità di
   seed, oltre ai test di regressione mirati.
4. Per caricamenti e salvataggi misura anche latenza percepita, dimensione dei dati e
   comportamento con file corrotti; non sacrificare la validazione per la velocità.
5. Per rendering/UI allega il percorso manuale eseguito. Nicholas mantiene
   l'approvazione visiva/uditiva finale.

## Backlog senza duplicati

Prima di aprire una issue performance leggi titoli **e corpi** delle issue e PR aperte.
Classifica il finding come `già coperto`, `da integrare`, `dipendente` o `nuovo`.
Aggiorna/commenta la issue esistente quando il codice aggiunge solo un altro esempio
dello stesso difetto; apri una nuova issue solo per un intervento indipendente e con
criteri di accettazione misurabili. Decisione architetturale:
[`../adr/0003-performance-memoria.md`](../adr/0003-performance-memoria.md).
