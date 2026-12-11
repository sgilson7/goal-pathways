"""Draw the home-screen icons (P13, the mobile kit's M3) from data/manifest.json.

Run with the Manim environment's Python, which has Pillow:

    .venv-manim/bin/python tools/icon.py

The icon is a pathway card: a white card outlined in plum on the page's cream,
with three amber steps joined by a plum line, rising to a flag, the way the
path draws numbered steps toward a goal. It is opaque (iOS fills a transparent corner with black) and keeps its
drawing inside the middle 80%, so a launcher that crops to a circle or a
rounded square cuts only cream. Colours and sizes come from data/manifest.json;
tools/manifest.py checks the files at build time without Pillow.
"""

import json
import pathlib

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parents[1]
SPEC = json.loads((ROOT / "data" / "manifest.json").read_text())
OUT = ROOT / "web" / "icons"
SUPER = 4  # drawn at four times the size, then scaled down for smooth edges


def hex_rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i : i + 2], 16) for i in (0, 2, 4))


def draw(size):
    c = SPEC["colours"]
    s = size * SUPER
    img = Image.new("RGB", (s, s), hex_rgb(c["background"]))
    d = ImageDraw.Draw(img)
    u = s / 100  # one unit is a hundredth of the icon
    ink = hex_rgb(c["ink"])
    # The card, inside the middle 80% (10 to 90).
    d.rounded_rectangle([22 * u, 14 * u, 78 * u, 86 * u], radius=9 * u, fill=hex_rgb(c["card"]), outline=ink,
                        width=round(3.2 * u))
    # The path: three steps rising to a flag, joined by a line, like the
    # numbered steps on the path.
    steps = [(36 * u, 72 * u), (50 * u, 54 * u), (64 * u, 38 * u)]
    d.line(steps, fill=ink, width=round(3.2 * u), joint="curve")
    r = 7 * u
    for x, y in steps:
        d.ellipse([x - r, y - r, x + r, y + r], fill=hex_rgb(c["step"]), outline=ink, width=round(2.6 * u))
    # The flag over the last step: a pole and a pennant.
    top = steps[-1]
    d.line([(top[0], top[1] - r), (top[0], 20 * u)], fill=ink, width=round(3 * u))
    d.polygon([(top[0], 20 * u), (top[0] + 12 * u, 24.5 * u), (top[0], 29 * u)], fill=hex_rgb(c["step"]), outline=ink,
              width=round(2.2 * u))
    return img.resize((size, size), Image.LANCZOS)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for icon in SPEC["icons"]:
        path = ROOT / "web" / icon["src"]
        draw(icon["px"]).save(path, optimize=True)
        print(f"wrote {path.relative_to(ROOT)} ({path.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
