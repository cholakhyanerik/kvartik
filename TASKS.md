# Kvartik: board

> **Freeze since 2026-12-24.** The bank is reviewing kvartik.com; its answer is expected about 2026-12-30 or in the first
> working days of January. Until it answers and the owner says «да», nothing that deploys goes to `main`: only commits with
> `[skip ci]`. Exceptions, each with the owner's «да»: the bank's remarks and a breakage on the site.

All open work, most important first. How the board is kept: `.claude/rules/process/registry.md`. The way to 1.0: the
«Plan» in [README.md](README.md). Done cards are deleted: their history is in [CHANGELOG.md](CHANGELOG.md) and git.

- **Card:** `### KV-<id> · title`, then `type · priority · size · epic · who · waits for`, why, acceptance points. KV-90a is a
  piece of KV-90. «задача 90» in older texts is KV-90. **Next free number: KV-192.**
- **Types** `feature` `ux` `chore` `test` `docs` `security` `ops` `bug` · **priority** `P1` needed for 1.0, `P2` should be,
  `P3` later · **size** `XS` ≤ 30 min, `S` ≤ half a day; bigger work is cut before it starts.
- **Who:** `agent`, or `owner` where it takes the owner's signature, accounts, secrets or voice.
- **Epics:** `PAY` keys by card · `ACC` buyer's account · `TAX` law and returns · `LLC` companies and payroll · `BETA` people
  and channels · `SITE` · `AI` · `TECH`. Long notes: [docs/tasks/](docs/tasks/).

## In progress

_Nothing._

## To do: can start now

### KV-187 · What the owner does so that Gemini can take over
`ops · P2 · XS · TECH · owner`
If the subscription of Claude stops, the weekly check of the laws stops with it. All steps: [docs/gemini-backup.ru.md](docs/gemini-backup.ru.md).
**Done on 2026-12-29:** `C:\dev\kvartik` is open in the Antigravity app, no «Restricted Mode» notice, so the bans of the hooks work there.
- [ ] after the trial of Gemini (KV-186): the task of the routine of Claude Code is replaced by one line — read the skill `law-check` from
      `main` and do what it says. Until then the task stays as it is, without the four edits by hand (the owner's decision, 2026-12-28)
- [ ] only when Claude stops: the schedule of Gemini is made, tried with «Run Now» and switched on; when Claude is back — off again

### KV-90a · A department and a cashier on the production till
`ops · P1 · XS · PAY · owner`
ՊԵԿ has answered about the receipt code (2026-12-21), so nothing holds this. The till «Kvartik» is active since 2026-12-09:
do not create it again. Without either of the two the function issues no receipt.
- [ ] a department with the tax regime `turnover_tax` in the VCR cabinet
- [ ] at least one cashier there

### KV-33a · Letters to 5–10 accountants
`ops · P1 · S · BETA · owner`
Nine out of ten relocated entrepreneurs file through an accountant: one accountant brings several users. Text:
[docs/channels/posts.md](docs/channels/posts.md), § 5; the list: `plan.ru.md`, «Бухгалтеры».
The first one came by themselves on 2026-12-27, with about 30 clients on turnover tax or micro ([notes](docs/tasks/033-beta.md)).
- [ ] that accountant: a call and a trial key; answers about companies and about the protection of the clients' data
- [ ] letters sent; the numbers sent and answered are written down, without names

### KV-33b · Publish the Armenian reel for accountants
`ops · P1 · XS · BETA · owner`
Planned for about 2026-12-19; no publication is recorded. File `kvartik-office-hy-hayk.mp4`, text § 14 of `posts.md`.
- [ ] on Instagram and TikTok, the day written under § 14

### KV-33c · Choose the voices of the two Russian reels and publish them
`ops · P2 · XS · BETA · owner`
They speak about the return for Q4, so they are of use before 2027-01-20.
- [ ] the voice and the day are written under § 13 and § 14 of `posts.md`

### KV-33d · Hashtags for the two LinkedIn posts
`ops · P3 · XS · BETA · owner`
The posts of 2026-11-29 and 2026-12-11 went out before the rule about hashtags (rule K3).
- [ ] the approved line of `plan.ru.md` is added to the post, and copied into § 11

### KV-33e · Shorten the Telegram post
`docs · P2 · XS · BETA · agent`
§ 12 still says «first 20»; the owner's decision of 2026-12-11 is «first 10», as short as § 11.
- [ ] «first 10», shortened, a hashtag line and the «Структура» note; the test `posts.rs` is green
- [ ] owner: names the place and publishes

### KV-36a · Article «How a sole proprietor in Armenia counts turnover tax»
`docs · P2 · S · BETA · agent`
AI answers take a brand from other people's pages more often than from the product's own site.
- [ ] a draft for Habr or vc.ru in the order of rule K3, with a link to kvartik.com/ru/tax/
- [ ] every number has its source; the owner reads it and publishes (KV-36b)

### KV-36c · The first video on YouTube
`ops · P2 · XS · BETA · owner`
The channel @Kvartik-App is ready since 2026-12-24 and empty; eight reels are ready in `roliki\gotovo\`.
- [ ] one video is up; whether YouTube posts get hashtags is decided and written in `plan.ru.md`

### KV-36d · Kvartik in software catalogues and on forums
`ops · P3 · S · BETA · owner`
- [ ] cards in the catalogues, links written down
- [ ] answers on forums of relocants only by the rules of each place
- [ ] short posts in Telegram and X with a link to the page about the tax; the owner names the places

### KV-36e · Decide the 20 % for accountants who bring clients
`ops · P2 · XS · BETA · owner`
- [ ] «да» or «нет», with the day; «да» makes a card for the column «who brought» in the journal of keys

### KV-166a · Shots of the owner's other banks
`ops · P2 · S · SITE · owner`
The guide on paying shows only Fastbank. Only banks where the owner has an account (the owner's decision, 2026-12-16).
- [ ] shots of the Armenian interface, banks named, personal data covered

### KV-151a · Decide: ask ՊԵԿ questions 22–24
`ops · P3 · XS · TAX · owner`
Carrying a deduction through a micro year, the day of rent and interest, the base of stamp duty: the app says «check».
The two answers this waited for came on 2026-12-21 and are about other things.
- [ ] «да» or «нет», with the day; «да»: the agent drafts, the owner signs and sends
- [ ] the answer takes the place of «сверьте» in `TaxCarryThroughMicro`, `TaxMicroRent` and the words on stamp duty

### KV-102a · Look where the cabinet shows tax debts
`ops · P3 · XS · TAX · owner`
The paying guide names the path «Հարկային պարտավորություններ» → «ԱՀՔ (01.01.2025-ից հետո)»; earlier the page was not found.
- [ ] debts and overpayment are there or not; the address of the page is copied
- [ ] not there: the hotline 08000 1008, the answer with its day

### KV-112a · Rebuild the set of test questions for the AI assistant
`test · P2 · S · AI · agent`
The run of 2026-11-20 lay in `target/look/task-112/`, and that folder is gone. [Notes](docs/tasks/112-assistant-questions.md)
- [ ] questions with the expected answer and its source, sent with the window's own request code
- [ ] waits for the key only at the run itself (KV-112b)

### KV-165a · Read the government decrees on R&D work
`docs · P3 · S · TAX · agent`
The 10 % rate depends on what counts as such work and on the list of professions.
- [ ] acts found on arlis, quoted with number, article and day in [the notes](docs/tasks/165-rnd-rate.md)

### KV-148a · The two-year forecast without Georgia
`docs · P3 · XS · LLC · agent`
The forecast in [docs/research/market.md](docs/research/market.md) still counts a country the plan has dropped.
- [ ] recalculated from the checked numbers of the market, with the way it is counted

### KV-183 · Decide: Kvartik in the Microsoft Store
`ops · P3 · XS · BETA · owner`
The owner has a Store account with a published app (rule 18). Kvartik would go there as a package of the same web app: the
same address and data, one more place to be found. The desktop version stays out of the plan (2026-11-17).
- [ ] «да» or «нет», with the day; «да»: the agent cuts it into cards (package, listing in three languages, age rating)

## Waiting for the bank: release 0.0.311

The branch `0.0.311` is built, checked and on GitHub: words of the landing and «Купить», the warning about a mistyped tax
number, the line «this is a test address» on previews. It ships together with the next edition of the privacy policy (the
owner's decision, 2026-12-26). Card payment and accounts do not open that day. Steps in full:
[docs/tasks/090-card-payments.md](docs/tasks/090-card-payments.md), «День выпуска 0.0.311».

### KV-90f · The bank's answer
`ops · P1 · XS · PAY · owner · waits for IDBank, about 2026-12-30 … first working days of January`
- [ ] all remarks as a list, or «no remarks» (nothing in the mail on 2026-12-29)
- [ ] no answer by 2027-01-11 — the owner decides separately: health insurance (KV-185, in the branch) must be on the site before 2027-01-20
- [ ] the owner's «да» to release 0.0.311 with the policy

### KV-90g · The bank's remarks in the branch and in the policy draft
`docs · P1 · S · PAY · agent · waits for KV-90f; only if there are remarks`
- [ ] each remark is covered in `0.0.311` or in `C:\dev\kvartik-legal-next\` (its README says how)
- [ ] new words in three languages are shown to the owner before the release

### KV-90h · Put the release together
`chore · P1 · S · PAY · agent · waits for KV-90f, KV-90g`
Health insurance by the law ՀՕ-500-Ն (KV-185, KV-191) is in 0.0.311 since 2026-12-29: the words, the record of 2027, CHANGELOG and `notes.json`.
- [ ] `main` merged into the branch once more, no rewriting of history (the rules and docs of 2026-12-26 are in it already)
- [ ] `after-yes.patch` applied, `vstavit-den.mjs` run: the day of the edition is the day of the push, Yerevan
- [ ] the note «Для проверки» still names the current VCR offer and DPA (2.2 and 1.1 of 2026-12-12, checked 2026-12-27); the servers of
      VCR in Germany are on the page already (the owner's «да», 2026-12-27; the Agency's list ԱՏՊԳ-001/26, item 9)
- [ ] the day and a line about the policy in CHANGELOG.md and `notes.json`; `security-server.md` and `features/site-buy.md`

### KV-90i · Check and ship 0.0.311
`chore · P1 · S · PAY · agent · waits for KV-90h`
- [ ] all ten checks; a look at 360 and 1280 px in three languages, the policy too; a measurement if files of `/app` changed
- [ ] the freeze note above is taken off in the release commit itself: while it stands, CI refuses to deploy to everyone
- [ ] one push to `main`, CI green (about 25 minutes); only then the rest of the board with `[skip ci]`

### KV-90j · Look at the live site after the release
`test · P1 · XS · PAY · agent · waits for KV-90i`
- [ ] `/app/notes.json` is 0.0.311, `/api/order` answers `{"open":false}`, every page of the sitemap 200, links whole
- [ ] the policy has the new day in three languages, the old one is at `/privacy/2026-12-24/`, terms are of 2026-12-24
- [ ] `/health-insurance/` in three languages says «заплатите до 20.01.2027», names the other groups the state pays for and has no section about
      the bill; `/calendar/ru.ics` says «заплатите до 20.01.2027» and «хотя бы за рабочий день до срока»
- [ ] no «Войти», no test-address line on kvartik.com (it is on a preview); the bank's nine points are in place
- [ ] the next run of the rates is green and leaves one `site` artifact, also when the rates are the same

### KV-90k · After the release
`ops · P2 · XS · PAY · owner · waits for KV-90j`
- [ ] the app on the owner's phone updated and showed «What's new», the policy opens
- [ ] the bank is told what was corrected, if it had remarks
- [ ] agent: the policy folder is marked as applied; the branch is deleted on the owner's word

## Waiting for release 0.0.311

### KV-182 · Update the dependencies
`chore · P1 · S · TECH · agent`
Seen on 2026-12-26: `wasm-bindgen` 0.2.131 with `js-sys` and `web-sys` 0.3.108, `wasm-bindgen-futures` 0.4.81,
`wasm-bindgen-test` 0.3.81, `uuid` 1.30.0; Trunk 0.22.3 is installed, the project says 0.22.2. Held back by the freeze: an update
changes the wasm. Rust 1.101 comes with 0.0.311.
- [ ] skill `update-deps`; versions and sums in `ci.yml`, `Trunk.toml`, README.md; all ten checks and a measurement

### KV-181 · New rule numbers in the comments of the code
`docs · P3 · S · TECH · agent`
About 870 lines of `crates/`, `tools/`, `.github/` and `docs/` still say «Правило N» by the old numbering; the map is in
CLAUDE.md. Done during the freeze it would only make the release harder to merge.
- [ ] «Правило N» → `rule N` by a script; the diff touches comments and messages only, line counts are the same
- [ ] references to `features/deploy.md`, `site.md`, `storage.md`, `tax.md` name the file where the section lives now
- [ ] a test keeps the old numbers out; the map leaves CLAUDE.md

## Waiting for the owner's «да» to open card payments

One launch for the payment (KV-90) and the buyer's account (KV-179): by the answer of ՊԵԿ of 2026-12-21 there is no card
payment without an account. All of it is built and switched off. The order below matters. Steps in full:
[docs/tasks/179-buyer-account.md](docs/tasks/179-buyer-account.md), «Запуск — шаги человека»; the site and the Worker must
never go below 0.0.308.

### KV-179a · Cloudflare Workers Paid
`ops · P1 · XS · ACC · owner`
Without it the password hash does not fit into 10 ms, and letters reach only the account's own addresses.
- [ ] Plans shows Paid (5 $ a month); its daily mail quota is at least 400 letters

### KV-179b · A mail token and its secrets in two places
`security · P1 · XS · ACC · owner · after KV-179a`
- [ ] a new token with one right, Account · Email Sending · Edit, for this account only
- [ ] `EMAIL_ACCOUNT` and `EMAIL_TOKEN`, type Secret, in Pages `kvartik` (Production) and in the Worker `kvartik-orders`
- [ ] none of them in Preview

### KV-179c · Leaked passwords and the limit by IP
`security · P1 · XS · ACC · owner`
- [ ] Leaked credentials detection and the Managed Transform «Add Leaked Credentials Checks Header» are on
- [ ] the one free rate-limiting rule covers `/api/order` and `/api/account/`: path only, 10 s

### KV-179d · A token of its own for every other project in the account
`security · P1 · S · ACC · owner`
A token with rights over the whole account could read the orders and deploy to kvartik.com.
- [ ] each project has a token for «Specified Workers», its own Worker, Editor, no D1 and no Pages, and deploys with it
- [ ] only then the old wide tokens are deleted, in the account and in the profile

### KV-90l · Secrets of the payment
`security · P1 · S · PAY · owner · after the bank's final approval`
- [ ] the bank named the production address of the gateway in writing; login and password are kept outside the repository
- [ ] the key of the production till is issued now, not earlier, for the longest term; its last day is in the calendar
- [ ] `LICENSE_KEY`, `VCR_KEY`, `EPG_USER`, `EPG_PASSWORD` in Pages Production; previews keep the test values
- [ ] the production till prints the site `kvartik.com` and the address as on the site

### KV-90m · The version that opens card payment
`feature · P1 · S · PAY · agent · after KV-90l`
- [ ] `LIVE_GATEWAYS` and the production `EPG_URL` in one version, the same address in both `wrangler.toml`
- [ ] the words approved on 2026-12-25: `BuyCardSoon`, `BuyHow`, `LicenseMoveKey`, `BuyDescription`; no `BuyTransferWorks`
- [ ] README.md, the plan row 1.0 and the comments that say «closed»; the transfer stays as the second way

### KV-179e · Switch the account on
`ops · P1 · XS · ACC · owner · after KV-179a–d and KV-90m`
- [ ] secret `ACCOUNTS` = `on` in Production, and right after it «Re-run all jobs» of the last CI run on `main`, not «Retry
      deployment»: until then the rates do not deploy
- [ ] «Войти» and `/account/` are there in three languages
- [ ] the same payment secrets go to the Worker `kvartik-orders` only after it is deployed with the production address

### KV-179f · Walk the account with a real mailbox
`test · P1 · S · ACC · owner · after KV-179e`
- [ ] register, letter, sign in, «Забыли пароль?», delete; SPF, DKIM and DMARC pass
- [ ] letters land in the inbox of Gmail and Mail.ru without a filter; in spam — tell the agent before the first sale
- [ ] the password `password123` is refused as leaked; if not, there is no leak check — tell the agent

### KV-179g · Decide: mail routing for kvartik.com against the spam folder
`ops · P2 · XS · ACC · owner · after KV-179f, only if letters go to spam`
The domain is new and has no MX record. It would mean an address on kvartik.com, against the decision of 2026-11-09.
- [ ] «да» or «нет», with the day; Postmaster Tools may be added without it

### KV-90n · The guide for customers
`docs · P1 · XS · PAY · owner · opening day`
- [ ] the ready section about buying (notes of KV-179) is in the PDF

### KV-90o · The first real sale
`ops · P1 · XS · PAY · owner · after all of the above`
This closes KV-90 and frees KV-142, KV-144, KV-145 and KV-146.
- [ ] paid on kvartik.com, the key opened the app, the receipt is at ՊԵԿ
- [ ] from this day: suspicious operations are looked through daily, receipts kept a year (rules of the bank)

### Only if it happens
- **KV-90p** the bank asks for a working button: the preview `/buy/`, by the instruction «Если банк попросит работающую
  кнопку» in the notes; the line about a test address before the release — only on the owner's separate word.
- **KV-90q** the Ministry of Economy (№ 2460614, no answer by 2026-12-29) names another receipt code: `RECEIPT.code`, and
  `RECEIPT.version` + 1, after asking the owner.
- **KV-90r** an accountant passes about 30 IEs: measure an office of 100 — the office screen, the backup of all, memory.
- **KV-90s** the free yearly «Pro» key of a beta accountant comes to its end: the owner decides what to offer (100 seats at the
  ordinary price are 1,200,000 ֏ a year).

## Waiting for the first real sale (KV-90o)

### KV-142 · Pay for a key with Idram
`feature · P2 · S · PAY · agent, owner asks the bank` · [notes](docs/tasks/142-idram.md)
- [ ] KV-142a the bank's documentation, test access, fee and way of confirming (not to be asked before cards work)
- [ ] KV-142b Idram as the second way of the same order: same database, key and receipt, confirmation by the server
- [ ] KV-142c the logo and words on «Купить», the policy compared with who gets the data

### KV-144 · A monthly plan
`feature · P2 · S · PAY · agent` · [notes](docs/tasks/144-monthly-plan.md)
- [ ] KV-144a a key for a month in the core, the server and `kvartik-keygen`: same format, same count of the term
- [ ] KV-144b prices 2,400 and 12,000 ֏ on «Купить», the landing and in search descriptions
- [ ] KV-144c the reminder to renew speaks only in the last seven days of such a key

### KV-145 · Pay for more seats of «Pro» on the site
`feature · P3 · S · PAY · agent` · [notes](docs/tasks/145-pro-seats.md)
- [ ] KV-145a the formula of the extra payment is proposed, the owner decides (a price)
- [ ] KV-145b an order with the current key, a new key for all seats to the same last day, two orders at once give one key

### KV-146 · The paid key goes into the app by itself
`ux · P3 · S · PAY · agent` · [notes](docs/tasks/146-key-without-copying.md)
- [ ] KV-146a «Продлить» opens «Купить» with the key, tax number and plan filled in
- [ ] KV-146b the licence screen offers the key of an order paid in this browser; asking at start is the owner's decision

### KV-143 · Refund through the bank's API
`feature · P3 · S · PAY · agent · also waits for the bank, after several real payments` · [notes](docs/tasks/143-refunds-by-api.md)
- [ ] KV-143a the legal term of a refund receipt is found in the law
- [ ] KV-143b `reverse.do` and `refund.do`, one refund at a time, the receipt with its own idempotency key, `key_until` cleared

## Waiting for an answer of VCR

### KV-90t · The limits of the free plan of VCR
`ops · P2 · XS · PAY · agent · waits for VCR, asked by the owner on 2026-12-27`
Offer 2.2 lets the free plan have limits and sales above them be declined, and no page names them. A paid order would get its key but
no receipt. The two questions: [docs/letters/README.md](docs/letters/README.md), «VCR»; [notes](docs/tasks/090-card-payments.md), «VCR по
первоисточникам», item 12.
- [ ] the answer is in the notes (none by 2026-12-29); an answer code the server does not know makes a card for the server

## Waiting for an answer of ՊԵԿ

### KV-189 · The application to ՊԵԿ about the premium of 2027
`ops · P1 · XS · TAX · agent · sent 2026-12-29, the answer takes about 30 days, so after 2027-01-20`
The law ՀՕ-459-Ն can be read two ways about the first premium of an ИП; the owner decided to ask (2026-12-28). The words of 0.0.311 do not wait
for the answer, and neither the site nor the app mentions the application. The text, five questions:
[docs/letters/2026-12-28-pek-aroghj-vchar.hy.md](docs/letters/2026-12-28-pek-aroghj-vchar.hy.md).
**Done on 2026-12-29:** signed with ImID at 17:05 Yerevan and sent at 17:07 from the owner's mail to the secretariat of ՊԵԿ, after the owner's
«да»: `dimum-pek-2026-12-29-signed.pdf`, 2 pages. No number and no term yet.
- [ ] agent: the number and the term, when ՊԵԿ registers it, go into the table of [docs/letters/README.md](docs/letters/README.md)
- [ ] agent: the answer is written down; what changes by it: `GuideHealthAnswer`, `GuideHealthReading`, `DeadlineSafe*`, `CalendarSafeAbout`, and
      `deadlines::safe` when a day changes

### KV-165b · The 10 % rate for R&D employees
`feature · P2 · S · LLC · agent · waits for Կ/62300-2026, question 3, by 2027-01-12` · [notes](docs/tasks/165-rnd-rate.md)
- [ ] a field «R&D: yes / no» of the employee, together with the next raise of the format (KV-148e)
- [ ] the rate as data with its source; without an answer 20 % and «сверьте с бухгалтером»; the monthly return shows it

### KV-160 · Residual value of fixed assets when leaving for the general regime
`feature · P2 · S · TAX · agent · waits for Կ/62300-2026, questions 1 and 2, by 2027-01-12, and for the accountant (asked 2026-12-16)`
Only for that move, not for companies (the owner's decision, 2026-12-16). [Notes](docs/tasks/160-depreciation.md)
- [ ] KV-160a both answers are written down: what a fixed asset is, periods, proof of the cost
- [ ] KV-160b the record of an asset (`KINDS`, format) and its value on the day of the move, article 264, part 2
- [ ] KV-160c where it is shown, with the words that it does not lower turnover tax; README.md

## Companies and payroll: before stage 6 (KV-148)

One task by the owner's decision of 2026-12-07; these are its remaining steps. People see neither companies nor payroll until
then: `crates/app/tests/llc_hidden.rs`.

### KV-148c · Bring companies in line with the answer of ՊԵԿ
`feature · P1 · S · LLC · agent` · [notes](docs/tasks/148-legal-forms.md), «2026-12-28»
The answer to letter 4 came on 2026-12-28: ԿՊ//3-3/17289-2026.
- [ ] no yearly profit-tax return for a year wholly on turnover tax: the deadline and its words «на всякий случай» go
- [ ] the letter is a source of the record `profit_return`; a year in which the company left the regime keeps its deadline
- [ ] the share of 20 %: words as they are, the day of the link is the day of registration or of the share
- [ ] a director who is a member: variant Б stays, the salary is by choice; the application before 14:00 when the work starts that day

### KV-148d · Health insurance of an employee and take-home pay
`feature · P1 · S · LLC · agent · the new answer about the employee goes with KV-148e` · [notes](docs/tasks/148-legal-forms.md), «2026-12-28»
The amounts are known now, by the law ՀՕ-500-Ն and the answer of ՊԵԿ; who pays depends on whether the employee was insured before.
- [ ] amounts as data with their source, by the month of the salary; a new answer «insured before» — without it «не посчитано»
- [ ] no salary or not enough: the employer pays; the numbers are compared with line [15] of the employee's statement
- [ ] `DeadlinesMicroMonthly` no longer says these deadlines are missing

### KV-148e · Three fields at the next raise of the format
`feature · P2 · S · LLC · agent`
The format was raised three times since (33–35) without them.
- [ ] the day of the application after a link with a company has ended, and «Подано» on the deadlines screen
- [ ] the answer about the social payment has a day it starts from; earlier months do not change
- [ ] the day of leaving and that answer merge apart (`fields::APART`)

### KV-148f · Look at the payroll form in the cabinet again
`ops · P2 · XS · LLC · owner · before 2027-01-20, and once more before stage 6`
In December the cabinet still had the old form 189.
- [ ] does the return for December have the columns [1.5.1], [1.14.2], [3.7]

### KV-148g · Open payroll
`feature · P2 · S · LLC · agent, the owner approves the words · after KV-148d`
- [ ] the words are approved on shots; `PAYROLL_OPEN`; the landing and README.md no longer say there is no payroll

### KV-148h · Words and seats for companies
`ux · P1 · S · LLC · agent proposes, owner decides · after KV-148c`
- [ ] «Профиль ИП», «ИП в программе», «Добавить ИП», `LlcAccounting`, `AnnualOrganization` fit a company, approved on shots
- [ ] how many «Pro» seats a company takes, and at what price

### KV-148i · The site for companies
`feature · P1 · S · LLC · agent · ships with KV-148j`
- [ ] landing, calculator and /accountants/ speak to entrepreneurs and companies; README.md, the plan row 1.2

### KV-148j · Open companies
`feature · P1 · S · LLC · agent · after KV-148c, KV-148f, KV-148h`
- [ ] `LLC_OPEN`; the hiding test goes; all ten checks and a look at every screen that names the form

## Waiting for a day or an event

### KV-184 · Look into the VCR cabinet for a new offer
`ops · P2 · XS · PAY · owner · 2027-01-26, then every month`
VCR asks to accept a new version at sign-in; not accepted in 60 days after publication, it may end the agreement with 30 days'
notice, and there would be no receipts. The seller has no other reason to sign in. Offer 2.2 is accepted (by 2026-12-26).
- [ ] signed in; a window with a new version — its number and day written here before accepting, the agent reads what changed
- [ ] letters of VCR about fees, limits or the API since the last look

### KV-36f · Compare the search reports with those of 2026-12-07
`docs · P2 · XS · BETA · owner sends, agent compares · 2027-01-04`
On 2026-12-28 there were no shots, and the connector of Cloudflare asked for a new sign-in.
- [ ] new numbers of Google, Bing and Yandex next to the old ones in [docs/research/market.md](docs/research/market.md)

### KV-47a · Read the weekly check of the laws
`docs · P2 · XS · TAX · agent · Monday 2027-01-04, then every week`
The text of the check and the list of acts: skill `law-check`. On 2026-12-28 both were «not yet».
Two things are looked for: the decree on turnover for a residence permit (e-draft 10700) and the draft 10825 on micro-entrepreneurs,
whose own start date is 2027-01-01.
- [ ] «adopted» or «not yet», with the day, in the notes of KV-47 and KV-151

### KV-186 · Try the check of the laws in Gemini
`test · P2 · XS · TECH · agent · from 2027-01-02 21:52 Yerevan, when the weekly limit of Gemini renews`
The trial of 2026-12-28 (Antigravity CLI 1.6.4) stopped at the first request: the limit was used up. The question is whether Gemini finds
by itself what changed in the acts of the list, so nothing is added to the list and to check 4 before it.
- [ ] one run in Antigravity, outside this folder, by the skill of the commit `c88a86e` (raw.githubusercontent.com), the model named; what it found and missed against the report of the routine of 2026-12-28; sites that did not open
- [ ] after it the list and check 4 of `law-check` are brought up to date by the notes of KV-185 (in the branch 0.0.311 the act 235730 is in the
      list already: its test asks for it), and the owner moves the routine to reading the skill from `main` (KV-187)

### KV-188 · Read the editions that take effect on 2027-01-01
`docs · P1 · S · TAX · agent · from 2027-01-01, when arlis has them`
Seen on 2026-12-28: many acts of the rules file end on that day. The settlement documents are KV-167c, health insurance is KV-185.
- [ ] the Tax Code (ՀՕ-309-Ն and others of 2026-07-03): every article of `am.json`, the records of 2027 with a new `checked`
- [ ] ՀՕ-244-Ն after ՀՕ-493-Ն (it repeals article 9, part 10 — articles 5–7 are not named), the Labour Code
- [ ] decision N 1976-Ն after N 1727-Ն and N 1900-Ն: the code of a service in the receipt from 2027-01-01 (ours is there, 58.29)

### KV-191 · Health insurance: the other groups, and an ИП who stopped and resumed
`feature · P2 · S · TAX · owner decides, then agent · after 0.0.311` · [notes](docs/tasks/185-health-insurance-2027.md)
By ՀՕ-459-Ն, 11(2) items 3–10, 11(3) and 14(2), the state also pays for some citizens who are residents. Named in words since 0.0.311; there is no
question in the profile and the sums are the same (the owner's decision, 2026-12-29).
**Done on 2026-12-29:** the law is read twice; the words are on the page, in its answer, in the table of deadlines and on the yearly screen.
- [ ] owner: one more sentence — «пока статус не записан, платите в срок; родителя записывают по его заявлению в Фонд» (12(1)(2), 12(4)); the words
      in three languages are in the notes
- [ ] an ИП who stopped before 2027-01-01 and resumed later: the first premium has two dates for them too, the app names one

### KV-190 · The guides «Deadlines» and «Health insurance» for 2028
`docs · P2 · XS · TAX · agent · before the first comparison of the rules on or after 2027-11-01` · [notes](docs/tasks/185-health-insurance-2027.md)
From that day the guides turn to the next year. `/deadlines/` would still advise «первый — до 20.01.2027», and `/health-insurance/` would lose its
answer: `deadlines::safe` exists for the first year only. The tests with numbers written by hand turn red, so it cannot ship silently.
- [ ] words for a year without a first premium; both pages looked at with the day 2027-11-01
- [ ] from 2028-01-01 the state pays for two more groups (45(1)(7) «ա»): the yearly screen names only a disability and a parent of a child with one;
      and by 46(5) the law covers a disability without the new assessment only until that day — read what the law says by then

### KV-47b · Turnover of 60 days for a residence permit
`feature · P2 · S · TAX · agent · waits for the decree; nothing before it (the owner's decision, 2026-11-04)` · [notes](docs/tasks/047-residence-turnover.md)
- [ ] the decree is read on arlis: what counts, which days, which rate; the owner decides, a counter or words only
- [ ] turnover and what is missing to 1 million ֏, the filing day not counted; the rule of 180 days explained

### KV-151b · The threshold of 50 million for micro-entrepreneurs
`feature · P2 · S · TAX · agent · waits for the law: 10825 is a draft` · [notes](docs/tasks/151-micro-threshold.md)
- [ ] rules with their dates: `micro_threshold`, `turnover::deductible`, `foreign_supplier`; the words of the window

### KV-78a · File the return for Q4 with the file of Kvartik
`ops · P1 · S · TAX · owner · by 2027-01-20`
The first real filing. [Notes](docs/tasks/078-form-286.md)
- [ ] the answer to «Գրանցել» word for word; shots of register, sign and send; the minutes it took

### KV-78b · What the filing showed
`docs · P2 · S · TAX · agent · after KV-78a`
- [ ] «не проверено (задача 78)» in `format/form286.rs` is replaced by what happened
- [ ] shots and minutes in `/file-turnover/`, personal data covered; the owner approves the words

### KV-166b · Payment guide: the other banks and Fastbank's last screens
`docs · P2 · S · SITE · agent · after KV-166a; Fastbank after the owner pays for Q4, by 2027-01-20` · [notes](docs/tasks/166-bank-steps.md)
- [ ] every bank by shots of its real app, with their day; `GuidePayBankLater` goes

### KV-167a · Upload the first real settlement document
`ops · P1 · S · SITE · owner · needs a real document of a service`
A sale by card with an electronic receipt does not need one. [Notes](docs/tasks/167-settlement-shots.md)
- [ ] e-invoicing opens under the owner's user; every screen is shot: sign-in, «Սևագրեր», upload, draft, signature, issued

### KV-167b · Shots in the guide on the settlement document
`docs · P1 · S · SITE · agent · after KV-167a`
- [ ] did the draft need corrections — written into `features/documents.md`
- [ ] images by `tools/cabinet.py`, personal data covered; steps 3–5 rewritten, approved by the owner; README.md, row 1.0

### KV-167c · The guide on the settlement document against the new edition of decision 1257-Ն
`docs · P2 · XS · SITE · agent · from 2027-01-01`
Its amendments N 1560-Ն and N 1643-Ն take effect that day; on 2026-12-11 there was nothing in them about services without VAT.
- [ ] steps 3–7 are read against the text on arlis; `landing::settling_sources` has the new day

### KV-33f · The people of the beta
`ops · P1 · S · BETA · owner · as they answer` · [notes](docs/tasks/033-beta.md)
Sign of line 0.3: ten people closed a quarter. On 2026-12-09: one answered, one key, no quarter closed.
- [ ] each gets the words of consent, then a key for a year, and a reminder of the backup; numbers only, without names
- [ ] a tab that closes during a large backup brings back the old task 122 (its text is in the notes)

### KV-33g · Watch five people use it
`test · P1 · S · BETA · owner · needs four more participants`
- [ ] three tasks without hints: an invoice, the tax of the quarter with its deadline, a backup; minutes and where they stumbled
- [ ] agent: turns the notes into cards

### KV-33h · After the filing of Q4: the survey
`ops · P2 · XS · BETA · owner · after 2027-01-20`
- [ ] what hindered the first participant; the survey § 10 to everyone; answers as numbers

### KV-120 · Reviews on the landing
`feature · P2 · S · SITE · agent, owner collects · after KV-33f` · [notes](docs/tasks/120-reviews.md)
- [ ] KV-120a real words with consent to publish; initials by default, a name by separate consent
- [ ] KV-120b cards between «Где ваши данные» and the prices, texts as a file, no stars in JSON-LD

### KV-112b · Ask the assistant the test questions
`test · P2 · S · AI · agent · waits for the owner's key in C:\tmp\k112\ai.txt, with a spending limit; after KV-112a`
- [ ] every answer marked right, wrong or with an invented article; the instruction and default models corrected
- [ ] the file is deleted, the owner revokes the key

### KV-102b · «Open in the cabinet» next to payment deadlines
`feature · P3 · XS · TAX · agent · after KV-102a and the freeze` · [notes](docs/tasks/102-tax-debts.md)
- [ ] the address is a record with its source and day; on the deadlines screen and the card of the main screen; README.md

### KV-148k · Changes of article 150 from 2027
`docs · P2 · XS · TAX · agent · 2027-02-01 (ՀՕ-385-Ն) and 2027-06-01 (ՀՕ-391-Ն)`
- [ ] the text in force is read: part 1, 20 %, is the same; the source in `am.json` has the new day

### KV-36b · Publish the article, launch posts, paid places
`ops · P2 · S · BETA · owner`
- [ ] the article of KV-36a, once it is ready
- [ ] launch posts § 2 and § 3 of `posts.md` after card payment opens: hashtags and the «Структура» note first
- [ ] after the first reviews: additions to the guides ponaehali and haywiki are offered
- [ ] paid places are decided by the results of the beta

## Ideas

- **KV-164** · Send settlement documents to ՊԵԿ from the app: postponed by the owner on 2026-12-24. ՊԵԿ offers sign-in by password and
  a token in a cookie, for servers in Armenia only. Comes back when ՊԵԿ announces an integration or a way in from a browser;
  files stay the way until then. [Notes](docs/tasks/164-file-from-app.md)
- **KV-148l** · Letters for missing numbers (Ministry of Justice, ՊԵԿ, Armstat): not before line 0.3 of the plan (2026-12-04).
- **KV-179h** · A second secret over the password hash («перец»): the agent's proposal, the owner has not decided.
