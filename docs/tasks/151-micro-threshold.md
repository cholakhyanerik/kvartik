# KV-151. Микропредпринимательство: порог 50 млн и вопросы 22–24

> Notes of the card KV-151 ([TASKS.md](../../TASKS.md)): decisions, letters, traps, history. Moved word for word from
> FEATURE_TASKS.md on 2026-12-26; «Правило N» here is the earlier numbering (the map is at the end of the rules in
> [CLAUDE.md](../../CLAUDE.md)), «задача N» is the card KV-N. New notes go on top, in English, with a date.

**2027-01-01, 22:09: the application is sent** — signed through ImID at 21:47, from the owner's mail to `secretariat@petekamutner.am`. No registration number yet (2027-01-02).

**2027-01-01, later: the letter is written.** Four questions: micro in 2027 after a turnover of 24–50 million ֏ in 2026 (urgent: the application is
due on 2027-02-22, an answer is asked for by 2027-02-10); the carry of those who came back to turnover tax in 2026; the day when rent or interest ends the regime
(question 23) and the interest of a deposit; the base of the stamp duty under annex 3 only (question 24). Text:
[2027-01-01-pek-mikro-2027.hy.md](../letters/2027-01-01-pek-mikro-2027.hy.md), the translation beside it says what the app counts now, the PDF is in the owner's
folder of letters. The answer of 2026-12-01 on the two old questions, read again in the scan: for rent and interest it only points to
267(5)(11) and 268(1)(3); for the stamp duty — «no base, no duty», the base is the turnover of the report, and «micro-entrepreneurs must file that report», with
no word about annex 3, whose ԱՁ do not file it (270(1)).

**2027-01-01: it is a law.** The draft 10825 became ՀՕ-545-Ն of 2026-12-22 (<https://www.arlis.am/hy/acts/235961>), in force today. The threshold is 50 million ֏, a
service of a micro-entrepreneur is not deducted from turnover tax, and a carry ends with a return to turnover tax: question 22 is answered by the Tax Code
itself, 258(7). All three are in the branch `kv-188`; the text, the readings and the dates — [188-rules-2027.md](188-rules-2027.md). Article 3 of the draft passed
in a softer form: a payer of profit tax deducts 50 % of what it pays to a turnover-tax payer (113(1)(12)). Questions 23 and 24 are left.

**2026-12-28, the check of that Monday: not yet.** The draft 10825 is not a law: the last law that changed the Tax Code on arlis
(230455) is ՀՕ-440-Ն of 2026-08-27, so by the published texts the threshold stays 24 million ֏ on 2027-01-01. The page of the draft
on e-draft.am ends with proposals of 2026-11-23. The routine did not look for this draft by name; since that day the skill
`law-check` does (check 4).

**Состояние на 2026-12-26** (из прежней сводной таблицы): нет — ждёт закона: проект Минфина e-draft 10825 (порог 50 млн, ст. 3 и 6 — вычет у покупателя) — не закон, сверено 2026-12-04; и ответов ՊԵԿ Կ/58834-2026 (до 21.12.2026) и Կ/59077-2026 (до 22.12.2026): до них вопросы 22–24 письмом не задавать (решение человека 2026-12-04; в письма 16.12.2026 они не вошли)

- **Объём:** S — по закону и по решению человека; без них — ничего
- **Приоритет:** низкий (решение человека 2026-12-01 — у задачи 139)
- **Строка плана:** в плане нет
- **README:** нет
- **Слои и файлы:** файл правил — `crates/core/rules/am.json`
  (`micro_threshold`); вычет у поставщика на микрорежиме —
  `crates/core/src/tax/turnover.rs` (`deductible`, `foreign_supplier`,
  документы продавца); переход на налог с оборота после ухода —
  `turnover.rs` (`year`, `joining`, `Joined`), `crates/core/src/tax/annual.rs`
  (`months`, `Annual::joined`), `crates/core/src/tax/deadlines.rs`
  (`between`); перенос через год микро — `turnover.rs` (`chain`,
  `QuarterTax::carry_dropped`); окно — `crates/app/src/ui/tax.rs` (`Hint`,
  `Alert`), `crates/app/src/ui/annual.rs`; строки — `crates/core/src/i18n/`
  (`TaxJoined`, `AnnualJoined`, `TaxCarryThroughMicro`, `TaxMicroRent`,
  `CalcMicroAbout`)
- **Опирается на:** задачу 139 (0.0.243)

### ЗАЧЕМ

Остаток задачи 139 (0.0.243, 2026-12-04): то, что ждёт закона или ответа
ՊԵԿ, — без них трогать нечего. Прочтения 0.0.243 человек решил 2026-12-04:
1–6 приняты как есть, 7 — иначе (доход по коду, закрывающему налог
с оборота, до дня ухода с микропредпринимательства — год к бухгалтеру), это
сделано в 0.0.245; там же — слова `TaxJoined` о пороге. Решение агента
в 0.0.245 — квартал перехода называет пропуском доход без кода за весь
период микропредпринимательства, а не только за свой квартал, — человек
принял 2026-12-04.

### ЧТО СДЕЛАТЬ

- **Порог 50 млн — ждёт закона.** Проект Минфина e-draft 10825
  (https://www.e-draft.am/projects/10825): порог микропредпринимательства
  с 24 до 50 млн ֏ (24 млн остаются физлицам без ИП по видам приложения 3 НК;
  ст. 7, ч. 1 проекта) и запрет плательщикам налога с оборота вычитать
  расходы на услуги и работы микропредприятий (ст. 6 проекта); вступление —
  с 2027-01-01 по тексту проекта. И ст. 3 проекта: у плательщиков налога на
  прибыль расходы на услуги и работы, полученные от плательщиков налога
  с оборота, «չեն նվազեցվում համախառն եկամտից» — не вычитаются из валового
  дохода (сводка https://www.e-draft.am/projects/10825/digest, сверено
  2026-12-04: так пересказывают ст. 3 и 6 предложения участников обсуждения —
  предложение от 04.11.2026 дословно этими словами, ещё два —
  «շրջանառության հարկ վճարողներից ստացված ծառայությունների»; сам текст
  проекта вкладка «Նախագիծ» без скрипта не отдаёт, и статья прочитана по
  сводке, а не по тексту). Что это значит для продаж — «Рынок: риски проекта
  e-draft 10825» в исходных данных. Это проект, а не закон: код и файл
  правил не трогать (решение человека 2026-12-04). Сверено 2026-12-04: на e-draft.am —
  «Քննարկվել է 02.11.2026 - 23.11.2026», 6 предложений, сводка
  (`/digest`) без ответов Минфина, отметки об отправке в правительство нет;
  в списках законопроектов parliament.am (не включённые, включённые,
  принятые; через r.jina.ai, агент `law-researcher`) его нет; на arlis.am
  редакция НК 230455 — «Գործում է (01.09.2026-մինչ օրս)», в ст. 267, ч. 3
  и ч. 5, п. 7 — «24 միլիոն», а пометки о будущих поправках к ст. 267 — только
  от ՀՕ-391-Ն, ՀՕ-83-Ն и ՀՕ-385-Ն, принятых раньше проекта. Станет законом —
  прочитать текст принятого закона на arlis (в парламенте проект могут
  поменять), и тогда `micro_threshold` и правила вычета (`turnover::deductible`,
  `foreign_supplier`, документы продавца) получают записи с датами действия
  (Правило 6), в окне — слова о поставщике на микрорежиме, а у калькулятора
  порог возьмётся из правил сам. Новые редакции смотрит еженедельная сверка
  законов (задача 47).
- **Вопросы 22–24 к ՊԵԿ** (письмо задачи 82, ответ ԿՊ//3-3/16168-2026
  прямо на них не ответил; `docs/letters/README.md`) — с 0.0.243 словами
  «сверьте»: перенос вычета через год микропредпринимательства
  (`Key::TaxCarryThroughMicro`, цепочка его по-прежнему не несёт); проценты
  по вкладу и день договора аренды, процентов, роялти (`Key::TaxMicroRent`);
  база гербового сбора у ИП только по приложению 3 (с 0.0.227). Письмом их
  не задавать, пока не пришли ответы ՊԵԿ на заявления Կ/58834-2026 (срок
  21.12.2026) и Կ/59077-2026 (срок 22.12.2026) (решение человека 2026-12-04);
  после них — по слову человека. Оба ответа пришли 2026-12-21 — теперь
  ждут только слова человека. В письма ՊԵԿ от 2026-12-16 (Կ/62299-2026
  и Կ/62300-2026) они не вошли.
- Добровольный переход микропредприятия на налог с оборота заявлением
  с указанного дня (254(1)(4), 268(1)(1)) программа не знает: отметка года
  говорит «микро весь год». Встретится у человека — новой задачей.

### РИСКИ И ЛОВУШКИ

- Закрытый квартал налога с оборота в году, отмеченном потом
  микропредпринимательством: экран квартала о нём говорит, а годовой экран
  молча обнуляет налог на прибыль и соцплатёж, и срок годовых платежей
  становится сроком сбора. Данные сами противоречивы; встретится — говорить
  и там.
- ИП на микрорежиме, по словам каналов, отказывают в ВНЖ по ИП (задача 47) —
  не первоисточник.
- Срок сбора — день записи `stamp_duty`, а по закону он — срок налога на
  прибыль (ՀՕ-245-Ն 15(2)): записи должны совпадать, и разведёт их только
  правка одной.
- Список похожих кодов (`micro_doubts`, с 0.0.227) — прочтение человека, а не
  слова закона: ответят Минэкономики или ՊԵԿ иначе — правится запись, а не
  код.
- Квартал ухода, закрытый с налогом с оборота, а потом день заявления снят
  или сдвинут позже срока: снимок останется, и экран назовёт расхождение —
  ушедший без заявления закрывать квартал не должен был.
- Карточка «Налог с оборота 0 ֏» в году микропредпринимательства — не
  трогать, пока не встретится у человека (решение человека 2026-12-04).
