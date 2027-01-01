#!/usr/bin/env python3
"""Svuota la cartella di build (native/target) dei worktree già committati e uniti.

Regola: vedi AGENTS.md, sezione «Worktree: svuotamento obbligatorio».

Uso (dalla radice del repo):
  python scripts/worktree_clean.py                  # dry-run: mostra cosa farebbe
  python scripts/worktree_clean.py --apply          # svuota davvero
  python scripts/worktree_clean.py --path .claude/worktrees/mio-worktree --apply

Svuota un worktree solo se TUTTE queste condizioni sono vere:
  - sta sotto .claude/worktrees/ (mai la cartella principale, mai altre cartelle);
  - non ha modifiche non committate;
  - il suo HEAD è già dentro la base (upstream/main, o origin/main se manca upstream);
  - non ha commit non ancora nella base.
La pulizia usa `cargo clean` in native/; se cargo non c'è, cancella native/target.
Non cancella il worktree, non tocca il branch, non fa commit né push.
"""
import argparse
import os
import shutil
import subprocess
import sys


def git(args, cwd):
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)


def repo_root():
    """Cartella principale del repo, anche se lo script gira da un worktree."""
    out = git(["worktree", "list", "--porcelain"], os.getcwd())
    if out.returncode != 0 or not out.stdout.startswith("worktree "):
        sys.exit("Non sei dentro un repo git.")
    return out.stdout.splitlines()[0][len("worktree "):]


def base_ref(root):
    for ref in ("upstream/main", "origin/main"):
        if git(["rev-parse", "--verify", "-q", ref], root).returncode == 0:
            return ref
    sys.exit("Né upstream/main né origin/main esistono: fai `git fetch upstream` prima.")


def worktrees(root):
    out = git(["worktree", "list", "--porcelain"], root).stdout
    paths, current = [], None
    for line in out.splitlines():
        if line.startswith("worktree "):
            current = line[len("worktree "):]
            paths.append(current)
    return paths


def dir_size(path):
    total = 0
    for dirpath, _dirs, files in os.walk(path):
        for name in files:
            try:
                total += os.path.getsize(os.path.join(dirpath, name))
            except OSError:
                pass
    return total


def gb(n):
    return f"{n / 1024 ** 3:6.2f} GB"


def evaluate(root, wt, base):
    """Ritorna (azione, motivo) per un worktree."""
    target = os.path.join(wt, "native", "target")
    if not os.path.isdir(target):
        return "skip", "nessuna cartella native/target"
    dirty = git(["status", "--porcelain"], wt).stdout.strip()
    if dirty:
        return "skip", f"modifiche non committate ({len(dirty.splitlines())} file)"
    head = git(["rev-parse", "HEAD"], wt).stdout.strip()
    if git(["merge-base", "--is-ancestor", head, base], root).returncode != 0:
        return "skip", f"HEAD non ancora in {base}"
    return "clean", "committato e unito"


def clean(wt):
    native = os.path.join(wt, "native")
    target = os.path.join(native, "target")
    try:
        res = subprocess.run(["cargo", "clean"], cwd=native, capture_output=True, text=True)
        if res.returncode == 0 and not os.path.exists(target):
            return True
    except FileNotFoundError:
        pass
    shutil.rmtree(target, ignore_errors=True)
    return not os.path.exists(target)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--apply", action="store_true", help="svuota davvero (senza: solo dry-run)")
    parser.add_argument("--path", help="limita a questo worktree (sotto .claude/worktrees/)")
    args = parser.parse_args()

    root = repo_root()
    base = base_ref(root)
    wt_root = os.path.normcase(os.path.join(root, ".claude", "worktrees"))
    wanted = None
    if args.path:
        wanted = os.path.normcase(os.path.abspath(args.path))

    total_free = 0
    rows = []
    for wt in worktrees(root):
        norm = os.path.normcase(os.path.abspath(wt))
        if not norm.startswith(wt_root + os.sep):
            continue  # mai la cartella principale né worktree fuori da .claude/worktrees
        if wanted and norm != wanted:
            continue
        action, reason = evaluate(root, wt, base)
        size = dir_size(os.path.join(wt, "native", "target")) if os.path.isdir(os.path.join(wt, "native", "target")) else 0
        if action == "clean" and args.apply:
            ok = clean(wt)
            action = "svuotato" if ok else "errore"
            if ok:
                total_free += size
        elif action == "clean":
            action = "da svuotare"
            total_free += size
        rows.append((os.path.basename(wt), size, action, reason))

    print(f"Base di confronto: {base}")
    print(f"{'worktree':40} {'target':>10}  {'esito':14} motivo")
    for name, size, action, reason in rows:
        print(f"{name:40} {gb(size) if size else '':>10}  {action:14} {reason}")
    label = "liberati" if args.apply else "liberabili"
    print(f"\n{label}: {gb(total_free).strip()}")
    if not args.apply:
        print("Dry-run: niente è stato cancellato. Aggiungi --apply per svuotare.")


if __name__ == "__main__":
    main()
