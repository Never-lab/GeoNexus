# Audit qualità track migrazione nativa — Blocchi 1 e 2

**Stato: RISOLTO nel riancoraggio post `a1cf1a9`** (commit documentale successivo, solo docs; nessun sorgente modificato).

Correzioni applicate in `docs/TRACK-MIGRAZIONE-NATIVA.md`:
- **Blocco 1**: aggiunte le righe mancanti `SIM01`–`SIM04` (ensure/load, advanceWars+oil shock, fine mese exhaustion/recoverForces, guerra iniziale Russia-Ucraina); riancorati tutti i ref nativi della tabella a `a1cf1a9` (`war.rs`, `foreign.rs`, `economy.rs`, `save.rs`, `ui.rs`, `countries.rs`, `picking.rs`, `map.rs`, `campaign.rs`); corretto il test A31 in `advance_wars_auto_occupies_when_player_loses`; `WarNews` → `NewsDraft` (`news.rs:5-13`).
- **Blocco 2**: riancorati i ref nativi driftati (`cabinet.rs`, `politicians.rs`, `ui.rs`, `economy.rs`, `news.rs`, `save.rs`, `laws.rs`, `politics.rs`); aggiornato B2-P13 a `scripts/export-world-2026.mjs:170-208` (export soli 13 campi era pre-estensione); corretta la nota conteggio test Review B2 (158 working tree vs 156 su `016113d`; gate finale 234).
- **Blocchi 3–4**: verifica a campione estesa e riancoraggio dei ref nativi driftati (soprattutto `ui.rs`, `diplomacy.rs`, `save.rs`); corretti gli EOF (`view.rs:22-87`); nomi test verificati contro `native/src`.
- **Validazione**: script su tutti i ref nativi `file:riga` delle tabelle (riga esistente, non oltre EOF) e su tutti i nomi di test citati; nessun commit/push, nessun file `native/`/`src/` toccato dal riancoraggio.

**Secondo riancoraggio post-restyle UI (docs-only, 2026-12-24, working tree non committato):**
dopo un restyle UI che ha modificato pesantemente `native/src/ui.rs` (10508 righe), `native/src/modals.rs` (1899), `native/src/theme.rs` (1717), `native/src/main.rs` (99) e creato `native/src/portraits.rs` (1037) e `native/src/icons.rs` (410), i ref nativi `file:riga` di tutti i blocchi (B1-B4) e delle tabelle sono stati riancorati semanticamente a HEAD `2265808` + working tree:
- aggiornati i ref `ui.rs`/`modals.rs`/`settings.rs`/`main.rs` in B1-B4 (menu StartScreen 2 viste, HUD, war tab, governance, economia, politica, modali Pausa/SaveLoad/Impostazioni, helper e test);
- B2-P09 aggiornata a ritratti reali: 23 JPG in `native/assets/portraits`, 23 RGBA 160x160 in `native/assets/portraits_rgba` via `scripts/generate-portraits-rgba.ps1`, `include_bytes!` in `portraits.rs`, risoluzione web priority e UI `ui.rs:2769-2796`; `filterCss` non applicato (deviazione); note "JPG non copiati" corrette;
- aggiunto il paragrafo "Restyle UI e ritratti reali (post-review)" in Review Blocco 4 e aggiornati i gate (250 test post-restyle; 234 alla chiusura blocchi);
- validazione: tutti i ref nativi `file:riga` nelle tabelle del track entro EOF e tutti i test citati esistenti (250 `#[test]` nel crate); modifiche UI e docs NON committate, commit al lead su richiesta.

Data audit: 2026-12-24, snapshot tra 16:10 e 16:25. Sola lettura: nessun file sorgente o
`docs/TRACK-MIGRAZIONE-NATIVA.md` modificato. Durante l'audit il subagent del Blocco 3 ha
modificato in continuazione `ui.rs`, `economy.rs`, `laws.rs`, `cabinet.rs`, `politicians.rs`,
`diplomacy.rs`, `intel.rs`, `politics.rs`: i riferimenti a questi file sono verificati contro
lo stato presente al momento della lettura; dove indicato "snapshot" la riga può essere già
cambiata e va riancorata a fine Blocco 3.

## Esito: FAIL

Motivi bloccanti:
1. **Omissioni nel Blocco 1**: 4 concetti ID dell'inventario (`SIM01`–`SIM04`) non hanno alcuna
   riga nel track (il track ha 86 righe contro 72 ID inventario: 68 coperti + 18 extra).
2. **Riferimenti nativi errati in massa**: nel Blocco 1 tutti i ref `war.rs` da ~riga 200 in poi
   e tutti i test `war.rs` sono sfalsati di +16 righe; tutti i ref `ui.rs` del Blocco 1 puntano
   alla vecchia UI pre-Blocco 2 (es. `draw_tab_war` citata a `ui.rs:1732-2122`, attuale
   `~4708`); `countries.rs` sfalsato di ~+31; `economy.rs` e i test economia citati a righe
   sbagliate. Nel Blocco 2 i ref `cabinet.rs` di modificatori/tratti (B2-M03–M28) sono sfalsati
   di +13/+14 già rispetto a `HEAD 016113d`, altri sono drifted per il WIP Blocco 3.
3. **Simbolo inesistente**: `WarNews` (`war.rs:164-177`) non esiste; il tipo reale è
   `NewsDraft` in `news.rs:6-13`.
4. **Test/conteggi Review Blocco 2 non coerenti con il commit**: `HEAD 016113d` contiene 156
   `#[test]`, non 158 (`cbda002`=112, quindi +44 totali, non +24+22=+46). Il test citato
   `politicians::tests::fallback_nation_generation_staffs_full_cabinet_and_reserve`
   (righe B2-T06, B2-P12) non esiste in `HEAD`, solo nel working tree sporco.
5. **Test name errato**: B1-A31 cita `war::advance_wars_autoccupies...`; il nome reale è
   `advance_wars_auto_occupies_when_player_loses`.

Nessun bug funzionale del motore rilevato durante l'audit; i problemi sono di completezza e
tracciabilità del track, più i conteggi della review.

---

## 1. Copertura inventari e concetti inventati

### Blocco 1
- Inventario `docs/track/blocco1-inventario.md`: 72 ID.
- Track: 86 righe (68 ID inventario + 18 righe extra).
- **Omissioni (FAIL)**: `SIM01` (`ensureWorldSystems`/`ensureWorldWar`), `SIM02`
  (`advanceSimulationDay` guerra + oil shock), `SIM03` (fine mese: war exhaustion decay,
  target military, `recoverForces`), `SIM04` (guerra iniziale Russia-Ucraina nel seed) non
  compaiono né come ID né come righe dedicate. Parte del contenuto è accennata in A10/A34, ma
  il concetto ID non ha riga e la copertura 1-1 richiesta dal track è rotta.
- Extra (non inventati, tutti fondati sul web): `A24b` (cause `war.ts:327-339`), `UI05b`
  (`FlagBadge` `WarPanel.tsx:240`), `ONINSPECT` (handler `WarPanel.tsx:117-131,153-166`),
  `MAP01b` (`hoi4Palette.ts:416-418`), `MAP03b` (`Globe3D.tsx:583-588`), `MAP07`
  (`WorldMapHOI4.tsx:1517-1520`), `N01`–`N05` (news guerra/pace), `TST01`–`TST07` (7 test
  `war.test.ts`). Tutti verificati nei sorgenti web.

### Blocco 2
- Inventario 99 ID `B2-*`, track 99 righe: nessuna omissione, nessun extra, nessun concetto
  inventato.
- Conteggi Review verificati: 76 `portato` + 23 `già presente` = 99; nessuna riga `mancante`
  o `parziale`.

## 2. Stati finali e righe `non applicabile`

- Tutte le righe dei due blocchi hanno stato finale ammesso (`portato`, `già presente`,
  `non applicabile`). Nessuno stato `mancante`/`parziale` residuo nelle colonne finali.
- Blocco 1: 4 righe `non applicabile` (`UI05b`, `MAP01b`, `MAP03b`, `MAP07`), tutte con
  motivazione esplicita e verificabile (assenza asset bandiere, materiali unlit, hatch fuori
  requisito 5). Blocco 2: nessun `non applicabile`.
- Nota: `Stato prima`/`PARZ` sono nelle colonne descrittive, non nello stato finale; ok.

## 3. Riferimenti web

- Verificati tutti i 190 riferimenti `file:riga` web del Blocco 1 e i 103 del Blocco 2:
  file esistenti e range sempre dentro il file; campione ampio (tutte le righe iniziali dei
  concetti + >=30 righe per blocco distribuite sui 5 requisiti) coerente con i sorgenti.
- Unico rilievo: **B2-P13** `scripts/export-world-2026.mjs:166-180` (concetto "export soli 13
  campi") è ora fuorviante: lo script aggiornato esporta 23 campi a `170-207`; la riga web
  citata non documenta più il concetto storico (correggere in "pre-modifica" o aggiornare ref).

## 4. Riferimenti nativi — problemi e correzioni proposte

### 4.1 Blocco 1 — `war.rs` (sistematico +16 righe; correzioni)

Tutte le righe seguenti sono verificate su `native/src/war.rs` attuale (1812 righe, invariato
in HEAD): ogni numero citato `N` va letto `N-16` (i test idem). Tabella rif→corretta:

| ID | Ref attuale | Ref corretta proposta |
|---|---|---|
| A01 | `war.rs:7`; test `war.rs:1082` | `war.rs:8`; test `war.rs:1066` |
| A02 | `war.rs:8` | `war.rs:9` |
| A03 | `war.rs:225-232`, `war.rs:849`; test `economy.rs:2642` | `war.rs:209-216`, `war.rs:833`; test `economy.rs:3884` (snapshot; HEAD `2809`) |
| A04 | `war.rs:12-30`; test `war.rs:1082` | `war.rs:13-28`; `war.rs:1066` |
| A05 | `war.rs:33-52`; test `war.rs:1082` | `war.rs:34-53`; `war.rs:1066` |
| A06 | `war.rs:234-245`; test `war.rs:1114`, `1192` | `war.rs:218-229`; test `1098`, `1176` |
| A07 | `war.rs:247-249`; test `war.rs:1082`; `economy.rs:2477` | `war.rs:231-233`; `1066`; `opening_fronts` `economy.rs:3696-3723` (snapshot; HEAD `2625-2652`, `default_commit` ~`3711-3712`) |
| A08 | `war.rs:251-253`; test `1524` | `war.rs:235-237`; test `1508` |
| A09 | `war.rs:255-259`; test `1524` | `war.rs:239-243`; test `1508` |
| A10 | test `war.rs:1784` | test `war.rs:1768` (`save.rs:130-134` ok) |
| A11 | test `war.rs:1784` | test `war.rs:1768` (`war.rs:104-149` ok) |
| A12 | `war.rs:203-219`; test `1627` | `war.rs:195-207`; test `1611` |
| A13 | `war.rs:261-267`, `610`, `871`; test `1627`, `1524` | `war.rs:245-251`, `592`, `854`; test `1611`, `1508` |
| A14 | `war.rs:180-188`, `283-308`, `985-995`; test `1524` | `war.rs:165-173`, `267-292`, `929-933`; `1508` |
| A15 | `war.rs:505-523`, `565`; test `1226` | `war.rs:489-507`, `539`; `1210` |
| A16 | `war.rs:790-797`; test `economy.rs:2642` | `war.rs:774-781`; `economy.rs:3884` (snap; HEAD `2809`) |
| A17 | `war.rs:354-418`; test `1114`, `1175`, `1226` | `war.rs:338-402`; test `1098`, `1159`, `1210` |
| A18 | `war.rs:378-384`; test `1082`, `1175` | `war.rs:362-368`; `1066`, `1159` |
| A19 | `war.rs:386-393`; test `1192` | `war.rs:370-377`; `1176` |
| A20 | `war.rs:420-448`, `900`; test `1175`, `1744` | `war.rs:404-432`, `884`; test `1159`, `1728` |
| A21 | `war.rs:450-469`; test `1114` | `war.rs:434-453`; `1098` |
| A22 | `war.rs:471-487`; test `1114` | `war.rs:455-471`; `1098` |
| A23 | `war.rs:489-503`; test `1175`, `1192` | `war.rs:473-487`; `1159`, `1176` |
| A24 | `war.rs:567-656`, `190-198`; test `1524`, `1767` | `war.rs:551-640`, `175-184`; `1508`, `1751` |
| A24b | `war.rs:622-648`; test `1584`, `1524` | `war.rs:606-632`; `1568`, `1508` |
| A25 | `war.rs:526-559`; test `1226` | `war.rs:510-543`; `1210` |
| A26 | `war.rs:658-685`; test `1356`, `1304` | `war.rs:642-669`; `1340`, `1288` |
| A27 | `war.rs:702-714`; test `1356` | `war.rs:686-698`; `1340` |
| A28 | `war.rs:715-736`, `80-87`; `economy.rs:68-71`, `1284-1299`; test `1304`, `1457` | `war.rs:699-720`, `84-90`; `economy.rs:72-83` (campo `occupation` riga 83 snap), helper `occupation_kind`/`is_annexed`/`under_foreign_control` `economy.rs:2381-~2395` (snap; HEAD `1370-1386`); test `1288`, `1441` |
| A29 | `war.rs:737-740`; test `1356`, `1721` | `war.rs:721-724`; `1340`, `1705` |
| A30 | `war.rs:745-788`; `WarNews (war.rs:164-177)`; test `1304`, `1356` | `war.rs:729-772`; `NewsDraft` `news.rs:6-13`; `1288`, `1340` |
| A31 | `war.rs:817-847`; test `1697`, `1658`; nome `advance_wars_autoccupies...` | `war.rs:801-831`; test `1681`, `1642`; nome `advance_wars_auto_occupies_when_player_loses` |
| A32 | `war.rs:799-815`; test `economy.rs:2642` | `war.rs:783-799`; `economy.rs:3884` (snap; HEAD `2809`) |
| A33 | `war.rs:849-855`; test `economy.rs:2642` | `war.rs:833-839`; `economy.rs:3884` (snap; HEAD `2809`) |
| A34 | `war.rs:893-1042`, `900`; `Vec<WarNews>`; `economy.rs:281`; test `1658`, `1697`, `1721` | `war.rs:877-1006`, `884`; `Vec<NewsDraft>`; `economy.rs:510` (snap; HEAD `289`); test `1642`, `1681`, `1705` |
| A35 | `war.rs:857-881`; test `1627` | `war.rs:841-865`; `1611` |
| S01 | `war.rs:310-318`; test `1477` | `war.rs:294-302`; `1461` |
| S02 | `war.rs:320-325`; test `1477` | `war.rs:304-309`; `1461` |
| S03 | `war.rs:331-352`, `988`, `606-614`; `economy.rs:126-131`; test `1477`, `1767` | `war.rs:315-336`, `932`, `583-591`; `economy.rs:132-143` (campo `ally_defense_bonus` riga 143 snap); test `1461`, `1751` |
| T02 | `war.rs:148-160` | `war.rs:151-163` (entro tolleranza, ok) |
| T03 | `war.rs:12-99`; test `1082`, `1784` | `war.rs:13-97`; test `1066`, `1768` |
| T04 | `war.rs:103-142`; test `1784` | ok range; test `1768` |
| T05 | `ui.rs:1741` | simbolo: `let government` in `draw_tab_war` (ui snapshot 4227+) |
| N01 | `war.rs:745-788`; `WarNews (war.rs:164-177)`; test `1304` | `war.rs:729-772`; `NewsDraft` `news.rs:6-13`; `1288` |
| N02 | `war.rs:1008-1023`; test `1658` | `war.rs:958-975`; `1642` |
| N03 | `war.rs:1036-1061`; test `1721` | `war.rs:983-1006`; `1705` |
| N04 | `war.rs:928-944`; test `1304` | `war.rs:907-915`; `1288` |
| TST01 | `war.rs:1082` | `war.rs:1066` (`foreign.rs:582-620` ok) |
| TST02 | `war.rs:283-308`, `1524-1582` | `war.rs:267-292`, `1508-1566` |
| TST03 | `war.rs:857-881`, `1627-1656` | `war.rs:841-865`, `1611-1640` |
| TST04 | `war.rs:1304-1354`, `1658-1695` | `war.rs:1288-1338`, `1642-1679` |
| TST05 | `war.rs:1114-1173` | `war.rs:1098-1157` |
| TST06 | `war.rs:1175-1190` | `war.rs:1159-1174` |
| TST07 | `war.rs:1524-1582` | `war.rs:1508-1566` |
| UI05 | `war::front_label (war.rs:269-281)`; test `1524` | `war.rs:253-265`; `1508` |

Correzione A24 seconda test line: `front_brief_enemy_power_uses_dynamic_ally_bonus` è a
`war.rs:1751` (citato 1767 → -16).

### 4.2 Blocco 1 — `countries.rs`, `economy.rs`, `ui.rs`

**`countries.rs`** (invariato in HEAD, ma track sfalsato; verificare con `git show`):
| ID | Ref attuale | Ref corretta proposta |
|---|---|---|
| MAP01 | `countries.rs:139-165`, `167-178`, `204-296`; test `1222`, `1258` | `countries.rs:170-196`, `198-210`, `235-329`; test `1290`, `1328` |
| MAP02 | `countries.rs:204-296`; test `1222` | `countries.rs:235-329`; test `1290` (`map.rs:72-145` ok) |
| MAP03 | `countries.rs:204-296`, `298-338`; test `1222` | `countries.rs:235-329`, `331-392`; test `1290` |
| MAP03b | `picking.rs:201-216`; test `331` | ok (`picking.rs:201-217`; test 331 esatto) |
| MAP04 | `countries.rs:204-251` | `countries.rs:235-284` |
| MAP05 | `countries.rs:204-296` | `countries.rs:235-329`; `save.rs:367`→`368` |
| MAP06 | `countries.rs:180-197`, `277-285` | `countries.rs:215-233` (alpha), `309-314` (`with_paint_alpha` nel recolor); test `non_politica_without_metrics_is_neutral_grey` riga `1254` |

**`economy.rs`** (in modifica dal Blocco 3; numeri snapshot, riancorare):
- A03/A16/A32/A33: `economy.rs:2642` → test `russia_ukraine_front_matches_the_typescript_war`
  ora `economy.rs:3884` (HEAD `2809`).
- A07/A10: `economy.rs:2477`/`2477-2511` → `opening_fronts` `economy.rs:3696-3723` (HEAD
  `2625-2652`); `default_commit` usato a ~`3711-3712`.
- A28: `economy.rs:68-71` → `72-83`; helper `1284-1299` → `occupation_kind`/
  `is_annexed`/`under_foreign_control` ~`2381-2395`.
- A34: `economy.rs:281` → chiamata `advance_wars` `economy.rs:510` (HEAD `289`).
- S03: `economy.rs:126-131` → campo `ally_defense_bonus` `economy.rs:132-143` (riga 143).

**`ui.rs` Blocco 1 — tutti i riferimenti sono fermi alla UI pre-Blocco 2** (la tab Guerra è
oggi in `draw_tab_war`, snapshot 16:24 `~4708`; il numero cresce ancora per il WIP Blocco 3).
Tabella per simbolo (da riancorare con `file:riga` a fine Blocco 3):
| ID | Ref attuale | Ref corretta proposta (simbolo) |
|---|---|---|
| A01 | `ui.rs:1758` | `draw_tab_war` card Comando, uso `WAR_DECLARE_COST` |
| A02 | `ui.rs:1167` | `draw_inspector_diplomacy` `PEACE_COST` |
| A12 | `ui.rs:1730-1808` | `draw_tab_war` lista `Conflitti attivi` |
| A13 | `ui.rs:1812` | `draw_tab_war` uso `war::player_front_progress` |
| A20 | `ui.rs:2557` | `begin_run` chiamata `allocate_player_fronts` |
| A22 | `ui.rs:1962-1974` | `draw_tab_war` bottoni Direttiva |
| A23 | `ui.rs:1975-1987` | `draw_tab_war` bottoni Priorità rinforzi |
| A24 | `ui.rs:1874-1960` | `draw_tab_war` card fronte + meter + cause |
| A30 | `ui.rs:1996-2020` | `draw_tab_war` bottoni trattato + handler + `news.push` |
| A34 | `ui.rs:3116-3118` | `advance_live` push `war_news` |
| D01 | `ui.rs:1146-1164`, `2753-2789` | `draw_inspector_diplomacy` bottoni `DeclareWar`; `run_foreign_action` news push |
| D02 | `ui.rs:2780-2788` | `run_foreign_action` news `ProposePeace` |
| D03 | `ui.rs:1146-1175` | `draw_inspector_diplomacy` bottoni guerra/pace |
| D04 | `ui.rs:2013-2046`, `2753-2789` | `draw_tab_war` `notice.message`; `run_foreign_action` |
| T05 | `ui.rs:1741` | `draw_tab_war` `let government` |
| UI01 | `ui.rs:1732-2122`, `1643` | `draw_tab_war`; `war_choice_button` |
| UI02 | `ui.rs:1750-1789`, `1701` | card Comando in `draw_tab_war`; `war_stat` |
| UI03 | `ui.rs:1781-1788` | `draw_tab_war` riga Infrastrutture/Energia |
| UI04 | `ui.rs:1794-1868` | `draw_tab_war` lista Conflitti attivi |
| UI05 | `ui.rs:1870-1951`, `1902-1915` | card fronte; `enemy_header` |
| UI06 | `ui.rs:1952-1960` | `ProgressBar` progresso in `draw_tab_war` |
| UI07 | `ui.rs:1672-1699`, `1961-1975` | `war_meter`; grid 4 meter in `draw_tab_war` |
| UI08 | `ui.rs:1976-1990` | `draw_tab_war` potenza/logoramento/cause |
| UI09 | `ui.rs:1992-2004`, `2085-2089` | bottoni Direttiva; match `WarUiAction::Directive` |
| UI10 | `ui.rs:2005-2017`, `2090-2092` | bottoni Priorità; match `WarUiAction::Priority` |
| UI11 | `ui.rs:2018-2022` | riga `Schierati: terra/aria/mare` |
| UI12 | `ui.rs:2023-2036`, `2093-2108` | bottoni `TreatyTerm::ALL`; match `WarUiAction::Treaty` |
| UI13 | `ui.rs:2037-2041` | messaggio `Hai capitolato...` |
| UI14 | `ui.rs:2043-2083`, `2067-2080` | card Territori; bottoni territori |
| ONINSPECT | `ui.rs:1732-2122`, `1819-1866`, `1902-1915`, `424-432` | `draw_tab_war`; righe conflitti cliccabili; `enemy_header`; call site `draw_tab_war(..., focus, ...)` |
| N01 | `ui.rs:2034-2037` | push news trattato in `draw_tab_war` |
| N02 | `ui.rs:3116-3118` | `advance_live` push `war_news` |
| N05 | `ui.rs:2776-2788` | `run_foreign_action` news push |

Altri ref Blocco 1 verificati OK: `foreign.rs` (222-303, 305-352, 247-303, 275-290,
280-281, 299, 312, 315-322, 390, 84, test 582), `save.rs` (130-134, 134, 367→368),
`campaign.rs:16`, `picking.rs:331`, `map.rs:72-145`.

### 4.3 Blocco 2 — problemi intrinsici (verificati anche su HEAD 016113d)

1. **B2-M03–M28 `native/src/cabinet.rs`** (tutte le ref sono sfalsate di +12/+14 già a
   `HEAD`; sotto le righe correnti allo snapshot, `cabinet.rs` 2845 righe stabili dal 16:14):
   | ID | Ref attuale | Ref corretta proposta |
   |---|---|---|
   | B2-M03 | `cabinet.rs:309-315` | `299-304` |
   | B2-M04 | `316-320` | `305-309` |
   | B2-M05 | `321-324` | `310-313` |
   | B2-M06 | `325-328` | `314-317` |
   | B2-M07 | `329-332` | `318-321` |
   | B2-M08 | `333-336` | `322-325` |
   | B2-M09 | `337-340` | `326-329` |
   | B2-M10 | `341-345` | `330-334` |
   | B2-M11 | `346-351` | `335-340` |
   | B2-M12 | `355-361` | `344-348` |
   | B2-M13 | `362-366` | `349-353` |
   | B2-M14 | `367-371` | `354-358` |
   | B2-M15 | `372-375` | `359-362` |
   | B2-M16 | `376-379` | `363-366` |
   | B2-M17 | `380-383` | `367-370` |
   | B2-M18 | `384-388` | `371-375` |
   | B2-M19 | `389-394` | `376-381` |
   | B2-M20 | `395-399` | `382-386` |
   | B2-M21 | `400-404` | `387-391` |
   | B2-M22 | `405-409` | `392-396` |
   | B2-M23 | `410-414` | `397-401` |
   | B2-M24 | `415-418` | `402-405` |
   | B2-M25 | `419-424` | `406-411` |
   | B2-M26 | `cabinet.rs:341-350` | `414-421` (`if person.in_scandal` drag) |
   | B2-M27 | `cabinet.rs:356-399` | `423-454` (vacancies/malus) |
   | B2-M28 | `cabinet.rs:437-481` | `455-484` (`CabinetModifiers` clamp/round + summary) |
   | B2-M29 | `cabinet.rs:484-516` | `486-518` (`compute_modifiers`/`apply_modifiers`/bonus) |
   M05 `diplomacy.rs:725` → oggigiorno `diplomacy.rs:735` (`fn diplomacy_bonus`);
   M03/M29 `laws.rs:597` e M05/M29 `foreign.rs:390` restano validi.
2. **B2-P10** `politicians.rs:815-957` parte da `short_label`; `ministry_traits` è a
   `830` (HEAD) / `853` (snapshot), `build_ministry_bio` `912`/`935`; fine ~`951`/`974`:
   ref corretta `politicians.rs:853-974` (snapshot) / `830-951` (HEAD).
3. **B2-P11** `politicians.rs:960-1243` parte da `pick_unique_name`/doc; `GenerateOptions` è
   a `981` (HEAD)/`1004` (snapshot), `generate_procedural_politician` `997`/`1020` fino a
   ~`1243`/`1264`: ref corretta `1004-1264` (snapshot) / `981-1243` (HEAD).
4. **B2-U04** glyph: `ui.rs:2029-2044` è `draw_ideology_pill`, non il glyph;
   `draw_ministry_icon_glyph` è a `ui.rs:1977-1990` (snapshot recente ~2095).
5. **B2-P13** ref web `scripts/export-world-2026.mjs:166-180` non documenta più i 13 campi
   (aggiornare descrizione/ref; nuovo export `170-207`).
6. **B2-U07 / B2-U09** `ui.rs:3444-3779` e `ui.rs:2181-3779` eccedono la fine di
   `draw_tab_government` (che termina prima di `draw_tab_economy`; snapshot precedente fine
   `3731`, recently shifted): correggere fine al simbolo `draw_tab_government`/dossier.
   **B2-S08** `3505-3565` → blocco `Scandalo in corso` `3500-3544` (snapshot iniziale).
   **B2-MS07** `run_mission` `2150-2199` → fine `2178` (snapshot iniziale).
   **B2-U09** `run_cabinet` `5329-5370` → fine `5363` (snapshot iniziale; oggi shiftato).

### 4.4 Blocco 2 — riferimenti drifted per il WIP Blocco 3 (verificare e riancorare)

Tutti questi ref erano coerenti con HEAD/uno snapshot precedente, ma **allo stato attuale non
puntano al simbolo citato** (FAIL sulla verifica "stato attuale" richiesta):
- B2-T05: `economy.rs:167` → `last_cabinet_action_day` `173`; `intel.rs:241-289` →
  `sanctions_against`/`relation`/`set_relation_pair` `274-302`; `economy.rs:1537-1551` →
  partner `2602-2634` (snap).
- B2-T06: `politicians.rs:1582-1637` → `ensure_nation_politicians` `1605-1654`;
  `economy.rs:1294-1347` → `ensure_politicians` `2305-?` (snap; HEAD `1294`).
- B2-R01/R03: `politicians.rs:997-1243` → v. P11; `cabinet.rs:830-950` → `832` (ok entro 2).
- B2-D04: `economy.rs:1664-1672` → `accelerate_plants` `2723-?`; B2-D06:
  `economy.rs:1615-1633` → `shift_all_groups` `2674-?`; B2-MS04:
  `economy.rs:1657-1662` → `has_energy_surplus` `2716-2721`; B2-E03:
  `economy.rs:339-354` → hook mensile `cabinet::settle_month` `568-574` (snap).
- B2-D07 / B2-E03 / B2-U11: `ui.rs:5231`, `5375`, `5584` → push news spostati (snapshot
  16:01: `5211`, `5355`, `5564`; ora `ui.rs` è cresciuto ancora, riancorare).
- B2-E04: `cabinet.rs:1595-1627` → dimissioni `1640-1663` (snap; HEAD ~`1596-1619`).
- B2-E05: `cabinet.rs:1777-2000` → `realign` `1779-1984` (la fine 2000 entra nei test).
- B2-E07: `politics.rs:178-225` → `cabinet::realign` `243`, `promote_career_premier`
  `253-293`.
- B2-P07 / B2-P12: `politicians.rs:1582-1637` → `1605-1654`;
  `politicians.rs:1245-1580` → `generate_nation_politicians` `1268-1405` e accessori
  `1407-1654` (snap).
- B2-T05 `economy.rs:1537-1551`, B2-D04, D06, MS04, E03, tutte le righe `ui.rs` del Blocco 2
  (`T02`, `P02`, `P09`, `U01`–`U11`, `S07`, `S08`, `A04`, `MS07`, `D08`, `R04`): i numeri
  sono in movimento continuo (ui.rs da 5575 a >6400 righe durante l'audit). Verificare a fine
  Blocco 3 con grep simbolo; allo snapshot 16:24 `draw_tab_government` è a `~2299`,
  `draw_politician_portrait`/`draw_trait_pill`/`run_mission`/`run_cabinet`/`draw_tab_news`
  sono slittati in proporzione.

## 5. Test citati, conteggi e coerenza Review

- Elenco test citati (nomi): tutti esistono in `native/src` **tranne**
  `politicians::tests::fallback_nation_generation_staffs_full_cabinet_and_reserve`
  assente in `HEAD 016113d` (presente solo nel working tree non committato) e il typo
  B1-A31 `advance_wars_autoccupies...` (nome reale
  `advance_wars_auto_occupies_when_player_loses`).
- Conteggi: `HEAD 016113d` ha 156 attributi `#[test]`; `cbda002` 112. Working tree al 16:15
  ne aveva 158 per 2 test in più in `politicians.rs` (`legacy_seed_roster_without_identity...`,
  `fallback_nation_generation_staffs_full_cabinet_and_reserve`), non presenti nel commit.
  Quindi:
  - B1 Review (136, baseline 112, +24) non è verificabile isolatamente (commit unico B1+B2);
    coerente solo se B2 ha aggiunto 20 test, non 22.
  - B2 Review/Review code (`158 passed, baseline 136, +22`) **non coincide** col commit
    (`156`, +20 su baseline; +44 totali da `cbda002`). Il 158 si ottiene solo su working
    tree sporco che include i 2 test non committati, uno dei quali è citato nel track.
  - Gate `cargo fmt/clippy/test` non eseguiti da questo audit (sola lettura/concorrenza);
    conteggio statico e valori degli asset verificati: 173 nazioni, Italia 17 politici,
    2597 politici con identità, flagship 840/276/250/826/643/156 coerenti con il track.
- Review B2: 99/99 ID ok, 76/23 ok, nessuna riga mancante/parziale: verificato.
- Review B1: non rileva le 4 omissioni SIM né i ref sistematicamente errati; "PASS con 2
  fix" da rivedere dopo correzioni track.
- Review B2 dichiara `PASS` e `158` test pur citando test non presenti nel commit: incoerenza
  documentale da correggere.

## 6. Bug trovati

1. Track B1 incompleto: `SIM01`–`SIM04` senza riga.
2. Track B1 cita tipo inesistente `WarNews` (`war.rs:164-177`) invece di `NewsDraft`
   (`news.rs:6-13`).
3. Track B1/B2 con ref native non verificate allo stato finale (war.rs +16, ui.rs B1
   pre-Blocco 2, countries.rs +31, economy.rs, cabinet.rs M03–M28 +13/+14, glyph, fine
   range modali/draw_tab_government/run_cabinet, ecc.).
4. Review B2/conteggio test e citazione test non presente in `HEAD` (156 vs 158; +20 vs +22).
5. Test name errato in B1-A31.
6. B2-P13 ref web/descrizione obsoleta dopo estensione export.
7. WIP Blocco 3 in corso ha già spostato righe di `economy.rs`/`ui.rs`/`cabinet.rs`/
   `politicians.rs`/`intel.rs`/`diplomacy.rs`/`politics.rs`: molti ref B2 (e B1) oggi non
   puntano più al simbolo citato.

## 7. Raccomandazioni

1. Aggiungere `SIM01`–`SIM04` al track Blocco 1 con stato e ref native corrette (o motivare
   per iscritto la copertura dentro A10/A34).
2. Correggere `WarNews`→`NewsDraft` e le ref `war.rs` con offset -16; correggere `countries.rs`,
   `economy.rs`, `ui.rs` e `cabinet.rs` secondo le tabelle sopra.
3. Non usare più numeri di riga "a memoria": generare/verificare i ref con controllo
   simbolo±10 (o citare `file::simbolo` + riga generata) a fine di ogni blocco e dopo il
   merge del Blocco 3; riancorare tutte le righe `ui.rs`/`economy.rs`/`cabinet.rs`/
   `politicians.rs` quando il WIP Blocco 3 si ferma.
4. Allineare Review Blocco 2 al commit: o committare i 2 test mancanti (e aggiornare il
   conteggio), o correggere 158→156 e +22→+20; citare solo test presenti in `native/src`
   committato. Aggiungere un test/controllo che fallisca se un test citato non esiste.
5. Correggere il nome del test B1-A31 e la riga B2-P13.
6. Rieseguire `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
   dopo la chiusura del Blocco 3 e registrare l'output reale (non stimato) nelle Review.
7. Ricordare che la verifica visiva di Nicholas resta il gate umano finale per entrambi i
   blocchi.
