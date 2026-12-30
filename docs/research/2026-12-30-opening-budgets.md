# Bilanci di apertura delle grandi economie (2026-12-30, issue #114)

**Fonte:** FMI, *World Economic Outlook* (ottobre 2026), indicatore `GGXCNL_NGDP`
(General government net lending/borrowing, % del PIL), letto il 2026-12-30 da
`https://www.imf.org/external/datamapper/api/v1/GGXCNL_NGDP`.

## Metodo

Il modello calcola entrate e uscite da sei aliquote e sette voci di spesa. Non vede
contributi sociali, bilanci di Stati ed enti locali e redditi patrimoniali: da qui i
disavanzi iniziali irrealistici. `off_model_revenue_share` (`native/src/economy.rs`)
aggiunge alle entrate una quota fissa del PIL, positiva o negativa, solo per i Paesi
lontani più di 2 punti dal dato FMI 2026. È una calibrazione, non un dato pubblicato.

La quota della Russia sostituisce le royalty sugli idrocarburi, che il modello riconosce
solo in pace: a guerra finita vale la maggiore delle due, non la somma.

## Risultato

Saldo annuo in % del PIL. Il default è il primo di un giocatore passivo: scenario Sandbox,
seme 7, 1460 giorni, eventi non simulati.

| Paese | FMI 2026 | Prima | Dopo | Quota aggiunta | Default prima | Default dopo |
|---|---:|---:|---:|---:|---:|---:|
| Stati Uniti | −8,5 | −14,5 | −7,6 | +5,4 | 120 | 240 |
| Giappone | −1,4 | −10,7 | −0,6 | +8,5 | 120 | 510 |
| Russia | −3,2 | −12,6 | −3,3 | +8,5 | 150 | nessuno |
| Corea del Sud | −1,3 | −9,6 | −1,1 | +7,5 | 270 | nessuno |
| Francia | −5,4 | −7,7 | −5,1 | +2,1 | 270 | 360 |
| Cina | −8,0 | −7,6 | −7,6 | – | 270 | 270 |
| Italia | −2,9 | −3,7 | −3,7 | – | 390 | 390 |
| Regno Unito | −3,8 | −3,1 | −3,1 | – | 540 | 540 |
| Spagna | −2,4 | −3,1 | −3,1 | – | 540 | 540 |
| India | −7,5 | +0,5 | −7,7 | −7,3 | 690 | 300 |
| Brasile | −8,1 | −1,3 | −8,5 | −6,2 | nessuno | 330 |
| Germania | −4,3 | −0,5 | −4,4 | −3,5 | nessuno | 450 |

India, Brasile e Germania diventano più difficili: prima partivano con conti molto
migliori di quelli reali.

Il test `issue114_large_economies_open_on_the_imf_balance_and_leave_time_to_govern`
(`native/src/sim.rs`) fissa una distanza massima di 1 punto dal dato FMI e nessun default
passivo prima del giorno 240.
