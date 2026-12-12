# Second-order notebook

Stage 6, kept by the agent as the work happens, not afterwards. `B3 Build in self-questioning`.

The code and tests are the work; this file is the record about the work. It is where a decision the agent made alone, an assumption that turned out wrong, or something only the person can do becomes visible to the person. With the plan approved in advance, it is the main place those decisions surface before the person uses the tool. [`docs/procedure.md`](https://github.com/sgilson7/builder-setting/blob/main/docs/procedure.md#the-second-order-notebook) says why.

One row per assumption, surprise or open item. **Kind** is *divergence* (what was assumed, what turned out to be true, what changed), *finding*, or *worklist* (the person's to do). Number rows by round (R1.1, R1.2, then R2.1 after the first triage) so a later round does not renumber an earlier one. **Rule** is the rule the row produced for later sessions, and where it now lives (`CLAUDE.md`, a test, `tests/breaks.json`), or blank. **Status** is *done*, *open*, or *person*; every *person* row is named in `HANDOFF.md`. `scripts/notebook_check.py` checks the form of each row and that the notebook is not empty once `PLAN.md` holds a decision, not what the rows say.

| # | Kind | Assumed or found | What is true | What changed | Rule | Status |
| --- | --- | --- | --- | --- | --- | --- |
| R1.1 | finding | The team is educators in Track III(b), like the other two tools (Sam's default). | Track III(b) is for a tool "to manage some aspect of their classrooms (teaching, communication, efficiency)" (`refs/criteria/TRACK-III.md:30-33`). An app that plans a user's money, job and school goals fits Track II's "phone apps, websites" (`TRACK-II.md:47-51`) more plainly, and the email's voice doesn't say who wrote it. | Asked as GP-Q1. Sam answered B, Track II (T6). How much I build is now GP-Q26. | `CLAUDE.md`, Rules agreed | person |
| R1.2 | worklist | Registration is open through December 18, 2026 (`CYCLE-2027.md:4`). | Whether the team is registered isn't known, and I contact no one. | GP-Q2: Sam answered B, registered (T7). | | done |
| R1.3 | finding | Cyber Academy lends an accuracy pass I could port. | It's a plan row (`si-challenge-lesson/PLAN.md:10`); no `accuracy*` file exists in that project on 2026-12-11. | The library takes the row shape (claim, source, date, quote) and `scripts/library_check.py` takes the crosswalk's quote check. Nothing to port from the pass itself. | `PLAN.md` P2 | done |
| R1.4 | finding | M.A.T.H. Happens records the kits it copied in its change table. | Its `BUILDER-SPEC.md` change table is empty, though the privacy and mobile kits changed D4 and D7 there. | This project fills its table when a kit comes in (P9). Proposal for Builder: `journal_check.py` could fail a *use* kit row that changes a default when the change table has no row for it. | `PLAN.md` P9 | person |
| R1.5 | divergence | `tools/digest.py ../../MathHappens/math-happens` reached the project. | The path was wrong (two levels up from `GoalPathways/`, not one), and digest.py wrote a digest of a folder that doesn't exist ("not deployed", "Core modules: none") without an error. I caught it from the 593-byte file and wrote it again with absolute paths. | Proposal for Builder: digest.py refuses a folder that doesn't exist or has no `BRIEF.md`. | | person |
| R1.6 | finding | A digest has room for "What to copy". | digest.py's own sections (the quoted description, every journal entry's first line) took about half of M.A.T.H. Happens' 6,000-character page, so its "What to copy" was cut three times to fit. | Trimmed the generated parts. Proposal for Builder: digest.py caps its generated sections so "What to copy" keeps at least half the page. | | person |
| R1.7 | finding | The project was ready for the browser check. | It had no `.venv`, so check.sh's step 9 had no Playwright. | Ran the project's own `scripts/setup.sh` (2026-12-11). | | done |
| R1.8 | finding | Mockups could be screenshotted with this project's Playwright. | It wasn't installed yet when I drew them, so I used M.A.T.H. Happens' `.venv` Python, read-only, to render the SVGs for a look. Nothing in that project changed. | Later pictures use this project's `.venv`. | | done |
| R1.9 | worklist | The library is read by me from federal pages. | Reading a page is a network step on my side (the app makes none), and federal pages are generally public domain, which is Sam's to confirm before copies sit in `sources/`. | GP-Q17. | | person |
| R1.10 | divergence | The intake takes any age. | Sam's default users are 14-18, but a younger sibling or an adult may open it. I chose to accept whole ages 13 to 120 and refuse under 13 with a next step, because the pathways and sources are written for teenagers and up. | `PLAN.md` P3; GP-Q4 can change it. | `PLAN.md` P3 | open |
| R1.11 | worklist | The glossary's terms and the money-promise phrases are mine. | They're lists a reader will see, or that decide what a reader sees (rule 12). | Sam reads both before P1 holds them (`PLAN.md` P1). | | person |
| R1.12 | worklist | The mockups' words are drafts. | Every word in the four mockups and the run animation is mine; none is in `data/` yet. | They're for Sam and the team to react to; strings for `data/` will be listed below as they're written. | | open |
| R2.1 | finding | ETFs can be taught as "safe" (T2). | Any ETF can lose value, and your rules say "never a promise"; TONE.md's lint will ban "risk-free". Broad index ETFs are diversified and low-cost, which isn't the same as safe. | GP-Q20: Sam chose B (T12): a few broad index ETFs are named as examples, under R2.7's safeguards. "safe" is still never said of an investment. | `CLAUDE.md` GP-7 | done |
| R2.2 | finding | "a RAG embedding service" (T3) can be a service. | A service is a server, and what users type would leave the device (GP-13). Embeddings themselves can run on the device: a word-vector table, quantized to whole numbers offline, lets the core compare meanings in integers. | GP-Q22: Sam chose A, a static embedding model in the core beside the word match, both scored on the blind set. | `CLAUDE.md` GP-Q22 | done |
| R2.3 | finding | Every animatable element can be a Manim clip (T5). | A clip is rendered before anyone uses the app, so it can show only what's fixed in data. Cyber Academy rendered 215 clips (25 MB) for every fixed item and drew live only what came from the student (its R1.33). Here, the combined path's order and the ranked passages come from the user. | GP-Q24 default follows Cyber Academy. Its lessons come with it: clips live in `media/`, not `web/` (its R1.30); fetch each clip whole into a blob (R1.31); build the page to match full-frame mockups (R1.28). Sam chose GP-Q24 A. | `CLAUDE.md` GP-Q24 | done |
| R2.4 | worklist | Publicly available scholarly works can ship in the app (T1, T4). | "Publicly available" isn't a licence. A work can ship, in full, in the viewer only if it's public domain (US government research, for example) or openly licensed (CC BY, CC0). Each licence goes in `LICENSES.md` (D14) and is Sam's to confirm, as is the embedding table's. | GP-Q18. | | person |
| R2.5 | finding | Manim can run here. | Manim isn't installed. FFmpeg, LaTeX and dvisvgm are; the project's `.venv` is Python 3.15, and the kit wants 3.11 to 3.14, so the renderer would get its own Python 3.14 environment. | Measured 2026-12-11 with `command -v`. | | open |
| R2.6 | divergence | The first slice was steps P1 to P8 at a day or two. | T1-T5 add a viewer, passage retrieval with embeddings, research papers with licence checks, and about 150 clips. On the defaults that's closer to a week. | Sam chose GP-Q25 A: all of it at small scale, about a week. | `PLAN.md` | done |
| R2.7 | divergence | No investment is ever named (Sam's rule, GP-7). | Sam chose GP-Q20 B, naming a few broad index ETFs as examples, which changes the rule. I read the change narrowly, to keep it general advice and not a pick. The examples are the same for every user and never chosen from a user's answers. They're never ranked, called best or called safe. Each sits beside its source and the line that any investment can lose value. Under 18, they're reached through a custodial account an adult opens. | GP-7 rewritten in `CLAUDE.md`. Which funds are named is a list a reader sees (rule 12), so Sam picks it; until then the step shows the kind, not names. Sam named Vanguard and Charles Schwab (T14); GP-Q27 asks what that means. A core test: the same examples for any two sets of answers. | `CLAUDE.md` GP-7 | person |
| R2.8 | worklist | Sam may build the app for a Track II youth team (GP-Q26 A). | Track II says "Teams build a solution" (`TRACK-II.md:47`). Whether a tool built by an adult outside the team counts is for Sam and the team's Supervising Adult. | Sam confirms with the Supervising Adult before the team submits. The journal records which choices were the team's. | `CLAUDE.md` GP-Q26 | person |
| R2.9 | finding | Investing gets about half the library and topics (GP-Q21 A's text). | Sam's note: investing should be "equally balanced with the rest". | Four decks; the library's entries and the chat's topics split evenly across them, within one entry of each other. A core test counts them. | `PLAN.md` P2, P6 | open |
| R2.10 | finding | The build could start right after round 2's answers. | `python3 tools/tokens.py --print` showed this session's context peaked at 274k, past the 200k mark where rule 21 says to rewrite `STATE.md`, commit and ask for `/compact`. | Recorded round 2, rewrote `PLAN.md` and `STATE.md`, committed, and asked Sam to type `/compact` before P1. | `CLAUDE.md` rule 21 | done |
| R3.1 | finding | Federal pages can be read the same way. | investor.gov refuses a headless browser but serves plain curl; DOL refuses curl but serves a headless browser; studentaid.gov fails over HTTP/2 and times out. BLS, FTC and congress.gov (CRS) refuse automated readers outright, as do apprenticeship.gov (403) and CareerOneStop (a challenge page). | `tools/library/fetch.py` has `--curl`, `--pdf` and `--disable-http2`. Sites that refuse automated readers were left out, not worked around: no BLS, FTC, CRS, studentaid.gov, apprenticeship.gov or CareerOneStop page is in the library. The SBA's "10 steps" page is gone; "Plan your business" stands in. | `data/library.json` | done |
| R3.2 | divergence | The page passes the state through every call, as the template does. | Parsing 29 sources, their passages and a 3.5 MB embedding table on every keystroke is too slow. | The shim holds an `App` handle (`new`, `ui`, `act`); the core parses the data once. The shim still decides nothing. | `crates/shim/src/lib.rs` | done |
| R3.3 | worklist | The zip-to-state table is right. | `data/zip3.json`'s ranges are written from memory, not from a USPS file; NC (270-289) is checked by a test, the rest are not. | Its `_about` says so. Sam or the team checks it against a USPS list before deploy. | `data/zip3.json` | person |
| R3.4 | finding | The saves kit's sample save came from a run of the app. | No app existed yet to write one. | `tests/saves/v1.json` is written by hand in `save.rs`'s `store()` form; `old_saves.rs` reads it. | `tests/saves/` | done |
| R3.5 | divergence | Sources live as files the page reads one by one. | One fetch per source is 29 requests at start. | Each source is kept twice: the raw read (`sources/raw/`) and the cut copy (`sources/ID.txt`); `tools/library/cut.py` writes the cut copies and `data/sources.json`, the one file the page reads. `library_check.py --check` fails when they're out of step. | `scripts/library_check.py` (check.sh step 3) | done |
| R3.6 | worklist | The embedding model can live in the repository. | The model download is 8 MB of float weights; only the integer table built from it ships. | `data/embed.json` is built by `tools/embed/build.py` from minishlab/potion-base-2M (MIT), kept outside the repository; its source and licence are in `LICENSES.md`. Sam confirms the licence (T16). | `LICENSES.md` | person |
| R3.7 | finding | The kit's `store.js` fits as copied. | It has no way to forget a save and always writes JSON files, while the plan file is text. | `web/save/store.js` adds `forget()` and takes the file's type from the core; both marked in the file. | `web/save/store.js` | done |
| R3.8 | finding | Every clip's words show beside it from the start. | No clip is rendered yet (P12), and the words alone read as stray text ("The card arrives: ..."). | The core offers a clip only once its file exists; a test holds it. | `crates/core/tests/app.rs` | done |
| R3.9 | finding | The plan file and the screen share the helper rule. | The plan file checked `age < 18` itself, a second home for the rule; the planted break missed it. | Both call `pathways::shows_helper`; a test and a break row hold the file's copy. | `tests/breaks.json` | done |
| R3.10 | finding | The blind set's scores, first run (88 requests, written by a subagent with no tools). | Topic first: word match 66, embeddings 60, both 68 of 88; in the top three, 79, 78 and 82. A passage from the topic's own sources first: 48, 39 and 45. | Shown on About from the core. Not tuned to the set (GP-12). | `MEASUREMENTS.md` | open |
| R3.11 | worklist | The Criteria tab's evidence is enough. | Relevance, the narrative and media are the team's to write; the tab says so in each row's gap. | The rubric lines quote `TRACK-II.md:103-150`; P14 ports the crosswalk check. | `data/criteria.json` | person |
| R3.12 | finding | Every reply the side chat gives answers the question. | A question with no topic still gets the closest of 696 passages, however weak: "what pizza should I order" quotes a child-labor fact sheet that shares only "order" (word match 4153, closeness 32). The passage is a list item, so the quote starts mid-sentence. | Shown in the journal's retrieval animation. Not fixed: a floor for passage-only replies, and keeping list items with their lead-in, both need checking against the blind set first. | `crates/core/src/chat.rs`, `tools/library/cut.py` | open |
| R3.13 | finding | `notebook_check.py` and `journal_check.py` read every notebook row. | A blank line between R2.10 and R3.1 split the table, and both checks read only the first part: 22 rows, not 34, with no warning. Found when the journal cited R3 rows. | The blank line is gone and both checks now read 34 rows. A proposal for Builder, for Sam: fail on a line that starts like a row but sits outside the table. | `SECOND-ORDER.md` | open |
| R3.14 | divergence | P2: the mockups are redrawn as full frames before the page is built. | The page was built first, to a look of its own (grey and white, long cards, raw scores); set beside the agreed mockups it differed in palette, the card, the chat and the viewer. | The page now follows the mockups: their palette, numbered steps, Keep and Skip under the card (pinned on a phone), deck tabs, "Try asking", the lose line beside investing quotes, the highlighted passage labelled. The mockups' teal is darkened for text (2.8:1 to 5.4:1). The full frames become the clips' stills in P12. The journal's against entry sets each pair side by side. | `web/style.css`, `crates/core/src/api.rs` | done |
| R3.15 | finding | `data/embed.json` is in step with the data. | It was built before the last strings, about and pathway words were written: 102 of the data's words had no vector, and nothing checked. Rebuilt (10,017 words). The blind set moved a little in the top three: embeddings 78 to 79, both 82 to 83; a passage from the topic's own sources first, both 45 to 46. Topic first is unchanged (66, 60, 68). | A core test now fails when a word in the data has no vector, with a break row. `MEASUREMENTS.md` has the new scores. | `crates/core/tests/app.rs` | done |
| R3.16 | finding | A clip can be fetched when it plays, from the page's own address, without telling anyone anything. | Fetching a clip only when it plays tells the server which card or topic someone is on: `media/topic-index-funds/...` right after a question names what the question was about. The browser check's no-request-after-ready test caught it. | The page now loads every clip in its scheme, 108 files and about 2.8 MB, at start-up, before it says it is ready, so every visitor's requests are the same. A browser check requires all 108 and a break proves it can fail. `interactions.py` now skips `blob:` reads of clips already in memory, as `check.py`'s same-origin rule already did; nothing else is skipped. Sam: this is a privacy check I changed, and it costs about 2.8 MB more on a first visit. | `web/app.js` `preload`, `tests/browser/interactions.py` | person |
| R3.17 | divergence | P12: clips render at the kit's sizes (twice the scene's pixels, 50 frames a second), each a scene of 4 to 7 steps (`SCENE-BRIEF.md`). | At those sizes one scheme's clips came to 7.1 MB, too much to load at start (R3.16). The page plays each clip once, as one moment, so a clip is one step. | Clips are 640 by 360 at 25 frames a second: 2.8 MB for one scheme, 5.5 MB for both. Every clip is one step. The kit's tests that count frames were worked out again for 25 frames a second. | `data/manim/theme.json` `render` | done |
| R3.18 | divergence | The explainer clips draw ideas, with no numbers. | Two need numbers to make their point. The numbers come from the core (`crates/core/src/explain.rs`, written out by `cargo run --example figures`), from worked examples in the cited sources: the SEC's fee example (`sources/inv-fees.txt`, $100,000 growing 4% a year for 20 years: about $208,000, $198,000 and $179,000 with fees of 0.25%, 0.50% and 1.00%; the core gets the same three). Compound interest uses that example's 4% on $1,000, and the budget uses the 50/30/20 rule (`sources/mon-budget.txt`) on $1,000. The two $1,000 starts are my choice. | A core test checks the SEC's three ends by hand; another fails when a scene file no longer holds what the core gives. Sam: check the two $1,000 starts and the labels drawn in the pictures (strings below). | `crates/core/src/explain.rs`, `crates/core/tests/app.rs` | person |
| R3.19 | divergence | Explainer clips play over the screen like the others. | An explainer belongs beside the step it explains, and the page redraws on every action. An old line played every clip on the page at every redraw, so explainers would restart constantly. | Explainers sit beside their steps on the path (not on the card), and the search explainer sits in About's first section. Each plays when pressed by tap, click, Enter or Space. The autoplay line is gone. A browser check requires an explainer to wait until pressed, and a break proves it. | `web/app.js` `clipBox`, `crates/core/src/api.rs` `step_item` | done |
| R3.20 | finding | The over-the-screen clip can sit at the bottom. | At the bottom it covered Keep and Skip, which are pinned there on a phone, and it caught the swipe, so a swipe right did nothing (the browser check caught it). | It now sits at the top and lets every tap through. Under reduced motion it shows the clip's final frame until the next action, which is what GP-Q24 A asks for, but it stays on screen until then. Open: whether it should go sooner. | `web/style.css` `#clip` | open |
| R3.21 | divergence | The Manim kit is copied as its README lists. | The page plays its own clips (`web/app.js`), so the kit's player, theme.css writer, deck, site, publisher and page check aren't copied, and their 4 tests are left out (25 of the kit's 29 run). The scenes are written from `data/clips.json` by `tools/manim/clips.py` from 11 templates in `animations/`, not by hand. The copy lint reads every JSON file under `data/`, so the kit's `about` notes became `_about`. Copying kept the kit's read-only file modes, which had to be made writable. | `tools/manim/clips.py --check` runs in check step 6 and the quick check's new `clips` step. | `tools/manim/clips.py`, `tests/tags.toml` | done |
| R3.22 | finding | `scripts/break_tests.py` proves every test. | It ran only cargo tests, but the Manim kit's tests are Python and the clip checks are in the browser. | A row may now name a command in `run`. 36 breaks, all caught, including six Python or browser ones. A proposal for Builder, for Sam: ship `run` in the template's `break_tests.py`, since kits bring tests that aren't cargo tests. | `scripts/break_tests.py` | person |
| R3.23 | finding | A card's clip belongs in the card panel as well as over the screen. | Once the clips were rendered, the card panel drew its own clip at its foot: a picture of the card inside the card, under the card's real steps. | The card's clip now plays only over the screen as the card arrives. The card test checks it, and a break proves it. | `crates/core/src/api.rs` `deck_panels` | done |
| R3.24 | finding | P13 adds the mobile kit's manifest and tablet pass; the phone layout was done. | GP-Q16 A agreed "the chat as a panel that slides up on a phone", but on a phone the side chat sat under the deck, a long scroll below Keep and Skip. | Built in P13: on a screen narrower than 900 CSS pixels the side chat is a sheet at the foot of the screen. Closed, only its button shows, above Keep and Skip; open, it rises to 85% of the screen, its Close button pinned at its top. The core holds whether it's open (`chat.toggle`). Asking opens it. Changing screens or viewing a source closes it, so what was asked for is in view (my choice; the open sheet covered the path in the iPhone pass). Two new strings, at the foot. | `crates/core/src/api.rs` `chat_panel`, `web/style.css`, core test `the_side_chat_is_a_sheet_that_opens_and_closes`, browser checks in webkit-iphone | done |
| R3.25 | finding | The first load is about 6.5 MB and fine on a phone. | Measured on Chromium with an iPhone screen and DevTools' presets (`tests/browser/measure_load.py`): 7.65 MB in 129 requests as served plain, 4.73 MB with text gzipped as GitHub Pages serves it. Before P13 nothing was drawn until every clip had loaded: 48 s on Fast 3G and 9.5 s on Fast 4G (31.6 s and 7.0 s gzipped). Now the page draws first and the clips load after. With gzip, first paint is 14.4 s on Fast 3G and 3.0 s on Fast 4G, and ready (every clip held) 32.0 s and 7.0 s. The embedding table, `data/embed.json` (3.7 MB, 1.6 MB gzipped), is most of what comes before first paint, and only the side chat uses it. | Open: load the table after the first draw (the core builds its passage index from it at start, so this is a core change: the chat waits until it arrives), or store it more compactly (the blind set must be scored again). The page shows nothing while it loads, since a loading line would be a string in the HTML, not in data. A real phone on a real network is a person's check. | `MEASUREMENTS.md`, `web/app.js` `main` | open |
| R3.26 | divergence | The mobile kit's M2 and M3 are taken as written. | M3's manifest has `display: fullscreen` and a fullscreen button; this is a tool someone reads, not a game, so the manifest says `standalone`, which keeps the phone's status bar, and there's no fullscreen button or "Add to Home Screen" line. M2 gives the play area `touch-action: none`; the card keeps `pan-y`, so a long card still scrolls under a finger and only a sideways drag swipes. M1's hold and tap modes are for games with held controls and aren't used. | The touch floor (44 CSS pixels) is in `data/look.json`, and a core test keeps it equal to the stylesheet's `--touch`. A cancelled finger (the browser took it to scroll) now puts the card back without swiping, and a refused pointer capture no longer throws. | `data/manifest.json`, `web/style.css`, `web/app.js` `swipeable` | done |
| R3.27 | finding | The browser check's engines stay Chromium, Firefox and WebKit. | The mobile kit adds a tablet engine; GP-Q16 A is phones and Chromebooks. | The default engines are now five: the three desktop engines, `webkit-iphone` and `webkit-ipad` (iPad Pro 11 landscape). The iPad is wide enough for the side column, so the two touch engines check both layouts. The iPhone and iPad passes add about 23 s to `check.sh` (57 s with three engines, 80 s with five, on this laptop). | `tests/browser/check.py`, `BUILDER-SPEC.md` change table | done |
| R3.28 | finding | The home-screen icon is the person's to choose. | The manifest needs an icon, and none was drawn. | I drew one (`tools/icon.py`, Pillow): a white card outlined in plum on the page's cream, three amber steps rising to a flag, opaque, kept inside the middle 80% for launchers that crop. Sam or the team should look at it and say if it should change. The manifest is named "Goal Pathways", the working name (GP-Q11 A); nothing is published. | `web/icons/`, `data/manifest.json`, `LICENSES.md` | person |
| R3.29 | finding | The boundary scan reads every file under `web/` as text. | The home-screen icons are PNGs under `web/icons/`, and the scan stopped on the first one ("stream did not contain valid UTF-8"). | The scan now leaves out `.png` files, and a new test, `page_images_are_images`, fails on any `.png` under `web/` that doesn't start with the PNG signature, so no script can hide under an image's name; a break proves it. A proposal for Builder, for Sam: the template's `web_files` meets the same wall as soon as a kit puts an image in `web/` (the mobile kit's icons do). | `crates/core/tests/boundary.rs` | person |
| R3.30 | divergence | Nothing is deployed until the drafts are read and the name is chosen (GP-Q17 A, GP-Q11 A, "Do not publish"). | Sam asked to publish, then said "deploy now override that" (T17). | Recorded as a new PERMISSIONS line in `BRIEF.md` and a rule in `CLAUDE.md`. The deployed page keeps every draft marked as a draft. `.claude/settings.json` still blocks `git push`, `gh repo create` and `scripts/publish.sh` for me, so Sam runs them, and the repository, which GitHub Pages serves free only when public, makes every project file public (the notebook, the handoff, the measurements; no one on the team is named, and no address or email is in a tracked file). Sam created the repository, pushed `main` and ran `scripts/publish.sh` (after setting this repository's git name and email, which the publish commit needed). Live at https://sgilson7.github.io/goal-pathways/ from e705690 (build 14050bd86021); the browser check against the live address passes in all five engines. | `BRIEF.md` Autonomy, `CLAUDE.md`, the journal's Live now | done |
| R3.31 | finding | The browser check gives the same answer at the root of an origin and under a folder. | Against the live address it failed "every clip loads at start" in all five engines while loading 108 of 108: it compared paths from the origin's root, and GitHub Pages serves the site under `/goal-pathways/`. | It now compares paths relative to the page. The live check passes, the local check passes, and the break is still caught. The fix is after e705690, so it isn't in the deployed build; it changes only the check. | `tests/browser/interactions.py` | done |
| R4.1 | divergence | GP-Q30 A and GP-Q31 A: a paragraph per step, and a simpler one, flipped by a switch or the chat. | Sam set the paragraph drafts aside the same day (T23); GP-Q33 A replaced them: each step has a headline (6 words at most) and a line (15 at most) on the plan, and More opens today's full text. The chat's "simpler" and "more detail" close or open every More. | Built GP-Q33 A in place of the paragraph drafts (P17, P18). | rule: `pathways::short_problems` (load refuses a step over the caps), tests in `crates/core/tests/app.rs` | done |
| R4.2 | finding | The round-3 intake counted 75 steps to write paragraphs for. | 75 counts a step once per card it's on; there are 49 different steps. Every copy of a step (in pathways.json and topics.json) carries the same headline, line and icon, held by the existing test that shared steps match. | The agreed entry was corrected to 49. | `a_step_shared_by_two_pathways_has_the_same_words_in_both` | done |
| R4.3 | worklist | The 98 headlines and lines, and the 48 line icons, are the agent's drafts. | Shortened from each step's text in `data/pathways.json`; facts and numbers kept. Icons drawn by `tools/icons/icons.py` on a 24 by 24 grid, one stroke. They're listed for Sam and the team to read against the sources, like the steps. | For Sam or the team to read against the sources, like the steps. |  | person |
| R4.4 | finding | The embedding model was in a scratch folder. | It was gone after a restart; re-downloaded minishlab/potion-base-2M into the session scratchpad and rebuilt `data/embed.json` (new words: the icon names and new strings). The blind scores' test still passes. | `data/embed.json` rebuilt; STATE.md says how. | `STATE.md` (how to rebuild) | done |
| R4.5 | divergence | The printed plan holds the full text (P18). | The page prints what's on screen, so `plan.print` opens every step's More first; they stay open after. The file always holds the full text. | `plan.print` opens every More first. | `crates/core/src/api.rs` `plan.print` | done |
| R4.6 | divergence | A closed step's source line is the publisher only. | The full "Source: publisher, title, read date" wrapped to four lines under a short step; More shows it whole. Every step still names its source. | `cite_short` on a closed step; the full line behind More. | `cite_short` in `api.rs`, `path.cite_short` | done |
| R4.7 | divergence | Each screen's opening line is one sentence (GP-Q35 A). | The intake's intro lost "Answer these and the SI deals you pathways for each category"; the chat's intro lost "puts that topic's steps first". Both are Astra's to rewrite next (P22). | Two clauses moved out of the openings, for Astra to place. | `each_opening_line_is_one_short_sentence` in `crates/core/tests/copy.rs` | done |
| R4.8 | divergence | The clips take the page's colours (P20). | The neutrals do (bg, panel, fg, muted). The page's --line (#e2e8f0) vanishes as a 1px diagram stroke, so the clips' line is #cbd5e1. The explainers' charts need six colours that stay apart, and the page has one accent, so the clips keep their own amber (#f2c35b), orange (#e07b39), light teal (#64a6a0) and red (#b42318) beside the page's teal; dark mode has its own set. The app icon has teal steps on white, and the phone's bar is the white header. All 54 clips were rendered again in light and dark. | `data/manim/theme.json` and `data/manifest.json` in look D; 54 clips rendered again. | `data/manim/theme.json`, `data/manifest.json` | done |
| R4.9 | divergence | The Astra kit is the SI Challenge lesson's `tools/astra/rewrite.py` and its tests, ported (P22). | Sam: "write a kit for astra to rewrite the text according to the fun modern style, but NO verbatim source text may be edited". So the sources' words are never entries: the saved copies, each library entry's title, publisher, quote, address and licence, the rubric's words and the blind requests. A step's cited quote is `>` context; `in` refuses a kit whose `>` lines changed, and a 16-character fingerprint of all of it, written by `out`, must match before and after the write. Added: a step is listed once and written into every copy; headline and line are held to the core's caps, read from `pathways.rs`; quoted phrases ("{title}" in curly quotes) and line breaks (`\n`) must survive; "lose value", "draft", "SI" and the money terms must stay; the chat's matching words, topic match words and the working name stay out. `in` runs the core's copy test and puts every file back if it fails (checked by hand with "Simply put", which `copy.rs` refused). 16 tests in `tests/astra_check.py`, 9 breaks, all caught. | `tools/astra/rewrite.py`, `tests/astra_check.py` and `review/astra/goal-pathways-text-kit.md` added. | `tools/astra/rewrite.py`, `tests/astra_check.py`, check step 6 | done |
| R4.10 | finding | `data/criteria.json`'s evidence quotes the app's strings. | Its Problem evidence still quotes the old tagline ("Swipe through pathways toward your goals. Every step cites a public source."), which round 3 changed, and no test compares them. An Astra rewrite would leave more of them stale. Not fixed here: the evidence is the Criteria tab's, which P14 rebuilds. | Nothing yet; P14 rebuilds the Criteria tab. | P14 | open |
| R4.11 | divergence | GP-Q28 A's box would be scored on written goals and shown if it did well. | I wrote 40 lines (`data/goal_set.json` `lines`) and a bar (80% of lines with a goal tick one they mean, at most 10% of ticks wrong, 80% of no-goal lines tick nothing) and committed both before any matcher (8556e8e). With the chat's thresholds the first score failed: 10 of 48 ticks wrong. The word match counts a card's id and title three times, so "money", "start" and "find" ticked goals; with the lines in view I matched goals by their words alone and took out "money", "apply" and "pay" (32 of 34, 3 of 39, 6 of 6). That score was tuned on its own lines, so I wrote 30 more (`held_out`), committed them with the matcher (ccd9d4d), and scored once: 20 of 28 hit (71%), 8 of 30 ticks wrong (27%), 2 of 2 quiet. It fails the bar, so the box is built and tested but hidden. I wrote both sets knowing the five goals, and no subagent wrote them blind as GP-Q14 A asks for the chat's set, because this session works as one agent. | The box (field `words`, `intake.words`, `intake.match`, `goals.rs`) shows only when `held_out` meets the bar; its tests run with the bar at zero. GP-Q36 asks Sam what to do next. | `goals::meets`, `the_goal_box_*` tests in `crates/core/tests/app.rs`, 4 breaks | open |
| R4.12 | divergence | Sam: "follow the rewrite from astra" (T24). The kit's `in` writes all 457 lines. | Astra returned `review/astra/goal-pathways-rewritten.md` (and `goal-pathways-app-copy.md`, the same lines without the instructions); no `>` line changed and the fingerprint matched. 451 lines went in. Six kept their old text: `app.tagline`, `chat.intro` and `deck.keys` came back as two sentences (copy test: each opening line is one sentence); `intake.words.label` ("Got a goal in mind?") uses "mind", which GLOSSARY.md rules out for SI; `criteria.process.gap` drops "GP-Q13 B", and the kit refuses a lost number; `about.4.text.0` drops Sam's credit and the tools' names, which GP-Q3 A sets. The first five were refused by checks I didn't loosen; the sixth I held because an agreed rule outranks it until Sam answers. Embeddings rebuilt (10042 words) and all 54 clips rendered again, since they draw the titles. The foot table below is now history: it lists my drafts, and the data holds Astra's words. | `data/` holds 451 of Astra's lines; `data/embed.json`, `deck/media/*` and `data/clips.json` rebuilt | GP-Q37 (the credit), GP-Q38 (the five refused lines) | person |
| R4.13 | finding | `tools/astra/rewrite.py` assumed every list in `data/strings.json` sits on one line. | `chat.found_topic`, `chat.found_passage` and `chat.nothing` are written one item a line, so the first `in` stopped on `chat.found_topic` (found 0 times) before writing anything. It now finds the list by its key and replaces the one item inside it. | `put_string` in `tools/astra/rewrite.py` finds a list by its key and edits its one item | `tests/astra_check.py` `test_an_item_of_a_list_over_several_lines_lands_in_its_slot`, break row "the kit writes an item of a list laid over several lines" (caught) | done |
| R4.14 | worklist | Astra's step lines keep each source's facts (the kit checks numbers, not meaning). | Astra's notes ask for a person to check, against the sources: the NC 529 steps and their withdrawal wording; the claim about when financial lessons stick best; the brokerage account steps; North Carolina's work certificate signing order; and the minimum wage and hazardous-job summaries, for exceptions. Astra added the deposit insurance conditions (per depositor, per ownership category, per bank) to that step's full text from its quote. Astra did no checking against the live pages. | Nothing yet | the steps stay marked draft until read (GP-Q17 A) | person |
| R4.15 | finding | The kit's `in` runs the copy tests, so a rewrite that passes them is safe to keep. | The copy tests check tone, not the tests that compare shown text with words written by hand. After Astra's import, 14 expectations in `crates/core/tests/app.rs`, 4 in `tests/astra_check.py` and 2 titles in `tests/browser/interactions.py` named my old words; each was rewritten from the new data, keeping what it checks. Three break rows had rotted before today (the card's buttons and the explainer, after `step_item` began returning early on the card; more detail, whose line now occurs twice) and three more rotted with the new words. `scripts/break_tests.py` prints ROTTED, but `check.sh` doesn't run the breaks, so nothing failed. The full run then missed one more: the sheet check looked only at Keep, and since round 3 put Done swiping under it, the bar covers that button instead (Keep stops 1 px above the bar). | All six rows point at today's text and are caught; the sheet check now stretches the card past the screen and checks every button on it, and its break is caught; the expectations match the data | `tests/breaks.json`; a proposal for Builder: `check.sh` fails when a break row's text doesn't occur exactly once in its file | person |

## Strings written by the agent

Each reader-visible string the agent wrote, with its key, for the person to read. Since 2026-12-12 the data holds Astra's rewrite of most of these (R4.12); the table keeps my drafts as they were, and the six lines R4.12 names are still mine.

| Key | String |
| --- | --- |
| `app.title` | Goal Pathways |
| `app.tagline` | Swipe through pathways to your goals, each step from a public source. |
| `app.data_error` | The app's data can't be read: {problem} |
| `nav.intake` | Your answers |
| `nav.deck` | Swipe |
| `nav.path` | Your path |
| `nav.sources` | Sources |
| `nav.about` | About the SI |
| `nav.criteria` | Criteria |
| `intake.heading` | Six quick questions |
| `intake.intro` | What you type stays on this device. |
| `intake.age.label` | How old are you? |
| `intake.age.hint` | In whole years. |
| `intake.money.label` | How much money do you have to work with? |
| `intake.money.hint` | A rough guess is fine, in dollars, like 250 or 1,200.50. |
| `intake.zip.label` | What's your zip code? |
| `intake.zip.hint` | Used once to find your state, then dropped. |
| `intake.goals.label` | What are your goals? Pick any. |
| `intake.time_frame.label` | When do you want to get there? |
| `intake.experience.label` | How much have you done toward these goals? |
| `intake.done` | Deal my pathways |
| `intake.fix` | A few answers need a fix. Each one says what to change. |
| `intake.age.missing` | Type your age in years. |
| `intake.age.not_number` | Type your age as a whole number, like 16. |
| `intake.age.too_young` | This app is for people {intake.min_age} and older. |
| `intake.age.too_old` | Type an age of {intake.max_age} or under. |
| `intake.money.missing` | Type an amount. Zero counts. |
| `intake.money.not_number` | Type dollars, and cents if you want, like 250 or 1,200.50. |
| `intake.money.too_precise` | Cents take two digits after the point at most. |
| `intake.money.negative` | Type what you have now, zero or more. |
| `intake.money.too_much` | Type {intake.max_money} or less. |
| `intake.zip.missing` | Type your five-digit zip code. |
| `intake.zip.not_zip` | A zip code has five digits, like 27601. |
| `intake.zip.unknown` | That zip code isn't one the app knows. Check the first three digits. |
| `intake.goals.missing` | Pick at least one goal. |
| `intake.time_frame.missing` | Pick a time frame. |
| `intake.experience.missing` | Pick how much you've done. |
| `intake.state` | Your zip code says {state}. The app kept the state and dropped the zip code. |
| `intake.state.nc` | You'll also see North Carolina sources. |
| `intake.words.label` | Your goals, in your own words |
| `intake.words.hint` | Optional. Like "save up for a car". It stays on this device and isn't saved. |
| `intake.words.match` | Find my goals |
| `intake.words.matched` | That sounds like {goals}. Untick any that don't fit. |
| `intake.words.none` | That doesn't match the five goals below. Pick any that fit. |
| `deck.progress` | Card {at} of {count} in this deck, deck {decks_at} of {decks} |
| `deck.keep` | Keep |
| `deck.skip` | Skip |
| `deck.keys` | Swipe or use the arrow keys: right keeps, left skips. |
| `deck.empty` | No pathway in this deck fits your answers. |
| `deck.steps` | Steps |
| `deck.explainer` | Explainer |
| `deck.finished` | That's every card. |
| `deck.kept_count` | You kept {kept}. |
| `deck.see_path` | See your path |
| `deck.next_deck` | Next deck |
| `deck.done` | Done swiping? Make my plan |
| `deck.confirm` | Done swiping? |
| `deck.confirm_text` | You kept {kept}. Cards you haven't swiped yet won't be in your plan. |
| `deck.confirm_none` | Keep at least one pathway to make a plan. |
| `deck.keep_swiping` | Keep swiping |
| `deck.make_plan` | Make my plan |
| `path.heading` | Your path |
| `path.intro` | Made from the {kept} pathways you kept, in the order to take them. |
| `path.empty` | No steps yet. Keep a pathway, or ask the side chat about a topic. |
| `path.topic` | Rebuilt around {topic}: its explainer steps come first. |
| `path.topic_clear` | Take the topic off |
| `path.helper` | Who helps: {helper} |
| `path.cite` | Source: {publisher}, “{title}”, read {read} |
| `path.draft` | Draft: a person hasn't read this step yet. |
| `deck.draft` | Draft: a person hasn't read these steps yet. |
| `viewer.mark` | The passage the chat quoted |
| `path.print` | Print |
| `path.file` | Save as a file |
| `path.keep` | Keep in this browser |
| `path.forget` | Forget the kept copy |
| `path.kept` | Kept in this browser: the step and source ids only, never your answers. |
| `path.forgotten` | The kept copy is gone from this browser. |
| `path.restored` | Your path from last time, kept in this browser. |
| `path.examples` | Example funds |
| `path.no_examples` | No fund is named yet. When the team names examples, each appears here beside its source. |
| `path.lose` | Any investment can lose value. The SI shares general information from public sources, not advice about what you should do with your money. |
| `path.done` | Done |
| `path.undone` | Not done yet |
| `path.file_head` | Your path  General information from public sources, picked by matching your answers. Not financial advice. |
| `path.file_foot` | Any investment can lose value. Check each source for its latest version before you act on it. |
| `path.view` | View the source |
| `path.cite_short` | Source: {publisher} |
| `path.start_over` | Start over |
| `path.more` | More |
| `path.less` | Less |
| `chat.heading` | Side chat |
| `chat.intro` | Ask about any step, and the SI answers in a source's own words. |
| `chat.placeholder` | Ask about any step |
| `chat.send` | Ask |
| `chat.you` | You |
| `chat.si` | SI |
| `chat.empty` | Type a question first. |
| `chat.found_topic` | That sounds like {topic}. Here's what {publisher} says: / On {topic}, {publisher} puts it this way: / Here's {publisher} on {topic}: |
| `chat.found_passage` | The closest passage I found is from {publisher}: / Here's the nearest match, from {publisher}: |
| `chat.nothing` | I don't know that one yet. I know about {topics}. / Nothing in the library matched. Try one of these: {topics}. |
| `chat.view` | View the source |
| `chat.next` | Next passage |
| `chat.no_more` | That's every passage that matched. |
| `chat.matched` | Matched by shared words and word meanings, on this device. |
| `chat.lose` | Any investment can lose value, index funds and ETFs included. |
| `chat.try_heading` | Try asking |
| `chat.try` | What's an index fund? / What do fees cost me? / Can I get a job at 15? |
| `chat.rebuilt` | Your path now starts with {topic}. |
| `chat.simpler_asks` | simpler / simple / easier / shorter / less detail / fewer words / plainer |
| `chat.more_asks` | more detail / more details / explain more / tell me more / longer / full text / open them |
| `chat.simpler` | Done: every step is down to its headline and one line, in the same order. Ask for more detail to open them all. |
| `chat.more_detail` | Done: every step is open with its full text, in the same order. Ask for it simpler to close them. |
| `chat.cite` | {publisher}, “{title}”, read {read} |
| `sources.heading` | Sources |
| `sources.intro` | Every source the SI can quote: {count} of them, last checked {checked}. |
| `sources.open` | Read it here |
| `kind.federal` | Federal |
| `kind.state` | North Carolina |
| `kind.research` | Research |
| `source.read` | Read {read}. |
| `source.licence` | Licence: {licence}. |
| `source.address` | Address: {url} |
| `source.original` | Open the original |
| `source.back` | Back to the sources |
| `source.passage` | The highlighted passage is the one the SI quoted. |
| `source.draft` | Draft: a person hasn't read this entry yet. |
| `about.heading` | About the SI |
| `about.sources` | Every source, with the date it was read and its licence |
| `about.scores_heading` | How well it matches: {blind} questions written blind |
| `about.scores_row` | {mode}: the right topic first {top1} of {count} times, in the top three {top3} times, and a passage from that topic's sources first {passage} times. |
| `about.mode.words` | Word match alone |
| `about.mode.vectors` | Embeddings alone |
| `about.mode.both` | Both together |
| `criteria.heading` | Criteria |
| `criteria.intro` | How the app answers the {track} scoring, each claim with its evidence. |
| `criteria.row` | {points} points |
| `criteria.gap` | Still to do: {gap} |
| `save.unreadable` | The kept copy can't be read, so it's set aside and you start fresh. |
| `save.newer` | The kept copy is from a newer version of the app, so it's set aside. |
| `save.no_step` | The kept copy is from a version this one can't convert, so it's set aside. |
| `clip.label` | Animation |
| `chat.open` | Open the side chat |
| `chat.close` | Close the side chat |
| `data/clips.json` explain-fees labels | {amount} grows {rate} a year for {years} years; {fee} fee each year; about {amount}; The SEC's example. Real growth goes up and down. |
| `data/clips.json` explain-compound labels | {amount} grows {rate} a year for {years} years; Interest on interest too: {amount}; Interest on the start alone: {amount}; The difference: {amount}; The SEC's example rate. Real growth goes up and down. |
| `data/clips.json` explain-budget labels | {amount} comes in; Needs {pct}: {amount}; Wants {pct}: {amount}; Savings {pct}: {amount}; One rule of thumb, from the source this step cites. |
| `data/clips.json` explain-index labels | A market index; An index fund; A slice of each |
| `data/clips.json` explain-search labels | Your question; Shared words; Word meanings; Both rankings together; The quote |
| `data/about.json` | the About page's five sections, written by the agent |
| `data/clips.json` | each clip's words, written by the agent |
| `data/pathways.json`, `data/topics.json` | every card, step, helper and topic, drafts written by the agent (GP-Q17) |
| step `headline`, `line`, `icon` | the 49 steps' short words (R4.3), drafts by the agent; every one is listed, with its source's quote above it, in `review/astra/goal-pathways-text-kit.md` |
| `data/look.json` `icons` | the 48 line icons, drawn by the agent (`tools/icons/icons.py`, R4.3) |
