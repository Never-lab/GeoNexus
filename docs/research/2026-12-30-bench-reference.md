# Prima misura di riferimento del banco (#111)

Tre esecuzioni per scena, alternate, il 2026-12-30. Serve da confronto per le modifiche
successive: non dice se il gioco rispetta gli obiettivi di
[performance.md](../rules/performance.md).

## Condizioni

- `main` a `0a6f108` più questo banco, versione 1.7.0, `cargo build --release` con il profilo release
  predefinito di Cargo, Rust 1.99.1.
- Windows 11 Pro 26320, Ryzen 5 9600X (6 core, 12 thread), 64 GB di RAM, Radeon
  RX 6650 XT con driver 26.12.1, backend Vulkan.
- Finestra 1600×900 sul secondo monitor, qualità alta, nessun limite di FPS.
- **PC non libero:** altre due sessioni compilavano sullo stesso computer. L'ultima
  colonna riporta il carico medio della CPU durante ogni esecuzione, gioco compreso.

## Risultati

Tempi in millisecondi, una cifra per esecuzione. Lo scarto è (massimo − minimo) delle
mediane diviso la mediana centrale.

| Scena | Mediana | p95 | p99 | Scarto | Entità (mediana) | Tick (mediana) | CPU % |
|---|---|---|---|---|---|---|---|
| `globe-political` | 11,3 / 9,4 / 10,3 | 14,5 / 13,1 / 13,2 | 20,5 / 14,5 / 15,8 | 18% | 7813 | 8,2 / 8,3 / 7,8 | 82 / 66 / 76 |
| `globe-satellite` | 12,8 / 11,7 / 10,5 | 16,0 / 17,3 / 14,9 | 22,5 / 22,6 / 22,1 | 19% | 7813 | 11,1 / 11,4 / 9,8 | 92 / 80 / 70 |
| `map-war` | 10,8 / 12,4 / 10,8 | 23,8 / 16,8 / 15,6 | 83,2 / 22,0 / 20,8 | 15% | 8794 | 8,4 / 11,2 / 8,7 | 83 / 85 / 79 |
| `map-8x` | 13,7 / 14,1 / 13,7 | 22,2 / 21,4 / 31,3 | 27,6 / 24,9 / 71,2 | 3% | 8795 | 8,9 / 10,8 / 9,4 | 78 / 86 / 87 |

## Come leggerla

- Il giorno finale è lo stesso e le entità cambiano meno dello 0,1%: la scena si ripete.
- Con il PC sotto carico le mediane variano fino al 19%: una differenza più piccola non
  prova nulla. p99 e massimo sono ancora meno stabili.
- Alla velocità 1x si misurano solo 4 giorni: per il tick fa fede `map-8x` (38-39 giorni).
- Da ripetere a PC libero: `skipped: misura senza altre build, add when il PC è libero`.
