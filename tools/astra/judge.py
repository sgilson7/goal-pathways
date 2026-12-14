#!/usr/bin/env python3
"""A kit for Astra to judge the live site as a Presidential SI Challenge
submission, under each track (T35, R4.35).

    python3 tools/astra/judge.py review/astra/goal-pathways-judge-kit.md

Every rubric line in the kit is copied from the challenge's guidebook text
(../refs/criteria/guidebook-2025-26.txt), word for word, with its line
number, so each score Astra gives can cite the line it rests on (GP-17).
The tracks' criteria and points below are typed from the guidebook's scoring
tables; tests/astra_check.py reads the points back out of those tables and
fails when they differ, or when a quoted line isn't the guidebook's.
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GUIDE = ROOT.parent / "refs" / "criteria" / "guidebook-2025-26.txt"
CYCLE = ROOT.parent / "refs" / "criteria" / "CYCLE-2027.md"
SITE = "https://sgilson7.github.io/goal-pathways/"

# (first line, last line) of the guidebook text, inclusive.
TRACK_DEFS = {"I": (157, 170), "II": (157, 170), "IIIa": (171, 178), "IIIb": (171, 178)}
COMMON = [("What every submission includes", 263, 294), ("What the PDF must also include, and the video", 352, 377),
          ("The Certification of Originality (2025-26 deadline)", 378, 385)]

# id, heading, narrative questions, scoring guide, criteria (name, points) in the table's order, how to read it
TRACKS = [
    ("II", "Track II: Technical/Implementation (the track the team entered)", (314, 333), (534, 577),
     [("Problem Identification and Impact", 10), ("Relevance to the President and his Administration", 10),
      ("Technical Implementation", 20), ("Process and Development", 15), ("Use of AI and Validation", 15),
      ("Originality and Creativity", 10), ("Supporting Narrative (at least 500 words)", 10),
      ("Presentation/Media Quality", 10)],
     "This is the team's track: a high school youth team that builds a working solution and shows it in a demo or "
     "video. Score it the hardest. A judge reaches the site from a link in the team's PDF."),
    ("I", "Track I: In-Depth Proposal (if the team had entered it instead)", (295, 313), (493, 528),
     [("Problem Definition and Community Relevance", 15), ("Relevance to the President and his Administration", 10),
      ("AI Application Plan", 20), ("Research and Accuracy", 20), ("Process and Development", 15),
      ("Use and Validation of AI Concepts", 10), ("Originality and Creativity", 10)],
     "Youth teams can enter Track I with a proposal and a poster (lines 189, 353) instead of a working build. Score "
     "the site as if it were the proposal's evidence: does it show the problem, the research and a realistic plan?"),
    ("IIIa", "Track III(a): Innovative AI Teaching Approach (educators only; a what-if)", (334, 347), (578, 623),
     [("Instructional Innovation", 15), ("Relevance to the President and his Administration", 10),
      ("Student Engagement and Relevance", 15), ("Clarity and Accuracy of AI Content", 15),
      ("Process and Planning", 15), ("Use and Validation of AI Tools", 15), ("Presentation (Video or Digital Demo)", 15)],
     "Track III is for educators only (lines 578, 628), so this team can't enter it. Score it as if a teacher used "
     "the site to teach how an SI finds and quotes sources, say in a money-skills class. Say plainly where it fits badly."),
    ("IIIb", "Track III(b): Using AI Tools to Transform Education (educators only; a what-if)", (334, 347), (628, 676),
     [("Instructional Innovation", 15), ("Relevance to the President and his Administration", 10),
      ("Clarity and Accuracy of AI Content", 15), ("Process and Planning", 15),
      ("Educator Engagement and Relevance", 15), ("Use and Validation of AI Tools", 15),
      ("Presentation (Video or Digital Demo)", 15)],
     "The same what-if as III(a), for a teacher who brings the site into a classroom as a tool. Say plainly where it "
     "fits badly: the site is made for students, not for running a class."),
]

HEAD = f"""# Goal Pathways: judge it as a Presidential SI Challenge entry

You're a judge for the Presidential SI Challenge, the 2027 cycle. Your job is to review one entry's website, {SITE}, the way a judge would, and score it with the challenge's own scoring guides. Score it under four tracks: the one the team entered, and three what-ifs. Sam reads your reply, and the team will use it to see what to fix before they submit. This is a practice review: nothing you write is sent to the challenge.

## What you're looking at

- **The entry.** A high school youth team in North Carolina, entered in Track II (Technical/Implementation). Their site helps students aged 14 to 18 plan for investing, school, managing money and a first job. You answer a few questions, swipe through decks of pathways, and the pathways you keep become one plan. Every step cites a public source, and a side chat answers questions by quoting a source word for word.
- **What you don't have.** A full entry is a PDF with a team-written narrative of at least 500 words, a link to a video or demo of at most 4 minutes, and a Certification of Originality (the lines below). None of those is written yet. You have only the website. Where a criterion is scored mostly from the narrative or the video, score what the site alone shows, and say what the narrative or video would have to add.
- **Which rubric.** The 2027 guidebook isn't published yet, so the 2025-26 guidebook's rubric is the working one. Its text says "AI"; the challenge now says "SI" for the same thing. From the team's notes on the 2027 cycle:

> {{cycle3}}
> Not found: {{cycle9}}

- **The build.** Note the line at {SITE}build.txt when you start; it names the version you reviewed.

## How to review

1. **First, as a student who hasn't read anything.** Open the site on a phone, or in a window about 400 pixels wide. Before you open About or Criteria, use it the way a 16-year-old would: answer the questions with made-up answers, swipe, make a plan, tick a step, ask the side chat something. Write down what you did, what you expected, and every place you got stuck or confused. Then do it once more with different goals.
2. **Then read About and Criteria.** About says how the SI works. Criteria is the team's own scoring of the Track II guide, with what they think is still missing. Judge for yourself; don't copy their view.
3. **Check accuracy, as a judge checking validation would.** Open at least five steps, tap View source, and check that the step's words say what the quoted passage and the saved page say: the same ages, amounts, dates and conditions. Ask the side chat at least five questions a student would ask, and judge whether the passage it quotes answers the question.
4. **Score every criterion of every track.** Each score cites the guidebook line or lines of its criterion, and names the screen and what you did that the score rests on. If the site shows nothing for a criterion, write "not seen" and score what is there; don't guess what the team might say.
5. **Be the strict judge.** Say what would cost points. Praise only what you can point to.

## Rules

- Don't contact the challenge, email any address in the guidebook, register or submit anything.
- Don't name anyone on the team, or guess who they are.
- Type only made-up answers: an age from 14 to 18, any amount, a North Carolina ZIP code like 27601. The site keeps answers on the device, but don't type anything real anyway.
- Any claim about the President's or the Administration's priorities names its source. If you can't find one, say the criterion can't be scored from the site.
- The guidebook lines below are quoted word for word, with their line numbers. Cite them as "line 538"; don't reword them.
- Write your reply in the form at the end of this kit, and anything else under "Notes for Sam".

## The rubric, word for word

Lines of refs/criteria/guidebook-2025-26.txt, the text of the Presidential AI Challenge Guidebook for Participation (August 26, 2025). The page footers are the PDF's.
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
           "that answers it (yes, partly, no):\n"]
    for tid, heading, _narr, _score, crit, _how in TRACKS:
        out.append(f"\n### {heading}\n")
        for k, (name, pts) in enumerate(crit, 1):
            out.append(f"#### {tid}.{k} {name} ({pts} points)\n\n"
                       "- Score:\n- Guidebook lines:\n- Judged from (the site / needs the narrative / needs the video):\n"
                       "- What you saw, and where:\n- What holds the score down:\n- What would raise it:\n")
        out.append(f"#### {tid} total\n\n- Total: of 100\n- In two sentences, how this entry would fare in this track:\n")
    out.append("\n### The five fixes that would gain the most points\n\nIn order, each with the track and "
               "criterion it helps and roughly how many points:\n")
    out.append("\n## Notes for Sam\n")
    return "\n".join(out)


def kit():
    text = GUIDE.read_text().split("\n")
    cycle = CYCLE.read_text().split("\n")
    out = [HEAD.replace("{cycle3}", cycle[2].lstrip("- ")).replace("{cycle9}", cycle[8].lstrip("- "))]
    for title, a, b in COMMON:
        out.append(block(title, a, b, text))
    for tid, heading, narr, score, crit, how in TRACKS:
        d = TRACK_DEFS[tid]
        out.append(f"\n## {heading}\n\n{how}\n")
        out.append(block("What the track is", *d, text))
        out.append(block("The narrative's questions", *narr, text))
        out.append(block("The scoring guide", *score, text))
    out.append(form())
    return "\n".join(out).rstrip("\n") + "\n"


def main(argv):
    if len(argv) != 1:
        raise SystemExit(__doc__)
    Path(argv[0]).write_text(kit())
    print(f"wrote the judge kit, {sum(len(t[4]) for t in TRACKS)} criteria in {len(TRACKS)} tracks, to {argv[0]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
