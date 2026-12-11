# Brief

Stage 1. The person's own words come first; the rest can be written by the agent from them and read by the person. `C1 Frame the problem and set the rules`, `B1 Establish context`.

## The description, word for word

Sam's request (2026-12-11), word for word, as `../refs/BRIEF.md` keeps it:

> create a new builder directory for another presedential SI challenge tool like cyber academy and MATH happens, but described by the following email:

The team's email, which followed it in the same message, word for word with its line breaks and indents (`../refs/email/EMAIL.md`). No name, address or date came with it.

> First off, thank you for helping us make this app for the Presidential SI Challenge. These are our ideas for what the app will look like and what we want it to do.
> The user puts in their information:
>     -Age
>     -Amount of Money they have
>     -Zip code
>     -Their goals(What they want to do with their life such as investing, finding a job,     managing money, starting a business, getting a scholarship, etc)
>     -The time frame they want their goals to be achieved.
>     -Amount of Experience the user has with what they want to achieve regarding     their goals.
> The A.I. Scans through relevant sources on the internet related to the information the user puts in.
> The A.I. Then produces multiple different pathways that the user can choose from with step-by-step instructions of how to work towards their goals.
>
> Key Notes:
> The app should be playful, letting the user feel like they can trust what the app has to offer, but as clear and modern so the user isn't confused. 
> -Ex. Adding the feature where the user can swipe right if they like the pathway and if they don't, they swipe left, but for each category like education, managing money, and job opportunities and creating a pathway based on the ones you swiped right too for each category to create the best path for achieving your goals.
> If the user does not understand certain parts of a pathway, there would be a chat box on the side that allows you to help make the pathway in a way more understandable to the user. 
> -Ex. The user wants to grow their portfolio and the pathway suggest investing but the user doesn't know how to invest. The user would say in the chat box on the side help walk me through this pathway but build it around investing and explaining how to invest.
>
> ***The app isn't actually managing money like a bank would, it is just giving the user advice and a plan.

Sam's opening prompt for this session (2026-12-11) is kept word for word in `../OPENING.md`: the build order, how it's built, the rules and the PERMISSIONS line. The email's rows E1-E10 are in `../refs/BRIEF.md`; the plan and the journal cite them.

## The tool

A web app, working name Goal Pathways, for the Presidential SI Challenge. A user answers six questions (E1): age, money, zip code, goals, time frame and experience. The core picks step-by-step pathways for each category from a dated library of public sources (E2, E3, E4). The user swipes each pathway right or left, with a button and a key that do the same (E6). The right swipes combine into one path (E7). A side chat matches what the user types to a topic and rebuilds the path around that topic's explainer steps (E8, E9). The user keeps the plan by reading it, printing it or saving it as a file. The app gives general advice and a plan; it never handles money (E10).

Who uses it, and on what device, waits on GP-Q2 and GP-Q16 (default: high school students, 14-18, on phones and Chromebooks).

## Done means

- The six intake answers are checked in the core, and the same answers give the same pathways, byte for byte (a core test).
- Every step a pathway shows cites a library entry, and a test fails when one doesn't, or when its source was read longer ago than the library allows.
- Every library entry has a URL, the date it was read, a quote in the source's own words, and the goals, ages and experience levels it fits.
- A step someone under 18 can't take alone says who has to help (a core test per such step).
- Each swipe has a button and a key that do the same thing (a browser check).
- The right swipes combine into one path by a rule in the core (a core test with a case worked by hand).
- The chat's match is scored on a request set written blind, in the users' own words, and the score is shown on the page about the SI.
- The plan can be printed or saved as a file, and the browser check sees no request after the page is ready and nothing stored.
- A page says plainly what the SI is, the date each source was read, and that the app isn't a financial adviser.
- No string promises a money result or names an investment to buy (TONE.md's lint).
- `./scripts/check.sh` passes.

## Decisions that stay with the person

- Who the team is, their track, whether they're registered by December 18, 2026, and Sam's credit (GP-Q1).
- Who the users are (GP-Q2).
- How sources are found and how the chat answers (GP-Q3).
- What the app keeps (GP-Q4), and what the zip code is for (GP-Q5).
- The goals in the first slice (GP-Q6), and state sources (GP-Q7).
- Every library entry and every step's words: the agent drafts, and each stays a draft until Sam or the team reads it.
- The app's name and whether it appears on a public page (GP-Q8); hosting and the repository's name (GP-Q9).
- Whether anyone uses it before the submission, and whether that's research (GP-Q10).
- Any contact with the team or the challenge. The agent makes none.

## Accessibility

Every swipe has a button and a key that do the same thing (left and right arrow keys, and two labelled buttons). A card's choice is shown by a word and a shape, never by colour alone. Touch targets are at least 44 CSS pixels if the mobile kit comes in. Keyboard, touch and mouse. No timer ends anything.

## Style

A description of the look: playful, clear and modern, so the user trusts it and isn't confused (E5). Until the team sends a look, `styles/default/`.

## References

- **M.A.T.H. Happens** (../refs/digests/math-happens.md): the core's integer word match (`rank.rs`) and the blind request set that scores it (`data/kidqa.json`); replies chosen by rules from data (`tutor.rs`, `turn.rs`); the privacy and mobile kits as it set them up; its page for readers that says plainly what the SI is; Astra's rewrite kit (T6); its agreed rules as a guess at Sam's answers.
- **Cyber Academy** (../refs/digests/cyber-academy.md): the criteria crosswalk and its checker (`tools/review/crosswalk.py`, `review/crosswalk.json`) with its quote and name checks; the accuracy pass as planned (each claim against a primary source); how it labels its SI ("a small word counter, not a mind").
- **Ape Race** (../refs/digests/ape-race.md): the model of a good journal; no code.

## Words

Terms from the email and the challenge, defined in `GLOSSARY.md` before any string uses them: *SI* (the challenge's word for AI, `../refs/criteria/CYCLE-2027.md:3`), *goal*, *category*, *pathway*, *step*, *swipe right* and *swipe left*, *your path* (the combined one), *side chat*, *explainer step*, *source* (a library entry), *time frame*, *experience*.

## Autonomy

The plan isn't approved in advance: the agent writes the opening entry and `PLAN.md`, then stops until Sam answers. The agent may not publish, deploy, push, register, submit, or contact the team or the challenge. It names no one on the team. It adds no server, account, analytics, hosted model, browser storage or off-origin request unless a PERMISSIONS line from Sam says so. It doesn't edit `../refs/` (except `../refs/digests/`), `../builder/`, `~/Documents/Builder` or the reference projects; changes to Builder are proposals for Sam.

- Deploys: `allowed`, to GitHub Pages under sgilson7, repository `goal-pathways` (GP-Q12 A). Sam's PERMISSIONS line said "Do not publish"; Sam's new lines on 2026-12-11, "publish now please" and "deploy now override that", change it (T17, R3.30). They override GP-Q17 A's "no draft is deployed" (each step still shows it's a draft) and GP-Q11 A (the working name may appear on the page). The journal stays unpublished. Pushing, creating the repository and `scripts/publish.sh` stay blocked for the agent in `.claude/settings.json`, so Sam runs them; the agent then runs the browser check against the live address.
- Subagents: `none`
- Kits: `ask`
- Plan: `read first`

## Kits

`choose`

## Journal

`default`

## Allowed core dependencies

`serde`, `serde_json` (reference default).
