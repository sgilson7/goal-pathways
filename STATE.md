# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: babcc11 (live 2026-12-16; R4.86 and R4.87 committed after it)

## Where the build is

Stage 7. Rounds 1-4 built; round 5 through phase 3 live from 8ce3b4d (2026-12-15, five engines). Three practice judges: Astra 59 and Claude 40 on the 2025-26 Track II; a 2027 judge running. Fixes from the fold-in guide are being built. T41: phase 1 and P27 deployed early at Sam's word, live from dc0c7ab; the live check passes in five engines. Next is P28.

## Decisions in force

- Deploy allowed (T17): GitHub Pages under sgilson7, drafts and working name included (overrides GP-Q17 A, GP-Q11 A); the journal stays unpublished.
- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Every clip loads at start, the same for anyone (R3.16). Open: R3.12 (weak passage-only replies), R3.20 (reduced-motion overlay stays until the next action), R3.25 (embed.json, 1.6 MB gzipped, delays first paint; load it after the first draw needs a core change). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11, R3.16, R3.18, R3.22, R3.28, R3.29, R3.30 (`HANDOFF.md`). R3.13, R3.22 and R3.29 are proposals for Builder.

## What is next

00. T38 (GP-Q45-47 A, journal page `fold-in`): the guide's twelve fixes in order, Part 3 of the page. Fix 1 done f867a48 (R4.43: `chat.add` in `crates/core/src/api.rs` act; reply panel offers it; test `a_question_leaves_the_plan_alone_until_add_this_to_my_plan`; SYS-26). Fix 2 done 11be4e6 (R4.47: no topic, no quote; `chat::ask`; probe `probe_floor`; `data/offtopic.json`). Fix 3 done (R4.48: `library::passages`). Fix 4 done (R4.49: `Mark`, `Step.quote`, "ID@STEP"). Next 5 chart labels (`data/clips.json` 450-451), 6 quotes, 7 age bands, 8 internal notes, 9 200% text, 10 Example funds/question count, 11 About, 12 loading. R4.44 (person): "1 pathways", CSP stylesheet.
01. T40 round 5 (`PLAN.md` P23-P38; GP-Q50 A: in order, commit each phase, stop for Sam's deploy after phase 3). Phase 1 done c7d7e73 (R4.54); P27 done efc51dd (R4.57). Open: R4.56. DONE P28 (R4.60); was: each step a judge marked partly gets its own `quote` (the sentence carrying its claim) or new words (drafts, listed at SECOND-ORDER foot): 2027 judge (`../agents/judge-review-2027/judge-review-2027/review/judge-reply.md:45-53`) edu-nextnc (SAI 7,500, 6 credit hours, 2024-25), inv-roth-limit and inv-account custodial help lines (no source says it: source or cut), 50-30-20 step (net income), edu-moment (World Bank: association, not "stick"), job-age-rules (add 3 h school day, 18 h school week, 7 a.m.-7 p.m.); second judge (`../agents/judge-review/judge-review/review/judge-reply.md`, "### Accuracy checks") mon-budget-what (net income), emergency-fund 63% ("exclusively"), job-nc-cert ("changing soon"), inv-compound ("time to add up" unsupported; caution needs its SEC source), edu-tax ("Keep your award letters"); R4.39 two steps headed "Any investment can lose value"; Astra R4.38 five investing steps. A step's copies in `data/topics.json` must match (test `a_step_shared_by_two_pathways...`). Then P29 (More box not styled as a quote), then phase 3.
02. T42-T46 built and live from 8ce3b4d: P39 a52485f, P28 3d41572, P29 2b81c75, P40 da93122, P41 ceb2fc2, T46 4317997 (GP-Q55 B, R4.66), phase 3 P30-P35 288a990 (R4.67-R4.70). check.sh passed and the system tests pass (R4.70). Live check passed, *live* entry and Live now written. Open: GP-Q57 (R4.71, debt dealt only when picked, default A leave it), R4.56 (word lists), R4.64 (read the debt words), R4.46 (deadline Dec 23, registration Dec 18, PDF says who did what), P37 (the team's 32 questions), P38 (the team's part), GP-Q37 (About credit, default keep).
03. T47-T54 round 6 (`PLAN.md` "## Round 6"; journal page `round6`). Phase 1 (P45, P42 cap, P47) live from 496db36 (2026-12-16). Phase 2 by Dec 21: P44 optional questions (`data/intake.json` `more`; core `intake.more` in `api.rs`, `Answers.more/answered` in `intake.rs`, deck order by count of picks and step `only` in `pathways.rs`), P43 job fields (My Next Move, R4.76) and P42's four pathways job-fields, edu-kinds, mon-car, inv-goals (R4.77, R4.80); tests `an_optional_answer_moves_its_cards_forward` and three more at the end of `crates/core/tests/app.rs`; breaks P43/P44 caught. P46 built (`web/style.css` P46 block, `web/logo.png`, `api.rs` `progress`, field `icon`; contrast test in `crates/core/tests/boundary.rs`; R4.82). Live from babcc11. `draw()` in `web/app.js` keeps the scroll unless the core sets focus (R4.86). NEXT: Sam redeploys, live check, live entry. Person: R4.73 (who tested, IRB), R4.78 (CFPB typo in a quote), R4.79 (optional-answer mapping, 24 jobs), R4.84 (two odd older strings).
0. Live from 496db36 (round 6 phase 1). Redeploy: Sam's `git push` and `./scripts/publish.sh`, then `BUILDER_ORIGIN=https://sgilson7.github.io/goal-pathways .venv/bin/python tests/browser/check.py`, a *live* entry, Live now rewritten. Astra's returns stay in `../astra-returns/`.
1. Earlier open items: GP-Q27 (funds), GP-Q36-38, GP-Q43, GP-Q44; R3.25 (embed.json loads before first paint); P14 crosswalk port (`../refs/digests/cyber-academy.md:37`).

## Pointers

- Core: `crates/core/src/api.rs` (outline `grep -n "^    fn \|^pub fn "`), `explain.rs`, `retrieve.rs`, `chat.rs`, `pathways.rs`. Real-data tests: `crates/core/tests/app.rs` (helpers `mockup_user`, `panel_named`, `clips_the_core_names`).
- Clips: change a template or `data/clips.json`, then `python3 tools/manim/clips.py`, `.venv-manim/bin/python tools/manim/build.py [deck/scenes/ID.json]`, `python3 tools/manim/clips.py --media`. Contact sheets: scratchpad `sheet.py`, `grid.py` (run with `.venv-manim/bin/python`).
- Page: `web/app.js` (`main`, `clipBox`, `preload`, `play`, `swipeable`), `web/style.css` (phone sheet under `@media (max-width: 899px)`), `tests/browser/interactions.py` (mobile block after the left-arrow check; helpers `touch_swipe`, `open_chat`, `small_targets`).
- Embeddings: `python3 -I tools/embed/build.py <scratchpad>/model-potion` after any data words change.
- Journal shots: scratchpad `shots2.py`, `clipshots.py` (`.venv/bin/python X dist OUT`); flow generators `make_ask.py`, `make_clip_flow.py`.

## Cards the next session needs

`card:claude.r6`, `card:kits.mobile.what-emulation-cannot-show`
