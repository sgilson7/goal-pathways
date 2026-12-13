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
[str.intake.changed line ≤90 characters] Changed your answers? Deal again to see cards that fit.
[str.intake.prefs.label line ≤52 characters] What do you want help with first?
[str.intake.prefs.hint line ≤56 characters] Pick one for each goal. You can skip this.
[str.deck.for line ≤46 characters] Matches your goals ({goals})
[str.path.first_one line ≤66 characters] Start with this step. It's from {pathways}.
[str.path.first_many line ≤80 characters] Start with these {count} steps. They're from {pathways}.
[str.path.first_from line ≤101 characters] Start with these {count} steps. They're from {pathways} of your pathways.
[str.path.and label ≤7 characters] and
[str.path.chart label ≤25 characters] See your progress
[str.path.chart_done label ≤26 characters] {done} of {count} done
[str.kind.company label ≤11 characters] Company

## Pathways: Investing


> Step inv-fees-check cites U.S. Securities and Exchange Commission (Investor.gov), "How Fees and Expenses Affect Your Investment Portfolio" (the source's own words):
> These fees may seem small, but over time they can have a major impact on your investment portfolio.
[step.inv-fees-check.headline step headline ≤6 words] Check what the fund charges
[step.inv-fees-check.line step line, under the headline ≤15 words] The expense ratio is a yearly cost. Even small fees add up over time.
[path.inv-risk.title pathway title, on the card and in its clip ≤40 characters] How much risk can you take?
[path.inv-risk.blurb pathway blurb, under the title ≤130 characters] Any investment can lose value. See how your time frame affects risk and get to know the main types of investment.

> Step inv-lose-principal cites U.S. Securities and Exchange Commission (Investor.gov), "Understand What It Means to Invest" (the source's own words):
> When investing, you have a greater chance of losing your money than when you save.
[step.inv-lose-principal.headline step headline ≤6 words] Any investment can lose value
[step.inv-lose-principal.line step line, under the headline ≤15 words] Investments aren't federally insured against losses. You could lose the money you put in.
[step.inv-lose-principal.text step full text, behind More ≤226 characters] You're more likely to lose money investing than saving. Investments aren't federally insured against losses. Any investment can lose value, and you could lose your principal, the amount you put in.

> Step inv-time-risk cites U.S. Securities and Exchange Commission (Investor.gov), "Gauge Your Risk Tolerance" (the source's own words):
> On the other hand, if you are saving for a short-term goal, five years or less, you don’t want to choose risky investments, because when it’s time to sell, you may have to take a loss.
[step.inv-time-risk.headline step headline ≤6 words] When will you need the money?
[step.inv-time-risk.line step line, under the headline ≤15 words] Need the money in five years or less? Risky investments can lose value.
[step.inv-time-risk.text step full text, behind More ≤242 characters] Think about your goals, when you'll need the money and how much risk you can take. Any investment can lose value. For a goal five years away or less, risky investments can mean selling at a loss.

> Step inv-kinds cites U.S. Securities and Exchange Commission (Investor.gov), "Learn About Investment Options" (the source's own words):
> Stocks, bonds, mutual funds and ETFs are the most common asset categories.
[step.inv-kinds.headline step headline ≤6 words] What can you invest in?
[step.inv-kinds.line step line, under the headline ≤15 words] Stocks, bonds, mutual funds and ETFs are the most common types. All can lose value.
[step.inv-kinds.text step full text, behind More ≤192 characters] Stocks, bonds, mutual funds and ETFs are the most common types of investment. Any investment can lose value. Find out what each costs and what risks it carries before investing.

## Pathways: Education

[path.edu-aid.title pathway title, on the card and in its clip ≤40 characters] Find help paying for college
[path.edu-aid.blurb pathway blurb, under the title ≤111 characters] Start with the school's financial aid office. See what North Carolina's public colleges offer.

> Step edu-aid-office cites College Foundation of North Carolina, "Grants and Scholarships" (the source's own words):
> A great first place to look is your college's financial aid office.
[step.edu-aid-office.headline step headline ≤6 words] Start with financial aid
[step.edu-aid-office.line step line, under the headline ≤15 words] Ask the school's financial aid office what scholarships it offers.
[step.edu-aid-office.text step full text, behind More ≤213 characters] Have a college in mind? Its financial aid office is a great place to start looking for scholarships. Ask what the school offers, and talk to your high school counselor too.

> Step edu-nextnc cites North Carolina Community College System, "Next NC Scholarship" (the source's own words):
> Applying is simple. Just submit the FAFSA form.
[step.edu-nextnc.headline step headline ≤6 words] The Next NC Scholarship
[step.edu-nextnc.line step line, under the headline ≤15 words] Household income of $80,000 or less? You apply through the FAFSA.
[step.edu-nextnc.text step full text, behind More ≤291 characters] The Next NC Scholarship helps eligible North Carolinians from households making $80,000 or less. It covers tuition and fees at any community college and provides at least $5,000 at a public university. Fill out the FAFSA to apply.

> Step edu-promise cites The University of North Carolina System, "Affordability & Efficiency" (the source's own words):
> NC Promise lowers the price of in-state tuition to $500 per semester at four universities: Elizabeth City State University, Fayetteville State University, University of North Carolina Pembroke, and Western Carolina University.
[step.edu-promise.headline step headline ≤6 words] Explore NC Promise schools
[step.edu-promise.line step line, under the headline ≤15 words] Four UNC System schools charge $500 a semester for in-state tuition.
[step.edu-promise.text step full text, behind More ≤200 characters] NC Promise brings in-state tuition down to $500 a semester at four universities. They're Elizabeth City State, Fayetteville State, UNC Pembroke and Western Carolina.

## Pathways: Managing money

[path.mon-account.title pathway title, on the card and in its clip ≤40 characters] Find an account that fits you
[path.mon-account.blurb pathway blurb, under the title ≤131 characters] Compare student accounts, check what they charge, look at credit unions and find out whether your money's insured.

> Step mon-acct-compare cites Federal Deposit Insurance Corporation, "This is a great time to open your first bank account, too" (the source's own words):
> Overdraft fees may be especially challenging to manage, as they can add up quickly.
[step.mon-acct-compare.headline step headline ≤6 words] Compare student accounts
[step.mon-acct-compare.line step line, under the headline ≤15 words] Compare minimum balances, ATM fees and the interest rates.
[step.mon-acct-compare.text step full text, behind More ≤212 characters] See what accounts are available to students and young adults. Compare how much you need to keep in each account, what it costs to use an ATM and what interest rate you get.
[step.mon-acct-compare.helper who has to help, for someone under 18 ≤122 characters] Under {intake.adult_age}? You might need an adult you trust to open a joint account with you.

> Step mon-acct-fees cites Federal Deposit Insurance Corporation, "This is a great time to open your first bank account, too" (the source's own words):
> Overdraft fees may be especially challenging to manage, as they can add up quickly.
[step.mon-acct-fees.headline step headline ≤6 words] What does the account cost?
[step.mon-acct-fees.line step line, under the headline ≤15 words] Monthly fees and overdraft fees can add up fast.
[step.mon-acct-fees.text step full text, behind More ≤230 characters] Banks can charge monthly fees to keep an account open or fees for paper statements. Overdraft fees can add up fast. Check the account agreement or fee schedule for the full list.

> Step mon-acct-cu cites National Credit Union Administration (MyCreditUnion.gov), "What is a Credit Union?" (the source's own words):
> Credit unions are owned and controlled by their members.
[step.mon-acct-cu.headline step headline ≤6 words] How about a credit union?
[step.mon-acct-cu.line step line, under the headline ≤15 words] Credit unions belong to their members and tend to charge lower fees.
[step.mon-acct-cu.text step full text, behind More ≤308 characters] A credit union is a not-for-profit owned by its members. On average, credit unions pay higher savings rates and charge lower loan rates. They tend to charge lower fees. You can join through work, family, where you live or a group you belong to.

> Step mon-acct-insured cites National Credit Union Administration (MyCreditUnion.gov), "What is Share Insurance?" (the source's own words):
> NCUSIF coverage is similar to deposit insurance coverage provided by the FDIC.
[step.mon-acct-insured.headline step headline ≤6 words] Is your money insured?
[step.mon-acct-insured.line step line, under the headline ≤15 words] Look for the NCUA sign at a credit union or FDIC sign at a bank.
[step.mon-acct-insured.text step full text, behind More ≤191 characters] Federally insured credit unions have to display the official NCUA sign where they take deposits. NCUA insurance works much like FDIC insurance at a bank.

## Pathways: Job opportunities

[path.job-resume.title pathway title, on the card and in its clip ≤40 characters] Write your first resume
[path.job-resume.blurb pathway blurb, under the title ≤155 characters] Show what you've done and put your contact details at the top. Applying for a federal job? Read the announcement first.

> Step job-resume-experience cites Microsoft, Microsoft Life, "Limited experience? Shape your resume and profile to highlight why you’re right for the job" (the source's own words):
> Aside from jobs, consider other experiences you can include, such as organizations you’ve joined, sports you’ve played, boards you’ve sat on, or volunteer activities.
[step.job-resume-experience.headline step headline ≤6 words] Your experience counts
[step.job-resume-experience.line step line, under the headline ≤15 words] Clubs, sports, volunteer work and small jobs can all count as experience.
[step.job-resume-experience.text step full text, behind More ≤297 characters] You can fill out the Experience section of your resume even if you haven't had a job like this one. Think about clubs, sports, volunteer work or small jobs like delivering newspapers. Say what you learned and what came of it.

> Step job-resume-top cites U.S. Department of the Treasury, "Tips for Building an Effective Resume" (the source's own words):
> Before you write your resume, read the job announcement closely.
[step.job-resume-top.headline step headline ≤6 words] How can they reach you?
[step.job-resume-top.line step line, under the headline ≤15 words] Treasury's tips for federal jobs include your full name, email and phone number.
[step.job-resume-top.text step full text, behind More ≤222 characters] Applying for a federal job? The U.S. Treasury's tips say to start your resume with your contact details. Put your full name, email address and phone number at the top.

> Step job-ncworks cites North Carolina Department of Commerce, "NCWorks Career Centers" (the source's own words):
> Résumé and cover letter preparation
[step.job-ncworks.headline step headline ≤6 words] Get free job help in NC
[step.job-ncworks.line step line, under the headline ≤15 words] NCWorks Career Centers can help you write a resume and look for jobs for free.
[step.job-ncworks.text step full text, behind More ≤226 characters] At NCWorks Career Centers in North Carolina, you can get free help with job searches, resumes, cover letters and practice interviews. You can also look for jobs on NCWorks Online.

> Step job-resume-read cites U.S. Department of the Treasury, "Tips for Building an Effective Resume" (the source's own words):
> Before you write your resume, read the job announcement closely.
[step.job-resume-read.headline step headline ≤6 words] Read the federal job announcement
[step.job-resume-read.line step line, under the headline ≤15 words] Treasury's tips for federal jobs explain that the announcement tells you what to include.
[step.job-resume-read.text step full text, behind More ≤237 characters] For a federal job, the U.S. Treasury recommends reading the announcement closely before writing your resume. It tells you what the job needs and what you need to include.

> Step job-resume-plain cites U.S. Department of the Treasury, "Tips for Building an Effective Resume" (the source's own words):
> Before you write your resume, read the job announcement closely.
[step.job-resume-plain.headline step headline ≤6 words] Write for the job you want
[step.job-resume-plain.line step line, under the headline ≤15 words] Treasury's tips for federal jobs recommend plain words and a resume for each job.
[step.job-resume-plain.text step full text, behind More ≤237 characters] For federal jobs, the U.S. Treasury recommends using words your reader will understand. Write your resume for each job and focus on the experience that matters for it.
[path.bus-market.title pathway title, on the card and in its clip ≤40 characters] Get your business out there
[path.bus-market.blurb pathway blurb, under the title ≤97 characters] Find your customers, plan how to reach them and decide how you'll take payment.

> Step bus-edge cites U.S. Small Business Administration, "Plan your business" (the source's own words):
> Your business plan is the foundation of your business.
[step.bus-edge.headline step headline ≤6 words] What makes your business different?
[step.bus-edge.line step line, under the headline ≤15 words] Find out who else sells what you do and how yours could stand out.
[step.bus-edge.text step full text, behind More ≤172 characters] Start by finding out who'd buy from you. Then look at who else sells to those customers and work out what would make your business different.

> Step bus-marketing cites U.S. Small Business Administration, "Marketing and sales" (the source's own words):
> Make a marketing plan to persuade consumers to buy your products or services, then decide how you’ll accept payment when it’s time to make a sale.
[step.bus-marketing.headline step headline ≤6 words] Make a marketing plan
[step.bus-marketing.line step line, under the headline ≤15 words] How will you get people to buy what you sell?
[step.bus-marketing.text step full text, behind More ≤132 characters] A marketing plan is how you'll persuade people to buy from you, whether you're selling products or offering a service.
[step.bus-marketing.helper who has to help, for someone under 18 ≤118 characters] Under {intake.adult_age}? Work with a parent or guardian before you start selling to the public.

> Step bus-paid cites U.S. Small Business Administration, "Marketing and sales" (the source's own words):
> Make a marketing plan to persuade consumers to buy your products or services, then decide how you’ll accept payment when it’s time to make a sale.
[step.bus-paid.headline step headline ≤6 words] How will customers pay you?
[step.bus-paid.line step line, under the headline ≤15 words] Work out how you'll take payment before you make your first sale.
[step.bus-paid.text step full text, behind More ≤116 characters] Before you make your first sale, work out how you'll accept payment from your customers.

## About the SI

[about.0.text.0 paragraph ≤212 characters] You answer six questions, with an optional question about what comes first. The SI uses your goals, age, time frame, experience, money and state to match prewritten pathways. It doesn't invent steps.
[about.0.text.1 paragraph ≤278 characters] Each step cites one of {sources} public sources. There are {federal} federal pages, {state} North Carolina pages, {research} research reports and {company} from a company's careers advice. You can see when each was read.

## Words beside the clips (some are drawn in the clip too)

[clip.card-inv-risk words beside a clip ≤55 characters] Next card. How much risk can you take?
[clip.card-job-resume words beside a clip ≤53 characters] Next card. Write your first resume
[clip.card-mon-account words beside a clip ≤56 characters] Next card. Find an account that fits you
[clip.card-edu-aid words beside a clip ≤63 characters] Next card. Find help paying for college
[clip.card-bus-market words beside a clip ≤58 characters] Next card. Get your business out there

## Notes for Sam


- The About copy originally said six questions, while the kit introduction says seven with the last optional. The rewrite says six questions plus an optional question. Confirm that the optional preference question works this way.
- Before publishing, check the complete eligibility rules for the Next NC Scholarship, including the income definition and any other requirements. The supplied excerpt supports the FAFSA application method but not the dollar amounts or eligibility conditions. The dollar amounts are retained from the input and eligibility is stated as conditional.
- The investing risk excerpt supports a greater chance of loss, but doesn't establish the scope of federal insurance. The rewritten copy specifies insurance against investment losses. Check that distinction against the full source.
- Several other source excerpts are narrower than their steps, especially the student-account comparison and credit-union rates and membership, resume contact details and tailored resumes, and the under-age helpers. Check the full sources before treating these as verified. The input facts have been retained.
- The step-first messages assume the runtime value of {pathways} fits grammatically in each sentence. Test the singular, plural and partial-list displays with actual values.
- The explicit-reference audit applies to the 87 editable strings, not the unchanged instructions, protected public-source citations, the other 452 app strings, or live runtime values. The kit retains public institution and program names needed for the steps, and the Microsoft citation is protected source metadata. No development-tool, author, competition, or internal test identifiers were added to the editable text.
