# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: cf648a3 (live is still fe5952a; 86cdf2e and T57 wait for Sam's deploy)

## Where the build is

Stage 7. Rounds 1-4 built; round 5 through phase 3 live from 8ce3b4d (2026-12-15, five engines). Three practice judges: Astra 59 and Claude 40 on the 2025-26 Track II; a 2027 judge running. Fixes from the fold-in guide are being built. T41: phase 1 and P27 deployed early at Sam's word, live from dc0c7ab; the live check passes in five engines. Next is P28.

## Decisions in force

- Deploy allowed (T17): GitHub Pages under sgilson7 (overrides GP-Q11 A); the journal stays unpublished. T57 (2026-12-25): the team reviewed every line, so no library entry is a draft and the Criteria tab has no "Still needed" lines (R4.99).
- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Every clip loads at start, the same for anyone (R3.16). Open: R3.12 (weak passage-only replies), R3.20 (reduced-motion overlay stays until the next action), R3.25 (embed.json, 1.6 MB gzipped, delays first paint; load it after the first draw needs a core change). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11, R3.16, R3.18, R3.22, R3.28, R3.29, R3.30 (`HANDOFF.md`). R3.13, R3.22 and R3.29 are proposals for Builder.

## What is next

00. T38 (GP-Q45-47 A, journal page `fold-in`): the guide's twelve fixes in order, Part 3 of the page. Fix 1 done f867a48 (R4.43: `chat.add` in `crates/core/src/api.rs` act; reply panel offers it; test `a_question_leaves_the_plan_alone_until_add_this_to_my_plan`; SYS-26). Fix 2 done 11be4e6 (R4.47: no topic, no quote; `chat::ask`; probe `probe_floor`; `data/offtopic.json`). Fix 3 done (R4.48: `library::passages`). Fix 4 done (R4.49: `Mark`, `Step.quote`, "ID@STEP"). Next 5 chart labels (`data/clips.json` 450-451), 6 quotes, 7 age bands, 8 internal notes, 9 200% text, 10 Example funds/question count, 11 About, 12 loading. R4.44 (person): "1 pathways", CSP stylesheet.
01. T40 round 5 (`PLAN.md` P23-P38) done and live: phase 1 c7d7e73 (R4.54), P27 efc51dd (R4.57), P28 judge fixes (R4.60), P29, phase 3. Open: R4.56. A step's copies in `data/topics.json` must match (test `a_step_shared_by_two_pathways...`).
02. T42-T46 built and live from 8ce3b4d: P39 a52485f, P28 3d41572, P29 2b81c75, P40 da93122, P41 ceb2fc2, T46 4317997 (GP-Q55 B, R4.66), phase 3 P30-P35 288a990 (R4.67-R4.70). check.sh passed and the system tests pass (R4.70). Live check passed, *live* entry and Live now written. Open: GP-Q57 (R4.71, debt dealt only when picked, default A leave it), R4.56 (word lists), R4.64 (read the debt words), R4.46 (deadline Dec 23, registration Dec 18, PDF says who did what), P37 (the team's 32 questions), P38 (the team's part), GP-Q37 (About credit, default keep).
03. T47-T54 round 6 (`PLAN.md` "## Round 6"; journal page `round6`). Phase 1 (P45, P42 cap, P47) live from 496db36 (2026-12-16). Phase 2 by Dec 21: P44 optional questions (`data/intake.json` `more`; core `intake.more` in `api.rs`, `Answers.more/answered` in `intake.rs`, deck order by count of picks and step `only` in `pathways.rs`), P43 job fields (My Next Move, R4.76) and P42's four pathways job-fields, edu-kinds, mon-car, inv-goals (R4.77, R4.80); tests `an_optional_answer_moves_its_cards_forward` and three more at the end of `crates/core/tests/app.rs`; breaks P43/P44 caught. P46 built (`web/style.css` P46 block, `web/logo.png`, `api.rs` `progress`, field `icon`; contrast test in `crates/core/tests/boundary.rs`; R4.82). Live from 3fe0ebd. `draw()` in `web/app.js` keeps the scroll unless the core sets focus (R4.86). T55 pictures kit for Astra written (`data/art-kit.json`, `tools/astra/art.py`, `review/astra/art/`, zip in `../astra-returns/`; R4.88). Astra's 27 drawings in (`web/art/`, `data/pictures.json`, R4.90), placed by the core (`api.rs` `WELCOME`..`WHEN_PICTURES`, `picture_problems`; Panel `picture`/`aside`/`foot_picture`, Item `picture`/`diagram`), drawn by `art()`/`diagram()` and loaded at start by `preloadPictures` in `web/app.js` (R4.91, R4.93). Live from fe5952a (R4.95: the swipe check aims at the visible card). T56 built, not deployed: no clips over the deck, the card flies off (`api.rs` `swipe`, `data.rs` `Fling`, `app.js` `fling`, `look.json` `fling`; R4.96, R4.97). NEXT: drop the 35 unused deck clips (R4.96: `data/clips.json`, `deck/scenes`, `deck/media`, Manim tests' "kept" fixture); Sam's answers (GP-Q64 to GP-Q66) and R4.94. Person: R4.73, R4.78, R4.79, R4.84, R4.89, R4.94.
04. T57 built, not deployed (R4.99, R4.100): no drafts in `data/library.json`, `data/criteria.json` gaps empty. NEXT: Sam deploys 86cdf2e and T57.
0. Live from fe5952a (round 6 phase 2 and the pictures). Redeploy: Sam's `git push` and `./scripts/publish.sh`, then `BUILDER_ORIGIN=https://sgilson7.github.io/goal-pathways .venv/bin/python tests/browser/check.py`, a *live* entry, Live now rewritten. Astra's returns stay in `../astra-returns/`.
1. Earlier open items: GP-Q27 (funds), GP-Q36-38, GP-Q43, GP-Q44; R3.25 (embed.json loads before first paint); P14 crosswalk port (`../refs/digests/cyber-academy.md:37`).

## Pointers

- Core: `crates/core/src/api.rs` (outline `grep -n "^    fn \|^pub fn "`), `explain.rs`, `retrieve.rs`, `chat.rs`, `pathways.rs`. Real-data tests: `crates/core/tests/app.rs` (helpers `mockup_user`, `panel_named`, `clips_the_core_names`).
- Clips: change a template or `data/clips.json`, then `python3 tools/manim/clips.py`, `.venv-manim/bin/python tools/manim/build.py [deck/scenes/ID.json]`, `python3 tools/manim/clips.py --media`. Contact sheets: scratchpad `sheet.py`, `grid.py` (run with `.venv-manim/bin/python`).
- Page: `web/app.js` (`main`, `clipBox`, `preload`, `play`, `swipeable`), `web/style.css` (phone sheet under `@media (max-width: 899px)`), `tests/browser/interactions.py` (mobile block after the left-arrow check; helpers `touch_swipe`, `open_chat`, `small_targets`).
- Embeddings: `python3 -I tools/embed/build.py <scratchpad>/model-potion` after any data words change.
- Journal shots: scratchpad `shots2.py`, `clipshots.py` (`.venv/bin/python X dist OUT`); flow generators `make_ask.py`, `make_clip_flow.py`.

## Cards the next session needs

`card:claude.r6`, `card:kits.mobile.what-emulation-cannot-show`
