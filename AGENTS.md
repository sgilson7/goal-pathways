# Instructions for a coding agent in a Builder project

`CLAUDE.md` holds the same rules for agents that read that file instead.

## Where code goes

1. Read `BRIEF.md`, `BUILDER-SPEC.md` and `GLOSSARY.md` before changing code.
2. The core (`crates/core`) owns every application decision and performs no input or output. Scripts and tools that need a rule read the core's output; they do not recompute it.
3. The shim (`crates/shim`) translates values and decides no application behaviour.
4. The page (`web/`) draws what the core returns and does not reproduce a core rule. The core describes the screen (`ui`) and takes settings, screens and flags through one function (`act`). Presentation numbers go in `data/*.json`; shaders go in `data/shaders/` and take rule values as uniforms.

## How to work

5. Run `cargo test` after each meaningful core change.
6. For each new behaviour test, add a row to `tests/breaks.json` and run `python3 scripts/break_tests.py`: the test must fail with its behaviour broken. Work expected values out by hand; never compare a value with the function under test. When a test needs a workaround to pass, the workaround is the finding: record it.
7. Keep `SECOND-ORDER.md` while you work: one row per assumption, surprise, divergence from the plan, or item the person must do, written when you notice it. It is how the person sees what you decided alone. A row that produced a rule names where the rule now lives; a row with status *person* is named in `HANDOFF.md`.
8. A scripted edit that replaces text asserts that it matched. A count in a document comes from `./scripts/count-tests.sh`.
9. Do not deploy unless `BRIEF.md`'s Autonomy paragraph says you may. Deploying is otherwise the person's decision (stage 8).
10. Before handoff, run `./scripts/check.sh` and record the result in `HANDOFF.md`. At handoff, prepare a Builder catalog entry for a new project or update the entry for an existing one. Include the project name, what it does, who built it, its relationship to Builder, its status and a public link if it has one. Ask the creator before sharing private project details. If the creator permits a public entry, submit it to the central Builder project catalog and regenerate the README there. Record a pending entry in the handoff when you can't submit it yet.

## Words

11. Use each term in the sense `GLOSSARY.md` gives it, and never a word from its `Not:` line. A new term gets an entry before it appears in a string.
12. Reader-visible text follows `TONE.md`. A string that looks wrong is reported in `SECOND-ORDER.md`, not repaired. A string you write yourself is listed at the foot of `SECOND-ORDER.md` for the person to read. A list you generate that a reader will see (names, labels, word lists) is a worklist row for the person.

## The design journal

13. Keep the design journal unless `BRIEF.md`'s Journal section says `none`. Start it with `python3 tools/journal/new_journal.py`; it lives beside the project (by default `../<this folder>-journal/`) as its own repository and is never pushed. `tools/journal/ENTRIES.md` says what each kind of entry holds. Show each moving part of the build (a request through the system, a turn of the loop, a deploy, a tree choosing) as an animation, not a still: a scene in the journal's `flows/`, placed by `python3 tools/journal/animate.py`, with its steps taken from the code or a run wherever they can be.
14. Before writing `PLAN.md`, open every project `BRIEF.md` names under References (its digest, when it has one), then write the journal's opening entry: read Builder (through the start pack, rule 19), the brief and those references back to the person, with numbered rules and what holds each, the kits you will use (rule 26), the question prefix, where you stop, and your questions. When the person answers, each rule that applies to every later session goes under "Rules agreed for this project" below, and each rule the core can enforce becomes a test.
15. Every decision put to the person, visible change, divergence from the plan and deploy gets a journal entry when it happens, citing its rows (T4, R2.3, XX-Q5). Never remove an entry. `scripts/journal_check.py` checks the form; commit in the journal's repository after each change, and republish it if it has an address.
16. Put questions to the person as answer chips in the journal (`decisions.json`, drawn by `tools/journal/decisions.py`), each with a default, never as a list to answer in chat. When the person says the answers are in the journal, read them there and record them with `decisions.py --answers`.

## Cost

17. Work as one agent unless `BRIEF.md`'s Autonomy paragraph names subagents. A question that offers them gives a token estimate. A subagent's brief says it runs no browser check; the coordinator merges several parts and runs one.
18. While iterating, run `./scripts/quick-check.sh`, which runs only the tests the changed files touch. `./scripts/check.sh` stays the check before a handoff, a deploy or a publish.

## Context

Each model call re-reads the whole context, so what is read once is paid for on every later call. These rules change how Builder and your own work are found and carried, not what Builder asks (`docs/context.md`).

19. Read Builder through its cards. Start with `python3 tools/ask.py --start`, and ask `python3 tools/ask.py "question"` (`--code` for code) before opening a Builder document or source file. Open a file only where a card points, and only the lines it names. Read `CLAUDE.md`, `BRIEF.md`, `BUILDER-SPEC.md` and `GLOSSARY.md` in full as rule 1 says. Cite cards as `card:<id>`.
20. Read an earlier project through its digest (`tools/digest.py`), not its transcripts. When a reference has none, write one, fill in its "What to copy", and read the project only for what the digest names. When "What to copy" names code for something you are building, open those lines and port them with their constants and tests; do not rewrite them from the digest's summary. Writing it afresh instead needs a `SECOND-ORDER.md` row saying why.
21. Keep `STATE.md`: rewrite it at each milestone (a stage boundary, a finished feature, a deploy), after each request you record in `TRIAGE.md`, and before a handoff, naming the latest commit. When the context passes about 200k tokens (two thirds of the 300k compaction cap `.claude/settings.json` sets; the after-tool hook says so; `python3 tools/tokens.py --print` shows it), rewrite it, commit, and ask the person to type `/compact`: you cannot compact yourself. After a compaction or in a new session, read `STATE.md` (the after-compaction hook prints it) and do not re-read files it already summarises. `scripts/context_check.py` fails when `TRIAGE.md` changed after `STATE.md` was last rewritten.
22. `./scripts/check.sh` and `./scripts/quick-check.sh` keep their full output in `notes/runs/` and print only a summary; run any other long command through `./scripts/quiet.sh`. Read a log only for what the summary leaves out (`BUILDER_LOUD=1` prints everything). A failed approach becomes a `SECOND-ORDER.md` row saying how it failed.
23. Before a handoff, run `python3 tools/tokens.py` and quote its row in `HANDOFF.md`.
24. Get your own work back by pointer, not by re-reading it. In `STATE.md`, name the files and line ranges the next step needs (`path:line`), not their contents. After a compaction or in a new session, open only those lines; before reading a long file again, read its outline (`grep -n "^def \|^fn \|^## "`) and open only the part you need.
25. Change a file of more than about 200 lines with edits, not by writing it again whole: a whole rewrite sends all of it again, and it stays in the context. When a rewrite is really needed, add a `SECOND-ORDER.md` row saying why.

## Kits

26. Before the opening entry, run `python3 tools/kits.py --match`. It proposes kits from the description's words and says what each needs before it is copied; it does not decide. Read each candidate's card, add any kit the words missed, and put every candidate in the opening entry's Kits table (`tools/journal/ENTRIES.md`) as *use*, *ask* (waiting for the person's answer, with a chip) or *out*, each with a reason in the person's terms. Copy a kit above tier 0 only with the permission its row names: the brief names it, Autonomy's Kits or Plan line allows its tier, or the person answered its chip. A tier 3 kit always waits for an answer. A kit waiting in *ask* does not stop the build: build what does not need it. `scripts/journal_check.py` checks the table against the brief and the project's files.

## Rules agreed for this project

Agreed 2026-12-11 (journal entry `2026-12-11-agreed`; rules GP-1 to GP-19 and their reasons are in the journal's opening entry). Each answer is Sam's, chosen on the answer chips. Round 2 (GP-Q18 to GP-Q26) was answered the same day; its rules follow the first list.

- GP-Q1 B: a youth team, Track II. Every claim about the rubric cites a line of `../refs/criteria/TRACK-II.md` (GP-17); the Criteria tab uses it. How much the agent builds waits on GP-Q26. GP-Q2 B: the team is registered.
- GP-Q3 A: Sam is credited as the tool's builder, outside the team; Builder and Claude are listed as AI tools.
- GP-Q4 A: users are high school students, 14-18. A step someone under 18 can't take alone says who has to help (GP-6).
- GP-Q5 A, with Sam's note: a library of public sources chosen ahead of time, searched on the device; no generative model, and every reply comes from data. The search uses an embedding model on the device as well as the word match (T8; which kind is GP-Q22). No hosted model, no server.
- GP-Q6 B: the plan may be kept in this browser through the saves kit's one store, holding step and source ids only, never the zip code, age or money. Nothing else is stored and nothing a user types leaves the device; the privacy kit holds the rest (GP-13).
- GP-Q7 A: the core turns the zip code into a state on the device; the zip is never shown again, kept or written into the plan.
- GP-Q8 A, GP-Q9 A: the email's five goals in three decks (education, managing money, job opportunities); GP-Q21 may add an investing deck.
- GP-Q10 B: North Carolina sources come after the federal ones.
- GP-Q11 A: "Goal Pathways" is a working name and stays off any public page until Sam says. GP-Q12 A: GitHub Pages under sgilson7.github.io, repository `goal-pathways`; deploying still waits for a PERMISSIONS line.
- GP-Q13 B: the team tries it themselves and writes down what they notice; no data is collected from anyone else. Any study waits for IRB approval.
- GP-Q14 A: the blind request set is written by one fresh subagent given only the topic names and who the users are, opening no file. Never edit a request to raise the score (GP-12).
- GP-Q15 A: a source read more than 365 days before the library's `checked` date fails a test (GP-4).
- GP-Q16 A: phones and Chromebooks, with the mobile kit.
- GP-Q17 A: the agent drafts library entries and steps from the pages, quoted and dated; each stays marked draft until Sam or the team reads it, and no draft is deployed.
- Reviewed, 2026-12-25 (T57, R4.99): Sam said the student team has reviewed every line of the app, so every library entry is `draft: false`, no draft line shows, and the Criteria tab has no "Still needed" lines. A source or step added later starts as a draft until Sam or the team reads it.
- Standing from the brief: advice is general and sourced, never a pick of a particular investment and never a promise (GP-7, rewritten by GP-Q20 B below); no one on the team is named anywhere (GP-18); no contact with the team or the challenge, and no push, publish or deploy without a PERMISSIONS line (GP-19).
- Round 2, agreed 2026-12-11 (journal entry `2026-12-11-agreed-round2`):
- GP-Q18 A, GP-Q19 A: research papers join the library only if public domain or openly licensed (CC BY, CC0), published 2016 or later; each licence in `LICENSES.md`, confirmed by Sam (R2.4).
- GP-Q20 B (T12) rewrites GP-7: advice is general and sourced. A few broad index ETFs may be named as examples of a kind, chosen by Sam (R2.7). They're the same for every user, never chosen from a user's answers, and never ranked, called best or called safe. Each sits beside its source and the line that any investment can lose value. No string promises a money result.
- GP-Q21 A with Sam's note (T13): an investing deck, shown first when investing is a goal; the library's entries and the chat's topics split evenly across the decks (R2.9).
- GP-Q22 A: the chat quotes a passage word for word, found in the core by the ported word match and a static embedding model (word vectors distilled from a sentence-embedding model, quantized to whole numbers offline), both scored on the blind set; never generated text.
- GP-Q23 A: the source viewer shows each source's saved copy as text with the quoted passage highlighted, its URL, date read and licence; "Open the original" leaves the app only on a tap.
- GP-Q24 A: every animation whose content is fixed in data is a Manim clip (the Manim kit); what comes from a user's answers is drawn live in the clips' style; words stay as text beside every clip; reduced motion shows final frames. Clips live in `media/`.
- GP-Q25 A: the first slice is all of it at small scale (about 20 federal pages and 5 papers, four decks, cited retrieval, the viewer, Manim from the start). GP-Q26 A: the agent builds; the team designs, chooses and tests, and Sam confirms with the Supervising Adult (R2.8).
- Deploy, 2026-12-11 (T17, R3.30): Sam said "publish now please", then "deploy now override that". The app may be deployed to GitHub Pages under sgilson7 (GP-Q12 A), overriding GP-Q17 A's "no draft is deployed" (each step still says it's a draft) and GP-Q11 A (the working name "Goal Pathways" may appear on the page). The journal stays unpublished. Pushing, creating the repository and the publish script stay on the agent's deny list, so Sam runs them; after each deploy the agent runs the browser check against the live address (`BUILDER_ORIGIN`).
- Round 4, agreed 2026-12-13 (journal entry `2026-12-13-agreed-round4`):
- GP-Q41 A (T27): the app names no bank, credit union or other money firm. Money steps say what to look for in an account (insured, no monthly fee, low or no overdraft fee, an account a teen can open with an adult) and how to check that a bank or credit union is insured, from federal sources. GP-Q20 B's ETFs stay the only named examples.
- GP-Q42 A (T27): no job listings, and the app stays off the network. Job steps name where to search as a source, like any other, and resume steps come from federal and state sources.
- Fold-in, agreed 2026-12-14 (journal entry `2026-12-14-agreed-fold-in`):
- GP-Q46 A (T38): an answer in the side chat never changes the plan. When a question matches a topic, the answer offers an "Add this to my plan" button; only that button (or its key) puts the topic's steps first. GP-Q45 A: the guide's twelve fixes, in order. GP-Q47 A: the team writes 32 held-out questions, never shown to the agent before the build is frozen and never used to tune it.
- 2027 rules, agreed 2026-12-14 (journal entry `2026-12-14-agreed-2027`):
- GP-Q48 A (T40): the team enters the 2027 Standard Track. This replaces GP-Q1 B's Track II: every claim about the rubric cites a line of the 2027 Guidebook for Participation (`../criteria-2027/guidebook-2027.txt`, lines 809-848 for the Standard scoring guide), and the Criteria tab moves to it (GP-17 as rewritten).
- GP-Q49 A (T40): a question holding words of distress or harm gets a fixed reply before any search: the SI can't help with that, and a parent, guardian or school counselor can. No help line is named until the team picks one and cites its source. The reply never quotes a passage and never changes the plan.
- The team's final revisions, agreed 2026-12-15 (journal entry `2026-12-15-agreed-team-final`):
- GP-Q54 A with Sam's note (T44, T45): the app's name on the page is "Team FinancialForce", in the header at the top left and in the browser tab, so it reads as the team's name, not a product's (R4.59). This replaces "Goal Pathways" on the page (GP-Q11 A); the repository, the address and the journal keep goal-pathways. GP-Q52 A: the plan opens one step at a time, with "See all steps" for the list. GP-Q53 A: dealing with debt is a pathway in the managing money deck, with a chat topic.

## Stopping

Write the journal's opening entry, then `PLAN.md` from the brief, and stop until the person has read it, unless `BRIEF.md`'s Autonomy paragraph approves the plan in advance. When a rule in `BUILDER-SPEC.md` seems to block the work, stop and say so in a worklist row; do not loosen a check to make it pass. When a request is refused on safety grounds, leave the feature out and say so; do not reword the request to get past the refusal.
