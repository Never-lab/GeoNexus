---
trigger: glob
globs: "native/**/*.rs, native/Cargo.toml, native/Cargo.lock, native/assets/**"
description: "Rinvia alle regole obbligatorie in AGENTS.md (punti 1, 3, 6, 9). Vedi lì per fmt, clippy -D warnings, test, dipendenze e asset embedded."
---

# Modifiche al motore Rust

Tutte le regole obbligatorie sono in [`../AGENTS.md`](../AGENTS.md), sezione
"Regole non negoziabili (MUST / MUST NOT)". Questa regola Antigravity le
riferisce per trigger glob su `native/`; non contiene regole aggiuntive.

Prima di consegnare qualsiasi modifica in `native/` esegui i gate elencati in
`AGENTS.md` e riporta i comandi con l'esito reale (test passati/falliti).
