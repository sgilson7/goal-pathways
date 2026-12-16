# The pictures kit for Astra (T55)

The team's mockup has pictures everywhere: a signpost scene beside the heading, coloured tiles, hills along the foot. The app has none. This kit asks Astra to draw them as SVG, the same way the deck kits asked for words: parts go out, replies come back to `../astra-returns/art/`, and a script checks every reply before anything changes.

| File | What's in it |
| --- | --- |
| `PROMPT.md` | The prompt to paste: how to draw, what the pictures mustn't say, how to reply |
| `START-HERE.md` | The first file in the zip, for Astra |
| `part-1-welcome.md` | The signpost scene beside the questions, and the hills along the foot (2 pictures) |
| `part-2-decks.md` | A cover for each of the four decks (4 pictures) |
| `part-3-cards-and-plan.md` | An empty deck, Start here, Up next, Still need help? and the finish (5 pictures) |
| `part-4-diagrams.md` | Small diagrams for six steps, 16 panels with a caption each |
| `../astra-returns/art/` | Where Astra's four replies go, under the same file names, outside this public repository until they pass |

The parts come from `data/art-kit.json`, the one list of slots. `tools/astra/art.py out` writes them; don't edit them by hand.

## Steps

1. From the project folder, run `python3 tools/astra/art.py zip` and hand Astra `../astra-returns/goal-pathways-art-kit.zip`. It holds `START-HERE.md`, `PROMPT.md`, the four parts, the team's mockup, the logo's mark and screenshots of the app now (from `../astra-returns/art-ref/`). The zip stays outside this repository: the mockup is the team's, and the repository is public.
2. Save each reply in `../astra-returns/art/` under its part's file name, such as `../astra-returns/art/part-1-welcome.md`.
3. Run `python3 tools/astra/art.py in`. It reads all four replies and lists every drawing that holds words, a script, a link, a colour off the palette or the wrong size, and every caption with a word its step's text doesn't have. If anything's listed, nothing is written. Send the list back to Astra or fix the lines, then run it again.
4. When it passes, it writes `web/art/*.svg` and `data/pictures.json`. Then I put them on the page: the core names each picture's place in `ui()`, the page draws it, and the browser check looks at each one. That part isn't built yet; it's built when the pictures exist, so it's tried against real ones.

To check one drawing on its own: `python3 tools/astra/art.py check FILE.svg scene` (or `strip`, `cover`, `badge`, `panel`).

## Choices made for you

- **SVG, not an image generator.** A drawing in text can be checked line by line, it's sharp at any size, and it's tiny. Each picture is capped between 10 and 40 KB, and the 27 together come to under 400 KB.
- **No words in any picture.** The signpost's signs are blank, unlike the mockup's. The words stay in `data/strings.json`, where the glossary and tone checks read them.
- **A light tile in dark mode too.** Each picture sits on `#e8f0fd` in both schemes, like a printed picture, so Astra draws one version, not two.
- **Diagram captions come from the step's own words.** Every step quotes a source, so a caption can't say more than the step does. The script refuses any other word, except a few joining words (a, the, and, then, you…).
