# Handoff

Stage 9, written by the agent. `C5 Consolidate in your own words`. A fresh session starts from this file, not from memory.

Commit: (none yet)

## What this is

Five sentences at most: what the tool does, for whom, and where it lives.

## Rules that hold it up

The rules that break silently if a later change ignores them, and the test that guards each.

## Shape of the code

Where each kind of thing lives, in a short table.

## Commands

Build, test, check, publish, and the probes, with what each prints when it passes.

## What will bite within the hour

What a new session gets wrong first.

## The journal

Where the design journal is, its link if it is published, and its newest entry.

## Open for the person

Every `SECOND-ORDER.md` row with status *person*, by number, with what the person has to decide or supply. `scripts/notebook_check.py` fails while one is missing.

- R1.1: Track II (GP-Q1 B); how much I build, with the Supervising Adult (GP-Q26).
- R1.4: a proposal for Builder: check that a kit changing a default has a change-table row.
- R1.5: a proposal for Builder: digest.py refuses a folder that doesn't exist.
- R1.6: a proposal for Builder: digest.py caps its generated sections.
- R1.9: confirm federal pages may be saved in `sources/` (GP-Q17).
- R1.11: read the glossary terms and the money-promise phrases before P1 holds them.
- R2.4: confirm the licence of each scholarly work and of the embedding table before either ships (GP-Q18, GP-Q22).
- R2.7: choose the broad index ETFs the app names as examples (GP-Q20 B).
- R2.8: confirm with the team's Supervising Adult that you building the app fits Track II (GP-Q26 A).
- R3.3: check `data/zip3.json`'s state ranges against a USPS list; I wrote them from memory.
- R3.6: confirm the embedding model's MIT licence (minishlab/potion-base-2M) in `LICENSES.md`.
- R3.11: the Criteria tab's rows the team writes: relevance, the narrative, the media.
- R3.16: every clip now loads at start-up (about 2.8 MB more on a first visit) so the clips fetched don't show the server which card or topic someone is on; the browser check now skips in-memory `blob:` reads. Confirm both.
- R3.18: the explainer clips' two $1,000 example starts and the labels drawn inside them (listed under the notebook's strings).
- R3.22: a proposal for Builder: `break_tests.py` running a non-cargo check through `run`.
- R4.12: GP-Q37, whether the About credit takes Astra's line (it would change GP-Q3 A); GP-Q38, what to do with the five lines the checks refused.
- R4.14: check the step facts Astra flagged against their sources.
- R4.17: two closed steps that still don't stand alone (the Roth IRA yearly limit, overdraft).
- R4.18: a proposal for Builder: the journal check breaks a tie between same-day live entries by page order.
- R4.19, T26 to T30: the team's second notes, read on the journal's Round 4 page. Plan A (GP-Q40 to GP-Q42 A) is built: T26 in de0403e, T27 to T30 after it (R4.20 to R4.23); neither is deployed.
- R4.25, R4.26: system tests in `tests/system/` (24 plans, 313 checks in Chromium and WebKit as an iPhone). Run `.venv/bin/python tests/system/run.py` before each deploy; it isn't part of check.sh.
- R4.64: read the debt pathway's words, its pick and its topic's match words (T42), and the two steps GP-Q55 B added (R4.66).
- R4.56: the word lists that pick the distress and buying replies, for you to read.
- R4.46: the 2027 deadline (December 23, 5:00 pm Eastern; registration December 18), the original-content rule (line 186), and moving `../criteria-2027/` into `refs/criteria/`. The Criteria tab now scores the 2027 Standard Track (P34, R4.67).
- R4.41, GP-Q45 to GP-Q47: the fold-in guide's questions (start the twelve fixes; the chat asks before changing the plan; how many questions the team writes).
- R4.36: send Astra `review/astra/goal-pathways-judge-kit.md` (judge the live site under Tracks II, I, III(a), III(b)); save her reply as `review/astra/goal-pathways-judge-reply.md`.
- R4.34, GP-Q44: three of Astra's new lines were refused by the glossary test and still show my text; send them back, swap a word, or keep mine?
- R4.29, GP-Q43: may the app quote Microsoft's careers post on resumes (not openly licensed, 2018)?
- R4.24: read plan A's 12 new sources and five pathways (drafts), the CFNC licence, the Next NC page's school year, and the seventh question's 17 pick labels.
- R4.73: ask the team who tested the fourth prototype; testing beyond the team needs IRB approval first.
- R4.78: "Start at a community college" quotes a CFPB sentence with the source's typo ("start att community college"); keep the quote, or cite the step without one?
- R4.79: read which cards each optional answer brings forward, and the 24 example jobs picked from My Next Move (four for each interest).
- R4.89: read the 11 places and six diagrams in `data/art-kit.json` (written out in `review/astra/art/part-*.md`) before the pictures kit goes to Astra.
- R4.94: before the pictures are deployed, look at the four that could read as money: the jar of coins on the Investing cover and the first 529 panel, and the building with columns on the Education cover and the community college panel (`web/art/`). GP-Q64 to GP-Q66 are built on their defaults until answered.
- R4.84: two older strings read oddly: the helper line "Help from The tool suggests…" on "Work out what you'd owe", and "How education relates to pay" saying its sentence twice in the plan. Say how each should read.
- R4.15: a proposal for Builder: check.sh fails when a break row's text no longer occurs exactly once in its file. R4.69 found seven such rows on 2026-12-15.
- R4.3: the 49 steps' headlines and lines and the 48 line icons are mine; read them against the sources (every one is in `review/astra/goal-pathways-text-kit.md`, with its source's quote above it).
- R3.28: the home-screen icon I drew (`web/icons/icon-512.png`): three steps rising to a flag on a card. Say if it should change.
- R3.29: a proposal for Builder: the boundary scan's `web_files` reads every file under `web/` as text and stops on an image; this project skips `.png` and checks each is a real PNG.

## Mistakes so far

By system, from `SECOND-ORDER.md`, with the rule each one produced.

## What passed

The last lines of `./scripts/check.sh` and `./scripts/count-tests.sh`, with the date and commit.

2026-12-15, round 5 through phase 3 (the commit after 9a95b32): `./scripts/check.sh` ends "BROWSER CHECK PASSED in chromium, firefox, webkit, webkit-iphone, webkit-ipad" and "BUILDER CHECK PASSED". `./scripts/count-tests.sh`: 151 passed, 0 failed, 0 ignored. System tests: 305 of 313 in Chromium and WebKit as an iPhone; the 8 that failed were three plans counting the plan as a list (R4.70), and after the fix those plans pass 48 of 48. `python3 tools/tokens.py`: | 2026-12-15 13:10 | c914684d | 2356 | 152k (call 47) | 366k | 191k | 17 | 445.5M | 15% |

2026-12-15, round 6 phase 1 (P45, P42's cap, P47): `./scripts/check.sh` ends "BROWSER CHECK PASSED in chromium, firefox, webkit, webkit-iphone, webkit-ipad" and "BUILDER CHECK PASSED". `./scripts/count-tests.sh`: 152 passed, 0 failed, 0 ignored. System tests: 317 of 317 in Chromium and WebKit as an iPhone. Break rows: 193, the 12 new ones caught.

2026-12-16, round 6 phase 2 (P44, P43, P42's four pathways, P46): `./scripts/check.sh` ends "BROWSER CHECK PASSED in chromium, firefox, webkit, webkit-iphone, webkit-ipad" and "BUILDER CHECK PASSED". `./scripts/count-tests.sh`: 158 passed, 0 failed, 0 ignored. System tests: 314 of 314 in Chromium and WebKit as an iPhone. Break rows: 207, the 14 new ones caught, and the seven that had drifted re-pointed and caught (R4.83).

2026-12-16, Astra's pictures (T55, 825579d): `./scripts/check.sh` ends "BROWSER CHECK PASSED in chromium, firefox, webkit, webkit-iphone, webkit-ipad" and "BUILDER CHECK PASSED". `./scripts/count-tests.sh`: 161 passed, 0 failed, 0 ignored. System tests: 314 of 314 in Chromium and WebKit as an iPhone. Break rows: 219, the eight new ones caught.

## The next action

Round 6 phase 2 is live from 3fe0ebd, with the scroll fix (R4.86) and the reworded optional questions (R4.87). Astra's pictures (T55) are live from fe5952a; the live check passes in five engines and all 388 files match. Sam answers GP-Q64 to GP-Q66 and closes R4.94. Sam reads the person rows from this round: R4.73, R4.78, R4.79, R4.84, R4.89, R4.94.
