# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 14f1fc0 (first slice: core and page; journal and P2, P12-P14 next)

## Where the build is

Stage 5, the first slice (`PLAN.md` P1-P14), built from Sam's "ok build it" (2026-12-11). Done and passing `./scripts/check.sh` in three engines: P1 words, P3 library (29 sources, drafts), P4-P6 intake and the pathway engine, P7-P8 retrieval (ported `rank.rs` + integer embeddings, fused) and the side chat, P9 the swipe deck (button, arrow key and swipe do the same), P10 the plan (print, file, kept in this browser: ids only), P11 About (with blind-set scores from the core), the source viewer, and the Criteria tab's data. Blind set: 88 requests, scores in `MEASUREMENTS.md` and R3.10. Nothing is published (PERMISSIONS: "Do not publish").

## Decisions in force

- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A) is answered.
- A clip shows only once rendered (R3.8). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11 (`HANDOFF.md`).

## What is next

1. Journal: entries for the library, the build's screenshots (taken with `/private/tmp/claude-501/s/048821879535/scratchpad/shots.py dist OUT`), the strings list for Sam (R1.11, `SECOND-ORDER.md` foot), and a FlowScene of a question through retrieval; run `scripts/journal_check.py`, commit in the journal.
2. P2 full-frame mockups (journal `img/mockups/`), then an against-the-mockup entry.
3. P12 Manim: Python 3.14 venv, the kit through its cards, render `data/clips.json` into `media/`, set each `file` and `still`.
4. P13 the mobile kit's manifest and `webkit-ipad` pass; the change-table rows in `BUILDER-SPEC.md` (saves D17, privacy D4/D7, mobile D4/D7).
5. P14 port Cyber Academy's `tools/review/crosswalk.py` to check `data/criteria.json`.

## Pointers

- Core: `crates/core/src/api.rs` (outline with `grep -n "^    fn \|^pub fn \|^fn "`), `retrieve.rs`, `chat.rs`, `pathways.rs`. Real-data tests: `crates/core/tests/app.rs`.
- Page: `web/app.js` (draws `Ui`), `web/save/store.js` (R3.7), `tests/browser/interactions.py`.
- Library tools: `tools/library/fetch.py`, `cut.py`; `scripts/library_check.py`. Embeddings: `tools/embed/build.py` (model dir in the scratchpad, R3.6); rerun after strings, about or topics change.
- `refs/digests/cyber-academy.md`: crosswalk for P14, Manim lessons (R2.3).

## Cards the next session needs

`card:kits.manim.when-to-use-it-and-when-not`, `card:kits.mobile.what-it-changes`, `card:kits.privacy.what-it-changes`, `card:docs.context.how-to-read-builder`, `card:claude.r6`
