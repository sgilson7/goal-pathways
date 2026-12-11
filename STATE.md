# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: bdfdec8 (Round-1 answers recorded, round 2 read)

## Where the build is

Stage 3, 2026-12-11. Sam answered GP-Q1 to GP-Q17 (journal `2026-12-11-agreed`; five changes, T6-T11). Lasting rules are in `CLAUDE.md` "Rules agreed". Sam then asked for round 2 (T1-T5: scholarly works, ETFs, cited retrieval with embeddings, a source viewer, Manim everywhere), read in the journal's intake entry `2026-12-11-intake-round2` with GP-Q18 to GP-Q26. Stopped for those answers. No application code changed and no kit copied; the journal isn't published.

## Decisions in force

- Track II youth team (GP-Q1 B); how much I build waits on GP-Q26.
- No generative model; library searched on the device with the word match plus an embedding model (GP-Q5 note, T8, GP-Q22 default A: static embeddings quantized to integers, in the core).
- Plan kept in the browser by the saves kit, ids only (GP-Q6 B); privacy and mobile kits in use; manim in ask (GP-Q24).
- North Carolina sources after federal (GP-Q10 B). Team tries it themselves, no data (GP-Q13 B).
- Person rows: R1.1, R1.4, R1.5, R1.6, R1.9, R1.11, R2.4 (`HANDOFF.md`).

## What is next

When Sam answers round 2: `python3 tools/journal/decisions.py --answers "..."`, an agreed entry, TRIAGE rows for non-defaults, rules into `CLAUDE.md` and `AGENTS.md`, rewrite `PLAN.md`'s table (`PLAN.md:11-23`), redraw the mockups as full frames if GP-Q24 is A, then stage 4 (`MEASUREMENTS.md`) and P1.

## Pointers

- `refs/digests/math-happens.md` "What to copy": `rank.rs:1-204` for P6, `web/app.js:175-184` `save()` for P7.
- `refs/digests/cyber-academy.md`: `tools/review/crosswalk.py` for P2's quote check and P10. Its Manim lessons are in this project's `SECOND-ORDER.md` R2.3.
- Mockup source: `/private/tmp/claude-501/s/048821879535/scratchpad/mockups.py` and `mockups2.py` (scratch, may be cleared); the SVGs are in the journal's `img/mockups/`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:docs.journal.answer-chips`, `card:kits.manim.when-to-use-it-and-when-not`, `card:claude.r26`
