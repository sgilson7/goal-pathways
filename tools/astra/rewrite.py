#!/usr/bin/env python3
"""The app's own words, out to a kit for Astra (or a person) and back in (P22).

    python3 tools/astra/rewrite.py out KIT.md     write the kit
    python3 tools/astra/rewrite.py in KIT.md      check a rewritten kit, then put it back into data/
    python3 tools/astra/rewrite.py out KIT.md --since OLD.md [--also ID,ID]
        a partial kit: only the entries whose words differ from OLD.md (an
        earlier kit, say the one her last rewrite came back in) or that OLD.md
        lacks, plus each ID named; `in` takes it back like a whole one

Ported from the SI Challenge lesson's tools/astra/rewrite.py (itself from
Builder's presentations kit, card:kits.presentations.the-rewrite-round-trip):
one line per string, "[id kind ≤N] text"; `in` refuses a kit whose ids
changed, or any entry that lost a number, {placeholder}, code span, link or
quoted phrase, outgrew its room, lost a glossary term or came back empty,
and writes nothing then. Changed for this app (SECOND-ORDER R4.9):

- No verbatim source text can be edited (Sam, 2026-12-12). The sources' own
  words are never kit entries: the saved copies (sources/*.txt,
  data/sources.json), each library entry's title, publisher, quote, address
  and licence, the rubric's words in data/criteria.json and the blind
  requests. A step's cited quote is shown above its lines as `>` context.
  `in` refuses a kit whose `>` lines changed, and refuses to write when the
  fingerprint of the verbatim text differs from the one `out` wrote into the
  kit, or would differ after the write.
- A step lives in every pathway that has it and in topics.json, under one id;
  the kit lists it once and `in` writes every copy.
- A step's headline and line are held to the core's word caps
  (HEADLINE_WORDS, LINE_WORDS in crates/core/src/pathways.rs, read from there).
- Words the core matches against what a user types (the chat's *_asks lists,
  each topic's `text`) aren't reader text and stay out, and so does the
  working name (app.title), which is Sam's to change (GP-Q11 A).
- After writing, `in` runs the core's copy tests (TONE.md and GLOSSARY.md);
  if they fail it puts every file back as it was.
- Astra's notes go under "## Notes for Sam"; `in` prints them. An unchanged
  kit leaves every file byte for byte the same.
- A partial kit (R4.31) carries a line with its count and a fingerprint of
  its ids; `in` holds it to exactly those ids, so a partial kit that lost or
  gained an entry is refused like a whole one that did.
"""
import hashlib
import json
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KEEP = re.compile(
    r"\{[a-z_.]+(?::[^{}]+)?\}"  # {placeholder}, {intake.adult_age}
    r"|\d+(?:[.,]\d+)*%?"  # a number, 1,000 or 4% or 0.25
    r"|`[^`]+`|\]\([^)]+\)"  # a code span, a link
    r"|\"[^\"]+\"|“[^”]+”"  # a quoted phrase, kept word for word
    r"|\n"  # a line break, written \n in the kit
)
TERMS = [("SI", 0), ("index fund", re.I), ("ETF", 0), ("expense ratio", re.I), ("compound interest", re.I),
         ("custodial account", re.I), ("Roth IRA", 0), ("FAFSA", 0), ("529", 0), ("draft", re.I),
         ("lose value", re.I)]
NOTES = "## Notes for Sam"
BREAK = "\\n"  # a line break inside a string, as two characters on the kit's one line
FINGERPRINT = "<!-- verbatim sources: {} (rewrite.py checks this; leave it) -->"
PARTIAL = "<!-- partial kit: {} of {} entries, ids {} (rewrite.py checks this; leave it) -->"
# Room on a card in the clips and on a goal tile: two lines of about 20 characters.
TITLE_ROOM = 40
SKIP_STRINGS = ("app.title",)


def caps(root):
    src = (root / "crates" / "core" / "src" / "pathways.rs").read_text()
    get = lambda name: int(re.search(rf"pub const {name}: usize = (\d+);", src)[1])  # noqa: E731
    return get("HEADLINE_WORDS"), get("LINE_WORDS")


def room(text, short):
    """A short label gets its length plus 4, as in the deck kit; a sentence a
    quarter more plus 10."""
    return len(text) + 4 if short else len(text) * 5 // 4 + 10


def load(root):
    files = {}
    for name in ("strings", "intake", "pathways", "topics", "about", "clips", "criteria", "library"):
        path = root / "data" / f"{name}.json"
        files[name] = path.read_text()
    return files


def verbatim(root, files):
    """One hash over every word the app quotes from someone else. `files` is the
    data as it is (or would be) on disk, so a write can be checked before it lands."""
    h = hashlib.sha256()
    for path in sorted((root / "sources").glob("*.txt")):
        h.update(path.name.encode() + b"\0" + path.read_bytes() + b"\0")
    for extra in ("sources.json", "blind.json"):
        path = root / "data" / extra
        if path.exists():
            h.update(extra.encode() + b"\0" + path.read_bytes() + b"\0")
    lib = json.loads(files["library"])
    for s in lib["sources"]:
        h.update(json.dumps([s.get(k) for k in ("id", "title", "publisher", "quote", "url", "licence", "read")],
                            ensure_ascii=False).encode())
    crit = json.loads(files["criteria"])
    for c in crit["criteria"]:
        h.update(json.dumps([c.get(k) for k in ("id", "name", "rubric", "evidence")], ensure_ascii=False).encode())
    for t in json.loads(files["topics"])["topics"]:
        h.update(t["text"].encode())
    strings = json.loads(files["strings"])
    for k, v in strings.items():
        if k.endswith("_asks"):
            h.update(json.dumps([k, v], ensure_ascii=False).encode())
    return h.hexdigest()[:16]


def entries(files, root):
    """(id, kind, where, text, room, context) for every string to rewrite, in the
    order a reader meets them, under a section heading where one starts.
    `where` finds the string in its file; room is (n, "characters" or "words")."""
    head_cap, line_cap = caps(root)
    strings = json.loads(files["strings"])
    intake = json.loads(files["intake"])
    paths = json.loads(files["pathways"])
    topics = json.loads(files["topics"])
    about = json.loads(files["about"])
    clips = json.loads(files["clips"])
    crit = json.loads(files["criteria"])
    lib = {s["id"]: s for s in json.loads(files["library"])["sources"]}
    rows = []

    def add(cid, kind, where, text, rm, context=None, section=None):
        rows.append((cid, kind, where, text, rm, context, section))

    section = "## The screens: headings, buttons and messages"
    for key, value in strings.items():
        if key.startswith("_") or key.endswith("_asks") or key in SKIP_STRINGS:
            continue
        items = value if isinstance(value, list) else [value]
        for i, text in enumerate(items):
            short = len(text) <= 24
            cid = f"str.{key}" + (f".{i}" if isinstance(value, list) else "")
            where = ("strings", key, i if isinstance(value, list) else None)
            add(cid, "label" if short else "line", where, text, (room(text, short), "characters"), section=section)
            section = None

    section = "## Your answers: the choices"
    for group in ("goals", "time_frames", "experience", "decks", "when"):
        for c in intake[group]:
            kind = {"decks": "deck name, on a tab and in the clips", "when": "plan heading"}.get(group, "choice")
            add(f"intake.{group}.{c['id']}", kind, ("intake", group, c["id"]), c["label"],
                (max(room(c["label"], True), 16), "characters"), section=section)
            section = None

    decks = {d["id"]: d["label"] for d in intake["decks"]}
    seen = set()
    for d in intake["decks"]:
        section = f"## Pathways: {d['label']}"
        for p in paths["pathways"]:
            if p["deck"] != d["id"]:
                continue
            add(f"path.{p['id']}.title", "pathway title, on the card and in its clip", ("pathway", p["id"], "title"),
                p["title"], (TITLE_ROOM, "characters"), section=section)
            section = None
            add(f"path.{p['id']}.blurb", "pathway blurb, under the title", ("pathway", p["id"], "blurb"), p["blurb"],
                (room(p["blurb"], False), "characters"))
            for s in p["steps"]:
                if s["id"] in seen:
                    continue
                seen.add(s["id"])
                src = lib[s["cite"]]
                context = (f"> Step {s['id']} cites {src['publisher']}, \"{src['title']}\" (the source's own words):\n"
                           f"> {src['quote']}")
                add(f"step.{s['id']}.headline", "step headline", ("step", s["id"], "headline"), s["headline"],
                    (head_cap, "words"), context)
                add(f"step.{s['id']}.line", "step line, under the headline", ("step", s["id"], "line"), s["line"],
                    (line_cap, "words"))
                add(f"step.{s['id']}.text", "step full text, behind More", ("step", s["id"], "text"), s["text"],
                    (room(s["text"], False), "characters"))
                if s.get("helper"):
                    add(f"step.{s['id']}.helper", "who has to help, for someone under 18", ("step", s["id"], "helper"),
                        s["helper"], (room(s["helper"], False), "characters"))
    del decks

    section = "## The side chat's topics"
    for t in topics["topics"]:
        add(f"topic.{t['id']}.title", "topic name, in the chat and its clip", ("topic", t["id"], "title"), t["title"],
            (max(room(t["title"], True), 24), "characters"), section=section)
        section = None

    section = "## About the SI"
    for i, sec in enumerate(about["sections"]):
        add(f"about.{i}.heading", "heading", ("about", i, "heading"), sec["heading"],
            (room(sec["heading"], True), "characters"), section=section)
        section = None
        for j, text in enumerate(sec["text"]):
            add(f"about.{i}.text.{j}", "paragraph", ("about", i, "text", j), text, (room(text, False), "characters"))

    section = "## Words beside the clips (some are drawn in the clip too)"
    for c in clips["clips"]:
        add(f"clip.{c['id']}", "words beside a clip", ("clip", c["id"]), c["words"],
            (room(c["words"], False), "characters"), section=section)
        section = None

    section = "## The Criteria tab (for the team)"
    for c in crit["criteria"]:
        if not c["gap"]:  # a criterion the build already shows has no gap to word
            continue
        add(f"criteria.{c['id']}.gap", "what's still missing", ("criteria", c["id"]), c["gap"],
            (room(c["gap"], False), "characters"), f"> The rubric's own words: {c['rubric']}", section)
        section = None
    return rows


HEAD = """# Goal Pathways: the app's words, for a rewrite

Goal Pathways is a browser tool for high school students (14 to 18) in the Presidential AI Challenge. You answer seven quick questions (the last one's optional), swipe through decks of pathways toward goals like investing, a first job or college, and the pathways you keep become one plan. Every step cites a public source, and the side chat answers by quoting a source word for word.

## What to do

Rewrite the text after each `]` in a fun, modern style. Change nothing else on the line: the part in brackets is how the words go back into the app.

- **Fun and modern, the way TONE.md means it.** Short, friendly lines that talk to "you", with contractions. A small joke about the app itself is fine. Never a joke about the reader or about money, no exclamation marks, no hype, no slang that will date by next year. Big buttons want one or two words.
- **Who's reading.** A high school student on a phone or a school Chromebook. Under 25 words a sentence, one idea a sentence, the point first.
- **Keep every number, `{placeholder}`, `code`, link, "quoted phrase" and `\\n`** (a line break in a printed file) exactly as it is. A string that loses one comes back refused.
- **Room.** `≤N characters` is the most that fits where the string is shown. `≤N words` is a step's headline (6) or line (15), which the app checks too.
- **Keep the facts.** A step's words must still say what its source says: the same ages, amounts, dates and conditions. The source's own words sit above each step, in the lines starting with `>`.
- **The sources' words aren't yours to change.** The `>` lines are quoted from public sources, word for word, and the app shows them that way. `rewrite.py in` refuses the whole kit if one of them changed. If one reads badly, say so under Notes.
- **One name for each thing.** Keep these wherever a string has them: *SI* (the challenge's word for AI, never "AI"), *index fund*, *ETF*, *expense ratio*, *compound interest*, *custodial account*, *Roth IRA*, *FAFSA*, *529*, *draft* (every unread step says it's a draft), and *lose value* (any line about investing says any investment can lose value). A pathway is never a route, journey or roadmap, a step never a task, a deck never a stack, and the SI never a brain, chatbot, expert or financial advisor.
- **No promises about money.** Never "guaranteed", "risk-free", "get rich" or "safe", and never a word that tells the reader to buy a particular investment.
- **No stock words.** No "delve", "robust", "leverage", "seamless", "empower", "game-changer", "simply", "really" or "actually". *Every*, *always*, *never*, *only* and *nothing* only when they're literally true.

{partial}## Notes

Write anything for Sam (a fact you doubt, a source line that reads badly, a string you couldn't fit) under the "Notes for Sam" heading at the end.
"""


PARTIAL_NOTE = """## This kit is part of the app

It holds only the {n} lines that are new or changed since your last rewrite, or that Sam asked to have done again. The app's other {rest} lines are already yours and stay as they are.

"""


def ids_mark(ids):
    return hashlib.sha256("\n".join(sorted(ids)).encode()).hexdigest()[:16]


def write_kit(path, rows, fingerprint, keep=None):
    """keep: the ids of a partial kit; None writes every entry."""
    picked = rows if keep is None else [r for r in rows if r[0] in keep]
    note = "" if keep is None else PARTIAL_NOTE.format(n=len(picked), rest=len(rows) - len(picked))
    lines = [HEAD.replace("{partial}", note), FINGERPRINT.format(fingerprint)]
    if keep is not None:
        lines.append(PARTIAL.format(len(picked), len(rows), ids_mark(r[0] for r in picked)))
    current, shown = None, None
    for cid, kind, _where, text, (n, unit), context, section in rows:
        current = section or current
        if keep is not None and cid not in keep:
            continue
        if current != shown:
            lines.append(f"\n{current}\n")
            shown = current
        if context:
            lines.append(f"\n{context}")
        lines.append(f"[{cid} {kind} ≤{n} {unit}] {text.replace(chr(10), BREAK)}")
    lines.append(f"\n{NOTES}\n")
    Path(path).write_text("\n".join(lines) + "\n")


def read_kit(path):
    got, quoted, notes, mark, in_notes = {}, [], [], None, False
    partial = None
    for line in Path(path).read_text().splitlines():
        if line.strip() == NOTES:
            in_notes = True
            continue
        if in_notes:
            notes.append(line)
            continue
        if line.startswith(">"):
            quoted.append(line)
            continue
        m = re.match(r"<!-- verbatim sources: (\w+) ", line)
        if m:
            mark = m[1]
            continue
        m = re.match(r"<!-- partial kit: (\d+) of \d+ entries, ids (\w+) ", line)
        if m:
            partial = (int(m[1]), m[2])
            continue
        m = re.match(r"\[([\w.-]+) [^\]]*\] ?(.*)$", line)
        if m:
            if m[1] in got:
                raise SystemExit(f"id twice in the kit: {m[1]}")
            got[m[1]] = m[2].strip().replace(BREAK, "\n")
    return got, quoted, mark, "\n".join(notes).strip(), partial


def check(rows, got, quoted):
    ids = [r[0] for r in rows]
    missing, extra = [i for i in ids if i not in got], [i for i in got if i not in ids]
    if missing or extra:
        return [f"ids changed. missing: {missing}; added: {extra}"]
    problems = []
    want = [q for r in rows if r[5] for q in r[5].split("\n")]
    if quoted != want:
        bad = next((w for w, q in zip(want, quoted) if w != q), want[len(quoted)] if len(want) > len(quoted) else "")
        problems.append(f"a source's own words changed in the kit, and they can't be rewritten: {bad[:90]}")
    for cid, _kind, _where, text, (n, unit), _context, _section in rows:
        new = got[cid]
        # Counted, not just looked for: a line with "18" twice that loses one still has an 18.
        had, has = Counter(KEEP.findall(text)), Counter(KEEP.findall(new))
        lost = sorted(k for k in had if has[k] < had[k])
        if lost:
            problems.append(f"{cid} lost {', '.join(lost)}")
        for term, flags in TERMS:
            pattern = re.compile(rf"\b{re.escape(term)}", flags)
            if pattern.search(text) and not pattern.search(new):
                problems.append(f"{cid} lost the glossary term \"{term}\"")
        size = len(new.split()) if unit == "words" else len(new)
        if size > n:
            problems.append(f"{cid} is {size} {unit}; it has room for {n}")
        if not new:
            problems.append(f"{cid} is empty")
    return problems


def enc(value):
    return json.dumps(value, ensure_ascii=False)


def put_string(source, key, index, old, new):
    """strings.json keeps its own layout (a list on one line or on several): replace in place."""
    if index is None:
        a, b = f"{enc(key)}: {enc(old)}", f"{enc(key)}: {enc(new)}"
        if source.count(a) != 1:
            raise SystemExit(f"strings.json {key}: found {source.count(a)} times")
        return source.replace(a, b)
    head = f"{enc(key)}: ["
    if source.count(head) != 1:
        raise SystemExit(f"strings.json {key}: found {source.count(head)} times")
    start = source.index(head) + len(head) - 1
    value, end = json.JSONDecoder().raw_decode(source, start)
    if value[index] != old:
        raise SystemExit(f"strings.json {key}.{index} isn't the kit's old text")
    block = source[start:end]
    if block.count(enc(old)) != 1:
        raise SystemExit(f"strings.json {key}.{index}: found {block.count(enc(old))} times")
    return source[:start] + block.replace(enc(old), enc(new)) + source[end:]


def put(data, where, old, new):
    """Set one string in the parsed files; a step in every copy. Returns how many places."""
    kind, *at = where
    n = 0

    def swap(obj, field):
        nonlocal n
        assert obj[field] == old, (where, obj[field])
        obj[field] = new
        n += 1

    if kind == "intake":
        swap(next(c for c in data["intake"][at[0]] if c["id"] == at[1]), "label")
    elif kind == "pathway":
        swap(next(p for p in data["pathways"]["pathways"] if p["id"] == at[0]), at[1])
    elif kind == "step":
        for holder in data["pathways"]["pathways"] + data["topics"]["topics"]:
            for s in holder["steps"]:
                if s["id"] == at[0]:
                    swap(s, at[1])
    elif kind == "topic":
        swap(next(t for t in data["topics"]["topics"] if t["id"] == at[0]), "title")
    elif kind == "about":
        sec = data["about"]["sections"][at[0]]
        if at[1] == "heading":
            swap(sec, "heading")
        else:
            assert sec["text"][at[2]] == old
            sec["text"][at[2]] = new
            n += 1
    elif kind == "clip":
        swap(next(c for c in data["clips"]["clips"] if c["id"] == at[0]), "words")
    elif kind == "criteria":
        swap(next(c for c in data["criteria"]["criteria"] if c["id"] == at[0]), "gap")
    if n == 0:
        raise SystemExit(f"{where}: not found")
    return n


def rerender(rows, got):
    """The clips whose drawn words changed: a card's title or deck, a topic's
    title or deck, a clip's own words (tools/manim/clips.py says which it draws)."""
    ids = set()
    for cid, _k, where, text, *_ in rows:
        if got[cid] == text:
            continue
        if where[0] == "pathway" and where[2] == "title":
            ids.add(f"card-{where[1]}")
        elif where[0] == "topic":
            ids.add(f"topic-{where[1]}")
        elif where[0] == "clip":
            ids.add(where[1])
        elif where[0] == "intake" and where[1] == "decks":
            ids.add(f"deck:{where[2]}")
    return sorted(ids)


LINT = ["cargo", "test", "-q", "-p", "tool_core", "--test", "copy"]


def partial_ids(rows, since, also):
    """The entries a partial kit holds: new or changed since the kit at `since`, and `also`."""
    old, _q, _m, _n, _p = read_kit(since)
    known = {r[0] for r in rows}
    unknown = [i for i in also if i not in known]
    if unknown:
        raise SystemExit(f"--also names entries the app doesn't have: {unknown}")
    return {r[0] for r in rows if old.get(r[0]) != r[3]} | set(also)


def main(argv, root=ROOT, lint=LINT):
    opts = dict(zip(argv[2::2], argv[3::2]))
    if (len(argv) < 2 or argv[0] not in ("out", "in") or len(argv) % 2
            or set(opts) - {"--since", "--also"} or (argv[0] == "in" and opts)
            or ("--also" in opts and "--since" not in opts)):
        raise SystemExit(__doc__)
    files = load(root)
    rows = entries(files, root)
    before = verbatim(root, files)
    if argv[0] == "out":
        keep = None
        if "--since" in opts:
            also = [i for i in opts.get("--also", "").split(",") if i]
            keep = partial_ids(rows, opts["--since"], also)
            if not keep:
                print(f"nothing new or changed since {opts['--since']}; no kit written")
                return 1
        write_kit(argv[1], rows, before, keep)
        print(f"wrote {len(rows) if keep is None else len(keep)} of {len(rows)} entries to {argv[1]}")
        return 0
    got, quoted, mark, notes, partial = read_kit(argv[1])
    if partial:
        # Held to exactly the ids it was written with (R4.31).
        n, ids = partial
        if len(got) != n or ids_mark(got) != ids:
            known = {r[0] for r in rows}
            print(f"ids changed in a partial kit: it was written with {n} entries and has {len(got)}"
                  f"{'; not in the app: ' + str([i for i in got if i not in known]) if set(got) - known else ''}")
            print("1 entries to look at; nothing in data/ changed")
            return 1
        rows = [r for r in rows if r[0] in got]
    problems = check(rows, got, quoted)
    if mark != before:
        problems.insert(0, f"the sources' words changed since this kit was made ({mark} then, {before} now): "
                           "make a fresh kit with `out` and move the rewrites across")
    if problems:
        print("\n".join(problems))
        print(f"{len(problems)} entries to look at; nothing in data/ changed")
        return 1
    data = {k: json.loads(v) for k, v in files.items()}
    new_strings, changed, places = files["strings"], 0, 0
    for cid, _kind, where, text, *_ in rows:
        if got[cid] == text:
            continue
        changed += 1
        if where[0] == "strings":
            new_strings = put_string(new_strings, where[1], where[2], text, got[cid])
            places += 1
        else:
            places += put(data, where, text, got[cid])
    out = dict(files)
    out["strings"] = new_strings
    for name in ("intake", "pathways", "topics", "about", "clips", "criteria"):
        if data[name] != json.loads(files[name]):
            out[name] = json.dumps(data[name], indent=2, ensure_ascii=False) + "\n"
    after = verbatim(root, out)
    if after != before:
        print(f"the write would change a source's own words ({before} to {after}); nothing in data/ changed")
        return 1
    written = [n for n in out if out[n] != files[n]]
    for name in written:
        (root / "data" / f"{name}.json").write_text(out[name])
    if lint and written:
        test = subprocess.run(lint, cwd=root, capture_output=True, text=True)
        if test.returncode != 0:
            for name in written:
                (root / "data" / f"{name}.json").write_text(files[name])
            print(test.stdout[-3000:] + test.stderr[-2000:])
            print("the copy tests (TONE.md, GLOSSARY.md) failed on the rewrite; every file is back as it was")
            return 1
    print(f"put back {changed} changed of {len(rows)} entries, in {places} places")
    if notes:
        print(f"\nAstra's notes:\n{notes}")
    if written:
        clips = rerender(rows, got)
        print("\nnow:")
        print("  python3 -I tools/embed/build.py MODEL_DIR   (new words need vectors; STATE.md says where the model is)")
        if clips:
            print(f"  clips to render again: {', '.join(clips)} (deck:X means every card and topic in that deck)")
            print("  python3 tools/manim/clips.py && .venv-manim/bin/python tools/manim/build.py deck/scenes/ID.json ..."
                  " && python3 tools/manim/clips.py --media")
        print("  ./scripts/check.sh")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
