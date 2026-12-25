---
trigger: glob
globs: "native/src/ui.rs, native/src/theme.rs, native/src/modals.rs, native/src/icons.rs"
description: "UI nativa: token dal tema war-room, niente colori hardcoded fuori palette, widget coerenti, testi italiani, verifica a schermo manuale."
---

# UI nativa egui

- Colori, raggi, spaziature e stili vengono da `theme.rs` / `theme.css` portato:
  evita `Color32::from_rgb` sparsi se esiste un token; se manca un token, aggiungilo
  al tema e usalo.
- Preferisci le API bottoni/widget del tema (`theme::button`, `ButtonVariant`,
  `icon_button`, meter) ai widget grezzi egui quando tocchi una sezione.
- Testi UI in italiano; nomi funzioni/variabili in inglese.
- Non creare materiali/mesh per-frame; rispetta `ShellPointerBlock` per i pannelli
  che non devono lasciare passare click alla mappa.
- Accessibilità pratica: niente testi troncati senza tooltip, Esc chiude le modali,
  focus/contrasto leggibile.
- Verifica a schermo: avvia `cargo run`, prova schermata iniziale → partita → tab e
  modale toccati, salva uno screenshot in `docs/` se il cambiamento è visibile.
  "Verificato" e "fatto" li dichiara chi approva.
