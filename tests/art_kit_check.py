"""The pictures kit's checker refuses what it says it refuses (T55).

Each planted drawing breaks one rule from review/astra/art/PROMPT.md and must be
refused; the good drawing must pass. Run: python3 tests/art_kit_check.py
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools/astra"))
import art as astra_art  # noqa: E402

OPEN = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 160">'
GOOD = OPEN + ('<defs><linearGradient id="g"><stop offset="0" stop-color="#7fb2ff"/>'
               '<stop offset="1" stop-color="#e8f0fd"/></linearGradient></defs>'
               '<circle cx="80" cy="80" r="40" fill="url(#g)" stroke="#0b1f4d" stroke-width="2"/></svg>')
PLANTED = {
    "a script": OPEN + '<script>alert(1)</script></svg>',
    "words": OPEN + '<text x="10" y="10">Career</text></svg>',
    "loose words in a group": OPEN + '<g>Career</g></svg>',
    "an event handler": OPEN + '<rect width="10" height="10" fill="#1559c7" onload="x()"/></svg>',
    "a link out": OPEN + '<rect width="10" height="10" fill="url(https://example.com/x)"/></svg>',
    "an embedded picture": OPEN + '<image href="x.png" width="10" height="10"/></svg>',
    "a style attribute": OPEN + '<rect width="10" height="10" style="fill:red"/></svg>',
    "a colour off the palette": OPEN + '<rect width="10" height="10" fill="#ff0000"/></svg>',
    "the wrong size": GOOD.replace("0 0 160 160", "0 0 200 160"),
    "a DOCTYPE": '<!DOCTYPE svg [<!ENTITY a "b">]>' + GOOD,
    "a gradient that isn't there": GOOD.replace('fill="url(#g)"', 'fill="url(#h)"'),
    "a foreign object": OPEN + '<foreignObject width="10" height="10"/></svg>',
    "too many bytes": GOOD.replace("</svg>", '<path d="' + "M1 1L2 2" * 1300 + '" fill="none"/></svg>'),
}
STEP = {"headline": "What's an apprenticeship?", "line": "You get paid to train on the job while you take classes.",
        "text": "An apprenticeship lets you earn money while training on the job and taking classes for a skilled career."}

failures = []
if astra_art.check_svg(GOOD, "panel"):
    failures.append(f"the good drawing was refused: {astra_art.check_svg(GOOD, 'panel')}")
for what, svg in PLANTED.items():
    if not astra_art.check_svg(svg, "panel"):
        failures.append(f"a drawing with {what} was let through")
if astra_art.check_caption("Training on the job", STEP):
    failures.append("a caption made of the step's words was refused")
for what, cap in {"a word the step doesn't have": "Get rich on the job",
                  "too many words": "Earn money while training on the job and taking classes",
                  "an exclamation mark": "Earn money!", "no words": ""}.items():
    if not astra_art.check_caption(cap, STEP):
        failures.append(f"a caption with {what} was let through")
reply = "[a]\n```svg\n" + GOOD + "\n```\n[a caption] Earn money\n"
if astra_art.read_reply(reply) != ({"a": GOOD}, {"a": "Earn money"}):
    failures.append("a reply's id line, drawing and caption weren't read")

# The drawings the app serves pass the same checks now as when they came in,
# and web/art/ holds only what pictures.json lists (T55): a drawing edited by
# hand after `art.py in` is checked again here.
ROOT = Path(__file__).resolve().parents[1]
pics = __import__("json").loads((ROOT / "data/pictures.json").read_text())
sizes = {s["id"]: s["size"] for part in astra_art.SPEC["parts"] for s in part["slots"]}
listed = set()
for pic in pics["pictures"]:
    listed.add(pic["file"])
    path = ROOT / "web" / pic["file"]
    if not path.exists():
        failures.append(f"{pic['file']} is listed but not in web/")
        continue
    failures += [f"{pic['file']}: {x}" for x in astra_art.check_svg(path.read_text(), sizes[pic["id"]])]
for g in pics["diagrams"]:
    step = astra_art.step_text(g["step"])
    for f in g["panels"]:
        listed.add(f["file"])
        path = ROOT / "web" / f["file"]
        if not path.exists():
            failures.append(f"{f['file']} is listed but not in web/")
            continue
        failures += [f"{f['file']}: {x}" for x in astra_art.check_svg(path.read_text(), sizes[g["id"]])]
        failures += [f"{f['file']} caption: {x}" for x in astra_art.check_caption(f["caption"], step)]
for f in sorted((ROOT / "web/art").glob("*")):
    if f"art/{f.name}" not in listed:
        failures.append(f"web/art/{f.name} isn't in data/pictures.json")

if failures:
    print("ART KIT CHECK FAILED\n" + "\n".join(f"  - {f}" for f in failures))
    sys.exit(1)
print(f"art kit: {len(PLANTED)} planted drawings and 4 planted captions refused, the good ones pass; "
      f"the {len(listed)} drawings in web/art/ pass")
