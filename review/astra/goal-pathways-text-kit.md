# Goal Pathways: the app's words, for a rewrite

Goal Pathways is a browser tool for high school students (14 to 18) in the Presidential AI Challenge. You answer six questions, swipe through decks of pathways toward goals like investing, a first job or college, and the pathways you keep become one plan. Every step cites a public source, and the side chat answers by quoting a source word for word.

## What to do

Rewrite the text after each `]` in a fun, modern style. Change nothing else on the line: the part in brackets is how the words go back into the app.

- **Fun and modern, the way TONE.md means it.** Short, friendly lines that talk to "you", with contractions. A small joke about the app itself is fine. Never a joke about the reader or about money, no exclamation marks, no hype, no slang that will date by next year. Big buttons want one or two words.
- **Who's reading.** A high school student on a phone or a school Chromebook. Under 25 words a sentence, one idea a sentence, the point first.
- **Keep every number, `{placeholder}`, `code`, link, "quoted phrase" and `\n`** (a line break in a printed file) exactly as it is. A string that loses one comes back refused.
- **Room.** `≤N characters` is the most that fits where the string is shown. `≤N words` is a step's headline (6) or line (15), which the app checks too.
- **Keep the facts.** A step's words must still say what its source says: the same ages, amounts, dates and conditions. The source's own words sit above each step, in the lines starting with `>`.
- **The sources' words aren't yours to change.** The `>` lines are quoted from public sources, word for word, and the app shows them that way. `rewrite.py in` refuses the whole kit if one of them changed. If one reads badly, say so under Notes.
- **One name for each thing.** Keep these wherever a string has them: *SI* (the challenge's word for AI, never "AI"), *index fund*, *ETF*, *expense ratio*, *compound interest*, *custodial account*, *Roth IRA*, *FAFSA*, *529*, *draft* (every unread step says it's a draft), and *lose value* (any line about investing says any investment can lose value). A pathway is never a route, journey or roadmap, a step never a task, a deck never a stack, and the SI never a brain, chatbot, expert or financial advisor.
- **No promises about money.** Never "guaranteed", "risk-free", "get rich" or "safe", and never a word that tells the reader to buy a particular investment.
- **No stock words.** No "delve", "robust", "leverage", "seamless", "empower", "game-changer", "simply", "really" or "actually". *Every*, *always*, *never*, *only* and *nothing* only when they're literally true.

## Notes

Write anything for Sam (a fact you doubt, a source line that reads badly, a string you couldn't fit) under the "Notes for Sam" heading at the end.

<!-- verbatim sources: 5bbee781a18f4834 (rewrite.py checks this; leave it) -->

## The screens: headings, buttons and messages

[str.app.tagline line ≤96 characters] Swipe through pathways to your goals, each step from a public source.
[str.app.data_error line ≤58 characters] The app's data can't be read: {problem}
[str.nav.intake label ≤16 characters] Your answers
[str.nav.deck label ≤9 characters] Swipe
[str.nav.path label ≤13 characters] Your path
[str.nav.sources label ≤11 characters] Sources
[str.nav.about label ≤16 characters] About the SI
[str.nav.criteria label ≤12 characters] Criteria
[str.intake.heading label ≤23 characters] Six quick questions
[str.intake.intro line ≤53 characters] What you type stays on this device.
[str.intake.age.label label ≤20 characters] How old are you?
[str.intake.age.hint label ≤19 characters] In whole years.
[str.intake.money.label line ≤60 characters] How much money do you have to work with?
[str.intake.money.hint line ≤80 characters] A rough guess is fine, in dollars, like 250 or 1,200.50.
[str.intake.zip.label label ≤25 characters] What's your zip code?
[str.intake.zip.hint line ≤63 characters] Used once to find your state, then dropped.
[str.intake.goals.label line ≤47 characters] What are your goals? Pick any.
[str.intake.time_frame.label line ≤47 characters] When do you want to get there?
[str.intake.experience.label line ≤62 characters] How much have you done toward these goals?
[str.intake.done label ≤20 characters] Deal my pathways
[str.intake.fix line ≤78 characters] A few answers need a fix. Each one says what to change.
[str.intake.age.missing label ≤27 characters] Type your age in years.
[str.intake.age.not_number line ≤61 characters] Type your age as a whole number, like 16.
[str.intake.age.too_young line ≤72 characters] This app is for people {intake.min_age} and older.
[str.intake.age.too_old line ≤61 characters] Type an age of {intake.max_age} or under.
[str.intake.money.missing line ≤45 characters] Type an amount. Zero counts.
[str.intake.money.not_number line ≤82 characters] Type dollars, and cents if you want, like 250 or 1,200.50.
[str.intake.money.too_precise line ≤67 characters] Cents take two digits after the point at most.
[str.intake.money.negative line ≤56 characters] Type what you have now, zero or more.
[str.intake.money.too_much line ≤50 characters] Type {intake.max_money} or less.
[str.intake.zip.missing line ≤47 characters] Type your five-digit zip code.
[str.intake.zip.not_zip line ≤58 characters] A zip code has five digits, like 27601.
[str.intake.zip.unknown line ≤95 characters] That zip code isn't one the app knows. Check the first three digits.
[str.intake.goals.missing label ≤27 characters] Pick at least one goal.
[str.intake.time_frame.missing label ≤22 characters] Pick a time frame.
[str.intake.experience.missing line ≤42 characters] Pick how much you've done.
[str.intake.state line ≤105 characters] Your zip code says {state}. The app kept the state and dropped the zip code.
[str.intake.state.nc line ≤58 characters] You'll also see North Carolina sources.
[str.intake.words.label line ≤46 characters] Your goals, in your own words
[str.intake.words.hint line ≤105 characters] Optional. Like "save up for a car". It stays on this device and isn't saved.
[str.intake.words.match label ≤17 characters] Find my goals
[str.intake.words.matched line ≤75 characters] That sounds like {goals}. Untick any that don't fit.
[str.intake.words.none line ≤83 characters] That doesn't match the five goals below. Pick any that fit.
[str.deck.progress line ≤86 characters] Card {at} of {count} in this deck, deck {decks_at} of {decks}
[str.deck.keep label ≤8 characters] Keep
[str.deck.skip label ≤8 characters] Skip
[str.deck.keys line ≤76 characters] Swipe or use the arrow keys: right keeps, left skips.
[str.deck.empty line ≤62 characters] No pathway in this deck fits your answers.
[str.deck.steps label ≤9 characters] Steps
[str.deck.explainer label ≤13 characters] Explainer
[str.deck.finished label ≤22 characters] That's every card.
[str.deck.kept_count label ≤20 characters] You kept {kept}.
[str.deck.see_path label ≤17 characters] See your path
[str.deck.next_deck label ≤13 characters] Next deck
[str.deck.done line ≤42 characters] Done swiping? Make my plan
[str.deck.confirm label ≤17 characters] Done swiping?
[str.deck.confirm_text line ≤95 characters] You kept {kept}. Cards you haven't swiped yet won't be in your plan.
[str.deck.confirm_none line ≤61 characters] Keep at least one pathway to make a plan.
[str.deck.keep_swiping label ≤16 characters] Keep swiping
[str.deck.make_plan label ≤16 characters] Make my plan
[str.path.heading label ≤13 characters] Your path
[str.path.intro line ≤92 characters] Made from the {kept} pathways you kept, in the order to take them.
[str.path.empty line ≤91 characters] No steps yet. Keep a pathway, or ask the side chat about a topic.
[str.path.topic line ≤78 characters] Rebuilt around {topic}: its explainer steps come first.
[str.path.topic_clear label ≤22 characters] Take the topic off
[str.path.helper label ≤23 characters] Who helps: {helper}
[str.path.cite line ≤63 characters] Source: {publisher}, “{title}”, read {read}
[str.path.draft line ≤62 characters] Draft: a person hasn't read this step yet.
[str.deck.draft line ≤65 characters] Draft: a person hasn't read these steps yet.
[str.viewer.mark line ≤43 characters] The passage the chat quoted
[str.path.print label ≤9 characters] Print
[str.path.file label ≤18 characters] Save as a file
[str.path.keep label ≤24 characters] Keep in this browser
[str.path.forget label ≤24 characters] Forget the kept copy
[str.path.kept line ≤98 characters] Kept in this browser: the step and source ids only, never your answers.
[str.path.forgotten line ≤60 characters] The kept copy is gone from this browser.
[str.path.restored line ≤68 characters] Your path from last time, kept in this browser.
[str.path.examples label ≤17 characters] Example funds
[str.path.no_examples line ≤120 characters] No fund is named yet. When the team names examples, each appears here beside its source.
[str.path.lose line ≤182 characters] Any investment can lose value. The SI shares general information from public sources, not advice about what you should do with your money.
[str.path.done label ≤8 characters] Done
[str.path.undone label ≤16 characters] Not done yet
[str.path.file_head line ≤142 characters] Your path\n\nGeneral information from public sources, picked by matching your answers. Not financial advice.
[str.path.file_foot line ≤126 characters] Any investment can lose value. Check each source for its latest version before you act on it.
[str.path.view label ≤19 characters] View the source
[str.path.cite_short label ≤23 characters] Source: {publisher}
[str.path.start_over label ≤14 characters] Start over
[str.path.more label ≤8 characters] More
[str.path.less label ≤8 characters] Less
[str.chat.heading label ≤13 characters] Side chat
[str.chat.intro line ≤88 characters] Ask about any step, and the SI answers in a source's own words.
[str.chat.placeholder label ≤22 characters] Ask about any step
[str.chat.send label ≤7 characters] Ask
[str.chat.open label ≤22 characters] Open the side chat
[str.chat.close label ≤23 characters] Close the side chat
[str.chat.you label ≤7 characters] You
[str.chat.si label ≤6 characters] SI
[str.chat.empty label ≤26 characters] Type a question first.
[str.chat.found_topic.0 line ≤78 characters] That sounds like {topic}. Here's what {publisher} says:
[str.chat.found_topic.1 line ≤61 characters] On {topic}, {publisher} puts it this way:
[str.chat.found_topic.2 line ≤47 characters] Here's {publisher} on {topic}:
[str.chat.found_passage.0 line ≤70 characters] The closest passage I found is from {publisher}:
[str.chat.found_passage.1 line ≤63 characters] Here's the nearest match, from {publisher}:
[str.chat.nothing.0 line ≤71 characters] I don't know that one yet. I know about {topics}.
[str.chat.nothing.1 line ≤83 characters] Nothing in the library matched. Try one of these: {topics}.
[str.chat.view label ≤19 characters] View the source
[str.chat.next label ≤16 characters] Next passage
[str.chat.no_more line ≤52 characters] That's every passage that matched.
[str.chat.matched line ≤82 characters] Matched by shared words and word meanings, on this device.
[str.chat.lose line ≤86 characters] Any investment can lose value, index funds and ETFs included.
[str.chat.try_heading label ≤14 characters] Try asking
[str.chat.try.0 label ≤25 characters] What's an index fund?
[str.chat.try.1 label ≤25 characters] What do fees cost me?
[str.chat.try.2 label ≤26 characters] Can I get a job at 15?
[str.chat.rebuilt line ≤52 characters] Your path now starts with {topic}.
[str.chat.simpler line ≤148 characters] Done: every step is down to its headline and one line, in the same order. Ask for more detail to open them all.
[str.chat.more_detail line ≤131 characters] Done: every step is open with its full text, in the same order. Ask for it simpler to close them.
[str.chat.cite line ≤53 characters] {publisher}, “{title}”, read {read}
[str.sources.heading label ≤11 characters] Sources
[str.sources.intro line ≤98 characters] Every source the SI can quote: {count} of them, last checked {checked}.
[str.sources.open label ≤16 characters] Read it here
[str.kind.federal label ≤11 characters] Federal
[str.kind.state label ≤18 characters] North Carolina
[str.kind.research label ≤12 characters] Research
[str.source.read label ≤16 characters] Read {read}.
[str.source.licence label ≤23 characters] Licence: {licence}.
[str.source.address label ≤18 characters] Address: {url}
[str.source.original label ≤21 characters] Open the original
[str.source.back label ≤23 characters] Back to the sources
[str.source.passage line ≤71 characters] The highlighted passage is the one the SI quoted.
[str.source.draft line ≤63 characters] Draft: a person hasn't read this entry yet.
[str.about.heading label ≤16 characters] About the SI
[str.about.sources line ≤78 characters] Every source, with the date it was read and its licence
[str.about.scores_heading line ≤75 characters] How well it matches: {blind} questions written blind
[str.about.scores_row line ≤195 characters] {mode}: the right topic first {top1} of {count} times, in the top three {top3} times, and a passage from that topic's sources first {passage} times.
[str.about.mode.words label ≤20 characters] Word match alone
[str.about.mode.vectors label ≤20 characters] Embeddings alone
[str.about.mode.both label ≤17 characters] Both together
[str.criteria.heading label ≤12 characters] Criteria
[str.criteria.intro line ≤97 characters] How the app answers the {track} scoring, each claim with its evidence.
[str.criteria.row label ≤19 characters] {points} points
[str.criteria.gap label ≤22 characters] Still to do: {gap}
[str.save.unreadable line ≤93 characters] The kept copy can't be read, so it's set aside and you start fresh.
[str.save.newer line ≤95 characters] The kept copy is from a newer version of the app, so it's set aside.
[str.save.no_step line ≤102 characters] The kept copy is from a version this one can't convert, so it's set aside.
[str.clip.label label ≤13 characters] Animation

## Your answers: the choices

[intake.goals.investing choice ≤16 characters] Investing
[intake.goals.job choice ≤17 characters] Finding a job
[intake.goals.money choice ≤18 characters] Managing money
[intake.goals.business choice ≤23 characters] Starting a business
[intake.goals.scholarship choice ≤25 characters] Getting a scholarship
[intake.time_frames.year choice ≤17 characters] Within a year
[intake.time_frames.few choice ≤24 characters] In one to five years
[intake.time_frames.long choice ≤26 characters] Longer than five years
[intake.experience.new choice ≤16 characters] New to it
[intake.experience.some choice ≤16 characters] Tried some
[intake.experience.lots choice ≤16 characters] Done a lot
[intake.decks.investing deck name, on a tab and in the clips ≤16 characters] Investing
[intake.decks.education deck name, on a tab and in the clips ≤16 characters] Education
[intake.decks.money deck name, on a tab and in the clips ≤18 characters] Managing money
[intake.decks.jobs deck name, on a tab and in the clips ≤21 characters] Job opportunities
[intake.when.first plan heading ≤16 characters] Start here
[intake.when.soon plan heading ≤16 characters] Next
[intake.when.later plan heading ≤16 characters] Later on

## Pathways: Investing

[path.inv-learn.title pathway title, on the card and in its clip ≤40 characters] Learn the big ideas first
[path.inv-learn.blurb pathway blurb, under the title ≤130 characters] What an index fund and an ETF are, how compound interest works, and why any investment can drop.

> Step inv-what-index cites U.S. Securities and Exchange Commission (Investor.gov), "Index Fund" (the source's own words):
> These funds follow a passive investment strategy designed to achieve approximately the same return as a particular index before fees.
[step.inv-what-index.headline step headline ≤6 words] What an index fund is
[step.inv-what-index.line step line, under the headline ≤15 words] It holds a market index and moves up and down with it.
[step.inv-what-index.text step full text, behind More ≤243 characters] An index fund holds the investments in a market index, so it goes up and down with that index instead of trying to beat it. It usually trades less and charges less than a fund that picks.

> Step inv-what-etf cites U.S. Securities and Exchange Commission (Investor.gov), "Updated Investor Bulletin: Exchange-Traded Funds (ETFs)" (the source's own words):
> An ETF is a type of exchange-traded investment product available for retail investors.
[step.inv-what-etf.headline step headline ≤6 words] What an ETF is
[step.inv-what-etf.line step line, under the headline ≤15 words] A fund you buy and sell during the day, like one stock.
[step.inv-what-etf.text step full text, behind More ≤198 characters] An ETF is a fund you buy and sell on an exchange during the day, the way one stock trades. Many ETFs follow an index, and each one lists what it holds.

> Step inv-compound cites U.S. Securities and Exchange Commission (Investor.gov), "Compound Interest" (the source's own words):
> Interest paid on principal and on accumulated interest.
[step.inv-compound.headline step headline ≤6 words] How compound interest works
[step.inv-compound.line step line, under the headline ≤15 words] You earn interest on your interest too. Time helps, and it can still drop.
[step.inv-compound.text step full text, behind More ≤232 characters] Compound interest is interest paid on your earlier interest as well as on what you put in. Money left invested longer gives that more time to add up, and it can still lose value.

> Step inv-lose cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-lose.headline step headline ≤6 words] Any investment can lose value
[step.inv-lose.line step line, under the headline ≤15 words] Money you'll need soon usually stays out of riskier investments.
[step.inv-lose.text step full text, behind More ≤251 characters] Any investment can lose value, index funds and ETFs included. Money you'll need soon usually stays out of riskier investments, and money you won't need for years can ride out the ups and downs.

> Step inv-fees-check cites U.S. Securities and Exchange Commission (Investor.gov), "How Fees and Expenses Affect Your Investment Portfolio" (the source's own words):
> These fees may seem small, but over time they can have a major impact on your investment portfolio.
[step.inv-fees-check.headline step headline ≤6 words] Check the fee before you buy
[step.inv-fees-check.line step line, under the headline ≤15 words] A small fee comes out every year, and so does what it would have earned.
[step.inv-fees-check.text step full text, behind More ≤182 characters] Look up a fund's expense ratio before you buy. A fee that looks small comes out every year, and so does what that money would have earned.
[path.inv-start.title pathway title, on the card and in its clip ≤40 characters] Open an account and start small
[path.inv-start.blurb pathway blurb, under the title ≤125 characters] Clear high-interest debt, open an account the right way, and buy a broad fund with low fees.

> Step inv-debt-first cites U.S. Securities and Exchange Commission (Investor.gov), "Investor Bulletin: Top 10 Investment Tips for College Students" (the source's own words):
> No investment strategy consistently pays off as well as, or with less risk than, eliminating high interest debt.
[step.inv-debt-first.headline step headline ≤6 words] Pay off card debt first
[step.inv-debt-first.line step line, under the headline ≤15 words] Few investments earn more than a credit card charges.
[step.inv-debt-first.text step full text, behind More ≤173 characters] Pay off high-interest debt, such as a credit card balance, before you invest. Few investments earn more than a credit card charges.

> Step inv-account cites U.S. Securities and Exchange Commission (Investor.gov), "Investor Bulletin: How to Open a Brokerage Account" (the source's own words):
> In a cash account, you must pay the full amount for securities purchased.
[step.inv-account.headline step headline ≤6 words] Open a brokerage account
[step.inv-account.line step line, under the headline ≤15 words] Have your name, address, birth date and Social Security number ready.
[step.inv-account.text step full text, behind More ≤171 characters] Open a brokerage account. Expect to give your name, address, date of birth, Social Security number and what you're investing for.
[step.inv-account.helper who has to help, for someone under 18 ≤155 characters] Under {intake.adult_age}, an adult opens the account for you, often as a custodial account, and you run it together.

> Step inv-cash-account cites U.S. Securities and Exchange Commission (Investor.gov), "Investor Bulletin: How to Open a Brokerage Account" (the source's own words):
> In a cash account, you must pay the full amount for securities purchased.
[step.inv-cash-account.headline step headline ≤6 words] Pick a cash account
[step.inv-cash-account.line step line, under the headline ≤15 words] You pay in full for what you buy, so you never owe the broker.
[step.inv-cash-account.text step full text, behind More ≤171 characters] Pick a cash account, not a margin account. In a cash account you pay the full price of what you buy, so you never owe the broker.

> Step inv-allocation cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-allocation.headline step headline ≤6 words] Choose your mix
[step.inv-allocation.line step line, under the headline ≤15 words] Stocks, bonds and cash. Money needed later can wait out more ups and downs.
[step.inv-allocation.text step full text, behind More ≤172 characters] Choose your mix of stocks, bonds and cash. The further off you'll need the money, the more ups and downs you can usually wait out.
[path.inv-roth.title pathway title, on the card and in its clip ≤40 characters] Put job money in a Roth IRA
[path.inv-roth.blurb pathway blurb, under the title ≤88 characters] If you earn money from work, a Roth IRA lets it grow for later.

> Step inv-roth-what cites Internal Revenue Service, "Roth IRAs" (the source's own words):
> If you satisfy the requirements, qualified distributions are tax-free.
[step.inv-roth-what.headline step headline ≤6 words] What a Roth IRA is
[step.inv-roth-what.line step line, under the headline ≤15 words] A retirement account. Qualified withdrawals later are tax-free.
[step.inv-roth-what.text step full text, behind More ≤153 characters] A Roth IRA is a retirement account. You don't deduct what you put in, and qualified withdrawals later are tax-free.

> Step inv-roth-limit cites Internal Revenue Service, "Roth IRAs" (the source's own words):
> If you satisfy the requirements, qualified distributions are tax-free.
[step.inv-roth-limit.headline step headline ≤6 words] Check the yearly limit
[step.inv-roth-limit.line step line, under the headline ≤15 words] The IRS sets how much you can add. It can depend on income.
[step.inv-roth-limit.text step full text, behind More ≤135 characters] Read the IRS's yearly limit before you put money in. How much you can add can depend on your income.
[step.inv-roth-limit.helper who has to help, for someone under 18 ≤126 characters] Under {intake.adult_age}, a parent or guardian opens the IRA with you as a custodial account.
[path.inv-spread.title pathway title, on the card and in its clip ≤40 characters] Spread it out and keep it balanced
[path.inv-spread.blurb pathway blurb, under the title ≤117 characters] A mix that fits when you'll need the money, spread wide, checked once or twice a year.

> Step inv-diversify cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-diversify.headline step headline ≤6 words] Spread your money out
[step.inv-diversify.line step line, under the headline ≤15 words] Many investments, so one that drops hurts less.
[step.inv-diversify.text step full text, behind More ≤157 characters] Spread your money across many investments, so one that drops hurts less. A broad index fund does part of this for you.

> Step inv-rebalance cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-rebalance.headline step headline ≤6 words] Rebalance once or twice a year
[step.inv-rebalance.line step line, under the headline ≤15 words] Check your mix and move it back to the one you chose.
[step.inv-rebalance.text step full text, behind More ≤103 characters] Once or twice a year, check your mix and move it back to the one you chose.
[path.inv-not-yet.title pathway title, on the card and in its clip ≤40 characters] Save first, invest later
[path.inv-not-yet.blurb pathway blurb, under the title ≤107 characters] Money you'll need within a year usually waits in savings. Learn the ideas now.

> Step mon-emergency-save cites Consumer Financial Protection Bureau, "Analyzing budgets (teacher guide)" (the source's own words):
> Budgeting helps ensure that you’ll have enough money for the things you need and the things you want, while still building your savings for future goals.
[step.mon-emergency-save.headline step headline ≤6 words] Save for emergencies first
[step.mon-emergency-save.line step line, under the headline ≤15 words] Set money aside before you invest money you might need soon.
[step.mon-emergency-save.text step full text, behind More ≤105 characters] Set money aside for emergencies before you invest money you might need soon.

> Step mon-fdic cites Federal Deposit Insurance Corporation, "Understanding Deposit Insurance" (the source's own words):
> One way we do this is by insuring deposits to at least $250,000 per depositor, per ownership category at each FDIC-insured bank.
[step.mon-fdic.headline step headline ≤6 words] Bank money is insured
[step.mon-fdic.line step line, under the headline ≤15 words] Covered up to at least $250,000 at an FDIC-insured bank. Stocks and crypto aren't.
[step.mon-fdic.text step full text, behind More ≤191 characters] Money in a checking or savings account at an FDIC-insured bank is insured up to at least $250,000. Stocks, bonds, mutual funds and crypto aren't.

## Pathways: Education

[path.edu-fafsa.title pathway title, on the card and in its clip ≤40 characters] Apply for aid with the FAFSA
[path.edu-fafsa.blurb pathway blurb, under the title ≤95 characters] The form that opens federal aid, and many schools' own scholarships.

> Step edu-aid-types cites College Foundation of North Carolina, "How to Pay for College" (the source's own words):
> Always start with the FAFSA because it’s necessary to determine your eligibility for federal and state financial aid.
[step.edu-aid-types.headline step headline ≤6 words] What financial aid is
[step.edu-aid-types.line step line, under the headline ≤15 words] Money given or lent for college, from government, states, schools and groups.
[step.edu-aid-types.text step full text, behind More ≤178 characters] Financial aid is money given or lent to help pay for college. It comes from the federal government, states, schools and private groups.

> Step edu-fafsa-first cites Consumer Financial Protection Bureau, "Paying for College" (the source's own words):
> Use the Your Financial Plan to Graduation Tool to create a plan to pay for college.
[step.edu-fafsa-first.headline step headline ≤6 words] Fill out the FAFSA
[step.edu-fafsa-first.line step line, under the headline ≤15 words] It opens federal aid, and many schools use it for their own awards.
[step.edu-fafsa-first.text step full text, behind More ≤173 characters] Fill out the FAFSA. It decides whether you can get federal aid, and many schools use it to award their own scholarships and grants.
[step.edu-fafsa-first.helper who has to help, for someone under 18 ≤96 characters] A parent or guardian usually adds their information to the FAFSA too.

> Step edu-nc-fafsa-help cites College Foundation of North Carolina, "How to Pay for College" (the source's own words):
> Always start with the FAFSA because it’s necessary to determine your eligibility for federal and state financial aid.
[step.edu-nc-fafsa-help.headline step headline ≤6 words] Get free FAFSA help
[step.edu-nc-fafsa-help.line step line, under the headline ≤15 words] CFNC helps North Carolina students with the FAFSA for free.
[step.edu-nc-fafsa-help.text step full text, behind More ≤88 characters] CFNC gives free help with the FAFSA to North Carolina students.

> Step edu-scholar-details cites Consumer Financial Protection Bureau, "Your financial path to graduation" (the source's own words):
> You may want to use this tool with someone you trust who can help you weigh your options.
[step.edu-scholar-details.headline step headline ≤6 words] Read each award's details
[step.edu-scholar-details.line step line, under the headline ≤15 words] What it covers, and what you have to keep doing to keep it.
[step.edu-scholar-details.text step full text, behind More ≤153 characters] For each scholarship or grant you get, read the details: what it covers and what you have to keep doing to keep it.

> Step edu-tax cites Internal Revenue Service, "Students" (the source's own words):
> If you're filing a tax return, you may need to include scholarships and grants as taxable income.
[step.edu-tax.headline step headline ≤6 words] Keep your award letters
[step.edu-tax.line step line, under the headline ≤15 words] Scholarships and grants can count as taxable income.
[step.edu-tax.text step full text, behind More ≤126 characters] Keep your award letters. Scholarships and grants can count as taxable income on a tax return.
[path.edu-scholar.title pathway title, on the card and in its clip ≤40 characters] Hunt for scholarships
[path.edu-scholar.blurb pathway blurb, under the title ≤95 characters] Find awards that fit you, read the fine print, and keep the letters.

> Step edu-nc-scholar cites College Foundation of North Carolina, "How to Pay for College" (the source's own words):
> Always start with the FAFSA because it’s necessary to determine your eligibility for federal and state financial aid.
[step.edu-nc-scholar.headline step headline ≤6 words] Search NC scholarships
[step.edu-nc-scholar.line step line, under the headline ≤15 words] CFNC's scholarship search finds North Carolina awards.
[step.edu-nc-scholar.text step full text, behind More ≤80 characters] Use CFNC's scholarship search for North Carolina awards.
[path.edu-cost.title pathway title, on the card and in its clip ≤40 characters] Know what college will cost
[path.edu-cost.blurb pathway blurb, under the title ≤97 characters] Estimate what you'd borrow and what you'd need to earn to pay it back.

> Step edu-earnings cites National Center for Education Statistics, Condition of Education, "Annual Earnings by Educational Attainment" (the source's own words):
> For 25- to 34-year-olds who worked full time, year round, those who had higher educational attainment also had higher median earnings in 2022.
[step.edu-earnings.headline step headline ≤6 words] Education and earnings
[step.edu-earnings.line step line, under the headline ≤15 words] Among full-time workers aged 25 to 34, more education meant higher median earnings in 2022.
[step.edu-earnings.text step full text, behind More ≤141 characters] For people aged 25 to 34 working full time, those with more education had higher median earnings in 2022.

> Step edu-path-tool cites Consumer Financial Protection Bureau, "Your financial path to graduation" (the source's own words):
> You may want to use this tool with someone you trust who can help you weigh your options.
[step.edu-path-tool.headline step headline ≤6 words] Estimate what you'd owe
[step.edu-path-tool.line step line, under the headline ≤15 words] The CFPB's tool shows the loans you'd owe and the pay you'd need.
[step.edu-path-tool.text step full text, behind More ≤175 characters] Use the CFPB's Your Financial Path to Graduation tool to estimate what you'd owe in loans and what you'd need to earn to repay them.
[step.edu-path-tool.helper who has to help, for someone under 18 ≤122 characters] The tool suggests using it with someone you trust: a parent, guardian or school counselor.

> Step edu-loans-compare cites Consumer Financial Protection Bureau, "Paying for College" (the source's own words):
> Use the Your Financial Plan to Graduation Tool to create a plan to pay for college.
[step.edu-loans-compare.headline step headline ≤6 words] Compare loans before borrowing
[step.edu-loans-compare.line step line, under the headline ≤15 words] Federal and private loans have different rules.
[step.edu-loans-compare.text step full text, behind More ≤143 characters] If you'll need loans, compare them before you borrow. Federal loans and private loans have different rules.

> Step edu-moment cites World Bank, Policy Research Working Paper 8161 (Tim Kaiser and Lukas Menkhoff), "Does Financial Education Impact Financial Literacy and Financial Behavior, and If So, When?" (the source's own words):
> A meta-analysis of 126 impact evaluation studies finds that financial education significantly impacts financial behavior and, to an even larger extent, financial literacy.
[step.edu-moment.headline step headline ≤6 words] Learn skills right when needed
[step.edu-moment.line step line, under the headline ≤15 words] Money lessons stick best right before you use them, research finds.
[step.edu-moment.text step full text, behind More ≤198 characters] Learn a money skill right before you'll use it, such as reading a loan offer the week you get one. Research finds that's when money lessons stick best.
[path.edu-529.title pathway title, on the card and in its clip ≤40 characters] Save for school in an NC 529
[path.edu-529.blurb pathway blurb, under the title ≤95 characters] A North Carolina account for school savings, often opened by family.

> Step edu-529-what cites College Foundation of North Carolina, "NC 529 FAQs" (the source's own words):
> Have questions about how an NC 529 works?
[step.edu-529-what.headline step headline ≤6 words] What a 529 plan is
[step.edu-529-what.line step line, under the headline ≤15 words] An account for school savings. NC 529 earnings grow tax-free for qualified costs.
[step.edu-529-what.text step full text, behind More ≤188 characters] A 529 plan is an account for saving toward school. In the NC 529 Plan, earnings grow tax-free while they're used for qualified education costs.

> Step edu-529-open cites College Foundation of North Carolina, "NC 529 FAQs" (the source's own words):
> Have questions about how an NC 529 works?
[step.edu-529-open.headline step headline ≤6 words] Open an NC 529 account
[step.edu-529-open.line step line, under the headline ≤15 words] Or ask family to give to one, naming the student who'll use it.
[step.edu-529-open.text step full text, behind More ≤121 characters] Open an NC 529 account, or ask family to give to one, and name the student who'll use it.
[step.edu-529-open.helper who has to help, for someone under 18 ≤145 characters] Under {intake.adult_age}, a parent, guardian or relative opens the account and names you as the beneficiary.

> Step edu-529-careful cites College Foundation of North Carolina, "NC 529 FAQs" (the source's own words):
> Have questions about how an NC 529 works?
[step.edu-529-careful.headline step headline ≤6 words] Spend 529 money on school
[step.edu-529-careful.line step line, under the headline ≤15 words] Money taken out for other things owes tax and a penalty on earnings.
[step.edu-529-careful.text step full text, behind More ≤145 characters] Money taken out of a 529 for something that isn't an education cost owes tax, and a penalty on the earnings.
[path.edu-learn.title pathway title, on the card and in its clip ≤40 characters] Learn money skills when they count
[path.edu-learn.blurb pathway blurb, under the title ≤73 characters] Money lessons stick best right before you use them.

> Step mon-budget-what cites Consumer Financial Protection Bureau, "Analyzing budgets (teacher guide)" (the source's own words):
> Budgeting helps ensure that you’ll have enough money for the things you need and the things you want, while still building your savings for future goals.
[step.mon-budget-what.headline step headline ≤6 words] What a budget is
[step.mon-budget-what.line step line, under the headline ≤15 words] A plan for spending and saving the money coming in.
[step.mon-budget-what.text step full text, behind More ≤102 characters] A budget is a plan for how to spend and save the money you have coming in.

## Pathways: Managing money

[path.mon-budget.title pathway title, on the card and in its clip ≤40 characters] Make a budget
[path.mon-budget.blurb pathway blurb, under the title ≤62 characters] Plan where your money goes before it goes.

> Step mon-50-30-20 cites Consumer Financial Protection Bureau, "Analyzing budgets (teacher guide)" (the source's own words):
> Budgeting helps ensure that you’ll have enough money for the things you need and the things you want, while still building your savings for future goals.
[step.mon-50-30-20.headline step headline ≤6 words] Try the 50-30-20 rule
[step.mon-50-30-20.line step line, under the headline ≤15 words] About half for needs, under a third for wants, a fifth for savings.
[step.mon-50-30-20.text step full text, behind More ≤167 characters] Try the 50-30-20 rule: about half of what you earn for needs, a little under a third for wants, and a fifth for savings goals.
[path.mon-bank.title pathway title, on the card and in its clip ≤40 characters] Open a bank account
[path.mon-bank.blurb pathway blurb, under the title ≤85 characters] Somewhere insured to keep your money, and the fees to watch.

> Step mon-bank-checklist cites Consumer Financial Protection Bureau, "Bank accounts and services" (the source's own words):
> When choosing and using your bank or credit union account, it is important to know your options.
[step.mon-bank-checklist.headline step headline ≤6 words] Open a bank account
[step.mon-bank-checklist.line step line, under the headline ≤15 words] The CFPB's checklist says what to bring and what to compare.
[step.mon-bank-checklist.text step full text, behind More ≤130 characters] Open a checking or savings account. The CFPB's checklist says what to bring and what to compare.
[step.mon-bank-checklist.helper who has to help, for someone under 18 ≤138 characters] Under {intake.adult_age}, bring a parent or guardian: each bank sets its own rules for young customers.

> Step mon-overdraft cites Consumer Financial Protection Bureau, "Bank accounts and services" (the source's own words):
> When choosing and using your bank or credit union account, it is important to know your options.
[step.mon-overdraft.headline step headline ≤6 words] Know overdraft before saying yes
[step.mon-overdraft.line step line, under the headline ≤15 words] Overdraft fees add up fast.
[step.mon-overdraft.text step full text, behind More ≤121 characters] Find out what overdraft coverage is before you say yes to it. Overdraft fees add up fast.
[path.mon-credit.title pathway title, on the card and in its clip ≤40 characters] Build credit with care
[path.mon-credit.blurb pathway blurb, under the title ≤90 characters] What a credit report and score are, and how to keep yours clean.

> Step mon-credit-what cites Consumer Financial Protection Bureau, "Credit reports and scores" (the source's own words):
> You should check your credit reports at least once a year to make sure there are no errors that could lower your score, keep you from qualifying for credit or receiving the best available terms on a loan.
[step.mon-credit-what.headline step headline ≤6 words] What credit reports and scores are
[step.mon-credit-what.line step line, under the headline ≤15 words] A report lists how you've borrowed and repaid. Lenders use it and your score.
[step.mon-credit-what.text step full text, behind More ≤158 characters] A credit report lists how you've borrowed and paid back. A credit score is a number made from it, and lenders use both.

> Step mon-credit-check cites Consumer Financial Protection Bureau, "Credit reports and scores" (the source's own words):
> You should check your credit reports at least once a year to make sure there are no errors that could lower your score, keep you from qualifying for credit or receiving the best available terms on a loan.
[step.mon-credit-check.headline step headline ≤6 words] Check your reports every year
[step.mon-credit-check.line step line, under the headline ≤15 words] Look for mistakes. Checking your own report doesn't lower your score.
[step.mon-credit-check.text step full text, behind More ≤148 characters] Check your credit reports at least once a year for mistakes. Checking your own report doesn't lower your score.
[path.mon-emergency.title pathway title, on the card and in its clip ≤40 characters] Build an emergency fund
[path.mon-emergency.blurb pathway blurb, under the title ≤90 characters] Savings for surprises, so one bill doesn't knock your plan over.

> Step mon-emergency-why cites Board of Governors of the Federal Reserve System, "Economic Well-Being of U.S. Households in 2024" (the source's own words):
> Sixty-three percent of adults said they would cover a hypothetical $400 emergency expense exclusively using cash or its equivalent, unchanged from 2022 and 2023 but down from a high of 68 percent in 2021.
[step.mon-emergency-why.headline step headline ≤6 words] Why an emergency fund helps
[step.mon-emergency-why.line step line, under the headline ≤15 words] 63 percent of adults said they'd cover a surprise $400 with cash or its equivalent.
[step.mon-emergency-why.text step full text, behind More ≤236 characters] In a Federal Reserve survey, 63 percent of adults said they'd cover a surprise $400 expense with cash or its equivalent. Savings set aside for surprises is what makes that possible.

> Step mon-habits cites Consumer Financial Protection Bureau, "Building blocks to help youth achieve financial capability: A new model and recommendations" (the source's own words):
> To navigate the financial marketplace effectively, adults need financial knowledge and skills, access to resources, and the capacity to apply their money skills and habits to financial decisions.
[step.mon-habits.headline step headline ≤6 words] Start small money habits now
[step.mon-habits.line step line, under the headline ≤15 words] Save part of what you get before you spend it.
[step.mon-habits.text step full text, behind More ≤140 characters] Money habits start young. Practise small choices now, like saving part of what you get before you spend.

## Pathways: Job opportunities

[path.job-rules.title pathway title, on the card and in its clip ≤40 characters] Find a job you're allowed to do
[path.job-rules.blurb pathway blurb, under the title ≤86 characters] Which jobs and hours are open at your age, and the paperwork.

> Step job-check-first cites U.S. Department of Labor, Wage and Hour Division, "YouthRules: Young Workers" (the source's own words):
> First check whether you can work at that job while you are under the age of 18.
[step.job-check-first.headline step headline ≤6 words] Check the job fits your age
[step.job-check-first.line step line, under the headline ≤15 words] The rules depend on your age and the work.
[step.job-check-first.text step full text, behind More ≤137 characters] Before you take a job, check that it's allowed at your age. The rules depend on your age and the work.
[step.job-check-first.helper who has to help, for someone under 18 ≤105 characters] Under {intake.adult_age}, a parent or guardian can check the rules with you.

> Step job-age-rules cites U.S. Department of Labor, Wage and Hour Division, "Fact Sheet #43: Child Labor Provisions of the FLSA for Nonagricultural Occupations" (the source's own words):
> Young persons 14 and 15 years of age may be employed outside school hours in a variety of non-manufacturing and non-hazardous jobs for limited periods of time and under specified conditions.
[step.job-age-rules.headline step headline ≤6 words] Work rules under 18
[step.job-age-rules.line step line, under the headline ≤15 words] At 14 and 15, many non-hazardous jobs are open outside school, for limited hours.
[step.job-age-rules.text step full text, behind More ≤201 characters] Federal law limits the jobs and hours for workers under 18. At 14 and 15 you can work outside school hours in many non-hazardous jobs, for limited hours.

> Step job-hazard cites U.S. Department of Labor, Wage and Hour Division, "Fact Sheet #43: Child Labor Provisions of the FLSA for Nonagricultural Occupations" (the source's own words):
> Young persons 14 and 15 years of age may be employed outside school hours in a variety of non-manufacturing and non-hazardous jobs for limited periods of time and under specified conditions.
[step.job-hazard.headline step headline ≤6 words] No hazardous jobs under 18
[step.job-hazard.line step line, under the headline ≤15 words] The Secretary of Labor decides which jobs count as hazardous.
[step.job-hazard.text step full text, behind More ≤110 characters] No one under 18 may work in a job the Secretary of Labor has declared hazardous.

> Step job-nc-cert cites North Carolina Department of Labor, "Youth Employment Certificate" (the source's own words):
> Youth under the age of 18 who work in North Carolina must have a Youth Employment Certificate.
[step.job-nc-cert.headline step headline ≤6 words] Get an NC work certificate
[step.job-nc-cert.line step line, under the headline ≤15 words] Under 18 in North Carolina? Your employer starts it, then you sign online.
[step.job-nc-cert.text step full text, behind More ≤162 characters] In North Carolina, workers under 18 need a Youth Employment Certificate. Your employer starts it, then you sign it online.
[step.job-nc-cert.helper who has to help, for someone under 18 ≤81 characters] A parent or guardian signs the certificate too, by email.
[path.job-pay.title pathway title, on the card and in its clip ≤40 characters] Know your pay and taxes
[path.job-pay.blurb pathway blurb, under the title ≤76 characters] The minimum wage, the W-4, and what counts as income.

> Step job-minwage cites U.S. Department of Labor, Wage and Hour Division, "Minimum Wage" (the source's own words):
> The federal minimum wage is $7.25 per hour effective July 24, 2009.
[step.job-minwage.headline step headline ≤6 words] Know the minimum wage
[step.job-minwage.line step line, under the headline ≤15 words] $7.25 an hour federally. Where your state's is higher, you get that.
[step.job-minwage.text step full text, behind More ≤170 characters] The federal minimum wage is $7.25 an hour. Many states set their own, and where a state's is higher, workers get the higher one.

> Step job-w4 cites Internal Revenue Service, "Tax tips for students working summer jobs" (the source's own words):
> Not all the money they earn will make it to their pocket because employers must withhold taxes from their paycheck.
[step.job-w4.headline step headline ≤6 words] Fill out a W-4
[step.job-w4.line step line, under the headline ≤15 words] It tells your employer how much federal income tax to take out.
[step.job-w4.text step full text, behind More ≤171 characters] When you start a job you'll fill out a Form W-4, so your employer knows how much federal income tax to take out of each paycheck.

> Step job-tips cites Internal Revenue Service, "Tax tips for students working summer jobs" (the source's own words):
> Not all the money they earn will make it to their pocket because employers must withhold taxes from their paycheck.
[step.job-tips.headline step headline ≤6 words] Log your tips
[step.job-tips.line step line, under the headline ≤15 words] Tips are taxable income. Keep a daily log.
[step.job-tips.text step full text, behind More ≤72 characters] Tips are taxable income. Keep a daily log of them.

> Step job-self cites Internal Revenue Service, "Tax tips for students working summer jobs" (the source's own words):
> Not all the money they earn will make it to their pocket because employers must withhold taxes from their paycheck.
[step.job-self.headline step headline ≤6 words] Gig money is taxable too
[step.job-self.line step line, under the headline ≤15 words] Babysitting, lawn care and gig work usually count as self-employment.
[step.job-self.text step full text, behind More ≤135 characters] Babysitting, lawn care and gig work usually count as self-employment, and that money is taxable too.
[path.job-apprentice.title pathway title, on the card and in its clip ≤40 characters] Earn while you learn
[path.job-apprentice.blurb pathway blurb, under the title ≤77 characters] Apprenticeships pay you to train for a skilled career.

> Step job-apprentice-what cites U.S. Department of Labor, "Apprenticeship" (the source's own words):
> Apprenticeships combine paid on-the-job training with classroom instruction to prepare workers for highly-skilled careers.
[step.job-apprentice-what.headline step headline ≤6 words] What an apprenticeship is
[step.job-apprentice-what.line step line, under the headline ≤15 words] You're paid to train on the job while taking classes.
[step.job-apprentice-what.text step full text, behind More ≤127 characters] An apprenticeship pays you to train on the job while you take classes toward a skilled career.

> Step job-education-pays cites National Center for Education Statistics, Condition of Education, "Employment and Unemployment Rates by Educational Attainment" (the source's own words):
> In 2023, some 80 percent of 25- to 34-year-olds were employed, and 4 percent of 25- to 34-year-olds in the labor force were unemployed.
[step.job-education-pays.headline step headline ≤6 words] Education and jobs
[step.job-education-pays.line step line, under the headline ≤15 words] Among 25- to 34-year-olds, people with more education were more likely to have jobs.
[step.job-education-pays.text step full text, behind More ≤132 characters] Among 25- to 34-year-olds, the more education people had, the more likely they were to have a job.
[path.job-business.title pathway title, on the card and in its clip ≤40 characters] Start a small business
[path.job-business.blurb pathway blurb, under the title ≤82 characters] Find customers, write the plan, and count the costs first.

> Step job-biz-market cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.job-biz-market.headline step headline ≤6 words] Research your market
[step.job-biz-market.line step line, under the headline ≤15 words] Find out who your customers would be and who else sells to them.
[step.job-biz-market.text step full text, behind More ≤125 characters] Start with market research: find out who your customers would be and who else sells to them.

> Step job-biz-plan cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.job-biz-plan.headline step headline ≤6 words] Write a business plan
[step.job-biz-plan.line step line, under the headline ≤15 words] The SBA calls it the foundation of a business.
[step.job-biz-plan.text step full text, behind More ≤96 characters] Write a business plan. The SBA calls it the foundation of a business.

> Step job-biz-costs cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.job-biz-costs.headline step headline ≤6 words] Count your startup costs
[step.job-biz-costs.line step line, under the headline ≤15 words] Work them out before you spend anything.
[step.job-biz-costs.text step full text, behind More ≤77 characters] Work out your startup costs before you spend anything.
[path.job-first-gig.title pathway title, on the card and in its clip ≤40 characters] Earn with small gigs
[path.job-first-gig.blurb pathway blurb, under the title ≤101 characters] Babysitting, lawn care and other gigs, and the taxes that come with them.

## The side chat's topics

[topic.index-funds.title topic name, in the chat and its clip ≤24 characters] Index funds
[topic.etfs.title topic name, in the chat and its clip ≤24 characters] ETFs
[topic.compound-interest.title topic name, in the chat and its clip ≤24 characters] Compound interest
[topic.fees.title topic name, in the chat and its clip ≤24 characters] Fees
[topic.brokerage.title topic name, in the chat and its clip ≤32 characters] Opening an investing account
[topic.roth.title topic name, in the chat and its clip ≤24 characters] Roth IRAs
[topic.fafsa.title topic name, in the chat and its clip ≤24 characters] The FAFSA
[topic.scholarships.title topic name, in the chat and its clip ≤27 characters] Scholarships and grants
[topic.college-cost.title topic name, in the chat and its clip ≤24 characters] Paying for college
[topic.nc529.title topic name, in the chat and its clip ≤30 characters] Saving for school (NC 529)
[topic.education-pays.title topic name, in the chat and its clip ≤24 characters] Does more school pay
[topic.budget.title topic name, in the chat and its clip ≤24 characters] Budgets
[topic.bank.title topic name, in the chat and its clip ≤24 characters] Bank accounts
[topic.credit.title topic name, in the chat and its clip ≤29 characters] Credit reports and scores
[topic.emergency.title topic name, in the chat and its clip ≤24 characters] Emergency funds
[topic.insurance.title topic name, in the chat and its clip ≤24 characters] Is my money insured
[topic.work-rules.title topic name, in the chat and its clip ≤24 characters] Jobs at your age
[topic.work-permit.title topic name, in the chat and its clip ≤34 characters] Work permits in North Carolina
[topic.pay.title topic name, in the chat and its clip ≤28 characters] Pay and the minimum wage
[topic.job-taxes.title topic name, in the chat and its clip ≤26 characters] Taxes on what you earn
[topic.apprenticeship.title topic name, in the chat and its clip ≤24 characters] Apprenticeships
[topic.business.title topic name, in the chat and its clip ≤24 characters] Starting a business

## About the SI

[about.0.heading heading ≤16 characters] How it works
[about.0.text.0 paragraph ≤230 characters] You answer six questions. The SI picks pathways from a list people wrote ahead of time, using your goals, age, time frame, experience, money and state. It doesn't invent steps.
[about.0.text.1 paragraph ≤216 characters] Every step cites one of {sources} public sources: {federal} federal pages, {state} North Carolina pages and {research} research reports, each read on the date shown.
[about.0.text.2 paragraph ≤376 characters] The side chat finds the passage closest to your question two ways: a word match that counts shared words, rare ones counting more, and an embedding search that compares lists of whole numbers made for each word ahead of time. It ranks {passages} passages and quotes the best one word for word.
[about.0.text.3 paragraph ≤213 characters] The embeddings come from {model}, cut to {words} words with {dims} numbers each and turned into whole numbers. Nothing is sent anywhere and nothing new is written.
[about.1.heading heading ≤20 characters] What it can't do
[about.1.text.0 paragraph ≤197 characters] It isn't a financial advisor and doesn't know your whole situation. It shares general information, and every quote comes from a source a person chose.
[about.1.text.1 paragraph ≤157 characters] It doesn't search the internet. If the library doesn't hold an answer, the chat says so and lists the topics it knows.
[about.1.text.2 paragraph ≤153 characters] It never promises a money result and never tells you to buy a particular investment. Any investment can lose value.
[about.2.heading heading ≤31 characters] Why some funds may be named
[about.2.text.0 paragraph ≤218 characters] The team may name a few broad index funds as examples of a kind. They'd be the same for everyone, never picked from your answers, and each would sit beside its source.
[about.3.heading heading ≤17 characters] What it keeps
[about.3.text.0 paragraph ≤162 characters] Your answers stay in this tab and are gone when you close it. Your zip code is used once to find your state, then dropped.
[about.3.text.1 paragraph ≤200 characters] If you press Keep in this browser, it keeps the ids of your path's steps and sources, nothing you typed. Save as a file gives you the same path as text.
[about.4.heading heading ≤15 characters] Who made it
[about.4.text.0 paragraph ≤171 characters] A student team designed it for the Presidential SI Challenge. Sam Gilson built it with Builder and Claude, an AI model, as tools.
[about.4.text.1 paragraph ≤162 characters] Sources last checked {checked}. A source read more than {library.max_age_days} days before that fails the app's own tests.

## Words beside the clips (some are drawn in the clip too)

[clip.kept words beside a clip ≤56 characters] The card slides right into your path.
[clip.skipped words beside a clip ≤57 characters] The card slides left, out of the deck.
[clip.deck-investing words beside a clip ≤37 characters] A new deck: Investing.
[clip.deck-education words beside a clip ≤37 characters] A new deck: Education.
[clip.deck-money words beside a clip ≤43 characters] A new deck: Managing money.
[clip.deck-jobs words beside a clip ≤47 characters] A new deck: Job opportunities.
[clip.path-built words beside a clip ≤77 characters] The cards you kept fold into one path, each step once.
[clip.source-open words beside a clip ≤67 characters] The source opens at the passage the SI quoted.
[clip.card-inv-learn words beside a clip ≤65 characters] The card arrives: Learn the big ideas first.
[clip.card-inv-start words beside a clip ≤72 characters] The card arrives: Open an account and start small.
[clip.card-inv-roth words beside a clip ≤67 characters] The card arrives: Put job money in a Roth IRA.
[clip.card-inv-spread words beside a clip ≤76 characters] The card arrives: Spread it out and keep it balanced.
[clip.card-inv-not-yet words beside a clip ≤63 characters] The card arrives: Save first, invest later.
[clip.card-edu-fafsa words beside a clip ≤68 characters] The card arrives: Apply for aid with the FAFSA.
[clip.card-edu-scholar words beside a clip ≤60 characters] The card arrives: Hunt for scholarships.
[clip.card-edu-cost words beside a clip ≤67 characters] The card arrives: Know what college will cost.
[clip.card-edu-529 words beside a clip ≤68 characters] The card arrives: Save for school in an NC 529.
[clip.card-edu-learn words beside a clip ≤76 characters] The card arrives: Learn money skills when they count.
[clip.card-mon-budget words beside a clip ≤50 characters] The card arrives: Make a budget.
[clip.card-mon-bank words beside a clip ≤57 characters] The card arrives: Open a bank account.
[clip.card-mon-credit words beside a clip ≤61 characters] The card arrives: Build credit with care.
[clip.card-mon-emergency words beside a clip ≤62 characters] The card arrives: Build an emergency fund.
[clip.card-job-rules words beside a clip ≤72 characters] The card arrives: Find a job you're allowed to do.
[clip.card-job-pay words beside a clip ≤62 characters] The card arrives: Know your pay and taxes.
[clip.card-job-apprentice words beside a clip ≤58 characters] The card arrives: Earn while you learn.
[clip.card-job-business words beside a clip ≤61 characters] The card arrives: Start a small business.
[clip.card-job-first-gig words beside a clip ≤58 characters] The card arrives: Earn with small gigs.
[clip.topic-index-funds words beside a clip ≤56 characters] The path rebuilds around Index funds.
[clip.topic-etfs words beside a clip ≤47 characters] The path rebuilds around ETFs.
[clip.topic-compound-interest words beside a clip ≤63 characters] The path rebuilds around Compound interest.
[clip.topic-fees words beside a clip ≤47 characters] The path rebuilds around Fees.
[clip.topic-brokerage words beside a clip ≤77 characters] The path rebuilds around Opening an investing account.
[clip.topic-roth words beside a clip ≤53 characters] The path rebuilds around Roth IRAs.
[clip.topic-fafsa words beside a clip ≤53 characters] The path rebuilds around The FAFSA.
[clip.topic-scholarships words beside a clip ≤71 characters] The path rebuilds around Scholarships and grants.
[clip.topic-college-cost words beside a clip ≤65 characters] The path rebuilds around Paying for college.
[clip.topic-nc529 words beside a clip ≤75 characters] The path rebuilds around Saving for school (NC 529).
[clip.topic-education-pays words beside a clip ≤67 characters] The path rebuilds around Does more school pay.
[clip.topic-budget words beside a clip ≤51 characters] The path rebuilds around Budgets.
[clip.topic-bank words beside a clip ≤58 characters] The path rebuilds around Bank accounts.
[clip.topic-credit words beside a clip ≤73 characters] The path rebuilds around Credit reports and scores.
[clip.topic-emergency words beside a clip ≤61 characters] The path rebuilds around Emergency funds.
[clip.topic-insurance words beside a clip ≤66 characters] The path rebuilds around Is my money insured.
[clip.topic-work-rules words beside a clip ≤62 characters] The path rebuilds around Jobs at your age.
[clip.topic-work-permit words beside a clip ≤80 characters] The path rebuilds around Work permits in North Carolina.
[clip.topic-pay words beside a clip ≤72 characters] The path rebuilds around Pay and the minimum wage.
[clip.topic-job-taxes words beside a clip ≤70 characters] The path rebuilds around Taxes on what you earn.
[clip.topic-apprenticeship words beside a clip ≤61 characters] The path rebuilds around Apprenticeships.
[clip.topic-business words beside a clip ≤66 characters] The path rebuilds around Starting a business.
[clip.explain-compound words beside a clip ≤130 characters] Compound interest: each year's interest is added on, and the next year's interest counts it too.
[clip.explain-index words beside a clip ≤93 characters] An index fund holds every investment in its index, a slice of each.
[clip.explain-fees words beside a clip ≤106 characters] A yearly fee takes a slice every year, and what that slice would have earned.
[clip.explain-budget words beside a clip ≤81 characters] A budget sends what comes in to needs, wants and savings.
[clip.explain-search words beside a clip ≤143 characters] The SI scores each passage two ways, by shared words and by embeddings, and puts the two rankings together.

## The Criteria tab (for the team)


> The rubric's own words: The team clearly articulates a local/community problem and explains how the solution can improve outcomes.
[criteria.problem.gap what's still missing ≤102 characters] the team's statement of the problem in their own community, in their words

> The rubric's own words: The team's project is relevant to the priorities, values, or vision of the President and his Administration.
[criteria.relevance.gap what's still missing ≤76 characters] the team writes this; the app makes no claim about it

> The rubric's own words: The team describes the creation and testing of the solution, including iteration cycles, setbacks, and improvements.
[criteria.process.gap what's still missing ≤138 characters] the team's own notes from trying the app (GP-Q13 B), and the journal's entries chosen for the narrative

> The rubric's own words: The team clearly explains how AI is integrated into the solution and includes testing, accuracy evaluation, or user feedback if applicable.
[criteria.validation.gap what's still missing ≤58 characters] user feedback from the team's own tries

> The rubric's own words: The solution shows novel thinking, a unique application of AI, and a creative adaptation to the community context.
[criteria.originality.gap what's still missing ≤55 characters] the team's own account of what's new

> The rubric's own words: The team explains the purpose, development journey, AI technologies used, community impact, and future enhancements.
[criteria.narrative.gap what's still missing ≤46 characters] the team writes the narrative

> The rubric's own words: Supplementary media (e.g., demo video, app walkthrough, poster) is clear, engaging, and enhances understanding of the solution.
[criteria.media.gap what's still missing ≤66 characters] a demo video or walkthrough, made by the team

## Notes for Sam

