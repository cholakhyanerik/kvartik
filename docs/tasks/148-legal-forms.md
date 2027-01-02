# KV-148. Новые правовые формы

> Notes of the card KV-148 ([TASKS.md](../../TASKS.md)): decisions, letters, traps, history. Moved word for word from
> FEATURE_TASKS.md on 2026-12-26; «Правило N» here is the earlier numbering (the map is at the end of the rules in
> [CLAUDE.md](../../CLAUDE.md)), «задача N» is the card KV-N. New notes go on top, in English, with a date.

**2027-01-02, the leaflet of ՊԵԿ about the same news** (the link is in the [notes of KV-185](185-health-insurance-2027.md)) has four examples about employees, and they agree with what the app has
taken in two of the five places; it is not the written answer, so nothing changes:
- **place 2:** in examples 1–3 the employer counts and «պահելու է» — withholds — 4,800 ֏ and, for an employee insured since March 2026, 10,800 ֏ from the salary;
- **place 3:** who gets the first salary in January 2027 is a payer from February, and that premium is due by 2027-03-20; example 3, a salary again since December 2026 — no premium for December and
  January, the first for February;
- places 1, 4 and 5 — not a word. In the table of the leaflet «500 001 դրամ և ավելի» has «800 դրամ»: the «10» is lost, the news says 10,800.

**2027-01-01.** The application about the five places is signed through ImID and sent on 2026-12-30 at 17:04; no number yet. Letters for missing numbers go
not before the launch, KV-179 (the owner's decision of 2027-01-01; earlier: not before line 0.3 of the plan).

The news of ՊԵԿ of 2026-12-29 (<https://www.src.am/am/getNews/1939>) speaks of employees too and agrees with what the app has taken: who gets a salary in some month of
2027 is a payer from the month after it (place 3: not before February); 2,000 + 4,400 up to 200,000 ֏, 4,800 up to 500,000 ֏, 10,800 above. It adds one thing we do
not have: dismissed before 2026-12-25 — no premium from the December salary. The five places stay as they are until the written answer.

**2026-12-30, the owner's decisions on the five places of the law (KV-192).** Places 1–4 stay as the app has taken them: «not enough» by what is left after
the taxes; the premium of parts 9 and 9.2 is withheld from the salary; for those hired after November 2026 the first premium is not before
February 2027; the premium does not reduce the base of income tax. Place 5 stays too: the app advises to ask an accountant. ՊԵԿ is asked about all five in one
letter — [the text](../letters/2026-12-30-pek-ashkhatoghi-vchar.hy.md), sent the same day. The words of the payroll screens the owner looks at apart, before KV-192.

**2026-12-30, electronic labour contracts from 2027-07-01** (KV-195; nothing changes in the code while payroll is hidden). Read by `law-researcher`, the quotes
compared with the downloaded texts the same day.

- **From when.** Labour Code, 13(3), the same in the edition of today (arlis 227661) and in the one from 2027-01-01 (arlis 235976): «2027 թվականի հուլիսի 1-ից
  աշխատանքային հարաբերությունների ծագումը, փոփոխումը և դադարումն իրականացվում են թվային համակարգի միջոցով»; before that day «կարող են իրականացվել նաև թվային
  համակարգի միջոցով». A contract made in the system earlier is changed and ended only there: decision N 410-Ն, 2.1 (arlis 231106).
- **Older dates in articles** (2026-01-01, twelve months) are those of ՀՕ-525-Ն of 2024-12-04 before ՀՕ-39-Ն and ՀՕ-40-Ն of 2026-02-13 (arlis 221431, 221440).
- **Whom.** An employer is also «ֆիզիկական անձինք, այդ թվում՝ անհատ ձեռնարկատերերը» (18(2)), so an ИП with employees too — a conclusion: no text names an ИП and the
  system together. Exceptions: secret posts (13(4)), work outside Armenia (13(5)), public posts (14(2)), foreigners (95.1). None for small employers.
- **Running contracts** are entered by 2028-06-30 with the terms of the day of the entry: ՀՕ-525-Ն, 17(4) (arlis 221445); by the same day the employee signs
  too: N 1954-Ն of 2025-12-25 (arlis 231118). It is not a new contract.
- **How they sign.** The employer in the reporting system of ՊԵԿ, then the employee in the system for individuals; both with an electronic signature, of the ID card
  or of the phone (N 410-Ն, 3–8). «ԵսԵմ» is the sign-in of the employee there (6), not the signature: hartak.am is not exact here.
- **The application for a new employee** is not sent by itself: the system fills it in from the contract after the contract takes effect (9), the employer adds
  what is missing and hands it in by the end of that working day (10). The duty itself stays in the Tax Code, 156(2): before the end of the day before the work
  starts, or by 14:00 when it starts on the day of hiring. **The two terms differ**, and the one of the Code is the earlier: the safe way is a contract signed
  before the first day of work.
- **For the app:** `EmployeeHiredHint` («подайте в системе ՊԵԿ заявку о регистрации нового работника») has to fit an electronic contract too — KV-192. Not clear and
  worth a question to ՊԵԿ: does an ИП make contracts in the reporting system or, as «ֆիզիկական անձ գործատու», in the one for individuals (3, 3.1).

**2026-12-29, the answer is in the code: 0.0.312, branch `0.0.312` on top of `0.0.311`, not released.** What is done is in CHANGELOG.md and
`.claude/rules/features/llc-payroll.md`; it ships by KV-182, and people see it only after KV-192. The law was read again before the code (arlis
235730 for ՀՕ-459-Ն, 230455 for the Tax Code, 224823 for ՀՕ-244-Ն, 234662 for the order N 300-Ն) and the scan of the letter was read in full.
Three reviews (tax, data, words) found 33 things; what held is fixed. The new tests of the core were seen red on 22 broken lines.

**Added to what the entry below says:**
- Premiums for 2026 do not go into the monthly return at all (ՀՕ-459-Ն, 46(14)); the order N 727-Ն has the columns since December 2026. The screen
  shows no numbers for them in December 2026, only words.
- 14(3) and 15(10)(1) are in force from 2027-01-01 (45(1)(8)); for December 2026 «the employer pays when there is no salary» is 46(20) and (20.3).
- A citizen under 18 is in none of the parts 9–9.3 of article 46: no premium until the month after the 18th birthday.
- ՀՕ-244-Ն: the flat social payment starts with the salary of the month after the application or the pension age (6(4)), and the duty ends
  from the 1st of the month after the application (5(7)).

**Questions for the owner, all before people see payroll (KV-192).** The program has taken the option in brackets, and the screens say where the law is
not plain:
1. «The salary is not enough for the premium»: compared with what is left after income tax, social payment and stamp duty (taken), or with the
   accrued salary. The payer differs only for very small salaries.
2. Whether 4,800 ֏ of part 9 (December 2026) and the whole rate of part 9.2 are withheld from the salary (taken) — the law says «withheld» only
   about 2,000 and 4,800 of part 9.1.
3. The first month for those hired after November 2026: the month after the first one with a salary, not before February 2027 (taken), or one month
   later: 45(1)(6) «ա», second sentence, speaks of returns filed «as of» a month. In the form it is only a suggestion.
4. Whether the withheld premium reduces the base of income tax: no (taken); the Tax Code, 147(1)(29), names premiums paid «for a person».
5. An employee who paid the premium for 2026 as an ИП: the law gives no number; the form says «check with your accountant».
6. All words of these screens, on shots in three languages.

**2026-12-28, ՊԵԿ has answered letter 4: ԿՊ//3-3/17289-2026 of 2026-12-26** (in full: [docs/letters/README.md](../letters/README.md),
«ՊԵԿ: письмо 4»). KV-148b is closed. What follows, for KV-148c and KV-148d. Companies and payroll stay hidden
(the owner's decision, 2026-12-28).

- **Answer 1: no yearly profit-tax return.** A company on turnover tax is not a payer of profit tax and files no such return (Tax Code,
  article 253, part 2). So the line «на всякий случай» goes: `DeadlineProfitReturnWhy`, `AnnualProfitReturn`,
  `AnnualProfitReturnDeadline` and the deadline itself for a year wholly on turnover tax; `Kind::ProfitReturn` stays only for a year in which
  the company left the regime (`payer`). Income of article 109, part 4 outside article 256 is no base for a payer of turnover tax. The letter
  becomes a source of the record `profit_return`.
- **Answer 2: the share of 20 %** ties both, the company and the ИП, from the day of the registration or of the share: neither can be on
  turnover tax or micro. The words for an ИП are confirmed as they are; the question of the company's profile stays.
- **Answer 3: nothing about a director who is a member.** Variant Б stays: the director's salary is by choice. New for the words of the
  employee's form: the application before 14:00 of the same day when the work starts on the day of hiring.
- **Answer 4 and the law ՀՕ-500-Ն** (arlis 235602, new edition of ՀՕ-459-Ն 235730; read 2026-12-28, checked by `law-researcher` and
  `refuter`). The premium of an employee is 10,800 ֏ a month, and who pays it depends on **when the employee was insured**:

  | Employee | Salary of the month, from each employer | From the salary | The employer | The state |
  |---|---|---|---|---|
  | **new**: 45(1)(6) «ա», 46(9.1) | up to 200,000 | 2,000 | 4,400 | 4,400 |
  | | 200,001 – 500,000 | 4,800 | — | 6,000 |
  | | from 500,001 | 10,800 ¹ | — | — |
  | **insured before**: 45(1)(3), (4), 46(9.2), from January 2027 | any | 10,800 ¹ | — | — |
  | the same, December 2026: 46(9) | up to 500,000 / more | 4,800 / 10,800 ¹ | — | 6,000 / — |

  ¹ The law says «100 % of the rate is due» and does not say «is withheld»: that the employee pays it is a conclusion.
  - *New* is who had a salary of 1 – 200,000 ֏ in November 2026 by the returns of 2026-12-25 and no status of an insured person: from the
    salary of **December 2026**. Without a salary in November (hired in 2027 too) — from the salary of the month **after** the first month with one.
  - *Insured before* is who had 200,001 ֏ or more in November 2025 or in a month of 2026: the premium does not go down with the salary for
    12 months. What comes after those 12 months, the law does not say.
  - No salary, or not enough, while the contract is in force — the employer pays (15(10)(1); 46(20.3)). Dismissed on the employer's initiative —
    the employer pays two more months, to the account of the Fund (15(10.1)).
  - The share of the state is named only for December 2026 and 2027 (46(17.1)): 2028 is a gap. Group 65+ is not in 9.1 and 9.2: the state pays.
  - A draft is being discussed (e-draft.am № 11177, 2026-12-11 – 2026-12-26, not a law): 9.1 and 9.2 from December 2026, 9.3 repealed.
  - For the app this is a new answer about the employee («insured before 2027 or not»), so it goes with the next raise of the format (KV-148e);
    without the answer the premium stays «не посчитано».
- **First request from outside the circle of friends** (2026-12-27): an accountant who offered their own clients asks about ՍՊԸ (KV-33a).

**Состояние на 2026-12-26** (из прежней сводной таблицы): нет — ждёт ответа ՊԵԿ на письмо 4 (подал человек 2026-12-10, зарегистрировано 2026-12-11 — Կ/61276-2026; срока ответа в квитанции нет — смотреть на e-request.am, ответ — почтой и бумагой; сверить перед этапом 6, а ответ на вопрос 4 — со строкой [15] справки: годовой расчёт налога на прибыль ООО, доля ИП в ООО, трудовой договор директора-участника, медстраховка работника с 2027 года) и человека: слова этапов 5а–5в, второе предложение о бухучёте и слова годовых ООО — на этапе 6 со снимками; сверка формы месячного расчёта в кабинете сделана 2026-12-11 (за ноябрь и декабрь — старая форма 189, кабинет под приказ N 727-Ն ещё не переделан; код не менять), человек повторит её перед этапом 6 и перед расчётом за декабрь (до 20.01.2027); этапы 1 (профиль и формат), 2 (налоги и сроки), 3 (документы), 4 (зарплата — ядро, задача 131 закрыта им), 5а (ООО в окне, формат 32), 5б (зарплата в окне) и 5в (числа месяца полями формы приказа ՊԵԿ N 300-Ն, правила 2026.16) сделаны в 0.0.258, 0.0.259, 0.0.261, 0.0.262, 0.0.263, 0.0.264 и 0.0.265; следующий — 6, запуск; ООО и зарплата людям не видны до этапа 6 (зарплата — до ответа ՊԵԿ о медстраховке; пункт политики о данных работника — на сайте с 0.0.309, 2026-12-24); ставка 10 % НИОКР — задача 165

- **Объём:** L — ՍՊԸ на налоге с оборота «рядом с бухгалтером» (выбор
  человека 2026-12-04), шестью этапами (решение человека 2026-12-07; ниже,
  «Этапы»), с зарплатой директора — этап 4 (задача 131, закрыта им в 0.0.262); полный
  бухгалтерский учёт ՍՊԸ — больше L: другой продукт
- **Приоритет:** высокий — заказ человека 2026-12-07: ՍՊԸ начинаем сейчас,
  по этапам, одна сессия — один этап (до того — низкий, «после строки 0.3»)
- **Строка плана:** 1.2 «Новые правовые формы»
- **README:** да — строка плана 1.2 и «Чего нет в первой версии», на этапе 6
- **Слои и файлы:** форма профиля — `crates/core/src/model/profile.rs`
  (`LegalForm`, `Director`, `ProfileData::full_name`, `keep_unshown`,
  с 0.0.258), список ИП конторы — `crates/core/src/model/office.rs`
  (`Ip::copy_profile`), слияние по полям — `crates/core/src/format/fields.rs`
  (`APART`), что ООО не видно — `crates/app/tests/llc_hidden.rs`; дальше —
  профиль и реквизиты
  продавца (`crates/core/src/model/profile.rs`), налоги и сроки
  (`crates/core/src/tax/`, файл правил `crates/core/rules/am.json`),
  документы (`crates/core/src/doc/`), формат данных (`crates/core/src/format/`,
  `FORMAT_VERSION`), лицензия (`crates/core/src/license.rs` — ключ на
  ՀՎՀՀ), окно (`crates/app/src/ui/`), лендинг и калькулятор
  (`crates/sw/src/landing.rs`, `crates/core/src/tax/example.rs`)
- **Опирается на:** —

### ЗАЧЕМ

Решение человека 2026-12-04: Kvartik расширяется новыми правовыми формами
Армении, а не новыми странами. Грузия (задача 39) и Казахстан, Узбекистан,
Сербия (задача 45) из плана убраны и закрыты этим решением; строка плана
1.2 «Грузия» стала «Новые правовые формы». Сейчас программа — только для ԱՁ
на налоге с оборота и микропредпринимательстве (README: «ООО, плательщиков
НДС, зарплаты и работников» в первой версии нет). Прочтение агента: закон,
ՊԵԿ, три языка и каналы продаж у новой формы — те же, что у ԱՁ, а у новой
страны всё это своё.

### ЭТАПЫ

**Решение человека 2026-12-07** (меняет решение 2026-12-04 «после строки
0.3», ниже): начинаем ՍՊԸ на налоге с оборота, вариант «рядом
с бухгалтером», сейчас — по этапам, одна сессия — один этап. Задача 148
одна и остаётся в реестре до последнего этапа: на новые задачи её не
дробить. Пока не сделан последний этап, пользователи ООО не видят: ни
выбора формы в окне, ни слов на лендинге (держит тест
`crates/app/tests/llc_hidden.rs`, с 0.0.258: код окна, сайта, калькулятора
и рамки помощника не называет иной формы, чем ԱՁ, не зовёт `Key::LlcName`,
а заметки «Что нового» не называют ООО ни на одном языке); каждая версия —
зелёная и выкладывается как обычно. Письма Минюсту, ՊԵԿ и Armstat —
по-прежнему не подавать (ниже, «Черновики писем»), кроме письма 4 ՊԵԿ:
его подаёт человек сам после своего «да» (решение 2026-12-08).

**Требование человека 2026-12-07:** в одной программе бухгалтер с «Pro»
ведёт несколько ՍՊԸ вместе с ԱՁ — как сейчас несколько ԱՁ: отдельные базы,
сводка сроков и платежей по всем, одна резервная копия на всех. Заложено
с этапа 1: форма — у профиля каждой базы, а список ИП конторы называет
ՍՊԸ с формой. Сколько мест «Pro» занимает ՍՊԸ — предложить на этапе 6,
решает человек.

1. **Профиль и формат — сделан в 0.0.258 (2026-12-08).** У профиля поле
   `form` — правовая форма (`LegalForm`: `ie` по умолчанию, `llc`;
   `#[serde(default)]`) и `director` — директор ՍՊԸ, подписант: имя
   и должность на трёх языках (`Director`); формат данных 30. У ՍՊԸ
   `name` — название без формы, а форму к нему пишет ядро
   (`ProfileData::full_name`, `Key::LlcName`): «Օրինակ» ՍՊԸ, ООО «Пример»,
   “Example” LLC — слова формы, как пишет ՊԵԿ, порядок и кавычки — языка,
   неразрывный пробел (выбор агента; поправить — правкой ключа); кавычки,
   вписанные вокруг названия, второй парой не встают; название длиннее
   `MAX_LLC_NAME_CHARS` (280 знаков) — порча. У ԱՁ имя — как его вписал
   человек, с «ԱՁ», как раньше. «Без `Person`»: у ՍՊԸ года рождения, пенсии
   и проживания быть не может (`Person::is_personal`), а у ԱՁ — директора:
   и то и другое — порча при чтении и отказ `Profile::save`
   (`ProfileError::NotOfForm`); день регистрации, заявления о налоге
   с оборота и остановки остались в `person` — они не о человеке (что
   у ՍՊԸ значат остановки — этап 2). Несколько баз: у каждой базы конторы
   своя форма, список ИП копирует имя с формой (`Ip::copy_profile` —
   `full_names`), слияние по полям сливает `form` и `director` каждое
   само по себе (`fields::APART`). Перевод v29 → v30 — значение по
   умолчанию (профиль прежних версий — ԱՁ без директора), а не функция
   миграции: поля не переименованы и не убраны (Правило 2); держат его
   тест `profiles_without_form_still_read` и образцы копии 0.0.243 и 0.0.258
   (`crates/core/tests/backups/`; в образце 0.0.258 — база ՍՊԸ рядом с ԱՁ,
   положенная из DevTools: окно ՍՊԸ не заводит). Форма профиля окна формы
   и директора не правит — `ProfileData::keep_unshown` берёт их из профиля
   транзакции записи, а новый профиль — ԱՁ: сохранённая форма профиля ՍՊԸ
   не делает его ԱՁ (браузерный тест
   `an_llc_profile_keeps_its_form_through_the_profile_form`). Тесты ядра:
   `an_llc_profile_is_pinned_and_named_with_its_form`,
   `an_ie_name_is_as_typed`, `llc_quotes_are_not_doubled_and_no_name_is_no_name`,
   `the_longest_llc_name_keeps_its_form`, `profiles_without_form_still_read`,
   `data_of_the_other_form_is_corruption`, `the_form_keeps_what_it_does_not_show`,
   `an_llc_is_listed_with_its_form_next_to_an_ie`. До этапа 2 расчёт формы
   не знает: профиль ՍՊԸ считается как ԱՁ (годовые платежи «за себя» встали
   бы и у него), а до этапа 3 документ пишет продавцом название без формы
   (`Seller::from_profile` берёт `name`) — людей это не касается, пока ՍՊԸ
   в окне не завести.
2. **Налоги и сроки ՍՊԸ — сделан в 0.0.259 (2026-12-08).** Закон сверен по
   тексту arlis 2026-12-08 (230455 — НК, 230046 — ՀՕ-245-Ն, 224823 —
   ՀՕ-244-Ն, 230432 — ՀՕ-459-Ն; главный агент по скачанному тексту и
   `law-researcher` независимо): налог квартала, закрытие, шаги, числа для
   расчёта и сроки кварталов — общие с ԱՁ; заявление новой организации — до
   20-го дня после дня **госрегистрации** (ст. 254, ч. 1, п. 2; у ԱՁ — учёта;
   день — `person.registered`; без заявления — НДС, ст. 59, ч. 1, п. 2);
   остановка — у любого «հարկ վճարողը», за полные отчётные периоды внутри
   неё расчётов нет (ст. 53, ч. 8) — у ՍՊԸ это кварталы, а налога 5 000 ֏
   в месяц, который она снимает у ԱՁ, у него нет. Годовых платежей «за себя»
   нет (`ProfileData::pays_for_self`, `annual::Annual::own`): 5 000 ֏ —
   только ԱՁ (ст. 125, ч. 3), гербовый сбор — физлица, ԱՁ, нотариусы
   (ՀՕ-245-Ն, ст. 11, ч. 1), соцплатёж — работники, нотариусы, ԱՁ (ՀՕ-244-Ն,
   ст. 5, ч. 1, п. 1), медстраховка — «на человека» (ՀՕ-459-Ն, ст. 13, ч. 1).
   Связанность (ст. 30, ч. 1, п. 1–2) — поле профиля `related` (формат 31,
   `model::profile::Related`): «нет», «есть с такого-то дня» или «не ответил»;
   с дня связи до конца года и в следующие годы налога с оборота
   и микропредпринимательства нет (ст. 254, ч. 3, п. 5; ст. 255, ч. 1, п. 3;
   ст. 267, ч. 5, п. 6; ст. 268, ч. 1, п. 3 — `turnover::Leaving::Related`),
   кварталы до дня — обычные; без ответа квартал неполон (`Gaps::related`).
   Первая версия этапа считала «да» без дня с 1 января всех лет — ревью
   (reviewer-tax) показало, что тогда все закрытые кварталы «расходились»
   с поданным, а срок квартала до связи пропадал, — поэтому ответ с днём.
   Слова (`AnnualOrganization`, `AnnualProfitReturn`, `AnnualOrganizationShort`,
   `TaxRelatedUnknown`, `TaxLeftRelated`) — предложение агента, в отчёте
   сессии 2026-12-08; **решает человек**. Вопрос профиля о связанности —
   ключом на этапе 5 (форма). Образец копии 0.0.259 — ՍՊԸ «есть
   с 2026-12-05». Тесты ядра: `related_parties_close_turnover_tax_to_an_llc`,
   `an_llc_has_no_annual_payments_for_itself`,
   `an_llc_has_quarters_and_the_application_only`,
   `an_llc_stops_applies_and_closes_like_the_law_says`,
   `an_llc_row_has_no_annual_payments`,
   `llc_profiles_without_an_answer_still_read`; браузерный —
   `an_llc_has_no_annual_payments_and_is_asked_about_related_parties`.
   **Ждёт человека — годовой расчёт налога на прибыль (ст. 134, ч. 1; срок
   20 апреля):** прямой нормы, подаёт ли его ՍՊԸ на налоге с оборота, нет.
   Чтение А (буквально): ՍՊԸ — «резидентный плательщик налога на прибыль»
   (ст. 103, ч. 1, п. 1; плательщиков налога с оборота среди исключений
   ч. 2 нет), ст. 134, ч. 1 исключений не делает — расчёт каждый год, хоть
   с базой 0; налог с оборота заменяет налог на прибыль за деятельность
   объекта ст. 256 (ст. 253, ч. 1–2; ст. 8, ч. 3, п. 1), другие налоги —
   в общем порядке (ст. 263, ч. 1; ст. 8, ч. 4), освобождение — только от
   авансов (ст. 263, ч. 2, п. 1). Чтение Б (бухгалтер, ответ 2) — только при
   доходе вне ст. 256. По ответу не кодировано (решение человека 2026-12-08:
   где закон расходится с ответом — записать и спросить): в сроках его нет,
   экран годовых ՍՊԸ говорит, что закон прямо не говорит. Решит человек: А —
   срок у всех ՍՊԸ (запись правил `profit_return` с источником, как отчёт
   микро — «лишний срок безопаснее пропущенного»); Б — вопрос в профиле или
   экране о доходе вне ст. 256 и срок по нему; или письмо ՊԵԿ (подаёт
   человек).

   **Решения человека 2026-12-08 по отчёту этапа 2 — в коде в начале
   этапа 3:**
   1. Годовой расчёт налога на прибыль — **вариант А**: срок у всех ՍՊԸ на
      налоге с оборота, а слова не говорят, что закон его требует: закон
      прямо не говорит. Слова предложены в отчёте сессии 2026-12-08 (ключи
      `DeadlineProfitReturn` и `DeadlineProfitReturnWhy`, добавка
      к `AnnualProfitReturn`) — **решает человек**. И **вариант В**: письмо
      ՊԵԿ — черновик 4 ниже, в «Черновиках писем», два вопроса: этот
      и связанность ԱՁ с долей 20 % и больше в ՍՊԸ (ответ бухгалтера 3).
      Подаёт человек сам после своего «да» (меняет решение 2026-12-07
      «письма не подавать» только для этого письма); ответ ՊԵԿ — сверить
      перед этапом 6.
   2. Слова этапа 2 — «да» (`AnnualOrganization`, `AnnualProfitReturn`,
      `AnnualOrganizationShort`, `TaxRelatedUnknown`), кроме «Уход по
      связанности» (`TaxLeftRelated`): статьи — полностью, а «в следующие
      годы не может» — только пока связь есть (ст. 254, ч. 3 — условие
      статуса, ст. 255, ч. 1, п. 3 — уход до конца года; сверено по тексту
      arlis 230455 2026-12-08). Полный текст на трёх языках — в отчёте
      сессии 2026-12-08, **решает человек**; предложение агента добавляет
      заявление об уходе в 20 дней (ст. 255, ч. 2), как у ухода по порогу
      (`TaxLeftThreshold`). Модели это нужно тоже: `Related` знает только
      день начала связи, и связь, которая кончилась, нечем сказать — ответ
      «нет» вернул бы кварталы связи обычными. Предложить на этапе 3 день
      конца связи, а с года после него — налог с оборота только по
      заявлению до 20 февраля (ст. 254, ч. 1, п. 1); решает человек.
   3. «Related parties» сверено по английскому тексту НК на arlis
      (https://www.arlis.am/en/acts/229632, «Active (01.01.2018-till
      now)», с изменениями по HO-487-N от 17.12.2025; скачан curl
      и сверен по словам 2026-12-08): ст. 30 — «Related organisations
      and/or natural persons», ч. 1 — «shall be considered to be related»,
      ст. 254, ч. 3, п. 5 — «considered to be related», ст. 267, ч. 5, п. 6 —
      «considered as related»; «related parties» в кодексе — только в ст. 351,
      ч. 3, п. 1, «related persons» — заголовок ст. 362 (трансфертное
      ценообразование). Русский перевод (arlis 229614) — «взаимосвязанные»,
      как в окне. Английские `TaxRelatedUnknown` и `TaxLeftRelated` пишут
      «related parties» — термин кодекса «related»: предложение в отчёте
      сессии 2026-12-08, решает человек (CLAUDE.md, «Термины»).

   **Решения человека 2026-12-08 по словам этих пунктов** (второе сообщение
   того же дня; сделаны в 0.0.261, ниже — этап 3):
   1. Срок годового расчёта ՍՊԸ — название «да» («Годовой расчёт налога на
      прибыль за {} год»); строка под сроком: «Срок — на всякий случай:
      закон прямо не говорит, подаёт ли этот расчёт ООО на налоге с оборота
      (НК, ст. 134, ч. 1). Сверьте с бухгалтером.»; на экране годовых — без
      даты в словах: «Срок на всякий случай — на экране «Сроки».» (дата —
      только из файла правил).
   2. «Уход по связанности» — «да», но вместо «Заявление подают в 20 дней»
      назвать, какое заявление (ст. 255, ч. 2): по тексту arlis 230455
      (сверено 2026-12-08) — «հայտարարություն՝ նշելով շրջանառության հարկ
      վճարող համարվելուց դադարելու համապատասխան հիմքը և օրը», до 20-го дня
      после дня связи включительно, и подаёт его плательщик налога
      с оборота: у ухода с микропредпринимательства своего заявления нет
      (ст. 268). Армянский и английский тексты — в отчёте сессии 0.0.261,
      **решает человек**.
   3. Английский термин — «is considered related to other organizations or
      persons (Tax Code, Art. 30(1))», как «considered to be related»
      кодекса (`TaxRelatedUnknown`, `TaxLeftRelated`).
   4. День конца связи — не на этапе 3, а на этапе 5, вместе с обязательным
      подъёмом формата: формат меняется один раз.
   5. Письмо 4 ՊԵԿ — «да», подаёт человек сам; день подачи и входящий номер
      он сообщит (ниже, «Черновики писем», п. 4).
3. **Документы — сделан в 0.0.261 (2026-12-08).** Сначала — решения
   2026-12-08 выше: срок годового расчёта налога на прибыль у каждого ՍՊԸ
   за год на налоге с оборота — запись правил `profit_return` (НК, ст. 134,
   ч. 1, сверено по тексту arlis 230455 и 219122 2026-12-08; версия правил
   2026.14), `deadlines::Kind::ProfitReturn` со строкой «на всякий случай»
   (`deadlines::notes`) — на экране сроков, в напоминании и личном
   календаре, у ԱՁ и в общем календаре его нет; слова «Уход по связанности»
   и английский термин. Документы: продавец выпущенного — имя с формой
   (`Seller::from_profile` берёт `ProfileData::full_names`) и директор на
   день выпуска (`Seller::director`, `skip_serializing_if`: у ԱՁ ключа нет,
   документы ԱՁ — те же байты); в акте под линией подписи исполнителя —
   директор должностью и именем (`Key::PdfSignatory`, `doc::sheet`), под ним
   — от чьего имени, места печати нет; выпуск проверяет имя с формой
   (название из одних кавычек — `NoSellerName`). **Формат данных не
   поднят** (решение агента по решению 4 выше: формат меняется один раз):
   ключ `director` в копии реквизитов встаёт только у ՍՊԸ, которых окно не
   заводит, а этап 5, поднимая номер, называет и его (шапка
   `format::FORMAT_VERSION`, версия 31). Файл ՊԵԿ у ՍՊԸ: связь с дня услуги
   или раньше — файла нет (`AccDocError::Related`), ответа нет — «нет
   значения» (`AccDocError::RelatedUnknown`), «нет» или связь позже —
   файл с «Հարկման հատուկ համակարգ». Слова `PdfSignatory`,
   `SettleFileRelated`, `SettleFileRelatedUnknown` — предложение агента,
   решает человек. Тесты ядра: `an_llc_issues_with_its_form_and_its_director`,
   `an_llc_act_is_signed_by_its_director`, `an_llc_file_follows_its_related_answer`,
   `an_llc_files_the_profit_return_just_in_case`,
   `an_llc_has_quarters_the_application_and_the_profit_return`; браузерный —
   `an_llc_has_no_annual_payments_and_is_asked_about_related_parties` (срок
   на экране сроков). Подписанта, когда директор не вписан, акт не
   требует: под линией — имя ՍՊԸ, подписант впишет себя рукой; обязателен
   ли директор в форме ՍՊԸ — этап 5, предложить. Ревью этапа: reviewer-data —
   находок нет (довод «формат не поднят» держится: ключ `director` у ԱՁ не
   пишется ни выпуском, ни слиянием, ни кодом передачи); reviewer-tax —
   исправлены: «Уход по связанности» в следующие годы называл днём связи
   1 января и от него — срок заявления (теперь `Leaving::Related(день из
   профиля)`), экран годовых обещал срок «на экране «Сроки»» и в годы, где
   его нет (теперь `Annual::profit_return`, ключ
   `AnnualProfitReturnDeadline`), «մինչև» в армянском `TaxLeftRelated`, «на
   день этой услуги» в `SettleFileRelated`, лишний ՀՕ-310-Ն в источнике
   записи (он правил ч. 5 ст. 134, а ч. 1–4 в редакциях 219122 и 230455 те
   же). **Ждёт человека** (находка 3): у ՍՊԸ, ушедшего с налога с оборота
   посреди года (связь, порог, код), срок расчёта за этот год стоит со
   строкой «на всякий случай», а с дня ухода оно — плательщик налога на
   прибыль и расчёт, по прочтению агента, подаёт точно; нужны ли таким
   годам другие слова — решает человек. И мелочь: файл ՊԵԿ без профиля
   (нечитаемый) связь ՍՊԸ не проверяет — как и коды закрытия до этапа 3.

   **Решения человека 2026-12-08 по отчёту этапа 3** (сделаны в 0.0.262):
   1. «Уход по связанности»: английский — «да»; армянский — «да» с правкой
      словами закона, как в английском: «{}-ից ՍՊԸ-ն համարվում է
      փոխկապակցված (Հարկային օրենսգիրք, հոդված 30, մաս 1)՝ այդպես է
      նշված պրոֆիլում։» и «…իսկ հաջորդ տարիներին չի կարող այդպիսին
      լինել, քանի դեռ փոխկապակցվածությունը կա։».
   2. Слова этапа 3 — подпись директора в акте (`PdfSignatory`), файл ՊԵԿ
      при связи и без ответа (`SettleFileRelated`, `SettleFileRelatedUnknown`)
      — «да».
   3. Год ухода ՍՊԸ с налога с оборота посреди года — «да» строке агента:
      «С {день} ООО — плательщик налога на прибыль: расчёт за этот год
      подают (НК, ст. 103, ч. 1, п. 1; ст. 134, ч. 1). Сверьте
      с бухгалтером.» (`DeadlineProfitReturnPayer`, под сроком —
      `Kind::ProfitReturn { payer }`, и на экране годовых платежей этого
      года — `Annual::profit_payer`). Год целиком на общем режиме — без
      срока: налоги считает бухгалтер.
   4. Формат без подъёма до этапа 5 — «да».
   5. Директор в форме ՍՊԸ на этапе 5 — обязательный: имя на трёх языках;
      должность заранее заполнена «Տնօրեն / Директор / Director», её можно
      поменять.
4. **Зарплата — сделан в 0.0.262 (2026-12-08), ядро; задача 131 закрыта
   этим этапом** (решение человека 2026-12-07: зарплата делается этапом 4;
   первый случай — директор ՍՊԸ, тот же расчёт — ԱՁ с работником). До
   кода — сверка ответа бухгалтера 4 по тексту ТК, закона об ООО и закона
   о минимальной зарплате (ниже, «Ответы бухгалтера», п. 4). Сделано:
   работник (`model::payroll::Employee` — только имя, дни приёма
   и увольнения, как платит соцплатёж: `Social` со ступенью, 5 % без
   ступени, не платит; не ответил — «не посчитан») и зарплата месяца
   (`Salary` — начисленное, драмы, одна живая на работника и месяц, только
   в месяц работы); удержания месяца (`tax::payroll::Withholding`, `Month`)
   по записям правил с источником (версия правил 2026.15; сверено по
   тексту arlis 230455, 224823, 230046, 218648, 172160, 172110 2026-12-08):
   подоходный налог 20 % (НК, ст. 29, ч. 1; ст. 150, ч. 1; ст. 151, ч. 1;
   ст. 152, ч. 1), соцплатёж 5 % / 10 % минус 25 000 ֏, 5 % у вступившего
   по заявлению, ничего со части сверх 15 минимальных зарплат (ՀՕ-244-Ն,
   ст. 5, ч. 1; ст. 6, ч. 2, 3, 6, 7; ст. 7, ч. 1–2; минимум 75 000 ֏ —
   ՀՕ-66-Ն, ст. 1; ՀՕ-501-Ն, ст. 1, 5), гербовый сбор 1 000 / 15 000 ֏
   (ՀՕ-245-Ն, ст. 9, ч. 1, п. 5 «ա»; ст. 11, ч. 1, п. 1; ст. 12, ч. 1, п. 1;
   ст. 13, ч. 1; ст. 14, ч. 1–3; шкала с 2026 года — ՀՕ-477-Ն, ст. 2),
   лумы отбрасываются (НК, ст. 318, ч. 1); срок месячного расчёта
   и уплаты — до 20-го следующего месяца с переносом за каждый месяц, когда
   работник работал (`deadlines::payroll`, `Kind::Payroll`; НК, ст. 156,
   ч. 1; ст. 158, ч. 1). Виды `employee` и `salary` — в `backup::KINDS`
   **без подъёма формата** (решение человека 2026-12-08: как на этапе 3,
   если записи у людей появиться не могут): окно их не заводит (тест
   `llc_hidden.rs`, `the_window_and_the_site_keep_no_payroll`), этап 5
   называет их, поднимая номер. **Медстраховку работника программа не
   считает** — решает человек (ниже, этап 5). Тесты ядра: случаи,
   посчитанные руками (`withholdings_follow_the_law_case_by_case`),
   `what_is_unknown_stays_unknown`,
   `a_month_sums_its_employees_and_names_who_is_missing`,
   `payroll_months_are_due_by_the_20th`, `model::payroll`,
   `employees_and_salaries_are_kinds_of_a_base`. Ревью этапа: reviewer-data
   — находок нет (довод «формат не поднят» держится; замечания для окна —
   этап 5); reviewer-tax — исправлены: гербовый сбор у иностранца без права
   проживания (ՀՕ-245-Ն, ст. 11, ч. 2, п. 3 — вариант `Social::Foreigner`,
   а без ответа сбор «не посчитан»), «на руки» и полнота месяца без
   медстраховки — «не посчитано», а без неё — отдельно и так названо, день
   принятия ՀՕ-501-Ն (07.12.2022), кто посчитал случаи тестов, слова о сроке
   месяца без начисления (выбор программы, а не закон); вопросы — отказ от
   предела соцплатежа (ст. 6, ч. 11) и поправки ст. 150 НК 2027 года — ниже,
   этап 5. Глазной тест смены языка (`ui/tests.rs`) не считает больше
   оставшимися от прежнего языка вставки, помеченные своим `lang`: армянский
   акт «Նվազագույն ամսական աշխատավարձի մասին» на экране «О программе»
   совпал куском с шаблоном `CalcHealthMonthly`.
   **Решения человека 2026-12-08 по отчёту этапа 4** (сообщение 2026-12-09):
   1. Директор ՍՊԸ — **вариант Б**: зарплата директора по выбору, и слова
      не говорят, что она обязательна. Вопрос — в черновик письма 4 ՊԵԿ
      (ниже, «Черновики писем», п. 4, вопрос 3; письмо ещё не подано):
      обязано ли ՍՊԸ заключить с директором-участником трудовой договор
      и платить ему зарплату (закон ՀՕ-252, ст. 43, ч. 1; ТК, ст. 13, ч. 1
      и ст. 109, ч. 4; сверено по тексту arlis 218832 и 227661 2026-12-09).
      Ответ «обязано» — до этапа 6 переделать на вариант А.
   2. Минимум зарплаты при неполном времени программа не проверяет; у поля
      зарплаты — «по отработанному времени, не ниже минимума (ТК, ст. 179,
      187)».
   3. Медстраховка работника — вопрос 4 того же письма: с 2027 года взнос
      10 800 ֏ удерживается из зарплаты работника или его платит
      работодатель (ՀՕ-459-Ն, ст. 13, ч. 1; ст. 14, ч. 3 и 9; ст. 15, ч. 1;
      ст. 45, ч. 1, п. 6 и 8 — сверено по тексту arlis 230432 2026-12-09:
      ч. 3 ст. 14 — «վճարվում է … վարձու աշխատողների կողմից», ч. 9 —
      работодатель «կարող է» платить за работника). До ответа «на руки» —
      «не посчитано», как сейчас.
   4. Отказ работника от предела соцплатежа (ՀՕ-244-Ն, ст. 6, ч. 11) — не
      спрашивать; программа его не знает, и это сказано словами (этап 5б).
   5. Зарплата ԱՁ раньше этапа 6 — **да**: экран — на этапе 5, отдельно от
      выбора ՍՊԸ, но людям — только после ответа ՊԵԿ о медстраховке. Пункт
      о данных работника — в политике на сайте с 0.0.309 (2026-12-24).
   6. Слова: срок месячного расчёта — «да», если форма в системе ՊԵԿ
      называется так, иначе — её официальным названием (сверка — этап 5а,
      ниже); строка года ухода по-армянски и по-английски — «да», ссылкой
      вместо «(…)»: «Հարկային օրենսգիրք, հոդված 103, մաս 1, կետ 1. հոդված
      134, մաս 1» / «Tax Code, Art. 103(1)(1); Art. 134(1)» — так она
      и стоит с 0.0.262 (`DeadlineProfitReturnPayer`).
   7. Бета, 2026-12-09 — в задаче 33.

   **Этап 5 — тремя сессиями** (предложение агента 2026-12-09 по слову
   человека «если этап не помещается в одну сессию — предложи, как
   разделить»; решает человек): **5а** — подъём формата (один, со всем
   отложенным с этапов 1–4: ключ `director` реквизитов документа, виды
   `employee` и `salary`, день конца связи) с образцом копии и тестом и ՍՊԸ
   в окне — выбор формы при создании базы, спрятанный до этапа 6, форма
   профиля ՍՊԸ с обязательным директором, вопрос о взаимосвязанных лицах
   с днём начала и конца, слова `NotOfForm`, строки, которые у ՍՊԸ говорят
   «ИП», слова о бухучёте; **5б** — зарплата в окне (ниже, «Зарплата
   в окне») без нового номера формата: всё, что ей нужно, — в номере 5а;
   **5в** — числа месяца полями формы ՊԵԿ, когда форму сверят в кабинете.
5. **Окно.** **5а сделан в 0.0.263 (2026-12-09)**: формат 32 — единственный
   подъём (ключ `director` документа ՍՊԸ, виды `employee` и `salary` и новый
   вариант ответа о связи `Related::Ended(Link { since, until })` с днём
   конца — `{"ended":{"since":…,"until":…}}`, `deny_unknown_fields`, конец не
   позже начала — `ProfileError::LinkBackwards`); ՍՊԸ в окне: выбор формы
   у нового профиля — `crates/app/src/ui/legal_form.rs`, открыт только
   браузерным тестам (`LLC_OPEN` = `cfg!(test)`; тест `llc_hidden.rs` держит,
   что вариант ՍՊԸ окно называет только там и только за этой строкой),
   смены формы нет; форма профиля ՍՊԸ — название без формы (вписанную форму
   и длину сверх `MAX_LLC_NAME_CHARS` поле называет, `names_its_form`),
   директор обязателен (имя на трёх языках, должность заранее), «Об
   организации» вместо данных человека — день госрегистрации, заявление,
   вопрос о связи «нет / да / были, связь кончилась» с днями, остановки; итог —
   имя с формой, директор, «Об организации», слова о бухучёте
   (`LlcAccounting`); `NotOfForm` своими словами (`ProfileNotOfForm`) —
   и в обе стороны: форма, чья правовая форма не та, что у профиля
   транзакции, не сохраняется (ревью reviewer-data: форма ԱՁ поверх ՍՊԸ из
   другой вкладки стёрла бы директора и ответ). Связь, которая кончилась:
   год появления закрыт до конца, год со связью на 1 января — целиком (НК,
   ст. 255, ч. 1, п. 3; ст. 254, ч. 3, п. 5; ст. 59, ч. 1, п. 1), с первого
   года без неё — налог с оборота и слова о заявлении до 20 февраля
   (`TaxAfterRelated`, не в году микропредпринимательства) — **прочтение
   агента, решает человек**; уход по связи, которая кончилась, — своими
   словами с днями (`TaxLeftRelatedEnded`, ревью reviewer-tax). Слова,
   которые у ՍՊԸ говорили «ИП», — ключами `…Llc` (квартал до госрегистрации,
   заявление и его срок, уход, числа, перечень сроков, правила годовых,
   файл ՊԵԿ; `HomeProfileMissing` — общий, без «ИП»); **не сделаны**
   заголовок экрана «Профиль ИП» и слова экрана ИП конторы («ИП
   в программе», «Добавить ИП») — их видят все, и они — к словам запуска,
   этап 6. Срок месячного расчёта (`DeadlinePayroll`) — официальное название
   формы по приказу ՊԵԿ N 300-Ն, п. 1, пп. 1 (arlis 233975, сверено
   2026-12-09). Слова этапа 5а — предложение агента (в отчёте 0.0.263),
   **решает человек**. Ревью: reviewer-data — 1 находка (исправлена) и
   замечание о длине названия (исправлено); reviewer-tax — 7 замечаний,
   refuter подтвердил 3 (слова ухода по связи, которая кончилась; подсказка
   в году микро; длина названия), исправлены; 4 опровергнуты, а слова по
   ним (`RelatedAbout` словами ст. 30, ч. 1; `LlcAccounting` без «если» как
   условия; оговорка «какой это день по закону» у дня конца связи)
   поправлены как предложение. Тесты ядра:
   `a_link_that_ended_closes_only_its_years`,
   `a_link_that_ended_is_read_and_checked`,
   `a_form_typed_into_the_name_is_found`, `sample_v32_is_pinned`,
   `plain_sample_v32_is_pinned`, `an_llc_file_follows_its_related_answer`;
   браузерные — `crates/app/src/ui/tests/llc.rs` (ՍՊԸ через форму, формы
   разных вкладок в обе стороны, слова связи, которая кончилась). Образец
   копии 0.0.263 — `crates/core/tests/backups/v32/`. **Следующий — 5б:**
   зарплата в окне (ниже, «Зарплата в окне»; у поля зарплаты — «по
   отработанному времени, не ниже минимума (ТК, ст. 179, 187)», решение
   человека 2026-12-08), без нового номера формата; потом 5в — числа месяца
   полями формы ՊԵԿ, когда форму сверят в кабинете.

   **Решения человека 2026-12-09 по отчёту этапа 5а** (сделаны в 0.0.264):
   1. Деление этапа 5 на 5а, 5б, 5в — «да».
   2. Связь, которая кончилась, — прочтение агента «да» (год появления
      закрыт до конца, год со связью на 1 января — целиком, с первого года
      без неё — налог с оборота). Для первого года без связи — спрашивать
      день заявления о налоге с оборота, как у ухода
      с микропредпринимательства, если это не меняет формат данных;
      меняет — пока предупреждение, а вопрос — к следующему подъёму формата.
      **Меняет** (решение агента по этому слову): день — новое поле профиля,
      как `turnover_after_micro` (формат 29), а прежние версии такое поле
      молча выбросили бы (Правило 2), — поэтому в 0.0.264 остаётся
      предупреждение `TaxAfterRelated` (как в 0.0.263), а поле дня — в список
      «К следующему подъёму формата» (ниже).
   3. Связь снова после конца — не запрещать, а сказать у поля, что ответ
      откроет прошлые закрытые годы: сделано (`RelatedAgainHint` — у вопроса,
      когда сохранена связь, которая кончилась, а выбран «да»; браузерный
      тест `an_llc_is_made_through_the_profile_form`). Слова — предложение
      агента: «Прежняя связь была с {} до {}. Ответ «да» с новым днём её
      заменит, и годы, которые она закрывала для налога с оборота,
      программа откроет: покажет их кварталы с налогом и сроками. Налоги тех
      лет считайте с бухгалтером.» — **решает человек**.
   4. «Взаимосвязанные лица» у ООО — словами закона, как в 0.0.263 — «да».
   5. Слова о бухучёте (`LlcAccounting`) — первое предложение «да»; второе,
      о зарплате, переписано в 0.0.264 под то, что программа считает
      (медстраховку — нет, до ответа ՊԵԿ): «Зарплату работников и директора,
      если ООО её платит, Kvartik считает на экране «Зарплата»: подоходный
      налог, соцплатёж и гербовый сбор, которые ООО удерживает как налоговый
      агент, и срок месячного расчёта; взнос медстраховки работника,
      отпуска, больничные и расчёт при увольнении — у бухгалтера.» —
      **решает человек**. Если на этапе 6 зарплата людям ещё закрыта, эти
      слова переписать.
   6. Пункт политики о данных работника — «да», с той же оговоркой, что
      у остальных данных. Русский текст (восстановлен агентом по отчёту
      0.0.263 с оговоркой): «Если вы ведёте в программе зарплату
      работников, их имена, дни приёма и увольнения, зарплата и ответ
      о соцплатеже хранятся так же — только в браузере вашего устройства.
      Программа никому их не отправляет — ни нам, ни третьим лицам, — кроме
      того, что вы сами спросите ИИ-помощника.» Армянский и английский —
      в отчёте 0.0.264; в `C:\dev\kvartik-legal-next` — после «да»
      человека на них.
   7. Остальные слова 5а — человек смотрит вместе со снимками на этапе 6.
   8. chromedriver 159.0.8154.59 поставлен человеком 2026-12-09
      (`%USERPROFILE%\.cargo\bin\chromedriver.exe`): браузерные тесты
      Chrome на машине снова идут (0.0.264).
   9. Приказ ՊԵԿ N 300-Ն — в список актов еженедельной сверки законов:
      сделано 2026-12-09 (вместе с ним — ՀՕ-66-Ն и ՀՕ-501-Ն о минимальной
      зарплате, на которые записи правил стоят с 0.0.262, а в списке их не
      было; и статьи НК 30, 103, 134, 150, 158).
   10. Задача 90 — путь к `.crt` по руководству VCR записан в её шагах
       человека, п. 3.

   **5б сделан в 0.0.264 (2026-12-09)** — зарплата в окне, формат тот же
   (32): виды `employee` и `salary` названы номером 32 в 0.0.263. Экран
   «Зарплата» (`crates/app/src/ui/payroll.rs`, `#/payroll`, внутри раздела
   налога) — у ԱՁ и ՍՊԸ, **людям не виден**: открыт только браузерным
   тестам — `PAYROLL_OPEN` = `cfg!(test)`; в сборке для людей нет ни строки
   на экране налога, ни раздела, адрес ведёт на главный, а код экрана
   компилятор выбрасывает (тест `llc_hidden.rs`,
   `payroll_is_open_only_to_tests`, — список файлов, которым можно называть
   зарплату, и строки, которыми каждый вход закрыт). Месяц стрелками —
   первым прошлый, пока срок его расчёта не прошёл; срок с переносом
   (`deadlines::payroll_month`); работники месяца с полем зарплаты (слова
   человека у поля) и удержаниями — подоходный налог, соцплатёж, гербовый
   сбор, взнос медстраховки «не посчитан», на руки без него; итог месяца
   и у кого зарплата не внесена; «Убрать зарплату месяца» — меткой всех
   живых записей месяца (замечание ревью этапа 4). Работники — форма (имя,
   дни приёма и увольнения, ответ о соцплатеже — четыре варианта или без
   ответа; у дня приёма — заявка о регистрации работника до начала работы,
   НК, ст. 156, ч. 2; штраф — ст. 412, ч. 1), «Убрать работника»
   и «Восстановить» — своей командой `Employee::restore` (замечание ревью
   этапа 4). Слияние полей работника — по-прежнему одним полем `data`: день
   увольнения и ответ о соцплатеже отдельно (`fields::APART`) агент сделал,
   но ревью reviewer-data 0.0.264 показало, что это меняет смысл моментов
   правки при том же формате 32 — 0.0.263 знает виды работника и потеряла бы
   при слиянии правку дня увольнения с новой версии, — поэтому строка убрана
   до следующего подъёма формата (ниже). Отказ от предела
   базы соцплатежа — словами (`PayrollSocialCap`, решение человека
   2026-12-08, п. 4). Сроки месячного расчёта — в общем списке сроков
   (`Books::employees`, `salaries`; `deadlines::between`): экран сроков
   с удержанным без медстраховки, напоминание на главном, личный календарь
   с суммой и словами о медстраховке, сводка конторы. Выгрузка — лист XLSX
   «Зарплата» года (`format::export::payroll_sheet`). Слова этапа 5б
   (экран, ответы о соцплатеже, календарь, лист) — предложение агента,
   **решает человек** (смотрит со снимками на этапе 6). Не сделано: числа
   месяца полями формы ՊԵԿ — этап 5в; медстраховка работника — ждёт ответа
   ՊԵԿ (письмо 4, вопрос 4); слова `DeadlinesMicroMonthly` («работников
   программа не ведёт») — переписать, когда зарплату откроют людям. Тесты
   ядра: `payroll_deadlines_are_in_the_list_and_the_reminders`,
   `the_personal_calendar_has_the_payroll_month`,
   `the_payroll_sheet_has_the_year_by_month`,
   `an_employee_is_created_edited_and_removed` (возврат),
   `a_month_sums_its_employees_and_names_who_is_missing` (суммы месяца),
   `a_paid_month_keeps_its_deadline_and_unreadable_staff_is_named`;
   браузерный — `employees_and_salaries_through_the_payroll_screen`
   (`crates/app/src/ui/tests/payroll.rs`). Ревью этапа: reviewer-security —
   находок нет (тест закрытия проверяет теперь и закрытое содержимое экрана,
   `page`); reviewer-data — 1 находка (исправлена: отдельное слияние полей
   работника убрано до подъёма формата, выше); reviewer-tax — 7 замечаний,
   refuter подтвердил 4, исправлены все 7: ответ о соцплатеже — на все
   месяцы, и подсказка это говорит (`SocialHint`; ответ с днём — к подъёму
   формата, ниже), «без вида на жительство» вместо «без права проживания»
   (`SocialForeigner`, как `ResidencyForeignWithoutStatus`), слова о месячном
   расчёте микропредприятия не встают рядом со сроками зарплаты,
   `AnnualOrganization` вслед за `LlcAccounting` — «считает на экране
   «Зарплата»» (предложение агента, решает человек), нечитаемые записи
   работников — месяц неполон, а экран сроков и календарь называют их
   (`Books::payroll_unreadable`, `Gaps::payroll`), срок у месяца с внесённой
   зарплатой, хоть день приёма потом сдвинули, у листа — причина «нет правил
   на месяц» (`ExportPayrollNoRule`) и «не внесена» только у кончившихся
   месяцев. Вопросы ревью к закону — разведка `law-researcher`, цитаты
   сверены главным агентом по скачанному тексту arlis 230455 («Գործում է
   (01.09.2026-մինչ օրս)») 2026-12-09: работодатель на
   микропредпринимательстве удерживает подоходный налог с зарплаты «Օրենսգրքով
   սահմանված կարգով» (ст. 269, ч. 2, п. 2) — ставкой ст. 150, ч. 1, 20 %;
   твёрдые 5 000 ֏ за работника были до 2023-06-30 (ՀՕ-450-Ն, ст. 5, 7, 8),
   поправки 2027 года (ՀՕ-385-Ն, ՀՕ-391-Ն, ՀՕ-83-Ն) этого не меняют — расчёт
   программы верен; заявка — «նոր աշխատողի գրանցման հայտ», до конца дня перед
   началом работы или до 14:00 дня приёма, иностранцу без статуса проживания
   не подаётся (ст. 156, ч. 2), штраф 250 000 ֏ — за выявленного проверкой
   (ст. 412, ч. 1–2): `EmployeeHiredHint` переписан этими словами. Ставку
   10 % ст. 150, ч. 1.1 (НИОКР в высоких технологиях) программа не знает —
   спрашивать ли о ней, решает человек. Глазной прогон (сборка с открытым
   `PAYROLL_OPEN` в копии, 360 и 1280, три языка, две темы, образец v32 —
   41 из 41, без ошибок консоли и CSP, `target/look/task-148/`) показал, что
   у каждого будущего месяца на экране сроков стояло «посчитано не всё», —
   теперь сумма и слова о полноте только у кончившегося месяца, как у налога
   квартала, и в личном календаре тоже; работники месяца — по дню приёма
   и имени. Поломки — 16 из 16 красные (`C:/tmp/k148/red.py`).
   **Следующий — 5в:** числа месяца
   полями формы приказа N 300-Ն — предложение агента: по приложению
   к приказу на arlis (233975), если форма там есть (не сверено), а сверка
   с формой в кабинете — человеком до этапа 6; решает человек.

   **Решения человека 2026-12-09 по отчёту этапа 5б** (сообщение
   2026-12-10; сделаны в 0.0.265):
   1. Слова экрана зарплаты — человек смотрит вместе со снимками на этапе
      6, как слова 5а.
   2. Пункт политики о данных работника — утверждённый текст на трёх
      языках (русский, восстановленный агентом в отчёте 0.0.264, потерял
      две части предложения 0.0.263: «и в ваших резервных копиях»
      и ответственность работодателя):
      - ru: «Если вы ведёте в программе зарплату, имена ваших работников,
        дни их приёма и увольнения, их ответ о соцплатеже и зарплаты
        хранятся там же — только в браузере вашего устройства и в ваших
        резервных копиях. Программа никому их не отправляет — ни нам, ни
        третьим лицам, — кроме того, что вы сами спросите ИИ-помощника. Эти
        данные вы вносите как работодатель и отвечаете за них сами: мы их
        не получаем.»
      - hy: «Եթե ծրագրում վարում եք աշխատավարձը, ձեր աշխատողների
        անունները, աշխատանքի ընդունման և ազատման օրերը, սոցիալական վճարի
        մասին պատասխանը և աշխատավարձերը պահվում են նույն տեղում՝ միայն
        ձեր սարքի դիտարկիչում և ձեր պահուստային պատճեններում։ Ծրագիրը
        դրանք ոչ ոքի չի ուղարկում՝ ո՛չ մեզ, ո՛չ երրորդ անձանց, բացի այն,
        ինչ ինքներդ կհարցնեք ԱԲ օգնականին։ Այդ տվյալները մուտքագրում եք
        որպես գործատու և դրանց համար պատասխանատու եք դուք՝ մենք դրանք չենք
        ստանում։»
      - en: «If you keep payroll in the app, your employees' names, hiring
        and leaving days, their social payment answer and salaries are kept
        there too — only in the browser on your device and in your backups.
        The app sends them to no one — neither to us nor to third parties —
        except what you ask the AI assistant yourself. You enter this data
        as the employer and are responsible for it: we do not receive it.»

      На сайте — с 0.0.309 (2026-12-24): политика, п. 2, за первым абзацем.
   3. Второе предложение слов о бухучёте (`LlcAccounting`) и новые слова
      экрана годовых платежей ООО (`AnnualOrganization`) — человек смотрит
      на этапе 6 со снимками. Подсказка о новой связи после конца
      (`RelatedAgainHint`) — «да».
   4. Ответ о соцплатеже работника с днём начала — в список «К следующему
      подъёму формата» (ниже), сейчас не делать.
   5. Ставка 10 % для работников НИОКР (НК, ст. 150, ч. 1.1) — новая
      задача 165, не в 148 (делать — решение 2026-12-16).
   6. Этап 5в — «да»: числа полями формы по приложению к приказу ՊԵԿ
      N 300-Ն на arlis; сверку в кабинете делает человек до этапа 6.
      В file-online 2026-12-09 в списке форм есть «189. Հաշվարկ՝ եկամտային
      հարկի, սոցիալական և դրոշմանիշային վճարների ամսական» и «162.
      ՊԱՐԶԵՑՎԱԾ ՀԱՇՎԱՐԿ՝ Եկամտային հարկի, սոցիալական և դրոշմանիշային
      վճարների ամսական» — какая нужна и чем они отличаются, сверено ниже,
      в 5в.
   7. Письмо 4 ՊԵԿ подано человеком 2026-12-10 в 22:01 по Еревану — ниже,
      «Черновики писем», п. 4; зарегистрировано 2026-12-11 в 12:03 по
      Еревану — Կ/61276-2026 (решения человека 2026-12-11, п. 7).

   **5в сделан в 0.0.265 (2026-12-10)** — числа месяца полями формы ՊԵԿ,
   формат тот же (32), правила — 2026.16; зарплата людям по-прежнему не
   видна (`PAYROLL_OPEN` = `cfg!(test)`, тест `llc_hidden.rs`). **Какая
   форма:** сверено по тексту приказа N 300-Ն на arlis 2026-12-10
   (редакции 223829 — 15.04–01.12.2026, 233975 — 01.12–10.12.2026, 234662 —
   с 10.12.2026) и НК (230455, ст. 151, ч. 2; ст. 156, ч. 1 и ч. 4, п. 1):
   «189. Հաշվարկ՝ եկամտային հարկի, սոցիալական և դրոշմանիշային վճարների
   ամսական» — приложение N 1, месячный расчёт агента — работодателя
   (организации, ԱՁ, нотариуса) по работникам: его подаёт пользователь
   Kvartik; «162. ՊԱՐԶԵՑՎԱԾ ՀԱՇՎԱՐԿ…» — приложение N 2, упрощённый расчёт:
   его подаёт сам работник (ст. 156, ч. 4, п. 1) за доход от работодателя,
   освобождённого от обязанностей агента международным договором (ст. 151,
   ч. 2), строкой на каждого работодателя, — Kvartik он не нужен. **Новое
   по закону:** приказ ՊԵԿ N 727-Ն от 03.12.2026 (arlis 234650; опубликован
   09.12, в силе с 10.12.2026, «на отношения, возникшие после 1 декабря
   2026 года», п. 2) назвал форму «…սոցիալական և պարտադիր այլ վճարների
   ամսական հաշվարկ» и добавил в неё взнос медстраховки работника: графы
   1.5.1 (кто платит взнос), 1.14.2 (взнос) и 3.7 (взнос к уплате) — система
   заполняет их сама; а в справке работнику (приложение N 5) — строку [15]
   «Հաշվարկված (վճարված) եկամուտներից պահված ապահովագրավճար» — «взнос,
   удержанный из дохода»: это слово приказа, а не закона, но к вопросу 4
   письма 4 (удерживается ли взнос из зарплаты с 2027 года) — сверить ответ
   ՊԵԿ и с ним. В file-online 2026-12-09 форма 189 звалась прежним именем —
   приказ тогда ещё не действовал; что в кабинете теперь — сверка человека.
   **Сделано:** запись правил `payroll_form` (номера граф — данные, как
   `turnover_form`; две редакции: январь–ноябрь 2026 года — приказ N 1436-Ն,
   п. 3, и с декабря 2026 года — N 727-Ն, п. 2; до 2026 года записи нет),
   `tax::payroll::Numbers` и блок «Числа для расчёта» под итогом месяца на
   экране зарплаты (`ui/payroll.rs`, вид и «скопировать» — как у чисел
   квартала): раздел I — строка на каждого, кто работал, и без зарплаты
   тоже (п. 2 порядка заполнения); 1.6 и 1.13 вписывает человек — со
   «скопировать» цифрами; 1.14, 1.14.1 и 1.14.2 — «система заполнит сама»,
   для сверки; 1.15 (часы) и 1.20 (свободные места) — «впишите сами»;
   иностранец без статуса проживания — не в разделе I, а одной строкой
   раздела II с кодом 115 (НК, ст. 156, ч. 1): доход, ставка, число и налог
   — сумма удержанного с каждого; сводные данные раздела III (3.1, 3.4–3.7)
   и суммы раздела II — только у полного месяца. Срок месячного расчёта
   называется формой своего месяца: с декабря 2026 года — «…и других
   обязательных платежей» (`DeadlinePayrollOther`), остальные — как было.
   Ревью: reviewer-tax — 6 находок, refuter подтвердил 3, исправлены все три:
   строка раздела II с иностранцем без внесённой зарплаты показывала
   неполную сумму со «скопировать» — теперь суммы строки только у полной,
   иначе «не посчитан» и слова (`PayrollFormForeignersIncomplete`); графа
   1.13 по п. 10 порядка — налог со всех граф 1.6–1.11, а не только
   с зарплаты — под числами сказано, что с пособиями, договорами подряда
   и другими доходами графа 1.13 и сводные данные шире чисел программы
   (`PayrollFormNotCovered`); номер графы кода (2.1) — данными записи
   (`PayrollForeigners::column`), а не кодом 115 на его месте. Опровергнуты
   3: редакция формы за ноябрь 2026 года — прочтение программы уже записано
   и решается человеком (ниже, вопрос 1); название срока месяцев до 2026
   года («…и гербового сбора», а форма тогда звалась «…եկամտային հարկի
   և սոցիալական վճարի…», редакция arlis 215167) — при верных часах
   недостижимо: срок из прошлого в список сроков не встаёт; названия
   разделов — словами программы, номера разделов и граф — как в форме.
   Тесты ядра: `the_month_numbers_follow_the_form` (случаи руками, и строка
   раздела II, где зарплата внесена у одного иностранца из двух),
   `the_payroll_form_is_checked`,
   `the_payroll_deadline_is_named_by_the_edition_of_its_month`; браузерный —
   `employees_and_salaries_through_the_payroll_screen` (графы раздела I,
   «впишите сами», «система заполнит сама», полные сводные, графа
   медстраховки — по редакции месяца, «скопировать» зарплаты цифрами).
   Поломки — 13 из 13 красные (`C:/tmp/k148/red.py`; одна — «сводные данные у неполного месяца» — сперва выжила: не было случая, где зарплата внесена у всех, а у работника нет ответа о соцплатеже; случай добавлен). Глазной прогон (копия
   с открытым `PAYROLL_OPEN`, 360 и 1280, три языка, две темы, образец v32,
   два работника — со ступенью соцплатежа и иностранец без вида на
   жительство, — ноябрь и декабрь 2026 года): 17 из 17, без ошибок консоли
   и CSP; снимки блока — `target/look/task-148/payroll-form-*.png`. Замер —
   `docs/measurements.md`, 0.0.265: главный wasm +181 Б brotli, рабочий
   экран 2,64 → 2,62 с. Еженедельная сверка законов: строку приказа N 300-Ն
   в её задании (редакция 234662, приказы N 727-Ն и N 1436-Ն) агент обновить
   не смог — правку задания запретил классификатор автоматического режима;
   обновил по слову человека 2026-12-11 (ниже, «Решения человека
   2026-12-11», п. 3).
   **Вопросы человеку:** (1) какая редакция формы — у расчёта за ноябрь
   2026 года, поданного 10–21.12.2026 (прочтение программы — по месяцу
   зарплаты, ноябрь — прежняя; «отношения после 1 декабря» могли бы значить
   и подачу) — видно в кабинете при подаче; (2) войдёт ли в графу 1.14.2
   расчёта за декабрь 2026 года взнос за декабрьскую зарплату — закон
   (ՀՕ-459-Ն) по прочтению этапа 4 с 2027 года, а графа — с декабря 2026
   года; (3) слова блока — смотрит человек со снимками на этапе 6.
   **Следующий — 6 (запуск).**

   **Решения человека 2026-12-11 по отчёту 0.0.265:**
   1. Сверка формы в кабинете (вопрос 1) — сделана человеком 2026-12-11
      под обычным пользователем file-online. За ноябрь и за декабрь 2026
      года кабинет даёт старую форму 189: название «…սոցիալական
      և դրոշմանիշային վճարների ամսական», графы [1.1]–[1.20] (есть
      и [1.13.1]), [2.1]–[2.5], [3.1]–[3.6]; граф [1.5.1], [1.14.2] и [3.7]
      нет. У декабря отличие одно: в кодах раздела II есть 008.1 и 108.1
      (криптоактивы). Кабинет под приказ N 727-Ն ещё не переделан. Кода
      не менять: запись правил с декабря остаётся по приказу (источник —
      приказ, Правило 6), прочтение «по месяцу зарплаты» — пока так.
      Сверку кабинета человек повторит перед этапом 6 и перед расчётом
      за декабрь (до 20.01.2027).
   2. Медстраховка (вопрос 2) — программа её не считает до ответа ՊԵԿ на
      письмо 4. Ответ на вопрос 4 сверить со строкой [15] справки
      (приложение N 5 приказа N 300-Ն, «պահված»): это слово приказа, не
      закона (Правило 6).
   3. Еженедельная сверка законов — задание обновлено агентом 2026-12-11
      по слову человека: строка приказа N 300-Ն — редакция 234662 со
      сверкой 2026-12-10, добавлены приказы N 727-Ն (234650) и N 1436-Ն
      (215156), в п. 3 — новое название формы «…սոցիալական և պարտադիր
      այլ վճարների…»; заодно — статьи НК 18, 151 и 325 (на них стоят
      руководства подачи и уплаты и запись `payroll_form`). Следующий
      прогон — 2026-12-14.

   **К следующему подъёму формата** (решение человека 2026-12-09, п. 2:
   формат ради этого не поднимать): день заявления о налоге с оборота
   в первый год после связи ՍՊԸ, которая кончилась (ст. 254, ч. 1, п. 1),
   — полем профиля, как `turnover_after_micro`, и «Подано» на экране сроков.
   Ответ о соцплатеже работника с днём, с которого он действует (ревью налога
   0.0.264: сейчас ответ один на все месяцы, и его правка пересчитывает
   прошлые — подсказка это говорит), — решение человека 2026-12-09, п. 4:
   в этот список, сейчас не делать.
   И у работника день увольнения и ответ о соцплатеже — отдельными полями
   слияния (`fields::APART`; замечание ревью этапа 4, решение агента):
   строка таблицы меняет моменты правки, а 0.0.263 знает формат 32 и виды
   работника (ревью reviewer-data 0.0.264). **Открывая зарплату людям — тоже
   поднять формат**, если к тому времени таблица слияния работника или его
   поля изменились.

   Задумано для этапа 5 (5а — выше): выбор формы при создании базы — спрятанный до этапа 6 (тест
   `llc_hidden.rs` правится вместе с ним); **версия, в которой окно впервые
   заведёт или поправит ՍՊԸ, поднимает `FORMAT_VERSION`, даже без новых
   полей** (ревью этапа 1: версии с 0.0.258 знают `llc`, но выпустили бы
   счёт без формы и подписанта, а годовые платежи спросили бы год рождения;
   с новым номером они назовут копию с ՍՊԸ новее себя); ՍՊԸ в сводке «Pro»
   рядом с ԱՁ; форма профиля ՍՊԸ — без года рождения, пенсии и проживания,
   а отказ `ProfileError::NotOfForm` — своими словами (сейчас окно ответило
   бы общим «браузер ответил ошибкой», `ui/profile.rs`, `save`);
   слова о бухучёте не говорят «бухучёт не нужен»: «Kvartik ведёт книгу,
   налог и документы; закон требует от организации бухучёта; если у ООО
   есть основные средства, кредиты или работники — учёт ведёт бухгалтер»
   (ответ бухгалтера 5; как сказать о зарплате одного директора —
   предложить, решает человек). Форма — только при создании базы или
   и сменой в профиле (ниже, «Риски»: смена формы и слияние по полям) —
   предложить. Вопрос профиля о взаимосвязанных лицах с днём
   (`ProfileData::related`, этап 2) — словами, которые утвердит человек,
   рядом с днями остановки, — и день конца связи (решение человека
   2026-12-08: вместе с обязательным подъёмом формата, формат меняется один
   раз): `Related` знает только день начала, и связь, которая кончилась,
   нечем сказать; с года после конца — налог с оборота только по заявлению
   до 20 февраля (ст. 254, ч. 1, п. 1) — предложить, решает человек. Тот же
   подъём формата называет ключ `director` копии реквизитов документа
   (этап 3). Директор в форме ՍՊԸ — обязательный (решение человека
   2026-12-08): имя на трёх языках, должность заранее «Տնօրեն / Директор /
   Director», можно поменять. И слова, которые у ՍՊԸ сейчас говорят «ИП»
   (найдено на этапе 2): `TaxNotYet`, `TaxNotYetRecords`, `ApplyMissed`
   («новый ИП»), `DeadlinesNeedRegistered`, `TaxCannotCloseLeft`
   и `ReportLeft` («вы ушли с налога с оборота» — ՍՊԸ со связью мог на нём
   и не быть), `HomeProfileMissing`, слова экрана ИП конторы,
   `SettleFileAbout` («Файл — для ИП на налоге с оборота…», найдено на
   этапе 3), `SettleFileTin` («ИНН вашего ИП»), `DeadlinesAbout` (перечень
   сроков ИП над списком сроков ՍՊԸ) и строка правил под экраном годовых
   платежей ՍՊԸ (статьи и законы платежей ԱՁ) — найдено глазным прогоном
   этапа 3.

   **Зарплата в окне** (остаток задачи 131, перенесён сюда при её закрытии
   этапом 4): экран работников и зарплат месяца — у ՍՊԸ и, если решит
   человек, у ԱՁ (ниже); сроки месячного расчёта (`deadlines::payroll`) —
   на экране сроков, в напоминании на главном и в личном календаре, а
   у срока — удержания месяца; числа месяца полями формы ՊԵԿ (сверить по
   форме в кабинете) и выгрузка Excel для бухгалтера; ответ о соцплатеже
   работника — тремя вариантами словами, которые утвердит человек; заявка
   о регистрации нового работника до начала работы (НК, ст. 156, ч. 2;
   штраф — ст. 412, ч. 1) — словами у приёма; отпуска, больничные, премии,
   совместители, расчёт при увольнении — «к бухгалтеру», без расчёта; НДС —
   нет (решение человека 2026-11-27); имя работника — персональные данные
   третьего лица: новая редакция политики конфиденциальности (решает
   человек). Медстраховка работника — по решению человека (вопрос отчёта
   этапа 4: в 2026 году — с зарплаты от 200 001 ֏, 4 800 / 10 800 ֏,
   12 месяцев, не в месячном расчёте — ՀՕ-459-Ն, ст. 45, ч. 1, п. 3–4;
   ст. 46, ч. 9, 11, 14, 20; с 2027 года — 10 800 ֏ через агента в месячном
   расчёте, а удерживается ли из зарплаты, закон прямо не говорит — ст. 13,
   ч. 1; ст. 14, ч. 3, 9; ст. 15, ч. 1; ст. 45, ч. 1, п. 6, 8); до решения
   «на руки» и полнота месяца — «не посчитано» (ревью этапа 4). Отказ
   работника от предела базы соцплатежа заявлением (ՀՕ-244-Ն, ст. 6, ч. 11)
   — спрашивать ли (решает человек). Замечания ревью этапа 4 для окна:
   «убрать зарплату месяца» — меткой всех живых записей месяца, как
   «Вернуть» у отметки уплаты (после слияния их бывает две); вернуть
   убранного работника — своей командой с `meta.restore` (правка убранного
   — отказ, `EmployeeError::Removed`); данные работника сливаются одним
   полем — отдельно ли день увольнения и ответ о соцплатеже
   (`fields::APART`), решить. Поправки к ст. 150 НК с 2027 года (ՀՕ-385-Ն
   с 2027-02-01, ՀՕ-391-Ն с 2027-06-01) — по пометкам arlis добавляют
   части 7.1, 8.1, 16–18, а ч. 1 (20 %) не трогают: сверить по тексту этих
   законов, когда они вступят. Тот же подъём формата этапа 5 называет виды
   `employee` и `salary`.
6. **Запуск:** лендинг, калькулятор, страница /accountants/, README (строка
   плана 1.2); места «Pro» у ՍՊԸ, слова и цена для ООО — на «да» человека.

**Ответы бухгалтера 2026-12-07** — мнение специалиста, не закон: до кода
сверить по тексту (Правило 6); имени бухгалтера в репозитории нет.
1. Годовую финансовую отчётность ՍՊԸ на налоге с оборота никуда не сдаёт;
   обязанность — с оборота больше 4 млрд ֏ (сверить по ՀՕ-282-Ն; к словам
   этапа 5).
2. Доходы вне объекта ст. 256 (дивиденды, курсовые разницы) — налог на
   прибыль, годовой расчёт до 20 апреля следующего года. **Сверено по тексту
   2026-12-08 — расходится в примерах:** полученные дивиденды вычитаются из
   валового дохода (ст. 123, ч. 2, п. 1), переоценка валюты и валютных
   активов — не доход (ст. 108, ч. 1, п. 7–8), доход — только обмен валюты по
   курсу, отличному от среднего курса ЦБ (ст. 109, ч. 4, п. 17); вне ст. 256
   и в валовом доходе — безвозмездно полученное, прощённые обязательства,
   страховые возмещения, полученные штрафы (ст. 109, ч. 4). Подаёт ли ՍՊԸ
   расчёт всегда или только с таким доходом — прямо не сказано (выше, этап 2,
   «Ждёт человека»).
3. Связанность ԱՁ с долей 20 % и больше в ՍՊԸ — бухгалтер не помнит, ответа
   нет (у ԱՁ с 0.0.247 — слова по тексту НК, задача 152). Текст сверен
   2026-12-08: ст. 30, ч. 1, п. 1 — доля принадлежит «անհատ
   ձեռնարկատիրոջը» (по статусу лица: п. 2 говорит «անհատ ձեռնարկատեր
   չհանդիսացող»), — значит, ԱՁ с долей 20 % и больше и его ՍՊԸ — оба
   взаимосвязаны, и налог с оборота закрыт обоим (ст. 254, ч. 3, п. 5) —
   прочтение агента; открыты: нужно ли заявление о прекращении от всех
   связанных для исключения и считается ли косвенное владение.
4. У ՍՊԸ обязателен оформленный директор с зарплатой; можно меньше
   минимальной при неполном времени (например, 5 часов в неделю), но без
   оформления и зарплаты нельзя (сверить по ТК и НК; к этапу 4). **Сверено
   по тексту 2026-12-08** (`law-researcher` и главный агент по скачанному
   тексту arlis: закон об ООО ՀՕ-252, 218832, «Գործում է (01.01.2026-մինչ
   օրս)»; ТК ՀՕ-124-Ն, 227661, «(10.07.2026-մինչ օրս)»; ՀՕ-66-Ն, 172160;
   НК, 230455) — **закон прямо не говорит того, что сказал бухгалтер,
   решает человек:**
   - Исполнительный орган у ՍՊԸ есть всегда — текущей деятельностью
     руководит он (ՀՕ-252, ст. 35, ч. 5), его избирает собрание или
     единственный участник (ст. 36, ч. 2, «գ»; ст. 42; ст. 43, ч. 1), им может
     быть и не участник (ст. 43, ч. 1), только физлицо, кроме управляющего
     по договору (ст. 43, ч. 2; ст. 44); с ним есть «պայմանագիր» —
     вид договора не назван (ст. 43, ч. 1, 4). ТК знает «трудовые договоры,
     заключённые с членами исполнительных органов» юрлиц (ст. 109, ч. 4),
     трудовые отношения — «որոշակի վարձատրությամբ» (ст. 13, ч. 1),
     работодатель обязан платить условленную зарплату (ст. 83), а договор
     называет её размер (ст. 84, ч. 1, п. 7). **Нормы «директор обязан
     получать зарплату» или «договор с директором — только трудовой» нет**
     ни в законе об ООО, ни в ТК, ни в НК: чтение А — договор с директором
     всегда трудовой, с зарплатой; чтение Б — участник-директор может быть
     без трудового договора и без платы. Не оформленный наёмный работник —
     штраф 250 000 ֏ (НК, ст. 412, ч. 1), заявка о регистрации — до начала
     работы (ст. 156, ч. 2).
   - Неполное время — по соглашению (ТК, ст. 141, ч. 1, п. 1), оплата —
     «փաստացի աշխատած ժամանակին … համապատասխան» (ст. 187): **меньше
     месячного минимума при неполном времени — да**, но почасовая ставка
     или месячная зарплата не ниже минимумов (ст. 179, ч. 3): месячный —
     75 000 ֏ (ՀՕ-66-Ն, ст. 1; с 2023-01-01 — ՀՕ-501-Ն, ст. 1, 5), часовой —
     450 ֏ при 40-часовой неделе (ст. 2, п. 1; у сдельной и почасовой оплаты).
     Формулы пропорции закон не даёт: 75 000 × часы/40 или 450 ֏ × часы —
     решает человек; программа минимум пока не проверяет.
5. Бухучёт на практике: ՍՊԸ на налоге с оборота хватает книги доходов
   и расходов, пока у него нет основных средств и кредитов; программа
   подходит ИП и ООО с несколькими счетами в месяц. Считается ли
   «нестандартной» одна зарплата директора — не уточнено. Закон ՀՕ-282-Ն
   (ст. 7) требует бухучёт от всех организаций — практика и закон
   расходятся (к словам этапа 5). Предложение бухгалтера — износ основных
   средств — задача 160 (решение человека 2026-12-16: только к переходу ИП
   на общий режим, для ООО не делаем).

### ЧТО СДЕЛАТЬ

- **Решено человеком 2026-12-04** (срок «после строки 0.3» сменило решение
  2026-12-07 — выше, «Этапы»): начинать с ՍՊԸ на налоге с оборота,
  вариантом «рядом с бухгалтером», после строки 0.3 (ниже, «Предложение
  агента» — принято). До начала — вопрос участникам беты и бухгалтерам
  «Pro» (задача 33), ведут ли они ООО на налоге с оборота; до строки 0.3
  кода нет. Английское название ИП остаётся «individual entrepreneur
  (IE)» (то же решение). Письма ՊԵԿ, Минюсту и Armstat за числами — не
  подавать до строки 0.3, черновики — ниже, «Черновики писем».
- Первая сессия — разведка, без кода и без версии (решение человека
  2026-12-04) — **сделана 2026-12-04**, итог — ниже, «Разведка 2026-12-04».
  Вопросы разведки были такие:
  1. Какие правовые формы в Армении есть сверх ԱՁ — ՍՊԸ и другие: по
     Гражданскому кодексу и закону о государственной регистрации
     юридических лиц, по тексту на arlis.am с датой сверки; сколько их
     зарегистрировано и действует (Минюст, Armstat; ответы ведомств
     по задаче 37 — «Исходные данные», «Рынок»).
  2. Их режимы и налоги: может ли форма быть на налоге с оборота и с каким
     порогом, налог на прибыль, НДС, микропредпринимательство, подоходный
     налог и соцплатёж с зарплаты директора и работников, налог с
     дивидендов; отчёты и сроки — со статьями НК (ՀՕ-165-Ն) и датой сверки
     (Правило 6).
  3. Что менять в ядре: профиль (название, руководитель, реквизиты),
     налог квартала и года, сроки, документы (кто подписывает, печать),
     книга — хватит ли книги доходов и расходов или закон о бухгалтерском
     учёте требует учёта и отчётности юрлица; лицензия — тот же ключ на
     ՀՎՀՀ.
  4. Что менять в формате данных (новый вид профиля — новая версия
     формата, образец копии и миграция, Правило 2) и в окне.
  5. Объём каждой формы (S/M/L), спрос (кто платит: ՍՊԸ релокантов, бухгалтеры
     «Pro», ведущие и ИП, и юрлица) и конкуренты.
- Итог разведки — записью сюда, с предложением агента, с какой формы
  начать; решает человек. Пересечения — с задачей 131 (зарплата
  и подоходный налог работника).
- После выбора формы — пересчитать прогноз на 24 месяца в «Исходных данных»
  (он был «с Грузией»).

**Разведка 2026-12-04.** Закон — по тексту arlis (`/print/act`): цитаты
агентов `law-researcher` главный агент сверил по словам по скачанному тексту
2026-12-04, кроме помеченных «по разбору агента». Числа — первоисточники
с датой; «числа нет» — его нет ни в одном.

*Риск первым — книги доходов и расходов ՍՊԸ не хватит (по закону).*
- Закон «Հաշվապահական հաշվառման մասին» ՀՕ-282-Ն (04.12.2019, в силе
  с 2020-01-01; https://www.arlis.am/hy/acts/208618 — «Գործում է
  (04.07.2025-մինչ օրս)»; принятый ՀՕ-384-Ն с 2027-01-01 меняет только ст. 27,
  ч. 3 — банки) распространяется на юрлиц с госрегистрацией в РА (ст. 2,
  ч. 1), и «Բոլոր կազմակերպությունները (ներառյալ` անվճարունակության կամ
  լուծարման գործընթացում գտնվողները) պարտավոր են վարել … հաշվապահական
  հաշվառում» (ст. 7, ч. 1) — «կրկնակի գրանցման եղանակով` հաշվապահական
  հաշվառման հաշվային պլանի հիման վրա», непрерывно со дня регистрации (ст. 11,
  ч. 1, п. 1–2). Льготы налогу с оборота и микропредпринимательству нет ни
  в нём (этих слов в законе нет), ни в главах 55–56 НК; НК отсылает к нему:
  «իսկ օրենսդրությամբ սահմանված դեպքերում՝ նաև հաշվապահական հաշվառում»
  (ст. 33, ч. 1, п. 2).
- ՍՊԸ с оборотом до 115 млн ֏ — почти всегда միկրոկազմակերպություն: не
  больше двух из трёх — активы 175 млн ֏, выручка 350 млн ֏, 10 работников на
  конец года (ст. 3, ч. 1, п. 10). Учёт и отчётность микро — по руководству
  министра финансов (ст. 5, ч. 3; ст. 22, ч. 5): приказ 435-Ն от 26.07.2023
  (в силе с 2024-01-01) — полный пакет из отчёта о финансовом положении
  и отчёта о финансовых результатах, метод начисления, выручка услуг по
  стадии завершённости (п. 3.4, 2.13, 10.7 — по разбору агента, сверить по
  армянскому тексту); план счетов микро — приказ 250-Ն от 20.08.2024. Оба —
  копиями на minfin.am (`/website/images/website/435-N.pdf`, `250-N.pdf`),
  id на arlis не найден. Отчётность — за календарный год (ст. 24, ч. 2),
  подписывают руководитель и главный бухгалтер, а ведёт учёт руководитель
  сам — он один (ст. 23, ч. 2; ст. 8, ч. 3, п. 4). Публикации, аудита
  и требований к квалификации бухгалтера у микро и малых нет (ст. 27, ч. 1;
  ст. 26, ч. 1; ст. 10, ч. 1); сертифицированная программа учёта — только
  с валовым доходом прошлого года больше 500 млн ֏ (ст. 7, ч. 2).
- Куда и когда ՍՊԸ сдаёт годовую отчётность — закон о бухучёте не говорит
  (ст. 25, ч. 1: госорганам — «в случаях, установленных законом»), в НК не
  найдено, статформы Armstat — не найдены: вопрос к бухгалтеру.
- ԱՁ закон не касается (ст. 2, ч. 1 — только юрлица). У ԱՁ — НК, ст. 15,
  ч. 9: «Անհատ ձեռնարկատերերը պարտավոր են վարել ակտիվների
  և պարտավորությունների հաշվառում՝ Կառավարության սահմանած կարգով» —
  постановления правительства агент не нашёл; это касается и нынешнего
  Kvartik (вопрос к бухгалтеру).
- **Вывод (прочтение агента):** полный «Kvartik для ՍՊԸ» — другой продукт
  (двойная запись, план счетов 250-Ն, две формы отчётности 435-Ն, начисление
  по стадии завершённости, которое расходится с налогом по дню услуги).
  Иначе — налоговый и документный помощник рядом с бухгалтером, который
  прямо говорит: учёт и отчётность по ՀՕ-282-Ն ведёт бухгалтер.

*1. Формы, числа и названия.* Гражданский кодекс ՀՕ-239
(https://www.arlis.am/hy/acts/233594 — «Գործում է (14.11.2026-մինչ օրս)»;
нового кодекса не найдено — поиском, не исчерпывающе): коммерческие юрлица —
хозяйственные товарищества и общества (ст. 51, ч. 2) — լիակատար
ընկերակցություն и վստահության վրա հիմնված ընկերակցություն (ст. 72, ч. 2),
ՍՊԸ, լրացուցիչ պատասխանատվությամբ ընկերություն и բաժնետիրական ընկերություն —
բաց и փակ (ст. 72, ч. 3); կոոպերատիվ — коммерческий или нет (ст. 51, ч. 3).
Не юрлица — ԱՁ (ст. 26, ч. 2) и нотариус; «ինքնազբաղված անձ» — категория
соцплатежа (ՀՕ-244-Ն, ст. 2, п. 9), а не форма. ՍՊԸ — закон ՀՕ-252
(https://www.arlis.am/hy/acts/218832, «Գործում է (01.01.2026-մինչ օրս)»):
минимального капитала нет (ст. 28, ч. 1), участников — не больше 49 (ст. 11,
ч. 6), исполнительный орган «առանց լիազորագրի գործում է ընկերության
անունից» (ст. 43, ч. 3); печати не требуют ни он, ни ГК (вывод агента:
слова «կնիք» в них нет).

| Форма | В реестре на 31.12.2024 | Новых: 2024 / янв.–нояб. 2025 |
|---|---|---|
| ՍՊԸ | 100 066 | 8 381 / 8 743 |
| ՓԲԸ | 3 156 | 112 / 86 |
| ԲԲԸ | 725 | 10 / 2 |
| кооперативы: производственные, потребительские, сельхоз | 2 882, 485, 176 | 28 / 9 (все три) |
| полное товарищество | 567 | — |
| ԱՁ (для сравнения) | 213 140 | 25 842 / 25 239 |

Источник — годовые и месячные отчёты реестра юрлиц Минюста
(old.e-register.am/am/docs/725 — 2024 год, /728–/740 — месяцы 2025 года;
сумма месяцев 2024 года по ООО — ровно годовые 8 381). Годового отчёта за
2025 год нет; 2026 год — числа нет: с 24.12.2025 регистрация — на портале
e-register.moj.am, а статистики там нет. Ликвидаций реестр не публикует
(сам он почти не убывает), поэтому 100 066 — не число действующих.

Названия — как пишет ՊԵԿ (hy / ru / en):
- ԱՁ — «индивидуальный предприниматель (ИП)» (src.am/ru/getNews/672) —
  «sole proprietor» (src.am/en/getMenusContents/110) и «individual
  entrepreneur» (руководство и приказ ՊԵԿ 920-Լ на src.am); Kvartik пишет
  «individual entrepreneur (IE)», и так остаётся (решение человека
  2026-12-04);
- ՍՊԸ — «ООО» («ООО "Лидер-Ойл"», src.am/ru/getNews/558) — «LLC» (новости
  ՊԵԿ src.am/en/getNews/967 от 2025-04-02 и /1866 от 2026-11-18);
- ՓԲԸ — «ЗАО» (src.am/ru/getNews/492) — «CJSC» (src.am/en/getNews/492);
- ԲԲԸ, общество с дополнительной ответственностью, полное товарищество,
  товарищество на вере, кооператив — у ՊԵԿ не найдены; переводы ГК на arlis
  (225008 — ru, 225006 — en; без пометки «официальный», не ՊԵԿ): «открытое
  акционерное общество» — «open joint-stock company», «общество
  с дополнительной ответственностью» — «additional liability company»,
  «полное товарищество» — «general partnership», «товарищество на вере» —
  «limited partnership», «кооператив» — «cooperative». Решает человек
  (CLAUDE.md, «Термины»). Сверено 2026-12-04.

*2. Режимы и налоги ՍՊԸ* (НК ՀՕ-165-Ն, редакция arlis 230455, «Գործում է
(01.09.2026-մինչ օրս)»; сверено 2026-12-04):
- **Налог с оборота — может** («ռեզիդենտ առևտրային կազմակերպությունները
  և անհատ ձեռնարկատերերը», ст. 254, ч. 1), порог тот же — 115 млн ֏ (ч. 2),
  ставки, база, квартал и срок до 20-го — без различия формы (ст. 258, 259,
  261, 262). У организации он заменяет НДС и налог на прибыль (ст. 253, ч. 2;
  40 % / 60 %), у ԱՁ — только НДС (ч. 3); авансов налога на прибыль нет
  (ст. 263, ч. 2, п. 1). Заявление новой организации — до 20-го дня после
  госрегистрации (ст. 254, ч. 1, п. 2). Связанность: доля 20 % и больше
  у ԱՁ, нотариуса или другой резидентной фирмы — или у физлица, у которого
  20 % и больше и в другой фирме, — закрывает налог с оборота без всякой
  суммы оборота (ст. 30, ч. 1; ст. 254, ч. 3, п. 5; сверено по тексту
  2026-12-05: исключение — связанная фирма подала заявление о прекращении
  деятельности и не работает): у ՍՊԸ это решают участники, и это же
  касается нынешних пользователей-ԱՁ с долей в ООО — им с 0.0.247 это
  говорят слова (задача 152, `Key::RelatedShare`), без поля в профиле.
- **Микропредпринимательство — может** (ст. 267, ч. 1; порог 24 млн ֏);
  работники можно, подоходный налог с их зарплаты удерживает (ст. 269, ч. 2,
  п. 2) и подаёт ежемесячный расчёт (ст. 270, ч. 2).
- **Общий режим:** налог на прибыль 18 % (ст. 125, ч. 1), авансы до 20-го
  числа последнего месяца квартала — меньшая из двух сумм, 20 % налога
  прошлого года или 2 % дохода прошлого квартала (ст. 135, ч. 1,
  «նվազագույնի չափով»), годовой расчёт и уплата — до 20 апреля (ст. 134, ч. 1;
  ст. 136, ч. 1); НДС 20 % (ст. 63, ч. 1), период — месяц (ст. 69, ч. 1),
  с первого драма у не подавшего заявления о налоге с оборота (ст. 59, ч. 1).
- **Годовых платежей «за себя» у ՍՊԸ нет:** 5 000 ֏ налога на прибыль в месяц —
  только у ԱՁ (ст. 125, ч. 3), соцплатежа, гербового сбора и медстраховки
  «за себя» тоже нет.
- **Зарплата и дивиденды — обязанности агента:** подоходный налог 20 %
  (ст. 150, ч. 1), дивиденды физлицу 5 % (ст. 150, ч. 8), удерживает ՍՊԸ
  (ст. 152, ч. 1), ежемесячный расчёт и уплата — до 20-го (ст. 156, ч. 1;
  ст. 158, ч. 1); соцплатёж — 5 % до 500 000 ֏, сверх — 10 % минус 25 000 ֏
  (ՀՕ-244-Ն, https://www.arlis.am/hy/acts/224823, ст. 6, ч. 2, п. 1);
  гербовый сбор с работника — 1 000 ֏ или 15 000 ֏ в месяц (ՀՕ-245-Ն, ст. 12,
  ч. 1, п. 1); медстраховка работника — через агента, с 2027 года у всех
  работников (ՀՕ-459-Ն — по разбору агента, не сверено по словам). Обязан ли
  ՍՊԸ платить директору — в НК и законе об ООО не найдено.
- **Документы:** расчётный документ ՊԵԿ и ККМ — те же нормы, что у ԱՁ
  (ст. 56, ч. 1; ст. 380, ч. 1).
- **С 2027 года:** ՀՕ-385-Ն (с 2027-02-01) — организации-участники банка вне
  налога с оборота и микро (ст. 254, ч. 3, п. 8; ст. 267, ч. 5, п. 12);
  ՀՕ-391-Ն (с 2027-06-01) — риелторы и управляющие недвижимостью вне микро;
  ՀՕ-83-Ն (с 2027-01-01) — операторы площадок электронной торговли (его текст
  агент на arlis не нашёл — не сверено).
- **Открыто — к бухгалтеру:** подаёт ли ՍՊԸ на налоге с оборота годовой
  расчёт налога на прибыль с дохода вне объекта ст. 256 (полученные
  дивиденды, курсовые разницы) — нормы не найдено.

*3–4. Что менять в ядре, формате и окне* (прочтение агента по коду
2026-12-04):
- профиль (`model/profile.rs`): форма — новое поле со значением по умолчанию
  «ԱՁ» (`#[serde(default)]`), а значит новая версия формата и образец копии
  (Правило 2); у ՍՊԸ — название с формой на трёх языках, директор (имя
  и должность — подписант), без `Person` (год рождения, пенсия, проживание —
  для годовых платежей ԱՁ); день регистрации — тот же смысл (ст. 254, ч. 1,
  п. 2);
- налог квартала, сроки, числа для расчёта, расчётный документ — те же
  (`tax::turnover`, `deadlines`, `report`); новое — пропуск связанности
  (ст. 30, ч. 1) по образцу кодов ст. 254, ч. 3, п. 3.1, и слова о бухучёте
  по ՀՕ-282-Ն;
- годовые платежи (`tax::annual`): у ՍՊԸ своих нет — экран говорит это
  и ведёт к зарплате директора (задача 131: ежемесячный расчёт до 20-го);
- документы (`doc/`): продавец — «…» ՍՊԸ, «ООО», «LLC», подпись директора
  в акте; печать не нужна;
- лицензия — тот же ключ на ՀՎՀՀ (у организации он начинается с 0);
- лендинг и калькулятор — та же логика налога с оборота, а слова — «ИП
  и ООО».

*5. Таблица форм*

| Форма и вариант | Сколько | Налоги | Учёт и отчёты сверх ԱՁ | Объём | Спрос | Конкуренты и цена |
|---|---|---|---|---|---|---|
| ՍՊԸ на налоге с оборота, «рядом с бухгалтером» | 21 448 ООО подавали расчёт за 2025 год (ՊԵԿ, ԿՊ//71-6/15925-2026) — против 77 509 ԱՁ с ненулевым расчётом | налог с оборота, как у ԱՁ; агент по зарплате директора | бухучёт и отчётность по ՀՕ-282-Ն — у бухгалтера; программа — счета и акты, налог квартала, сроки, зарплата директора | L (M без задачи 131) | средний: учёт ООО всё равно на аутсорсе — продажа скорее бухгалтерам «Pro» | аутсорс ООО на налоге с оборота — от 21 000 ֏ в месяц (OneBusiness, цены на 12.10.2026), 30–50 тыс. (ABExpro), от 45 000 ֏ (AVH): 252–780 тыс. ֏ в год; EasyTaxes — от 15 000 ֏ в месяц |
| ՍՊԸ на налоге с оборота, полный учёт | те же | те же | двойная запись, план счетов 250-Ն, две формы 435-Ն | больше L: другой продукт | тот же | ArmSoft ՀԾ-Հաշվապահ (310 000 ֏ и 127 000 ֏ в год; AS-Bookkeeper бухгалтерам бесплатно), 1C, Odoo + l10n_hy (модуль 101,68 $, только план счетов) |
| ՍՊԸ на микропредпринимательстве | организаций-микро: 6 053 на 2023 год, 4 983 на 2024-й (ООО; подсчёт агента), 3 538 на 2025-й (сверено: 30 902 строки списка ՊԵԿ, ՀՎՀՀ на 0 — 3 538) | налогов с деятельности нет | как выше и отчёт об обороте (ст. 270, ч. 1) | S поверх первой строки | малый, и падает | аутсорс микро — от 16 500 ֏ в месяц (у ИП) |
| ՍՊԸ на общем режиме | числа нет (ООО — плательщиков НДС нет ни в одном первоисточнике) | налог на прибыль 18 % с авансами, НДС 20 % помесячно | полный бухучёт, НДС, годовой расчёт | больше L | — | ArmSoft, 1C |
| ՓԲԸ, ԲԲԸ | 3 156 и 725 в реестре (новых 86 и 2 за 2025) | как у ՍՊԸ | как у ՍՊԸ, по размеру | S поверх ՍՊԸ | ничтожный | — |
| товарищества, кооперативы, общество с доп. ответственностью | 567; 2 882 + 485 + 176; одно | как у ՍՊԸ | как у ՍՊԸ | S поверх ՍՊԸ | ничтожный | — |

Спрос косвенно: организаций с наёмными работниками — 65 627 в декабре 2025,
из них 1–9 работников — 53 540 (Armstat, файл 99572703.xlsx на
armstat.am/am/?nid=964, данные ՊԵԿ о подоходном налоге); ООО граждан РФ —
225, 2 285 и 891 за 2021–2023 годы (вторичный: Sputnik Армения 31.01.2024,
ответ Минюста), за 2024–2026 — числа нет. Прямых просьб владельцев ООО
о простой программе за 2025–2026 годы не найдено; бухгалтерия ООО — на
аутсорсе (вторичные: vc.ru, Telegram релокантов). Простого сервиса, где
владелец ООО ведёт всё сам, не найдено.

*Предложение агента* (принято человеком 2026-12-04): **начать с ՍՊԸ на налоге с оборота
вариантом «рядом с бухгалтером» — после строки 0.3, а не сейчас.** Это
единственная форма с заметным числом (21 448 против сотен и единиц тысяч
у остальных), налоговое ядро — налог квартала, сроки, числа, расчётный
документ — переиспользуется почти целиком, а полный бухучёт по ՀՕ-282-Ն —
другой продукт против ArmSoft и 1C. Покупатель — скорее бухгалтер с «Pro»
(ООО и ИП в одной конторе), чем сам владелец ООО: учёт ООО закон оставляет
бухгалтеру. До начала — дешёвая проверка спроса: вопрос участникам беты
и бухгалтерам «Pro» (задача 33), ведут ли они ООО на налоге с оборота;
и прочтения к бухгалтеру (сдача годовой отчётности ООО, налог на прибыль
с дохода вне ст. 256, связанность ИП с долей в ООО). Остальные формы —
после ՍՊԸ, по запросу, каждая — S.

*Что это даёт строке 0.3* (бета: 20 участников, признак — 10 закрыли
квартал): прямо — ничего. ООО в программе до 0.3 не будет, разведка 0.3
не задерживает, а начатый сейчас ՍՊԸ отвлёк бы от беты на ИП. Косвенно —
вопрос участникам беты (задача 33) даёт спрос, которого нет в числах,
а честные слова уже есть: README («Чего нет в первой версии») и лендинг
(`LandingFitText`: «Зарплату, НДС и учёт ООО Kvartik не ведёт»).

*Черновики писем* за числами, которых нет: **не подавать до строки 0.3**
(решение человека 2026-12-04). Тексты писем были в отчёте сессии
2026-12-04, а в репозитории — что спросить; перед подачей — письмо
по-армянски, ՊԵԿ — подписанным заявлением, как письма задач 82 и 105
(`docs/letters/README.md`; письмо без подписи ՊԵԿ вернул 2026-11-18),
и подаёт его человек (Правило 9):
1. Минюсту (реестр юрлиц) — регистрации ООО, ЗАО и ОАО за декабрь 2025
   года и за 2026 год; исключённые из реестра за 2023–2026 годы по формам;
   ООО с участником — гражданином РФ за 2024–2026 годы.
2. ՊԵԿ — организации по формам и режимам (НДС, налог с оборота, микро,
   налог на прибыль) на 01.01.2026; ООО на налоге с оборота за 2025 год —
   с работниками и без, по обороту (до 10 млн, 10–50, 50–115 млн ֏),
   не подававшие расчётов или с нулевыми.
3. Armstat — входят ли ИП-работодатели в «Կազմակերպությունների թիվը»
   файла 99572703 (armstat.am/am/?nid=964).
4. ՊԵԿ — годовой расчёт налога на прибыль ՍՊԸ на налоге с оборота
   и связанность ԱՁ с долей 20 % и больше в ՍՊԸ (решение человека
   2026-12-08, выше, «Этапы», этап 2): не за числами и строки 0.3 не ждёт —
   **подаёт человек сам после своего «да»** — «да» дано 2026-12-08 (второе
   сообщение). **Подано 2026-12-10 в 22:01 по Еревану** (человек,
   сообщение того же дня): подписанный ImID ԴԻՄՈՒՄ «պարզաբանում
   տրամադրելու մասին» от 10.12.2026, 3 страницы, текст — ниже, без
   изменений, шапка — как у заявления 28.11 (ԱՁ, ՀՎՀՀ, номер
   госрегистрации, почта); письмом с почты человека на
   `secretariat@petekamutner.am`, тема — ниже. Подписанный PDF — в папке
   писем человека, в репозитории его нет. **Зарегистрировано 2026-12-11 в
   12:03 по Еревану: входящий Կ/61276-2026** (решения человека 2026-12-11,
   п. 7): уведомление и квитанция (PDF) пришли в 12:03 с
   `mulberry2@taxservice.am`; поле срока ответа в квитанции пустое — срок
   смотреть на e-request.am по контрольному коду (код — не в репозитории,
   Правило 11); квитанция — в папке писем человека; ответ — почтой
   и бумажным письмом (`docs/letters/README.md`, сводка). Ответ — сверить
   перед этапом 6, а ответ на вопрос 4 — со строкой [15] справки работнику
   (решения человека 2026-12-09, п. 2).
   Подписанным ImID ԴԻՄՈՒՄ
   «պարզաբանում տրամադրելու մասին», как заявления 28.11 и 30.11
   (`docs/letters/README.md`): шапка — как у заявлений 18.11 (ԱՁ, ՀՎՀՀ,
   номер госрегистрации), без адреса; письмом на
   `secretariat@petekamutner.am`. Статьи — по тексту arlis 230455, сверено
   2026-12-08 (ст. 30, 103, 109, 134, 253, 254, 263, 267). Вопросы 3
   и 4 — решения человека 2026-12-08 по этапу 4 (выше, «Этапы»): трудовой
   договор и зарплата директора-участника, медстраховка работника с 2027
   года; статьи — по тексту arlis 218832 (закон ՀՕ-252), 227661 (ТК)
   и 230432 (ՀՕ-459-Ն), сверено 2026-12-09. Ответ ՊԵԿ — сверить перед
   этапом 6. Тема: «Շրջանառության հարկ վճարող ՍՊԸ-ի շահութահարկի տարեկան
   հաշվարկի, փոխկապակցվածության, տնօրենի աշխատավարձի և աշխատողի
   առողջության ապահովագրավճարի մասին». Текст под шапкой:

   > Ես անհատ ձեռնարկատեր եմ և մշակում եմ Kvartik ծրագիրը, որով
   > շրջանառության հարկ վճարողները դուրս են գրում հաշիվներ և ակտեր, վարում
   > են եկամուտների և ծախսերի գիրքը, հաշվարկում են շրջանառության հարկը
   > և տեսնում են հարկային հաշվարկների ներկայացման ժամկետները։ Ծրագիրը
   > հարմարեցնում եմ նաև շրջանառության հարկ վճարող սահմանափակ
   > պատասխանատվությամբ ընկերությունների (այսուհետ՝ ՍՊԸ) համար։
   > Ժամկետները, շրջանառության հարկի կիրառումը և աշխատավարձից պահվող
   > գումարները ճիշտ ցույց տալու համար խնդրում եմ պարզաբանել ստորև նշված
   > չորս հարցը։ 1-ին և 2-րդ հարցերի հոդվածները՝ Հայաստանի Հանրապետության
   > հարկային օրենսգրքի (այսուհետ՝ Օրենսգիրք)։
   >
   > **1. Շահութահարկի տարեկան հաշվարկը շրջանառության հարկ վճարող ՍՊԸ-ի
   > դեպքում**
   >
   > Օրենսգրքի 253-րդ հոդվածի 1-ին և 2-րդ մասերի համաձայն՝ ռեզիդենտ
   > առևտրային կազմակերպությունների համար շրջանառության հարկը 256-րդ
   > հոդվածով սահմանված՝ հարկման օբյեկտ համարվող գործունեության տեսակների
   > իրականացման համար փոխարինում է ԱԱՀ-ին և (կամ) շահութահարկին։ 263-րդ
   > հոդվածի 1-ին մասով շրջանառության հարկ վճարողի համար պահպանվում են այլ
   > հարկերի հաշվարկման և վճարման կարգերը, իսկ 2-րդ մասի 1-ին կետով նա
   > ազատվում է 135-րդ հոդվածով սահմանված շահութահարկի կանխավճարների
   > կատարումից։ 103-րդ հոդվածի 1-ին մասի 1-ին կետով ռեզիդենտ
   > կազմակերպությունները համարվում են շահութահարկ վճարողներ, և նույն
   > հոդվածի 2-րդ մասում շրջանառության հարկ վճարողները նշված չեն։ 134-րդ
   > հոդվածի 1-ին մասի համաձայն՝ ռեզիդենտ շահութահարկ վճարողները մինչև
   > հաշվետու ժամանակաշրջանին հաջորդող հարկային տարվա ապրիլի 20-ը ներառյալ
   > հարկային մարմին են ներկայացնում շահութահարկի հաշվարկ։
   >
   > Խնդրում եմ պարզաբանել.
   >
   > ա) Պարտավո՞ր է արդյոք ամբողջ հարկային տարում շրջանառության հարկ վճարող
   > ՍՊԸ-ն ներկայացնել 134-րդ հոդվածի 1-ին մասով սահմանված շահութահարկի
   > տարեկան հաշվարկը, եթե տարվա ընթացքում նրա բոլոր եկամուտները ստացվել
   > են 256-րդ հոդվածով սահմանված՝ հարկման օբյեկտ համարվող գործունեությունից
   > (օրինակ՝ միայն ծառայությունների մատուցումից)։ Եթե այո՝ հաշվարկը
   > ներկայացվու՞մ է զրոյական հարկման բազայով։
   >
   > բ) Եթե ՍՊԸ-ն տարվա ընթացքում ստացել է 109-րդ հոդվածի 4-րդ մասով
   > սահմանված եկամուտ, որը 256-րդ հոդվածով սահմանված հարկման օբյեկտում
   > չի ներառվում (օրինակ՝ անհատույց ստացված ակտիվներ, պարտավորությունների
   > զեղչումից կամ ներումից եկամուտ, ապահովագրական հատուցում, տույժեր
   > և տուգանքներ՝ համապատասխանաբար 1-ին, 6-րդ, 7-րդ և 9-րդ կետեր), այդ
   > եկամտի մասով շահութահարկը հաշվարկվու՞մ և ներկայացվում է 134-րդ հոդվածի
   > 1-ին մասով սահմանված տարեկան հաշվարկով՝ մինչև հաջորդ տարվա ապրիլի
   > 20-ը։
   >
   > **2. Անհատ ձեռնարկատիրոջ փայաբաժինը ՍՊԸ-ում**
   >
   > Օրենսգրքի 30-րդ հոդվածի 1-ին մասի 1-ին կետի համաձայն՝
   > կազմակերպությունները և (կամ) ֆիզիկական անձինք համարվում են
   > փոխկապակցված, եթե ռեզիդենտ առևտրային կազմակերպության կանոնադրական
   > (բաժնեհավաք) կապիտալի 20 տոկոս և ավելի փայաբաժինը պատկանում է այլ
   > ռեզիդենտ առևտրային կազմակերպությանը, անհատ ձեռնարկատիրոջը կամ նոտարին։
   > 254-րդ հոդվածի 3-րդ մասի 5-րդ կետի համաձայն՝ 30-րդ հոդվածի 1-ին մասի
   > համաձայն փոխկապակցված համարվող կազմակերպությունները և անհատ
   > ձեռնարկատերերը չեն կարող համարվել շրջանառության հարկ վճարողներ, իսկ
   > 267-րդ հոդվածի 5-րդ մասի 6-րդ կետի համաձայն՝ միկրոձեռնարկատիրության
   > սուբյեկտներ։
   >
   > Օրինակ՝ ֆիզիկական անձը հաշվառված է որպես անհատ ձեռնարկատեր,
   > շրջանառության հարկ վճարող է, և նրան է պատկանում ռեզիդենտ ՍՊԸ-ի
   > կանոնադրական կապիտալի 20 տոկոս և ավելի փայաբաժինը։ Խնդրում եմ
   > պարզաբանել.
   >
   > ա) Այդ դեպքում 30-րդ հոդվածի 1-ին մասի 1-ին կետով փոխկապակցված են
   > համարվում և՛ ՍՊԸ-ն, և՛ անհատ ձեռնարկատերը, թե՞ միայն ՍՊԸ-ն։
   > Նշանակություն ունի՞ արդյոք, թե փայաբաժինը ձեռք է բերվել որպես անհատ
   > ձեռնարկատեր, թե որպես ֆիզիկական անձ (օրինակ՝ ՍՊԸ-ն հիմնադրելիս՝
   > անհատ ձեռնարկատեր հաշվառվելուց առաջ)։
   >
   > բ) 254-րդ հոդվածի 3-րդ մասի 5-րդ կետով շրջանառության հարկ վճարող
   > (և 267-րդ հոդվածի 5-րդ մասի 6-րդ կետով՝ միկրոձեռնարկատիրության սուբյեկտ)
   > չեն կարող համարվել և՛ ՍՊԸ-ն, և՛ անհատ ձեռնարկատերը, թե՞ նրանցից միայն
   > մեկը։
   >
   > **3. ՍՊԸ-ի գործադիր մարմնի (տնօրենի) հետ աշխատանքային պայմանագիրը
   > և աշխատավարձը**
   >
   > «Սահմանափակ պատասխանատվությամբ ընկերությունների մասին» օրենքի 43-րդ
   > հոդվածի 1-ին մասի համաձայն՝ ընկերության գործադիր մարմինն ընտրվում է
   > ընդհանուր ժողովի կողմից, կարող է ընտրվել նաև ոչ ընկերության
   > մասնակիցների թվից, և ընկերության ու ընկերության գործադիր մարմնի
   > գործառույթներն իրականացնող անձի միջև կնքվում է պայմանագիր։ Հայաստանի
   > Հանրապետության աշխատանքային օրենսգրքի 13-րդ հոդվածի 1-ին մասի
   > համաձայն՝ աշխատանքային հարաբերություններում աշխատողն աշխատանքային
   > գործառույթները կատարում է որոշակի վարձատրությամբ, իսկ նույն
   > օրենսգրքի 109-րդ հոդվածի 4-րդ մասում նշված են իրավաբանական անձանց
   > գործադիր մարմինների անդամների հետ կնքված աշխատանքային պայմանագրերը։
   >
   > Խնդրում եմ պարզաբանել. պարտավո՞ր է արդյոք ՍՊԸ-ն իր մասնակցի հետ, որը
   > միաժամանակ ընկերության գործադիր մարմինն է (տնօրենը), կնքել
   > աշխատանքային պայմանագիր և նրան վճարել աշխատավարձ (և դրանից հաշվարկել
   > ու պահել եկամտային հարկ և սոցիալական վճար), թե՞ գործադիր մարմնի
   > գործառույթները կարող են իրականացվել առանց աշխատանքային պայմանագրի
   > և առանց վարձատրության։
   >
   > **4. Վարձու աշխատողի առողջության համընդհանուր ապահովագրավճարը 2027
   > թվականից**
   >
   > «Առողջության համընդհանուր ապահովագրության մասին» օրենքի 13-րդ հոդվածի
   > 1-ին մասի համաձայն՝ ապահովագրավճարի դրույքաչափը մեկ անձի հաշվով
   > ամսական 10 800 դրամ է։ 14-րդ հոդվածի 3-րդ մասի համաձայն՝ 11-րդ
   > հոդվածի 2-րդ մասի 11-րդ կետով սահմանված խմբում ներառված անձանց համար
   > վճարման ենթակա է ամսական ապահովագրավճարի հարյուր տոկոսը, «որը
   > վճարվում է հարկային գործակալի կամ հարկային գործակալի պարտականությունից
   > ազատված գործատուների վարձու աշխատողների կողմից», 15-րդ հոդվածի 1-ին
   > մասի համաձայն՝ հարկային գործակալներն այն արտացոլում են եկամտային հարկի
   > և սոցիալական վճարի ամսական հաշվարկում, իսկ 14-րդ հոդվածի 9-րդ մասի
   > համաձայն՝ գործատուները կարող են աշխատողների համար վճարման ենթակա
   > ապահովագրավճարներն ամբողջությամբ կամ մասնակի վճարել։ Այդ դրույթներն
   > ուժի մեջ են մտնում 2027 թվականի հունվարի 1-ից (45-րդ հոդվածի 1-ին
   > մասի 6-րդ և 8-րդ կետեր)։
   >
   > Խնդրում եմ պարզաբանել. 2027 թվականի հունվարի 1-ից հարկային գործակալը
   > (ՍՊԸ-ն կամ անհատ ձեռնարկատեր գործատուն) 10 800 դրամ ամսական
   > ապահովագրավճարը պահո՞ւմ է վարձու աշխատողի հաշվարկված աշխատավարձից
   > (ինչպես եկամտային հարկը և սոցիալական վճարը), թե՞ վճարում է իր
   > միջոցներից, եթե աշխատանքային պայմանագրով այլ բան նախատեսված չէ։
   >
   > Պատասխանը խնդրում եմ ուղարկել էլեկտրոնային փոստով։
   >
   > Հարգանքով՝ [անուն, ազգանուն], ԱՁ

### РИСКИ И ЛОВУШКИ

- Юрлицо — не ИП: закон требует от него бухгалтерского учёта и отчётности
  юрлица — **подтвердилось 2026-12-04** (ՀՕ-282-Ն, ст. 2, 7, 11; выше,
  «Разведка»): «книги доходов и расходов» не хватит, и полный вариант —
  другой продукт. Вариант «рядом с бухгалтером» обязан говорить это в окне,
  иначе человек решит, что учёт ООО ведёт программа.
- Связанность (НК, ст. 30, ч. 1): у ООО налог с оборота закрывает доля
  участника, а не оборот, и программа о ней не знает — без ответа в профиле
  квартал неполон. У ИП с 0.0.247 — только слова (задача 152): форма
  профиля, экран налога и лендинг.
- Учёт по закону — начислением по стадии завершённости (435-Ն), налог — по
  дню услуги: числа бухгалтерии и программы у ООО разойдутся, и слова должны
  говорить, какие числа чьи.
- Термины — как в законе и у ՊԵԿ (CLAUDE.md, «Общее»): русское
  и английское имя каждой формы — как их пишет ՊԵԿ, а не придуманные; нет
  устоявшегося перевода — решает человек.
- Смена формы и слияние по полям (с 0.0.258): `form` и `name` сливаются
  каждое само по себе, а смысл имени у формы свой (у ԱՁ — с «ԱՁ», у ՍՊԸ —
  без формы). Сменят форму на одном устройстве, а имя поправят на другом —
  слитый профиль назовёт ՍՊԸ «ԱՁ …», а данные человека с одной стороны
  и форма ՍՊԸ с другой — порча, и слияние возьмёт запись целиком. Пока формы
  не сменить, этого не бывает; выбор формы только при создании базы
  (этап 5) это и закрывает.
- Человек впишет в название ՍՊԸ форму сам («Օրինակ ՍՊԸ») — выйдет
  «Օրինակ ՍՊԸ» ՍՊԸ: подсказка поля и проверка — на этапе 5.
- Отставшие версии (ревью этапа 1): с 0.0.258 формат знает `llc`, а окно
  с ним не работает — документ без формы, годовые платежи ԱՁ, общая ошибка
  сохранения формы профиля. Пока ՍՊԸ заводят только тесты, этого не бывает;
  копия с ՍՊԸ от версии этапа 5 и дальше должна быть для них «новее» —
  поэтому этап 5 поднимает формат (выше, «Этапы», и шапка
  `format::FORMAT_VERSION`).
