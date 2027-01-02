# Kvartik: board

> **Freeze since 2026-12-24.** The bank is reviewing kvartik.com; its answer is expected about 2026-12-30 or in the first
> working days of January. Until it answers and the owner says «да», nothing that deploys goes to `main`: only commits with
> `[skip ci]`. Exceptions, each with the owner's «да»: the bank's remarks and a breakage on the site.

All open work as epics, most important first. How the board is kept: `.claude/rules/process/registry.md`. The way to 1.0: the
«Plan» in [README.md](README.md). Finished epics are deleted: their history is in [CHANGELOG.md](CHANGELOG.md) and git.

- **An epic** is one large finished part of the project: its goal, everything to do, and what counts as done. It fits one session, and
  a session takes one epic and does it whole. No small cards: a small thing is a line in the epic it belongs to.
- **Head:** `### KV-<id> · title`, then `type · priority · who · plan line`. **Types** `feature` `ux` `chore` `test` `docs`
  `security` `ops` `bug` · **priority** `P1` needed for 1.0, `P2` should be, `P3` later · **who** `agent`, or `owner` where it takes the
  owner's signature, accounts, secrets or voice.
- **Needs first** names what must happen before the session, so that the epic is not left half done. While it is not empty, the epic
  stands under *Waiting*.
- «задача 90» in older texts is KV-90, and KV-90a a piece of it. Numbers that moved into another epic on 2026-12-29: 102, 166, 167 → 78 ·
  145, 146 → 144 · 181 → 182 · 184 → 179 · 187 → 186 · 189, 190, 191 → 185. 36 and 193 (texts, reels, publishing) left the board on 2027-01-01: the
  owner does it apart ([docs/tasks/036-channels.md](docs/tasks/036-channels.md)). **Next free number: KV-198.**

## Calendar

- **2027-01-02**, 21:52 Yerevan: the weekly limit of Gemini renews: KV-186 can start
- **2027-01-04**, then every Monday: the report of the weekly check of the laws is read (skill `law-check`): KV-47, the by-laws of ՀՕ-545-Ն (due by 2027-03-22,
  [notes](docs/tasks/188-rules-2027.md)), moved working days of 2027 · the search reports: KV-194
- **2027-01-11** no answer of the bank yet — the owner decides about 0.0.311 without it: KV-90
- **2027-01-12** the last day for the answer of ՊԵԿ to Կ/62300-2026: KV-160, KV-165
- **2027-01-20** the return and the payment for Q4, the first premium of health insurance: KV-78, KV-90, KV-185 · the owner looks at the
  payroll form for December: KV-192
- **2027-01-25** the last day for the answer of ՊԵԿ to Կ/64904-2026: KV-185
- **2027-01-26**, then every month: the owner signs in to the VCR cabinet and looks for a new version of the offer; the letters of VCR since the
  last time are read too: fees, limits, the API: KV-179
- **2027-02-01** the last day for the rules of 2027 on the site (0.0.313), also when the bank is silent (the owner's decision, 2027-01-01); 0.0.311 and 0.0.312 go before them: KV-90, KV-182
- **2027-02-01** the day ՀՕ-385-Ն was to change article 150 of the Tax Code: on 2026-12-22 it was moved to 2029-01-01; the edition of that day is looked at all the same
- **2027-02-10** the application to ՊԵԿ about 2027 asks for the answer to its first question by this day, micro in 2027 after 24–50 million ֏ in 2026: KV-151
- **2027-02-15** no explanation of ՊԵԿ about the data of a card in a receipt — our own application is prepared: annex 11, 12(22), for a payment on a site, and a till that is
  silent for 36 hours: KV-179
- **2027-02-22** the last day of the application for micro-entrepreneurship in 2027, and until the release the site says 24 million ֏ instead of 50: KV-182
- **2027-04-01** receipts for payments without cash carry the data of the card slip, six exemptions from ՀԴՄ end: KV-179
- **2027-04-20** the return for Q1, the first by the rules of 2027: they are on the site before it: KV-182
- **2027-06-01** ՀՕ-391-Ն changes articles 150 and 267 of the Tax Code (managers of property, realtors): the part about 20 % is read again
- **2027-07-01** labour contracts are made, changed and ended only in the electronic system (Labour Code, 13(3)); running ones are entered by 2028-06-30: KV-192
- **2027-11-01** the guides turn to 2028: KV-185 is done before that day

## In progress

Nothing: the next session looks at *Calendar* and *Waiting* first.

## To do: can start now

Nothing.

## Waiting for the bank

### KV-90 · Release 0.0.311 with the new privacy policy
`chore · P1 · agent · plan 1.0`

**Goal.** The site says what the bank has checked, health insurance of 2027 is told by the law ՀՕ-500-Ն, and the freeze is over. The branch
`0.0.311` is built, checked and on GitHub: words of the landing and «Купить», the warning about a mistyped tax number, the line «this is a
test address» on previews, health insurance (KV-185). It ships together with the next edition of the policy (the owner's decision,
2026-12-26). Card payment and accounts do not open that day. Steps in full:
[docs/tasks/090-card-payments.md](docs/tasks/090-card-payments.md), «День выпуска 0.0.311».

**Needs first**
- the bank's answer: all remarks as a list, or «no remarks» (nothing in the mail on 2026-12-30, 11:30). No answer by 2027-01-11 — the owner decides
  separately: health insurance must be on the site before 2027-01-20
- the owner's «да» to release 0.0.311 with the policy

**To do**
- [ ] each remark of the bank is covered in `0.0.311` or in `C:\dev\kvartik-legal-next\` (its README says how); new words in three languages
      are shown to the owner before the release
- [ ] `main` merged into the branch once more, no rewriting of history; `after-yes.patch` applied, `vstavit-den.mjs` run: the day of the
      edition is the day of the push, Yerevan
- [ ] the words on health insurance name the news of ՊԵԿ of 2026-12-29 (<https://www.src.am/am/getNews/1939>): payers are ԱՁ with income in 2026, and the premium is due by the 20th of
      each month after the one in which they became payers. That gives 2027-02-20 as the first day; the news itself does not name it. The written answer is awaited, and paying by
      2027-01-20 is safer. The owner's decision of 2027-01-02: these words go into 0.0.311; the written answer comes before the release — it stands instead of them. The words in
      three languages, the place and the tests are ready in the [notes of KV-185](docs/tasks/185-health-insurance-2027.md), on top
- [ ] the note «Для проверки» still names the current VCR offer and DPA (2.2 and 1.1 of 2026-12-12, checked 2026-12-27); the servers of VCR in
      Germany are on the page already (the owner's «да», 2026-12-27; the Agency's list ԱՏՊԳ-001/26, item 9)
- [ ] the day and a line about the policy in CHANGELOG.md and `notes.json`; `security-server.md` and `features/site-buy.md`
- [ ] all ten checks; a look at 360 and 1280 px in three languages, the policy too; a measurement if files of `/app` changed
- [ ] the freeze note above is taken off in the release commit itself: while it stands, CI refuses to deploy; one push to `main`, CI green
      (about 25 minutes), only then the rest of the board with `[skip ci]`

**Done when**
- on the live site `/app/notes.json` is 0.0.311, `/api/order` answers `{"open":false}`, every page of the sitemap 200, links whole
- the policy has the new day in three languages, the old one is at `/privacy/2026-12-24/`, terms are of 2026-12-24
- `/health-insurance/` in three languages says «заплатите до 20.01.2027», names the other groups the state pays for and the news of ՊԵԿ, says «пока статус не
  записан, платите в срок» and has no section about the bill; `/calendar/ru.ics` says «заплатите до 20.01.2027» and «хотя бы за рабочий день до срока»
- no «Войти» and no test-address line on kvartik.com (it is on a preview); the bank's nine points are in place; the next run of the rates is
  green and leaves one `site` artifact, also when the rates are the same
- the policy folder is marked as applied; owner: the app on the phone updated and showed «What's new», the new policy opens on the phone, the
  bank is told what was corrected; the branch is deleted on the owner's word

**Only if it happens**
- the bank asks for a working button: the preview `/buy/`, by «Если банк попросит работающую кнопку» in the notes; the line about a test
  address before the release — only on the owner's separate word

### KV-182 · Release 0.0.312, the rules of 2027, dependencies, new rule numbers
`chore · P1 · agent · plan 1.0`

**Goal.** What the freeze held back is out: the branch `0.0.312` (companies and payroll by the answer of ՊԵԿ, done on 2026-12-29, checked again on 2026-12-30 with the words of 0.0.311 in it, hidden from
people until KV-192), the rules of 2027 (the branch `kv-188` on top of it, [notes](docs/tasks/188-rules-2027.md)), the dependencies of the last days and one numbering of the
rules in the whole repository. The rules go right after 0.0.312 as **0.0.313**, the dependencies as **0.0.314**, and the rules are on the site by **2027-02-01** even if the bank is silent
(the owner's decisions, 2027-01-01). Until then the site counts 2027 by the rules of 2026 — the threshold of micro 24 million ֏ instead of 50,
and services of micro-entrepreneurs deducted.

**Needs first**
- release 0.0.311 is on the site (KV-90)
- the owner's «да» to each release of its own: 0.0.312, 0.0.313, 0.0.314. The words of the rules of 2027 and the three readings of the law are accepted (2027-01-01), and so
  are `RegimeBans` and `TaxCarryKept`, each in both its places, and the corrected third sentence of «What's new» (2027-01-02). Waits for the owner's «да»: the words of the
  application marked after its deadline and the fourth point of «What's new», in the [notes](docs/tasks/188-rules-2027.md), on top

**To do**
- [ ] `main` merged into `0.0.312`, the day in CHANGELOG.md and `notes.json`; the ten checks again on the merged code; the format goes from 35 to 36, and
      the sample `v36` is in the branch
- [ ] the rules of 2027, version 0.0.313, right after it, on the site by 2027-02-01: `main` merged into `kv-188`, the number and the day, the lines of «Unreleased» in
      CHANGELOG.md, the note for `notes.json` in four points (in the notes of KV-188); the format goes from 36 to 37, the sample `v37` is in the branch; the ten checks; the
      branch is deleted on the owner's word. Since 2027-01-02 the branch has the cure of the bug with «Подано» too: the application for turnover tax after leaving micro is
      marked and corrected after its deadline, until the end of the next year (`deadlines::after_micro_passed`)
- [ ] dependencies, version 0.0.314, skill `update-deps`. Seen on 2026-12-29: `wasm-bindgen` 0.2.131 with `js-sys` and `web-sys` 0.3.108,
      `wasm-bindgen-futures` 0.4.81, `wasm-bindgen-test` 0.3.81, `uuid` 1.30.0; Trunk 0.22.3 is installed, the project says 0.22.2. Versions and
      sums in `ci.yml`, `Trunk.toml`, README.md. By 2027-01-01 — `wasm-bindgen` 0.2.132, `js-sys` and `web-sys` 0.3.109, `uuid` 1.30.1. An update is a version of
      its own, after the rules of 2027. `wrangler` in `tools/deploy` goes with them, 4.149.0 → 4.177.0: on 2027-01-01 `npm audit` names three high and two moderate
      findings in what it brings (`undici`, `ws`, `miniflare`, `semver`); it runs only in CI and on the machine, the site has none of it
- [ ] about 870 lines of `crates/`, `tools/`, `.github/` and `docs/` still say «Правило N» by the old numbering: `rule N` by a script (the map is in
      CLAUDE.md); the diff touches comments and messages only, line counts are the same
- [ ] references to `features/deploy.md`, `site.md`, `storage.md`, `tax.md` name the file where the section lives now

**Done when**
- all versions are on the site, CI is green, a measurement stands next to 0.0.311; the profile on the live site says 50 million ֏ for 2027, and who left micro in 2026 and applied in
  time can mark the day on the deadlines screen
- a test keeps the old numbers out, and the map is gone from CLAUDE.md

## Waiting for the owner

### KV-179 · Launch: card payment and the buyer's account
`feature · P1 · agent · plan 1.0`

**Goal.** A key is bought on kvartik.com by card, and the receipt reaches ՊԵԿ. One launch for the payment and the account: by the answer of ՊԵԿ
of 2026-12-21 there is no card payment without an account. All of it is built and switched off. It comes after the releases of KV-90 and KV-182 and the
rules of 2027, and it is the day the beta ends (the owner's decision, 2027-01-01). Steps in full:
[docs/tasks/179-buyer-account.md](docs/tasks/179-buyer-account.md), «Запуск — шаги человека»,
[docs/tasks/090-card-payments.md](docs/tasks/090-card-payments.md); the site and the Worker must never go below 0.0.308.

**Needs first** — the owner, in this order; the first three can be done now:
- a department with the tax regime `turnover_tax` and at least one cashier in the VCR cabinet: without either there is no receipt. The till
  «Kvartik» is active since 2026-12-09, do not create it again
- Cloudflare Workers Paid (5 $ a month, a daily mail quota of at least 400): without it the password hash does not fit into 10 ms, and letters
  reach only the addresses of the Cloudflare account itself. Then a new token
  with one right, Account · Email Sending · Edit, for this account only; `EMAIL_ACCOUNT` and `EMAIL_TOKEN`, type Secret, in Pages `kvartik`
  (Production) and in the Worker `kvartik-orders`, none of them in Preview
- Leaked credentials detection and the Managed Transform «Add Leaked Credentials Checks Header» are on; the one free rate-limiting rule covers
  `/api/order` and `/api/account/`: path only, 10 s. Each other project in the account gets a token for «Specified Workers», its own Worker,
  Editor, no D1 and no Pages; only then the old wide tokens are deleted
- the bank's final approval, with the production address of the gateway in writing; then `LICENSE_KEY`, `VCR_KEY`, `EPG_USER`, `EPG_PASSWORD` in
  Pages Production, previews keep the test values. The key of the production till is issued only now, for the longest term, its last day in the
  calendar; the till prints the site `kvartik.com` and the address as on the site

**To do**
- [ ] agent: `LIVE_GATEWAYS` and the production `EPG_URL` in one version, the same address in both `wrangler.toml`; the words approved on
      2026-12-25: `BuyCardSoon`, `BuyHow`, `LicenseMoveKey`, `BuyDescription`; no `BuyTransferWorks`; README.md, the plan row 1.0 and the
      comments that say «closed». The transfer stays as the second way
- [ ] the data of the card slip in the receipt (decision N 1976-Ն, annex 11, 12(22), from 2027-04-01): we wait for the explanation of ՊԵԿ and for fields in the API of VCR. On
      2027-01-02 VCR answered that it has none and no date, and that it is not clear whether the item is about a payment on a site ([notes of KV-90](docs/tasks/090-card-payments.md), on
      top). Until then the server, the database of orders and the policy stay as they are (the owner's decision, 2027-01-02)
- [ ] agent, before the first real sale: which of the data VCR advises to keep — number and date of the operation, the masked card, the terminal, the code of the authorisation —
      does `getOrderStatusExtended.do` return on the test gateway, and can they be asked for later by `bank_id`, which the server keeps. Then a proposal to the owner: what to
      keep, for how long, and in which words of the policy
- [ ] owner, on the day of the launch, before the version that opens the payment: the first real receipt, a small sale and its refund at once. Where to make it and what to check —
      the [notes](docs/tasks/179-buyer-account.md), «Запуск — шаги человека», step 12. No real receipt before that day (the owner's decision, 2027-01-02)
- [ ] owner: secret `ACCOUNTS` = `on` in Production, and right after it «Re-run all jobs» of the last CI run on `main`, not «Retry deployment»:
      until then the rates do not deploy; the same payment secrets go to the Worker `kvartik-orders` only after it is deployed with the
      production address
- [ ] owner: the ready section about buying (notes of KV-179) is in the PDF for customers
- [ ] agent, on the day of the launch: KV-33 is deleted and line 0.3 of the plan is closed in README.md with that day

**Done when**
- «Войти» and `/account/` are there in three languages; with a real mailbox: register, letter, sign in, «Забыли пароль?», delete; SPF, DKIM and
  DMARC pass; letters land in the inbox of Gmail and Mail.ru without a filter; the password `password123` is refused as leaked
- the first real sale: paid on kvartik.com, the key opened the app, the receipt is at ՊԵԿ. From this day suspicious operations are looked
  through daily, receipts kept a year (rules of the bank)

**Only if it happens**
- letters go to spam: the owner decides about mail routing for kvartik.com — an address there would be against the decision of 2026-11-09;
  Postmaster Tools may be added without it
- the Ministry of Economy (№ 2460614, no answer by 2026-12-30) names another receipt code: `RECEIPT.code`, and `RECEIPT.version` + 1, after asking
  the owner
- VCR writes that the numbers of receipts change or that the till needs a new certificate (ՊԵԿ decides, the answer of 2027-01-02): the server keeps neither number, and a
  certificate is the owner's step in the cabinets of ՊԵԿ and VCR
- VCR asks to accept a new version of the offer at sign-in (2.2 is accepted, by 2026-12-26): its number and day are written here first, the agent
  reads what changed; not accepted in 60 days, it may end the agreement with 30 days' notice, and there would be no receipts
- a second secret over the password hash («перец»): the agent's proposal, the owner has not decided

### KV-33 · The beta closes on the day card payment opens
`ops · P1 · agent · plan 0.3`

**Goal.** The owner's decision of 2027-01-01: the beta ends together with the launch. The order: the bank answers that all is well → what is ready is
released (0.0.311 with the policy, 0.0.312, the rules of 2027) → card payment opens. On that day line 0.3 of the plan is closed, without the sign
«10 people closed a quarter». Nobody is invited any more: no letters to accountants, no watching, no survey. Keys for a year given in the beta work to
their last day; after the launch there are no new free keys for a year, and the trial key for everyone stays. Notes: [docs/tasks/033-beta.md](docs/tasks/033-beta.md).

**Needs first**
- the day card payment opens (KV-179)

**To do**
- [ ] nothing before that day; on it KV-179 deletes this epic and closes the line

**Done when**
- line 0.3 in README.md is closed with the day of the launch

### KV-192 · Open companies and payroll to people
`feature · P1 · agent · plan 1.2`

**Goal.** An accountant keeps companies next to entrepreneurs, and an entrepreneur with employees sees their pay and deadlines: line 1.2 of the plan
is open. The first request from outside came on 2026-12-27. Notes: [docs/tasks/148-legal-forms.md](docs/tasks/148-legal-forms.md), «ЭТАПЫ», 6.

**Needs first**
- release 0.0.312 is on the site (KV-182)
- owner: how many «Pro» seats a company takes, and at what price
- owner: the payroll form in the cabinet once more, before 2027-01-20 — does the return for December have the columns [1.5.1], [1.14.2], [3.7]; in
  December it still had the old form 189
- the answer of ՊԵԿ to the application about five places of the law on health insurance ([the text](docs/letters/2026-12-30-pek-ashkhatoghi-vchar.hy.md)), sent
  on 2026-12-30 at 17:04; no registration number yet. The owner's decision of 2026-12-30: all five stay as the app has taken them until ՊԵԿ says otherwise
- owner: the words of the payroll screens, looked at apart from the letter

**To do**
- [ ] the five places by the answer of ՊԵԿ, when it differs from what the app has taken: `payroll_health` of `am.json` and `tax/payroll.rs`. The leaflet of ՊԵԿ of 2026-12-29 agrees
      with two of them ([notes](docs/tasks/148-legal-forms.md), on top)
- [ ] a company's application for the first year without a link, after its deadline: the calm words and the empty day that the same row of an ԱՁ has since KV-182
- [ ] `EmployeeHiredHint` («подайте в системе ՊԵԿ заявку о регистрации нового работника») fits an electronic labour contract too: there the system fills the
      application in, and the employer adds what is missing and hands it in (N 410-Ն, 9 and 10; the notes of 2026-12-30)
- [ ] «Профиль ИП», «ИП в программе», «Добавить ИП», `LlcAccounting`, `AnnualOrganization`, `CalendarSubscribeHint` («сроки всех ИП») fit a
      company; all words of companies and payroll go to the owner on shots, in three languages
- [ ] after the owner's «да»: `PAYROLL_OPEN` and `LLC_OPEN`, the hiding test goes; the format is raised if the fields of an employee changed since the
      last raise
- [ ] landing, calculator and /accountants/ speak to entrepreneurs and companies and no longer say there is no payroll; README.md, the plan row 1.2
- [ ] letters for missing numbers (Ministry of Justice, ՊԵԿ, Armstat): not before the launch, KV-179 (the owner's decision, 2027-01-01)

**Done when**
- a look at every screen that names the form, 360 and 1280 px, three languages, both themes; all ten checks; on the site, CI green

### KV-78 · Guides from real life: filing, paying, the settlement document
`docs · P1 · agent · plan 1.0`

**Goal.** The guides show what really happens in the cabinet and in the bank instead of «не проверено»: the owner files and pays for Q4, the agent
puts it all into the guides in one session. Notes: [filing](docs/tasks/078-form-286.md), [banks](docs/tasks/166-bank-steps.md),
[the settlement document](docs/tasks/167-settlement-shots.md), [debts](docs/tasks/102-tax-debts.md).

**Needs first** — the owner, by 2027-01-20 where it is the filing:
- the return for Q4 is filed with the file of Kvartik: the answer to «Գրանցել» word for word, shots of register, sign and send, the minutes it took
- Fastbank's last screens of the payment for Q4; shots of the owner's other banks, Armenian interface — only banks where the owner has an account
  (the owner's decision, 2026-12-16)
- the first real settlement document of a service is uploaded (a sale by card with an electronic receipt does not need one): e-invoicing opens
  under the owner's user, every screen is shot — sign-in, «Սևագրեր», upload, draft, signature, issued
- where the cabinet shows debts: the paying guide names «Հարկային պարտավորություններ» → «ԱՀՔ (01.01.2025-ից հետո)», earlier the page was not found;
  the address of the page is copied, or the hotline 08000 1008 is asked, with the day

**To do**
- [ ] «не проверено (задача 78)» in `format/form286.rs` is replaced by what happened; shots and minutes in `/file-turnover/`
- [ ] every bank by shots of its real app, with their day; `GuidePayBankLater` goes
- [ ] `/settlement-document/`: images by `tools/cabinet.py`, steps 3–5 rewritten; did the draft need corrections — in `features/documents.md`
- [ ] «Open in the cabinet» next to payment deadlines, on the deadlines screen and the card of the main screen: the address is a record with its source
      and day
- [ ] README.md, row 1.0

**Done when**
- personal data are covered on every shot; the owner has approved the words; on the site, CI green

### KV-112 · The AI assistant answers right
`test · P2 · agent`

**Goal.** How the models answer questions of an entrepreneur in Armenia is checked, not assumed. The run of 2026-11-20 lay in
`target/look/task-112/`, and that folder is gone. [Notes](docs/tasks/112-assistant-questions.md)

**Needs first**
- the owner's key in `C:\tmp\k112\ai.txt`, with a spending limit

**To do**
- [ ] a set of questions with the expected answer and its source, kept in the repository, sent with the window's own request code
- [ ] every answer marked right, wrong or with an invented article; the instruction and the default models corrected
- [ ] the file is deleted, the owner revokes the key

**Done when**
- the share of right answers by model is in the notes, and no answer invents an article after the correction, or the notes say which do

### KV-183 · Kvartik in the Microsoft Store
`feature · P3 · agent`

**Goal.** One more place to be found (rule 18): a package of the same web app, the same address and data. The desktop version stays out of the plan
(2026-11-17).

**Needs first**
- the owner's «да» or «нет», with the day; the owner has a Store account with a published app

**To do**
- [ ] the package, the listing in three languages with shots, the age rating, the check of offline work and updates in the installed app
- [ ] the owner sends it for review

**Done when**
- the app is installed from the Store and opens the same data as the browser

## Waiting for the first real sale (KV-179)

### KV-142 · Pay for a key with Idram
`feature · P2 · agent`

**Goal.** A second way to pay on «Купить» for those without a card. [Notes](docs/tasks/142-idram.md)

**Needs first**
- owner: the bank's documentation, test access, fee and way of confirming (not to be asked before cards work)

**To do**
- [ ] Idram as the second way of the same order: same database, key and receipt, confirmation by the server
- [ ] the logo and words on «Купить», the policy compared with who gets the data

**Done when**
- a test payment gives a key and a receipt; the words and the policy have the owner's «да»; on the site, CI green

### KV-144 · Keys: a month, more seats, no copying
`feature · P2 · agent`

**Goal.** A buyer takes a key for a month, adds seats of «Pro» without a letter to the seller, and does not copy the key by hand. Notes:
[a month](docs/tasks/144-monthly-plan.md), [seats](docs/tasks/145-pro-seats.md), [no copying](docs/tasks/146-key-without-copying.md).

**Needs first**
- owner: the formula of the extra payment for seats, proposed by the agent (a price); whether the app asks at start about the key of an order

**To do**
- [ ] a key for a month in the core, the server and `kvartik-keygen`: same format, same count of the term; prices 2,400 and 12,000 ֏ on «Купить», the
      landing and in search descriptions; the reminder to renew speaks only in the last seven days of such a key
- [ ] an order with the current key, a new key for all seats to the same last day, two orders at once give one key
- [ ] «Продлить» opens «Купить» with the key, tax number and plan filled in; the licence screen offers the key of an order paid in this browser

**Done when**
- each of the three is bought on a preview with a test card, the key opens the app; on the site, CI green

### KV-143 · Refund through the bank's API
`feature · P3 · agent`

**Goal.** Money goes back with a refund receipt without the bank's cabinet and by one button of the seller.
[Notes](docs/tasks/143-refunds-by-api.md)

**Needs first**
- several real payments, and the bank's word about the refund API

**To do**
- [ ] the legal term of a refund receipt is found in the law
- [ ] `reverse.do` and `refund.do`, one refund at a time, the receipt with its own idempotency key, `key_until` cleared

**Done when**
- a refund on the test gateway and the test till passes whole and in part, and twice in a row gives one refund

## Waiting for an answer of ՊԵԿ

### KV-185 · Health insurance of an entrepreneur: the answer of ՊԵԿ and the year 2028
`feature · P1 · agent`

**Goal.** The first premium of 2027 has one day instead of two readings, and the guides do not break when they turn to 2028. The law ՀՕ-459-Ն can be read
two ways; the words of 0.0.311 do not wait for the answer, and neither the site nor the app mentions the application.
[Notes](docs/tasks/185-health-insurance-2027.md)

**Needs first**
- the answer to the application Կ/64904-2026, sent on 2026-12-29 ([text, five questions](docs/letters/2026-12-28-pek-aroghj-vchar.hy.md)): by 2027-01-25, so
  maybe after the day of the first premium, 2027-01-20. No answer by 2027-10-01 — the epic is done without it

**To do**
- [ ] by the answer: `GuideHealthAnswer`, `GuideHealthReading`, `DeadlineSafe*`, `CalendarSafeAbout`, and `deadlines::safe` when a day changes; the paragraph about the news of ՊԵԿ
      (`GuideHealthSrcNews`, put in by KV-90) goes away
- [ ] an entrepreneur who stopped before 2027-01-01 and resumed later: the first premium has two dates for them too, the app names one. The leaflet of ՊԵԿ of 2026-12-29 (example 6:
      stopped on 2026-10-01, resumes on 2027-05-05) says «from June», as the app counts; by 20 June or by 20 July it does not say ([notes](docs/tasks/185-health-insurance-2027.md), on top)
- [ ] `/deadlines/` and `/health-insurance/` for a year without a first premium: from 2027-11-01 the first would still advise «первый — до 20.01.2027»,
      the second would lose its answer (`deadlines::safe` exists for the first year only; the tests with numbers written by hand turn red)
- [ ] from 2028-01-01 the state pays for two more groups (45(1)(7) «ա»), and by 46(5) the law covers a disability without the new assessment only
      until that day: the yearly screen by what the law says then

**Done when**
- both pages looked at with the days 2027-11-01 and 2028-01-01; the answer is in the letters and a source of the record; on the site, CI green

### KV-165 · The 10 % rate for R&D employees
`feature · P2 · agent · plan 1.2`

**Goal.** Income tax of an employee in R&D is counted by the rate of article 150, part 1.1. [Notes](docs/tasks/165-rnd-rate.md)

**Needs first**
- the answer of ՊԵԿ to Կ/62300-2026, question 3, by 2027-01-12

**To do**
- [ ] the government decrees on what counts as such work and on the list of professions: found on arlis, quoted with number, article and day in the notes
- [ ] a field «R&D: yes / no» of the employee (a raise of the format), the rate as data with its source; without an answer 20 % and «сверьте с
      бухгалтером»; the monthly return shows it

**Done when**
- cases counted by hand are green, a backup of the version before opens; words approved with those of KV-192

### KV-160 · Residual value of fixed assets when leaving for the general regime
`feature · P2 · agent`

**Goal.** An entrepreneur who leaves turnover tax knows what the assets are worth on that day (Tax Code, article 264, part 2). Only for that move, not
for companies (the owner's decision, 2026-12-16). [Notes](docs/tasks/160-depreciation.md)

**Needs first**
- the answer of ՊԵԿ to Կ/62300-2026, questions 1 and 2, by 2027-01-12, and of the accountant (asked 2026-12-16): what a fixed asset is, periods,
  proof of the cost

**To do**
- [ ] the record of an asset (`KINDS`, format) and its value on the day of the move
- [ ] where it is shown, with the words that it does not lower turnover tax; README.md

**Done when**
- cases counted by hand are green, a backup of the version before opens, the owner has approved the words

## Waiting for a day or an event

### KV-186 · Gemini can take over
`test · P2 · agent`

**Goal.** If the subscription of Claude stops, the work and the weekly check of the laws go on. All steps:
[docs/gemini-backup.ru.md](docs/gemini-backup.ru.md). `C:\dev\kvartik` is open in the Antigravity app since 2026-12-29, no «Restricted Mode» notice: the bans of
the hooks work there.

**Needs first**
- 2027-01-02 21:52 Yerevan: the trial of 2026-12-28 (Antigravity CLI 1.6.4) stopped at the first request, the limit was used up

**To do**
- [ ] one run in Antigravity, outside this folder, by the skill of the commit `c88a86e` (raw.githubusercontent.com), the model named; what it found and
      missed against the report of the routine of 2026-12-28; sites that did not open. Nothing is added to the list and to check 4 before it: the
      question is whether Gemini finds by itself what changed
- [ ] after it the list and check 4 of `law-check` are brought up to date by the notes of KV-185 (in the branch 0.0.311 the act 235730 is in the list
      already: its test asks for it; in `kv-188` the editions of 2027, the draft 10825 as a law and check 6 are done)
- [ ] owner: the task of the routine of Claude Code is replaced by one line — read the skill `law-check` from `main` and do what it says; until then it
      stays without the four edits by hand (the owner's decision, 2026-12-28)
- [ ] only when Claude stops: the schedule of Gemini is made, tried with «Run Now» and switched on; when Claude is back — off again

**Done when**
- the comparison of the two reports is in `docs/gemini-backup.ru.md`, and the routine reads the skill from `main`

### KV-194 · Fresh numbers of the market and the search
`docs · P2 · agent · plan 1.0`

**Goal.** Decisions about channels and prices stand on today's numbers: [docs/research/market.md](docs/research/market.md).

**Needs first**
- 2027-01-04; the owner sends shots of the reports of Google, Bing and Yandex (on 2026-12-28 there were none, and the connector of Cloudflare asked
  for a new sign-in)

**To do**
- [ ] new numbers next to those of 2026-12-07, what grew and what did not
- [ ] the two-year forecast without Georgia, a country the plan has dropped: from the checked numbers of the market, with the way it is counted

**Done when**
- both are in `market.md` with their day, and each conclusion that changes the plan is a proposal to the owner in the report

### KV-120 · Reviews on the landing
`feature · P2 · agent · plan 1.0`

**Goal.** Words of real people convince more than shots; nothing is invented (the owner, 2026-11-23). [Notes](docs/tasks/120-reviews.md)

**Needs first**
- owner: real words with consent to publish, from people who use the app and buyers (the owner's decision, 2027-01-01); initials by default, a name by
  separate consent

**To do**
- [ ] cards between «Где ваши данные» and the prices, texts as a file, no stars in JSON-LD

**Done when**
- a look at 360 and 1280 px in three languages; on the site, CI green

### KV-47 · Turnover of 60 days for a residence permit
`feature · P2 · agent`

**Goal.** An entrepreneur sees whether the turnover is enough for a residence permit. [Notes](docs/tasks/047-residence-turnover.md)

**Needs first**
- the decree (e-draft 10700) is adopted; nothing before it (the owner's decision, 2026-11-04). On 2026-12-28 «not yet»
- owner: a counter, or words only

**To do**
- [ ] the decree is read on arlis: what counts, which days, which rate
- [ ] turnover and what is missing to 1 million ֏, the filing day not counted; the rule of 180 days explained

**Done when**
- the record of the rule has its source, cases counted by hand are green; on the site, CI green

### KV-151 · Micro-entrepreneurs: four questions to ՊԵԿ
`feature · P2 · agent`

**Goal.** Micro-entrepreneurs and those who came back from it read no «сверьте» where ՊԵԿ can answer. The threshold of 50 million ֏ and the rest of the law of 2027 are
done in the branch `kv-188` (KV-182). Notes: [questions 22–24](docs/tasks/151-micro-threshold.md), [the law of 2027](docs/tasks/188-rules-2027.md).

**Needs first**
- the answer of ՊԵԿ to the application ([text](docs/letters/2027-01-01-pek-mikro-2027.hy.md), [translation](docs/letters/2027-01-01-pek-mikro-2027.ru.md)), signed and sent on 2027-01-01 at
  22:09; no registration number yet. The first question is about the application for 2027, due on 2027-02-22: its answer is asked for by 2027-02-10

**To do**
- [ ] question 1, micro in 2027 after 24–50 million ֏ in 2026: the app says «yes, 50 million» (the owner's decision, 2027-01-01). The answer is «no» — last year's turnover is compared with
      the threshold of its own year, and the site says so at once: people file by 2027-02-22
- [ ] question 2, an old carry of who came back to turnover tax in 2026: the sum stays and the app says «сверьте» (the owner's decision, 2027-01-01). By the answer either the
      carry ends with Q1 2027 or the words go: `TaxCarryKept`, `TaxCarryThroughMicro`, `TaxCarryOnlyAfterMicro`
- [ ] questions 3 and 4, the day of rent and interest (23) and the base of stamp duty (24): the answer takes the place of «сверьте» in `TaxMicroRent` and the words on stamp duty

**Done when**
- cases counted by hand are green; on the site, CI green

## Ideas

- **KV-164** · Send settlement documents to ՊԵԿ from the app: postponed by the owner on 2026-12-24. ՊԵԿ offers sign-in by password and
  a token in a cookie, for servers in Armenia only. Comes back when ՊԵԿ announces an integration or a way in from a browser;
  files stay the way until then. [Notes](docs/tasks/164-file-from-app.md)
- **KV-196** · The line under the tax of a quarter names the deduction too. Since 0.0.47 a quarter of one kind of activity says «доход 5 000 000 ֏ × 10 %»
  (`Subtitle::One`), also when expenses or a carry lowered the tax to 225 000 ֏: the two do not agree, and the reason is only in «Как посчитали». New words in
  three languages are the owner's
- **KV-197** · Name every quarter a late mark brings to life. Marked in January 2027 that the application was filed on time in August, an entrepreneur gets the tax of Q3 2026 too, whose
  return was due on 2026-10-20, and only the tax screen shows it: the main screen and the reminders speak of the last quarter alone, as always. New words are the owner's
