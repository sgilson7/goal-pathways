# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 112f3ee (T38 fix 1, T39 kit; live from 55a7c93)

## Where the build is

Stage 7. Rounds 1-4 built; live from 55a7c93 (five engines). Three practice judges: Astra 59 and Claude 40 on the 2025-26 Track II; a 2027 judge running. Fixes from the fold-in guide are being built.

## Decisions in force

- Deploy allowed (T17): GitHub Pages under sgilson7, drafts and working name included (overrides GP-Q17 A, GP-Q11 A); the journal stays unpublished.
- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Every clip loads at start, the same for anyone (R3.16). Open: R3.12 (weak passage-only replies), R3.20 (reduced-motion overlay stays until the next action), R3.25 (embed.json, 1.6 MB gzipped, delays first paint; load it after the first draw needs a core change). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11, R3.16, R3.18, R3.22, R3.28, R3.29, R3.30 (`HANDOFF.md`). R3.13, R3.22 and R3.29 are proposals for Builder.

## What is next

00. T38 (GP-Q45-47 A, journal page `fold-in`): the guide's twelve fixes in order, Part 3 of the page. Fix 1 done f867a48 (R4.43: `chat.add` in `crates/core/src/api.rs` act; reply panel offers it; test `a_question_leaves_the_plan_alone_until_add_this_to_my_plan`; SYS-26). Fix 2 done 11be4e6 (R4.47: no topic, no quote; `chat::ask`; probe `probe_floor`; `data/offtopic.json`). Fix 3 done (R4.48: `library::passages` chrome/heading/lead-in; probes `probe_first_passage`). Next 4 step View source marks its quote (`open_source` gets no passage from a step: `api.rs` step action passes `s.cite`), 5 chart labels (`data/clips.json` 450-451), 6 quotes, 7 age bands, 8 internal notes, 9 200% text, 10 Example funds/question count, 11 About, 12 loading. R4.44 (person): "1 pathways", CSP stylesheet.
01. T39 (R4.45-46): 2027 rubric (Standard/Trailblazer, Safety 10, due 2026-12-23 5 pm ET). Kit `tools/astra/judge2027.py` from `../criteria-2027/guidebook-2027.txt`; a judge subagent is running in `../agents/judge-review-2027/` (start b60337f). When it reports: read its reply and journal, a `#judge-2027` journal tab, then revise the guide's Parts 3 and 7 for 2027 (Part 7 is 2025-26). R4.46 is Sam's worklist.
0. Live from 55a7c93 (T34). Unpushed local commits since. Redeploy: Sam's `git push` and `./scripts/publish.sh`, then `BUILDER_ORIGIN=https://sgilson7.github.io/goal-pathways .venv/bin/python tests/browser/check.py`, a *live* entry, Live now rewritten. Astra's returns stay in `../astra-returns/`.
1. Earlier open items: GP-Q27 (funds), GP-Q36-38, GP-Q43, GP-Q44; R3.25 (embed.json loads before first paint); P14 crosswalk port (`../refs/digests/cyber-academy.md:37`).

## Pointers

- Core: `crates/core/src/api.rs` (outline `grep -n "^    fn \|^pub fn "`), `explain.rs`, `retrieve.rs`, `chat.rs`, `pathways.rs`. Real-data tests: `crates/core/tests/app.rs` (helpers `mockup_user`, `panel_named`, `clips_the_core_names`).
- Clips: change a template or `data/clips.json`, then `python3 tools/manim/clips.py`, `.venv-manim/bin/python tools/manim/build.py [deck/scenes/ID.json]`, `python3 tools/manim/clips.py --media`. Contact sheets: scratchpad `sheet.py`, `grid.py` (run with `.venv-manim/bin/python`).
- Page: `web/app.js` (`main`, `clipBox`, `preload`, `play`, `swipeable`), `web/style.css` (phone sheet under `@media (max-width: 899px)`), `tests/browser/interactions.py` (mobile block after the left-arrow check; helpers `touch_swipe`, `open_chat`, `small_targets`).
- Embeddings: `python3 -I tools/embed/build.py <scratchpad>/model-potion` after any data words change.
- Journal shots: scratchpad `shots2.py`, `clipshots.py` (`.venv/bin/python X dist OUT`); flow generators `make_ask.py`, `make_clip_flow.py`.

## Cards the next session needs

`card:claude.r6`, `card:kits.mobile.what-emulation-cannot-show`
