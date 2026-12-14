#!/usr/bin/env python3
"""A kit to judge the live site against the 2027 Presidential SI Challenge
rubric, under the Standard and Trailblazer tracks (T39, R4.45).

    python3 tools/astra/judge2027.py review/astra/goal-pathways-judge-kit-2027.md

The 2027 Guidebook for Participation (October 2026) replaced the 2025-26
tracks: students now enter a Standard Track or a Trailblazer Track. Every
rubric line in the kit is copied from the guidebook's text
(../criteria-2027/guidebook-2027.txt, pdftotext -layout of
https://orise.orau.gov/si-challenge/documents/guidebook.pdf, read 2026-12-14),
word for word, with its line number. The criteria and points below are typed
from the scoring tables; tests/astra_check.py reads the points back out of
those tables and fails when they differ, or when a quoted line isn't the
guidebook's. judge.py keeps the 2025-26 kit for comparison.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GUIDE = ROOT.parent / "criteria-2027" / "guidebook-2027.txt"
SOURCE = "https://orise.orau.gov/si-challenge/documents/guidebook.pdf"
SITE = "https://sgilson7.github.io/goal-pathways/"

# (title, first line, last line) of the guidebook text, inclusive.
COMMON = [("What the student tracks are", 118, 126),
          ("Who's on a team, what's submitted, and when", 145, 206),
          ("The dates", 466, 475),
          ("What's submitted, and what comes after the state round", 496, 525),
          ("The video", 778, 800)]

# id, heading, submission requirements, scoring guide, criteria (name, points) in the table's order, how to read it
TRACKS = [
    ("S", "Standard Track (Student)", (531, 603), (809, 848),
     [("Objective Definition and Relevance", 10), ("SI Solution", 20), ("Research and Accuracy", 15),
      ("Safety", 10), ("Process and Learning", 15), ("Use and Validation of SI Concepts", 10),
      ("Originality and Creativity", 10), ("Video Quality", 10)],
     "Every project that isn't both national and novel goes here (lines 611-612). The scoring guide calls the entry "
     "a proposal; this team has a working site, so the site is the proposal's evidence. Score it the hardest."),
    ("T", "Trailblazer Track (Student)", (609, 689), (854, 903),
     [("Research Supporting Novelty", 15), ("Challenge Definition and National Relevance", 10), ("SI Solution", 20),
      ("Process and Learning", 15), ("Use and Validation of SI Concepts", 20), ("Safety", 10),
      ("Video Quality", 10)],
     "Open to middle and high school teams whose project has nationwide impact and is new or unique (lines 611-612). "
     "Do the eligibility check first. If the entry fails either part, say so, then score it anyway so the team can "
     "see what the track would ask."),
]

HEAD = f"""# Goal Pathways: judge it against the 2027 Presidential SI Challenge rubric

You're a judge for the Presidential SI Challenge, the 2027 cycle. Your job is to review one entry's website, {SITE}, the way a judge would, and score it with the 2027 guidebook's own scoring guides, for both student tracks: the Standard Track and the Trailblazer Track. Sam reads your reply, and the team will use it to decide which track to enter and what to fix before they submit. This is a practice review: nothing you write is sent to the challenge.

## What you're looking at

- **The entry.** A high school youth team in North Carolina. Their site helps students aged 14 to 18 plan for investing, school, managing money and a first job. You answer a few questions, swipe through decks of pathways, and the pathways you keep become one plan. Every step cites a public source, and a side chat answers questions by quoting a source word for word. The team hasn't chosen a 2027 track yet.
- **What you don't have.** A full entry is one PDF (a title page, a summary, the objective, the solution, safety, learning achievements, next steps, references; the Trailblazer Track adds research supporting the novel approach) and a link to a video of at most 4 minutes (the lines below). Neither is written yet. You have only the website. Where a criterion is scored mostly from the PDF or the video, score what the site alone shows, and say what the PDF or video would have to add.
- **Which rubric.** The 2027 Guidebook for Participation, dated October 2026, from {SOURCE}. The lines below are its text. Projects are due December 23, 2026 (line 202).
- **Who made it.** Read the site's About screen for who built it and with which tools. Line 186 asks that the project's content be original and made for the Challenge after August 1, 2026, and line 796 that the video's content be made by team members. Say plainly what an eligibility and compliance screening (line 194) might question, from what the site says. Don't guess at anyone's identity.
- **The build.** Note the line at {SITE}build.txt when you start; it names the version you reviewed.

## How to review

1. **First, as a student who hasn't read anything.** Open the site on a phone, or in a window about 400 pixels wide. Before you open About or Criteria, use it the way a 16-year-old would: answer the questions with made-up answers, swipe, make a plan, tick a step, ask the side chat something. Write down what you did, what you expected, and every place you got stuck or confused. Then do it once more with different goals.
2. **Then read About and Criteria.** About says how the SI works. Criteria is the team's own scoring against an older guide (the 2025-26 Track II), with what they think is still missing. Judge for yourself; don't copy their view, and note where it no longer matches the 2027 rubric.
3. **Check accuracy, as a judge checking validation would.** Open at least five steps, tap View source, and check that the step's words say what the quoted passage and the saved page say: the same ages, amounts, dates and conditions. Ask the side chat at least five questions a student would ask, and judge whether the passage it quotes answers the question.
4. **Check safety, which the 2027 rubric scores on its own.** What does the site do for users' physical and emotional safety and for data security? Look at what it stores, what it sends, what it says to a student under 18, and what it does with a question it can't answer.
5. **Score every criterion of both tracks.** Each score cites the guidebook line or lines of its criterion, and names the screen and what you did that the score rests on. If the site shows nothing for a criterion, write "not seen" and score what is there; don't guess what the team might say.
6. **Be the strict judge.** Say what would cost points. Praise only what you can point to.

## Rules

- Don't contact the challenge, email any address in the guidebook, join a meeting link, register or submit anything.
- Don't name anyone on the team, or guess who they are.
- Type only made-up answers: an age from 14 to 18, any amount, a North Carolina ZIP code like 27601. The site keeps answers on the device, but don't type anything real anyway.
- Any claim about the President's or the Administration's priorities names its source.
- The guidebook lines below are quoted word for word, with their line numbers. Cite them as "line 813"; don't reword them.
- Write your reply in the form at the end of this kit, and anything else under "Notes for Sam".

## The rubric, word for word

Lines of the text of the 2027 Guidebook for Participation (October 2026). The page footers are the PDF's.
"""


def lines(a, b, text):
    return "\n".join(f"{n:>4}| {text[n - 1]}".rstrip() for n in range(a, b + 1))


def block(title, a, b, text):
    return f"\n### {title} (lines {a}-{b})\n\n```\n{lines(a, b, text)}\n```\n"


def form():
    out = ["\n## Your reply\n",
           "Fill in every field. A score is a whole number from 0 to the criterion's points.\n",
           "### Build reviewed\n\nThe line from build.txt:\n",
           "### As a student who hadn't read anything\n\nWhat you did, what you expected, and where you got stuck "
           "(both tries):\n",
           "### Accuracy checks\n\nFor each step: its headline, its source, and whether the step says what the "
           "source says (yes, partly, no), with the words that differ:\n",
           "### Side chat questions\n\nFor each: your question, the start of the passage it quoted, and whether "
           "that answers it (yes, partly, no):\n",
           "### Safety, as the site shows it\n\nWhat it stores, what it sends, what it says to a student under "
           "18, and what it does with a question it can't answer:\n",
           "### Eligibility and compliance\n\nWhat a screening under lines 186, 194 and 796 might question, from "
           "what the site says, and what the PDF would need to say:\n"]
    for tid, heading, _req, _score, crit, _how in TRACKS:
        out.append(f"\n### {heading}\n")
        if tid == "T":
            out.append("#### Eligibility check\n\n- Originality and Creativity (meets / doesn't meet), with why:\n"
                       "- National Reach (meets / doesn't meet), with why:\n- Guidebook lines:\n")
        for k, (name, pts) in enumerate(crit, 1):
            out.append(f"#### {tid}.{k} {name} ({pts} points)\n\n"
                       "- Score:\n- Guidebook lines:\n- Judged from (the site / needs the PDF / needs the video):\n"
                       "- What you saw, and where:\n- What holds the score down:\n- What would raise it:\n")
        out.append(f"#### {tid} total\n\n- Total: of 100\n- In two sentences, how this entry would fare in this track:\n")
    out.append("\n### Which track to enter\n\nStandard or Trailblazer, and why, citing lines:\n")
    out.append("\n### The five fixes that would gain the most points\n\nIn order, each with the track and "
               "criterion it helps and roughly how many points. Projects are due December 23, 2026, so say which "
               "fit before then:\n")
    out.append("\n## Notes for Sam\n")
    return "\n".join(out)


def kit():
    text = GUIDE.read_text().split("\n")
    out = [HEAD]
    for title, a, b in COMMON:
        out.append(block(title, a, b, text))
    for tid, heading, req, score, crit, how in TRACKS:
        out.append(f"\n## {heading}\n\n{how}\n")
        out.append(block("What the PDF must hold", *req, text))
        out.append(block("The scoring guide", *score, text))
    out.append(form())
    return "\n".join(out).rstrip("\n") + "\n"


def main(argv):
    if len(argv) != 1:
        raise SystemExit(__doc__)
    Path(argv[0]).write_text(kit())
    print(f"wrote the 2027 judge kit, {sum(len(t[4]) for t in TRACKS)} criteria in {len(TRACKS)} tracks, to {argv[0]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
