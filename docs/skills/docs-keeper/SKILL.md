---
name: docs-keeper
description: "Maintain GeoNexus canonical documentation (STATUS, ARCHITECTURE, ROADMAP, ADR, migration track) with verified facts, historical banners and doc map updates. Use when project state or decisions change."
---

# Manutenzione documentazione

## Quando usarla

Dopo un cambiamento di stato, una decisione architetturale, un porting, una ricerca
dipendenze o quando un documento è obsoleto.

## Mappa rapida

- Indice: `docs/README.md`
- Stato attuale: `docs/STATUS.md` (unica fotografia)
- Architettura: `docs/ARCHITECTURE.md`
- Build/CI/release: `docs/BUILD.md`
- Regole di lavoro: `docs/CONTRIBUTING.md`
- Dipendenze: `docs/DEPENDENCIES.md` + `docs/research/`
- Roadmap: `docs/ROADMAP.md`
- Track porting: `docs/TRACK-MIGRAZIONE-NATIVA.md` + `docs/track/`
- ADR: `docs/adr/NNNN-titolo.md`
- Storici: file datati con banner `STATO: storico`

## Procedura

1. Identifica la fonte di verità e aggiorna **quel** file, non copie multiple.
2. Scrivi solo fatti verificati in sessione: comandi + esito, file:riga, commit,
   issue. Niente numeri inventati o "verificato" non eseguito.
3. Se cambia lo stato: aggiorna `STATUS.md`. Se è un porting: aggiorna la riga del
   track. Se è una decisione: aggiungi un ADR (contesto, decisione, conseguenze).
4. Documenti datati: non cancellarli; metti il banner storico in testa e aggiorna
   l'indice in `docs/README.md`.
5. Non gonfiare `AGENTS.md` e le skill: dettagli in docs, link dai file brevi.
6. Verifica i link relativi e i manifest agenti:
   `python scripts/validate-agent-assets.py`.
7. Riporta in chat l'essenza e lascia il dettaglio sul disco.

## Regole

- La verifica visiva/uditiva e la dichiarazione "fatto" restano di chi approva.
- Non riscrivere il track storico di 186 KB in massa: aggiungi/aggiorna solo le righe
  pertinenti.
- Se trovi un documento in conflitto con un altro, vince la fonte verificata di
  questo documento di stato; segnala il conflitto invece di nasconderlo.
