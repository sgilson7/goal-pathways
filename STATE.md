# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: see `git log -1` (the commit that wrote this file: "Opening entry and plan, stage 2")

## Where the build is

Stage 2 done, 2026-12-11: `BRIEF.md` filled (Sam's words and the email at the top), the journal's opening entry and plan entry written (`../goal-pathways-journal/index.html#reading`, `#plan`), `PLAN.md` P1-P11 written on every default. Stopped for Sam's answers: the plan isn't approved in advance and PERMISSIONS says "Do not publish". No application code changed; `./scripts/check.sh` passes all nine steps (38 tests). The journal isn't published anywhere.

## Decisions in force

- Seventeen questions GP-Q1 to GP-Q17 open, in `../goal-pathways-journal/decisions.json`. GP-Q5 (no language model, a library searched on the device) blocks the build.
- Rules GP-1 to GP-19: the opening entry's table.
- Kits: privacy (GP-Q6) and mobile (GP-Q16) in *ask*; saves, canvas, realtime *out*.
- R1.10: intake ages 13 to 120 (Sam may change via GP-Q4).
- Person rows: R1.1, R1.2, R1.4, R1.5, R1.6, R1.9, R1.11 (`HANDOFF.md`).

## What is next

When Sam answers: record with `python3 tools/journal/decisions.py --answers "..."` (or `--defaults`), write an *agreed* entry, put lasting rules under "Rules agreed for this project" in `CLAUDE.md` and `AGENTS.md`, add TRIAGE rows for non-defaults, then stage 4 (`MEASUREMENTS.md`) and P1.

## Pointers

- `PLAN.md:11-21` the build order. `refs/digests/math-happens.md` "What to copy" names `rank.rs:1-204` to port for P6, and `web/app.js:175-184` `save()` for P7.
- `refs/digests/cyber-academy.md` names `tools/review/crosswalk.py` for P2's quote check and P10.
- Mockup source: the journal's `img/mockups/*.svg`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:docs.journal.answer-chips`, `card:claude.r14`, `card:claude.r26`
