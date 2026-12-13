# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: a34eb58 (plan A, system tests, T32, T33; live from 799e7c8, checked live in five engines; journal `2026-12-12-live-t25`)

## Where the build is

Stage 5-6. The first slice (P1-P14) is live from e705690 and passed `./scripts/check.sh` in five engines with 48 of 48 breaks: library, four decks, cited retrieval, viewer, 54 Manim clips (R3.17), mobile sheet (R3.24), manifest and icons (P13). Round 3 is being built on top (item 00); `check.sh` hasn't been run on it yet.

## Decisions in force

- Deploy allowed (T17): GitHub Pages under sgilson7, drafts and working name included (overrides GP-Q17 A, GP-Q11 A); the journal stays unpublished.
- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Every clip loads at start, the same for anyone (R3.16). Open: R3.12 (weak passage-only replies), R3.20 (reduced-motion overlay stays until the next action), R3.25 (embed.json, 1.6 MB gzipped, delays first paint; load it after the first draw needs a core change). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11, R3.16, R3.18, R3.22, R3.28, R3.29, R3.30 (`HANDOFF.md`). R3.13, R3.22 and R3.29 are proposals for Builder.

## What is next

00. Round 3 (T18-T23, GP-Q27-Q35 defaults; PLAN P16-P22) is built: P16-P20 (b30e5ce, 0a24a5d, ca41bc2: done swiping, icons/headlines/lines, step cards with More, tiles, look D, clips/icon/manifest in D, R4.1-R4.8); P22 Astra kit (c46d83b: `tools/astra/rewrite.py out|in`, `review/astra/goal-pathways-text-kit.md`, `tests/astra_check.py` in check step 6, R4.9; regenerate the kit with `out` after any string change); P21 goal box (8556e8e set, ccd9d4d held-out, 226756e: `crates/core/src/goals.rs`, field `words`, `intake.words`/`intake.match`, shown only when `data/goal_set.json` `held_out` meets `bar`; held-out 20/28 hit, 8/30 wrong, so hidden, R4.11). Journal: page Round 3, entries `2026-12-12-built-round3` to `-ready-round3`, chip GP-Q36 (default A: team writes 30 goals, I improve the matcher on my 70 lines unseen by theirs). Open: GP-Q36 answer; R4.3 (Sam reads the 98 short lines and 48 icons); R4.10 (criteria evidence quotes the old tagline, P14); GP-Q27 A funds (one broad index ETF from each firm, quoted from its own page, for Sam to confirm). Deploy waits for Sam's push and publish; then the live browser check (`BUILDER_ORIGIN`).
00a. T24: Astra's rewrite (`review/astra/goal-pathways-rewritten.md`) is in, 451 of 457 lines (R4.12); six kept their old text: app.tagline, chat.intro, deck.keys (two sentences), intake.words.label ("mind"), criteria.process.gap (lost GP-Q13), about.4.text.0 (credit, GP-Q3 A). Chips GP-Q37 (credit, default keep) and GP-Q38 (default: send the five back to Astra) on journal page round3-astra. Import bug fixed (R4.13); Astra's fact flags are R4.14 (person); test expectations, six rotted breaks and the sheet check repaired (R4.15, 72 of 72 caught). check.sh passed in five engines at a841f3c. The kit was regenerated from the data after the import; Astra's returned file is kept beside it.
0a. Round 4 (T26-T31, journal `round4`): plan A built, not deployed (GP-Q40-42 A). T26 de0403e (R4.19); T27-T30 a43b742 (R4.20 `intake.pref`/`prefs`, `pathways::decks` sorts pick, experience, data; R4.21 `state.more` = flips from default, `opens_first`/`is_open`/`open_all`; R4.22 `chart`/`Bar`; R4.23 12 sources, 5 pathways). T31 done: `tests/system/PLANS.md` + `run.py` (24 plans, I1-I11 after every action, monkey), all pass, ~7 min, not in check.sh (R4.26); layout fixes in `web/style.css` (R4.25). T32 (R4.27-29): Start here opens `start_open` (3), counts pathways past `start_names`; `Ui.guard` sets onbeforeunload; company kind, source `job-resume-first`, NCES to edu; GP-Q43 open. T33: Astra kit `review/astra/*-new.md` (R4.31). Next: Sam deploys (`! git push`, `! ./scripts/publish.sh`), then the live check; R4.24 for Sam.
0. Live from 799e7c8 (T25, journal `2026-12-12-live-t25`); `main` on GitHub is at 799e7c8. R4.16: `path.cite_short` lost its colon (open). T25: inv-fees-check makes no sense closed, and the plan (`pathways::combine`, `crates/core/src/pathways.rs:101`) sorts kept steps by when across pathways without naming them; GP-Q39 A built: `path_panels` adds a `pathway` item where the pathway changes inside a when group (`pathway_title` in `crates/core/src/api.rs`), the file does the same; test `a_pathways_steps_sit_under_its_title_inside_each_when_group`; R4.17 (two weak steps, person). The agent can't push or publish (deny list); a redeploy is Sam's `git push` and `./scripts/publish.sh`, then `BUILDER_ORIGIN=https://sgilson7.github.io/goal-pathways .venv/bin/python tests/browser/check.py`, a new *live* entry and the Live now page rewritten.
1. P14: port Cyber Academy's `tools/review/crosswalk.py` (`../refs/digests/cyber-academy.md:37`) to check `data/criteria.json`.
2. R3.25: load `data/embed.json` after the first draw (core: `Data` builds `Index` from the vectors at `crates/core/src/api.rs` around `let index = Index::new`; the chat waits until it arrives), or a compacter table (score the blind set again).
3. R3.12: a floor for passage-only replies, checked against the blind set.

## Pointers

- Core: `crates/core/src/api.rs` (outline `grep -n "^    fn \|^pub fn "`), `explain.rs`, `retrieve.rs`, `chat.rs`, `pathways.rs`. Real-data tests: `crates/core/tests/app.rs` (helpers `mockup_user`, `panel_named`, `clips_the_core_names`).
- Clips: change a template or `data/clips.json`, then `python3 tools/manim/clips.py`, `.venv-manim/bin/python tools/manim/build.py [deck/scenes/ID.json]`, `python3 tools/manim/clips.py --media`. Contact sheets: scratchpad `sheet.py`, `grid.py` (run with `.venv-manim/bin/python`).
- Page: `web/app.js` (`main`, `clipBox`, `preload`, `play`, `swipeable`), `web/style.css` (phone sheet under `@media (max-width: 899px)`), `tests/browser/interactions.py` (mobile block after the left-arrow check; helpers `touch_swipe`, `open_chat`, `small_targets`).
- Embeddings: `python3 -I tools/embed/build.py <scratchpad>/model-potion` after any data words change.
- Journal shots: scratchpad `shots2.py`, `clipshots.py` (`.venv/bin/python X dist OUT`); flow generators `make_ask.py`, `make_clip_flow.py`.

## Cards the next session needs

`card:claude.r6`, `card:kits.mobile.what-emulation-cannot-show`
