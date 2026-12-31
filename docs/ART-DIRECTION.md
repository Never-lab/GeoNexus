# GeoNexus — Direzione Artistica Unica (War Room 2026)

**Proprietario:** direzione artistica globale  
**Ambito:** tutto il motore Rust in `native/` (UI, illustrazioni, mappe, globo, HUD, schede, modali, log)  
**Stato:** aggiornata (2026-12-29) con illustrazioni originali fittizie War Room 2026  
**Regola aurea:** un solo sistema centralizzato (`artwork.rs`), una sola palette (`theme.rs`), un solo linguaggio visivo. Nessun elemento deve sembrare proveniente da un progetto diverso.

---

## 1. Identità visiva

**Nome interno:** *War Room 2026*  
**Metafora:** videogioco di grande strategia geopolitica moderno — sala operativa War Room 2026, strumenti di comando chiari e coesi. Ogni schermo, ogni bottone, ogni illustrazione deve sembrare parte dello stesso linguaggio visivo.

**Caratteristiche distintive:**
- Sfondi scuri opachi (void/deep/panel), mai bianchi o chiari.
- Accent primario: **ottone antico (brass)** `#c8ae74`, usato come filo conduttore su bordi, titoli attivi, badge e dettagli delle illustrazioni.
- Accent secondari: acciaio, smeraldo, ambra, cremisi, viola — **solo per stati semantici** (ok / warn / danger / neutro), mai per decorazione generale.
- Testo su sfondo scuro: crema/avorio chiaro per il primario, grigio-azzurro per secondario e muto.
- Contorni netti, radii piccoli e consistenti, nessuna ombra eccessiva o effetto vetro fuori tema.

---

## 2. Palette unica (single source of truth)

Tutti i colori vivono in `native/src/theme.rs`. Le illustrazioni **devono usare esclusivamente** questa palette. Non si introduce nessun colore nuovo senza aggiornare `theme.rs` e questo documento.

| Token | Valore | Uso |
|---|---|---|
| `BG_VOID` | `#12171d` | Sfondo più profondo |
| `BG_DEEP` | `#151b22` | Sfondo paneli |
| `BG_PANEL` | `rgba(18,23,29,0.96)` | Paneli principali |
| `BG_CARD` | `rgba(25,31,39,0.94)` | Carte e frame |
| `BG_INPUT` | `rgba(15,19,24,0.96)` | Campi input |
| `ACCENT_BRASS` | `#c8ae74` | Accent primario, bordi attivi, dettagli illustrazioni |
| `ACCENT_STEEL` | `#7d9cb5` | Secondario freddo, link |
| `ACCENT_EMERALD` | `#6ea87d` | Stato positivo / OK |
| `ACCENT_AMBER` | `#c99d50` | Attenzione / cautela |
| `ACCENT_CRIMSON` | `#c25d5d` | Stato negativo / pericolo |
| `ACCENT_VIOLET` | `#9588a8` | Neutro / alternativo |
| `TEXT_PRIMARY` | `#ece7da` | Testo principale |
| `TEXT_SECONDARY` | `#b4bfcb` | Testo secondario |
| `TEXT_MUTED` | `#94a1af` | Testo attenuato |

**Regola per le illustrazioni:** massimo 4-5 colori per immagine, scelti tra `ACCENT_BRASS`, `TEXT_PRIMARY`, `TEXT_SECONDARY`, `BG_DEEP`, `ACCENT_STEEL` (o uno dei colori semantici se l'illustrazione rappresenta uno stato). Le sfumature restano fra tinte della palette; incarnati e legni sono le uniche eccezioni.

---

## 3. Stile visuale: illustrazioni originali fittizie

**Regola di contenuto:** stile unico **War Room 2026 illustrato** con **leader e partiti interamente fittizi**. Ogni immagine è inventata e generata tramite pipeline dedicate (`native/tools/generate_scenes.py`, `native/tools/generate_portraits.py` e asset documentati in [CREDITS.md](../CREDITS.md)). Mai fotografie di persone reali, somiglianze volute, loghi o marchi reali.

Tutti i media UI del progetto sono gestiti in modo centralizzato da `native/src/artwork.rs` tramite `ArtKey` (zero file esterni a runtime, zero dipendenze aggiuntive, decodifica PNG nativa via `bevy::image::Image::from_buffer`):

| Categoria | Specifiche |
|---|---|
| **Banner tab & Sala Strategica** (`native/assets/art_hd/`) | Illustrazione vettoriale fittizia con luci e sfumature War Room 2026 (ombre slate scuro, vignette perimetrali e accenti ottone da `theme.rs`). Formato PNG `1080×360` embedded. Rendering tramite `paint_art_cover` + `cover_uv` (ritaglio centrato con rapporto d'aspetto bloccato: **mai stirato**). |
| **Card Ruolo e Scenari 2026** (`native/assets/art_hd/`) | Illustrazione dello stesso stile in formato PNG `720×405` (16:9) embedded, resa con `paint_art_cover` su `Governo Subito`, `All'Opposizione` e i 5 scenari giocabili. |
| **Miniature Campagna & Notizie** (`native/assets/art_rgba/`) | Illustrazioni dello stesso stile `160×90` in RGBA8888 raw embedded, palette da `theme.rs`. |
| **Ritratti** (`native/assets/portraits_hd/`) | 63 volti inventati `512×512`, pittura a olio su tela (motore `native/tools/portrait_studio`): pennellate visibili, larghe su fondo e abiti e fini su occhi e bocca; luce calda da sinistra, ombre terra d'ombra, colori accesi ma scuri, fondo profondo. Le chiavi (`us_president`, …) indicano solo il ruolo. |
| **Nessun testo bruciato** | Tutti i titoli, badge e sottotitoli vengono disegnati via egui con Inter e Noto Serif sopra l'immagine. |

**Asset attuali (27 chiavi `ArtKey::ALL`, origine in `native/assets/art_hd/CREDITS.md`):**
- 8 banner HD `1080×360` (`native/assets/art_hd/`): `start_banner`, `government_banner`, `economy_banner`, `energy_banner`, `pol_banner`, `world_banner`, `war_banner`, `intel_banner` (più alias `DiplomacyBanner`)
- 2 card ruolo HD `720×405` (`native/assets/art_hd/`): `role_government`, `role_opposition`
- 5 card scenario HD `720×405` (`native/assets/art_hd/`): `scenario_sandbox`, `scenario_energy`, `scenario_ai`, `scenario_debt`, `scenario_storm`
- 11 miniature editoriali `160×90` (`native/assets/art_rgba/`): `pol_rally`, `pol_tv`, `pol_social`, `pol_parliament`, `news_war`, `news_intel`, `news_economy`, `news_politics`, `news_energy`, `news_diplomacy`, `news_ai`

Tutte caricate da `native/src/artwork.rs` tramite `ArtKey` e renderizzate con `panel_header()`, `paint_art_cover()`, `draw_art_thumbnail()` e `draw_news_thumbnail()`.

---

## 4. Tipografia

Una sola famiglia per l'UI, una sola per la cartografia:

| Uso | Font | File | Già embeddato |
|---|---|---|---|
| UI (bottoni, testi, HUD, KPI) | Inter (sans geometrico quadrato) | `Inter-Regular.ttf`, `Inter-Bold.ttf` | Sì |
| Cartografia (paesi, mari, capoluoghi) | Noto Serif | `NotoSerif-Bold.ttf`, `NotoSerif-Regular.ttf` | Sì |

**Regola:** nessun altro font. Le illustrazioni non contengono testo bruciato; il testo viene sovrapposto via egui con i font sopra.

---

## 5. Componenti UI: un set solo

Pulsanti, campi, schede e riquadri esistono **una volta sola**. L'aspetto sta nei file,
non nel codice: `native/assets/ui/` contiene gli SVG (pulsanti, campo, cornice,
interruttore, icone, stemma) e `recipe.json`, la ricetta MaterialCraft che aggiunge
grana e satinatura e produce i PNG. `native/src/skin.rs` li mette a schermo, `theme.rs`
e `modals.rs` li usano. Nessuna schermata disegna un widget proprio: se manca qualcosa,
si aggiunge al set e poi si usa.

**Per cambiare aspetto:** modifica l'SVG o la ricetta, poi da `native/` esegui
`powershell -File tools/build_ui_kit.ps1` (serve MaterialCraft) e ricompila. I PNG sono
incorporati nell'eseguibile. Una nuova icona è una cella in fondo a `icons.svg` e un
nome in `Icon`, nello stesso ordine.

| Serve | Si usa |
|---|---|
| Pulsante | `button`, `button_enabled`, `button_with_icon*`, `icon_button`, `CommandButton` |
| Peso del pulsante | `Primary` (ottone, uno per contesto), `Secondary`, `Ghost`, `Danger`; misure `Small` e `Medium` |
| Schede di un pannello | `tab_bar` |
| Filtro o scelta breve | `segmented_button`, `segmented_icon_button` |
| Scelta con testo o foto | `choice_tile`; riquadro cliccabile `tile` |
| Acceso/spento | `switch` |
| Elenco a discesa, testo | `combo`, `text_input` |
| Numero in evidenza | `stat`, `stat_note` |
| Barra di valore | `meter`, `stat_meter` |
| Blocchi di un pannello | `section`, `row`, `notice`, `section_title`, `title_with_status` |
| Etichetta, legenda | `tag_frame`, `legend_chip` |
| Riquadri sopra la mappa | `chrome_frame`, `popover_frame` |
| Finestre | `modal_frame`, `modal_header`, `modal_footer`, `confirm_box` |
| Testata illustrata | `artwork::panel_header`; miniature `draw_art_thumbnail`, `draw_news_thumbnail` |

**Aspetto:**

- Righe separate da filetti, non riquadri dentro riquadri. Pannelli opachi.
- L'ottone segna solo la selezione e l'azione principale. Verde, ambra e rosso segnalano
  uno stato; un valore normale resta neutro (`quality_color`).
- Titoli di pannelli e finestre in Noto Serif, tutto il resto in Inter.
- Testo minimo 12. Maiuscole solo a inizio frase, niente punti esclamativi; il maiuscolo
  esteso resta alla cartografia.
- Raggi: `RADIUS_SM` 4, `RADIUS_MD` 6, `RADIUS_LG` 8. Spazi a passi di 4.

---

## 6. Regole "non fare" (coerenza globale)

Per evitare il frammentamento che l'utente vuole evitare:

1. **Non creare illustrazioni in stili diversi.** Una volta scelto il flat vector brass-themed, tutte le nuove illustrazioni devono seguirlo. Niente illustrazione "a acquerello" per una scheda e "a render 3D" per un'altra.
2. **Non moltiplicare le schede con layout diversi.** Tutte le schede principali usano lo stesso schema: testata illustrata, schede, sezioni separate da filetti (§5).
3. **Non creare "log" separati con stili diversi.** Se una sezione ha bisogno di un elemento illustrato, usa `ArtKey` + `draw_art_thumbnail` o `panel_header`. Non si creano paralleli sistemi di immagini.
4. **Non usare colori fuori palette.** Ogni colore in un'illustrazione deve avere un corrispondente in `theme.rs`.
5. **Non aggiungere font esterni.** Inter + Noto Serif sono gli unici due.

---

## 7. Piano di attuazione a fasi

| Fase | Obiettivo | Azioni | Gate |
|---|---|---|---|
| **1. Documentazione** | Congelare la direzione | Scrivere `docs/ART-DIRECTION.md` (questo file) | Ok di Nicholas |
| **2. Audit esistenze** | Verificare coerenza attuale | Controllare che le 14 illustrazioni esistenti rispettino la palette e lo stile; mappare dove ogni `ArtKey` è usato | Report |
| **3. Allineamento** | Portare l'esistente allo standard | Se necessario, rigenerare/adattare le illustrazioni esistenti alla palette unica; assicurarsi che ogni scheda usi gli stessi componenti | `cargo test` verde |
| **4. Estensione coerente** | Coprire le lacune | Aggiungere nuove `ArtKey` solo dove serve, sempre tramite `artwork.rs`, mai con sistemi paralleli | `cargo test` verde |
| **5. Verifica finale** | Conferma visiva | Avvio EXE, screenshot, controllo che tutto parli lo stesso linguaggio | Dichiarazione "fatto" da Nicholas |

---

## 8. Stato attuale (audit 2026-12-29)

- ✅ `theme.rs` definisce palette completa, font, radii, bottoni, componenti.
- ✅ `artwork.rs` gestisce 27 chiavi `ArtKey`, cache texture, `cover_uv` anti-stretching, banner HD `1080×360`, card `720×405` e miniature `160×90`.
- ✅ Tutti i 15 PNG HD in `native/assets/art_hd/` (originali, vedi `CREDITS.md`) e le miniature in `native/assets/art_rgba/` superano il test automatico in `artwork.rs`.
- ✅ Uso coerente su tutte le tab (`Stato`, `Governo`, `Economia`, `Energia`, `Politica`, `Mondo`, `Guerra`, `Intelligence`, `Notizie`) e in Nuova Partita (card ruolo e 5 scenari 2026).

## Modelli 3D sulla mappa

Riferimento di atmosfera: i plastici da stato maggiore (stile *Hearts of Iron 4*, senza
usarne gli asset). Vernici spente, mai colori pieni da giocattolo; sporco e bordi
consumati; niente vernice trasparente lucida; ombra al suolo coerente con il sole della
mappa. Dimensioni solo da `map_size`. Dettagli: `native/assets/authoring/README.md`.
