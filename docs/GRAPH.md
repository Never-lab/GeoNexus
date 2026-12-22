# Grafo del progetto

Il grafo è generato con graphify e sta in `graphify-out/`.

| File | Uso |
| --- | --- |
| `graphify-out/graph.html` | Grafo interattivo, da aprire nel browser |
| `graphify-out/GRAPH_REPORT.md` | Report: nodi centrali, comunità, collegamenti |
| `graphify-out/graph.json` | Dati del grafo |

Dopo modifiche al codice o alla documentazione:

```bash
graphify update .
graphify export html
```

`graphify update` ricalcola il grafo dai file del repo. Non sostituisce typecheck, test o la build degli EXE.
