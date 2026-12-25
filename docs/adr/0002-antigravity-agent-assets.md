# ADR 0002 — Asset agenti in `docs/` caricati da Antigravity via manifest

- Data: 2026-12-24
- Stato: accettata (implementazione di questo giro)

## Contesto

Il collega usa Google Antigravity. Antigravity carica customizzazioni workspace da
`AGENTS.md`/`GEMINI.md` e `.agents/`:
- regole: `.agents/rules/*.md` con frontmatter YAML `trigger` obbligatorio
  (`always_on`, `model_decision`, `glob`, `manual`);
- skill: `.agents/skills/<nome>/SKILL.md` con frontmatter `name` + `description`;
- manifest: `.agents/skills.json` / `.agents/rules.json` con
  `{ "entries": [{ "path": "..." }] }` per caricare cartelle fuori dalle posizioni
  standard, senza duplicare i file.
La richiesta di chi approva è tenere skill e regole dentro `docs/` e condividerle con
gli agenti.

## Decisione

1. `AGENTS.md` alla radice: regole sempre attive, corte, valide per Antigravity,
   OpenCode, Claude e altri.
2. Regole in `docs/rules/*.md` (frontmatter con `trigger`); skill in
   `docs/skills/<nome>/SKILL.md` (standard agentskills.io).
3. `.agents/skills.json` e `.agents/rules.json` puntano a `docs/skills` e
   `docs/rules`: Antigravity li carica nativamente, i file restano in un posto solo.
4. `scripts/validate-agent-assets.py` (stdlib Python) controlla in CI manifest,
   path, frontmatter e nomi.

## Alternative scartate

- Copie duplicate in `.agents/skills` e `docs/skills`: rischio deriva; lo script
  di sync non varrebbe la complessità.
- Symlink: poco affidabili su checkout Windows/git.
- Solo `.agents/skills`: rompono la richiesta di avere le skill in `docs/` e non
  sono visibili nella documentazione condivisa.

## Conseguenze

- Se Antigravity non mostra skill/regole: controllare che il manifest sia JSON
  valido, il path esista e il frontmatter abbia `trigger` valido (vedi
  `docs/AGENT-SETUP.md`).
- Le regole sono cumulative in Antigravity: `AGENTS.md` resta la fonte delle verità
  non negoziabili, `docs/rules/` aggiunge dettagli operativi con trigger mirati.
- I manifest vanno estesi solo con chiavi documentate (`entries[].path`,
  `exclude`, `include_only`, `inherits`).
