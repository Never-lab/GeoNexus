# UI-NATIVE-MAP-SPEC — Audit mappa web → spec per il nativo (Settore 10)

Scope: solo lettura su web (`src/data/hoi4Palette.ts`, `src/components/Globe3D.tsx`,
`src/components/WorldMapHOI4.tsx`) e confronto con nativo (`native/src/globe.rs`,
`native/src/countries.rs`, `native/src/map.rs`, `native/src/ships.rs`, più
`picking.rs`/`economy.rs`/`war.rs`/`view.rs` dove servono allo stato attuale).
Ogni valore numerico sotto ha fonte `file:riga` sul checkout al momento dell'audit.
Le ore sono stime di implementazione, non valori di codice.

## 1. Token esatti

### 1.1 Token condivisi web↔2D/3D — `HOI4_MAP_COLORS`

Fonte unica: `src/data/hoi4Palette.ts:176-196`.

| Token | Valore | Fonte |
|---|---|---|
| `oceanDeep` | `#182430` | `src/data/hoi4Palette.ts:177` |
| `oceanMid` | `#1f2f3e` | `src/data/hoi4Palette.ts:178` |
| `oceanShallow` | `#2b4254` | `src/data/hoi4Palette.ts:179` |
| `oceanCoastGlow` | `#365266` | `src/data/hoi4Palette.ts:180` |
| `terrainNeutral` | `#5c6158` | `src/data/hoi4Palette.ts:181` |
| `borderDark` | `#13171d` | `src/data/hoi4Palette.ts:182` |
| `borderCoast` | `#0f141a` | `src/data/hoi4Palette.ts:183` |
| `borderPlayer` | `#d6be86` | `src/data/hoi4Palette.ts:184` |
| `borderSelected` | `#e5d5a8` | `src/data/hoi4Palette.ts:185` |
| `borderHover` | `#ebe4d1` | `src/data/hoi4Palette.ts:186` |
| `graticule` | `rgba(170,190,206,0.08)` | `src/data/hoi4Palette.ts:187` |
| `graticuleMajor` | `rgba(196,182,146,0.14)` | `src/data/hoi4Palette.ts:188` |
| `labelFill` | `#e8e2d2` | `src/data/hoi4Palette.ts:189` |
| `labelStroke` | `rgba(12,16,20,0.88)` | `src/data/hoi4Palette.ts:190` |
| `capitalGold` | `#d8bc78` | `src/data/hoi4Palette.ts:191` |
| `tradeRoute` | `#7aa0b8` | `src/data/hoi4Palette.ts:192` |
| `energyRoute` | `#c49b56` | `src/data/hoi4Palette.ts:193` |
| `warRoute` | `#b84b4b` | `src/data/hoi4Palette.ts:194` |
| `unrestRing` | `#c4934a` | `src/data/hoi4Palette.ts:195` |

Nota: `borderHover`/`ocean*` sono definiti nei token ma i rispettivi disegni
effettivi usano valori propri (vedi §1.3–§1.5); non assumere che il token sia
il pixel finale.

### 1.2 Colori nazioni (political)

- Tabella esplicita per ISO numerico: `HOI4_COUNTRY_COLORS`,
  `src/data/hoi4Palette.ts:14-149`. Esempi di riferimento: Italia `380` =
  `#55704e` (`src/data/hoi4Palette.ts:16`), Germania `276` = `#585f66`
  (`src/data/hoi4Palette.ts:17`), Francia `250` = `#496380`
  (`src/data/hoi4Palette.ts:18`), Regno Unito `826` = `#8c5358`
  (`src/data/hoi4Palette.ts:19`), Russia `643` = `#7c433f`
  (`src/data/hoi4Palette.ts:56`), Stati Uniti `840` = `#47637f`
  (`src/data/hoi4Palette.ts:113`), Cina `156` = `#947c4b`
  (`src/data/hoi4Palette.ts:130`), Giappone `392` = `#957b77`
  (`src/data/hoi4Palette.ts:132`), Australia `036` = `#826556`
  (`src/data/hoi4Palette.ts:146`).
- Nazioni minori senza voce esplicita: palette a sedici toni
  `HOI4_MINOR_PALETTE` = `#5a6f5e #5d7180 #877858 #7d5d5b #6c745c #756975
  #856c54 #597272 #7c765a #686f78 #846258 #617464 #786e60 #636d7d #7f7254
  #706163`, `src/data/hoi4Palette.ts:154-171`; scelta tramite FNV-1a
  (offset `2166136261`, primo `16777619`) sull'ISO,
  `src/data/hoi4Palette.ts:198-205` e indice `hash % 16` formale
  (`HOI4_MINOR_PALETTE.length`), `src/data/hoi4Palette.ts:256-260`.
- Territorio del giocatore in `political`: base esplicita lerped verso
  RGB `(215,205,175)` con `t=0.08`, `src/data/hoi4Palette.ts:356-359`.
- Banda interna HOI4 (signature): `band = scaleRgb(base, 0.65)`,
  `src/data/hoi4Palette.ts:416-418`; senza nazione: fill `terrainNeutral`
  `#5c6158` (`src/data/hoi4Palette.ts:181`) e banda `scaleRgb(neutral, 0.78)`,
  `src/data/hoi4Palette.ts:340-346`.
- Intensità emissive globo: player `0.14`, in guerra `0.2`, altrimenti `0.06`,
  `src/components/Globe3D.tsx:583-590`; materiale paese di default
  `emissiveIntensity 0.06`, `src/components/Globe3D.tsx:1105-1113`.
- Antartide (solo globo, ISO `010`): `#4a545e`; terra senza nazione:
  `#3a4249`, `src/components/Globe3D.tsx:552-553` e selezione a
  `src/components/Globe3D.tsx:573-575`.

### 1.3 Globo 3D — oceano, graticola, atmosfera, stelle, bordi

- Raggi: oceano `2.0`, graticola `2.003`, paesi `2.009`, bordi `2.013`,
  highlight `2.0165`, atmosfera interna `2.02`, esterna `2.2`,
  `src/components/Globe3D.tsx:52-58`.
- Oceano globo: sfera `96×64` segmenti (`src/components/Globe3D.tsx:1074`),
  `MeshPhongMaterial` colore `0x1b2b3a`, emissivo `0x091119`, speculare
  `0x263d50`, `shininess 10`, `src/components/Globe3D.tsx:1075-1080`.
  Nessuno shader oceano: gli shader a `src/components/Globe3D.tsx:480-549`
  sono atmosfera Fresnel (outer `#6a8296`/`#273747` a
  `src/components/Globe3D.tsx:484-485`, formula `pow(ndv*1.45,3.2)*0.34` con
  alfa clampato a `0.42` a `src/components/Globe3D.tsx:503-506`; rim interno
  `#8da2b5` a `src/components/Globe3D.tsx:519`, `pow(rim,4.8)*0.22` a
  `src/components/Globe3D.tsx:536-538`).
- Graticola globo: paralleli ogni `15°` da `-75` a `75` con passo lon `4`
  (`src/components/Globe3D.tsx:448-456`), meridiani ogni `15°` con passo lat
  `4` da `-84` a `84` (`src/components/Globe3D.tsx:458-466`), raggio
  `GRATICULE_RADIUS` (`src/components/Globe3D.tsx:452`), materiale
  `0x5c7285` opacità `0.16` (`src/components/Globe3D.tsx:470-475`).
  Diverso dal token 2D `graticule` di §1.1.
- Stelle: `1800` punti (`src/components/Globe3D.tsx:392`), palette
  `#c8cfd6 #a8b3bd #d2cbb8 #95a3b0` (`src/components/Globe3D.tsx:395-400`),
  raggio `26 + rand*34` (`src/components/Globe3D.tsx:414`), luminosità
  `0.2 + pow(rand,2.2)*0.45` (`src/components/Globe3D.tsx:421`), punti
  `size 0.11`, opacità `0.55` (`src/components/Globe3D.tsx:431-438`).
- Bordi fusi globo: `LineBasicMaterial` `0x13171d` (= `borderDark`,
  `src/data/hoi4Palette.ts:182`), opacità `0.78`, a raggio `2.013`,
  `src/components/Globe3D.tsx:1142-1158`.
- Bordo player globo: `borderPlayer` `#d6be86` (`src/data/hoi4Palette.ts:184`),
  opacità `0.92`, `src/components/Globe3D.tsx:1160-1171`.
- Bordo selected globo: `borderSelected` `#e5d5a8` (`src/data/hoi4Palette.ts:185`),
  opacità `0.92`, `src/components/Globe3D.tsx:1174-1185`.
- Hover globo: nessun bordo linea dedicato; tint fill verso `#e6dfd0` con
  lerp `0.15`, emissivo verso `#c8ba94` con lerp `0.35`, intensità
  `min(0.38, base+0.12)`, `src/components/Globe3D.tsx:557-558` e
  `src/components/Globe3D.tsx:654-658`.
- Selected globo (fill): tint verso `#ebe2c9` lerp `0.16`, emissivo fisso
  `#9c8652`, intensità almeno `0.22`, `src/components/Globe3D.tsx:555-556` e
  `src/components/Globe3D.tsx:648-652`.
- Capitale player globo: anello `capitalGold` `#d8bc78`
  (`src/data/hoi4Palette.ts:191`), interno `0.015`, esterno `0.023`, opacità
  `0.78`, quota `2.017` (`src/components/Globe3D.tsx:1540`), gemma
  octaedro `0.015` colore `#e8d8ad` a quota `2.038`
  (`src/components/Globe3D.tsx:1552-1557`), pulso `amp 0.25`, `speed 2.0`
  (`src/components/Globe3D.tsx:1542-1550`).

### 1.4 Mappa 2D — oceano, graticola, rilievi, bande, bordi

- Proiezione Miller, latitudine clamp `-58..78`
  (`src/components/WorldMapHOI4.tsx:75-76` e `src/components/WorldMapHOI4.tsx:79-82`),
  canvas `MAP_W=4096` (`src/components/WorldMapHOI4.tsx:88-90`).
- Oceano 2D procedurale (raster `1024×482` circa: `TW=1024`,
  `TH=round(TW*MAP_H/MAP_W)`, `src/components/WorldMapHOI4.tsx:790-792`):
  base `(28,43,58)` cioè `#1c2b3a` con shade per latitudine
  `1-min(1,|lat|/85)*0.22` e clamp R `16..54`, G `26..72`, B `36..90`,
  `src/components/WorldMapHOI4.tsx:935-942`.
- Graticola 2D solo su oceano: linee ogni `15°` lon `-180..180` e lat
  `-45..75`, spessore `1.1`, colore token `graticule`
  (`src/components/WorldMapHOI4.tsx:998-1015`); equator/tropici tratteggiati
  `[10,8]`, spessore `1.25`, lat `0, 23.5, -23.5`, colore `graticuleMajor`
  (`src/components/WorldMapHOI4.tsx:1016-1026`).
- Scaffali costieri (bathymetry): 3 passate `rgba(48,76,96,0.24)` spessore
  `34`, `rgba(64,98,120,0.30)` spessore `17`, `rgba(86,124,144,0.28)`
  spessore `7`, più ombra costa `rgba(7,11,16,0.55)` spessore `4.5` offset
  `(2.5,2.5)`, `src/components/WorldMapHOI4.tsx:1035-1056`.
- Rilievo: cinture montuose `MOUNTAIN_BELTS` con `30` voci
  (`src/components/WorldMapHOI4.tsx:289-325`, conteggio dalle voci elencate),
  patch biome `15` voci (`src/components/WorldMapHOI4.tsx:336-355`),
  elevazione `macro*0.32 + mtn*(0.48+0.65*ridge) + ridge*0.14`
  (`src/components/WorldMapHOI4.tsx:854`), base biome `(104,107,88)`
  (`src/components/WorldMapHOI4.tsx:858-860`), blend foresta verso
  `(72,85,69)` max `0.85` (`src/components/WorldMapHOI4.tsx:892-898`), deserto
  verso `(142,131,107)` max `0.88` (`src/components/WorldMapHOI4.tsx:899-905`),
  tundra verso `(122,129,130)`
  (`src/components/WorldMapHOI4.tsx:906-912`), roccia sopra `elev>0.62` verso
  `(134,132,125)` (`src/components/WorldMapHOI4.tsx:913-919`), neve sopra
  `elev>0.98` verso `(178,182,184)` (`src/components/WorldMapHOI4.tsx:920-925`).
- Hillshade: luce NW `(-0.64,-0.60,0.48)`
  (`src/components/WorldMapHOI4.tsx:957-960`), gradienti `*5.2`
  (`src/components/WorldMapHOI4.tsx:969-970`), shade
  `clamp(128+(dot-0.48)*195, 24, 238)`
  (`src/components/WorldMapHOI4.tsx:978-985`); compositing `soft-light`
  alfa `0.72` + `multiply` alfa `0.24`
  (`src/components/WorldMapHOI4.tsx:1531-1537`).
- Wash politico 2D: alfa interno `0.46` in `political`, `0.6` negli altri modi
  (`src/components/WorldMapHOI4.tsx:1478`); banda interna alfa `0.66`/`0.72`
  (`src/components/WorldMapHOI4.tsx:1479`), due passate spessore `11.5` con
  alfa `×0.62` e spessore `4.6` (`src/components/WorldMapHOI4.tsx:1508-1514`),
  colore banda = `scaleRgb(base,0.65)` (`src/data/hoi4Palette.ts:417`).
- Frontiere scure 2D: `rgba(14,18,23,0.80)`, spessore `1.65`
  (`src/components/WorldMapHOI4.tsx:1545-1546`).
- Hover 2D: fill `rgba(238,232,214,0.08)` se zoom `≥2.2` altrimenti `0.14`,
  stroke `rgba(235,228,208,0.78)`, spessori `1.45` + alone scuro `1.2`
  (`src/components/WorldMapHOI4.tsx:2293-2301`). Il token `borderHover`
  `#ebe4d1` (`src/data/hoi4Palette.ts:186`) non è il valore hard-coded qui.
- Player 2D: stroke `borderPlayer`, spessore `2.15`, alone scuro `2.0`
  (`src/components/WorldMapHOI4.tsx:2329-2336`).
- Selected 2D: fill `rgba(235,225,195,0.13)`, stroke `borderSelected`,
  spessore `2.1`, alone `1.8` (`src/components/WorldMapHOI4.tsx:2338-2347`);
  helper alone `rgba(10,14,18,0.72)` (`src/components/WorldMapHOI4.tsx:2280-2284`).
- Capitale player 2D: disco r `6.2` fill `rgba(18,22,28,0.78)`, stroke
  `capitalGold` spessore `1.3`, stella raggio esterno `4.4` interno `1.9`
  fill `capitalGold` (`src/components/WorldMapHOI4.tsx:2786-2796`).
- Capitale selected straniera 2D: disco r `4.8` fill `rgba(16,20,25,0.85)`,
  stroke `borderSelected` spessore `1.4`, punto r `1.8` fill
  `borderSelected` (`src/components/WorldMapHOI4.tsx:2838-2849`).
- War hatch 2D: pattern `16×16`, stroke `rgba(138,36,38,0.48)` spessore `2.4`
  (`src/components/WorldMapHOI4.tsx:1083-1097`), applicato se in guerra
  (`src/components/WorldMapHOI4.tsx:1516-1520`).

### 1.5 Etichette 2D (il globo 3D non ha label testuali di paese)

- Fill `labelFill` `#e8e2d2` (`src/data/hoi4Palette.ts:189`), stroke
  `labelStroke` `rgba(12,16,20,0.88)` (`src/data/hoi4Palette.ts:190`,
  applicato a `src/components/WorldMapHOI4.tsx:2479`); evidenziate (player/
  selected/hover) fill `#f4ebd0` (`src/components/WorldMapHOI4.tsx:2536`).
- Font paesi: `700 Georgia serif`, dimensione clamp `8.5..22`
  (`src/components/WorldMapHOI4.tsx:2507-2517`); soglie di visibilità su span
  schermo: evidenziata `18`, importante/major `28`, altre `48`
  (`src/components/WorldMapHOI4.tsx:2497-2499`); alfa fade su `26`px oltre
  soglia, etichetta `0.96` se evidenziata altrimenti `0.8`
  (`src/components/WorldMapHOI4.tsx:2533-2534`); stroke `max(2.3, px*0.24)`
  (`src/components/WorldMapHOI4.tsx:2535`).
- Etichette regionali: solo zoom `≥3.0`
  (`src/components/WorldMapHOI4.tsx:2584-2587`), font `600 Georgia serif`
  clamp `8.2..12.5` (`src/components/WorldMapHOI4.tsx:2611-2622`), fill
  `#ddd4bc`, hover `#f8ebc2`, stroke `rgba(11,15,20,0.88)`
  (`src/components/WorldMapHOI4.tsx:2592` e `src/components/WorldMapHOI4.tsx:2641`).
- Collisioni: box piazzati con priorità (più grandi prima) e scarto se
  collidente, `src/components/WorldMapHOI4.tsx:2547-2572`. Testo sempre
  orizzontale centrato (`textAlign center`, `textBaseline middle`,
  `src/components/WorldMapHOI4.tsx:2476-2477`): nessuna curva lungo i bordi.

### 1.6 Modi dati (palette `resolveHoi4NationTint`, non political)

- GDP per capita `gdpB*1000/max(0.05,populationM)`
  (`src/data/hoi4Palette.ts:364`); stop `#3d424a@1500 #4a5968@5500
  #506d68@15000 #6b7b57@30000 #948450@48000 #b39a5c@72000`
  (`src/data/hoi4Palette.ts:276-283`).
- Energy: stop `#853d3d@0.8 #995248@0.92 #9c7b48@0.97 #7f804e@1.02
  #547558@1.08 #4c7a62@1.25` (`src/data/hoi4Palette.ts:285-292`).
- Stability: composito `stability*0.65+(100-unrest)*0.35` clamp `0..100`
  (`src/data/hoi4Palette.ts:375-378`); stop `#853d3d@25 #995748@45
  #997d4b@60 #5c7858@76 #4d735b@92` (`src/data/hoi4Palette.ts:294-300`).
- Inflation: stop `#507358@1.2 #657856@2.6 #96804a@4.2 #9c6644@6.0
  #8f4644@8.5 #733336@14.0` (`src/data/hoi4Palette.ts:302-309`).
- Diplomacy: player `#4f7856`, war `#8e3b3d`, hostile/sanzioni `#8f5c44`,
  ally `#4a6987`, friend `#5c7a65`, neutral `#61666b`
  (`src/data/hoi4Palette.ts:311-316`); soglie relazione `≥22` e `≤-22` con
  lerp clampati `0.45` (friend→neutral) e `0.65` (hostile→war)
  (`src/data/hoi4Palette.ts:396-406`).

## 2. Archi web: formule e regole di visibilità

### 2.1 Globo 3D — Bézier quadratica

`buildArcCurve` (`src/components/Globe3D.tsx:696-717`):

```text
start = latLonToVec3(fromLat, fromLon, surfaceRadius)
end   = latLonToVec3(toLat,   toLon,   surfaceRadius)
chord = |end - start|
mid   = start + end; if |mid|^2 < 1e-4: mid = (0,1,0)   // antipodale → Polo Nord
apex  = surfaceRadius + min(1.15, 0.14 + chord*0.26) + altitudeBonus
control = normalize(mid) * apex
curve = QuadraticBezierCurve3(start, control, end)
```

Campionamento linee: `getPoints(36)` per trade/energy/war
(`src/components/Globe3D.tsx:1656`, `src/components/Globe3D.tsx:1686`,
`src/components/Globe3D.tsx:1737`). Il punto viaggiante è valutato sulla
stessa curva (`curve.getPoint(u)`), `src/components/Globe3D.tsx:1423-1431`.

| Tipo | Raggio superficie | `altitudeBonus` | Linea | Punto (dot) | Moto punto |
|---|---|---|---|---|---|
| Trade | `2.015` (`src/components/Globe3D.tsx:1655`) | `0` (stessa riga) | `tradeRoute #7aa0b8` (`src/data/hoi4Palette.ts:192`), opacità `0.38` (`src/components/Globe3D.tsx:1642-1647`) | `#a8c2d4` (`src/components/Globe3D.tsx:1641`), sfera `0.01` (`src/components/Globe3D.tsx:1640`) | `speed 0.18+(idx%3)*0.03`, `offset (idx*0.27)%1` (`src/components/Globe3D.tsx:1662-1667`) |
| Energy | `2.015` (`src/components/Globe3D.tsx:1685`) | `0.06` (stessa riga) | `energyRoute #c49b56` (`src/data/hoi4Palette.ts:193`), opacità `0.52` (`src/components/Globe3D.tsx:1672-1677`) | `#d9be82` (`src/components/Globe3D.tsx:1671`) | `speed 0.28+(idx%3)*0.05`, `offset (idx*0.31+0.5)%1` (`src/components/Globe3D.tsx:1692-1697`) |
| War | `2.016` (`src/components/Globe3D.tsx:1736`) | `0.1` (stessa riga) | `warRoute #b84b4b` (`src/data/hoi4Palette.ts:194`), opacità `0.68` (`src/components/Globe3D.tsx:1717-1725`) | `#d47874` (`src/components/Globe3D.tsx:1716`), sfera `0.012` (`src/components/Globe3D.tsx:1715`) | `speed 0.42`, `offset (idx*0.37)%1` (`src/components/Globe3D.tsx:1743-1748`) |

Visibilità globo:

- Trade: solo `player.tradePartners`, partner esistente e `≠ player`
  (`src/components/Globe3D.tsx:1650-1653`). Sempre visibili finché esiste il
  partner (nessuna condizione di zoom/menu nel blocco archi).
- Energy: solo `player.energyPartners`, partner esistente e `≠ player`
  (`src/components/Globe3D.tsx:1680-1683`).
- War: **tutte** le `activeWars`, se attaccante e difensore esistono
  (`src/components/Globe3D.tsx:1728-1736`); beacon su belligeranti
  deduplicati (`src/components/Globe3D.tsx:1714`, `src/components/Globe3D.tsx:1731-1732`),
  anelli `#b84b4b` opacità `0.82` quota `2.021` e `#c96b68` opacità `0.88`
  quota `2.022` (`src/components/Globe3D.tsx:1763-1765`).
- Unrest: `unrestPct > 58` e nazione non già beacon di guerra, anello
  `unrestRing` opacità `0.72` quota `2.019`
  (`src/components/Globe3D.tsx:1786-1792`).
- Con `reducedAnimations` i punti viaggiante sono nascosti e i beacon
  restano statici a opacità ridotta (`src/components/Globe3D.tsx:1394-1414`).

### 2.2 Mappa 2D — quadratica in spazio schermo

Endpoint da lat/lon di capitale via proiezione Miller, con wrap lon più
corto `shortestWrappedDx` (`src/components/WorldMapHOI4.tsx:1264-1277` per war,
`src/components/WorldMapHOI4.tsx:1303-1331` per trade/energy). Disegno
(`src/components/WorldMapHOI4.tsx:2409-2420`):

```text
dist  = hypot(sx2-sx1, sy2-sy1)
lift  = min(72, dist*0.16) * curveSign
midX  = (sx1+sx2)/2 ; midY = (sy1+sy2)/2 - lift
path  = quadraticCurveTo(midX, midY, sx2, sy2)
pip u = (tSec*speed + phase) % 1   // Bézier quadratica, raggio lineW+1.1
```

| Tipo | `curveSign` | Dash | Linea | Pip | `speed` / `phase` |
|---|---|---|---|---|---|
| Trade | `1` (`src/components/WorldMapHOI4.tsx:2448`) | `[5,6]` (`src/components/WorldMapHOI4.tsx:51`) | `rgba(122,160,184,0.42)` (= `tradeRoute` `#7aa0b8`, `src/data/hoi4Palette.ts:192`), spessore `1.25` (`src/components/WorldMapHOI4.tsx:2445-2450`) | `rgba(176,206,224,0.78)` (`src/components/WorldMapHOI4.tsx:2446`) | `0.14+(i%3)*0.02` / `(i*0.29)%1` (`src/components/WorldMapHOI4.tsx:1313-1314`) |
| Energy | `1.35` (`src/components/WorldMapHOI4.tsx:2456`) | `[7,5]` (`src/components/WorldMapHOI4.tsx:52`) | `rgba(196,155,86,0.54)` (= `energyRoute` `#c49b56`, `src/data/hoi4Palette.ts:193`), spessore `1.45` (`src/components/WorldMapHOI4.tsx:2453-2458`) | `rgba(226,194,128,0.85)` (`src/components/WorldMapHOI4.tsx:2454`) | `0.18+(i%3)*0.03` / `(i*0.37+0.4)%1` (`src/components/WorldMapHOI4.tsx:1328-1329`) |
| War | `1.15` (`src/components/WorldMapHOI4.tsx:2466`) | `[6,4]` (`src/components/WorldMapHOI4.tsx:53`) | `rgba(184,75,75,0.72)` (= `warRoute` `#b84b4b`, `src/data/hoi4Palette.ts:194`), spessore `1.75` (`src/components/WorldMapHOI4.tsx:2463-2468`) | `rgba(224,118,114,0.92)` (`src/components/WorldMapHOI4.tsx:2464`) | `0.26` / `(i*0.31)%1` (`src/components/WorldMapHOI4.tsx:1274-1275`) |

Scorrimento dash: `lineDashOffset = -tSec*speed*18`
(`src/components/WorldMapHOI4.tsx:2414-2416`). Culling schermo con margine
`80`px (`src/components/WorldMapHOI4.tsx:2399`, `src/components/WorldMapHOI4.tsx:2407`).

Visibilità 2D:

- Trade/energy: solo nazioni partner del player esistenti e `≠ player`
  (`src/components/WorldMapHOI4.tsx:1303-1331`); **nascoste in menu**:
  blocco `if (!inMenuRef.current)` (`src/components/WorldMapHOI4.tsx:2442-2459`).
- War: tutte le `activeWars` con entrambi i lati esistenti
  (`src/components/WorldMapHOI4.tsx:1252-1277`), disegnate anche in menu
  (`src/components/WorldMapHOI4.tsx:2461-2468`).
- Dash animati e pip solo se `!isPerfMode && !reducedAnim`; altrimenti linea
  continua statica (`src/components/WorldMapHOI4.tsx:2377-2378`,
  `src/components/WorldMapHOI4.tsx:2391`, `src/components/WorldMapHOI4.tsx:2422`).
- Beacon guerra 2D: pulso `sin(t*4.2)`, raggio `8+pulse*6` (`10` se
  reduced), centro `#a83c3c` r `4`
  (`src/components/WorldMapHOI4.tsx:2722-2748`); unrest `>58` e non in guerra,
  anello raggio `6+pulse*4` (`7.5` reduced)
  (`src/components/WorldMapHOI4.tsx:1288-1290`, `src/components/WorldMapHOI4.tsx:2753-2774`).

### 2.3 Stato dati equivalente nel nativo (pronto da usare)

- Trade: `partner_isos()` (`native/src/economy.rs:1294-1295`), già usato da
  `ships.rs` (`native/src/ships.rs:59`, `native/src/ships.rs:76`).
- Energy: `energy_partner_isos()` (`native/src/economy.rs:1306-1307`) — nessun
  uso grafico attuale.
- War: `ActiveWars.fronts` con `attacker`/`defender`
  (`native/src/war.rs:8-15`) — nessun uso grafico attuale.
- Coordinate: `lat` (`native/src/economy.rs:98`) e `lon`
  (`native/src/economy.rs:61`) per nazione, già usate dalle navi
  (`native/src/ships.rs:68`, `native/src/ships.rs:83`).
- Nota di snapshot: durante questo audit sono comparsi nel working tree file
  concorrenti non nel perimetro assegnato e non scritti dall'autore di questa
  spec (es. `native/src/routes.rs`, `native/src/planes.rs`); non risultano
  registrati in `native/src/main.rs` al momento del controllo finale. Le
  righe "nativo oggi" di §3 descrivono il codice registrato/perimetrale letto
  in §2.3; se quei file vengono integrati, righe archi/aerei vanno rilette.

## 3. Tabella "web vs nativo oggi"

| Elemento | Web (fonte) | Nativo oggi (fonte) | Intervento minimo consigliato (stima) |
|---|---|---|---|
| Colore nazioni | Palette HOI4 esplicita + minor FNV (§1.2). | `nation_color`: FNV stesso seed/primo ma `hue=hash%360`, `HSL(hue,0.35,0.48)` arbitrario (`native/src/countries.rs:275-283`); usato da globo (`native/src/countries.rs:59-75`) e mappa (`native/src/map.rs:49-64`), sempre `unlit:true`. | **P0 — sostituire il corpo di `nation_color`** con copia della tabella `HOI4_COUNTRY_COLORS` (`src/data/hoi4Palette.ts:14-149`) + minor a sedici toni con `hash%16` (`src/data/hoi4Palette.ts:154-171`, `src/data/hoi4Palette.ts:256-260`). Un solo punto tocca globo+mappa. **Stima: 0.5–1 h** (+ test su Italia `#55704e`, `src/data/hoi4Palette.ts:16`). |
| Oceano | Globo `#1b2b3a`+emissivo `#091119` (§1.3); 2D procedurale `#1c2b3a` con noise/shelves/graticola (§1.4). | Colore piatto `Color::srgb(0.08,0.22,0.38)` ≈ `#143861`: globo (`native/src/globe.rs:25-32`), mare mappa identico (`native/src/map.rs:31-36` e rettangolo `-180..180/-90..90` a `native/src/map.rs:70-86`). Nessun atmosfera/stelle/graticola. | **Quick win**: impostare `base_color` a `#1b2b3a` (`src/components/Globe3D.tsx:1076`) in entrambi i file, tenere `unlit`. **Stima: 5 min**. Atmosfera/graticola vedi righe sotto. |
| Graticola | Globo `0x5c7285` alfa `0.16` ogni `15°` (§1.3); 2D baker su oceano (§1.4). | Assente (nessuna linea/graticola in `globe.rs`/`map.rs`). | Solo globo, fase 1 opzionale: mesh `LineList`/strisce sottili mergiate a raggio `2.003` (`src/components/Globe3D.tsx:53`) con passo `15°` (`src/components/Globe3D.tsx:449`, `src/components/Globe3D.tsx:459`). **Stima: 2–3 h**. In mappa flat rimandare (vedi §4). |
| Archi (linee rotta) | Bézier §2.1 / quadratica 2D §2.2, colori/opacità §2. | **Nessuna linea**: solo navi trade su globo, nessun energy/war (§2.3). Navi hanno tag `GlobeSurface` (`native/src/ships.rs:92`) quindi in vista Mappa sono nascoste dal toggle (`native/src/view.rs:22-39`). | **P1 — linee `LineList` a 37 punti** (`getPoints(36)` web, `src/components/Globe3D.tsx:1656`) con stessa formula §2.1 (`apex` cap `1.15`, bonus `0/0.06/0.1`) e token §1.1; sorgenti dati §2.3. Trade+energy **2–4 h**, war da `ActiveWars` (`native/src/war.rs:8-15`) **+1–2 h**. In mappa flat: stessa curva in coordinate lon/lat con lift `min` proporzionale (§4). |
| Navi / punti viaggiante | Punti su curva Bézier, velocità/offset §2.1; 2D pip §2.2. | `TradeShip`: scafo `Cuboid(0.09,0.035,0.18)` (`native/src/ships.rs:69`), colore `srgb(0.92,0.84,0.55)` ≈ `#ebd68c` (`native/src/ships.rs:70-75`), moto slerp con altezza `R+0.035+sin(πt)*0.16` (`native/src/ships.rs:100-112`), `speed 0.035+(idx%3)*0.008`, `phase (idx*0.17)%1` (`native/src/ships.rs:89-90`); spawn solo in `PlayPhase::Running`, despawn fuori (`native/src/ships.rs:43-51`), rebuild su cambio `partner_isos` (`native/src/ships.rs:59-66`). | Allineare percorso alla Bézier §2.1 (stessa curva delle linee P1) così nave e linea coincidono; colore trade `#a8c2d4` (`src/components/Globe3D.tsx:1641`) o mantenere hull brass ma documentare scostamento. **Stima: 1 h** incluso rework `move_ships`. Energy/war: riuso pip piccolo su curva, niente hull. |
| Aerei | **Assenti** nel web: nessun plane/aircraft in `Globe3D.tsx`/`WorldMapHOI4.tsx` (solo punti rotta §2). | **Assenti**: unico mobile è `TradeShip` (`native/src/ships.rs:27`). | **Non introdurre** in questa fase: parità web = nessun aereo. Se servono in futuro, riusare il sistema punti §2.1 con quota maggiore (nuovo design, non porting). |
| Etichette | 2D: collisioni + zoom gating (§1.5); globo: nessuna label paese. | Nessuna label su mappa/globo (solo pannelli egui in `ui.rs`). | Minimo utile: label egui solo per player/selected/hover proiettando lat/lon (§2.3) con fill `#e8e2d2` (`src/data/hoi4Palette.ts:189`) e ombra scura al posto di `labelStroke` (`src/data/hoi4Palette.ts:190`). **Stima: 2–3 h**. Label di tutte le nazioni: §4. |
| Bande di confine (inner band) | 2D: due passate `11.5`/`4.6` su canvas `4096` (§1.4), colore `band=base*0.65` (`src/data/hoi4Palette.ts:417`). Globo: nessuna banda, solo linee (§1.3). | Assenti: fill piatto per paese, `unlit` (`native/src/countries.rs:69-75`, `native/src/map.rs:59-64`). | **Non fare inset polygon** (costoso/fragile, §4). Sostituto economico: bordi scuri + banda simulata con seconda passata outline (riga bordi sotto). Rilievo/banda completa solo con texture baked (§4). |
| Bordi paese / highlight | Globo: fusi `0x13171d` op. `0.78` a `2.013`, player/selected op. `0.92` (§1.3). 2D: frontiere `1.65`, highlight §1.4. | Nessun bordo disegnato: solo tint fill. Hover: `base*1.18` clamp (`native/src/picking.rs:7`, `native/src/picking.rs:250-258`) + emissivo `(0.08,0.08,0.06)` (`native/src/picking.rs:214-215`). Selected: mix `0.25` verso brass `(200,174,116)/255`=`#c8ae74` (`native/src/picking.rs:8-9`, `native/src/picking.rs:260-269`) + emissivo `(0.18,0.16,0.08)` (`native/src/picking.rs:212-213`). Player: nessun trattamento dedicato. | **P1 — bordi fusi globo `LineList`** a `R+0.013` (web `2.013`, `src/components/Globe3D.tsx:55`) colore `#13171d` alfa `0.78` (`src/components/Globe3D.tsx:1151-1156`): **2–4 h**. Highlight player/selected come mesh linea dedicata rigenerata al cambio selezione: **+1–2 h**. Quick win 15 min: allineare selected a tint web `#ebe2c9` lerp `0.16` (`src/components/Globe3D.tsx:649`) e aggiungere tint player verso `(215,205,175)` `t=0.08` (`src/data/hoi4Palette.ts:358`) in `refresh_nation_look` (`native/src/picking.rs:188-223`). Mappa flat: outline `LineList` su `flat_mesh` (`native/src/map.rs:92-133`) **+2 h** se serve parità. |
| Rilievi / biomi | Solo 2D: hillshade+biomi procedurali (§1.4). Globo: solo luci Phong, nessun rilievo. | Assenti: materiali `unlit:true` ovunque (`native/src/globe.rs:30`, `native/src/countries.rs:73`, `native/src/map.rs:34`, `native/src/map.rs:62`); mesh senza UV (posizioni/normali/indici, `native/src/countries.rs:245-253`, `native/src/map.rs:124-132`). | **Non portare in fase 1** (§4). Eventuale fase 2: texture equirettangolare baked offline + UV da lon/lat in `country_mesh`/`flat_mesh`. **Stima esplorazione: 4–6 h**, parity completa giorni. |
| Capitali | Globo: anello+gemma (§1.3). 2D: stella player, pip selected (§1.4). | Assenti (coordinate capitali disponibili: `lat` `native/src/economy.rs:98`, `lon` `native/src/economy.rs:61`). | Marcatore minimo: sfera/ottaedro piccolo a quota `R+0.038` equivalente web gemma `2.038` (`src/components/Globe3D.tsx:1556`) colore `#e8d8ad` (`src/components/Globe3D.tsx:1554`) per player; anello piatto `#d8bc78` (`src/data/hoi4Palette.ts:191`) se serve. **Stima: 0.5 h** per player+selected su globo; flat map con disco `z` offset **+0.5 h**. |
| Atmosfera / stelle | Shader Fresnel + stelle (§1.3), outer halo disattivabile in quality `performance` (`src/components/Globe3D.tsx:1090`). | Assenti. | Stelle come `Points`/`Gizmos` buffer statico `1800` punti: **0.5 h**, valore cosmetico basso. Atmosfera: shader custom Bevy, **3–5 h**, rimandare (§4). |
| Modi dati (GDP/energy/…) | `resolveHoi4NationTint` con stop §1.6, ricalcolo per modo. | Nessun `MapMode` nativo; `nation_color` statico political (§riga colore nazioni). Campi dati presenti: `gdp_b/population_m` (`native/src/economy.rs:45-46`), `inflation_pct` (`native/src/economy.rs:50`), `stability_pct/unrest_pct` (`native/src/economy.rs:54-55`), `energy_reserve_ratio` (`native/src/economy.rs:57`). | Fase 2 dopo P0: funzione tint per modo con stop §1.6 applicata in `refresh_nation_look`-like system. **Stima: 2–3 h** per tutti i modi + test. Non bloccare P0/P1. |
| Oceano mappa flat / dateline | 2D Canvas gestisce wrap con tile `[-MAP_W,0,+MAP_W]` (§1.4, es. `src/components/WorldMapHOI4.tsx:1035`). | `flat_mesh` droppa i triangoli che saltano la dateline invece di splittare (`native/src/map.rs:104-111`, commento a `native/src/map.rs:108`). Mare singolo rettangolo `z=-0.02` (`native/src/map.rs:37`). | Nessun intervento qui: è debito mesh noto, non di palette. Eventuale fix split ring è lavoro separato (fuori scope mappa-spec). |

## 4. Cosa NON portare (e perché)

1. **Rilievo procedurale completo + biomi + hillshade (la “parità 2D”).**
   Il web genera su griglia `1024×482` circa (§1.4) un campo elevazione da
   `30` cinture (`src/components/WorldMapHOI4.tsx:289-325`), `15` patch biome
   (`src/components/WorldMapHOI4.tsx:336-355`), fBm/ridged noise con wrap
   orizzontale (`src/components/WorldMapHOI4.tsx:226-277`) e hillshade NW-SE
   (`src/components/WorldMapHOI4.tsx:949-988`), poi lo compone `soft-light`/
   `multiply` su canvas `4096` (`src/components/WorldMapHOI4.tsx:1531-1537`).
   Nel nativo le mesh paese non hanno UV (`native/src/countries.rs:245-253`,
   `native/src/map.rs:124-132`): servirebbe UV lon/lat con cuciture
   antimeridiano, generazione/baking texture, blending equivalente a
   `soft-light` in shader/materiali Bevy. Costo giorni, guadagno solo
   cosmetico finché mancano bordi (§3): la leggibilità politica arriva prima
   da palette P0 + bordi P1. Fase 2 accettabile solo come texture baked
   statica, mai come porting fBm per-pixel a runtime.
2. **Etichette di tutte le `~177` nazioni con collisioni e cache Canvas.**
   Il web usa placement con box anti-collisione, fade per span, cache
   overlay (`src/components/WorldMapHOI4.tsx:2547-2572`,
   `src/components/WorldMapHOI4.tsx:2701-2717`) e label regionali a zoom
   `≥3.0` (`src/components/WorldMapHOI4.tsx:2586`). In Bevy/egui non esiste
   un equivalente diretto a `strokeText` Canvas economico: servirebbe layout
   Rust per-frame + decine/centinaia di entità testo con scala/occlusione
   globo. Costo alto, rischio clutter. Portare solo player/selected/hover
   (§3). Nota: il web **non** curva le etichette lungo i bordi — testo
   orizzontale centrato (`src/components/WorldMapHOI4.tsx:2476-2477`) — quindi
   “etichette cartografiche curve” non sono nemmeno parità web: non inventarle.
3. **Banda interna come inset geometrico per paese.** Le passate `11.5`/`4.6`
   sono stroke Canvas clippato dentro il path
   (`src/components/WorldMapHOI4.tsx:1505-1514`). Tradurre il concetto in mesh
   3D/2D richiede offset polygon per anello (buchi inclusi) o texture con
   distanza dal bordo: fragile su arcipelaghi/dateline. Il bordo scuro fuso
   (§3) copre la leggibilità a una frazione del costo.
4. **Atmosfera Fresnel custom e graticola/bathymetry 2D baker sulla mappa flat.**
   Atmosfera = due shader (`src/components/Globe3D.tsx:480-549`) senza
   equivalente immediato in `StandardMaterial` unlit attuale
   (`native/src/globe.rs:26-32`); graticola/shelves 2D sono disegno Canvas su
   raster `4096` (`src/components/WorldMapHOI4.tsx:998-1059`) e in mesh
   richiederebbero strisce/quads per lat/lon con wrap — costo/manutenzione
   sproporzionati per un reticolo decorativo. Se serve atmosphere: valutare
   dopo P1, non prima.
5. **War hatch diagonale come texture per paese.** Pattern Canvas
   (`src/components/WorldMapHOI4.tsx:1083-1097`) applicato in bake 2D
   (`src/components/WorldMapHOI4.tsx:1517-1520`). Nel nativo significherebbe
   UV+texture o shader per mesh paese; archi war + beacon (§2) comunicano già
   lo stato. Rimandare.
6. **Beacons 3D impianti di potenza e pulsi ornamentali.** Il globo costruisce
   cilindri per impianto con colori blueprint e anelli in costruzione
   (`src/components/Globe3D.tsx:1559-1637`); il 2D li mostra solo zoom
   `≥2.15` (`src/components/WorldMapHOI4.tsx:2801-2826`). Nel nativo sono
   entità extra per impianto con guadagno informativo basso rispetto a
   P0/P1; se servono, prima pip 2D economici, non cilindri 3D.
7. **Suddivisione adattiva crack-free dei triangoli globo.**
   `subdivideAndProjectTriangle` con `MAX_ARC_DEG=6.0`, `MAX_SUBDIV_DEPTH=5`
   (`src/components/Globe3D.tsx:60-61`, `src/components/Globe3D.tsx:192-259`)
   serve in Three.js per la curvatura dei grandi triangoli earcut. Il nativo
   usa earcut Rust diretto (`native/src/countries.rs:219`) con normali
   proiettate (`native/src/countries.rs:221-225`): non è un buco visivo da
   parità, è un dettaglio di tessellazione. Non portare salvo pieghe visibili
   su paesi grandi.

## 5. Ordine consigliato (sintesi per il lead)

1. **P0 `nation_color` HOI4** — §3 riga “Colore nazioni”: un solo punto
   (`native/src/countries.rs:275-283`) sostituito da tabella
   `src/data/hoi4Palette.ts:14-149` + minor `src/data/hoi4Palette.ts:154-171`;
   tocca globo+mappa. Stima `0.5–1 h`.
2. **P1 bordi globo + highlight player/selected** — linea fusa
   `#13171d` op. `0.78` a `2.013` (`src/components/Globe3D.tsx:1152-1155`) e
   tint player/selected §1.3/§3. Stima `2–4 h` (+ quick win tint `15 min`).
3. **P1 linee rotta Bézier trade/energy/war** — formula §2.1, token §1.1,
   dati §2.3; navi (§3) riallineate alla stessa curva. Stima `3–6 h` totale
   trade+energy+war. Quick win annesso: oceano `#1b2b3a`
   (`src/components/Globe3D.tsx:1076`) in `native/src/globe.rs:27` e
   `native/src/map.rs:32`, `5 min`.

Fuori fase: rilievi/biomi, bande inset, label complete, atmosfera, hatch,
impianti 3D (§4). Aerei: assenti in web e nativo (§3), non introdurre come
“porting”.
