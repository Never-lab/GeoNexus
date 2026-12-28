---
trigger: glob
globs: "native/assets/art_rgba/*, native/src/artwork.rs, docs/ART-DIRECTION.md"
description: "Direzione artistica unica per tutte le illustrazioni, banner e loghi del progetto. Uno stile solo, palette da theme.rs, nessun stile misto."
---

# Direzione artistica unica — illustrazioni, banner, loghi

Tutte le illustrazioni del progetto GeoNexus seguono un unico stile definito in
`docs/ART-DIRECTION.md` ("War Room 2026"). Questa regola Antigravity lo rende
vincolante per ogni tocco su `native/assets/art_rgba/` o `native/src/artwork.rs`.

## Regole non negoziabili

1. **Un solo stile:** flat vector, sfondo void `#12171d`, accento brass `#c8ae74`,
   bordi netti, nessuna foto ritagliata, nessun render 3D, nessun acquerello,
   nessun pixel art. Le illustrazioni non devono sembrare provenire da progetti diversi.
2. **Palette unica da `theme.rs`:** ogni colore in un'illustrazione deve avere un
   corrispondente in `native/src/theme.rs` (`ACCENT_BRASS`, `ACCENT_STEEL`,
   `ACCENT_EMERALD`, `ACCENT_AMBER`, `ACCENT_CRIMSON`, `ACCENT_VIOLET`,
   `TEXT_PRIMARY`, `TEXT_SECONDARY`, `TEXT_MUTED`, `BG_VOID`, `BG_DEEP`).
   Nessun colore fuori tema senza aggiornare prima `theme.rs`.
3. **Unico gestore:** tutte le illustrazioni passano attraverso
   `native/src/artwork.rs` (`ArtKey`, `texture_for`, `draw_header_banner`,
   `draw_art_thumbnail`, `draw_news_thumbnail`). Nessun sistema parallelo di
   immagini, nessuna chiave orfana, nessun file orfano.
4. **Dimensioni standard:** banner `360×120`, thumbnail `160×90` (già definite in
   `artwork.rs`). Formato raw RGBA8888, embeddato nel binario con
   `include_bytes!` (zero dipendenze, zero file esterni).
5. **Nessun testo bruciato:** il testo viene sovrapposto via egui con i font del
   tema (Inter + Noto Serif). Le illustrazioni contengono solo grafica.
6. **Prima di aggiungere una nuova illustrazione:** aggiorna `docs/ART-DIRECTION.md`
   se serve, aggiungi la chiave a `artwork.rs`, inserisci il file in
   `native/assets/art_rgba/` con le dimensioni esatte e verifica con `cargo test`
   (il test `every_editorial_artwork_has_exact_rgba_dimensions_and_loads_cleanly`
   controlla tutte le chiavi `ArtKey::ALL`).

## Cosa non fare

- Non creare illustrazioni in stili diversi per sezioni diverse (es. acquerello per
  una scheda, render 3D per un'altra).
- Non moltiplicare schede con layout diversi: tutte usano lo stesso schema
  header banner + contenuto in card + frame con `BORDER_STRONG` / `BORDER_MEDIUM`.
- Non creare sistemi di immagini separati per "log", "banner" o "icone": tutto passa
  da `artwork.rs`.
