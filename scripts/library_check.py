#!/usr/bin/env python3
"""The library's check outside the core (P3, GP-4, GP-5).

After Cyber Academy's quote check (tools/review/crosswalk.py there):

- each saved copy is what tools/library/cut.py makes from its raw page, and
  data/sources.json packs them (cut.py --check);
- each entry's quote is in its saved copy, word for word;
- the library's `checked` date is within 365 days of today, so a library left
  alone for a year fails here even though the core's own test, which has no
  clock, still passes (GP-Q15).

The core tests the rest: every field, each `read` against `checked`, each
paper's year and licence, and the decks' balance.

    python3 scripts/library_check.py
    python3 scripts/library_check.py --today 2027-12-12   (to see it fail)
"""
import datetime
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
MAX_DAYS = 365


def main(argv):
    today = datetime.date.today()
    if argv[:1] == ["--today"]:
        today = datetime.date.fromisoformat(argv[1])
    problems = []
    r = subprocess.run([sys.executable, str(ROOT / "tools/library/cut.py"), "--check"], capture_output=True, text=True)
    if r.returncode:
        problems.append(r.stdout.strip())
    lib = json.loads((ROOT / "data/library.json").read_text(encoding="utf-8"))
    checked = datetime.date.fromisoformat(lib["checked"])
    if (today - checked).days > MAX_DAYS:
        problems.append(f"the library was checked on {checked}, more than {MAX_DAYS} days before {today}: read each source again")
    for s in lib["sources"]:
        path = ROOT / "sources" / f"{s['id']}.txt"
        if not path.exists():
            problems.append(f"{s['id']}: no saved copy at sources/{s['id']}.txt")
            continue
        if s["quote"] not in path.read_text(encoding="utf-8"):
            problems.append(f"{s['id']}: the quote is not in its saved copy: {s['quote'][:80]}")
    for p in problems:
        print("FAIL", p)
    if problems:
        return 1
    print(f"library: {len(lib['sources'])} sources, every quote in its saved copy, checked {checked}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
