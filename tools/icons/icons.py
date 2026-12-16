#!/usr/bin/env python3
"""The app's line icons (GP-Q34 A), as path data on a 24 x 24 grid drawn
with one stroke weight. Writes them into data/look.json under "icons", where
the core hands each one to the page by name.

    python3 tools/icons/icons.py          write data/look.json
    python3 tools/icons/icons.py --check  fail if data/look.json is out of date
"""
import json, sys
from pathlib import Path

LOOK = Path(__file__).resolve().parents[2] / "data" / "look.json"


def rect(x, y, w, h, r=2):
    return (f"M{x+r} {y}h{w-2*r}a{r} {r} 0 0 1 {r} {r}v{h-2*r}a{r} {r} 0 0 1 -{r} {r}"
            f"h-{w-2*r}a{r} {r} 0 0 1 -{r} -{r}v-{h-2*r}a{r} {r} 0 0 1 {r} -{r}z")


def circle(cx, cy, r):
    return f"M{cx-r} {cy}a{r} {r} 0 1 0 {2*r} 0a{r} {r} 0 1 0 -{2*r} 0z"


ICONS = {
    "index": [rect(3, 4, 18, 16), "M6.5 15l3.5-4 3 3 4.5-5.5"],
    "layers": ["M12 3.5l8.5 4.5-8.5 4.5L3.5 8z", "M3.5 12.5l8.5 4.5 8.5-4.5", "M3.5 16.5l8.5 4.5 8.5-4.5"],
    "grow": ["M5 20v-5M10 20v-8M15 20v-11M20 20V5"],
    "drop": ["M3 6.5l6 6 4-4 8 8", "M15 16.5h6v-6"],
    "percent": [circle(7, 7, 2.5), circle(17, 17, 2.5), "M19 5L5 19"],
    "card": [rect(3, 5, 18, 14), "M3 10h18M7 15h4"],
    "bank": ["M3 9l9-5 9 5z", "M5.5 10v8M10 10v8M14 10v8M18.5 10v8M3 20.5h18"],
    "cash": [rect(3, 6, 18, 12), circle(12, 12, 2.5), "M6.5 9.5v5M17.5 9.5v5"],
    "pie": ["M11 3.5a8.5 8.5 0 1 0 9.5 9.5H11z", "M14 3.2A8.5 8.5 0 0 1 20.8 10H14z"],
    "clock": [circle(12, 12, 8.5), "M12 7.5V12l3 2"],
    "gauge": ["M4 17.5a8 8 0 1 1 16 0", "M12 17.5l4-5"],
    "spread": [circle(6, 6, 1.6), circle(12, 6, 1.6), circle(18, 6, 1.6), circle(6, 12, 1.6), circle(12, 12, 1.6),
               circle(18, 12, 1.6), circle(6, 18, 1.6), circle(12, 18, 1.6), circle(18, 18, 1.6)],
    "scale": ["M12 4v16M7 20h10M5 7h14", "M5 7l-2.5 6h5z", "M19 7l-2.5 6h5z"],
    "jar": ["M8 3.5h8M8.5 3.5v2.5C6 7 5 9 5 11.5V18a2.5 2.5 0 0 0 2.5 2.5h9A2.5 2.5 0 0 0 19 18v-6.5C19 9 18 7 15.5 6V3.5", "M9 13.5h6"],
    "shield": ["M12 3l7.5 3v5.5c0 4.5-3 8-7.5 9.5-4.5-1.5-7.5-5-7.5-9.5V6z", "M8.5 12l2.5 2.5 4.5-5"],
    "cap": ["M2.5 9l9.5-5 9.5 5-9.5 5z", "M6.5 11.2v4.8c3 2 8 2 11 0v-4.8M21.5 9v5"],
    "form": ["M6 3h8.5L19 7.5V19a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z", "M14 3v5h5", "M8 12h8M8 16h5"],
    "help": [circle(12, 12, 8.5), circle(12, 12, 3.5), "M6 6l3.5 3.5M14.5 14.5L18 18M18 6l-3.5 3.5M9.5 14.5L6 18"],
    "list": ["M9 6h11M9 12h11M9 18h11", "M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2"],
    "letter": [rect(3, 5.5, 18, 13), "M3.5 7l8.5 6 8.5-6"],
    "search": [circle(10.5, 10.5, 6.5), "M15.5 15.5L20.5 20.5"],
    "calc": [rect(5, 3, 14, 18), "M8 7h8", "M8.5 11.5h1M11.5 11.5h1M14.5 11.5h1M8.5 15h1M11.5 15h1M14.5 15h1M8.5 18h1M11.5 18h1M14.5 18h1"],
    "compare": [rect(3, 5, 7, 14, 1.5), rect(14, 5, 7, 14, 1.5), "M10 12h4"],
    "bulb": ["M9 17.5h6M10 20.5h4", "M12 3.5a6 6 0 0 0-3.5 10.9V16h7v-1.6A6 6 0 0 0 12 3.5z"],
    "sprout": ["M12 21v-9", "M12 12c0-4 3-6.5 7.5-6.5 0 4.5-3 6.5-7.5 6.5z", "M12 14.5C12 11 9.5 9 5 9c0 3.5 2.5 5.5 7 5.5z"],
    "gift": [rect(4, 9, 16, 11, 1.5), "M3 9h18M12 9v11", "M12 9c-1.5-3.5-6-4-6-1.5S10.5 9 12 9zM12 9c1.5-3.5 6-4 6-1.5S13.5 9 12 9z"],
    "warning": ["M12 4l9 15.5H3z", "M12 10v4.5M12 17v.5"],
    "wallet": ["M4 7.5h15a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 18V6A1.5 1.5 0 0 1 5 4.5h11", circle(16.5, 13.5, 1.2)],
    "report": ["M6 3h12a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z", "M8 8h8M8 12h8M8 16h4"],
    "repeat": ["M4 11a7 7 0 0 1 12-4.9L19 9", "M19 4v5h-5", "M20 13a7 7 0 0 1-12 4.9L5 15", "M5 20v-5h5"],
    "id": [rect(3, 5, 18, 14), circle(8.5, 11, 2), "M5.5 16c.6-1.5 1.7-2.2 3-2.2s2.4.7 3 2.2M14 10h4M14 13.5h3"],
    "calendar": [rect(3.5, 5, 17, 15.5), "M3.5 10h17M8 3v4M16 3v4"],
    "badge": [circle(12, 9, 5.5), "M8.5 13.5L7 21l5-2.5 5 2.5-1.5-7.5"],
    "coin": [circle(12, 12, 8.5), "M14.5 9c-.5-1-1.4-1.5-2.5-1.5-1.5 0-2.5.8-2.5 2s1 1.7 2.5 2 2.5.8 2.5 2-1 2-2.5 2c-1.2 0-2.1-.5-2.6-1.5M12 6v1.5M12 16.5V18"],
    "person": [circle(12, 7.5, 3.5), "M5 20.5c.8-3.8 3.6-6 7-6s6.2 2.2 7 6"],
    # P46: the ZIP code and goals questions, after the team's mockup.
    "pin": ["M12 21s-6.5-5.6-6.5-11a6.5 6.5 0 0 1 13 0c0 5.4-6.5 11-6.5 11z", circle(12, 10, 2.5)],
    "target": [circle(12, 12, 8.5), circle(12, 12, 4.5), circle(12, 12, 0.75)],
    "wrench": ["M14.5 4.5a4.5 4.5 0 0 0 5 5.9l-9.4 9.4a2.1 2.1 0 0 1-3-3l9.4-9.4a4.5 4.5 0 0 1-2-2.9z"],
    "job": [rect(3, 7, 18, 13), "M9 7V5.2c0-.7.5-1.2 1.2-1.2h3.6c.7 0 1.2.5 1.2 1.2V7M3 12.5h18"],
    "people": [circle(9, 8, 3), "M3.5 19c.6-3 2.7-5 5.5-5s4.9 2 5.5 5", circle(17, 9, 2.5), "M15.5 14.2c2.4.2 4.2 1.9 4.8 4.8"],
    "pen": ["M6 3h9l4 4v6", "M4 5a2 2 0 0 1 2-2M4 5v14a2 2 0 0 0 2 2h5", "M14.5 20.5l1-3.5 4.5-4.5 2.5 2.5-4.5 4.5z", "M8 9h6M8 13h4"],
    "shop": ["M4.5 10.5v9.5h15v-9.5", "M3 10.5l2-6h14l2 6z", "M10 20v-5h4v5"],
    "book": ["M12 6.5C10 5 7 4.5 4 5v13.5c3-.5 6 0 8 1.5 2-1.5 5-2 8-1.5V5c-3-.5-6 0-8 1.5z", "M12 6.5V20"],
    "flag": ["M5 21V4", "M5 4h11l-2 4 2 4H5"],
    "next": ["M4 12h14", "M13 6l6 6-6 6"],
    "later": [rect(3.5, 5, 17, 15.5), "M3.5 10h17M8 3v4M16 3v4", "M12 13v3.5l2 1.5"],
    "check": ["M5 12.5l4.5 4.5L19 7.5"],
    "cross": ["M6 6l12 12M18 6L6 18"],
    "more": ["M9 6l6 6-6 6"],
    "less": ["M6 15l6-6 6 6"],
}


def main(argv):
    look = json.loads(LOOK.read_text())
    want = dict(look, icons=ICONS)
    text = json.dumps(want, ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in argv:
        if LOOK.read_text() != text:
            print("FAIL data/look.json's icons are out of date: run python3 tools/icons/icons.py")
            return 1
        print(f"icons: {len(ICONS)} in data/look.json")
        return 0
    LOOK.write_text(text)
    print(f"wrote {len(ICONS)} icons to data/look.json")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
