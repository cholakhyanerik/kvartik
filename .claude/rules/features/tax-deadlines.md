---
paths:
  - "crates/core/src/tax/annual.rs"
  - "crates/core/src/tax/annual/**"
  - "crates/core/src/tax/deadlines.rs"
  - "crates/core/src/tax/deadlines/**"
  - "crates/core/src/tax/calendar.rs"
  - "crates/core/src/tax/calendar/**"
  - "crates/core/rules/**"
  - "crates/app/src/ui/annual.rs"
  - "crates/app/src/ui/deadlines.rs"
  - "crates/app/src/ui/tests/annual.rs"
trigger: model_decision
description: "Annual payments (profit tax, social payment, stamp duty, health insurance), deadlines with moved days, the .ics calendar. Read before changing tax/annual, tax/deadlines, tax/calendar or their screens."
---

# Годовые платежи, сроки и календарь

> What is released and must keep working (rule 4). A new feature of this area gets a line here, in English;
> its history goes to CHANGELOG.md. «Выше» and «ниже» mean the neighbouring entries of `features/`.

- **Годовые платежи** (с 0.0.49): налог на прибыль и соцплатёж — месячной
  суммой за месяцы года на налоге с оборота: с месяца регистрации ИП
  (целиком) или января по месяц ухода с режима, без целых месяцев
  остановки, а доход по коду, закрывающему налог с оборота, в первый же
  день на нём — день регистрации или перехода с микропредпринимательства —
  месяцев не оставляет вовсе (с 0.0.244, тест
  `a_closing_code_on_the_registration_day_leaves_no_turnover_month`); гербовый сбор — ступенью шкалы своего года по обороту года,
  сумме строк квартальных расчётов целыми драмами; срок всех трёх —
  у налога на прибыль. Взнос медстраховки — по записи года: годовой ставкой
  по обороту прошлого года (поданное в закрытом квартале уменьшение книги
  не снижает) или помесячно. Суммы, ступени и сроки — записи файла правил.
  Чего не хватает — года рождения, ответа о пенсии, статуса проживания,
  даты регистрации, курса, читаемых записей, — окно называет словами
  и просит заполнить, итог — «посчитано не всё» с суммой только
  посчитанного; неизвестный платёж — «не посчитан», а не ноль, а то, что
  закон оставляет открытым, — «нет значения» со словами «сверьте
  с бухгалтером». Вступивший в накопительную пенсию сам платит с месяца после
  дня заявления, а без дня, поля профиля, — с начала года, и окно просит его
  указать; у гражданина с возраста за год до того, с которого за резидента взнос
  платит государство, профиль спрашивает, резидент ли он: это ответ на сегодня,
  а не история, резиденту окно так и говорит, нерезидент платит сам (с 0.0.69).
  Дни остановки в профиле — те, с которых она считается: дня подачи заявления
  отдельным полем нет, и подпись просит вписать его, если он позже дня
  в заявлении. Страны гражданства профиль не спрашивает: иностранец без
  статуса проживания соцплатежа не платит, и гражданин ЕАЭС тоже, — по
  ответу ՊԵԿ на запрос автора программы (ԿՊ//3-3/16168-2026 от 01.12.2026, вопрос 18; с 0.0.224, до неё о гражданине ЕАЭС окно говорило
  «сверьте»). Тем же ответом окно объясняет, что месяцы регистрации и снятия
  с учёта платятся целиком, а целые месяцы остановки — без налога на прибыль
  и соцплатежа (вопросы 12–13), и что ИП, вставший на учёт в году годовой
  ставки медстраховки (2026), за этот год взноса не платит (вопрос 15:
  «не платите», а не «нет значения», как до 0.0.224). Каждую ссылку на
  письмо на трёх языках держит тест ядра
  `i18n::tests::letters_of_the_src_are_cited_in_every_language`; с 0.0.232
  (задача 138) письмо — ещё и источник записей правил рядом с актом
  (`rules::Source::letters`: номер, день, подписавший, вопросы; без адреса):
  налога на прибыль (вопросы 12–13), соцплатежа (12, 13, 18, 20), гербового
  сбора 2026 года (24), медстраховки 2026 (15) и 2027 года (16), а ответ
  ԿՊ//3-3/15942-2026 — записи курса ЦБ (`rate_day`, вопросы 2–3). Версия
  правил от письма не растёт: значений оно не меняет, а отпечаток значений
  источников не видит. Уход с режима посреди года и общий режим
  весь год — к бухгалтеру. Карточка на главном и строка на экране налога — год
  ближайшего срока (`annual::due_year`) и сколько откладывать в месяц;
  экран — `#/annual`, годы листаются.
- **Сроки** (с 0.0.53): последний день расчёта и налога с оборота за
  квартал, заявления о налоге с оборота, годовых платежей, взноса
  медстраховки и — гражданам — всеобщей декларации о доходах (решение
  человека 2026-10-20); дни — записи файла правил, а выпавший на выходной,
  праздник или день, объявленный правительством нерабочим, переносится на
  следующий рабочий (`tax::deadlines`): так срок подачи переносит и ՊԵԿ
  (новость src.am № 1816, 2026-10-26), а у срока, к которому платят, окно
  добавляет, что заплатить надёжнее до дня по закону — перенос уплаты ՊԵԿ
  не подтверждал (с 0.0.62). За квартал целиком внутри остановки срока нет.
  Экран — `#/deadlines` во вкладке «Налог», на год вперёд; на главном —
  напоминание за 7 дней и о прошлом квартале, срок которого прошёл, а он
  не закрыт; закрытый и оплаченный квартал — «расчёт подан» и не
  напоминается, а закрытый без отметки уплаты — напоминается (с 0.0.239,
  выше, «Уплата налога квартала»). Срок
  квартала, который к уплате на карточке налога, с 0.0.231 говорит она,
  а не строка напоминания (задача 141, выше).
  Заявление нового ИП (с 0.0.102) — своей карточкой на главном с дня
  регистрации, а не за 7 дней, а после срока, пока в профиле нет дня подачи
  (`Person::turnover_applied`), — словами, что без него новый ИП плательщик
  НДС с дня регистрации (НК 254(1)(2) и 59(1)(2)), до конца года регистрации
  (`tax::deadlines::applying`); «Подано» с днём пишет день в профиль,
  «Вернуть» снимает, а пока открыта форма профиля, карточки нет — форма
  записала бы поверх свой прежний день. Срок
  квартала — на карточке налога («к уплате до …») и на экране налога,
  срок годовых платежей — с переносом и там. Уведомлений с закрытой
  программой нет, и экран говорит это словами. Под списком сроков и в
  событиях обоих календарей у сроков, к которым платят, — что налог уплачен
  в день зачисления на единый счёт и совет «платите хотя бы за рабочий день
  до срока и днём, до 17:00» (с 0.0.267, решение человека 2026-12-11; час —
  `tax::paid::PAY_BEFORE`, слова — `tax::paid::pay_early`).
  A premium of health insurance has a rule and a line of its own (since 0.0.311, KV-191, the
  owner's decision of 2026-12-29; `deadlines::premium_early`): it counts as paid on the day the
  money reaches the budget (ՀՕ-459-Ն, art. 15(7)), so «платите хотя бы за рабочий день до
  срока», without the hour of the cabinet. The reminder knows the day, and when no working day
  is left before the deadline — on the day itself and on the days off right before it — it says
  «заплатите сегодня» instead (KV-195, the owner's decision of 2026-12-29;
  `deadlines::premium_remind`, working days by `previous_working`, the day is the one the
  reminder counts to: 20.01.2027 for the first premium). The calendars and the line under the
  list do not know the day and keep their words. The line stands in the reminder of the premium, in every
  event of a premium of both calendars, the one of 20.01.2027 too, and once under the list of
  the deadlines screen, right after the line about the tax and only when the list has a
  premium — never under each deadline, so it is not among `deadlines::notes`. The reminder of the
  first premium then has three notes: they are in small type (`.reminder-note`), or in Armenian it
  would be taller than the phone's screen (752 px of 780 at a width of 360; 578 with it).
  Взнос медстраховки за январь 2027 года — первый помесячный (с 0.0.209,
  решения человека 2026-11-26: сайт, программа и календарь говорят одно;
  `deadlines::safe`): срок — день по прочтению программы, 20.02.2027, без
  переноса с субботы, со словами «Заплатите до 20.01.2027, чтобы не опоздать
  при любом прочтении закона» (с 0.0.311, KV-185; до неё — «Надёжнее заплатить
  в январе, до…») на экране сроков, в напоминании и в календаре, а «через N
  дней» на экране сроков, напоминание на главном и сводка конторы
  (`tax::summary`) — к 20 января, пока оно не прошло, потом — к самому
  сроку (`deadlines::remind_day`). Two readings of the law stand behind the two days
  (ՀՕ-459-Ն as amended by ՀՕ-500-Ն, arlis 235730; the readings one by one:
  docs/tasks/185-health-insurance-2027.md): art. 14(4) — by the 20th of each month
  after the month of becoming a payer, and art. 46(12) — by the 20th, included, of that
  very month, though by its letter it is about those who paid the annual rate. The reply
  of ՊԵԿ (ԿՊ//3-3/16168-2026 of 01.12.2026, question 16) came before the amendments, and
  the words say so. Under the deadline (`deadlines::notes`): after
  20.01 the app says «если вы уже заплатили в январе, февральский платёж не
  пропускайте: по одному из прочтений закона до 20.02.2027 платят уже за февраль»
  (since 0.0.311, the owner's decision of 2026-12-28; before it — «второй раз платить не
  нужно», which would have made people late), в календаре и на сайте, которым
  дня не знать, — обе строки; всегда — заплатившему годовую ставку за 2026
  год, что исключения для него закон не называет (45(1)(6)), и уточнить у бухгалтера,
  нужен ли взнос за январь (`safe_annual`: знать, заплатил ли он, программе не из чего,
  и условие — в словах); под списком сроков и под сроками сайта — оба дня с их статьями
  (`deadlines::first_days`) и что срок указан
  без переноса (`no_shift`): это решение программы, а не слова закона —
  ՀՕ-180-Ն, ст. 32, ч. 4 мог бы срок перенести (правка человека 2026-11-26). Отметить уплату взноса нельзя: напоминание
  к 20.02 остаётся у всех, и к этому дню платят все: по одному прочтению — уже за
  февраль, по другому лишний платёж закрывает следующий месяц
  (a conclusion from 15(8): the law does not say it in so many words).
- **Whom the monthly premium is counted for** (since 0.0.311, KV-185, the owner's decision of 2026-12-28):
  every ИП from the month of registration, as before. The law names only those who declared income for
  2026 (45(1)(6) «բ»); about an ИП without it and about one registered later it is silent, so the
  yearly screen says that the sum is there in case they pay (`AnnualHealthMonthLaw`; the year is
  `rule.starts` minus one, not the year of the screen). No new question in the profile.
  The same goes for a citizen with a disability and for one parent of a child with a disability,
  for whom the state pays by the law (11(2)(3) and (8), 11(3); KV-191, the owner's decision of
  2026-12-29): the sum stays, and a line under it says that it does not take this into account
  — only when the profile says «citizen»: a foreigner is not in these groups. Under the monthly
  premium (`AnnualHealthOtherGroups`) it ends with «пока статус не записан, платите в срок»;
  under the yearly rate of 2026 (`AnnualHealthYearOtherGroups`, KV-195), whose day has passed,
  with where to ask about a refund (46(16)). A refund is not promised: the law does not say in so
  many words whether the money for the time before a parent's application comes back. No premium
  for 2026 — no line. More about the groups: `site-guides.md`.
- **Сроки в календаре** (с 0.0.54, `tax::calendar`): на экране сроков —
  личный файл `.ics` с несделанными сроками на год вперёд и суммами на
  день выгрузки (налог кончившегося квартала, годовые платежи,
  медстраховка), собранный в самом нажатии; нет сроков — нет и файла.
  Квартал без единой посчитанной строки — «посчитано не всё», без нуля,
  а чего не хватает профилю, файл называет в своём описании.
  Общий календарь всех ИП на налоге с оборота на трёх языках — файлы сайта
  `calendar/<код языка>.ics`, которые пишет сборка из файла правил:
  с 1 января года последней сверки правил по конец следующего, без часов —
  тот же код, те же байты. Адрес подписки — навсегда: подписчики помнят
  его сами. Событие — на весь день, с постоянным `UID` (у личного — свои)
  и напоминаниями за 7 дней и за день в 9 утра; текст экранирован
  и сложен по RFC 5545. У взноса медстраховки за январь 2027 года
  (с 0.0.209) событий два — срок 20.02.2027 и своё событие на 20.01.2027,
  день с безопасной стороны (`UID` срока с `-safe`; в личном — пока он не
  прошёл): напоминания подписки календарь может снять молча (rule K1,
  «Календарь…»), а событие видно в сетке и без них (решение агента
  2026-11-26 по поручению человека). Подписка — кнопкой `webcal:` и адресом `https:`
  с «Скопировать адрес» (с 0.0.163, задача 75), а на Windows кнопки нет ни
  у экрана сроков, ни у лендинга (`platform::pwa::windows`, скрипт
  лендинга): её открыл бы Outlook по `http` (rule K1, «Календарь…»). Что
  на Windows её нет, а на Mac она есть, проверяет CI
  (`tools/browser/check.mjs`, «календарь»).
