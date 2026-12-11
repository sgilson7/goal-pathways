# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 462a3c1 (Round 2 answered: rules, PLAN.md P1-P15)

## Where the build is

Stage 3 done, 2026-12-11: every question GP-Q1 to GP-Q26 is answered (journal entries `2026-12-11-agreed` and `2026-12-11-agreed-round2`), rules are in `CLAUDE.md` "Rules agreed", and `PLAN.md` P1-P15 is the plan in force (P1-P14 the first slice, about a week). Sam's opening prompt says build "after I answer", so the build starts at stage 4. No application code is changed and no kit is copied yet. Stopped only for `/compact` (R2.10). The journal isn't published (PERMISSIONS: "Do not publish").

## Decisions in force

- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model. Retrieval = ported `rank.rs` + a static embedding model quantized to integers, in the core; replies quote passages word for word (GP-Q5 note, GP-Q22 A).
- Library: federal first, then NC (GP-Q10 B), then papers that are public domain or openly licensed, 2016+ (GP-Q18, GP-Q19). Four decks, split evenly (GP-Q21 note, R2.9).
- GP-7 rewritten: a few broad index ETFs named as examples only under R2.7's safeguards; Sam picks the names (until then, show the kind).
- Saves kit (ids only), privacy, mobile and Manim kits (GP-Q6 B, GP-Q16 A, GP-Q24 A). Manim for everything fixed in data; live drawing for what comes from the user.
- After round 2 (T14-T16): an MIT-licensed embedding model is accepted (T16); Track II stands, R1.1 open until the team confirms (T15); Sam named Vanguard and Charles Schwab for R2.7 (T14), and GP-Q27 (open, default A: one broad index ETF from each, proposed by me after reading their pages, Sam confirms) asks what that means. P3 and P5 don't wait on it: build the kind first.
- Person rows: R1.1, R1.4, R1.5, R1.6, R1.9, R1.11, R2.4, R2.7, R2.8 (`HANDOFF.md`).

## What is next

1. Stage 4: `./scripts/check.sh`, record the baseline in `MEASUREMENTS.md` (38 tests passed on 2026-12-11, all nine steps).
2. P1 (`PLAN.md` row P1): glossary terms and the tone lint, then a journal entry listing them for Sam.
3. P2: redraw the mockups as full frames (source: `/private/tmp/claude-501/s/048821879535/scratchpad/mockups.py`, `mockups2.py`; may be cleared; the SVGs are in the journal's `img/mockups/`).
4. P3 onward in `PLAN.md` order.

## Pointers

- `PLAN.md:9-27` the table. `refs/digests/math-happens.md` "What to copy": `rank.rs:1-204` for P7, `web/app.js:175-184` `save()` for P10, `data/grownups.json` for P11.
- `refs/digests/cyber-academy.md`: `tools/review/crosswalk.py` for P3's quote check and P14. Its Manim lessons: `SECOND-ORDER.md` R2.3 here.
- Manim: not installed; FFmpeg, LaTeX and Python 3.14 are (R2.5).

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:kits.manim.when-to-use-it-and-when-not`, `card:kits.saves.what-it-changes`, `card:kits.privacy.what-it-changes`, `card:kits.mobile.what-it-changes`, `card:claude.r6`
