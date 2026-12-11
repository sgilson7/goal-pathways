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
