# Setup agenti e Antigravity

**Italiano** · [English](en/AGENT-SETUP.md)

Guida per il collega (e per chiunque usi Antigravity, OpenCode o Claude).

## Cosa carica Antigravity da solo

Antigravity legge dalla radice del repo:

- `AGENTS.md` — regole sempre attive (fonte delle verità non negoziabili);
- `.agents/skills.json` → punta a `docs/skills/`: carica le 6 skill;
- `.agents/rules.json` → punta a `docs/rules/`: carica le 8 regole con trigger.

I file veri restano in `docs/skills/<nome>/SKILL.md` e `docs/rules/*.md`; i manifest
in `.agents/` evitano copie duplicate. Dettaglio della scelta:
[adr/0002-antigravity-agent-assets.md](adr/0002-antigravity-agent-assets.md).

## Verifica in Antigravity (manuale, da fare una volta)

1. Apri la cartella `GeoNexus` come workspace in Antigravity (radice repo).
2. Settings → sezione Projects → seleziona il progetto → **Customizations**.
3. Controlla:
   - **Rules**: `AGENTS.md` (always-on) più 8 regole da `docs/rules`:
     `frozen-typescript`, `rust-gates`, `dependencies-policy`, `docs-truth`,
     `ui-theme-tokens`, `graph-update`, `illustrazioni-arte`, `performance`;
   - **Skills**: `rust-native-dev`, `port-web-to-native`, `visual-qa`,
     `docs-keeper`, `dependency-radar`, `issue-pr-flow`.
4. Se una skill non compare: controlla che il JSON del manifest sia valido, che il
   path esista e che il frontmatter di `SKILL.md` abbia `name` uguale alla cartella e
   `description` non vuota. Se una regola non compare: `trigger` deve essere uno tra
   `always_on`, `model_decision`, `glob`, `manual` (e `globs` presente se `glob`).
5. Le modifiche ai file si applicano dal turno successivo (Antigravity li rilegge
   prima di ogni turno).

Antigravity scansiona un livello dentro le cartelle: non annidare regole in
sottocartelle né skill a due livelli (i manifest possono caricarli, ma evita).

## Come usarle

- Di default basta chiedere in linguaggio naturale: l'agente sceglie la skill dalla
  descrizione. Puoi nominarla esplicitamente (es. "usa `rust-native-dev`").
- Ordine di precedenza: richiesta esplicita in sessione → regole repo
  (`AGENTS.md`, `docs/rules`) → regole personali/globali. In conflitto vince il repo
  per il lavoro su GeoNexus.
- Le regole del repo vietano di reintrodurre il vecchio TypeScript, di aggiungere
  dipendenze o fare commit/push senza ok esplicito, e di dichiarare "fatto" al
  posto suo.

## OpenCode / Claude / altri agenti

Leggono `AGENTS.md` dalla radice. Se non caricano i manifest `.agents/`, apri
`docs/skills/<nome>/SKILL.md` e `docs/rules/*.md` quando servono: i file sono
pensati per essere letti da qualsiasi agente.

## Comandi utili

```powershell
# dalla radice
python scripts/validate-agent-assets.py

# gate Rust
cd native
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test -- <prefissi>   # solo i test impattati: vedi AGENTS.md (batteria completa su GitHub)
```

Per lo sviluppo quotidiano leggi [STATUS.md](STATUS.md), [ARCHITECTURE.md](ARCHITECTURE.md)
e [CONTRIBUTING.md](CONTRIBUTING.md). Nessuna configurazione personale (chiavi,
percorsi utente, MCP globali) va committata in questo repo.
