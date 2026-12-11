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
