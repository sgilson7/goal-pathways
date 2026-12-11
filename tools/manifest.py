"""Write and check the web app manifest (P13, the mobile kit's M3). Standard library only.

    python3 tools/manifest.py dist     write dist/manifest.webmanifest (scripts/build.sh)
    python3 tools/manifest.py --check  check the icons and the page's links, write nothing

The name and description come from data/strings.json (app.title, app.tagline)
and the rest from data/manifest.json, so each has one home. It fails when an
icon is missing, is not a PNG of the size the data gives, or has an alpha
channel (iOS fills a transparent corner with black), and when web/index.html
does not link the manifest and the apple-touch icon the data names.
"""

import json
import pathlib
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
PNG = b"\x89PNG\r\n\x1a\n"
# PNG colour types without alpha: greyscale, truecolour, indexed. An indexed
# PNG can still carry transparency in a tRNS chunk, which is checked too.
OPAQUE = {0, 2, 3}


def problems_with(icon):
    path = ROOT / "web" / icon["src"]
    if not path.is_file():
        return [f"{icon['src']} is missing (draw it: .venv-manim/bin/python tools/icon.py)"]
    b = path.read_bytes()
    if not b.startswith(PNG) or b[12:16] != b"IHDR":
        return [f"{icon['src']} is not a PNG"]
    w, h, _depth, colour = struct.unpack(">IIBB", b[16:26])
    found = []
    if (w, h) != (icon["px"], icon["px"]):
        found.append(f"{icon['src']} is {w}x{h}, the data says {icon['px']}x{icon['px']}")
    if colour not in OPAQUE or b"tRNS" in b:
        found.append(f"{icon['src']} can be transparent; iOS fills a transparent corner with black")
    return found


def check():
    spec = json.loads((ROOT / "data" / "manifest.json").read_text())
    found = [p for icon in spec["icons"] for p in problems_with(icon)]
    if spec["apple_touch"] not in {i["src"] for i in spec["icons"]}:
        found.append(f"apple_touch {spec['apple_touch']} is not one of the icons")
    page = (ROOT / "web" / "index.html").read_text()
    for link in ('<link rel="manifest" href="manifest.webmanifest">',
                 f'<link rel="apple-touch-icon" href="{spec["apple_touch"]}">'):
        if link not in page:
            found.append(f"web/index.html does not have {link}")
    return spec, found


def manifest(spec):
    strings = json.loads((ROOT / "data" / "strings.json").read_text())
    return {
        "name": strings["app.title"],
        "short_name": strings["app.title"],
        "description": strings["app.tagline"],
        "start_url": "./index.html",
        "scope": "./",
        "display": spec["display"],
        "background_color": spec["colours"]["background"],
        "theme_color": spec["colours"]["theme"],
        "icons": [{"src": i["src"], "sizes": f"{i['px']}x{i['px']}", "type": "image/png", "purpose": "any"}
                  for i in spec["icons"]],
    }


def main():
    spec, found = check()
    if found:
        for f in found:
            print("manifest: " + f, file=sys.stderr)
        sys.exit(1)
    if sys.argv[1:] == ["--check"]:
        print(f"manifest: {len(spec['icons'])} icons opaque and the size the data gives; the page links them")
        return
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = pathlib.Path(sys.argv[1]) / "manifest.webmanifest"
    out.write_text(json.dumps(manifest(spec), indent=2, ensure_ascii=False) + "\n")
    print(f"manifest: wrote {out}")


if __name__ == "__main__":
    main()
