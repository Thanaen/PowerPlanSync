#!/usr/bin/env python3
"""Notes de version lisibles par les utilisateurs, tirées de changes/*.md.

  check [--title TITRE --added FICHIER...]  valide les fichiers de changes/ et, pour
                                            une PR, exige un fichier neuf si son titre
                                            l'impose
  notes [--since REF]                       assemble les notes de release en Markdown :
                                            fichiers et commits ajoutés depuis REF, ou tous
                                            les fichiers sans commits pour la première version
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CHANGES = ROOT / "changes"
REQUIRES_ENTRY = re.compile(r"^(?:(?:feat|fix|perf)\(app\)|(?:feat|fix)\(interface\))!?:")
SITE_COMMIT = re.compile(r"^\w+\(site\)!?:")


def entry_files(directory: Path = CHANGES) -> list[Path]:
    return sorted(p for p in directory.glob("*.md") if p.name != "README.md")


def parse_entry(text: str) -> tuple[dict[str, str], list[str]]:
    """Renvoie les lignes « fr » et « en » d'un fichier, et ses défauts."""
    lines = [line.strip() for line in text.splitlines() if line.strip()]
    entry: dict[str, str] = {}
    errors: list[str] = []
    for line in lines:
        key, sep, value = line.partition(":")
        value = value.strip()
        if not sep or key not in ("fr", "en"):
            errors.append(f"ligne inattendue : {line!r}")
        elif key in entry:
            errors.append(f"ligne « {key}: » en double")
        elif not value:
            errors.append(f"ligne « {key}: » vide")
        else:
            entry[key] = value
    for key in ("fr", "en"):
        if key not in entry and not any(e.startswith(f"ligne « {key}: »") for e in errors):
            errors.append(f"ligne « {key}: » absente")
    if "'" in entry.get("fr", ""):
        errors.append("apostrophe droite dans la ligne « fr: », utiliser ’")
    return entry, errors


def requires_entry(title: str) -> bool:
    return REQUIRES_ENTRY.match(title) is not None


def check(title: str | None, added: list[str], directory: Path = CHANGES) -> list[str]:
    problems = []
    for path in entry_files(directory):
        _, errors = parse_entry(path.read_text(encoding="utf-8"))
        problems += [f"{path.name} : {error}" for error in errors]
    if title is not None and requires_entry(title):
        new = [
            a for a in added
            if a.startswith("changes/") and a.endswith(".md") and a != "changes/README.md"
        ]
        if not new:
            problems.append(
                f"« {title} » doit ajouter un fichier changes/<sujet>.md (voir changes/README.md)"
            )
    return problems


def render_notes(entries: list[dict[str, str]], subjects: list[str]) -> str:
    out = []
    if entries:
        out += ["## En bref", ""] + [f"- {e['fr']}" for e in entries] + [""]
        out += ["## In short", ""] + [f"- {e['en']}" for e in entries] + [""]
    commits = [s for s in subjects if not SITE_COMMIT.match(s)]
    if commits:
        out += ["## Commits", ""] + [f"- {s}" for s in commits] + [""]
    return "\n".join(out)


def unpublished(paths: list[Path], published: set[str]) -> list[Path]:
    """Écarte les fichiers déjà présents à la version précédente."""
    return [path for path in paths if path.name not in published]


def git(*args: str) -> list[str]:
    result = subprocess.run(
        ["git", "-c", "core.quotePath=false", *args],
        cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8",
    )
    return result.stdout.splitlines()


def notes(since: str | None) -> str:
    published: set[str] = set()
    commits: list[str] = []
    if since:
        published = {Path(p).name for p in git("ls-tree", "--name-only", since, "changes/")}
        commits = git("log", "--no-merges", "--format=%s", f"{since}..HEAD")
    entries = []
    for path in unpublished(entry_files(), published):
        entry, errors = parse_entry(path.read_text(encoding="utf-8"))
        if errors:
            raise SystemExit(f"{path.name} : {'; '.join(errors)}")
        entries.append(entry)
    return render_notes(entries, commits)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    c = sub.add_parser("check")
    c.add_argument("--title")
    c.add_argument("--added", nargs="*", default=[])
    n = sub.add_parser("notes")
    n.add_argument("--since")
    args = parser.parse_args(argv)
    if args.command == "check":
        problems = check(args.title, args.added)
        for problem in problems:
            print(f"::error::{problem}" if "GITHUB_ACTIONS" in os.environ else problem)
        return 1 if problems else 0
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stdout.write(notes(args.since))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
