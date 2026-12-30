# ADR 0003 — Budget di performance e memoria senza stream nello stato caldo

- Data: 2026-12-30
- Stato: accettata (direttiva di sessione: gioco rapido e responsive, simulazioni
  veloci, regole preventive e analisi dedicata a FPS, carico e memoria)

## Contesto

Il motore Bevy/egui contiene rendering continuo, simulazione di 173 nazioni, asset
embedded, audio PCM e salvataggi JSON. Le issue #104, #105, #106, #110 e #111 mostrano
già costi di I/O, copie dello stato, change detection, texture residenti e assenza di
un banco di misura ripetibile. Ottimizzare questi percorsi con una riscrittura generale
della memoria rischierebbe duplicazione dello stato e codice più difficile da mantenere.

## Decisione

1. **L'ECS resta lo stato autorevole e caldo.** Componenti e risorse Bevy conservano i
   dati usati dalla simulazione. Prima si eliminano cloni e write-back non necessari
   (#105), poi si valuta una separazione fra dati caldi e freddi con misure.
2. **Niente memory stream come modello di esecuzione.** Serializzare lo stato in byte
   per leggerlo durante il tick aggiungerebbe encoding/decoding e accessi indiretti;
   non è una risposta agli FPS né alla latenza di input.
3. **Streaming solo per I/O.** L'elenco dei save usa metadati leggeri (#104); lettura e
   scrittura complete sono bufferizzate, validate e atomiche. Una deserializzazione da
   reader riduce copie intermedie, ma non elimina la memoria del mondo caricato.
4. **Asset con ownership e residenza esplicite.** Mesh, materiali e texture sono
   condivisi tramite handle. La copia CPU viene mantenuta solo quando serve a picking,
   rigenerazione o lettura; il trattamento delle texture è misurato in #110.
5. **Strutture alternative solo dopo un benchmark.** SoA, arena/slab, pool, double
   buffering e memory mapping non sono scelte predefinite. Si accettano soltanto se il
   confronto mostra un beneficio rilevante senza peggiorare determinismo, ownership e
   manutenzione. Pool e reuse sono candidati per VFX ad alto churn, non per tutto.
6. **Budget e prove prima/dopo obbligatori.** I budget iniziali e i dati richiesti alle
   PR sono in `docs/rules/performance.md`; #111 fornisce il banco ripetibile e la
   profilazione. La media FPS non sostituisce percentile di frame time e memoria.

## Alternative scartate

- **Un unico buffer serializzato/memory-mapped per tutto il mondo:** accesso casuale
  complesso, migrazioni dei save più fragili, nessun beneficio dimostrato.
- **Riscrittura immediata in SoA o in una risorsa monolitica:** ampio refactor prima di
  eliminare le copie già individuate e senza baseline comparabile.
- **Streaming audio/texture avviato indiscriminatamente:** sposta il costo su I/O e
  sincronizzazione; va scelto per singolo asset dopo avere misurato RAM e VRAM.
- **Ottimizzazioni basate sul solo codice statico:** il codice individua ipotesi e
  complessità, ma i miglioramenti si dichiarano solo con una misura eseguita.

## Conseguenze

- Le modifiche al tick devono mantenere lo stesso risultato a parità di seed e la change
  detection necessaria a mappa e confini.
- Ogni cache o pool documenta limite, invalidazione e prova di rilascio/reuse.
- Le PR di performance riportano hardware, build, scena, percentili e memoria prima/dopo.
- Nuove crate per profiling, allocatori, compressioni o memory mapping seguono la
  politica dipendenze e richiedono approvazione esplicita.
