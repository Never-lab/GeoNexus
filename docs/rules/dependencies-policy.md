---
trigger: glob
globs: "native/Cargo.toml, native/Cargo.lock, deny.toml, .github/dependabot.yml"
description: "Politica dipendenze: niente nuove crate senza ok di Nicholas; compatibilità Bevy/bevy_egui; Cargo.lock committato; deny.toml e Dependabot."
---

# Politica dipendenze

- `native/Cargo.lock` è committato; non rimuoverlo né ignorarlo.
- Bevy 0.20.1 e bevy_egui 0.43.2 sono accoppiati: non aggiornare uno dei due da solo.
- Nessuna nuova crate runtime senza: scopo, licenza compatibile con `deny.toml`,
  supporto Bevy 0.20/toolchain, repo GitHub sano, peso stimato, ok di Nicholas,
  riga in `docs/DEPENDENCIES.md`/`docs/research/`.
- Wine/leave wildcard vietate (`*` nei requisiti): usa versioni esplicite compatibili.
- Dopo una modifica a dipendenze: `cargo deny check` (o il job `deny` in CI) e gate
  Rust completi.
- Dependabot apre PR raggruppate (Cargo weekly, Actions monthly): non mergiare
  major in automatico; passa da gate e verifica compatibilità.
- Nessun bot npm: il legacy TypeScript è congelato.
