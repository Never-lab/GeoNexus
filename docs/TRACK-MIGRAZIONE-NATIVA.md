# Track di migrazione nativa — web (TypeScript) → Rust (Bevy/egui)

Obiettivo: portare 1-1 i 4 blocchi richiesti senza omissioni di concetti.
Ogni concetto del sorgente web (`src/`) deve avere una riga in questo track con:
concetto web (file:riga), comportamento/formula, stato nativo, implementazione nativa
(file:riga), test/evidenza, stato finale. Stati ammessi: `portato`, `già presente`,
`non applicabile` (solo con motivazione esplicita), `mancante`.

Regole del track:
- Una sezione per blocco, aggiornata dal subagent del blocco e verificata dal lead in code review.
- Riferimenti web e nativi con file:riga reali (verificati in sessione).
- Nessun concetto del sorgente web del blocco può restare senza riga.
- La code review di fine blocco è registrata nella sezione "Review Blocco N".

## Stato blocchi

| Blocco | Titolo | Stato implementazione | Code review | Note |
|---|---|---|---|---|
| 1 | Comando di Guerra e Capitolazione (war.rs, ui.rs, picking.rs) | implementato | completa 24/12 (PASS con 2 fix) | 5 requisiti; 136 test verdi; verifica visiva Nicholas in attesa |
| 2 | Governo, Gabinetto e Missioni Ministeriali (cabinet.rs, ui.rs) | da fare | da fare | 5 requisiti |
| 3 | Diplomazia 1.1.0, Parlamento ed Economia in UI (foreign.rs, laws.rs, ui.rs) | da fare | da fare | 5 requisiti |
| 4 | Shell di partita, Salvataggi, Audio e Comandi (ui.rs, save.rs) | da fare | da fare | 5 requisiti |

---

## Blocco 1 — Comando di Guerra e Capitolazione

Sorgenti web di riferimento: `src/engine/war.ts`, `src/engine/systems.ts`,
`src/components/WarPanel.tsx`, `src/engine/war.test.ts`,
`src/components/WorldMapHOI4.tsx` (colore controllore), `src/components/Globe3D.tsx` (colore controllore).

Requisiti utente:
1. Ordini di campagna (`setWarDirective` / `setWarPriority`): direttiva (Tenere / Pressione limitata / Offensiva) e priorità rinforzi (Auto / Alta / Media / Bassa); lo stato maggiore ricalcola lo schieramento del player (niente più 54/41/27 fisso).
2. Trattato di pace a capitolazione (`settleWarTreaty`): a vittoria scegli Status quo, Riparazioni, Occupazione o Annessione; la capitolazione non blocca più il fronte senza uscita.
3. Briefing tattico (`frontBrief`): barre Controllo / Aria / Mare / Rifornimento e diagnosi cause del fronte nel pannello Guerra.
4. Difesa alleati dinamica (`allyDefenseBonus`): ricalcolo al variare di alleanze e relazioni (>= +40), non più snapshot statico d'apertura.
5. Colore controllo territoriale (`controller_iso`): su mappa piatta e globo gli Stati occupati/annessi prendono il colore del controllore.

### Inventario 1-1 concetti (compilato dal subagent, verificato in review)

| ID | Concetto web (file:riga) | Comportamento / formula | Stato prima | Nativo (file:riga) | Test | Stato |
|---|---|---|---|---|---|---|
| A01 | `WAR_DECLARE_COST = 25` (`war.ts:15`) | Costo dichiarazione guerra 25 CP | presente (letterale 25 in `foreign.rs`) | `war.rs:7`, usato in `foreign.rs:247-303` e `ui.rs:1758` | `war::labels_and_default_commit_match_typescript` (`war.rs:1082`), `foreign::declare_war_and_peace_costs_match_war_and_diplomacy` (`foreign.rs:582`) | portato |
| A02 | `PEACE_COST = 10` (`war.ts:16`) | Costo proposta di pace 10 CP | presente (letterale 10 in `foreign.rs`) | `war.rs:8`, usato in `foreign.rs:315-322` e `ui.rs:1167` | `foreign::declare_war_and_peace_costs_match_war_and_diplomacy` (`foreign.rs:582`) | portato |
| A03 | `defaultForces(nation)` (`war.ts:26-34`) | land `round2(clamp(mil,8,100))`; air `round2(clamp(mil*(0.62+min(0.28,tech*0.12)),6,100))`; sea `round2(clamp(mil*0.74,5,100))`; mil 0 -> 40; tech endowment[5] | presente | `war.rs:225-232` `default_forces`, usata da `recover_forces` (`war.rs:849`) | test indiretti `economy::russia_ukraine_front_matches_the_typescript_war` (`economy.rs:2642`) | già presente |
| A04 | `DIRECTIVE_LABEL` (`war.ts:36-40`) | hold `Tenere`, limited `Pressione limitata`, offensive `Offensiva` | assente | `war.rs:12-30` enum `CampaignDirective` + `label()` + `ALL` | `war::labels_and_default_commit_match_typescript` (`war.rs:1082`) | portato |
| A05 | `PRIORITY_LABEL` (`war.ts:42-47`) | auto `Auto`, high `Alta`, medium `Media`, low `Bassa` | assente | `war.rs:33-52` enum `ReinforcementPriority` + `label()` + `ALL` | `war::labels_and_default_commit_match_typescript` (`war.rs:1082`) | portato |
| A06 | `staffCommit(directive, effort)` (`war.ts:49-61`) | mix hold 0.38/0.42/0.28, offensive 1.0/0.88/0.58, limited 0.72/0.55/0.36; ogni ramo `round(clamp(effort*mix,0,100))` | assente | `war.rs:234-245` `staff_commit` | `war::directive_recomputes_player_commit_and_gates_requests` (`war.rs:1114`), `war::single_front_priority_efforts_match_web` (`war.rs:1192`) | portato |
| A07 | `defaultCommit()` (`war.ts:63-65`) | `staffCommit('limited',75)` = land 54, air 41, sea 27 | valori fissi 54/41/27 | `war.rs:247-249` `default_commit`; usato in `foreign.rs:280-281` e `economy.rs:2477` opening | `war::labels_and_default_commit_match_typescript` (`war.rs:1082`), `foreign::declare_war_and_peace_costs_match_war_and_diplomacy` (`foreign.rs:582`) | portato |
| A08 | `landMobility(iq)` (`war.ts:67-69`) | `clamp(0.38+(iq/100)*0.78,0.38,1.16)` | presente | `war.rs:251-253` `land_mobility` (pub) | `war::side_power_and_front_brief_match_typescript_rules` (`war.rs:1524`) | già presente |
| A09 | `fuelReadiness(nation)` (`war.ts:71-76`) | energy `clamp(0.45+reserve*0.5,0.4,1.15)`; oil `clamp(1-shortage/140,0.35,1.05)`; `round2(product)` | presente | `war.rs:255-259` `fuel_readiness` (pub) | `war::side_power_and_front_brief_match_typescript_rules` (`war.rs:1524`) | già presente |
| A10 | `ensureNationWar` / `ensureWorldWar` (`war.ts:78-108`) | normalizza `forces` e `WarRecord` di tutti i fronti con default web | parziale (nessun backfill al load) | `economy.rs:2477-2511` opening completo; `war.rs:144-146` `ensure_war_record`; `save.rs:130-134` sync fasi e allocation al load; default serde su campi nuovi | `save::old_save_without_war_orders_loads_with_web_defaults` (`save.rs:367`), `war::old_save_defaults_new_war_fields_and_keeps_occupied_flag` (`war.rs:1784`) | portato |
| A11 | `ensureWarRecord(war)` (`war.ts:85-96`) | default commit, direttive limited, priorità auto, phase fighting; retrocompatibilità | assente (campi nuovi mancanti) | `war.rs:103-146` `WarFront` con `#[serde(default)]` su start_day/direttive/priorità/phase/capitulated/winner/loser + `sync_phase`; `foreign.rs:275-290` nuovo fronte | `war::old_save_defaults_new_war_fields_and_keeps_occupied_flag` (`war.rs:1784`) | portato |
| A12 | `findWar(state, isoA, isoB)` (`war.ts:110-116`) | cerca fronte tra due ISO in entrambe le direzioni | presente (`at_war`, `involves` primo fronte) | `war.rs:203-219` `ActiveWars::at_war`/`involves`; UI itera tutti i fronti (`ui.rs:1730-1808`) | `war::ceasefire_refusal_matches_web_messages` (`war.rs:1627`) | già presente |
| A13 | `playerFrontProgress(war, playerIso)` (`war.ts:118-120`) | `attackerProgress` se player attaccante, altrimenti `-attackerProgress` | assente (UI mostrava progresso grezzo) | `war.rs:261-267` `player_front_progress`; usato in `front_brief` (`war.rs:610`), UI (`ui.rs:1812`), ceasefire (`war.rs:871`) | `war::ceasefire_refusal_matches_web_messages` (`war.rs:1627`), `war::side_power_and_front_brief_match_typescript_rules` (`war.rs:1524`) | portato |
| A14 | `sideCombatPower(...)` (`war.ts:127-149`) | ready `1-exh*0.004`; mobility/theater/fuel; land/air/sea e total `land*1.15+air*0.7+sea*0.55`; ritorna componenti | parziale (solo f64) | `war.rs:180-188` `SideCombatPower`; `war.rs:283-308` `side_combat_power`; `advance_wars` usa `.total` (`war.rs:985-995`) | `war::side_power_and_front_brief_match_typescript_rules` (`war.rs:1524`) | portato |
| A15 | `committedElsewhere` (`war.ts:151-164`) | somma branch delle altre guerre del player | assente | `war.rs:505-523` `committed_elsewhere`, usato da `set_commit` (`war.rs:565`) | `war::set_commit_checks_shared_pool_and_gates` (`war.rs:1226`) | portato |
| A16 | `aiCommit(nation, role)` (`war.ts:166-173`) | land 72/78; air `round(clamp(38+fuel*22,20,70))`; sea `round(clamp(18+fuel*16,10,45))` | presente | `war.rs:790-797` `ai_commit` | `economy::russia_ukraine_front_matches_the_typescript_war` (`economy.rs:2642`) | già presente |
| A17 | `withCommit`/`directiveOf`/`priorityOf` (`war.ts:175-186`) | helper lato attacker/defender; default limited/auto | assenti | `war.rs:354-418` `commit_of`, `directive_of`, `priority_of`, `with_order`, `with_commit` | usati in tutti i test ordini (`war.rs:1114`, `1175`, `1226`) | portato |
| A18 | `priorityWeight` (`war.ts:188-192`) | high 3, low 1, auto/medium 2 | assente | `war.rs:378-384` `priority_weight` | `war::labels_and_default_commit_match_typescript` (`war.rs:1082`), `priority_splits...` (`war.rs:1175`) | portato |
| A19 | `singleFrontEffort` (`war.ts:194-199`) | high 100, medium 70, low 40, auto 75 | assente | `war.rs:386-393` `single_front_effort` | `war::single_front_priority_efforts_match_web` (`war.rs:1192`) | portato |
| A20 | `allocatePlayerFronts` (`war.ts:213-238`) | fronti fighting del player; peso priorità; 1 fronte `singleFrontEffort`, altrimenti `round(100*w/sum)`; applica `staffCommit` | assente (commit fisso 54/41/27) | `war.rs:420-448` `allocate_player_fronts`; invocata in `foreign.rs:299`, `war.rs:900` (ogni tick), `save.rs:134`, `ui.rs:2557` | `war::priority_splits_multiple_fronts_and_caps_total_share` (`war.rs:1175`), `saved_orders...` (`war.rs:1744`) | portato |
| A21 | `requirePlayerFront` (`war.ts:240-255`) | gate governo + fronte fighting + fronte del player, messaggi web | assente | `war.rs:450-469` `require_player_front` (usato da set_directive/set_priority) | `war::directive_recomputes_player_commit_and_gates_requests` (`war.rs:1114`) | portato |
| A22 | `setWarDirective` (`war.ts:257-277`) | gate + aggiorna direttiva + allocate + messaggio `Direttiva: ... schiera le forze.` | assente | `war.rs:471-487` `set_directive`; UI `ui.rs:1962-1974` | `war::directive_recomputes_player_commit_and_gates_requests` (`war.rs:1114`) | portato |
| A23 | `setWarPriority` (`war.ts:279-299`) | gate + aggiorna priorità + allocate + messaggio `Priorità rinforzi: ...` | assente | `war.rs:489-503` `set_priority`; UI `ui.rs:1975-1987` | `war::priority_splits_multiple_fronts_and_caps_total_share` (`war.rs:1175`), `single_front_priority...` (`war.rs:1192`) | portato |
| A24 | `frontBrief` (`war.ts:301-351`) | control `round(clamp((progress+100)/2,0,100))`; air/sea share (50 se denom 0); supply `round(clamp(min(mob,fuel)*100,0,100))`; ownPower/enemyPower con bonus difensore; causes | assente | `war.rs:567-656` `front_brief` + `FrontBrief` (`war.rs:190-198`); UI `ui.rs:1874-1960` | `war::side_power_and_front_brief_match_typescript_rules` (`war.rs:1524`), `front_brief_enemy_power...` (`war.rs:1767`) | portato |
| A24b | Cause diagnostiche `frontBrief` (`war.ts:327-339`) | 7 cause italiane esatte con soglie 0.72/0.7/0.78/0.72/power+1/<=-20 | assenti | `war.rs:622-648` stringhe verbatim | `war::front_brief_reports_infrastructure_distance_and_power_causes` (`war.rs:1584`), `side_power...` (`war.rs:1524`) | portato |
| A25 | `setWarCommit` (`war.ts:353-396`) | gate governo/fronte/player; clamp+round 0..100; free = 100 - committedElsewhere per ramo; messaggi insufficienti; altrimenti aggiorna | assente | `war.rs:526-559` `set_commit` (API pubblica testata; UI usa direttive/priorità) | `war::set_commit_checks_shared_pool_and_gates` (`war.rs:1226`) | portato |
| A26 | `endHostilities` (`war.ts:398-423`) | winner exhaustion -20/stability +4; loser exhaustion -20/stability +2; relations reciproche -35; fine guerra | parziale (mancava relations -35) | `war.rs:658-685` `end_hostilities`; relazioni via `IntelState::set_relation_pair`; `war_count` al posto di `atWarWith` | `war::treaty_gates_and_terms_follow_web` (`war.rs:1356`), `treaty_annexation...` (`war.rs:1304`) | portato |
| A27 | `applyTreatyToNations` reparations (`war.ts:435-442`) | `paid=round2(min(max(0,treasury), max(2,gdp*0.04)))`; treasury loser -paid, winner +paid; endHostilities; messaggio `paga riparazioni per X.X miliardi.` | assente | `war.rs:702-714` | `war::treaty_gates_and_terms_follow_web` (`war.rs:1356`) | portato |
| A28 | `applyTreatyToNations` occupation/annexation (`war.ts:444-455`) | controller_iso=winner; occupation occupied/annexed; stability -8; endHostilities; messaggi | parziale (solo occupied bool, annexed mai impostato) | `war.rs:715-736`; `OccupationKind` (`war.rs:80-87`), campo `economy.rs:68-71`, helper `economy.rs:1284-1299`; guard `is_annexed()` in `intel.rs`/`diplomacy.rs`/`foreign.rs` | `war::treaty_annexation_transfers_control_and_ends_hostilities` (`war.rs:1304`), `treaty_occupation_sets_occupied_kind` (`war.rs:1457`) | portato |
| A29 | `applyTreatyToNations` status_quo (`war.ts:457-459`) | solo endHostilities; messaggio `Cessate il fuoco tra ... senza cessioni.` | parziale (solo armistizio automatico) | `war.rs:737-740` (termine firmabile + ramo AI) | `war::treaty_gates_and_terms_follow_web` (`war.rs:1356`), `advance_wars_ai_mutual...` (`war.rs:1721`) | portato |
| A30 | `settleWarTreaty` (`war.ts:461-498`) | gate governo/capitulated/winner player; applica termine; rimuove fronte; news war/warning `Trattato firmato: ...`; messaggio detail | assente | `war.rs:745-788` `settle_war_treaty`; UI `ui.rs:1996-2020` + news push; `WarNews` (`war.rs:164-177`) | `war::treaty_annexation_transfers_control_and_ends_hostilities` (`war.rs:1304`), `treaty_gates...` (`war.rs:1356`) | portato |
| A31 | `capitulation` (`war.ts:500-520`) | atkBroken/defBroken; entrambi -> vince progress>=0; entrambi esausti >88 -> vince progress>=0 | presente | `war.rs:817-847` `capitulation` | test indiretti `war::advance_wars_autoccupies...` (`war.rs:1697`), `advance_wars_capitulates...` (`war.rs:1658`) | già presente |
| A32 | `attrit` (`war.ts:522-532`) | land -0.035*(commit/100) clamp 4..100; air -0.03 clamp 3..100; sea -0.025 clamp 3..100 | presente | `war.rs:799-815` `attrit` | `economy::russia_ukraine_front_matches_the_typescript_war` (`economy.rs:2642`) | già presente |
| A33 | `recoverForces` (`war.ts:534-546`) | rate 0.04 in guerra / 0.1 pace; round2 blend verso defaultForces | presente | `war.rs:849-855` `recover_forces` | `economy::russia_ukraine_front_matches_the_typescript_war` (`economy.rs:2642`) | già presente |
| A34 | `advanceWars` (`war.ts:548-656`) | loop fronti; ramo capitulated non-player -> occupation+news critical; AI commit; potenze con ally bonus dinamico; delta/progress/intensity; exhaustion +0.25; attrit; player vince -> phase capitulated+winner/loser+news critical resta; altrimenti mutual>88: status_quo se abs(progress)<55 altrimenti occupation, news warning | parziale (senza news/relations, ally statico) | `war.rs:893-1042` `advance_wars`; `war.rs:900` allocate player; ritorna `Vec<WarNews>`; `economy.rs:281` -> UI `ui.rs:3116-3118` push NewsLog | `war::advance_wars_capitulates_player_win_until_treaty` (`war.rs:1658`), `advance_wars_auto_occupies...` (`war.rs:1697`), `advance_wars_ai_mutual...` (`war.rs:1721`) | portato |
| A35 | `ceasefireRefusal` (`war.ts:658-670`) | no guerra -> null; capitulated -> messaggio trattato; progress<-20 e exhaustion nemico<55 -> messaggio con progress/logoramento | parziale (messaggi abbreviati in `foreign.rs`) | `war.rs:857-881` `ceasefire_refusal`; chiamata `foreign.rs:312` | `war::ceasefire_refusal_matches_web_messages` (`war.rs:1627`) | portato |
| S01 | `capitalDistanceKm` (`systems.ts:70-80`) | Haversine R=6371 km | presente | `war.rs:310-318` `capital_distance_km` (pub) | `war::war_front_factor_and_ally_defense_bonus_are_dynamic` (`war.rs:1477`) | già presente |
| S02 | `warFrontFactor` (`systems.ts:82-85`) | `clamp(1.12-km/14000,0.38,1.08)` | presente | `war.rs:320-325` `war_front_factor` (pub) | `war::war_front_factor_and_ally_defense_bonus_are_dynamic` (`war.rs:1477`) | già presente |
| S03 | `allyDefenseBonus` (`systems.ts:87-97`) | per ogni altra nazione non in guerra, alleanza condivisa e relation>=40: +1; `min(0.18,count*0.03)` | assente (snapshot statico `ally_defense_bonus` da JSON) | `war.rs:331-352` `ally_defense_bonus(defender,nations,wars,intel)`; usata in `advance_wars` (`war.rs:988`) e `front_brief` (`war.rs:606-614`); vecchio campo `economy.rs:126-131` legacy ignorato (`#[serde(default)]`) | `war::war_front_factor_and_ally_defense_bonus_are_dynamic` (`war.rs:1477`), `front_brief_enemy_power_uses_dynamic_ally_bonus` (`war.rs:1767`) | portato |
| D01 | `declare_war` (`diplomacy.ts:616-705`) | gate annesso/controllato/guerra/CP>=25; CP-25, stability -10/unrest +8, gruppi -10/-8/-5, target stability -8, relation -100, war_count+, trattati chiusi, nuovo fronte startDay/intensity 65/default commit/direttive limited/priorità auto/phase fighting, allocatePlayerFronts, news war/critical | parziale (commit fissi, mancavano gruppi/news/allocate/messaggi) | `foreign.rs:222-303`; `declare_war_news` (`foreign.rs:353-370`); UI inspector label/costo/disabled `ui.rs:1146-1164`, UI news `ui.rs:2753-2789` | `foreign::declare_war_and_peace_costs_match_war_and_diplomacy` (`foreign.rs:582`), `war_and_peace_news_items...` (`foreign.rs:566`), `italy_foreign_actions...` (`foreign.rs:446`) | portato |
| D02 | `propose_peace` (`diplomacy.ts:707-773`) | gate guerra/rifiuto/CP>=10; CP-10; exhaustion -20 entrambi; stability +6 entrambi; unrest player -8; gruppi +5/+6/+4; relations -35; war_count-; rimuove fronte; news diplomacy/info `PACE FIRMATA...` | parziale (mancavano news/dettaglio rifiuto) | `foreign.rs:305-352`; `peace_news` (`foreign.rs:372-390`); UI inspector label/capitulated `ui.rs:1165-1174`, news `ui.rs:2780-2788` | `foreign::declare_war_and_peace_costs_match_war_and_diplomacy` (`foreign.rs:582`), `war_and_peace_news_items...` (`foreign.rs:566`) | portato |
| D03 | Bottoni guerra/pace inspector (`ForeignNationCard.tsx:809-828`) | in guerra: `Chiedi cessate il fuoco · 10 CP` o `Trattato dalla sezione Guerra`, disabled opposizione/capitulated; altrimenti `Dichiara Guerra · 25 CP` con `(ne hai N)` e disabled se CP insufficienti | parziale (bottoni semplici senza costi/stato) | `ui.rs:1146-1175` bottoni con label costo, `(ne hai N)`, disabled governo/CP/capitulated; engine `foreign.rs` valida | verificabile a vista; `foreign::declare_war_and_peace_costs...` (`foreign.rs:582`) | portato |
| D04 | Handler toast React (`App.tsx:997-1040`) | direttiva/priorità/trattato -> engine + toast success/warning | parziale (SaveNotice) | `ui.rs:2013-2046` notice da Ok/Err + footer `SaveNotice`; `ui.rs:2753-2789` | test engine `war.rs:1114`/`1356` | portato |
| T01 | `Nation` campi guerra (`types.ts:436-441`) | warExhaustion, forces, controllerIso, occupation occupied/annexed | parziale (solo occupied bool/annexed) | `economy.rs:59-75` `war_exhaustion`, `forces`, `controller_iso`, `occupied`, `occupation: Option<OccupationKind>` serde default, `annexed` legacy; helper `occupation_kind`/`is_annexed`/`under_foreign_control` (`economy.rs:1284-1299`) | `war::old_save_defaults_new_war_fields_and_keeps_occupied_flag` (`war.rs:1784`), `save::old_save_without_war_orders...` (`save.rs:367`) | portato |
| T02 | `NationForces` / `ForceCommit` (`types.ts:613-623`) | `{land,air,sea}` 0..100 | presente | `war.rs:148-160` | test tutti war/foreign | già presente |
| T03 | Enum `WarPhase`/`TreatyTerm`/`CampaignDirective`/`ReinforcementPriority` (`types.ts:625-631`) | fighting/capitulated; 4 termini; 3 direttive; 4 priorità, serde snake_case | assenti | `war.rs:12-99` | `war::labels_and_default_commit_match_typescript` (`war.rs:1082`), `old_save...` (`war.rs:1784`) | portato |
| T04 | `WarRecord` (`types.ts:633-649`) | id, attacker/defender, startDay, intensity, progress, commit/directive/priority per lato, phase, winner/loser opzionali | parziale (mancano direttive/priorità/phase/start_day; winner/loser String vuote) | `war.rs:103-142` `WarFront` con `#[serde(default)]`; niente campo id: selezione per indice e lookup per coppia (`at_war`); winner/loser stringa vuota=sentinella | `war::old_save_defaults_new_war_fields_and_keeps_occupied_flag` (`war.rs:1784`) | portato |
| T05 | `WorldState.activeWars` + `playerRole` (`types.ts:831-858`) | array guerre + ruolo player | presente | `ActiveWars` (`war.rs:103-219`) resource; ruolo `CampaignState.player_government` (`campaign.rs:16`), usato in `ui.rs:1741`, `foreign.rs:84` | save roundtrip esistente, `save::opening_world_is_a_valid_save` (`save.rs`) | già presente |
| UI01 | `WarPanel` gate `canGovAct`/`myWars` (`WarPanel.tsx:56-63`) | mostra guerre che coinvolgono player; azioni solo governo | assente | `ui.rs:1732-2122` `draw_tab_war` con `government = world.5.player_government` e filtro fronti player; `war_choice_button` `ui.rs:1643` disabled | verificabile a vista; `war::directive_recomputes...` gate opposition (`war.rs:1114`) | portato |
| UI02 | Card Comando (`WarPanel.tsx:77-92`) | testo comando, costo 25 CP/CP attuali, griglia Terra/Aria/Mare | assente | `ui.rs:1750-1789`; `war_stat` `ui.rs:1701` | a vista | portato |
| UI03 | Riga Infrastrutture/Energia (`WarPanel.tsx:65-66,88-91`) | `Infrastrutture X: terra al Y%. Energia e petrolio: aria e mare al Z%.` | assente | `ui.rs:1781-1788` usando `war::land_mobility`/`fuel_readiness` | `war::side_power...` (`war.rs:1524`) | portato |
| UI04 | Lista Conflitti attivi (`WarPanel.tsx:94-138`) | titolo `Conflitti attivi (N)`; ogni guerra `att vs def · tuo` con progresso relativo se player; click ispeziona nemico/defender | assente | `ui.rs:1794-1868`; iterazione tutti i fronti, progresso via `war::player_front_progress`, riga cliccabile | a vista; ONINSPECT | portato |
| UI05 | WarCard intestazione/label (`WarPanel.tsx:217-253`) | nemico, ruolo attaccante/difensore, giorni da start_day, `frontLabel` (>=55 Stai avanzando, <=-55 Il fronte arretra, >3 Leggero vantaggio, <-3 Leggero svantaggio, else Fronte fermo), Capitolazione; header cliccabile | assente | `ui.rs:1870-1951`; `war::front_label` (`war.rs:269-281`), `days = clock.day - start_day`, header `enemy_header` `ui.rs:1902-1915` | `war::side_power...` (`war.rs:1524`) label; a vista | portato |
| UI05b | `FlagBadge` nemico (`WarPanel.tsx:240`) | bandiera iso2 nemico 18px | assente | non replicato: `Nation` nativo non ha iso2 né asset bandiere (come resto shell nativa) | — | non applicabile (motivazione: dataset/widget bandiere assente nel crate nativo) |
| UI06 | Barra progresso fronte (`WarPanel.tsx:254-262`) | width clamp((progress+100)/2,2,100)% ; verde #6ea87d se >=0 altrimenti rosso #c25d5d | assente | `ui.rs:1952-1960` ProgressBar con ratio clamp 2..100%, colori theme `ACCENT_EMERALD`/`ACCENT_CRIMSON` | a vista | portato |
| UI07 | 4 meter Controllo/Aria/Mare/Rifornimento (`WarPanel.tsx:184-196,265-270`) | valori frontBrief; verde se >=50 altrimenti rosso; min 2% | assente | `war_meter` `ui.rs:1672-1699` + grid `ui.rs:1961-1975` | `war::side_power...` (`war.rs:1524`) | portato |
| UI08 | Potenze/logoramento/cause (`WarPanel.tsx:272-279`) | `Potenza X contro Y. Logoramento tuo Z% · loro W%.` + lista cause | parziale (solo logoramento selezione) | `ui.rs:1976-1990`; cause `brief.causes` | `war::front_brief_reports...` (`war.rs:1584`) | portato |
| UI09 | Bottoni Direttiva (`WarPanel.tsx:281-297`) | 3 bottoni, attivo primary, disabled se !governo | assenti | `ui.rs:1992-2004` con `war_choice_button` stato attivo/disabled; azione `ui.rs:2085-2089` | `war::directive_recomputes...` (`war.rs:1114`) | portato |
| UI10 | Bottoni Priorità (`WarPanel.tsx:298-312`) | 4 bottoni, attivo primary, disabled se !governo | assenti | `ui.rs:2005-2017`; azione `ui.rs:2090-2092` | `war::priority_splits...` (`war.rs:1175`) | portato |
| UI11 | Riga `Schierati: terra X, aria Y, mare Z.` (`WarPanel.tsx:313-315`) | commit lato player | assente | `ui.rs:2018-2022` con `war::commit_of` | `war::single_front...` (`war.rs:1192`) | portato |
| UI12 | Bottoni trattato (`WarPanel.tsx:30-35,319-333`) | se player vince: 4 bottoni Status quo/Riparazioni/Occupazione/Annessione, disabled !governo | assenti | `ui.rs:2023-2036` con `TreatyTerm::ALL`, azione `ui.rs:2093-2108` + news push | `war::treaty_annexation...` (`war.rs:1304`), `treaty_gates...` (`war.rs:1356`) | portato |
| UI13 | Messaggio sconfitta (`WarPanel.tsx:335-339`) | `Hai capitolato. Il vincitore impone l’occupazione.` | assente | `ui.rs:2037-2041` | a vista; ramo coperto da `advance_wars_auto_occupies...` (`war.rs:1697`) | portato |
| UI14 | Card Territori (`WarPanel.tsx:67-73,154-168`) | elenco nazioni con controllerIso==player&&iso!=player, `nome · annesso/occupato`, click ispeziona | assente | `ui.rs:2043-2083` con `occupation_kind`/`is_annexed`, bottoni cliccabili `ui.rs:2067-2080` | `war::treaty_annexation...` (`war.rs:1304`) | portato |
| ONINSPECT | `onInspectNation` cliccabile (`WarPanel.tsx:117-131,153-166,236-245`) | conflitti attivi: click -> nemico se fronte mio (attacker==player ? defender : attacker) altrimenti defender; header card -> nemico; territorio -> nazione occupata/annessa; tutti impostano nazione ispezionata | assente (solo label) | `ui.rs:1732-2122` `draw_tab_war` riceve `focus: &mut NationFocus`; conflitti riga cliccabile `ui.rs:1819-1866` (`focus.selected = Some(target_iso)`); header `ui.rs:1902-1915` (`enemy.iso_num`); territori `ui.rs:2067-2080` (`iso_num`); call site `ui.rs:424-432` passa `focus` | verifica a vista; compilazione/gate; nessun test UI automatizzato | portato |
| MAP01 | `resolveHoi4NationTint` colore controllore (`hoi4Palette.ts:331-361`) | political: `heldByOther` -> colore `controllerNation.isoNum`; lerp player/terra player verso (215,205,175) 0.08; altri modi ignorano controller | assente (solo nation_color iso) | `countries.rs:139-165` `effective_color_iso` + `political_base_color`; `paint_color_with_context` `countries.rs:167-178`; usato in recolor `countries.rs:204-296` per globo e mappa | `countries::controlled_territory_takes_controller_color` (`countries.rs:1222`), `player_and_player_held_get_warm_refinement` (`countries.rs:1258`) | portato |
| MAP01b | Banda interna `scaleRgb(base,0.65)` (`hoi4Palette.ts:416-418`) | inner border band più scura del 35% | assente | materiale/wash nativo usa singolo base_color + bordo fisso scuro preesistente; non parte del colore controllore richiesto | — | non applicabile (motivazione: grafica piatta/globo nativa senza layer band per-nazione; fuori requisito 5) |
| MAP02 | WorldMapHOI4 fingerprint/lookup controllore (`WorldMapHOI4.tsx:1387-1396,1481-1493`) | held list in bakeFingerprint politico; passa controllerNation al tint | assente | `countries.rs:204-296` firma include mode+player+controller list; map.rs spawn `map.rs:72-145` crea wash base poi recolor condiviso aggiorna anche MapSurface | `countries::controlled_territory...` (`countries.rs:1222`) | portato |
| MAP03 | Globe3D colore controllore (`Globe3D.tsx:562-590`) | `computeNationVisualColorInto` risolve tint con controllerNation, emissive=fill | assente | `countries.rs:204-296` recolor entrambe superfici via `NationPaint`; spawn globo `countries.rs:298-338` | `countries::controlled_territory...` (`countries.rs:1222`) | portato |
| MAP03b | Globe3D intensità emissive stato (`Globe3D.tsx:583-588`) | intensity 0.14 player / 0.2 atWar / 0.06 other, emissive=fill | parziale (unlit + emissive selezione/hover) | `picking.rs:201-216` `nation_look` selected/hover; niente intensity player/atWar nel materiale unlit preesistente | `picking::nation_look_prefers_selection_and_tints_hover` (`picking.rs:331`) | non applicabile (motivazione: materiali unlit nativi senza emissive per player/guerra, preesistente e fuori dal colore controllore) |
| MAP04 | Globe3D firma colore include controllore (`Globe3D.tsx:592-611`) | political sig `p/controllerIso/flags/ctrlIsPlayer`; altri modi senza controller | assente (recolor solo su mode change) | `countries.rs:204-251` firma `mode+player+controllers` (+ metriche per modi non politici) e skip se invariata | test impliciti recolor; `countries::controlled_territory...`; gate `cargo test` | portato |
| MAP05 | Globe3D applyCountryColors dipendenze (`Globe3D.tsx:828-917`) | ricalcola se cambia controller/player/mode; aggiorna materiale solo se sig cambia | assente | `countries.rs:204-296` trigger su `MapMode` changed o `Changed<NationEconomy>`, aggiorna `NationPaint.base` + material base/emissive via `nation_look`; copre trattato, guerra AI, save load, ritorno Politica | `save::old_save_without_war_orders...` (`save.rs:367`), `countries` test colori | portato |
| MAP06 | Alpha wash politico/altri modi (`WorldMapHOI4.tsx:1478-1479`) | interior alpha 0.46 political, 0.6 altri modi | presente | `countries.rs:180-197` `paint_alpha`/`with_paint_alpha`, mantenuto nel recolor (`countries.rs:277-285`) | `countries::non_politica...` (`countries.rs`) | già presente |
| MAP07 | WorldMapHOI4 hatch guerra (`WorldMapHOI4.tsx:1517-1520`) | tratteggio diagonale territori in guerra | assente | non previsto dal materiale piatto nativo (wash unico per nazione) | — | non applicabile (motivazione: fuori dal requisito 5 colore controllore; grafica hatch non portata) |
| N01 | News trattato (`war.ts:486-493`) | category war, severity warning, title `Trattato firmato: W e L`, body detail, nationIso loser | assente | `war.rs:745-788` `settle_war_treaty` -> `WarNews` (`war.rs:164-177`); UI push `ui.rs:2034-2037` | `war::treaty_annexation...` (`war.rs:1304`) | portato |
| N02 | News capitolazione player vince (`war.ts:631-638`) | category war, severity critical, title `L capitola davanti a W`, body `Il fronte è crollato. Dalla sezione Guerra puoi dettare il trattato.`, nationIso loser | assente | `war.rs:1008-1023` in `advance_wars`; push UI `ui.rs:3116-3118` | `war::advance_wars_capitulates_player_win_until_treaty` (`war.rs:1658`) | portato |
| N03 | News armistizio/cessione AI (`war.ts:645-652`) | severity warning; title `Armistizio tra A e D` se mutual altrimenti `L cede il fronte a W`; body detail | assente | `war.rs:1036-1061`; test body `senza cessioni` | `war::advance_wars_ai_mutual_exhaustion_is_status_quo_armistice` (`war.rs:1721`) | portato |
| N04 | News capitulated residuo non-player (`war.ts:570-577`) | category war, severity critical, title `Capitolazione: L`, body detail | assente | `war.rs:928-944` in `advance_wars` | coperto da logica `apply_treaty_to_nations` testata (`war.rs:1304`) | portato |
| N05 | News dichiarazione/pace (`diplomacy.ts:695-699,765-771`) | declare war/critical `ULTIMA ORA: ...`; peace/diplomacy/info `PACE FIRMATA tra ...` | assente | `foreign.rs:353-390` builder `WarNews`; UI push `ui.rs:2776-2788` | `foreign::war_and_peace_news_items_match_web_categories` (`foreign.rs:566`) | portato |
| TST01 | Test war: declares war 25 CP (`war.test.ts:17-41`) | 10 CP bloccato messaggio contiene 25; 40 CP ok, fronte 380/040, CP 15 | parziale (solo successo in foreign) | `foreign.rs:582-620` + `war.rs:1082` | `foreign::declare_war_and_peace_costs_match_war_and_diplomacy` (`foreign.rs:582`) | portato |
| TST02 | Test war: poor infrastructure/fuel (`war.test.ts:43-84`) | sideCombatPower weak land/fuel cut power; landMobility/fuelReadiness minori | assente | `war.rs:283-308`, test `war.rs:1524-1582` | `war::side_power_and_front_brief_match_typescript_rules` (`war.rs:1524`) | portato |
| TST03 | Test war: refuse peace losing/fresh enemy (`war.test.ts:86-112`) | progress -40 + enemy exhaustion 12 -> rifiuta | parziale (messaggio abbreviato) | `war.rs:857-881` + `war.rs:1627-1656` | `war::ceasefire_refusal_matches_web_messages` (`war.rs:1627`) | portato |
| TST04 | Test war: annex after capitulation (`war.test.ts:114-149`) | progress 99.6 + commit forte -> capitulated/winner 380; annexation controller 380, occupation annexed, no war | assente | `war.rs:1304-1354` + `1658-1695` + `foreign.rs` | `war::treaty_annexation...` (`war.rs:1304`), `advance_wars_capitulates...` (`war.rs:1658`) | portato |
| TST05 | Test war: directive -> staff (`war.test.ts:151-170`) | hold vs offensive: push land>hold land, directive offensive; hold auto 29/32/21, offensive 75/66/44 | assente | `war.rs:1114-1173` | `war::directive_recomputes_player_commit_and_gates_requests` (`war.rs:1114`) | portato |
| TST06 | Test war: high priority more land (`war.test.ts:172-193`) | high>low land; sum<=100 (effort 75/25 -> 54/18) | assente | `war.rs:1175-1190` | `war::priority_splits_multiple_fronts_and_caps_total_share` (`war.rs:1175`) | portato |
| TST07 | Test war: weak supply frontBrief (`war.test.ts:195-224`) | strained supply < baseline; cause contiene petrolio | assente | `war.rs:1524-1582` | `war::side_power_and_front_brief_match_typescript_rules` (`war.rs:1524`) | portato |

### Review Blocco 1
Gate verificati in sessione il 2026-12-24 (cartella `native/`, exit code 0 per tutti):
- `cargo fmt --check` → 0
- `cargo clippy --all-targets -- -D warnings` → 0
- `cargo test` → 136 passed, 0 failed (baseline pre-Blocco 1: 112; 24 test aggiunti)

Correzioni di sblocco applicate sul WIP esistente: enum `OccupationKind`
mancante in `war.rs`, `war.loser` usato dopo il move nel ramo capitolazione
player-vinta, helper di test `nations()` rinominato `sample_nations()`
(shadowing), aspettativa errata nel test direttiva corretta a
`staffCommit(hold, 75)` = 29/32/21 come `src/engine/war.ts:49-65`
(fronte singolo, priorità Auto), cast `f32` su `ProgressBar` in `ui.rs`.

Da verificare a vista da Nicholas prima di dichiarare chiuso il blocco:
directiva/priorità nel pannello Guerra, briefing tattico, trattato a
capitolazione, colore controllore su mappa e globo. Nessun file
TypeScript modificato in questo blocco.

Fix post-review del lead (2026-12-24):
- rimosso `#[allow(dead_code)]` duplicato su `ActiveWars::involves` in `war.rs`.
- parità `onInspectNation` in `ui.rs`: `draw_tab_war` riceve `focus: &mut NationFocus`
  e rende cliccabili righe Conflitti attivi (nemico se fronte mio, altrimenti defender),
  header card fronte (nemico) e righe Territori (nazione occupata/annessa); riga
  concetto `ONINSPECT` aggiunta all'inventario.
- gate rieseguiti dopo i fix: `cargo fmt --check` → 0, `cargo clippy --all-targets -- -D warnings` → 0,
  `cargo test` → 136 passed, 0 failed.

### Code review completa del lead (2026-12-24)

Esito: PASS dopo 2 fix minori applicati e riverificati.

Verifiche di parita' 1-1 contro i sorgenti web (`war.ts`, `systems.ts`,
`WarPanel.tsx`, `war.test.ts`, `WorldMapHOI4.tsx`, `Globe3D.tsx`,
`diplomacy.ts` declare/peace):
- Ordini di campagna: enum/label/default, `staffCommit`, `allocatePlayerFronts`
  (peso priorita' e ripartizione multi-fronte), `setDirective`/`setPriority` con
  gate governo/fase/fronte e messaggi web; commit ricalcolato a load, tick e
  dichiarazione guerra; `setCommit` portato e testato.
- Trattato: 4 termini con formule/effetti esatti (riparazioni capped, occupation
  vs annexation con `OccupationKind`, status quo), gate governo/capitulated/winner,
  rimozione fronte, news; capitolazione player-vinta resta in attesa del trattato,
  sconfitta/AI risolta come web; `advanceWars` con rami mutual/occupation/news.
- Briefing: `frontBrief` con control/air/sea/supply/power/cause (testi e soglie
  verbatim), UI WarPanel (Comando, Conflitti, card con meter/cause/ordini/trattati,
  Territori, click ispeziona nazione).
- Ally defense: `allyDefenseBonus` dinamico su alleanze condivise + relazione
  >= 40 (fonte `IntelState` idratata dal seed), cap 0.18; vecchio snapshot ignorato.
- Colore controllore: `effective_color_iso`/`political_base_color` su globo e
  mappa piatta, tinta player/territori player 0.08, recolor su cambio modo o
  `Changed<NationEconomy>` con firma cache, `nation_look` condiviso con picking.
- Retrocompatibilita': `#[serde(default)]` su WarFront/Politician/NationEconomy
  nuovo campo `occupation` (fallback su `occupied`/`annexed`), test old-save.
- WIP admin1 preservato (nessuna rimozione di ProvinceLabels/label regioni).

Rischi/bug controllati: doppio `#[allow(dead_code)]` rimosso; `onInspectNation`
mancante aggiunto (riga ONINSPECT nel track); nessun materiale ricreato per frame;
nessun commit/push; docs e track coerenti.

Gate rieseguiti dal lead dopo i fix in `native/`:
- `cargo fmt --check` -> exit 0
- `cargo clippy --all-targets -- -D warnings` -> exit 0
- `cargo test` -> 136 passed, 0 failed

Residui dichiarati: FlagBadge/emissive per-stato/hatch guerra marcati
`non applicabile` con motivazione nel track; resta solo la verifica visiva di
Nicholas (direttive/priorita', briefing, trattato, colore controllore mappa/globo).

---

## Blocco 2 - Governo, Gabinetto e Missioni Ministeriali

Sorgenti web di riferimento: `src/engine/cabinet.ts`, `src/components/GovernmentPanel.tsx`,
`src/engine/cabinet.test.ts`, `src/data/politicians.ts` (per nomi/tratti/ritratti).

Requisiti utente:
1. 4 Direttive esecutive (`executeCabinetDirective`): Consiglio dei Ministri Straordinario, Decreto Energia Fast-Track (-35 gg cantieri), Audit Anti-Corruzione, Discorso alla Nazione, con cooldown.
2. Risoluzione scandali (`resolveMinisterScandal`): headline e 3 scelte giocabili (Rimuovi / Difendi / Inchiesta).
3. Reclutamento tecnici (`recruitTechnocrat`): azione da 12 CP per un tecnocrate indipendente d'élite.
4. Missioni bilaterali all'estero (`sendMinisterialMission`): 4 missioni Esteri / Economia / Energia / Difesa (cooldown 45 gg, dividendi cassa/energia/forza militare) nell'inspector estero.
5. Schede ministri in UI (`GovernmentPanel`): nomi, tratti, lealtà, ritratti e riepilogo modificatori di gabinetto (non più soli ID `pol_380_...`).

### Inventario 1-1 concetti (compilato dal subagent, verificato in review)

| ID | Concetto web (file:riga) | Comportamento / formula | Stato prima | Nativo (file:riga) | Test | Stato |
|---|---|---|---|---|---|---|
| B2 | (da compilare) | | | | | |

### Review Blocco 2
(da compilare dal lead)

---

## Blocco 3 — Diplomazia 1.1.0, Parlamento ed Economia in UI

Sorgenti web di riferimento: `src/engine/diplomacy.ts`, `src/engine/diplomacyAdvanced.ts`,
`src/engine/systems.ts` (strumenti sanzioni), `src/engine/politics.ts` (evento UE),
`src/engine/simulation.ts` (dividendo UE), `src/components/ForeignNationCard.tsx`,
`src/components/DiplomacyPanel.tsx`, `src/components/EconomyPanel.tsx`,
`src/components/PoliticsPanel.tsx`, `src/components/ParliamentHemicycle.tsx`,
`src/components/StartScreen.tsx`, `src/data/laws.ts`, `src/engine/types.ts`.

Requisiti utente:
1. Federazione Europea (`push_eu_federation` + milestone 100%): contatore UE, vertice federale, bonus leggi UE, evento Stati Uniti d'Europa (esclusa negli shortcut di `foreign.rs:7` e `laws.rs:5`).
2. Sanzioni per strumento (trade / finance / energy): scelta dei pacchetti da applicare o aggiungere, non più sanzione binaria unica (`foreign.rs:178`).
3. 10 slider fiscali/bilancio mancanti in UI: Imprese, Accise, Dazi, Patrimoniale, Welfare, Istruzione, Infrastrutture, Difesa, Ricerca, Sicurezza (+ dettaglio filiere); `economy.rs:2358` gestisce già tutte le 6 tasse e 7 spese.
4. Voto parlamentare con concessioni e KPI Stato: UI passa sempre `false` a `laws.rs:631`; mostrare stima seggi Sì/No, partiti/emiciclo, 7 gruppi sociali, sparkline storiche e diario causale.
5. Selezione ruolo iniziale (`StartScreen`): `draw_menu` (`ui.rs:1984`) deve permettere Al Governo / All'Opposizione e ricerca testuale delle 173 nazioni.

### Inventario 1-1 concetti (compilato dal subagent, verificato in review)

| ID | Concetto web (file:riga) | Comportamento / formula | Stato prima | Nativo (file:riga) | Test | Stato |
|---|---|---|---|---|---|---|
| B3 | (da compilare) | | | | | |

### Review Blocco 3
(da compilare dal lead)

---

## Blocco 4 — Shell di partita, Salvataggi, Audio e Comandi

Sorgenti web di riferimento: `src/components/PauseMenuModal.tsx`,
`src/components/SaveLoadModal.tsx`, `src/engine/storage.ts`, `src/components/SettingsModal.tsx`,
`src/engine/settings.ts`, `src/engine/audio.ts`, `src/App.tsx` (scorciatoie tastiera),
`src/components/WorldMapHOI4.tsx` / `src/data/provinceLoader.ts` (provincia hover admin-1),
`src/data/countryCatalog.ts`.

Requisiti utente:
1. Menu Pausa (`PauseMenuModal`): tasto Esc / pulsante Menu in HUD per riprendere, tornare al menu principale o chiudere l'app.
2. Salvataggi multi-slot (`SaveLoadModal`): slot multipli con metadati, caricamento ed eliminazione (non più `save.rs` file fisso).
3. Scorciatoie tastiera e provincia in hover: Spazio per la pausa, hotkey velocità/tab e nome provincia admin-1 nel tooltip hover mappa.
4. Impostazioni video/grafica (`SettingsModal`): Schermo Intero / Senza Bordi / Finestra, qualità grafica, riduzione animazioni.
5. Audio war-room (`audio.ts`): musica procedurale, effetti sonori UI/allerta e toggle mute in HUD.

### Inventario 1-1 concetti (compilato dal subagent, verificato in review)

| ID | Concetto web (file:riga) | Comportamento / formula | Stato prima | Nativo (file:riga) | Test | Stato |
|---|---|---|---|---|---|---|
| B4 | (da compilare) | | | | | |

### Review Blocco 4
(da compilare dal lead)

---

## Issue assegnate adattate al nativo (2026-12-24)

Le issue GitHub assegnate a Never-lab erano scritte per lo stack TypeScript;
qui la loro portata tradotta sul motore Rust nativo (`native/`, nessun file
`src/` TypeScript toccato):

| Issue | Adattamento nativo | Stato |
|---|---|---|
| #16 Scheda nazione: andamento guerra | Riga "Guerra: {etichetta} · progresso {±}% · intensità %" nella scheda estera (`draw_inspector_diplomacy`, `ui.rs`), da `player_front_progress`/`front_label` (`war.rs`) | fatto (Blocco 1) |
| #14 Pannello Mondo: strumenti sanzione | Riga "Sanzionata: Comm., Finanza, Energia" nella scheda estera, da `NationEconomy::sanction_labels()` (`economy.rs`); pacchetto iniziale 2026 = tutti e tre | fatto |
| #15 Mappa: viste clima e blocchi | `MapMode::Clima` (siccità, bande 0.2/0.5) e `MapMode::Blocco` (occidentale/orientale/non allineato) in `game.rs`/`countries.rs`, stessa legenda su mappa e globo, no-data grigio | fatto |
| #17 Opposizione: comandi bloccati | Frase unica `OPPOSITION_NOTICE_TEXT` ("Solo il Governo può usare questi comandi.") in diplomazia, economia, energia, governo, politica/leggi, intelligence (`opposition_notice`, `ui.rs`); assente in governo | fatto |
| #23 Refactor stack 3D/UI | Già risolta sul nativo: il runtime è Bevy/egui in Rust, niente `globe.gl`/`zustand`/`recharts`; il globo è `countries.rs`/`globe.rs` | da chiudere lato GitHub |
| #19/#20 Blocchi ombrello | Coperti dai Blocchi 1-4 di questo track | in corso |

Verifica 2026-12-24: `cargo test` in `native/` → 156 passed;
`cargo clippy --all-targets -- -D warnings` pulito; `cargo fmt` applicato.

## Verifica finale d'onda
(da compilare dal lead: fmt, clippy -D warnings, test, build, stato tree, residui)
