# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 54164ee (P12 Manim clips done; P13 mobile next)

## Where the build is

Stage 5-6, the first slice (`PLAN.md` P1-P14), built from Sam's "ok build it" (2026-12-11). Done and passing `./scripts/check.sh` in three engines, 37 of 37 breaks: P1-P11 as before; P2 as an *against* entry (R3.14); P12 the Manim clips: 54 clips from 11 templates (`animations/`), light and dark, 640x360 at 25 fps (R3.17), scene files written from `data/clips.json` by `tools/manim/clips.py` (`--check` in check step 6 and the quick check's `clips` step), explainer numbers from `crates/core/src/explain.rs` via `cargo run --example figures` (R3.18). The page loads every clip of its scheme before ready (R3.16), plays the over-the-screen clip at the top with taps passing through (R3.20), and plays explainers beside their steps when pressed (R3.19). Journal: page "The first slice", newest entry `2026-12-11-clips` with `flows/clip.json`. Nothing is published.

## Decisions in force

- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Every clip loads at start, the same for anyone (R3.16). Open: R3.12 (weak passage-only replies), R3.20 (reduced-motion overlay stays until the next action). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11, R3.16, R3.18, R3.22 (`HANDOFF.md`). R3.13 and R3.22 are proposals for Builder.

## What is next

1. P13: the mobile kit's manifest and a `webkit-ipad` pass (`card:kits.mobile.what-it-changes`); change-table rows in `BUILDER-SPEC.md` (saves D17, privacy D4/D7, mobile D4/D7, Manim: none changed, CSP already has `media-src 'self' blob:`). Measure the first load (about 6.5 MB before ready) on a throttled phone profile.
2. P14: port Cyber Academy's `tools/review/crosswalk.py` (`../refs/digests/cyber-academy.md:37`) to check `data/criteria.json`.
3. R3.12: a floor for passage-only replies, checked against the blind set.

## Pointers

- Core: `crates/core/src/api.rs` (outline `grep -n "^    fn \|^pub fn "`), `explain.rs`, `retrieve.rs`, `chat.rs`, `pathways.rs`. Real-data tests: `crates/core/tests/app.rs` (helpers `mockup_user`, `panel_named`, `clips_the_core_names`).
- Clips: change a template or `data/clips.json`, then `python3 tools/manim/clips.py`, `.venv-manim/bin/python tools/manim/build.py [deck/scenes/ID.json]`, `python3 tools/manim/clips.py --media`. Contact sheets: scratchpad `sheet.py`, `grid.py` (run with `.venv-manim/bin/python`).
- Page: `web/app.js` (`clipBox`, `preload`, `play`), `web/style.css`, `tests/browser/interactions.py`.
- Embeddings: `python3 -I tools/embed/build.py <scratchpad>/model-potion` after any data words change.
- Journal shots: scratchpad `shots2.py`, `clipshots.py` (`.venv/bin/python X dist OUT`); flow generators `make_ask.py`, `make_clip_flow.py`.

## Cards the next session needs

`card:kits.mobile.what-it-changes`, `card:kits.manim.what-to-copy.p3`, `card:claude.r6`
