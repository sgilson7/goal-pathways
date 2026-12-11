# Triage

Stage 7. One row per request after the person has used the build: a bug, a change, or a new idea, in the person's own words. Rows are numbered T1, T2 and so on, and each commit that answers one names it ("Fix the timer reset (T4)"). `C4 Verify against hand-computed cases`.

Compare at least one result with a case worked out by hand. **Severity** is *blocks use*, *wrong*, or *wanted*. **Cost** is the agent's estimate. **Disposition** is *done*, *open*, *declined* (with the reason), or *try* (built on a branch and published as a TRY commit that says how to undo it).

| # | Request, in the person's words | Expected | What happened | Severity | Cost | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | "increase the size of the source database that will be pulled from to also include publicly available modern scholarly works" (Sam, 2026-12-11) | The library holds research papers as well as federal pages, each quoted and dated | Not built: the journal's intake entry of 2026-12-11 reads it; waits on GP-Q18, GP-Q19 | wanted | medium | open |
| T2 | "place a large emphasis on modern money advice, like how to invest in safe things like ETFs" (Sam, 2026-12-11) | Investing, and ETFs and index funds in particular, gets the most room | Not built; waits on GP-Q20, GP-Q21. The app won't call any investment safe (R2.1) | wanted | medium | open |
| T3 | "there should be some faux chatbot like math happens built in that works as a RAG embedding service, where if you ask a question, it will pull a direct citation from one of the sources" (Sam, 2026-12-11) | A question gets a passage quoted word for word, found by retrieval with embeddings, on the device | Not built; waits on GP-Q22. Read as retrieval on the device, not a service (R2.2) | wanted | large | open |
| T4 | "and then link you to an interactive viewer in the app where you can view the source files" (Sam, 2026-12-11) | Each quote opens the app's saved copy of its source, with the passage highlighted | Not built; waits on GP-Q23 | wanted | medium | open |
| T5 | "every single transition, or animatable element in the tool that can be animated with manim should be" (Sam, 2026-12-11) | Manim clips for every animation whose content is fixed | Not built; waits on GP-Q24 (the Manim kit, tier 2) | wanted | large | open |
| T6 | GP-Q1: B, a youth team in Track II (Sam, 2026-12-11) | The Criteria tab and every rubric claim use `TRACK-II.md`; the students' part is settled | Recorded. How much I build is GP-Q26; P10 points at `TRACK-II.md` | wanted | small | open |
| T7 | GP-Q2: B, the team is registered (Sam, 2026-12-11) | R1.2 closes | Recorded; R1.2 done | wanted | small | done |
| T8 | GP-Q5: A, with the note "there should be a searching embedding language model like math happens" (Sam, 2026-12-11) | The chat's search uses an embedding model, on the device | M.A.T.H. Happens has no embedding model (its P7 wasn't built, its R2.15); read with T3 as GP-Q22's default A | wanted | large | open |
| T9 | GP-Q6: B, the plan is kept in this browser (Sam, 2026-12-11) | The saves kit keeps the plan; the privacy kit allows that one store | Recorded; P7 and P9 changed. The store holds step and source ids only, never the zip code, age or money | wanted | medium | open |
| T10 | GP-Q10: B, North Carolina sources after the federal ones (Sam, 2026-12-11) | NC entries in the library, shown when the zip code's state is NC | Recorded; P2 changed | wanted | medium | open |
| T11 | GP-Q13: B, the team tries it themselves and writes down what they notice; no data from anyone else (Sam, 2026-12-11) | No study and no data kept; the team's notes come back as triage rows | Recorded | wanted | small | open |
