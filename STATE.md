# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 0a24a5d (live at https://sgilson7.github.io/goal-pathways/ from e705690; round 3 being built, not deployed)

## Where the build is

Stage 5-6. The first slice (P1-P14) is live from e705690 and passed `./scripts/check.sh` in five engines with 48 of 48 breaks: library, four decks, cited retrieval, viewer, 54 Manim clips (R3.17), mobile sheet (R3.24), manifest and icons (P13). Round 3 is being built on top (item 00); `check.sh` hasn't been run on it yet.

## Decisions in force

- Deploy allowed (T17): GitHub Pages under sgilson7, drafts and working name included (overrides GP-Q17 A, GP-Q11 A); the journal stays unpublished.
- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Every clip loads at start, the same for anyone (R3.16). Open: R3.12 (weak passage-only replies), R3.20 (reduced-motion overlay stays until the next action), R3.25 (embed.json, 1.6 MB gzipped, delays first paint; load it after the first draw needs a core change). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11, R3.16, R3.18, R3.22, R3.28, R3.29, R3.30 (`HANDOFF.md`). R3.13, R3.22 and R3.29 are proposals for Builder.

## What is next

00. Round 3 build (Sam: "execute the entire re-write with this style, and then write a kit for astra ... NO verbatim source text may be edited"). Answered, all defaults: GP-Q27-Q35 (journal `2026-12-11-agreed-round3`, `2026-12-11-agreed-pictures`). PLAN.md P16-P22. DONE (b30e5ce, 0a24a5d): P16 done swiping (`deck.done`/`deck.back`/`plan.make`, `State.confirm`, question after the last card); P17 `data/look.json` icons (48, `tools/icons/icons.py`, `--check` not yet in check.sh), every step copy in pathways.json and topics.json has `headline`/`line`/`icon` (`pathways::short_problems` at load, caps 6/15 words), pathways and intake choices have `icon`; P18 plan step cards (`step_item` in api.rs: icon, headline, line, `cite_short`, round Done with the `check` icon, `step.more` opens `more` text + View the source + clip; `plan_request` takes `chat.simpler_asks`/`chat.more_asks`; `plan.print` opens every More); P19 goal tiles, big Keep/Skip with marks, one-sentence openings (`copy.rs` OPENINGS); P20 stylesheet in look D light and dark. 10 new breaks caught. Screens checked in scratchpad `b3shot.py` (`.venv/bin/python b3shot.py dist OUT [dark]`). TODO, in order: (a) P20 rest: the 54 clips in D (theme `data/manim/theme.json`; plum/cream today, visible as the path-built overlay), the home-screen icon (`tools/icon.py`) and `data/manifest.json` colours; check dark-mode contrast of teal #6cc9c1 on #16223a; (b) P21 goal box (T18, GP-Q28 A): field kind for words, `intake.words`, on-device match to goals with words+embeddings, a written-goal set scored first, words never saved/printed/filed (test), breaks rows; (c) P22 Astra kit: port `../SIChallengeLesson/si-challenge-lesson/tools/astra/rewrite.py` pattern (card:kits.presentations.the-rewrite-round-trip) to `tools/astra/rewrite.py out|in` + `review/astra/goal-pathways-text-kit.md`: strings.json, intake labels, pathway titles/blurbs, step headline/line/text, about.json; verbatim source text (sources/*.txt, library.json titles/publishers/quotes, passages, chat quotes) never in the kit and fingerprinted so `in` refuses any change; (d) list the new strings at the foot of SECOND-ORDER.md (rule 12); (e) `tests/browser/` checks for the new parts, then `./scripts/check.sh`; (f) journal: screenshots + *against* entry (mockups `img/round3/pic-*.png` vs build) on page Round 3; (g) GP-Q27 A: propose one broad index ETF from each firm for Sam to confirm. Deploy waits for Sam's push and publish.
0. Live from e705690 (T17, R3.30, journal `2026-12-11-live`); `main` on GitHub is at e705690 and later commits are local. The agent can't push or publish (deny list); a redeploy is Sam's `git push` and `./scripts/publish.sh`, then `BUILDER_ORIGIN=https://sgilson7.github.io/goal-pathways .venv/bin/python tests/browser/check.py`, a new *live* entry and the Live now page rewritten.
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
