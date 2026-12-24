#!/usr/bin/env python3
"""Validate GeoNexus agent manifests, skills and rules (stdlib only).

Run from anywhere: python scripts/validate-agent-assets.py
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILL_NAME = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
VALID_TRIGGERS = {"always_on", "model_decision", "glob", "manual"}


def parse_frontmatter(path: Path) -> tuple[dict[str, str], str]:
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        raise ValueError("missing YAML frontmatter opening ---")
    try:
        end = lines.index("---", 1)
    except ValueError as exc:
        raise ValueError("missing YAML frontmatter closing ---") from exc
    meta: dict[str, str] = {}
    for line in lines[1:end]:
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if ":" not in line:
            raise ValueError(f"invalid frontmatter line: {line!r}")
        key, value = line.split(":", 1)
        value = value.strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        meta[key.strip()] = value
    body = "\n".join(lines[end + 1 :]).strip()
    return meta, body


def check_manifest(name: str, expected_dir: str, errors: list[str]) -> None:
    manifest = ROOT / ".agents" / f"{name}.json"
    if not manifest.is_file():
        errors.append(f"missing manifest: {manifest.relative_to(ROOT)}")
        return
    try:
        data = json.loads(manifest.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        errors.append(f"{manifest.relative_to(ROOT)}: invalid JSON: {exc}")
        return
    entries = data.get("entries")
    if not isinstance(entries, list) or not entries:
        errors.append(f"{manifest.relative_to(ROOT)}: expected non-empty 'entries' list")
        return
    paths = []
    for idx, entry in enumerate(entries):
        if not isinstance(entry, dict) or not isinstance(entry.get("path"), str):
            errors.append(f"{manifest.relative_to(ROOT)}: entries[{idx}] needs string 'path'")
            continue
        paths.append(entry["path"])
        target = ROOT / entry["path"]
        if not target.exists():
            errors.append(f"{manifest.relative_to(ROOT)}: path does not exist: {entry['path']}")
    if expected_dir not in paths:
        errors.append(f"{manifest.relative_to(ROOT)}: expected an entry for '{expected_dir}'")


def check_skills(errors: list[str]) -> int:
    base = ROOT / "docs" / "skills"
    if not base.is_dir():
        errors.append("missing docs/skills directory")
        return 0
    count = 0
    for skill_md in sorted(base.glob("**/SKILL.md")):
        rel = skill_md.relative_to(base)
        count += 1
        if len(rel.parts) != 2:
            errors.append(f"skill nested too deep (must be docs/skills/<name>/SKILL.md): {skill_md.relative_to(ROOT)}")
            continue
        folder = skill_md.parent.name
        try:
            meta, body = parse_frontmatter(skill_md)
        except ValueError as exc:
            errors.append(f"{skill_md.relative_to(ROOT)}: {exc}")
            continue
        name = meta.get("name", "")
        description = meta.get("description", "")
        if name != folder:
            errors.append(f"{skill_md.relative_to(ROOT)}: name '{name}' must match folder '{folder}'")
        if not SKILL_NAME.match(name):
            errors.append(f"{skill_md.relative_to(ROOT)}: invalid name '{name}'")
        if not description:
            errors.append(f"{skill_md.relative_to(ROOT)}: missing description")
        elif len(description) > 1024:
            errors.append(f"{skill_md.relative_to(ROOT)}: description longer than 1024 chars")
        if not body:
            errors.append(f"{skill_md.relative_to(ROOT)}: empty skill body")
    if count == 0:
        errors.append("no SKILL.md found in docs/skills")
    return count


def check_rules(errors: list[str]) -> int:
    base = ROOT / "docs" / "rules"
    if not base.is_dir():
        errors.append("missing docs/rules directory")
        return 0
    count = 0
    for rule in sorted(base.glob("**/*.md")):
        rel = rule.relative_to(base)
        count += 1
        if len(rel.parts) != 1:
            errors.append(f"rule nested too deep (must be docs/rules/<name>.md): {rule.relative_to(ROOT)}")
            continue
        try:
            meta, body = parse_frontmatter(rule)
        except ValueError as exc:
            errors.append(f"{rule.relative_to(ROOT)}: {exc}")
            continue
        trigger = meta.get("trigger", "")
        description = meta.get("description", "")
        if trigger not in VALID_TRIGGERS:
            errors.append(f"{rule.relative_to(ROOT)}: invalid trigger '{trigger}'")
        if not description:
            errors.append(f"{rule.relative_to(ROOT)}: missing description")
        if trigger == "glob" and not (meta.get("globs") or meta.get("glob")):
            errors.append(f"{rule.relative_to(ROOT)}: trigger 'glob' requires globs")
        if not body:
            errors.append(f"{rule.relative_to(ROOT)}: empty rule body")
    if count == 0:
        errors.append("no rules found in docs/rules")
    return count


def main() -> int:
    errors: list[str] = []
    agents = ROOT / "AGENTS.md"
    if not agents.is_file() or not agents.read_text(encoding="utf-8").strip():
        errors.append("missing or empty AGENTS.md")
    check_manifest("skills", "docs/skills", errors)
    check_manifest("rules", "docs/rules", errors)
    skills = check_skills(errors)
    rules = check_rules(errors)
    if errors:
        print("Agent assets validation FAILED:")
        for err in errors:
            print(f" - {err}")
        return 1
    print(f"Agent assets OK: {skills} skills, {rules} rules, 2 manifests, AGENTS.md")
    return 0


if __name__ == "__main__":
    sys.exit(main())
