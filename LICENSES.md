# Licences

Every file in this repository that is not code written for it: its source, its author, its terms. The code is under the repository's licence.

## Assets

| Path | Source | Terms |
| --- | --- | --- |
| `web/art/` | drawn by `tools/art/art.py` from TikZ in this repository | this repository's licence |
| `data/embed.json` | built by `tools/embed/build.py` from minishlab/potion-base-2M (https://huggingface.co/minishlab/potion-base-2M), itself distilled from BAAI/bge-base-en-v1.5: 10,017 words, 64 whole numbers each | MIT (potion-base-2M); Sam confirms (R3.6) |
| `deck/fonts/PublicSans-wght.ttf` | Public Sans, variable weight, from google/fonts `ofl/publicsans/PublicSans[wght].ttf`, by way of the Manim kit; see `deck/fonts/SHA256SUMS` | Copyright 2015 The Public Sans Project Authors. SIL Open Font License 1.1, `deck/fonts/PublicSans-OFL.txt` |
| `deck/fonts/JetBrainsMono-wght.ttf` | JetBrains Mono, variable weight, from google/fonts `ofl/jetbrainsmono/JetBrainsMono[wght].ttf`, by way of the Manim kit; see `deck/fonts/SHA256SUMS` | Copyright 2020 The JetBrains Mono Project Authors. SIL Open Font License 1.1, `deck/fonts/JetBrainsMono-OFL.txt` |
| `deck/media/` (served as `media/`) | rendered by Manim Community 0.22.1 from `deck/scenes/` and `animations/`; the only fonts in the renders are the two above (Manim bundles no font of its own into a render); no maths, so no Computer Modern | this repository's licence; the lettering is the fonts above, under the OFL |
| `web/icons/icon-180.png`, `icon-192.png`, `icon-512.png` | drawn by Claude with Pillow from `tools/icon.py` and `data/manifest.json` (P13, R3.28) | this repository's licence |
| `sources/`, `data/sources.json` | saved copies of the 29 pages and papers in `data/library.json`, each with its URL and the date read | each entry's `licence` field: US federal works are public domain; NC pages are public record or not stated (R1.9); the papers are CC BY 3.0 IGO or public information (R2.4). Sam confirms each |

## Vendored code

| Path | Project and version | Author | Licence | Checksum |
| --- | --- | --- | --- | --- |

## Code taken from other repositories

| From | What | Licence |
| --- | --- | --- |
| Builder's Manim kit (`builder/kits/manim/`) | `tools/manim/` (scene, render, stepscene, build, manifest, mp4, geometry), `data/manim/`, `deck/fonts/`, `scripts/setup-manim.sh`, `scripts/render-audit.sh`, `requirements-manim.txt`, `SCENE-BRIEF.md`, `tests/manim/test_manim.py`, `tests/manim/fixtures/sample-flow.json` | Builder's licence; tools used to render, not shipped in the page: Manim Community (MIT), ManimPango (MIT), pycairo (LGPL-2.1-only or MPL-1.1), PyAV (BSD-3-Clause; its FFmpeg encodes with libx264, GPL), FFmpeg (LGPL/GPL). An encoder's licence covers the encoder, not the videos it writes |

A file with no licence, a likeness, a recording or any third-party picture is a worklist row in `SECOND-ORDER.md` for the person to decide, and stays out of git until they do.
