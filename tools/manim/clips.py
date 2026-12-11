#!/usr/bin/env python3
"""Write deck/scenes/<id>.json for every clip in data/clips.json (P12, GP-Q24 A).

    python3 tools/manim/clips.py            write the scene files
    python3 tools/manim/clips.py --check    fail if a scene file is out of date
    python3 tools/manim/clips.py --media    point each rendered clip in clips.json
                                            at its files under media/

A clip's words become the scene's one step, so what plays and what the page
says beside it are the same words. The words drawn inside a picture come from
the data too: a card's title and deck from pathways.json and intake.json, a
topic's from topics.json, an explainer's labels from clips.json. The numbers
an explainer draws come from the core (crates/core/src/explain.rs), by way of
`cargo run --example figures`; this file computes none.

Each clip id picks its template in animations/ by its prefix (TEMPLATES).
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCENES = ROOT / "deck" / "scenes"
MEDIA = ROOT / "deck" / "media"
CLIPS = ROOT / "data" / "clips.json"

# id or id prefix -> (template, move_ms). move_ms is a whole number of 40 ms
# frames (theme.json's 25 fps); the kit's scene check refuses anything else.
TEMPLATES = [
    ("kept", "swipe", 1000),
    ("skipped", "swipe", 1000),
    ("deck-", "deck", 1400),
    ("path-built", "path", 2400),
    ("source-open", "source", 2000),
    ("card-", "card", 1400),
    ("topic-", "topic", 2000),
    ("explain-fees", "explain_fees", 5000),
    ("explain-compound", "explain_compound", 5000),
    ("explain-budget", "explain_budget", 3600),
    ("explain-index", "explain_index", 3200),
    ("explain-search", "explain_search", 4400),
]
WIDTH, HEIGHT = 640, 360


def load(name):
    return json.loads((ROOT / "data" / name).read_text())


def template(cid):
    for key, code, move in TEMPLATES:
        if cid == key or (key.endswith("-") and cid.startswith(key)):
            return code, move
    raise SystemExit(f"clips.py: no template for clip {cid!r}; add one to TEMPLATES")


def figures():
    out = subprocess.run(["cargo", "run", "-q", "-p", "tool_core", "--example", "figures"],
                         cwd=ROOT, check=True, capture_output=True, text=True).stdout
    return {d["id"]: d for d in json.loads(out)}


def params(cid, data, drawn):
    intake, pathways, topics = data
    decks = {d["id"]: d["label"] for d in intake["decks"]}
    if cid in ("kept", "skipped"):
        return {"way": "right" if cid == "kept" else "left"}
    if cid.startswith("deck-"):
        ids = [d["id"] for d in intake["decks"]]
        return {"tabs": [decks[i] for i in ids], "at": ids.index(cid[len("deck-"):])}
    if cid.startswith("card-"):
        p = next(p for p in pathways["pathways"] if p.get("clip") == cid)
        return {"title": p["title"], "deck": decks[p["deck"]]}
    if cid.startswith("topic-"):
        t = next(t for t in topics["topics"] if t.get("clip") == cid)
        return {"topic": t["title"], "deck": decks[t["deck"]]}
    if cid.startswith("explain-"):
        d = drawn[cid]
        return {"values": d["values"], "texts": d["texts"], "cite": d["cite"]}
    return {}


def scenes():
    clips = load("clips.json")["clips"]
    data = (load("intake.json"), load("pathways.json"), load("topics.json"))
    drawn = figures()
    out = {}
    for c in clips:
        code, move = template(c["id"])
        words = c["words"]
        out[c["id"]] = {
            "id": c["id"],
            "title": words,
            "summary": words,
            "source": f"data/clips.json clip {c['id']}, written by tools/manim/clips.py",
            "width": WIDTH,
            "height": HEIGHT,
            "code": f"animations/{code}.py",
            "params": params(c["id"], data, drawn),
            # the kit's rule for how long a player holds a step (SCENE-BRIEF.md 2)
            "steps": [{"t": words, "move_ms": move, "hold_ms": 1000 + 30 * len(words)}],
        }
    return out


def text(scene):
    return json.dumps(scene, indent=1, ensure_ascii=False) + "\n"


def media():
    """Point each clip whose render is on disk at its files; leave the rest empty."""
    raw = load("clips.json")
    n = 0
    for c in raw["clips"]:
        base = f"media/{c['id']}"
        on_disk = (MEDIA / c["id"] / "manifest.json").is_file()
        c["file"] = f"{base}/light/step-01.mp4" if on_disk else ""
        c["still"] = f"{base}/light/step-01.png" if on_disk else ""
        c["file_dark"] = f"{base}/dark/step-01.mp4" if on_disk else ""
        c["still_dark"] = f"{base}/dark/step-01.png" if on_disk else ""
        n += on_disk
    CLIPS.write_text(json.dumps(raw, indent=2, ensure_ascii=False) + "\n")
    print(f"clips.json: {n} of {len(raw['clips'])} clips rendered")


def main(argv):
    if argv == ["--media"]:
        media()
        return 0
    want = scenes()
    if argv == ["--check"]:
        on_disk = {p.stem for p in SCENES.glob("*.json")}
        bad = sorted(on_disk - set(want))
        bad += [i for i, s in want.items()
                if not (SCENES / f"{i}.json").is_file() or (SCENES / f"{i}.json").read_text() != text(s)]
        for i in bad:
            print(f"deck/scenes/{i}.json is out of date: run python3 tools/manim/clips.py")
        if not bad:
            print(f"deck/scenes: {len(want)} scene files match data/clips.json")
        return 1 if bad else 0
    if argv:
        sys.exit(__doc__)
    SCENES.mkdir(parents=True, exist_ok=True)
    for i, s in want.items():
        (SCENES / f"{i}.json").write_text(text(s))
    for p in SCENES.glob("*.json"):
        if p.stem not in want:
            p.unlink()
    print(f"wrote {len(want)} scene files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
