# Analisi critica — GeoNexus (motore Rust nativo)

Fonte: colloqui di sviluppo, `docs/STATUS.md`, `docs/ARCHITECTURE.md`, `native/src/`, confronto con Geoplanetical (Steam).
Data: 27/12/2026

Questo documento raccoglie i punti critici emersi sull'attuale implementazione di GeoNexus. Non è un verdetto definitivo: è una lista di rischi e aree da intervenire prima di dichiarare il gioco pronto.

---

## 1. Visivo — rischio "tool di sviluppo, non gioco"

| Problema | Dettaglio |
|----------|-----------|
| **egui / bevy_egui** | Interfaccia immediate-mode nata per tool di sviluppo. Manca direzione artistica coerente, transizioni, animazioni di entrata/uscita, hover curati. Si sente "strumento", non "gioco commerciale". |
| **Font di sistema** | `bahnschrift.ttf`, `framd.ttf`, `segoeuib.ttf`, Palatino Linotype, Georgia: dipendenze dal SO dell'utente. Su Linux/Mac il fallback sarà casuale e probabilmente brutto. (Nota: il pull recente ha aggiunto font embedded `Inter` e `Noto Serif` in `native/assets/fonts/`, da verificare che siano effettivamente usati al posto dei font di sistema.) |
| **HUD centrale invasivo** | 5 KPI grandi al centro dello schermo (HUD da 68 px). Su una mappa strategica coprono il territorio. Sembra un cruscotto aziendale, non una war room. |
| **Illustrazioni AI eterogenee** | 14 illustrazioni AI + 63 ritratti HD + 23 ritratti AI. Rischio collage stilistico incoerente: un ritratto "studio" accanto a un banner generato da modello diverso rompe l'immersione. |
| **Nessuna verifica visiva dichiarata** | `docs/STATUS.md` afferma espressamente: resa GUI, globo↔mappa, picking, FPS, memoria, nitidezza ritratti, audio dal vivo "restano a verifica manuale; nessuna issue è dichiarata fatta". Build verde ≠ testato a schermo. |

---

## 2. Tecnico — rischi di architettura e manutenzione

| Problema | Dettaglio |
|----------|-----------|
| **Bevy 0.20.1 acerbo** | Motore giovane, ecosistema piccolo. Mancano strumenti maturi per UI complessa, shader avanzati, post-processing, ottimizzazione su larga scala. Per un simulatore geopolitico con 173 nazioni e globo 3D è una scommessa. |
| **Nessun test automatico su UI/rendering/audio** | 388 test unitari, ma tutti sul motore puro. Zero test su egui, zero sul rendering del globo, zero sull'audio sintetizzato. Un cambiamento al tema o allo shader può rompere la resa visiva senza essere catturato. |
| **Salvataggi JSON** | Facili da corrompere e da barare (modificare i soldi a mano). Non è il formato ideale per savegame complessi con riferimenti incrociati. Accettabile per single-player, ma non robusto. |
| **Niente multiplayer, niente modding dichiarato** | Client-side puro, singolo giocatore. Dopo 20 anni di strategici con multiplayer e workshop (Civ, EU4, HOI4), un titolo senza queste opzioni ha vita corta. |
| **Portabilità incerta** | Asset embedded nel binario (EXE ~170 MB), percorsi `saves/`/`_userdata/` accanto all'EXE in release. Portable su Windows, ma su macOS/Linux la storia è diversa (font, path, backend wgpu). Nessun supporto dichiarato oltre Windows. |
| **Orologio troppo veloce** | 1× = 7,2 s/giorno. Un mese passa in ~3,6 minuti. Le conseguenze di una manovra fiscale o di un trattato si vedono subito: sembra un browser game, non una decisione di governo. È stata aggiunta velocità 0.5x (mese in ~7,2 min), ma resta da verificare se basta. |

---

## 3. Economia / Game Design — rischio "foglio Excel con mappa"

| Problema | Dettaglio |
|----------|-----------|
| **Troppi numeri, poco gioco** | PIL, crescita, inflazione, disoccupazione, debito/PIL, spread, 6 aliquote, 7 voci spesa, curva di Laffer, rating sovrano AAA..CCC. È profondo, ma manca il ciclo azione→conseguenza visibile. Aggiungere aliquote del 2% per vedere lo spread scendere di 0,1 è amministrazione pubblica, non strategia. |
| **Capitale Politico (CP) troppo scarso** | ~5–6 CP/mese per l'Italia (riallineato da ~11). Costringe a scegliere, ma rischia di essere frustrante: non puoi fare una legge, una manovra e un vertice nello stesso mese. Scarsità artificiale che frena l'azione invece di crearne di interessante. |
| **Paralisi da analisi** | Parlamento 15–30 gg, franchi tiratori, negoziazione per partito, coesione coalizione, manovra fiscale con consenso parlamentare, crisi debito, vertici, intelligence… Sei schermate sovrapposte (Economia, Energia, Politica, Guerra, Intelligence, Mondo). Un giocatore casual si perde dopo un'ora. |
| **Nessun obiettivo, nessuna fine partita** | Sandbox puro: inizi nel 2026 e vai avanti. Non c'è condizione di vittoria, scenario con obiettivi, campagna. Dopo aver conquistato o diplomaziato il mondo, cosa fare? Si esaurisce in poche sessioni. |
| **Mondo poco differenziato** | 173 nazioni seminate da `world_2026.json`. Quanto sono realmente diverse oltre a nome, colore e qualche parametro economico? Senza tratti nazionali unici, eventi storici specifici o differenze culturali profonde, dopo poche partite si sente "stessa mappa, numeri diversi". |
| **Notizie decorative** | Ticker a 5 news cliccabili, NewsLog max 100 voci, categoria "Intelligenza Artificiale". Carino, ma se leggere una notizia non cambia la strategia, è atmosfera, non gameplay. |

---

## 4. Posizionamento vs Geoplanetical — rischio copia inferiore

Geoplanetical (Steam, Early Access, ~25 €) ha già:
- Multiplayer fino a 8 giocatori (online, LAN, cross-platform)
- Workshop Steam
- macOS
- Spazio (Luna, Marte)
- 100+ beni commerciali (miniera→fabbrica→paese)
- Alleanze NATO, BRICS, UE, Consiglio Sicurezza ONU
- Leader e partiti **immaginari**

Se GeoNexus prova a inseguirlo su questi fronti, è una copia sbiadita con meno risorse. Il vantaggio di GeoNexus è altrove: **politici e ritratti reali**, crisi vere del 2026, parlamento vero, energia fisica sulla mappa, single-player offline e portatile (EXE standalone, nessun launcher).

---

## 5. Priorità d'intervento (suggerite)

1. **Visivo urgente**: spostare HUD ai bordi, usare i font embedded (`Inter`, `Noto Serif`) invece di quelli di sistema, coerenza stile ritratti/illustrazioni. Gate: `fmt`, `clippy`, `test`, poi **verifica a schermo su 1080p e 4K**.
2. **Orologio**: verificare se 0.5x basta; considerare velocità ancora più lenta o durata mese più lunga.
3. **Economia**: ribilanciare CP, aggiungere "vista comando" semplificata (3 decisioni chiave al mese), collegare notizie a conseguenze immediate.
4. **Obiettivi**: 2–3 scenari brevi con condizioni di vittoria (es. "rientra dal debito in 24 mesi", "gestisci la crisi energetica").
5. **Tecnico**: test minimi su UI/rendering, checksum sui save JSON.

---

## 6. Cosa NON fare (regole del repo `AGENTS.md`)

- Non toccare `src/`, `electron/`, `package.json`, ecc. (TypeScript congelato).
- Non aggiungere dipendenze Cargo senza ok esplicito e riga in `docs/DEPENDENCIES.md`.
- Non dichiarare "fatto", "verificato a vista", "testato a schermo" senza averlo fatto.
- Non promettere multiplayer o modding senza decisione di prodotto.

---

## 7. Nota metodologica

I gate Rust (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`) sono tutti verdi (388 passati, 0 falliti). Tuttavia, per regole del repo, **build verde ≠ testato**. La verifica visiva e uditiva a schermo è manuale e resta da eseguire da chi ha svolto il lavoro. Questo documento non dichiara nulla come "fatto" se non è stato provato a schermo.
