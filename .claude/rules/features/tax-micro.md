---
paths:
  - "crates/core/src/tax/**"
  - "crates/core/rules/**"
  - "crates/core/src/model/profile.rs"
  - "crates/app/src/ui/tax.rs"
  - "crates/app/src/ui/deadlines.rs"
  - "crates/app/src/ui/profile.rs"
trigger: model_decision
description: "Micro-entrepreneurship: years, applications, leaving for turnover tax, what the window shows. Read before changing the regime of a year in tax, profile or deadlines."
---

# Микропредпринимательство

> What is released and must keep working (rule 4). A new feature of this area gets a line here, in English;
> its history goes to CHANGELOG.md. «Выше» and «ниже» mean the neighbouring entries of `features/`.

- **The rules of 2027** (KV-188, rules 2027.2; the law ՀՕ-545-Ն of 2026-12-22, arlis 235961 and 236071). Records of 2026 end on 2026-12-31, the
  new ones start on 2027-01-01, and a sum takes the record of its own day:
  - the threshold is 50 million ֏ (`micro_threshold`; Tax Code, 267(3), 268(1)(2)). Last year's turnover is compared with the threshold of
    the year of the regime: 30 million in 2026 end the regime of 2026 and do not close 2027;
  - a service or work received from a micro-entrepreneur is not deducted from turnover tax (`turnover_expenses`, 258(6)(2)); goods are. The app
    does not know the supplier's regime: the kind of expense `Nature::MicroServices` is offered from the day of the rule to those who have a
    deduction (`turnover::micro_services_offered`), and while a quarter has none marked the tax screen asks
    (`QuarterTax::micro_services_unmarked`), and so do the numbers for the return (`ReportMicroServices`): the main screen leads there past the tax
    screen. Silence would deduct too much (rule K1);
  - a carry does not survive a year on micro or on the general regime (`turnover_carry`, `ends_on_return`; 258(7)). The app dropped it at a whole
    micro quarter before, too; new: it is dropped also when the person leaves micro in the first quarter of 2027 or later, and the words name the
    law (`QuarterTax::carry_cut`). Q1 after a micro year: the carry is still asked and a stated one still counts — whether the person went back
    within that year the app does not know until the day of the application is marked, and «not marked» is not «did not» (rule K1); the words say
    which carry fits (`QuarterTax::carry_after_micro`). Who returned in 2026 keeps the numbers of before: whether the new sentence reaches
    them is a question to ՊԵԿ (`docs/letters/`, 2027-01-01; the owner's decision of that day: the sum stays, the app says so). A remainder of
    before gets to the quarter of the return in two ways: with the chain, when micro is left in its first quarter, or stated by the person, who
    has no other return to take it from. While it may be in the carry of a quarter from 2027, the tax screen and the numbers for the return say
    `TaxCarryKept` (`QuarterTax::carry_kept`, counted after the sum and never changing it; on the tax screen the words stand as paragraphs of their own,
    `.tax-main > p + p`); what a later stated carry consists of the app does
    not know, so it may hold the remainder, and leaving turnover tax again ends it. The words need the day of the application: it is marked in 2027
    too (the next entry);
  - the years in the profile name their own threshold when it differs from this year's (`turnover::micro_threshold`);
  - an act of ՊԵԿ on certain violations closes both regimes until the end of the fourth year after the year of the act (254(3)(9)–(12), 255(1)(6),
    267(5)(13)–(16), 268(1)(6); only acts drawn up from 2027-01-01: ՀՕ-545-Ն, 19(9)). The app knows no acts and counts nothing by the record
    `regime_bans`: it gives the day and the source of one sentence, `RegimeBans`, last under the years in the profile and under the threshold on
    `/tax/` (the owner's decision 2027-01-01).
  Tests: `the_micro_threshold_is_fifty_million_from_2027`, `micro_services_are_not_deducted_from_2027`,
  `the_expense_rule_of_2027_differs_only_in_micro_services`, `micro_services_are_offered_from_the_day_of_the_rule`,
  `a_return_from_2027_ends_the_carry_by_law`, `a_carry_into_the_quarter_of_leaving_micro_ends_from_2027`,
  `the_carry_after_a_micro_year_is_asked_with_the_law`, `numbers_of_2027_ask_to_mark_micro_services`,
  `an_old_carry_kept_by_a_return_in_2026_is_named_from_2027`, `an_old_carry_stated_after_the_return_is_named_from_2027`,
  `numbers_of_2027_speak_of_an_old_carry`,
  `landing::the_tax_page_says_what_acts_close_both_regimes`, the case `trade-micro-services.json`, in the browser
  `a_designer_marks_a_micro_service` and the hint of the years in the test of the profile form (`ui/tests/tax.rs`).
- **The application for turnover tax after leaving micro is marked after its deadline too** (KV-182, the owner's decision of 2027-01-02; until then only within the
  20 days, and who applied in time but opened the app later had no numbers for the rest of the year). When the deadline is over, the row stays on the deadlines
  screen until 31 December of the year after the one of leaving, marked or not (`deadlines::after_micro_passed`; two rows when micro was left in both years): a day is
  marked, taken back and corrected, and the quarters count as with a mark made in time. The app does not know whether the person applied, so an unmarked row has calm
  words (`ApplyPassed`), not «Срок прошёл …», and an empty day: today's would make a timely application late.
  A day out of time stays «with the accountant», and the row says so, before the deadline too: later than it (`DeadlineAppliedLate`) or before the leaving itself, which
  does not count (`DeadlineAppliedEarly`; 254(1)(4)); the words lead to the tax screen on the last quarter of that year that has begun — by spring it opens on another. Such a
  day is no return to turnover tax, so the words about a carry stated for Q1 of the next year stay as without a day (`turnover::after_micro_year`).
  The row is on that screen only: reminders, the main screen, the office summary and the calendar take deadlines from `between`. Closed quarters keep their snapshots,
  and a difference is named as after any other change. Tests: `an_application_after_micro_is_marked_until_the_end_of_the_next_year`,
  `a_passed_application_after_micro_is_only_on_the_deadlines_screen`, `a_mark_after_the_deadline_leaves_closed_quarters_alone`,
  `an_application_not_in_time_keeps_the_words_about_the_carry`, in the browser `an_application_after_micro_is_marked_after_its_deadline`,
  `an_old_carry_is_named_once_the_application_is_marked_in_2027`.

- **Микропредпринимательство** (с 0.0.126, задача 100): год, на который
  подано заявление о нём, — отметкой в профиле (`ProfileData::micro`,
  годы, а не даты: заявление подают на год, НК 267(1)). В таком году
  налогов с деятельности нет (269(1)): ни строк, ни налога квартала, ни
  закрытия, ни чисел для расчёта, ни налога на прибыль; карточка на главном —
  оборот года, и прошлый квартал «к уплате» не встаёт. Режим кончают записи
  файла правил: оборот прошлого года больше порога `micro_threshold` — весь
  год (267(3)); оборот этого года больше порога или доход по коду
  `micro_exclusions` — со дня превышения или услуги до конца года (268(1)),
  и в налог не идёт ничего: дальше налог с оборота по заявлению или НДС, это
  считает бухгалтер, и годовые платежи тоже (`Status::General`), а окно
  говорит «вы не микропредприятие», не «налогов нет»; перешедшему порог
  срок заявления о налоге с оборота — 20 дней (254(1)(3)), ушедшему по коду
  заявления нет: код закрывает и налог с оборота. Пропуск квартала — то, без
  чего не узнать, длится ли режим (rule K1): доход без курса и нечитаемые
  записи — порог, кодов в профиле нет или доход без кода рядом
  с закрывающим — код, доход «аренда, проценты, роялти» с начала года —
  договор (267(5)(11): проценты на остаток текущего счёта программа от
  других не отличит). Торговлю и услуги, которым режим закрыт словами
  (267(5)(1) и (2)), программа по кодам не узнаёт: у кодов, похожих на них, —
  запись `micro_doubts` файла правил (45–47, 62.01, 69, 71.1, 73, 74.1, 74.3,
  86, 96.02; список — решение человека 2026-12-01, с 2026-01-01), — в году
  микропредпринимательства экран налога и строка кода в форме профиля
  предупреждают «похож… режим, скорее всего, закрыт — сверьте с бухгалтером»
  (`Key::MicroDoubtful`, с 0.0.227, задача 101), а режим идёт: это
  предупреждение, а не запрет; код 69 — тоже здесь. Гербовый сбор — по
  обороту года по шкале всех ИП (ՀՕ-245-Ն 9(1)(5)(գ), 12(1)(2)) в срок налога
  на прибыль (15(2)), с «сверьте» у ИП только по приложению 3: отчёта у него
  нет, а база сбора — оборот отчёта, «нет базы — нет и сбора» (ответ ՊԵԿ
  на запрос автора программы ԿՊ//3-3/16168-2026 от 01.12.2026, вопрос 24;
  об ИП только по приложению 3 он прямо не говорит). Соцплатёж самозанятого
  (ՀՕ-244-Ն 2(9), 6(2)(4)) — «Не обязателен» (`Key::AnnualOptional`) со
  словами, что платить его можно добровольно, и ссылкой на тот же ответ
  (вопрос 20; с 0.0.225, решение человека 2026-12-01; до неё — «нет
  значения», закон двоился: 5(1)(3) и 5(8)), а в итоге года к сроку его
  нет, как у не участвующего: итог — гербовый сбор, полный. Налога на
  прибыль в итоге нет вовсе, а не ноль: иначе неизвестный сбор выглядел бы
  итогом «0 ֏». Сроки — заявление о режиме, отчёт об обороте (270(1))
  и гербовый сбор вместо кварталов и заявления о налоге с оборота;
  ежемесячный расчёт подоходного налога (270(2)) — словами: только за месяцы,
  когда есть обязанность удержать налог, а без таких выплат его нет (вопрос
  21; с 0.0.225); работников программа не ведёт. Год микропредпринимательства
  целиком в остановке и без дохода — «сбора нет», как у налога с оборота, без
  срока сбора (`annual::stopped_all_year`, с 0.0.227; до неё — осторожно
  нижней ступенью). Субъект — термином кодекса: «субъект
  микропредпринимательства», «micro-entrepreneurship entity» (с 0.0.227; ниже
  в тексте «микропредприятие» — то же). Год без отметки считается налогом с оборота, как до
  0.0.126. Отмеченный раньше год форма показывает всегда, и снятым тоже:
  в окне выбора — только прошлый, этот и следующий.
  Заявление о микропредпринимательстве на год и заявление о налоге с оборота
  после ухода с него по порогу — «Подано» с днём подачи на экране сроков
  (с 0.0.243, задача 139; формат 29, `ProfileData::micro_applied`,
  `turnover_after_micro`): строка срока там не ссылкой, под ней поле дня (по
  умолчанию сегодня, не позже него) и «Подано», отмеченное — днём и «Вернуть»
  (`ui/deadlines.rs`, `FiledRow`); срок сделан, и напоминания нет, а до отметки
  напоминание на главном говорит «Подали — отметьте день подачи на экране
  сроков». День года без отметки микропредпринимательства расчёт не читает,
  а форма профиля этих дней не правит вовсе: берёт их из профиля транзакции
  записи как есть — правка карты, которой человек не просил, при слиянии по
  полям перекрыла бы отметку другого года с другого устройства (ревью задачи
  139). Подавший заявление о налоге с оборота с дня ухода по порогу по 20-й
  день (с переносом, `turnover::after_micro`; поданное раньше ухода не
  учитывается — НК 254(1)(4)) — плательщик налога с оборота с дня ухода до конца
  года (НК 254(1)(3); `turnover::Joined`): квартал — обычный расчёт с
  закрытием, числами и шагами; весь день ухода — в налоге, со сделкой на
  пороге; расходы до дня ухода не вычитаются; дальше действует порог налога
  с оборота — по обороту всего года, вместе с периодом
  микропредпринимательства, коды закрытия — его; годовые платежи —
  налог на прибыль и соцплатёж с месяца ухода, он целиком, гербовый сбор по
  обороту всего года (`Annual::joined`); сроки — кварталы с квартала ухода
  и годовые платежи, без заявления 20 февраля и сбора
  микропредпринимательства за этот год, а отчёт об обороте (270(1)) —
  показывается: подаёт ли его ушедший, закон прямо не говорит; квартал
  перехода несёт пропуски периода микро — «аренда, проценты, роялти» с начала
  года и доход до ухода без кода с начала года (с 0.0.245; до неё — только
  своего квартала), — и с ними неполон (ревью задачи 139).
  Это прочтения программы (предложение агента, принятое человеком
  2026-12-04, задача 151), и экраны налога и годовых платежей называют их
  со «сверьте с бухгалтером» (`Key::TaxJoined`, `AnnualJoined`). А доход по
  коду, закрывающему налог с оборота (254(3)(3.1), код 69), в этом году до
  дня ухода или в сам этот день налога с оборота не даёт вовсе (с 0.0.245,
  решение человека 2026-12-04; агент в 0.0.243 читал обратное): с дня ухода —
  к бухгалтеру, как у ушедшего без заявления, без месяцев налога на прибыль
  и соцплатежа и сроков кварталов и годовых платежей этого года, а экраны
  налога и годовых платежей говорят это с днём ухода и кодом
  (`Key::TaxJoinedCode`, `AnnualJoinedCode`). День не в 20 дней с ухода — раньше него или позже
  срока — к бухгалтеру, как раньше, и экран налога говорит, что с дня ухода —
  НДС и что поданное до ухода не учитывается (`QuarterTax::applied_outside`,
  `Key::TaxLeftMicroOutside`). Перенос вычета, пришедший к кварталу года
  микропредпринимательства, цепочка дальше не несёт, как раньше, но у
  квартала со строкой с вычетом окно говорит «сверьте»
  (`QuarterTax::carry_dropped`, вопрос 22 письма ՊԵԿ); у доходов «аренда,
  проценты, роялти» — что о вкладе и дне договора закон прямо не говорит
  (вопрос 23). Держат это тесты ядра
  `leaving_micro_with_an_application_is_turnover_from_that_day`,
  `a_late_or_missing_application_leaves_micro_to_the_accountant`,
  `after_joining_the_turnover_codes_end_the_regime`,
  `a_closing_code_before_leaving_micro_leaves_the_year_to_the_accountant`,
  `a_closing_code_before_leaving_micro_leaves_no_turnover_month`,
  `a_closing_code_before_leaving_micro_has_no_turnover_deadlines`,
  `a_carry_through_a_micro_year_is_named`,
  `the_joined_quarter_keeps_the_gaps_of_the_micro_period`,
  `a_year_joined_after_micro_pays_from_the_month_of_leaving`,
  `a_year_joined_after_micro_has_turnover_deadlines`,
  `filed_micro_applications_are_done` и браузерные
  `a_micro_application_is_marked_filed_on_the_deadlines_screen`,
  `a_closing_code_before_joining_is_named`.
