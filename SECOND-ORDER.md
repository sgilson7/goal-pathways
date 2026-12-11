# Second-order notebook

Stage 6, kept by the agent as the work happens, not afterwards. `B3 Build in self-questioning`.

The code and tests are the work; this file is the record about the work. It is where a decision the agent made alone, an assumption that turned out wrong, or something only the person can do becomes visible to the person. With the plan approved in advance, it is the main place those decisions surface before the person uses the tool. [`docs/procedure.md`](https://github.com/sgilson7/builder-setting/blob/main/docs/procedure.md#the-second-order-notebook) says why.

One row per assumption, surprise or open item. **Kind** is *divergence* (what was assumed, what turned out to be true, what changed), *finding*, or *worklist* (the person's to do). Number rows by round (R1.1, R1.2, then R2.1 after the first triage) so a later round does not renumber an earlier one. **Rule** is the rule the row produced for later sessions, and where it now lives (`CLAUDE.md`, a test, `tests/breaks.json`), or blank. **Status** is *done*, *open*, or *person*; every *person* row is named in `HANDOFF.md`. `scripts/notebook_check.py` checks the form of each row and that the notebook is not empty once `PLAN.md` holds a decision, not what the rows say.

| # | Kind | Assumed or found | What is true | What changed | Rule | Status |
| --- | --- | --- | --- | --- | --- | --- |
| R1.1 | finding | The team is educators in Track III(b), like the other two tools (Sam's default). | Track III(b) is for a tool "to manage some aspect of their classrooms (teaching, communication, efficiency)" (`refs/criteria/TRACK-III.md:30-33`). An app that plans a user's money, job and school goals fits Track II's "phone apps, websites" (`TRACK-II.md:47-51`) more plainly, and the email's voice doesn't say who wrote it. | Built on the default; asked as GP-Q1 with the rubric lines. If Track II, the students must build it (`TRACK-II.md:47`), which changes how much I do. | | person |
| R1.2 | worklist | Registration is open through December 18, 2026 (`CYCLE-2027.md:4`). | Whether the team is registered isn't known, and I contact no one. | GP-Q2; Sam asks the team. | | person |
| R1.3 | finding | Cyber Academy lends an accuracy pass I could port. | It's a plan row (`si-challenge-lesson/PLAN.md:10`); no `accuracy*` file exists in that project on 2026-12-11. | The library takes the row shape (claim, source, date, quote) and `scripts/library_check.py` takes the crosswalk's quote check. Nothing to port from the pass itself. | `PLAN.md` P2 | done |
| R1.4 | finding | M.A.T.H. Happens records the kits it copied in its change table. | Its `BUILDER-SPEC.md` change table is empty, though the privacy and mobile kits changed D4 and D7 there. | This project fills its table when a kit comes in (P9). Proposal for Builder: `journal_check.py` could fail a *use* kit row that changes a default when the change table has no row for it. | `PLAN.md` P9 | person |
| R1.5 | divergence | `tools/digest.py ../../MathHappens/math-happens` reached the project. | The path was wrong (two levels up from `GoalPathways/`, not one), and digest.py wrote a digest of a folder that doesn't exist ("not deployed", "Core modules: none") without an error. I caught it from the 593-byte file and wrote it again with absolute paths. | Proposal for Builder: digest.py refuses a folder that doesn't exist or has no `BRIEF.md`. | | person |
| R1.6 | finding | A digest has room for "What to copy". | digest.py's own sections (the quoted description, every journal entry's first line) took about half of M.A.T.H. Happens' 6,000-character page, so its "What to copy" was cut three times to fit. | Trimmed the generated parts. Proposal for Builder: digest.py caps its generated sections so "What to copy" keeps at least half the page. | | person |
| R1.7 | finding | The project was ready for the browser check. | It had no `.venv`, so check.sh's step 9 had no Playwright. | Ran the project's own `scripts/setup.sh` (2026-12-11). | | done |
| R1.8 | finding | Mockups could be screenshotted with this project's Playwright. | It wasn't installed yet when I drew them, so I used M.A.T.H. Happens' `.venv` Python, read-only, to render the SVGs for a look. Nothing in that project changed. | Later pictures use this project's `.venv`. | | done |
| R1.9 | worklist | The library is read by me from federal pages. | Reading a page is a network step on my side (the app makes none), and federal pages are generally public domain, which is Sam's to confirm before copies sit in `sources/`. | GP-Q17. | | person |
| R1.10 | divergence | The intake takes any age. | Sam's default users are 14-18, but a younger sibling or an adult may open it. I chose to accept whole ages 13 to 120 and refuse under 13 with a next step, because the pathways and sources are written for teenagers and up. | `PLAN.md` P3; GP-Q4 can change it. | `PLAN.md` P3 | open |
| R1.11 | worklist | The glossary's terms and the money-promise phrases are mine. | They're lists a reader will see, or that decide what a reader sees (rule 12). | Sam reads both before P1 holds them (`PLAN.md` P1). | | person |
| R1.12 | worklist | The mockups' words are drafts. | Every word in the four mockups and the run animation is mine; none is in `data/` yet. | They're for Sam and the team to react to; strings for `data/` will be listed below as they're written. | | open |

## Strings written by the agent

Each reader-visible string the agent wrote, with its key, for the person to read.

| Key | String |
| --- | --- |
