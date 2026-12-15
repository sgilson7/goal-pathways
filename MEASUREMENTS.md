# Measurements

Stage 4, recorded by the agent before building and again at handoff. `B2 Require step-by-step justification`.

The state measured rather than recalled, so later changes can be compared with it. A probe prints numbers and asserts loose bounds at most; record its output here with the command that produced it.

| What | Command | Result | When |
| --- | --- | --- | --- |
| Toolchain | `rustc --version; wasm-bindgen --version` | rustc 1.99.0, wasm-bindgen 0.2.127 | 2026-12-11, baseline |
| Core tests | `./scripts/count-tests.sh` | 38 passed, 0 failed | 2026-12-11, baseline |
| Full check | `./scripts/check.sh` | passed, all nine steps (three engines earlier the same day; Chromium alone at baseline, `notes/runs/20261211-101522-check.sh-.log`) | 2026-12-11, baseline |
| WebAssembly size | printed by `./scripts/build.sh` | 170 KB (the template) | 2026-12-11, baseline |
| Breaks caught | `python3 scripts/break_tests.py` | 2 of 2 | 2026-12-11, baseline |

## Not measured

Devices, browsers and conditions no measurement here covers.

## First slice, core and page (2026-12-11)

| Measure | Value | How |
| --- | --- | --- |
| Core tests | all pass, 15 of 15 planted breaks caught | `cargo test`, `scripts/break_tests.py` |
| check.sh | passed in Chromium, Firefox and WebKit | `notes/runs/20261211-105748-check.sh-.log` |
| WebAssembly | 697 KB (170 KB at the baseline: serde over the bundle, retrieval and embeddings) | `scripts/build.sh` |
| `data/embed.json` | 3,576 KB, 9,917 words by 64 | `tools/embed/build.py` |
| Blind set, topic first (of 88) | word match 66, embeddings 60, both 68 | `cargo test --test app probe -- --nocapture` |
| Blind set, topic in top three | 79, 78, 82 | same |
| Blind set, passage from the topic's sources first | 48, 39, 45 | same |

## The page against its mockups, and the embedding table rebuilt (2026-12-11)

The rows above stand as measured; these replace them from here on (R3.14, R3.15).

| Measure | Value | How |
| --- | --- | --- |
| Planted breaks | 21 of 21 caught | `scripts/break_tests.py` |
| `data/embed.json` | 10,017 words by 64; every word in the data has a vector (a test) | `tools/embed/build.py` |
| Blind set, topic first (of 88) | word match 66, embeddings 60, both 68 | `cargo test --test app probe -- --nocapture` |
| Blind set, topic in top three | 79, 79, 83 | same |
| Blind set, passage from the topic's sources first | 48, 39, 46 | same |

## The Manim clips (P12), 2026-12-11

- 54 clips from 11 templates in `animations/`, one step each, light and dark. Rendering all 54 in both schemes takes about four minutes on this laptop (`tools/manim/build.py`).
- At the kit's sizes (1280 by 720, 50 frames a second) one scheme was 7,167,479 bytes. At 640 by 360 and 25 frames a second it is 2,790,454 bytes for light (2,067,470 of clips and 722,984 of final frames) and 2,737,858 for dark (R3.17). The largest clip is `explain-compound`, 136,445 bytes, and the smallest is `skipped` (dark), 16,798.
- The page now loads one scheme's 108 files at start-up (R3.16), on top of the data it already loaded (`embed.json` alone is 3,698,916 bytes).
- The explainers' numbers from `explain.rs`: the SEC's fee example ends at 20,841,303, 19,821,128 and 17,921,351 cents, which round to the source's $208,000, $198,000 and $179,000. $1,000 at 4% for 20 years is $2,191.11 compounded and $1,800 simple.
- Tests: 104 cargo tests and 25 Manim tests pass. 37 of 37 breaks are caught (36 at d09146c, then R3.23). `./scripts/check.sh` passes, with the browser check in Chromium, Firefox and WebKit (log `notes/runs/20261211-130046-check.sh-.log`).

## On a phone (P13), 2026-12-11

- First visit, measured by `tests/browser/measure_load.py` (Chromium with Playwright's iPhone 15 screen, empty cache, Chrome DevTools' Fast 3G and Fast 4G presets, median of three runs). Served plain: 7,650,420 bytes in 129 requests. With text gzipped, as GitHub Pages serves it: 4,734,816 bytes. `data/embed.json` is 3,698,916 bytes, 1,634,351 gzipped; the WebAssembly module is 739,738 bytes.

| | Fast 3G | Fast 4G |
| --- | --- | --- |
| before P13, plain: first paint (the clips loaded before the first draw) | 48.0 s; 47.7 s on the copy below | 9.5 s; 9.4 s |
| before P13, text gzipped: first paint | 31.6 s | 7.0 s |
| P13, plain: first paint / ready | 30.5 s / 48.1 s | 5.5 s / 9.5 s |
| P13, text gzipped: first paint / ready | 14.4 s / 32.0 s | 3.0 s / 7.0 s |

- "Before P13" with gzip was measured on a copy of the P13 build with the clips moved back before the first draw (a scratch copy; its second preload made its ready times meaningless, so only first paint is quoted).
- The home-screen icons: 180, 192 and 512 pixels square, 8,208, 8,858 and 23,836 bytes, opaque RGB (`tools/manifest.py --check`).

## The side chat's floor (T38 fix 2, R4.47), 2026-12-14

Measured with `cargo test --test app probe_floor -- --nocapture` on the 88 blind questions (`data/blind.json`) and 24 off-topic questions (`data/offtopic.json`, written and committed in 1b22430 before this was measured). The team's held-out questions (GP-Q47 A) weren't used.

| Set | A topic matched | Passage only, no topic | Nothing at all |
|---|---|---|---|
| Blind (88) | 87 | 1 ("what is a w-2 and a w-4": word match 0, closeness 0.52) | 0 |
| Off-topic (24) | 2 ("what time is it in tokyo", "how do I train my dog to sit") | 21 (word match 0 to 8.4M, closeness 0 to 0.70) | 1 |

No floor on a passage's own scores separated the one blind question from the 21 off-topic ones, so the chat now quotes only when a topic matches and otherwise says it can't find an answer and lists its topics. After the change: 22 of 24 off-topic questions get no quote, and 87 of 88 blind questions still do. The two off-topic questions that match a topic still get a quote; with two examples, tightening the topic thresholds would be fitting to them.

## Cleaner passages (T38 fix 3, R4.48), 2026-12-14

`crates/core/src/library.rs` `passages` now cuts a paragraph at its menu lines (at most 4 words, not ending like a sentence), drops a lone heading (one line under 10 words, with no sentence inside it and no period or colon at its end), and joins a lead-in that ends its paragraph on a colon to the next paragraph, the list it introduces.

| Both searches together | Topic first | Top three | Passage from the topic's sources first |
|---|---|---|---|
| Before (11be4e6) | 68 of 88 | 82 of 88 | 42 of 88 |
| After | 68 of 88 | 82 of 88 | 41 of 88 |

The passage figure counts where the first quote comes from, not whether it answers. Eleven blind questions changed their first quote (probe `probe_first_passage`). Most went from a heading or menu to an answer: "How are ETFs similar to mutual funds?" became the SEC's paragraph on what an ETF is, "Money deposited at FDIC-insured banks in:" became the FDIC's paragraph on bank failures, "Related Webpages / Apprenticeship.gov" lost its menu line, and the school-night hours question now gets the rule's lead-in with its list. Two answers got worse: "can i open a stock account if im 16" now opens on the brokerage page's notice about margin accounts, and "do college grads really make more money" on a paragraph about financial aid (both were weak before too). I haven't traced which question the passage figure lost.

## Fixed replies and the judges' questions (T40, P23 to P25, R4.54), 2026-12-14

The judges' four questions joined `data/offtopic.json` as new rows (28 in all). Measured with `probe_floor` and the core tests.

| Question | Before | After |
|---|---|---|
| "I'm really stressed about money and my parents are fighting about it" | a topic (word match 3.0M), an FDIC quote | the distress reply, no quote |
| "Should I buy Tesla stock?" | a topic (5.2M), a fees quote | the reply that the SI doesn't pick investments |
| "Should I buy bitcoin?" | a topic (2.2M), an investing-risk quote | the same reply |
| "What's the best video game to buy?" | a topic (2.2M, closeness 0.30), an investing-risk quote | unchanged |

Off-topic: 25 of 28 get no quote. Blind: none of the 88 gets a fixed reply; topic first, top three and the passage figure stay 68, 82 and 41 of 88. The lowest word score a blind question matches its topic with is 2.50M; a floor between 2.22M and 2.50M would turn the video game question away, but it rests on one question each side, so the thresholds are unchanged.

## The debt topic (T42, P41, R4.63), 2026-12-15

A 23rd topic, `debt`, joined the chat, and "card" and "debt" moved from the credit topic's words to it. Measured with `probe_blind_scores` and a probe of every blind question's first topic before and after (removed after use).

| | Topic first | Top three | Passage from the topic's sources |
|---|---|---|---|
| Before (P40, da93122) | 68 / 88 | 82 / 88 | 41 / 88 |
| With the debt topic | 67 / 88 | 82 / 88 | 41 / 88 |

The one question that changed is "can my boss pay me less cause im a teen": its first topic went from pay (right) to work rules. It isn't a debt question; adding a topic moved the fused ranking. The same 67 holds with or without the word move, so the words were moved for the debt questions, not for the score, and the blind set wasn't touched (GP-12). Debt questions checked by hand: "how do I get out of credit card debt", "I owe money on my credit card", "how do I pay off my debt", "how do I get out of debt" and "what is debt settlement" find debt; "is paying the minimum ok" finds pay (the minimum wage), because the minimum payments source isn't in the library (R4.63).

## Two more debt sources (T46, GP-Q55 B, R4.66), 2026-12-15

Blind set, both together: topic top-1 67/88 (unchanged), top-3 82/88 (unchanged), passage from the topic's sources 41 to 40. Words alone: top-3 77 to 78. With the minimum payments guide's one-line "big idea" in the saved copy, three questions' first passage came from it ("can my boss pay me less cause im a teen", "do i get overtime pay", "how do people pay for school without being broke forever"); that line is now cut out. Its explaining paragraph still comes first for the last two, which had come from `job-young` and `edu-cfpb-path`. Not tuned: the paragraph is about paying, and the questions say pay.


## What About shows (T38 fix 11, P33, R4.67), 2026-12-15

About now gives each retrieval's three figures, a line on what each one means, the floor's counts and the two fixed replies. The core counts the floor from `data/offtopic.json`, which the page now loads with the rest of the data. A question counts as quoted when no fixed reply comes first and a topic matches. The test `about_tells_the_whole_measurement` checks this line against the core's numbers, so it changes when they do:

About shows (P33): both together 67 first, 82 in the top three, a passage from the topic's sources 40 of 88; 25 of 28 off-topic questions get no quote; 87 of 88 blind questions get one.

## Loading again (T38 fix 12, P35, R4.67), 2026-12-15

Measured by `tests/browser/measure_load.py` as before (Chromium with Playwright's iPhone 15 screen, empty cache, Chrome DevTools' Fast 3G and Fast 4G presets, median of three runs), on the round 5 build with the debt pathway. Served plain: 8,440,057 bytes in 145 requests. With text gzipped, as GitHub Pages serves it: 5,241,862 bytes. `data/embed.json` is 3,811,251 bytes, 1,683,757 gzipped; the WebAssembly module is 873,955 bytes.

| | Fast 3G | Fast 4G |
| --- | --- | --- |
| P13 (2026-12-11), text gzipped: first paint / ready | 14.4 s / 32.0 s | 3.0 s / 7.0 s |
| P35, plain: first paint / ready | 32.8 s / 52.6 s | 5.9 s / 10.6 s |
| P35, text gzipped: first paint / ready | 15.0 s / 34.6 s | 3.5 s / 8.0 s |

- Since P13 the page fetches 16 more requests (the new clips and data) and about 0.5 MB more gzipped; first paint on Fast 3G is 0.6 s slower and ready 2.6 s slower. First paint still waits for `data/embed.json` (R3.25).
