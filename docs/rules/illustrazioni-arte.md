---
trigger: glob
globs: "native/assets/art_rgba/*, native/assets/art_hd/*, native/src/artwork.rs, docs/ART-DIRECTION.md"
description: "Direzione artistica unica per tutte le illustrazioni, banner e loghi del progetto. Uno stile solo, palette da theme.rs, nessun stile misto."
---

# Direzione artistica unica — illustrazioni, banner, loghi

Tutte le illustrazioni del progetto GeoNexus seguono un unico stile definito in
`docs/ART-DIRECTION.md` ("War Room 2026"). Questa regola Antigravity lo rende
vincolante per ogni tocco su `native/assets/art_rgba/` o `native/src/artwork.rs`.

## Regole non negoziabili

1. **Coerenza War Room 2026:** banner, card, miniature e ritratti sono
   illustrazioni originali fittizie generate da `native/tools/generate_scenes.py`
   e `generate_portraits.py`. **MUST NOT** usare fotografie, persone reali o
   somiglianti, bandiere, mappe, monumenti, loghi o marchi reali. Banner e card
   (`native/assets/art_hd/`, vignette e bordi ottone da `theme.rs`) sempre resi
   con `paint_art_cover`/`cover_uv` senza mai stirare l'immagine); le miniature
   Campagna/Notizie (`native/assets/art_rgba/`) mantengono stile editoriale flat
   coerente con `theme.rs`.
2. **Palette unica da `theme.rs`:** bordi, overlay, vignette e miniature usano i
   token di `native/src/theme.rs` (`ACCENT_BRASS`, `ACCENT_STEEL`,
   `ACCENT_EMERALD`, `ACCENT_AMBER`, `ACCENT_CRIMSON`, `ACCENT_VIOLET`,
   `TEXT_PRIMARY`, `TEXT_SECONDARY`, `TEXT_MUTED`, `BG_VOID`, `BG_DEEP`).
3. **Unico gestore:** tutte le immagini UI passano attraverso
   `native/src/artwork.rs` (`ArtKey`, `texture_for`, `paint_art_cover`,
   `draw_header_banner`, `draw_art_thumbnail`, `draw_news_thumbnail`). Nessun
   sistema parallelo di immagini, nessuna chiave orfana, nessun file orfano.
4. **Dimensioni standard:** banner HD `1080×360` PNG (`art_hd/`), card ruolo e
   scenario `720×405` PNG (`art_hd/`), miniature editoriali `160×90` RGBA8888
   (`art_rgba/`), tutti embeddati con `include_bytes!` (zero dipendenze extra,
   zero file esterni).
5. **Nessun testo bruciato:** il testo viene sovrapposto via egui con i font del
   tema (Inter + Noto Serif). Le immagini non contengono testo sovraimpresso.
6. **Prima di aggiungere una nuova immagine:** aggiorna `docs/ART-DIRECTION.md`
   e `native/assets/art_hd/CREDITS.md` (se HD), aggiungi la chiave a `artwork.rs`
   e verifica con `cargo test`.

## Cosa non fare

- Non creare illustrazioni in stili diversi per sezioni diverse (es. acquerello per
  una scheda, render 3D per un'altra).
- Non moltiplicare schede con layout diversi: tutte usano lo stesso schema
  header banner + contenuto in card + frame con `BORDER_STRONG` / `BORDER_MEDIUM`.
- Non creare sistemi di immagini separati per "log", "banner" o "icone": tutto passa
  da `artwork.rs`.
