---
paths:
  - "crates/core/src/tax/payroll.rs"
  - "crates/core/src/tax/payroll/**"
  - "crates/core/src/tax/deadlines.rs"
  - "crates/core/src/tax/turnover.rs"
  - "crates/core/src/model/payroll.rs"
  - "crates/core/src/model/payroll/**"
  - "crates/core/src/model/profile.rs"
  - "crates/core/rules/**"
  - "crates/app/src/ui/payroll.rs"
  - "crates/app/src/ui/legal_form.rs"
  - "crates/app/src/ui/tests/payroll.rs"
  - "crates/app/src/ui/tests/llc.rs"
  - "crates/app/tests/llc_hidden.rs"
trigger: model_decision
description: "Limited liability companies (ՍՊԸ) and payroll: taxes, deadlines, employees, the monthly return; hidden from people until KV-192. Read before changing tax/payroll, model/payroll, the legal form or ui/payroll.rs."
---

# ՍՊԸ (ООО) и зарплата — скрыты до KV-192

> What is released and must keep working (rule 4). A new feature of this area gets a line here, in English;
> its history goes to CHANGELOG.md. «Выше» and «ниже» mean the neighbouring entries of `features/`.

- **ՍՊԸ: налоги и сроки** (с 0.0.259, задача 148, этап 2; ՍՊԸ людям не
  видно до этапа 6 — `features/storage.md`, «Правовая форма профиля»; закон
  сверен по тексту arlis 230455 и 230046 2026-12-08). Налог квартала,
  закрытие, шаги, числа для расчёта и сроки кварталов у ՍՊԸ — те же, что
  у ԱՁ: заявление новой организации — до 20-го дня после дня
  госрегистрации (НК, ст. 254, ч. 1, п. 2; день — `Person::registered`),
  а за полный квартал внутри остановки расчёта нет (ст. 53, ч. 8 — любой
  плательщик). Годовых платежей «за себя» у ՍՊԸ нет (`ProfileData::pays_for_self`,
  `annual::Annual::own`): налог на прибыль 5 000 ֏ в месяц — только у ԱՁ
  (ст. 125, ч. 3), гербовый сбор платят физлица, ԱՁ и нотариусы (ՀՕ-245-Ն,
  ст. 11, ч. 1), соцплатёж и медстраховка — за человека: платежи — «правила
  нет», итога нет, карточки на главном и строки в сводке конторы нет,
  строка экрана налога — «у ООО их нет», экран годовых платежей говорит
  почему (`Key::AnnualOrganization`) и что годового расчёта
  налога на прибыль нет (`Key::AnnualProfitReturn`), — а сроков годовых
  платежей, медстраховки и декларации нет, и о проживании список сроков не
  спрашивает. **The yearly profit-tax return** (since 0.0.312, KV-148, the reply of ՊԵԿ
  ԿՊ//3-3/17289-2026 of 2026-12-26, question 1): a company on turnover tax is not a payer of profit
  tax (Tax Code, art. 253(2)) and files none, so there is no deadline for a year wholly on turnover tax
  (`Annual::no_profit_return`; from 0.0.261 to 0.0.311 it stood «на всякий случай»). A year in which
  the company left the regime (a link, the threshold, a code; not leaving micro) keeps the deadline of
  20 April by the record `profit_return` (art. 134(1)): `deadlines::Kind::ProfitReturn { year, payer }`,
  where `payer` is the day it became a payer of profit tax, with the line `DeadlineProfitReturnPayer` under
  the day and on the yearly screen (`Annual::profit_payer`). A year wholly on the general regime has
  neither: an accountant counts it. У ԱՁ его нет (налог на прибыль ԱՁ — твёрдой суммой, ст. 125, ч. 3),
  и в общем календаре всех ИП и на сайте — тоже (`deadlines::general`).
  Взаимосвязанные лица (ст. 30, ч. 1): ответ профиля «есть с такого-то
  дня» (`Related::Since`) — налог с оборота и микропредпринимательство
  закрыты с этого дня до конца года (ст. 255, ч. 1, п. 3; ст. 268, ч. 1,
  п. 3), а в следующие годы — с 1 января, при любом обороте (ст. 254, ч. 3,
  п. 5; ст. 267, ч. 5, п. 6; `turnover::Leaving::Related`,
  `Key::TaxLeftRelated` с днём связи из профиля — `Leaving::Related(день)`,
  а не днём ухода: в следующие годы уход — с 1 января, а слова называют
  день связи и срок заявления от него (ревью этапа 3); русские слова — решение человека
  2026-12-08: все четыре статьи, «в следующие годы» — пока связь есть,
  и заявление ст. 255, ч. 2 плательщика налога с оборота в 20 дней
  с основанием и днём; английские и армянские — тоже его решение
  2026-12-08, армянские словами закона «համարվում է փոխկապակցված»): доход
  до этого дня — в налоге, кварталы до
  него — со сроками и закрытием, а их закрытые снимки с поданным не
  «расходятся» (ревью этапа 2); после — ни кварталов, ни заявления; без ответа каждый
  квартал ՍՊԸ неполон и не закрывается (`Gaps::related`,
  `Key::TaxRelatedUnknown`), а слов ԱՁ о доле в фирме (`RelatedShare`,
  `MicroRelatedShare`) у ՍՊԸ нет. По-английски — «considered related
  to other organizations or persons (Tax Code, Art. 30(1))», как «considered
  to be related» английского НК на arlis (решение человека 2026-12-08),
  а не «related parties». Связь, которая кончилась (с 0.0.263, этап 5а,
  формат 32; `Related::Ended`, `Related::closes`): год её появления закрыт
  с её дня до конца, хоть она и кончилась в нём же (ст. 255, ч. 1, п. 3);
  год, на 1 января которого она есть, — целиком (ст. 254, ч. 3, п. 5);
  с года без неё на 1 января — снова налог с оборота, и в первый такой год
  экран налога говорит, что только при заявлении до 20 февраля (ст. 254, ч. 1,
  п. 1; `Related::freed_in`, `Key::TaxAfterRelated`). **The day of that application** (since 0.0.312, format
  36, `ProfileData::turnover_after_related`, by the year) is marked «Подано» on the deadlines screen, like the
  applications of a micro year, and after the deadline too, until the deadline of quarter IV
  (`deadlines::after_related_passed`); in time — the tax screen says so; later than the deadline — from
  1 January the company is a VAT payer (art. 59(1)(1)): the year leaves the regime
  (`turnover::Leaving::LateAfterRelated`), there is no tax, no deadlines and no file for ՊԵԿ
  (`AccDocError::LateApplication`), and the words send to the accountant; файл ՊԵԿ — по тому же правилу на день услуги
  (`Related::closed_on`). Слова экранов, которые у ԱՁ говорят «ИП», у ՍՊԸ —
  свои (`…Llc`: квартал до госрегистрации, заявление новой организации,
  уход с режима, перечень сроков, правила годовых, файл ՊԵԿ). Держат это
  тесты ядра `a_link_that_ended_closes_only_its_years`,
  `an_llc_file_follows_its_related_answer`. Квартал целиком вне налога с оборота —
  и оборот прошлого года больше порога у ԱՁ — карточка на главном без суммы:
  «0 ֏ к уплате» было бы неправдой (с 0.0.259, ревью этапа 2). Слова этапа 2
  утвердил человек 2026-12-08 (кроме армянских и английских `TaxLeftRelated`
  — решает он). Держат это тесты ядра
  `related_parties_close_turnover_tax_to_an_llc`,
  `an_llc_has_no_annual_payments_for_itself`,
  `an_llc_has_quarters_and_the_application_only`,
  `an_llc_stops_applies_and_closes_like_the_law_says`,
  `an_llc_files_the_profit_return_only_after_leaving`,
  `the_first_year_without_the_link_has_its_application`,
  `an_llc_row_has_no_annual_payments` и браузерный
  `an_llc_has_no_annual_payments_and_is_asked_about_related_parties`
    и `the_application_after_a_link_is_marked_filed`.

- **Зарплата работника — ядро** (с 0.0.262, задача 131 — этап 4 задачи
  148; людям не видна: окно её не заводит — тест `llc_hidden.rs`,
  `the_window_and_the_site_keep_no_payroll`; показывать ли ԱՁ раньше
  запуска ՍՊԸ — решает человек). Работник (`model::payroll::Employee`) —
  только имя, дни приёма и увольнения и как он платит соцплатёж
  (`Social`: со ступенью, 5 % без ступени, не платит, иностранец без права
  проживания — ни соцплатежа, ни гербового сбора, ՀՕ-245-Ն, ст. 11, ч. 2,
  п. 3; не ответил — соцплатёж и сбор «не посчитаны», а не ноль), зарплата
  месяца (`Salary`) — начисленное, драмы,
  одна живая на работника и месяц и только в месяц, когда он работал.
  Удержания месяца (`tax::payroll::Withholding`) — по записям файла правил
  с источником (версия 2026.15; сверено по тексту arlis 2026-12-08):
  подоходный налог 20 % (`payroll_tax`; НК, ст. 150, ч. 1), соцплатёж 5 %,
  а с зарплаты больше 500 000 ֏ — 10 % минус 25 000 ֏, у вступившего по
  заявлению — 5 %, со части сверх 15 минимальных зарплат — ничего
  (`payroll_social`, `minimum_wage` 75 000 ֏; ՀՕ-244-Ն, ст. 6, ч. 2, 3, 6,
  7), гербовый сбор 1 000 / 15 000 ֏ (`payroll_stamp`; ՀՕ-245-Ն, ст. 12,
  ч. 1, п. 1), каждая сумма — целыми драмами, лумы отброшены (НК, ст. 318,
  ч. 1). Медстраховка работника — ниже, «Health insurance of an employee»; без ответа о ней «на руки»
  (`Withholding::net`) и полнота месяца (`Month::complete`) — «не посчитано», а без медстраховки —
  отдельно и так названо (`net_without_health`, `complete_without_health`; ревью этапа 4).  Отказ работника от предела базы соцплатежа (ՀՕ-244-Ն, ст. 6,
  ч. 11) программа не спрашивает — предел у всех. Правка убранного
  работника — отказ (`EmployeeError::Removed`). Месяц агента (`tax::payroll::Month`) — суммы по
  работникам с зарплатой и кто работал без внесённой (такой неполон).
  Срок месячного расчёта и уплаты удержанного — до 20-го следующего месяца
  с переносом за каждый месяц, когда хоть один работник работал хоть день
  (`deadlines::payroll`, `Kind::Payroll`; НК, ст. 156, ч. 1; ст. 158, ч. 1),
  с 0.0.264 — в общем списке сроков (ниже, «Зарплата в окне»). Держат это
  тесты ядра `withholdings_follow_the_law_case_by_case` (случаи, посчитанные
  руками), `what_is_unknown_stays_unknown`,
  `a_month_sums_its_employees_and_names_who_is_missing`,
  `payroll_months_are_due_by_the_20th`, тесты `model::payroll`
  и `employees_and_salaries_are_kinds_of_a_base`.
- **Зарплата в окне** (с 0.0.264, задача 148, этап 5б; формат тот же, 32;
  **людям не видна** до KV-192): экран `#/payroll` внутри
  раздела налога (`ui/payroll.rs`) открыт только браузерным тестам —
  `PAYROLL_OPEN` = `cfg!(test)`: в сборке для людей нет ни строки на экране
  налога, ни раздела, а адрес ведёт на главный (`Screen::from_hash`), и код
  экрана компилятор выбрасывает; файлы окна, которым можно называть
  зарплату, — списком в тесте `llc_hidden.rs`,
  `payroll_is_open_only_to_tests`. Экран — у ԱՁ и ՍՊԸ: месяц стрелками
  (первым — прошлый, пока срок его месячного расчёта не прошёл), срок
  с переносом (`deadlines::payroll_month`), работники месяца — работал хоть
  день или есть зарплата — с полем зарплаты («по отработанному времени, не
  ниже минимума (ТК, ст. 179, 187)», решение человека 2026-12-08; минимум не
  проверяется) и удержаниями: подоходный налог, соцплатёж, гербовый сбор, взнос медстраховки и на руки (без ответа о ней — без неё, и так названо; ниже, «Health insurance of an
  employee»); итог месяца — начислено, удержать и перечислить, и у кого зарплата не внесена, а без единой зарплаты итога нет; «Убрать зарплату месяца» — меткой всех живых записей месяца.
  Работники — форма (имя, дни приёма и увольнения, как платит соцплатёж —
  четыре варианта или без ответа; у дня приёма — заявка о регистрации
  работника до начала работы, НК, ст. 156, ч. 2, штраф — ст. 412, ч. 1),
  «Убрать работника» и «Восстановить» — своей командой `Employee::restore`.
  Отказ работника от предела базы соцплатежа (ՀՕ-244-Ն, ст. 6, ч. 11)
  программа не знает и говорит это. Сроки месячного расчёта — в общем
  списке (`Books::employees`, `salaries`; `deadlines::between`): экран
  сроков (у срока — удержанное без медстраховки, `DeadlinePayrollWithheld`;
  ведёт на экран зарплаты), напоминание на главном, личный календарь
  (сумма посчитанного и слова о медстраховке, `PayrollCalendarNoHealth`,
  `PayrollCalendarPartial`) и сводка конторы; срок у месяца, в котором
  работник работал, даже без внесённой зарплаты, и у месяца с внесённой
  зарплатой, хоть день приёма потом сдвинули. Сумма и слова о полноте —
  только у кончившегося месяца, как налог квартала: зарплату вносят после
  конца месяца. Нечитаемые записи работников и зарплат (`Books::payroll_unreadable`)
  делают месяц неполным, а экран сроков и описание календаря их называют
  (`Gaps::payroll`). Ответ о соцплатеже меняется с месяца (ниже)
  — до 0.0.312 правка пересчитывала и прошлые. Выгрузка года — лист
  XLSX «Зарплата» (`format::export::payroll_sheet`): строка на работника
  и месяц, неизвестное — пустая ячейка, взнос медстраховки — доля
  работника и доля работодателя порознь, сверка — почему (нет ответа или нет правил на месяц),
  «не внесена» — только у месяцев, кончившихся до дня выгрузки. Числа месяца
  полями формы ՊԵԿ (с 0.0.265, этап 5в; `tax::payroll::Numbers`) — блоком
  «Числа для расчёта» под итогом месяца: месячный расчёт агента — приложение
  N 1 приказа ՊԵԿ N 300-Ն (не упрощённый расчёт приложения N 2: его подаёт
  сам работник, чей работодатель освобождён от обязанностей агента, НК,
  ст. 151, ч. 2; ст. 156, ч. 4, п. 1), номера граф — запись файла правил
  `payroll_form` по месяцу: январь–ноябрь 2026 года — без медстраховки
  (приказ N 1436-Ն, п. 3), с декабря 2026 года — с графами 1.14.2 и 3.7
  (приказ N 727-Ն, п. 2; прочтение «отношений после 1 декабря» как месяцев
  зарплаты с декабря — программы), до 2026 года записи нет — «номеров граф
  нет». Раздел I — строка на каждого, кто работал в месяце, и без зарплаты
  тоже (п. 2 порядка): 1.6 и 1.13 — со «скопировать» цифрами, 1.14, 1.14.1
  и 1.14.2 — «система заполнит сама», для сверки, 1.15 и 1.20 — «впишите
  сами»; иностранец без статуса проживания — не в разделе I, а одной строкой
  раздела II с кодом 115 (НК, ст. 156, ч. 1): доход, ставка, число и налог —
  сумма удержанного с каждого, а не ставка от общей суммы, — и суммы строки
  только когда зарплата внесена у всех таких, кто работал, иначе «не
  посчитан» без «скопировать» (ревью налога этапа 5в); номер графы кода
  (2.1) — тоже из записи правил; под числами — что с другими доходами
  работника графа 1.13 и сводные данные шире чисел программы; без ответа
  о соцплатеже — строка в разделе I со словами, что иностранец ушёл бы
  в раздел II. Сводные данные (3.1, 3.4–3.7) — только у полного месяца:
  зарплата внесена у всех, ответ о соцплатеже есть у каждого. Срок месячного
  расчёта называется формой своего месяца (`PayrollTitle`): с декабря 2026
  года — «…и других обязательных платежей» (`DeadlinePayrollOther`).
  Держат это тесты ядра `the_month_numbers_follow_the_form`,
  `the_payroll_form_is_checked`,
  `the_payroll_deadline_is_named_by_the_edition_of_its_month`,
  `payroll_deadlines_are_in_the_list_and_the_reminders`,
  `a_paid_month_keeps_its_deadline_and_unreadable_staff_is_named`,
  `the_personal_calendar_has_the_payroll_month`,
  `the_payroll_sheet_has_the_year_by_month`
  и браузерный `employees_and_salaries_through_the_payroll_screen`.
- **Health insurance of an employee** (since 0.0.312, KV-148; hidden like all payroll; the law ՀՕ-459-Ն as amended by ՀՕ-500-Ն, arlis
  235730, read on 2026-12-29, and the reply of ՊԵԿ ԿՊ//3-3/17289-2026, question 4). The premium of a month is a record
  `payroll_health` of the rules file, by the month of the salary, and depends on when the employee was insured
  (`model::payroll::Insured`): `Since(month)` — for the first time, from December 2026 or later (art. 45(1)(6) «ա»; 46(9.1), (9.3)):
  2,000 ֏ from the salary and 4,400 from the employer up to 200,000 ֏, 4,800 up to 500,000, 10,800 above; `Before` — by a salary from
  200,001 ֏ at one employer before December 2026 (45(1)(3), (4)): 4,800 / 10,800 for December 2026, 10,800 at any salary from January
  2027 (46(9), (9.2)). No answer — «не посчитан», not zero; before December 2026 there is no record, and it is not counted either. A
  citizen and resident of 65 and over is paid for by the state from the month after (`EmployeeData::state_pays_from`, a month of its own:
  earlier months stay), a foreigner without residence status is not insured at all, and for a citizen under 18 the first month is the one
  after the 18th birthday. No salary, or not enough — the employer pays (15(10)(1); 46(20), (20.3)): «not enough» is compared with what
  is left after the other withholdings, and an unpaid month is not in the totals, the row says the sum (`payroll::unpaid_premium`). The
  premium is in take-home pay, in the totals of the month (`Month::to_pay`), in the deadline and the calendar (`payroll::Due`; the calendar
  says when a premium counts as paid), in the export and in the numbers of the return, 1.14.2 and 3.7 (withheld and the employer's own
  together) — from January 2027: premiums for 2026 do not go into it (46(14)), so for December 2026 the screen has words instead of the two
  numbers, though the order N 727-Ն has the columns.
  **Readings of the program, for the owner to decide in KV-192:** «not enough»; that 4,800 ֏ of part 9 and the whole rate are withheld from
  the salary; the first month for those hired after November 2026 (`payroll::first_premium`, only a suggestion in the form); that the
  withheld premium does not reduce the base of income tax (Tax Code, art. 147(1)(29) is not plain; the screen says it).
  Tests: `the_premium_follows_the_law_case_by_case`, `an_unpaid_month_and_the_first_premium_follow_the_law`,
  `a_month_with_premiums_is_whole`, `the_employee_premium_is_checked`, `the_personal_calendar_has_the_payroll_month`,
  `the_payroll_sheet_has_the_year_by_month` and the browser one `the_premium_and_a_changed_answer_through_the_form`.
- **An answer about the social payment changes from a month** (since 0.0.312, format 36; `EmployeeData::answer_social`, `social_in`): another
  answer asks from the salary of which month it holds, and earlier months stay as they were; left empty, the previous answer was a mistake and is
  replaced. An application for the funded pension and the pension age change it from the salary of the next month (ՀՕ-244-Ն, art. 5(7), 6(4)): the
  form says it, the program does not count it. The first answer and its changes merge as one field (`fields::JOINED`), the day of leaving and
  the answers about the insurance each on its own. Tests: `the_social_answer_changes_from_its_month`,
  `the_social_answer_merges_with_its_changes`, `leaving_and_the_answers_of_an_employee_merge_apart`.
