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

## This kit is part of the app

It holds only the 87 lines that are new or changed since your last rewrite, or that Sam asked to have done again. The app's other 452 lines are already yours and stay as they are.

## Notes

Write anything for Sam (a fact you doubt, a source line that reads badly, a string you couldn't fit) under the "Notes for Sam" heading at the end.

<!-- verbatim sources: a4147d35fd7b1f9b (rewrite.py checks this; leave it) -->
<!-- partial kit: 87 of 539 entries, ids 1ef12007c5520575 (rewrite.py checks this; leave it) -->

## The screens: headings, buttons and messages

[str.intake.heading label ≤25 characters] Seven quick questions
[str.intake.changed line ≤90 characters] You changed your answers, so deal again for cards that fit them.
[str.intake.prefs.label line ≤52 characters] Anything you want help with first?
[str.intake.prefs.hint line ≤56 characters] Pick one for each goal, or skip this.
[str.deck.for line ≤46 characters] Fits what you picked: {goals}
[str.path.first_one line ≤66 characters] Do this step first. It comes from {pathways}.
[str.path.first_many line ≤80 characters] Do these {count} steps first. They come from {pathways}.
[str.path.first_from line ≤101 characters] Do these {count} steps first. They come from {pathways} of your pathways.
[str.path.and label ≤7 characters] and
[str.path.chart label ≤25 characters] Your plan at a glance
[str.path.chart_done label ≤26 characters] {done} of {count} done
[str.kind.company label ≤11 characters] Company

## Pathways: Investing


> Step inv-fees-check cites U.S. Securities and Exchange Commission (Investor.gov), "How Fees and Expenses Affect Your Investment Portfolio" (the source's own words):
> These fees may seem small, but over time they can have a major impact on your investment portfolio.
[step.inv-fees-check.headline step headline ≤6 words] Check a fund's fee first
[step.inv-fees-check.line step line, under the headline ≤15 words] Its expense ratio comes out every year, and small fees add up over time.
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

## About the SI

[about.0.text.0 paragraph ≤212 characters] You answer six questions. The SI matches pathways people wrote ahead of time to your goals, age, time frame, experience, money and state. It doesn't invent steps.
[about.0.text.1 paragraph ≤278 characters] Every step cites one of {sources} public sources. That's {federal} federal pages, {state} North Carolina pages, {research} research reports and {company} from a company's careers advice. Each shows when it was read.

## Words beside the clips (some are drawn in the clip too)

[clip.card-inv-risk words beside a clip ≤55 characters] Next card. Know how much risk is OK.
[clip.card-job-resume words beside a clip ≤53 characters] Next card. Write your first resume.
[clip.card-mon-account words beside a clip ≤56 characters] Next card. Pick an account that fits.
[clip.card-edu-aid words beside a clip ≤63 characters] Next card. Find aid at the school you want.
[clip.card-bus-market words beside a clip ≤58 characters] Next card. Get your business out there.

## Notes for Sam

