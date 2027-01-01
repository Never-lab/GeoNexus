# Note di release

Un file per versione: `v<versione>.md`, con tag uguale al nome. Il workflow `native-release.yml` lo usa per le note della GitHub Release quando crea la release; se manca, usa le note generate da GitHub.

Regole:

- Prima del tag: il file deve esistere nel commit che viene taggato.
- Scritto per chi gioca: cosa cambia nel gioco, non i nomi delle PR.
- Italiano e inglese nello stesso file, nella stessa struttura (`## Cosa cambia` / `## What changes`).
- Elenco PR tecnico in fondo, dentro un blocco `<details>`.
- Dire solo ciò che è stato verificato; il resto va in "Non ancora incluso".
