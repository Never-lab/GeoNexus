# GeoNexus — Direzione Artistica Unica (War Room 2026)

**Proprietario:** direzione artistica globale  
**Ambito:** tutto il motore Rust in `native/` (UI, illustrazioni, mappe, globo, HUD, schede, modali, log)  
**Stato:** bozza — in attesa di ok da Nicholas prima di implementare  
**Regola aurea:** un solo stile, una sola palette, un solo linguaggio visivo. Nessun elemento deve sembrare proveniente da un progetto diverso.

---

## 1. Identità visiva

**Nome interno:** *War Room 2026*  
**Metafora:** sala operativa geopolitica moderna, strumenti di comando, cruscotto di Stato. Non è un videogioco, non è un intrattenimento: è una plancia di comando. Ogni schermo, ogni bottone, ogni illustrazione deve sembrare parte dello stesso sistema.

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

**Regola per le illustrazioni:** massimo 4-5 colori per immagine, scelti tra `ACCENT_BRASS`, `TEXT_PRIMARY`, `TEXT_SECONDARY`, `BG_DEEP`, `ACCENT_STEEL` (o uno dei colori semantici se l'illustrazione rappresenta uno stato). Niente colori fotografici, niente gradienti a tema libero.

---

## 3. Stile illustrazioni

Tutte le illustrazioni del progetto seguono un unico stile:

| Attributo | Specifiche |
|---|---|
| **Tecnica** | Vettoriale piatto (flat vector), contorni netti, riempimenti solidi. |
| **Realismo** | Niente foto ritagliate, niente render 3D, niente acquerello, niente pixel art. |
| **Sfumature** | Evitate. Al massimo un dégradé sottile derivato da due colori della palette. |
| **Ombre** | Nessuna ombra proiettata realistica. Eventuale profondità data solo da contorni o sovrapposizioni piatte. |
| **Formato** | RGBA8888 raw, embeddato nel binario con `include_bytes!` (zero dipendenze, zero file esterni). |
| **Dimensioni standard** | Banner: `360×120`. Thumbnail: `160×90` (già definite in `artwork.rs`). |
| **Composizione** | Spazio negativo, soggetto centrato, leggibile anche a dimensioni piccole (thumbnail). |
| **Palette** | Colori della palette tema (vedi §2). Un accent (spesso brass) per il dettaglio chiave. |

**File attuali** (`native/assets/art_rgba/`): 14 immagini già embeddate e usate:
- 3 banner (360×120): `war_banner`, `intel_banner`, `pol_banner`
- 11 thumbnail (160×90): `pol_rally`, `pol_tv`, `pol_social`, `pol_parliament`, `news_war`, `news_intel`, `news_economy`, `news_politics`, `news_energy`, `news_diplomacy`, `news_ai`

Tutte caricate da `native/src/artwork.rs` tramite `ArtKey` e renderizzate con `draw_header_banner()` / `draw_art_thumbnail()` / `draw_news_thumbnail()`.

---

## 4. Tipografia

Una sola famiglia per l'UI, una sola per la cartografia:

| Uso | Font | File | Già embeddato |
|---|---|---|---|
| UI (bottoni, testi, HUD, KPI) | Inter (sans geometrico quadrato) | `Inter-Regular.ttf`, `Inter-Bold.ttf` | Sì |
| Cartografia (paesi, mari, capoluoghi) | Noto Serif | `NotoSerif-Bold.ttf`, `NotoSerif-Regular.ttf` | Sì |

**Regola:** nessun altro font. Le illustrazioni non contengono testo bruciato; il testo viene sovrapposto via egui con i font sopra.

---

## 5. Componenti UI coerenti

Tutte le schede, i banner, le card e i log usano lo stesso sistema componenti:

| Componente | Helper / Token | Dove si usa |
|---|---|---|
| Header banner illustrato | `draw_header_banner(key, height, title, subtitle, accent)` | Guerra, Intelligence, Politica |
| Thumbnail illustrato | `draw_art_thumbnail(key, w, h, border)` | Campagna, news |
| Thumbnail news | `draw_news_thumbnail(category, w, h)` | Tab Notizie |
| Bordo principale | `BORDER_STRONG` (brass) | Card attive, banner |
| Bordo medio | `BORDER_MEDIUM` | Divisori standard |
| Bordo sottile | `BORDER_SUBTLE` | Elementi secondari |
| Radius | `RADIUS_SM` (5), `RADIUS_MD` (7), `RADIUS_LG` (9), `RADIUS_XL` (11), `RADIUS_PILL` (6) | Ovunque |

**Regola:** una nuova scheda o sezione non inventa il proprio stile. Riutilizza `draw_header_banner` o `draw_art_thumbnail` con la `ArtKey` appropriata, o aggiunge una nuova chiave a `artwork.rs` seguendo le stesse specifiche.

---

## 6. Regole "non fare" (coerenza globale)

Per evitare il frammentamento che l'utente vuole evitare:

1. **Non creare illustrazioni in stili diversi.** Una volta scelto il flat vector brass-themed, tutte le nuove illustrazioni devono seguirlo. Niente illustrazione "a acquerello" per una scheda e "a render 3D" per un'altra.
2. **Non moltiplicare le schede con layout diversi.** Tutte le schede principali usano lo stesso schema: header banner + contenuto in card + frame con `BORDER_STRONG` / `BORDER_MEDIUM`.
3. **Non creare "log" separati con stili diversi.** Se una sezione ha bisogno di un elemento illustrato, usa `ArtKey` + `draw_art_thumbnail` o `draw_header_banner`. Non si creano paralleli sistemi di immagini.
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

## 8. Stato attuale (audit rapido)

- ✅ `theme.rs` definisce palette completa, font, radii, bottoni, componenti.
- ✅ `artwork.rs` gestisce 14 chiavi `ArtKey`, cache texture, banner e thumbnail.
- ✅ Tutte le 14 immagini `.rgba` esistono in `native/assets/art_rgba/`.
- ✅ Uso già coerente: Guerra (`WarBanner`), Intelligence (`IntelBanner`), Politica (`PolBanner`), Campagna (5 chiavi), Notizie (7 categorie).
- ⚠️ Nessun documento di direzione artistica vincolante: le aggiunte future potrebbero deviare.
- ⚠️ Alcune illustrazioni riutilizzate (es. `PolRally` per più azioni di campagna): accettabile se lo stile è identico, da verificare caso per caso.

---

**Prossimo passo:** se Nicholas conferma questa direzione, si passa alla Fase 2 (audit esistenze) e poi all'eventuale allineamento delle illustrazioni esistenti. Nessuna modifica al codice o agli asset viene fatta prima dell'ok.
