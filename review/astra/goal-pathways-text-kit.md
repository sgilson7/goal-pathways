# Goal Pathways: the app's words, for a rewrite

Goal Pathways is a browser tool for high school students (14 to 18) in the Presidential AI Challenge. You answer seven quick questions (the last one's optional), swipe through decks of pathways toward goals like investing, a first job or college, and the pathways you keep become one plan. Every step cites a public source, and the side chat answers by quoting a source word for word.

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

<!-- verbatim sources: a4147d35fd7b1f9b (rewrite.py checks this; leave it) -->

## The screens: headings, buttons and messages

[str.app.tagline line ≤96 characters] Swipe through pathways to your goals, each step from a public source.
[str.app.data_error line ≤52 characters] Can't read the app data. {problem}
[str.nav.intake label ≤16 characters] Your answers
[str.nav.deck label ≤9 characters] Swipe
[str.nav.path label ≤13 characters] Your plan
[str.nav.sources label ≤11 characters] Sources
[str.nav.about label ≤16 characters] About the SI
[str.nav.criteria label ≤12 characters] Criteria
[str.intake.heading label ≤25 characters] Seven quick questions
[str.intake.intro line ≤51 characters] Your answers stay on this device.
[str.intake.age.label label ≤20 characters] How old are you?
[str.intake.age.hint label ≤20 characters] Use whole years.
[str.intake.money.label line ≤56 characters] How much money are you starting with?
[str.intake.money.hint line ≤76 characters] An estimate in dollars is fine, like 250 or 1,200.50.
[str.intake.zip.label label ≤25 characters] What's your ZIP code?
[str.intake.zip.hint line ≤76 characters] We use it to find your state, then drop the ZIP code.
[str.intake.goals.label line ≤62 characters] What do you want to do? Pick any that fit.
[str.intake.time_frame.label line ≤56 characters] When do you want to reach your goals?
[str.intake.experience.label line ≤58 characters] How far along are you with these goals?
[str.intake.done label ≤17 characters] Show pathways
[str.intake.fix line ≤81 characters] A few answers need a change. See the note under each one.
[str.intake.age.missing label ≤28 characters] Enter your age in years.
[str.intake.age.not_number line ≤61 characters] Use a whole number for your age, like 16.
[str.intake.age.too_young line ≤85 characters] You'll need to be {intake.min_age} or older to use this app.
[str.intake.age.too_old line ≤65 characters] Enter an age of {intake.max_age} or younger.
[str.intake.money.missing line ≤51 characters] Enter an amount. Zero counts too.
[str.intake.money.not_number line ≤76 characters] Use dollars and optional cents, like 250 or 1,200.50.
[str.intake.money.too_precise line ≤73 characters] Use at most two digits after the decimal for cents.
[str.intake.money.negative line ≤63 characters] Enter what you have now, even if it's zero.
[str.intake.money.too_much line ≤51 characters] Enter {intake.max_money} or less.
[str.intake.zip.missing line ≤48 characters] Enter your five-digit ZIP code.
[str.intake.zip.not_zip line ≤57 characters] Use a five-digit ZIP code, like 27601.
[str.intake.zip.unknown line ≤88 characters] We don't recognize that ZIP code. Check the first three digits.
[str.intake.goals.missing line ≤41 characters] Choose at least one goal.
[str.intake.time_frame.missing label ≤24 characters] Choose a time frame.
[str.intake.experience.missing line ≤46 characters] Choose your experience level.
[str.intake.state line ≤116 characters] You're in {state} based on your ZIP code. We kept the state and dropped the ZIP code.
[str.intake.state.nc line ≤62 characters] You'll see sources for North Carolina too.
[str.intake.changed line ≤90 characters] You changed your answers, so deal again for cards that fit them.
[str.intake.prefs.label line ≤52 characters] Anything you want help with first?
[str.intake.prefs.hint line ≤56 characters] Pick one for each goal, or skip this.
[str.intake.words.label line ≤46 characters] Your goals, in your own words
[str.intake.words.hint line ≤103 characters] Optional. Try "save up for a car". It stays on your device and isn't saved.
[str.intake.words.match label ≤18 characters] Match my goals
[str.intake.words.matched line ≤68 characters] Looks like {goals}. Uncheck any that don't fit.
[str.intake.words.none line ≤92 characters] We couldn't match that to the five goals below. Pick any that fit.
[str.deck.for line ≤46 characters] Fits what you picked: {goals}
[str.deck.progress line ≤71 characters] Card {at} of {count} · Deck {decks_at} of {decks}
[str.deck.keep label ≤8 characters] Keep
[str.deck.skip label ≤8 characters] Skip
[str.deck.keys line ≤76 characters] Swipe or use the arrow keys: right keeps, left skips.
[str.deck.empty line ≤73 characters] None of the pathways in this deck fit your answers.
[str.deck.steps label ≤9 characters] Steps
[str.deck.explainer label ≤16 characters] How it works
[str.deck.finished label ≤19 characters] All cards seen.
[str.deck.kept_count label ≤20 characters] You kept {kept}.
[str.deck.see_path label ≤17 characters] See your plan
[str.deck.next_deck label ≤13 characters] Next deck
[str.deck.done label ≤28 characters] Ready to make your plan?
[str.deck.confirm label ≤17 characters] Done swiping?
[str.deck.confirm_text line ≤101 characters] You've kept {kept}. Your plan won't include cards you haven't swiped yet.
[str.deck.confirm_none line ≤66 characters] Keep at least one pathway to build your plan.
[str.deck.keep_swiping label ≤16 characters] Keep swiping
[str.deck.make_plan label ≤16 characters] Make my plan
[str.path.heading label ≤13 characters] Your plan
[str.path.intro line ≤110 characters] Here are the steps from the {kept} pathways you kept, in the order to take them.
[str.path.empty line ≤96 characters] Your plan's empty. Keep a pathway or ask the side chat about a topic.
[str.path.topic line ≤81 characters] Your plan now starts with the steps that explain {topic}.
[str.path.topic_clear label ≤15 characters] Clear topic
[str.path.helper label ≤22 characters] Help from {helper}
[str.path.cite line ≤53 characters] {publisher}, “{title}”, read {read}
[str.path.draft line ≤72 characters] This step is a draft. A person hasn't read it yet.
[str.deck.draft line ≤63 characters] Draft steps. A person hasn't read them yet.
[str.viewer.mark line ≤41 characters] What the side chat quoted
[str.path.print label ≤9 characters] Print
[str.path.file label ≤16 characters] Save as file
[str.path.keep label ≤24 characters] Keep in this browser
[str.path.forget label ≤21 characters] Forget saved plan
[str.path.kept line ≤98 characters] This browser kept the step and source IDs. It didn't keep your answers.
[str.path.forgotten line ≤62 characters] Your saved plan is gone from this browser.
[str.path.restored line ≤73 characters] Here's the plan you kept in this browser last time.
[str.path.examples label ≤17 characters] Example funds
[str.path.no_examples line ≤120 characters] No funds are listed yet. Any examples the team adds will appear here with their sources.
[str.path.lose line ≤183 characters] Any investment can lose value. The SI shares general information from public sources. It doesn't give advice on what to do with your money.
[str.path.done label ≤8 characters] Done
[str.path.undone label ≤16 characters] Not done yet
[str.path.file_head line ≤140 characters] Your plan\n\nGeneral information from public sources that match your answers. This isn't financial advice.
[str.path.file_foot line ≤126 characters] Any investment can lose value. Check each source for the latest version before you act on it.
[str.path.view label ≤15 characters] View source
[str.path.cite_short label ≤22 characters] Source {publisher}
[str.path.start_over label ≤14 characters] Start over
[str.path.more label ≤8 characters] More
[str.path.first_one line ≤66 characters] Do this step first. It comes from {pathways}.
[str.path.first_many line ≤80 characters] Do these {count} steps first. They come from {pathways}.
[str.path.first_from line ≤101 characters] Do these {count} steps first. They come from {pathways} of your pathways.
[str.path.and label ≤7 characters] and
[str.path.chart label ≤25 characters] Your plan at a glance
[str.path.chart_done label ≤26 characters] {done} of {count} done
[str.path.less label ≤8 characters] Less
[str.chat.heading label ≤13 characters] Side chat
[str.chat.intro line ≤88 characters] Ask about any step, and the SI answers in a source's own words.
[str.chat.placeholder label ≤20 characters] Ask about a step
[str.chat.send label ≤7 characters] Ask
[str.chat.open label ≤18 characters] Open side chat
[str.chat.close label ≤19 characters] Close side chat
[str.chat.you label ≤7 characters] You
[str.chat.si label ≤6 characters] SI
[str.chat.empty label ≤27 characters] Enter a question first.
[str.chat.found_topic.0 line ≤72 characters] Sounds like {topic}. Here's what {publisher} says.
[str.chat.found_topic.1 line ≤60 characters] Here's how {publisher} explains {topic}.
[str.chat.found_topic.2 line ≤43 characters] From {publisher} on {topic}
[str.chat.found_passage.0 line ≤71 characters] The closest match I found comes from {publisher}.
[str.chat.found_passage.1 line ≤62 characters] Here's the closest match from {publisher}.
[str.chat.nothing.0 line ≤60 characters] I don't know that one yet. Try {topics}.
[str.chat.nothing.1 line ≤76 characters] I couldn't find a match in the library. Try {topics}.
[str.chat.view label ≤15 characters] View source
[str.chat.next label ≤16 characters] Next passage
[str.chat.no_more line ≤53 characters] You've seen every matching passage.
[str.chat.matched line ≤95 characters] This device matched your question by shared words and word meanings.
[str.chat.lose line ≤87 characters] Any investment can lose value, including index funds and ETFs.
[str.chat.try_heading label ≤18 characters] Try a question
[str.chat.try.0 label ≤25 characters] What's an index fund?
[str.chat.try.1 label ≤25 characters] What do fees cost me?
[str.chat.try.2 label ≤26 characters] Can I get a job at 15?
[str.chat.rebuilt line ≤52 characters] Your plan now starts with {topic}.
[str.chat.simpler line ≤147 characters] Your steps now show just the headline and short line, in the same order. Ask for more detail to open them all.
[str.chat.more_detail line ≤131 characters] All steps are open with their full text, in the same order. Ask for a simpler view to close them.
[str.chat.cite line ≤53 characters] {publisher}, “{title}”, read {read}
[str.sources.heading label ≤11 characters] Sources
[str.sources.intro line ≤97 characters] Here are the {count} sources the SI can quote, last checked {checked}.
[str.sources.open label ≤15 characters] Read source
[str.kind.federal label ≤11 characters] Federal
[str.kind.state label ≤18 characters] North Carolina
[str.kind.research label ≤12 characters] Research
[str.kind.company label ≤11 characters] Company
[str.source.read label ≤16 characters] Read {read}.
[str.source.licence label ≤22 characters] License {licence}.
[str.source.address label ≤14 characters] Link {url}
[str.source.original label ≤21 characters] Open the original
[str.source.back label ≤19 characters] Back to sources
[str.source.passage line ≤65 characters] We've highlighted the passage the SI quoted.
[str.source.draft line ≤73 characters] This entry is a draft. A person hasn't read it yet.
[str.about.heading label ≤16 characters] About the SI
[str.about.sources line ≤72 characters] See each source, when it was read and its license.
[str.about.scores_heading line ≤77 characters] How well it matches on {blind} questions written blind
[str.about.scores_row line ≤210 characters] {mode} got the right topic first {top1} of {count} times and in the top three {top3} times. It ranked a passage from that topic's sources first {passage} times.
[str.about.mode.words label ≤15 characters] Words alone
[str.about.mode.vectors label ≤20 characters] Embeddings alone
[str.about.mode.both label ≤17 characters] Both together
[str.criteria.heading label ≤12 characters] Criteria
[str.criteria.intro line ≤108 characters] See how the app addresses the {track} criteria and the evidence for each claim.
[str.criteria.row label ≤19 characters] {points} points
[str.criteria.gap label ≤22 characters] Still needed {gap}
[str.save.unreadable line ≤100 characters] We couldn't read your saved plan. It's set aside so you can start fresh.
[str.save.newer line ≤92 characters] Your saved plan came from a newer app version. We've set it aside.
[str.save.no_step line ≤97 characters] This app version can't convert your saved plan, so we've set it aside.
[str.clip.label label ≤13 characters] Animation

## Your answers: the choices

[intake.goals.investing choice ≤16 characters] Investing
[intake.goals.job choice ≤16 characters] Find a job
[intake.goals.money choice ≤16 characters] Manage money
[intake.goals.business choice ≤20 characters] Start a business
[intake.goals.scholarship choice ≤21 characters] Get a scholarship
[intake.time_frames.year choice ≤17 characters] Within a year
[intake.time_frames.few choice ≤24 characters] In one to five years
[intake.time_frames.long choice ≤24 characters] More than five years
[intake.experience.new choice ≤17 characters] Just starting
[intake.experience.some choice ≤16 characters] Tried a bit
[intake.experience.lots choice ≤16 characters] Done a lot
[intake.decks.investing deck name, on a tab and in the clips ≤16 characters] Investing
[intake.decks.education deck name, on a tab and in the clips ≤16 characters] Education
[intake.decks.money deck name, on a tab and in the clips ≤18 characters] Managing money
[intake.decks.jobs deck name, on a tab and in the clips ≤21 characters] Job opportunities
[intake.when.first plan heading ≤16 characters] Start here
[intake.when.soon plan heading ≤16 characters] Up next
[intake.when.later plan heading ≤16 characters] Later on

## Pathways: Investing

[path.inv-learn.title pathway title, on the card and in its clip ≤40 characters] Get to know investing
[path.inv-learn.blurb pathway blurb, under the title ≤143 characters] Learn what an index fund and an ETF do, how compound interest works, and why any investment can lose value.

> Step inv-what-index cites U.S. Securities and Exchange Commission (Investor.gov), "Index Fund" (the source's own words):
> These funds follow a passive investment strategy designed to achieve approximately the same return as a particular index before fees.
[step.inv-what-index.headline step headline ≤6 words] What's an index fund?
[step.inv-what-index.line step line, under the headline ≤15 words] It follows a market index, so your investment moves with it.
[step.inv-what-index.text step full text, behind More ≤158 characters] An index fund aims to match a market index. It usually trades less and charges less than a fund that picks investments.

> Step inv-what-etf cites U.S. Securities and Exchange Commission (Investor.gov), "Updated Investor Bulletin: Exchange-Traded Funds (ETFs)" (the source's own words):
> An ETF is a type of exchange-traded investment product available for retail investors.
[step.inv-what-etf.headline step headline ≤6 words] What's an ETF?
[step.inv-what-etf.line step line, under the headline ≤15 words] You can trade an ETF during the day, like a stock.
[step.inv-what-etf.text step full text, behind More ≤153 characters] An ETF is a fund you can buy or sell on an exchange during the day. Many follow an index. Each lists what it holds.

> Step inv-compound cites U.S. Securities and Exchange Commission (Investor.gov), "Compound Interest" (the source's own words):
> Interest paid on principal and on accumulated interest.
[step.inv-compound.headline step headline ≤6 words] How compound interest adds up
[step.inv-compound.line step line, under the headline ≤15 words] You earn interest on your earlier interest too. Investments can still lose value.
[step.inv-compound.text step full text, behind More ≤215 characters] Compound interest means you earn interest on what you put in and on earlier interest. Leaving money invested gives it time to add up. Any investment can lose value.

> Step inv-lose cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-lose.headline step headline ≤6 words] Any investment can lose value
[step.inv-lose.line step line, under the headline ≤15 words] You'll usually keep money you need soon out of riskier investments.
[step.inv-lose.text step full text, behind More ≤256 characters] Any investment can lose value, including index funds and ETFs. If you need the money soon, you'll usually keep it out of riskier investments. Years give you more time to wait out the ups and downs.

> Step inv-fees-check cites U.S. Securities and Exchange Commission (Investor.gov), "How Fees and Expenses Affect Your Investment Portfolio" (the source's own words):
> These fees may seem small, but over time they can have a major impact on your investment portfolio.
[step.inv-fees-check.headline step headline ≤6 words] Check a fund's fee first
[step.inv-fees-check.line step line, under the headline ≤15 words] Its expense ratio comes out every year, and small fees add up over time.
[step.inv-fees-check.text step full text, behind More ≤158 characters] Check a fund's expense ratio before you buy. Even a small yearly fee costs you that money plus what it would've earned.
[path.inv-start.title pathway title, on the card and in its clip ≤40 characters] Your first investing account
[path.inv-start.blurb pathway blurb, under the title ≤148 characters] Learn why high-interest debt comes first, how to open an account, and how to compare broad funds with low fees.

> Step inv-debt-first cites U.S. Securities and Exchange Commission (Investor.gov), "Investor Bulletin: Top 10 Investment Tips for College Students" (the source's own words):
> No investment strategy consistently pays off as well as, or with less risk than, eliminating high interest debt.
[step.inv-debt-first.headline step headline ≤6 words] Pay off high-interest debt first
[step.inv-debt-first.line step line, under the headline ≤15 words] Few investments earn more than a credit card charges you.
[step.inv-debt-first.text step full text, behind More ≤182 characters] If you have high-interest debt, like a credit card balance, pay it off before investing. Few investments earn more than your card charges.

> Step inv-account cites U.S. Securities and Exchange Commission (Investor.gov), "Investor Bulletin: How to Open a Brokerage Account" (the source's own words):
> In a cash account, you must pay the full amount for securities purchased.
[step.inv-account.headline step headline ≤6 words] Opening a brokerage account
[step.inv-account.line step line, under the headline ≤15 words] You'll need your name, address, birth date and Social Security number.
[step.inv-account.text step full text, behind More ≤203 characters] When you open a brokerage account, expect to share your name, address, date of birth and Social Security number. You'll also say what you're investing for.
[step.inv-account.helper who has to help, for someone under 18 ≤145 characters] Under {intake.adult_age}, an adult opens your account, often as a custodial account. You manage it together.

> Step inv-cash-account cites U.S. Securities and Exchange Commission (Investor.gov), "Investor Bulletin: How to Open a Brokerage Account" (the source's own words):
> In a cash account, you must pay the full amount for securities purchased.
[step.inv-cash-account.headline step headline ≤6 words] How a cash account works
[step.inv-cash-account.line step line, under the headline ≤15 words] You pay the full price for what you buy, without borrowing from the broker.
[step.inv-cash-account.text step full text, behind More ≤197 characters] With a cash account, you pay the full price of what you buy. Unlike a margin account, it doesn't involve borrowing from the broker to buy investments.

> Step inv-allocation cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-allocation.headline step headline ≤6 words] What's in your investment mix?
[step.inv-allocation.line step line, under the headline ≤15 words] Stocks, bonds and cash. More time usually lets you wait out more ups and downs.
[step.inv-allocation.text step full text, behind More ≤173 characters] Choose a mix of stocks, bonds and cash based on when you'll need the money. More time usually lets you wait out more ups and downs.
[path.inv-roth.title pathway title, on the card and in its clip ≤40 characters] Job money and a Roth IRA
[path.inv-roth.blurb pathway blurb, under the title ≤87 characters] Earn money from work? A Roth IRA lets you invest it for later.

> Step inv-roth-what cites Internal Revenue Service, "Roth IRAs" (the source's own words):
> If you satisfy the requirements, qualified distributions are tax-free.
[step.inv-roth-what.headline step headline ≤6 words] What's a Roth IRA?
[step.inv-roth-what.line step line, under the headline ≤15 words] It's a retirement account. Qualified withdrawals are tax-free.
[step.inv-roth-what.text step full text, behind More ≤155 characters] A Roth IRA is a retirement account. You don't deduct the money you put in. Qualified withdrawals later are tax-free.

> Step inv-roth-limit cites Internal Revenue Service, "Roth IRAs" (the source's own words):
> If you satisfy the requirements, qualified distributions are tax-free.
[step.inv-roth-limit.headline step headline ≤6 words] Check your yearly limit
[step.inv-roth-limit.line step line, under the headline ≤15 words] The IRS sets the limit. Your income can affect how much you can add.
[step.inv-roth-limit.text step full text, behind More ≤145 characters] Check the IRS's yearly limit before putting money in. Your income can affect how much you're allowed to add.
[step.inv-roth-limit.helper who has to help, for someone under 18 ≤127 characters] Under {intake.adult_age}, a parent or guardian opens your IRA with you as a custodial account.
[path.inv-spread.title pathway title, on the card and in its clip ≤40 characters] Spread out your investments
[path.inv-spread.blurb pathway blurb, under the title ≤125 characters] Build a mix for when you'll need the money. Spread it out and check it once or twice a year.

> Step inv-diversify cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-diversify.headline step headline ≤6 words] Spread out your investments
[step.inv-diversify.line step line, under the headline ≤15 words] When you hold many investments, a drop in one hurts less.
[step.inv-diversify.text step full text, behind More ≤137 characters] Holding many investments means a drop in one hurts less. A broad index fund does part of this for you.

> Step inv-rebalance cites U.S. Securities and Exchange Commission (Investor.gov), "Asset Allocation and Diversification" (the source's own words):
> Asset allocation involves dividing your investments among different assets, such as stocks, bonds, and cash.
[step.inv-rebalance.headline step headline ≤6 words] Rebalance once or twice yearly
[step.inv-rebalance.line step line, under the headline ≤15 words] Check your mix and bring it back to the mix you picked.
[step.inv-rebalance.text step full text, behind More ≤118 characters] Once or twice a year, check your investment mix and bring it back to the one you chose.
[path.inv-not-yet.title pathway title, on the card and in its clip ≤40 characters] Save first, invest later
[path.inv-not-yet.blurb pathway blurb, under the title ≤135 characters] You'll usually want savings for money you need within a year. Learn about investing in the meantime.

> Step mon-emergency-save cites Consumer Financial Protection Bureau, "Analyzing budgets (teacher guide)" (the source's own words):
> Budgeting helps ensure that you’ll have enough money for the things you need and the things you want, while still building your savings for future goals.
[step.mon-emergency-save.headline step headline ≤6 words] Save for the unexpected first
[step.mon-emergency-save.line step line, under the headline ≤15 words] Set some money aside before investing money you might need soon.
[step.mon-emergency-save.text step full text, behind More ≤91 characters] Save for emergencies before you invest money you might need soon.

> Step mon-fdic cites Federal Deposit Insurance Corporation, "Understanding Deposit Insurance" (the source's own words):
> One way we do this is by insuring deposits to at least $250,000 per depositor, per ownership category at each FDIC-insured bank.
[step.mon-fdic.headline step headline ≤6 words] How bank insurance works
[step.mon-fdic.line step line, under the headline ≤15 words] FDIC-insured bank deposits have coverage of at least $250,000. Stocks and crypto aren't covered.
[step.mon-fdic.text step full text, behind More ≤245 characters] FDIC insurance covers at least $250,000 in checking and savings deposits per depositor, per ownership category, at each insured bank. Stocks, bonds, mutual funds and crypto aren't covered.
[path.inv-risk.title pathway title, on the card and in its clip ≤40 characters] Know how much risk is OK
[path.inv-risk.blurb pathway blurb, under the title ≤130 characters] See what you could lose, how your time frame changes the risk, and the main kinds of investment.

> Step inv-lose-principal cites U.S. Securities and Exchange Commission (Investor.gov), "Understand What It Means to Invest" (the source's own words):
> When investing, you have a greater chance of losing your money than when you save.
[step.inv-lose-principal.headline step headline ≤6 words] Investing can lose money
[step.inv-lose-principal.line step line, under the headline ≤15 words] Investments aren't federally insured. You could lose what you put in.
[step.inv-lose-principal.text step full text, behind More ≤226 characters] When you invest, you have a greater chance of losing money than when you save. Investments aren't federally insured, so you could lose your principal, the amount you put in.

> Step inv-time-risk cites U.S. Securities and Exchange Commission (Investor.gov), "Gauge Your Risk Tolerance" (the source's own words):
> On the other hand, if you are saving for a short-term goal, five years or less, you don’t want to choose risky investments, because when it’s time to sell, you may have to take a loss.
[step.inv-time-risk.headline step headline ≤6 words] Your time frame sets the risk
[step.inv-time-risk.line step line, under the headline ≤15 words] For a goal five years away or less, risky investments can mean a loss.
[step.inv-time-risk.text step full text, behind More ≤242 characters] The right choice depends on when you'll need the money, your goals, and how much risk you can live with. For a goal five years away or less, risky investments can mean selling at a loss.

> Step inv-kinds cites U.S. Securities and Exchange Commission (Investor.gov), "Learn About Investment Options" (the source's own words):
> Stocks, bonds, mutual funds and ETFs are the most common asset categories.
[step.inv-kinds.headline step headline ≤6 words] Know the main kinds
[step.inv-kinds.line step line, under the headline ≤15 words] Stocks, bonds, mutual funds and ETFs are the most common.
[step.inv-kinds.text step full text, behind More ≤192 characters] Stocks, bonds, mutual funds and ETFs are the most common kinds of investment. Before you invest in any of them, understand its risks and its fees.

## Pathways: Education

[path.edu-fafsa.title pathway title, on the card and in its clip ≤40 characters] Get started with the FAFSA
[path.edu-fafsa.blurb pathway blurb, under the title ≤107 characters] One form helps you qualify for federal aid and many scholarships from schools.

> Step edu-aid-types cites College Foundation of North Carolina, "How to Pay for College" (the source's own words):
> Always start with the FAFSA because it’s necessary to determine your eligibility for federal and state financial aid.
[step.edu-aid-types.headline step headline ≤6 words] What's financial aid?
[step.edu-aid-types.line step line, under the headline ≤15 words] Money given or lent to you for college by governments, schools and private groups.
[step.edu-aid-types.text step full text, behind More ≤181 characters] Financial aid is money you're given or lent to pay for college. It comes from the federal government, states, schools and private groups.

> Step edu-fafsa-first cites Consumer Financial Protection Bureau, "Paying for College" (the source's own words):
> Use the Your Financial Plan to Graduation Tool to create a plan to pay for college.
[step.edu-fafsa-first.headline step headline ≤6 words] Start with the FAFSA
[step.edu-fafsa-first.line step line, under the headline ≤15 words] It determines federal aid eligibility. Many schools use it for their awards too.
[step.edu-fafsa-first.text step full text, behind More ≤155 characters] Fill out the FAFSA to see if you qualify for federal aid. Many schools use it for their scholarships and grants too.
[step.edu-fafsa-first.helper who has to help, for someone under 18 ≤107 characters] A parent or guardian usually needs to add their information to your FAFSA too.

> Step edu-nc-fafsa-help cites College Foundation of North Carolina, "How to Pay for College" (the source's own words):
> Always start with the FAFSA because it’s necessary to determine your eligibility for federal and state financial aid.
[step.edu-nc-fafsa-help.headline step headline ≤6 words] Get help with the FAFSA
[step.edu-nc-fafsa-help.line step line, under the headline ≤15 words] CFNC helps North Carolina students fill out the FAFSA for free.
[step.edu-nc-fafsa-help.text step full text, behind More ≤92 characters] If you're in North Carolina, CFNC offers free help with the FAFSA.

> Step edu-scholar-details cites Consumer Financial Protection Bureau, "Your financial path to graduation" (the source's own words):
> You may want to use this tool with someone you trust who can help you weigh your options.
[step.edu-scholar-details.headline step headline ≤6 words] Know what each award covers
[step.edu-scholar-details.line step line, under the headline ≤15 words] Check what it pays for and what you need to do to keep it.
[step.edu-scholar-details.text step full text, behind More ≤156 characters] When you get a scholarship or grant, read the details. Find out what it covers and what you'll need to do to keep it.

> Step edu-tax cites Internal Revenue Service, "Students" (the source's own words):
> If you're filing a tax return, you may need to include scholarships and grants as taxable income.
[step.edu-tax.headline step headline ≤6 words] Hang on to award letters
[step.edu-tax.line step line, under the headline ≤15 words] Some scholarships and grants can count as taxable income.
[step.edu-tax.text step full text, behind More ≤143 characters] Keep your award letters. Scholarships and grants can count as taxable income when you file your tax return.
[path.edu-scholar.title pathway title, on the card and in its clip ≤40 characters] Find scholarships that fit you
[path.edu-scholar.blurb pathway blurb, under the title ≤108 characters] Find awards you qualify for, check what they cover and keep your award letters.

> Step edu-nc-scholar cites College Foundation of North Carolina, "How to Pay for College" (the source's own words):
> Always start with the FAFSA because it’s necessary to determine your eligibility for federal and state financial aid.
[step.edu-nc-scholar.headline step headline ≤6 words] Find North Carolina scholarships
[step.edu-nc-scholar.line step line, under the headline ≤15 words] Look for North Carolina awards with CFNC's scholarship search.
[step.edu-nc-scholar.text step full text, behind More ≤82 characters] Find North Carolina awards with CFNC's scholarship search.
[path.edu-cost.title pathway title, on the card and in its clip ≤40 characters] What will college cost you?
[path.edu-cost.blurb pathway blurb, under the title ≤102 characters] Work out how much you'd borrow and what you'd need to earn to pay it back.

> Step edu-earnings cites National Center for Education Statistics, Condition of Education, "Annual Earnings by Educational Attainment" (the source's own words):
> For 25- to 34-year-olds who worked full time, year round, those who had higher educational attainment also had higher median earnings in 2022.
[step.edu-earnings.headline step headline ≤6 words] How education relates to pay
[step.edu-earnings.line step line, under the headline ≤15 words] In 2022, full-time workers aged 25 to 34 with more education had higher median earnings.
[step.edu-earnings.text step full text, behind More ≤120 characters] In 2022, full-time workers aged 25 to 34 with more education had higher median earnings.

> Step edu-path-tool cites Consumer Financial Protection Bureau, "Your financial path to graduation" (the source's own words):
> You may want to use this tool with someone you trust who can help you weigh your options.
[step.edu-path-tool.headline step headline ≤6 words] Work out what you'd owe
[step.edu-path-tool.line step line, under the headline ≤15 words] The CFPB's tool estimates your debt and the pay you'd need to repay it.
[step.edu-path-tool.text step full text, behind More ≤162 characters] The CFPB's Your Financial Path to Graduation tool helps estimate your loans and how much you'd need to earn to repay them.
[step.edu-path-tool.helper who has to help, for someone under 18 ≤141 characters] The tool suggests working through it with someone you trust, like a parent, guardian or school counselor.

> Step edu-loans-compare cites Consumer Financial Protection Bureau, "Paying for College" (the source's own words):
> Use the Your Financial Plan to Graduation Tool to create a plan to pay for college.
[step.edu-loans-compare.headline step headline ≤6 words] Compare loans before you borrow
[step.edu-loans-compare.line step line, under the headline ≤15 words] Federal and private loans work by different rules.
[step.edu-loans-compare.text step full text, behind More ≤132 characters] If you need loans, compare them before you borrow. Federal and private loans have different rules.

> Step edu-moment cites World Bank, Policy Research Working Paper 8161 (Tim Kaiser and Lukas Menkhoff), "Does Financial Education Impact Financial Literacy and Financial Behavior, and If So, When?" (the source's own words):
> A meta-analysis of 126 impact evaluation studies finds that financial education significantly impacts financial behavior and, to an even larger extent, financial literacy.
[step.edu-moment.headline step headline ≤6 words] Learn skills as you need them
[step.edu-moment.line step line, under the headline ≤15 words] Research finds money lessons stick best just before you use them.
[step.edu-moment.text step full text, behind More ≤187 characters] Learn a money skill when you're about to use it, like reading a loan offer the week you get it. Research finds that's when lessons stick best.
[path.edu-529.title pathway title, on the card and in its clip ≤40 characters] Save for school with an NC 529
[path.edu-529.blurb pathway blurb, under the title ≤108 characters] An account for school savings in North Carolina. Family often opens it for you.

> Step edu-529-what cites College Foundation of North Carolina, "NC 529 FAQs" (the source's own words):
> Have questions about how an NC 529 works?
[step.edu-529-what.headline step headline ≤6 words] What's a 529 plan?
[step.edu-529-what.line step line, under the headline ≤15 words] It's for school savings. NC 529 earnings grow tax-free for qualified education costs.
[step.edu-529-what.text step full text, behind More ≤168 characters] A 529 plan is an account for school savings. In the NC 529 Plan, earnings are tax-free when used for qualified education costs.

> Step edu-529-open cites College Foundation of North Carolina, "NC 529 FAQs" (the source's own words):
> Have questions about how an NC 529 works?
[step.edu-529-open.headline step headline ≤6 words] Opening an NC 529 account
[step.edu-529-open.line step line, under the headline ≤15 words] Family can also contribute to one that names the student who'll use it.
[step.edu-529-open.text step full text, behind More ≤115 characters] Open an NC 529 account or ask family to give to one. Name the student who'll use it.
[step.edu-529-open.helper who has to help, for someone under 18 ≤145 characters] Under {intake.adult_age}, a parent, guardian or relative opens the account and names you as the beneficiary.

> Step edu-529-careful cites College Foundation of North Carolina, "NC 529 FAQs" (the source's own words):
> Have questions about how an NC 529 works?
[step.edu-529-careful.headline step headline ≤6 words] Know what 529 money covers
[step.edu-529-careful.line step line, under the headline ≤15 words] Other withdrawals come with tax and a penalty on the earnings.
[step.edu-529-careful.text step full text, behind More ≤130 characters] If you take money from a 529 for non-education costs, you owe tax and a penalty on the earnings.
[path.edu-learn.title pathway title, on the card and in its clip ≤40 characters] Learn money skills as you need them
[path.edu-learn.blurb pathway blurb, under the title ≤81 characters] Money lessons stick best just before you put them to use.

> Step mon-budget-what cites Consumer Financial Protection Bureau, "Analyzing budgets (teacher guide)" (the source's own words):
> Budgeting helps ensure that you’ll have enough money for the things you need and the things you want, while still building your savings for future goals.
[step.mon-budget-what.headline step headline ≤6 words] What's a budget?
[step.mon-budget-what.line step line, under the headline ≤15 words] It's your plan for spending and saving the money you get.
[step.mon-budget-what.text step full text, behind More ≤96 characters] A budget lets you plan how you'll spend and save the money coming in.
[path.edu-aid.title pathway title, on the card and in its clip ≤40 characters] Find aid at the school you want
[path.edu-aid.blurb pathway blurb, under the title ≤111 characters] Ask the school's aid office, and see what North Carolina's public colleges offer.

> Step edu-aid-office cites College Foundation of North Carolina, "Grants and Scholarships" (the source's own words):
> A great first place to look is your college's financial aid office.
[step.edu-aid-office.headline step headline ≤6 words] Ask the school's aid office
[step.edu-aid-office.line step line, under the headline ≤15 words] It's a great first place to look for that school's scholarships.
[step.edu-aid-office.text step full text, behind More ≤213 characters] A great first place to look for scholarships is the financial aid office at the college you want. Ask them what they offer, and ask your high school counselor too.

> Step edu-nextnc cites North Carolina Community College System, "Next NC Scholarship" (the source's own words):
> Applying is simple. Just submit the FAFSA form.
[step.edu-nextnc.headline step headline ≤6 words] The Next NC Scholarship
[step.edu-nextnc.line step line, under the headline ≤15 words] From a household making $80,000 or less? The FAFSA is how you apply.
[step.edu-nextnc.text step full text, behind More ≤291 characters] The Next NC Scholarship helps North Carolinians from households making $80,000 or less. It covers tuition and fees at any community college and gives at least $5,000 at a public university. You apply by filling out the FAFSA.

> Step edu-promise cites The University of North Carolina System, "Affordability & Efficiency" (the source's own words):
> NC Promise lowers the price of in-state tuition to $500 per semester at four universities: Elizabeth City State University, Fayetteville State University, University of North Carolina Pembroke, and Western Carolina University.
[step.edu-promise.headline step headline ≤6 words] Look at NC Promise schools
[step.edu-promise.line step line, under the headline ≤15 words] Four UNC System schools charge in-state students $500 a semester in tuition.
[step.edu-promise.text step full text, behind More ≤200 characters] NC Promise lowers in-state tuition to $500 a semester at four universities: Elizabeth City State, Fayetteville State, UNC Pembroke and Western Carolina.

## Pathways: Managing money

[path.mon-budget.title pathway title, on the card and in its clip ≤40 characters] Make your money plan
[path.mon-budget.blurb pathway blurb, under the title ≤63 characters] Give your money a plan before you spend it.

> Step mon-50-30-20 cites Consumer Financial Protection Bureau, "Analyzing budgets (teacher guide)" (the source's own words):
> Budgeting helps ensure that you’ll have enough money for the things you need and the things you want, while still building your savings for future goals.
[step.mon-50-30-20.headline step headline ≤6 words] Try the 50-30-20 rule
[step.mon-50-30-20.line step line, under the headline ≤15 words] About half for needs, a little under a third for wants, a fifth for savings.
[step.mon-50-30-20.text step full text, behind More ≤175 characters] Try the 50-30-20 rule. Set aside about half your earnings for needs, a little under a third for wants and a fifth for savings goals.
[path.mon-bank.title pathway title, on the card and in its clip ≤40 characters] Your first bank account
[path.mon-bank.blurb pathway blurb, under the title ≤103 characters] Find an insured place to keep your money and learn which fees to watch for.

> Step mon-bank-checklist cites Consumer Financial Protection Bureau, "Bank accounts and services" (the source's own words):
> When choosing and using your bank or credit union account, it is important to know your options.
[step.mon-bank-checklist.headline step headline ≤6 words] Opening a bank account
[step.mon-bank-checklist.line step line, under the headline ≤15 words] CFPB's checklist helps you see what to bring and what to compare.
[step.mon-bank-checklist.text step full text, behind More ≤147 characters] When opening a checking or savings account, use the CFPB's checklist to see what to bring and what to compare.
[step.mon-bank-checklist.helper who has to help, for someone under 18 ≤137 characters] Under {intake.adult_age}, bring a parent or guardian. Each bank has its own rules for young customers.

> Step mon-overdraft cites Consumer Financial Protection Bureau, "Bank accounts and services" (the source's own words):
> When choosing and using your bank or credit union account, it is important to know your options.
[step.mon-overdraft.headline step headline ≤6 words] Know how overdraft works
[step.mon-overdraft.line step line, under the headline ≤15 words] Overdraft fees can add up fast.
[step.mon-overdraft.text step full text, behind More ≤120 characters] Before you agree to overdraft coverage, find out how it works. The fees can add up fast.
[path.mon-credit.title pathway title, on the card and in its clip ≤40 characters] Get to know your credit
[path.mon-credit.blurb pathway blurb, under the title ≤118 characters] Learn what your credit report and score mean and how to keep your credit in good shape.

> Step mon-credit-what cites Consumer Financial Protection Bureau, "Credit reports and scores" (the source's own words):
> You should check your credit reports at least once a year to make sure there are no errors that could lower your score, keep you from qualifying for credit or receiving the best available terms on a loan.
[step.mon-credit-what.headline step headline ≤6 words] How credit reports and scores work
[step.mon-credit-what.line step line, under the headline ≤15 words] Your report lists borrowing and repayments. Lenders use it along with your score.
[step.mon-credit-what.text step full text, behind More ≤170 characters] Your credit report lists how you've borrowed and paid money back. Your score is a number based on that report. Lenders use both.

> Step mon-credit-check cites Consumer Financial Protection Bureau, "Credit reports and scores" (the source's own words):
> You should check your credit reports at least once a year to make sure there are no errors that could lower your score, keep you from qualifying for credit or receiving the best available terms on a loan.
[step.mon-credit-check.headline step headline ≤6 words] Check your credit reports yearly
[step.mon-credit-check.line step line, under the headline ≤15 words] Look for mistakes. Checking your own report won't lower your score.
[step.mon-credit-check.text step full text, behind More ≤148 characters] Check your credit reports at least once a year for mistakes. Looking at your own report won't lower your score.
[path.mon-emergency.title pathway title, on the card and in its clip ≤40 characters] Build an emergency fund
[path.mon-emergency.blurb pathway blurb, under the title ≤117 characters] Set money aside for surprises so an unexpected bill doesn't knock your plan off track.

> Step mon-emergency-why cites Board of Governors of the Federal Reserve System, "Economic Well-Being of U.S. Households in 2024" (the source's own words):
> Sixty-three percent of adults said they would cover a hypothetical $400 emergency expense exclusively using cash or its equivalent, unchanged from 2022 and 2023 but down from a high of 68 percent in 2021.
[step.mon-emergency-why.headline step headline ≤6 words] Why save for surprises?
[step.mon-emergency-why.line step line, under the headline ≤15 words] 63 percent of adults said they'd cover a surprise $400 with cash or its equivalent.
[step.mon-emergency-why.text step full text, behind More ≤211 characters] In a Federal Reserve survey, 63 percent of adults said they'd cover a surprise $400 expense with cash or its equivalent. That's where savings for surprises help.

> Step mon-habits cites Consumer Financial Protection Bureau, "Building blocks to help youth achieve financial capability: A new model and recommendations" (the source's own words):
> To navigate the financial marketplace effectively, adults need financial knowledge and skills, access to resources, and the capacity to apply their money skills and habits to financial decisions.
[step.mon-habits.headline step headline ≤6 words] Start with small money habits
[step.mon-habits.line step line, under the headline ≤15 words] Save some of what you get before you spend it.
[step.mon-habits.text step full text, behind More ≤147 characters] Money habits start young. Practice small choices now, like setting aside part of what you get before spending.
[path.mon-account.title pathway title, on the card and in its clip ≤40 characters] Pick an account that fits
[path.mon-account.blurb pathway blurb, under the title ≤131 characters] Compare accounts for students, know the fees, look at credit unions, and check that it's insured.

> Step mon-acct-compare cites Federal Deposit Insurance Corporation, "This is a great time to open your first bank account, too" (the source's own words):
> Overdraft fees may be especially challenging to manage, as they can add up quickly.
[step.mon-acct-compare.headline step headline ≤6 words] Compare accounts for students
[step.mon-acct-compare.line step line, under the headline ≤15 words] Look at minimum balances, ATM fees and interest rates.
[step.mon-acct-compare.text step full text, behind More ≤212 characters] Accounts have different features, so find out what's offered to students and young adults and compare them. Look at minimum balances, ATM fees and interest rates.
[step.mon-acct-compare.helper who has to help, for someone under 18 ≤122 characters] Under {intake.adult_age}? You might need to open a joint account with a responsible adult.

> Step mon-acct-fees cites Federal Deposit Insurance Corporation, "This is a great time to open your first bank account, too" (the source's own words):
> Overdraft fees may be especially challenging to manage, as they can add up quickly.
[step.mon-acct-fees.headline step headline ≤6 words] Know the fees first
[step.mon-acct-fees.line step line, under the headline ≤15 words] Monthly and overdraft fees can add up quickly.
[step.mon-acct-fees.text step full text, behind More ≤230 characters] Banks charge different fees, such as monthly maintenance fees and paper statement fees. Overdraft fees can add up quickly. The account agreement or fee schedule lists them all.

> Step mon-acct-cu cites National Credit Union Administration (MyCreditUnion.gov), "What is a Credit Union?" (the source's own words):
> Credit unions are owned and controlled by their members.
[step.mon-acct-cu.headline step headline ≤6 words] Look at credit unions too
[step.mon-acct-cu.line step line, under the headline ≤15 words] They're owned by their members and tend to charge lower fees.
[step.mon-acct-cu.text step full text, behind More ≤308 characters] A credit union is a not-for-profit owned by its members. On average, credit unions offer higher savings rates and lower loan rates, and they tend to charge lower fees. You can join through work, family, where you live or a group you're in.

> Step mon-acct-insured cites National Credit Union Administration (MyCreditUnion.gov), "What is Share Insurance?" (the source's own words):
> NCUSIF coverage is similar to deposit insurance coverage provided by the FDIC.
[step.mon-acct-insured.headline step headline ≤6 words] Check that it's insured
[step.mon-acct-insured.line step line, under the headline ≤15 words] Look for the NCUA sign at a credit union, like the FDIC's at a bank.
[step.mon-acct-insured.text step full text, behind More ≤191 characters] Federally insured credit unions must show the official NCUA sign where deposits are taken. NCUA insurance is like the FDIC's insurance at a bank.

## Pathways: Job opportunities

[path.job-rules.title pathway title, on the card and in its clip ≤40 characters] Find jobs you can do at your age
[path.job-rules.blurb pathway blurb, under the title ≤100 characters] See what jobs and hours are open to you, plus the paperwork you'll need.

> Step job-check-first cites U.S. Department of Labor, Wage and Hour Division, "YouthRules: Young Workers" (the source's own words):
> First check whether you can work at that job while you are under the age of 18.
[step.job-check-first.headline step headline ≤6 words] Can you take this job?
[step.job-check-first.line step line, under the headline ≤15 words] The rules depend on your age and the kind of work you'd do.
[step.job-check-first.text step full text, behind More ≤148 characters] Before you take a job, check that you can do it at your age. The rules depend on your age and the kind of work.
[step.job-check-first.helper who has to help, for someone under 18 ≤108 characters] Under {intake.adult_age}, ask a parent or guardian to check the rules with you.

> Step job-age-rules cites U.S. Department of Labor, Wage and Hour Division, "Fact Sheet #43: Child Labor Provisions of the FLSA for Nonagricultural Occupations" (the source's own words):
> Young persons 14 and 15 years of age may be employed outside school hours in a variety of non-manufacturing and non-hazardous jobs for limited periods of time and under specified conditions.
[step.job-age-rules.headline step headline ≤6 words] Job rules for under 18
[step.job-age-rules.line step line, under the headline ≤15 words] At 14 and 15, many non-hazardous jobs are open outside school for limited hours.
[step.job-age-rules.text step full text, behind More ≤185 characters] Federal law limits jobs and hours for workers under 18. At 14 and 15 you can work many non-hazardous jobs outside school, for limited hours.

> Step job-hazard cites U.S. Department of Labor, Wage and Hour Division, "Fact Sheet #43: Child Labor Provisions of the FLSA for Nonagricultural Occupations" (the source's own words):
> Young persons 14 and 15 years of age may be employed outside school hours in a variety of non-manufacturing and non-hazardous jobs for limited periods of time and under specified conditions.
[step.job-hazard.headline step headline ≤6 words] No hazardous jobs under 18
[step.job-hazard.line step line, under the headline ≤15 words] The Secretary of Labor decides which jobs are hazardous.
[step.job-hazard.text step full text, behind More ≤118 characters] If you're under 18, you can't work a job the Secretary of Labor has declared hazardous.

> Step job-nc-cert cites North Carolina Department of Labor, "Youth Employment Certificate" (the source's own words):
> Youth under the age of 18 who work in North Carolina must have a Youth Employment Certificate.
[step.job-nc-cert.headline step headline ≤6 words] Get your NC work certificate
[step.job-nc-cert.line step line, under the headline ≤15 words] Under 18 in North Carolina? Your employer starts the certificate, then you sign online.
[step.job-nc-cert.text step full text, behind More ≤177 characters] If you're under 18 and work in North Carolina, you need a Youth Employment Certificate. Your employer starts it, then you sign online.
[step.job-nc-cert.helper who has to help, for someone under 18 ≤83 characters] Your parent or guardian signs the certificate by email too.
[path.job-pay.title pathway title, on the card and in its clip ≤40 characters] Where does your pay go?
[path.job-pay.blurb pathway blurb, under the title ≤92 characters] Learn the minimum wage, what a W-4 does and what counts as income.

> Step job-minwage cites U.S. Department of Labor, Wage and Hour Division, "Minimum Wage" (the source's own words):
> The federal minimum wage is $7.25 per hour effective July 24, 2009.
[step.job-minwage.headline step headline ≤6 words] What's the minimum wage?
[step.job-minwage.line step line, under the headline ≤15 words] The federal minimum is $7.25 an hour. If your state's is higher, you get that.
[step.job-minwage.text step full text, behind More ≤173 characters] The federal minimum wage is $7.25 an hour. Many states have their own minimum wage. Where it's higher, workers get the higher rate.

> Step job-w4 cites Internal Revenue Service, "Tax tips for students working summer jobs" (the source's own words):
> Not all the money they earn will make it to their pocket because employers must withhold taxes from their paycheck.
[step.job-w4.headline step headline ≤6 words] Fill out your W-4
[step.job-w4.line step line, under the headline ≤15 words] It tells your employer how much federal income tax to take from your pay.
[step.job-w4.text step full text, behind More ≤175 characters] When you start a job, you'll fill out a Form W-4. It tells your employer how much federal income tax to withhold from your paycheck.

> Step job-tips cites Internal Revenue Service, "Tax tips for students working summer jobs" (the source's own words):
> Not all the money they earn will make it to their pocket because employers must withhold taxes from their paycheck.
[step.job-tips.headline step headline ≤6 words] Keep track of your tips
[step.job-tips.line step line, under the headline ≤15 words] Tips count as taxable income. Keep track of them daily.
[step.job-tips.text step full text, behind More ≤82 characters] Tips are taxable income. Write down what you get each day.

> Step job-self cites Internal Revenue Service, "Tax tips for students working summer jobs" (the source's own words):
> Not all the money they earn will make it to their pocket because employers must withhold taxes from their paycheck.
[step.job-self.headline step headline ≤6 words] Gig money counts as income
[step.job-self.line step line, under the headline ≤15 words] Babysitting, lawn care and gig work usually count as self-employment.
[step.job-self.text step full text, behind More ≤143 characters] Money from babysitting, lawn care and gig work is taxable too. These jobs usually count as self-employment.
[path.job-apprentice.title pathway title, on the card and in its clip ≤40 characters] Earn while you learn
[path.job-apprentice.blurb pathway blurb, under the title ≤91 characters] Get paid to train for a skilled career through an apprenticeship.

> Step job-apprentice-what cites U.S. Department of Labor, "Apprenticeship" (the source's own words):
> Apprenticeships combine paid on-the-job training with classroom instruction to prepare workers for highly-skilled careers.
[step.job-apprentice-what.headline step headline ≤6 words] What's an apprenticeship?
[step.job-apprentice-what.line step line, under the headline ≤15 words] You get paid to train on the job while you take classes.
[step.job-apprentice-what.text step full text, behind More ≤140 characters] An apprenticeship lets you earn money while training on the job and taking classes for a skilled career.

> Step job-education-pays cites National Center for Education Statistics, Condition of Education, "Employment and Unemployment Rates by Educational Attainment" (the source's own words):
> In 2023, some 80 percent of 25- to 34-year-olds were employed, and 4 percent of 25- to 34-year-olds in the labor force were unemployed.
[step.job-education-pays.headline step headline ≤6 words] How education relates to jobs
[step.job-education-pays.line step line, under the headline ≤15 words] Among 25- to 34-year-olds, people with more education were more likely to have jobs.
[step.job-education-pays.text step full text, behind More ≤115 characters] Among 25- to 34-year-olds, people with more education were more likely to have jobs.
[path.job-business.title pathway title, on the card and in its clip ≤40 characters] Start a small business
[path.job-business.blurb pathway blurb, under the title ≤90 characters] Find out who'd buy from you, make a plan and work out the costs.

> Step job-biz-market cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.job-biz-market.headline step headline ≤6 words] Who would buy from you?
[step.job-biz-market.line step line, under the headline ≤15 words] Find out who'd buy from you and who else is selling to them.
[step.job-biz-market.text step full text, behind More ≤135 characters] Start by finding out who your customers would be and who else sells to them. That's market research.

> Step job-biz-plan cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.job-biz-plan.headline step headline ≤6 words] Write your business plan
[step.job-biz-plan.line step line, under the headline ≤15 words] The SBA calls it the foundation of your business.
[step.job-biz-plan.text step full text, behind More ≤105 characters] Write a business plan. It's what the SBA calls the foundation of a business.

> Step job-biz-costs cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.job-biz-costs.headline step headline ≤6 words] Work out your startup costs
[step.job-biz-costs.line step line, under the headline ≤15 words] Figure out what it'll cost before you spend anything.
[step.job-biz-costs.text step full text, behind More ≤101 characters] Work out what your business will cost to start before you spend anything.
[path.job-first-gig.title pathway title, on the card and in its clip ≤40 characters] Make money with small gigs
[path.job-first-gig.blurb pathway blurb, under the title ≤117 characters] Learn how babysitting, lawn care and other gigs count when it's time to do your taxes.
[path.job-resume.title pathway title, on the card and in its clip ≤40 characters] Write your first resume
[path.job-resume.blurb pathway blurb, under the title ≤155 characters] Count what you've already done, put your contact details on top, and for a federal job, read the announcement first.

> Step job-resume-experience cites Microsoft, Microsoft Life, "Limited experience? Shape your resume and profile to highlight why you’re right for the job" (the source's own words):
> Aside from jobs, consider other experiences you can include, such as organizations you’ve joined, sports you’ve played, boards you’ve sat on, or volunteer activities.
[step.job-resume-experience.headline step headline ≤6 words] Count what you've already done
[step.job-resume-experience.line step line, under the headline ≤15 words] Clubs, sports, volunteering and small jobs can count as experience.
[step.job-resume-experience.text step full text, behind More ≤297 characters] Don't skip the Experience part of your resume just because you haven't had a job like the one you want. Clubs, sports, volunteer work and small jobs, like delivering newspapers, can count. Say what you learned and what came of it.

> Step job-resume-top cites U.S. Department of the Treasury, "Tips for Building an Effective Resume" (the source's own words):
> Before you write your resume, read the job announcement closely.
[step.job-resume-top.headline step headline ≤6 words] Put your contact details on top
[step.job-resume-top.line step line, under the headline ≤15 words] Treasury's tips for federal jobs: your full name, email and phone number.
[step.job-resume-top.text step full text, behind More ≤222 characters] The U.S. Treasury's tips for applying to federal jobs say to put your contact details at the top of your resume: your full name, your email address and your phone number.

> Step job-ncworks cites North Carolina Department of Commerce, "NCWorks Career Centers" (the source's own words):
> Résumé and cover letter preparation
[step.job-ncworks.headline step headline ≤6 words] Get free help in NC
[step.job-ncworks.line step line, under the headline ≤15 words] NCWorks Career Centers help with resumes and job searches at no charge.
[step.job-ncworks.text step full text, behind More ≤226 characters] North Carolina's NCWorks Career Centers help with job searches, resumes, cover letters and practice interviews at no charge. You can also search job posts on NCWorks Online.

> Step job-resume-read cites U.S. Department of the Treasury, "Tips for Building an Effective Resume" (the source's own words):
> Before you write your resume, read the job announcement closely.
[step.job-resume-read.headline step headline ≤6 words] Federal job? Read the announcement
[step.job-resume-read.line step line, under the headline ≤15 words] Treasury's tips for federal jobs: the announcement says what to include.
[step.job-resume-read.text step full text, behind More ≤237 characters] Applying for a federal job? The U.S. Treasury's tips say to read the job announcement closely before you write your resume. It says what the job needs and what to put in your resume.

> Step job-resume-plain cites U.S. Department of the Treasury, "Tips for Building an Effective Resume" (the source's own words):
> Before you write your resume, read the job announcement closely.
[step.job-resume-plain.headline step headline ≤6 words] Keep it plain and fitted
[step.job-resume-plain.line step line, under the headline ≤15 words] Treasury's tips for federal jobs: plain words, fitted to each job.
[step.job-resume-plain.text step full text, behind More ≤237 characters] For a federal job, the U.S. Treasury's tips say to use plain words and skip terms a reader might not know, and to fit your resume to each job with the experience that matters for it.
[path.bus-market.title pathway title, on the card and in its clip ≤40 characters] Get your business out there
[path.bus-market.blurb pathway blurb, under the title ≤97 characters] Find who'd buy, make a marketing plan, and decide how you'll get paid.

> Step bus-edge cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.bus-edge.headline step headline ≤6 words] Find what makes you different
[step.bus-edge.line step line, under the headline ≤15 words] See who else sells it, and what would make yours stand out.
[step.bus-edge.text step full text, behind More ≤172 characters] Market research helps you find customers. Looking at the businesses you'd compete with helps you make yours different from theirs.

> Step bus-marketing cites U.S. Small Business Administration, "Marketing and sales" (the source's own words):
> Make a marketing plan to persuade consumers to buy your products or services, then decide how you’ll accept payment when it’s time to make a sale.
[step.bus-marketing.headline step headline ≤6 words] Make a marketing plan
[step.bus-marketing.line step line, under the headline ≤15 words] A plan for how you'll get people to buy from you.
[step.bus-marketing.text step full text, behind More ≤132 characters] Make a marketing plan to persuade people to buy what you sell, whether that's things or a service.
[step.bus-marketing.helper who has to help, for someone under 18 ≤118 characters] Under {intake.adult_age}? Work with a parent or guardian before you sell to the public.

> Step bus-paid cites U.S. Small Business Administration, "Marketing and sales" (the source's own words):
> Make a marketing plan to persuade consumers to buy your products or services, then decide how you’ll accept payment when it’s time to make a sale.
[step.bus-paid.headline step headline ≤6 words] Decide how you'll get paid
[step.bus-paid.line step line, under the headline ≤15 words] Choose how you'll take payment before your first sale.
[step.bus-paid.text step full text, behind More ≤116 characters] Before your first sale, decide how you'll take payment when it's time to make a sale.

## The side chat's topics

[topic.index-funds.title topic name, in the chat and its clip ≤24 characters] Index funds
[topic.etfs.title topic name, in the chat and its clip ≤24 characters] ETFs
[topic.compound-interest.title topic name, in the chat and its clip ≤24 characters] Compound interest
[topic.fees.title topic name, in the chat and its clip ≤24 characters] Investment fees
[topic.brokerage.title topic name, in the chat and its clip ≤32 characters] Opening an investing account
[topic.roth.title topic name, in the chat and its clip ≤24 characters] Roth IRAs
[topic.fafsa.title topic name, in the chat and its clip ≤24 characters] The FAFSA
[topic.scholarships.title topic name, in the chat and its clip ≤27 characters] Scholarships and grants
[topic.college-cost.title topic name, in the chat and its clip ≤24 characters] Paying for college
[topic.nc529.title topic name, in the chat and its clip ≤30 characters] Saving for school (NC 529)
[topic.education-pays.title topic name, in the chat and its clip ≤25 characters] Does more school pay?
[topic.budget.title topic name, in the chat and its clip ≤24 characters] Budgets
[topic.bank.title topic name, in the chat and its clip ≤24 characters] Bank accounts
[topic.credit.title topic name, in the chat and its clip ≤29 characters] Credit reports and scores
[topic.emergency.title topic name, in the chat and its clip ≤24 characters] Emergency funds
[topic.insurance.title topic name, in the chat and its clip ≤24 characters] Is my money insured?
[topic.work-rules.title topic name, in the chat and its clip ≤24 characters] Jobs at your age
[topic.work-permit.title topic name, in the chat and its clip ≤34 characters] Work permits in North Carolina
[topic.pay.title topic name, in the chat and its clip ≤24 characters] Pay and minimum wage
[topic.job-taxes.title topic name, in the chat and its clip ≤26 characters] Taxes on what you earn
[topic.apprenticeship.title topic name, in the chat and its clip ≤24 characters] Apprenticeships
[topic.business.title topic name, in the chat and its clip ≤24 characters] Starting a business

## About the SI

[about.0.heading heading ≤16 characters] How it works
[about.0.text.0 paragraph ≤212 characters] You answer six questions. The SI matches pathways people wrote ahead of time to your goals, age, time frame, experience, money and state. It doesn't invent steps.
[about.0.text.1 paragraph ≤278 characters] Every step cites one of {sources} public sources. That's {federal} federal pages, {state} North Carolina pages, {research} research reports and {company} from a company's careers advice. Each shows when it was read.
[about.0.text.2 paragraph ≤345 characters] The SI searches in two ways. It counts words your question shares with a passage, giving rare words more weight. It also compares embeddings, lists of whole numbers made for each word ahead of time. It ranks {passages} passages and quotes the best match word for word.
[about.0.text.3 paragraph ≤220 characters] The embeddings come from {model}, using {words} words with {dims} numbers each, converted to whole numbers. Nothing is sent anywhere, and the SI doesn't write new text.
[about.1.heading heading ≤20 characters] What it can't do
[about.1.text.0 paragraph ≤196 characters] The SI isn't a financial advisor and doesn't know your full situation. It shares general information. Every quote comes from a source a person chose.
[about.1.text.1 paragraph ≤165 characters] The SI doesn't search the internet. If it can't find an answer in the library, it says so and shows you the topics it knows.
[about.1.text.2 paragraph ≤150 characters] The SI never promises a money result or tells you to buy a particular investment. Any investment can lose value.
[about.2.heading heading ≤26 characters] How fund examples work
[about.2.text.0 paragraph ≤198 characters] The team may list a few broad index funds to show you examples. Everyone sees the same ones, regardless of their answers. Each appears with its source.
[about.3.heading heading ≤19 characters] What stays here
[about.3.text.0 paragraph ≤167 characters] Your answers stay in this tab until you close it. The app uses your ZIP code once to find your state, then drops the ZIP code.
[about.3.text.1 paragraph ≤192 characters] Keep in this browser saves the IDs of your plan's steps and sources. It doesn't save what you typed. Save as file gives you the same plan as text.
[about.4.heading heading ≤18 characters] About this app
[about.4.text.0 paragraph ≤171 characters] A student team designed it for the Presidential SI Challenge. Sam Gilson built it with Builder and Claude, an AI model, as tools.
[about.4.text.1 paragraph ≤166 characters] Sources were last checked {checked}. Any source read more than {library.max_age_days} days before then fails the app's tests.

## Words beside the clips (some are drawn in the clip too)

[clip.kept words beside a clip ≤61 characters] Swipe right and the card joins your plan.
[clip.skipped words beside a clip ≤60 characters] Swipe left and the card leaves the deck.
[clip.deck-investing words beside a clip ≤36 characters] Next deck. Investing.
[clip.deck-education words beside a clip ≤36 characters] Next deck. Education.
[clip.deck-money words beside a clip ≤42 characters] Next deck. Managing money.
[clip.deck-jobs words beside a clip ≤46 characters] Next deck. Job opportunities.
[clip.path-built words beside a clip ≤93 characters] The pathways you kept form one plan, with each step appearing once.
[clip.source-open words beside a clip ≤67 characters] The source opens where the SI found its quote.
[clip.card-inv-learn words beside a clip ≤51 characters] Next card. Get to know investing.
[clip.card-inv-start words beside a clip ≤60 characters] Next card. Your first investing account.
[clip.card-inv-roth words beside a clip ≤55 characters] Next card. Job money and a Roth IRA.
[clip.card-inv-spread words beside a clip ≤58 characters] Next card. Spread out your investments.
[clip.card-inv-not-yet words beside a clip ≤55 characters] Next card. Save first, invest later.
[clip.card-edu-fafsa words beside a clip ≤57 characters] Next card. Get started with the FAFSA.
[clip.card-edu-scholar words beside a clip ≤62 characters] Next card. Find scholarships that fit you.
[clip.card-edu-cost words beside a clip ≤57 characters] Next card. What will college cost you?
[clip.card-edu-529 words beside a clip ≤62 characters] Next card. Save for school with an NC 529.
[clip.card-edu-learn words beside a clip ≤68 characters] Next card. Learn money skills as you need them.
[clip.card-mon-budget words beside a clip ≤50 characters] Next card. Make your money plan.
[clip.card-mon-bank words beside a clip ≤53 characters] Next card. Your first bank account.
[clip.card-mon-credit words beside a clip ≤53 characters] Next card. Get to know your credit.
[clip.card-mon-emergency words beside a clip ≤53 characters] Next card. Build an emergency fund.
[clip.card-job-rules words beside a clip ≤65 characters] Next card. Find jobs you can do at your age.
[clip.card-job-pay words beside a clip ≤52 characters] Next card. Where does your pay go?
[clip.card-job-apprentice words beside a clip ≤50 characters] Next card. Earn while you learn.
[clip.card-job-business words beside a clip ≤52 characters] Next card. Start a small business.
[clip.card-job-first-gig words beside a clip ≤57 characters] Next card. Make money with small gigs.
[clip.card-inv-risk words beside a clip ≤55 characters] Next card. Know how much risk is OK.
[clip.card-job-resume words beside a clip ≤53 characters] Next card. Write your first resume.
[clip.card-mon-account words beside a clip ≤56 characters] Next card. Pick an account that fits.
[clip.card-edu-aid words beside a clip ≤63 characters] Next card. Find aid at the school you want.
[clip.card-bus-market words beside a clip ≤58 characters] Next card. Get your business out there.
[clip.topic-index-funds words beside a clip ≤52 characters] Your plan starts with Index funds.
[clip.topic-etfs words beside a clip ≤43 characters] Your plan starts with ETFs.
[clip.topic-compound-interest words beside a clip ≤60 characters] Your plan starts with Compound interest.
[clip.topic-fees words beside a clip ≤57 characters] Your plan starts with Investment fees.
[clip.topic-brokerage words beside a clip ≤73 characters] Your plan starts with Opening an investing account.
[clip.topic-roth words beside a clip ≤50 characters] Your plan starts with Roth IRAs.
[clip.topic-fafsa words beside a clip ≤50 characters] Your plan starts with The FAFSA.
[clip.topic-scholarships words beside a clip ≤67 characters] Your plan starts with Scholarships and grants.
[clip.topic-college-cost words beside a clip ≤61 characters] Your plan starts with Paying for college.
[clip.topic-nc529 words beside a clip ≤71 characters] Your plan starts with Saving for school (NC 529).
[clip.topic-education-pays words beside a clip ≤63 characters] Your plan starts with Does more school pay.
[clip.topic-budget words beside a clip ≤47 characters] Your plan starts with Budgets.
[clip.topic-bank words beside a clip ≤55 characters] Your plan starts with Bank accounts.
[clip.topic-credit words beside a clip ≤70 characters] Your plan starts with Credit reports and scores.
[clip.topic-emergency words beside a clip ≤57 characters] Your plan starts with Emergency funds.
[clip.topic-insurance words beside a clip ≤62 characters] Your plan starts with Is my money insured.
[clip.topic-work-rules words beside a clip ≤58 characters] Your plan starts with Jobs at your age.
[clip.topic-work-permit words beside a clip ≤76 characters] Your plan starts with Work permits in North Carolina.
[clip.topic-pay words beside a clip ≤63 characters] Your plan starts with Pay and minimum wage.
[clip.topic-job-taxes words beside a clip ≤66 characters] Your plan starts with Taxes on what you earn.
[clip.topic-apprenticeship words beside a clip ≤57 characters] Your plan starts with Apprenticeships.
[clip.topic-business words beside a clip ≤62 characters] Your plan starts with Starting a business.
[clip.explain-compound words beside a clip ≤125 characters] Compound interest adds this year's interest to the amount you'll earn interest on next year.
[clip.explain-index words beside a clip ≤98 characters] An index fund aims to follow a market index by holding its investments.
[clip.explain-fees words beside a clip ≤105 characters] A yearly fee takes money out. You also lose what that money would've earned.
[clip.explain-budget words beside a clip ≤91 characters] A budget divides the money you get into needs, wants and savings.
[clip.explain-search words beside a clip ≤118 characters] The SI ranks passages by shared words and by embeddings. Then it combines the rankings.

## The Criteria tab (for the team)


> The rubric's own words: The team clearly articulates a local/community problem and explains how the solution can improve outcomes.
[criteria.problem.gap what's still missing ≤88 characters] Your team's description of the local problem, in your own words

> The rubric's own words: The team's project is relevant to the priorities, values, or vision of the President and his Administration.
[criteria.relevance.gap what's still missing ≤87 characters] Your team's explanation of how the project fits the priorities

> The rubric's own words: The team describes the creation and testing of the solution, including iteration cycles, setbacks, and improvements.
[criteria.process.gap what's still missing ≤138 characters] the team's own notes from trying the app (GP-Q13 B), and the journal's entries chosen for the narrative

> The rubric's own words: The team clearly explains how AI is integrated into the solution and includes testing, accuracy evaluation, or user feedback if applicable.
[criteria.validation.gap what's still missing ≤56 characters] Feedback from your team's own testing

> The rubric's own words: The solution shows novel thinking, a unique application of AI, and a creative adaptation to the community context.
[criteria.originality.gap what's still missing ≤56 characters] Your team's explanation of what's new

> The rubric's own words: The team explains the purpose, development journey, AI technologies used, community impact, and future enhancements.
[criteria.narrative.gap what's still missing ≤46 characters] Your team's project narrative

> The rubric's own words: Supplementary media (e.g., demo video, app walkthrough, poster) is clear, engaging, and enhances understanding of the solution.
[criteria.media.gap what's still missing ≤63 characters] A demo video or walkthrough your team makes

## Notes for Sam

