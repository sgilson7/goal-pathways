"""The pictures kit for Astra (T55): write the parts out, check the replies in.

    python3 tools/astra/art.py out    # write review/astra/art/part-*.md from data/art-kit.json
    python3 tools/astra/art.py zip    # ../astra-returns/goal-pathways-art-kit.zip, with the reference pictures
    python3 tools/astra/art.py in     # check ../astra-returns/art/*.md; write web/art/ and data/pictures.json
    python3 tools/astra/art.py check FILE.svg SIZE   # check one drawing

Astra draws each picture as SVG text. `in` checks every reply before it
writes anything: an SVG that could run code, fetch anything, hold words,
use a colour off the palette or miss its size is refused, and so is a
diagram caption with a word its step's own text doesn't have. If anything
is listed, nothing is written.
"""

import json
import re
import sys
import zipfile
from pathlib import Path
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[2]
KIT = ROOT / "review/astra/art"
# Replies stay outside this public repository until they pass, like the
# other Astra returns.
BACK = ROOT.parent / "astra-returns/art"
SPEC = json.loads((ROOT / "data/art-kit.json").read_text())
SVG_NS = "{http://www.w3.org/2000/svg}"

# What a drawing may hold. No text of any kind, no script, no styles, no
# links out, no embedded pictures: shapes, groups and gradients only.
ELEMENTS = {"svg", "g", "path", "circle", "ellipse", "rect", "line", "polyline", "polygon",
            "defs", "linearGradient", "radialGradient", "stop", "clipPath"}
ATTRIBUTES = {
    "xmlns", "viewBox", "width", "height", "id", "d", "cx", "cy", "r", "rx", "ry", "x", "y",
    "x1", "y1", "x2", "y2", "fx", "fy", "points", "transform", "fill", "stroke", "stroke-width",
    "stroke-linecap", "stroke-linejoin", "stroke-miterlimit", "fill-rule", "clip-rule", "clip-path",
    "opacity", "fill-opacity", "stroke-opacity", "offset", "stop-color", "stop-opacity",
    "gradientUnits", "gradientTransform", "spreadMethod", "clipPathUnits",
}
COLOUR_ATTRS = {"fill", "stroke", "stop-color"}
CAPTION_WORDS = 6
# Words a caption may add to its step's text: they join, they don't claim.
JOINERS = {"a", "an", "the", "and", "then", "you", "your", "to", "for", "of", "on", "in", "at"}


def sizes():
    return {k: tuple(v) for k, v in SPEC["sizes"].items()}


def slots():
    for part in SPEC["parts"]:
        for s in part["slots"]:
            yield part, s


def check_svg(text, size):
    """Every reason this drawing can't go on the page; empty when it can."""
    w, h, cap = sizes()[size]
    palette = {v.lower() for v in SPEC["palette"].values()}
    problems = []
    if len(text.encode()) > cap:
        problems.append(f"{len(text.encode())} bytes, over the {cap} allowed for a {size}")
    if re.search(r"<!DOCTYPE|<!ENTITY|<\?xml-stylesheet", text, re.I):
        problems.append("holds a DOCTYPE, an entity or a stylesheet line")
        return problems
    try:
        root = ElementTree.fromstring(text)
    except ElementTree.ParseError as e:
        return problems + [f"isn't well-formed SVG ({e})"]
    if root.tag != SVG_NS + "svg":
        problems.append("the outer element isn't <svg> in the SVG namespace")
    if root.get("viewBox", "").split() != ["0", "0", str(w), str(h)]:
        problems.append(f"viewBox is {root.get('viewBox')!r}, not '0 0 {w} {h}'")
    ids = set()
    for el in root.iter():
        tag = el.tag.replace(SVG_NS, "")
        if tag not in ELEMENTS:
            problems.append(f"<{tag}> isn't allowed (shapes, groups and gradients only; no words)")
            continue
        if (el.text or "").strip() or (el.tail or "").strip():
            problems.append(f"<{tag}> holds text")
        for name, value in el.attrib.items():
            local = re.sub(r"^\{[^}]*\}", "", name)
            if local not in ATTRIBUTES or name.startswith("{"):
                problems.append(f"<{tag}> has the attribute {local!r}, which isn't allowed")
                continue
            v = value.strip().lower()
            if local == "id":
                ids.add(value)
            if local in COLOUR_ATTRS or local == "clip-path":
                if v.startswith("url("):
                    if not re.fullmatch(r"url\(#[\w-]+\)", v):
                        problems.append(f"<{tag}> {local}={value!r} points outside the drawing")
                elif v not in palette | {"none"} and local != "clip-path":
                    problems.append(f"<{tag}> {local}={value!r} isn't a palette colour")
    for ref in re.findall(r"url\(#([\w-]+)\)", text):
        if ref not in ids:
            problems.append(f"url(#{ref}) names nothing in the drawing")
    return problems


def step_text(step_id):
    data = json.loads((ROOT / "data/pathways.json").read_text())
    for p in data["pathways"] if isinstance(data, dict) else data:
        for s in p["steps"]:
            if s["id"] == step_id:
                return s
    raise SystemExit(f"data/art-kit.json names a step that isn't in data/pathways.json: {step_id}")


def words(text):
    return re.findall(r"[a-z0-9']+", text.lower().replace("’", "'"))


def check_caption(caption, step):
    allowed = set(words(step["headline"] + " " + step.get("line", "") + " " + step.get("text", ""))) | JOINERS
    found = words(caption)
    problems = []
    if not found:
        problems.append("the caption is empty")
    if len(found) > CAPTION_WORDS:
        problems.append(f"the caption has {len(found)} words, over {CAPTION_WORDS}")
    extra = [w for w in found if w not in allowed]
    if extra:
        problems.append(f"the caption uses words the step's text doesn't have: {', '.join(extra)}")
    if "!" in caption:
        problems.append("the caption has an exclamation mark (TONE.md)")
    return problems


def write_parts():
    if any(BACK.glob("*.md")):
        raise SystemExit("Replies are waiting in ../astra-returns/art/. Put them in (tools/astra/art.py in) or move them out first.")
    palette = "\n".join(f"| `{k}` | `{v}` |" for k, v in SPEC["palette"].items())
    for n, part in enumerate(SPEC["parts"], 1):
        out = [f"# Part {n}: {part['title']}", ""]
        if part.get("note"):
            out += [part["note"], ""]
        out += ["Reply with each drawing under its id line, exactly as shown in PROMPT.md. The palette, for every fill, stroke and stop-color:", "",
                "| Name | Colour |", "| --- | --- |", palette, ""]
        for s in part["slots"]:
            w, h, cap = sizes()[s["size"]]
            out += [f"## [{s['id']}]", ""]
            if "step" in s:
                st = step_text(s["step"])
                out += [f"A diagram for the step “{st['headline']}”, in {s['panels']} panels: ids "
                        + ", ".join(f"`[{s['id']}.{i}]`" for i in range(1, s["panels"] + 1)) + ".", "",
                        f"- The step's line: “{st.get('line', '')}”",
                        f"- The step's text: “{st.get('text', '')}”",
                        f"- Each panel: viewBox `0 0 {w} {h}`, at most {cap:,} bytes.",
                        f"- Each caption: at most {CAPTION_WORDS} words, using only words from the line or text above (plus a, an, the, and, then, you, your, to, for, of, on, in, at).",
                        f"- What to show: {s['brief']}", ""]
            else:
                out += [f"- Where it goes: {s['where']}",
                        f"- Size: viewBox `0 0 {w} {h}` ({s['size']}), at most {cap:,} bytes.",
                        f"- What to show: {s['brief']}", ""]
        (KIT / part["file"]).write_text("\n".join(out))
    print(f"wrote {len(SPEC['parts'])} parts to review/astra/art/")


def write_zip():
    refs = [
        (ROOT.parent / "images/unnamed.png", "ref/team-mockup.png"),
        (ROOT / "web/logo.png", "ref/team-logo-mark.png"),
    ]
    refs += [(p, f"ref/{p.name}") for p in sorted((BACK.parent / "art-ref").glob("*.png"))]
    target = BACK.parent / "goal-pathways-art-kit.zip"
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as z:
        for name in ["START-HERE.md", "PROMPT.md"] + [p["file"] for p in SPEC["parts"]]:
            z.write(KIT / name, name)
        for src, name in refs:
            if src.exists():
                z.write(src, name)
    print(f"wrote {target} ({target.stat().st_size // 1024} KB)")


def read_reply(text):
    """[id] lines, each followed by a ```svg block; [id caption] lines."""
    drawings, captions = {}, {}
    for m in re.finditer(r"^\[([\w.-]+)\][^\n]*\n+```(?:svg|xml)?\n(.*?)\n```", text, re.S | re.M):
        drawings[m.group(1)] = m.group(2).strip()
    for m in re.finditer(r"^\[([\w.-]+) caption\]\s*(.+)$", text, re.M):
        captions[m.group(1)] = m.group(2).strip()
    return drawings, captions


ABOUT = ("Written by tools/astra/art.py in from Astra's checked replies (T55); don't edit by hand. "
         "The core says where each picture goes; w and h are its size in CSS pixels, from data/art-kit.json.")


def put_in():
    problems, pictures, diagrams, files = [], [], [], {}
    for part in SPEC["parts"]:
        reply = BACK / part["file"]
        if not reply.exists():
            problems.append(f"{part['file']}: no reply in ../astra-returns/art/")
            continue
        drawings, captions = read_reply(reply.read_text())
        expected = set()
        for s in part["slots"]:
            if "step" in s:
                st = step_text(s["step"])
                panels = []
                for i in range(1, s["panels"] + 1):
                    pid = f"{s['id']}.{i}"
                    expected.add(pid)
                    if pid not in drawings:
                        problems.append(f"{part['file']} [{pid}]: missing")
                        continue
                    problems += [f"{part['file']} [{pid}]: {p}" for p in check_svg(drawings[pid], s["size"])]
                    cap = captions.get(pid, "")
                    problems += [f"{part['file']} [{pid} caption]: {p}" for p in check_caption(cap, st)]
                    files[f"art/{s['id']}-{i}.svg"] = drawings[pid]
                    panels.append({"file": f"art/{s['id']}-{i}.svg", "caption": cap})
                w, h = SPEC["sizes"][s["size"]][:2]
                diagrams.append({"id": s["id"], "step": s["step"], "w": w, "h": h, "panels": panels})
            else:
                expected.add(s["id"])
                if s["id"] not in drawings:
                    problems.append(f"{part['file']} [{s['id']}]: missing")
                    continue
                problems += [f"{part['file']} [{s['id']}]: {p}" for p in check_svg(drawings[s["id"]], s["size"])]
                files[f"art/{s['id']}.svg"] = drawings[s["id"]]
                w, h = SPEC["sizes"][s["size"]][:2]
                pictures.append({"id": s["id"], "file": f"art/{s['id']}.svg", "w": w, "h": h})
        for extra in sorted(set(drawings) - expected):
            problems.append(f"{part['file']} [{extra}]: no slot has this id")
    if problems:
        print("Nothing written. Fix these lines in ../astra-returns/art/ and run it again:")
        print("\n".join(f"  - {p}" for p in problems))
        return 1
    for name, text in files.items():
        (ROOT / "web" / name).parent.mkdir(parents=True, exist_ok=True)
        (ROOT / "web" / name).write_text(text + "\n")
    out = {"_about": ABOUT, "pictures": pictures, "diagrams": diagrams}
    (ROOT / "data/pictures.json").write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")
    print(f"wrote {len(files)} drawings to web/art/ and data/pictures.json")
    return 0


def main(argv):
    cmd = argv[1] if len(argv) > 1 else ""
    if cmd == "out":
        write_parts()
    elif cmd == "zip":
        write_zip()
    elif cmd == "in":
        return put_in()
    elif cmd == "check" and len(argv) == 4:
        found = check_svg(Path(argv[2]).read_text(), argv[3])
        print("\n".join(found) or "ok")
        return 1 if found else 0
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
