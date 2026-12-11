# Tone

The rules every reader-visible string follows: the text in `data/`, the definitions in `GLOSSARY.md`, and this project's `README.md`. Written by the person (or adopted as given), read by the agent before writing any string. `crates/core/tests/copy.rs` checks the word lists below; a reviewer checks the rest.

## Rules

1. **Lead with the point.** The first words of a string say what the reader needs: the result, the action, the reason.
2. **Plain words, short sentences.** Under 25 words a sentence. One idea a sentence.
3. **One name for each thing.** A term means what `GLOSSARY.md` says and is not renamed afterwards. The words on an entry's `Not:` line are never used for it.
4. **Numbers come from the core.** A count or limit a rule decides is filled in by the core, never typed into a string.
5. **A refusal names what is in the way and the next step.** No apology, no "something went wrong".
6. **No universals the tool cannot back.** *Every*, *always*, *never*, *only* and *nothing* state a rule of the tool, and a test shows it.
7. **Colour is never the only cue.** No string names a thing by its colour alone.
8. **No hype and no stock phrasing.** The lists below are the ones a test can check. Lists of three written for rhythm, slogans and closing flourishes are for the reviewer.

## Playful and plain (E5)

The email asks for an app that's playful, so the user trusts it, and clear and modern, so the user isn't confused. Playful here means short, friendly lines in the second person, contractions, and small jokes about the app itself, never about the user or about money. It never means an exclamation mark, a promise or hype. A line about investing always sits beside its source and the line that any investment can lose value (GP-7).

## Word lists for the lint

Phrases on these lists fail `no_text_uses_a_phrase_the_tone_file_rules_out`. Add a project's own phrases at the end. A phrase that is right in one file goes in `ALLOWED` in `copy.rs` with its reason.

<!-- lint:start -->
Stock words:

- delve
- tapestry
- crucially
- robust
- leverage
- underscore
- landscape
- realm
- deep dive
- key takeaway
- seamless
- game-changer
- elevate
- empower

Announcing a point:

- it is worth noting
- it's worth noting
- it is important to

Contrast formulas:

- not only
- not just
- isn't just
- more than just

Filler:

- simply
- really
- actually

Exclamation:

- !
Money promises (GP-7, E10). A string never promises a money result:

- guaranteed
- guarantee
- risk-free
- risk free
- no risk
- get rich
- can't lose
- cannot lose
- sure thing
- double your money
- beat the market
- easy money

Picks (GP-7 as GP-Q20 B rewrote it). A string never tells the reader to buy a particular investment, never ranks one, and never calls one safe:

- you should buy
- you should invest in
- buy this
- best stock
- best fund
- best ETF
- top pick
- safe investment
- safe ETF
- safe ETFs
- safe fund
- safe stock
- safe bet
<!-- lint:end -->
