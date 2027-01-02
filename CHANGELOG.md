# Changelog

What changed in Kvartik, by version, newest first.

- The version here is always `version` of `[workspace.package]` in the root [Cargo.toml](Cargo.toml), the only source of
  truth. The last number grows with every task that changes the app or the site, the middle one when a line of the «Plan»
  in [README.md](README.md) is closed. A release is the tag `v<version>` and a deploy of the site; the date is the day the
  version was finished.
- **Added** is a new feature, **Changed** a visible change of behaviour, **Fixed** a defect that is gone. Written is what the
  user sees, not how the code is built. A change of the data format or of the tax rules is named in a line of its own.
- A version where only the surroundings changed says so in one line: a version missing here could not be found by its number.
- Work without a version — rules, the board, tooling — waits under **Unreleased** and moves into the next version.
- In English since 2026-12-26. Older entries stay as they were written, in Russian: **Добавлено** is Added, **Изменено**
  Changed, **Исправлено** Fixed.

How the file is kept: rule 7 in [CLAUDE.md](CLAUDE.md) and `.claude/rules/process/release.md`.

---

## Unreleased

KV-188, the rules of 2027, in the branch `kv-188` on top of 0.0.312; the number comes with the release (KV-182).

### Added
- An expense has a new kind, «From a micro-entrepreneurship entity: service or work»: from 1 January 2027 such services are not deducted from
  turnover tax, goods bought from the same supplier still are. The form offers it from that day to those who have a deduction; while a quarter has
  expenses and none of this kind, the tax screen and the numbers for the return ask to mark them. The tax page of the site and its calculator
  say it too.

### Changed
- Micro-entrepreneurship from 2027 has the threshold of 50 million ֏ instead of 24: in the profile, on the tax screen, in the deadlines and in the
  calculator. The year 2026 keeps 24 million.
- A deduction carried forward before a year on micro-entrepreneurship ends by law for those who return to turnover tax from 2027: the tax screen
  names the article instead of «check with your accountant», and where a carry is asked for after such a year it says which one fits.
- Who returned to turnover tax in 2026 may still have such a carry in the quarters of 2027, and the law does not say outright whether it ends:
  the tax screen and the numbers for the return now say so and advise to check with an accountant. The sum is counted as before.
- The tax page of the site and the years of micro-entrepreneurship in the profile say in one sentence that an act of ՊԵԿ on certain violations
  closes both regimes until the end of the fourth year after the year of the act; only acts drawn up from 1 January 2027 count.
- The words under the cards of the tax screen stand as separate paragraphs: they ran on as one wall of text.
- The guides on filing, paying and the settlement document, the tax page and every rule in force stand on the editions of the laws of 2027.

### Fixed
- The day of the application for turnover tax after leaving micro-entrepreneurship could be marked only until its deadline, 20 days. Who applied in
  time but opened the app later had no tax of the quarters until the end of the year. Now the row stays on the deadlines screen until the end of
  the next year, and the day can be marked and corrected. A day after the deadline still sends to the accountant.
- A day before leaving micro-entrepreneurship, marked as the day of that application, looked like a filed one, though it does not count: now the
  row says so and leads to the tax screen.

The data format is 37: an expense may have the kind `micro_services`. Earlier versions will not open a backup of this one and will say why;
earlier backups open as before. The rules are 2027.2: the micro threshold, the expenses without a deduction and the end of a carry change from
2027-01-01 (Tax Code, art. 258, 267 and 268; law ՀՕ-545-Ն of 2026-12-22), the acts that close both regimes are a record with no value, only for the
words (art. 254, 255, 267 and 268); no rule of a day before it changed. Rules 2027.1 lived only in the branch and were never released.

## 0.0.312 — 2026-12-29

For an ИП almost nothing changed: companies (ՍՊԸ) and payroll stay hidden. They are now counted by the reply of ՊԵԿ
ԿՊ//3-3/17289-2026 of 26.12.2026 and by the law ՀՕ-459-Ն as amended by ՀՕ-500-Ն.

### Added
- Payroll counts the health insurance premium of an employee from the salary of December 2026: how much is withheld from the salary, how
  much the employer pays, take-home pay after everything and how much to pay for the month in total. The form of the employee asks since
  when they are insured, suggests the month of the first premium and asks from which month the state pays for them; without the answer the
  premium stays «not calculated», not zero. When there was no salary, or it is not enough, the employer pays. The numbers for the monthly
  return have the premium from January 2027: premiums for 2026 do not go into it.
- The answer about an employee's social payment can change from a month: earlier months stay as they were. Before, a new answer
  recounted the past months too.
- A company whose link with others has ended marks the day of the application for its first year without the link on the deadlines screen.
  Filed after the deadline, it makes the company a VAT payer from 1 January: the app then counts no turnover tax for that year and says why.

### Changed
- A company on turnover tax has no deadline of the yearly profit tax return any more: by the reply of ՊԵԿ it files none (Tax Code,
  art. 253, part 2). A year in which it left turnover tax keeps the deadline.
- «About» names the new reply of ՊԵԿ among the sources of the rules.

### Fixed
- In Armenian, the deadlines screen, its hint about the calendar and the file of your calendar said «մեկ տարի առաջ» — «a year ago» — instead
  of «for the year ahead».
- A month of payroll with no salary entered showed «0 ֏» to withhold. Now it has no total until a salary is entered.
- On the deadlines screen, the calendar buttons touched the text above and below them: now there is space between them.

The data format is 36: an employee has the changes of the answer about the social payment, since when they are insured and from which month the
state pays, a company's profile the day of the application after a link; on two devices the day of leaving and the answers about an employee
merge each on its own. Earlier versions will not open a backup of this one and will say why; earlier backups open as before. The rules
are 2026.17: new are the premium of an employee from 2026-12-01 and from 2027-01-01 (ՀՕ-459-Ն, art. 45 and 46); no other number changed.

## 0.0.311 — 2026-12-24

### Added
- «Buy Kvartik», confirming the TIN (ՀՎՀՀ) before paying by card: when the last digit does not fit the others, a warning stands
  under the number — it looks like a typo, check it. The number for the key and the number for the receipt are checked apart:
  after the payment a receipt cannot be changed. One number for both means one warning, and «Fix the TIN» leads to the
  field with the mistake. The warning stops nothing — a number that is right may stay — and is sent nowhere. It says nothing
  about numbers that start with 20: the check does not fit them. It will be seen when card payment opens.

### Changed
- Health insurance of an ИП from 2027, by the law ՀՕ-500-Ն of 2026-12-09 (published 2026-12-24): the guide «Health insurance», the
  deadlines, the reminder, the calendar and the yearly payments. The first premium has two possible dates, and both are named with
  their articles: by 20.01.2027 (art. 46, part 12) and by 20.02.2027 (art. 14, part 4). The advice is to pay by 20.01.2027: that is in
  time under any reading.
- Whoever has already paid in January is told not to skip the February payment: under one reading of the law, the payment due by
  20.02.2027 is already for February. Before, the app and the site said there was no need to pay again.
- The guide says who pays by the law — an ИП who declared income for 2026, with no threshold — and that the law is silent about an ИП
  without income and one registered in 2027; the yearly screen says it too, and still shows the sum. New in the guide: when a
  premium counts as paid, which debt is paid off first and how money paid by mistake comes back.
- A premium counts as paid on the day the money reaches the budget (art. 15, part 7), so the advice is to pay at least one working
  day before the deadline. The reminder of a premium says it, and so do its events in both calendars, the guide and, once under
  the list, the deadlines screen. Money sent on the last day could have been late, and only the guide said so. On the last day
  itself, and on the days off right before it, the reminder says «pay today»: by then the advice to pay a working day earlier has
  come too late. The notes of a reminder are now in smaller type, as on the deadlines screen, so that it still fits a phone.
- The state pays the premium not only from the age of 65: the guide now names the other groups of the law too — a disability, one
  parent of a child with a disability, and from 2028 a mother of a child under two and one parent of three children or more — and
  its answer at the top and the table of deadlines say that there are such groups. The yearly screen tells a citizen about the
  first two; the sum there does not change, and the words say so. Until the new status is on record the premium is still due, and a
  parent is registered only on their own application (art. 12, part 1, item 2, and part 4): the guide and the words under the monthly
  premium say to pay on time. Under the yearly rate of 2026, whose day has passed, they say where to ask about a refund (art. 46,
  part 16).
- The 12 months of insurance of whoever paid the annual rate for 2026 now stand with the articles that name them: art. 46, parts 12
  and 20.2.
- The section about the bill is gone from the guide: the bill is a law now.
- Tax rules: the record of the monthly premium from 2027 names the new edition of the law ՀՕ-459-Ն (arlis 235730). It and the record of
  2026 (arlis 230432) were compared with the text of the law on 2026-12-30 and name the articles the new words stand on; this is now
  the day «the rules were checked against the law» on the site, in the app and in the calendars. The sums, the deadlines and the days
  of the reminders are the same.
- The home page of the site, «Where your data lives» and the answer on where it is kept: it is the app’s data that does not leave your
  device, not «your data» — the TIN of an order and the e-mail of an account you send to the site yourself.
  The line about ordering a key is shorter: what you send when you pay by card, what the buyer's account keeps, and that no
  other data of the app is on the site.
- «Buy Kvartik»: one working day for a key is now said of a bank transfer only, in the page's description for search engines and
  in the answer «When should I renew?». The words stay true when card payment opens: by card the key comes at once.
- On the addresses where the site is tried before a release, «Buy Kvartik» and the order page say that the payment there is not
  real and a real card must not be typed in. This line is not on kvartik.com.
- The daily deploy of the Central Bank rates removes the earlier copies of the site kept for it after every successful run, not
  only when the rates are new. Nothing of it is seen on the site.
- The project works the same way with Claude Code and with Gemini in Antigravity: one set of rules, skills, reviewers, hooks
  and one memory. `CLAUDE.md`, `AGENTS.md` and `GEMINI.md` hold the same text, rewritten in English by the owner's common list
  of 19 rules.
- The task registry became a board of epics, [TASKS.md](TASKS.md): one epic is one large finished part of the project with its goal,
  its work and its sign of done, and a session does one epic whole. Its long notes moved to `docs/tasks/`, the checked facts about
  taxes and the market to `docs/research/`.
- README.md is in English and in short lists; new entries of this file are in English too.
- While the board has a freeze note, CI refuses to deploy the site to everyone: a release now needs the note taken off, not only
  a push. Previews and the daily rates of the Central Bank go on as before.
- The weekly check of the laws is written down in the project, so Claude Code and Gemini can both make it, and a test finds an act
  of the tax rules that the check has forgotten.
- The rules say that shots for the owner lie next to the repository and not in `target/`, which `cargo clean` wipes, and that
  what lies outside this public repository has a private copy, brought up to date at the end of a session.

### Fixed
- Four files of rules were longer than Claude Code loads in a session with a 200K context, so their ends were left out
  without a word. They are cut into parts, and a test holds the limit.

In the app only the words about health insurance and the day of the last check of the rules changed. Card payment is closed, the buyer's account is off, the terms and the policy
are those of 24.12.2026. The data format and the numbers of the tax rules are the same. The app is built with Rust 1.101; the licence texts («About») carry the notice of
its standard library.

## 0.0.310 — 2026-12-24

### Изменено
- Главная страница сайта, карточка «Данные — только на вашем устройстве»: «учётная
  запись для программы не нужна» вместо «учётных записей у Kvartik нет». С 0.0.309
  она спорила с блоком «Где ваши данные», который рассказывает о необязательной
  учётной записи на сайте.
- «Где ваши данные» и ответ «Где хранятся мои данные?»: данных из программы
  в заказе ключа нет, «кроме ключа, который вы продлеваете, если вписали его», —
  форма заказа его просит, а берут его в программе.
- Учётная запись покупателя, пока выключенная: три года без входа, а почта 90 дней
  не принимает письма «удалим через 30 дней» — учётная запись удаляется и без него.
  Раньше почта и хэш пароля закрытого ящика остались бы на сайте бессрочно. Сбой
  сервиса писем и другие отказы не из-за самого адреса в счёт не идут, вход счёт
  снимает, а заказы, как и прежде, остаются у продавца.

В программе ничего не изменилось. Оплата картой закрыта, учётная запись выключена,
условия и политика — от 24.12.2026. Формат данных и налоговые правила те же.

## 0.0.309 — 2026-12-24

### Изменено
- Новые редакции условий лицензии и политики конфиденциальности, от 24.12.2026,
  на трёх языках. Прежние — условия от 01.12.2026 и политика от 22.11.2026 —
  остаются на сайте по своим адресам, а купленный ключ действует на условиях дня
  оплаты.
  - Условия: как купить ключ картой, когда она открыта на «Купить», на кого чек
    и кто может заплатить; отмена заказа и возврат денег; учётная запись
    покупателя необязательна; телефон продавца.
  - Политика: что сайт хранит о заказе и сколько, что уходит банку, кассе VCR
    и сервису писем; учётная запись на сайте — что в ней, на каком основании
    и как её удалить; данные работников, если в программе ведут зарплату.
    Верны они и до того, как на сайте откроют оплату картой и учётную запись,
    и после.
- Политика называется полностью — «Политика конфиденциальности и обработки
  персональных данных» — в подвале и меню сайта, в заголовке страницы и на экране
  «О программе», а ссылка у оплаты картой — «Отмена заказа и возврат денег —
  условия лицензии, п. 6».
- «Где ваши данные» и ответ «Где хранятся мои данные?» на главной говорят
  и о том, что человек сам оставляет на сайте: заказ ключа и, если завёл,
  учётную запись — без данных программы.
- Учётная запись покупателя, пока выключенная: согласие у флажка называет день
  редакции политики и обработку данных, а перед удалением сказано, что вернуть
  учётную запись нельзя.
- Продавец узнаёт письмом, когда сервис писем отказывает покупателям не из-за их
  адреса, — раньше страница говорила «отправлено», а об отказе знал только
  журнал: одно письмо в сутки, с кодом отказа, что он значит и что сделать. Пока
  учётная запись закрыта, таких писем нет.

### Исправлено
- Политика и условия точнее говорят, что помнит браузер: «Купить» — заказы,
  не только сделанные, но и открытые в нём, а программа — ещё вид окна, язык
  страниц сайта, срок ключа и что уже показано и сделано.

Формат данных и налоговые правила те же.

## 0.0.308 — 2026-12-23

### Изменено
- Страница оплаченного заказа, у которого ещё нет ключа, спрашивает банк не чаще
  раза в пять секунд и тогда, когда он молчит или не подтверждает оплату: раньше
  новым вопросом банку был каждый её запрос. Обычной покупке ключ приходит
  сразу, как и приходил, а без подтверждения банка его по-прежнему нет. Пока
  оплата картой на kvartik.com закрыта, таких заказов нет.
- Учётная запись покупателя, пока выключенная: писем «подтвердите почту» сайт
  шлёт не больше двухсот за сутки — поток выдуманных почт съел бы письма
  покупателям. Дальше страница говорит прямо: сегодня завести учётную запись не
  получится, попробуйте завтра, а купить ключ можно и без неё. Сброс пароля
  и вход при этом работают, а продавец узнаёт об этом письмом, одним в сутки.

Формат данных и налоговые правила те же.

## 0.0.307 — 2026-12-23

### Добавлено
- Продавец узнаёт о заказе ключа, которому нужен человек: оплата не сошлась,
  банк трое суток не ответил, оплачен, а ключа нет десять минут или чека нет
  час, чек не выписан, касса не работает, — письмом с началом номера заказа,
  днём, суммой, причиной и тем, что делать. Письмо одно на заказ и повод,
  о сбое кассы — одно на сбой, а за сутки их не больше двадцати. Пока оплата
  картой на kvartik.com закрыта, таких заказов и писем нет.

### Изменено
- Страница заказа и «Мои покупки», когда чек сам уже не выпишется, говорят не
  «чек ждёт налоговую», а что с чеком разберётся продавец, ссылка появится здесь
  же, и дают его почту. Ключ на месте, как и был.

### Исправлено
- На «Купить» в коробке «Перевод на счёт ИП» номер счёта и длинные слова больше
  не рвутся посреди строки — на телефоне и на планшете. На компьютере страница
  та же.

Формат данных и налоговые правила те же.

## 0.0.306 — 2026-12-23

### Добавлено
- На «Купить» с оплатой картой — на кого чек: «Покупаю как ИП или организация
  — ИНН (ՀՎՀՀ) в чек» и поле с ИНН покупателя. ИНН ключа вписывается сам,
  бухгалтер ставит ИНН своей фирмы, а частное лицо снимает флажок: раньше чек
  всегда уходил на ИНН ключа, и заплативший за чужой ИП становился в чеке этим
  ИП. Перед оплатой страница называет оба номера, а страница заказа и «Мои
  покупки» говорят, на кого чек.

### Изменено
- Учётная запись покупателя: пункт меню сайта называется «Учётная запись»,
  а не «Войти», — его видит и вошедший; о заказе из неё страница говорит, что
  он остаётся в «Моих покупках», а не что его помнит браузер: после выхода это
  было неправдой. В письмах и на странице удаления — «адрес почты и пароль
  стёрты с сайта»: прежние слова можно было понять так, будто стёрт сам ящик.

### Исправлено
- Коробка «Перевод на счёт ИП» рядом с формой оплаты картой: номер счёта
  и длинные слова больше не рвутся посередине.

На kvartik.com видимых изменений нет: оплата картой закрыта, а учётная запись
выключена. Программа, налоговые правила и формат данных не изменились.

## 0.0.305 — 2026-12-22

### Добавлено
- Письма учётной записи покупателя на трёх языках: подтверждение почты,
  «учётная запись с этой почтой уже есть», новый пароль, «учётная запись
  удалена», предупреждение за 30 дней до удаления без входа и «удалена без
  входа». Простые: без картинок и слежки, с одной ссылкой — на kvartik.com, —
  отправитель no-reply@kvartik.com. Шлёт их сервис Cloudflare Email Sending.
  На kvartik.com учётная запись по-прежнему выключена, сервис писем не
  настроен, и писем сайт не шлёт; включатся они вместе с оплатой картой.

### Изменено
- У вошедшего в учётную запись «Заказы этого браузера» после «Выйти» и когда
  вход кончился сам больше не хранят ни открытого из «Моих покупок», ни
  купленного после входа: на чужом компьютере их ключи открыл бы следующий
  человек, а у покупателя они остались в учётной записи. Купленное без входа
  остаётся, а при удалении учётной записи — всё, что куплено в этом браузере.
- Страница учётной записи говорит, что неподтверждённая удалится через 7 дней,
  а не «в течение 7 дней»: раньше срока сайт её не удаляет.

На kvartik.com видимых изменений нет. Программа, налоговые правила и формат
данных не изменились.

## 0.0.304 — 2026-12-22

В программе ничего не изменилось: исправлен экран зарплаты, который людям ещё
не открыт. Пока данные читались, он говорил «работников пока нет», а «Сохранить»
в форме, открытой в эту долю секунды, молча не делало ничего; теперь он говорит
«Загрузка…» и формы раньше данных не открывает. Налоговые правила и формат
данных те же.

## 0.0.303 — 2026-12-22

### Добавлено
- Страницы учётной записи покупателя на трёх языках: вход, новая учётная
  запись, «Забыли пароль?», «Мои покупки» с ключами и чеками, смена пароля,
  выход и удаление; «Войти» — в меню сайта и на «Купить», а на странице
  заказа — «Добавить к учётной записи». На kvartik.com их пока нет: учётная
  запись выключена, и сайт выглядит и работает, как в 0.0.302, а `/account/`
  отвечает «Страница не найдена». Включится она одной настройкой вместе
  с оплатой картой. Купить ключ без неё можно и тогда, а данные программы
  на сервер не уходят.

### Изменено
- Сервер учётной записи: вход — только после подтверждения почты по ссылке
  из письма, и отказ до него — тот же, что при неверном пароле: по ответу
  сайта нельзя узнать, есть ли у него такая почта. Письмо со ссылкой можно
  попросить снова без входа, а учётная запись, почту которой не подтвердили,
  удаляется через 7 дней.

Программа, налоговые правила и формат данных не изменились.

## 0.0.302 — 2026-12-22

### Добавлено
- Сервер сайта умеет учётную запись покупателя: регистрацию почтой
  и паролем, подтверждение почты ссылкой из письма, вход и выход, смену
  и сброс пароля, удаление и список своих заказов; заказ, сделанный до
  входа, добавляется к ней по номеру. Сайт, продающий с электронной ՀԴՄ,
  обязан дать покупателю регистрацию и вход кодом и паролем (решение
  правительства 1976-Ն, приложение 8, п. 1(2); ответ ՊԵԿ
  ԿՊ//3-4/17095-2026). Пароль хранится только стойким хэшем, а вход
  защищён от перебора. На kvartik.com учётная запись пока выключена — её
  адреса не отвечают, страниц входа ещё нет, — а включится вместе с оплатой
  картой. Купить ключ без учётной
  записи можно и тогда, как сейчас. Данные программы на сервер не уходят.

### Изменено
- Страница на несуществующий адрес сайта больше не уводит сразу на главную:
  она говорит «Страница не найдена» на языке своего раздела (`/ru/…` —
  по-русски, `/en/…` — по-английски), ведёт кнопками на главную и в
  программу и показывает меню и тот же подвал с данными продавца, что
  у остальных страниц: по решению 1976-Ն (приложение 8, п. 2) они нужны на
  всём сайте.

Программа, налоговые правила и формат данных не изменились.

## 0.0.301 — 2026-12-21

### Изменено
- Форма «Указать перенос» у цепочки с I квартала 2025 года: над полем больше
  не написано «из поля «Перенос на следующие кварталы»». Суммы берутся из
  расчёта за IV квартал 2024 года, а его подавали по прежней форме — есть ли
  в ней поле с таким названием, программа не знает. Теперь там по смыслу:
  «Возьмите сумму переноса вычета на следующие кварталы из расчёта за
  IV квартал 2024; в форме того времени у этой строки свои номер и
  название». Так и с экрана I квартала, и с экрана II: форма спрашивает
  перенос на начало цепочки. У цепочек со II квартала 2025 года и позже
  прошлый расчёт подан уже по новой форме, и слова прежние.

Расчёт налога, перенос, числа закрытого квартала, файл для формы 286,
«Скопировать всё», налоговые правила и формат данных не изменились.

## 0.0.300 — 2026-12-20

### Изменено
- Перенос с кварталов до Kvartik, которого программа не знает: под кнопкой
  «Файл для формы 286 (XML)» и у «Закрыть квартал» на экране налога теперь
  сказано, что вписанный в форму перенос нужно указать и в Kvartik — кнопкой
  «Указать перенос» до закрытия квартала. Тогда он сохранится в числах
  закрытого квартала, и следующие кварталы посчитают перенос верно, а
  квартал, закрытый без него, хранит перенос 0 и передаёт его дальше. У
  квартала позже первого с записями сказано, из расчёта за какой квартал
  брать суммы для «Указать перенос»: форма спрашивает перенос на начало
  первого, а не x.7 этого квартала. Само закрытие ничего нового не
  спрашивает.
- Когда перенос неизвестен с I квартала 2025 года, слова о нём на экране
  налога, у поля x.7 чисел для расчёта и в «Скопировать всё» больше не
  называют строки 5.11, 6.11, 7.11 и 9.11: расчёт за IV квартал 2024 года
  подавали по прежней форме, и её номеров программа не знает. Так же, как
  строка под кнопкой файла с 0.0.299.
- Значок сайта — по новым адресам: `/favicon-2.ico`, `/favicon-2.svg`,
  `/icon-192-2.png` и `/apple-touch-icon-2.png`, копии нынешних файлов байт
  в байт, рисунок тот же. Значок сменился в 0.0.272 и 0.0.290, а Google
  и Яндекс по прежним адресам всё ещё показывали старый: новый адрес они
  скачают заново. На них ссылаются все страницы сайта на трёх языках, 404
  и программа `/app/`, а её service worker кладёт значки в кэш, и без сети
  вкладка — со значком, как прежде. Прежние адреса остаются и отдают тот же
  значок: `/favicon.ico` браузеры и Яндекс просят сами. Значки установленной
  программы не менялись.

Расчёт налога, налоговые правила и формат данных не изменились.

## 0.0.299 — 2026-12-20

### Изменено
- Файл для формы 286: перенос с кварталов до Kvartik, которого программа не
  знает, файл оставляет пустым, а не 0: ноль ушёл бы в форму как известное
  число. Под кнопкой сказано, какое поле вписать из прошлого расчёта и где
  оно там, — например, «впишите 9.7 из прошлого расчёта (в нём это 9.11)».
  Экран и «Скопировать всё» показывают там, как прежде, 0 со словами
  о переносе.
- Квартал без дохода при одном коде деятельности в профиле теперь тоже
  получает файл: поля пустые, а в таблице видов деятельности — этот код
  с долей 100 (такой файл форма приняла при проверке 19.12.2026). При
  нескольких кодах файла по-прежнему нет: какой код вписать в таблицу,
  решает человек, и экран так и говорит.

### Добавлено
- Руководство «Как подать расчёт самому» на сайте в разделе «Если расчёт
  подаёт бухгалтер» говорит, что бухгалтеру можно отправить и текст
  «Скопировать всё», и файл XML для формы 286.

### Исправлено
- Значок загрузки файла в форму 286 описан так, как он есть в file-online
  (проверка 19.12.2026): справа над формой — маленький значок без подписи
  (под значком «?»), он открывает окно «Հաշվետվության ՛XML՛ ֆայլի բեռնում».
  Раньше экран и шаг 5 руководства подачи звали значок именем этого окна,
  а подписи у значка нет. День проверки в руководстве — 19.12.2026.

Расчёт налога, налоговые правила и формат данных не изменились.

## 0.0.298 — 2026-12-19

### Добавлено
- На экране «Числа для расчёта» рядом со «Скопировать всё» — «Файл для
  формы 286 (XML)»: те же числа и таблица видов деятельности файлом, который
  загружают в форму 286 в file-online значком «Հաշվետվության XML ֆայլի
  բեռնում» над ней, вместо того чтобы вписывать строки руками. В файле — год,
  квартал, доход строк, у строк с вычетом — расходы и перенос, и коды с
  долями; ИНН (ՀՎՀՀ), имя и адрес форма берёт из входа, а ставки, налог
  и итоги считает сама. Схему файла и окно загрузки человек сверил в кабинете
  17.12.2026, а форма приняла пробный файл. Под ссылкой — сверить числа
  в форме с экраном и только потом нажимать «Գրանցել». Когда файл не может
  сказать всего — расходы не разделены на прямые и сбытовые
  с административными, доли видов деятельности не целые или их нет (квартал
  закрыт, дохода нет, вид части дохода неизвестен), число длиннее 12 цифр,
  — экран говорит словами, что вписать руками. Kvartik файл никуда не
  отправляет. Скачанный файл, как «Скопировать всё», отмечает шаг «Числа
  для расчёта» закрытия квартала.
- Руководство «Как подать расчёт самому» на сайте в шаге 5 говорит о файле
  и о том, что после загрузки числа в форме сверяют с экраном Kvartik
  и только потом подают.

Расчёт налога, налоговые правила и формат данных не изменились.

## 0.0.297 — 2026-12-17

### Изменено
- Форма расхода рядом со словами о покупке основных средств говорит ещё
  и о том, что их ремонт и содержание тоже не уменьшают налог с оборота (НК,
  ст. 258, ч. 6, п. 2): закон исключает из вычета и эти расходы, а форма
  называла только саму покупку.

Расчёт налога, налоговые правила и формат данных не изменились.

## 0.0.296 — 2026-12-17

### Добавлено
- Сводка конторы говорит о каждом ИП больше: режим — налог с оборота со
  ставкой его кодов, микропредпринимательство или с какого дня общий режим, —
  доход этого квартала и сколько дней он без копии. Бухгалтеру больше не
  нужно открывать каждого ИП, чтобы узнать, чей оборот вырос и чьи данные
  давно не сохранены.
- Дни без копии считаются от последней копии на этом устройстве, в которую
  вошёл ИП: после копии всех ИП — 0 у всех, после копии только одного ИП —
  0 у него. У ИП без единой копии — «Копии ещё нет», а через неделю без неё
  дни выделены, как напоминание. Кто вошёл в копию, сделанную до этой версии,
  сводка знает не всегда: тогда она говорит «Копии ещё нет», пока не сделана
  новая.

### Изменено
- На широком экране сводка — таблицей из шести столбцов; на узком
  компьютерном окне, где они не помещаются, — строками, как на телефоне.

Формат данных и налоговые правила не изменились.

## 0.0.295 — 2026-12-16

### Исправлено
- Итог восстановления копии и приёма кода передачи больше не называет
  «уже бывшими здесь» записи, которые на самом деле легли: второй выпуск
  счёта с другого устройства, лёгший отдельным документом, и запись книги,
  из которой слияние убрало файл, убранный на другом устройстве. Такая
  запись считалась дважды — и легшей, и «без изменений», — и число «Уже
  было здесь, без изменений» выходило больше настоящего (с 0.0.285).

## 0.0.294 — 2026-12-16

### Изменено
- Акт по счёту помнит, по какому выпуску счёта он сделан (задача 177,
  решение человека 2026-12-15). Если черновик счёта выпустили на двух
  устройствах, после обмена — копией или кодом передачи, в любую сторону
  и кто бы ни начал — акт остаётся у того выпуска, по которому его сделали,
  и доход по актам и счетам считается верно. Раньше программа угадывала
  выпуск по тому, с какой стороны пришёл акт: акт, пересланный третьим
  устройством кодом с изменениями с дня без своего счёта, мог встать не к
  своему выпуску, а акт, который был на обоих устройствах, оставался
  «связан с одним из выпусков». Акт, сделанный по такому счёту в форме,
  открытой до обмена, тоже встаёт к своему выпуску. Когда акт лежит у своего
  выпуска, карточка больше не говорит, что он мог быть сделан по другому;
  если его выпуск на это устройство ещё не пришёл, карточка говорит прежние
  слова.
- Акты, сделанные до этой версии, после обмена относятся к выпуску, как
  раньше, — по тому, с какой стороны пришли, и карточка говорит о них
  прежними словами.
- Формат данных — 35: у акта по счёту новое поле — отпечаток выпуска
  счёта. Копию и код передачи этой версии прежние версии не откроют
  и скажут, что они от программы новее; копии прежних версий эта версия
  открывает, как раньше.

## 0.0.293 — 2026-12-16

### Добавлено
- На главной сайта — блок «Так выглядит квартал в Kvartik» с меткой
  «пример»: налог IV квартала со ставкой, доход квартала, «Ждут оплаты»
  и срок расчёта — числами того же примера ядра, что на странице о налоге
  (IT, 3 000 000 ֏ в квартал: налог 30 000 ֏, срок 20 января), и ссылка на
  снимки программы. Дней до срока, роста и просроченных счетов в нём нет:
  страница — готовый HTML, а в образцах квартал живой.

### Изменено
- Сайт kvartik.com — блоки «Kvartik Night» со стр. 6–9 дизайна (задача 173;
  тексты утвердил человек 2026-12-13). В программе ничего не изменилось.
- Первый экран: над заголовком — для кого Kvartik («Для ИП на налоге
  с оборота · Армения»), и эта фраза больше не повторяется под заголовком;
  рядом с «Открыть Kvartik» — «Получить месяц бесплатно» письмом продавцу,
  а под кнопками — три обещания: данные только на устройстве, без
  регистрации, работает и без сети. Первые документы и пробный ключ теперь
  в карточке «Месяц Kvartik бесплатно» рядом и под ценами, а не третий раз
  на первом экране.
- «Месяц Kvartik бесплатно»: как получить — галочками (ключ в течение
  рабочего дня, один раз на ИНН, без карты и регистрации), кнопка —
  «Написать продавцу».
- Калькулятор: под заголовком — что числа остаются на устройстве, строка
  расчёта налога говорит, что лумы отбрасываются (НК, ст. 318, ч. 1),
  годовые платежи и сравнение с микропредпринимательством раскрываются
  «Показать», гражданство — тремя кнопками вместо списка, кнопка —
  «Перенести в Kvartik». Считает он то же и тем же кодом, и введённое
  в программу переносится, как прежде.
- «Цены»: заголовок и строка «Ключ на год. Данные не запираются никогда —
  ни после конца ключа, ни без него.», у «Стандарта» и «Pro» — кому тариф
  и галочки, третья карточка — пробный месяц «0 ֏ / 30 дней» с письмом
  продавцу. Цены и карточки на «Купить» — те же.
- «Купить»: под заголовком — срок ключа словами условий (п. 2.1 и 4.1);
  форма заказа — шагами с номерами (тариф, ИНН, согласие), рядом —
  «К оплате» с суммой выбранного тарифа и мест, оплата картой и перевод на
  счёт ИП с меткой «работает» — счёт, назначение и как приходит ключ;
  «Мои заказы» над страницей и пустой список словами — когда заказы есть
  или сайт их принимает. Пока оплата картой закрыта, страница та же по
  сути: форма спрятана, кнопка выключена со словами, шаги перевода ниже —
  прежние, а метки «скоро» у оплаты картой нет.
- Руководства: под заголовком — сколько шагов и, у подачи и уплаты, что
  они со снимками кабинета, а день съёмки теперь стоит под каждым снимком;
  над ответом — «Коротко», над оглавлением — «На этой странице», рядом
  с ним — «Дальше»: подача → уплата → расчётный документ.
- Адреса и якоря страниц прежние: `/#free`, `/ru/#free`, `/accountants/`,
  `/ru/accountants/` и якоря меню ведут туда же.
- Страницы сайта открываются быстрее: стили сайта идут без комментариев —
  они остались в исходных файлах, — 9,9 КБ после сжатия вместо 27,6.
  Первый текст главной на телефонном профиле замера — 1,90–1,92 с вместо
  1,97–2,01
  (с новыми блоками и прежними стилями было бы 2,08).
- Зависимости: brotli 9.1.6 (программа сборки сайта), а в замке — autocfg,
  cc, find-msvc-tools, gimli, indexmap, rustc-hash, tokio и tracing новыми
  патч-выпусками; в программе от этого не изменилось ничего.

## 0.0.292 — 2026-12-15

### Исправлено
- Поиск в меню, если данные программы не прочитались (браузер отказал
  в доступе к хранилищу), говорит это теми же словами, что экраны, а не
  «Загрузка…» без конца, как в 0.0.291 (найдено при перечитывании кода
  задачи 169).

## 0.0.291 — 2026-12-15

### Добавлено
- Поиск в программе: поле «Клиент, номер или сумма» сверху бокового меню,
  на телефоне — в выдвижном меню. Ctrl K (на Mac — Cmd K) ставит в него
  фокус с любого экрана, Esc — снимает. Находит клиентов по части названия,
  счета и акты — по номеру и клиенту, а документы — и по сумме: «1 250»
  найдёт и 1 250 ֏, и 1 250,00 $; сумма читается по правилам языка окна,
  как в полях суммы, а слово — не сумма. Находки — группами, выбор открывает
  клиента, карточку документа или форму черновика. Ищет по уже прочитанным
  спискам, без чтения базы на каждый знак (задача 169, заказ человека
  2026-12-12).

## 0.0.290 — 2026-12-15

### Изменено
- Значок сайта для поисковиков и вкладки браузера: в корне kvartik.com
  теперь есть `/favicon.ico` (16, 32 и 48 точек) и `/favicon.svg` с новым
  знаком Kvartik — четырьмя квадратами, — и каждая страница сайта на трёх
  языках ссылается на них. Раньше `/favicon.ico` отвечал «не найдено»,
  а Яндекс ищет значок именно там, и Google и Яндекс показывали в выдаче
  старый логотип (замечание человека 2026-12-15). Значок в выдаче поисковики
  обновят сами, по своему расписанию.

В самой программе изменений нет.

## 0.0.289 — 2026-12-15

### Исправлено
- Курс ЦБ у поля курса приходит без перезагрузки и там, где программа ещё
  ставится для работы без сети или эта установка зависла — например, во
  встроенном браузере Instagram: раньше подсказка писала, что курса у
  программы пока нет, пока страницу не перезагрузят (замечание человека
  2026-12-15 по живой проверке 0.0.285). Теперь курсы приходят, как только
  открыт экран счетов или книги.

## 0.0.288 — 2026-12-15

### Исправлено
- Повтор счёта, остановленный и запущенный снова в том же месяце, больше
  не создаёт черновик этого месяца второй раз: раньше запуск снова начинал
  счёт заново, и, например, черновик за 5 ноября появлялся дважды.
  Запущенный через несколько месяцев — по-прежнему один черновик, за
  ближайший наступивший месяц, а не за все пропущенные (задача 175).
- Черновик, открытый в форме в двух вкладках, больше не теряет правку
  молча: если, пока форма была открыта, черновик изменили в другой вкладке
  (или он изменился при обмене с другим устройством), форма поверх не пишет,
  а говорит это словами, и «Открыть черновик заново» показывает, что в нём
  сейчас. Раньше вторая вкладка записывала все поля своей формы, и правка
  первой пропадала. С одной вкладкой сохранение — как было (задача 175).

## 0.0.287 — 2026-12-15

### Изменено
- Страница «Купить» на kvartik.com: у выключенной кнопки «Оплатить картой» —
  спокойные слова: оплата картой пока не открыта, ключ покупают переводом
  (без «заработает, когда банк проверит сайт»). Как получают ключ при оплате
  картой и что ключ цифровой, без физической доставки, видно и при
  выключенной кнопке. Это требования банка к сайту магазина (письмо IDBank
  2026-12-14, решение человека 2026-12-15): сайт он проверяет окончательным.
- Логотипы ArCa, Visa и Mastercard — в подвале каждой страницы сайта, а не
  только на «Купить».
- В руководствах подачи расчёта, уплаты налога и расчётного документа вместо
  «снимков пока нет, добавим позже» — что шаг описан словами, без снимков.

В самой программе изменений нет.

## 0.0.286 — 2026-12-15

### Исправлено
- Акт по счёту, выпущенному дважды на двух устройствах, после обмена
  переходит к выпуску того устройства, откуда он пришёл: раньше все акты
  оставались на одном из выпусков, и доход по актам и счетам мог быть
  посчитан неверно (например, акт на 150 000 ֏ при счёте на 100 000 ֏).
  Программа переносит акт, пришедший только с того устройства, где сделан
  второй выпуск, — одинаково на обоих устройствах, копией и кодом передачи,
  кто бы ни начал обмен (решение человека 2026-12-15). Акт, который уже был
  на обоих устройствах до обмена — например, пришёл кодом «с дня» без
  своего счёта, — остаётся как был, и его карточка, как и раньше, говорит,
  что он мог быть сделан по другому выпуску. Карточка перенесённого акта
  говорит, к какому выпуску его отнесла программа, и что делать, если акт
  сделан по другому или этот выпуск лишний. Курс акта, поставленный на
  другом устройстве, перенос не стирает.

Формат данных 34: новых полей нет, меняется слияние двух устройств.
Прежние версии копию или код передачи этой версии не откроют и скажут, что
программу нужно обновить: иначе перенесённый акт они приняли бы за второй
выпуск того же акта и раздвоили бы его. Копии прежних версий открываются
как раньше. Образец копии 0.0.286.

## 0.0.285 — 2026-12-14

### Исправлено
- Обмен двух устройств — копией или кодом передачи — больше ничего не
  теряет молча. Один черновик, выпущенный на обоих (например, № 2026-001
  на ноутбуке на 100 000 ֏ и на телефоне на 200 000 ֏), после обмена — два
  документа на обоих устройствах: раньше оставался только поздний, хотя PDF
  другого мог уже уйти клиенту. Над списком документов и на экране налога
  окно говорит, что счёт выпущен дважды, и даёт ссылки на обе карточки:
  какой ушёл клиенту, знаете вы — лишний аннулируйте; пока действуют оба,
  доход может быть посчитан неверно. Акт по такому счёту остаётся, как был,
  а его карточка говорит, что счёт-основание выпущен дважды: если акт сделан
  не по тому выпуску, его аннулируют и делают заново из карточки нужного.
- Оплаты одного счёта, отмеченные на двух устройствах между обменами,
  после обмена — обе: раньше оставалась одна. Оплата, убранная на одном
  устройстве, убирается и на другом, а «Вернуть» возвращает ту же. Одна
  оплата, отмеченная на обоих, станет двумя — карточка назовёт переплату,
  и лишнюю нужно убрать.
- Файлы одной записи книги, приложенные на двух устройствах, после обмена —
  все; раньше у записи оставались файлы одного устройства, а файл другого
  лежал ни к чему не приложенным. Файл, убранный на одном устройстве,
  убирается и на другом. Если файлов стало больше десяти, форма записи это
  называет: новый файл к ней не приложить, пока лишние не убраны. У файла,
  который ещё не пришёл на это устройство (код изменений передан без кода
  файлов), форма говорит, что убранный здесь, он может вернуться при обмене
  с устройства, где он есть, — убирать его лучше там.
- Квартал, закрытый на двух устройствах, «Открыть снова» открывает с
  первого нажатия: раньше открывался только снимок, который был на экране,
  и квартал оставался закрытым снимком другого устройства. «Вернуть»
  возвращает снимок, который был на экране. Если устройства закрыли квартал
  разными расчётами, экран налога называет оба налога.
- Повтор одного счёта, запущенный на двух устройствах, после обмена
  создаёт один черновик в месяц, а не два; «Остановить» останавливает его
  целиком.
- Если после обмена акты по счёту оказались больше его суммы (каждое
  устройство выпустило свой акт), об этом говорят и список документов,
  и экран налога квартала — там, где виден доход, — а не только карточка
  счёта.

### Изменено
- Формат данных — версия 33: у оплаты счёта свой идентификатор и отметка
  «убрана», у документа — ссылка на второй выпуск того же черновика. Копии
  прежних версий открываются без потерь; копию этой версии прежние не
  откроют и скажут, что она новее программы.

## 0.0.284 — 2026-12-14

### Изменено
- Kvartik, открытый внутри Instagram, Facebook, TikTok или Telegram, когда
  данные в нём уже есть, теперь первым предлагает перенести их кодом, без
  файла: «Перенести кодом» ведёт на «Другое устройство», там одна главная
  кнопка — «Скопировать весь код», а в Safari или Chrome того же телефона
  код вставляют на «Другом устройстве» кнопкой «Вставить». Резервная копия
  осталась вторым путём. Раньше карточка предлагала только копию, а сохраняет
  ли встроенный браузер файл копии, неизвестно. Если данных больше, чем
  вмещает код, экран говорит перенести всё копией — код с более позднего дня
  оставил бы остальное во встроенном браузере.

## 0.0.283 — 2026-12-14

В программе и на сайте ничего не изменилось. Проверка сайта перед
выкладкой больше не краснеет без причины на шаге «телефон повернули
посреди перехода между страницами языков»: она считает только заходы, где
страница могла поймать отказ браузера, а редкие отмены перехода до её
скрипта — около одного захода из сорока — больше не останавливают выкладку.

## 0.0.282 — 2026-12-14

### Исправлено
- Курсы ЦБ у поля курса теперь приходят и там, где программа работает без
  своего помощника для работы без сети (service worker), — например, во
  встроенных браузерах приложений. Раньше там подсказка писала, что курса за
  день нет, хотя на сайте он был, и счёт в валюте не шёл в доход книги
  и налог квартала, пока курс не вписали руками. Где помощник работает, всё
  как прежде: курсы — одним запросом при открытии и не чаще раза в час.

### Добавлено
- Kvartik, открытый по ссылке внутри Instagram, Facebook, Messenger, TikTok
  или Telegram, говорит карточкой, что данные, введённые там, останутся
  только в этом приложении — в Safari и Chrome их не будет, — и как открыть
  программу в обычном браузере. Если данные уже есть — сначала резервная
  копия, потом восстановление там. Карточка стоит до данных: шагом первого
  запуска с «Остаться здесь» и первой на главном экране. В обычных браузерах
  и в установленной программе ничего не изменилось.

## 0.0.281 — 2026-12-13

### Изменено
- Первый заход в программу стал быстрее: в начале страницы теперь только
  стили того, что видно сразу, — главного экрана, меню и экрана первого
  запуска, — а стили остальных экранов (книга, налог, счета, копия,
  настройки и другие) грузятся вместе с первым из них. На телефоне при
  медленном интернете знак Kvartik появляется примерно на 0,1 секунды
  раньше, рабочий экран — на 0,04–0,05 секунды раньше. Вид программы не
  изменился ни на одном экране.
- Экран, который открывают впервые, ждёт свои стили так же, как свою часть
  программы: пока они грузятся — «Загрузка…», не загрузились — слова
  о сбое и «Отмена», а следующий показ пробует снова. Так и там, где
  service worker не работает (встроенные браузеры приложений, куда
  приходят по ссылке из соцсетей), и без сети.

Формат данных и налоговые правила не изменились.

## 0.0.280 — 2026-12-13

### Исправлено
- Сайт kvartik.com больше не оставляет ошибку в консоли браузера, когда тот
  пропускает плавный переход между страницами языков — например, если
  повернуть телефон посреди перехода: страница и раньше открывалась как
  обычно, но ошибка в консоли останавливала проверку сайта перед выкладкой,
  и 0.0.278 и 0.0.279 из-за неё до сайта не дошли — выходят вместе с этой
  версией. В самой программе ничего не изменилось.

## 0.0.279 — 2026-12-13

Последний этап нового дизайна «Kvartik Night» (задача 168). В самой
программе ничего не изменилось.

### Изменено
- Снимки программы и ролик «новый счёт → PDF» на главной странице сайта
  и экраны программы в руководствах «Как подать расчёт самому» и «Как
  выписать расчётный документ» пересняты на одном дне примера — 12 октября
  2026 года (у «Чисел для расчёта» — 12 января 2027 года). Квартал на них
  живой: срок ещё впереди, а счета ждут оплаты в срок, — раньше на снимках,
  сделанных в декабре, стояли «Срок прошёл» и «просрочено». Данные на
  снимках — по-прежнему пример.

## 0.0.278 — 2026-12-13

### Исправлено
- На iPhone с iOS 16 и старше (Safari до 17) кнопка ☰ на сайте kvartik.com
  не открывала меню: панель в 0.0.277 открывал сам браузер, а этот Safari
  так не умеет. Теперь там меню открывает и закрывает скрипт сайта —
  крестиком, нажатием мимо меню, клавишей Esc и переходом по пункту, —
  а закрытое меню не стоит поверх страницы. В остальных браузерах всё
  по-прежнему. В самой программе ничего не изменилось.

## 0.0.277 — 2026-12-13

Этап 4 нового дизайна «Kvartik Night» (задача 168): сайт kvartik.com.
В самой программе ничего не изменилось.

### Изменено
- Все страницы и разделы сайта — в боковом меню слева, группами: «Главная»
  (обзор и разделы страницы по порядку), «Налог с оборота», «Руководства»,
  «Бухгалтерам», «Купить» (тарифы и оплата, мои заказы, вопросы о покупке)
  и «Помощь и документы» (подписка на календарь сроков, отзывы, условия
  лицензии, политика конфиденциальности). Группа открытой страницы раскрыта,
  её пункт подсвечен, а пункт раздела, до которого долистали, подсвечивается
  сам. Внизу меню — языки и «Открыть Kvartik».
- На телефоне меню открывается кнопкой ☰ в строке сверху, рядом — знак
  и «Открыть Kvartik»; закрывается крестиком, нажатием мимо меню, свайпом
  влево или Esc. Открывается и закрывается оно и без скрипта сайта.
- Над страницей — путь «kvartik.com › Главная › Цены», на компьютере
  справа от него — «Купить» и «Открыть Kvartik».
- «Месяц Kvartik бесплатно» на компьютере — рядом с первым экраном, ответ
  калькулятора — справа от полей, цены — тремя карточками, у страницы
  о налоге и руководств оглавление — справа; кнопки, поля и карточки —
  размерами программы, а не пилюлями.
- Адреса страниц и якоря разделов — прежние: ссылки из постов, поисковиков
  и закладок открываются, как раньше. Тексты страниц, калькулятор, «Купить»
  и форма заказа — те же; изменилась раскладка.
- Снимки и ролик программы на сайте и экраны программы в руководствах
  о подаче расчёта и расчётном документе — в новом виде программы.

### Исправлено
- Переход по разделу сверху страницы — «Калькулятор», «Вопросы» и другие,
  до которых ещё не долистали, — ставил заголовок раздела на 20 точек под
  строку меню (с 0.0.220): раздел ещё «выплывал» при прокрутке. Теперь
  заголовок встаёт ниже строки телефона и в окне на компьютере.

Формат данных и налоговые правила те же.

## 0.0.276 — 2026-12-12

Этап 3 нового дизайна «Kvartik Night» (задача 168), вторая часть: налог,
книга, контора и PDF счёта и акта.

### Изменено
- Экран налога: сверху — карточки чисел: налог квартала, доход квартала
  и «Порог года» — доля оборота года со шкалой; на компьютере справа —
  доход по месяцам и «Как посчитали», слева — что не так, закрытие
  квартала по шагам и уплата.
- Книга: над ней — «Новый доход», «Новый расход» и меню «Выгрузка» — та же
  выгрузка для бухгалтера, что была под списком; итог квартала — двумя
  карточками; «Все», «Доходы», «Расходы» — вкладками с числом строк;
  столбцы «Дата» и «Сумма» сортируют строки — по дню или по сумме
  в драмах; на компьютере день — своим столбцом.
- Контора: сводка ИП на компьютере — таблицей (ИП, ближайший срок, прошлый
  квартал, годовые платежи), а сверху — кому сейчас нужно внимание: срок
  прошёл, расчёт не подан, уплата не отмечена.
- PDF счёта и акта: индиго нового дизайна вместо терракоты — полоса над
  страницей, номер документа, шапка таблицы и линия под ней, а название
  и итог — цветом текста. Раскладка, строки и термины прежние, бумага
  белая, превью — то же.
- На телефоне меню выбора — статус, период, сортировка, выгрузка —
  открывается во всю ширину экрана: у кнопки у края оно не уходит за край.

Формат данных и налоговые правила те же.

## 0.0.275 — 2026-12-12

Этап 3 нового дизайна «Kvartik Night» (задача 168), первая часть: кнопки,
поля и карточки всех экранов программы и список счетов и актов. Налог,
книга, контора и PDF перейдут следующими версиями этапа.

### Изменено
- Кнопки, поля и карточки всех экранов программы — размерами нового
  дизайна: мягко скруглённые углы вместо пилюль, ниже и спокойнее; на
  телефоне кнопка по-прежнему не меньше пальца.
- Список счетов и актов: под заголовком — сколько документов показано
  и сколько из них ждут оплаты, рядом «Новый акт» и «Новый счёт»; вид
  «Все», «Счета», «Акты», «Черновики» — с числом у каждого; новые меню
  «Статус» (ждут оплаты, просроченные, оплаченные, аннулированные),
  «Период» (этот или прошлый квартал, этот год, свой период) и «Сортировка»
  (по дате, по сумме в драмах, по клиенту, по сроку оплаты) с флажком
  «Группировать по месяцам». Период, порядок и группировку помнит это
  устройство, а статус и вид — нет: открытый заново список не прячет
  документы.
- «Счета» и «Акты» в списке — теперь только выпущенные, а черновики — своим
  видом «Черновики»: раньше черновик попадал и в «Счета».
- На компьютере список — таблицей: документ, клиент со страной и валютой,
  дата, срок оплаты, сумма и под ней сумма в драмах, статус словом
  и значком и отметка расчётного документа ՊԵԿ. Рядом с открытым
  документом и на телефоне строки — прежними карточками.
- Карточка документа на телефоне: «Отметить, что оплачен», «Создать акт»
  и «PDF» — внизу экрана, под пальцем.

Формат данных и налоговые правила те же.

## 0.0.274 — 2026-12-12

### Исправлено
- Счётчик счетов, которые ждут оплаты, у «Счетов и актов» в боковом меню
  появляется сразу после первого счёта — и когда программу открыли впервые:
  в 0.0.273 в новой программе он появлялся только после перезагрузки
  страницы, а дальше считал верно.

## 0.0.273 — 2026-12-12

Этап 2 нового дизайна «Kvartik Night» (задача 168): меню и главная.
Остальные экраны и PDF перейдут на новый вид в этапе 3, сайт — в этапе 4.

### Изменено
- Все разделы программы — в одном боковом меню слева: Главная; Документы —
  счета и акты, клиенты; Книга; Налоги — налог квартала, годовые платежи,
  сроки, числа для расчёта, ИИ-помощник; Контора — когда ИП больше одного;
  Данные — резервная копия, другое устройство; Профиль — профиль ИП,
  лицензия, «О программе»; Настройки. Группа открытого экрана раскрыта,
  а какие раскрыты, помнит это устройство. Внизу — ваш ИП и «Новый счёт».
  Адреса экранов прежние: старые закладки открываются.
- На телефоне вкладок внизу больше нет: сверху строка с ☰, знаком
  и «+» («Новый счёт»), а меню выдвигается слева. Закрыть его — крестиком,
  свайпом влево, нажатием мимо меню или клавишей Esc; пока оно открыто,
  экран под ним не нажимается и не встаёт фокусом.
- Счётчики в меню — словом: у «Счетов и актов» — сколько ждут оплаты,
  у копии — сколько дней её нет, когда пора («8 дн.»), у лицензии — сколько
  дней осталось, когда срок близко. Метки срока лицензии и последней копии
  теперь на главном экране и на компьютере, а когда пора — и под заголовками
  остальных экранов.
- Главная — с карточками чисел: налог квартала, доход квартала с изменением
  последнего целого месяца к месяцу до него, сколько счетов ждут оплаты
  и сколько из них просрочено (остаток — по валютам), и «До срока» — срок
  квартала с днём и тем, сколько дней осталось. Срок квартала теперь только
  на этой карточке: одна карточка — один срок.
- На главной — график дохода и расхода по месяцам года с выбором года
  и сравнением с прошлым годом за те же дни, налог по кварталам года
  столбцами и три ближайших срока. Числа — те же, что в книге и на экране
  налога; строки в валюте без курса в суммы не входят, и это сказано.
- Под днём на главной — квартал и его месяцы.
- Полоса браузера и установленной программы на Android — цвета фона окна:
  у светлой темы и своих цветов она больше не ночная.

Формат данных и налоговые правила те же.

## 0.0.272 — 2026-12-12

Этап 1 нового дизайна «Kvartik Night» (задача 168, решение автора
2026-12-12): основа — цвета, тема, шрифт и знак. Раскладка экранов пока
прежняя: меню и главная перейдут на новый вид в этапе 2, остальные экраны
и PDF — в этапе 3, сайт — в этапе 4.

### Изменено
- Программа и сайт — в тёмной теме «Kvartik Night»: ночной синий фон,
  индиго-акцент, голубой второй цвет графиков; каждая пара «текст на фоне»
  держит порог WCAG 2.1 в обеих темах. Свои цвета из настроек ложатся
  поверх темы, как прежде.
- Тема больше не меняется вслед за устройством: тёмная — основная,
  а светлая включается в «Настройках» выбором «Тёмная / Светлая»; выбор
  помнит это устройство, и у выбравшего светлую она уже в первом кадре, до
  запуска программы. Сайт тёмный всегда. ИИ-помощник — в теме окна.
- Шрифт один — Noto Sans (с армянским), 400 и 600: заголовки окна и сайта,
  крупные суммы и заголовок счёта и акта в PDF — тем же шрифтом, что текст.
  Шрифты Noto Serif и Caprasimo больше не скачиваются.
- Новый знак Kvartik — четыре квадрата, светится один: квартал из четырёх.
  Он в меню, на первом запуске, в первом кадре до запуска программы
  и в значках установленной программы (новые значки установленная
  программа возьмёт, когда браузер сам перечитает её описание).
- Бумага счёта и акта — белая в любой теме, как прежде.

Формат данных и налоговые правила те же.

## 0.0.271 — 2026-12-12

В программе и на сайте ничего не изменилось. Вокруг них — сведение роликов
для Instagram и TikTok: голос автора, сцены по фразам, текст поверх
в безопасной зоне лент и знак Kvartik в конце; готовые ролики лежат у автора
и на сайт не идут.

Формат данных и налоговые правила не менялись.

## 0.0.270 — 2026-12-12

В программе и на сайте ничего не изменилось. Вокруг них — запись экрана
двух роликов для Instagram и TikTok, ИП и бухгалтерам, на русском
и армянском: клипы по сценам на выдуманных данных лежат у автора и на сайт
не идут.

Формат данных и налоговые правила не менялись.

## 0.0.269 — 2026-12-11

### Исправлено
- Руководство «Как выписать расчётный документ» на сайте, шаг 7 «Если
  ошиблись», на трёх языках. При ошибке только в черновике системы КГД
  (ՊԵԿ) оно велело снять отметку в Kvartik и отметить новую серию и номер,
  но у черновика их нет. Теперь случаев два: ошибка в черновике — поправьте
  его до выписки, а в Kvartik ничего не меняйте; ошибка только
  в выписанном документе системы, а документ Kvartik верный, — отмените
  документ в системе, выпишите новый тем же файлом, а в Kvartik снимите
  отметку и отметьте новую серию и номер.

В программе ничего не изменилось; формат данных и налоговые правила не
менялись.

## 0.0.268 — 2026-12-11

### Добавлено
- Руководство «Как выписать расчётный документ за услугу в системе КГД
  (ՊԵԿ)» на сайте, на трёх языках (`/settlement-document/`,
  `/ru/settlement-document/`, `/en/settlement-document/`): кто, кому и когда
  выписывает «հաշիվ վավերագիր» — сам ИП, электронно, в день окончания
  услуги или её этапа, а при ККМ и услугах населению можно чек; где в
  Kvartik файл для системы и куда он ложится; вход, загрузка файла
  черновиком, проверка, подпись и выписка; отметка серии и номера
  в Kvartik; что делать, если ошиблись (отмена и 15 дней покупателю, а если
  ошибка и в документе Kvartik — аннулировать его и выпустить исправленный,
  иначе доход и налог останутся прежними); почему файла может не быть и что
  тогда; и если документы выписывает бухгалтер. У каждого правила — статья НК или
  пункт постановления 1257-Ն ссылкой и день сверки. Первый участник беты не
  понял, как выписать этот документ: за него это делал бухгалтер. Снимков
  самой системы КГД (ՊԵԿ) пока нет — их добавим после первой настоящей
  загрузки файла, тогда же сверим названия кнопок; экран Kvartik на
  странице — на demo-данных.
- В программе в карточке документа, в блоке «Расчётный документ в системе
  ՊԵԿ», под файлом для системы и под словами, почему его нет, — ссылка «Как
  выписать расчётный документ» на это руководство на языке окна.

Формат данных и налоговые правила не менялись.

## 0.0.267 — 2026-12-11

### Изменено
- Совет об уплате — «платите хотя бы за рабочий день до срока и днём, до
  17:00» вместо «хотя бы за день до срока»: под списком сроков, в событиях
  личного и общего календаря, в руководствах подачи и уплаты и в ответе
  сверху руководства уплаты. Налог считается уплаченным в день, когда деньги
  поступили на единый счёт (НК, ст. 18, ч. 4), а перевод вечером, в выходной
  или праздник банк проводит в следующий рабочий день, и кабинет КГД (ՊԵԿ)
  пишет, что платежи после 17:00 покажет в следующий рабочий день: «за день»
  в пятницу вечером — это уже понедельник.

### Исправлено
- Руководство уплаты, шаг Fastbank: счёт («Հաշվեհամար») приложение само не
  ставит — поле пустое, номер 900008000490 вписывают сами, а пометку
  «ՀՀ ԿԲ» приложение ставит после ввода. Страница говорила, что номер
  ставит приложение, и тот, кто ей поверил, ждал бы, что поле заполнится.
- Руководство уплаты, шаг 4 (картой в кабинете КГД (ՊԵԿ)): комиссия 0,17 % —
  сверху: при налоге 10 000 ֏ с карты спишут 10 017 ֏, на единый счёт
  уходит весь налог, а комиссию не возвращают. Раньше страница называла
  комиссию долей суммы, и не было ясно, хватит ли заплаченного на налог.
  Снимок поручения — новый, с суммой и посчитанной кабинетом комиссией.

Формат данных и налоговые правила не менялись.

## 0.0.266 — 2026-12-11

### Добавлено
- Руководство «Как уплатить налог с оборота» на сайте, на трёх языках
  (`/pay-turnover/`, `/ru/pay-turnover/`, `/en/pay-turnover/`): куда платить —
  единый счёт налогоплательщика 900008000490 с ИНН (ՀՎՀՀ) своего ИП в поле
  для ИНН, а не в назначении; когда — налог считается уплаченным в день,
  когда деньги поступили на единый счёт (НК, ст. 18, ч. 4), поэтому хотя бы
  за день до срока; и как — картой в кабинете КГД (ՊԵԿ) и переводом в бюджет
  из приложения Fastbank, по шагам и со снимками 11.12.2026, а что другие
  налоговые долги гасятся раньше (ст. 325) — одной фразой. Первый участник
  беты прочёл руководство подачи и не понял, как заплатить: это за него
  делал бухгалтер. Шаги других банков — только по снимкам их настоящих
  приложений, когда они будут.
- В программе на экране налога, в шаге «Уплата налога» и под итогом
  закрытого квартала, пока уплата не отмечена, — ссылка «Как уплатить налог
  с оборота» на это руководство на языке окна; в руководстве подачи под
  шагом «Уплата налога» — тоже.

Формат данных и налоговые правила не менялись.

## 0.0.265 — 2026-12-10

Для ИП в программе ничего не изменилось: эта версия — задача 148, этап
5в, — учит экран зарплаты числам месячного расчёта полями формы ՊԵԿ,
а людям зарплата по-прежнему не видна: экран открыт только тестам
программы (решение человека 2026-12-08).

### Добавлено (людям пока не видно)

- На экране «Зарплата» — «Числа для расчёта»: месяц полями месячного
  расчёта агента по приказу ՊԵԿ N 300-Ն (приложение 1) с номерами граф.
  Раздел I — строка на каждого работника, работавшего в месяце, и без
  внесённой зарплаты тоже, как требует порядок заполнения: зарплату (1.6)
  и подоходный налог (1.13) вписывает человек, и у них «скопировать»
  цифрами; соцплатёж (1.14), гербовый сбор (1.14.1), а с декабря 2026 года
  и взнос медстраховки (1.14.2, программа его не считает) система ՊԵԿ
  заполняет сама — здесь они, чтобы сверить; отработанных часов (1.15)
  и свободных рабочих мест (1.20) программа не знает и так и говорит.
  Иностранцы без вида на жительство — одной строкой раздела II с кодом 115
  (НК, ст. 156, ч. 1): сумма дохода, ставка, число получателей и налог,
  удержанный с каждого, — и суммы строки только когда зарплата внесена
  у всех таких, кто работал. Сводные данные раздела III — только когда
  зарплата внесена у всех, кто работал, и у каждого сказано, как он платит
  соцплатёж: неполная сумма выглядела бы расчётом. Под числами сказано,
  что с пособиями, договорами подряда и другими доходами работника
  подоходный налог и сводные данные считаются и с ними, а числа программы —
  только с зарплаты.
- Срок месячного расчёта с декабря 2026 года называется новым официальным
  названием формы — «…подоходного налога, соцплатежа и других обязательных
  платежей»: приказ ՊԵԿ N 727-Ն от 03.12.2026 (в силе с 10.12.2026, на
  отношения после 1 декабря 2026 года) добавил в форму взнос медстраховки
  работника.

Налоговые правила — версия 2026.16: новая запись — номера граф месячного
расчёта агента в двух редакциях формы: январь–ноябрь 2026 года (приказ
N 300-Ն с правкой N 1436-Ն) и с декабря 2026 года (с правкой N 727-Ն —
графы взноса медстраховки); ставки, пороги и сроки те же. Над кварталами,
закрытыми раньше, программа пишет «по прежним правилам» — их числа не
изменились. Формат данных тот же (32).

## 0.0.264 — 2026-12-09

Для ИП в программе ничего не изменилось: эта версия — задача 148, этап
5б, — учит окно зарплате работников, а людям её по-прежнему не видно:
экран открыт только тестам программы, пока ՊԵԿ не ответит о взносе
медстраховки работника и не выйдет новая редакция политики
конфиденциальности (решение человека 2026-12-08).

### Добавлено (людям пока не видно)

- Экран «Зарплата» внутри раздела налога — у ИП и у ООО: работники (имя,
  дни приёма и увольнения, как работник платит соцплатёж), зарплата за
  месяц и удержания с неё — подоходный налог, соцплатёж и гербовый сбор,
  а взнос медстраховки «не посчитан», и «на руки» так и названо — без него.
  У дня приёма — что до первого дня работы подают заявку о регистрации
  работника (НК, ст. 156, ч. 2), у поля зарплаты — «по отработанному
  времени, не ниже минимума (ТК, ст. 179, 187)» (решение человека
  2026-12-08), а под экраном — что отказа работника от предела базы
  соцплатежа программа не знает (ՀՕ-244-Ն, ст. 6, ч. 11). Убрать зарплату
  месяца и вернуть убранного работника — своими кнопками; выгрузка года —
  листом XLSX для бухгалтера.
- Срок месячного расчёта по зарплате — на экране сроков с удержанным за
  месяц, в напоминании на главном, в личном календаре с суммой и в сводке
  конторы, когда в базе есть работники.
- У вопроса о взаимосвязанных лицах ООО, когда связь кончилась, а выбран
  ответ «да» с новым днём, — слова, что ответ откроет годы, которые прежняя
  связь закрывала (решение человека 2026-12-09, п. 3).

### Изменено

- Слова профиля ООО о бухучёте: второе предложение говорит, что зарплату
  работников и директора программа считает на экране «Зарплата», а взнос
  медстраховки, отпуска, больничные и расчёт при увольнении — у бухгалтера
  (решение человека 2026-12-09, п. 5); экран годовых платежей ООО говорит
  то же, а не «пока не считает» — два экрана противоречили бы друг другу.
Формат данных тот же (32), налоговые правила те же (2026.15).

## 0.0.263 — 2026-12-09

Для ИП в программе почти ничего не изменилось: эта версия — задача 148, этап
5а, — учит окно ООО, а людям ООО по-прежнему не видно: выбрать его форму
у нового профиля можно только в тестах программы, и сайт о нём молчит.

### Изменено

- Карточка на главном экране без профиля говорит «Заполните профиль», без
  «ИП»: те же слова годятся и форме, которой люди пока не видят.
- Срок месячного расчёта по зарплате (людям пока не виден) назван, как
  форма в приказе ՊԵԿ N 300-Ն: «Ежемесячный расчёт подоходного налога,
  соцплатежа и гербового сбора» — гербовый сбор в нём с 2026 года (приказ
  N 1436-Ն, п. 3; сверено по тексту arlis 2026-12-09; решение человека
  2026-12-08: как форма называется в системе ՊԵԿ, иначе — официальным
  названием).

### Добавлено (не видно людям до этапа 6)

- Профиль ООО в окне: форма выбирается только у нового профиля, и сменить её
  потом нельзя; название — без «ООО» и кавычек (вписанную форму окно
  называет и не сохраняет: иначе она встала бы дважды); директор
  обязателен — имя на трёх языках, должность заранее «Տնօրեն / Директор /
  Director» (решение человека 2026-12-08); вместо года рождения, пенсии
  и проживания — «Об организации»: день госрегистрации, заявление новой
  организации, остановки и взаимосвязанные лица (НК, ст. 30, ч. 1) —
  «нет», «есть с такого-то дня» или «были, связь кончилась» с днём конца.
  В итоге профиля — имя с формой, директор и слова о бухучёте: книги мало,
  учёт организации ведёт бухгалтер (закон ՀՕ-282-Ն), зарплату Kvartik пока
  не считает.
- Связь, которая кончилась: год её появления — без налога с оборота до
  конца, хоть она и кончилась в нём же (НК, ст. 255, ч. 1, п. 3); год, на
  1 января которого она есть, — без него целиком (ст. 254, ч. 3, п. 5);
  с первого года без неё — снова налог с оборота, а экран налога говорит,
  что только при заявлении до 20 февраля (ст. 254, ч. 1, п. 1); уход по
  такой связи экран называет днями её начала и конца. Это прочтение
  программы — решает человек.
- Слова ООО там, где у ИП «ИП»: квартал до госрегистрации, заявление новой
  организации и срок его, квартал, в котором ООО не было на налоге
  с оборота, файл для системы ՊԵԿ, перечень сроков и правила под экраном
  годовых платежей.
- Профиль сохранили в другой вкладке с другой формой, пока форма была
  открыта, — окно говорит это словами, а не «браузер ответил ошибкой».

Формат данных 32 — тот единственный подъём, который обещали версии 30 и 31:
он называет директора в реквизитах документа ООО и записи работника
и зарплаты, а у ответа о взаимосвязанных лицах — вариант «связь кончилась»
с днями начала и конца. Резервную копию этой версии прежние не откроют
и скажут почему; прежние копии открываются, как раньше. Налоговые правила
те же (2026.15).

## 0.0.262 — 2026-12-08

В программе для ИП ничего не изменилось: эта версия учит зарплату работника
— задача 148, этап 4 (задача 131; первый случай — директор ООО, тот же
расчёт годится ИП с работником), — и делает решения человека 2026-12-08 по
этапу 3. Ни ООО, ни зарплаты в окне по-прежнему нет, и сайт о них молчит.

- Зарплата работника: работник — только имя, дни приёма и увольнения и как
  он платит соцплатёж; зарплата — начисленное за месяц. С неё программа
  считает подоходный налог 20 % (НК, ст. 150, ч. 1), соцплатёж 5 % или
  10 % минус 25 000 ֏ с зарплаты больше 500 000 ֏, у вступившего по
  заявлению — 5 %, а со части сверх 15 минимальных зарплат — ничего (закон
  ՀՕ-244-Ն, ст. 6), гербовый сбор 1 000 или 15 000 ֏ (ՀՕ-245-Ն, ст. 12);
  у иностранца без права проживания — ни соцплатежа, ни сбора. Срок
  месячного расчёта и уплаты — до 20-го следующего месяца (НК, ст. 156,
  ч. 1; ст. 158, ч. 1). Медстраховку работника программа пока не считает:
  в 2026 году она — только с зарплаты от 200 001 ֏, а с 2027 года закон
  прямо не говорит, удерживается ли она из зарплаты, — поэтому сумму «на
  руки» программа пока не называет, а без медстраховки — называет так.
- Срок годового расчёта налога на прибыль ООО за год, в котором оно ушло
  с налога с оборота посреди года, говорит не «на всякий случай», а «С
  {день} ООО — плательщик налога на прибыль: расчёт за этот год подают»
  (решение человека 2026-12-08); год целиком на общем режиме — без срока.
- Армянские слова об уходе ООО с налога с оборота по связанности — словами
  закона: «համարվում է փոխկապակցված».

Налоговые правила — версия 2026.15: новые записи «подоходный налог с
зарплаты — 20 %, расчёт и уплата до 20-го следующего месяца» (НК, ст. 150,
ч. 1; ст. 156, ч. 1; ст. 158, ч. 1; с 2023 года), «соцплатёж работника»
(ՀՕ-244-Ն, ст. 5–7; с 2026 года), «минимальная зарплата 75 000 ֏»
(ՀՕ-66-Ն, ст. 1; с 2023 года) и «гербовый сбор с зарплаты» (ՀՕ-245-Ն,
ст. 12, ч. 1, п. 1; с 2026 года), сверено по тексту arlis 2026-12-08. У ИП
ставки, порог и сроки те же; над кварталами, закрытыми раньше, — «по
прежним правилам». Формат данных не менялся (31): записи работника
и зарплаты у людей появиться не могут — окно их не заводит, — и номер
формата поднимет этап, который даст их завести.

## 0.0.261 — 2026-12-08

В программе для ИП ничего не изменилось: эта версия учит документы ООО
(ՍՊԸ) на налоге с оборота — задача 148, этап 3 (решение человека
2026-12-07: ООО — по этапам, одна сессия — один этап), — и делает решения
человека 2026-12-08 по этапу 2. Выбрать ООО в окне по-прежнему нельзя, и
сайт о нём молчит до запуска.

- Счёт и акт ООО: исполнитель и получатель платежа — название с формой
  («Օրինակ» ՍՊԸ, ООО «Пример», “Example” LLC), как его пишет ՊԵԿ; в акте под
  линией подписи исполнителя — директор должностью и именем на языке
  документа (закон ՀՕ-252, ст. 43, ч. 3: он действует от имени общества без
  доверенности), а места для печати нет — её не требует закон. Реквизиты на
  день выпуска хранят и директора: смена директора выпущенный акт не меняет.
- Файл для системы ՊԵԿ (XML) у ООО — только пока оно на налоге с оборота:
  с дня, когда у него взаимосвязанные лица (НК, ст. 30, ч. 1; ст. 254, ч. 3,
  п. 5), вида сделки «Հարկման հատուկ համակարգ» у него нет, и файла тоже;
  без ответа о взаимосвязанных лицах — не файл, а просьба ответить
  в профиле.
- Срок годового расчёта налога на прибыль ООО за год на налоге с оборота —
  20 апреля следующего года (НК, ст. 134, ч. 1) — на экране сроков,
  в напоминании и в личном календаре, со строкой «Срок — на всякий случай:
  закон прямо не говорит, подаёт ли этот расчёт ООО на налоге с оборота…»
  (решение человека 2026-12-08), а экран годовых платежей в такой год
  говорит, что срок — на экране «Сроки». У ИП этого срока нет, и у ООО за
  год целиком на общем режиме — тоже: налоги такого года считает бухгалтер.
- Слова об уходе ООО с налога с оборота по связанности называют все четыре
  статьи и заявление: плательщик налога с оборота подаёт его до 20-го дня
  после дня связи, с основанием и днём (ст. 255, ч. 2); «в следующие годы» —
  пока связь есть, а день в словах и в следующие годы — день связи из
  профиля, а не 1 января. По-английски — «considered related to other organizations
  or persons», как в английском тексте НК.

Налоговые правила — версия 2026.14: новая запись «годовой расчёт налога на
прибыль — до 20 апреля следующего года» (НК, ст. 134, ч. 1; сверено по
тексту arlis 2026-12-08; с 2025 года). Ставки, порог и сроки ИП те же; над
кварталами, закрытыми раньше, программа пишет «Квартал закрыт по прежним
правилам (2026.13)» — их числа не меняются. День последней сверки правил
в «О программе» и на страницах kvartik.com — 08.12.2026. Формат данных не менялся (31):
документы ИП записываются байт в байт, как раньше, а директор в реквизитах
документа бывает только у ООО — номер формата поднимет этап, который даст
завести ООО в окне.

## 0.0.260 — 2026-12-08

### Изменено

- Программа на первом заходе готова к работе быстрее — 2,62 с вместо 2,94
  на замере по образцу Lighthouse (медленный мобильный интернет, телефон
  среднего уровня), а шрифты приходят на 0,3 с раньше: главная часть
  программы, которую скачивает каждый новый человек, стала на 57 КБ
  меньше (почти на четверть; задача 161). Окно «Что нового», слова о новой
  версии и раздел «Установка» загружаются отдельной частью, а клиентов,
  счета и акты и список «Ждут оплаты» читает часть книги — та, что и так
  загружается, когда в программе есть данные, ради карточки налога.
  В пустой программе она не нужна вовсе. Без интернета всё это приходит из
  сохранённой программы, а на экранах всё как было; раздел «Установка» на
  главном встаёт, когда закрыт экран первого запуска, — до того его не
  видно.

Формат данных не менялся: копии этой версии и прежних открываются, как
раньше. Налоговые правила те же.

## 0.0.259 — 2026-12-08

В программе для ИП ничего не изменилось: эта версия учит расчёт ООО (ՍՊԸ)
на налоге с оборота — задача 148, этап 2 (налоги и сроки; решение человека
2026-12-07: ООО — по этапам, одна сессия — один этап). Выбрать ООО в окне
по-прежнему нельзя, и сайт о нём молчит до запуска.

- У ООО нет годовых платежей «за себя»: налог на прибыль твёрдой суммой за
  месяц, соцплатёж, гербовый сбор и взнос медстраховки платит за себя только
  ИП (НК, ст. 125, ч. 3; закон ՀՕ-245-Ն, ст. 11, ч. 1). Карточки годовых
  платежей у ООО нет, экран это говорит, а сроков годовых платежей,
  медстраховки и декларации у него нет.
- Налог квартала, сроки кварталов, числа для расчёта и заявление о налоге
  с оборота — те же, что у ИП: новая организация подаёт заявление до 20-го
  дня после госрегистрации (НК, ст. 254, ч. 1, п. 2), а за полный квартал
  внутри остановки расчёт не подают (ст. 53, ч. 8).
- Взаимосвязанные лица ООО (ст. 30, ч. 1): ответ в профиле «есть с такого-то
  дня» — с этого дня до конца года налог с оборота и микропредпринимательство
  ему закрыты, а в следующие годы закрыты вовсе (ст. 254, ч. 3, п. 5;
  ст. 255, ч. 1, п. 3; ст. 267, ч. 5, п. 6), и налоги считает бухгалтер;
  кварталы до этого дня считаются, как раньше. Без ответа квартал ООО неполон
  и не закрывается.
- Квартал целиком вне налога с оборота — у ИП, чей оборот прошлого года больше
  порога, — карточка налога на главном показывает без суммы, а не «0 ֏
  к уплате»: этот налог считает бухгалтер.
- На странице о налоге с оборота kvartik.com день сверки условия о доле
  в фирме — 08.12.2026: статьи 30, 254 и 267 НК сверены по тексту заново.

Формат данных 31: у профиля — ответ ООО о взаимосвязанных лицах (нет или
есть с такого-то дня). Профили
прежних версий читаются без ответа. Копию этой версии прежние не откроют
и скажут почему; прежние копии открываются. Налоговые правила не менялись:
годовой расчёт налога на прибыль ООО (до 20 апреля, НК, ст. 134, ч. 1)
в сроки не добавлен — подаёт ли его ООО на налоге с оборота, закон прямо не
говорит, и это решает человек.

## 0.0.258 — 2026-12-08

В программе ничего заметного не изменилось: эта версия готовит данные к ООО
(ՍՊԸ) на налоге с оборота рядом с ИП в одной программе — задача 148, этап 1
(решение человека 2026-12-07: ООО — по этапам, одна сессия — один этап).
Выбрать ООО в окне пока нельзя, и сайт о нём молчит до запуска — последнего
этапа; каждая версия до него выкладывается, как обычно.

Формат данных 30: у профиля — правовая форма (ИП или ООО) и директор ООО,
который подписывает документы. Профили прежних версий — ИП, как были. Копию
этой версии прежние не откроют и скажут почему; прежние копии открываются.
Налоговые правила не менялись.

## 0.0.257 — 2026-12-07

### Добавлено

- На странице «Налог с оборота — ставки и сроки» и в трёх руководствах
  (сроки ИП на год, медстраховка ИП, как подать расчёт самому) на трёх
  языках сразу под ответом сверху — строка «Подготовил Эрик Чолахян, автор
  Kvartik» ссылкой на блок «Кто делает Kvartik» главной своего языка, а в
  описании каждой из этих страниц для поисковиков — то же имя автором.
  Причина: Яндекс Вебмастер советует показывать, кто готовит страницу, — такие
  страницы чаще попадают в поиск и в ответы ИИ, а у этих двенадцати страниц
  были закон и день сверки у каждого числа, но не было автора (решение
  человека 2026-12-07). Оговорка о расчёте осталась в подвале каждой из них.

### Изменено

- Оговорка в подвале страницы для бухгалтеров больше не советует сверить
  числа с бухгалтером: эту страницу читает сам бухгалтер. Осталось «это
  помощь в расчёте, а не налоговая консультация» (решение человека
  2026-12-07). На остальных страницах сайта оговорка прежняя.

В программе ничего не изменилось. Формат данных тот же (29), налоговые
правила те же.

---

## 0.0.256 — 2026-12-07

### Добавлено

- На главной kvartik.com на трёх языках, сразу под первым экраном, —
  «Месяц Kvartik бесплатно»: все функции программы на 30 дней пробным ключом
  на ИНН (ՀՎՀՀ) своего ИП, а первые 3 документа каждый ИП может выписать и без ключа,
  как получить — и
  кнопка «Получить месяц бесплатно», которая открывает письмо продавцу с той
  же темой и строками, что в программе, строкой «Откуда вы узнали о Kvartik:»
  и словами согласия с условиями. Рядом — «Бухгалтерам — месяц «Pro»
  бесплатно» со ссылкой на их страницу. Причина: до оплаты картой реклама
  (рилс в Instagram и пост в LinkedIn) ведёт на бесплатный месяц, отдельно
  ИП и бухгалтерам, — а пробного ключа на главной почти не было видно
  (решение человека 2026-12-07).
- Страница для бухгалтеров на трёх языках (kvartik.com/accountants/,
  /ru/accountants/, /en/accountants/): что даёт ключ «Pro» — 10 ИП в одной
  программе, у каждого свои данные; сводка по всем ИП; числа для расчёта
  и выгрузка XLSX и CSV; одна резервная копия на всех ИП, — месяц «Pro» бесплатно
  (пробный ключ на 30 дней и 10 ИП; ИНН можно и не называть) с письмом
  продавцу — ИНН, если есть, сколько ИП вы ведёте и откуда узнали, —
  и карточка «Pro» с ценой и «Купить». На неё ведут карточка главной
  и ссылка «Для бухгалтеров» в подвале каждой страницы.
- В руководстве «Как подать расчёт самому» — строка «Нет Kvartik? Первый
  месяц — бесплатно: как получить пробный ключ» со ссылкой на этот блок
  главной.

Обещано только то, что в условиях лицензии (п. 3): пробный ключ присылает
продавец в течение рабочего дня, в выходные и праздники — позже, один раз на
ИНН. В программе ничего не изменилось. Формат данных тот же (29), налоговые
правила те же.

---

## 0.0.255 — 2026-12-07

### Изменено

- Описания страниц kvartik.com для поисковиков (их Google, Bing и Яндекс
  показывают под заголовком в выдаче) стали короче, на трёх языках: не
  длиннее 160 знаков. Причина: Bing Webmaster Tools 2026-12-07 назвал описание
  главной ошибкой («слишком длинное», 174 знака), а у большинства страниц они
  были 175–327 знаков, и поисковики обрезали их на полуслове. Короче стали
  описания главной (армянское и английское), страницы о налоге, руководств
  «Сроки ИП на год», «Медстраховка ИП» и «Как подать расчёт самому» и страницы
  «Купить» (армянское и английское); слова описаний страницы о налоге
  и руководств утвердил человек 2026-12-07 (в армянских — с его правками).
  У страницы «Отзывы и предложения» теперь своё короткое описание, а абзац на
  самой странице прежний. Условия лицензии и политика конфиденциальности
  описания по-прежнему не имеют — его заменяет сам текст.

В программе ничего не изменилось. Формат данных тот же (29), налоговые правила
те же.

---

## 0.0.254 — 2026-12-07

### Изменено

- В руководстве «Как подать расчёт самому», в шаге 5 «Поля формы», у частей
  кода деятельности — перевод в скобках: по-русски բաժին (раздел), հատված
  (подраздел, две ячейки), խումբ (группа), դաս (класс), ենթադաս (подкласс),
  по-английски — уровни классификатора section, division, group, class,
  subclass, а по-армянски — что у «հատված» в форме две ячейки. Причина: слова
  формы армянские, и без перевода было непонятно, какую цифру кода куда
  вписать, — а две цифры подраздела (62 у кода 62.01.0) идут в две ячейки.
  Правка человека 2026-12-07.
- Остальное в руководстве — как было, по решению человека 2026-12-07: подпись
  Mobile ID на странице остаётся; слова программы «днём уплаты считается день
  зачисления» не меняются; выгрузки расчёта файлом XML для значка
  «Հաշվետվության XML ֆայլի բեռնում» нет и не будет до первой настоящей подачи
  за IV квартал 2026 года (до 20.01.2027) — тогда станет видно, какой файл он
  принимает.

В программе ничего не изменилось. Формат данных тот же (29), налоговые правила
те же.

---

## 0.0.253 — 2026-12-07

### Добавлено

- На сайте — руководство «Как подать расчёт налога с оборота самому» на трёх
  языках (`kvartik.com/file-turnover/`, `/ru/file-turnover/`,
  `/en/file-turnover/`): что нужно заранее — вход в file-online и электронная
  подпись, — где в Kvartik числа для формы, как в кабинете ՊԵԿ открыть форму
  286 и почему сначала выбирают период (смена периода стирает введённое),
  с какими строками справки «Նախալրացման տեղեկատվություն» сверить доход, куда
  вписать доход и код деятельности, подача и уплата налога и что отправить
  бухгалтеру. Шаги — по снимкам кабинета на 07.12.2026 с нумерованными
  метками, а личные данные на снимках закрыты; числа примера на снимках
  кабинета и программы одни — 1 500 000 ֏ дохода и 15 000 ֏ налога по строке
  19. У каждого правила — статья закона и день сверки (Налоговый кодекс,
  ст. 4, 53, 259, 261, 262, 325; приказ 299-Ն). Причина: расчёт за большинство
  ИП-релокантов подаёт бухгалтер, а тех, кто хочет подавать сам, пугает
  кабинет, — страница ведёт по нему шаг за шагом к сроку за IV квартал
  (20.01.2027); она же — страница для рекламы. Времени подачи она не
  называет: его ещё не замерили на настоящей подаче.
- Ссылка «Как подать расчёт самому» — на экране «Числа для расчёта» и в шаге
  «Подача расчёта» карточки «Как закрыть квартал» (страница языка окна,
  новой вкладкой), на лендинге — в карточке о налоге, на странице о налоге —
  под сроками, и в подвале каждой страницы сайта.

Формат данных тот же (29), налоговые правила те же.

---

## 0.0.252 — 2026-12-06

В программе ничего не изменилось: проверки перед выкладкой больше не краснеют
на копии кода, которую git на Windows вынимает с концами строк Windows
(`\r\n`; так по умолчанию у Git for Windows). Шесть тестов, сверяющих функцию
сайта с ядром и страницей заказа, искали в её тексте концы строк `\n` и на
такой копии падали без причины в коде — так было во временной копии
2026-12-05; в CI и в основной рабочей копии концы строк `\n`, и там всё было
зелёным. Теперь тесты читают функцию сайта с любыми концами строк. Формат
данных тот же (29), налоговые правила те же.

## 0.0.251 — 2026-12-05

В программе ничего не изменилось: проверка собранного сайта, которую сборка
гоняет в браузере перед каждой выкладкой, перестала иногда краснеть без
причины в сайте. Четыре раза с 16 ноября она ловила в консоли английской
страницы сайта ошибку «ViewTransition opt-in disabled» сразу после перехода
на неё с русской, а повтор прогона ошибку уводил. Причина — в сервере
проверки: стили сайта он отдавал без долгого кэша, браузер качал их заново
на каждой странице, и Chrome иногда решал, принять ли плавный переход между
страницами языков, раньше, чем они приходили. На kvartik.com стили лежат
в кэше браузера год и берутся оттуда — теперь и сервер проверки отдаёт их
так же. Формат данных тот же (29), налоговые правила те же.

## 0.0.250 — 2026-12-05

### Исправлено
- На страницах сайта рамка фокуса с клавиатуры у кнопок и раскрывающихся
  «Вопросов» теперь та же, что у ссылок и полей, — терракотовая и заметная
  на любом фоне. Прежде её рисовал сам браузер своим цветом: на компьютере
  автора то почти чёрной, то золотой, едва заметной на кремовом фоне и на
  терракотовой кнопке. Так было у «Вопросов» на «Купить» (с 0.0.123) и на
  главной (с 0.0.220), у строки меню, листаемой вбок на телефоне, и у кнопок
  оплаты картой — «ИНН верный — к оплате», «Исправить ИНН», «Скопировать
  ключ». Найдено живым прогоном оплаты картой на адресе проверки; на
  kvartik.com оплата картой пока не включена.

В программе ничего не изменилось.

## 0.0.249 — 2026-12-05

### Добавлено
- Калькулятор на сайте: у видов деятельности, которым может быть открыто
  микропредпринимательство, сравнение того же года на нём сразу под
  условиями режима говорит теперь и о доле — «Есть доля 20 % и больше
  в фирме? Тогда и микропредпринимательство вам закрыто — сверьте
  с бухгалтером» (НК, ст. 267, ч. 5, п. 6). Сравнение говорит «налогов
  с деятельности нет», а условия под ним — порог и закрытые виды
  деятельности — без доли читались достаточными.
- Страница сайта «Налог с оборота — ставки и сроки»: строка над разделами
  говорит, что числа страницы — из файла правил, по которому считает
  Kvartik, а 20 % в ответе сверху — не запись файла правил, а слова по
  тексту закона. Теперь та же строка это и говорит: условие о доле взято из
  текста НК (ст. 30, ч. 1; ст. 254, ч. 3, п. 5; ст. 267, ч. 5, п. 6)
  и сверено с ним 05.12.2026. На страницах «Сроки ИП» и «Медстраховка ИП»
  о доле не говорится — нет и этих слов.

### Изменено
- В самой программе ничего не изменилось. Формат данных тот же (29),
  налоговые правила те же.

## 0.0.248 — 2026-12-05

### Добавлено
- Доля 20 % и больше в фирме закрывает и микропредпринимательство (НК,
  ст. 267, ч. 5, п. 6; сверено по тексту закона 2026-12-05), а в году
  микропредпринимательства программа об этом молчала: слова 0.0.247 — только
  о налоге с оборота, и в форме профиля они стоят над годами
  микропредпринимательства, так что человек с долей мог прочесть годы
  выходом. Теперь у годов микропредпринимательства в форме профиля и на
  экране налога квартала такого года: «Есть доля 20 % и больше в фирме?
  Тогда и микропредпринимательство вам закрыто — сверьте с бухгалтером».
  После ухода с режима этих слов нет, как нет там и слов о налоге с оборота.
  Исключение (связанная фирма подала заявление о прекращении деятельности
  и не работает) программа не называет — это решает бухгалтер.
- Страница сайта «Налог с оборота — ставки и сроки»: ответ сверху сразу после
  условий (оборот и деятельность) говорит и о доле — «Есть доля 20 % и больше
  в фирме? Тогда налог с оборота вам закрыт (ст. 30, ч. 1 и ст. 254, ч. 3,
  п. 5 НК) — сверьте с бухгалтером». Без этого условия читались
  достаточными, а этот абзац цитируют поисковики и ИИ-ответы.

### Изменено
- По-английски о доле в фирме — «Then you can't be a turnover tax payer»
  вместо «Then turnover tax is closed to you», в программе и на сайте.
- «Кому подходит» на сайте называет дизайнеров и переводчиков вместо
  консультантов: консультациям по управлению (код 70) налог с оборота закрыт
  с 01.07.2025 (НК, ст. 254, ч. 3, п. 3.1).
- Формат данных тот же (29), налоговые правила те же.

## 0.0.247 — 2026-12-05

### Добавлено
- Доля 20 % и больше в фирме — резиденте Армении — закрывает ИП налог с оборота при
  любом обороте (НК, ст. 30, ч. 1, п. 1; ст. 254, ч. 3, п. 5;
  сверено по тексту закона 2026-12-05), а программа об этом молчала. Теперь
  форма профиля (группа «Режим налогообложения»), экран налога у квартала на
  налоге с оборота и страница сайта («Кому подходит») говорят: «Есть доля
  20 % и больше в фирме? Тогда налог с оборота вам закрыт —
  сверьте с бухгалтером». О доле программа не спрашивает и налог не
  пересчитывает: это слова, а не правило расчёта, — чья доля, резидентна
  ли фирма и не исключение ли это (связанная фирма подала заявление
  о прекращении деятельности и не работает), решает бухгалтер.
- Формат данных тот же (29), налоговые правила те же.

## 0.0.246 — 2026-12-05

### Изменено
- Выгрузка для бухгалтера: на листе «Закрытые кварталы» файла XLSX — новый
  последний столбец «Сверка отметки уплаты». Если уплату налога отметили,
  а квартал потом открыли снова и закрыли с налогом больше, там сказано, что
  отметка сделана до повторного закрытия и уплата разницы не отмечена; день
  отметки остаётся в своём столбце датой. Раньше рядом с бо́льшим налогом
  стоял только день, и бухгалтер, который видит файл, а не окно, прочёл бы
  квартал оплаченным. Разницу числом программа не называет: сколько
  заплачено, она не знает — в отметке суммы нет.
- Личный календарь сроков: событие такого квартала сразу после суммы
  говорит словами экрана налога, что налог отмечен оплаченным, а квартал
  закрыт снова с налогом больше, что сумма — весь налог и что, если
  заплачен только налог прежнего расчёта, нужно доплатить разницу, а потом
  отметить день уплаты ещё раз. Без этих слов можно было заплатить всю
  сумму поверх уже заплаченной.
- Формат данных тот же (29): копии этой версии открывают и прежние.

## 0.0.245 — 2026-12-04

### Изменено
- Ушедший с микропредпринимательства по порогу и подавший заявление о налоге
  с оборота в срок больше не переходит на налог с оборота, если в этом году
  до дня ухода был доход по коду, закрывающему его (НК, ст. 254, ч. 3,
  п. 3.1, — код 69): с дня ухода налоги — к бухгалтеру, как при таком доходе
  в сам день ухода (0.0.244). Экраны налога и годовых платежей говорят это
  своими словами — с днём ухода и кодом, — а срока расчётов за кварталы
  и годовых платежей этого года нет. Так решил человек 2026-12-04: в 0.0.243
  программа читала обратное — что правила налога с оборота начинают
  действовать только с дня ухода.
- Прочтения 0.0.243 о переходе на налог с оборота после ухода с
  микропредпринимательства — весь день ухода в налоге, расходы до него не
  вычитаются, порог по обороту всего года, месяц ухода целиком, гербовый сбор
  по обороту всего года, срок отчёта об обороте — приняты человеком
  2026-12-04 и остаются как есть. Подсказка экрана налога о пороге теперь
  говорит: дальше действует порог налога с оборота — по обороту всего года,
  вместе с периодом микропредпринимательства.

### Исправлено
- Квартал перехода на налог с оборота называет пропуском доход без кода за
  весь период микропредпринимательства с начала года, а не только за свой
  квартал, когда среди кодов профиля есть закрывающий микропредпринимательство
  или налог с оборота: без кода не узнать, был ли переход, и такой квартал не
  закрывается, пока у дохода нет кода. Найдено по ходу задачи 151.

Формат данных тот же (29). Налоговые правила (файл правил) не менялись.

## 0.0.244 — 2026-12-04

### Исправлено
- ИП, у которого в самый день регистрации был доход по коду, закрывающему
  налог с оборота, больше не получает месяц налога на прибыль и соцплатежа
  и срок расчёта за квартал: этот день целиком вне налога с оборота, дня на
  нём у такого ИП не было, и год — к бухгалтеру, как у ушедшего первого числа
  месяца. Так же — у ушедшего с микропредпринимательства по заявлению, если
  в день перехода был доход по такому коду. Найдено ревью задачи 139.

Формат данных тот же (29). Налоговые правила не менялись.

## 0.0.243 — 2026-12-04

### Добавлено
- Заявление о микропредпринимательстве на год можно отметить «Подано»
  с днём подачи — на экране сроков, в строке этого срока; «Вернуть» снимает
  отметку. Раньше отметка года в профиле значила «подали или подадите»,
  и напоминание за неделю до 20 февраля получал и тот, кто уже подал. На
  главной напоминание о таком сроке теперь говорит: «Подали — отметьте день
  подачи на экране сроков».
- Ушедший с микропредпринимательства посреди года по порогу отмечает так же
  день заявления о налоге с оборота. Подано с дня ухода по 20-й день
  (с переносом с выходного; поданное раньше ухода закон не учитывает) —
  программа считает налог с оборота с этого дня до конца года (НК, ст. 254,
  ч. 1, п. 3 и 4): кварталы — с суммой, закрытием и числами для расчёта,
  сроки расчётов и отчёта об обороте за этот год, годовые платежи — налог
  на прибыль и соцплатёж с месяца ухода, гербовый сбор по обороту всего года.
  Раньше такой год целиком был «к бухгалтеру». Там, где закон прямо не говорит,
  программа считает по своему прочтению, и экраны налога и годовых платежей
  так и говорят, советуя сверить с бухгалтером: весь день ухода — уже налог
  с оборота, вместе со сделкой, на которой порог превышен; расходы до этого
  дня не вычитаются; дальше действует порог налога с оборота по обороту
  всего года. Пропуски периода микропредпринимательства — доход «Аренда,
  проценты, роялти» с начала года, доход без кода — квартал перехода
  называет, и с ними он не закрывается. День отмечен не в срок —
  раньше ухода или позже 20-го дня — экран налога говорит, что с дня ухода
  вы плательщик НДС и считать — с бухгалтером.
- Калькулятор на kvartik.com сравнивает с микропредпринимательством: у
  производства, общепита и прочих услуг, когда оборот прошлого и этого года
  не больше порога, под годовыми платежами — тот же год на
  микропредпринимательстве (налогов с деятельности нет, гербовый сбор и его
  срок), кому режим закрыт и до какого дня заявление. Торговле, IT и аренде
  режим закрыт законом, и сравнения у них нет.

### Изменено
- Перенос вычета из расчётов до года микропредпринимательства программа
  в следующие кварталы по-прежнему не берёт, но теперь говорит это на экране
  налога: прерывает ли год микропредпринимательства перенос, закон прямо не
  говорит, — сверьте с бухгалтером.
- О доходах «Аренда, проценты, роялти» в году микропредпринимательства экран
  налога теперь говорит и то, что закон прямо не отвечает, относятся ли сюда
  проценты по вкладу и какой день считать днём договора.

Формат данных 29: у профиля — дни подачи этих двух заявлений. Копию этой
версии прежние не откроют и скажут почему; прежние копии открываются.
Налоговые правила не менялись.

## 0.0.242 — 2026-12-04

### Исправлено
- На странице «Купить» после «Назад» со страницы банка кнопка «Оплатить
  картой» снова нажимается: браузер возвращал страницу из памяти такой,
  какой она ушла, — с выключенной кнопкой, — и заплатить можно было только
  после перезагрузки (с 0.0.236). Оплата картой на kvartik.com пока не
  включена — форму видно только на адресах проверки.

В программе ничего не изменилось.

## 0.0.241 — 2026-12-04

### Изменено
- Форма оплаты картой на странице «Купить» перед уходом на страницу банка
  переспрашивает ИНН (ՀՎՀՀ): показывает номер крупно — «Ключ будет выдан на
  этот ИНН», «Проверьте каждую цифру», — и заказ уходит, только когда
  нажато «ИНН верный — к оплате»; «Исправить ИНН» возвращает к полю. Ключ
  выдаётся на ИНН заказа, а выданный ключ не отозвать, поэтому опечатка
  не должна доходить до оплаты (решение 2026-12-04, задача 147). Оплата
  картой на kvartik.com пока не включена — форму видно только на адресах
  проверки.

В программе ничего не изменилось.

## 0.0.240 — 2026-12-04

### Изменено
- Отметка уплаты больше не покрывает квартал, который после неё открыли
  снова и закрыли с налогом больше: разницу никто не платил, а окно говорило,
  что ни один срок не пропущен (решение 2026-12-04, задача 149). Теперь на
  экране налога — «Налог отмечен оплаченным …, а квартал закрыт снова
  с налогом больше: заплатили разницу — отметьте день ещё раз», с полем дня,
  «Налог оплачен» и «Вернуть»; срок квартала снова не сделан — главная
  напоминает о нём, событие возвращается в личный календарь, итог не
  говорит «Ни один срок не пропущен», а экран сроков и сводка конторы пишут
  «Квартал закрыт снова: налог больше, чем при отметке уплаты». Отметка тем
  же днём покрывает квартал снова. С тем же налогом или меньшим всё как
  раньше, и «Открыть снова» с «Вернуть» после отметки её не снимают:
  возвращён тот же расчёт.

### Исправлено
- Квартал, закрытый до 0.0.239 — когда отметки уплаты в программе ещё не
  было, — больше не напоминает «Срок прошёл … отметьте уплату»: человек,
  скорее всего, заплатил в срок. На главной и на экране сроков — спокойное
  «Отметьте день уплаты» и почему отметки нет.

Формат данных не изменился (28): копии 0.0.239 и 0.0.240 открывают обе
версии. Налоговые правила не менялись.

## 0.0.239 — 2026-12-04

### Добавлено
- Уплату налога квартала теперь можно отметить: четвёртый шаг «Уплата налога»
  в карточке «Как закрыть квартал» и то же под итогом закрытого квартала —
  день уплаты (по умолчанию сегодня) и «Налог оплачен»; «Вернуть» снимает
  отметку. Заплатить можно и до подачи расчёта, поэтому шаг открыт и у ещё не
  закрытого квартала, а «Открыть снова» отметку не снимает. Уплаты программа
  сама не видит — это отметка человека, и окно так и говорит: «налог отмечен
  оплаченным»; под полем дня — что днём уплаты считается день, когда деньги
  пришли на единый счёт. Квартал с налогом 0 ֏ отметки не ждёт: платить
  нечего.
- Итог закрытого квартала говорит «Ни один срок не пропущен», когда и
  закрытие, и отмеченный день уплаты не позже последнего дня по закону;
  о штрафах и об уплате позже срока он по-прежнему не говорит ничего.
- В выгрузке для бухгалтера на листе «Закрытые кварталы» — столбец дня
  уплаты по отметке; нет отметки — ячейка пустая, а не «не оплачен».

### Изменено
- Закрытый квартал с налогом, у которого уплата не отмечена, больше не
  считается сделанным: о его сроке напоминает главная (за неделю и после
  срока, как о незакрытом), со словами «Заплатили — отметьте уплату на экране
  налога»; на экране сроков он — «Квартал закрыт: расчёт подан, уплата не
  отмечена», он остаётся в личном календаре — с суммой поданного расчёта,
  а не пересчётом по книге, — а в сводке ИП конторы — так же.
  Раньше «закрыт» значило «всё сделано», и о неоплаченном налоге окно
  молчало. Если на главной карточка квартала к уплате, а уплата уже
  отмечена, карточка говорит и это.
- Формат данных 28: новая запись — отметка уплаты квартала. Копию этой версии
  прежние не откроют и скажут почему; прежние копии открываются.

## 0.0.238 — 2026-12-03

В программе ничего не изменилось.

### Изменено
- У сайта появились базы заказов ключей: одна — для kvartik.com, другая — для
  адресов проверки, чтобы оплата тестовой картой не попадала в заказы сайта.
  Их схему и сверку зависших заказов по расписанию выкладывает теперь CI
  вместе с сайтом, после тех же проверок. Заказы на kvartik.com по-прежнему
  не принимаются: оплата картой включится к запуску. Формат данных не
  менялся.

## 0.0.237 — 2026-12-03

В программе ничего не изменилось.

### Исправлено
- 0.0.236 не дошла до сайта: проверка выкладки спрашивала, принимает ли сайт
  заказы, один раз сразу после первого ответа функции сайта, а свежая
  функция доходит до серверов Cloudflare не вся разом — вопрос попал туда,
  где её ещё не было, и выкладка остановилась. Теперь проверка ждёт её до
  трёх минут, как остальные. Всё, что описано у 0.0.236, выходит этой
  версией. Формат данных не менялся.

## 0.0.236 — 2026-12-03

В программе ничего не изменилось. Сайт готов продавать ключ картой целиком —
от формы до чека (задача 90, этап 2, третья из четырёх частей), но на
kvartik.com это включится только после проверки сайта банком: до тех пор
кнопка оплаты картой выключена, формы не видно, и ключи продаются переводом,
как прежде. На проверочных адресах сайта всё работает с тестовым шлюзом банка
и тестовой кассой VCR.

### Добавлено
- Форма заказа на странице «Купить»: ИНН (ՀՎՀՀ), на который выдаётся ключ,
  тариф, у «Pro» — число ИП с суммой за них, ключ, который вы продлеваете
  (новый начнётся со дня после его конца), и согласие с условиями лицензии.
  Что не так с заказом — словами под формой.
- Страница заказа после оплаты: банк возвращает сюда, ключ появляется сразу,
  с кнопкой «Скопировать», а ссылка на чек и его PDF — когда налоговая (ՊԵԿ)
  примет чек; до того страница так и говорит: «чек ждёт налоговую». Почты
  покупателя сайт не хранит, поэтому страница говорит, как вернуться
  к ключу: по её адресу, со страницы «Купить» в том же браузере — она
  помнит свои заказы, — или письмом продавцу с ИНН, днём оплаты, суммой
  и последними цифрами карты.
- Чек ՀԴՄ за оплату картой сервер выписывает сам, через VCR, — и тем, кто
  страницу заказа не открыл. За тестовую оплату чек бывает только на
  тестовой кассе VCR: такие чеки помечены «TEST» и в налоговую не уходят.
  Название и код услуги в чеке и ИНН покупателя — временные, до ответа ՊԵԿ
  на запрос продавца. Проверено на тестовой кассе VCR.
- Сервер принимает не больше пяти заказов в час на один ИНН и тридцати за
  десять минут всего: поток выдуманных заказов не забьёт ни базу, ни банк.

Формат данных не менялся.

## 0.0.235 — 2026-12-03

### Изменено
- Программа узнаёт ключи, которые сайт будет выдавать сам сразу после оплаты
  картой (задача 90): в неё встроен открытый ключ сервера — пару ключей
  сервера продавец создал сам, и закрытый остаётся у него. Чем раньше
  программа обновится, тем раньше она примет такой ключ: прежние версии
  назвали бы его подделкой. Оплата картой ещё не включена — после проверки
  сайта банком, — и ключи продаются переводом, как прежде. Формат данных
  не менялся.

## 0.0.234 — 2026-12-03

В программе ничего заметного не изменилось. Сайт научился выдавать ключ сам,
сразу после оплаты картой (задача 90, этап 2, вторая из четырёх частей), —
только по оплате, которую подтвердил банк. Подписывает его отдельный ключ
сервера, а не ключ продавца: главный ключ остаётся вне сети, а случись что
с ключом сервера — перевыпускать придётся только ключи, выданные сервером.
Ключ, оплаченный до конца действующего ключа того же тарифа, считается со дня
после его последнего дня — так же, как у продавца (условия, п. 4.1): по
ключам, которые выдал сервер, и по ключу, который покупатель назовёт в
заказе. Оплата тестовой картой на тестовом шлюзе банка даёт только тестовый
ключ, которого программа не примет. Программа готова принимать ключи сервера,
но самого ключа сервера ещё нет — его создаст продавец, — и до тех пор она,
как прежде, верит только ключу продавца. Включится это после проверки сайта
банком: ключа сервера, базы и паролей банка у сайта пока нет, кнопка оплаты
картой на «Купить» выключена, и ключи продаются переводом. Оплаченный заказ
сервер будет хранить пять лет после конца года оплаты — налоговый закон велит
хранить документы о доходах не меньше пяти лет, — а неоплаченный удаляет
через 30 дней. Формат данных не менялся.

## 0.0.233 — 2026-12-03

В программе ничего не изменилось. Сайт научился принимать заказы ключей для
будущей оплаты картой (задача 90, этап 2, первая из четырёх частей): заказ
записывается в базу сервера, а оплату сервер узнаёт у банка сам — и когда
покупатель вернулся на сайт со страницы банка, и сверкой каждые пять минут,
если не вернулся: адресу возврата он не верит, ведь открыть его может кто
угодно. Проверено на тестовом шлюзе банка тестовыми картами. Включится это
после проверки сайта банком: базы и паролей банка у сайта пока нет, кнопка
оплаты картой на «Купить» по-прежнему выключена, и ключи продаются переводом,
как раньше. О покупателе сервер будет хранить только ИНН (ՀՎՀՀ), тариф,
число мест и редакцию условий, с которой он согласился, — ни имени, ни почты,
ни телефона, ни данных карты: карту вводят на странице банка. Формат данных
не менялся.

Библиотека pin-project-lite, на которой стоит Leptos, — 0.2.19 вместо 0.2.18:
тот выпуск автор отозвал, и проверка зависимостей перед выкладкой его больше
не пропускает. Заметного для вас это ничего не меняет.

## 0.0.232 — 2026-12-02

### Добавлено

- Письменные ответы ՊԵԿ на запросы автора программы стали источниками
  правил рядом со статьями закона, а не вместо них: в «О программе» под
  актами — номера ответов, их дни и кто подписал, с пояснением, что ответ —
  разъяснение спросившему (НК, ст. 35), а не закон; на сайте — у источника
  курса ЦБ на странице о налоге и у годовых платежей и медстраховки
  в руководствах сроков и медстраховки, с номерами вопросов. Так видно, на
  что, кроме закона, опираются суммы и сроки программы.
- Налоговые правила: значения не менялись, версия правил прежняя — к
  источникам записей налога на прибыль, соцплатежа, гербового сбора 2026
  года и медстраховки 2026 и 2027 годов добавлен ответ ՊԵԿ
  ԿՊ//3-3/16168-2026 от 01.12.2026, к записи курса ЦБ — ответ
  ԿՊ//3-3/15942-2026 от 30.11.2026.

## 0.0.231 — 2026-12-02

### Добавлено

- Оборот года у порога: с 80 % порога — у налога с оборота с 92 000 000 ֏
  из 115 000 000 — экран налога вместо спокойной доли порога предупреждает,
  что будет за ним (общий режим и НДС с части сверх порога, НК, ст. 255 и 59;
  у микропредпринимательства — конец режима и заявление в 20 дней, ст. 268),
  и советует заранее обсудить это с бухгалтером, а карточка налога на
  главном говорит строкой, сколько процентов порога уже набрано, — чтобы
  было время подготовиться, а не узнать о пороге в день, когда он перейдён.
  Доля — выбор программы, а не закон: файл правил не менялся.

### Изменено

- Срок квартала к уплате на главном — одной карточкой: за неделю до срока
  и после него карточка налога сама говорит «До срока — 3 дня», «Сегодня
  последний день» или «Срок прошёл», а строки о том же квартале в
  напоминании над ней больше нет. Раньше в эти дни об одном сроке говорили
  две карточки подряд. Остальные сроки напоминание называет, как раньше.
- На лендинге снимок налога показывает карточку «Как закрыть квартал» —
  три шага закрытия, — а не верх экрана.

## 0.0.230 — 2026-12-02

### Добавлено

- Квартал закрывается по шагам: у кончившегося квартала над «Закрыть
  квартал» — карточка «Как закрыть квартал». «Счета и акты» по данным
  называют черновики квартала, документы без отметки расчётного документа
  ՊԵԿ или чека ККМ и строки в валюте без курса ЦБ — со ссылкой, где это
  исправить; «Числа для расчёта» ведут к числам и отмечаются флажком
  «скопированы или у бухгалтера» — или сами, когда «Скопировать всё» легло
  в буфер; третий шаг — сама кнопка «Закрыть квартал». Раньше была одна
  кнопка, а что сделать до неё, человек держал в голове. Закрыть квартал
  шаги не мешают: не даёт только неполный расчёт, как и раньше.
- У закрытого квартала там, где его закрывали, — итог: документы дохода,
  доход и налог поданного расчёта, «Расчёт отмечен поданным в срок» —
  только когда квартал закрыт не позже последнего дня по закону, — и, пока
  срок не прошёл, «если налог ещё не заплачен, заплатите до …»: уплату
  программа пока не отмечает (задача 140). За квартал целиком в остановке
  расчёт не подают — он закрывается, как раньше, без шагов.

### Изменено

- В «Ждут оплаты» на главном просроченный счёт говорит, на сколько дней:
  «Просрочен на 6 дней», а не одно «Просрочен».
- Снимки программы на сайте пересняты — с ключом demo-данных.

Формат данных и налоговые правила не изменились: флажок «скопированы или
у бухгалтера» помнится на этом устройстве, в базу и в копию он не идёт.

## 0.0.229 — 2026-12-02

### Изменено

- Карточка счёта: одна главная кнопка — «Отметить, что оплачен», а под ней
  второстепенные «Создать акт» и «PDF» — меньше и в одну строку: «Акт по
  этому счёту» шёл на телефоне в две строки, а по-армянски — в три. Курс
  правится нажатием на строку под суммой — «649 692 ֏ по курсу ЦБ
  (1 $ = 360,94 ֏)», — и поле курса открывается тут же, в карточке;
  отдельной кнопки «Изменить курс» больше нет. У счёта без курса «Указать
  курс ЦБ: …» одним нажатием остался.
- Вопрос «Аренда, проценты, роялти или продажа имущества» на карточке
  каждого счёта больше не стоит: пока строка налога не выбрана, он — внизу,
  под «Ещё», а выбранная — строкой «Строка налога: …» в карточке, и выбор
  открывается нажатием на неё. В формах дохода и документа — как было.
- Налог: о закрытом квартале — одна строка вместо двух, и не номером версии
  правил, а днём их сверки с законом, как на сайте: «Квартал закрыт по
  правилам, сверенным с законом 01.12.2026.» У квартала, закрытого по
  прежним правилам, — «по прежним правилам» с их версией: дня их сверки
  программа не знает. Номер версии — в «О программе». «Открыть снова»
  стоит теперь ниже суммы и чисел, второстепенной кнопкой, а слова «Квартал
  открыт снова» с «Вернуть» — рядом с ней, там, где нажимали.
- Кнопка к числам для расчёта короче — «Числа для расчёта» со значком
  копирования: по-русски на телефоне она шла в две строки. Внизу экранов
  налога и чисел — день сверки правил с законом вместо номера версии.
- Книга: «Новый доход» и «Новый расход» — одного веса, в один ряд и в одну
  строку на всех трёх языках, а не две кнопки во всю ширину одна под
  другой, и подсказка под ними короче: до списка на телефоне теперь видно
  больше. Доход по счетам и актам книга берёт сама, и руками чаще вносят
  расход — поэтому главной среди них нет.

### Добавлено

- «Вернуть» после «Отметить, что оплачен»: сообщение «Оплата отмечена.» —
  с кнопкой, которая убирает ровно это поступление, а не последнее
  в списке. То же у «Отметить оплату» в оплатах счёта.
- «Вернуть» после сохранённого курса документа: курс ЦБ одним нажатием
  меняет доход в книге, а прежнего курса на экране больше нет — «Вернуть»
  ставит прежний, а курса не было — снова убирает.

Формат данных и налоговые правила не изменились.

## 0.0.228 — 2026-12-02

### Изменено

- Меню телефона — пять вкладок вместо шести: Главная, Счета, Книга, Налог,
  Профиль. Подписи под значками крупнее — 14 точек вместо 11: шесть
  армянских подписей вставали в 360 точек впритык, а пять с прежним
  запасом помещаются и крупнее. На компьютере в колонке слева — те же пять
  разделов.
- Клиенты — внутри счетов: их выбирают, когда выписывают счёт. На экране
  «Счета и акты» над поиском — строка «Клиенты» с их числом, на экране
  клиентов — «‹ Счета», а в меню открытыми стоят «Счета». Старые закладки
  на экран клиентов открываются, как раньше.
- Настройки на телефоне — строкой «Настройки» в профиле, а шестерёнки
  в углу главного экрана больше нет: профиль — вкладкой на любом экране,
  а день в заголовке главного теперь на всю строку.

### Добавлено

- «Новый клиент» в форме счёта и акта, на шаге «Кому»: клиента заводят
  прямо оттуда, и после «Сохранить» форма возвращается уже со следующего
  шага, с ним; начатое в ней не пропадает, а «назад» в форме клиента
  возвращает к выбору.
- Без клиентов экран счетов говорит, что документ выписывается клиенту,
  и тут же — «Добавить клиента»: записанный клиент возвращает к счетам.
  Раньше слова отсылали в раздел «Клиенты», которого в меню больше нет.

Формат данных не менялся.

## 0.0.227 — 2026-12-01

### Добавлено

- В году микропредпринимательства — предупреждение у кодов, похожих на виды,
  которым Налоговый кодекс закрывает режим словами (ст. 267, ч. 5, п. 1 и 2):
  торговля (45–47), разработка программ (62.01), юридические
  и бухгалтерские (69), инженерные (71.1), реклама (73), дизайн (74.1),
  перевод (74.3), медицина (86), парикмахерские и уход (96.02). Экран налога
  и строка кода в профиле говорят: код похож, режим, скорее всего, закрыт —
  сверьте с бухгалтером; режим программа из-за этого не прекращает. Так —
  и у кода 69, о котором в году микропредпринимательства окно молчало.

### Изменено

- Год микропредпринимательства целиком в остановке и без дохода — «сбора
  нет», как у налога с оборота, и срока сбора нет; раньше программа
  осторожно откладывала нижнюю ступень, 12 000 ֏.
- Термин — как в Налоговом кодексе: «субъект микропредпринимательства»
  и «micro-entrepreneurship entity» вместо «микропредприятие»
  и «micro-enterprise».

Налоговые правила — версия 2026.13: новая запись «коды, похожие на закрытые
словами виды» (НК, ст. 267, ч. 5, п. 1 и 2; список кодов — прочтение,
решение человека 2026-12-01; с 2026-01-01). Расчёт: гербовый сбор года
микропредпринимательства целиком в остановке — 0 ֏ вместо нижней ступени.
Формат данных не менялся.

## 0.0.226 — 2026-12-01

### Изменено

- Подсказка курса ЦБ ссылается на ответ ՊԵԿ на запрос автора программы
  (ԿՊ//3-3/15942-2026 от 30.11.2026): дни ввоза и вывоза товаров, услуг по
  ст. 40 и процентов, которые программа называла по своему прочтению закона,
  ՊԵԿ подтвердил.
- Подсказка дня расхода: у подписки за валюту курс — на последний день месяца
  или этапа (ст. 40, ч. 3), по ответу ՊԵԿ; решает ли этот день и квартал
  расхода, ответ прямо не говорит — сверьте с бухгалтером.
- Подсказка дохода «Аренда, проценты, роялти»: проценты банка на остаток
  счёта ИП — сюда; банк налог с них не удерживает, и они облагаются налогом
  с оборота в квартале начисления — по ответу ՊԵԿ (ставка этой строки — 10 %).
  Так программа их и считала.

Файл правил и его версия не менялись, формат данных — тоже.

## 0.0.225 — 2026-12-01

### Изменено

- Соцплатёж микропредприятия — «Не обязателен»: ՊԵԿ ответил на запрос автора
  программы (ԿՊ//3-3/16168-2026 от 01.12.2026), что микропредприниматель как
  самозанятый платить его не обязан, а может добровольно. Раньше программа
  писала «Не посчитан» и советовала сверить, а итог года был «посчитано не
  всё»; теперь к сроку — один гербовый сбор, и итог полный.
- Под сроками года микропредпринимательства: расчёт подоходного налога
  подают только за месяцы, когда есть обязанность удержать налог (например,
  с зарплаты работника), а без таких выплат его нет — по ответу ՊԵԿ.
- У гербового сбора микропредприятия — слова ответа ՊԵԿ: база — оборот
  отчёта за год, нет базы — нет и сбора; о том, кто микропредприятие только
  по видам приложения 3 к кодексу и отчёта не подаёт, ответ прямо не говорит,
  и «сверьте с бухгалтером» остаётся.

Расчёт: соцплатёж в году микропредпринимательства в итоге к сроку — 0 ֏
(не обязателен) вместо «нет значения», по ответу ՊԵԿ ԿՊ//3-3/16168-2026
от 01.12.2026. Файл правил и его версия не менялись, формат данных — тоже.

## 0.0.224 — 2026-12-01

### Изменено

- Файл для системы ՊԵԿ (XML) сам ставит у каждой строки вид сделки
  «Հարկման հատուկ համակարգ»: так ответил ՊԵԿ на запрос автора программы
  (ԿՊ//3-3/16168-2026 от 01.12.2026), и выбирать его в черновике больше не
  нужно.
- Годовые платежи объясняют месяцы ответом ՊԵԿ, а не «так делают на
  практике»: месяцы регистрации и снятия с учёта платятся целиком, а за целые
  месяцы остановки нет ни налога на прибыль, ни соцплатежа (НК, ст. 125, ч. 3;
  закон ՀՕ-244-Ն, ст. 6, ч. 2 и 3).
- Иностранец без вида на жительство соцплатёж не платит, и гражданин ЕАЭС
  тоже: окно и руководство сроков на сайте говорят это ответом ՊԵԿ вместо
  «разъяснения нет — сверьте с бухгалтером».
- ИП, вставший на учёт в 2026 году, видит, что взноса медстраховки за 2026 год
  у него нет: ՊԵԿ ответил прямо, и вместо «Не посчитан» — «Не платите» со
  ссылкой на письмо; так же — руководство «Медстраховка ИП».
- Взнос медстраховки за январь 2027 года: срок 20.02.2027 и «надёжнее
  заплатить в январе» остаются, а под списком сроков, в календаре, на экране
  годовых платежей и в руководстве «Медстраховка ИП» сказано, что ответ ՊԵԿ
  месяца прямо не назвал, а пересказал закон.
- Подсказка расхода у иностранного сервиса говорит, что при роялти ИП
  удерживает налог как налоговый агент и подаёт расчёт за этот месяц (по
  ответу ՊԵԿ); программа этот налог не считает.

Расчёт: взнос медстраховки ИП, вставшего на учёт в 2026 году, за 2026 год —
«Не платите» (0 ֏) вместо «Не посчитан», по ответу ՊԵԿ ԿՊ//3-3/16168-2026
от 01.12.2026. Файл правил и его версия не менялись, формат данных — тоже.

## 0.0.223 — 2026-12-01

В программе ничего не изменилось: исходный код приведён к одному формату
(rustfmt), и проверки перед каждой выкладкой теперь следят за ним сами.

## 0.0.222 — 2026-12-01

### Изменено
- На главном экране телефона «Новый счёт» — круглая кнопка над вкладками,
  как на экране счетов: главное действие видно сразу, а не после налога,
  годовых платежей и счетов, которые ждут оплаты. На компьютере всё как
  было: «Новый счёт» в меню и в конце главного.
- Заголовок главного экрана — сегодняшний день вместо «Здравствуйте»:
  отдельная строка приветствия отодвигала всё остальное вниз. Под ним, рядом
  с меткой лицензии, на телефоне теперь всегда видно, когда была последняя
  копия («Копия: сегодня», «Копия: 3 дня назад», «Копии ещё нет»), — раньше
  телефон молчал о копии, пока не проходила неделя; когда пора, вместо
  метки, как и раньше, карточка со словами, зачем копия.
- На карточке налога текущего квартала — последний день подачи расчёта
  и уплаты налога, тот же, что на экране налога (раньше он был только у
  прошлого квартала, «к уплате до …»), а под карточкой, когда числа есть, —
  ссылка «Числа для расчёта»: к ним больше не нужно идти через экран налога.

## 0.0.221 — 2026-12-01

### Добавлено
- На главной странице сайта kvartik.com, после вопросов, — «Кто делает
  Kvartik»: две строки об авторе — QA-инженере из Еревана и ИП на налоге
  с оборота — и ссылка на профиль автора в LinkedIn. Сама программа в этой
  версии не менялась.

## 0.0.220 — 2026-12-01

### Добавлено
- На сайте kvartik.com под знаком и языками каждой страницы — строка меню:
  «Возможности», «Калькулятор», «Цены», «Вопросы» и «Открыть Kvartik». Она
  видна всегда, при любой прокрутке, поэтому открыть программу можно из
  любого места страницы, а не только с первого экрана; на телефоне ссылки
  листаются вбок, а кнопка стоит на месте.
- Блок «Где ваши данные»: ваше устройство → копия под вашим паролем → ваша
  папка в облаке, со словами о том, что уходит с устройства (только вопросы
  ИИ-помощнику, прямо выбранному вами поставщику), и ссылкой на исходный
  код на GitHub — по нему можно проверить, что данные остаются у вас.
  Автокопия в папку облака честно названа так, как работает: только Chrome
  и Edge на компьютере.
- Раздел «Вопросы» на главной странице сайта: где хранятся данные, что если
  потерять телефон, нужен ли интернет, можно ли попробовать без ключа, что
  будет после конца ключа, правильно ли Kvartik считает налог и можно ли
  передать данные бухгалтеру — ответы теми же словами, что в программе.
  Те же вопросы — и в описании страницы для поисковиков и ИИ-ответов.
- Под ценами ключей — что без ключа данные не запираются: книга, налог, PDF
  выпущенных документов, выгрузка и копия работают всегда. Сама программа
  в этой версии не менялась: всё это — на сайте.

## 0.0.219 — 2026-12-01

### Добавлено
- Первые 3 документа — счёт или акт — у каждого ИП в программе можно
  выпустить без ключа лицензии: до первого PDF больше не нужно ждать
  ответа продавца на письмо о пробном ключе. Считаются выпущенные
  документы этого ИП — с номером, и аннулированные тоже, — поэтому ни
  перезагрузка, ни восстановление копии, ни вторая открытая вкладка их не
  умножают; у ключа «Pro» —
  тоже по три у каждого ИП. Сколько осталось, говорит метка «Без ключа:
  осталось 2 из 3 документов» — в меню на компьютере, на главном экране
  телефона и в форме над «Выпустить»; после третьего форма говорит, что
  документы без ключа уже выпущены, и зовёт за пробным ключом. Числа для
  расчёта без ключа, как и раньше, закрыты.

### Изменено
- Первые шаги: «Пробный ключ» — теперь после PDF первого счёта, а не сразу
  после реквизитов: до первого счёта ключ не нужен. Шаг «PDF счёта»
  засчитывается, когда PDF выпущенного документа собран на этом
  устройстве, а когда пройдены все шаги, «Готово» — главная кнопка
  карточки.
- Экран первого запуска, лендинг (первый экран и строка под карточками
  ключей), страница «Купить» (ответ «Что будет без ключа?») и экран
  лицензии говорят о первых трёх документах без ключа; экран лицензии
  без ключа — ещё и сколько их осталось.
- Условия лицензии — в новой редакции, от 01.12.2026: п. 3 и 4.4 — без
  ключа можно выпустить первые три документа базы ИП, считая выпущенные
  с ключом и аннулированные. Прежняя редакция,
  от 28.11.2026, остаётся на сайте по своему адресу, а слова согласия
  на странице «Купить» и в письме продавцу — новой редакции.
- Формат данных и налоговые правила не менялись.

## 0.0.218 — 2026-11-30

### Исправлено
- Библиотека, которой программа проверяет подпись ключа лицензии
  (curve25519-dalek), обновлена до 5.1.0: в прежней нашли ошибку
  (RUSTSEC-2026-0620), и 30 ноября проверка зависимостей перестала
  пропускать выкладку новых версий.
  Kvartik ошибка не задевала: она только в сборке под процессоры
  с AVX-512, включённой особыми флагами, а программа работает в браузере.
  Заодно — исправленные выпуски sha2 (отпечаток логотипа документа; 0.11.2
  отозван автором) и uuid, а сайт собирается Trunk 0.22.2 — той же версией,
  что на машине автора. В программе ничего не изменилось для человека;
  формат данных и налоговые правила не менялись.

## 0.0.217 — 2026-11-29

### Исправлено
- Автокопия частями (копия больше 128 МБ) больше не оставляет в папке смесь
  двух копий, когда вкладку закрыли или браузер упал посреди записи. С 0.0.181
  части писались по одной поверх частей прежней копии того же дня, и обрыв на
  второй оставлял новую первую и прежние остальные — имена одной копии,
  а внутри две; восстановление из папки взяло бы их цепочкой, и целой копии не
  было бы ни одной. Теперь части новой копии ложатся сначала под временными
  именами (`…-1of3.writing.json`) и получают свои переименованием, только
  когда записаны все: до того прежняя копия дня цела, и восстановление из
  папки берёт её, а обрыв в миг переименования оставляет одну из двух копий
  неполной — восстановление скажет, каких частей нет, — но не смесь.
  Временные файлы оборванной записи автокопия убирает сама.
  Не хватает места на диске на две копии рядом или браузер не переименовывает
  файл — части пишутся по одной, как раньше.
- Формат копии не изменился: имена файлов автокопии прежние, прежние версии
  (с 0.0.190) восстанавливают из папки и такие копии, а временное имя за копию
  не принимает ни одна версия.

## 0.0.216 — 2026-11-28

### Изменено
- Новая редакция условий лицензии — от 28.11.2026, пункт 4.5: продавец по
  своему решению может выдать ключ бесплатно, на больший срок или с большим
  числом мест, чем на странице «Купить», — например, участникам бета-теста;
  для такого ключа действуют условия в редакции дня его выдачи, кроме цены
  и оплаты. Прежние условия такого ключа не знали: ключ — после оплаты,
  бесплатно — только пробный до 30 дней, а срок и места — со страницы
  «Купить», — а бета обещает ИП ключ на год, а бухгалтеру — «Pro» на 100
  мест. Прежняя редакция, от 21.11.2026, осталась на сайте по своему
  адресу. Слова согласия на странице «Купить» и в письме продавцу из
  программы — новой редакции.
- В программе может быть до 300 ИП, а не до 100. Убранные из списка не
  стираются и в этом числе считаются, поэтому бухгалтер с ключом «Pro» на
  100 мест, убрав хоть одного клиента, не мог завести сотого. Мест у ключа
  «Pro» по-прежнему не больше 100. Копию конторы больше чем на 100 ИП
  восстановит только эта версия и новее — прежняя скажет о пределе
  и ничего не запишет.

### Исправлено
- Сообщение о пределе ИП больше не советует убрать ненужных из списка:
  убранные считаются тоже, и совет не помогал.

Формат данных и налоговые правила не менялись.

## 0.0.215 — 2026-11-27

### Исправлено
- В программе ничего не изменилось для человека: ожидание рамки
  ИИ-помощника (20 секунд, потом «Загрузить снова») теперь снимается вместе
  с её экраном. В программе этот экран не снимается до перезагрузки
  страницы, поэтому сбой задевал только прогон тестов: таймер, переживший
  окно теста, падал на его освобождённых данных и обрывал прогон — так
  в первый раз не вышла 0.0.214. Формат данных и налоговые правила не
  менялись.

## 0.0.214 — 2026-11-27

### Исправлено
- Копия всех ИП, которая трижды подряд не собралась, потому что данные
  менялись, пока она собиралась (наверное, в другой вкладке), говорит теперь
  это словами и советует закрыть другие вкладки Kvartik и повторить. До
  0.0.214 человек читал «браузер ответил ошибкой при работе с данными» —
  неправду о причине. Автокопия в этом случае пишет то же своими словами
  и пробует снова сама; папку она не трогает — туда ложится только целая
  копия.
- Заметка «Что нового» о 0.0.213 и запись о ней ниже говорят теперь то,
  что программа делает: части копии не сохраняются сразу, как готовы, —
  ссылки появляются, когда готовы все, а автокопия кладёт в папку только
  целую копию, — а что вкладка на телефоне реже закроется посреди копии,
  никто не мерил.
- Формат данных не менялся: копию 0.0.214 открывают прежние версии начиная
  с 0.0.181.

## 0.0.213 — 2026-11-27

### Изменено
- Большая резервная копия занимает теперь почти вдвое меньше памяти
  программы. Части копии больше 128 МБ собираются по одной; записи базы
  не лежат в памяти дважды — выгрузкой и разобранными; часть сжимается
  по записи, без всего открытого текста разом; а копия всех ИП собирается
  по одному ИП за раз. Память программы во время копии на компьютере
  (Chrome): 229 МиБ вместо 435 у копии одного ИП в 128 МБ, 355 вместо 771
  в 256 МБ и 483 вместо 1 025 в 383 МБ; у копии всех ИП — 267, 450 и 579.
  Эта память не убывает, пока открыта вкладка, а Safari на iPhone закрывает
  вкладку, которой её не хватает, — и копия не вышла бы вовсе. Время копии —
  то же. Пик памяти процесса вкладки на компьютере при этом не упал, а у
  копии всех ИП он выше (1 487 → 1 745 МиБ на 256 МБ, 1 912 → 2 036 на
  383 МБ); на телефонах не мерено. Порядок записей в частях прежний: записи без файлов книги всех
  ИП — впереди, файлы — после них. Автокопия частями, как и раньше,
  кладёт в папку только готовую целиком копию: оборванная посреди сборки
  копию дня в папке не трогает.
- Формат данных не менялся: копию 0.0.213 открывают прежние версии начиная
  с 0.0.181.

## 0.0.212 — 2026-11-27

### Изменено
- В описании продавца для поисковиков на сайте из адреса остались только
  город и страна: улица, подъезд, этаж и квартира оттуда убраны. Банк
  требует адрес на самой странице, а не в разметке для машин, а из неё
  полный домашний адрес легче всего достают поисковики и ИИ-ответы
  и связывают его с именем продавца (решение автора). Строка о продавце
  с адресом целиком — по-прежнему внизу каждой страницы сайта
  и в «О программе», телефон и почта в описании — прежние.
- В программе ничего не изменилось; формат данных и налоговые правила не
  менялись.

## 0.0.211 — 2026-11-26

### Добавлено

- На странице «Купить» — раздел «Оплата картой»: кнопка «Оплатить картой»,
  логотипы ArCa, Visa и Mastercard и ссылка «Возврат денег» прямо на п. 6
  условий лицензии. Банк проверяет сайт магазина с кнопкой на месте, а оплату
  картой включает после проверки, поэтому до тех пор кнопка выключена и под
  ней сказано, что пока ключ покупают переводом: шаги перевода — прежние
  (задача 90, этап 1).
- Телефон продавца и строка о продавце — ИП, ИНН (ՀՎՀՀ) и адрес из реестра
  целиком — внизу каждой страницы сайта и на экране «О программе», телефон —
  ещё на странице «Отзывы и предложения», а оба — в описании продавца для
  поисковиков: банк требует их на сайте магазина, принимающего карты.
  В условиях лицензии продавец, как прежде, назван с городом: новой редакции
  это не требует.

### Изменено

- У разделов условий лицензии и политики конфиденциальности с номером — свой
  адрес (например, `/ru/terms/#p6`): на раздел можно сослаться прямо.

Формат данных и налоговые правила не менялись.

## 0.0.210 — 2026-11-26

### Изменено
- Под взносом медстраховки за январь 2027 года — ещё две строки, в программе,
  в календарях и на сайте. После 20.01.2027 вместо «надёжнее заплатить
  в январе» программа пишет: «Если вы заплатили взнос за январь в январе,
  второй раз платить не нужно», — и напоминание к 20.02 больше не выглядит
  просьбой заплатить ещё раз; в календаре и на сайте, которым дня не знать,
  — обе строки. И всегда: «Если вы заплатили годовую ставку за 2026 год,
  уточните у бухгалтера, нужен ли вам взнос за январь (ст. 46, ч. 12)»:
  такой ИП застрахован 12 месяцев с месяца после оплаты, а с какого месяца
  ему платить помесячно, закон прямо не говорит. На сайте все строки —
  в списке взносов руководства «Медстраховка», а январская строка таблицы
  сроков ведёт к нему ссылкой: в её узком столбце они вытянулись бы в столб.
- Под списком сроков в программе и под сроками на страницах сайта — строка:
  у взноса медстраховки за январь 2027 года день срока указан без переноса
  с нерабочего дня, и заплатить раньше безопаснее. Соседние слова о переносе
  говорят обратное.
- Отметить уплату взноса в программе нельзя, поэтому напоминание к 20.02
  остаётся и у того, кто заплатил в январе, — его слова теперь говорят, что
  второй раз платить не нужно.

### Исправлено
- Сводка ИП конторы больше не может уронить программу плашкой сбоя, если её
  экран убран, пока она ещё читает базы ИП: чтение, пережившее свой экран,
  молча бросает работу. В работе программы экран конторы не убирается,
  и человек этого не видел — падали браузерные тесты.
- Формат данных и налоговые правила не менялись.

## 0.0.209 — 2026-11-26

### Изменено
- Взнос медстраховки за январь 2027 года в программе и в календарях — так
  же, как на сайте: на экране сроков, в напоминании на главном экране
  и в календаре его срок — 20.02.2027, день по прочтению Kvartik, без
  переноса с субботы на 22.02.2027, со словами «Надёжнее заплатить
  в январе, до 20.01.2027». Напоминание на главном, «через N дней» на
  экране сроков и в сводке ИП конторы считаются к 20 января, пока оно не
  прошло, а потом — к самому сроку. В общем календаре сроков и в файле своего календаря у этого взноса
  появилось ещё одно событие — на 20.01.2027, «надёжнее заплатить до этого
  дня», — с теми же напоминаниями за неделю и за день: напоминания подписки
  календарь может снять молча, а событие видно и без них. Закон не говорит,
  за какой месяц каждый платёж, а перенос уплаты ՊԵԿ не подтверждал; когда
  ՊԵԿ ответит на этот вопрос, сайт, программа и календарь изменятся разом.
- Формат данных и налоговые правила не менялись.

## 0.0.208 — 2026-11-26

### Исправлено
- Январский взнос медстраховки в таблицах руководств «Медстраховка ИП
  в Армении с 2027 года» и «Сроки отчётности и платежей ИП в Армении на 2027
  год» больше не спорит с ответом сверху: там стоял 22.02.2027 с пометкой
  «заплатить надёжнее до 20.02.2027», а ответ советует заплатить в январе.
  Теперь у него день по прочтению Kvartik — 20.02.2027, без переноса
  с субботы, — и пометка «Надёжнее заплатить в январе, до 20.01.2027 — см.
  ответ сверху» (в таблице сроков — ссылкой на ответ руководства
  медстраховки), и в феврале он стоит раньше заявления о налоге с оборота,
  перенесённого на 22.02.2027. Закон не говорит, за какой месяц каждый
  платёж, а перенос уплаты ՊԵԿ не подтверждал. Остальные месяцы — как были.
- По-английски срок помесячного взноса медстраховки на экране годовых
  платежей и в примере расчёта на сайте — «by the 20th of the next month»,
  а не «by day 20»: так же, как в руководствах.
- Формат данных и налоговые правила не менялись.

## 0.0.207 — 2026-11-26

### Добавлено
- Два руководства на сайте, на трёх языках: «Сроки отчётности и платежей ИП
  в Армении на 2027 год» (kvartik.com/deadlines/) и «Медстраховка ИП
  в Армении с 2027 года: сколько и когда платить»
  (kvartik.com/health-insurance/). Это две самые частые темы декабря
  и февраля: новый год сроков и медстраховка, которую с 2027 года платят
  каждый месяц при любом доходе.
- «Сроки» — короткий ответ сверху (сколько сроков в году и главные) и все
  сроки 2027 года по месяцам: дата с переносом с нерабочего дня, что подать
  или заплатить, кого касается и статья закона с днём сверки; под
  таблицей — взнос медстраховки за декабрь, который платят уже в январе
  2028 года, перенос с выходных и подписка на календарь сроков.
- «Медстраховка» — ответ сверху (с 01.01.2027 — 10 800 ֏ в месяц,
  129 600 ֏ за год, до 20-го числа каждого месяца после месяца, в котором
  ИП стал плательщиком; за гражданина Армении от 65 лет, если он резидент,
  платит государство, а иностранец с видом на жительство — сам; закон
  не уточняет, за какой месяц каждый платёж: по прочтению Kvartik взнос
  за январь — до 20.02.2027, но надёжнее заплатить его в январе,
  до 20.01.2027, а страница обновится, когда ответит ՊԵԿ) и разделы: кто платит,
  сколько и когда (взносы 2027 года по месяцам), чем 2027 год отличается от
  2026-го, приостановка деятельности и что закон могут изменить — проект
  поправок Կ-50 прошёл первое чтение 18.11.2026. Где закон прямо не говорит —
  за какой месяц каждый платёж, с какого месяца платить тем, кто заплатил
  годовую ставку за 2026 год, платит ли за 2026 год новый ИП того года, —
  страница так и говорит и советует сверить с бухгалтером, как программа.
  Текст сверен с законом ՀՕ-459-Ն (arlis 230432) 26.11.2026.
- Все числа на них — из того же файла правил, по которому считает Kvartik,
  у каждого — статья закона и день сверки; год — из дня последней сверки
  правил, а адреса — без года и навсегда. На руководства ведут подвал
  каждой страницы сайта, страница о налоге («Все сроки на 2027 год» под
  списком сроков) и каждый срок медстраховки в нём.
- Налоговые правила: значения те же (версия 2026.12), а источник нерабочих
  дней — новая редакция закона о праздниках (ՀՕ-200 в ред. ՀՕ-462-Ն от
  28.10.2026, arlis 233309, действует с 11.11.2026): она добавила только
  День госслужащего 23 июня, и он не нерабочий; сверено 26.11.2026. Запись
  медстраховки 2026 года сверена с законом заново 26.11.2026, числа те же;
  у обеих записей медстраховки источник называет и поправку ՀՕ-424-Ն от
  27.08.2026 (она меняла ст. 46, сумм не трогала). Это
  видно и в программе — в «О программе», в списке актов правил. Формат
  данных не менялся.

## 0.0.206 — 2026-11-26

### Добавлено
- На главной странице сайта рядом с ключом «Стандарт» — ключ «Pro» для
  бухгалтера и организации: цена за ключ на 10 ИП и за одного ИП — те же
  слова и числа, что на странице «Купить», — и кнопка «Купить» прямо к его
  карточке там. Раньше цену «Pro» видели только на «Купить», а описание
  страницы для поисковиков уже называло обе цены: Google требует, чтобы цены
  разметки были видны на самой странице. На телефоне карточки стоят одна под
  другой, на компьютере — рядом.
- В программе ничего не изменилось; формат данных и налоговые правила не
  менялись.

## 0.0.205 — 2026-11-25

### Изменено
- Ответ сверху на странице о налоге с оборота называет все четыре дня
  срока — «не позднее 20 января, 20 апреля, 20 июля и 20 октября — за
  квартал, который закончился перед этим месяцем», — а не ближайший квартал:
  страница строится на день сверки правил, и «ближайший срок» через месяц
  стал бы прошлым. Число — из файла правил (НК 261(1), 262(1)).
- На русских страницах сайта и на экране лицензии в программе ՊԵԿ при
  первом упоминании назван и по-русски — «КГД (ՊԵԿ)»: по-русски его ищут
  так.
- В программе изменилась только эта строка экрана лицензии; формат данных
  и налоговые правила не менялись.

## 0.0.204 — 2026-11-25

### Изменено
- Ответ сверху на странице о налоге с оборота теперь говорит и то, без чего
  он вводил бы в заблуждение: налог с оборота ИП выбирает заявлением в ՊԵԿ,
  если оборот и за прошлый, и за текущий год не больше 115 000 000 ֏, и он
  закрыт тому, кто ведёт деятельность, исключённую законом (ст. 254 НК;
  в том числе с 01.07.2025 — коды 69, 70, 78.2 и 78.3). Коды и дата — из
  файла правил, как остальные числа страницы. Срок по-английски — «by the
  20th of the month after the quarter»; по-армянски у ставки высоких
  технологий — «մինչև 31.12.2031 ներառյալ», а в ответе нет латинской точки.
  Текст сверен с НК 254(1)–(4), 255(1)(2), 258(1), 261(1) (arlis 230455,
  2026-11-25). В программе ничего не изменилось, формат данных и налоговые
  правила — тоже.

## 0.0.203 — 2026-11-25

### Исправлено
- Ролик «Как это выглядит» на лендинге играет и там, где браузер не может
  декодировать его WebM: на компьютере автора Chrome с видеокартой
  останавливал ролик на первом кадре и без кнопок. Теперь страница в таком
  случае берёт тот же ролик в MP4, а если не выходит и с ним — показывает
  кнопки. Дефект — с 0.0.176, найден проверкой сайта, которая до 0.0.202
  не умела краснеть. В программе ничего не изменилось, формат данных
  и налоговые правила — тоже.

## 0.0.202 — 2026-11-25

- В программе и на сайте ничего не изменилось. Проверка собранного сайта
  больше не засчитывает провал успехом: шаг, вернувший подробности провала
  или ошибку скрипта страницы, прежде проходил всегда — так не краснели бы
  ни описание лендинга для поисковиков, ни ролик «Как это выглядит».
  Формат данных и налоговые правила не менялись.

## 0.0.201 — 2026-11-25

### Изменено
- Страница «Налог с оборота — ставки и сроки» (kvartik.com/tax/, /ru/tax/,
  /en/tax/) начинается с ответа в два предложения: ставки строк налога — от
  1 % до 20 % дохода квартала, порог — 115 000 000 ֏ за год, расчёт и налог —
  до 20-го числа месяца после квартала, с ближайшим кварталом и днём. Такой
  абзац поисковики и ИИ-ответы цитируют целиком, без остальной страницы.
  Под ним — оглавление разделов.
- Ставки на ней — таблицей: строка налога, ставка, вычет с нижним пределом
  и источник; на телефоне строки складываются в карточки, и страница не
  уходит вбок.
- У каждого срока на странице — акт и статья ссылкой на arlis.am и день
  сверки, у годовых платежей — три: налог на прибыль, соцплатёж и гербовый
  сбор, у каждого свой закон. Под списком — почему срок, выпавший на
  выходной или праздник, переносится на рабочий день (ՀՕ-180-Ն, ст. 32,
  ч. 4). Прежде у сроков источника не было, хотя у остальных чисел страницы
  он был.
- «О программе»: Трудовой кодекс (выходные дни для переноса сроков) и закон
  ՀՕ-234-Ն (курс ЦБ с 1 июля 2026 года) — отдельными строками в списке
  актов, на которых стоят правила: прежде кодекс шёл одной строкой с законом
  о нормативных актах, а ՀՕ-234-Ն не назывался вовсе.

### Добавлено
- Страница о налоге описывает себя поисковикам — что это за страница, день
  последней сверки правил и путь «страница языка → о налоге» — и показывает
  превью в мессенджерах; в карте сайта у неё — тот же день сверки.

- Налоговые правила: значения не менялись, версия правил та же — 2026.12.
  Источники сроков расчёта и уплаты за квартал, заявлений о налоге
  с оборота и о микропредпринимательстве, отчёта микропредприятия, налога на
  прибыль, соцплатежа и гербового сбора 2026 года, медстраховки с 2027 года,
  декларации о доходах с 2026 года, переноса сроков и курса ЦБ заново
  сверены с текстами законов на arlis.am 2026-11-25. Второй акт записи —
  своей ссылкой, а не словами в тексте ссылки на первый: закон ՀՕ-234-Ն
  у курса ЦБ, Трудовой кодекс у переноса, законы о поправках ՀՕ-285-Ն,
  ՀՕ-500-Ն и ՀՕ-477-Ն у ставок общепита и высоких технологий, налога на
  прибыль и гербового сбора, Налоговый кодекс (ст. 136, ч. 4 — срок
  20 апреля) у соцплатежа и гербового сбора. У декларации и отчёта
  микропредприятия в скобках больше не названы законы, которые правили
  другие части статьи (ՀՕ-310-Ն, ՀՕ-450-Ն).
- Формат данных не менялся.

## 0.0.200 — 2026-11-25

### Исправлено
- Части двух разных копий, выбранные или поделённые разом вперемешку, теперь
  ложатся по копиям: части одной копии — рядом и по номеру. Прежде часть
  одной копии стирала у программы память о легших частях другой: итог называл
  недостающей уже легшую часть, а в новой программе она не спрашивала, где
  выпускать счета и акты. Копию программа узнаёт по имени файла: части,
  которые переименовали, ложатся, как выбраны.
- Формат данных не менялся.

## 0.0.199 — 2026-11-25

### Исправлено
- «Поделиться → Kvartik» на Android брал из мессенджера только первый файл:
  части копии, отправленные разом, теперь ложатся все — одна за другой,
  с паролем один раз, как выбранные разом, — а прежде ложилась первая,
  и вторую приходилось отправлять ещё раз отдельно.
- Поделённое, которого программа не успела взять (её закрыли раньше), больше
  не ложится рядом со следующим: принимая новое, программа убирает прежнее.
- Новая версия программы больше не включается, пока поделённое ещё не взято:
  перезагрузка посреди приёма теряла файлы молча. И поделённое, которое
  приняла ещё прежняя версия, ложится, даже если новую включили посреди
  приёма.
- Имя файла на экране копии — без невидимых знаков, которые переворачивают
  текст фразы, и не длиннее 255 байтов: имя чужого файла — чужой текст.

### Изменено
- Поделиться разом можно файлами общим весом до гигабайта — восемь частей
  копии по 128 МБ. Остальные части программа назовёт, и их выбирают на экране
  копии: адрес «Поделиться» принимает файлы с любой страницы, а не только из
  меню, и место на устройстве не должна занимать чужая страница.
- Формат данных не менялся.

## 0.0.198 — 2026-11-25

### Изменено
- QR-коды на «Другом устройстве» больше не ждут следующего круга:
  пропущенный код ждать не нужно — после первого круга коды идут дальше
  новыми, и любые из них, числом чуть больше кодов круга, складываются
  в код. Код в 32 КиБ (120 QR-кодов), когда камера теряет каждый десятый
  кадр, снимается в среднем за 68 секунд вместо 149, а в 95 случаях из
  ста — не дольше 71 секунды вместо 214 (замер на модели камеры; на
  настоящих телефонах — ещё проверить).
- QR-коды — новой версии: программа до 0.0.198 их не снимет и попросит
  перезагрузить страницу. Код текстом — прежний, его читают и прежние версии.
- Формат данных не менялся.

## 0.0.197 — 2026-11-25

### Добавлено
- «Мои устройства» на экране «Другое устройство»: имя этого устройства —
  по умолчанию «iPhone», «iPad», «Mac», «Android» или «Компьютер», его можно
  поменять, — и устройства, с которыми был обмен: по имени, с днём
  последнего обмена и с тем, выпускает ли оно счета и акты. Имя идёт в коде
  передачи и в квитанции, поэтому друг друга видят оба устройства.
- Кто выпускает счета и акты — выбором «это устройство» или устройства из
  списка, здесь и в настройках, вместо переключателя. Выбрали другое —
  выпуск здесь выключается, и программа говорит, где его включить; выбрали
  это, а другое выпускало при последнем обмене, — сначала предупреждение,
  и выпуск включается только кнопкой «Выпускать здесь». Выпускают оба —
  после обмена программа говорит это словами: номера повторились бы.

### Изменено
- Код передачи и квитанция — новой версии, с именем устройства (конверт
  кода 4, квитанции 2): программа до 0.0.197 их не примет и попросит
  перезагрузить страницу, чтобы открылась новая версия. Коды и квитанции
  прежних версий новая принимает, как раньше, а устройство в списке —
  «Устройство без имени».
- Формат данных не менялся.

## 0.0.196 — 2026-11-25

### Добавлено
- «Поделиться → Kvartik» на Android: в установленной программе код из
  мессенджера можно отправить прямо в Kvartik — откроется «Другое
  устройство», и код уже будет в поле, — а файл копии — откроется экран
  копии, и он ляжет, как выбранный. Без «Скопировать», «Вставить»
  и «Сохранить в Загрузки». Всё остаётся на устройстве. На iPhone и в
  Firefox такого меню у веб-программ нет.
- Формат данных не менялся.

## 0.0.195 — 2026-11-25

### Изменено
- Резервная копия — в одно нажатие. После первой копии с паролем программа
  помнит ключ пароля копий на этом устройстве (его нельзя выгрузить), и
  «Сделать копию» — одна кнопка без поля пароля. Раз в 30 дней она снова
  спросит пароль, как автокопия, — чтобы он не забылся. Сменили пароль или
  нажали «Забыли пароль?» — снова форма. Раньше пароль спрашивался при
  каждой ручной копии (решение человека 2026-11-25 вместо решения
  2026-10-12). Копия для клиента, восстановление и коды передачи пароль
  спрашивают, как прежде.
- Формат данных не менялся: копия, сделанная в одно нажатие, открывается
  тем же паролем копий и прежними версиями.

## 0.0.194 — 2026-11-25

### Исправлено
- «Вставить» в Chrome и Edge ставит курсор в поле кода и тогда, когда
  браузер не успел поставить его в самом нажатии: ещё раз — следующим
  кадром. Сборка 0.0.193 до людей не дошла — на этом её остановила проверка
  перед выкладкой.
- Формат данных не менялся.

## 0.0.193 — 2026-11-25

### Изменено
- «Вставить» на экране «Другое устройство» в Chrome, Edge и других браузерах
  на Chromium больше не читает буфер обмена само: оно ставит курсор в поле
  кода и подсказывает — Ctrl+V, на Mac Cmd+V, на телефоне клавиатура сама
  предложит скопированное. Причина: разрешение читать буфер, данное в Chrome
  один раз, остаётся за сайтом, и код сайта мог бы читать буфер — с чужими
  паролями и кодами — уже без нажатия. Кто раньше разрешал Kvartik читать
  буфер, может убрать это разрешение в настройках сайта (значок у адреса).
  В Safari и Firefox «Вставить» читает буфер, как прежде: там каждое чтение
  подтверждается заново.
- Формат данных не менялся.

## 0.0.192 — 2026-11-25

### Исправлено
- Новое устройство без своего пароля копий, восстановив копию, берёт её
  пароль себе со своей солью, а не с солью файла. Файлом бывает автокопия
  другого компьютера, а её соль — соль ключа, который тот компьютер держит
  на диске: ручные копии нового устройства (бухгалтеру, в почту) открыл бы
  тогда и ключ из профиля браузера того компьютера. Пароль тот же —
  меняется только, чем он защищён. Найдено ревью задачи 124; так было с
  первых автокопий (0.0.72).
- Формат данных не менялся.

## 0.0.191 — 2026-11-25

### Изменено
- «Из папки автокопий…» восстанавливает самую свежую автокопию каждого
  устройства, а не одну: если в одну папку облака пишут два компьютера,
  лягут правки обоих. Пароль спрашивается один раз — копию второго
  компьютера программа сначала открывает тем же паролем, — а итог называет,
  копии каких устройств легли. Копия компьютера, на котором месяц не
  работали, не ложится, а часы, убежавшие вперёд, этот месяц не сдвигают.
  Если облако скачало не все части чьей-то копии, программа называет, каких
  нет, и просит до них здесь не выпускать.
- Пока на экране «Другое устройство» идут QR-коды, экран телефона не гаснет:
  раньше он гас посреди круга через полминуты без касания. Когда код
  приняли, вы ушли с экрана или прошло три круга (не меньше двух минут),
  экран снова гаснет как обычно — оставленный телефон запрётся сам.
- QR-код на весь экран закрывается сам, когда пришла квитанция «принято»,
  а клавиша Tab не уводит из него фокус на кнопки, которых не видно.
- Сколько весят файлы книги и логотипы, которых не нёс код, программа
  говорит в мегабайтах с десятыми, а не «130 161 КБ из 1 023».

### Исправлено
- Встречный код «Передать изменения отсюда обратно» больше не возвращает
  первому устройству его же сегодняшние правки — только то, что сделано
  здесь. Если здесь нового нет, программа так и говорит, а не показывает
  код с тем же самым. Встречный код больше предела называет путь — копию
  файлом — с кнопкой, а не советует выбрать день, которого у него нет.
- Встречный код того же охвата, что принятый: бухгалтер с несколькими ИП,
  принявший код одного ИП, отвечает кодом только этого ИП. Раньше он
  отвечал кодом всех своих ИП, и у того, кто прислал код, без вопроса
  ложились чужие ИП конторы.
- Файлы книги больше, чем передают QR-коды (например, 50 файлов на 127 МБ):
  после квитанции «принято» сразу одна главная кнопка «Отправить копией
  файлом», а кнопки серии кодов, которая всё равно отказала бы, нет. Раньше
  рядом стояли две главные кнопки, а слова «передайте их следом кодом
  файлов» спорили с красным «не помещается».
- Формат данных не менялся.

## 0.0.190 — 2026-11-24

### Добавлено
- «Из папки автокопий…» на экране копии (Chrome и Edge на компьютере):
  выбираете папку «Kvartik», куда пишет автокопия, или папку, где она
  лежит, — и ложится самая свежая автокопия со всеми частями, с паролем
  один раз. Раньше нужный файл приходилось искать среди копий за неделю
  и выбирать каждую часть руками. Самая свежая — по времени записи файла,
  а не по дню в имени: если в одну папку облака пишут два компьютера,
  ляжет та копия, что записана позже. Папку программа только читает.
- Формат данных не менялся.

## 0.0.189 — 2026-11-24

### Добавлено
- Обмен с другим устройством — в обе стороны за один сеанс: устройство,
  принявшее код, под квитанцией предлагает «Передать изменения отсюда
  обратно» — код своих изменений тем же ключом, без второго пароля. На
  первом устройстве его снимают или вставляют там же, где квитанцию, и он
  ложится, как любой принятый код. Раньше для обратного пути нужно было
  начинать всё заново с другой стороны и снова вводить пароль.
- Встречный код не несёт обратно то, что только что пришло, — только
  изменения этого устройства. Квитанции на него нет, поэтому следующий
  обычный код с этого устройства возьмёт эти изменения ещё раз: так ни одно
  не потеряется, если встречный код так и не сняли. Файлы книги и логотипы
  встречный код, как и обычный, не несёт — их передаёт код файлов
  с «Передать отсюда» или копия файлом.
- Формат данных не менялся.

## 0.0.188 — 2026-11-24

### Добавлено
- QR-коды на «Другом устройстве» — на весь экран: кнопка под кодом
  открывает его во всё окно на белом, как можно крупнее, с подписью круга
  и советом поднять яркость — камера другого устройства читает такой код
  с метра. «Свернуть» и Escape возвращают его на место.
- Формат данных не менялся.

## 0.0.187 — 2026-11-24

### Изменено
- Итог восстановления копии, принятого кода и готового кода — словами по
  видам: «Готово. Легло: счета и акты — 14, клиенты — 3, записи книги — 40»
  вместо «новых записей — 57, обновлено — 0»: по таким словам видно, что
  именно пришло. Сколько записей уже было здесь без изменений — отдельной
  фразой, а если нового не было вовсе, так и сказано.
- Формат данных не менялся.

## 0.0.186 — 2026-11-24

### Изменено
- Файлы книги и логотипы на «Другом устройстве» — без отдельного шага:
  когда квитанция говорит, что код принят, окно сразу называет, сколько
  файлов он не нёс, и код файлов становится главной кнопкой.
- Файлов больше, чем вмещает серия кодов, — одна кнопка «Отправить копией
  файлом»: экран копии открывается с готовой ручной копией, без второго
  ввода пароля — его только что ввели для кода. На iPhone её главная
  кнопка — «Отправить или сохранить в „Файлы“».
- Формат данных не менялся.

## 0.0.185 — 2026-11-24

### Исправлено
- Перенос из вкладки Safari в установленную программу больше не советует
  «выберите день позже», когда данных больше, чем вмещает код: так переехало
  бы только новое, а старое Safari стёр бы, если во вкладку долго не
  заходить. Теперь окно ведёт на копию файлом — с ней переедут и файлы
  книги, — а слова о переносе прямо говорят, что файлы книги и логотипы
  кодом не переезжают.
- Пароль, показанный флажком «Показать пароль», уходит из формы снова
  скрытым: открытым текстом браузер мог запомнить фразу как обычный ввод.
- Восстановление копии для клиента больше не предлагает менеджеру паролей
  «Обновить пароль» записи копий: пароль такой копии разовый, и согласие
  заменило бы в менеджере пароль копий чужим. Окно узнаёт её по имени файла.
- «Последний обмен» в профиле ставится, когда код приняли — квитанцией
  у отправителя и приёмом у получателя, — а не когда код просто сделан:
  код, который никто не снял, обменом не был.

### Изменено
- Перенос в программу на том же iPhone — одной кнопкой «Скопировать весь
  код» вместо копирования кусков по одному. Карточку переноса на главном
  экране можно скрыть, а после первого кода переноса она уходит сама.
- Формат данных не менялся.

## 0.0.184 — 2026-11-24

### Добавлено
- Части копии можно выбрать разом — или перетащить файлы на экран копии на
  компьютере: они ложатся по очереди, пароль спрашивается один раз, а итог —
  один на все. Не легла какая-то — окно называет её файл и следующие не
  трогает. Раньше части выбирали по одному файлу.
- «Другое устройство» начинается с выбора — «Передать отсюда» или «Принять
  сюда», — и дальше на экране только выбранный путь с одной главной кнопкой:
  раньше оба шли подряд, «Принять» — на полтора экрана ниже, и главных
  кнопок было две. В пустой программе — сразу «Принять».
- Код текстом уходит в мессенджер кнопкой «Отправить» — через меню
  «Поделиться», где оно есть, — а на другом устройстве вставляется кнопкой
  «Вставить», и квитанция тоже.
- У полей пароля — «Показать пароль», а формы пароля копий понятны менеджеру
  паролей браузера: он сохранит длинный пароль копий и подставит его на
  другом устройстве. У копии для клиента этого нет: её пароль разовый.
- Новое устройство можно завести и без файла: пустой экран копии ведёт на
  «Другое устройство», а первый запуск — кнопкой «Перенести с другого
  устройства». На iPhone, iPad и Mac, когда в браузере уже есть данные,
  карточка на главном экране ведёт перенести их в установленную программу
  кодом: она их не увидит.
- Строка «Другое устройство» в профиле называет день последнего обмена.

### Изменено
- Что войдёт в код — одной строкой («Войдёт новое с прошлой передачи:
  изменения с …»), а выбор дня — под «Настроить»; у готового кода сказано,
  сколько в нём QR-кодов и сколько идёт их круг. Под новым паролем на
  «Другом устройстве» — слова о коде, а не о копии.
- На iPhone и iPad главная кнопка готовой копии — «Отправить или сохранить
  в „Файлы“», а «Сохранить» — второй: скачанное на телефоне теряется
  в загрузках. Готовая копия встаёт на место формы пароля, а собрать её
  снова можно ссылкой «Сделать копию заново».
- Длинные пояснения на экранах копии и «Другого устройства» короче: первая
  строка видна, остальное — под «Подробнее»; что до остальных частей копии
  здесь не выпускать, видно и так.
- Формат данных не менялся: копии этой версии открывают и прежние.

## 0.0.183 — 2026-11-24

### Исправлено
- Копия частями больше не выглядит восстановленной, когда легла только
  одна часть. Раньше после части 2 из 2 экран говорил «Готово: новых
  записей — 14» и «восстановлены: 2» — это был номер легшей части, а
  читался он как «две из двух», — и человек, решив, что копия легла вся,
  мог стереть прежнее устройство без части 1, где лежат документы, книга
  и клиенты. Теперь итог части начинается словами «Легла часть 2 из 2», под
  ним — какая часть осталась и в каком она файле («Осталась часть 1 —
  файл с „1of2“ в имени»), а когда легли все — «Копия восстановлена
  целиком».
- Легшие части программа помнит на устройстве: части, положенные в разные
  заходы, после ухода с экрана копии или после перезагрузки страницы,
  складываются, а не начинаются заново. Пароль, как и раньше, второй раз
  не спрашивается, только пока открыт экран копии.
- Вопрос «Где выпускать счета и акты дальше» у копии частями, легшей
  в пустую программу, встаёт, когда легли все её части, а не после первой:
  счёт, выпущенный до части с документами, повторил бы их номер.
- На экране «Другое устройство» QR-коды перестают идти по кругу, когда
  квитанция того устройства говорит, что код принят, — и после возврата на
  экран тоже, — а «Готово, убрать код» становится главной кнопкой. Под
  кодами сказано, когда круг кончится; у кода файлов, у которого квитанции
  нет, — что круг части идёт, пока она на экране.
- По-армянски слова о части копии больше не пишут «1-րդ» вместо порядкового
  «1-ին»: номер части — «մաս 1՝ 2-ից».
- Формат данных не менялся.

## 0.0.182 — 2026-11-24

### Изменено
- В программе ничего не изменилось: в тесты лёг образец копии формата 27,
  сделанный окном 0.0.182 поверх образца 0.0.171, но с выдуманным ИНН
  (ՀՎՀՀ) вместо прежнего настоящего — в профиле, списке ИП, клиенте,
  реквизитах выпущенных документов и ключах «Стандарт» и «Pro», переподписанных
  парой проб тестов (решение человека 2026-11-23, задача 121).

## 0.0.181 — 2026-11-23

### Добавлено
- Резервная копия больше 128 МБ — например, у торговли с фото чека на каждую
  покупку за год — больше не упирается в предел: программа делит её на
  несколько файлов, частей, каждый не больше 128 МБ. Раньше такую копию
  программа не делала вовсе, и данные жили только в браузере, который может
  стереть их сам. На экране копии — ссылка на каждую часть, с номером в имени
  файла (`kvartik-2026-11-23-1of3.json`), а сделанной копия считается, когда
  отданы все части. Автокопия кладёт части дня рядом в свою папку, а прежнюю
  копию того же дня убирает целиком.
- Части восстанавливаются по одной и в любом порядке: каждая — копия сама
  по себе, записи без файлов книги идут первыми, а профиль ИП — в каждой,
  поэтому копию чужого ИП программа узнаёт по любой части. Окно говорит, какая
  это часть, какие уже легли и что до остальных выпускать счета и акты здесь
  не стоит, а следующую часть той же копии, пока экран копии открыт, кладёт
  без повторного пароля.

### Изменено
- Под днём последней копии — сколько весят файлы книги и вся копия
  и в скольких она файлах. Предупреждения «до предела недалеко» больше нет:
  тупика у большой копии больше нет.
- Формат данных 27: в шапке файла копии частями — номер части, сколько их
  и общий идентификатор копии. Копию этой версии прежние не откроют и скажут
  почему, прежние копии открываются.

## 0.0.180 — 2026-11-23

### Исправлено
- В программе ничего не изменилось: на Windows git выдавал файлы правил
  `.claude/rules/` из 0.0.179 с концами строк CRLF, и с такими их шапку
  `paths:` не узнавала проверка правил, а может быть, и Claude Code — тогда
  файл грузился бы в каждую сессию; теперь они всегда с LF; формат данных
  не менялся.

## 0.0.179 — 2026-11-23

### Изменено
- В программе ничего не изменилось: правила работы над кодом (`CLAUDE.md`)
  сокращены с 3 402 строк до 384 без потерь — подробности дословно
  разнесены по файлам `.claude/rules/`, и каждый грузится, только когда
  работа касается его области; в README «Статус» — тремя короткими
  списками, с картинкой программы и ссылкой на kvartik.com; формат
  данных не менялся.

## 0.0.178 — 2026-11-23

### Изменено
- В программе ничего не изменилось: в тестах программы вместо настоящих
  ИНН (ՀՎՀՀ) индивидуальных предпринимателей из государственного реестра
  и номера их регистрации — выдуманные: репозиторий публичный, а ИНН ИП —
  номер человека; формат данных не менялся.

## 0.0.177 — 2026-11-23

### Исправлено
- На компьютере, где работает «перелистывание» подписи под мышью, у кнопки
  с подписью в три строки — армянская «Ակտ այս հաշվի համար» в карточке
  документа — под надписью была видна вторая её копия, а под мышью сверху
  торчала последняя строка. Копия подписи теперь появляется только под мышью
  и уезжает дальше трёх строк: кнопка выглядит как надо и в покое, и под
  мышью. То же у кнопок лендинга.
- Формат данных не менялся.

## 0.0.176 — 2026-11-23

### Добавлено
- На kvartik.com после карточек «Что умеет Kvartik» — «Как это выглядит»:
  полуминутный ролик «новый счёт → выпустить → PDF» на телефоне и снимки
  главной, счёта, книги и налога на языке страницы — на телефоне снимки
  телефона, на компьютере — компьютера. Данные на них — пример (ИП
  с учебным ИНН, клиенты-примеры, настоящие курсы ЦБ), и страница так и
  говорит; отзывов нет — появятся только настоящие, после беты. Снимки
  и ролик приходят, только когда до них долистали, а ролик идёт сам, только
  пока виден, и не идёт у тех, кто просит у системы меньше движения или
  экономит трафик: открытая страница на телефоне потяжелела на 2 КБ.

### Изменено
- Репозиторий публичный, и задания по расписанию — курсы ЦБ на сайт каждый
  день и проверку зависимостей раз в неделю — GitHub выключил бы сам после
  60 дней без коммитов, молча: теперь их каждый день включает отдельное
  задание, а с 50-го дня без коммита оно краснеет, и GitHub присылает
  письмо. Вся история репозитория проверена на секреты — токенов, паролей
  и ключей в ней нет; контрольные коды запросов в ведомства и имена
  сотрудников, принявших заявления, убраны из публичных файлов.
- Три самых больших файла кода разделены: таблица строк — по языкам,
  экран счетов и актов и экран резервной копии — по их частям. В программе
  ничего не изменилось, а главный файл программы стал на 0,4 КБ легче.
- Формат данных не менялся.

## 0.0.175 — 2026-11-22

В программе ничего не изменилось.

### Исправлено
- Крейт `url`, который приходит с Leptos, — версии 2.5.9: в 2.5.8 нашли
  переполнение стека в `Url::origin()` на вложенных адресах `blob:`
  (RUSTSEC-2026-0592, объявлено 2026-11-22). Программа эту функцию не зовёт,
  но проверка зависимостей не пустила бы сборку на сайт.
- Формат данных не менялся.

## 0.0.174 — 2026-11-22

### Добавлено
- Файлы книги и логотипы — экраном «Другое устройство», без файла копии.
  Под показанным кодом — «Передать файлы серией кодов»: фото чеков, PDF
  договоров, логотип профиля и логотипы выпущенных документов, изменённые
  с того же дня, уходят кодом файлов. Он больше обычного и показывается
  частями — «Файлы: код 1 из 3», у каждой свой круг QR-кодов и свой текст, —
  которые листают «Следующий код». На другом устройстве каждую часть
  снимают, как обычный код, в любом порядке, и файлы ложатся, когда собраны
  все, — без второго пароля, если тот же пароль только что открыл код
  изменений. Ложится код файлов только туда, где данные того устройства уже
  есть: снятый раньше кода изменений, он не пишет ничего и просит принять
  сначала код изменений — иначе пустая программа перестала бы быть пустой
  и не спросила бы, где выпускать счета. Раньше файлы переносила только
  копия файлом. Больше 32 частей
  (около мегабайта) — по-прежнему копией файлом: экран так и говорит.
- Код этой версии прежние версии не примут и скажут, что нужна новая.
  Формат данных не менялся.

## 0.0.173 — 2026-11-22

### Добавлено
- Код передачи всех ИП разом. Кто ведёт несколько ИП, на экране «Другое
  устройство» выбирает, чьи изменения передать: всех ИП программы — со
  списком ИП и ключами «Pro» — или только открытого. Раньше список ИП
  и ключи «Pro» переносила только копия файлом, а изменения бухгалтер
  передавал кодом каждого ИП по очереди. Код всех ИП ложится, как копия
  всех ИП: ИП, которого на том устройстве нет, появляется там новым ИП,
  а пустая программа становится программой нескольких ИП. ИП, добавленный
  после выбранного дня, идёт в код всеми своими записями. Код «с дня»
  с ИП, данных которого на том устройстве нет и который добавлен раньше, не
  записывает ничего и называет этот ИП: его остальные данные туда бы не
  пришли — нужен код всех записей. ИП, заведённый на том устройстве своим
  профилем, хоть и с тем же ИНН, — не данные этого: как и код одного ИП.
- Код этой версии прежние версии не примут и скажут, что нужна новая.
  Формат данных не менялся.

## 0.0.172 — 2026-11-22

### Добавлено
- Квитанция в ответ на код передачи. Устройство, принявшее код на экране
  «Другое устройство», показывает квитанцию — одним QR-кодом и текстом,
  под тем же паролем копий. На устройстве, которое сделало код, её снимают
  под его QR-кодами («Снять квитанцию») или вставляют текстом, и экран
  говорит, что код принят и там есть всё, что было здесь до него. Если
  прошлый код так и не сняли, квитанция говорит, с какого дня изменений
  там нет, и этот день сам встаёт в поле «Изменения с этого дня» — и
  в следующий раз тоже. А если с этого устройства туда принимают впервые,
  квитанция так и говорит: было ли там то, что здесь раньше, неизвестно. Раньше пропущенный код видело только принимающее
  устройство, а отправитель не знал, что дошло. QR-код квитанции меньше
  кода: модули крупнее, и камере его снять проще.

### Изменено
- Слова экранов «Другое устройство» и «Резервная копия» о слиянии говорят,
  как оно устроено с 0.0.171: из двух правок одной записи каждое поле
  берётся с того устройства, где его правили позже.
- Квитанцию, снятую вместо кода, и код, снятый вместо квитанции, экран
  называет словами, а не «Это не код Kvartik».
- Формат данных не менялся.

## 0.0.171 — 2026-11-22

### Изменено
- Две правки одной записи на двух устройствах больше не стирают друг друга.
  Раньше из двух правок одного счёта, сделанных между передачами, — оплаты,
  отмеченной на телефоне, и отметки ՊԵԿ, поставленной на компьютере, —
  после передачи кодом или копией оставалась одна, поздняя, а вторая
  пропадала молча. Теперь программа помнит, когда правили каждое поле
  записи, и при слиянии берёт каждое поле с того устройства, где его правили
  позже: оплата и отметка есть на обоих. То, что правится вместе, — валюта
  и цены черновика, страна и ИНН клиента, — и сливается вместе: валюта
  одного устройства с ценами другого дала бы сумму, которой не вводил никто.
  Две правки одного поля — по-прежнему поздняя. Удалённое на одном устройстве и правленное на другом остаётся
  удалённым — вместе с правкой, и восстановить его можно. Выпущенный счёт
  против черновика того же счёта — по-прежнему выпущенный целиком, два
  выпуска одного черновика на двух устройствах — целиком поздний, а файлы
  книги и логотипы сливаются целиком, как раньше. Записи, сделанные прежними
  версиями, сливаются, как раньше, пока их не поправят в этой.
- Формат данных 26: у каждой правленной записи — моменты правки её полей.
  Копию этой версии прежние не откроют и скажут почему; прежние копии
  открываются.

## 0.0.170 — 2026-11-22

В программе ничего не изменилось. Изменился сайт:

### Добавлено
- Страница «Налог с оборота — ставки и сроки» на трёх языках
  (kvartik.com/tax/, /ru/tax/, /en/tax/): ставки всех строк налога
  с оборота с вычетом расходов и нижним пределом, порог оборота за год,
  сроки всех ИП на налоге с оборота до конца следующего года, пример
  расчёта для IT с оборотом 3 млн ֏ в квартал и правило курса ЦБ для дохода
  в валюте. У каждого числа — статья Налогового кодекса ссылкой на arlis.am
  и день сверки. Числа берутся из того же файла правил, по которому считает
  программа, а пример считает тот же расчёт, что калькулятор. Такие страницы
  поисковики и ИИ-ответы находят по вопросам ИП и цитируют.
- На главной странице сайта — карточка, ведущая на эту страницу, а в подвале
  каждой страницы — ссылка на неё.

## 0.0.169 — 2026-11-22

В программе ничего не изменилось. Изменился сайт:

### Добавлено
- Страницы kvartik.com на трёх языках описывают программу для поисковиков
  и ИИ-ответов (ChatGPT, Copilot, Gemini, Алиса) разметкой schema.org: что
  это за программа, на каких языках, что умеет, ключи «Стандарт» и «Pro»
  с ценами и страницей «Купить», кто продаёт. Поисковик и ИИ больше не
  угадывают это по тексту страницы. Звёзд рейтинга в выдаче Google это не
  даёт: ему нужны оценки и отзывы, а выдумывать их программа не станет.
- После каждой выкладки сайт сам сообщает Bing, Яндексу и другим
  поисковикам протокола IndexNow, какие страницы изменились, и они
  перечитывают их сразу, а не когда дойдёт очередь. Уходят только адреса
  страниц сайта — данных людей там нет.

## 0.0.168 — 2026-11-21

### Добавлено
- На экране копии под днём последней копии — сколько весят в ней файлы
  книги (фото чеков, PDF договоров) и сколько из них — файлы, убранные из
  записей: убранный файл тоже хранится и идёт в копию. Рядом — сколько весит
  вся копия из 128 МБ, больше которых программа копию не делает; с трёх
  четвертей предела строка — предупреждением. Раньше это становилось видно,
  только когда копия уже отказывала.

### Исправлено
- Когда копия выходит больше 128 МБ, программа больше не советует убрать из
  книги лишние файлы: убранный файл хранится и идёт в копию, и совет не
  уменьшал её ни на байт. Теперь она называет, сколько в копии весят файлы
  книги и убранные из них, и что делать — написать продавцу: копию такого
  размера программа пока делать не умеет.
- Формат данных не менялся.

---

## 0.0.167 — 2026-11-21

### Изменено
- У кого в программе несколько ИП, выпуск счетов и актов в «Настройках»
  включают и выключают у каждого ИП отдельно: бухгалтер выключает выпуск
  у ИП, который выписывает счета сам на своём устройстве, и оставляет его
  у остальных, — раньше выключался выпуск сразу у всех ИП. «Сделать у всех
  ИП так же» отдаёт выбор открытого ИП всем. У кого ИП один и в вопросе
  после копии, легшей в пустую программу, выбор, как раньше, — у всех ИП
  устройства. Вкладка с прежней версией, пока она не обновилась, не
  выпускает ни у одного ИП, если выпуск выключен хоть у одного: номера
  двух устройств не повторятся и в ней.

### Исправлено
- Копия всех ИП, легшая в пустую программу не целиком, теперь тоже
  спрашивает, где выпускать счета и акты дальше, — сразу, под словами
  о сбое, и после повтора на том же экране. Раньше вопроса не было ни там,
  ни там, и второе устройство продолжало выпускать номера, которые выдаёт
  первое.
- Формат данных не менялся.

---

## 0.0.166 — 2026-11-21

### Добавлено
- Экран «Другое устройство» в профиле: изменения переходят с одного вашего
  устройства на другое без файла и без интернета. Одно устройство делает
  код — изменения с выбранного дня (по умолчанию — с дня прошлого кода,
  а первый код — все записи) или все записи — под паролем копий и показывает его
  QR-кодами по кругу и текстом; другое снимает QR-коды камерой («Снять
  QR-код») или вставляет текст, присланный себе в мессенджер или почту,
  вводит пароль копий — и записи ложатся, как копия: из двух версий записи
  остаётся более поздняя, удалённое удаляется и там, а выпущенный документ
  в черновики не возвращается. Файлы книги и логотипы в код не входят — их
  переносит копия файлом, и код говорит, сколько их. Если код начинается
  позже, чем принятое с того устройства прежде, — прошлый код, видно, не
  сняли, — экран называет дни и что сделать; код другого ИП, код этого же
  устройства, код новой версии и неверный пароль — тоже словами, а код
  с изменениями ложится только туда, где уже есть данные того устройства:
  иначе остальное туда не пришло бы никогда. Код всех
  записей, принятый в пустую программу, заводит второе устройство без
  файла и спрашивает, где выпускать счета и акты дальше; на экран ведут
  строка «Другое устройство» в профиле и слова о нём в настройках.
- Формат данных не менялся: код ни в базу, ни в копию не ложится, а копию,
  сделанную этой версией, прежние открывают, как раньше.

---

## 0.0.165 — 2026-11-21

### Изменено
- Политика конфиденциальности — в новой редакции, от 22.11.2026: в п. 5
  появился абзац о письмах и сообщениях с отзывами, вопросами
  и предложениями — продавец использует их только для ответа и чтобы
  исправить и улучшить программу, передаёт только почтовому сервису
  и Telegram, через которые они идут, и удаляет через год после ответа;
  пароль копий и файл копии в них присылать не нужно. С 0.0.164 такие
  письма зовёт страница «Отзывы и предложения», а прежняя редакция
  политики их не называла. Редакция от 21.11.2026 остаётся на сайте по
  своему адресу; день новой — 22.11.2026, потому что редакция от
  сегодняшнего дня уже есть, а у каждой прежней свой адрес по дню.
- Формат данных не менялся.

## 0.0.164 — 2026-11-21

### Добавлено
- На сайте — страница «Отзывы и предложения» на трёх языках: куда написать
  о найденной ошибке или о том, как сделать программу удобнее. «Написать
  письмо» открывает вашу почту с темой и строками, которые останется
  дополнить, — первой идёт версия программы и где её найти: без версии
  ошибку не повторить. Рядом — Telegram продавца и адрес почты словами,
  если почтовая программа не открылась; ниже — что приложить (устройство
  и браузер, шаги, снимок экрана) и чего не присылать: пароль копий и сам
  файл копии — в нём все ваши данные. Страница сама ничего не отправляет.
  На неё ведут экран «О программе» (новой вкладкой) и низ каждой страницы
  сайта.
- Формат данных не менялся.

## 0.0.163 — 2026-11-21

### Изменено
- На экране «Сроки» у общего календаря появилась кнопка «Скопировать
  адрес»: им подписываются в Google Календаре и Outlook, и теперь его не
  нужно выделять руками. В подсказке — где подписаться в Outlook.
- На Windows кнопки «Подписаться на общий календарь» больше нет — ни
  в программе, ни на сайте. Такую ссылку там открывает Outlook, а он,
  по жалобам людей, берёт подписку по незащищённому соединению, и в чужом
  Wi-Fi в календарь могли бы подложить поддельные события от имени
  Kvartik. Подписываются там адресом, который начинается с `https://`.
  На iPhone, iPad, Mac и Android кнопка осталась.
- Формат данных не менялся.

## 0.0.162 — 2026-11-21

### Изменено
- Попробовать программу теперь можно с пробным ключом на 30 дней вместо
  14 дней без ключа: продавец присылает его бесплатно на ИНН вашего ИП, так
  что он знает каждого, кто пробует. На экране «Лицензия» кнопка «Написать
  продавцу» открывает письмо, где уже вписаны ИНН и имя ИП из профиля
  и слова согласия с условиями. Вопросы можно задать в Telegram. Пробный
  ключ — обычный ключ, и его читают все версии программы с 0.0.60.
- Без ключа выпуск новых счетов и актов и числа для расчёта закрыты,
  а данные, черновики, книга, налог на экране, PDF выпущенных документов,
  выгрузка и копия работают, как и раньше. Это не «срок кончился»: запуск
  не уводит на экран лицензии, а метка в меню спокойно зовёт за пробным
  ключом. В первых шагах после реквизитов появился шаг «Пробный ключ».
  Форма документа и числа для расчёта ведут к нему кнопкой «Получить
  пробный ключ».
- Пробный период без ключа, начатый не позже 21.11.2026, идёт до своего
  конца, как обещала прежняя редакция условий, а новых таких периодов нет.
  Окна «пробный период подходит к концу» больше нет — о сроке говорит
  метка.
- ИНН больше не уходит на сервер: сверки пробного периода по ИНН,
  согласия на неё и записей сервера больше нет, а записи, которые программа
  хранила на устройстве о согласии и вопросах к серверу, она стирает сама.
  Сводка «ИП в программе» открыта с ключом «Pro», в том числе пробным.
- Условия лицензии и политика конфиденциальности — в редакции от
  21.11.2026: п. 3, 4.4 и 6 условий и «Коротко», п. 2, 3, 5 и 6 политики.
  Прежние редакции остаются по своим адресам.
- Формат данных не менялся: копию этой версии откроют и прежние.

## 0.0.161 — 2026-11-20

### Исправлено
- Ключ ИИ-помощника — только тот, что вписан в самом помощнике: программа
  больше не передаёт ему ключ, подключённый в 0.0.158–0.0.159, а стирает его
  у себя. Иначе испорченная библиотека в программе могла бы подставить
  помощнику, у которого своего ключа нет, чужой ключ, и ваш вопрос ушёл бы
  в чужую учётную запись. Если ключ не успел переехать в помощника в 0.0.160,
  помощник попросит вписать его заново. И вписать что-либо в поле вопроса
  программа может теперь, только когда вы сами нажали в помощнике «Добавить
  мои данные».

Формат данных не изменился: копию 0.0.161 открывают и прежние версии.

## 0.0.160 — 2026-11-20

### Изменено
- ИИ-помощник открывается своей страницей `ai.kvartik.com` внутри программы:
  ключ, вопрос и разговор — в ней, и к поставщикам ИИ ходит только она, а
  программа с вашими данными снова ходит только к своему сайту. Даже
  испорченная библиотека в программе теперь не сможет отправить ваши данные
  поставщику ИИ, а вопрос уходит, только когда вы сами нажали «Спросить».
  Ключ, подключённый в 0.0.158–0.0.159, переезжает в помощника сам при
  первом открытии. Помощник работает только с интернетом: без сети экран
  так и говорит и предлагает загрузить его снова.

Формат данных не изменился: копию 0.0.160 открывают и прежние версии.

## 0.0.159 — 2026-11-20

### Исправлено
- Ключ Gemini нового вида ИИ-помощник узнаёт: AI Studio выдаёт теперь ключи,
  которые начинаются с «AQ.», а не с «AIza», и под полем такого ключа больше
  нет слов, что он не похож на ключ API, — ключ верный, и вопросы с ним
  уходят.

Формат данных не изменился: копию 0.0.159 открывают и прежние версии.

## 0.0.158 — 2026-11-20

### Добавлено
- ИИ-помощник — экран в разделе «Налог»: вопрос о налогах, сроках и отчётах
  задают своему ИИ — Claude, ChatGPT, Gemini или Grok — по своему ключу API,
  без нашего сервера. Вопрос уходит из браузера прямо выбранному поставщику,
  и платит за ответы человек ему, по его ценам; ключ хранится только на этом
  устройстве и в резервную копию не идёт, а «Убрать ключ» стирает его. Вместе
  с вопросом модель получает справку — файл правил налогов, по которому
  считает программа, с законами и статьями, — поэтому отвечает теми же
  числами и со ссылками на arlis.am. Ни ИНН, ни имени, ни сумм в вопросе нет,
  пока их не впишут сами, а «Добавить мои данные» вписывает в поле режим,
  коды деятельности, день регистрации, гражданство и статус проживания из
  профиля — их видно до отправки. Ответ виден по мере того, как его пишет
  модель, — без звёздочек разметки, а адреса закона, ՊԵԿ и ЦБ в нём
  нажимаются; «Остановить» обрывает ответ сразу, даже пока поставщик ещё не
  начал отвечать, а разговор из прежних вопросов продолжается, пока не нажать
  «Новый разговор» или не закрыть окно — хранить его программа не хранит.
  Под полем ключа — совет завести для Kvartik отдельный ключ и ограничить его
  траты, если поставщик это позволяет. Неверный
  ключ, неизвестную модель, предел частоты или кончившиеся деньги у
  поставщика, обрыв связи окно называет словами — и словами самого
  поставщика. Ответ ИИ — не консультация: так и написано над разговором,
  а суммы налога по-прежнему считает программа.

### Изменено
- Условия лицензии и политика конфиденциальности — в новой редакции, от
  20.11.2026: политика говорит, что и кому уходит, когда спрашивают
  ИИ-помощника (п. 2), а условия — что его ответы пишет модель поставщика
  и это не налоговая консультация (п. 8). Прежние редакции остаются на сайте
  по своим адресам. Слова согласия, которые просит написать страница
  «Купить», — с новой датой.
- Настройки безопасности сайта пускают программу, кроме kvartik.com, ещё на
  четыре адреса — те, куда ИИ-помощник отправляет вопрос, и только они.

Формат данных не изменился: копию 0.0.158 открывают и прежние версии. Ключ
ИИ — запись устройства, в копии его нет.

## 0.0.157 — 2026-11-19

### Добавлено
- Работа с двух устройств — без сервера, копией в обе стороны: сделали копию
  на одном и восстановили на другом, и обратно, — и на обоих всё, что сделано
  на обоих: восстановление и раньше сливало копию с тем, что уже есть, и ничего
  не стирало. Номер документа программа выдаёт по своей базе, поэтому два
  устройства, выпускающие порознь, выдали бы одинаковые номера. Теперь
  в «Настройках» — «Выпускать здесь счета и акты»: на устройстве, где выпуск
  выключен, форма вместо «Выпустить» говорит, где выпуск, и сохраняет
  черновик, а повторяющийся счёт не создаёт там черновик месяца — его создаст
  устройство, которое выпускает, и после слияния копий черновиков не станет
  два. Оплаты, доходы и расходы, налог и PDF выпущенных работают там, как
  всюду. Выпуск — настройка устройства, а не данных: в копию она не идёт.
- Копия, восстановленная в пустую программу, — так заводят второе
  устройство — спрашивает, где выпускать дальше: «Выпускать здесь» или «Там,
  где сделали копию». Без ответа выпуск остаётся, как был.
- Если два устройства уже выпустили документы с одним номером, над списком
  документов — какие номера повторяются и ссылка на настройки: номер
  выпущенного не меняется, а новых совпадений выпуск на одном устройстве
  не даст.
- В копии есть правки позже, чем сейчас на часах этого устройства, больше чем
  на десять минут, — после восстановления окно говорит, что часы одного из
  устройств идут неверно: пока они расходятся, из двух правок одной записи
  остаётся сделанная по часам, которые спешат.

### Исправлено
- Восстановление копии больше не возвращает выпущенный счёт или акт
  в черновики. Черновик, перенесённый копией на другое устройство и выпущенный
  там, а на прежнем поправленный или удалённый позже, при следующем слиянии
  становился снова черновиком — без номера и дохода в книге, и номер мог
  выдаться второй раз. Теперь выпущенный документ остаётся выпущенным, откуда
  бы ни пришла копия.
- После восстановления копии черновики повторяющихся счетов не создаются
  сразу: их создаёт следующее открытие программы. Иначе на новом устройстве
  черновик месяца появлялся раньше, чем окно успевало спросить, где выпускать.

### Изменено
- На экране лицензии и в ответах страницы «Купить» о других устройствах —
  что восстановление сливает копию и ничего не стирает, а выпуск на остальных
  устройствах выключается в настройках.
- Формат данных не менялся: прежние версии открывают копии этой, а выключенный
  выпуск — запись устройства, а не базы.

## 0.0.156 — 2026-11-19

### Изменено
- Свои цвета из настроек — с первого кадра, ещё до того, как программа
  запустилась. У кого свой фон тёмный, а устройство в светлой теме, каждое
  открытие начиналось с кремового кадра — до рабочего экрана, около секунды,
  а на первом заходе телефона и дольше. Теперь программа держит копию палитры
  в своём кэше, а service worker отдаёт страницу уже со ссылкой на неё — без
  своего скрипта на странице и без запроса в сеть; полосы прокрутки первого
  кадра — тоже в тон палитре. Самый первый заход и браузер без service worker,
  как и раньше, — в цветах программы, пока она не запустилась, а у кого свои
  цвета выбраны в прежней версии, копия появится при первом открытии этой.
  Задача 89 закрыта.
- Формат данных не менялся: копия палитры — в кэше сайта на этом устройстве,
  а не в базе и не в резервной копии.

## 0.0.155 — 2026-11-18

В программе ничего не изменилось: браузерный тест ключа «Pro» ждёт карточку
введённого ключа — «без ИНН», число мест, — а не читает экран сразу после
слов о вводе. Карточку окно рисует, когда перечитает ключи конторы, чуть
позже слов; в CI Firefox тест её не застал и задержал выкладку 0.0.154.

## 0.0.154 — 2026-11-18

### Изменено

- При первом заходе программа открывается быстрее — на медленном мобильном
  интернете примерно на четверть секунды. Хостинг сжимал её код слабо, и
  каждый новый человек скачивал главную часть программы на 49 КБ больше
  нужного; теперь сайт отдаёт заранее сжатый плотнее код всех частей
  программы, а установка для работы без сети скачивает на пятую часть
  меньше.

## 0.0.153 — 2026-11-18

### Исправлено

- Ссылка «Политика конфиденциальности» в просьбе о согласии на сверку ИНН —
  на экране «Лицензия» и перед выпуском документа в пробный период — была
  синей, цветом браузера, а не ссылок программы. Теперь она такого же цвета,
  как остальные ссылки.

## 0.0.152 — 2026-11-18

### Добавлено

- Пробный период больше не начинается заново в другом браузере, на другом
  устройстве или после очистки данных, если в профиле указан ИНН: с вашего
  согласия сервер Kvartik помнит первый день пробного периода на этом ИНН.
  Хранит он не сам номер, а его отпечаток — 3 года, без IP-адреса и без
  данных программы. Согласие спрашивается один раз — перед первым выпуском
  счёта или акта в пробный период и на экране «Лицензия»; пока его нет,
  выпуск в пробный период ждёт, а черновик сохраняется. Отозвать согласие
  можно там же, кнопкой «Отозвать согласие»: запись на сервере удаляется.
  Без ИНН в профиле и с ключом всё как раньше, а без сети программа
  работает по-прежнему.
- Под полем ИНН в профиле — строка о том, что пробный период сверяется по
  ИНН с сервером Kvartik.
- Экран «Лицензия» говорит, если пробный период на этом ИНН уже начинали
  в другом браузере или на другом устройстве: поэтому он короче 14 дней.

### Изменено

- Новые редакции условий лицензии (п. 3) и политики конфиденциальности
  («Коротко», п. 2, 3 и 6) — от 18.11.2026: пробный период считается и по
  ИНН, а ИНН с вашего согласия уходит на сервер Kvartik. Прежние редакции —
  условия от 17.11.2026 и политика от 09.11.2026 — остаются на сайте по своим
  адресам. Слова согласия на странице «Купить» — с новой датой.
- Формат данных не изменился: копию, сделанную этой версией, открывают
  и прежние.

## 0.0.151 — 2026-11-18

### Добавлено

- Ключ «Pro» можно выдать без ИНН — подарком бухгалтеру на пробу, когда его
  ИНН неизвестен: на экране лицензии у такого ключа написано «без ИНН»,
  а ИП он открывает столько, сколько в нём мест. Продаваемые ключи
  по-прежнему выдаются на ИНН покупателя.

## 0.0.150 — 2026-11-17

В программе ничего не изменилось: браузерный тест счёта и акта ждёт карточку
именно аннулируемого счёта и нажимает «Аннулировать» в ней, а не первую такую
кнопку в странице. На занятом раннере CI переход «назад» из карточки акта
обработался позже нажатия строки счёта, тест нажал кнопку ещё в карточке акта
и задержал выкладку 0.0.145–0.0.149.

## 0.0.149 — 2026-11-17

### Исправлено

- Предупреждение о расчётном документе, выписанном в квартале раньше
  услуги, больше не встаёт у аннулированного документа: дохода по нему
  программа не считает вовсе, и слова о квартале подтверждения звали бы
  перенести доход отменённой сделки.
- Слова предупреждения называют исключения: у подписок, аренды
  и коммунальных услуг момент поставки свой (НК, ст. 40, ч. 1–3),
  и подтверждение покупателем его не сдвигает. Раньше слова звали перенести
  в квартал подтверждения и доход от подписки.

## 0.0.148 — 2026-11-17

### Добавлено

- Вместо расчётного документа в системе ՊԵԿ можно отметить, что выдан чек
  ККМ: кто работает с ККМ и оказывает услуги населению или торгует
  в розницу, вправе не выписывать «հաշիվ վավերագիր», если покупатель его не
  требует, — чек ККМ сам расчётный документ (НК, ст. 55, ч. 2; ст. 56, ч. 2).
  Такой документ больше не числится «без отметки» и не попадает
  в напоминание на главном экране, а в карточке и истории — «Выдан чек ККМ»
  с днём и номером. Рядом с кнопкой — когда так можно и что физлицу,
  которому возвращают подоходный налог за лечение, учёбу или жильё, нужен
  «հաշիվ վավերագիր»: чек для этого не годится (ст. 147.1); у покупателя
  с ИНН (ՀՎՀՀ) — что это фирма или ИП, а освобождение — только в рознице
  и для населения.
- В выгрузке для бухгалтера на листе документов — новый последний столбец
  «Расчётный документ ՊԵԿ: вид»: в системе ՊԵԿ или чек ККМ.
- Формат данных — 25: копию этой версии прежние версии не откроют и скажут
  почему, а копии прежних версий открываются.

## 0.0.147 — 2026-11-17

### Добавлено

- Под подсказкой курса ЦБ — раскрывающиеся слова «Когда закон берёт другой
  день»: подсказка считает от даты в форме, а закон — от дня, который
  зависит от сделки: у аренды — последний день квартала, у подписок
  и лицензий — последний день месяца или этапа, у процентов — день
  начисления, у ввоза и вывоза товаров — день таможенной декларации или
  пересечения границы, у расчётного документа, подтверждённого покупателем
  раньше окончания услуги, — день подтверждения (НК, ст. 16, 40, 109). Курс
  такого дня человек вводит сам: что это за сделка, программа не знает.
  Сама подсказка не изменилась — курс, опубликованный в предыдущий рабочий
  день, закон берёт во всех этих случаях, кроме обмена валюты.

## 0.0.146 — 2026-11-17

### Добавлено

- Карточка счёта или акта предупреждает, когда расчётный документ в системе
  ՊԵԿ выписан в квартале раньше услуги: если покупатель подтвердил его
  в системе до окончания услуги, момент поставки — день подтверждения
  (НК, ст. 40, ч. 4), и доход относится к кварталу подтверждения, а
  программа считает его по дню услуги — сверьте с бухгалтером. Слова встают
  и пока день выписки только вводят. У покупателя из другой страны —
  в системе ՊԵԿ его нет, — у товаров, аренды, роялти и процентов —
  подтверждение их момент не сдвигает — предупреждения нет.

## 0.0.145 — 2026-11-17

### Исправлено

- В армянском окне на экране «Настройки» под своим цветом написано
  «Վերականգնել», а не «Վերակայել»: прежнее слово — калька с «сбросить»,
  по-армянски так не говорят.

## 0.0.144 — 2026-11-17

### Добавлено

- На сайте продаётся второй тариф — «Pro»: ключ на год на 10 ИП за
  120 000 ֏, по 12 000 ֏ за ИП, для бухгалтера, который ведёт в программе
  несколько ИП. Ключ выдаётся на ИНН (ՀՎՀՀ) покупателя, места достаются ИП
  в том порядке, в каком их добавили, а ИП со своим ключом «Стандарт» места
  не занимает. На странице «Купить» — оба тарифа и сумма каждого, а в письме
  продавцу теперь называют тариф.
- Условия лицензии — в новой редакции, от 17.11.2026: в ней тариф «Pro»
  (п. 1, 2.1, 4.1, 4.2 и 5), и покупать ключи могут и организации. Прежняя
  редакция, от 15.11.2026, осталась на сайте по своему адресу —
  kvartik.com/ru/terms/2026-11-15/, и так же на армянском и английском:
  ключ, оплаченный раньше, действует на условиях дня оплаты.

### Изменено

- На экране лицензии у «Купить ключ» — цены обоих тарифов, а на экране «ИП
  в программе» сказано, что вместо ключа каждому ИП можно взять один ключ
  «Pro».

## 0.0.143 — 2026-11-17

### Изменено

- Ключ «Pro» больше не тратит место на ИП, у которого свой действующий ключ
  «Стандарт»: места сначала получают ИП без своего ключа — в том порядке, в
  каком их добавили, — а у ИП со своим ключом на экране «ИП в программе»
  написано «свой ключ». Раньше такой ИП занимал место, и последнему в списке
  его могло не хватить. Свой ключ, введённый открытому ИП, освобождает место
  сразу.
- Новый ключ «Pro» по умолчанию — на 10 мест: столько будет у тарифа на
  странице «Купить». Выданные раньше ключи открывают столько ИП, сколько
  открывали.

## 0.0.142 — 2026-11-17

### Изменено

- Программа при первом открытии на телефоне готова к работе быстрее —
  2,85 с вместо 3,04 на замере по образцу Lighthouse: экран «Резервная
  копия» больше не скачивается вместе с программой, а загружается, когда его
  впервые открывают, — как экраны счетов, книги, клиентов и профиля. Без
  интернета он открывается так же, из сохранённой программы, а на самом
  экране всё как было; слова о том, сотрёт ли браузер данные сам, видны и пока
  экран загружается.

## 0.0.141 — 2026-11-17

### Добавлено

- Документ продавца «Документ иностранного поставщика со всеми данными по
  закону» у расхода (задача 72) — для подписок, хостинга, рекламы, дизайна,
  консультаций и лицензий на программы у иностранцев. Такие услуги,
  полученные ИП, закон считает оказанными в Армении (НК, ст. 39), и счёта
  с платежом для вычета мало (пост. 547-Ն, п. 2): нужен документ с днём
  выписки и днём оказания, услугой, ценой и у обеих сторон — налоговым
  номером, названием, адресом и подписью (НК, ст. 55, ч. 4 и 13). Когда
  выбран документ иностранного поставщика, форма говорит это словами:
  впишите ИП и ИНН (ՀՎՀՀ) в реквизиты оплаты у сервиса, а такого документа
  нет — выберите «Только банковский платёж», и расход не вычтется. Какой
  документ иностранного сервиса примет ՊԵԿ, закон прямо не говорит, и
  подсказка так и пишет. Подписка — услуга, а лицензия навсегда —
  нематериальный актив, и в вычет она не идёт.
- Расход дохода от аренды или продажи имущества можно отнести к его строке
  и в квартале без самого дохода (задача 96): ссылка «Это расход дохода:
  аренда, проценты, роялти или продажа имущества» в форме расхода открывает
  выбор строки.
  Риелтору платят во II квартале за квартиру, проданную в III, — раньше
  такой расход шёл общим и вычитался: у дизайнера с доходом 1 000 000 ֏
  и риелтором 200 000 ֏ налог выходил 88 000 вместо 100 000. Расход строки
  аренды или продажи имущества не вычитается ни в каком квартале и на
  другие строки не делится. У ИП, который ничего не сдаёт и не продаёт,
  лишнего поля в форме нет — только ссылка.

### Изменено

- «Счёт иностранного поставщика и платёж» остался прежним, но для вычета его
  хватает только за то, что оказано не в Армении, — подсказка у документа
  говорит это. Налог записей, сделанных раньше, сам не изменился; если так
  записана подписка или реклама, проверьте, какой у вас документ.

### Исправлено

- Подсказка у документа продавца говорила о подписках у иностранцев только
  по-русски; теперь — на всех трёх языках, когда выбран документ
  иностранного поставщика.

Формат данных 24 (документ иностранного поставщика со всеми данными):
копию этой версии прежние не откроют и скажут почему, прежние копии
открываются. Налоговые правила — версия 2026.12: документ иностранного
поставщика с данными ст. 55, ч. 4, п. 2, 3 и 7–10, подтверждает вычитаемый расход
с 1 января 2025 года (НК, ст. 55, ч. 13; ст. 258, ч. 6, п. 1); ставки,
сроки и пороги не изменились.

## 0.0.140 — 2026-11-16

В программе ничего не изменилось: глазной прогон и замеры на машине автора
больше не краснеют без причины. С 0.0.138 программа при каждом открытии
спрашивает у сайта файл курсов ЦБ, а кладёт его на сайт выкладка, не
сборка, и серверы прогонов отдавали сайт без него: каждый прогон ловил
в консоли ответ 404 и считал его ошибкой. Теперь они отдают образец файла
курсов, как настоящий сайт, если своего у прогоняемого сайта нет. Людей
это не касалось: на сайт файл курсов кладёт выкладка. Формат данных
и налоговые правила не изменились.

## 0.0.139 — 2026-11-16

### Добавлено

- Файл для системы расчётных документов ՊԵԿ (задача 44): в карточке
  выпущенного документа дохода, в блоке «Расчётный документ в системе ՊԵԿ»,
  — «Файл для системы ՊԵԿ (XML)». Его загружают в системе ՊԵԿ — документы
  об услугах, «Սևագրեր», «Ներբեռնել», — и «հաշիվ վավերագիր» ложится
  черновиком: реквизиты сторон на день выпуска, день услуги и строки услуг
  в драмах — у документа в валюте по его курсу, и итог файла ровно доход
  документа в книге. Единицу измерения программа пишет «հատ», её можно
  поменять в черновике, а вид сделки выбирают там же: какой из видов ՊԵԿ
  у ИП на налоге с оборота, ՊԵԿ прямо не пишет. Сделку больше не нужно
  вводить второй раз, а программа файл никуда не отправляет. Для документа
  о товарах или без вида деятельности, с кодом, который закрывает ваш режим,
  без курса, об услуге в валюте до 1 июля 2026 года (тогда курс брался на
  день выписки), без ИНН (ՀՎՀՀ) сторон или страны покупателя и с текстом
  длиннее, чем берёт система, файла нет, и программа говорит почему.

Формат данных и налоговые правила не изменились.

## 0.0.138 — 2026-11-16

### Добавлено

- Курс ЦБ подсказкой у поля курса (задача 43) — в форме счёта и акта,
  в карточке выпущенного документа и в форме записи книги. Программа
  называет курс, который берёт закон для дня оказания услуги, — опубликованный
  ЦБ в предыдущий рабочий день (с 1 июля 2026 года), с днём публикации,
  а «Подставить» пишет его в поле; поправить его можно, как раньше. У
  выпущенного документа без курса «Указать курс ЦБ» с курсом в подписи
  сохраняет его одним нажатием. Для дней раньше 1 июля 2026 года подсказки
  нет: закон тогда брал курс, опубликованный до 16:00 дня расчётного
  документа, а час публикации в данных ЦБ не записан. Курса нужного дня ещё
  нет — программа так и говорит. Подставленный курс следует за днём
  и валютой: поменяли их — в поле курс нового дня, а нет его — поле пустое;
  набранный руками курс программа не трогает. Курсы приходят файлом с сайта
  kvartik.com, куда их раз в день кладут из ответа ЦБ: программа берёт его
  при открытии и при возвращении к окну, не чаще раза в час, — у всех
  одинаково, есть ли суммы в валюте или нет, — и последние известные помнит
  на устройстве: подсказка есть и без сети. Сама программа к ЦБ не ходит:
  только к своему сайту.

Налоговые правила: новая запись — курс ЦБ какого дня берёт закон для суммы
в валюте: с 1 июля 2026 года — опубликованный в рабочий день, предыдущий дню
поставки (НК, ст. 16, ч. 1, п. 2 и ч. 2, п. 1 в редакции ՀՕ-234-Ն); версия
правил 2026.11. Ставки, сроки и пороги не изменились, налог не меняется ни на
драм.

Формат данных не изменился: подставленный курс хранится так же, как
введённый руками.

## 0.0.137 — 2026-11-16

В программе ничего не изменилось: проверка собранного сайта перед выкладкой
больше не краснеет без причины. Она нажимала ссылку лендинга в программу,
едва та появлялась на странице, — раньше, чем успевал выполниться скрипт
лендинга, — и переход между страницами, который этот скрипт снимает, Chrome
отменял уже в программе, ошибкой в её консоли; выкладка 0.0.135 ждала
перезапуска проверки. Теперь шаги на лендинге ждут, пока его скрипт
выполнится. Людям это ничем не грозило: программа открывалась как обычно.
Формат данных и налоговые правила не изменились.

## 0.0.136 — 2026-11-16

### Добавлено

- Сводка всех ИП на экране «ИП в программе» (задача 38): у каждого ИП —
  ближайший срок и сколько до него осталось, а прошедший — словами «срок
  прошёл», прошлый квартал — налог к уплате или «расчёт подан», и годовые
  платежи года ближайшего срока. Считает её тот же расчёт, что карточки
  главного экрана каждого ИП, а общего итога нет: каждый ИП платит своё.
  Сводка перечитывает базы при каждом показе экрана, открыта она
  в пробный период и с ключом «Pro», а у ИП, в чьей базе пока ничего нет,
  написано «данных пока нет», а не налог в 0 ֏.
- Формат данных и налоговые правила не изменились.

## 0.0.135 — 2026-11-16

### Исправлено

- Ключей «Стандарт» у одного ИП теперь тоже не больше ста — как ключей «Pro»
  в списке ИП с 0.0.134. Подпись каждого ключа программа проверяет при
  расчёте срока, а убрать запись ключа нечем: копия с тысячами поддельных
  ключей из чужого файла держала бы страницу секундами на каждом
  сохранении. Теперь такую копию программа не кладёт — ни копию одного ИП,
  ни копию всех ИП (её отвергает до первой записи), — а ключ сверх ста не
  вводит и говорит это словами. Где ключей уже больше, копии без новых
  ключей ложатся по-прежнему — и своя копия тоже.
- Формат данных и налоговые правила не изменились.

## 0.0.134 — 2026-11-16

### Добавлено

- Ключ «Pro» для того, кто ведёт несколько ИП в одной программе (задача 38):
  в нём число мест — столько ИП он открывает. Вводится он на том же экране
  «Лицензия», но ложится в список «ИП в программе», а не к одному ИП: места
  достаются ИП списка в том порядке, в каком их добавили, и добавленный
  позже места у прежних не отнимает, а убранный из списка своё место
  освобождает. ИП, которому места не хватило, экран «Лицензия» и список ИП
  называют словами. ИНН ключа «Pro» с ИНН ИП не сверяется: ключ
  выдан бухгалтеру. Едет он с копией всех ИП и никогда — с копией только
  одного ИП, а о конце его срока окно говорит один раз на устройстве, а не
  у каждого ИП. Ключ «Стандарт» по-прежнему выдаётся на ИНН одного ИП,
  и на сайте пока продаётся только он.
- Формат данных 23: ключ «Pro» в списке ИП, ключ с числом мест и момент,
  когда ИП добавили в список. Копию, сделанную этой версией, прежние версии
  не откроют и скажут открыть новую, а копии прежних версий открываются.
  Налоговые правила не изменились.

## 0.0.133 — 2026-11-15

В программе ничего не изменилось: проверка собранного сайта перед выкладкой
больше не может стоять без конца. Однажды она простояла 22 минуты, пока
прогон не отменили, и выкладка 0.0.128–0.0.132 задержалась: тестовый сервер
ждал, пока браузер закроет соединения, а команда браузеру ждала ответа без
предела. Теперь сервер закрывает их сам, команда без ответа за две минуты —
провал проверки словами, а у заданий CI есть предел времени (40 минут
проверки, 20 — выкладка, 15 — еженедельная сверка уязвимостей). Формат
данных и налоговые правила не изменились.

## 0.0.132 — 2026-11-15

### Исправлено

- Логотип больше 2048 точек на сторону форма профиля теперь уменьшает сама,
  до 512 точек, как тяжёлый файл. Логотип, выгруженный в тысячи точек,
  весит десятки килобайт и раньше ложился как есть, а PDF такой не берёт:
  счета выходили без логотипа, а окно советовало сохранить его заново, что
  не помогало.
- Формат данных и налоговые правила не изменились.

## 0.0.131 — 2026-11-15

### Исправлено

- PDF выпущенного счёта или акта собирается и тогда, когда запись профиля
  в базе не читается. Реквизиты ИП у выпущенного документа свои, а профиль
  ему нужен разве что ради логотипа у документов, выпущенных до 0.0.130:
  такой PDF теперь собирается без логотипа и говорит об этом. Раньше
  испорченная запись профиля закрывала PDF всех выпущенных документов —
  «документ не прочитался».
- Формат данных и налоговые правила не изменились.

## 0.0.130 — 2026-11-15

### Изменено

- PDF старого счёта или акта — с тем логотипом, с которым документ выпущен.
  Раньше, сменив логотип в профиле, ИП получал прошлогодний счёт уже
  с новым: картинка логотипа одна на профиль, и PDF брал нынешнюю. Теперь
  выпуск запоминает картинку логотипа — одну на все документы с ней, — и ни
  новый логотип, ни «Убрать», ни восстановление копии её не трогают;
  документ, выпущенный без логотипа, остаётся без него. У документов,
  выпущенных до этой версии, логотип по-прежнему нынешний: с каким их
  выпустили, программа не знает. Логотип больше 2048 точек на сторону
  в PDF не помещается, и выпуск его не запоминает: такой документ получит
  логотип, исправленный в профиле.
- Формат данных 22: копию, сделанную этой версией, прежние версии не
  откроют — скажут, что она новее; копии прежних версий открываются.
- Налоговые правила не изменились.

## 0.0.129 — 2026-11-15

### Изменено

- Экран первого запуска говорит не только «14 дней бесплатно, без
  регистрации», но и что потом: выпуск новых счетов и актов и числа для
  расчёта — с ключом лицензии, а данные, книга, налог, PDF выпущенных
  документов, выгрузка и резервная копия работают и без него. Раньше это
  можно было узнать только на экране «Лицензия» или из окна за неделю до
  конца пробного периода. Слова стоят под кнопками «Продолжить» и «У меня
  есть копия», как на главной странице сайта, поэтому «Продолжить» на
  телефоне видна сразу, без прокрутки, — даже чуть выше, чем раньше.
- Формат данных и налоговые правила не изменились.

## 0.0.128 — 2026-11-15

В программе ничего не изменилось: продление ключа заранее автор теперь
выпускает одной командой. Программа выпуска ключей сама находит в журнале
выданных ключей самый долгий ключ на этот ИНН (ՀՎՀՀ) и выпускает новый
с последним днём на год позже, как велит п. 4.1 условий лицензии, — раньше
этот день искали в журнале глазами, и ошибка на день была бы подарком
покупателю или его потерянным днём. Ключ, кончившийся 28 февраля
високосного года, продлевается до 28 февраля. Кончился ключ — программа сама
его не продлевает, а называет день, который дало бы продление, оплаченное
в срок; строку журнала, правленную рукой или пересохранённую в Excel, она не
пропускает, а называет; журнала рядом с закрытым ключом нет — спрашивает, тот
ли ключ назван. В сборке — xxhash-rust 0.8.20 (его тянет Leptos):
в нём поправлен только подсчёт длины в xxh32 у входа больше 4 ГБ, а Leptos
берёт из него xxh64 при сборке. Формат данных и налоговые правила не
изменились.

## 0.0.127 — 2026-11-15

### Изменено

- Пробный период едет с данными. 14 дней считаются с первого открытия
  программы на устройстве или с первого дня данных в ней, если он раньше:
  копия, восстановленная в чистом браузере, в другом браузере или на другом
  устройстве, приносит с собой и прошедшие дни. Раньше новый браузер с той же
  копией начинал пробный период заново. Пустой браузер по-прежнему даёт
  14 дней. Когда период из-за этого короче, экран «Лицензия» и окно о конце
  пробного периода говорят, с какого дня он идёт. День данных программа
  берёт из того, что уже записано в данных, — когда менялись записи, — новых
  сведений не собирает и никуда не отправляет.
- Новая редакция условий лицензии от 15.11.2026: новый только п. 3 —
  о пробном периоде, как выше; слова согласия на странице «Купить» — с новой
  датой. Прежняя редакция, от 13.11.2026, осталась на сайте по своему адресу:
  kvartik.com/terms/2026-11-13/ (и /ru/…, /en/…).
- Формат данных и налоговые правила не изменились.

## 0.0.126 — 2026-11-14

### Добавлено

- Микропредпринимательство — второй налоговый режим ИП. В форме профиля,
  под режимом, — «Годы микропредпринимательства»: отметьте год, на который
  подали или подадите заявление о нём, и программа считает этот год по его
  правилам (Налоговый кодекс, ст. 267–270). Налога с оборота и налога на
  прибыль в таком году нет (ст. 269, ч. 1): карточка на главной и экран
  налога показывают оборот года и «налогов нет», квартал закрывать не нужно,
  а чисел для расчёта у него нет — расчёт налога с оборота микропредприятие
  не подаёт. Ставка и срок квартала под кодом в форме профиля у такого года
  не показываются. Раньше программа считала такому ИП налог с оборота,
  которого он не платит.
- Программа следит за тем, что кончает режим. Оборот прошлого года больше
  24 млн ֏ — микропредприятием этот год быть нельзя (ст. 267, ч. 3); оборот
  этого года перешёл 24 млн ֏ или пришёл доход по коду, которому режим закрыт
  (70, 78.2 и 78.3 — с 1 июля 2025 года), — с этого дня до конца года ИП не
  микропредприятие (ст. 268, ч. 1): окно так и говорит и что налоги этого
  года — с бухгалтером, а не «налогов нет». Перешедшему порог экран сроков
  показывает последний день заявления о налоге с оборота — 20 дней после
  превышения (ст. 254, ч. 1, п. 3): без него с этого дня ИП — плательщик НДС.
- Чего без данных не узнать, то «посчитано не всё», а не «налогов нет»:
  доход без курса ЦБ и нечитаемые записи — не перешёл ли оборот порог; кодов
  деятельности в профиле нет или доход без вида деятельности рядом с кодом,
  которому режим закрыт, — не кончился ли режим; доход «Аренда, проценты,
  роялти» — по действующему договору аренды, процентов (кроме процентов на
  остаток текущего счёта) или роялти микропредприятием быть нельзя (ст. 267,
  ч. 5, п. 11). Закрытые услуги, названные в законе словами (торговля,
  разработка программ, консультационные, юридические, бухгалтерские
  и другие), программа по кодам не узнаёт и называет словами.
- Годовые платежи года микропредпринимательства: налога на прибыль нет,
  гербовый сбор — по обороту года по шкале для всех ИП (закон ՀՕ-245-Ն,
  ст. 9, ч. 1, п. 5, «գ»; ст. 12) в срок налога на прибыль (ст. 15, ч. 2),
  а тому, кто микропредприятие только по видам приложения 3 к кодексу
  и отчёта об обороте не подаёт, программа советует сверить базу;
  медстраховка — как у любого ИП. Соцплатёж микропредприятия — как
  у самозанятого, процентом полученного дохода, но обязателен ли он, закон
  о накопительных пенсиях говорит двояко (ст. 5, ч. 1, п. 3 и ч. 8):
  программа его не считает, советует сверить с бухгалтером и называет итог
  года неполным.
- Сроки и календарь года микропредпринимательства: заявление о нём (до
  20 февраля, новому ИП — 20 дней после учёта), отчёт об обороте за год (до
  1 февраля следующего года включительно; не подаёт тот, кто микропредприятие
  только по видам приложения 3 к кодексу) и гербовый сбор (до 20 апреля
  следующего года) — вместо расчётов налога с оборота по кварталам
  и заявления о налоге с оборота. Ежемесячный расчёт подоходного налога
  микропредприятия (ст. 270, ч. 2) экран сроков называет словами: нужен ли он
  без работников, сверьте с бухгалтером. В выгрузке для бухгалтера закрытый
  раньше квартал года, который потом отметили микропредпринимательством,
  назван расходящимся с профилем, и экран налога этого квартала говорит
  почему.

### Изменено

- Формат данных — 21: у профиля — годы микропредпринимательства. Копию этой
  версии прежние версии не откроют и скажут почему; копии прежних версий
  открываются. Налог по прежним данным не изменился: год без отметки
  считается налогом с оборота, как раньше.
- Налоговые правила — версия 2026.10: порог микропредпринимательства
  24 млн ֏ с 1 января 2025 года (НК, ст. 267, ч. 3; ст. 268, ч. 1, п. 2,
  в редакции ՀՕ-450-Ն), коды, которым режим закрыт, с 1 июля 2025 года
  (ст. 267, ч. 5, п. 2.1, по закону ՀՕ-72-Ն), срок заявления о режиме
  (ст. 267, ч. 1) и отчёта об обороте (ст. 270, ч. 1). Источники записей
  гербового сбора и заявления о налоге с оборота дополнены базой
  микропредприятия (ՀՕ-245-Ն, ст. 9, ч. 1, п. 5, «գ») и заявлением после
  ухода с микропредпринимательства (НК, ст. 254, ч. 1, п. 3) — сверено по
  тексту 2026-11-14. Правила налога с оборота не изменились.

## 0.0.125 — 2026-11-14

### Исправлено

- Язык, выбранный на сайте переключателем «Հայերեն · Русский · English»,
  теперь берёт и программа: выбрали на сайте English и нажали «Open
  Kvartik» — программа открывается по-английски и запоминает его, даже если
  раньше в ней был выбран другой язык. Раньше выбранный в программе язык был
  сильнее, и она открывалась на нём. Язык страницы, на которую пришли без
  переключателя, — например, армянского kvartik.com, который видит каждый,
  кто набрал адрес, — выбранного в программе языка, как и прежде, не меняет.
  Формат данных и налоговые правила не изменились.

## 0.0.124 — 2026-11-13

### Исправлено

- На iPhone реквизиты перевода и слова согласия на странице «Купить» сайта
  и адрес общего календаря на его главной странице выделяются целиком одним
  касанием, как и обещано рядом с ними: Safari на iPhone понимает это
  свойство оформления только в своей записи, и касание выделяло там одно
  слово. В программе ничего не изменилось; формат данных и налоговые правила
  — тоже.

## 0.0.123 — 2026-11-13

### Добавлено

- Экран «Лицензия» отвечает на три вопроса покупателя. «Что даёт ключ» —
  всегда, а не только после конца срока: что открывают ключ и пробный
  период (выпуск новых счетов и актов, числа для расчёта) и что работает
  всегда, и без ключа, — данные, черновики, оплаты и отметки, налог, сроки,
  PDF, выгрузка, копии, числа кварталов, кончившихся в срок, обновления
  и новые налоговые правила; после конца срока у первого списка — «сейчас
  закрыто». «На других устройствах» — что ключ выдан на ИНН, а не на
  устройство, и работает на любом числе устройств и браузеров без
  интернета; как перенести его копией (переедут и данные) или только
  ключом; что данные между устройствами сами не переходят и два устройства
  порознь выдадут одинаковые номера, поэтому счета и акты лучше выпускать
  на одном; что на iPhone, iPad и Mac Safari и программа с экрана «Домой»
  — два разных места. Пока ключ не идёт — «Уже купили ключ? Введите его
  ниже или восстановите копию»: новое устройство купившего начинает со
  своего пробного периода, и метка «ещё 14 дней» его пугала.
- У введённого ключа — «Скопировать ключ», для своих устройств: после ввода
  ключ на экране не показывался, и за ним шли в письмо продавца. Не
  скопировалось — ключ встаёт текстом, который выделяется целиком.
- За неделю до конца пробного периода — окно поверх программы, один раз на
  устройстве: сколько осталось, что закроется и что останется и что ключ
  приходит в течение рабочего дня после оплаты — купить его лучше заранее,
  чтобы выпуск не прервался.
- На странице «Купить» — «Вопросы»: на скольких устройствах работает ключ,
  как перенести его на другое, что будет без ключа, что если ИП несколько
  и когда продлевать; под тарифом — что работает после пробного периода,
  а в шаге про ключ — что делать на другом устройстве. Карточка «На телефоне
  и компьютере» на главной странице сайта говорит, что ключ один на все
  устройства, а данные между ними переносит резервная копия.
- Прежняя редакция условий лицензии, от 09.11.2026, осталась на сайте по
  своему адресу — kvartik.com/terms/2026-11-09/, и так на каждом языке, —
  со ссылкой на неё со страницы новой: условия обещают держать прежние
  редакции (п. 11).

### Изменено

- Новая редакция условий лицензии — от 13.11.2026: ключ, оплаченный до
  конца срока действующего ключа на тот же ИНН, считается со дня после его
  последнего дня, а не со дня выдачи (п. 4.1). Раньше послушавшийся
  карточки «Продлите ключ» за 30 дней до конца терял до месяца прежнего
  ключа; теперь рядом с ней, в окне за неделю до конца ключа и в ответе
  «Когда продлевать?» сказано, что дни прежнего ключа не пропадут. Слова
  согласия в письме продавцу — «в редакции от 13.11.2026».
- Кнопка у слов о запертом выпуске и числах для расчёта — «Купить или
  ввести ключ», а не «Ввести ключ»: тому, кто ключа не покупал, это звучало
  загадкой.
- На экране «ИП в программе» сказано, что ключ лицензии у каждого ИП свой —
  на его ИНН.
- У введённого ключа — день выдачи и последний день порознь («выдан …»,
  «до … включительно»), а не промежутком: ключ, оплаченный заранее,
  начинается не в день выдачи, и промежуток читался бы сроком длиннее года.

### Исправлено

- Окно о конце ключа встаёт по сроку, проверенному подписью, а не по сроку,
  который помнит устройство: запись устройства могла отстать от базы,
  и окно встало бы о сроке, которого уже нет.

Формат данных и налоговые правила не изменились.

## 0.0.122 — 2026-11-13

В программе ничего не изменилось: браузерный тест счёта и акта ждёт карточку
выпущенного документа, а не проверяет её сразу после сообщения о выпуске,
и после перехода к документу из списка ждёт его, а не фиксированную паузу.
Карточку окно открывает переходом по адресу, а он приходит позже сообщения:
в проверке перед выкладкой (Firefox) тест однажды застал прежний экран и
задержал выкладку 0.0.120 и 0.0.121.

## 0.0.121 — 2026-11-13

### Исправлено

- Кафе и ресторан больше не вычитают стоимость товара, который продают, не
  готовя, — напитков в бутылках, сигарет, сладостей в упаковке: по Налоговому
  кодексу (ст. 258, ч. 6, п. 2) она в вычет не идёт. У кого у кода в профиле
  строка «Общепит», в записи расхода есть вид «Общепит: товар, не являющийся
  кулинарной продукцией» с подсказкой; такой расход не вычитается, и экран
  налога называет, сколько их. Раньше такой товар можно было записать только
  обычным расходом, и программа его вычитала: выручка 5 000 000 ֏ и напитки на
  1 000 000 ֏ давали налог 510 000 вместо 600 000. Продукты для блюд —
  по-прежнему обычный расход, а товар отдельной торговли, если она тоже есть,
  — спорный случай, и подсказка советует сверить его с бухгалтером. Другим ИП
  этот вид не предлагается.
- Налог по прежним записям сам не изменился: такого вида раньше не было.
  Напитки и другой некулинарный товар, записанные обычным расходом, откройте
  и смените их вид — налог квартала пересчитается.
- Формат данных — 20: у расхода — вид «товар, не являющийся кулинарной
  продукцией». Копию этой версии прежние версии не откроют и скажут почему;
  копии прежних версий открываются.
- Налоговые правила — версия 2026.9: начальная стоимость товара, который
  общепит продаёт, не готовя, — в перечне расходов, которые не вычитаются,
  с 1 января 2025 года (НК, ст. 258, ч. 6, п. 2, в редакциях ՀՕ-285-Ն
  и ՀՕ-72-Ն).

## 0.0.120 — 2026-11-13

### Добавлено

- Расход самого дохода от аренды, процентов, роялти или продажи имущества —
  агенту за сдачу квартиры, подрядчику за проданное — относится к строке этого
  дохода: в записи расхода, в выборе «Вид деятельности», рядом с кодами стоят
  такие строки, когда такой доход в квартале есть. У этих строк вычета нет (НК,
  ст. 260, ч. 1), а в строку с вычетом расход другого вида не идёт (ст. 260,
  ч. 3), поэтому такой расход не вычитается и не делится по долям оборота,
  а экран налога называет, сколько их. Вопроса «Прямой или сбытовой
  и административный» у него нет. Раньше такой расход можно было записать
  только с кодом — и он вычитался целиком — или общим, и тогда вычиталась его
  доля.
- В выгрузке для бухгалтера у такого расхода заполнен столбец «Строка налога».

### Изменено

- Экран налога, говоря о доле расходов без вида деятельности, ушедшей на
  строку без вычета, и о квартале, где весь доход — по таким строкам,
  подсказывает и это: расход самого такого дохода отнесите к его строке —
  в списке она подписана «К доходу: …», а аренда своего офиса — обычный
  расход.
- Программа собрана Rust 1.100, а в текстах лицензий («О программе») —
  уведомление его стандартной библиотеки.
- Налог по прежним записям не изменился: отнести расход к строке дохода раньше
  было нельзя.
- Формат данных — 19: у расхода — строка дохода, к которой он отнесён. Копию
  этой версии прежние версии не откроют и скажут почему; копии прежних версий
  открываются.
- Налоговые правила не изменились.

## 0.0.119 — 2026-11-12

### Добавлено

- В записи расхода — выбор «Прямой или сбытовой и административный»
  с подсказкой, что к чему (Налоговый кодекс, ст. 121, ч. 7; у торговли
  прямой — только стоимость товаров для перепродажи). Форма спрашивает его,
  когда это идёт в расчёт: такой расход с таким документом вычитается, а у вида
  деятельности есть вычет; у IT на 1 %, у командировок и у покупок без
  документа продавца не спрашивает. Правка расхода, записанного раньше, тоже
  просит ответить.
- На экране «Числа для расчёта» поля прямых расходов (x.4.1) и сбытовых
  и административных (x.4.2) заполнены сами, когда это известно у всех
  расходов строки: прямые — их суммой, сбытовые — остатком расходов строки.
  У расходов, записанных раньше, это не отмечено — там по-прежнему «разделите
  сами», а под полями сказано, что отметить можно в записи. У квартала,
  закрытого раньше, полей с числами нет: разделите сумму, как в поданном
  расчёте. У торговли поле 5.4.1 подписано словами формы — «Стоимость товаров
  для перепродажи».
- В выгрузке для бухгалтера, в листе и файле CSV книги, — столбец «Прямой
  или сбытовой и административный» сразу после «Что это за расход»: столбцы
  за ним сдвинулись на один, и импорт CSV по номерам столбцов надо поправить.

### Изменено

- Прямой расход идёт в строку налога своего вида целиком, а по долям оборота
  делятся только сбытовые и административные (НК, ст. 260, ч. 3). У ИП, чьи
  коды облагаются по разным строкам, прямой расход без вида деятельности форма
  не записывает, а такой из прежних данных экран налога называет, и квартал не
  закрывается, пока вид не указан. Рядом с доходом от аренды, роялти или
  продажи имущества прямой расход может быть и расходом этого дохода — а тот
  в строку с вычетом не идёт, — поэтому форма и у него спрашивает вид: с кодом
  он идёт в строку целиком, без кода делится по долям, как раньше.
- На экране налога строка «из них общие — по доле дохода» стала «из них без
  вида деятельности»: у ИП с одним кодом в ней и прямые расходы без вида.
- Налог по прежним записям не изменился ни на драм: у них не сказано, прямые
  ли они, и считаются они, как раньше.
- Формат данных — 18: у расхода — «прямой или сбытовой и административный»,
  у закрытого квартала — прямые расходы. Копию этой версии прежние версии не
  откроют и скажут почему; копии прежних версий открываются.
- Налоговые правила не изменились.

## 0.0.118 — 2026-11-11

### Добавлено

- Сколько дней осталось — пробного периода или купленного ключа, — теперь
  всегда на виду: меткой в меню на компьютере и под приветствием на главном
  экране телефона. В последнюю неделю и после конца срока метка цвета
  напоминания и на телефоне стоит ещё и над каждым экраном; нажатие ведёт на
  экран лицензии.
- Кончился пробный период или срок ключа — программа при запуске
  открывается экраном лицензии: там цена, «Купить ключ» и поле для ключа.
  Перезагрузка страницы и «Назад» туда не переводят, а с экрана лицензии
  можно уйти на любой: данные, черновики, книга, налог и копия работают и без
  ключа.
- За неделю до конца ключа один раз встаёт окно «Срок лицензии подходит
  к концу» — сколько дней осталось и до какого дня, с кнопками «Продлить»
  и «Понятно».

### Изменено

- На экране лицензии и в «О программе» у ключа тоже сказано, сколько дней
  осталось. Карточки «пробный период до …» на главном экране больше нет —
  её заменила метка; карточки «продлите ключ» (за 30 дней до конца)
  и «срок кончился» остались.
- Формат данных и налоговые правила не изменились.

## 0.0.117 — 2026-11-11

### Изменено

- Пока программа загружается, на экране — знак Kvartik на её фоне, а не
  пустая страница: на телефоне при первом заходе он появляется примерно
  через полторы секунды, а не через три, а сама программа открывается так
  же быстро, как раньше.
- Формат данных и налоговые правила не изменились.

## 0.0.116 — 2026-11-11

### Добавлено

- Ссылка «К содержимому» — первая при переходе клавишей Tab: раньше до
  экрана нужно было пройти десять пунктов меню. Видна она только в фокусе
  и ведёт к заголовку открытого экрана.
- Формат данных и налоговые правила не изменились.

## 0.0.115 — 2026-11-11

### Изменено

- Файл, который только назвался картинкой (текст под именем «.gif»), в книгу
  по-прежнему не ложится и окно говорит это словами, а в консоли браузера
  остаётся предупреждение, а не ошибка: ошибка в консоли выглядела сбоем
  программы.
- Формат данных и налоговые правила не изменились.

## 0.0.114 — 2026-11-11

### Изменено

- Блок «Установка» на главном экране стоит ниже карточек налога, сроков
  и счетов, которые ждут оплаты: на телефоне он был сверху и отодвигал их.
  На iPhone, iPad и Mac он по-прежнему выше всего о данных — программа
  с экрана «Домой» там не видит данных браузера, — и с главного экрана
  он не уходит нигде, пока программа не установлена.
- Формат данных и налоговые правила не изменились.

## 0.0.113 — 2026-11-11

### Изменено

- Экран налога при обороте меньше процента порога говорит «меньше 1 %
  порога 115 000 000 ֏», а не «0 % порога»: ноль читался бы как «оборота
  нет».
- Формат данных и налоговые правила не изменились.

## 0.0.112 — 2026-11-11

### Исправлено

- Налоговый номер с дефисом больше не рвётся на две строки в списке
  клиентов на узком экране: «12-» на одной строке, «3456789» на другой.
  Номера ИНН (ՀՎՀՀ) и налоговые номера стоят целиком.
- Формат данных и налоговые правила не изменились.

## 0.0.111 — 2026-11-11

### Изменено

- Новый клиент из Армении: первый шаг обещает «ИНН (ՀՎՀՀ), драмы», и на
  втором шаге валюта и язык документов уже выбраны — драмы и армянский, —
  а не «Не выбрано». Сменить их можно, как и раньше.
- Формат данных и налоговые правила не изменились.

## 0.0.110 — 2026-11-11

### Изменено

- Кружок с инициалами больше не считает форму собственности словом имени:
  у «ԱՁ Արամ Պետրոսյան» — «ԱՊ», а не «ԱԱ», у «ИП Ани Саргсян» — «АС», а не
  «ИА». Пропускаются ԱՁ, Ա/Ձ, ИП, IE, ՍՊԸ, ООО, LLC и другие формы впереди
  имени; форма в конце, как у «Brightline LLC», остаётся.
- Формат данных и налоговые правила не изменились.

## 0.0.109 — 2026-11-11

### Изменено

- Копия одного ИП больше не называется «для клиента». Везде в программе
  клиент — покупатель ИП, а эту копию отдают бухгалтеру или переносят на
  другое устройство, и ИП мог решить, что это копия для его покупателя.
  Теперь раздел — «Копия только этого ИП», кнопка — «Сделать копию этого
  ИП», поле — «Пароль этой копии», а в подсказках нет «клиенту».
- Формат данных и налоговые правила не изменились.

## 0.0.108 — 2026-11-11

### Изменено

- Большой логотип программа уменьшает сама, как фото чеков в книге, а не
  отвергает словами «Картинка больше 256 КБ — уменьшите её». Картинка больше
  предела ложится PNG в 512 точек по длинной стороне — прозрачность
  сохраняется, — а не уложилась и так — JPEG; картинку другого вида, которую
  браузер умеет открыть, — тоже.
- Формат данных и налоговые правила не изменились.

## 0.0.107 — 2026-11-11

### Изменено

- Восстановление из копии больше не путается с новой копией. Раньше под
  «Пароль этой копии · Восстановить» сразу шли «Придумайте пароль копий ·
  Повторите пароль · Сделать копию» и автокопия — два набора паролей подряд,
  и пароль копии легко было ввести не туда. Теперь, пока выбран файл копии,
  и в пустой программе, где копию делать не из чего, экран копии показывает
  только восстановление; «Отмена» или восстановленные данные возвращают
  остальное.
- Формат данных и налоговые правила не изменились.

## 0.0.106 — 2026-11-10

### Изменено

- Язык сайта переходит в программу. «Открыть Kvartik» на русской странице
  kvartik.com открывает экран первого запуска по-русски, на английской —
  по-английски, на армянской — по-армянски, а не по языку браузера: раньше
  с русской страницы при английском браузере программа встречала
  по-английски. Запоминает язык по-прежнему «Продолжить» или переключатель,
  а выбранный раньше язык ссылка не меняет.
- Формат данных и налоговые правила не изменились.

## 0.0.105 — 2026-11-10

### Изменено

- Карточка счёта, который акты-этапы закрыли целиком, говорит «Акты по этому
  счёту закрывают его целиком». Раньше она писала «Акты по этому счёту — на
  1 500,00 $, а сам счёт — на 1 500,00 $», и «а» звучало как расхождение.
- Формат данных и налоговые правила не изменились.

## 0.0.104 — 2026-11-10

### Изменено

- Следующий акт по счёту проще выписать на нужную сумму. Форма акта по счёту,
  у которого уже есть акты, говорит прямо под итогом, сколько осталось:
  «Осталось актировать по счёту: 1 200,00 $». Строки акта, как и раньше,
  берутся из счёта, и раньше остаток приходилось считать самому или искать
  в длинной подсказке. А если акт больше остатка, слова об этом стоят один
  раз — под итогом, — а не ещё раз внизу формы после «Выпустить».
- Формат данных и налоговые правила не изменились.

## 0.0.103 — 2026-11-10

### Добавлено

- Счёт в долларах или евро больше не уходит молча с реквизитами, по которым
  иностранный клиент не заплатит. Если в профиле нет счёта в валюте счёта
  с SWIFT-кодом банка, шаг «Проверить и выпустить» говорит: «В профиле нет
  счёта в USD с SWIFT-кодом банка: иностранный клиент не сможет оплатить по
  этим реквизитам. Добавьте такой счёт в профиле.» Раньше PDF такого счёта
  давал клиенту из США драмовый счёт без SWIFT, и программа ничего не
  говорила. Выпустить это не мешает: клиент может платить и из банка Армении.
- У банковского счёта в профиле — поле «Банк латиницей» (например, IDBank
  CJSC): в счетах и актах на русском и английском банк пишется так, а на
  армянском — как записан. Раньше английский PDF давал клиенту «ԱյԴի Բանկ
  ՓԲԸ» армянскими буквами. Документы, выпущенные раньше, не меняются: в них
  банк — как в реквизитах на день выпуска.
- Формат данных 17: у банковского счёта есть банк латиницей. Прежние версии
  копию этой версии не откроют и скажут почему; копии прежних версий
  открываются, как раньше.
- Налоговые правила не изменились.

## 0.0.102 — 2026-11-10

### Добавлено

- Новый ИП не пропустит заявление о налоге с оборота. У ИП, зарегистрированного
  в этом году, главный экран с дня регистрации — а не за неделю до срока —
  говорит: «Подайте заявление о налоге с оборота до 26.11.2026 — форма 201
  в системе ՊԵԿ. Без него с дня регистрации вы плательщик НДС.» Раньше у
  нового ИП на всё про всё 20 дней, а напоминание появлялось только за
  неделю и наутро после срока пропадало молча. Теперь после срока, пока
  заявление не отмечено поданным, карточка остаётся до конца года и говорит,
  чем грозит пропуск: без заявления новый ИП — плательщик НДС с дня
  регистрации (НК, ст. 254 и 59), — и советует как можно скорее сверить
  с бухгалтером. «Подано» с днём подачи убирает карточку, «Вернуть» снимает
  отметку, а день можно поправить в профиле, под датой регистрации; на
  экране сроков такое заявление — «Заявление подано».
- Формат данных 16: у профиля есть день подачи заявления о налоге с оборота.
  Прежние версии копию этой версии не откроют и скажут почему; копии прежних
  версий открываются, как раньше.
- Налоговые правила не изменились: источник срока заявления заново сверен
  с текстом Налогового кодекса (ст. 254, ч. 1, п. 2 и ст. 59, ч. 1, п. 2,
  редакция с 1 сентября 2026 года) 10 ноября 2026 года.

## 0.0.101 — 2026-11-10

### Исправлено

- Документы одного дня стоят по номерам. В выгрузке для бухгалтера (XLSX
  и CSV) строки одного дня шли в случайном порядке, и акт 2026-003 мог
  стоять раньше 2026-002; так же и на экране «Книга». Теперь в выгрузке
  в один день — сначала счета, потом акты, каждые по номеру, а записи книги
  без документа — за ними; на экране «Книга», где свежие сверху, — в
  обратном порядке: документ с большим номером выше.

Формат данных и налоговые правила не изменились.

## 0.0.100 — 2026-11-10

### Исправлено

- «Убрать» у оплаты теперь говорит, что сделал. Раньше оплата пропадала
  молча, а над карточкой счёта оставалось прежнее «Оплата отмечена.».
  Теперь там «Оплата убрана.» и рядом «Вернуть»: нажали «Убрать» по
  ошибке — оплата возвращается с тем же днём и суммой.

Формат данных и налоговые правила не изменились.

## 0.0.99 — 2026-11-10

### Исправлено

- Аннулированный счёт больше не просит оплаты. Его карточка писала «Оплатить
  до …» и «Осталось оплатить: …», хотя оплачивать аннулированный счёт нечего.
  Теперь у аннулированного нет ни срока оплаты, ни остатка, а поступления,
  которые по нему были, видны по-прежнему.

Формат данных и налоговые правила не изменились.

## 0.0.98 — 2026-11-10

### Исправлено

- Опечатка в оплате больше не закрывает счёт молча. Сумму больше остатка
  (лишний ноль — 40 000 ֏ по счёту на 36 000 ֏) и день поступления, который
  ещё не наступил (01.03.2027, отмеченное 10 ноября 2026 года), программа
  принимала без единого слова, и счёт становился «оплачен». Теперь форма
  «Отметить оплату» сразу, ещё до записи, говорит, на сколько сумма больше
  остатка и что этот день ещё не наступил. Записать оплату это не мешает —
  клиент мог и правда заплатить больше, а часы устройства — отставать, — а
  переплата видна в карточке счёта строкой «Переплата».

Формат данных и налоговые правила не изменились.

## 0.0.97 — 2026-11-10

### Исправлено

- Кварталы до дня регистрации ИП больше не выглядят обычными пустыми.
  У ИП, зарегистрированного 6 ноября 2026 года, экран «Налог» за III
  и II кварталы показывал «0 ֏ — дохода нет» и «Закрыть квартал», а «Числа
  для расчёта» готовили поля формы: можно было решить, что за них нужен
  нулевой расчёт, а закрытие записало бы расчёт квартала, которого у ИП не
  было. Теперь там сказано, что в этом квартале вы ещё не были ИП и расчёта
  за него нет, — как у годовых платежей за год до регистрации. Закрыть такой
  квартал нельзя, чисел для формы у него нет, и карточка налога на главном
  его не показывает. Если в книге есть записи такого квартала, экран
  называет их число и просит проверить дату регистрации в профиле и даты
  записей. Квартал регистрации — обычный, а квартал, закрытый раньше,
  остаётся закрытым со своими числами.

Формат данных и налоговые правила не изменились.

## 0.0.96 — 2026-11-09

### Добавлено

- Ключ можно купить: на сайте — страница «Купить» на армянском, русском
  и английском (kvartik.com/buy/, /ru/buy/, /en/buy/). На ней ключ
  «Стандарт» на год за 24 000 ֏ и три шага, как в условиях лицензии:
  письмо продавцу с ИНН (ՀՎՀՀ) и словами согласия с условиями, перевод на
  счёт продавца в IDBank и ключ в течение рабочего дня вместе с расчётным
  документом. «Написать письмо» открывает почту с уже вписанными темой,
  строками для ИНН, имени и адреса для ключа и словами согласия.
  Реквизиты перевода — банк, получатель, номер счёта, сумма и назначение
  платежа — выделяются целиком одним касанием, чтобы их можно было
  скопировать в банк без ошибки.
- На главной странице сайта — карточка с ценой ключа и кнопкой «Купить»,
  а внизу каждой страницы сайта — ссылка «Купить»: условия лицензии
  ссылаются на эту страницу по имени, и теперь до неё можно дойти из них
  одним нажатием.
- В программе на экране «Лицензия» (Профиль → Лицензия) — строка «Купить
  ключ» с ценой: открывает страницу «Купить» на языке окна в новой
  вкладке.
- Формат данных и налоговые правила не изменились.

## 0.0.95 — 2026-11-09

### Добавлено

- Настройки: на компьютере — строкой с шестерёнкой внизу меню, на
  телефоне — шестерёнкой в углу главного экрана (седьмая вкладка внизу
  не помещается), и строкой «Настройки» в профиле.
- Свои цвета окна: фон, кнопки, текст на кнопках и текст — каждый
  отдельно, системным выбором цвета, и окно перекрашивается сразу, пока
  ведёшь по выбору. Выбранные цвета действуют и днём, и ночью: пока они
  выбраны, окно не переключает светлую и тёмную тему вслед за
  устройством. Остальное — карточки, поля и серые плашки, приглушённый
  текст, рамки, ссылки, слова статусов — программа подбирает под
  выбранное сама и дотягивает до читаемого контраста. Если выбранная пара читается плохо
  (текст на фоне, текст на кнопках, кнопки на фоне), под цветом так и
  сказано, с числом контраста, но цвет применяется: выбор за человеком.
  «Сбросить» у цвета и «Вернуть цвета программы» возвращают прежний вид.
  Цвета помнит это устройство, в резервную копию они не идут, а счета,
  акты, их превью и PDF выглядят как прежде.

### Изменено

- Кружок у курсора мыши теперь выключен, пока его не включат в
  настройках, — и в программе, и на страницах kvartik.com; включённый
  в программе, он есть и на сайте.

Формат данных не изменился: настройки лежат на устройстве, а не в базе
и не в копии. Налоговые правила не изменились.

## 0.0.94 — 2026-11-09

### Добавлено

- Условия лицензии и политика конфиденциальности — на сайте, на армянском,
  русском и английском, страницами рядом со страницей каждого языка
  (kvartik.com/terms/, /ru/terms/, /en/privacy/ и так далее), в редакции
  от 09.11.2026. Продавец — ИП Эрик Чолахян, ՀՎՀՀ 58111423, Ереван. На
  сайте ровно утверждённый текст: страницы собираются из тех же файлов,
  а перевод, разошедшийся с другими по разделам и пунктам, сайт не
  соберёт.
- Внизу каждой страницы сайта и на экране «О программе» — ссылки на
  условия и политику и как написать продавцу: почта
  cholakhyanerik@gmail.com и Telegram для вопросов. ՀՎՀՀ и согласие
  с условиями при покупке — почтой: так сказано в самих текстах.

### Изменено

- uuid 1.29.2: в нём поменялось только условие сборки под wasm, источник
  случайности тот же.
- Формат данных и налоговые правила не изменились.

## 0.0.93 — 2026-11-08

### Исправлено

- На компьютере подписи вкладок меню больше не сливаются посреди перехода
  в одну — «Счетая» из «Счета» и «Книга». Открытая вкладка переезжала
  к новой вместе с подписью; теперь переезжает только её подсветка, под
  подписями, а подписи стоят на месте и меняют цвет.

### Изменено

- На телефоне при нажатии на вкладку внизу поверх её значка и подписи
  больше не мелькает полупрозрачный прямоугольник (на Android — голубой):
  вкладка и так сразу становится открытой.

Формат данных и налоговые правила не изменились.

## 0.0.92 — 2026-11-08

### Исправлено

- На телефоне заголовок закрытой карточки документа больше не пролетает
  поверх вкладок внизу. Закрываясь, он перетекает обратно в строку списка,
  а список открывается с начала, и строка могла оказаться под меню или за
  краем экрана. Теперь в такую строку заголовок не перетекает,
  а растворяется на месте; в строку на виду — по-прежнему перетекает.

Формат данных и налоговые правила не изменились.

## 0.0.91 — 2026-11-08

### Исправлено

- На телефоне при смене экрана значки и подписи вкладок внизу больше не
  наезжают друг на друга. Открытая вкладка «переезжала» к новой вместе со
  своим значком и подписью, и полсекунды две вкладки были видны одна на
  другой. Теперь она просто меняет цвет на месте; на компьютере
  подсветка-пилюля по-прежнему переезжает.
- Прежний экран, растворяясь, больше не ложится на вкладки тем, что было
  под ними, — например, кнопкой «Файл Excel (XLSX)» книги.
- Круглая кнопка «+» на экране счетов больше не стоит посреди экрана
  и не прыгает вниз к концу перехода: она появляется на своём месте сразу
  после экрана.

Формат данных и налоговые правила не изменились.

## 0.0.90 — 2026-11-07

### Изменено

- Движение под мышью стало плавнее и легче для компьютера: заливку кнопки,
  линию под ссылкой и блик на карточке теперь рисует видеокарта, а не
  перерисовка страницы на каждом кадре. На медленном компьютере (процессор,
  замедленный вчетверо) перерисовок при наведении стало в 10–20 раз меньше,
  а под кнопкой браузер занят на 40 % меньше. Блик стал чуть мягче, и светлый
  текст на нём читается лучше.

Формат данных и налоговые правила не изменились.

## 0.0.89 — 2026-11-06

### Добавлено

- Программа и сайт двигаются — мягко, неторопливо и в одном характере.
  Экран сменяется переходом: прежний растворяется, новый въезжает снизу,
  подсветка вкладки меню переезжает к новой, а документ из списка
  перетекает в заголовок своей карточки. Нажимать можно сразу, не дожидаясь
  конца перехода.
- Карточки и строки списков выплывают снизу по мере прокрутки — по очереди,
  «лесенкой». Что уже на экране, стоит на месте, и строки, которые
  перерисовал поиск, не мигают.
- На компьютере, под мышью: кнопка заливается цветом из точки, где навели
  курсор, и «перелистывает» подпись вверх, а главная ещё и слегка тянется
  к курсору, как магнит; карточки налога, годовых платежей и выбора чуть
  наклоняются вслед за курсором, и по ним скользит блик; под ссылкой линия
  прорисовывается слева направо и уходит вправо, а в покое у ссылки —
  тонкая линия, чтобы её отличал не только цвет. Рядом со стрелкой мыши —
  кружок: он плавно её догоняет, растёт над тем, что нажимается, и обращает
  цвет под собой. Стрелка системы остаётся.
- Сайт kvartik.com: страницы языков сменяются тем же переходом, и подсветка
  языка переезжает к новому; разделы, карточки и подвал выплывают при
  прокрутке, карточки ряда — «лесенкой»; кнопки, карточки, ссылки
  и кружок у курсора — как у программы.
- Кто выключил анимацию в системе, не увидит ни одного движения. На
  телефоне и планшете эффектов наведения и кружка нет.

### Изменено

- Программа ставится на устройство для работы без сети быстрее: при первом
  заходе service worker скачивает на 62 файла меньше — программа сборки
  теперь сливает мелкие куски программы, и их 22 вместо 84, — и на
  телефонном профиле это 4,2 с вместо 5,4.

Формат данных и налоговые правила не изменились.

## 0.0.88 — 2026-11-06

В программе ничего не изменилось: проверка переключения экранов, которую
сборка гоняет в браузере, перестала зависеть от скорости машины — она ждёт,
пока экран действительно сменится, а не фиксированные доли секунды, из-за
которых прогон на занятом сервере сборки один раз покраснел без причины
в коде.

## 0.0.87 — 2026-11-06

### Добавлено

- В одной программе можно вести несколько ИП. В профиле появился раздел
  «ИП в программе»: список ИП этого устройства, «Добавить ИП», «Открыть»,
  «Убрать из списка» и «Вернуть в список». У каждого ИП свои счета,
  клиенты, книга, налог и первые шаги — данные двух ИП не смешиваются,
  а номера документов у каждого свои. Открыт один ИП, другой открывается
  с перезагрузкой страницы на том же экране; пока открыта форма или идёт
  запись, программа просит сначала закончить начатое. Когда ИП больше
  одного, над каждым экраном написано, какой открыт. Убранный ИП не
  стирается: его данные остаются на устройстве и в копии.
- Резервная копия при нескольких ИП — всех ИП одним файлом, и ручная,
  и автокопия. Восстанавливается она по ИП: каждый ложится к себе, на новом
  устройстве — тоже; файл целиком проверяется до первой записи, а если
  легла только часть (например, не хватило места), программа так и говорит,
  и повтор ничего не задвоит.
- Копия одного открытого ИП для клиента — на экране копии, когда ИП больше
  одного: под отдельным паролем, который программа не запоминает. Днём
  последней копии она не считается.
- К вопросу о копии другого ИП добавилась кнопка «Добавить как нового ИП»:
  копия ложится отдельным ИП — в списке сразу под своим именем — и ни с кем
  не смешивается. А копию ИП, который
  уже есть в списке, программа не кладёт к другому и не заводит второй раз,
  а называет его — восстановить её нужно, открыв его.

### Изменено

- При нескольких ИП день последней копии сдвигает только копия, в которой
  все ИП устройства, а пароль копий устройство берёт только у своей копии,
  а не у копии клиента.

Формат данных — версия 15 (у записи копии — метка ИП, рядом — список ИП):
копию, сделанную этой версией, прежние версии не откроют и скажут, что она
от более новой программы; копии прежних версий открываются, как раньше.
Налоговые правила не изменились.

## 0.0.86 — 2026-11-06

### Добавлено

- «Открыть Kvartik» на kvartik.com берёт с собой то, что вы ввели
  в калькуляторе налога: вид деятельности, год рождения, гражданство
  и ответы о накопительной пенсии и резидентстве. Программа показывает это
  на главном экране карточкой «Из калькулятора на сайте»: «Взять в профиль»
  открывает форму профиля с подставленным — проверьте и сохраните, — а «Не
  надо» ничего не записывает. Подставляется только то, чего в профиле ещё
  нет. Строка налога встаёт у кода деятельности, и только торговля,
  производство, общепит и аренда: высокие технологии и прочую деятельность
  определяет сам код. Оборот и расходы примера в книгу не попадают,
  а введённое остаётся на этом устройстве.

Формат данных и налоговые правила не изменились.

## 0.0.85 — 2026-11-05

### Изменено

- Резервная копия другого ИП больше не сливается с данными программы
  молча. Если у копии и у программы разные ИП — ни общего профиля, ни
  общего ИНН (ՀՎՀՀ), — программа до записи называет обоих по имени и ИНН
  и спрашивает: «Отмена» не записывает ничего, «Всё равно слить» сливает,
  как раньше. Раньше счета, клиенты и книга двух ИП смешивались, а налог
  считался по обоим. Копия того же ИП — и с профилем, заведённым заново на
  другом устройстве, — и копия в пустую программу восстанавливаются без
  вопроса. Слитая так копия другого ИП не считается копией данных
  программы: напоминание сделать копию не пропадает.

Формат данных и налоговые правила не изменились.

## 0.0.84 — 2026-11-05

В программе ничего не изменилось: сайт теперь собирается и проверяется
только из тех версий библиотек, что записаны в коммите. Если список версий
отстал от требований, проверка останавливается до выкладки, а не берёт
с crates.io новые версии сама, — их никто не видел. По записанным версиям
идёт и еженедельная сверка с базой известных уязвимостей.

## 0.0.83 — 2026-11-05

### Добавлено

- На главной странице kvartik.com — калькулятор налога с оборота: выбираете
  вид деятельности, вводите оборот за квартал (и расходы с документом
  продавца, если у этого вида есть вычет), год рождения и гражданство —
  и видите налог квартала с расчётом по строкам и годовые платежи: налог на
  прибыль, соцплатёж, гербовый сбор, сколько всего к 20 апреля и сколько
  откладывать в месяц, и взнос медстраховки. Считает его тот же код, что
  программа, поэтому числа калькулятора и программы не разойдутся; каждый
  ответ назван примером и говорит, из чего он исходит: весь этот и прошлый
  год на налоге с оборота с тем же оборотом каждый квартал. Вопросы
  о накопительной пенсии и о резидентстве появляются, только когда от них
  зависит платёж, а ошибку в сумме калькулятор называет словами, как формы
  программы. Его часть загружается при первом касании формы, поэтому
  главная страница открывается так же быстро, как раньше.

Формат данных и налоговые правила не изменились.

## 0.0.82 — 2026-11-05

### Добавлено

- У сайта kvartik.com появилась главная страница — на армянском
  (kvartik.com), русском (kvartik.com/ru/) и английском (kvartik.com/en/):
  что умеет Kvartik и кому он подходит, сколько длится пробный период и что
  работает и без ключа лицензии, подписка на общий календарь сроков ИП
  и кнопка «Открыть Kvartik», которая ведёт прямо в программу. Страница —
  готовый текст, поэтому её находят и поисковики, которые программу не
  запускают; срок пробного периода и день сверки налоговых правил на ней те
  же, что в программе. Калькулятор налога появится на ней следующим шагом.

### Изменено

- Корень сайта больше не переадресует в программу, а показывает главную
  страницу. Старая закладка на экран программы (kvartik.com/#/…) открывает
  тот же экран программы, как раньше, а неизвестный адрес ведёт на главную
  страницу.
- Страница программы просит поисковики её не показывать: в поиске — главная
  страница сайта, а не пустая «Kvartik».

Формат данных и налоговые правила не изменились.

## 0.0.81 — 2026-11-05

В программе ничего не изменилось: код программы при сборке сайта теперь
сжимает новая версия инструмента (wasm-opt из binaryen 133 вместо 131).
Размер программы и время её открытия остались прежними.

## 0.0.80 — 2026-11-04

### Исправлено

- В текстах лицензий на экране «О программе» черты между разделами
  и библиотеками на телефоне больше не рвутся на две строки: они стали
  короче строки узкого экрана, а заголовки разделов подчёркнуты по своей
  длине.

Формат данных и налоговые правила не изменились.

## 0.0.79 — 2026-11-04

В программе ничего не изменилось: библиотеки, из которых она собрана, теперь
раз в неделю сверяются с базой известных уязвимостей RustSec, и о новой
уязвимости, заброшенной библиотеке или отозванной версии автор узнаёт,
даже когда новых версий программы нет.

## 0.0.78 — 2026-11-04

### Добавлено

- На экране «О программе» — тексты лицензий кода и шрифтов других авторов,
  из которых собран Kvartik: шрифтов Noto и Caprasimo, стандартной
  библиотеки Rust, данных Unicode CLDR и всех библиотек на Rust, которые
  вошли в программу. Их лицензии разрешают раздавать программу с условием:
  с ней идут тексты лицензий и имена авторов. Блок раскрывается по нажатию,
  открывается и без интернета, а тексты в нём — на английском, как их
  написали авторы. Список библиотек собирается заново при каждой сборке
  программы, поэтому не отстанет от её обновлений.

Формат данных и налоговые правила не изменились.

## 0.0.77 — 2026-11-04

### Исправлено

- На экране «Лицензия» под заголовком видна метка о резервной копии
  («Копия: 10 дней назад», «Копии ещё нет»), когда пора её сделать.
  Напоминать о копии программа обязана на каждом экране, а этот с версии
  0.0.60 молчал: на телефоне человек, открывший программу сразу на нём,
  напоминания не видел.

Формат данных и налоговые правила не изменились.

## 0.0.76 — 2026-11-04

### Добавлено

- Экран «О программе» в профиле. На нём версия программы и формат данных —
  их называют, сообщая о проблеме, — срок пробного периода или ключа
  лицензии, версия налоговых правил и день их последней сверки с законом,
  акты, на которых стоят правила, с днём сверки каждого, и оговорка
  о расчёте: программа считает по тексту закона, как его прочитал автор,
  это не налоговая консультация, и числа перед подачей расчёта и уплатой
  стоит сверить с бухгалтером. Версия программы видна и в строке
  «О программе» на экране профиля — даже когда сам экран не загрузился.

Формат данных и налоговые правила не изменились.

## 0.0.75 — 2026-11-03

### Добавлено

- Актов по одному счёту может быть несколько — этапы одной услуги: по закону
  услуга оказана, когда исполнитель её завершил, в том числе по этапам,
  предусмотренным договором (НК, ст. 40, ч. 4, п. 1 «բ»), и доход по счёту —
  сумма его актов, каждый по своему дню оказания. Карточка счёта говорит, на
  сколько по нему выпущено актов, а форма следующего акта — что он новый
  этап, сколько осталось до суммы счёта и что у этапа своя дата оказания
  услуги, а у суммы в валюте — свой курс ЦБ.

### Изменено

- Акт по счёту не выпускается, если вместе с уже выпущенными актами он
  больше счёта, и не выпускается в другой валюте: второй акт с теми же
  строками удвоил бы доход в книге и налог, а программа молчала. Форма
  говорит это сразу, под итогом, а «Акт по этому счёту» пропадает, когда акты
  закрыли счёт целиком. Вернуть аннулированный акт можно, только пока за ним
  осталось место.
- Если по счёту уже выпущены акты больше его суммы или акт в другой валюте —
  так можно было до этой версии, — карточка счёта говорит это словами: на
  сколько акты больше счёта и что лишний, выпущенный дважды по ошибке,
  аннулируют, а акт в другой валюте выпускают заново в валюте счёта.

Формат данных и налоговые правила не изменились: прежние акты читаются как
есть.

## 0.0.74 — 2026-11-03

### Добавлено

- Выгрузка для бухгалтера говорит обо всём, в чём файл расходится с поданным.
  Выгрузка отдаёт книгу такой, какая она сейчас, и если квартал периода закрыт,
  а записи потом поправили, числа в файле уже не те, что в поданном расчёте.
  Теперь над ссылками на файлы, ещё до скачивания, сказано о каждом таком
  квартале, со ссылкой на него на экране налога, а если с тех пор сменились
  налоговые правила — что часть расхождения может быть от них. Квартал, чей
  расчёт сейчас посчитан не целиком, назван спокойнее: сравнивать его
  с поданным пока не с чем — чего не хватает, говорит экран налога.
- В файле Excel (XLSX) — третий лист «Закрытые кварталы»: у каждого закрытого
  квартала периода — версия правил закрытого расчёта и нынешняя, доход и налог
  закрытого расчёта и те же числа по книге сейчас, а рядом — совпадают они,
  расходятся или сравнить нельзя. Чего из двух сумм не видно, сверка говорит
  словами, как экран налога: налог тот же, а другие строки расчёта разошлись,
  или с какого дня — общий режим. Бухгалтер видит файл, а не экран, — так он
  узнает о правке после закрытия сам. Числа «сейчас» стоят, только когда
  расчёт полный: часть суммы выглядела бы расчётом. В CSV листа нет: они для
  программ учёта, книга и документы.

### Изменено

- Сколько строк в валюте без курса ЦБ, выгрузка говорит до скачивания,
  рядом с остальным, а не после файла.
- Нечитаемые закрытые кварталы и записи переноса выгрузка называет вместе
  с другими нечитаемыми записями, а пока закрытые кварталы не прочитаны,
  файл Excel не собирается и экран говорит это словами: пустой лист читался
  бы «ничего не закрыто».

Формат данных и налоговые правила не изменились.

## 0.0.73 — 2026-11-03

### Добавлено

- Выгрузка для бухгалтера: под списком книги можно скачать квартал, который
  она показывает, или весь его год — файлом Excel (XLSX) с двумя листами,
  доходы и расходы и документы, или двумя файлами CSV. В книге — те же
  строки, что на экране: доход из выпущенных счетов и актов и записи, с днём
  оказания или получения, документом продавца, видом расхода, кодом
  и строкой налога, курсом ЦБ, суммой в драмах и днём оплаты. В документах —
  выпущенные и аннулированные счета и акты периода по дате документа:
  клиент и его ИНН, суммы, оплата и остаток, статус на день выгрузки,
  подпись клиента, основание акта и отметка о расчётном документе ՊԵԿ.
  Курс и доход в драмах — как в карточке документа, только у того, что
  даёт доход: у счёта с актом доход — акт, а у аннулированного дохода нет,
  поэтому столбец не удваивает оборот; отметка ՊԵԿ у такого счёта — у его
  акта.
- В XLSX суммы — числами, а даты — датами: Excel и Google Таблицы их
  складывают и сортируют, а слова — на языке программы. CSV — с запятой
  между полями, точкой в дробной части и датами вида 2026-11-03, для
  программ учёта; Excel с русскими или армянскими настройками Windows
  открыл бы его одной колонкой, поэтому таблицам — XLSX.
- Текст, который Excel принял бы за формулу, — имя клиента или «за что»,
  начинающиеся с «=», «+», «-» или «@», в том числе после точки с запятой
  внутри текста, — в выгрузке остаётся текстом.
- Выгрузка работает и без лицензии: это ваши данные. Нечитаемые записи
  в неё не попадают, и экран называет их число, а после файла — сколько
  в нём строк в валюте без курса: сумма в драмах у них пустая.

Формат данных и налоговые правила не изменились.

## 0.0.72 — 2026-11-03

### Добавлено

- Автокопия в папку: в Chrome и Edge на компьютере на экране копии можно
  выбрать папку OneDrive, Google Drive или Dropbox. Программа заводит в ней
  свою папку «Kvartik», и копия сама ложится туда тем же файлом под тем же
  паролем, что и ручная: через минуту после правки и не чаще раза в десять
  минут, когда уходите со вкладки и хотя бы раз в день, пока программа
  открыта. Облако уносит её с устройства, а браузер, стёрший данные,
  больше не оставляет человека без копии. Остаются семь последних
  автокопий этого компьютера; ручные копии, файлы другого компьютера и всё
  прочее в папке программа не трогает, а две вкладки пишут по очереди.
- Пароль копий для автокопии вводится один раз: ключ из него программа
  хранит на этом устройстве со своей солью, так что он открывает только
  автокопии, а не ручные копии, отправленные бухгалтеру. Раз в месяц
  программа просит пароль ввести, чтобы он не забылся, — карточкой на
  главном экране и полем на экране копии. Сменить папку можно тоже только
  паролем, а после «Забыли пароль?» автокопия ждёт новый пароль.
- После перезапуска браузера Chrome снова спрашивает разрешение писать
  в папку: если есть что сохранить, на главном экране появляется кнопка
  «Разрешить запись», а в окне браузера можно выбрать разрешение «при каждом
  посещении», чтобы он больше не спрашивал.

### Изменено

- Сделанная автокопия считается копией: она сдвигает день последней
  копии, и напоминания «копии не было неделю» нет, пока автокопии идут.
  Встали — папку удалили, разрешение снято, диск полон, — день перестанет
  сдвигаться, и напоминание вернётся, как без автокопии.
- В Safari, Firefox и на телефонах экран копии говорит, что автокопия есть
  в Chrome и Edge на компьютере, а здесь копию сохраняют вручную.

Формат данных и копии не изменился: файл автокопии — та же копия, её
открывает и прежняя версия программы. Налоговые правила не изменились.

## 0.0.71 — 2026-11-03

### Добавлено

- «Первые шаги» на главном экране ведут нового человека от пустой программы до
  первого счёта: реквизиты, вид деятельности, клиент, счёт и его PDF. Какой шаг
  следующий, программа узнаёт по данным, поэтому можно прерваться где угодно
  и вернуться. Карточку можно скрыть, а тем, у кого уже есть документы, она не
  показывается.
- Реквизиты из первых шагов заполняются короткой формой: без номера регистрации,
  телефона, почты, логотипа и данных для годовых платежей. Их можно добавить
  потом в профиле. Форма сразу открывается со строками счёта и кода, а после
  сохранения или отмены возвращает на главный экран к следующему шагу.
- Под кодом деятельности в профиле сразу видно ставку и последний день расчёта
  и налога за текущий квартал.
- На iPhone, iPad и Mac после выбора языка программа предлагает сначала
  установиться: установленная не видит данных браузера. Можно продолжить и без
  установки.
- Первый экран говорит о пробном периоде: 14 дней бесплатно, без регистрации.

Формат данных и налоговые правила не изменились.

## 0.0.70 — 2026-11-02

### Изменено

- Квартал 2025 года с общепитом говорит, что посчитан по правилам Еревана: кто
  работал только вне Еревана, в том году считал по прежним правилам, и такой
  квартал программа советует считать с бухгалтером. Те же слова стоят над числами
  для расчёта.
- Если рядом с общепитом есть доход другой строки, экран налога спрашивает
  о заявлении об общепите: у подавшего его такой доход идёт одной строкой, и её
  надо выбрать у кода в профиле.

Налоговые правила 2026.8: новая запись о том, что до 1 января 2026 года общепит
только вне Еревана считался по прежней редакции кодекса (ՀՕ-285-Ն, ст. 16, ч. 6);
числа налога не меняются. Формат данных не изменился.

## 0.0.69 — 2026-11-02

### Добавлено

- Кто родился до 1974 года и вступил в накопительную пенсию сам, может указать
  в профиле день заявления о выборе фонда, и соцплатёж считается с месяца после
  него. Раньше месяцы шли с начала года, а экран просил сверить их с бухгалтером.
  Если заявление подано так поздно, что до конца года месяцев не остаётся, экран
  говорит, что платежа за этот год нет.
- Гражданина 65 лет и старше профиль спрашивает, резидент ли он Армении. Резидент
  видит, что взнос медстраховки за него платит государство, нерезидент — свой
  взнос, а раньше взнос оставался непосчитанным со словами «сверьте
  с бухгалтером».

### Изменено

- Подпись к периодам остановки деятельности говорит, какой день вписать, если
  заявление подано позже дня, названного в нём: раньше дня подачи заявление не
  действует.
- У иностранца без вида на жительство экран годовых платежей по-прежнему не
  считает соцплатёж, но теперь говорит, что у граждан стран ЕАЭС это не точно:
  соглашение о пенсиях трудящихся от 20.12.2019 говорит о тех же условиях, что
  у граждан страны работы, а разъяснения для ИП нет.
- Вступившему в накопительную пенсию сам экран напоминает, что в пенсионном
  возрасте соцплатёж прекращается только по заявлению. В год 65-летия экран
  больше не обещает, что взнос платит государство, а говорит, что это только за
  резидента.

Формат данных 14: новые поля профиля; копию этой версии прежняя программа не
откроет и скажет почему. Налоговые правила не изменились.

## 0.0.68 — 2026-11-01

### Добавлено

- У дохода — счёта, акта и записи книги — можно выбрать строку налога, если она
  не та, что у кода деятельности: «аренда, проценты, роялти» или «продажа
  имущества». Раньше такой доход шёл строкой кода, и у IT лицензия или проданный
  ноутбук облагались 1 % вместо 10 %. Вопрос свёрнут одной строкой в форме
  и в карточке выпущенного документа, в карточке выбор сохраняется сразу, у
  выбранной строки видна ставка, а код такому доходу не нужен, даже если коды
  профиля облагаются по-разному. Счёт и акт — одна услуга: строка переходит
  между ними, а повтор счёта берёт её с собой, и месячный счёт за аренду
  остаётся арендой.
- Такой доход считается в обороте всех видов: для порога, для гербового сбора
  и для долей общих расходов, если видов деятельности несколько, а в числах для
  расчёта он идёт строками 15 и 20 формы. Уйти с налога с оборота он не заставит,
  даже если единственный код профиля его закрывает: это не деятельность по коду.
  Кто подал заявление об общепите и отметил это строкой 7 у кода, считает только
  по строкам 6 и 7, и у него такой доход — строка 7.
- В квартале с таким доходом форма расхода спрашивает вид деятельности и при
  одном коде. Расход без вида считается общим, и его доля уходит на строку без
  вычета: так велит закон для административных и сбытовых расходов, а экран
  налога это называет. Товар и прямые расходы человек относит к своей строке,
  и они идут в вычет целиком.
- Подсказки у выбора: что сюда не идёт, в какой день считать доход от аренды
  и недвижимости, что плата за свою программу — спорный случай и что у зданий,
  земли и части автомобилей может действовать нижняя граница дохода. Программа
  её не считает и советует сверить с бухгалтером.

### Изменено

- Карточка счёта с актом всегда говорит, что курс, вид деятельности и строка
  налога указываются у акта: раньше у счёта в драмах с одним кодом она молчала.
- Без кодов в профиле общий расход рядом с таким доходом не пропадает молча:
  окно просит указать коды, и квартал не закрывается.

### Исправлено

- Код деятельности у выпущенного документа можно снять, когда он больше не нужен:
  «Сохранить вид деятельности» ничего не делала и ничего не говорила.
- Слова о долях дохода по кодам верны и для дохода без кода при нескольких кодах.

Формат данных 13: у документа и записи книги новое поле со строкой налога.
Копию этой версии прежняя программа не откроет и скажет почему. Налоговые правила
не изменились.

## 0.0.67 — 2026-11-01

### Исправлено

- Квартал раньше 2025 года больше нельзя закрыть. Кнопка «Закрыть квартал» стояла
  и там, а такой закрытый квартал потом не читался, и окно всё время говорило
  о нечитаемом закрытом квартале. Налог программа считает с 2025 года.

Формат данных и налоговые правила не изменились.

## 0.0.66 — 2026-11-01

### Добавлено

- Перенос вычета с кварталов до программы. Кто начал вести книгу не с 2025 года,
  может указать на экране налога остаток из последнего поданного расчёта, из
  поля «Перенос на следующие кварталы». С него начинается цепочка переноса, и
  вычет больше не выходит меньше настоящего. Если переноса не было, достаточно
  сохранить пустые поля: программа перестанет спрашивать.

### Изменено

- Вопрос о неизвестном переносе теперь стоит во всех кварталах, куда он тянется,
  а не только в первом. Так же и пометка у поля x.7 в числах для расчёта.
  Закрытый квартал цепочку обрывает: дальше перенос идёт из него. Но пустой
  закрытый квартал, например закрытый до первой записи, о переносе не знает
  ничего, и вопрос остаётся.
- Вопроса нет там, где переноса быть не могло: у ИП, зарегистрированного в первом
  квартале книги или позже, и после ухода с налога с оборота. В I квартале 2025
  года о нём спрашивается только у торговли: из расчётов до 2025 года он есть
  только у неё.
- Если перенос указали уже после закрытия квартала, расчёт разойдётся с поданным,
  и окно это покажет, как при любой правке закрытого квартала.

Налоговые правила, версия 2026.7: новая запись о том, у каких строк мог быть
перенос. На начало I квартала 2025 года — только у торговли (закон ՀՕ-285-Ն,
ст. 16, ч. 3), с II квартала 2025 года — у торговли, производства, общепита
и прочей деятельности (Налоговый кодекс, ст. 258, ч. 7). Числа налога сами по
себе не изменились.

Формат данных, версия 12: новый вид записи — перенос. Копии прежних версий
открываются как раньше, а копию этой версии прежняя программа не откроет
и скажет, что копия новее неё.

## 0.0.65 — 2026-11-01

### Добавлено

- После «Открыть снова» в сообщении есть «Вернуть»: квартал снова закрыт с числами
  и версией правил поданного расчёта, а не пересчитанными. Если квартал тем
  временем закрыли заново, остаётся новое закрытие.

### Изменено

- Закрытый квартал, чей расчёт разошёлся с поданным, виден сразу. Например, вы
  внесли забытый акт с днём услуги в этом квартале: над карточкой налога на
  главном экране встанет его карточка с налогом сейчас и в закрытом квартале,
  а экран налога откроется на нём. Раньше недоплату увидел бы только тот, кто сам
  перелистнул квартал. Квартал к уплате с главного экрана не уходит.
- У закрытого квартала экран налога показывает поданные числа, сумму и строки
  расчёта, а пересчёт — расхождением над ними. Доход по месяцам у разошедшегося
  квартала скрыт: поданный расчёт месяцев не хранит, и они не сошлись бы с его
  доходом.
- Если налог тот же, а разошлись строки расчёта, например перенос, окно говорит
  это словами, а не двумя одинаковыми суммами. Если налог сейчас не посчитать,
  окно говорит и это, а не «0 ֏» и не часть суммы.
- Пока расчёт закрытого квартала неполон, карточки на главном экране нет: второй
  код деятельности в профиле или нечитаемая запись не значат, что поданное
  неверно. Экран самого квартала называет, чего не хватает.
- С поданным сверяются числа формы. Если у расхода только выбрали вид
  деятельности, поля формы те же и новый расчёт не нужен, поэтому расхождения
  нет. А уход с налога с оборота после закрытия квартала считается расхождением,
  даже если строки те же.

### Исправлено

- Карточка налога на главном экране открывает свой квартал, даже если экран
  налога перед этим перелистнули на другой.

Формат данных и налоговые правила не изменились.

## 0.0.64 — 2026-11-01

### Изменено

- Форма расхода говорит, что в вычет не идут проценты по кредитам, а по
  прочтению закона — и штрафы, налоги и пошлины, кроме вошедших в цену товара:
  закон вычитает только прямые, административные и сбытовые расходы (НК,
  ст. 258, ч. 6; ст. 121, ч. 7 и 8). Вид «зарплата, налог, пошлина, услуга
  банка» стал «зарплатой и комиссией банка»: прежняя подпись вела к вычету,
  которого нет. Записи, сделанные раньше, считаются как были: если вы
  записывали так налог, поменяйте вид.
- Экран налога называет общие расходы, которые не дали вычета. Так бывает,
  когда весь доход квартала идёт по строкам без вычета, например только IT.
  Расход, который относится к одному виду деятельности, стоит отметить этим
  видом: тогда вычет перенесётся на следующие кварталы.
- «Числа для расчёта» подсказывают, как вводить: в форме код разбит на
  ячейки — буква раздела и по цифре, а поле, которое система считает сама,
  вручную не заполняется, и там достаточно сверить число.
- Расчёт налога не изменился: он сошёлся с примерами ՊԵԿ и бухгалтеров.
  Сайт собирается Leptos 0.8.23 и wasm-bindgen 0.2.130 вместо 0.8.22 и 0.2.129:
  в работе программы это незаметно. Формат данных и налоговые правила не
  изменились.

## 0.0.63 — 2026-11-01

### Изменено

- Новая версия ставится сама: нажимать «Обновить» больше не нужно. Как только
  она скачалась, программа перезагружается на том же экране, а потом
  показывает окно «Что нового» с кнопкой «Понятно»: так у всех последняя
  версия и свежие правила налога без лишнего нажатия. Закрытое окно больше не
  встаёт, незакрытое встанет при следующем открытии.
- Начатое не пропадает: пока открыта форма, идёт восстановление из копии или
  начат ввод вне формы — оплата, курс, вид деятельности, подпись и расчётный
  документ в карточке, ключ лицензии, пароль копии, — пока копия собирается
  и пока её файл на экране копии, новая версия ждёт, а над экраном об этом
  сказано словами.
- У кого сейчас прежняя версия, тот ещё один раз увидит окно с «Обновить»:
  оно живёт в самой прежней версии.
- Формат данных и налоговые правила не изменились.

## 0.0.62 — 2026-10-27

### Изменено

- Срок подачи заявления о налоге с оборота и всеобщей декларации,
  перенесённый с выходного или праздника на следующий рабочий день, больше
  не сопровождается словами «надёжнее успеть до него»: так переносит сроки
  и сам ՊԵԿ — 26 октября 2026 года он объявил, что срок деклараций,
  воскресенье 1 ноября, по закону о нормативных правовых актах кончается
  2 ноября. У сроков, к которым платят, — налога за квартал, годовых
  платежей, взноса медстраховки — окно говорит, что заплатить надёжнее до
  дня по закону: о переносе дня уплаты ՊԵԿ не говорил. Те же слова —
  в личном файле календаря и в общем календаре сроков на сайте.

Формат данных и налоговые правила не изменились.

## 0.0.61 — 2026-10-27

В программе ничего не изменилось: ключи лицензии автор теперь выпускает
своей программой на своей машине — на ИНН (ՀՎՀՀ), тариф и последний день
срока. Ключ подписан той парой, по которой его проверяет программа,
проверен так же, как она проверит его при вводе, и выдаётся, только когда
записан в журнал выданных ключей у автора. Сайт собирается Trunk 0.22.1
вместо 0.22.0: он отличается только новыми версиями своих библиотек, среди
них tokio 1.54.1 без уязвимости RUSTSEC-2026-0384. Формат данных
и налоговые правила не изменились.

## 0.0.60 — 2026-10-27

### Добавлено

- Лицензия и пробный период. Пробный период — 14 дней с первого открытия
  программы на устройстве, без регистрации; у тех, кто уже работает
  в программе, отсчёт идёт с первого открытия этой версии. После срока
  нельзя выпустить новый счёт или акт и открыть «Числа для расчёта», а всё
  остальное работает всегда: данные, черновики, доходы и расходы, налог на
  экране, оплаты, аннулирование, PDF выпущенных документов и резервная
  копия. Числа кварталов, кончившихся в срок, остаются открытыми и после
  него — последний оплаченный квартал можно подать.
- Экран «Лицензия» в профиле: до какого дня идёт срок, ввод ключа
  и введённые ключи. Ключ выдаёт автор программы на ИНН (ՀՎՀՀ) ИП из
  профиля; он работает на любом числе устройств и без сети, хранится вместе
  с данными и переезжает с резервной копией. Ключ можно вставить как он
  пришёл — с пробелами и переносами строк; опечатку, ключ для новой версии
  программы и ключ на другой ИНН окно называет словами.
- На главном экране — карточка: сколько осталось пробного периода, что
  ключ кончается (за месяц до конца) и что срок кончился.
- В форме профиля, если при введённом ключе правят ИНН, — предупреждение,
  что ключ выдан на прежний ИНН; сохранить профиль это не мешает.
- Формат данных — версия 11 (новый вид записи — ключ лицензии): прежние
  версии копию этой не откроют и скажут, что она новее. Налоговые правила не
  изменились.

## 0.0.59 — 2026-10-23

### Исправлено

- Армянские подписи: определённый артикль перед словом на гласный звук —
  «ն», как требует орфография, а не «ը»: «տեսակն ակտում», «Ժամկետներն
  օրացույցում». Исправлены одиннадцать подписей окна, описание общего
  календаря сроков на сайте и три прежние заметки «Что нового». Перед
  словами на «ե», «ո» и союзом «և» артикль «ը» остаётся: в начале слова
  они звучат [йе], [во] и [йев].

Формат данных и налоговые правила не изменились.

## 0.0.58 — 2026-10-23

### Изменено

- Программа открывается быстрее: подписи экранов, которые грузятся
  отдельно, — счетов, книги, клиентов, налога, профиля и PDF — больше не
  скачиваются вместе с главным экраном, а приходят со своим экраном. Первый
  заход на телефоне с медленной сетью скачивает на 40 КБ меньше, и рабочий
  экран встаёт за 2,7 с вместо 2,95; программа целиком ложится в память
  для работы без сети тоже чуть раньше.

Формат данных и налоговые правила не изменились.

## 0.0.57 — 2026-10-22

В программе ничего не изменилось: библиотека tokio, которую берут
проверки сборки на машине и в CI, обновлена с 1.54.0 до 1.54.1 — у 1.54.0
нашлась уязвимость (RUSTSEC-2026-0384, гонка в `tokio::time::Interval`),
и проверка чужого кода перед выкладкой не пропустила 0.0.56 к людям.
В программу tokio не попадает. Числа для расчёта ՊԵԿ из 0.0.56 приходят
с этой версией.

## 0.0.56 — 2026-10-22

### Добавлено

- Числа для расчёта ՊԵԿ. На экране налога — кнопка «Скопировать числа для
  расчёта»: она открывает налог квартала полями формы расчёта налога
  с оборота (приказ ՊԵԿ 299-Ն) с номерами, как в самой форме, — у прочей
  деятельности 9.1 — доход, 9.4.1 и 9.4.2 — расходы, 9.7 — перенос
  с прошлых кварталов, 9.10 — налог к уплате, у торговли, производства
  и общепита — их разделы 5, 6 и 7, а ниже — строки 11–21 с доходом,
  ставкой и налогом каждого вида дохода, 22 — итог и 27 — оборот. Номер
  поля в программе тот же, что в форме, поэтому число не нужно искать.
- У каждого числа — кнопка «скопировать»: число ложится в буфер обмена
  цифрами, без пробелов и знака драма, — так его примет поле формы.
  Ставки форма ставит сама, и кнопки у них нет. «Скопировать всё» отдаёт
  все поля текстом — например, чтобы отправить бухгалтеру.
- У закрытого квартала — числа поданного расчёта, даже если данные потом
  поменялись: тогда экран говорит, что нужен уточнённый расчёт. У
  открытого — только когда квартал посчитан целиком: иначе экран говорит,
  чего не хватает, а у квартала, в котором вы ушли с налога с оборота, —
  что его расчёт за бухгалтером.
- Таблица «Доход по видам деятельности» из конца формы: коды деятельности
  с буквой раздела и доля дохода по каждому, по убыванию и ровно 100 %
  в сумме. Когда коды облагаются по одной строке налога, вид у дохода
  программа не спрашивает — тогда доли по кодам экран просит вписать
  самим. У закрытого квартала таблицы нет: доли программа не хранит,
  они — в поданном расчёте.
- Прямые расходы (x.4.1) и сбытовые с административными (x.4.2) книга не
  различает, поэтому, когда расходы есть, эти два поля экран не заполняет,
  а просит разделить между ними сумму x.4 — налог от деления не меняется.

### Изменено

- Экран налога и экран чисел листают один и тот же квартал: числа
  открываются на квартале, который был на экране налога, а «Назад»
  возвращает на него.
- Налоговые правила — версия 2026.6: номера полей формы расчёта налога
  с оборота — по приказу ՊԵԿ 299-Ն в редакции приказов 1430-Ն и 420-Ն, за
  отчётные периоды с 2025 года. Ставки, пороги и сроки не изменились.
- Формат данных не изменился: копию этой версии откроет и 0.0.55.

## 0.0.55 — 2026-10-21

### Добавлено

- Отметка «расчётный документ выписан в системе ՊԵԿ». Расчётный документ
  по услуге — у ИП без НДС это «հաշիվ վավերագիր» (счёт-фактура) —
  выписывают в системе ՊԵԿ сами, в день окончания услуги или её этапа,
  и счёт программы его не заменяет. Теперь в карточке выпущенного счёта
  или акта видно, до какого дня его выписать и прошёл ли этот день,
  а выписав документ там, человек отмечает это здесь — днём и серией
  с номером из системы (их можно не записывать). Отметка видна в истории
  документа и снимается кнопкой «Снять отметку». Программа сама документ
  не выписывает и никуда не отправляет.
- Отметка — о поставке, как доход в книге: у счёта, по которому выпущен
  действующий акт, она у акта, а акт по отмеченному счёту выпускается уже
  отмеченным, и второй раз отмечать не нужно.
- Над списком счетов и актов — сколько документов без отметки, и «Показать
  только без отметки» оставляет в списке их одних: у каждого вместо
  статуса — срок («Срок прошёл», «Срок сегодня», «Срок 31.10.2026»). На
  главном экране программа напоминает, когда срок выписки наступил или
  прошёл, и ведёт к этому списку.
- Документы, выпущенные до этой версии, программа невыписанными не
  считает: отметить их было негде, и выписан ли их расчётный документ, она
  не знает и так и говорит в карточке. В список без отметки и в напоминание
  они не попадают, а отметить их можно.

### Изменено

- Подсказка у даты оказания услуги говорит, что это день окончания услуги
  или её этапа: по нему доход попадает в квартал и в этот же день
  выписывают расчётный документ.
- Формат данных — версия 10: копию этой версии прежние версии программы не
  откроют и скажут, что она новее.
- Налоговые правила — версия 2026.5: последний день выписки расчётного
  документа по услуге — день её оказания (Налоговый кодекс, ст. 56, ч. 4;
  с 1 сентября 2026 года — её п. 2 в редакции ՀՕ-309-Ն, для услуг момент
  тот же).

## 0.0.54 — 2026-10-21

### Добавлено

- Сроки в календаре телефона и почты. Пока программа закрыта, она
  напомнить не может, а календарь Google, Apple или Outlook — может. На
  экране сроков «Скачать мои сроки» отдаёт файл календаря с несделанными
  сроками на год вперёд и суммами на день скачивания: налог закончившегося
  квартала, годовые платежи (с пометкой, если посчитано не всё) и взнос
  медстраховки. Чего программа посчитать не может — налог без курса,
  сроки без данных профиля, — файл говорит словами, а не нулём. У каждого
  события — напоминания за неделю и за день до срока в 9 утра, слова
  о переносе с нерабочего дня и ссылка на программу.
- Общий календарь сроков ИП на налоге с оборота на армянском, русском
  и английском — на сайте, для подписки: `kvartik.com/calendar/hy.ics`,
  `ru.ics` и `en.ics`. Кнопка «Подписаться на общий календарь» открывает
  календарь iPhone, Mac или Outlook, а адрес для Google Календаря — на
  экране. В нём сроки с года последней сверки налоговых правил по конец
  следующего, и новые правила доходят до подписчиков сами, с выкладкой.
- Экран говорит честно, что сработают ли напоминания, решает программа
  календаря: у подписки их бывает нужно включить в её настройках.
- Формат данных не изменился; налоговые правила не изменились.

## 0.0.53 — 2026-10-20

### Добавлено

- Сроки — экран во вкладке «Налог»: последние дни на год вперёд —
  расчёт и налог с оборота за квартал (20-го числа месяца после
  квартала), заявление о налоге с оборота (20 февраля, у нового ИП — через
  20 дней после учёта), налог на прибыль, соцплатёж и гербовый сбор
  (20 апреля), взнос медстраховки и — гражданам — всеобщая декларация
  о доходах (за 2025 год — до 1 ноября 2026, дальше — до 1 июля). Срок,
  выпавший на выходной, праздник или день, объявленный правительством
  нерабочим, переносится на следующий рабочий, и везде рядом с перенесённым
  днём программа советует успеть до дня по закону: что перенос касается
  налоговых сроков, — прочтение закона. За квартал, целиком попавший
  в остановку деятельности, срока нет. Если в профиле нет дня регистрации,
  гражданства или года рождения, экран говорит, каких сроков из-за этого
  в списке нет, и ведёт в профиль.
- На главном экране — напоминание за неделю до срока: «через 5 дней»,
  «завтра», «сегодня последний день», а о квартале, который после срока
  не закрыт, — «срок прошёл». Закрытый квартал считается поданным, о нём
  не напоминают. Пока программа закрыта, уведомлений нет — экран сроков
  говорит это словами.
- На карточке налога — «Налог к уплате до …», а на экране налога — до
  какого дня подать расчёт и заплатить налог за квартал.

### Изменено

- Срок годовых платежей на их карточке и экране тоже переносится
  с нерабочего дня.
- Налоговые правила — версия 2026.4: сроки расчёта и уплаты налога
  с оборота (НК, ст. 259, 261, 262; ст. 53, ч. 8), заявления о нём
  (ст. 254, ч. 1) и всеобщей декларации о доходах (ст. 156, ч. 4.1; за
  2025 год — закон ՀՕ-324-Ն, ст. 10, ч. 3), перенос последнего дня на
  рабочий (закон ՀՕ-180-Ն, ст. 32, ч. 4; Трудовой кодекс, ст. 142 и 155),
  нерабочие дни закона о праздниках (с 21 января 2026 года — и 27 января,
  закон ՀՕ-1-Ն) и решение правительства 109-Ն (4 мая 2026 года —
  нерабочий день, суббота 18 апреля — рабочий).
- Формат данных не изменился.

## 0.0.52 — 2026-10-20

### Изменено

- Кнопка «Установить» на главном экране теперь есть всегда, пока
  программа не установлена, — в любом браузере. Раньше раздел «Установка»
  появлялся, только когда Chrome или Edge сами предлагали установку, и
  словами на iPhone и iPad, а в Safari на Mac, Firefox и Samsung Internet
  о том, что программу можно установить, человек не узнавал. Где браузер
  ставит программу сам, кнопка задаёт его вопрос; где нет — раскрывает
  слова, как поставить программу из меню именно этого браузера: Safari на
  iPhone, iPad и Mac, Chrome, Edge и Samsung Internet, Firefox на Android
  и Windows. Firefox на Mac и Linux программу не ставит — тогда кнопка
  говорит, в каком браузере её поставить.
- На Mac, как на iPhone и iPad, программа просит установить её до того, как
  вводить данные: программа из Dock не видит данных Safari, а перенести их
  можно только резервной копией.
- Слова об установке на iPhone и iPad теперь верны и для iOS 27 и iPad:
  где искать «Поделиться» и что «Открыть как веб-приложение» должно
  остаться включённым.
- Отказались от вопроса браузера об установке — кнопка «Установить» не
  пропадает: Chrome задаёт его снова, а нет вопроса — кнопка объясняет, как
  установить из меню.
- Формат данных не изменился.

### Исправлено

- В Chrome на весь экран (F11) раздел «Установка» больше не пропадает:
  программа принимала такую вкладку за установленную.

## 0.0.51 — 2026-10-20

### Изменено

- В окне новой версии на армянском список изменений озаглавлен
  «Ինչն է թարմացվել կամ ավելացել» вместо «Ինչ նոր կա». Окно рисует
  работающая версия, поэтому новый заголовок появится со следующего
  обновления после этого. Формат данных не изменился.

## 0.0.50 — 2026-10-20

### Исправлено

- На главном экране кнопка «Установить» больше не стоит вплотную
  к карточке налога под ней: раздел «Установка» отделён от карточек тем же
  отступом, что и они друг от друга. Формат данных не изменился.

## 0.0.49 — 2026-10-20

### Добавлено

- Годовые платежи — экран внутри вкладки «Налог» и карточка на главном
  экране: налог на прибыль, соцплатёж и гербовый сбор за год, срок —
  20 апреля следующего года, и сколько откладывать в месяц, чтобы к сроку
  набралась вся сумма. Годы листаются стрелками. Когда посчитано не всё,
  карточка, экран и строка на экране налога так и говорят, а сумма —
  только посчитанное.
- Налог на прибыль и соцплатёж — 5 000 ֏ за каждый месяц на налоге
  с оборота, при любом обороте: с месяца регистрации ИП и без целых месяцев
  остановки деятельности. Соцплатёж платят родившиеся с 1974 года и те, кто
  вступил в накопительную пенсию сам; иностранец без вида на жительство —
  нет.
- Гербовый сбор — по обороту года: с 2026 года 12 000 ֏ до 12 000 000 ֏
  и 120 000 ֏ выше, за 2025 год — прежняя шкала (18 000, 24 000, 48 000
  или 120 000 ֏). Если дохода за год нет, закон читается двояко, и экран
  советует осторожно отложить нижнюю ступень.
- Взнос медстраховки — своей карточкой: за 2026 год 129 600 ֏ до 20 июля
  2026 года, если оборот 2025 года больше 2 400 000 ֏ (по поданным
  расчётам: уменьшение дохода в книге после закрытия квартала его не
  снижает), а с 2027 года — 10 800 ֏ каждый месяц у всех ИП.
- Ушли с налога с оборота посреди года — месяцы до ухода посчитаны,
  а налоги за месяцы после него экран велит считать с бухгалтером; весь
  год на общем режиме — тоже к бухгалтеру.
- Чего расчёту не хватает — года рождения, ответа о пенсии, гражданства,
  даты регистрации, оборота прошлого года, курса, — экран говорит словами,
  а где закон молчит или читается двояко, советует сверить с бухгалтером.
- В профиле — дата государственной регистрации ИП: с её месяца считаются
  налог на прибыль и соцплатёж.

### Изменено

- Формат данных — версия 9: у профиля новое поле. Прежние версии программы
  копию, сделанную этой, не откроют и скажут, что она новее.
- Налоговые правила — версия 2026.3. Налог на прибыль ИП на налоге
  с оборота — 5 000 ֏ в месяц, до 20 апреля следующего года (Налоговый
  кодекс, ст. 125, ч. 3, и ст. 136, ч. 4, в редакции закона ՀՕ-285-Ն,
  с 2025 года). Соцплатёж — 5 000 ֏ в месяц в тот же срок (закон
  ՀՕ-244-Ն, ст. 6 и 7). Гербовый сбор ИП — за 2025 год по прежней шкале,
  с 2026 года — 12 000 или 120 000 ֏ по обороту года (закон ՀՕ-245-Ն,
  ст. 9, 11, 12 и 15; ՀՕ-477-Ն). Взнос медстраховки — 10 800 ֏ в месяц:
  за 2026 год — 129 600 ֏ до 20 июля 2026 года у ИП с оборотом 2025 года
  больше 2 400 000 ֏, с 2027 года — помесячно до 20-го числа следующего
  месяца (закон ՀՕ-459-Ն, ст. 13, 14, 45 и 46, в редакции ՀՕ-135-Ն).

## 0.0.48 — 2026-10-20

### Исправлено

- В карточке счёта, по которому выпущен действующий акт, больше нет
  «Указать курс ЦБ» и выбора вида деятельности: доход в книгу и налог
  идёт по акту, и курс, указанный у такого счёта, ни на что не влиял —
  а программа молча это принимала и ещё писала, что без курса «в книге
  этот доход без суммы в драмах». Теперь карточка говорит, что курс и вид
  деятельности указываются у акта. Формат данных не изменился.

## 0.0.47 — 2026-10-20

### Добавлено

- Налог с оборота за квартал. На главном экране — карточка налога: за
  прошлый квартал, пока его расчёт подаётся, — «к уплате», за текущий —
  сколько набежало. Новая вкладка «Налог» показывает квартал целиком:
  доход по месяцам и расчёт по строкам формы расчёта ՊԵԿ — оборот ×
  ставка, вычет расходов, нижний предел и перенос вычета на следующие
  кварталы, — а внизу — версию правил, по которым он сделан. Чего расчёту
  не хватило — курса, вида деятельности, кодов в профиле, — экран
  называет словами, и такой квартал не считается посчитанным. Расчёт —
  прочтение закона: сверьте его с бухгалтером.
- Ставка — по виду деятельности (Налоговый кодекс, ст. 258). У каждого
  кода деятельности в профиле — строка налога: коды высоких технологий из
  постановления правительства 142-Ն — 1 % без вычета, остальные по
  умолчанию — «прочая деятельность», 10 % с вычетом 6 % расходов и не
  меньше 4,5 %; торговлю, производство, общепит, аренду и другие строки
  выбирают сами. Если ваши коды облагаются по разным строкам, у дохода —
  в счёте, акте или записи книги — спрашивается вид деятельности.
- Порог 115 млн ֏: экран говорит, какую долю порога составляет оборот
  года. Превысили — с этого дня налог с оборота не считается, и экран
  отправляет к бухгалтеру; так же — с дня дохода по кодам 69, 70, 78.2
  и 78.3, о которых предупреждают и формы дохода.
- «Закрыть квартал»: подали расчёт — закройте квартал, его числа
  сохранятся, и перенос вычета в следующий квартал возьмётся из них.
  Поменялся расчёт закрытого квартала — изменились его данные, строка
  налога или правила, — экран налога этого квартала скажет, на сколько.
  «Открыть снова» снимает закрытие. Квартал, в котором вы ушли с налога
  с оборота, программа не закрывает: его расчёт — с бухгалтером.
- Новый вид расхода в книге — «Зарплата, налог, пошлина, услуга банка»:
  такому расходу для вычета хватает банковского платежа.

### Изменено

- Суммы в драмах по курсу — в книге и в карточке документа в валюте —
  теперь с лумами, сотыми долями драма: налог считается с них, а до
  целого драма доводится один раз, в строке расчёта, как в форме ՊԵԿ.
- Формат данных — версия 8: прежние версии программы копию, сделанную
  этой, не откроют и скажут, что она новее.
- Налоговые правила — версия 2026.2: ставки налога с оборота по видам
  деятельности с 1 января 2025 года (Налоговый кодекс, ст. 258, в редакции
  закона ՀՕ-285-Ն; 1 % для высоких технологий — по закону ՀՕ-500-Ն до
  конца 2031 года, коды — постановление правительства 142-Ն), порог
  115 млн ֏ (ст. 254 и 255) и какие расходы и с какими документами идут
  в вычет (ст. 258, ч. 6; ст. 55, ч. 12).

## 0.0.46 — 2026-10-19

В программе ничего не изменилось: её налоговые правила теперь лежат
отдельным файлом правил со своей версией — 2026.1. У каждого правила
записаны закон, статья, ссылка на текст на arlis.am, день, когда его
сверили, и дни, с которого и по который оно действует, а правило без
источника или поверх другого правила о том же программа не примет. Файл
встроен в программу и работает без сети; на нём будет строиться расчёт
налога за квартал. Пока правил в нём два, и оба прежние: кто с кодами
деятельности 69, 70, 78.2 и 78.3 не может быть на налоге с оборота
(Налоговый кодекс, ст. 254, ч. 3, п. 3.1, с 1 июля 2025 года) и кого
профиль спрашивает о вступлении в накопительную пенсию (закон ՀՕ-244-Ն,
ст. 5, — родившихся до 1974 года). Оба заново сверены с текстом закона
19 октября 2026 года, и сами правила не изменились. Формат данных не
изменился.

## 0.0.45 — 2026-10-18

### Изменено

- Новая версия программы теперь открывается окном «Что нового»: в нём —
  что изменилось в версиях новее вашей, на языке программы, и одна кнопка
  «Обновить». Окно обязательное: «Позже» в нём нет, и программа под ним не
  работает, пока вы не обновите, — так у всех последняя версия, а с ней
  и последние правила налога. Но страницу без нажатия программа
  по-прежнему не перезагружает.
- Если новая версия пришла, пока открыта форма — новый счёт или акт,
  клиент, запись книги или профиль, — окно подождёт, пока вы её сохраните
  или закроете, а до тех пор над экраном только слова о новой версии:
  начатое в форме не пропадёт. Так же оно ждёт восстановления из копии,
  пока спрашивает пароль файла и пока идёт слияние.
- Само окно появится со следующей версии: на эту, 0.0.45, обновляются
  по-старому — кнопкой «Обновить» на плашке.
- Формат данных не изменился.

## 0.0.44 — 2026-10-16

В программе ничего не изменилось: каждая версия перед выкладкой теперь
открывается в браузере собранной, как её получат люди. Проверка смотрит, что
экраны счетов, книги, клиентов и профиля открываются вместе с формами,
восстанавливается копия, собирается PDF и делается новая копия. То же
повторяется без сети, из кэша. А если часть программы не загрузилась,
окно говорит это словами с «Отменой» и открывает экран, когда сеть
вернулась. Раньше это смотрели только руками, и сломанные части могли дойти
до сайта при зелёных проверках. Формат данных не изменился.

## 0.0.43 — 2026-10-16

### Добавлено

- Опечатку в номере счёта армянского банка программа замечает сразу при
  вводе: у таких номеров 12-я цифра — контрольная (решение Центрального
  банка № 178-Ն), и если она не сходится с остальными, под номером
  появляется «Похоже на опечатку…». Номер в реквизитах с опечаткой — это
  платёж клиента, который вернётся через неделю за вычетом комиссий.
- Это только предупреждение: профиль сохраняется и с ним. Номер с буквами
  (IBAN), счёт с SWIFT-кодом банка другой страны, а также номер короче 12
  или длиннее 16 цифр не проверяются: правило ЦБ о них ничего не говорит.
- Формат данных не изменился.

## 0.0.42 — 2026-10-16

В программе ничего не изменилось: проверки в Firefox больше не обрываются
по времени — прогону всех проверок в браузере дано две минуты, а не
двадцать секунд, которых уже едва хватало и Chrome. Версия 0.0.41 с этими
проверками до сайта не дошла. Формат данных не изменился.

## 0.0.41 — 2026-10-16

В программе ничего не изменилось: проверки каждой версии теперь гоняют
программу и в Firefox, а не только в Chrome, — хранение данных, копии,
экраны и смену языка. Формат данных не изменился.

## 0.0.40 — 2026-10-16

### Добавлено

- Акт можно отметить подписанным клиентом: в карточке выпущенного акта —
  «Подпись клиента» с датой подписи (по умолчанию сегодня) и кнопкой
  «Отметить, что подписан». У подписанного акта статус «Подписан» —
  и в карточке, и в списке, — в истории — день подписи, а ошибочную
  отметку снимает «Снять отметку». Дата подписи не может быть раньше
  даты акта. Пока подписанный экземпляр не вернулся, услуга не принята,
  и теперь программа это помнит.
- Подпись налога не меняет: доход по акту в книге — по дате оказания
  услуги, как и раньше.
- Формат данных — версия 7: у документа появился день подписи. Копию,
  сделанную этой версией, прежние версии не откроют и скажут, что она
  новее; копии всех прежних версий открываются.

## 0.0.39 — 2026-10-16

### Исправлено

- Если часть программы не загрузилась (нет интернета, а на устройство
  она ещё не легла), кнопка «Отмена» под словами об этом больше не
  прилипает к тексту: между ними обычный отступ, как у других кнопок.
- Формат данных не изменился.

## 0.0.38 — 2026-10-16

### Изменено

- Первый заход снова с запасом укладывается в 3 секунды: экраны «Счета»,
  «Клиенты» и «Профиль» программа скачивает не сразу, а частями, как
  «Книгу», — первому заходу нужен только главный экран. Программа при
  первом открытии стала на 19 % меньше (264 КБ → 214 КБ), и на медленном
  мобильном интернете рабочий экран появляется на 0,3 секунды раньше
  (2,95 → 2,67 с).
- Экраны программа загружает заранее, пока вы смотрите на главный, так
  что вкладки открываются сразу; без интернета они берутся с устройства.
  Открытый однажды экран остаётся, как был, и начатое в его форме не
  пропадает при переходе. В первые секунды самого первого захода, пока
  программа ещё ложится на устройство, вкладка может показать
  «Загрузка…».
- Формат данных не изменился.

## 0.0.37 — 2026-10-16

В программе ничего не изменилось: проверяющие разработки работают на той
модели, которую человек выбрал в сессии, а не на своей, более дорогой.
Формат данных не изменился.

## 0.0.36 — 2026-10-16

В программе ничего не изменилось: у разработки появились свои инструменты —
запреты, которые держит сама среда разработки, готовые скрипты проверки
в браузере и замера скорости, и отдельные проверяющие для данных, налога
и безопасности. Формат данных не изменился.

## 0.0.35 — 2026-10-16

В программе ничего не изменилось: проверка выкладки ждёт, пока новая
выкладка дойдёт до всего края сети, и больше не принимает адреса, ещё
отвечающие прежней выкладкой, за поломку сайта.

## 0.0.34 — 2026-10-16

### Изменено

- Программа переехала по адресу <https://kvartik.com/app/>: корень сайта
  отдан будущей странице с бесплатным калькулятором налога, а данные,
  введённые в калькуляторе, программа увидит без переноса — сайт один.
  Пока такой страницы нет, kvartik.com ведёт в программу, на тот же
  экран; старые закладки работают. Ссылки на программу лучше давать
  сразу на kvartik.com/app/: так она открывается быстрее, и без сети
  открывается только этот адрес.
- Если программа уже была открыта на прежнем адресе, она скажет «Есть
  новая версия», и после «Обновить» откроется на новом — с теми же
  данными, языком и экраном. Установленную раньше программу стоит
  поставить заново: прежняя установка помнит старый адрес и откроется
  через него, но без сети — уже нет.
- Набранный неверно адрес — и в корне сайта, и внутри программы — ведёт
  в программу.

Формат данных не изменился.

## 0.0.33 — 2026-10-15

### Изменено

- Kvartik открывается по своему адресу — <https://kvartik.com>. Прежний
  kvartik.pages.dev и www.kvartik.com ведут туда же, с тем же путём.
  Данные, заведённые на kvartik.pages.dev, остались там: у браузера
  у каждого адреса свои данные. Перенести их можно резервной копией —
  сделать её на старом адресе и восстановить на новом.
- Сайт открывается только по защищённому соединению: браузер запоминает
  это на полгода и уже сам не пробует незащищённое.
- Счётчиков посещений и отчётов о сбоях связи нет и на новом адресе:
  счётчик, который хостинг включил там сам, выключен (запустить его не
  дал запрет сайта на чужие адреса), а отчёты браузера о сбоях хостингу
  больше не уходят — на прежнем адресе они уходили.

Формат данных не изменился.

## 0.0.32 — 2026-10-15

### Изменено

- Программа называется Kvartik — одним словом на всех трёх языках, как
  знак в окне: на значке установленного приложения, в окне установки
  и в списке программ. Прежнее рабочее «ԱՁ գրասենյակ», «Офис ИП»,
  «IE Office» читалось описанием, а не именем. Своим адресом программы
  станет kvartik.com — он ещё не подключён, и пока она открывается на
  kvartik.pages.dev.

Формат данных не изменился.

## 0.0.31 — 2026-10-15

В программе ничего не изменилось: проверка выкладки больше не принимает
минутный сбой Cloudflare сразу после выкладки за поломку сайта.

## 0.0.30 — 2026-10-15

В программе ничего не изменилось: проверка восстановления клиента больше не
спотыкается о медленный диск сборочной машины.

## 0.0.29 — 2026-10-15

### Добавлено

- Kvartik открывается в интернете — по адресу <https://kvartik.pages.dev>
  (рабочему, пока у программы нет своего домена). Новая версия доходит до
  людей, только когда прошли все проверки, и каждая выкладка сама
  сверяет, что сайт отдаёт ровно проверенную сборку.
- Сайт запрещает странице любые запросы на чужие адреса: даже чужой код
  внутри программы не смог бы отправить ваши данные наружу — ни
  запросом, ни картинкой, ни формой. Счётчиков посещений нет.
- Неверный адрес на сайте ведёт в программу, а не на пустую страницу.

Формат данных не изменился.

## 0.0.28 — 2026-10-15

### Исправлено

- Резервная копия с файлами книги больше не замораживает страницу. Копия
  и восстановление теперь идут небольшими кусками, и между ними страница
  рисуется и отвечает на нажатия. Копия в 20 МБ (2 000 записей и 60 фото)
  на компьютере делается за 0,7 с вместо 1,2, а на медленном телефоне —
  за 3,4 с вместо 5,8, и страница больше не стоит по несколько секунд.
  Формат копии не изменился: копии 0.0.27 и 0.0.28 открываются друг
  другом.

## 0.0.27 — 2026-10-15

### Добавлено

- Книга доходов и расходов — пятая вкладка «Книга». Квартал за
  кварталом: доход и расходы в драмах крупно, строки — по месяцам.
  Доход по выпущенным счетам и актам книга берёт сама, по дню оказания
  услуги, а не по дню оплаты. Счёт и акт по нему — одна услуга, и доход
  считается один раз; аннулированный документ дохода не даёт. Доход без
  документа в программе и расходы вносятся формой: за что, клиент или
  продавец, дата (у расхода — день, когда получили товар или услугу),
  дата оплаты, сумма в драмах, долларах или евро. Запись правится,
  удаляется и восстанавливается.
- Курс ЦБ. У записи в валюте и у счёта или акта в валюте есть поле курса,
  а под суммой сразу видно, сколько это в драмах: «В драмах: 931 200 ֏ по
  курсу ЦБ (1 $ = 388,00 ֏)». У выпущенного документа курс указывают
  и правят в его карточке; PDF документа от этого не меняется. Строки
  в валюте без курса в итог квартала не входят, и книга говорит, сколько
  их. Подсказка у поля говорит, какой курс брать по закону.
- У расхода — документ продавца (налоговый счёт, счёт-фактура «հաշիվ
  վավերագիր», чек ККМ с вашим ИНН и другие), вид расхода (обычный,
  основное средство, командировочные, представительские) и, если видов
  деятельности в профиле несколько, — к какому он относится. Вычет по
  ним посчитает налог квартала (строка плана 0.2).
- Файлы к записи книги: фото чека, скан договора, PDF — до десяти. Фото
  программа уменьшает до 1600 точек, PDF — до 2 МБ. Файлы хранятся на
  устройстве и входят в резервную копию.

### Изменено

- Резервная копия сжимается перед шифром: копия только с записями стала
  в разы меньше, с файлами — на четверть. Предел файла копии — 128 МБ
  вместо 32. Копию больше предела программа не делает, потому что такую
  нельзя было бы открыть, и говорит, что убрать.
- Формат данных — версия 6: новые записи книги и файлы, у счёта и акта —
  курс. Копии прежних версий открываются как раньше, а копию 0.0.27
  прежние версии не откроют и скажут, что она сделана более новой
  версией.

## 0.0.26 — 2026-10-15

### Добавлено

- Счёт и акт — сразу в Telegram, WhatsApp или почту: рядом со «Скачать
  PDF» появилась кнопка «Отправить PDF». Она открывает меню
  «Поделиться» телефона или компьютера с файлом `Invoice-2026-001.pdf`,
  и сохранять файл заранее не нужно. Кнопка есть там, где браузер умеет
  отдавать файлы: на Android, iPhone и iPad, в Chrome и Edge на Windows
  и Mac, в Safari на Mac. Где не умеет (Firefox, Chrome на Linux), остаётся
  «Скачать PDF». Если меню не открылось, программа говорит об этом словами.
- На iPhone и iPad резервную копию можно не только скачать, но и отдать
  в меню «Поделиться»: кнопка «Отправить или сохранить в „Файлы“». Это
  запасной путь для программы, установленной на экран «Домой», где
  скачивание файла может оставить экран без кнопки «назад». Отправленный
  файл считается сделанной копией, как и скачанный.

## 0.0.25 — 2026-10-14

### Добавлено

- Счёт и акт — в PDF: в карточке выпущенного документа рядом с «Актом по
  счёту» есть кнопка «PDF». Она показывает страницу документа так, как она
  будет напечатана, и даёт скачать файл — `Invoice-2026-001.pdf`,
  `Act-2026-001.pdf`. Документ — на своём языке, с логотипом, реквизитами
  обеих сторон, услугами, итогом и банковскими счетами в валюте документа
  (нет таких — всеми счетами). У акта — основание, слова о приёмке услуг
  и места для подписей сторон. Аннулированный документ печатается
  с пометкой «Аннулирован» и датой.
- Шрифты — внутри файла: армянские и русские буквы и знак ֏ видны
  у клиента и в банке, на любом устройстве и без интернета. Текст PDF
  находится поиском и копируется. Если в тексте есть знак, которого
  в шрифтах документа нет, программа говорит об этом словами до того, как
  файл уйдёт клиенту.
- На шаге «Проверьте и выпустите» кнопка «Как будет выглядеть» показывает
  страницу черновика — с реквизитами, какие сейчас в профиле и у клиента;
  номер документ получит при выпуске.

## 0.0.24 — 2026-10-14

### Добавлено

- Первый запуск: экран «Счёт, акт и налог — в одном месте» с выбором языка
  окна — армянского, русского или английского. Предложен язык браузера;
  выбранный сразу переводит экран и запоминается на устройстве.
  «Продолжить» открывает программу, «У меня есть копия» — экран
  резервной копии. Пока экран открыт, программа под ним уже готовится,
  и после «Продолжить» открывается сразу.

### Изменено

- Пока в программе нет данных, экран резервной копии начинается
  с восстановления из файла: делать копию ещё не из чего.

## 0.0.23 — 2026-10-14

### Изменено

- Новый клиент заводится по шагам: сначала — где он зарегистрирован
  («В Армении» или «В другой стране»), название и номера, потом — валюта,
  язык документов и срок оплаты. Страну из списка спрашивают только
  у фирмы другой страны, ИНН (ՀՎՀՀ) — только у армянской.
- Новый счёт и новый акт — тоже по шагам: кому (клиент выбирается строкой
  из списка), что сделано (строки и валюта), проверить и выпустить (язык
  документа, даты, срок оплаты и итог). У выбранного клиента —
  «Изменить», а «Назад» возвращает на шаг назад, и введённое не
  пропадает.
- Шаг с ошибкой дальше не пускает и говорит у поля, что не так, — а не
  «Не сохранено»: шаг ничего не сохраняет. «Ввод» в поле на шагах до
  последнего ведёт дальше.
- В новой строке документа количество уже 1: для услуги без часов
  остаётся вписать цену.
- Правка клиента и черновика и акт по счёту — по-прежнему одной формой со
  всеми полями; в форме документа поля стоят в порядке шагов: клиент,
  валюта и строки, язык и даты.

## 0.0.22 — 2026-10-14

### Изменено

- Клиенты — строками с цветным кружком инициалов, названием и короткими
  сведениями через точку; строка открывает форму клиента. «Добавить
  клиента» — большой кнопкой под списком.
- Удалить клиента теперь можно из его формы, кнопкой внизу; в строке
  списка кнопок больше нет. Удалённого, как и раньше, возвращают из
  сообщения или из списка удалённых.
- Профиль ИП — карточкой с логотипом или инициалами, ИНН и режимом налога,
  а под ней группы строк: «В счетах и актах» (имя и адрес, банковские
  счета) и «Для налога» (виды деятельности, данные для годовых платежей).
  Строка открывает форму сразу на своей группе полей.
- В профиле — группа «Программа»: резервная копия и язык окна, и слова
  о том, что данные хранятся только на этом устройстве.
- Экран резервной копии — со щитом и заголовком «Сохраните свои данные»;
  когда была последняя копия — заметной плашкой, «Сделать копию» —
  большой кнопкой, «Забыли пароль?» и восстановление — ссылками.

## 0.0.21 — 2026-10-14

### Добавлено

- Поиск счетов и актов по клиенту или номеру и выбор «Все», «Счета»,
  «Акты».
- Документы сгруппированы по месяцам, свежие сверху; черновик — в своём
  месяце, рядом с выпущенными.
- Карточка документа: статус, сумма крупно, клиент, даты, сколько дней до
  срока оплаты, строки, оплаты и история — когда выпущен, когда оплачен,
  когда аннулирован. На компьютере она открывается рядом со списком, на
  телефоне — вместо него, а «Назад» возвращает к списку.
- «Отметить, что оплачен» — одно нажатие вместо формы, когда оплата пришла
  целиком сегодня. Оплату частями или другим днём отмечают, как раньше,
  в разделе оплат.
- На телефоне новый счёт создаётся круглой кнопкой «+» внизу экрана счетов.

### Изменено

- Строка в списке документов нажимается целиком: кнопки «Открыть» больше
  нет.
- Счёт из списка «Ждут оплаты» на главной открывается сразу карточкой.

## 0.0.20 — 2026-10-14

### Добавлено

- Разделы «Главная», «Счета», «Клиенты» и «Профиль»: на телефоне —
  вкладками внизу экрана, на компьютере — колонкой слева, вместе с кнопкой
  «Новый счёт» и меткой «Копия: 10 дней назад».
- Главная: какой сегодня день, напоминание о копии и счета, которые ждут
  оплаты, — кому, номер, срок, сколько осталось оплатить и статус;
  просроченные — первыми. Нажатие на счёт открывает его.
- Кнопка «Назад» на телефоне возвращает на прошлый экран, а не закрывает
  программу, а перезагрузка страницы открывает тот же экран.

### Изменено

- Резервная копия и слова о том, как хранятся данные, — на своём экране
  в профиле; там же выбор языка.
- Если браузер не даёт хранить данные или мешает вкладка со старой
  версией, программа говорит это на любом экране.
- Напоминание о копии — карточкой на главной и короткой меткой на других
  экранах.
- Начатое в форме не пропадает, если заглянуть в другой раздел.
- Подсказка «сначала добавьте клиента» называет раздел «Клиенты», а не
  «раздел выше».

## 0.0.19 — 2026-10-14

### Изменено

- Новый вид по дизайну «Kvartik Design»: тёплый кремовый фон, терракотовые
  кнопки, оливковые и персиковые плашки, карточки со скруглёнными углами.
  Главные кнопки и поля ввода стали крупнее — 56 точек в высоту, в них
  проще попасть пальцем.
- Заголовки — шрифтом с засечками (Noto Serif) на всех трёх языках.
- Статус документа — «Оплачен», «Не оплачен», «Просрочен», «Черновик» —
  теперь словом на цветной плашке.
- Напоминание о резервной копии — заметной тёплой карточкой вверху окна.
- Выбор языка — переключателем: выбранный язык выделен и жирным.
- Тёмная тема — в тех же тёплых тонах.
- Значок программы и цвет её окна — терракотовые.

## 0.0.18 — 2026-10-13

### Изменено

- Первый заход снова укладывается в 3 секунды: формы профиля, клиента
  и документа, просмотр документа, создание копии и восстановление из неё
  программа скачивает не сразу, а отдельными частями. При первом открытии
  скачивать стало на 28 % меньше (292 КБ → 211 КБ), и на медленном
  мобильном интернете рабочий экран появляется на 0,4 секунды раньше
  (3,0 → 2,6 с).
- Части программа заранее загружает, пока вы смотрите на экран, так что
  формы открываются сразу. Без интернета они берутся с устройства, как
  и вся программа. Если часть всё-таки не загрузилась (нет сети, а на
  устройство она ещё не легла), окно говорит об этом словами и предлагает
  «Отмену», а следующее нажатие пробует снова.
- Формат данных не изменился.

## 0.0.17 — 2026-10-13

### Добавлено

- Счета и акты сдачи-приёмки (հանձնման-ընդունման ակտ — так их называет
  Налоговый кодекс). У документа — клиент, язык, валюта, дата документа,
  дата оказания услуги, срок оплаты и строки: услуга, количество и цена.
  Язык, валюта и срок оплаты подставляются у клиента, а сумма строки
  и итог видны сразу, по правилам языка окна.
- Номера: при выпуске документ получает номер своей серии — вид документа
  и год, например 2026-001, — и копию ваших реквизитов и реквизитов клиента
  на этот день. Правка профиля или клиента выпущенный документ не меняет.
  Выпущенный документ не правится и не удаляется, а аннулируется,
  и аннулированное сразу можно вернуть; номер аннулированного второй раз не
  выдаётся. Черновик номера не занимает, удаляется и восстанавливается.
- Оплата счёта — поступлениями с датой и суммой, и статус говорит словом:
  не оплачен, оплачен частично, оплачен, просрочен. Программа напоминает,
  что оплата — деньги на счёте, а доход для налога считается по дате
  оказания услуги.
- Акт по счёту — одним нажатием: те же клиент, строки и дата услуги.
- Повторяющийся счёт: «повторять каждый месяц» у выпущенного счёта.
  Черновик следующего появляется, когда вы открываете программу в его
  день, — с теми же строками и датами на месяц позже; кто не открывал
  программу несколько месяцев, получит черновик за каждый месяц.
- Подсказки в форме: дата оказания услуги решает квартал дохода; услугу
  стоит называть словами вашего кода деятельности, а не «консалтингом» —
  код 70 закрывает налог с оборота; армянскому клиенту — что счёт
  программы не заменяет чек кассы (ՀԴՄ) при оплате населением наличными
  или картой.

### Изменено

- Удаление клиента, у которого есть документы, говорит, сколько их:
  документы остаются как были, а у его черновиков — пометка «клиент
  удалён».
- Формат данных — версия 5: в нём появились документы и повторяющиеся
  счета. Копию, сделанную этой версией, прежние версии не откроют и скажут,
  что она от более новой версии программы. Копии прежних версий эта
  открывает.
- Первый заход на медленном мобильном интернете стал дольше: программа
  выросла на 69 КБ (222 → 292 КБ), и рабочий экран появляется через 3,1 с
  вместо 2,6 с — дольше цели в 3 с.

## 0.0.16 — 2026-10-13

### Изменено

- Первый заход быстрее: скачивать программу стало на 5 % меньше (235 КБ
  → 222 КБ), и на медленном мобильном интернете рабочий экран появляется
  на десятую долю секунды раньше.

## 0.0.15 — 2026-10-13

### Добавлено

- Налоговый номер клиента не из Армении — так, как его пишут в его стране:
  VAT ID, ИНН российской фирмы и т. п. Его часто просят вписать в счёт сами
  клиенты. Поле появляется, когда выбрана страна клиента, кроме Армении: для
  армянской фирмы, как и раньше, — ИНН (ՀՎՀՀ).
- Косово в списке стран.

### Изменено

- Формат данных — версия 4: у клиента появился налоговый номер. Копию,
  сделанную этой версией, прежние версии не откроют и скажут, что она от
  более новой версии программы. Копии прежних версий эта открывает.

## 0.0.14 — 2026-10-13

### Добавлено

- Клиенты: название, страна, адрес, ИНН (ՀՎՀՀ) армянской фирмы, валюта
  и язык документов и срок оплаты в днях — то, что новый счёт или акт
  будет брать у клиента сам. Страна выбирается из полного списка стран мира
  (коды ISO 3166-1, названия Unicode CLDR) на языке окна и по его алфавиту;
  ИНН (ՀՎՀՀ) программа спрашивает только у армянской фирмы.
- Поиск клиента по части названия: регистр не важен, «ё» и «е» — одно
  и то же, армянские «և» и «եւ» — тоже.
- Удалённый клиент не стирается: сразу после удаления его возвращает кнопка
  «Восстановить», а позже — список удалённых клиентов.
- Если запись клиента в базе испорчена, остальные клиенты всё равно видны,
  а окно говорит, сколько записей не читается, и советует восстановить их
  из резервной копии. Восстановленные из копии клиенты видны сразу, без
  перезагрузки страницы.

### Изменено

- Формат данных — версия 3: в нём появились клиенты. Копию, сделанную этой
  версией, прежние версии не откроют и скажут, что она от более новой
  версии программы. Копии прежних версий эта открывает.

## 0.0.13 — 2026-10-12

### Исправлено

- После восстановления из резервной копии раздел профиля сразу показывает
  профиль из копии. Раньше он оставался прежним до перезагрузки страницы:
  на новом устройстве просил «заполнить профиль», который уже восстановлен,
  и рядом с ним можно было завести второй.

## 0.0.12 — 2026-10-12

### Добавлено

- Профиль ИП: имя и адрес на армянском, русском и английском — каждый для
  счетов и актов на своём языке, ИНН (ՀՎՀՀ), номер госрегистрации, телефон,
  почта и логотип; банковские счета в драмах, долларах и евро — со
  SWIFT-кодом и банком-корреспондентом; коды видов деятельности и режим
  налога; данные для годовых платежей — год рождения, накопительная пенсия,
  гражданство и вид на жительство, периоды остановки деятельности. Из
  профиля будут браться реквизиты счетов и актов.
- Код вида деятельности 69, 70, 78.2 или 78.3 программа называет сразу,
  как только его вписали, а не в конце квартала: по Налоговому кодексу
  (ст. 254, ч. 3, п. 3.1, с 1 июля 2025 года) тот, кто ведёт такую
  деятельность, не может быть на налоге с оборота вовсе — ни по какой своей
  деятельности. Программа советует сверить это с бухгалтером.
- Ошибки в профиле — словами под полем: ИНН (ՀՎՀՀ) — ровно 8 цифр, код
  деятельности — пять цифр классификатора, SWIFT — 8 или 11 знаков.
  Сохраняется профиль целиком или никак, и до диска.

### Изменено

- Напоминание о резервной копии — вверху окна, со ссылкой к разделу копии:
  с профилем окно выросло, и внизу напоминание было бы не видно. Появляется
  оно сразу после первого сохранения, если копии ещё нет.
- Формат данных — версия 2: в нём появились профиль и логотип. Копию,
  сделанную этой версией, прежние версии не откроют и скажут, что она от
  более новой версии программы. Копии прежних версий эта открывает.

## 0.0.11 — 2026-10-12

### Добавлено

- Выбор языка окна: переключатель «Հայերեն · Русский · English» в шапке
  переводит всё окно сразу, без перезагрузки, и введённое в поля при этом
  не теряется. Названия языков написаны на них самих — открывший окно на
  незнакомом языке найдёт свой. Выбор запоминается на этом устройстве.
- При первом открытии окно говорит на языке браузера, если это армянский,
  русский или английский, а иначе — по-армянски.

### Изменено

- Окно больше не показывает всё сразу на трёх языках — только на
  выбранном. Плашка сбоя говорит на языке окна.

## 0.0.10 — 2026-10-12

### Добавлено

- Сбой программы — словами, а не застывшей страницей: если в программе
  что-то сломалось, окно закрывается плашкой «Что-то сломалось. Сохранённые
  данные целы — перезагрузите страницу» с кнопкой «Перезагрузить». Раньше
  кнопки просто переставали отвечать, и не было понятно, что делать.

## 0.0.9 — 2026-10-12

### Добавлено

- Программа открывается и работает без сети: после первого захода весь
  сайт — страница, шрифты всех трёх языков, значки — лежит на устройстве,
  и следующие заходы открываются из него почти мгновенно.
- Новая версия — по согласию: когда она вышла, программа говорит «Есть
  новая версия» и обновляется только по нажатию, потому что обновление
  перезагружает страницу. Другие открытые вкладки после этого говорят, что
  их страница старая, и предлагают перезагрузиться. Программу, которую
  неделями не закрывают, новая версия догоняет, когда к ней возвращаются.
- Установка: там, где браузер это даёт (Chrome, Edge), — кнопкой
  «Установить»; программа открывается своим значком и в своём окне. На
  iPhone и iPad — короткая инструкция «Поделиться → На экран „Домой“»,
  и она стоит выше разделов о данных: установленная программа не видит
  данных, введённых в Safari, — перенести их можно резервной копией.
- Значок программы — круговая диаграмма с отодвинутой четвертью: во вкладке
  браузера, на экране «Домой» и в списке программ. Браузер больше не ищет
  на сайте несуществующий значок.
- Имя программы при установке — на языке браузера (Chrome и Edge на
  компьютере), в остальных — армянское.

## 0.0.8 — 2026-10-12

### Добавлено

- Резервная копия: все данные программы — в одном файле, зашифрованном
  вашим паролем. Файл можно держать в облаке, на флешке или в письме самому
  себе: без пароля его не прочитать. Пароль программа спрашивает при каждой
  копии, чтобы он не забылся, и ловит опечатку; сам пароль нигде не
  хранится, и забытый пароль не восстановить ничем.
- Восстановление из копии: копия сливается с тем, что уже есть, — из двух
  версий записи остаётся более поздняя, и ничего не удаляется. Чужой файл,
  испорченная копия, неверный пароль и копия от более новой версии
  программы — каждый случай назван словами, и в базу тогда не попадает
  ничего.
- Программа помнит, когда на этом устройстве делали копию, и если данные
  есть, а копии нет неделю или больше, напоминает о ней при каждом
  открытии.
- Формат данных не изменился — версия 1. Появился файл копии, тоже
  версии 1: его откроет эта версия программы и все следующие. Прежние
  версии копий не делали.

## 0.0.7 — 2026-10-12

### Добавлено

- Данные будут жить на вашем устройстве, в браузере, — и программа
  говорит словами, надёжно ли это. В разделе «Хранение данных» видно,
  может ли браузер стереть данные сам, и что делать, чтобы их не потерять.
  Сохранять пока нечего: счета, клиенты и книга появятся в следующих
  версиях, а хранилище для них готово.
- Если браузер не даёт хранить данные, программа объясняет почему и что
  сделать, а не молчит.
- Если программа обновилась в другой вкладке, старая вкладка перестаёт
  сохранять и просит перезагрузиться: две версии не испортят данные друг
  другу.
- Всё, что программа будет сохранять, сохраняется целиком или не
  сохраняется вовсе: сбой посреди действия оставляет данные как были.
  А «сохранено» значит «записано на диск», а не «отдано браузеру», —
  внезапное отключение питания не съест последние правки.
- Формат данных — первая версия. Прежние версии программы данных не
  хранили, так что открывать им нечего.

## 0.0.6 — 2026-10-11

### Добавлено

- Своё оформление и свой шрифт — Noto Sans на армянском, русском
  и английском, со знаком драма ֏ и цифрами одной ширины: столбец сумм
  не «пляшет». Шрифты приходят с самого сайта, без чужих серверов, и браузер
  скачивает только те, что нужны тексту на экране.
- Тёмная тема: включается сама, когда тёмная тема включена в системе.
  Текст в обеих темах проверен на читаемость по WCAG.

## 0.0.5 — 2026-10-11

В программе ничего не изменилось: появилась основа для сумм и дат на трёх
языках. Суммы пишутся так, как принято в языке: `1 234 567 ֏` по-русски
и по-армянски, `AMD 1,234,567` и `$1,234.50` по-английски; даты —
`11.10.2026`, а по-английски `Oct 11, 2026`, чтобы месяц не путали с днём.
Введённая сумма читается по правилам языка окна: `1,234` в английском
окне — тысяча двести тридцать четыре, а в русском — ошибка, а не тихо одна
целая. Запятая и точка перед копейками годятся обе: клавиатура телефона
сама решает, какую из них показать.

## 0.0.4 — 2026-10-10

В программе ничего не изменилось: появилась основа для книги, счетов
и налога — суммы в целых драмах и центах без расхождений между строками
и итогом, курсы валют с датой и источником, календарные даты с кварталами
без сдвига на часовой пояс и постоянные номера записей, чтобы удалённое
можно было восстановить.

## 0.0.3 — 2026-10-10

В программе ничего не изменилось: проверка каждой сборки теперь смотрит
и на чужой код в ней — нет ли известных уязвимостей, подходят ли лицензии
и скачан ли он только с crates.io.

## 0.0.2 — 2026-10-10

В программе ничего не изменилось: появилось описание проекта — что это,
для кого, план версий и как собрать программу из исходников.

## 0.0.1 — 2026-10-10

### Добавлено

- Первая сборка сайта: страница открывается в браузере и показывает
  рабочее название программы сразу на армянском, русском и английском.
  Названия временные — имя выбирается до первых пользователей.
