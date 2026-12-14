# System test plans

T31. These plans walk every route through Goal Pathways the way a customer
would who didn't read anything: they press the biggest button first, type
words where numbers go, paste things, change their mind, reload, and mash
keys. `tests/system/run.py` runs every plan here in a real browser. Each plan
has an id (SYS-01 to SYS-26), and the runner prints the id beside every
result, so a failure points back to this page.

    ./scripts/build.sh
    .venv/bin/python tests/system/run.py                 # every plan
    .venv/bin/python tests/system/run.py SYS-07 SYS-20   # some of them

Environment: `SYSTEM_ENGINES` (default `chromium webkit-iphone`),
`SYSTEM_SEEDS` (default `1 2 3`, the monkey's seeds), `SYSTEM_STEPS`
(default `150`, the monkey's actions per seed), `BUILDER_ORIGIN` (run against
a deployed address instead of `dist/`).

Expected values are worked out from the rules (`crates/core/src/intake.rs`,
`pathways.rs`, `data/*.json`), never copied from a run. A plan that found a
bug says so in its **Found** line; that line is history, and the plan keeps
checking the fix.

## The routes

Six screens, each reached from the tabs along the top. Swipe and Your plan
are greyed out until they have something to show.

| Screen | Reached by | What a user can do there |
| --- | --- | --- |
| Your answers (`intake`) | the first screen; the tab; Start over | type age, money, ZIP; Enter in any box deals; the goal words box and its button; tick goals, a time frame, experience; the seventh question's picks (one per goal); Show pathways |
| Swipe (`deck`) | Show pathways; the tab once dealt | Keep or Skip by button, arrow key or swipe; the deck tabs; Next deck; Ready to make your plan? then Keep swiping or Make my plan; play a clip |
| Your plan (`path`) | Make my plan; the tab; a kept save on start | tick Done; More and Less; View source; Print; Save as file; Keep in this browser or Forget; Start over; Clear topic |
| Sources (`sources`, `source`) | the tab; View source on a step or a chat reply | open one source's saved copy with the quote marked; Open the original (leaves the app, on a tap only) |
| About (`about`) | the tab | read; the blind-set scores; clips |
| Criteria (`criteria`) | the tab | read |
| Side chat (on every screen) | Open side chat on a phone; always open on a wide screen | ask; the suggested questions; another passage; simpler and more detail |

## Checked after every action

The runner checks these after every press, keystroke and swipe in every plan,
not just at the end. Each is a promise the brief or a rule makes.

| Check | What fails it | From |
| --- | --- | --- |
| I1 no page error | an uncaught error or a console error | the browser check |
| I2 no network after ready | any request after the page says it's ready, except `blob:` and `data:` | the brief, GP-Q6 B, the privacy kit |
| I3 a known screen | `body[data-screen]` isn't one of the six | the core's `show` |
| I4 no broken words | visible text with `undefined`, `NaN`, `null`, `[object`, or a `{placeholder}` left unfilled | GLOSSARY.md, TONE.md |
| I5 storage holds ids only | the store holds anything but `version`, `steps`, `sources`, `topic`, `done`, or holds a ZIP, age or money the user typed | GP-Q6 B, GP-Q7 A |
| I6 nothing wider than the screen | the page scrolls sideways | the mobile kit |
| I7 the card counter adds up | "Card a of b · Deck c of d" with a > b, c > d, or a zero | the core's deck |
| I8 the plan adds up | a step without its source line; the chart's counts don't match the steps drawn under each group | GP-4, T29 |
| I9 no refused press | the message line shows text that isn't one of `data/strings.json`'s, which is how a refused action shows | the core's `act` |
| I10 nothing typed runs | a typed `<img onerror>` or `<script>` puts an element on the page or sets a flag | the page draws text, never HTML |
| I11 every button has a name | a visible button with no text and no `aria-label` | the mobile kit, accessibility |

## The plans

Each plan is one persona. "Expect" lines are what the runner asserts besides
the checks above.

### SYS-01 The button masher
Opens the page and presses Show pathways with nothing filled in, then again, then Enter in the age box.
- Expect: still on Your answers; six problems, one under each question, in the form's order (`intake.age.missing` through `intake.experience.missing`); the Swipe and Your plan tabs stay greyed out.

### SYS-02 Words in the number boxes
Types `sixteen` for age, `five hundred` for money, `NC` for the ZIP code, then fixes each one.
- Expect: `intake.age.not_number`, `intake.money.not_number`, `intake.zip.not_zip`; each problem goes once its box is fixed and Show pathways is pressed again.

### SYS-03 Ages at and past the edges
Tries 12, 13, 17, 18, 120, 121, 0, -5, 16.5, `016`, `0016`, ` 16 ` and `１６` (full-width digits).
- Expect: 12 and 0 → too young; 121 → too old; -5, 16.5, `0016`, `１６` → not a number; 13, 17, 18, 120, `016` and ` 16 ` are read. 17 gets helper notes on the plan ("Help from ..."), 18 gets none.

### SYS-04 Money every way it's typed
Tries `$1,250.50`, `1250`, `.5`, `0`, `$ 500`, `1,00`, `1.234`, `-1`, `1000000000`, `1000000001`, `100000000000`, `500 dollars`, `€500`, `1 000`.
- Expect: the first five are read; `1,00` and the last three → not a number; `1.234` → too precise; `-1` → negative; `1000000000` ($1 billion, `MAX_CENTS`) is read; `1000000001` and `100000000000` → too much.

### SYS-05 ZIP codes that aren't quite right
Tries `27601-1234`, `27601 `, `2760`, `276011`, `27601-`, `27601-12`, `00000`, `90210`, `00501`.
- Expect: `27601-1234` and `27601 ` are read as North Carolina; `2760`, `276011`, `27601-`, `27601-12` → not a ZIP; `00000` → unknown ZIP; `90210` and `00501` are read (California, New York) and get no North Carolina step.

### SYS-06 Out of state
Someone in California (90210) with every goal.
- Expect: no step marked for North Carolina anywhere in the decks or the plan (NCWorks, Next NC, NC Promise, the NC 529); the federal steps still come.

### SYS-07 Everything ticked
Every goal, a pick for every goal, keeps every card in every deck, makes the plan, ticks every step done.
- Expect: only Start here's first three steps open (`look.json` `start_open`), and its line counts the pathways rather than listing fifteen of them (R4.27); the plan's chart shows each group full ("n of n done"); every step has a source line; nothing is wider than the screen; the plan file holds no age, money or ZIP. The money typed is $437.19, a number no step holds (NC Promise's step says "$500", so $500 can't tell a leak from a source).

### SYS-08 Keeps nothing
Skips every card in every deck, then presses Ready to make your plan?
- Expect: the question says to keep at least one (`deck.confirm_none`) and Make my plan isn't offered; Your plan stays greyed out or empty.

### SYS-09 Changes their mind mid-deck
Deals, keeps one card, goes back to Your answers, unticks a goal and ticks another.
- Expect: the Swipe tab greys out and the answers screen says to deal again (T26); dealing again doesn't ask for the ZIP code; the new deck has no card for the unticked goal; every card names a goal that's ticked.

### SYS-10 Start over from everywhere
Presses Start over on the plan; after that, it reloads on the Swipe tab, the Sources tab and the viewer.
- Expect: Start over clears every answer and lands on Your answers with Swipe and Your plan greyed out; a reload starts clean unless a plan was kept.

### SYS-11 Keyboard only
Never touches the mouse: Tab to each box, type, Enter to deal, the arrow keys to keep and skip, Tab to Make my plan and Enter.
- Expect: Enter in a box deals; right keeps and left skips, card by card; arrow keys typed inside the chat box don't swipe.

### SYS-12 The swiper (phone only)
Swipes cards with a finger: a long swipe right, a long swipe left, a short swipe that should snap back.
- Expect: long swipes keep and skip, a short swipe leaves the same card; the counter moves by one per long swipe.

### SYS-13 The rapid clicker
Double-clicks Keep, triple-clicks Show pathways, presses Done on a step five times fast, Make my plan twice.
- Expect: a double click moves on one or two cards, never more; the counter never skips past the deck's end; Done ends where an odd number of presses leaves it (done after five).
- Found (R4.25): a double click on Keep moves on one card, not two. The first click deals the next card and Keep moves with the new card's height, so the second click lands on the new layout. That protects against keeping two by accident, so the plan now expects one or two.

### SYS-14 The chat tester
Asks nothing, asks `asdfghjkl`, asks 2,000 characters, asks `<img src=x onerror="window.__pwned=1">`, asks "what stock should I buy", "which bank is best", "find me a job near me", "simpler", "more detail", presses another passage until it runs out.
- Expect: every reply is a passage with its source, or the line that it found none; no stock, fund, bank or credit union is named in a reply except the ETFs Sam chose, beside their source (GP-Q20 B, GP-Q41 A); no job listing (GP-Q42 A); nothing typed becomes HTML. An empty question gets `chat.empty` on the message line.
- Found and fixed (R4.25): 2,000 characters with no space made the page 16,332 pixels wide, because the question is drawn as typed and nothing let a long word wrap.

### SYS-15 The source opener
Opens a step's source, then the viewer from a chat reply, then the Sources tab and each source in turn.
- Expect: each viewer shows the source's URL, the date it was read and its licence; a step's View source marks the line it cites (R4.49) and a viewer from a chat reply marks the quote; Open the original is a link that opens a new tab and is never followed by the page itself.

### SYS-16 Under 18, then an adult
Age 15 with a business goal, then age 25 with the same.
- Expect: at 15, steps that need an adult say who helps ("Help from ..."), on the plan and in the plan file; at 25, none do.

### SYS-17 The saver
Makes a plan, presses Keep in this browser, reloads, ticks a step, reloads, presses Forget saved plan, reloads.
- Expect: after the first reload the plan comes back with `path.restored`; storage holds ids only; after Forget and reload the page starts clean.

### SYS-18 A broken save
Starts with storage holding `not json`, then `{}`, then a save naming a step that no longer exists, then one 200,000 characters long.
- Expect: the page still starts and draws Your answers or the restored plan; no page error; a save with an unknown step drops that step and keeps the rest.

### SYS-19 The seventh-question fiddler
Picks, picks another in the same goal, picks it again, picks in every goal, unticks a goal with a pick, ticks it again.
- Expect: one pick per goal at most; pressing the pressed pick clears it; unticking a goal hides its question, and ticking it again brings back the pick it had; with a pick in every goal, each deck deals its picked cards before the rest; with only "Writing a resume" picked, the jobs deck opens on "Write your first resume".
- Found (R4.25): the pick comes back when its goal is ticked again, as every other answer stays while it's hidden. What's pressed is what counts, so the plan now expects that.

### SYS-20 The tab hopper
Before answering anything, presses every tab; then presses Swipe and Your plan while they're greyed out.
- Expect: Sources, About and Criteria open; the greyed-out tabs do nothing and show no error.

### SYS-21 The tiny screen
A 320-pixel-wide phone, then text at 200 percent.
- Expect: nothing wider than the screen; Keep and Skip both visible without scrolling sideways, side by side at normal text; no button label broken inside a word; every button at least `touch_px` tall.
- Found and fixed (R4.25): at 200 percent text on a 390-pixel phone, Keep and Skip wouldn't shrink, so the card was 554 pixels wide and Keep was half off the screen; on the plan, the chart's fixed columns did the same. Keep and Skip now stack when they can't fit side by side, and the chart's bar drops under its label.

### SYS-22 Dark mode and reduced motion
Runs the mashing route with the page dark and motion reduced.
- Expect: no clip covers the screen after its first frame; every check above holds.

### SYS-23 The paper planner
Makes a plan, presses Print and Save as file.
- Expect: Print opens every step's full text first; the file holds every step's full text and source, no age, money or ZIP, and the line that any investment can lose value. The file holds each step's full text, not its headline, so the plan's headlines aren't in it.

### SYS-25 The one who leaves halfway
Types an age, reloads; answers everything, keeps a card, makes the plan; presses Start over.
- Expect: a fresh page lets you leave; once anything is typed, leaving asks first (the browser's own "Leave site?"), and in Chromium the reload asks once; with a plan it still asks; after Start over there's nothing to lose, so it doesn't. Phones may not ask at all (iPhone Safari ignores it), which this can't fix while answers aren't stored (GP-Q6 B).

### SYS-26 The one who asks the chat about something else
Makes a plan, asks the side chat "what is an index fund", then presses Add this to my plan.
- Expect: the question leaves the plan exactly as it was (GP-Q46 A); the answer offers one Add this to my plan button; after it the plan starts with Index funds, and on a phone the sheet puts itself away so the change is in view.

### SYS-24 The monkey
A seeded random user: presses any enabled button, types random text (numbers, words, emoji, very long strings, HTML) into any box, presses random keys, and swipes, `SYSTEM_STEPS` times per seed.
- Expect: every check above after every action. The seed and the last 20 actions are printed with any failure, so it can be run again exactly.

## What this suite can't show

- Real fingers, real phones and a real screen reader. The phone runs are WebKit with an iPhone profile; a person still checks on a device.
- Whether the words make sense to a teenager. That's the team's test (GP-Q13 B), not this one.
- Network failure partway through the first load: the runner serves every file.
