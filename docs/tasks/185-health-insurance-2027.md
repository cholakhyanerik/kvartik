# KV-185. Health insurance of an ИП by the law ՀՕ-500-Ն

> Notes of the card KV-185 ([TASKS.md](../../TASKS.md)): the law, its readings, the words «было → стало», the places and the tests.
> New notes go on top, in English, with a date.

**2027-01-02.** The owner's decision: the words about the news (below, 2027-01-01) go into 0.0.311; the written answer of ՊԵԿ comes before the release — it stands instead of them.

**The leaflet of ՊԵԿ, «Իրազեկման թերթիկ»** — the link «այստեղ» at the end of the news 1939
([docx](https://www.src.am/storage/File_Link_Uploade/%D4%BB%D6%80%D5%A1%D5%A6%D5%A5%D5%AF%D5%B4%D5%A1%D5%B6%20%D5%A9%D5%A5%D6%80%D5%A9%D5%AB%D5%AF_6b339e563408e.docx), 25,035 bytes, sha256
`8e7109c4…6a0c`, saved by ՊԵԿ on 2026-12-29; read in full on 2027-01-02). It explains the law and is neither the law nor the written answer: a source next to the news, not above it.
Section III is about ԱՁ and notaries:
- **who:** «2027 թվականի հունվարի 1-ից ապահովագրավճար վճարողներ են համարվում … ովքեր 2026 թվականին ունեցել են համախառն եկամուտ (իրացման շրջանառություն)» — the declared turnover
  counts, as in the news;
- **stopped on 2027-01-01** (an application about it was handed in): pays «գործունեությունը վերսկսելու (… հայտարարության մեջ նշված) օրվան հաջորդող ամսվանից սկսած» — and the day is the one
  named in the application about the resumption;
- **when:** the same words as in the news, «մինչև ապահովագրավճար վճարողի կարգավիճակ ստանալու ամսվան հաջորդող յուրաքանչյուր ամսվա 20-ը». **The first day of payment of an ԱՁ is not named.**
- **example 5:** 1,000,000 ֏ in 2025, not a payer in 2026; 1,500,000 ֏ in 2026 — a payer in 2027, 10,800 ֏ a month «մինչև յուրաքանչյուր ամսվա 20-ը». No threshold, and again no first day;
- **example 6:** not a payer in 2026, 4,000,000 ֏ in 2026, stopped on 2026-10-01, resumes on 2027-05-05: premiums «հաշվարկվելու են և վճարվելու գործունեությունը վերսկսելու ամսվան հաջորդող
  ամսվանից՝ հունիսից» — counted and paid from June. This is the line of KV-185 about those who stopped before 2027: the first month is June, and the app counts it so. Whether the money for
  June is due by 20 June or, as the app names it, by 20 July, the leaflet does not say: for them too there are two days until the answer.

Nothing changes in the words of 0.0.311: «заплатите до 20.01.2027» is the safe day under every reading.

**2027-01-01, later: the words about the news of ՊԵԿ, for the release day of 0.0.311** (the owner's decision of the same day; KV-90 puts them in, the branch `0.0.311` is not
touched before). A new key, `GuideHealthSrcNews`: a paragraph of its own right under `GuideHealthReading`, so on `/health-insurance/` and under the table of `/deadlines/`.

- ru: «ՊԵԿ в новости от 29.12.2026 (src.am/am/getNews/1939) пишет: с 01.01.2027 взнос платят ИП, у которых был доход в 2026 году, — до 20-го числа каждого месяца после того, в
  котором они стали плательщиками. По этому правилу первый раз — до 20.02.2027. Но это новость, а письменного ответа на свой запрос автор программы ещё ждёт. Пока ответа нет, безопаснее
  заплатить до 20.01.2027.»
- hy: «ՊԵԿ-ը 29.12.2026-ի նորության մեջ (src.am/am/getNews/1939) գրում է. 01.01.2027-ից ապահովագրավճար վճարում են 2026 թվականին եկամուտ ունեցած ԱՁ-ները՝ մինչև վճարողի կարգավիճակ
  ստանալու ամսվան հաջորդող յուրաքանչյուր ամսվա 20-ը։ Այս կանոնով առաջին անգամ՝ մինչև 20.02.2027։ Բայց սա ՊԵԿ-ի կայքի նորություն է, իսկ իր հարցման գրավոր պատասխանին ծրագրի հեղինակը
  դեռ սպասում է։ Քանի դեռ պատասխանը չկա, ավելի ապահով է վճարել մինչև 20.01.2027։»
- en: “In a news item of Dec 29, 2026 (src.am/am/getNews/1939), the SRC writes that from Jan 1, 2027, the premium is paid by IEs who had income in 2026, by the 20th of each month after the
  month in which they became payers. By that rule, the first time is by Feb 20, 2027. But this is only a news item, and the program's author is still waiting for a written reply to their
  request. Until the reply comes, it is safer to pay by Jan 20, 2027.”

| What | How |
|---|---|
| parameters, in this order | the start of the record (`rule.starts`), the year of the income (`health_income_year`), the day of the month (`i18n::month_day`), the first day by 14(4) and the safe day (`deadlines::first_days`, as `GuideHealthReading` takes them) |
| the code | `landing::health_reading` gives the second paragraph too; `src.am/am/getNews/1939` is a link to <https://www.src.am/am/getNews/1939> |
| the tests | the two places that hold `GuideHealthReading` in `landing.rs` (the health guide and the table of deadlines) get the paragraph after it; a new one: the news is named with its day and both days of payment, in three languages |
| what does not change | the app, the reminders and the calendar: they already name both days and advise the earlier one; `GuideHealthNoIncome` stands on the same page and says what the law says |

- The news does **not** write «20.02.2027» itself: it gives the rule («…վճարողի կարգավիճակ ստանալու ամսվան հաջորդող յուրաքանչյուր ամսվա 20-ն»), and for a payer since 1 January that is 20 February.
  So that day stands in a sentence of its own, «по этому правилу», and not among the words of ՊԵԿ.
- «ԱՁ who had income in 2026» are the words of the news; the law speaks of those who **declared** it (45(1)(6) «բ»), and the news adds that the declared turnover is what counts.
- The written answer comes first (Կ/64904-2026, by 2027-01-25) — these words are not put in: the answer takes their place (KV-185). It comes after the release — the paragraph goes away with it.
- The release is after 2027-01-20 — the last sentence goes away, together with the first-premium advice of `GuideHealthAnswer`.

**2027-01-01.** ՊԵԿ has registered the application of 2026-12-29: Կ/64904-2026, the answer by 2027-01-25.

**ՊԵԿ has written about the same thing in its news of 2026-12-29** (<https://www.src.am/am/getNews/1939>, read on 2027-01-01). About an ИП:
- «2027 թվականի հունվարի 1-ից ապահովագրավճար վճարողներ են համարվում ՀՀ-ում հաշվառված անհատ ձեռնարկատերերը և նոտարները, ովքեր 2026 թվականին ունեցել են եկամուտ» —
  question 2: without income in 2026 there is no premium;
- «…վճարում են ինքնուրույն՝ մինչև ապահովագրավճար վճարողի կարգավիճակ ստանալու ամսվան հաջորդող յուրաքանչյուր ամսվա 20-ն» — question 1: the first premium of a payer since
  January would be due on 2027-02-20;
- stopped on 2027-01-01 — pays from the month after the one of the resumption: question 5 in part.

It is news, not the text of the law and not the written answer, so nothing changes: «заплатите до 20.01.2027» of 0.0.311 is the safe day under both readings. When the
answer says the same, the words and `deadlines::safe` change by the list of the epic.

**2026-12-30, KV-195: four corrections of the words are in the branch `0.0.311` and carried into `0.0.312`, not released.** The owner's decisions of
2026-12-29, evening:

1. «Пока статус не записан, платите в срок…» is added to the guide (`GuideHealthStateOthers`, its end) and to the yearly screen under the monthly premium
   (`AnnualHealthOtherGroups`, its end).
2. The line about the groups stands under the yearly rate of 2026 too (129,600 ֏ in one sum), for a citizen, with the words about a refund:
   `AnnualHealthYearOtherGroups`. A refund is not promised: a parent is registered on an application, and the law does not say in so many words whether
   the money for the time before it comes back. No premium for 2026 — no line.
3. On the last day the reminder does not advise «за рабочий день», it says «заплатите сегодня» (`DeadlinesPayPremiumToday`, `deadlines::premium_remind`): on the
   day the reminder counts to and on the days off right before it. The calendars and the line under the list do not know the day and stay.
4. Shots for the owner are kept outside `target/` (rule 10).

**The edition of 2026 says the same** (arlis 230432, in force until 2027-01-01; read on 2026-12-30 in the downloaded text next to 235730):

- 11(3) is word for word the same; in 11(2) only items 14 and 15 differ;
- 45(1)(2): the groups of items 1–5 and 8–10 — since 2026-01-01;
- 46(16) speaks of a refund directly: «…3-10-րդ կետերով սահմանված բնակչության խմբերում ընդգրկված անձանց համար վճարված ապահովագրավճարը ենթակա է վերադարձման՝
  վճարման մասին հարկային մարմնի կողմից Հիմնադրամին տեղեկություն հայտնելուց հետո՝ հինգ աշխատանքային օրվա ընթացքում, այդ անձանց կողմից Հիմնադրամին մեկ անգամ
  ներկայացված էլեկտրոնային դիմումի համաձայն». In the new edition the term is 30 days, and the word «անձանց համար» is gone;
- 12(1)(2): a parent of item 8 is entered on their own application in this edition too; 12(4) is the same.

Both records of `am.json` were compared again on 2026-12-30 and got the articles of the new words; no number changed, the version of the rules stays 2026.16.

**One Armenian word order differs from the owner's text:** «Հիմնադրամին ներկայացրած նրա դիմումի հիման վրա» → «Հիմնադրամին նրա ներկայացրած դիմումի հիման վրա»: whoever
does it stands before the participle, as in the law («Հիմնադրամ վերջիններիս ներկայացրած դիմումի հիման վրա»).

**How a parent applies is not published** (looked for on 2026-12-30): the law says only «an application to the Fund»; the order of the register (N 25-Ն of
2026-01-08, arlis 231551) has no clause about a person's application, and uhif.am has no form for it — only the one for a refund
(<https://www.uhif.am/am/refund>). Whether «ԵսԵմ» is needed is not said anywhere. The words name the Fund and nothing more; its phone is 8866. The Fund also
answers on its page that a disabled employee's premium is withheld in 2026 and returned once the data come.

**2026-12-29, KV-191: the working day and the other groups are in the branch `0.0.311`, not released.** The owner's decisions of the same day:

- the advice to pay ahead goes into the reminder and the calendar too, but «за рабочий день», as with the taxes: 20.09.2027 and 20.12.2027 are Mondays,
  and «за день» would be a Sunday;
- the others for whom the state pays are named in words, in 0.0.311; no question in the profile, no sum changes;
- the application to ՊԵԿ is sent (KV-189); the answer comes after 2027-01-20, the words do not wait for it, and the site and the app do not mention it.

**What the law says about the other groups** (arlis 235730, read by the main agent and on its own by `law-researcher`; a tax review after that):

| Point | Norm | Said directly or concluded |
|---|---|---|
| groups 11(2)(3)–(5), (8)–(10) — since 2026-01-01 | 45(1)(2) | directly |
| groups 11(2)(6), (7) — from 2028-01-01 | 45(1)(7) «ա» | directly |
| an ИП (item 12) who is also in items 1–10 gets the more favourable norms | 11(3): «11-15-րդ … 1-10-րդ» | directly; that this means «does not pay» is a conclusion |
| the status of a payer ends on the last day of the month in which the new status is **recorded in the register** | 12(4) | directly |
| the state pays for those who have the status of a non-payer in the register | 14(2), 12(2) | directly |
| ՊԵԿ gets the data about non-payers of item 12 too | 15(14)(1) | directly: so an ИП can be a non-payer |
| money paid comes back on one application to the Fund | 46(16), items 3–10 | the edition before 2027-01-03 plainly; in the new one the word «անձանց» is gone, and the reading that covers these ИП is the natural one, not the only one |
| people of these groups who pay first and get it back | 46(9), 9.1–9.3 | about employees only |

No norm says that an ИП of these groups pays. Two things the words do not say, for the owner to decide:

- the state pays only after the entry in the register, and **a parent (items 7 and 8) is entered on their own application to the Fund** (12(1)(2)); a
  disability (3) and a mother (6) — by the databases. Whoever stops paying before that gets a debt (15(11)). Now the paragraph ends with «записан ли ваш
  статус, уточните в Фонде». The sentence offered to stand after it:
  - ru: «Пока статус не записан, платите в срок; родителя записывают по его заявлению в Фонд (ст. 12, ч. 1, п. 2, и ч. 4).»
  - hy: «Քանի դեռ կարգավիճակը գրանցված չէ, վճարեք ժամկետում. ծնողին գրանցում են Հիմնադրամին ներկայացրած նրա դիմումի հիման վրա (հոդված 12, մաս 1,
    կետ 2, և մաս 4)։»
  - en: “Until the status is on record, pay on time; a parent is registered on their own application to the Fund (Art. 12(1)(2); 12(4)).”
- the yearly card of 2026 (129,600 ֏ in one sum) has no line about these groups: it stands under the monthly premium only, as decided.

Also seen: by 46(5) the law covers people whose disability has not been assessed anew only until 2028-01-01 (KV-190).

**The 12 months.** 46(12) names the first day, 46(20.2) has the words «ապահովագրված անձի կարգավիճակի 12-ամսյա ժամանակահատված» about an ИП (in the case of
turning 65), and 12(6)(3) counts the end from the period paid for, not from the month after the payment. So the reference is now 46(12) and 46(20.2).

**Words that differ from the owner's text.** The meaning is the same; the reasons are from the two reviews.

| Key | in the text | in the code | why |
|---|---|---|---|
| `DeadlinesPayPremiumEarly`, ru, hy | «(ՀՕ-459-Ն, ст. 15, ч. 7)», «(ՀՕ-459-Ն, հոդված…)» | «(закон ՀՕ-459-Ն, …)», «(ՀՕ-459-Ն օրենք, …)» | every other reference is written so, and en had “Law” already |
| the same, three languages | no full stop | a full stop | it stands under the list next to two lines that have one |
| `GuideHealthStateOthers`, three languages | «из других групп ст. 11, ч. 2:»; «Кто сразу в двух группах» | «…ч. 2 (п. 3–10):»; «Кто и ИП, и в одной из этих групп» | part 2 also has items 11–15, employees and people who rent out a flat, and the state does not pay for them |
| the same, ru | «например, с инвалидностью (п. 3) или за одного…» | «например, за человека с инвалидностью (п. 3) или за одного…» | the sentence did not agree |
| the same, en | “citizen and resident in another group” | “citizen and resident and belongs to another group” | read as «resident in a group» |
| the same, hy | «հոդված 11-ի 2-րդ մասի», «…փոխարեն. օրինակ՝» | «11-րդ հոդվածի 2-րդ մասի», «…փոխարեն, օրինակ՝» | the article is declined as in the law; the genitives after «օրինակ» depend on «փոխարեն» |
| `GuideHealthAnswer`, `GuideWhoHealth`, ru, hy | «от 65 лет, с инвалидностью и ещё нескольких групп» | «от 65 лет, а также с инвалидностью…», «…, ինչպես նաև …» | read as «over 65 and with a disability» |
| the same, en | “belong to several other groups” | “belong to one of several other groups” | read as «to several at once» |
| `AnnualHealthOtherGroups`, ru, en | «резидент с инвалидностью или один из родителей», “a resident with a disability or one parent” | «резидент и у вас инвалидность или вы один из родителей», “a resident and have a disability or are one parent” | the parent has to be a resident too (11(2)(8)); hy had it already |

`GuideWhoHealth`, the column «Кто» of `/deadlines/`: ru «…; за граждан-резидентов от 65 лет, а также с инвалидностью и ещё нескольких групп платит
государство», hy «…, իսկ 65 և ավելի տարեկան, ինչպես նաև հաշմանդամություն ունեցող և մի քանի այլ խմբերի ՀՀ քաղաքացի ռեզիդենտների փոխարեն վճարում է պետությունը», en
“…; for citizens who are residents and are 65 or over, have a disability or belong to one of several other groups, the state pays”.

The reminder of the first premium has one more line, and in Armenian at a width of 360 it grew from 534 to 752 px of the 780 of a phone's screen. Its
notes are now in the small type of the deadlines screen (`.reminder-note`): 578 px.

New tests, each seen red on a broken copy: core `a_premium_says_when_it_counts_as_paid`, `only_a_premium_says_when_it_counts_as_paid`; site
`the_health_guide_names_the_other_groups_the_state_pays_for`, `the_health_guide_names_the_working_day_and_the_twelve_months`; browser
`only_a_citizen_is_told_of_the_other_groups`, `a_premium_says_in_the_window_when_it_counts_as_paid`.

**2026-12-29: the words and the record are in the branch `0.0.311`, not released.** The owner's decisions of 2026-12-28:

- the reading — «да»: two days are named, the advice is to pay by 2027-01-20; the words below — «да», with the two corrections under this list;
- the sums for an ИП without income for 2026 and for one registered in 2027 stay, with the words «закон прямо не говорит»; no new question in the
  profile;
- the application to ՊԵԿ — «подаю»: the PDF without a signature is ready since 2026-12-29, the owner signs and sends it (KV-189);
- the task of the routine of Claude Code is not edited now: after the trial of Gemini (KV-186) it moves to reading the skill from `main` (KV-187).

**Correction 1, `DeadlineSafePaid`.** «Если вы заплатили взнос за январь в январе, второй раз платить не нужно» contradicts readings Б and В: by them the
payment due by 2027-02-20 is already the next one, and whoever trusted the line and paid only by 2027-03-22 would be late. The owner's decision
of 2026-11-26 about the line is taken back. Now: «Если вы уже заплатили в январе, февральский платёж не пропускайте: по одному из прочтений закона до
20.02.2027 платят уже за февраль». Checked against the law on 2026-12-29 (arlis 235730): by reading А the one who pays every month from January
pays nothing twice — the February money pays off the next premium. 46(10.1) counts 100 % of the monthly rate for each month of 2027, 14(4)
wants a payment every month, 15(8) pays off the sum with the earlier deadline first; the last payment of the year is simply made a month earlier.
The law does not say in so many words that money paid ahead waits for the next premium: 14(12) and the order in force since 2026-12-28 (news of ՊԵԿ
№ 1930) give it back only on an application, nothing takes it away by itself.

**Correction 2, the end of `GuideHealthAnswer`.** «Заплативший в январе не опоздает» is wrong for the one who paid on 25 January. Now: «…и заплативший до
20 января не опоздает при любом прочтении. Дальше платите каждый месяц до 20-го, без пропуска в феврале.»

**Words that differ from the table below.** The two corrections above are the owner's, word for word. The rest is the agent's proofreading: the
meaning is the same. Two reviewers (tax, texts) read the change independently.

| Key | in the table | in the code | why |
|---|---|---|---|
| `DeadlinesSafeNoShift`, ru, en, hy | «два дня… Здесь стоит второй… заплатить лучше до первого», “pay by the first”, «երկու օր ունի», «կարդալ «մինչև…»» | «две даты… Здесь стоит более поздняя… заплатить лучше до более ранней», “the later one… by the earlier one”, «երկու ամսաթիվ ունի», «ընթերցել որպես «մինչև…»» | «до первого» is read as «before the 1st of the month», «два дня» as «for two days»; «կարդալ «մինչև…»» as «read until» |
| `GuideHealthReading`, ru, en, hy | «Почему два дня. Ст. 14, ч. 4 велит…» | «Почему у первого взноса медстраховки две даты. Закон ՀՕ-459-Ն, ст. 14, ч. 4, велит…» | on `/deadlines/` the paragraph stands under the premium of December and named neither the premium nor the law; hy: the articles are declined, «մինչև» stands before the day, as in the law |
| `GuideHealthPayer`, ru, en, hy | «…беженцев, а уплаченный им взнос возвращают по заявлению в Фонд», “a premium they paid” | «…а взнос, уплаченный таким иностранцем, возвращают по заявлению в Фонд всеобщего медицинского страхования», “a premium paid by a foreigner without that status” | «им», “they” could be the refugees; the Fund was not named (the names are those of the news of ՊԵԿ № 1930) |
| `GuideWhoHealth`, ru, en | «ИП с доходом за 2026 год» | «ИП, декларировавший доход за 2026 год,» | the law looks at the declared income; hy had it already |
| `GuideHealthAfterYear`, `AnnualHealthAfterYear`, three languages | 12 months — «ст. 46, ч. 12» | «ст. 12, ч. 6, п. 3; ст. 46, ч. 12» | 46(12) names only the first day; the end is in 12(6)(3), and 46(20.2) calls it «12-ամսյա ժամանակահատված» |
| `AnnualHealthAfterYear`, three languages | one text with the guide: «Кто заплатил…» | «Если вы заплатили… вы застрахованы… закон для вас не называет» | the screen speaks to the person, as before |
| `GuideHealthPayment`, three languages | «возвращают по заявлению (ст. 14, ч. 12)» | «…по заявлению, в порядке, который установило правительство (ст. 14, ч. 12)» | the article says only «Կառավարության սահմանած կարգով»; the application is in that order |
| `GuideHealthAnswer`, `CalendarSafeAbout`, hy | «կարելի է կարդալ և՛ «մինչև…»» | «կարելի է ընթերցել և՛ որպես «մինչև…»» | «read until 20.01.2027» |
| `GuideHealthNoIncome`, `AnnualHealthMonthLaw`, hy | «…, արդյոք նա վճարում է, օրենքն ուղղակիորեն չի ասում» | «…, օրենքն ուղղակիորեն չի ասում՝ արդյոք նա պետք է վճարի» | the question read as one more condition |
| `GuideHealthFirstSafe`, hy | «չուշանաք, մանրամասները՝» | «չուշանաք. մանրամասները՝» | two sentences |
| `GuideDeadlinesAnswer`, hy | «ապահովագրավճարը ԱՁ-ն» | «ապահովագրավճարն ԱՁ-ն» | the article before a vowel (`every_string_follows_its_language`) |

**The code.** `deadlines::first_days` gives both days to the words; `landing::health_income_year` and the yearly screen take the year of the income
from the start of the record, not from the year of the screen. New tests, each seen red on a broken copy: core
`no_words_let_the_february_premium_go`, site `the_health_guide_names_whom_the_law_is_silent_about` and `no_page_calls_the_health_law_a_bill`, browser
`the_monthly_premium_names_whom_the_law_is_silent_about`. The days, the sums, the reminders and the data format are the same.

**What the reviewers found and this task leaves as it is** (KV-190, KV-191, and a question to the owner in the report of 2026-12-29):
- «заплатите до 20.01.2027» on 20 January itself: a payment counts on the day it reaches the budget (15(7)), so money sent that day may be a day
  late by 46(12). «Хотя бы за день до срока» stands only in the guide, not in the reminder and the calendar;
- 11(2) also names other groups for whom the state pays (since 2026 — a disability, a parent of a child with a disability; from 2028, by 45(1)(7)
  «ա», — a mother of a child under two, one parent of three children and more), and 11(3) gives the more favourable rule to the one who is in two groups: the app asks only about the age of 65;
- an ИП who stopped before 2027-01-01 and resumed in 2027 has the same two readings for the first premium after that;
- from 2027-11-01 the guides turn to the year 2028: see KV-190.

**2026-12-28: read and compared, nothing in the code yet.** The owner's decision of the same day: the words are prepared now, the
code is changed in the next session, after the owner's «да» to the words and to the reading of the law. It ships together with
0.0.311, before **2027-01-20**. The bank has not answered by **2027-01-11** — the owner decides separately.

## The law

- **ՀՕ-500-Ն of 2026-12-09**, signed and published 2026-12-24, amends ՀՕ-459-Ն: <https://www.arlis.am/hy/acts/235602>. It was the
  bill Կ-50-30.10.2026-ԱռՀ-011/0.
- **ՀՕ-459-Ն, the new edition:** <https://www.arlis.am/hy/acts/235730>; the previous one: <https://www.arlis.am/hy/acts/230432>.
- Read in full on 2026-12-28 by the main agent in the downloaded text, and on its own by `law-researcher`; `refuter` then looked for
  what is wrong in the conclusions. None of the nine was refuted; its corrections are below.
- **The amendments about ИП take effect on 2027-01-03**, not on 1 January as the card of arlis says: article 25 is the tenth day after
  publication, and its list of exceptions does not name article 23, item 1, sub-item «ա» (the new item 6) or article 24. For the
  premium it makes no difference: item 6 «բ» itself names 2027-01-01.

| Norm (new edition) | What it says |
|---|---|
| 45(1)(6) «բ» | «…2026 թվականի համար ներկայացված … հաշվարկում համախառն եկամուտ (իրացման շրջանառություն) հայտարարագրած անձանց, որոնց համար սույն օրենքն ուժի մեջ է մտնում 2027 թվականի հունվարի 1-ից» — ИП who declared gross income for 2026. No threshold: 2,400,000 ֏ is in «գ», another group |
| 46(10.1) | those of «6 «բ»» pay «2027 թվականի և հետագա տարիների համար» 100 % of the monthly rate, 10,800 ֏ (13(1)) |
| 14(4) | the ИП pays «ապահովագրավճար վճարողի կարգավիճակ ստանալու ամսվան **հաջորդող** յուրաքանչյուր ամսվա մինչև 20-ը» — by the 20th of each month **after** the month of becoming a payer. Only the word order has changed |
| 46(12) | «Սույն հոդվածի **10-րդ մասով** սահմանված … անհատ ձեռնարկատերերն ապահովագրավճարները վճարում են ինքնուրույն՝ ապահովագրավճար վճարողի կարգավիճակ ստանալու **ամսվա** մինչև 20-ը ներառյալ» — by the 20th, included, of the **very** month of becoming a payer. The day 2026-07-20 and the word «ամբողջական» are gone. Part 10 is those who paid the yearly rate for 2026 (45(1)(5)); part 10.1 is not named |
| 12(2), 46(1) | the Fund gives the status of a payer by the data of ՊԵԿ; the duty arises at the time set by article 45. No day of the status is named for an ИП |
| 45(1)(6) «բ», second sentence | stopped on 2027-01-01 — the law applies from the 1st of the month after the day of resuming |
| 46(19.1) | the premium counted for an ИП who turned 65 by 2026-07-20 is set to zero |
| 46(16) | a foreigner without residence status gets the premium back by an application to the Fund |
| 45(1)(8.2) | article 16 (fines for each day) takes effect on 2028-01-01. Unpaid sums are still collected (15(11)) |
| 15(7), 15(8) | a payment counts on the day it reaches the budget; a debt with an earlier deadline is paid off first |

## The four questions

**1. The first premium of 2027: for which month and by which day.** The law does not say directly. The readings:

| Reading | First payment | For | Against |
|---|---|---|---|
| А. Only 14(4); the status is of January | by 2027-02-20, a Saturday | the only norm that names the whole group of ИП; 46(12) refers to part 10, not to 10.1, though one law wrote both | the edit of 46(12) would have almost no sense: the term of 2026 has passed |
| Б. 46(12) is for every ИП from 2027 | by 2027-01-20, included | the edit took away the date and the word «full»: it looks like the move to monthly payment; together with 14(4) it gives 12 payments without a gap | the reference to part 10 is literal |
| В. 14(4) for those who paid for 2026 | by 2027-01-20 | their status is of 2026 already, and January is «each following month» (12(4)) | the status by «6 «բ»» may be counted anew from January |
| Г. The status comes when the Fund records it | February or later | 12(2); the income is seen only from the return for Q4 | 46(1): the duty follows article 45 |

For new payers the letter is nearer to А, for those who paid the yearly rate — to В. By any of them **money that reached the budget by
Tuesday 2027-01-19 is in time**: 46(12) includes the 20th, 14(4) says only «մինչև 20-ը», and the law on legal acts (ՀՕ-180-Ն,
articles 31, 32; arlis 218697) does not say whether that day is included. The advice of the owner stays: pay by 20 January. Two
cases where it does not help: a debt for 2026 takes the money first; a payment with no duty behind it goes back only by an
application (14(12); the order in force since 2026-12-28, news of ՊԵԿ № 1930 of 2026-12-24: on paper until 2027-03-01).

**2. An ИП with no income for 2026.** Not said directly. «Does not pay»: «6 «բ»» names only those who declared income, and for employees
without a salary the law has a sentence of its own, for an ИП it has none. «Pays»: 14(4) is in force for the whole group 12 since
2026-07-01 without a condition of income. Who declared over 2,400,000 ֏ for 2025 is in the law since 2026 whatever 2026 was.

**3. An ИП registered in 2027.** Not said directly: neither item 5 nor «6 «բ»» names them; the general norms (11(2)(12), 12(2), 14(4)) are
nearer to «pays». The answer of ՊԵԿ (ԿՊ//3-3/16168-2026, question 16) is about those registered in 2026 and was given before the law.

**4. Who paid 129,600 ֏ for 2026.** There is no exception, offset or refund for them: in «6 «ա»» the law takes out the employees already
insured, in «6 «բ»» it does not, and 10.1 is «for 2027». How it goes together with the 12 months already paid (12(6)(3)) is not said.

## The words «было → стало»

Sums, years and days come from the core, here they are written out. «—» — a new key.

### The site, `/health-insurance/`

**`GuideHealthAnswer`** — the answer at the top.
- было: «С 01.01.2027 ИП — гражданин Армении или иностранец с видом на жительство — платит взнос всеобщего медстрахования при любом
  доходе: 10 800 ֏ в месяц, 129 600 ֏ за год, до 20-го числа каждого месяца после месяца, в котором стал плательщиком. … Закон не
  уточняет, за какой месяц каждый платёж: по прочтению Kvartik взнос за январь 2027 года — до 20.02.2027, но надёжнее заплатить его
  в январе, до 20.01.2027. КГД (ՊԵԿ) в ответе … месяц … прямо не назвал.»
- ru: «С 01.01.2027 ИП — гражданин Армении или иностранец с видом на жительство, — который декларировал доход за 2026 год, платит взнос
  всеобщего медстрахования каждый месяц: 10 800 ֏, за год — 129 600 ֏. Порога дохода нет. За гражданина Армении от 65 лет, если он
  резидент, взнос платит государство. Первый взнос заплатите до 20.01.2027: закон можно прочесть и как «до 20.01.2027», и как «до
  20.02.2027», и заплативший в январе не опоздает при любом прочтении. Следующие — до 20-го числа каждого месяца.»
- hy: «01.01.2027-ից ՀՀ քաղաքացի կամ կացության կարգավիճակ ունեցող օտարերկրացի ԱՁ-ն, որը 2026 թվականի համար եկամուտ է հայտարարագրել,
  առողջության համընդհանուր ապահովագրավճարը վճարում է ամեն ամիս՝ 10 800 ֏, տարեկան՝ 129 600 ֏։ Եկամտի շեմ չկա։ 65 տարեկանից ՀՀ քաղաքացի
  ռեզիդենտի փոխարեն ապահովագրավճարը վճարում է պետությունը։ Առաջին ապահովագրավճարը վճարեք մինչև 20.01.2027՝ օրենքը կարելի է կարդալ և՛
  «մինչև 20.01.2027», և՛ «մինչև 20.02.2027», և հունվարին վճարողը ոչ մի ընթերցման դեպքում չի ուշանա։ Հաջորդները՝ մինչև ամեն ամսվա 20-ը։»
- en: “From Jan 1, 2027, an IE who is an Armenian citizen or a foreigner with residence status and who declared income for 2026 pays the
  universal health insurance premium every month: AMD 10,800, or AMD 129,600 a year. There is no income threshold. For an Armenian
  citizen aged 65 or over who is a resident, the state pays. Pay the first premium by Jan 20, 2027: the law can be read both as “by
  Jan 20, 2027” and as “by Feb 20, 2027”, and paying in January is in time under any reading. The next ones are due by the 20th of each
  month.”

**`GuideHealthReading`** — under the answer, and under the table of `/deadlines/`.
- было: «Закон велит платить взнос до 20-го числа каждого месяца, следующего за месяцем, в котором ИП стал плательщиком (ст. 14, ч. 4), а
  за какой месяц каждый платёж, прямо не говорит. Сроки здесь — прочтение Kvartik: за месяц — до 20-го числа следующего; сверьте с
  бухгалтером.»
- ru: «Почему два дня. Ст. 14, ч. 4 велит платить до 20-го числа каждого месяца после месяца, в котором ИП стал плательщиком: если стал в
  январе — до 20.02.2027. Ст. 46, ч. 12 в новой редакции (ՀՕ-500-Ն) называет сам этот месяц — до 20.01.2027 включительно, — но по букве
  говорит о тех, кто платил годовую ставку. Какое прочтение верно, закон прямо не говорит, а ответ КГД (ՊԵԿ) на запрос автора
  программы, ԿՊ//3-3/16168-2026 от 01.12.2026, дан до этих поправок. Сроки здесь — прочтение Kvartik: за месяц — до 20-го числа
  следующего; сверьте с бухгалтером.»
- hy: «Ինչու երկու օր։ Հոդված 14, մաս 4-ով ապահովագրավճարը վճարվում է մինչև վճարողի կարգավիճակ ստանալու ամսվան հաջորդող յուրաքանչյուր ամսվա
  20-ը. եթե կարգավիճակը ստացվել է հունվարին՝ մինչև 20.02.2027։ Հոդված 46, մաս 12-ի նոր խմբագրությունը (ՀՕ-500-Ն) նշում է հենց այդ ամիսը՝
  մինչև 20.01.2027 ներառյալ, բայց տառացիորեն վերաբերում է տարեկան դրույքաչափը վճարածներին։ Թե որ ընթերցումն է ճիշտ, օրենքն ուղղակիորեն
  չի ասում, իսկ ծրագրի հեղինակի հարցմանը ՊԵԿ-ի պատասխանը (ԿՊ//3-3/16168-2026, 01.12.2026) տրվել է այս փոփոխություններից առաջ։ Այստեղ
  ժամկետները Kvartik-ի ընթերցմամբ են՝ ամսվա ապահովագրավճարը՝ մինչև հաջորդ ամսվա 20-ը, ճշտեք հաշվապահի հետ։»
- en: “Why two dates. Art. 14(4) says to pay by the 20th of each month after the month in which the IE became a payer: if that was January, by
  Feb 20, 2027. The new wording of Art. 46(12) (Law ՀՕ-500-Ն) names that very month, up to and including Jan 20, 2027, but by its letter it
  is about those who paid the annual rate. The law doesn't say directly which reading is right, and the SRC's reply to the program author's
  request, ԿՊ//3-3/16168-2026 of 01.12.2026, came before these amendments. The deadlines here are Kvartik's reading: each month's premium by
  the 20th of the following month; check with your accountant.”

**— `GuideHealthNoIncome`**, a new paragraph of «Кто платит».
- ru: «Дохода за 2026 год не было или ИП встал на учёт в 2027 году — платит ли он, закон прямо не говорит: он называет только тех, кто
  декларировал доход за 2026 год (ст. 45, ч. 1, п. 6). Сверьте с бухгалтером.»
- hy: «Եթե 2026 թվականին եկամուտ չի եղել, կամ ԱՁ-ն հաշվառվել է 2027 թվականին, արդյոք նա վճարում է, օրենքն ուղղակիորեն չի ասում. այն նշում է
  միայն նրանց, ովքեր 2026 թվականի համար եկամուտ են հայտարարագրել (հոդված 45, մաս 1, կետ 6)։ Ճշտեք հաշվապահի հետ։»
- en: “If there was no income for 2026, or the IE registered in 2027, the law doesn't say directly whether they pay: it names only those who
  declared income for 2026 (Art. 45(1)(6)). Check with your accountant.”

**`GuideHealthPayer`** — the last sentence gets an end.
- было: «Без вида на жительство иностранец медстрахованию не подлежит, кроме ищущих убежища и беженцев.»
- ru: «Без вида на жительство иностранец медстрахованию не подлежит, кроме ищущих убежища и беженцев, а уплаченный им взнос возвращают по
  заявлению в Фонд (ст. 46, ч. 16).»
- hy: «Առանց կացության կարգավիճակի օտարերկրացին առողջության ապահովագրության ենթակա չէ, բացի ապաստան հայցողներից և փախստականներից, իսկ նրա
  վճարած ապահովագրավճարը վերադարձվում է Հիմնադրամին ներկայացված դիմումով (հոդված 46, մաս 16)։»
- en: “Without residence status, a foreigner isn't covered by health insurance, except asylum seekers and refugees, and a premium they paid is
  returned on an application to the Fund (Art. 46(16)).”

**— `GuideHealthPayment`**, a new paragraph of «Сколько и когда», under the list of the months.
- ru: «Платите так, чтобы деньги зачислили хотя бы за день до срока: взнос считается уплаченным в день поступления в бюджет (ст. 15, ч. 7).
  Если есть долг с более ранним сроком, сначала погасят его (ст. 15, ч. 8). Заплатили, а обязанности не было — деньги возвращают по
  заявлению (ст. 14, ч. 12).»
- hy: «Վճարեք այնպես, որ գումարը մուտքագրվի ժամկետից գոնե մեկ օր առաջ. ապահովագրավճարը վճարված է համարվում բյուջե մուտքագրվելու օրը (հոդված
  15, մաս 7)։ Եթե կա ավելի վաղ ժամկետ ունեցող պարտք, նախ կմարվի այն (հոդված 15, մաս 8)։ Եթե վճարել եք, բայց պարտավորություն չի եղել, գումարը
  վերադարձվում է դիմումի հիման վրա (հոդված 14, մաս 12)։»
- en: “Pay so that the money arrives at least a day before the deadline: the premium counts as paid on the day it reaches the budget (Art. 15(7)).
  If there is a debt with an earlier deadline, it is paid off first (Art. 15(8)). If you paid without owing anything, the money is returned on
  an application (Art. 14(12)).”

**`GuideHealthBeforeText`** — the last sentence.
- было: «С 2027 года порога нет: взнос платят каждый месяц.»
- ru: «С 2027 года порога нет: взнос платит каждый месяц ИП, который декларировал за 2026 год любой доход (ст. 45, ч. 1, п. 6; ст. 46, ч. 10.1).»
- hy: «2027 թվականից շեմ չկա. ապահովագրավճարն ամեն ամիս վճարում է այն ԱՁ-ն, որը 2026 թվականի համար հայտարարագրել է ցանկացած եկամուտ (հոդված
  45, մաս 1, կետ 6, հոդված 46, մաս 10.1)։»
- en: “From 2027 there is no threshold: the premium is paid every month by an IE who declared any income for 2026 (Art. 45(1)(6); 46(10.1)).”

**`GuideHealthAfterYear`** and **`AnnualHealthAfterYear`** (the app, «Если вы платили…»).
- было: «Кто заплатил годовую ставку за 2026 год, застрахован с 1-го числа месяца после полной уплаты (ст. 46, ч. 12), а с какого месяца 2027
  года платить помесячно, прямо не говорят ни закон, ни ответ ՊԵԿ …»
- ru: «Кто заплатил годовую ставку за 2026 год, застрахован 12 месяцев с 1-го числа месяца после уплаты (ст. 46, ч. 12), но исключения из
  помесячного взноса 2027 года закон для него не называет (ст. 45, ч. 1, п. 6; ст. 46, ч. 10.1). Нужен ли взнос за уже оплаченные месяцы,
  прямо не говорят ни закон, ни ответ ՊԵԿ на запрос автора программы, ԿՊ//3-3/16168-2026 от 01.12.2026, — сверьте с бухгалтером.»
- hy: «Ով վճարել է 2026 թվականի տարեկան դրույքաչափը, ապահովագրված է 12 ամիս՝ վճարմանը հաջորդող ամսվա 1-ից (հոդված 46, մաս 12), բայց 2027
  թվականի ամսական ապահովագրավճարից օրենքը նրա համար բացառություն չի նախատեսում (հոդված 45, մաս 1, կետ 6, հոդված 46, մաս 10.1)։ Արդյոք պետք է
  վճարել արդեն վճարված ամիսների համար, ուղղակիորեն չեն ասում ո՛չ օրենքը, ո՛չ ծրագրի հեղինակի հարցմանը ՊԵԿ-ի պատասխանը (ԿՊ//3-3/16168-2026,
  01.12.2026) — ճշտեք հաշվապահի հետ։»
- en: “Whoever paid the annual rate for 2026 is insured for 12 months from the 1st of the month after paying (Art. 46(12)), but the law names no
  exception for them from the monthly premium of 2027 (Art. 45(1)(6); 46(10.1)). Whether a premium is due for the months already paid for, neither
  the law nor the SRC's reply to the program author's request, ԿՊ//3-3/16168-2026 of 01.12.2026, says directly — check with your accountant.”

**`GuideHealthNewIe`** — one more sentence at the end.
- ru: «За 2027 год он платит, если декларировал доход за 2026-й.» · hy: «2027 թվականի համար նա վճարում է, եթե 2026 թվականի համար եկամուտ է
  հայտարարագրել։» · en: “For 2027 they pay if they declared income for 2026.”

**`GuideHealthBill`, `GuideHealthBillText`** — taken away, with the section and the anchor `#bill`. Nothing takes its place: the page ends with
«Приостановка деятельности». The only link to `#bill` is the contents of the page itself, built from the same list; no other page, letter,
post or check names it (`git grep` on 2026-12-28). A link somebody saved opens the page at the top.

### The table of deadlines, the app and the calendar

| Key | было | ru | hy | en |
|---|---|---|---|---|
| `DeadlineSafe` | Надёжнее заплатить в январе, до 20.01.2027 | Заплатите до 20.01.2027, чтобы не опоздать при любом прочтении закона | Վճարեք մինչև 20.01.2027, որպեսզի օրենքի ցանկացած ընթերցման դեպքում չուշանաք | Pay by Jan 20, 2027 to be in time under any reading of the law |
| `GuideHealthFirstSafe` | Надёжнее заплатить в январе, до 20.01.2027 — см. … | Заплатите до 20.01.2027, чтобы не опоздать при любом прочтении закона, — см. … | Վճարեք մինչև 20.01.2027, որպեսզի օրենքի ցանկացած ընթերցման դեպքում չուշանաք, մանրամասները՝ … | Pay by Jan 20, 2027 to be in time under any reading of the law — see … |
| `DeadlineSafePaid` | as is | as is | as is | as is |
| `DeadlineSafeAnnual` | Если вы заплатили годовую ставку за 2026 год, уточните у бухгалтера, нужен ли вам взнос за январь (ст. 46, ч. 12) | Если вы заплатили годовую ставку за 2026 год, исключения для вас закон не называет (ст. 45, ч. 1, п. 6): уточните у бухгалтера, нужен ли вам взнос за январь | Եթե վճարել եք 2026 թվականի տարեկան դրույքաչափը, օրենքը ձեզ համար բացառություն չի նախատեսում (հոդված 45, մաս 1, կետ 6). ճշտեք հաշվապահի հետ՝ արդյոք ձեզ անհրաժեշտ է հունվար ամսվա ապահովագրավճարը | If you paid the annual rate for 2026, the law names no exception for you (Art. 45(1)(6)): check with your accountant whether you need the January premium |
| `DeadlinesSafeNoShift` | У взноса медстраховки за январь 2027 года день срока указан без переноса с нерабочего дня: заплатить раньше безопаснее. За какой месяц каждый платёж, ответ ՊԵԿ … прямо не говорит… | У первого взноса медстраховки 2027 года два дня: закон ՀՕ-459-Ն можно прочесть как «до 20 января» (ст. 46, ч. 12) и как «до 20 февраля» (ст. 14, ч. 4). Здесь стоит второй, без переноса с нерабочего дня, а заплатить лучше до первого. Ответ ՊԵԿ на запрос автора программы, ԿՊ//3-3/16168-2026 от 01.12.2026, дан до поправок к закону. | 2027 թվականի առաջին առողջության ապահովագրավճարը երկու օր ունի. ՀՕ-459-Ն օրենքը կարելի է կարդալ «մինչև հունվարի 20-ը» (հոդված 46, մաս 12) և «մինչև փետրվարի 20-ը» (հոդված 14, մաս 4)։ Այստեղ նշված է երկրորդը՝ առանց ոչ աշխատանքային օրից տեղափոխման, իսկ վճարել ավելի լավ է մինչև առաջինը։ Ծրագրի հեղինակի հարցմանը ՊԵԿ-ի պատասխանը (ԿՊ//3-3/16168-2026, 01.12.2026) տրվել է օրենքի փոփոխություններից առաջ։ | The first health insurance premium of 2027 has two dates: Law ՀՕ-459-Ն can be read as “by January 20” (Art. 46(12)) and as “by February 20” (Art. 14(4)). The second is shown here, without moving it off a non-working day; it's better to pay by the first. The SRC's reply to the program author's request, ԿՊ//3-3/16168-2026 of 01.12.2026, came before the amendments. |
| `CalendarSafeAbout` | По прочтению Kvartik срок взноса — 20.02.2027, но за какой месяц каждый платёж, прямо не говорят ни закон, ни ответ ՊԵԿ …, и надёжнее заплатить в январе, до 20.01.2027. | Закон ՀՕ-459-Ն можно прочесть и как «до 20.01.2027» (ст. 46, ч. 12), и как «до 20.02.2027» (ст. 14, ч. 4), а ответ ՊԵԿ на запрос автора программы, ԿՊ//3-3/16168-2026 от 01.12.2026, дан до поправок к закону. Заплатите до 20.01.2027 — не опоздаете при любом прочтении. | ՀՕ-459-Ն օրենքը կարելի է կարդալ և՛ «մինչև 20.01.2027» (հոդված 46, մաս 12), և՛ «մինչև 20.02.2027» (հոդված 14, մաս 4), իսկ ծրագրի հեղինակի հարցմանը ՊԵԿ-ի պատասխանը (ԿՊ//3-3/16168-2026, 01.12.2026) տրվել է օրենքի փոփոխություններից առաջ։ Վճարեք մինչև 20.01.2027՝ ոչ մի ընթերցման դեպքում չեք ուշանա։ | Law ՀՕ-459-Ն can be read both as “by Jan 20, 2027” (Art. 46(12)) and as “by Feb 20, 2027” (Art. 14(4)), and the SRC's reply to the program author's request, ԿՊ//3-3/16168-2026 of 01.12.2026, came before the amendments. Pay by Jan 20, 2027: you will be in time under any reading. |
| `AnnualHealthMonthLaw` | Помесячно, у всех ИП при любом обороте (закон ՀՕ-459-Ն, ст. 14, ч. 4). | Помесячно, при любом доходе за 2026 год (закон ՀՕ-459-Ն, ст. 14, ч. 4; ст. 45, ч. 1, п. 6). Если дохода за 2026 год вы не декларировали или встали на учёт позже, платите ли вы, закон прямо не говорит, и сумма здесь — на случай, если платите: сверьте с бухгалтером. | Ամսական՝ 2026 թվականի ցանկացած եկամտի դեպքում (ՀՕ-459-Ն օրենք, հոդված 14, մաս 4, հոդված 45, մաս 1, կետ 6)։ Եթե 2026 թվականի համար եկամուտ չեք հայտարարագրել կամ հաշվառվել եք ավելի ուշ, արդյոք վճարում եք, օրենքն ուղղակիորեն չի ասում, և գումարն այստեղ՝ այն դեպքի համար է, եթե վճարում եք. ճշտեք հաշվապահի հետ։ | Monthly, whatever your income for 2026 (Law ՀՕ-459-Ն, Art. 14(4); 45(1)(6)). If you declared no income for 2026 or registered later, the law doesn't say directly whether you pay, and the amount here is in case you do: check with your accountant. |
| `GuideWhoHealth` | ИП — гражданин Армении, иностранец с видом на жительство, … | ИП с доходом за 2026 год — гражданин Армении, иностранец с видом на жительство, … | 2026 թվականի համար եկամուտ հայտարարագրած ԱՁ-ն՝ ՀՀ քաղաքացի, կացության կարգավիճակ ունեցող օտարերկրացի, … | An IE with income for 2026 who is an Armenian citizen, a foreigner with residence status, … |
| `GuideDeadlinesAnswer`, the last sentence | Взнос медстраховки с 2027 года ИП платит при любом доходе — до 20-го числа каждого месяца после месяца, в котором стал плательщиком. | Взнос медстраховки с 2027 года ИП платит каждый месяц, до 20-го числа, а первый — до 20.01.2027, чтобы не опоздать при любом прочтении закона. | 2027 թվականից առողջության ապահովագրավճարը ԱՁ-ն վճարում է ամեն ամիս՝ մինչև 20-ը, իսկ առաջինը՝ մինչև 20.01.2027, որպեսզի օրենքի ցանկացած ընթերցման դեպքում չուշանա։ | From 2027 an IE pays the health insurance premium every month, by the 20th, and the first one by Jan 20, 2027 to be in time under any reading of the law. |

Not touched, looked through: `GuideHealthStoppedText`, `AnnualHealthStopped…`, `AnnualHealthNewIe`, `GuideHealthState`, `GuideHealthAmountText`,
`GuideHealthDescription`, `CalcHealthMonthly`, `CalendarHealthOver`, README.md, the posts. `AnnualHealthTurnsAge` could name 46(19.1) for 2026,
but the term of 2026 has passed.

### The records of `am.json`

| Record of `health_insurance` | было | стало |
|---|---|---|
| 2027 (`starts` 2027-01-01) | law «…(07.04.26 ՀՕ-135-Ն, 27.08.26 ՀՕ-424-Ն)»; articles 11, 13, 14 (2, 4, 7), 45 (1: 6, 8.1); arlis 230432; checked 2026-11-25 | law «…, 09.12.26 ՀՕ-500-Ն)»; articles also 12 (2), 45 (1, 6, «բ»), 46 (10.1, 12); arlis **235730**; checked **2026-12-28** |
| 2026 | arlis 230432, checked 2026-11-26 | as is: it was the edition in force in 2026 |

- Values do not change, so the version of the rules stays 2026.16.
- `checked` is the day the text was really compared, 2026-12-28. It becomes the latest day of the whole file: «правила сверены» changes from
  10.12.2026 to 28.12.2026 on the site, in the app, in JSON-LD and in `lastmod` of the map. A day in January 2027 would also move the example
  of the quarter on the landing to 2027 and ask for new numbers by hand (`the_quarter_block_shows_the_core_example`).
- The list of the skill `law-check` gets the act 235730 in the same commit: its test asks for it.
- The rules to correct in that version: `features/site-guides.md`, `features/tax-deadlines.md` (words of the first premium, `#bill`).

### What is a choice of the owner, not a word

The amounts stay as they are: the app counts 10,800 ֏ a month for every ИП from the month of registration, and the words say when the law is
silent. The other way — «не посчитано» for an ИП without income for 2026 or registered in 2027 — needs a new answer in the profile or a guess
by the ledger, which may not hold all of 2026. The agent proposes the words.

## The tests whose expectations change

| Test | было → стало |
|---|---|
| core `deadlines::the_first_monthly_premium_is_safe_in_january` | the words of `DeadlineSafe` in three languages |
| core `deadlines::the_first_monthly_premium_says_what_to_do_by_the_day` | the words of `DeadlineSafe`, `DeadlineSafeAnnual`, `DeadlinesSafeNoShift` |
| core `calendar::the_first_monthly_premium_has_its_safe_day` | the same words and `CalendarSafeAbout` |
| core `i18n::letters_of_the_src_are_cited_in_every_language` | `GuideHealthAnswer` leaves the list, `GuideHealthReading` comes into it |
| site `the_health_guide_takes_every_number_from_the_core` | the section `bill` and `GuideHealthBillText` are gone; the new paragraphs and the new order of numbers in the answer |
| site `the_health_answer_names_the_numbers_by_hand` | the sentences of the answer by hand; no number of the bill and no day of the first reading; instead of it — no «окончательно» and no `id="bill"` anywhere |
| site `the_first_premium_row_agrees_with_the_answer` | the words of the January row, `DeadlineSafeAnnual`, `DeadlinesSafeNoShift` |
| site `the_deadlines_guide_takes_every_number_from_the_core` | the new number (20.01.2027) in `GuideDeadlinesAnswer`, `GuideWhoHealth` with a year |

The days do not change in any test: 20.02.2027 as the deadline of the core, 20.01.2027 as the safe day, no 22.02.2027. The browser test
`the_monthly_premium_is_due_by_the_20th` and the steps of `check.mjs` stay as they are. New tests: an ИП without income and one registered in
2027 are named in three languages, on the page and on the yearly screen.

## The question to ՊԵԿ

The text of the application is [../letters/2026-12-28-pek-aroghj-vchar.hy.md](../letters/2026-12-28-pek-aroghj-vchar.hy.md): signed and sent on
2026-12-29 (KV-189). The answer will not come before 20 January: about 30 days, so the words above do not wait for it.

## After the trial of Gemini (KV-186): what changes in the skill `law-check` and in the routine

Kept here and not in the skill, so that the trial is honest: run it by the skill of the commit that added it, in a folder without this
repository.

- The list, after the line of 230432 (which stays while `am.json` refers to it); the first of the two lines is in the branch `0.0.311` since
  2026-12-29, because the test asks for it, and comes to `main` with the release:
  - `https://www.arlis.am/hy/acts/235730 | 2026-12-28 | ՀՕ-459-Ն «Առողջության համընդհանուր ապահովագրության մասին», edition of ՀՕ-500-Ն (articles 11, 12, 13, 14, 15, 45, 46)`
  - `https://www.arlis.am/hy/acts/235602 | 2026-12-28 | ՀՕ-500-Ն of 2026-12-09, amendments to ՀՕ-459-Ն (articles 9–12, 23–25)`
- Check 4: the point about the bill Կ-50-30.10.2026-ԱռՀ-011/0 goes; instead of it — the draft e-draft.am № 11177 (ՀՕ-459-Ն, article 46, parts 9–9.3:
  the premium of employees for December 2026), and any explanation of ՊԵԿ or the Fund about the first premium of an ИП in 2027.
- Check 6: the government has decided: N 1926-Ն of 2026-12-24 (<https://www.arlis.am/hy/acts/235626>). From now on — its amendments, and whether
  services sold on one's own site come into it.
