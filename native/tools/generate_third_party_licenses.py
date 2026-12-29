"""Write assets/licenses/THIRD-PARTY-LICENSES.txt for the crates in the game.

Lists every crate linked into the Windows build (build- and dev-only crates
excluded) with its licence, then each distinct licence text once. Rerun after
any change to Cargo.lock:

    python tools/generate_third_party_licenses.py
"""

import json
import subprocess
import textwrap
from pathlib import Path

NATIVE = Path(__file__).resolve().parent.parent
OUT = NATIVE / "assets" / "licenses" / "THIRD-PARTY-LICENSES.txt"
PREFIXES = ("licen", "copying", "notice", "unlicense", "copyright")
# Crates whose fonts carry separate licence files outside the crate root.
EXTRA = {"epaint_default_fonts": ["fonts/OFL.txt", "fonts/UFL.txt", "fonts/emoji-icon-font-mit-license.txt", "fonts/Hack-Regular.txt"]}
MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def linked_packages():
    raw = subprocess.run(
        ["cargo", "metadata", "--offline", "--locked", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"],
        cwd=NATIVE, check=True, capture_output=True,
    ).stdout
    data = json.loads(raw)
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    root = data["resolve"]["root"]
    seen, stack = set(), [root]
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    seen.discard(root)
    return sorted((packages[i] for i in seen), key=lambda p: (p["name"], p["version"]))


def texts_of(package):
    root = Path(package["manifest_path"]).parent
    files = [f for f in sorted(root.iterdir()) if f.is_file() and f.name.lower().startswith(PREFIXES)]
    files += [root / name for name in EXTRA.get(package["name"], [])]
    return ["\n".join(line.rstrip() for line in f.read_text(encoding="utf-8", errors="replace").strip().splitlines()) for f in files]


def main():
    packages = linked_packages()
    texts = {}
    without = []
    for package in packages:
        label = f"{package['name']} {package['version']}"
        found = texts_of(package)
        # Font notices alone do not cover the crate's own code.
        if not found or package["name"] in EXTRA:
            without.append(package)
        for text in found:
            texts.setdefault(text, []).append(label)

    def standard(needle):
        return next(t for t in texts if needle in t[:400] and len(t) < 13000)

    apache = standard("Apache License")
    boost = standard("Boost Software License")
    for package in without:
        label = f"{package['name']} {package['version']}"
        licence = package["license"]
        if "Apache-2.0" in licence:
            text = apache
        elif licence == "BSL-1.0":
            text = boost
        elif licence in ("MIT", "MIT-0"):
            owners = ", ".join(a.split(" <")[0] for a in package["authors"]) or f"the {package['name']} contributors"
            body = MIT
            if licence == "MIT-0":
                body = body.replace(", subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.", ".")
            text = f"{licence} License\n\nCopyright (c) {owners}\n\n{body}"
        else:
            raise SystemExit(f"{label}: no licence file and no fallback for {licence!r}")
        texts.setdefault(text, []).append(label)

    bar = "=" * 78
    lines = [
        "GEONEXUS - THIRD-PARTY SOFTWARE NOTICES",
        "",
        f"GeoNexus includes the {len(packages)} open-source Rust crates listed below.",
        "Where a crate offers a choice of licences, any of them may be relied upon.",
        "",
        bar, "CRATES", bar, "",
    ]
    for package in packages:
        lines.append(f"{package['name']} {package['version']} - {package['license']}")
        if package["repository"]:
            lines.append(f"    {package['repository']}")
    lines += ["", bar, "LICENCE TEXTS", bar]
    for text, users in sorted(texts.items(), key=lambda item: (-len(item[1]), item[1])):
        lines += ["", bar, "Used by: " + ", ".join(users), bar, ""] + text.splitlines()
    wrapped = []
    for line in lines:
        wrapped += textwrap.wrap(line.expandtabs(4), 100, drop_whitespace=False, break_long_words=True) or [""]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(w.rstrip() for w in wrapped) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(packages)} crates, {len(texts)} licence texts, {len(wrapped)} lines, {OUT.stat().st_size} bytes")


if __name__ == "__main__":
    main()
