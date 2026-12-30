# Grafo del progetto

**Italiano** · [English](en/GRAPH.md)

Il grafo collega codice Rust, script e documentazione. È generato con graphify, sta in
`graphify-out/` e serve soprattutto agli agenti per orientarsi senza leggere tutto.

| File | Uso |
| --- | --- |
| `graphify-out/graph.json` | Dati del grafo: è il file da interrogare |
| `graphify-out/GRAPH_REPORT.md` | Report: nodi centrali, comunità, collegamenti |
| `graphify-out/manifest.json` | Stato dei file già letti, per gli aggiornamenti |

## Aggiornare

Dalla radice, dopo modifiche al codice o alla documentazione:

```powershell
graphify update .
```

Il comando può creare anche `graphify-out/graph.html`: è ignorato da git, perché con
migliaia di nodi è inutilizzabile. Se il codice è diminuito, `graphify update` rifiuta di
rimpicciolire il grafo: aggiungere `--force`. La copia di riserva
`graphify-out/AAAA-MM-GG/` che può comparire non va committata.

L'aggiornamento non usa modelli linguistici né chiavi API. Dei documenti legge titoli e
struttura, non il significato del testo.

## Interrogare

```powershell
graphify query "come avanza il giorno di simulazione"
graphify explain "NationEconomy"
graphify path "economy.rs" "war.rs"
graphify affected "NationEconomy"
```

Il grafo non sostituisce `cargo fmt`, `cargo clippy`, i test o la build.
