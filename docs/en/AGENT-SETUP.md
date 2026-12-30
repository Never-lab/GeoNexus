# Agent and Antigravity setup

[Italiano](../AGENT-SETUP.md) · **English**

For anyone using Antigravity, OpenCode or Claude on this repository.

## What Antigravity loads by itself

Antigravity reads from the repository root:

- `AGENTS.md` — always-on rules, the source of the non-negotiable ones;
- `.agents/skills.json` → points to `docs/skills/`: loads the 6 skills;
- `.agents/rules.json` → points to `docs/rules/`: loads the 8 triggered rules.

The real files stay in `docs/skills/<name>/SKILL.md` and `docs/rules/*.md`; the
`.agents/` manifests avoid duplicates. The reasoning is in
[ADR 0002](../adr/0002-antigravity-agent-assets.md) (Italian).

## Checking it in Antigravity (manual, once)

1. Open the `GeoNexus` folder as a workspace (repository root).
2. Settings → Projects → select the project → **Customizations**.
3. Check:
   - **Rules**: `AGENTS.md` (always on) plus 8 rules from `docs/rules`:
     `frozen-typescript`, `rust-gates`, `dependencies-policy`, `docs-truth`,
     `ui-theme-tokens`, `graph-update`, `illustrazioni-arte`, `performance`;
   - **Skills**: `rust-native-dev`, `port-web-to-native`, `visual-qa`, `docs-keeper`,
     `dependency-radar`, `issue-pr-flow`.
4. If a skill is missing: check that the manifest is valid JSON, that the path exists,
   and that the `SKILL.md` frontmatter has a `name` equal to its folder and a non-empty
   `description`. If a rule is missing: `trigger` must be one of `always_on`,
   `model_decision`, `glob`, `manual` (with `globs` present for `glob`).
5. File changes apply from the next turn, because Antigravity rereads them every turn.

Antigravity scans one level inside the folders: do not nest rules in subfolders or skills
two levels deep.

## Using them

- Plain language is enough: the agent picks the skill from its description. You can also
  name it, for example "use `rust-native-dev`".
- Precedence: explicit request in the session → repository rules (`AGENTS.md`,
  `docs/rules`) → personal or global rules. For work on GeoNexus the repository wins.
- The repository rules forbid bringing back the old TypeScript, adding dependencies,
  committing or pushing without explicit approval, and declaring work "done" on behalf
  of the approver.

## OpenCode, Claude and other agents

They read `AGENTS.md` from the root. If they do not load the `.agents/` manifests, open
`docs/skills/<name>/SKILL.md` and `docs/rules/*.md` when needed. Rules and skills are in
Italian.

## Useful commands

```powershell
# from the root
python scripts/validate-agent-assets.py

# Rust gates
cd native
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

For daily work read [STATUS.md](STATUS.md), [ARCHITECTURE.md](ARCHITECTURE.md) and
[CONTRIBUTING.md](CONTRIBUTING.md). Never commit personal configuration (keys, user
paths, global MCP servers) to this repository.
