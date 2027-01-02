# KV-90. Продажа ключей: оплата картой и выдача без рук

> Notes of the card KV-90 ([TASKS.md](../../TASKS.md)): decisions, letters, traps, history. Moved word for word from
> FEATURE_TASKS.md on 2026-12-26; «Правило N» here is the earlier numbering (the map is at the end of the rules in
> [CLAUDE.md](../../CLAUDE.md)), «задача N» is the card KV-N. New notes go on top, in English, with a date.

**2027-01-02, the answer of VCR** to the letter of 2027-01-01 (the owner sent it at 21:50, the answer came the next day at 16:49). In full, with the quotes:
[docs/letters/README.md](../letters/README.md), «VCR».

| Question | VCR says | What follows for us |
|---|---|---|
| the data of the card slip, annex 11, 12(22), from 2027-04-01 | the API has no fields for them, neither for a sale nor for a refund, and no date; the web service of ՊԵԿ takes only the sum. Not clear whether the item is about a payment on a site at all: by item 35 of the decision N 168-Ն a slip may not be made there. VCR is preparing a request to ՊԵԿ | nothing to send until ՊԵԿ explains and the API has fields. The 30 days' notice of the offer (3.4) does not hold for a change the law or ՊԵԿ asks for, and this one is such |
| 16 digits | the numbers are as before: `fiscal` 8 digits, `srcReceiptId` the number of the receipt in the till. `fiscal` stays a string; when `srcReceiptId` stops fitting into a number, a string field comes next to it, and they write beforehand | nothing: the server keeps neither |
| does the till work | yes, as before, though it had no receipt before 1 January; whether the new web service will need a new certificate, ՊԵԿ decides, VCR writes | the first real receipt checks the till: KV-179, step 12 of the launch |
| 36 hours without a receipt | the till does not stop: VCR has no timer and reads annex 5, 5(12), as a rule for the offline mode. ՊԵԿ has not written so, and the item has no such words. Three receipts went through on 1 January after a pause of up to three days | goes into our own application, when one is needed |
| the free plan | no limits now and no check of a limit in the API, so there is no answer «the limit is used up»; if limits come, 30 days' notice (3.2.3) | no change of the server |

The offer is still 2.2 of 2026-12-12 (looked at on 2027-01-02). 3.2.3 says what the letter says. 3.4 has the same term and exception, but speaks of a removed function and of a change that breaks
integrations, not of new fields; for a change the law or ՊԵԿ asks for it has no term at all.

**The owner's decisions of 2027-01-02:**
- the server, the database of orders and the policy are not changed now: the sale is closed, and the bank is reading the policy. The number of the order at the bank
  (`bank_id`) is kept already;
- before the first real sale the agent looks on the test gateway at what `getOrderStatusExtended.do` returns of what VCR advises to keep — number and date of the operation,
  the masked card, the terminal, the code of the authorisation — and whether it can be asked for later by `bank_id`, and then proposes what to keep, for how long and in
  which words of the policy (KV-179). Known from the test of 2026-11-30: the sum, the currency, the masked card and `terminalId`;
- no explanation of ՊԵԿ by **2027-02-15** — our own application is prepared: item 12(22) for a payment on a site, and the 36 hours;
- the words about the news of ՊԵԿ on health insurance go into 0.0.311 as they are ready; if the written answer comes before the release, the answer stands instead of them (KV-185).

**2027-01-01, later: the letter to VCR is written** ([text](../letters/2027-01-01-vcr-chek-2027.ru.md)) and sent the same day. What was read for it:
- **The data of the card slip** (annex 11, item 12(22), from 2027-04-01) are the minimal requisites of «Վճարային քարտի և էլեկտրոնային փողի անդորրագիր»: decision of the
  Central Bank N 168-Ն of 2016-10-14, item 36(1), the column «Վճարում», in the edition in force since 2026-10-02 (<https://www.arlis.am/hy/acts/231569>). Mandatory for a
  payment: number and date of the slip; the card, as far as the security rules allow; sum; currency; kind of operation; who served it (the bank and (or) the seller: name, address,
  contacts); the device (its identifier and (or) address); the fee of the serving bank, if there is one; the customer's signature, with exceptions (14(5)). The code of the
  authorisation is not mandatory. For a refund — also the number of the first slip;
- **what we have of it:** `getOrderStatusExtended.do` gives the sum, the currency, the masked card and `terminalId` (the test of 2026-11-30, below); the number of the slip has not been
  looked for in the answer. The server keeps none of it, and the API of VCR has no field for it (OpenAPI 1.0.0, 2027-01-01);
- **a receipt without any of the data of item 12 is a violation of the one who applies the till** (annex 11, 15(3)), so it is ours, not of VCR;
- **36 hours:** an electronic ՀԴՄ that has sent nothing to ՊԵԿ for 36 hours must stop working (annex 5, 5(12)). Our sales will be rare: asked in the letter;
- 16 digits do not break our server: it keeps `saleId` and `receiptUrl`, not the number of the receipt and not the fiscal number.

**2027-01-01, decision N 1976-Ն of 2027** (arlis 235866; N 1727-Ն and N 1952-Ն), read in KV-188. The code of a service and its name are in every receipt since today: ours is
58.29. Annex 7 is repealed; its rules are in annex 11: the buyer's ՀՎՀՀ — item 12(3), the address of the site — 12(4), the code — 12(8). Annex 8 (registration and sign-in, the
seller's details) is the same. New, and the work of VCR — ask before the launch: from 2027-04-01 a receipt for a payment without cash carries the data of the card slip
(12(22)); 16 digits in the receipt and fiscal numbers; the till works through an integration program with a conclusion of ՊԵԿ (4, 6). A refund receipt names the fiscal
number and the time of the first one (14). «Приложение 7» in the notes below, in the code and in the drafts of the policy is annex 11 since today.

**2026-12-29.** Health insurance by the law ՀՕ-500-Ն is in the branch `0.0.311`, and `after-yes.patch` is built again on top of it. The policy
says one phrase more (the owner's words of 2026-12-28): after the servers in Germany — «Обе страны — в списке стран с достаточной защитой персональных
данных (п. 3)»; compared with the scan of ԱՏՊԳ-001/26: Germany is line 9, the USA line 2, «կազմակերպություններ», and the servers are
given by US companies.

**2026-12-28.** No answer from the bank, VCR and the Ministry of Economy (№ 2460614) yet. The owner's decisions of 2026-12-27 and 28:
- the servers of VCR are named on the page of the policy («на серверах в Германии, которые ей предоставляют компании США»): «да»; Germany is
  item 9 of the Agency's list ԱՏՊԳ-001/26 (read 2026-12-28), the words are in the drafts and in `after-yes.patch`;
- the two questions about the limits of the free plan went to VCR on 2026-12-27 (KV-90t);
- no answer of the bank by **2027-01-11** — the owner decides separately: the words about health insurance (KV-185) ship with 0.0.311 and
  must be on the site before 2027-01-20.

**2026-12-28, the electronic ՀԴՄ, by the texts of arlis.** The government decided which fields must use it: decision N 1926-Ն of 2026-12-24
(<https://www.arlis.am/hy/acts/235626>, in force from 2027-01-01): from 2027-02-01 — goods sold through an electronic trading platform to private persons
in Armenia. Services, and so the keys of Kvartik, are not named. By the news of ՊԵԿ № 1931 of 2026-12-24 the name and the code of a service must be in the receipt
from 2027-01-01 when services are rendered; our receipt has both (58.29). The texts of 1976-Ն with these amendments are read in KV-188.

**2026-12-27, the owner's decisions of 2026-12-26 and what came of them.**
- **A lock on the deploy during a freeze**: CI refuses to deploy to everyone while `TASKS.md` of the pushed commit has the line
  `> **Freeze` (`tools/deploy/freeze.mjs`; `process/release.md`, «Rule 8»). So the release commit itself takes the line off;
  «День выпуска 0.0.311», steps 3 and 5, say it.
- **Earlier `site` artifacts are removed by every successful run of the rates**, also when the rates are the same; the deploy job
  of CI does not get `actions: write`. In the branch, ships with 0.0.311.
- **The refund receipt is rehearsed** in the VCR cabinet on the test till (2026-12-26, a whole receipt): the steps with the
  names of the fields are in `features/deploy.md`, «Чек возврата». Part of the seats of «Pro» gets no card of its own: the
  terms promise no partial refund.
- **VCR's offer is 2.2 and its DPA 1.1** since 2026-12-12; what changed for us is below, «VCR по первоисточникам». The lines
  «Для проверки» of the policy draft name them, and `after-yes.patch` is built again.
- The plate above the screen at 360 × 640 in Armenian with two warnings stays as it is: a rare case.
- No answer from the bank and from the Ministry of Economy (№ 2460614) yet, looked on 2026-12-26 in the evening.

**2026-12-26, the branch `0.0.311` after the move of the rules.** `main` with the rules cut into parts and the docs in
English is merged into the branch, conflicts and all; its code is the accepted one (`e92a0fb`), only comments, the test of the
rules and the 30 days of the artifact `site` came from `main`. For the release day this changes in the steps below:
- «`security.md` и `features/site.md`» of step 3 are now `security-server.md` and `features/site-buy.md`; there are no line
  numbers of the registry to shift;
- the entry of 0.0.311 in CHANGELOG.md is in English and already holds the lines that waited under «Unreleased»; the policy
  adds its own line, in English too. `notes.json` stays in three languages;
- commits of the board go as «Board and letters: …» with `[skip ci]`.

**Состояние на 2026-12-26** (из прежней сводной таблицы): нет — ждёт этапа 3 (запуск): ответы ՊԵԿ получены 2026-12-21 (Կ/58834-2026 → № 3-4/77174-2026, Կ/59077-2026 → ԿՊ//3-4/17095-2026), код в чеке выбран — 58.29 (решение человека 2026-12-21); **банк проверяет сайт с 24.12.2026** — мониторинг двумя командами, 4–5 рабочих дней: около 30.12.2026 или первые рабочие дни января; до его ответа — ни одного выпуска, кроме правок по его замечаниям и починки поломки с «да» человека; **0.0.311 готова в ветке `0.0.311` (с 2026-12-25 — и на GitHub, без pull request) и не выпущена** (слова главной и «Купить», предупреждение об опечатке в ՀՎՀՀ, строка адреса проверки) — выпуск с «да» человека после ответа банка, одной версией с новой редакцией политики (решение 2026-12-26; порядок дня — в записи, «День выпуска 0.0.311»); сайт готов: новые редакции условий и политики на сайте с 0.0.309 (2026-12-24), сверка по списку банка — в записи — и учётной записи покупателя (задача 179: сделана, включает человек); ՀՎՀՀ покупателя в заказе и в чеке — сделан в 0.0.306 (2026-12-23); письма продавцу о заказе, которому нужен человек, — в 0.0.307 (задача 180); этап 2 сделан — сессии 1–3 в 0.0.233–0.0.236 (2026-12-03; открытый ключ сервера — в 0.0.235, базы D1 привязаны в 0.0.238), сессия 4 — новые редакции условий и политики — вышла в 0.0.309; закрывается первой настоящей продажей; к запуску ждут: семя ключа сервера — секретом `LICENSE_KEY` у выкладки всем — кладёт человек сам (пару создал 2026-12-03); секреты шлюза и кассы VCR у выкладки всем и Worker'а — человек (у предпросмотров Pages человек положил их 2026-12-05 и оставляет для следующих прогонов, адрес предпросмотра в посты и письма не идёт, но тайной не является — он виден в открытом репозитории (человек, 2026-12-24); живой прогон на предпросмотре в тот же день прошёл — 31 из 31; шаги — в отчётах сессий 1–3; полуавтоматический режим VCR с паролем ՊԵԿ не используем — решение человека 2026-11-30); оферту V-POS IDBank человек подписал в отделении банка 2026-12-10; сайт банку на ревью отправляет человек: он готов (письмо банку — отдельно, по слову человека); работает ли кнопка на ревью на тестовом терминале — человек сообщит отдельно, до тех пор кнопка выключена со словами; полный список требований к сайту пришёл письмом банка 2026-12-14 — в записи со сверкой по пунктам (пробелы: «обработка персональных данных» в названии политики, отмена заказа, выдача ключа картой на виду, слова выключенной кнопки, «тест» в п. 2 и 4.5 условий) — «да» человека 2026-12-15: слова сайта, фраза о ключе и логотипы в подвале — в 0.0.287, тексты условий и политики — в 0.0.309; письмо в Министерство экономики о коде чека отправлено 2026-12-23 (№ 2460614), ответа пока нет (смотрели 2026-12-26); боевая касса VCR «Kvartik» подключена к ՊԵԿ и активирована с налогом с оборота 2026-12-09 (сертификат ՊԵԿ — от 06.12.2026; страницы «ՀԴՄ ներ» не было из-за прав пользователя кабинета — в записи, п. 3); остались отделы (Departments) — ответ Կ/58834-2026 пришёл, заводит человек — и ключ API боевой кассы — не выпускать до запуска; договора и платы нет; перед первой продажей — сверить у боевой кассы VCR реквизиты чека: сайт kvartik.com (у тестовой — example.com) и адрес — как на сайте (решение человека 2026-12-05); запасной план входа по ссылке на почту (2026-12-02) заменён вариантом А; банка не ждут замеры на конторе в 100 ИП — когда у бухгалтера беты больше ~30 ИП (задача 33)

- **Объём:** M
- **Приоритет:** высокий
- **Строка плана:** 1.0
- **README:** да
- **Слои и файлы:** вне кода (ответы банка) + страница
  «Купить» — `crates/sw/src/landing.rs` (`buy_page`, `plan_card`),
  `crates/core/src/release.rs` (`buy_path`, `PRICE`, `ACCOUNT`); для
  оплаты картой — сервер сайта (функция Pages и база D1, с 0.0.152, задача
  106; решение человека 2026-11-18), чек — через API VCR (`vcr.am/api/v1`,
  решение человека 2026-11-30)
- **Опирается на:** страницу «Купить» (с 0.0.96, была задача 35) и условия
  лицензии (с 0.0.94)

### ЗАЧЕМ

С 0.0.96 ключ покупают переводом на счёт продавца в IDBank, а ключ продавец
выпускает вручную (`kvartik-keygen issue`) и присылает почтой. Чего эта
схема не решает: можно ли платить картой и выдавать ключ без рук. PDF:
«Idram, Telcell или банковский перевод → ключ вручную; потом
автоматически».

### ЧТО СДЕЛАТЬ

- Ставка налога с продажи ключей решена: 1 %, строка 8 (решение человека
  2026-11-09; «Исходные данные», ответ 1.6). Оплата картой её не меняет.
- Чек ККМ при продаже ключей продавцу нужен (ответ человека 2026-11-17):
  при выборе способа оплаты спросить банк, выписывает ли шлюз чек e-HDM,
  или чек выбивать самому; правовой вопрос (банковский перевод от
  физлица — «другой платёжный инструмент» ст. 380) — в письме ՊԵԿ
  (задача 82). IDBank о V-POS спрошен письмом 2026-11-19, ответ —
  2026-11-23 (ниже).
- Письмо в IDBank 2026-11-19 по слову человека («можем написать банку?»):
  черновик в его Gmail на `ATM.Merchant@idbank.am` — адрес отдела
  магазинов из правил банка (п. 43); своего адреса V-POS банк не публикует,
  телефон интернет-эквайринга — +374 60 27 33 55. Восемь вопросов: документы
  ИП и срок, руководство и тест до договора, адреса API, уведомление
  о платеже и его подпись, чек e-HDM, возврат через API, ArCaLink на том же
  счёте, карты иностранных банков в драмах, тарифы. Отправлено 2026-11-19
  по слову человека («ուղարկիր նամակը բանկին»); вопросы —
  в [docs/letters/README.md](../../docs/letters/README.md).
- Ответ IDBank 2026-11-23 — звонком и в Telegram человека, от специалиста
  по подключению V-POS (Idram/IDBank; имя и контакт — вне репозитория,
  в записях агента): письмо банк видел. Порядок, со слов человека:
  24.11.2026 — данные тестовой среды на его почту; интеграция и проверка на
  тесте; потом — заявка лично в банке, и сайт проверяют на требования ниже;
  разрешение, по словам человека, даёт Центральный банк — уточнено
  2026-11-26: одобряет банк (ниже). Оплату через Idram, когда до неё дойдёт
  (решение человека 2026-11-06), подключает тот же специалист. Значит, тест —
  до договора (вопрос 2 письма). Тарифы (вопрос 8), со слов специалиста:
  банк берёт только комиссию с платежа, других плат нет — ни за
  подключение, ни абонентской; процент назван 2026-11-26 (ниже; в тарифах
  банка, решение 202-L, действует с 15.05.2026, сверено 2026-11-08: ArCa
  1–2 %, Visa и Mastercard карт банков ArCa 1,5–2,5 %, прочих 2,5–3,5 % —
  по обороту месяца). Карты иностранных банков (вопрос 7) — принимаются, со
  слов специалиста; валюту он не назвал, а по правилам банка платёж V-POS
  в драмах (RL-0230-0001-01, п. 42(7)). Вопросы 3–6 — ответ 2026-11-26
  (ниже).
- Ответ специалиста на 9 уточнений — Telegram человека, 2026-11-26
  (вопросы — в [docs/letters/README.md](../../docs/letters/README.md)):
  1. Уведомление сайта о платеже или опрос `getOrderStatusExtended.do` —
     точно не знает: данные теста и описание API пришлют, там будет видно.
     План от ответа не зависит: оплату сервер подтверждает сам, опросом —
     при возврате покупателя и сверкой по расписанию (ниже, «Сервер»),
     а уведомление, если оно есть, — только повод опросить раньше.
  2. Чек e-HDM выписывает не банк: «вы обратитесь в ՊԵԿ» — продавец сам,
     своей электронной ККМ. Выдаче без рук это значит: чек за каждую оплату
     картой — руками продавца или сервером через API ՊԵԿ, которому нужен
     постоянный IP; решить до запуска (ниже, «Чек за оплату картой»).
  3. Возврат через API — возможен, но банк отправит его на рассмотрение,
     когда у магазина будет несколько настоящих платежей. На старте возврат
     — письмом в банк (правила, п. 43), и `refund.do` серверу не нужен;
     возврат через API — задача 143 (решение человека 2026-12-02).
  4. Комиссия: ArCa — 1,2 %, карты банков Армении — 1,9 %, иностранных —
     2,9 %. С ключа «Стандарт» за 24 000 ֏ — 288, 456 и 696 ֏.
  5. К проверке сайта кнопка оплаты картой должна работать: логотипов
     и текстов мало. На каком терминале она работает во время проверки —
     тестовом или боевом — не сказано, а кнопка на тестовом шлюзе на живой
     «Купить» отправила бы настоящего покупателя на тестовую страницу:
     спросить специалиста (спросил человек 2026-11-26). Уточнено голосовым
     сообщением 2026-11-26 (пересказ человека): кнопка на сайте должна
     быть, а работу оплаты банк даёт, только когда сайт готов целиком.
     Значит, сайт к проверке (телефон, адрес, логотипы, кнопка, ссылка
     «Возврат») от теста не зависит и идёт первым этапом (сделан в
     0.0.211); что кнопка
     делает до одобрения — сказать словами, что оплата картой включится
     после проверки банка, а пока — переводом (предложение агента).
     Письмо тестовой среды — скорее всего 2026-11-27, с какого адреса —
     специалист не сказал (то же сообщение). 2026-11-27 человек написал
     специалисту, что сайт готов к проверке (ссылки на «Купить», п. 6
     условий и политику), и спросил: годится ли к проверке выключенная
     кнопка или она должна нажиматься; где письмо тестовой среды (в почте
     человека его не было 2026-11-27, «Спам» поиск не видит); следующий
     шаг — прийти в банк с заявлением? Ждём ответа; письмо тестовой среды
     пришло 2026-11-30 (ниже). 2026-12-06 человек снова написал
     специалисту в Telegram: тестовая оплата 05.12 прошла (3DS, возврат
     на сайт, статус заказа); новые редакции условий и политики — примерно
     22–23.12, после этого сайт готов к проверке; вопросы: (1) какие
     документы нужны для заявки в банке; (2) можно ли подать заявку
     сейчас, а сайт проверить после публикации; (3) на проверке кнопка
     должна работать на тестовом терминале или достаточно надписи «оплата
     картой включится после проверки банка». Ждём ответа (то же —
     в [docs/letters/README.md](../../docs/letters/README.md), «IDBank»).
     **Ответ 2026-12-08** — голосовым сообщением специалиста V-POS
     (пересказ человека; имени в репозитории нет): оферту V-POS человек
     может подписать уже сейчас, в отделении банка, с ID-картой; после
     подписания, когда сайт будет готов, человек отправляет сайт банку на
     ревью. **Оферту V-POS человек подписал в отделении банка 2026-12-10.**
     Дальше — сайт банку на ревью: отправляет человек, когда сайт готов
     (новые редакции условий и политики — на сайте с 0.0.309, 2026-12-24).
     **Сайт банку на проверку человек отправил 2026-12-24** (Telegram; ответ
     специалиста в тот же день, голосовым): сайт отправляют на мониторинг,
     смотрят две отдельные команды, срок — 4, максимум 5 рабочих дней (около
     30.12.2026 или первые рабочие дни января), и в это время специалист придёт
     с обратной связью; о кнопке — ни слова
     ([docs/letters/README.md](../../docs/letters/README.md), «IDBank»). Правило до
     ответа банка (решение человека 2026-12-24): адреса, цены, контакты,
     логотипы, выключенная кнопка и её слова, условия и политика — как есть;
     выпуски — только правки по его замечаниям или починка поломки, и то с «да»
     человека. Попросят работающую кнопку — ниже, «Если банк попросит
     работающую кнопку».
     Вопрос 3 — работает
     ли кнопка на проверке на тестовом терминале или хватит надписи — в ответе
     не назван: к ревью сайт показывает кнопку выключенной со словами, как
     сейчас (0.0.211), а что банк скажет на ревью — по его ответу. Кода это
     не меняет. Человек 2026-12-08: «22–23.12» — наши новые редакции условий
     и политики, а не условия банка. Работает ли кнопка на ревью на тестовом
     терминале и полный список требований к сайту — человек сообщит
     отдельно; до тех пор — как записано: кнопка выключена со словами
     (человек, 2026-12-10).
  6. Обязательны телефон, почта и адрес, записанный в реестре, — адрес
     новое требование (ниже, требование 5).
  7. Окончательное одобрение даёт банк — не ЦБ и не ArCa.
  8. ArCaLink на том же счёте — можно (вопрос 6 письма закрыт).
  9. Файлов логотипов в другом виде у него нет — берём с официальных
     страниц систем (ниже, требование 7).
- Тестовая среда — письмом 2026-11-30 (технический отдел IDBank, копия —
  отдел магазинов и специалист по подключению V-POS; тема «Kvartik com/
  TEST»; разбор — в [docs/letters/README.md](../../docs/letters/README.md)).
  В тестовой системе EPG ArCa заведён магазин «Kvartik com»: кабинет
  `https://testepg.arca.am/epg_gui/` (пользователь `…_web` — операции и их
  подробности) и API `https://testepg.arca.am/payment/rest/` (пользователь
  `…_api` — для программы сайта; имена — тоже вне репозитория); к письму —
  руководство «EPG Merchant Manual» (SmartVista E-Commerce Payment Gateway,
  Merchant Integration Guide, 466 страниц). Пароли и тестовые карты — только
  в почте человека: в репозиторий, CI и записи агента они не идут, а на
  сервер — секретом Cloudflare. При первом входе банк требует сменить пароли
  обоих пользователей в кабинете. Проверка агента 2026-11-30: до смены
  `register.do` отвечает `errorCode` 5 «The user must change his password»,
  а `getOrderStatusExtended.do` уже работает («Order not found» на
  несуществующий заказ). Смена паролей — действие вне рабочей копии: сам
  человек или агент по его слову; новые пароли — вне репозитория. Сменил
  агент по слову человека 2026-11-30 («փոխիր»), оба, в кабинете («The
  password was successfully changed»); новые — в папке писем человека
  (`Kvartik-namakner`), не в репозитории.
  - Адрес — на порту 443, и банк назвал его письменно: не
    `ipaytest.arca.am:8445` сторонних модулей (ниже), и свой порт в `fetch`
    функции не нужен. Боевой адрес банк даст после одобрения.
  - По руководству (разделы 4, 4.1, 4.7–4.11, 5.24): запрос — POST
    `application/x-www-form-urlencoded` (GET оставляет пароль в журналах),
    `userName` и `password` — в каждом запросе, ответ — JSON. Заказ в одну
    стадию — `register.do` (в две — `registerPreAuth.do` и `deposit.do`):
    `orderNumber` до 32 знаков, у магазина неповторимый; `amount` — в младших
    единицах валюты; `currency` — ISO 4217 (драм — `051`); `returnUrl` —
    куда вернуть покупателя после оплаты; `description` до 600 знаков;
    `language` — ISO 639-1; `sessionTimeoutSecs` — срок заказа (по умолчанию
    1 200 с); `pageView` — `DESKTOP` или `MOBILE` (у магазина `MOBILE` —
    404, ниже). Ответ — `orderId` (UUID)
    и `formUrl` (страница оплаты шлюза). Ошибки: 1 — заказ с этим номером
    уже есть, 3 — валюта, 4 — пустое поле, 5 — значение, доступ или смена
    пароля, 7 — системная.
  - Проверка — `getOrderStatusExtended.do` по `orderId` или `orderNumber`:
    `orderStatus` 0 — заказ не оплачен (платить можно снова), 1 — одобрен
    (одна стадия) или сумма на холде (две), 2 — деньги списаны, 3 — отмена,
    4 — возврат, 6 — отказ; 3 и 6 — окончательные. В ответе — `amount`,
    `currency`, `orderNumber`, `actionCode`, карта маской. Чем кончается
    оплата в одну стадию — 1 или 2, — руководство пишет двояко (таблица — 1,
    примеры — 2); на тесте — 2 (ниже).
  - Уведомление сайта о платеже — опция магазина `CALLBACK_OPERATIONS`
    (раздел 5.24), а формата и подписи уведомления в руководстве нет. План не
    меняется: оплату сервер подтверждает сам опросом (ниже, «Сервер»).
  - Отмена — `reverse.do` (одна на платёж, в срок банка), возврат —
    `refund.do` (`amount`, `externalRefundId`); на старте возврат — письмом
    (ответ 3 специалиста, выше).
  - Проверено на тесте 2026-11-30 (агент: headless Chrome, тестовые карты
    банка Visa и Mastercard, возврат — на свой адрес `127.0.0.1`):
    - `amount` — в лумах: 100 — «Վճարել 1.00 AMD», 2 400 000 — «Վճարել
      24000.00 AMD». Ключ за 24 000 ֏ — `amount=2400000`, `currency=051`.
    - Страница оплаты — IDBank, с логотипами ArCa, Visa и Mastercard;
      на ней номер заказа (`orderNumber` видит покупатель) и таймер
      20 минут, описания заказа нет. Языки `hy`, `ru`, `en` — свои страницы
      (`payment_hy.html` и т. д.). На 360 точек обычная страница годится,
      а `pageView=MOBILE` ведёт на `mobile_payment_hy.html`, которой
      у магазина нет (404): не передавать.
    - 3DS2 — страница ACS ArCa (`acs3test.arca.am:8451`), по-английски,
      с получателем «KVARTIK COM» и суммой; код из письма банка подходит
      обеим картам.
    - Успех: возврат на `returnUrl` с `?lang=hy&orderId=<UUID>`;
      `orderStatus` **2** сразу (не 1), `actionCode` 0, `paymentState`
      `DEPOSITED`, сумма и валюта заказа, карта маской, `terminalId`.
    - Отказ (отмена 3DS): на `failUrl`, если он передан, — тоже
      с `?lang=…&orderId=…`; `orderStatus` 6, `actionCode` 341018 «3DS2
      challenge cancelled», `DECLINED`. У `register.do` руководство
      `failUrl` не описывает, но шлюз его берёт.
    - Повтор `orderNumber` — `errorCode` 1 «Order number is duplicated…»:
      номер заказа держит от второго заказа на ту же покупку. Статус
      отвечает и по `orderNumber`.
    - `reverse.do` и `refund.do` — `errorCode` 5 «Access denied»: прав
      у пользователя API нет, возврат — письмом (ответ 3 специалиста).
    - Возврат покупателя на сайт сам ничего не доказывает: `orderId`
      в адресе — только повод спросить статус, а ключ выдаётся по
      `getOrderStatusExtended.do` — статус 2, сумма и валюта заказа.
- Этапы дальше (план агента 2026-11-30; человек: «շատ լավ», начать —
  в новой сессии):
  - Этап 2 — всё на тестовом шлюзе банка и тестовой кассе VCR, делает
    агент, — четырьмя сессиями (решение человека 2026-12-02): 1) заказ
    и база D1 — миграция, `register.do`, проверка оплаты
    `getOrderStatusExtended.do` при возврате покупателя и сверка зависших
    заказов по расписанию, а модель заказа — сразу под ответ VCR от 01.12
    (ниже, «VCR по первоисточникам», п. 4), без самого вызова VCR; 2) подпись
    ключа ключом сервера (продление — как `--renew`) и приём ключей сервера
    программой; 3) форма «Купить», чек VCR и страница после оплаты;
    4) тексты новых редакций условий и политики. В первой сессии в Cloudflare
    агент ничего не заводит — база D1 локальная, а что завести (база,
    расписание, отдельный Worker, платный тариф) — шагами человеку в отчёте;
    кнопка оплаты остаётся выключенной; о покупателе сервер хранит только
    то, без чего не выдать ключ и чек, а список полей и срок хранения —
    решение человека до сессии 4 (то же решение). Сервер: заказ
    (`register.do`), база D1 заказов, проверка оплаты
    (`getOrderStatusExtended.do`) при возврате и по расписанию, подпись
    ключа ключом сервера (и продление — как `--renew`), чек через VCR,
    страница после оплаты с ключом и ссылкой на чек. Чек — за одним trait
    (выдать чек, возврат, PDF), VCR — его первая реализация, и переход на
    прямой API ՊԵԿ — замена одной реализации (решение человека 2026-11-30;
    ниже, «Чек за оплату картой»). Программа принимает ключи сервера (новая
    версия). «Купить» — кнопка и форма: ՀՎՀՀ, тариф, у «Pro» — число ИП,
    согласие. Тексты новых редакций условий и политики (проверяет человек;
    в политике — VCR, что к нему уходит и куда ведёт ссылка на чек),
    правила проекта о сервере (хранит заказы и ключ сервера, ходит в банк
    и VCR — решения человека 2026-11-23 и 2026-11-30), тесты. Чек
    проверяется до запуска на тестовой кассе VCR: тот же адрес и те же
    методы, а её чеки помечены TEST и в ՊԵԿ не уходят; код позиции — по
    ответу ՊԵԿ. Учётную запись VCR, тестовую кассу и её ключ API человек
    заводит сам и ключ кладёт в секреты сам (решение человека 2026-11-30);
    в репозиторий ключ не идёт. Сделано 2026-11-30: вход почтой человека
    (оферта принята), ИП добавлен по ՀՎՀՀ, тестовая касса (Sandbox, режим
    TEST — в ՊԵԿ не уходит), её ключ API с самым долгим из предложенных
    сроков — в папке писем человека, вне репозитория; агент читает его
    оттуда и не печатает. Connection, Catalog и Cashiers человек не
    трогал, полуавтоматический режим не включал; боевую кассу «Kvartik»
    завёл 2026-12-06 (ниже, «Чек за оплату картой», шаги человека). Учётных записей покупателей на сайте нет (решение человека
    2026-11-30), и ответа ՊԵԿ о приложении 8 (риски) этап 2 не ждёт.
    С 2026-12-21 — иначе: ՊԵԿ ответил (ԿՊ//3-4/17095-2026), и по решению
    человека (вариант А) необязательная учётная запись покупателя —
    почтой и паролем — будет: задача 179; запуск её ждёт (ниже, «Ответы
    ՊԵԿ 2026-12-21»).
  - Этап 3 — запуск. Человек: ключ сервера в Cloudflare, секреты (пароль
    API банка, ключ API боевой кассы VCR), заявка в банк и проверка сайта →
    боевой терминал, ключ API боевой кассы VCR — только к запуску
    (договора и платы нет; саму кассу — заявление 101 (u6) с её CSR
    в кабинете ՊԵԿ, сертификат — обратно в VCR, активация с налогом
    с оборота — человек регистрирует раньше, с 2026-12-06: ниже, «Чек за
    оплату картой», шаги человека), утверждение текстов,
    Workers Paid (5 $ в месяц, предложение агента). До боевого запуска —
    ответ ՊԵԿ о приложении 8 решения 1976-Ն (решение человека 2026-11-30;
    риски; пришёл 2026-12-21 — ԿՊ//3-4/17095-2026, и запуск теперь ждёт
    учётной записи покупателя, задача 179; поле ՀՎՀՀ покупателя в заказе
    и в чеке — с 0.0.306, ниже, «Ответы ՊԵԿ 2026-12-21»). Агент: боевой адрес и пароль, слова ко дню открытия (задача 179,
    «Запуск», п. 11 — утверждены 2026-12-25; перевод по ним остаётся на «Купить»
    вторым способом, а прежний план убрать его снят), а новые редакции условий и политики и слова «Где ваши данные» о заказе
    — на сайте с 0.0.309, до включения (решение человека 2026-12-23). Перед
    первой продажей — сверить у боевой кассы VCR реквизиты чека: сайт
    `kvartik.com` (у тестовой кассы — `https://example.com`) и адрес — как
    на сайте (у тестовой — с корпусом вместо подъезда); это настройки кассы
    в VCR, не код (решение человека 2026-12-05; ниже, живой прогон
    2026-12-05). И до открытия карты — раз пройти чек возврата на тестовой кассе,
    в кабинете VCR (`features/deploy.md`, «Пройти до запуска»; решение человека
    2026-12-26).
    Задача закрывается первой настоящей оплатой на kvartik.com.
  - Сессия 1 сделана (0.0.233, 2026-12-03). Сервер заказов — та же функция
    сайта `crates/app/public/root/_worker.js` (адреса `/api/*` в
    `_routes.json`): `POST /api/order` (`create`, `:566`) — заказ в базу D1
    `ORDERS` состоянием `new` с адресом шлюза (`gateway`), `register.do`,
    адрес оплаты — только после записи заказа заведённым; тело — не длиннее
    512 байт, читается не дальше предела; `/api/order/<номер>/back`
    и `/api/order/<номер>` (`look`, `:684`) спрашивают шлюз сами, не чаще раза
    в 5 с, состояние — `paymentStep` (`:418`); сверка по расписанию —
    `reconcile` (`:734`), тот же файл Worker'ом `kvartik-orders`
    (`tools/deploy/orders/wrangler.toml`, раз в 5 минут): сначала удаляет
    неоплаченные старше 30 дней (`KEEP_UNPAID_MS`), потом спрашивает не больше
    20 заказов — давно не спрошенные первыми, — не трогает моложе `SETTLE_MS`
    (2 минуты), а без окончательного ответа трое суток и заказы другого шлюза
    — `stale`; подзапросов на вызов — 42 из 50 бесплатных. База — миграция
    `tools/deploy/orders/migrations/0001_orders.sql` (STRICT). Модель чека VCR
    — `receiptPlan`, `claimReceipt`, `receiptStep`, `saveReceipt`
    (`:1364`–`:1481`): ключ повтора — в заказ до вызова сравнением с прежним
    состоянием, ключом и моментом отправки; тот же ключ — только без ответа
    и не позже 5 минут после отправки (после 500 VCR запирает ключ на 6 минут,
    а потом исполняет запрос снова), позже и при 409 без `pending` —
    `unclear`: сверить список продаж; 502 с `mayResubmit: true`, 401, 403
    и 502 без `pending` — новый ключ, `false` — опрос, `tax_wait` («чек ждёт
    налоговую»), пока `receiptUrl` пустой, 500 — `unclear`, отказ ՊԵԿ,
    `needs_decision`, 400, 404, 422 и десятая отправка — `stuck` с причиной.
    Вызова VCR нет — сессия 3; ключа — сессия 2; страница возврата отвечает
    пока JSON-состоянием (`shown`, `:544`; с сессии 2 — и ключом) — страница после оплаты в сессии 3.
    Проверки: `tools/deploy/orders/test.mjs` (SQLite `node:sqlite` с той же
    миграцией и шлюз-подмена; шаг `tools/browser/check.mjs`; 54 проверки,
    35 из 35 поломок кода краснят его), `crates/app/tests/server.rs` (цены,
    места, ИНН подарочного ключа, языки и редакция условий — из ядра
    и текстов; 5 поломок красные), `tools/deploy/check.sh` (`/api/order` на
    предпросмотре и сайте — 400 на неверный заказ; красная без функции).
    Ревью `reviewer-security` и `reviewer-data` 2026-12-03 — восемь находок,
    все исправлены в той же версии (они — в строках выше: предел тела,
    частота возврата, очередь сверки, подзапросы, шлюз заказа, пустой ответ
    шлюза, переадресации, окно того же ключа и предел отправок чека).
  - Оставлено ревью сессии 1 следующим сессиям:
    - Предел частоты новых заказов — с 0.0.236 в самой функции (сессия 3,
      ниже); у предпросмотров — своя база (шаг человека).
    - Ключ в ответе `shown` увидит любой, у кого адрес заказа — решено
      в сессии 2 (решение агента 2026-12-03): адрес заказа, UUID v4, и есть
      доступ к ключу, как ссылка на чек у VCR; ключ — на ՀՎՀՀ покупателя
      (защита лицензии, не безопасность), ответ — `no-store`, `no-referrer`,
      `noindex`, а в адресе ключа нет.
    - Чек — кассой того же класса, что шлюз заказа: тестовые — только
      кассой Sandbox (с 0.0.236, `till`).
    - Права токена CI на D1 дадут шагам CI чтение ՀՎՀՀ из базы; Worker
      `kvartik-orders` выкладывает только CI, не машина автора.
  - Проверено вживую 2026-12-03 (агент: `wrangler dev` 4.149.0 с локальной D1
    и `--test-scheduled`, настоящий тестовый шлюз, headless Chrome, тестовые
    карты банка; возврат — на `http://127.0.0.1:8790`):
    - Миграция со STRICT применяется в локальной D1; к настоящим базам все
      три миграции применяет CI с 0.0.238.
    - Успех: возврат на `…/back?lang=hy&orderId=<UUID>` — шлюз дописывает
      строку запроса сам, — сервер спросил статус и записал `paid`; «Pro» на
      10 ИП — «120000.00 Armenian Dram» на странице ACS. Отмена 3DS — на тот
      же адрес, `declined` (`actionCode` 341018).
    - Покупатель не вернулся (переход на адрес возврата оборван): заказ
      «Pro» на 12 ИП оставался `registered`, а сверка по расписанию
      (`/__scheduled`) нашла статус 2 и записала `paid`.
    - Истёкший заказ шлюз сам переводит в `orderStatus` 6 с `actionCode`
      −2007 «Session time limit» (заказ на 60 с): срок сервер не считает,
      а отличает истёкший от отказа по коду. Брошенный на 3DS — `orderStatus`
      0 с `actionCode` −9000, а через срок — 6 с 341022 «3DS2 timeout at
      ACS»: сверка записала три таких `declined`.
    - Ответ статуса — `text/plain;charset=UTF-8` с JSON внутри, `errorCode`
      строкой (`"0"`), а у `register.do` — `application/json` и числом.
      Неизвестный заказ: по `orderId` — `errorCode` 6, по `orderNumber` — 1,
      оба «Order not found». Ответ по `orderNumber` несёт `orderId` шлюза
      атрибутом `mdOrder` — так сверка находит заказ, ответа `register.do`
      о котором сервер не увидел.
    - `formUrl` — `https://testepg.arca.am/epg/merchants/kvartik_com/payment_<язык>.html?mdOrder=<orderId>`.
  - Сессия 2 сделана (0.0.234, 2026-12-03). Ключ оплаченному заказу выдаёт
    функция сайта, когда заказ открывают (`look`, `_worker.js:684` → `issue`,
    `:1208`; раздел «Ключ лицензии» — `:812`): только `paid`, а давно
    подтверждённому — после нового вопроса шлюзу (`stillPaid`, `:1153`:
    возврат — `refunded` без ключа, шлюз молчит — ждать). Запись ключа —
    копия ядра (`keyFields`, `keyText`, `parseKey`), подпись — WebCrypto
    Ed25519 из семени (PKCS #8), а подписанный проверяется открытым ключом
    до записи (`signed`). Настоящий ключ — ключом сервера (секрет
    `LICENSE_KEY`), только по заказу шлюза из `LIVE_GATEWAYS` (`:867`, сейчас
    пусто: боевой адрес — этап 3), на домене `SITE` и при известном
    программе `SERVER_PUBLIC` (`:857`, с 0.0.235 — ключ пары человека); заказ тестового шлюза —
    парой проб (семя 07…07 в коде; программа ей не верит —
    `license::TRUSTED`), в ответе `"test": true`. Срок — `license::term_last`
    и `renewal_last`: день выдачи — день оплаты по Еревану, а действующий
    в тот день ключ того же тарифа на тот же ՀՎՀՀ продлевается — из ключей,
    выданных сервером той же подписью (база — его журнал), и ключа,
    названного в заказе (`renew`: подпись автора или сервера, по тестовому
    шлюзу — и пары проб; проверяется при заказе и снова при выдаче —
    подписью её класса, `renewedUntil`, `:1134`). Запись ключа сверяет, что
    самый поздний ключ ՀՎՀՀ тот же, что при подсчёте: двое разом — два года
    подряд. Ответ — `no-store`, `no-referrer`, `noindex`. Оплаченные
    удаляются через пять лет после конца года оплаты (`FORGET_PAID`,
    `keptPaidSince`, `:497`). База — миграция `0002_keys.sql`. Программа
    принимает подпись любого из `license::TRUSTED`
    (`crates/core/src/license.rs:199`; `SERVER_KEY`, `:188`, — с 0.0.235
    ключ пары человека, а до того `None`); `kvartik-keygen issue --renew` считает
    тем же счётом ядра и берёт ключ сервера покупателя флагом `--after`
    (`crates/keygen/src/main.rs:96`, `named_key` — `:723`). Проверки:
    `test.mjs` (образцы `tools/deploy/orders/keys.json` байт в байт, выдача,
    продление, гонка, возврат до выдачи, смена класса шлюза, боевой шлюз —
    тем же файлом с боевыми постоянными, срок хранения),
    `crates/app/tests/server.rs` (ключи, байты, срок и образцы — ядра;
    тестового шлюза среди боевых нет), тесты ядра и keygen, браузерный тест
    ввода ключа сервера; поломки — 24 из 24 у функции, 14 из 14 у Rust
    и браузерный тест — красные. Ревью `reviewer-security`
    и `reviewer-data` 2026-12-03 — пять находок; `refuter`: три держатся —
    исправлены в той же версии (подпись продлеваемого ключа — и при выдаче,
    новый вопрос шлюзу перед выдачей, `--after`), две опровергнуты (ключ
    в форме — сессия 3, ниже; срок хранения — решение человека). Проверено
    вживую 2026-12-03: `wrangler dev` 4.149.0, локальная D1 с обеими
    миграциями — ключи «Стандарт» и «Pro» на 25 мест из `workerd` — те же
    байты, что считает Node (а Node сверен с ядром по образцам), заголовки на
    месте, повтор — тот же ключ.
  - Сессия 3 сделана (0.0.236, 2026-12-03). Функция сайта (`_worker.js`):
    заказы — на своём домене только боевым шлюзом, на адресах проверки —
    только тестовым (`accepting`, `:291`), `GET /api/order` — `{"open": …}`
    (`acceptance`, `:559`); предел частоты — в той же инструкции, что пишет
    заказ (`INSERT`, `:462`; `TIN_ORDERS` и `ORDERS` — `:226`): 5 в час на ՀՎՀՀ,
    30 за 10 минут всего, иначе 429 `busy`; возврат покупателя — после того
    же вопроса шлюзу и ключа — 303 на страницу заказа его языка (`look`,
    `:684`; `ORDER_PAGES`, `:134`), а состояние для неё — с ՀՎՀՀ, тарифом,
    местами и ссылками на чек и его PDF (`shown`, `:544`; все состояния —
    `STATES`, `:243`). Чек VCR (`receipt`, `:1649`; касса — `till`, `:1542`,
    продажа — `saleBody`, `:1599`, сверка списка — `listStep`, `:1632`) — после
    ответа (`waitUntil`, `settle`, `:659`) и сверкой по расписанию (`RECEIPT_BATCH`
    — 3), кассой того же класса, что шлюз заказа (`whoami`, `mode`),
    позицией из настройки «временно» `RECEIPT` (`:1306`): код 58.29, названия на
    трёх языках, ՀՎՀՀ покупателя (`business_entity`), у «Pro» — места
    количеством по цене за ИП; ключ повтора — в комментарии продажи, номера
    заказа в чеке нет. Миграция `0003_limits.sql` — индексы и
    `receipt_first`. Сайт: форма (`order_form`, `crates/sw/src/landing.rs:2640`),
    заказы браузера (`mine`, `:2777`; запись `kvartik.orders`), страница заказа
    (`order_page`, `:2805`; `order_path`, `:2584`), день редакции условий для формы
    (`edition_day`, `:1211`); скрипт — `crates/app/site/landing.js:509` (заказы
    браузера), `:569` (форма), `:756` (страница заказа); строки — `Key::BuyCardNow` …
    `OrderError`. Проверки: `test.mjs` — 106 (поломки — 39 из 40 красные;
    зелёная — проверка ключа VCR в `receipt`, которую делает и `till`),
    `landing.rs` — три новых теста (6 поломок красные), `server.rs` —
    страница заказа, `check.mjs` — шаг «Купить» с подменой ответов функции
    (форма, отказ словами, тело заказа, уход на шлюз, страница заказа, заказы
    браузера), `check.sh` — `GET /api/order` (на kvartik.com, пока
    `LIVE_GATEWAYS` пуст, — `false`). Проверено вживую 2026-12-03 на тестовой
    кассе VCR (Node, настоящий API, ключ — из папки писем человека, не
    печатался): касса `sandbox`, кассир 1 (место владельца), отдел налога
    с оборота — 3; «Стандарт», «Pro» на 12 и второй «Стандарт» с тем же
    предложением (`externalId`) — приняты, 409 нет; страница чека — «TEST
    RECEIPT — NOT FISCAL», «Kvartik Standard license, 1 year (58.29)», 1 pc,
    ՀՎՀՀ покупателя, а ключа повтора из комментария на ней нет; `/pdf` —
    PDF 44 КБ (без переходов — «Redirecting…» на страницу языка); сверка
    списка нашла продажу по ключу повтора. Оплату тестовой картой заново не
    прогоняли: путь шлюза и ключа не менялся с прогона сессий 1–2, а новое
    в нём (переход 303, приём по классу шлюза) проверяет Node.
    Живой прогон 2026-12-05 (агент, сценарий на `tools/browser/cdp.mjs`)
    на предпросмотре с секретами предпросмотров: `EPG_USER`, `EPG_PASSWORD`
    и `VCR_KEY` тестовой кассы человек положил у предпросмотров Pages в тот
    день, а прежние выкладки их не видят — новую собрал черновой PR из
    пустого коммита (закрыт без слияния, выкладка осталась). Секреты
    предпросмотров остаются для следующих прогонов, а адрес предпросмотра
    в посты и письма не идёт (решение человека 2026-12-05). Тайной он не
    является (человек, 2026-12-24): адрес есть в открытом репозитории — в тестах
    CSP и рамки помощника, а имя ветки — в `.github/workflows/ci.yml`; защищает
    его то, что шлюз и касса там только тестовые, база своя, а поиск его не
    показывает. Подтверждение
    ՀՎՀՀ на трёх языках на 360 и 1280, «Исправить», страница тестового
    шлюза, «Назад» — «Купить» из bfcache с нажимаемой кнопкой, оплата
    тестовой картой Visa с 3DS (ACS ArCa), страница заказа на трёх языках,
    тестовый ключ и «Скопировать» — ключ в буфере, чек тестовой кассы VCR
    («TEST RECEIPT — NOT FISCAL», позиция 58.29, налог с оборота, ՀՎՀՀ
    покупателя) и его PDF — 31 из 31; ИНН — выдуманный, карты и код 3DS —
    из письма банка, ни в репозиторий, ни в отчёт. Найдено: кольцо фокуса
    кнопок и вопросов сайта рисовал браузер — починено в 0.0.250. Для
    сверки у боевой кассы к запуску: у тестовой в чеке сайт
    `https://example.com`, а адрес — с корпусом вместо подъезда, не как
    в выписке на сайте (настройки кассы в VCR, не код) — сверить перед
    первой продажей (решение человека 2026-12-05; выше, «Этап 3»). Страница банка
    показывает покупателю «Номер заказа» — номер, дающий доступ к ключу
    (`orderNumber`, решение сессии 1: ключ привязан к ՀՎՀՀ покупателя).
    Ревью `reviewer-security` и `reviewer-data` 2026-12-03 — пять находок;
    `refuter`: две держатся — исправлены в той же версии: повтор тем же
    ключом сдвигал момент отправки, и сверка списка продаж не видела
    продажу первой отправки (невидимый 500) — второй чек; теперь окно того
    же ключа и сверка — от первой отправки (`receipt_first`); заказ, которому
    чека здесь не выписать (касса не того режима, сумма не сходится), стоял
    в голове очереди сверки чеков навсегда — теперь он отмечен спрошенным.
    Три опровергнуты как записанные решения (десять отправок до «stuck»,
    общий предел частоты, ответ VCR целиком), но сделаны и они — безвредно
    и с тестами: после 401/403 касса спрашивается заново, «заново» — не чаще
    раза в минуту, ответы шлюза и VCR читаются не дальше предела, а «stuck» —
    строкой в журнале и со словами VCR последней отправки.
  - Сессия 4 — тексты новых редакций условий и политики: черновики агента
    2026-12-03, решение человека 2026-12-04 — содержание обеих принято
    с правками. Политика, п. 5: «ՀՎՀՀ покупателя» вместо «ՀՎՀՀ
    покупателя-предпринимателя» — покупатель может быть организацией.
    Условия, п. 6: если в ՀՎՀՀ ошибся сам пользователь, продавец по его
    письму один раз и в течение 7 дней после оплаты выдаёт ключ на верный
    ՀՎՀՀ, а форма «Купить» переспрашивает ՀՎՀՀ перед оплатой (с 0.0.241, задача 147).
    Ответы на вопросы отчёта сессии 4: обязательство п. 4.1 (продавец по
    письму в течение рабочего дня выдаёт ключ с верным сроком, если сайт не
    учёл действующий ключ — например, пробный «Pro» без ՀՎՀՀ) — да; заказ
    без окончательного ответа банка хранится, как оплаченный, пять лет —
    да; что показывает кабинет банка по оплате — проверит человек и сообщит;
    фраза лендинга — да (риски, «Слова сайта о данных»). Кабинет банка
    человек проверил 2026-12-05, и п. 5 политики, вместо «суммы, времени
    и последних цифр номера карты», перечисляет, что кабинет показывает
    продавцу по каждой оплате: сумму и время, имя держателя карты, IP
    покупателя и страну по нему, номер карты маской (первые 6 и последние
    4 цифры), срок действия карты, платёжную систему и страну банка,
    выпустившего карту, итог 3-D Secure; почту банк не спрашивает, а сервер
    сайта этого не хранит — из ответа банка берёт только номера заказа,
    коды состояния и отказа, сумму и валюту (решения человека 2026-12-05;
    по `_worker.js` сверил агент). IP-адреса, номера карт и коды из
    кабинета не записаны нигде. Название VCR человек сверил 2026-12-05,
    и 2026-12-06 оно во всех трёх текстах — с ՀՎՀՀ 02906081: в армянском —
    «ԲԼՈԲ ՍՈԼՈՒՇՆՍ» ՍՊԸ, как в госреестре, в русском — «Blob Solutions»
    ՍՊԸ, в английском — Blob Solutions LLC (решения человека 2026-12-05
    и 2026-12-06); оферта VCR — версия 2.0 от 20.04.2026. «Коротко» и абзац
    п. 5 о данных карты («мы их не видим», «ни сайт, ни продавец их не
    получают») агент поправил в лад с новым перечнем, и человек 2026-12-06
    сказал «да» — на трёх языках, как предложено (слова — в `README.md`
    папки черновиков). Черновики на трёх языках и проверенный
    патч — тексты, прежние редакции по их адресам, `Key::BuyAccept`, `TERMS`
    функции сайта, дни прежних редакций в `release.rs` и список `LEGAL`
    лендинга с тестами, а с 2026-12-05 — и слова согласия в постах
    `docs/channels/posts.md` (без них `crates/app/tests/posts.rs` красный:
    2026-12-04 гоняли только тесты ядра и сайта), против `8d6031a` (0.0.252;
    перепроверен 2026-12-06 по слову человека: прежний патч против
    `161a314` лёг без конфликтов, clippy, `cargo test --workspace` — 945
    зелёных, проверка заказов с новым `TERMS` — 106 из 106; в репозиторий
    не коммитится), — в
    `C:\dev\kvartik-legal-next\` вне репозитория, с её
    `README.md` о выпуске; папку при уборке не удалять (решение человека
    2026-12-04). **На сайте — с 0.0.309 (2026-12-24)**, редакциями от
    24.12.2026, с пунктами об учётной записи, ՀՎՀՀ покупателя в чеке
    и письмах продавцу (решение человека 2026-12-23), до включения оплаты
    картой: тексты верны и до него, и после.
  - Оставлено сессией 3 сессии 4 и запуску:
    - Тексты новых редакций условий и политики (сессия 4), блок «Где ваши
      данные» лендинга и ответ «Где хранятся мои данные?» — сделано в 0.0.309
      (выше, «Сессия 4»).
    - Позиция чека `RECEIPT` — код и названия (до 0.0.306 — и ՀՎՀՀ покупателя) —
      по ответу ՊԵԿ Կ/58834-2026 (до 21.12.2026); сменилась — `version` + 1
      (у VCR предложение с тем же `externalId` и другим содержимым — 409).
      Решение человека 2026-12-03: до запуска позиция «временно» остаётся
      как есть — меняется только по ответу ՊԵԿ. Ответ пришёл 2026-12-21
      (№ 3-4/77174-2026): код остаётся 58.29 (решение человека 2026-12-21),
      а ՀՎՀՀ покупателя с 0.0.306 — поле заказа (ниже, «Ответы ՊԵԿ 2026-12-21»).
    - Общий предел частоты (30 заказов за 10 минут) — и выключатель оплаты
      картой: поток раз в 20 с с выдуманными ՀՎՀՀ без браузера закрывает её
      всем на время потока, а правило зоны по IP (бесплатный тариф: период
      10 с) такой темп не ловит (ревью сессии 3). Решение человека
      2026-12-03 (Правило 13): предел частоты — как есть до запуска (ущерб —
      минуты без карты, перевод работает); Turnstile не нужен — ни чужого
      скрипта, ни адреса в CSP; на этапе 3 — правило зоны kvartik.com по IP
      на `/api/order` (шаг человека в панели; одно правило с `/api/account/`
      и без метода — у бесплатной зоны правило одно и в выражении только
      путь: запись 179, «Запуск — шаги человека»).
    - Ключ без копирования и продление без вставки — задача 146.
  - Оставлено сессией 2 сессии 3 и запуску (первые три — сделаны в 0.0.236,
    кроме ключа без вставки — задача 146):
    - Форма «Купить» кладёт в заказ действующий ключ покупателя (`renew`):
      ручные и пробные ключи продавца сервер иначе не видит, и остаток их
      срока пропал бы (условия, п. 3 и 4.1; ревью сессии 2). Лучше всего —
      ключ берёт сама программа: экран лицензии «Продлить» открывает
      «Купить» с ключом, а не человек его вставляет; ключ — в теле запроса,
      не в адресе.
    - Страница после оплаты — ключ с «Скопировать» и словами, что адрес
      страницы открывает его снова; у тестового ключа (`"test": true`) —
      что программа его не примет.
    - Как покупатель вернёт ключ, закрыв страницу (почту не храним), —
      предложение агента в отчёте сессии 2: адрес заказа из истории
      браузера; та же вкладка — «Купить» помнит свои заказы в
      `localStorage` сайта и показывает ключ, а программа на том же
      происхождении предлагает ввести его сама; иначе — письмо продавцу
      с ՀՎՀՀ, днём, суммой и последними цифрами карты: заказ — по ՀՎՀՀ
      в базе, оплата — в кабинете шлюза, ключ — из базы. Решение человека
      2026-12-03: так и делать — адрес заказа из истории браузера, «Купить»
      помнит заказы этого браузера, иначе письмо продавцу с ՀՎՀՀ, днём,
      суммой и последними цифрами карты (сессия 3).
    - Открытый ключ сервера — в `license::SERVER_KEY` и `SERVER_PUBLIC`
      функции с 0.0.235 (пару человек создал 2026-12-03); боевой адрес
      шлюза — в `LIVE_GATEWAYS` вместе с `EPG_URL` (этап 3), а не после него.
    - Ручное продление ключа сервера — `kvartik-keygen issue --renew --after
      <ключ покупателя>`: журнал ключей сервера не видит.
  - Что завести в Cloudflare к сессии 3 (шаги человеку — отчёт сессии 1,
    2026-12-03): базы D1 `kvartik-orders` и `kvartik-orders-preview`
    (регион EEUR) и права токена CI на Workers Scripts и D1 человек завёл
    2026-12-03 — номера баз в `tools/deploy/orders/wrangler.toml`
    и `tools/deploy/wrangler.toml` (`[env.production]`, `[env.preview]`)
    с 0.0.238, миграции и Worker `kvartik-orders` выкладывает CI; секреты `EPG_USER` и `EPG_PASSWORD` у
    проекта Pages и у Worker'а (у предпросмотров Pages — с 2026-12-05, человек; остаются для следующих прогонов — решение человека 2026-12-05); Worker `kvartik-orders` с расписанием и права
    токена CI на Workers и D1 — выкладывает его CI; Workers Paid — к запуску
    (этап 3). Сессия 2 (отчёт 2026-12-03): пару ключа сервера человек
    создал `kvartik-keygen pair` 2026-12-03 (открытый — в 0.0.235), а семя —
    секретом `LICENSE_KEY` только у выкладки всем (не у предпросмотров и не
    у Worker'а `kvartik-orders`) — к запуску; миграция `0002_keys.sql` —
    вместе с 0001 при заведении базы. Сессия 3 (отчёт 2026-12-03): секрет
    `VCR_KEY` — у предпросмотров Pages ключ тестовой кассы (тот, что в папке
    писем), у выкладки всем и у Worker'а `kvartik-orders` — ключ боевой
    кассы, к запуску; миграция `0003_limits.sql` — вместе с 0001 и 0002;
    у проекта Pages — привязки D1 и `EPG_URL` отдельно для выкладки всем
    и предпросмотров (с 0.0.238; шлюз у обоих пока тестовый); к запуску (этап 3, решение человека
    2026-12-03) — правило зоны kvartik.com на частоту `/api/order`
    по IP, без Turnstile (одно правило с `/api/account/`: запись 179,
    «Запуск — шаги человека»).
  - Решение человека 2026-12-03 (по предложению агента — отчёт сессии 1):
    о покупателе сервер хранит только ՀՎՀՀ, тариф, места, сумму, язык
    и редакцию условий, а кроме них — ответы шлюза; оплаченный заказ — пять
    лет после конца года оплаты, неоплаченный — 30 дней. Закон: документы
    о доходах — «не меньше пяти лет, начиная с отчётного периода, к которому
    они относятся» (НК, ՀՕ-165-Ն, ст. 33, ч. 1, п. 5; у налога с оборота
    период — квартал, ст. 259, ч. 1; arlis 230455, сверено агентом по тексту
    2026-12-03), — пять лет после конца года не короче ни одного прочтения.
    Пометка «решение 2026-12-02» в `.claude/rules/security.md` и CLAUDE.md
    поправлена в 0.0.234. Опубликованная политика (п. 2, редакция от
    01.12.2026) о покупке переводом говорит «пять лет, считая с квартала
    продажи» — заказ картой хранится дольше, до трёх кварталов. Решение
    человека 2026-12-03: в новой редакции политики (сессия 4) — один срок
    для перевода и карты: пять лет после конца года продажи (так хранит
    заказ сервер, `FORGET_PAID`), — а не два разных.
  - Решение человека 2026-12-02 (по предложению агента 2026-11-30): Idram
    и возврат через API вынесены из задачи 90 — задачи 142 и 143, — а 90
    закрывается первой настоящей продажей. Решение человека 2026-12-03:
    помесячный тариф и доплата за места «Pro» вынесены тоже — задачи 144
    и 145; доплата за места пока — ArCaLink.
- Требования банка к сайту для V-POS (Telegram специалиста, 2026-11-23)
  и что на kvartik.com есть (этап 1 — сайт к проверке банка — с 0.0.211):
  1. Политика конфиденциальности и обработки персональных данных — есть
     (`/privacy/`, три языка); для оплаты картой — новая редакция
     (решение человека): данные карты вводят на странице шлюза, а функция
     сайта хранит заказ — сейчас сервер не хранит ничего.
  2. Политика отмены и возврата, даже когда возврата нет («иначе часть
     оспариваний банк не сможет отклонить») — есть: условия, п. 6, и с
     0.0.211 ссылка «Возврат денег» на него (`#p6`) у оплаты картой на
     «Купить» (`landing::REFUND_SECTION`).
  3. Условия продажи и выдачи (Terms and conditions) — есть: условия, п. 2
     и 5 (ключ почтой в течение рабочего дня после оплаты).
  4. Цены — есть: «Купить» и лендинг (`release::PRICE`, `PRO_PRICE`).
  5. Контакты: телефон, почта, мессенджеры и адрес, записанный в реестре
     (адрес — специалист, 2026-11-26), — есть с 0.0.211: телефон человека
     (`release::PHONE`, `PHONE_LINK`; решение человека 2026-11-23, на сайт
     — к проверке банком, 2026-11-25) и строка о продавце с адресом
     регистрации ИП целиком (`Key::Seller`, `SellerAddress`; решение
     человека 2026-11-26) — в подвале каждой страницы и в «О программе»,
     телефон — ещё на «Отзывах и предложениях» и в JSON-LD продавца, а из
     адреса в JSON-LD — только город и страна (с 0.0.212, решение человека
     2026-11-26: банк требует адрес на странице, а не в разметке).
     В условиях, п. 12, — по-прежнему город (решение человека 2026-11-26:
     редакция с адресом осталась бы на сайте навсегда, п. 11, а переезд
     меняет подвал, а не редакцию); телефон в реквизиты продавца — с той
     новой редакцией, что нужна выдаче без рук.
  6. Армянский обязателен, другие языки — по желанию, но с теми же
     сведениями — есть: три языка, и разошедшиеся по разделам переводы
     условий и политики сборка не пропускает (`crates/sw/src/legal.rs`).
  7. Логотипы платёжных систем — есть с 0.0.211: ArCa, Visa и Mastercard
     у оплаты картой на «Купить» (`crates/app/site/pay/`, `landing::MARKS`;
     у банка файлов нет, 2026-11-26 — Visa и Mastercard из Wikimedia
     Commons, public domain, ArCa — PNG оттуда же). Idram — с оплатой
     через него. Нужно ли банку их и в подвале — неизвестно: попросит —
     строка в подвал.
  8. Сайт готовый, не тестовый — есть: kvartik.com работает с 0.0.29.
  9. Кнопка оплаты картой (специалист, 2026-11-26) — есть с 0.0.211, но
     выключена: работу оплаты банк даёт после проверки сайта. Этап 2 —
     включить её: заказ, переход на шлюз, проверка оплаты, ключ (ниже).
- **Полный список банка к проверке V-POS** (письмо IDBank 2026-12-14,
  специалист V-POS; передал человек в сессии 2026-12-14, без кода) — что
  сайт обязан показывать, и сверка агента 2026-12-14 по собранному сайту
  0.0.283–0.0.284 и тогдашним черновикам новых редакций (утверждённые тексты
  агент меняет только после «да» человека — его слово 2026-12-14); что на сайте
  теперь — таблицей «По живому сайту 2026-12-24» под ней:

  | № | Что требует банк | Сейчас на сайте | В новых редакциях | Что предложено человеку |
  |---|---|---|---|---|
  | 1 | Политика конфиденциальности | есть: `/privacy/` на трёх языках, ссылка в подвале и меню каждой страницы; об оплате картой — одна общая фраза (п. 5) | есть, об оплате картой подробно (п. 5: страница банка через ArCa, база заказов, кабинет банка, чек VCR, сроки) | выпустить новую редакцию до ревью, как задумано (22–23.12) |
  | 2 | Политика обработки персональных данных — банк называет её отдельно | под таким названием — нет: содержание есть (кто отвечает, данные, цели, сроки, кому передаются, права), а заголовок — «Политика конфиденциальности Kvartik», «Kvartik-ի գաղտնիության քաղաքականություն», «Kvartik Privacy Policy»; «персональные данные» — только в тексте пп. 3 и 6 | так же — нет | заголовок и ссылки на трёх языках: «Политика конфиденциальности и обработки персональных данных Kvartik», «Kvartik-ի գաղտնիության և անձնական տվյալների մշակման քաղաքականություն» (термин «մշակում» — сверить с ՀՕ-49-Ն), «Kvartik Privacy and Personal Data Processing Policy»; адрес `/privacy/` — прежний (заголовок — первая строка утверждённого текста: правка редакции) |
  | 3 | Политика отмены и возврата — и когда их нет (иначе банк не отклонит часть chargeback) | возврат — есть: условия, п. 6, ссылка «Возврат денег — условия лицензии, п. 6» на «Купить»; **отмены заказа нет нигде** (слово человека подтверждено сверкой); куда писать просьбу о возврате, п. 6 не говорит | возврат подробнее (карта — на ту же карту через банк продавца; ошибка в ՀՎՀՀ — один раз за 7 дней); отмены заказа — нет; в политике только «неоплаченный заказ удаляется через 30 дней» | п. 6 — «Отмена заказа и возврат денег»: отменить можно до оплаты (не завершить оплату на странице банка или не делать перевод), неоплаченный заказ договором не становится и денег не списывает, после оплаты не отменяется, дальше — прежний текст п. 6, просьба о возврате — письмом на почту продавца; ссылку на «Купить» назвать так же; по желанию — «Прежде чем оспаривать платёж в банке, напишите продавцу» (тексты на трёх языках — в отчёте сессии 2026-12-14) |
  | 4 | Условия продажи: как и когда покупатель получает ключ | только для перевода: условия, п. 2.3, и «Купить», шаг 3 — ключ на указанный контакт в течение рабочего дня после оплаты; как выдаётся ключ при оплате картой — фраза есть, но спрятана, пока кнопка выключена (`BuyCardNow`) | есть и для карты: ключ — на странице заказа, как только банк подтвердил оплату; потерял адрес — письмо продавцу | показывать фразу о выдаче ключа картой и при выключенной кнопке; в п. 2 — что ключ цифровой и физической доставки нет; при включении карты поправить `BuyDescription` и `BuyFaqRenewWhen` (они только о переводе) |
  | 5 | Цены | есть: лендинг (`#price`, 24 000 и 120 000 ֏) и «Купить», числа — из ядра (`release::PRICE`, `PRO_PRICE`) | п. 5 без изменений | обязательного нет |
  | 6 | Контакты: телефон, почта, мессенджеры | есть в подвале каждой страницы: телефон (`tel:`), почта, Telegram, «Отзывы и предложения», продавец с ՀՎՀՀ и полным адресом; в условиях, п. 12, — город и почта, телефона нет | п. 12 — по-прежнему без телефона, хотя реестр обещал его с новой редакцией (выше, п. 5 списка 2026-11-23) | решить, добавлять ли телефон в п. 12 новой редакции |
  | 7 | Армянский обязателен; на других языках — те же сведения | есть: армянские страницы — в корне, у каждой есть ru и en; расхождений в ценах, контактах, сроках и пунктах нет (сверены построчно лендинг, «Купить», заказ, отзывы, условия, политика, страница бухгалтерам) | числа и разделы на трёх языках совпадают | менять нечего; мелочь — в русских условиях «ՀՎՀՀ», на сайте «ИНН (ՀՎՀՀ)» |
  | 8 | Логотипы платёжных систем | есть, но только на «Купить» трёх языков: ArCa, Visa, Mastercard (`crates/app/site/pay/`), на лендинге и в подвале — нет | не касается | если банк ждёт их на каждой странице — строкой в подвал |
  | 9 | Сайт окончательный, не тестовый | на виду: выключенная «Оплатить картой» и слова «Оплата картами ArCa, Visa и Mastercard заработает, когда банк проверит сайт» (`BuyCardSoon`, три языка); «бета-тест» в условиях, п. 4.5; «пока нет… добавим» в четырёх руководствах; в коде страницы заказа — спрятанное «тестовый ключ» | добавится абзац о «тестовом шлюзе» на «адресах проверки сайта» в п. 2; «бета-тест» в п. 4.5 остаётся; день редакции «04.12.2026» — черновой | слова кнопки нейтральнее, без «когда банк проверит сайт» (решение человека 2026-12-10 — кнопка выключена со словами — остаётся его); абзац о тестовом шлюзе — без слова «тест»; пример «участникам бета-теста» в п. 4.5 — убрать или заменить; «добавим позже» в руководствах — переформулировать |

  Решение человека 2026-12-15 по таблице: «да» всем предложениям (армянское
  «անձնական տվյալների մշակում» в названии политики — ՀՕ-49-Ն, ст. 3, ч. 1,
  п. 2, arlis 229131, сверено по тексту 2026-12-15); телефон в п. 12 —
  да; логотипы — в подвал сейчас, не дожидаясь просьбы банка. Что на сайте
  вне утверждённых текстов, вышло в 0.0.287: слова у выключенной кнопки
  без «когда банк проверит сайт», фраза о получении ключа картой и о том,
  что ключ цифровой, без доставки, — на виду и при выключенной кнопке,
  логотипы ArCa, Visa и Mastercard — в подвале каждой страницы,
  «добавим позже» в руководствах — нейтрально. Тексты условий и политики
  (название политики, п. 2 — оплата картой «когда она открыта на странице
  «Купить»; пока — переводом», ключ цифровой, абзац об адресах проверки без
  «тест», п. 4.5 без «бета-теста», п. 6 «Отмена заказа и возврат денег»,
  п. 12 с телефоном) и названия политики и п. 6 в ссылках сайта и программы —
  на сайте с 0.0.309 (2026-12-24). Решения человека
  2026-12-15 (ответы на вопросы отчёта 0.0.286–0.0.289): фраза п. 6 «так
  быстрее, чем оспаривать платёж через свой банк» — советом, без слов,
  которые запрещают или ограничивают спор через банк; «Пока не открыта»
  у выключенной кнопки — подходит; ссылка «Купить» на п. 6 с выходом
  редакций называет п. 6 его новым заголовком на трёх языках (`BuyRefund`:
  «Отмена заказа и возврат денег — условия лицензии, п. 6», «Պատվերի
  չեղարկում և գումարի վերադարձ՝ լիցենզիայի պայմաններ, կետ 6», «Order
  cancellation and refunds: license terms, section 6») — сделано в 0.0.309.

  **По живому сайту 2026-12-24 (0.0.309) выполнены все девять пунктов, на трёх
  языках** (сверка агента по отданным страницам — 36 страниц карты сайта, по
  двенадцать на язык; адреса — армянские, русские и английские — те же
  с `/ru/` и `/en/`):

  | № | Что требует банк | Где | Что там сейчас | Выполнено |
  |---|---|---|---|---|
  | 1 | Политика конфиденциальности | `/privacy/` | редакция от 24.12.2026, об оплате картой — п. 5; ссылка в подвале и меню каждой страницы | да |
  | 2 | Политика обработки персональных данных — банк называет её отдельно | `/privacy/` | в названии: «Политика конфиденциальности и обработки персональных данных», «…անձնական տվյալների մշակման քաղաքականություն», “…Personal Data Processing Policy” — в заголовке, подвале, меню и в программе | да |
  | 3 | Политика отмены и возврата | `/terms/#p6` | п. 6 «Отмена заказа и возврат денег»: до оплаты заказ отменяют, после — нет, два случая возврата, просьба — письмом; на «Купить» — ссылка этим же названием | да |
  | 4 | Условия продажи: как и когда покупатель получает ключ | `/buy/`, `/terms/#p2` | у «Оплатить картой» — «ключ цифровой… появится сразу», у перевода — «в течение одного рабочего дня»; п. 2 условий — оба способа | да |
  | 5 | Цены | `/#price`, `/buy/` | 24 000 и 120 000 ֏ | да |
  | 6 | Контакты: телефон, почта, мессенджеры | подвал каждой страницы, `/feedback/`, `/terms/`, п. 12 | телефон, почта, Telegram, адрес и ՀՎՀՀ продавца | да |
  | 7 | Армянский обязателен, на других языках — те же сведения | `/`, `/ru/`, `/en/` | армянские страницы — в корне; страниц, разделов и чисел на трёх языках поровну | да |
  | 8 | Логотипы платёжных систем | `/buy/` и подвал каждой страницы | ArCa, Visa, Mastercard | да |
  | 9 | Сайт окончательный, не тестовый | все страницы карты сайта | слов «бета», «тест», «скоро», «добавим» нет; «Оплатить картой» выключена словами «пока не открыта: ключ покупают переводом» | да; хватит ли выключенной кнопки, скажет банк |

  После выкладки 0.0.310 (2026-12-24) сверено заново: 36 страниц отвечают 200, 135
  внутренних ссылок и якорей целы, все девять пунктов на месте, а из страниц
  сайта изменились только три главные — остальное байт в байт как в 0.0.309.

  В архиве — прежних редакциях условий до 01.12.2026 включительно — слова
  «участникам бета-теста» (п. 4.5) остаются: они хранятся байт в байт. На них
  ведёт только список прежних редакций под условиями. Банку человек написал
  2026-12-24 (выше).
- **День выпуска 0.0.311** — после ответа банка, одним выпуском с новой редакцией
  политики (решение человека 2026-12-26). Оплата картой и учётная запись в этот день
  не открываются: это отдельное «да».
  1. **Присылает человек:** ответ банка целиком (голосовое — своими словами),
     замечания списком или «замечаний нет»; «да» на выпуск 0.0.311 вместе
     с политикой. День редакции агент ставит сам: это день отправки по Еревану.
  2. **Замечания банка** агент вносит в ветку `0.0.311` и в тот же черновик политики
     (`C:\dev\kvartik-legal-next\`), новые слова на трёх языках показывает
     человеку до выпуска. Просит банк поменять условия — порядок в `README.md` той
     папки, «Если вместе выходит новая редакция условий».
  3. **Сборка версии** — агент: `main` влить в ветку (без переписывания истории;
     пробное слияние 2026-12-26 — без споров); патч политики и день
     (`vstavit-den.mjs`); день выпуска — в `CHANGELOG.md` и `notes.json`, а о политике
     — строкой там же; `security.md` и `features/site.md`; номера строк реестра; Rust
     и зависимости (Правило 3). **И строка заморозки `> **Freeze` наверху TASKS.md
     снимается в этом же коммите** (с 2026-12-26, решение человека): пока она стоит,
     CI сайт всем не выкладывает (`process/release.md`, «Rule 8»).
  4. **Проверки** — агент: все десять, глазной прогон на 360 и 1280 на трёх языках,
     и политики тоже; файлы `/app` изменились — замер. Красное — выпуска нет.
  5. **Отправка** — агент: ветка в `main`, один push, и в его последнем коммите строки
     `> **Freeze` уже нет; коммит реестра с `[skip ci]` — только после зелёного CI, иначе
     GitHub пропустит и выкладку. CI — около 25 минут. Задание выкладки покраснело на
     шаге «Заморозки нет» — строку забыли: снять её и отправить снова. Выпуск отложили
     — вернуть строку сразу, с `[skip ci]`.
  6. **Живой сайт** — агент: `/app/notes.json` — 0.0.311; `/api/order` →
     `{"open":false}`; все страницы карты сайта — 200, ссылки целы; политика — с новым
     днём на трёх языках, прежняя — по `/privacy/2026-12-24/`, условия — от 24.12.2026;
     кнопка карты выключена со своими словами; строки «Это адрес проверки» на
     kvartik.com нет, а на предпросмотре она есть; «Войти» и страниц учётной записи
     нет; девять пунктов банка на месте; ближайший прогон курсов — зелёный.
  7. **Проверяет человек** — на своём телефоне: программа обновилась и показала «Что
     нового», политика открывается. Были замечания банка — написать ему, что
     исправлено.
  8. **После** — агент: реестр, папка политики (копия «на сайте», что патч
     применён). Ветку `0.0.311` удалить — по слову человека.
- **Если банк попросит работающую кнопку** (инструкция; сверено агентом
  2026-12-24 по коду 0.0.310, `tools/deploy/wrangler.toml`, `ci.yml`, docs
  Cloudflare Pages «Preview deployments» и «Bindings» и двумя запросами GET).
  Кода и выпуска не нужно: показать оплату на тестовом терминале может
  **предпросмотр** — та же сборка на своём адресе, со своей базой, тестовым
  шлюзом и тестовой кассой.
  1. **Какой адрес дать.** Постоянный адрес предпросмотра, который CI обновляет
     каждой выкладкой (ветка — `BRANCH` шага «Выкладка предпросмотра»
     в `.github/workflows/ci.yml`), страница `/buy/` (и `/ru/buy/`, `/en/buy/`).
     Он не тайна: виден в открытом репозитории — в `crates/app/tests/csp.rs`,
     `crates/core/src/ai/frame/tests.rs`, а имя ветки — в `ci.yml` (поправка
     человека 2026-12-24; прежде здесь стояло, что в репозитории его нет).
     Защищает его не секретность, а то, что оплата там тестовая, база своя,
     а поиск его не показывает. Послать его банку решает человек. Адрес вида
     `<хэш>.….pages.dev` не давать: он навсегда остаётся на своей сборке.
     kvartik.com дать нельзя: на своём домене функция принимает заказы только
     боевым шлюзом (`accepting`, `crates/app/public/root/_worker.js:291`).
  2. **Что включить — ничего.** Секреты `EPG_USER`, `EPG_PASSWORD` и `VCR_KEY`
     (тестовой кассы) стоят у предпросмотров с 2026-12-05, база своя, и 2026-12-24
     `GET /api/order` там отвечает `{"open":true}`, а на kvartik.com —
     `{"open":false}`. Перед тем как дать адрес, — открыть его и увидеть живую
     форму. Формы нет — секреты сняли: Workers & Pages → kvartik → Settings →
     Variables and Secrets → выбрать **Preview** → Add (тип Secret), и новая
     выкладка: секрет действует только со следующей.
  3. **Что увидит банк.** Весь сайт, каким он на kvartik.com, но на «Купить» —
     форма: ՀՎՀՀ, на кого чек, тариф, согласие; ՀՎՀՀ — любые восемь цифр, лучше
     выдуманные. «Оплатить картой» → подтверждение ՀՎՀՀ → страница тестового
     шлюза ArCa (`testepg.arca.am`) → тестовая карта банка и 3DS → назад, на
     страницу заказа: ключ и чек. Проверено вживую 2026-12-05 — 31 из 31.
     Предупредить словами: у ключа там написано «Это тестовый ключ…», а чек —
     «TEST RECEIPT — NOT FISCAL»: на kvartik.com этих слов покупатель не видит.
  4. **Что увидит посторонний, узнавший адрес.** То же самое: предпросмотр открыт
     всем (в поиск он не идёт — `X-Robots-Tag: noindex`). Он может завести
     тестовый заказ — не больше 5 в час на ՀՎՀՀ и 30 за 10 минут на всех, — но
     денег шлюз не спишет: он тестовый.
     Риск один — вписать настоящую карту на тестовой странице по ошибке: поэтому
     адрес — только специалисту банка, не в пост и не на сайт. До базы
     kvartik.com, настоящих ключей и чеков оттуда не добраться.
     **С 0.0.311 страница говорит это сама** (решение человека 2026-12-24):
     «Купить» и страница заказа предпросмотра начинаются строкой «Это адрес
     проверки: оплата здесь не настоящая. Настоящую карту не вписывайте», на
     трёх языках; форма и порядок оплаты прежние, а на kvartik.com строки нет
     (`features/deploy.md` ветки). Версия готова в ветке `0.0.311`, не
     выпущена, — **до её выпуска на адресе предпросмотра строки ещё нет**: он
     меняется с выкладкой. Попросит банк кнопку раньше — положить строку на его
     адрес, не трогая kvartik.com, можно pull request'ом из ветки с именем
     `ci-check` (по `ci.yml`: у pull request выкладывается только предпросмотр
     своей ветки, а шаги выкладки всем — `if: github.event_name == 'push'`;
     вживую не проверено). **Решение человека 2026-12-25:** так можно, но только
     если банк попросит кнопку и человек скажет отдельно; до того — не делать.
     **И прежние предпросмотры** (`<хэш>.….pages.dev`: их адреса — в сводках
     прогонов CI, а они открыты) остаются без строки навсегда (ревью безопасности
     0.0.311): не удаляем (решение человека 2026-12-25); принимают ли они ещё
     заказы, не проверено.
  5. **Что будет с ключом и чеком такого заказа.** Ключ подписан парой проб
     (`TEST_SEED`, `keySigner`): программа ему не верит. Чек — тестовой кассы VCR
     (`till`: тестовому шлюзу — только `sandbox`), в ՊԵԿ не уходит. Заказ лежит
     в базе предпросмотров; сверки по расписанию у неё нет, поэтому брошенный
     заказ там просто останется.
  6. **Как выключить.** Workers & Pages → kvartik → Settings → Variables and
     Secrets → **Preview** → у `EPG_USER` (хватит одного) — Delete, а потом новая
     выкладка CI («Re-run all jobs» последнего прогона в `main`): без неё прежний
     предпросмотр секрет помнит. Эта же выкладка заново кладёт ту же сборку
     и на kvartik.com, поэтому во время проверки банка без нужды не выключать.
     Закрыть сразу и без выкладки — Settings → General → **Enable access policy**:
     предпросмотры откроются только вошедшим в аккаунт Cloudflare — и банку тоже
     нет, и проверка выкладки `check.sh` в CI покраснеет, пока не снять.
  7. **Банк хочет кнопку именно на kvartik.com** — это уже код, и делать его без
     «да» человека нельзя. Объём — S: тестовый шлюз на своём домене — только
     по секретному слову в адресе, которое знает банк (`accepting` и `create`,
     скрипт `crates/app/site/landing.js`, форма — и без слова прежняя выключенная
     кнопка), тестовые секреты у выкладки всем и проверки: чужой без слова видит
     `{"open":false}`, тестовый заказ не даёт настоящего ключа и чека, сверка
     `kvartik-orders` его не считает чужим. Риск больше пользы: тестовые заказы
     ложатся в боевую базу, а дверь остаётся на живом сайте; предложение агента —
     сначала предпросмотр.
- Ответ Агентства защиты персональных данных 2026-11-24 (письмо
  24.1/62024-2026; спрашивали о сервере пробного периода, снятом в 0.0.162;
  разбор — в [docs/letters/README.md](../../docs/letters/README.md)) — для базы
  заказов и новой редакции политики: согласие кнопкой на сайте годится,
  если оно свободное и информированное (ՀՕ-49-Ն, 9(7)); DPA Cloudflare —
  письменное поручение 14(2), если в нём есть всё, что 14(2) перечисляет;
  США («организации») — и в новом списке Агентства (решение ԱՏՊԳ-001/26 от
  18.06.2026), разрешения на передачу не нужно; ՀՎՀՀ — публичные
  персональные данные, и ՀՎՀՀ ИП, присланный бухгалтером, не требует
  уведомлять ИП (18(4)); отзыв согласия — обработку прекратить и данные
  уничтожить за 10 рабочих дней, если иное не дают закон (налоговые
  документы — пять лет) или соглашение сторон (21(6)). В новой редакции
  политики «Для проверки» п. 2 и 3 (`docs/legal/privacy.ru.md:103`, `:152`)
  ссылаются на этот ответ и на ԱՏՊԳ-001/26 вместо ԱՏՊՊ-001/24 — в этой
  задаче, а не отдельной редакцией (решение человека 2026-11-24): текст на
  сайте верен по обоим решениям. Условия, п. 2, называют список без номера,
  и Telegram (ОАЭ) нет и в новом.
- Оплата картой (2026-11-08): человек спросит IDBank о V-POS — API
  и тестовый доступ, сообщает ли шлюз сайту о платеже, выписывает ли банк
  чек e-HDM, можно ли на тот же счёт ArCaLink. С ответами — решение
  о «варианте A»: функция на своём домене принимает оплату, а ключ продавец
  выпускает по-прежнему вручную — закрытый ключ на сервер не идёт. Новый
  способ оплаты ложится на страницу «Купить», новой редакции условий он не
  требует (условия, п. 5). Нужен ли при оплате картой чек ККМ — вопрос ՊԵԿ
  или бухгалтера, а не банка (задача 76).
- Сверено снаружи 2026-11-15 (разведка агента по публичным страницам, без
  банка; источники — в скобках):
  - V-POS IDBank — шлюз ArCa iPay, платформа BPC SmartVista EPG, REST
    `register.do` и `getOrderStatusExtended.do`; процессинг — ArCa
    (правила RL-0230-0001-01, п. 2(6)). Публичной документации у банка нет:
    страница V-POS (тарифы от 14.05.2026) обещает настройку его
    специалистами «after signing the contract». Руководство «EPG Merchant
    Manual» и тестовые логин и пароль даёт банк (сторонние модули
    omnipay-idbank 1.1.2 и HK Digital 1.0.8; у Armeconombank — тест от ArCa,
    боевые данные после письменного подтверждения, aeb.am/en/vpos).
    Тестовый адрес в модулях — `ipaytest.arca.am:8445`, боевой у одних
    `ipay.arca.am`, у других `ipayproxy.idp.am` (владелец домена скрыт):
    пароль API — только на адрес, который банк назовёт письменно (тестовый
    назвал 2026-11-30 — `testepg.arca.am`, порт 443, выше).
  - Сообщить сайту о платеже платформа умеет: уведомление с подписью
    HMAC-SHA256, повтор каждые 30 с, только порт 443 (документация BPC,
    dev.bpcbt.com, без даты), — но включает его поддержка у каждого
    магазина, и включено ли оно у ArCa и IDBank, неизвестно. Модули для
    IDBank им не пользуются: оплату подтверждает сервер сам —
    `getOrderStatusExtended.do`, `orderStatus = 2`, сумма, валюта и номер
    заказа, — при возврате покупателя и сверкой зависших заказов.
    Возврат покупателя на `returnUrl` BPC называет «not completely
    reliable».
  - Фискального чека по V-POS IDBank не обещает нигде (страницы на трёх
    языках, правила, тарифы): «ՀԴՄ ՊՈՍ» (п. 2(8)) — касса, а «electronic
    receipts» п. 42(4) — квитанции операции, которые магазин хранит год.
    У ՊԵԿ есть открытый API электронной ККМ — «Էլեկտրոնային ՀԴՄ»
    (руководство 04/2026, src.am, раздел «ՀԴՄ»): взаимный TLS по
    сертификату, выданному по заявлению u6, режим 3 — налог с оборота,
    у позиции — код классификатора 875-Ն. В его таблице ошибок — 403
    `UNAUTHORIZED_CONNECTION` при IP, не совпавшем с записанным, а
    постоянного исходящего IP у функций Cloudflare на бесплатном тарифе
    нет (только Enterprise): если привязка по IP жива, чек с Cloudflare
    не выписать. Нужен ли чек при оплате картой — по-прежнему задача 76.
  - ArCaLink IDBank даёт и ԱՁ, на счёте в IDBank (правила, п. 1, 2(11),
    12; тарифы 202-L), терминалов может быть несколько (п. 10).
  - Новое в правилах банка: V-POS в валюте — только для карт иностранных
    банков и покупок вне Армении (п. 17, 42(5), 42(7)); магазин каждый
    день проверяет подозрительные операции (42(21)); отмена — письмом на
    ATM.Merchant@idbank.am, в 72 часа — деньги покупателю за рабочий день,
    позже — до 10 (п. 43).
  - Что знает только банк: какой боевой адрес и чей `idp.am`; включат ли
    уведомления и с какой подписью; возвраты через API (`refund.do`,
    п. 59) или письмом; можно ли ArCaLink и V-POS на одном драмовом счёте.
    Тест до договора банк даёт (ответ 2026-11-23, выше); ArCaLink на том
    же счёте можно, возврат через API — после нескольких настоящих платежей,
    об уведомлениях — в описании API (ответ 2026-11-26, выше).
- Idram — отдельной задачей 142 (решение человека 2026-12-02): подключить
  после карты, через того же специалиста банка (решения человека
  2026-11-06 и 2026-11-23).
- Помесячный тариф — задача 144 (решение человека 2026-12-03): на старте
  оплаты картой — только годовой.
- «Pro» больше чем на 10 ИП, до 100 (решение человека 2026-11-23: сначала
  спросил о 50, тем же днём — 100): формат ключа это уже умеет — число мест
  в ключе версии 2 (`license::Key::seats`, `u8`), `kvartik-keygen --seats`
  выпускает от 1 до 100, у ключей версии 1 мест 30, — а условия берут число
  мест со страницы «Купить» (п. 5), и новой редакции оно не требует.
  Продавать — по цене за ИП (решение человека 2026-11-23, вариант А
  агента): 12 000 ֏ в год, 1 200 ֏ в месяц, число ИП покупатель выбирает
  от 10 до 100. Места двух ключей не складываются: ИП на месте N открывает
  ключ, у которого мест больше N (`license::seat`), — поэтому «добавить
  места» — новый ключ на всё число, а доплата за остаток срока — сначала
  вручную, письмом (предложение агента 2026-11-23); заказом на сервере —
  задача 145, а пока — ArCaLink (решение человека 2026-12-03).
- Сто мест в предел программы больше не упираются (0.0.216): ИП в программе
  — до 300 (`model::office::MAX_IPS`, считая убранных: они не стираются), а
  мест у ключа «Pro» — до 100 (`license::MAX_SEATS`, свой предел
  `kvartik-keygen --seats`); прежняя версия о конторе больше 100 ИП —
  `.claude/rules/features/storage.md`, «Несколько ИП». Ключи на 100 мест уже
  выдаются — бухгалтерам беты, на год бесплатно (задача 33, решение человека
  2026-11-28), — поэтому замеры Правила 1 на конторе в 100 ИП ждут не
  продажи до 100, а бухгалтера беты больше чем с ~30 ИП: экран конторы
  (`tax::summary` читает каждую базу), копия всех ИП (цель — 2 с) и её
  память: копия больше `MAX_FILE_BYTES` (128 МБ) с 0.0.181 делится на части
  (задача 117), а с 0.0.213 собирается по базе за раз
  (`store::backup::make_all`, задача 122): в памяти — записи одной базы
  и одна часть, а не все базы. Замер на конторе в 100 ИП —
  `tools/browser/memory.mjs` (skill `browser-run`). На телефоне (задача 122,
  закрыта 2026-11-27 с оговоркой) копии ~128 и ~255 МБ прошли на iPhone
  с 12 ГБ и на Android, а копия всех ИП, iPhone с 8 ГБ и меньше и копия
  ~380 МБ не проверены (`docs/measurements.md`): копия конторы в 100 ИП —
  копия всех ИП, и она может быть больше.
- Что предложить бухгалтеру беты через год, когда кончится ключ «Pro» на
  100 ИП, — решение человека (Правило 9: цены): по цене «Pro» за ИП
  (12 000 ֏, выше) 100 ИП стоят 1 200 000 ֏ в год.
- Выдача без рук — вместе с оплатой картой, в этой задаче (решение
  человека 2026-11-23; вариант A «оплата на сервере, ключ вручную» снят
  тем же днём). Ей нужен ключ подписи на сервере — против «закрытый ключ
  вне сборки, всегда» (CLAUDE.md, слои «Лицензия» и «Сервер», Правило 13):
  правило меняется по этому решению. Ключ — отдельный ключ сервера
  (решение человека 2026-11-23, по предложению агента): приложение
  принимает и его открытый ключ,
  а главный остаётся вне сети; утечёт ключ сервера — новая версия его
  убирает, и перевыпустить нужно только ключи, выданные сервером (список —
  в базе заказов), а не все. Цена: прежние версии ключ сервера не примут,
  пока не обновятся. Ключ сервера кладёт в Cloudflare сам человек (агент
  закрытого ключа не трогает, Правило 9). С выдачей без рук меняются
  и условия, п. 2 (согласие — на сайте, ключ — сразу после оплаты,
  расчётный документ — позже): новая редакция — решение человека.
  Карта без рук — ещё и риск оплаты украденной картой: ключ не отозвать,
  а оспаривают 540 дней (риски ниже).
- Перевод на счёт со страницы «Купить» — убрать, когда заработает оплата
  картой (решение человека 2026-11-25): на странице — карта, ключ — сразу,
  а у «Pro» ещё строка о переводе по счёту на оплату по письму (ниже);
  до запуска продают переводом, как сейчас. Уходят шаг «Переведите…»
  с реквизитами (`crates/sw/src/landing.rs:2434`–`2440`, `:2493`–`2508`, `:2548`–`2558`),
  коробка «Перевод на счёт ИП» рядом с оплатой картой (`:2473`–`2484`, задача 173:
  `BuyTransferTitle`, `BuyTransferWorks`, `BuyKey`, `BuyKeyByMail`) и его строки
  (`Key::BuyStepPay`, `BuyBank`, `BuyBankNote`, `BuyHolder`,
  `BuyHolderNote`, `BuyAccount`, `BuyAmount`, `BuyAmountPlan`,
  `BuyPurpose`, `BuyPurposeValue`), «оплата переводом» в `BuyDescription`
  (описание страницы), шаг письма с согласием (`:2429`, `BuyStepWrite`,
  `BuyMailBody`: согласие — на сайте, п. 2 новой редакции), ответ
  «Вопросов» `BuyFaqRenewWhen` («ключ — в течение рабочего дня»)
  и `release::ACCOUNT`, `BANK`, `HOLDER` с тестом контрольной цифры
  (`crates/core/src/release.rs:334`–`348`, `:760`). Условия, п. 5,
  способов не перечисляют («названы на той же странице»), поэтому уход
  перевода своей редакции не требует, а п. 2 и 3 (письмо, ключ в течение
  рабочего дня) меняет та же новая редакция, что нужна выдаче без рук.
  Обещание «Покупка ключа» (`.claude/rules/features/site.md`) —
  переписать в той же задаче; адрес `/buy/` — тот же, на него ведут
  прежние версии программы.
- Без перевода остаются без способа оплаты, — решить до запуска:
  - доплата за места «Pro» (выше: «сначала вручную, письмом»): картой —
    ArCaLink на сумму, посчитанную вручную (на том же счёте банк его даёт,
    2026-11-26), или заказом на сервере с суммой, которую
    считает он тем же счётом, что `--renew`. Решено: заказ на сервере,
    а пока его нет — ArCaLink (предложение агента, принятое человеком
    2026-11-25); заказ на сервере — задача 145, вне задачи 90 (решение
    человека 2026-12-03);
  - организации, покупающие «Pro», обычно платят со своего счёта по счёту
    на оплату, а не картой: без перевода им остаётся корпоративная карта.
    Решено (предложение агента, принятое человеком 2026-11-25): «Pro» — картой
    или переводом по счёту на оплату по просьбе письмом, ключ — вручную
    в течение рабочего дня после поступления денег; «Стандарт» — только
    картой. Граница — по тарифу, а не по виду покупателя: её видно на
    странице, и проверять, организация ли покупатель, не нужно. Почему:
    крупные суммы — только в «Pro» (100 мест — 1 200 000 ֏: лимит
    корпоративной карты и комиссия 1,2–2,9 %, 14 400–34 800 ֏), перевод не
    оспаривают 540 дней, а таких заказов мало, и ручная выдача их
    выдержит. На странице — одна строка у «Pro», без реквизитов: они —
    в счёте на оплату. Строка нужна: условия, п. 5, говорят, что способы
    оплаты «названы на той же странице», и способ только по письму
    разошёлся бы с ними. Тогда новая редакция, п. 2, описывает оба пути.
- Сервер — функция Pages `crates/app/public/root/_worker.js` (с 0.0.152,
  задача 106; с задачи 113 она только отдаёт wasm программы, а баз D1 у
  проекта нет — `tools/deploy/wrangler.toml`): заказам нужны новая база D1
  и путь `/api/*` в `_routes.json`, тариф — Workers Free. Заказ и его проверка (`register.do`,
  `getOrderStatusExtended.do`) — функцией, а сверка зависших заказов по
  расписанию — отдельным Worker'ом с cron на той же базе: у функций Pages
  cron нет (docs Cloudflare, «Migrate from Pages to Workers», 2026-11-12).
  Тестовый шлюз — на порту 443 (письмо банка 2026-11-30, выше): свой порт
  в `fetch` не нужен. Пойдут через сервер деньги — Workers Paid,
  от 5 $ в месяц: на Free после 100 000 запросов в день API до полуночи UTC
  отвечает ошибкой. Чек e-HDM с Cloudflare напрямую — нет: постоянного
  исходящего IP у него нет (выше); через VCR — ниже.
- Чек за оплату картой — через VCR (решение человека 2026-11-30). Банк
  его не выписывает, продавец выписывает сам, своей электронной ККМ
  (специалист банка, 2026-11-26: «вы обратитесь в ՊԵԿ»); что чек нужен —
  ответ человека 2026-11-17, правовая сторона — письмо ՊԵԿ (задача 82).
  Своего окна, где чек выписывают руками, у ՊԵԿ нет: электронная ККМ — это
  только API для программ (руководство «Էլեկտրոնային ՀԴՄ գրանցելու և վեբ
  ծառայությանը ինտեգրվելու օգտվողի ձեռնարկ», 04/2026, src.am, прочитано
  2026-11-26): ККМ регистрируют заявлением u6 в системе отчётов ՊԵԿ
  с файлом запроса сертификата (CSR), кассу связывает с ՊԵԿ сертификат
  (взаимный TLS, `ecrm.taxservice.am`), а ответ 403
  `UNAUTHORIZED_CONNECTION` приходит, когда IP, записанный у ККМ, не
  совпал с IP соединения (раздел 13) — привязка по IP жива. Поэтому чек
  выписывает программа посредника: сертификат и связь с ՊԵԿ — у неё,
  а сервер сайта зовёт её API.
  - Посредник — VCR (vcr.am, «Blob Solutions» ՍՊԸ, ՀՎՀՀ 02906081) вместо
    PayX+ (решение человека 2026-11-30): бесплатно — ни разовой, ни
    помесячной платы, ни платы за чек (оферта, п. 3.1); есть тестовая
    касса, а у PayX тестовой среды нет — первый чек был бы настоящим; ИП —
    пользователь сервиса (оферта, п. 2.2). Бумажного договора нет: оферту
    принимают, заводя учётную запись, а версию, день и время принятия VCR
    записывает (оферта, п. 4.1–4.2; «Submit cash register instruction»).
    Новый адрес наружу для сервера — API VCR `https://vcr.am/api/v1/…`:
    разрешён человеком 2026-11-30 (Правило 13); разрешение на
    `store.payx.am` снято тем же днём.
  - Решение «Բ» от 2026-11-30 в силе и для VCR: почту и телефон
    покупателя посреднику не передаём, а чек покупатель получает ссылкой
    на странице после оплаты (риски ниже).
  - Запасной путь — прямой API ՊԵԿ (`ecrm.taxservice.am`): сертификат
    и своя машина с постоянным IP. Сейчас не строим (решение человека
    2026-11-30), но выдача чека на сервере — один trait: выдать чек,
    возврат, PDF (у VCR — ссылка на страницу чека); VCR — его первая
    реализация, и переход на ՊԵԿ — замена одной реализации.
  - PayX+ (ehdm.am, «ՓԵՅԻԿՍ+» ՍՊԸ) рассматривали 2026-11-26–30: API чека
    за 60 000 ֏ разово (регистрация ККМ и подключение API) и 3 000 ֏
    в месяц, тестовой среды нет. Заменён VCR 2026-11-30 (решение
    человека): договор не подписан, денег не платили, отменять нечего —
    им не пишем. Вопросы, ответ 2026-11-28 и итог — в
    [docs/letters/README.md](../../docs/letters/README.md), «PayX+».
- VCR по первоисточникам (сверено агентом 2026-11-30, документы — снова
  2026-12-27): оферта — версия 2.2 от 12.12.2026 (`vcr.am/en/legal/terms`; 2.1 — от
  того же дня, до них — 2.0 от 20.04.2026); политика конфиденциальности —
  2.2 от 26.11.2026 (`/en/legal/privacy`); DPA — 1.1 от 12.12.2026, до него — 1.0 от
  20.04.2026 (`/en/legal/dpa`); что в них изменилось — п. 12 ниже;
  субобработчики — 1.1 от 19.09.2026 (`/en/legal/sub-processors`);
  «How VCR protects your data» (VCR сверил её 20.11.2026,
  `/en/p/security/site`); документация API (`/en/p/docs/v1`) и OpenAPI 3.1
  `https://vcr.am/api/v1/openapi.json`. В OpenAPI один сервер —
  `https://vcr.am`, отдельного тестового адреса нет: тестовая касса
  («Sandbox cash register») работает на том же адресе и теми же методами,
  а её чеки помечены TEST и в ՊԵԿ не уходят (документация, «Start without
  tax credentials»); боевая касса или тестовая — отвечает
  `GET /api/v1/whoami` (`mode`).
  1. Вход — ключ кассы в заголовке `X-API-Key`. Ключ принадлежит одной
     кассе (ключ боевой кассы, пока ՊԵԿ её не активировал, отвечает 403),
     показывается один раз, у VCR хранится хэшем, и у каждого ключа свой
     срок — от 3 до 60 месяцев, по умолчанию 12; действующих ключей у кассы
     может быть несколько (письмо VCR 2026-12-01; риски ниже). В кабинет
     VCR входят одноразовым кодом на почту, без пароля.
  2. Постоянный IP с нашей стороны, по документации, не нужен: вход —
     только ключом, ни списка IP, ни сертификата клиента в документации
     и OpenAPI нет; VCR подтвердил письмом 2026-12-01: адреса клиентов API
     не ограничивает, Workers без постоянного IP подходят. Сертификат
     кассы хранит VCR (Cloudflare R2, ЕС) и ходит в ՊԵԿ взаимным TLS через
     свой шлюз во Франкфурте (Fly.io). Поля «5.2 IP հասցե» в форме 101
     больше нет — так пишет VCR («Submit cash register instruction»);
     электронная ККМ в текущей форме — раздел 6, а не 5 (шаг 3 ниже;
     человек, 2026-12-06).
  3. Шаги человека до запуска. У VCR — войти (это принятие оферты),
     завести ИП по ՀՎՀՀ (оба сделаны 2026-11-30, вместе с тестовой
     кассой) и боевую кассу: VCR даёт адрес сайта, название
     приложения и файл `vcr.csr`. В file-online.taxservice.am — отчёт
     «101. Դիմում՝ ՀԴՄ գրանցելու մասին» (код u6), раздел 6
     «Էլեկտրոնային ՀԴՄ-ի տվյալներ» (не 5: в текущей форме 5 — «i-Մարկ»;
     человек, 2026-12-06): 6.1 — «Նոր», 6.2 — адрес сайта, 6.3 — название
     приложения, адрес 6.4–6.8 форма подставляет из данных ИП в ՊԵԿ,
     6.10 — телефон, в «Սերտիֆիկատի ստորագրման հարցում» — `vcr.csr`
     («Կցել» → «Բեռնել»; файла форма не показывает, но «Գրանցել» проходит
     без ошибки), «Գրանցել», подписать eID, mID или CoSign, «Հանձնել
     ՊԵԿ»; после подтверждения ՊԵԿ — файл `.crt` (вида
     `12345678_12345678.crt`). Путь к нему — по руководству VCR
     (vcr.am/en/p/submit-cash-register, шаги 14–18; человек, 2026-12-09):
     «Անձնական գրասենյակ» → «ՀԴՄ ներ» → вкладка «ՀԴՄ-ների ցանկ» →
     «Գտնել» → таблица вправо до конца → кнопка скачивания `.crt` (не PDF
     подписанного заявления); руководство ՊԵԿ (04/2026) называет её
     «Ներբեռնել սերտիֆիկատ» на странице «ՀԴՄ-ների ցանկ» в ՀՆԷՀ. Кассу у VCR
     заново не создавать (решение человека 2026-12-09, по письму VCR: касса
     «Kvartik» с ՊԵԿ не связана, ключ и CSR у неё есть, а у новой кассы —
     новый ключ, и сертификат, выданный по прежнему CSR, к ней не подойдёт).
     **Сделано 2026-12-09 — боевая касса VCR «Kvartik» подключена к ՊԵԿ
     и активирована** (человек, сообщение 2026-12-10):
     - Почему не было страницы «ՀԴՄ ներ» (2026-12-06 и утром 2026-12-09):
       пользователь file-online, под которым человек подаёт отчёты, — не
       основной логин ИП, а пользователь из «Լիազորի գրասենյակ», и на
       вкладке прав «Էջեր» у него не было страницы «ՀԴՄ-ներ» (P07); так же
       ответила 2026-12-09 поддержка VCR. Исправлено: основной логин →
       «Լիազորի գրասենյակ» → пользователь → «Լիազորություններ» → «Էջեր» →
       «ՀԴՄ-ներ»: «Դիտել», «Խմբագրել», «Ջնջել» → «Պահպանել»; потом выйти
       и войти снова — права применяются при входе.
     - Путь к сертификату подтверждён: «Անձնական գրասենյակ» → «ՀԴՄ ներ» →
       «Գտնել» → в строке кассы, в конце, кнопка «Ներբեռնել սերտիֆիկատը».
       Касса в ՊԵԿ — «Ընթացիկ», зарегистрирована 06.12.2026; сертификат
       выдан ՊԵԿ 06.12.2026, действует до 03.12.2036.
     - Файл сертификата — в папке писем человека, как `vcr.csr`; в
       репозитории нет ни файла, ни номера кассы.
     - 2026-12-09 17:57 сертификат загружен в VCR: касса подключена, номер
       кассы (CRN) выдан; активирована с режимом налога с оборота
       («Շրջանառության հարկ», `turnover_tax` — режим печатается в каждом
       чеке), статус «Միացված է և ակտիվացված».
     - **Ещё не сделано:** отделы (Departments) — после ответа ՊԵԿ
       Կ/58834-2026 о коде позиции в чеке (до 21.12); ключ API боевой
       кассы — только к запуску, в секреты сервера (решение человека
       2026-12-06).

     Полуавтоматический режим VCR просит логин и пароль кабинета ՊԵԿ
     (хранит их, если отметить) — не используем: заявление подаёт человек
     своей подписью (решение человека 2026-11-30, по предложению агента).
     Сделано человеком 2026-12-06 — регистрирует сейчас, не дожидаясь
     этапа 3 (ниже): у VCR — боевая касса «Kvartik» (Trading platform
     name — Kvartik, Website — https://kvartik.com), CRN пока нет; путь
     «I'll do it myself» → «I will» — ручной: логин кабинета ՊԵԿ VCR не
     получал (решение 2026-11-30); `vcr.csr` — в папке писем человека, не
     в репозитории. В file-online заявление 101 (u6), заполненное, как
     выше, человек подписал и подал 2026-12-06: ночью подпись mID не
     прошла («Signing failure» в Desktop Signer, сбой сервиса mID), после
     сбоя — прошла; в «Հանձնված հաշվետվություններ» — строка 101 от
     06.12.2026, статус «Վավեր», «Ընթացիկ: Այո». Сертификат ՊԵԿ выдал
     в тот же день, 06.12.2026, а скачать его не давали права пользователя
     кабинета (выше); загружен в VCR и касса активирована 2026-12-09 — выше.
     Остались отделы (Departments) — после ответа Կ/58834-2026 (пришёл
     2026-12-21, код позиции — 58.29, решение человека 2026-12-21; отделы
     заводит человек) — и ключ API боевой кассы — не выпускать до запуска.
  4. Второй чек — заголовок `Idempotency-Key` (до 128 знаков): UUID на
     каждую задуманную фискальную операцию, записанный в заказ до первого
     вызова и тот же при каждом повторе. Повтор отдаёт первый ответ
     с заголовком `Idempotent-Replay: true`, ключ помнится 30 дней, тот же
     ключ с другим телом — 422, пока первый запрос идёт — 409. Без
     заголовка защиты нет: второй POST — второй настоящий чек, а обратно —
     только чеком возврата. 502 (ՊԵԿ не ответил) и отказ ՊԵԿ (409) несут
     `pending`: документ сохранён, `mayResubmit` говорит, можно ли слать
     снова, а исход — опросом `statusUrl` (`GET /api/v1/sales/{id}`,
     `srcStatus`: `accepted`, `pending`, `rejected`, `needs_decision`).
     Позднее досылание («late fiscalization») у новой организации
     выключено — настройка на всю организацию, на её главной в кабинете
     VCR (письмо VCR 2026-12-01), — и сервер строится под выключенное:
     сам VCR чек не повторяет, а неотправленный сразу `needs_decision`
     (с включённым VCR досылал бы сам до 24 часов). Порядок (то же письмо
     и OpenAPI, сверено агентом 2026-12-02; [docs/letters/README.md](../../docs/letters/README.md),
     «VCR»): ответа сервер не увидел (таймаут, обрыв) — повтор POST
     с тем же `Idempotency-Key`, и придёт сохранённый ответ; 502
     с `mayResubmit: true` (ՊԵԿ точно ничего не зарегистрировал) —
     отправить продажу заново с новым ключом, записанным в заказ до вызова:
     за старым запомнен тот же 502; `mayResubmit: false` — не повторять,
     а опрашивать `statusUrl`, иначе два чека на одну оплату; 409-отказ
     ՊԵԿ — чинить причину, а не повторять; 500 — тот же ключ до 6 минут
     отвечает 409, а что `pending` нет, ничего не доказывает: сверить
     список продаж до новой отправки. `pending` опрашивать раз в несколько
     секунд, а не в цикле (просьба VCR).
  5. Позиция чека — `offer`: `type` `service`, `classifierCode` (4–5
     знаков; у услуги — код вида деятельности: в списке VCR есть «58.29 —
     Other software publishing services»), единица `unit` из списка VCR,
     название до 50 знаков (армянское обязательно, русское и английское —
     переводом или транслитерацией) и свой `externalId`; цена и количество —
     строкой или числом, в драмах. Налог с оборота — режим отдела кассы
     (`taxRegime`: `vat`, `vat_exempt`, `turnover_tax`,
     `micro_enterprise`), а не позиции. Код — по ответу ՊԵԿ (ниже).
  6. Покупатель — поле обязательное: `{"type": "individual"}` (почта,
     телефон и `receipt` — по желанию) или `{"type": "business_entity",
     "tin": "<8 цифр>"}`. Нужен ли в чеке ՀՎՀՀ покупателя-ИП или
     организации — спрошено у ՊԵԿ 2026-11-29 (ниже); решение 1976-Ն,
     приложение 7, п. 2(3), требует ՀՎՀՀ покупателя в электронном чеке,
     выданном организации, ИП или нотариусу (их представителю): «էլեկտրոնային
     կտրոնը կազմակերպության ներկայացուցչին, անհատ ձեռնարկատիրոջը … տրամադրելու
     դեպքում՝ նաև … հարկ վճարողի հաշվառման համարը (ՀՎՀՀ)» (arlis 230626,
     сверено 2026-11-30); как это применить к покупателю ключа — по ответу
     ՊԵԿ.
  7. Возврат — `POST /api/v1/sales/refund` по `saleId`: весь чек — без
     `items` и `refundAmounts`, часть — с обоими; причина — по желанию, из
     списка; у чека возврата своя ссылка, а фискального номера нет. Аванс —
     `POST /api/v1/prepayments`, потом продажа с `amount.prepayment`,
     возврат аванса — `POST /api/v1/prepayments/refund`. Ключ выдаётся
     сразу после оплаты — значит, чек продажи, а не аванса (прочтение
     агента: чек аванса — за деньги до поставки; по словам VCR — решение
     1976-Ն, приложение 5, п. 12–14).
  8. PDF — метода нет. Ответ продажи несёт `receiptUrl`
     (`https://vcr.am/r/<номер>/<секрет>`) — публичную страницу чека «safe
     to email, print as a QR or put on an order-confirmation page», без
     доступа к кабинету, на языке читателя: она и есть ссылка на странице
     после оплаты. PDF VCR шлёт письмом (оферта, п. 2.1; главная — «PDF
     receipts»), а письмо при «Բ» не зовём. Данные операций VCR хранит не
     меньше 5 лет с конца налогового периода (политика, п. 6). Письмо VCR
     2026-12-01 ([docs/letters/README.md](../../docs/letters/README.md), «VCR»):
     срока у `receiptUrl` нет — работает, пока хранится чек; PDF — по той же
     ссылке с `/pdf`, файлом — `/pdf/download`, без ключа API и без письма
     покупателю. Но `receiptUrl` пустое, пока ՊԵԿ не принял чек
     (`srcStatus` = `accepted`): страница после оплаты ждёт ссылку —
     ключ показывает сразу, а ссылку на чек — когда та появится.
  9. Лимитов на `POST /api/v1/sales` и `GET /api/v1/sales/{id}` нет, 429
     они не отвечают (письмо VCR 2026-12-01; в OpenAPI 429 — только
     у `connect/requests` и `support/reports`).
     Пределы полей: название позиции — 50 знаков, комментарий — 500,
     страница списка продаж — до 100 строк.
  10. Уведомлений (webhook) нет — в OpenAPI `"webhooks": {}`; исход чека —
      ответом на запрос или опросом `GET /api/v1/sales/{id}`.
  11. Данные — в ЕС, во Франкфурте: приложение — Vercel (fra1), база —
      Neon (eu-central-1), шлюз к ՊԵԿ — Fly.io (fra), сертификаты —
      Cloudflare R2 (ЕС). Субобработчики — Vercel, Neon, AWS SES (письма,
      us-east-1), Cloudflare, Fly.io, Google, Sentry, PostHog — компании
      США, а США — в списке Агентства («организации», ԱՏՊԳ-001/26).
      Поручение на обработку (ՀՕ-49-Ն, 14(2)) — DPA: продавец — контролёр
      («մշակող» по ՀՕ-49-Ն), VCR — обработчик («լիազորված անձ»); действует
      само с принятием оферты, подписанный PDF — по письму с темой «DPA
      counter-signature request» (п. 17). В нём — цель (п. 3.2), виды
      данных (3.3), круг субъектов (3.4), указания (4), меры защиты (6),
      субобработчики (7), утечка — сообщить в 72 часа (9), удаление
      в конце (13): всё, что 14(2) перечисляет по ответу Агентства
      24.1/62024-2026, — прочтение агента. Человек DPA принял 2026-11-30:
      при «Բ» к VCR уходят только тип покупателя и, когда нужен, ՀՎՀՀ.
  12. **What changed with offer 2.2 and DPA 1.1** (read by the agent on 2026-12-27 on the open pages of vcr.am; the English
      text prevails). The owner accepted the new offer in the window at sign-in, not later than 2026-12-26; the number in the
      window was not written down, on the site 2.2 stood that day, and DPA 1.1 is its part (7.4).
      - **The free plan** will not be abolished (3.2.2), but may have limits: they are counted by ՀՎՀՀ over all accounts
        (3.2.2.1), a change is announced 30 days ahead by e-mail and in the cabinet (3.2.3), money is taken only after a paid plan
        is chosen (3.2.4). Near a limit VCR warns; at the limit it «may decline Transactions» until the next period (3.2.7) —
        sales and refunds alike (2.3).
      - **No limits are published**: 37 open pages were read, among them the home page in three languages, the guides, the API
        documentation and the OpenAPI. The home page says «Right now VCR is free for everyone», paid plans may come «for large
        volumes or extra features». What the API answers at a limit is not written anywhere: a question to VCR (KV-90t).
      - **What our server would do then** (`receiptStep`, `till`, `tellSeller`; code of 0.0.310). The key does not depend on the
        receipt: the buyer gets it. With 400, 402, 422, 429, 503 or 409 with `pending` the receipt is `stuck` at once and is not
        sent again; the seller gets the letter «чек не выписан» with VCR's words at the same sweep, every five minutes, and
        sends the receipt again by hand when the limit is lifted, one order at a time. With 401 or 403 the letter is «касса VCR не
        выписывает чеки»; when only the sale is refused and `whoami` answers, the ten attempts are spent in 10–50 minutes (one
        a minute while the order page is open, one a sweep when it is not), then `stuck`. With 409 without `pending` the server looks through the list of sales first and tries again,
        up to ten times.
      - **A new version** binds only after it is accepted at sign-in (4.1, 14.1); not accepted in 60 days after publication — VCR
        may end the agreement with 30 days' notice. The seller seldom needs the cabinet, so there is a reminder: KV-184.
      - **Keys and cashiers** (5.2.3, 5.2.5): everything done with our API key, account or cashier counts as done by us, until we
        tell VCR and revoke the key. A key leaked — both at once: revoke it and write to support. We also compensate VCR's
        losses from a breach (6.5).
      - **The test till** (5.2.7) is for tests only: its receipts are not given to buyers, and VCR may limit it or delete its data
        any day. Load and security tests of VCR — only with its written consent (5.3.3): our checks use a stand-in till.
      - VCR promises «reasonable efforts» instead of work around the clock (5.1.1) and is not liable for ՊԵԿ being unavailable
        (11.4); after an error the state of the sale is looked up before it is sent again (11.5) — the server does so. A
        breaking change of the API is announced 30 days ahead (3.4), the end of the service 90 days (3.5); for 30 days after
        the agreement ends receipts can be downloaded, later — on a written request (13.8).
      - **Terms of the DPA** are the same: a breach is reported within 72 hours (9.1), a new sub-processor 14 days ahead (7.1),
        a material change 30 days ahead (16). New: a visit for an audit once a year, on 30 days' notice (12.2), and a material
        change binds only when accepted (16).
      - **Through whom the buyer's ՀՎՀՀ goes**: Vercel (the application), Neon (the database), Fly.io (the gateway to ՊԵԿ) — servers
        in Frankfurt, Germany, companies of the USA. The rest of the list does not get the number of a sale; the mail service
        (AWS SES, USA) would, with the buyer's e-mail, if VCR sent the receipt by letter: we do not ask for it.
- Боевую кассу регистрировать в ՊԵԿ сейчас, не дожидаясь этапа 3
  (решение человека 2026-12-06; прежде — предложение агента «на этапе 3»):
  kvartik.com уже продаёт ключи переводом, и адрес сайта для заявления
  101 годится; тестовой кассе ни заявления, ни сертификата не нужно.
  ККМ регистрирует в ՊԵԿ человек своей подписью; ключ API боевой кассы —
  не выпускать до запуска (решение человека 2026-12-06). Ход — выше,
  «Чек за оплату картой», шаги человека.
- Как и когда чек доходит до покупателя (разведка `law-researcher`, цитаты
  сверены агентом по тексту arlis 2026-11-30). Способа и срока для заказов
  на сайте закон не называет: применяющие ККМ при расчёте картой «պարտավոր
  են … տրամադրել հսկիչ դրամարկղային մեքենայի կտրոն» (НК 381(3), редакция
  arlis 230455, действует с 01.09.2026); электронный чек при сделках через
  сайт «կարող են … տրամադրել» — без способа и срока (решение 1976-Ն,
  приложение 7, п. 1, arlis 230626); кассир выдаёт чек при получении денег,
  а по заказам чек можно сгенерировать заранее (приложение 3, п. 3(2);
  НК 56(8.1)). В чеке — адрес сайта (приложение 7, п. 2(4)), его же
  пишут в заявлении о регистрации (приложение 6, п. 2(3)). Ссылка на чек
  на странице сразу после подтверждённой оплаты (решение «Բ») этим текстам
  не противоречит — прочтение агента; при двусмысленности решает человек
  с бухгалтером.
- Код в чеке ՀԴՄ (`adgCode` позиции) и ՀՎՀՀ покупателя — спрошены у ՊԵԿ
  2026-11-29 (решение человека): PayX ответил «уточните у бухгалтера»,
  а без кода чек не выписать. Подписанный ImID ԴԻՄՈՒՄ от 28.11.2026 ушёл
  письмом на `secretariat@petekamutner.am`, три вопроса — код, ՀՎՀՀ
  покупателя и расчётный документ при продаже ИП и организациям (риск
  ниже); текст — в [docs/letters/README.md](../../docs/letters/README.md), «ՊԵԿ:
  код в чеке ՀԴՄ». Зарегистрирован 2026-11-30: Կ/58834-2026, ответ до
  21.12.2026 — почтой и бумагой.
  - Кандидат — **58.29** ԱԴԳՏ «Այլ ծրագրային ապահովման հրատարակման
    ծառայություններ» (приказ министра экономики от 19.09.2013 N 875-Ն):
    ключ — неисключительное право пользоваться программой год, то есть
    издание программы, а не работа на заказ (прочтение агента); тот же
    класс 58.29.0 в списке 142-Ն держит строку 8, 1 % («Исходные данные»,
    «Лицензия своей программы»). Запасной — **62.01** «Համակարգչային
    ծրագրավորման ծառայություններ»: код вида деятельности человека
    (62.01.0), но это программирование, а не лицензия (прочтение агента).
    Кодов 6-го уровня (58.29.50) в списке 875-Ն нет. Код в сервер — по
    ответу ՊԵԿ, не раньше.
  - Руководство ՊԵԿ по интеграции электронной ՀԴՄ (04/2026, src.am, раздел
    «ՀԴՄ»; сверено 2026-11-28): `adgCode` — «из соответствующего списка»,
    списки — два Excel на src.am: 1406-Ն (ԱՏԳ ԱԱ, товары) и 875-Ն (ԱԴԳՏ
    4-го уровня, услуги); позиция без кода — ошибка `ADG_CODE_REQUIRED`;
    `taxRegime` 3 — налог с оборота; `partnerTin` — 8 цифр или null, только
    у чеков с ՀՎՀՀ покупателя. У VCR — то же: режим отдела `turnover_tax`
    и `buyer.tin` (выше, «VCR по первоисточникам», п. 5 и 6).
  - С 2027-01-01 название и код услуги на чеке ՀԴՄ обязательны всем,
    независимо от оборота прошлого года; сейчас «ՀԴՄ անվանացանկ» обязателен
    только при обороте прошлого года от 24 млн ֏. Исключение — чеки
    с записью «կանխավճար». Источник — новость ՊԵԿ
    [src.am/am/getNews/1882](https://www.src.am/am/getNews/1882) от
    26.11.2026 (сверено по JSON сайта 2026-11-29): правительство в тот день
    единогласно приняло проект решения «ՀՀ կառավարության 2020 թ.
    դեկտեմբերի 3-ի N 1976-Ն որոշման մեջ փոփոխություններ կատարելու
    մասին». Это решение N 1727-Ն от 26.11.2026 (arlis 234111, опубликовано
    27.11.2026, в силе с 01.01.2027; сверено агентом по тексту 2026-11-30):
    новый п. 16 приложения 3 к 1976-Ն — название и код услуги, количество
    и единица «(բացառությամբ «կանխավճար» գրառում ունեցող կտրոնների)
    տպագրվում են բոլոր հարկ վճարողների կողմից՝ անկախ նախորդ տարվա
    իրացման շրջանառության մեծությունից»; ещё оно убирает порог 24 млн ֏
    из п. 17 приложения 3 и ссылку на порядок правительства из п. 1
    приложения 10, а приложений 4–8 об электронной ՀԴՄ не трогает. Чеку
    через API это ничего не меняет: код он требует и так.
  - **Ответ ՊԵԿ 2026-12-21** (№ 3-4/77174-2026, вопрос 1): работы
    и услуги — по НК 39(4) и классификатору, утверждённому приказом
    министра экономики от 19.09.2013 N 874-Ն; за решением —
    в Министерство экономики; верен ли 58.29, не сказано. Сверка
    `law-researcher` 2026-12-21 (цитаты собраны кусками WebFetch —
    перед кодом сверить по скачанному тексту): N 874-Ն (arlis 181173,
    действует с 18.08.2023) утверждает «Տնտեսական գործունեության տեսակների
    դասակարգիչ» (ՏԳՏԴ), его 58.29.0 — «Այլ համակարգչային ծրագրերի
    հրատարակություն» (так и в 142-Ն); N 875-Ն (arlis 110782, действует
    с 30.01.2017) — «Արտադրանքի դասակարգում ըստ գործունեության տեսակների
    դասակարգիչ» (ԱԴԳՏ), его 58.29 — «Այլ ծրագրային ապահովման
    հրատարակման ծառայություններ». Код в чеке правила о ՀԴՄ называют прямо:
    решение 1976-Ն (arlis 230626), приложение 3, п. 15(2), приложение 5,
    п. 7(3) и приложение 1, п. 19(3) — «…N 875-Ն հրամանով հաստատված՝
    արտադրանքի դասակարգումն ըստ գործունեության տեսակների դասակարգչի (ԱԴԳՏ)
    4-րդ աստիճանին համապատասխան՝ … կոդը (4 նիշը)»; руководство ՊԵԿ по
    интеграции (04/2026) для `adgCode` — списки 1406-Ն и 875-Ն на src.am,
    и в списке 875-Ն строка 58.29 та же. НК 39(4), на которую сослался
    ՊԵԿ, определяет работы и услуги «Օրենսգրքի կիրառության իմաստով» по
    классификатору видов деятельности — это о том, что за услуга, а не
    о коде в чеке (прочтение агента; решает человек). Под 58.29 в ԱԴԳՏ —
    подклассы 58.29.1–58.29.2 (пакетом), 58.29.3 (для загрузки), 58.29.4
    (онлайн) и 58.29.5 / 58.29.50 «Համակարգչային ծրագրային ապահովման
    օգտագործման իրավունքի համար լիցենզիաների տրամադրման ծառայություններ»;
    на 4-м уровне все они — 58.29 (у VCR код услуги — ровно 5 знаков, его
    открытый классификатор `vcr.am/en/classifier/activity` берёт ԱԴԳՏ
    875-Ն и отмечает 58.29 принимаемым ՊԵԿ). Пояснение к 58.29.50, по
    разведке VCR, исключает лицензии ограниченного пользования конечному
    потребителю («տես 58.29.1 - 58.29.4») — для 4-значного кода это
    ничего не меняет. **Решение человека 2026-12-21:** 58.29 — сейчас.
    Письмо в Министерство экономики человек отправил 2026-12-23 в 19:47 по
    Еревану через e-request.am (вид «Դիմում», № 2460614, ответ — электронной
    почтой, вложение — ответ ՊԵԿ № 3-4/77174-2026;
    [docs/letters/README.md](../../docs/letters/README.md), «Министерство
    экономики: код в чеке ՀԴՄ»); ответа пока нет, регистрации и срока тоже
    (смотрели 2026-12-25). Риск:
    министерство назовёт другой код — сначала спросить человека (его слово
    2026-12-23), потом замена одной строкой `RECEIPT.code` (ниже, «Код позиции
    чека — в одном месте»).
  - **ՀՕ-309-Ն** (arlis 228152, принят 03.07.2026, основное — с
    01.01.2027; сверено `law-researcher` 2026-12-21): новая ч. 1.1 ст. 380.1
    НК — сферы, случаи и сроки обязательной электронной ՀԴՄ для
    организаций, ИП и нотариусов определяет правительство; новая ч. 1.1
    ст. 416 — штраф 500 000 ֏ за продажу, работу или услугу без
    обязательной электронной ՀԴՄ; подзаконные акты — до 01.01.2027.
    Принятого решения правительства на 2026-12-21 нет; по графику решения
    премьер-министра N 901-Ա от 09.09.2026 (arlis 230833, строка 3) проект
    — в первой декаде декабря 2026 года, принятие — в третьей. Kvartik
    и так продаёт через электронную ՀԴՄ (VCR); за решением следит
    еженедельная сверка законов (с 2026-12-21).
- **Ответы ՊԵԿ 2026-12-21 и что из них к запуску** (оба — почтой,
  «իրազեկման կարգով», НК 35(1) и 307; разбор —
  [docs/letters/README.md](../../docs/letters/README.md), «ՊԵԿ: сайт без учётных
  записей» и «ՊԵԿ: код в чеке ՀԴՄ»): Կ/59077-2026 → ԿՊ//3-4/17095-2026 от
  19.12.2026, Կ/58834-2026 → № 3-4/77174-2026 от 21.12.2026. Решения
  человека 2026-12-21: учётная запись покупателя — вариант А, задача 179
  (риски, «Требования к сайту»); электронная ՀԴՄ через VCR остаётся; код
  в чеке — 58.29 сейчас (выше, «Код в чеке ՀԴՄ»); ՀՎՀՀ покупателя-ИП или
  организации — необязательным полем заказа, в чек (ниже); расчётный
  документ рядом с электронным чеком не нужен — прочтение человека (риски).
  Запуск оплаты картой теперь ждёт проверки сайта банком и шагов человека
  (запись 179, «Запуск»): поле ՀՎՀՀ покупателя сделано в 0.0.306 (ниже),
  а новые редакции условий и политики — на сайте с 0.0.309 (2026-12-24).
  - **Поле ՀՎՀՀ покупателя — сделано в 0.0.306 (2026-12-23)** (решение
    человека 2026-12-21: «если покупаете как ИП или организация», и ՀՎՀՀ
    уходит в чек; это требование приложения 7, п. 2(3) решения 1976-Ն, а не
    выбор). До него чек каждого заказа уходил на ՀՎՀՀ ключа, и физлицо,
    заплатившее за чужой ИП, становилось в чеке этим ИП. Поведение —
    `.claude/rules/features/site.md`, «На кого чек», и `features/deploy.md`:
    - Форма: `landing::order_form` (`crates/sw/src/landing.rs:2651`),
      скрипт — `follow` (`crates/app/site/landing.js:579`), строки «Чек на
      ИНН (ՀՎՀՀ) …» и «Чек — физлицу» — `receipt_for` (`crates/sw/src/landing.rs:2619`)
      и `receiptFor` (`crates/app/site/landing.js:543`): одни
      у подтверждения, страницы заказа и «Моих покупок».
    - Сервер: `buyer_tin` тела — 8 цифр, не `00000000`, или `null`
      (`orderFrom`, `crates/app/public/root/_worker.js:355`; без поля —
      отказ `buyer_tin`); на кого чек, говорит `receiptTin` (`:335`)
      — и `saleBody`, и `shown`. `RECEIPT.buyerTin` убран, `RECEIPT.version`
      — 1. Предел частоты — по ՀՎՀՀ ключа.
    - База: миграция `tools/deploy/orders/migrations/0005_buyer_tin.sql` — один
      столбец. Физлицо в нём — словом `individual`, а не пустотой, как стояло
      в плане: пусто — у заказов, сделанных до столбца, а их чек ушёл с ИНН,
      и «физлицу» о них было бы неправдой (условие человека 2026-12-22).
    - Тесты: `receipts` (`tools/deploy/orders/test.mjs:1665`; база
      с заказами до миграции, три покупки до кассы и обратно, предел),
      `landing::the_receipt_goes_to_the_tin_or_to_a_person`, шаги `check.mjs`
      (`--only card`, `--only account` — `receiptPath` в `account.mjs`); 11
      поломок функции и 18 поломок скриптов и стилей страниц — красные. Ревью
      `reviewer-security` и `reviewer-data` — в этой же версии, находки
      исправлены.
    - Поменять ИНН чека после оплаты нельзя — чек уже в ՊԵԿ (возврат и новый
      чек — задача 143).
    - **Пункты новых редакций — на сайте с 0.0.309 (2026-12-24)** (задача 179,
      сессия 4; «да» человека 2026-12-23): политика, п. 5 — на кого чек (ՀՎՀՀ
      покупателя-ИП или организации, который бывает не тем, на который ключ,
      или физическое лицо), что уходит VCR, что видно в чеке и зачем (1976-Ն,
      приложение 7, п. 2(3); с 01.01.2027 действует редакция arlis 235371 —
      поправка 1727-Ն от 26.11.2026 меняет только приложения 3 и 10 об обычной
      кассе, а чек электронной ՀԴՄ (прил. 7) и требования к сайту (прил. 8) те
      же, сверено 2026-12-23); условия, п. 2 — выбор и показ до оплаты, п. 6 —
      выданный чек не поправить. ՀՎՀՀ покупателя-ИП —
      «հանրամատչելի անձնական տվյալ» (ответ Агентства 24.1/62024-2026),
      отдельного уведомления по 18(4) не нужно. Платить картой может и другой
      человек или организация, а не только владелец ИП (решение человека
      2026-12-23; условия, п. 2).
    - **К запуску** (ревью 0.0.306 и 0.0.308; миграции 0001–0007 на боевой базе
      есть: 0007 применила выкладка 0.0.308 2026-12-23, а у 0.0.309 применять
      нечего — журнал CI): сайт и Worker `kvartik-orders` —
      оба не старше 0.0.308 до того, как встанут секреты шлюза и кассы
      и `ACCOUNTS`: Worker старше 0.0.306 о поле не знает и выписал бы чек
      частному лицу на ՀՎՀՀ ключа, а уборка Worker'а старше 0.0.308 забывает
      просьбы писем через десять минут, и предел за сутки (задача 179) не
      закрылся бы никогда, без ошибки; после запуска не откатывать ни Pages,
      ни Worker на выкладку старше. Секреты
      Worker'у класть после его выкладки с боевым `EPG_URL`: прежний счёл бы
      заказы боевого шлюза чужими и поставил бы им `stale`.
  - **Код позиции чека — в одном месте**: `RECEIPT.code`
    (`crates/app/public/root/_worker.js:1308`) — `"58.29"`, и так остаётся
    (решение человека 2026-12-21); `saleBody` берёт его оттуда
    (`classifierCode: RECEIPT.code`, `:1611`). Ответит Министерство
    экономики другим кодом — правка этой строки и `RECEIPT.version` + 1
    (у VCR предложение с тем же `externalId` и другим содержимым — 409).
    Слова «ВРЕМЕННО, до ответа ՊԵԿ» в шапке `RECEIPT` сняты в 0.0.306: код ждёт
    ответа Министерства экономики.

### РИСКИ И ЛОВУШКИ

- **Опечатка в ՀՎՀՀ чека — чек уйдёт на чужой ՀՎՀՀ**, и никто не откажет. VCR
  ответил 2026-12-24 ([docs/letters/README.md](../../docs/letters/README.md), «VCR»):
  ՀՎՀՀ, которого нет в реестре, ՊԵԿ принимает (проверено на рабочей кассе VCR),
  снятого с учёта ИП — скорее всего, тоже; проверки ՀՎՀՀ в API нет, а исправляют
  чек возвратом и новой продажей. Форма проверяет восемь цифр и показывает перед
  оплатой, на кого ключ и чек. **Решение человека 2026-12-24:** форма, сервер
  и слова сайта не меняются; «кто назван покупателем в чеке, после оплаты не
  меняется», исправления чека покупателям не обещаем.
- **Предупреждение об опечатке в ՀՎՀՀ — сделано в ветке `0.0.311`** (решение
  человека 2026-12-25: делать, несмотря на 17 номеров ниже, — номера списков ՊԵԿ
  сошлись все, реестр закупок заполняют руками, а предупреждение оплату не
  останавливает; прежнее условие «не сошёлся хоть один — кода не делать» снято).
  На подтверждении «Купить», под тем номером, о котором речь, — на который ключ
  и на который чек (`Key::BuyTypoTin`, `Key::BuyTypoBuyerTin`; `mistyped`
  в `crates/app/site/landing.js`): только слова, обе кнопки работают, сервер не
  отказывает и ничего не узнаёт. **Решения человека 2026-12-26:** слова на трёх языках
  утверждены; номер у ключа и чека один — предупреждение одно, под номером ключа;
  «Исправить ИНН» ведёт к полю чека, когда ошибка только в нём, а иначе — к полю
  ключа. Чего оно не видит: перестановку четвёртой
  и пятой цифр (веса у них одни), опечатку, после которой остаток стал 10 или
  номер начался на `20`, — и ни одной у номеров на `20`. Формула
  восьмой цифры есть, и источник её — VCR (OpenAPI, `buyer.tin`, 2026-12-24):
  «(d1*2 + d2*10 + d3*5 + d4*3 + d5*3 + d6*4 + d7*9) mod 11», кроме номеров на `20`
  и остатка 10, с советом предупреждать, а не отказывать. Закон называет восьмую
  цифру контрольной, а формулу отдаёт налоговому органу (НК, ст. 287, ч. 4), и ՊԵԿ
  её не публикует. **Сверка агента 2026-12-24 с настоящими номерами**
  (номера и имена нигде не записаны):
  1. Списки ՊԵԿ (src.am, «Հարկ վճարողների տեղեկատվական ցանկեր»):
     микропредпринимательство за 2023 год — сошлись 60 386 из 60 386, из них ИП
     54 103; за 2025-й — вне `20` 30 071 из 30 071, на `20` — 701 из 831;
     крупнейшие за III квартал 2026-го — 1 000 из 1 000. Разных номеров вне `20`
     — 74 968, сошлись все, остатка 10 ни у одного.
  2. Договоры госзакупок 2026 года (armeps.am, открытый реестр; 25 000 договоров,
     5 017 армянских поставщиков, из них ИП 1 470): вне `20` не сошлись **17 из
     4 888**, из них ИП — **9 из 1 345**; на `20` у ИП — 72 из 125 (у 10 —
     остаток 10).
  3. Настоящие ли эти 17, не доказано. Реестр заполняют заказчики руками,
     и сами договоры говорят разное: у шести номера реестра в тексте договора
     нет вовсе, у семи договор — скан без текста, а у четырёх в нём стоит тот же
     номер, у двух из них (ИП и не ИП) — рядом с номером счёта. Семь из девяти ИП
     внёс один заказчик, и в его договорах поле — «ՀՎՀՀ / номер учёта ИП», то есть
     это может быть и не ՀՎՀՀ. Опечатка или настоящий номер, скажет только
     система ՊԵԿ, а запросов к ней агент не делает.
  Что это значит для предупреждения: у покупателя с верным номером вне `20` оно
  встанет зря в худшем случае у 0,7 % ИП, а у новых ИП на `20` (каждый двенадцатый
  ИП закупок) его не будет никогда.
- Отказ кассы VCR в продаже (403) тратит отправку заказа, а десять отправок —
  «stuck». По OpenAPI 403 «касса закрыта» отвечают и кассиры с отделами, поэтому
  сверка останавливается раньше; отвечает ли так живая касса, не проверено.
- По карте платёж оспаривают до 540 дней (правила IDBank RL-0230-0001-01,
  п. 42(15); 2026-11-08), а выданный ключ не отозвать.
- Данные покупателя у посредника чека. Поручение обработчику по ответу
  Агентства 24.1/62024-2026 от 2026-11-24 нужно письменно (ՀՕ-49-Ն,
  14(2)); у VCR оно есть — DPA (выше, «VCR по первоисточникам», п. 11;
  принят человеком 2026-11-30), а в договоре PayX его не было (договор
  прочитан человеком 2026-11-28).
  **Решение человека 2026-11-30 — «Բ»** (по предложению агента; принято
  о PayX и в силе для VCR): почту и телефон покупателя посреднику не
  передаём — у VCR `buyer` без `email`, `phone` и `receipt`, писем VCR не
  зовём; к нему уходят только позиция, суммы и, если он нужен в чеке, ՀՎՀՀ
  покупателя (`buyer.tin`). Чек покупатель получает от нас — ссылкой на
  чек (`receiptUrl`) на странице после оплаты; ссылка открывает сайт VCR,
  и это — строка новой редакции политики. Способа и срока выдачи
  электронного чека закон не называет (выше, «Как и когда чек доходит до
  покупателя», сверено 2026-11-30); своя почта — только если ссылки
  окажется мало (новый сервис и пункт политики — снова решение человека).
- VCR бесплатен «пока». Оферта 2.0 от 20.04.2026 убрала плату 6 ֏ за
  транзакцию и баланс, а 2.2 от 12.12.2026 обещает бесплатный план не отменять, но
  позволяет ему пределы, а у предела — отказ в продаже (п. 3.2.2 и 3.2.7; пределы не
  опубликованы, 2026-12-27; выше, «VCR по первоисточникам», п. 12). Платные тарифы —
  с письмом и сообщением в кабинете за 30 дней (п. 3.2.3); кто не
  согласен, уходит без штрафа. Сервис молодой — на сайте «Since 2024»,
  DPA и список субобработчиков впервые опубликованы 20.04.2026, — и у
  бесплатного тарифа гарантированного SLA нет: обещаны «разумные усилия»,
  а не работа без перерыва (п. 5.1.1), другие условия — только
  отдельным письменным договором (п. 3.2.2), а ответственность перед бесплатным пользователем — до
  10 000 ֏ (п. 11.3). На этот случай — запасной путь через ՊԵԿ: вторая
  реализация того же trait (выше, «Чек за оплату картой»).
- Ключ API VCR истекает: у каждого ключа срок от 3 до 60 месяцев («How VCR
  protects your data»), по умолчанию 12, а истёкший — 401, и чеки встают.
  Ключ — на самый долгий срок, день окончания — в календарь человека:
  письмо VCR за 30 дней приходит, только если ключом пользовались (письмо
  VCR 2026-12-01). Действующих ключей у кассы может быть несколько: смена
  без перерыва — новый ключ в секреты сервера, потом отозвать старый
  в «API-ключи» (то же письмо). Что сервер делает,
  когда чек не выписан (ключ истёк, VCR или ՊԵԿ не отвечают), — решить на
  этапе 2.
- Требования к сайту для электронной ККМ задаёт правительство (НК
  380.1(4)): решение 1976-Ն, приложение 8 (arlis 230626, редакция
  с 04.09.2026; сверено агентом по тексту 2026-11-30; в первой редакции
  2020 года, по разведке `law-researcher`, текст тот же). П. 1: сайт
  отвечает ст. 15.1 закона «Առևտրի և ծառայությունների մասին» (arlis 230006:
  покупателю до договора — порядок заключения, возврат, внесудебный
  порядок жалоб и другое; заключённый договор можно сохранить
  и воспроизвести, ч. 3) и даёт «կայքում կամ հավելվածում գնորդի կողմից
  գրանցվելու և իր ծածկագրի և գաղտնաբառի միջոցով մուտք գործելու
  հնարավորություն» — покупатель может зарегистрироваться и входить своим
  кодом и паролем. П. 2: имя, ՀՎՀՀ, адрес регистрации, почта и телефоны
  продавца «ենթակա են պարտադիր լրացման» — на сайте они с 0.0.211 (подвал,
  `Key::Seller`). Учётных записей у покупателей kvartik.com нет, а завести
  их — база людей с паролями на сервере, у которого данных человека быть
  не должно (CLAUDE.md, слой «Сервер»), новый пункт политики и Правило 13.
  Требование — «возможность»: запрещена ли покупка без учётной записи,
  текст не говорит, и условием регистрации ККМ приложение 8 не названо
  (прочтение агента). VCR пишет («When VCR applies», 2026-11-30), что
  разъяснение ՊԵԿ 3-4/50981-2026 от 24.08.2026 проводит по приложению 8
  границу электронной ККМ (отказало заказам через мессенджер), и советует
  сайту без учётных записей спросить бухгалтера. Текст разъяснения VCR
  опубликовал (письмо VCR 2026-12-01; прочитан агентом по переводу VCR
  2026-12-02): это ответ «в порядке информирования» по НК 35(1)(4) и 307,
  а не официальное разъяснение по ст. 306; п. 1 приложения 8 в нём
  приведён, но не истолкован, и о сайте с формой заказа без учётных
  записей нет ни слова. Сам VCR в том же письме: требование — возможность,
  а не обязанность каждого покупателя, официально его никто не толковал,
  регистрация кассы автоматическая (сайт на приложение 8 не проверяют),
  но ՊԵԿ вправе снять с учёта кассу, чьё применение кодекс не
  предусматривает. **Решение
  человека 2026-11-30:** учётных записей покупателей не строим; вопрос
  ՊԵԿ — ԴԻՄՈՒՄ подготовлен агентом (годится ли электронная ККМ для сайта
  без учётных записей, обязательна ли «возможность» для каждой покупки,
  и чек ссылкой после оплаты — [docs/letters/README.md](../../docs/letters/README.md),
  «ՊԵԿ: сайт без учётных записей»); человек подписал его ImID и отправил
  2026-11-30 в 19:44 по Еревану; ՊԵԿ зарегистрировал его 01.12.2026:
  Կ/59077-2026, ответ до 22.12.2026, почтой и бумагой. Этап 2 ответа
  не ждёт, а боевой запуск — ждёт. **Решение человека 2026-12-02:** до
  ответа ничего не строить; если ответ потребует кабинет — запасной план:
  необязательный вход покупателя по ссылке на почту, где он видит свои
  покупки и чеки. Это сервер с почтой покупателей — новый пункт политики
  и слой «Сервер» в CLAUDE.md: решать по ответу. Ст. 15.1 — сверить
  на новой редакции условий (этап 2).
  **Ответ ՊԵԿ 2026-12-21** — ԿՊ//3-4/17095-2026 от 19.12.2026
  («իրազեկման կարգով», НК 35(1) и 307; [docs/letters/README.md](../../docs/letters/README.md),
  «ՊԵԿ: сайт без учётных записей», «Ответ»): электронная ККМ для продажи
  через сайт применима (НК 380.1(1)); по п. 1 приложения 8 сайт отвечает
  ст. 15.1 закона «Առևտրի և ծառայությունների մասին» и даёт покупателю
  «գնորդի կողմից գրանցվելու և իր ծածկագրի և գաղտնաբառի միջոցով մուտք
  գործելու հնարավորություն»; по п. 2 — название, ՀՎՀՀ, адрес регистрации,
  почта и телефоны продавца; электронная торговля — гл. 4.1 того же
  закона; по п. 1 приложения 7 чек можно выдать электронным, слать его на
  почту не обязательно — ссылка после оплаты годится. Прямо на «годится ли
  сайт без учётных записей» не ответил — повторил п. 1(2). Прочтение
  человека: возможность регистрации и входа по логину и паролю должна быть,
  пользоваться ею покупатель не обязан. **Решение человека 2026-12-21 —
  вариант А**, оно заменяет решения 2026-11-30 («учётных записей
  покупателей не строим») и 2026-12-02 (запасной план входа по ссылке на
  почту — букву п. 1(2) «ծածկագրի և գաղտնաբառի միջոցով» он не выполняет):
  необязательная учётная запись покупателя на kvartik.com, логин — почта,
  вход — почта и пароль; купить ключ можно и без неё, как сейчас. План —
  задача 179; запуска оплаты картой без неё нет. Учётная запись — только
  для покупок на сайте: данные программы по-прежнему только на устройстве.
- Пересказ закона посредником устаревает. Страница VCR «When VCR applies»
  (2026-11-30) называет дистанционную продажу через сайт исключением
  НК 380(3), но это п. 11 «հեռակա՝ էլեկտրոնային հաղորդակցություն ապահովող
  կապի կամ հեռուստատեսային խանութների միջոցով վաճառքի իրականացում»
  (редакция arlis 143048), утративший силу по ՀՕ-280-Ն от 01.06.2020:
  в действующей редакции — «(կետն ուժը կորցրել է 01.06.20 ՀՕ-280-Ն)»
  (arlis 230455, сверено агентом 2026-11-30), а ссылка VCR на кодекс ведёт
  на редакцию 2016 года. Решения человека «чек нужен» (2026-11-17) это не
  меняет: ККМ — 380(1) и 381(3), электронная — 380.1(1) («կարող է
  կիրառվել»). Слова посредника о законе — подсказка, а не источник
  (Правило 6).
- Расчётный документ при продаже ИП и организациям (вопрос 3 заявления
  ՊԵԿ 2026-11-29, выше): если при оплате картой кроме чека ՀԴՄ нужен ещё
  электронный расчётный документ, выдаче без рук придётся выписывать
  и его — сервером через систему электронных расчётных документов
  (у Kvartik есть только файл черновика для ручной загрузки,
  `format/accdoc.rs`) или руками по каждой такой продаже. Граница
  «„Стандарт“ — только картой» этого не снимает: «Стандарт» покупают
  и ИП. Близкий вопрос — 10 заявления задачи 82: ՊԵԿ ответил 2026-12-01
  (ԿՊ//3-3/16168-2026): ՀԴՄ обязательна при оплате картой, в том числе
  за услуги населению, а расчётный документ — когда физлицо платит не
  наличными, не картой и не другим платёжным средством; нужен ли он
  рядом с чеком у покупателя-ИП, прямо не сказано — это ждёт ответа
  Կ/58834-2026. До него ничего под это не строить.
  **Ответ ՊԵԿ 2026-12-21** (№ 3-4/77174-2026, вопрос 3): если у ИП нет
  возможности применять ՀԴՄ и он не применяет электронную ՀԴՄ, по
  оказанным услугам он обязан выписать расчётный документ («հաշիվ
  վավերագիր») по НК 55 и 56; обычная ՀԴՄ в случае заявления кодексом не
  предусмотрена, а электронную ИП применять может (сайт — приложение 8).
  **Прочтение человека 2026-12-21:** с электронным чеком отдельный
  расчётный документ не нужен — прямо в ответе это не сказано; записано
  как прочтение, а не как слова ՊԵԿ. Строить под расчётный документ при
  продаже ИП и организациям ничего не нужно, пока чек выписывает
  электронная ՀԴՄ (VCR); ляжет ли когда-то чек не через неё (сбой VCR,
  запасной путь через ՊԵԿ — тоже электронная ՀԴՄ) — то же прочтение.
- Новый тариф или цена — `release::PRICE` и строки страницы «Купить»;
  новая редакция условий — новые слова согласия `Key::BuyAccept`, иначе
  сборка остановится (`landing::agreed`).
- Продление заранее (условия, п. 4.1) с 0.0.128 считает `kvartik-keygen
  issue --renew` — сроком в год, а с 0.0.234 — счётом ядра, общим с выдачей
  без рук: `license::TERM_MONTHS`, `renewal_last` и `term_last`
  (`crates/core/src/license.rs:209`–`:240`), в keygen — `year_after`
  (`crates/keygen/src/main.rs:806`) и `renewal` (`:650`), у сервера — копия,
  сверенная с ядром образцами (`tools/deploy/orders/keys.json`): иначе ключи
  сервера и ручные продлевались бы по-разному (помесячный тариф со своим
  сроком — задача 144).
- **Слова сайта о данных** (решение человека 2026-12-01): с сервером заказов в той же задаче поменять блок «Где ваши данные» лендинга
  (`landing::data`, `Key::LandingData…`) и ответ «Где хранятся мои
  данные?» (`landing::landing_faq`, `Key::LandingFaqWhere` — его
  абзацы — те же строки, что карточки блока). С 0.0.220 они говорят, что
  сервера с данными у Kvartik нет и с устройства уходят только вопросы
  ИИ-помощнику: страница, обещающая другое, — дефект. JSON-LD `FAQPage`
  собирается из тех же частей ответа и поменяется сам; тесты —
  `landing::the_data_block_shows_the_way_and_the_source`,
  `the_landing_answers_the_questions_in_the_core_s_words`. Фраза — решение
  человека 2026-12-04 (вопрос 5 отчёта сессии 4): «Покупая ключ картой, вы
  сами отправляете на сайт ՀՎՀՀ и тариф заказа — данных из программы
  в заказе нет». **Сделано в 0.0.309** — строкой `Key::LandingDataOrder`,
  и об учётной записи, «если вы её заведёте»: верно и до запуска, и после (решение
  человека 2026-12-23). Карточка «Приватность» (`Key::LandingPrivacyText`),
  говорившая, что учётных записей у Kvartik нет, и слова о ключе продления
  в заказе — в 0.0.310 (решение человека 2026-12-24). Короткая строка о заказе —
  в ветке `0.0.311` (решение человека 2026-12-25): что отправляют, покупая картой,
  что хранит учётная запись и «других данных программы на сайте нет» — сверено
  в тот же день с миграциями 0001–0007 и запросами программы. Включится оплата картой —
  `Key::BuyDescription` и `BuyFaqRenewWhen` говорят только о переводе.
