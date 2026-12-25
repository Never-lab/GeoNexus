---
name: port-web-to-native
description: "Port a concept 1-to-1 from the frozen TypeScript reference in src/ to the Rust engine in native/, recording the required migration track row and parity test. Use when porting or auditing web-to-native parity."
---

# Porting web → nativo (1-1)

## Quando usarla

Una funzione, formula, testo UI o comportamento esiste nel vecchio stack TypeScript
(`src/`) e va portato o confrontato con il motore Rust (`native/`).

## Procedura

1. **Trova la fonte web** solo in lettura: file:riga in `src/engine/`, `src/data/`
   o `src/components/`. Non modificarne una riga.
2. **Apri il track** `docs/TRACK-MIGRAZIONE-NATIVA.md` (o il file di blocco in
   `docs/track/`) e verifica se il concetto ha già una riga. Se manca, aggiungila
   con le colonne usate nel blocco:
   `ID | Concetto web (file:riga) | Comportamento/formula | Stato prima | Nativo (file:riga) | Test | Stato`.
   Stati ammessi: `portato`, `già presente`, `non applicabile` (solo con
   motivazione), `mancante`.
3. **Verifica cosa c'è già in Rust**: cerca nel modulo nativo corrispondente
   (vedi `docs/ARCHITECTURE.md`). Non duplicare logica esistente.
4. **Implementa la parte mancante** in `native/`, con numeri, testi e formule
   identici al web dove richiesto. Se una deviazione è necessaria (es. egui non
   supporta una feature CSS), dichiarala nel track.
5. **Scrivi test di parità** con nomi parlanti (es.
   `matches_typescript_...`) che fissano formule/soglie/messaggi.
6. **Aggiorna il track** con `file:riga` nativi reali, nome test, stato finale.
   Non gonfiare né riscrivere righe storiche di altri blocchi.
7. **Gate**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` in `native/`. Riporta l'esito.
8. Se serve una verifica a schermo, usa la skill `visual-qa` e lascia a chi approva
   la dichiarazione finale.

## Regole

- Niente modifiche al TypeScript congelato; nessun aggiornamento npm.
- Niente "fatto" senza verifica reale; le righe `non applicabile` richiedono
  motivazione esplicita.
- Se un concetto web non esiste più o non è applicabile al nativo, spiega perché
  nel track invece di segnarlo silenziosamente.
