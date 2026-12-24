# GeoNexus — Spec shell nativa (egui) dai pannelli web

Fonte web: `src/styles/theme.css`, `src/styles/layout.css`, shell JSX in
`src/App.tsx`. Fonte nativa: `native/src/ui.rs` (bevy_egui `0.43.2`,
`native/Cargo.toml:10`). Solo shell: le ore in §3 escludono logica/stati
mancanti, segnalati dove bloccanti.

Stato nativo oggi, in una riga: tre soli pannelli — HUD top (`ui.rs:118`),
dock bottom (`ui.rs:134`), pannello sinistro monolite
(`ui.rs:154-731`) — più la finestra menu (`ui.rs:743-822`). Manca tutto il
resto della shell web: rail, ticker, inspector separato, tooltip, modali.

## 1. Dimensioni esatte → `egui::Panel`

Variabili sorgente: `--hud-height: 58px`, `--rail-width: 72px`,
`--drawer-width: 500px` (legacy, vedi nota drawer), `--ticker-height: 36px`
(`src/styles/theme.css:60-63`). Z-index: hud 20, drawer 25, inspector 30,
tooltip 45, start 60, modal 80 (`theme.css:70-76`).

| Elemento | Web (fonte) | egui |
|---|---|---|
| HUD top | `height: var(--hud-height)` = 58px, full-width, `padding: 0 14px` (`layout.css:229-246`); JSX `App.tsx:1633-1799` | `Panel::top("hud").resizable(false).default_size(58.0)`, `Frame` fill opaco `rgb(18,23,29)`, stroke inferiore ottone `rgba(196,174,118,0.26)` (`layout.css:242`) |
| Nav rail sinistra | `width: var(--rail-width)` = 72px; `left: 12px`; `top: hud+12px` (`layout.css:426-445`); JSX `App.tsx:1802-1846` (9 tab) | `Panel::left("nav-rail").resizable(false).default_size(72.0)`; bottoni 58×52px (`layout.css:449-450`) |
| Drawer comandi | `width: clamp(460px, 34vw, 540px)`; `left: rail+22px` = 94px; `top: hud+12px`; `bottom: ticker+12px` (`layout.css:508-525`); **non** usa `--drawer-width:500px` (`theme.css:62`) | `Panel::left("command-drawer").resizable(false).default_size(34vw clamped 460..540)` — egui non ha `vw`: calcolare per frame `(ctx.viewport_rect().width()*0.34).clamp(460.0,540.0)`, poi applicare i breakpoint sotto |
| Inspector nazione estera | `width: 356px`; `right: 14px`; `top: hud+10px`; `max-height` sottrae hud+ticker+114px (`layout.css:577-595`); JSX `App.tsx:1972-1985` | `Panel::right("inspector").resizable(false).default_size(356.0)`, mostrato solo se la selezione è straniera; alternativa fedele: `Window` ancorata `RIGHT_TOP` (riserva spazio in meno) |
| Ticker notizie | `height: var(--ticker-height)` = 36px, `bottom: 0`, full-width (`layout.css:882-896`); JSX `App.tsx:2042-2061` | `Panel::bottom("news-ticker").resizable(false).default_size(36.0)` |
| Map-mode dock | flottante: `right: 14px; bottom: ticker+12px` (`layout.css:785-796`); JSX `App.tsx:1988-2039` (legend + pill Mappa/Globo + select Colori) | **Non** è un Panel: `Area`/`Window` ancorata `RIGHT_BOTTOM` con offset `[−14, −(36+12)]`; o secondo `Panel::bottom` sottile prima del ticker (riserva spazio, meno fedele) |
| Tooltip globo | `min-width:196px; max-width:260px`, offset cursore `translate(14px,14px)` (`layout.css:723-736`); JSX `App.tsx:1471-1509` | `Area` foreground a `pointer_pos + (14,14)`, larghezza fissa 196–260; mai allocato nel layout centrale (zero-reflow, §4) |

Breakpoint web da riprodurre nel calcolo drawer/inspector:
`max-width:1240px` → drawer 448px, inspector 324px (`layout.css:1294-1308`);
`max-width:980px` → drawer `min(440px, 100vw − rail − 34px)`,
etichette dock nascoste (`layout.css:1310-1326`). In egui: soglie su
`viewport_rect().width()`, confronto prima del `default_size`.

Ordine di presentazione: top/bottom **prima** di left/right, centrale per
ultimo (pattern già in `ui.rs:118,134,154`). Nota onesta: i pannelli web
sono card flottanti con inset 10–14px e raggio 9px (`layout.css:439,517,587`);
i `Panel` egui sono edge-to-edge e riservano spazio alla mappa. V1 minima:
accettare i Panel (la mappa si restringe, i rect di picking vanno comunque
aggiornati in `block.*`, `ui.rs:729-731` — aggiungere rail/drawer/inspector/
ticker a `ShellPointerBlock`). Fedeltà inset: solo con `Window`/`Area`.

## 2. Bottoni → `Style` egui

Base `.btn` (`theme.css:245-270`): padding `8px 13px`, raggio `--radius-sm`
= 5px (`theme.css:53`), font 12.5px/600, gap 7px, fondo
`rgba(31,38,47,0.88)`, bordo `--border-subtle` `rgba(154,165,177,0.17)`
(`theme.css:18`), testo `#ece7da` (`theme.css:23`). Hover: fondo
`42,51,62,0.96`, bordo medium `0.28` (`theme.css:19,263-266`). Active:
`translateY(1px)` (`theme.css:268-270`) — egui non trasla: usare
`widgets.active` più scuro, perdita accettabile. Disabled: `opacity .45`
(`theme.css:129-132`). Taglie: `.btn-sm` 5×9px/11.5px/r6 (`theme.css:343-347`),
`.btn-lg` 11×20px/14px/r10 (`theme.css:349-353`), `.btn-icon` 32×32
(`theme.css:355-360`).

| Classe | Fondo (hover) | Bordo (hover) | Testo | Fonte |
|---|---|---|---|---|
| `.btn-primary` | gradiente `#5d6e54→#485842` (hover `#697d5f→#52644b`) | `182,166,122,0.58` (hover `214,194,140,0.78`) | `#f3eee0` | `theme.css:272-283` |
| `.btn-emerald` | `110,168,125,0.16` (hover `0.26`) | `0.42` (hover `136,192,150,0.65`) | `#a6cfb0` | `theme.css:297-306` |
| `.btn-amber` | `201,157,80,0.16` (hover `0.26`) | `0.42` (hover `218,178,102,0.68`) | `#dec084` | `theme.css:308-317` |
| `.btn-danger`/`.btn-crimson` | `194,93,93,0.16` (hover `0.28`) | `0.45` (hover `212,118,118,0.72`) | `#dfa0a0` | `theme.css:319-330` |
| `.btn-ghost` | trasparente (hover `148,163,184,0.12`) | trasparente | `#b4bfcb` → primary in hover | `theme.css:332-341` |
| `.btn-secondary` | `24,29,36,0.9` (hover `34,41,51,0.96`) | subtle (hover ottone strong `0.45`, `theme.css:20`) | `#b4bfcb` → primary | `theme.css:285-295` |

Stati "attivi" da copiare per rail/tab/dock/velocità (tutti: fondo ottone
trasparente + testo `#f0e6cc` + bordo ottone): nav-rail `layout.css:468-473`;
tab `theme.css:697-702`; inspector-tab `layout.css:646-650`; map-mode
`layout.css:848-852`; speed attivo `layout.css:412-415`, in pausa
`#a88240`/`#171208` (`layout.css:417-420`).

Palette per egui (opaca, §4): panel `rgb(18,23,29)` (`theme.css:9`),
panel-solid `#161b22` (`theme.css:10`), card `rgb(25,31,39)`
(`theme.css:12`), card-hover `rgb(34,41,51)` (`theme.css:13`), input
`rgb(15,19,24)` (`theme.css:14`), testi `#ece7da`/`#b4bfcb`/`#94a1af`
(`theme.css:23-25`), ottone `#c8ae74` (`theme.css:28`), accenti
emerald/amber/crimson/violet `theme.css:30-33`. Raggi: xs3/sm5/md7/lg9/xl11
(`theme.css:52-56`); card e pannelli = md/lg.

Traduzione egui (schema; nomi campi da adattare alla 0.43):
1. Una volta per frame, prima dei Panel (`ui.rs:94`): `ctx.style_mut`
   con `spacing.button_padding = (13,8)`, `item_spacing.x = 7`,
   `visuals.widgets.inactive/hovered/active` = base `.btn`
   (fill/border/text qui sopra, `corner_radius = 5`),
   `visuals.panel_fill` e `window_fill` opachi gunmetal,
   `visuals.selection.bg_fill` = ottone alpha ~0.18–0.20 — è ciò che
   rende attiva una `selectable_label` in ottone (stesso effetto di
   `layout.css:468-473`).
2. Le varianti sono per-widget, non globali: helper
   `btn_kind(ui, kind, label)` che in uno `ui.scope` sovrascrive
   `widgets.inactive/hovered` con fill+stroke+testo della riga in
   tabella, poi `ui.button(...)`. Gradiente `.btn-primary` → solido
   `#52644b` (estremo scuro del gradiente), perdita dichiarata.
3. Attivi espliciti (rail, tab, velocità, Mappa/Globo):
   `selectable_label(active, ...)` con `selection` ottone in (1);
   già usato bene per Mappa/Globo (`ui.rs:136-147`) e scelta nazione
   (`ui.rs:763-765`). Testo attivo `#f0e6cc` via `RichText` quando
   `active`.

## 3. Corrispondenza pannello web ↔ native ↔ intervento minimo

Drawer web: header titolo+chiudi (`App.tsx:1851-1869`), body scorrevole
(`App.tsx:1870-1967`). Native: un solo `ScrollArea` senza header né tab
(`ui.rs:154-157`) e tutto il contenuto impilato sempre visibile.

| Pannello web | Native attuale (`ui.rs`) | Intervento minimo shell | Ore |
|---|---|---|---|
| `OverviewPanel.tsx` (`App.tsx:1871-1877`) | Label economiaate player/straniero mischiate (`161-232`) + obiettivi/mandato (`236-260`) | Estrarre `draw_overview`: griglia KPI 2 col. (pattern `theme.css:708-747`), obiettivi come card | 3 |
| `GovernmentPanel.tsx` (`App.tsx:1878-1888`) | Solo gabinetto nomina/revoca 8 ministeri (`442-501`) | Estrarre `draw_government`: righe ministro/titolare + bottone; direttive e scandali web non esistono in native (fuori shell) | 3 |
| `EconomyPanel.tsx` (`App.tsx:1889-1897`) | Bottoni fissi IRPEF+1, Sanità+0.2 (`502-528`) + label (`166-183`) | Estrarre + `Slider` egui per aliquote/budget al posto dei bottoni fissi (pattern `theme.css:535-567`) | 4 |
| `EnergyPanel.tsx` (`App.tsx:1898-1905`) | Costruisci impianti (`529-548`) + dismetti (`550-568`) | Estrarre `draw_energy`: lista impianti con azione per riga, bottoni `.btn-emerald` | 2 |
| `PoliticsPanel.tsx` + `CampaignPanel.tsx` (`App.tsx:1906-1918`, embed `PoliticsPanel.tsx:442`) | Campagna/opposizione (`364-390`) + leggi (`569-591`) | Estrarre con sotto-tab Governo/Opposizione/Campagna (`selectable_label` ottone, §2) | 4 |
| `DiplomacyPanel.tsx` (`App.tsx:1945-1960`) | Proposte in arrivo Accetta/Rifiuta (`261-305`) + azioni estere (`306-325`) | Estrarre `draw_diplomacy`: card proposta, Accetta emerald / Rifiuta danger (§2); trattati/vertici web assenti in native | 3 |
| `WarPanel.tsx` (`App.tsx:1919-1928`) | Una label "Fronte vs X intensità" (`212-222`) + occupata (`193-195`) | Estrarre `draw_war`: card guerra con `ProgressBar` su `attacker_progress` | 3 |
| `IntelligencePanel.tsx` (`App.tsx:1929-1944`) | Op intel su straniero (`326-362`) + agenzia giocatore budget/posture/agenti (`391-441`) | Estrarre con sottosezioni: Budget / Postura / Agenti / Operazioni | 3 |
| `NewsPanel.tsx` (`App.tsx:1961-1966`) | **Assente**: nessun elenco notizie; solo label hover (`233-235`) e notice (`724-726`) | Serve stato notizie (non in `WorldResources`, `ui.rs:38-47`): shell=`Panel`+lista 2h, stato a carico di altro settore | 2+ |
| `ForeignNationCard.tsx` inspector (`App.tsx:1972-1985`) | Stesso pannello sinistro del giocatore (`161-232`, azioni `306-363`) | `Panel::right` 356px condizionale (§1) quando selezione ≠ giocatore; a sinistra resta il giocatore | 4 |
| `StartScreen.tsx` (`App.tsx:1612`) | `draw_menu` finestra centrata (`743-822`), già `selectable_label` (`763-765`) | Restyle: titolo ottone, griglia nazioni, "Inizia" come primary (§2); card web 640px (`layout.css:56-70`) | 2 |
| `CrisisModal.tsx` (`App.tsx:2104-2105`) | Evento inline nel pannello (`593-634`) | `Window` centrata 560px (`layout.css:974`), contenuto attuale invariato | 2 |
| `OutcomeModal.tsx` (`App.tsx:2109-2115`) | Label + "Continua" inline (`236-242`) | `Window` centrata, stesso contenuto: 1–2h | 2 |
| `ElectionResultModal.tsx` (`App.tsx:2118-2125`) | **Assente** (solo "Elezioni anticipate", `376-378`) | Finestra nuova; serve plumbing risultato (altro settore) | 3+ |
| `PauseMenuModal.tsx` (`App.tsx:2128-2142`) | **Assente** | `Window` 430px (`layout.css:1139`): Riprendi/Salva/Impostazioni/Esci; Esci e Impostazioni richiedono stato | 2 |
| `SettingsModal.tsx` (`App.tsx:2145-2153`) | **Assente** | `Window` 680px (`layout.css:1158`) placeholder; wiring impostazioni fuori shell | 3 |
| `SaveLoadModal.tsx` (`App.tsx:2156-2167`) | Salva/Carica inline singolo slot (`690-723`) | `Window` con Salva/Carica su file singolo (`save_path`, `ui.rs:696,702`) | 2 |

Vuoti di shell (non pannelli): HUD web (`App.tsx:1633-1799`: chip KPI
cliccabili per tab, data, controlli velocità 1/2/4/8x, Salva, Menu) vs
HUD native sole label (`ui.rs:118-133`) — i controlli tempo oggi stanno
in fondo al pannello ("Avanza giorno/mese", `ui.rs:635-689`): portare
chip+speed in HUD ≈ 3h; rail web
9 tab con badge allerta (`App.tsx:1802-1846`, badge `layout.css:483-498`)
vs **nessuna rail**: rail 72px + stato tab che gate-a il drawer ≈ 4h;
dock web legend+Colori (`App.tsx:1988-2039`) vs
dock native solo Mappa/Globo+hover (`ui.rs:134-153`): Area + ComboBox ≈ 2h;
ticker web (`App.tsx:2042-2061`) vs assente: strip 36px ≈ 2h (contenuto
notizie = stato mancante, vedi NewsPanel); toast web (`App.tsx:2065-2101`) vs
label notice (`ui.rs:724-726`): Area top-center ≈ 1h; tooltip web (`App.tsx:1471-1509`) vs
nome hover nel dock (`ui.rs:148-151`): Area a cursore ≈ 2h.

## 4. Regole layout da NON perdere

1. **Zero backdrop-blur, superfici opache.** `--blur-glass/--blur-heavy:
   none`, commento "zero backdrop-filter readback" (`theme.css:42-44`);
   superfici a alpha 0.94–0.97 su scuro (`theme.css:9-15`,
   `layout.css:241,518,588,891`). In egui: `panel_fill`/`fill` con alpha
   255, mai trasparenze che lascino leggere la mappa sotto i pannelli.
2. **Tooltip zero-reflow.** Web: posizionato via ref GPU `translate3d`,
   `willChange: transform`, `left/top: 0` (`App.tsx:1475-1480`), commento
   "Zero-Stutter" (`App.tsx:1470`); `pointer-events:none` e
   `contain: layout style` (`layout.css:726,735`). In egui: `Area`
   foreground all'offset cursore (14,14), nessuna allocazione nel
   layout centrale, non intercettare il picking.
3. **Il drawer lascia la mappa visibile.** Commento esplicito
   "leaves the strategic map clearly visible!" (`layout.css:507`):
   larghezza max 540px, mai full-screen; shell con click-through sulle
   aree vuote (`layout.css:19-29`). In egui: i Panel riservano spazio e
   restringono la vista centrale — comportamento equivalente, a patto
   di aggiornare `block.hud/dock/panel` (`ui.rs:729-731`) per ogni nuovo
   pannello, così il picking Bevy non seleziona sotto la UI.
4. **Ticker sempre in basso, fisso a 36px.** `bottom:0` full-width
   (`layout.css:882-887`); drawer e dock vi si appoggiano a +12px
   (`layout.css:512,788`), l'inspector sottrae ticker dalla sua altezza
   max (`layout.css:583`). In egui: `Panel::bottom` da 36px mostrato tra
   HUD e pannelli laterali, mai sovrapposto alla mappa.
5. Corollari: numeri KPI in tabular-nums/mono (`theme.css:134-146`) —
   in egui font monospace per i valori; scrollbar sottili (`theme.css:159-181`);
   badge allerta solo-dot sulla rail (`layout.css:483-498`); contenuto
   drawer scorrevole con header/footer fissi (`layout.css:527-571`).
