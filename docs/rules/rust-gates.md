---
trigger: glob
globs: "native/**/*.rs, native/Cargo.toml, native/Cargo.lock, native/assets/**"
description: "Gate obbligatori e igiene per qualsiasi modifica al crate Rust in native/: fmt, clippy -D warnings, test; niente dipendenze non approvate; asset embedded e salvataggi."
---

# Modifiche al motore Rust

1. Lavora solo in `native/`; non toccare il TypeScript congelato.
2. Prima di consegnare esegui da `native/`:
   `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
   Riporta i comandi e l'esito reale (test passati/falliti).
3. Se aggiungi o cambi asset in `native/assets/`, ricorda che sono inclusi nel
   binario con `include_str!`/`include_bytes!`: l'EXE release deve restare autonomo.
4. I percorsi scrivibili passano da `save::runtime_base_dir()`: in debug
   `native/saves`/`native/_userdata`, in release accanto all'EXE.
5. Non aggiungere dipendenze senza ok esplicito; per i porting aggiorna il track
   di migrazione con la riga 1-1 e un test di parità.
6. Niente commit/push senza richiesta. "Fatto" e verifica visiva li dichiara chi approva.
