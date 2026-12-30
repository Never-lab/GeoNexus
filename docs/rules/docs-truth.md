---
trigger: model_decision
description: "Quando aggiorni documentazione, STATUS, ROADMAP, ADR o track di migrazione: usa i fatti verificati, aggiorna la fonte di verità e non gonfiare i documenti."
---

# Documentazione viva

- `docs/STATUS.md` è l'unica fotografia dello stato attuale: aggiornalo quando una
  funzione viene implementata o cambia uno stato verificato.
- Porting web: aggiungi/aggiorna la riga nel track
  (`docs/TRACK-MIGRAZIONE-NATIVA.md` o `docs/track/`) con riferimento web, nativo,
  test e stato (`portato`, `già presente`, `non applicabile`, `mancante`).
- Decisioni architetturali: `docs/adr/NNNN-titolo.md` (contesto, decisione,
  conseguenze). Ricerca dipendenze: `docs/research/AAAA-MM-GG-*.md`.
- Non dichiarare verifiche non eseguite; i numeri dei test devono venire da un run
  reale. La verifica visiva/uditiva resta di chi approva.
- I documenti datati non si cancellano: banner "STATO: storico" e indice in
  `docs/README.md`. Non gonfiare `AGENTS.md`/skill: metti i dettagli in docs e
  punta con un link.
- L'italiano fa fede. Se il documento ha una versione in `docs/en/`, aggiornala nella
  stessa PR.
- Dopo modifiche a skill/regole/manifest: `python scripts/validate-agent-assets.py`.
