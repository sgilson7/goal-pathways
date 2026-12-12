# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 5290c22 (live at https://sgilson7.github.io/goal-pathways/ from e705690; P14 next)

## Where the build is

Stage 5-6, the first slice (`PLAN.md` P1-P14), built from Sam's "ok build it" (2026-12-11). Done and passing `./scripts/check.sh` in five engines (Chromium, Firefox, WebKit, webkit-iphone, webkit-ipad), 48 of 48 breaks: P1-P11 as before; P2 as an *against* entry (R3.14); P12 the Manim clips: 54 clips from 11 templates (`animations/`), light and dark, 640x360 at 25 fps (R3.17), scene files written from `data/clips.json` by `tools/manim/clips.py` (`--check` in check step 6 and the quick check's `clips` step), explainer numbers from `crates/core/src/explain.rs` via `cargo run --example figures` (R3.18). The page loads every clip of its scheme before ready (R3.16), plays the over-the-screen clip at the top with taps passing through (R3.20), and plays explainers beside their steps when pressed (R3.19). P13 mobile: manifest and opaque icons written from `data/manifest.json` by `tools/manifest.py` at build (icons drawn by `tools/icon.py`, Pillow, `.venv-manim`); touch baseline (`touch_px` in `data/look.json`, held to `--touch`); the side chat is a sheet under 900px (`chat.toggle`, `chat_open`, closed by `screen.show` and `source.open`, R3.24); the page draws before the clips load (R3.25: gzipped first paint 14.4 s Fast 3G, 3.0 s Fast 4G, `tests/browser/measure_load.py`); `BUILDER-SPEC.md` change table filled. Journal: page "The first slice", newest entry `2026-12-11-mobile` with `flows/phone.json`. Nothing is published.

## Decisions in force

- Deploy allowed (T17): GitHub Pages under sgilson7, drafts and working name included (overrides GP-Q17 A, GP-Q11 A); the journal stays unpublished.
- Track II youth team (GP-Q1 B); the agent builds, the team designs and tests (GP-Q26 A, R2.8).
- No generative model; replies quote passages word for word (GP-Q5, GP-Q22 A). The shim holds an `App` handle (R3.2).
- GP-7 as rewritten by GP-Q20 B; `pathways.json` `examples` is `[]` until GP-Q27 (open, default A). Quotes from investing sources carry `chat.lose`.
- A clip shows only once rendered (R3.8). Every clip loads at start, the same for anyone (R3.16). Open: R3.12 (weak passage-only replies), R3.20 (reduced-motion overlay stays until the next action), R3.25 (embed.json, 1.6 MB gzipped, delays first paint; load it after the first draw needs a core change). Person rows: R1.1, R1.4-R1.6, R1.9, R1.11, R2.4, R2.7, R2.8, R3.3, R3.6, R3.11, R3.16, R3.18, R3.22, R3.28, R3.29, R3.30 (`HANDOFF.md`). R3.13, R3.22 and R3.29 are proposals for Builder.

## What is next

00. Round 3 (T18-T23): GP-Q27 to GP-Q32 answered, all defaults (journal entry `2026-12-11-agreed-round3`): GP-Q29 D is the look (slate and deep teal, from MerryQuery and the Tabarsi site). Sam's note T23 (less text, big buttons as in Cyber Academy, a picture beside each plan step) reopens how T20/T21 are built: intake entry `2026-12-11-intake-pictures` asks GP-Q33 to GP-Q35 with mockups in the journal's `img/round3/pic-*.png` (scratchpad `round3b_mock.py` over `dist`). Stop until Sam answers GP-Q33 to GP-Q35; then PLAN.md rows and the build, T22 first. Also owed for GP-Q27 A: propose one broad index ETF from each firm, quoted from its own page, for Sam to confirm. There are 49 distinct steps, not 75.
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
