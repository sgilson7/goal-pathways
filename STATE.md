# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 8191641 (the page follows its mockups; P12 Manim next)

## Where the build is

Stage 5-6, the first slice (`PLAN.md` P1-P14), built from Sam's "ok build it" (2026-12-11). Done and passing `./scripts/check.sh` in three engines, 21 of 21 breaks: P1 words, P3 library (29 sources, drafts), P4-P6 intake and the pathway engine, P7-P8 retrieval and the side chat, P9 the deck, P10 the plan you keep, P11 About, the viewer, the Criteria tab's data. P2 done as an *against* entry: the page drifted from the mockups and now follows them (R3.14). Journal: page "The first slice" (screenshots, the measured retrieval animation `flows/ask.json`, divergences, the library, against). Nothing is published.

## Decisions in force

- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Open: R3.12 (weak passage-only replies). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11 (`HANDOFF.md`). R3.13 is a proposal for Builder.

## What is next

1. P12 Manim: copy from `../builder/kits/manim/` (README "What to copy" p2-p3, `card:kits.manim.what-to-copy.p2`): `tools/manim/` (scene, render, stepscene, build, manifest, mp4, geometry, theme), `data/manim/theme.json` (palette from `web/style.css` :root) and `budget.json`, fonts, `scripts/setup-manim.sh`, `requirements-manim.txt`, `tests/manim/test_manim.py`; not the deck, site or player (the page has `#clip`, `web/app.js` `clipBox`/`play`). Then one single-step code scene per `data/clips.json` id, from templates (card, kept, skipped, deck, topic, path, source) plus five explainers; render into `media/`; set each clip's `file` and `still`; `scripts/build.sh` copies `media/`. Then a journal entry with the stills.
2. P13 the mobile kit's manifest and `webkit-ipad` pass; change-table rows in `BUILDER-SPEC.md` (saves D17, privacy D4/D7, mobile D4/D7).
3. P14 port Cyber Academy's `tools/review/crosswalk.py` (`../refs/digests/cyber-academy.md:37`) to check `data/criteria.json`.
4. R3.12: a floor for passage-only replies, checked against the blind set.

## Pointers

- Core: `crates/core/src/api.rs` (outline `grep -n "^    fn \|^pub fn "`), `retrieve.rs`, `chat.rs`, `pathways.rs`. Real-data tests: `crates/core/tests/app.rs` (helpers `mockup_user`, `panel_named`).
- Page: `web/app.js` (draws `Ui`), `web/style.css` (mockup palette), `web/save/store.js` (R3.7), `tests/browser/interactions.py`.
- Embeddings: `python3 -I tools/embed/build.py <scratchpad>/model-potion` after any data words change; the test `every_word_in_the_data_has_a_vector` says when.
- Journal shots: `/private/tmp/claude-501/s/048821879535/scratchpad/shots2.py dist OUT` (project `.venv/bin/python`); built-app probe: `scratchpad/probe.mjs`.

## Cards the next session needs

`card:kits.manim`, `card:kits.manim.what-to-copy.p2`, `card:kits.manim.what-to-copy.p3`, `card:code.kits.manim.tools.manim.stepscene`, `card:kits.mobile.what-it-changes`, `card:claude.r6`
