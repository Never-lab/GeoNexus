---
trigger: glob
globs: "docs/*-2026-*.md, docs/TRACK-MIGRAZIONE-NATIVA.md, AGENTS.md"
description: "Aggiornamento grafo dopo cambiamenti upstream/main: assicura che graphify sia stato eseguito e che i riferimenti nei documenti siano accurati."
---

# Aggiornamento grafo dopo cambiamenti upstream/main

Ogni volta che il branch `upstream/main` viene integrato (merge o rebase) o ci sono modifiche significative al codice/docs, **deve** essere eseguito l'aggiornamento del grafo per mantenere i riferimenti nei documenti sincronizzati e utilizzabili.

## Comando obbligatorio

Eseguire dalla radice del repository:

```bash
graphify update .
git restore graphify-out/graph.html
```

`graph.html` non si aggiorna più: con migliaia di nodi è inutilizzabile. Il secondo
comando annulla la copia che `graphify update` riscrive da solo. Dettagli e query in
`docs/GRAPH.md`.

`graphify update` ricalcola il grafo dai file del repo. Non sostituisce `cargo fmt`, `cargo clippy`, i test o la build EXE.

## Verifica post-aggiornamento

Dopo l'esecuzione, controlla quanto segue e segna con `✅` o ❌ in `docs/STATUS.md` o nel track di migrazione:

- [ ] **Nodi chiave presenti**: `NationEconomy`, `IntelState`, `DiplomacyState`, `ActiveWars`, `orbit_camera`, `economy.rs`, `war.rs`
- [ ] **Community principali identificate**: almeno 10 community devono avere nodi (se tutte vuote, grafo danneggiato)
- [ ] **Nessun nodo isolato critico**: < 50 nodi con ≤1 connection (se ce ne sono molti, il grafo non cattura le connessioni reali)
- [ ] **Riferimenti nei .MD aggiornati**: `GRAPH.md`, `docs/STATUS.md`, `docs/TRACK-MIGRAZIONE-NATIVA.md` riflettono le ultime community/nodi

## Se il grafo non è utile

Se dopo l'aggiornamento riscontri che:
- I nodi non corrispondono ai moduli reali del progetto
- Le community sono tutte "thin" (<3 nodi)
- I collegamenti non hanno senso per il tuo workflow

Allora **puoi** disabilitare l'esecuzione automatica e lasciare il grafo generato una tantum, ma **non** cancellare i file `graphify-out/` poiché contengono dati utili per future analisi.

## Integrazione nel workflow

1. **Dopo merge/rebase su `upstream/main`**: eseguire `graphify update .`
2. **Controllare velocemente**: aprire `graphify-out/GRAPH_REPORT.md` e verificare i nodi principali
3. **Aggiornare la documentazione**: se i nodi/community sono cambiati, aggiornare i riferimenti in `GRAPH.md` e negli altri `.MD` files
4. **Segnalare in STATUS.md**: annotare se il grafo è stato aggiornato e se i riferimenti sono corretti

## Perché questa regola

- Evita che il grafo diventi "dati di scarto" non usati
- Assicura che le query veloci in `GRAPH.md` siano basate su dati reali corrente
- Risparmia tempo: invece di chiedere "quali moduli connette X?", il grafo ti dà la risposta in 2 secondi
- Mantiene la coerenza tra codice, documentazione e grafo strutturale