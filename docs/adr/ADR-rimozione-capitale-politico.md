# ADR — Rimozione del Capitale Politico (CP)

- **Stato**: Implementato in locale (in attesa di verifica visiva `#275` e playtest manuale `#277`)
- **Data**: 2027-01-01
- **Issue collegate**: `#266`–`#277` (Opzione A)

## Contesto

Il Capitale Politico (`political_capital`, `CP`) e il relativo modificatore di gabinetto (`cab_political_capital`) fungevano da valuta trasversale per quasi tutte le azioni interne ed estere. In pratica:

- duplicavano i vincoli già espressi da cassa, debito, consenso, stabilità, relazioni e cooldown;
- bloccavano scelte urgenti in situazioni di crisi o di opposizione (`#124`, `#130`, `#131`);
- creavano incentivi artificiali ad accumulare una barra astratta invece di ragionare su conseguenze reali (debito, consenso, credibilità, relazioni bilaterali, attrito tra partner).

Per `#266` è stata scelta l'**Opzione A**: rimuovere completamente `political_capital` e `cab_political_capital` come risorsa spendibile, sostituendoli con costi in cassa/relazioni dove sensato, cooldown per azione e per coppia di nazioni, credibilità/consenso come **conseguenza** e risposte sempre disponibili alle crisi ostili.

## Decisione

### Tabella di sostituzione (azione → vecchio costo CP → sostituzione / cooldown)

| Dominio / Azione | Vecchio costo CP | Sostituzione attuale | Cooldown / vincolo |
|---|---|---|---|
| **Economia** — manovra fiscale/spesa | 0 CP (già rimosso in `#240`) | Cassa, debito, consenso e curva di Laffer | Effetto immediato + conseguenze macro |
| **Energia** — espansione slot regionali | `REGION_EXPAND_COST_CP` | Costo in cassa (`REGION_EXPAND_COST_B`) | Limite `MAX_REGION_SLOTS`, pavimento cassa `-30B` |
| **Parlamento / Leggi** — proposta, concessioni, negoziazione, abrogazione | CP variabili + acconto/saldo `committed_bill_cp` | Concessioni in cassa (`concessions_cost_b`) + voto reale in Aula | Iter parlamentare 15–30g, un solo ddl attivo, fatica riforme |
| **Consiglio** — approvazione decisioni | `Decision.cost_cp` | Costo in cassa (finanziato a debito fino a tetto 320% PIL) | Nessun blocco CP; rifiuto solo al tetto debito |
| **Governo / Gabinetto** — nomina, rimozione, reclutamento tecnico, decreti, rapporto intelligence | CP variabili (`INTEL_REPORT_COST_CP`, 12 CP tecnico, ecc.) | Costo in cassa dove previsto + effetti su coesione/consenso | Cooldown per decreto e per rapporto intelligence |
| **Politica / Opposizione** — ostruzionismo, manifestazione, media, contro-manovra, sfiducia | 10–20 CP | Conseguenze su credibilità, slancio, stabilità e coesione | Cooldown per azione (es. 60g sfiducia), soglia consenso/stabilità |
| **Campagna** — comizi, dibattiti, blitz, tour, dossier, convention fondi | CP variabili (0 CP convention) | Fondi campagna (`funds_m`), rendimenti decrescenti su spam | Cooldown per azione; finestra 180g convention al governo |
| **Elezioni anticipate** | 15 CP | Nessun costo CP | Disponibile se voto oltre 95 giorni |
| **Diplomazia** — dialogo, condanna, aiuti, alleanza, federazione UE, trattati, vertici | 4–18 CP | Cassa dove prevista + variazioni di relazioni/stabilità | Cooldown per azione/vertice/trattato e requisiti relazionali |
| **Sanzioni (`#270`)** | 4–8 CP / 5 CP revoca | Nessun costo CP; impatto relazionale | **Un solo pacchetto attivo per coppia di nazioni** (revoca necessaria prima di imporne un altro) |
| **Guerra & Nexus** — dichiarazione, postura, aiuti bellici, cessate il fuoco, dottrine, scorta stretti, cyber/droni | 4–25 CP | Cassa, logoramento, relazioni, consenso e stabilità | Postura 30g, cooldown aiuti e operazioni Nexus |
| **Intelligence** — operazioni coperte | `cost_cp` (2–6 CP) | Punti intelligence (`IP`), cassa, requisiti infiltrazione/dossier | Cooldown per operazione/bersaglio e cap simultanee |
| **Crisi ed eventi (`#271`, `#273`)** | `required_cp` | Ogni scelta resta selezionabile (`required_cp = 0.0`); costi coperti da cassa/debito | `EVENT_MIN_INTERVAL_DAYS = 75`, `CRISIS_REPEAT_COOLDOWN_DAYS = 180` |

### Rimozione di `cab_political_capital`

Il campo `cab_political_capital` esisteva esclusivamente per alimentare la rigenerazione mensile dei CP (`monthly_political_capital_gain`). Con la rimozione della barra CP non ha più alcuna funzione di gioco né di bilanciamento; è stato eliminato da `NationEconomy` e `SeedNation`.

### Retrocompatibilità salvataggi (`#267`)

Né `NationEconomy` né `SeedNation` usano `#[serde(deny_unknown_fields)]`: i file di salvataggio precedenti e `world_2026.json` contenenti `political_capital` o `cab_political_capital` continuano a caricarsi senza errori e rimuovono automaticamente i campi obsoleti al salvataggio successivo (verificato dal test di round-trip in `native/src/save.rs`).

### Ritmo eventi e policy blocco clock (`#273`, `#274`)

- `EVENT_MIN_INTERVAL_DAYS = 75` (applicato sia a `dynamic_crisis` sia a `solar_storm`) e `CRISIS_REPEAT_COOLDOWN_DAYS = 180` riducono la frequenza dei popup lasciando disponibili le emergenze critiche.
- La policy di blocco clock in `native/src/ui/clock.rs` (`DecisionWindow`) è documentata esplicitamente: bloccano sempre solo `Outcome`, `Crisis`, `RedPhone` e `Finale`; `QuarterlyReport`, `BreakingNews` e `Council` dipendono dalle preferenze utente o sono chiudibili.

### HUD e UI (`#275`)

- `HudKpi::PoliticalCapital` è sostituito da **`HudKpi::Credibility`** (`Credibilità`, letta da `world.campaign.credibility` su scala `0–100`, soglia neutra `65`, con stato `< 35` pericolo / `< 55` avviso / `≥ 55` ok e breakdown dedicato).
- Tutte le etichette visibili `CP` / `Capitale Politico` e le letture di `political_capital` / `committed_bill_cp` sono state rimosse da `native/src/ui/`.

## Verifiche manuali residue

- Acquisizione screenshot prima/dopo HUD (`#275`, `visual-qa`).
- Playtest manuale completo 2027–2036 (`#277`).
