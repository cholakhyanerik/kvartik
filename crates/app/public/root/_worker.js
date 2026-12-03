// Функция сайта Kvartik — функция Cloudflare Pages на своём домене,
// «advanced mode»: файл `_worker.js` в корне выкладки (docs Cloudflare, Pages
// Functions, «Advanced mode», сверено 2026-11-18). Зовут её только адреса
// wasm программы `/app/*.wasm` (задача 109) и заказов ключей `/api/*`
// (задача 90) — `_routes.json` рядом: остальной сайт Pages отдаёт файлами,
// мимо неё и бесплатно, как раньше. Заголовки `_headers` к её ответам Pages не
// применяет (docs Cloudflare, Pages, «Headers», сверено 2026-11-18) — свои
// она ставит сама. Ни куки, ни учётных записей у неё нет.
//
// Сервера пробного периода (`POST /api/trial`, задача 106) больше нет
// (задача 113; условия, п. 3, и политика конфиденциальности, п. 2, редакции
// от 21.11.2026): пробуют программу ключом продавца, а ՀՎՀՀ на сервер не
// уходит. Версия программы, которая ещё не обновилась, может при открытии
// спросить этот адрес: функция отвечает на него 404, — и такая версия считает
// срок по тому, что знает устройство, как без сети (`platform::site::post` до
// 0.0.162 берёт только ответ 2xx).
//
// Заранее сжатый wasm (задача 109). Cloudflare сжимает ответы сам, но около
// brotli уровня 4: главный wasm 0.0.153 по проводу — 281 260 Б, а уровнем
// 11 — 232 277, и рабочий экран телефона на замере — 3,12 с против 2,84, за
// целью в 3 с (CLAUDE.md, Правило 1). Уровень у Cloudflare не выбирают,
// а заранее сжатых файлов Pages не отдаёт (docs Cloudflare, «Compression»
// и «Compression Rules», сверено 2026-11-18). Поэтому сборка кладёт рядом
// с каждым wasm программы его копию уровнем 11 — `<имя>.wasm.br`
// (`crates/sw/src/precompress.rs`), — а на адрес самого wasm функция отдаёт
// её тело как есть: с `Content-Encoding: br` и `encodeBody: "manual"`, иначе
// рантайм сжал бы его второй раз (docs Cloudflare, Workers, «Response»,
// 2026-11-18). Заголовки — те, что Pages поставил копии по `_headers`
// (правило `/app/*.wasm.br`: правила `_headers` к ответу функции не
// применяются), с типом wasm. Браузеру без brotli, запросу диапазона байтов,
// без копии и при любом сбое — wasm файлом сайта, как до задачи 109: сжат
// хуже, но программа открывается. Ничего не хранит и не пишет.
//
// Заказы ключей (задача 90, этап 2, сессия 1 — 2026-12-03): оплата картой
// через шлюз IDBank — ArCa EPG, платформа BPC SmartVista (руководство «EPG
// Merchant Manual», письмо банка 2026-11-30). Страница «Купить» шлёт заказ —
// сервер записывает его в базу D1 `ORDERS` (схема — миграции
// `tools/deploy/orders/migrations/`), заводит у шлюза (`register.do`)
// и отдаёт адрес его страницы оплаты; покупатель возвращается на
// `/api/order/<номер>/back`, и сервер спрашивает шлюз сам
// (`getOrderStatusExtended.do`): адрес возврата ничего не доказывает, BPC
// называет его «not completely reliable». Оплачен — статус 2, сумма и валюта
// заказа. Покупатель, не вернувшийся на сайт, — заказ зависает: его по
// расписанию сверяет Worker `kvartik-orders` (`tools/deploy/orders/
// wrangler.toml`) — этот же файл, его `scheduled`, на той же базе: у функций
// Pages расписания нет (docs Cloudflare, «Migrate from Pages to Workers»,
// 2026-11-12).
//
// Оплаченному заказу сервер выдаёт ключ сам, подписав его ключом сервера
// (сессия 2 — ниже, «Ключ лицензии»). Чего пока нет (решение человека
// 2026-12-02 — этап 2 четырьмя сессиями): чека VCR (модель заказа под него —
// ниже, `receiptPlan`, а сам вызов — сессия 3), формы «Купить» и страницы
// после оплаты — сессия 3: до неё кнопка оплаты выключена, а возврат
// покупателя отвечает состоянием заказа и ключом JSON. Без базы и секретов
// шлюза (`EPG_URL`, `EPG_USER`, `EPG_PASSWORD`) — 503 «not configured»: их
// заводит человек (отчёт сессии 1); проверка тела — раньше, и неверный заказ —
// 400 и без них.
//
// О покупателе — только ՀՎՀՀ — ключ выдаётся на него (условия, п. 4.1,
// `license::Key`), — тариф, число мест, сумма, язык страницы оплаты и редакция
// условий, с которой он согласился (предложение агента; решение человека
// 2026-12-03), а кроме них — ответы шлюза, выданный ключ и последний день
// ключа, который покупатель продлевает. Ни имени, ни почты, ни телефона, ни
// IP, ни данных карты — карту вводят на странице шлюза. Неоплаченный заказ
// удаляется через `KEEP_UNPAID_MS` после последнего изменения, оплаченный —
// через `KEEP_PAID_YEARS` лет после конца года оплаты (`keptPaidSince`).

/// Wasm программы — адрес, ответ на который функция берёт из копии `.br`.
const WASM = /^\/app\/[^/]+\.wasm$/;

/// Принимает ли браузер brotli: `br` в `Accept-Encoding`, и не с `q=0`.
function brotli(request) {
  return (request.headers.get("Accept-Encoding") ?? "").split(",").some((part) => {
    const [name, ...params] = part.split(";").map((piece) => piece.trim().toLowerCase());
    return name === "br" && !params.some((param) => /^q=0(\.0*)?$/.test(param));
  });
}

async function precompressed(request, env, url) {
  const asIs = () => env.ASSETS.fetch(request);
  if ((request.method !== "GET" && request.method !== "HEAD") || request.headers.has("Range") || !brotli(request)) {
    return asIs();
  }
  try {
    // Сверка по ETag копии: service worker берёт wasm `no-cache` сразу после
    // страницы, и без 304 браузер скачал бы его второй раз.
    const headers = new Headers();
    for (const name of ["If-None-Match", "If-Modified-Since"]) {
      const value = request.headers.get(name);
      if (value !== null) headers.set(name, value);
    }
    const copy = await env.ASSETS.fetch(new Request(`${url.origin}${url.pathname}.br`, { method: request.method, headers }));
    // Копия, которую хостинг сам сжал, — уже не копия уровнем 11 как есть.
    if ((copy.status !== 200 && copy.status !== 304) || copy.headers.has("Content-Encoding")) return asIs();
    const out = new Headers(copy.headers);
    out.set("Content-Type", "application/wasm");
    out.set("Vary", "Accept-Encoding");
    if (copy.status === 200) out.set("Content-Encoding", "br");
    return new Response(copy.body, { status: copy.status, headers: out, encodeBody: "manual" });
  } catch {
    return asIs();
  }
}

// --- Заказы ключей (задача 90) ---

/// Адреса заказов: `/api/order` — новый заказ (POST), `/api/order/<номер>` —
/// его состояние, `/api/order/<номер>/back` — возврат покупателя со шлюза
/// (`returnUrl` и `failUrl`: шлюз дописывает к нему `?lang=…&orderId=…`, тест
/// 2026-11-30, — сервер их не читает, а спрашивает шлюз сам).
const ORDER = /^\/api\/order(?:\/([0-9a-f]{32})(\/back)?)?$/;

// Цены — в лумах, сотых драма: `amount` шлюза — в младших единицах валюты,
// и 2 400 000 — «Վճարել 24000.00 AMD» (тест 2026-11-30). Числа — ядра
// (`release::PRICE`, `PRO_PRICE` и `PRO_SEATS`, `license::MAX_SEATS`):
// второго расчёта цены нет, а копия здесь сверяется с ядром тестом
// `crates/app/tests/server.rs`. «Pro» — по цене за ИП, от 10 до 100 мест
// (решение человека 2026-11-23, вариант «Ա»). Только годовые: помесячный
// тариф — с выдачей без рук и своим решением (задача 90).
const PRICE = 2_400_000;
const PRO_SEAT_PRICE = 1_200_000;
const PRO_SEATS = 10;
const MAX_SEATS = 100;
/// ՀՎՀՀ подарочного ключа «Pro» без ИНН (`license::NO_TIN`): проданный ключ —
/// на ՀՎՀՀ покупателя (условия, п. 4.1).
const NO_TIN = "00000000";
/// Редакция условий лицензии, с которой соглашается покупатель, — та, что на
/// сайте (`docs/legal/terms.*.md`, строка редакции; тот же тест). Страница
/// с прежней — 409: перезагрузить и согласиться с новой.
const TERMS = "2026-12-01";
/// Языки страницы оплаты шлюза — у магазина есть все три (тест 2026-11-30);
/// коды — `i18n::Lang::code`.
const LANGS = ["hy", "ru", "en"];
/// Драм по ISO 4217 — валюта заказа и ответа шлюза.
const DRAM = "051";
/// Тело заказа — сотня байт; запас — на новые поля.
const MAX_BODY = 512;
/// Сколько ждать шлюз. Не ответил — исход неизвестен: заказ ждёт сверки.
const BANK_MS = 15_000;
/// Ответ шлюза — сотни байт; больше — не его ответ.
const MAX_ANSWER = 65_536;
/// Срок страницы оплаты — по умолчанию шлюза, 1 200 с, но явно: истёкший
/// заказ шлюз сам переводит в отказ — `orderStatus` 6, `actionCode` −2007
/// «Session time limit» (тест 2026-12-03, заказ на 60 с).
const SESSION_SECS = 1200;
const SESSION_TIME_LIMIT = -2007;
/// Заказ моложе этого не сверяется по номеру: `register.do` ещё может идти
/// (до `BANK_MS`), и «Order not found» назвал бы неудавшимся заказ, который
/// через секунду получит покупатель.
const SETTLE_MS = 2 * 60_000;
/// О заказе шлюз спрашивается не чаще раза в столько — и для страницы,
/// и на возврат покупателя: адрес возврата открывает кто угодно, и без
/// предела им можно было бы бить шлюз паролем магазина и писать в базу
/// без конца (ревью сессии 1). Покупатель на странице оплаты дольше.
const CHECK_EVERY_MS = 5_000;
/// Заказов за одну сверку по расписанию. На Workers Free у вызова 50
/// подзапросов, и запросы к D1 — тоже они: «Queries per Worker invocation …
/// 50 (Free)» (docs Cloudflare, D1 и Workers «Limits», 2026-12-03). Заказ —
/// вопрос шлюзу и запись, плюс выбор и два удаления: 3 + 20 × 2 = 43.
const BATCH = 20;
/// Шлюз не дал окончательного ответа за столько — заказ «stale»: человек
/// смотрит его в кабинете шлюза, а сверка больше не спрашивает.
const STALE_MS = 3 * 24 * 60 * 60_000;
/// Неоплаченный заказ — с ՀՎՀՀ, но без продажи — удаляется через столько
/// после последнего изменения (предложение агента; решение человека
/// 2026-12-03).
const KEEP_UNPAID_MS = 30 * 24 * 60 * 60_000;
/// Оплаченный заказ — запись о продаже — хранится столько лет после конца
/// года оплаты, а потом удаляется (решение человека 2026-12-03). Закон
/// велит хранить документы о доходах «ոչ պակաս, քան հինգ տարի ժամկետում`
/// սկսած այն հաշվետու ժամանակաշրջանից, որին այդ փաստաթղթերը վերաբերում են»
/// (НК, ՀՕ-165-Ն, ст. 33, ч. 1, п. 5; отчётный период налога с оборота —
/// квартал, ст. 259, ч. 1; arlis 230455, сверено 2026-12-03): пять лет после
/// конца года — не короче ни одного прочтения. То же — у заказов, которые не
/// неоплаченные и не открытые: `mismatch`, `stale` и `refunded` — за ними
/// могли быть деньги. Год — по Еревану, по моменту оплаты, а без него — по
/// дню заказа.
const KEEP_PAID_YEARS = 5;

/// Состояния оплаты. Открытые — ждут ответа шлюза; остальные он не меняет.
/// `new` — записан, `register.do` не ответил; `registered` — у шлюза,
/// покупатель на странице оплаты; `paid` — статус 2, сумма и валюта заказа;
/// `declined` — отказ (6), `expired` — срок страницы (6, −2007),
/// `cancelled` — отмена (3), `refunded` — возврат (4), `failed` — шлюз заказ
/// не завёл; `mismatch` — статус 2 с чужой суммой или номером и `stale` —
/// без окончательного ответа: их смотрит человек, ключ по ним не выдаётся.
const OPEN = ["new", "registered"];
const UNPAID = ["failed", "declined", "cancelled", "expired"];

function reply(status, body, extra = {}) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
      "Content-Security-Policy": "default-src 'none'; frame-ancestors 'none'",
      "Cross-Origin-Resource-Policy": "same-origin",
      // Адрес заказа — доступ к его ключу: ни в `Referer` ссылки со страницы
      // после оплаты (на чек VCR — сессия 3), ни в поиске.
      "Referrer-Policy": "no-referrer",
      "X-Robots-Tag": "noindex",
      ...extra,
    },
  });
}

/// Запрос браузера — только со своей страницы: заказ — «простой» запрос, и
/// чужая страница слала бы его без вопроса (CORS). Программа вне браузера
/// (проверка выкладки `tools/deploy/check.sh`) этих заголовков не шлёт
/// и проходит: это защита от чужих страниц, а не от программ.
function sameSite(request, url) {
  const site = request.headers.get("Sec-Fetch-Site");
  const origin = request.headers.get("Origin");
  return (site === null || site === "same-origin") && (origin === null || origin === url.origin);
}

/// Есть ли у функции база и шлюз.
function configured(env) {
  return Boolean(env.ORDERS) && typeof env.EPG_URL === "string" && env.EPG_URL.startsWith("https://")
    && env.EPG_URL.endsWith("/") && typeof env.EPG_USER === "string" && env.EPG_USER !== ""
    && typeof env.EPG_PASSWORD === "string" && env.EPG_PASSWORD !== "";
}

/// Шлюз, у которого заведён заказ: его адрес без пути. Пишется в заказ:
/// тестовый шлюз сменится боевым (этап 3), и оплата тестовой картой не
/// должна стать неотличимой от настоящей — ни для чека, ни для вопроса
/// о статусе другому шлюзу (ревью сессии 1).
function gateway(env) {
  return new URL(env.EPG_URL).host;
}

/// Тело запроса текстом — не длиннее `max` байт, читая не дальше предела:
/// `Content-Length` может не быть (поток частями), и `request.text()`
/// прочёл бы в память всё, что пришлёт кто угодно (ревью сессии 1).
/// Длиннее — `null`.
async function capped(request, max) {
  if (request.body === null) return "";
  const reader = request.body.getReader();
  const parts = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.byteLength;
    if (size > max) {
      await reader.cancel().catch(() => {});
      return null;
    }
    parts.push(value);
  }
  const bytes = new Uint8Array(size);
  let at = 0;
  for (const part of parts) {
    bytes.set(part, at);
    at += part.byteLength;
  }
  return new TextDecoder().decode(bytes);
}

/// Цена заказа в лумах.
export function price(plan, seats) {
  return plan === "pro" ? seats * PRO_SEAT_PRICE : PRICE;
}

/// Заказ из тела запроса страницы «Купить» — или слово, почему его нет.
/// Тело: `{"tin":"<8 цифр>","plan":"standard"|"pro","seats":<10–100, у
/// «Pro»>,"lang":"hy"|"ru"|"en","terms":"<редакция условий>","renew":"<ключ>"}`;
/// `renew` — по желанию: действующий ключ того же тарифа на тот же ՀՎՀՀ,
/// который покупатель продлевает (условия, п. 4.1), — его подпись проверяет
/// `create`. Ключ сверх него не нужен: срок сервер считает сам.
export function orderFrom(input) {
  if (typeof input !== "object" || input === null || Array.isArray(input)) return "json";
  const { tin, plan, seats = null, lang, terms, renew = null } = input;
  if (typeof tin !== "string" || !/^\d{8}$/.test(tin) || tin === NO_TIN) return "tin";
  if (plan !== "standard" && plan !== "pro") return "plan";
  const seated = plan === "pro"
    ? Number.isInteger(seats) && seats >= PRO_SEATS && seats <= MAX_SEATS
    : seats === null;
  if (!seated) return "seats";
  if (!LANGS.includes(lang)) return "lang";
  if (terms !== TERMS) return "terms";
  const renewed = renew === null ? null : parseKey(renew);
  if (renew !== null && (renewed === null || renewed.tin !== tin || renewed.plan !== plan)) return "renew";
  return { tin, plan, seats, lang, terms, amount: price(plan, seats), renew: renewed };
}

/// Вопрос шлюзу: POST `application/x-www-form-urlencoded` с `userName`
/// и `password` в каждом запросе (руководство, раздел 4; в GET пароль остался
/// бы в журналах). Ответ — объект JSON, а `null` — ответа нет (сеть, срок,
/// не JSON): исход неизвестен. Тип ответа у статуса — `text/plain` (тест
/// 2026-12-03), поэтому JSON читается из текста, а не по типу. Переадресации
/// не следуем: 307 и 308 повторили бы тело с паролем по чужому `Location`.
async function bank(env, method, params) {
  const body = new URLSearchParams({ userName: env.EPG_USER, password: env.EPG_PASSWORD, ...params });
  try {
    const response = await fetch(new URL(method, env.EPG_URL), {
      method: "POST",
      body,
      redirect: "manual",
      signal: AbortSignal.timeout(BANK_MS),
    });
    if (!response.ok) return null;
    const text = await response.text();
    if (text.length > MAX_ANSWER) return null;
    const answer = JSON.parse(text);
    return typeof answer === "object" && answer !== null && !Array.isArray(answer) ? answer : null;
  } catch {
    return null;
  }
}

/// Код ошибки ответа шлюза числом: у `register.do` он число, у статуса —
/// строка (`"0"`, `"6"`); нет его — успех.
function bankError(answer) {
  return Number(answer.errorCode ?? 0);
}

/// `orderId` шлюза из ответа о статусе по нашему номеру: атрибут `mdOrder`
/// (тест 2026-12-03).
function mdOrder(answer) {
  const found = Array.isArray(answer.attributes)
    ? answer.attributes.find((one) => one?.name === "mdOrder")?.value
    : undefined;
  return typeof found === "string" && /^[0-9a-f-]{36}$/.test(found) ? found : null;
}

/// Что ответ шлюза о заказе (`getOrderStatusExtended.do`) меняет в нём: поля
/// для записи или `null` — ничего. Оплачен заказ только статусом 2 с суммой,
/// валютой и номером заказа: 1 у оплаты в одну стадию руководство называет
/// окончательным в таблице, а на тесте — 2 сразу (2026-11-30), — 1 ждёт
/// сверки, а первая настоящая оплата (этап 3) покажет, что отвечает боевой
/// шлюз.
export function paymentStep(order, answer, now) {
  if (answer === null) return null;
  const code = bankError(answer);
  if (code !== 0) {
    // «Order not found» по нашему номеру — `errorCode` 1 (по `orderId` — 6,
    // тест 2026-12-03). Заказ, ответа на `register.do` о котором сервер не
    // увидел, у шлюза не заведён: покупатель страницы оплаты не получал.
    const lost = order.state === "new" && order.bank_id === null && code === 1 && now - order.created >= SETTLE_MS;
    return lost ? { state: "failed", bank_error: code } : null;
  }
  // Ответ без статуса или номера — не ответ о заказе: ждать, а не закрывать
  // его (ревью сессии 1). Номер чужой — `mismatch`: его смотрит человек.
  if (!Number.isInteger(answer.orderStatus) || typeof answer.orderNumber !== "string") return null;
  if (answer.orderNumber !== order.id) return { state: "mismatch" };
  const seen = {
    bank_id: order.bank_id ?? mdOrder(answer),
    bank_status: Number.isInteger(answer.orderStatus) ? answer.orderStatus : null,
    action_code: Number.isInteger(answer.actionCode) ? answer.actionCode : null,
  };
  switch (answer.orderStatus) {
    case 2:
      return answer.amount === order.amount && answer.currency === DRAM
        ? { ...seen, state: "paid", paid: now }
        : { ...seen, state: "mismatch" };
    case 6:
      return { ...seen, state: seen.action_code === SESSION_TIME_LIMIT ? "expired" : "declined" };
    case 3:
      return { ...seen, state: "cancelled" };
    case 4:
      return { ...seen, state: "refunded" };
    case 0:
    case 1:
    case 5:
      return { ...seen, state: "registered" };
    default:
      return null;
  }
}

const READ = "SELECT * FROM orders WHERE id = ?1";
const INSERT = `INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, renews, state)
  VALUES (?1, ?2, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'new')`;
const REGISTERED = "UPDATE orders SET state = 'registered', bank_id = ?2, changed = ?3 WHERE id = ?1 AND state = 'new'";
const REFUSED = "UPDATE orders SET state = 'failed', bank_error = ?2, changed = ?3 WHERE id = ?1 AND state = 'new'";
// Сравнение с прежним состоянием: проверку заказа ведут разом возврат
// покупателя и сверка по расписанию, и запишет только первая — вторая
// перечитает заказ. Выражения SET в SQLite видят прежнюю строку: `changed`
// новеет, только когда состояние сменилось, а `bank_id` и `paid`, раз
// записанные, не меняются.
const SAVE = `UPDATE orders SET
    state = ?1,
    bank_id = coalesce(bank_id, ?2),
    bank_status = coalesce(?3, bank_status),
    action_code = coalesce(?4, action_code),
    bank_error = coalesce(?5, bank_error),
    paid = coalesce(paid, ?6),
    checked = ?7,
    changed = CASE WHEN state = ?1 THEN changed ELSE ?7 END
  WHERE id = ?8 AND state = ?9`;
// Давно не спрошенные — первыми, а не спрошенный ни разу — по дню заказа:
// с `ORDER BY checked` пустые шли бы первыми всегда, и поток новых заказов
// не давал бы сверке дойти до спрошенного однажды и оплаченного без
// возврата (ревью сессии 1).
const DUE = `SELECT * FROM orders WHERE state IN ('new', 'registered') AND created <= ?1
  ORDER BY coalesce(checked, created) LIMIT ?2`;
const STALE = "UPDATE orders SET state = 'stale', changed = ?2 WHERE id = ?1 AND state = ?3";
const FORGET = `DELETE FROM orders WHERE state IN (${UNPAID.map((state) => `'${state}'`).join(", ")}) AND changed < ?1`;
const FORGET_PAID = `DELETE FROM orders WHERE state NOT IN (${[...OPEN, ...UNPAID].map((state) => `'${state}'`).join(", ")})
  AND coalesce(paid, created) < ?1`;

/// С какого момента оплаченные заказы ещё хранятся в момент `now`: начало
/// года по Еревану, `KEEP_PAID_YEARS` лет назад. Оплаченный в 2026 году
/// хранится до конца 2031-го и удаляется 1 января 2032-го.
export function keptPaidSince(now) {
  const year = Number(yerevanDay(now).slice(0, 4));
  return Date.UTC(year - KEEP_PAID_YEARS, 0, 1) - YEREVAN_MS;
}

async function read(env, id) {
  return env.ORDERS.prepare(READ).bind(id).first();
}

/// Спросить шлюз о заказе и записать ответ. Возвращает заказ, каким он стал.
/// Заказ другого шлюза (тестового после боевого или наоборот) не
/// спрашивается: тот ответил бы «Order not found» или чужим заказом.
async function check(env, order, now) {
  if (order.gateway !== gateway(env)) return order;
  const by = order.bank_id === null ? { orderNumber: order.id } : { orderId: order.bank_id };
  const answer = await bank(env, "getOrderStatusExtended.do", { ...by, language: "en" });
  const step = paymentStep(order, answer, now) ?? {};
  const state = step.state ?? order.state;
  const { meta } = await env.ORDERS.prepare(SAVE).bind(
    state,
    step.bank_id ?? null,
    step.bank_status ?? null,
    step.action_code ?? null,
    step.bank_error ?? null,
    step.paid ?? null,
    now,
    order.id,
    order.state,
  ).run();
  if (meta.changes === 1) {
    if (step.state === "mismatch") console.error(`заказ ${order.id}: ответ шлюза не о нём или не та сумма`);
    return { ...order, ...step, state, checked: now };
  }
  // Записала не эта проверка — значит, другая успела раньше: заказ — из
  // базы. Перечитывается только так: у сверки на счету каждый подзапрос.
  return (await read(env, order.id)) ?? order;
}

/// Что видит страница о заказе: состояние, а у оплаченного — ключ, когда он
/// выдан, и `test`, если он подписан парой проб (программа его не примет).
/// Ссылка на чек (сессия 3) ляжет сюда же.
function shown(order) {
  const out = { state: order.state };
  if (order.state === "paid" && typeof order.license === "string") {
    out.key = order.license;
    if (order.key_by === "test") out.test = true;
  }
  return out;
}

async function create(request, env, url) {
  if (request.method !== "POST") return reply(405, { error: "method" }, { Allow: "POST" });
  if (!sameSite(request, url)) return reply(403, { error: "cross-site" });
  if (Number(request.headers.get("Content-Length") ?? 0) > MAX_BODY) return reply(413, { error: "too large" });
  const text = await capped(request, MAX_BODY);
  if (text === null) return reply(413, { error: "too large" });
  let input;
  try {
    input = JSON.parse(text);
  } catch {
    return reply(400, { error: "json" });
  }
  const order = orderFrom(input);
  if (order === "terms") return reply(409, { error: "terms" });
  if (typeof order === "string") return reply(400, { error: order });
  if (!configured(env)) return reply(503, { error: "not configured" });
  // Продлеваемый ключ — с подписью того, кому верит программа (а у заказа
  // тестового шлюза — и пары проб). Кончился он уже — не отказ: новый ключ
  // просто считается со дня выдачи (`keyTerm`). В заказ — его запись: при
  // выдаче подпись проверяется снова (`renewedUntil`).
  if (order.renew !== null && !(await signedBy(order.renew, trusted(keyClass(gateway(env)))))) {
    return reply(400, { error: "renew" });
  }
  const id = crypto.randomUUID().replaceAll("-", "");
  const now = Date.now();
  try {
    await env.ORDERS.prepare(INSERT)
      .bind(id, now, order.tin, order.plan, order.seats, order.amount, order.lang, order.terms, gateway(env),
        order.renew === null ? null : keyText(order.renew.fields, order.renew.signature))
      .run();
  } catch {
    return reply(503, { error: "storage" });
  }
  const back = `${url.origin}/api/order/${id}/back`;
  const seats = order.plan === "pro" ? ` ${order.seats} IE` : "";
  const answer = await bank(env, "register.do", {
    orderNumber: id,
    amount: String(order.amount),
    currency: DRAM,
    returnUrl: back,
    failUrl: back,
    description: `Kvartik ${order.plan === "pro" ? "Pro" : "Standard"}${seats}, 1 year`,
    language: order.lang,
    sessionTimeoutSecs: String(SESSION_SECS),
    // `pageView` не передаётся: `MOBILE` у магазина — 404 (тест 2026-11-30).
  });
  // Ответа нет — заказ остаётся `new`, и сверка узнает у шлюза по номеру,
  // заведён ли он; покупатель страницы оплаты не получил и пробует снова.
  if (answer === null) return reply(503, { error: "bank" });
  const code = bankError(answer);
  let pay = null;
  try {
    pay = new URL(answer.formUrl);
  } catch {}
  try {
    if (code !== 0 || typeof answer.orderId !== "string" || pay?.protocol !== "https:") {
      console.error(`заказ ${id}: register.do не завёл его — errorCode ${code}${code === 0 ? ", без orderId или https" : ""}`);
      await env.ORDERS.prepare(REFUSED).bind(id, code, Date.now()).run();
      return reply(502, { error: "bank" });
    }
    // Адрес оплаты отдаётся, только когда заказ записан заведённым: иначе
    // сверка могла бы назвать неудавшимся заказ, который покупатель оплатит.
    const { meta } = await env.ORDERS.prepare(REGISTERED).bind(id, answer.orderId, Date.now()).run();
    if (meta.changes !== 1) return reply(503, { error: "storage" });
  } catch {
    return reply(503, { error: "storage" });
  }
  return reply(200, { order: id, pay: pay.href });
}

/// Состояние заказа — и на вопрос страницы, и на возврат покупателя
/// (`/back`): страница после оплаты — сессия 3, а до неё возврат отвечает
/// так же. Оплаченному — ключ: выдаётся при первом таком вопросе (`issue`).
async function look(request, env, id, url) {
  if (request.method !== "GET" && request.method !== "HEAD") return reply(405, { error: "method" }, { Allow: "GET, HEAD" });
  if (!configured(env)) return reply(503, { error: "not configured" });
  try {
    let order = await read(env, id);
    if (order === null) return reply(404, { error: "not found" });
    const now = Date.now();
    if (OPEN.includes(order.state) && now - (order.checked ?? 0) >= CHECK_EVERY_MS) {
      order = await check(env, order, now);
    }
    if (order.state === "paid" && order.license === null) order = await issue(env, order, url, now);
    return reply(200, shown(order));
  } catch {
    return reply(503, { error: "storage" });
  }
}

async function api(request, env, url) {
  const match = ORDER.exec(url.pathname);
  if (match === null) return reply(404, { error: "not found" });
  const [, id] = match;
  return id === undefined ? create(request, env, url) : look(request, env, id, url);
}

/// Сверка зависших заказов — по расписанию (Worker `kvartik-orders`): открытые
/// старше `SETTLE_MS`, давно не спрошенные — первыми, не больше `BATCH`; без
/// окончательного ответа за `STALE_MS` и заказы другого шлюза — `stale`;
/// неоплаченные старше `KEEP_UNPAID_MS` и оплаченные старше `keptPaidSince`
/// — удаляются, первыми и отдельно: сбой сверки не держит срок хранения ՀՎՀՀ.
/// Возвращает, сколько спрошено, ушло в `stale` и удалено.
export async function reconcile(env, now) {
  const done = { checked: 0, stale: 0, forgotten: 0 };
  if (!configured(env)) return done;
  for (const [sql, since, what] of [
    [FORGET, now - KEEP_UNPAID_MS, "неоплаченных"],
    [FORGET_PAID, keptPaidSince(now), "оплаченных старше срока хранения"],
  ]) {
    try {
      done.forgotten += (await env.ORDERS.prepare(sql).bind(since).run()).meta.changes;
    } catch (error) {
      console.error(`сверка: удаление ${what} — ${error}`);
    }
  }
  const { results } = await env.ORDERS.prepare(DUE).bind(now - SETTLE_MS, BATCH).all();
  const here = gateway(env);
  for (const order of results) {
    try {
      if (now - order.created > STALE_MS || order.gateway !== here) {
        done.stale += (await env.ORDERS.prepare(STALE).bind(order.id, now, order.state).run()).meta.changes;
      } else {
        await check(env, order, now);
        done.checked += 1;
      }
    } catch (error) {
      // Один заказ не держит остальные: его спросит следующая сверка.
      console.error(`заказ ${order.id}: сверка — ${error}`);
    }
  }
  return done;
}

// --- Ключ лицензии (задача 90, этап 2, сессия 2 — 2026-12-03) ---
//
// Ключ, оплаченный картой, сервер выдаёт сам — только по оплате, которую
// подтвердил шлюз (`paid`: статус 2, сумма, валюта и номер заказа), — и
// подписывает его ключом сервера: отдельной парой Ed25519, а не парой автора
// (`license::SERVER_KEY`, решение человека 2026-11-23). Закрытый ключ —
// секретом Cloudflare `LICENSE_KEY` только у выкладки всем (64 шестнадцатеричных
// знака семени, как его пишет `kvartik-keygen pair`); кладёт его человек
// (Правила 9 и 13). Ключ — запись ядра (`license::Key`): поля, подписанные
// байты и base32 здесь — копия ядра, и что они пишут то же, держит тест
// `crates/app/tests/server.rs` по образцам `tools/deploy/orders/keys.json`.
//
// Настоящий ключ — только по заказу боевого шлюза (`LIVE_GATEWAYS`), на своём
// сайте (`SITE`) и только ключом, открытый ключ которого знает программа
// (`SERVER_PUBLIC`): подписанный проверяется им до записи. Заказ тестового
// шлюза — ключом пары проб (`TEST_SEED`): её закрытый ключ лежит в репозитории,
// а программа ей не верит (`license::TRUSTED`) — оплата тестовой картой на
// предпросмотре, открытом всем, настоящего ключа не даёт.
//
// Срок — как у `kvartik-keygen issue --renew` (условия, п. 4.1): день выдачи —
// день оплаты в Ереване; был в тот день действующий ключ того же тарифа на тот
// же ՀՎՀՀ — последний день «его последний плюс год», иначе — год со дня выдачи
// (`license::renewal_last`, `term_last`). Действующий — самый долгий из ключей,
// выданных сервером тем же ключом (база — его журнал), и ключа, который
// покупатель назвал в заказе (`renew`: ручные ключи продавца серверу иначе не
// видны; его подпись проверяется при заказе и снова при выдаче — подписью
// класса выдачи). Два заказа на один ՀՎՀՀ разом не продлевают одно и то же:
// запись ключа сверяет, что самый поздний ключ ՀՎՀՀ тот же, что при
// подсчёте, и опоздавший считает заново.
//
// Ключ подписывается, когда заказ открывают (`look`), а заказу, о котором
// шлюз давно не спрашивали, — только после нового вопроса (`stillPaid`):
// оплату мог отменить возврат. Адрес заказа — его номер, UUID v4, — и есть
// доступ к ключу, как ссылка на чек у VCR. Ответ — мимо кэша и без `Referer`
// (`reply`). Сверке по расписанию закрытый ключ не нужен — он только
// у функции сайта.

/// Начало подписанных байтов (`license::DOMAIN`).
const DOMAIN = "Kvartik license key\n";
/// Открытый ключ автора (`license::PUBLIC_KEY`): им подписаны ключи, которые
/// продавец выдаёт вручную, — продление и по ним.
const AUTHOR_PUBLIC = "5a4b379e0c5baf3986f54e8d5d3afa266109330846e42cfe6788b29a6ea396c1";
/// Открытый ключ сервера (`license::SERVER_KEY`; пару создал человек
/// 2026-12-03). `null` значило бы «пары нет» — настоящих ключей сервер тогда
/// не выдаёт.
const SERVER_PUBLIC = "2832d2e3bbde13012f9bbbe582a96444a0886780b2b9f32e9495c2ff59b41a59";
/// Закрытый ключ пары проб — тот же, что у тестов ядра (`license/tests.rs`,
/// семь в каждом байте): им подписываются ключи заказов тестового шлюза.
/// Не секрет и не авторский: программа его открытому ключу не верит.
const TEST_SEED = "0707070707070707070707070707070707070707070707070707070707070707";
/// Открытый ключ пары проб.
const TEST_PUBLIC = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";
/// Шлюзы, оплата у которых — настоящие деньги: адрес без пути, как `gateway`
/// заказа. Боевой адрес банк даст после одобрения сайта (этап 3), а тестовому
/// здесь не бывать — это держит тест `crates/app/tests/server.rs`.
const LIVE_GATEWAYS = [];
/// Сайт, на котором выдаются настоящие ключи: адреса выкладок
/// `<хэш>.kvartik.pages.dev` открыты всем.
const SITE = "kvartik.com";
/// Срок тарифа, месяцев (`license::TERM_MONTHS`).
const TERM_MONTHS = 12;
/// Ереван — UTC+4: день выдачи — по нему, как у `kvartik-keygen` (`today`).
const YEREVAN_MS = 4 * 3600_000;
/// Записи ключа — не длиннее: у ключа 149 знаков с дефисами.
const MAX_KEY_TEXT = 200;
/// Попыток записать ключ, когда разом выдавался другой ключ того же ՀՎՀՀ.
const ISSUE_TRIES = 3;
/// PrivateKeyInfo PKCS #8 ключа Ed25519 без семени (RFC 8410, раздел 7):
/// закрытый ключ WebCrypto берёт только так или JWK, а сырым — нет.
const PKCS8_ED25519 = "302e020100300506032b657004220420";
/// Знаки base32 по RFC 4648 (`license::ALPHABET`).
const BASE32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
/// Тариф байтом ключа (`license::Plan::byte`).
const PLAN_BYTE = { standard: 1, pro: 2 };

function hexBytes(hex) {
  return Uint8Array.from(hex.match(/../g) ?? [], (pair) => parseInt(pair, 16));
}

function joined(...parts) {
  const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
}

function two(number) {
  return String(number).padStart(2, "0");
}

/// Дней в месяце `month` (с 1) года `year` — счётом, а не `Date`: тот
/// считает годы до 100 годами 19xx.
function daysIn(year, month) {
  if (month === 2) return year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0) ? 29 : 28;
  return [4, 6, 9, 11].includes(month) ? 30 : 31;
}

/// День `ГГГГ-ММ-ДД` — или `null`, если такого нет в календаре ядра
/// (`Date::new`: годы 1–9999).
function isoDay(year, month, day) {
  if (!(year >= 1 && year <= 9999 && month >= 1 && month <= 12 && day >= 1 && day <= daysIn(year, month))) return null;
  return `${String(year).padStart(4, "0")}-${two(month)}-${two(day)}`;
}

function parts(iso) {
  return iso.split("-").map(Number);
}

/// `Date::add_days`. `setUTCFullYear` берёт год как есть, а лишние дни
/// переносит в следующие месяцы сам.
function addDays(iso, days) {
  const [year, month, day] = parts(iso);
  const at = new Date(0);
  at.setUTCFullYear(year, month - 1, day + days);
  return isoDay(at.getUTCFullYear(), at.getUTCMonth() + 1, at.getUTCDate());
}

/// `Date::add_months`: последний день месяца остаётся последним днём,
/// а дня, которого в месяце нет, — тоже последний: 2027-02-28 плюс год —
/// 2028-02-29.
export function addMonths(iso, months) {
  const [year, month, day] = parts(iso);
  const index = year * 12 + (month - 1) + months;
  const [toYear, toMonth] = [Math.floor(index / 12), (index % 12) + 1];
  if (toYear > 9999) return null;
  const last = daysIn(toYear, toMonth);
  return isoDay(toYear, toMonth, day === daysIn(year, month) || day > last ? last : day);
}

/// Последний день ключа, продлевающего ключ с последним днём `last`
/// (`license::renewal_last`).
export function renewalLast(last) {
  return addMonths(last, TERM_MONTHS);
}

/// Последний день ключа без действующего — день перед годовщиной выдачи
/// (`license::term_last`).
export function termLast(issued) {
  const eve = addDays(issued, -1);
  return eve === null ? null : renewalLast(eve);
}

/// День момента `ms` в Ереване.
export function yerevanDay(ms) {
  return new Date(ms + YEREVAN_MS).toISOString().slice(0, 10);
}

/// Срок ключа, оплаченного в момент `paid`: день выдачи и последний день.
/// `base` — последний день самого долгого действующего ключа того же тарифа
/// на тот же ՀՎՀՀ (`null` — нет): шёл он в день оплаты — продление.
export function keyTerm(paid, base) {
  const issued = yerevanDay(paid);
  const until = base !== null && base >= issued ? renewalLast(base) : termLast(issued);
  return { issued, until };
}

/// Поля ключа в байтах — таблица шапки `license.rs`: с местами — версия 2.
export function keyFields({ tin, plan, issued, until, seats }) {
  const number = Number(tin);
  const bytes = [seats === null ? 1 : 2, (number >>> 24) & 255, (number >>> 16) & 255, (number >>> 8) & 255, number & 255];
  bytes.push(PLAN_BYTE[plan]);
  for (const day of [issued, until]) {
    const [year, month, date] = parts(day);
    bytes.push(year >> 8, year & 255, month, date);
  }
  if (seats !== null) bytes.push(seats);
  return Uint8Array.from(bytes);
}

/// Подписанные байты ключа: `DOMAIN` и поля (`license::Key::message`).
export function signedBytes(fields) {
  return joined(new TextEncoder().encode(DOMAIN), fields);
}

/// Запись ключа: base32 без `=` группами по пять через дефис (`Key::text`).
export function keyText(fields, signature) {
  let plain = "";
  let [buffer, bits] = [0, 0];
  for (const byte of joined(fields, signature)) {
    buffer = (buffer << 8) | byte;
    bits += 8;
    while (bits >= 5) {
      bits -= 5;
      plain += BASE32[(buffer >> bits) & 31];
    }
    buffer &= (1 << bits) - 1;
  }
  if (bits > 0) plain += BASE32[(buffer << (5 - bits)) & 31];
  return plain.match(/.{1,5}/g).join("-");
}

/// Ключ из записи — поля и подпись — или `null`: не ключ, новее или не так,
/// как пишет ядро (`Key::parse`). Регистр, пробелы и дефисы не важны.
export function parseKey(text) {
  if (typeof text !== "string" || text.length > MAX_KEY_TEXT) return null;
  const bytes = [];
  let [buffer, bits] = [0, 0];
  for (const letter of text.replace(/[\s\-‐‑–—]/g, "").toUpperCase()) {
    const value = BASE32.indexOf(letter);
    if (value < 0) return null;
    buffer = (buffer << 5) | value;
    bits += 5;
    if (bits >= 8) {
      bits -= 8;
      bytes.push((buffer >> bits) & 255);
      buffer &= (1 << bits) - 1;
    }
  }
  if (bits >= 5 || buffer !== 0) return null;
  const size = bytes[0] === 1 ? 14 : bytes[0] === 2 ? 15 : 0;
  if (size === 0 || bytes.length !== size + 64) return null;
  const number = bytes[1] * 2 ** 24 + bytes[2] * 2 ** 16 + bytes[3] * 2 ** 8 + bytes[4];
  const plan = bytes[5] === 1 ? "standard" : bytes[5] === 2 ? "pro" : null;
  const day = (at) => isoDay(bytes[at] * 256 + bytes[at + 1], bytes[at + 2], bytes[at + 3]);
  const [issued, until] = [day(6), day(10)];
  const seats = size === 15 ? bytes[14] : null;
  const seated = seats === null || (plan === "pro" && seats > 0);
  if (number > 99_999_999 || plan === null || issued === null || until === null || issued > until || !seated) return null;
  return {
    tin: String(number).padStart(8, "0"), plan, issued, until, seats,
    fields: Uint8Array.from(bytes.slice(0, size)), signature: Uint8Array.from(bytes.slice(size)),
  };
}

/// Сходится ли подпись `signature` над `message` с открытым ключом `publicHex`.
async function verified(publicHex, signature, message) {
  try {
    const key = await crypto.subtle.importKey("raw", hexBytes(publicHex), { name: "Ed25519" }, false, ["verify"]);
    return await crypto.subtle.verify({ name: "Ed25519" }, key, signature, message);
  } catch {
    return false;
  }
}

/// Подписан ли ключ `key` ([`parseKey`]) одним из открытых ключей `signers`.
export async function signedBy(key, signers) {
  for (const signer of signers) {
    if (await verified(signer, key.signature, signedBytes(key.fields))) return true;
  }
  return false;
}

/// Подпись `message` семенем `seedHex` — и только если она сходится
/// с открытым ключом `publicHex`: семя, положенное не той пары, ключа не даёт
/// (как `kvartik-keygen`: «закрытый ключ не от этой сборки»). `null` — нет.
export async function signed(seedHex, publicHex, message) {
  const seed = typeof seedHex === "string" ? seedHex.trim().toLowerCase() : "";
  if (!/^[0-9a-f]{64}$/.test(seed)) return null;
  try {
    const key = await crypto.subtle.importKey("pkcs8", hexBytes(PKCS8_ED25519 + seed), { name: "Ed25519" }, false, ["sign"]);
    const signature = new Uint8Array(await crypto.subtle.sign({ name: "Ed25519" }, key, message));
    return (await verified(publicHex, signature, message)) ? signature : null;
  } catch {
    return null;
  }
}

/// Чьим ключом подписываются ключи заказов шлюза `gateway`: `server` — боевого,
/// `test` — остальных.
function keyClass(gateway) {
  return LIVE_GATEWAYS.includes(gateway) ? "server" : "test";
}

/// Открытые ключи, которыми проверяется ключ, названный в заказе для
/// продления: по заказу боевого шлюза — те, которым верит программа, а по
/// тестовому — и пара проб.
function trusted(cls) {
  const real = [AUTHOR_PUBLIC, SERVER_PUBLIC].filter((key) => key !== null);
  return cls === "server" ? real : [...real, TEST_PUBLIC];
}

/// Чем подписать ключ заказа `order` на сайте `url`: настоящий ключ — только
/// на своём сайте, с секретом и известным программе открытым ключом; `null` —
/// ключа здесь не выдать (заказ ждёт).
function keySigner(order, url, env) {
  if (keyClass(order.gateway) === "test") return { cls: "test", seed: TEST_SEED, public: TEST_PUBLIC };
  if (url.hostname !== SITE || SERVER_PUBLIC === null || typeof env.LICENSE_KEY !== "string") return null;
  return { cls: "server", seed: env.LICENSE_KEY, public: SERVER_PUBLIC };
}

const KEYS_OF = `SELECT max(key_until) AS last FROM orders
  WHERE tin = ?1 AND plan = ?2 AND key_by = ?3 AND license IS NOT NULL`;
// Ключ записывается, только если самый поздний последний день ключей того же
// ՀՎՀՀ, тарифа и подписи — тот же, что при подсчёте: подзапрос и запись —
// одна инструкция SQLite, а D1 исполняет их по одной. Каждая выдача сдвигает
// его вперёд — новый ключ кончается позже основы, от которой посчитан, —
// и двое разом не продлят одно и то же: опоздавший считает заново. Число
// ключей так не сверить: сверка удаляет оплаченные заказы старше срока
// хранения, и удалённый старый с выданным разом новым вернули бы число
// прежним (ревью сессии 2).
const KEYED = `UPDATE orders SET key_by = ?2, key_issued = ?3, key_until = ?4, license = ?5
  WHERE id = ?1 AND state = 'paid' AND license IS NULL
    AND (SELECT max(key_until) FROM orders WHERE tin = ?6 AND plan = ?7 AND key_by = ?2 AND license IS NOT NULL) IS ?8`;
const RECHECKED = "UPDATE orders SET checked = ?2 WHERE id = ?1 AND state = 'paid'";
const UNDONE = `UPDATE orders SET state = ?2, bank_status = ?3, checked = ?4, changed = ?4
  WHERE id = ?1 AND state = 'paid' AND license IS NULL`;

/// Последний день ключа, который покупатель назвал в заказе (`renews` —
/// запись ключа), если его подпись — одного из тех, кому верит выдача класса
/// `cls`, а ՀՎՀՀ и тариф — заказа; иначе `null`. Подпись проверена и при
/// заказе, но классом того дня: шлюз заказа мог стать боевым между заказом
/// и выдачей, и ключ пары проб дал бы основу настоящему ключу (ревью
/// сессии 2).
async function renewedUntil(order, cls) {
  if (typeof order.renews !== "string") return null;
  const key = parseKey(order.renews);
  if (key !== null && key.tin === order.tin && key.plan === order.plan && (await signedBy(key, trusted(cls)))) return key.until;
  console.error(`заказ ${order.id}: ключ продления не подписан тем, кому верит выдача, — срок со дня выдачи`);
  return null;
}

/// Оплачен ли заказ и сейчас — перед выдачей ключа заказу, о котором шлюз
/// не спрашивали дольше `CHECK_EVERY_MS`: `paid` — состояние конечное, сверка
/// его больше не спрашивает, а оплату после неё мог отменить возврат (4) или
/// отмена (3), и ключ получил бы тот, кому деньги вернули (ревью сессии 2).
/// Возвращает заказ, каким он стал, и можно ли выдавать: шлюз молчит или
/// ответил не о нём — нельзя, заказ ждёт; заказ другого шлюза не спросить —
/// тоже ждёт.
async function stillPaid(env, order, now) {
  if (now - (order.checked ?? 0) < CHECK_EVERY_MS) return { order, ok: true };
  if (order.gateway !== gateway(env)) return { order, ok: false };
  const by = order.bank_id === null ? { orderNumber: order.id } : { orderId: order.bank_id };
  const answer = await bank(env, "getOrderStatusExtended.do", { ...by, language: "en" });
  if (answer === null || bankError(answer) !== 0 || answer.orderNumber !== order.id) return { order, ok: false };
  if (answer.orderStatus === 2 && answer.amount === order.amount && answer.currency === DRAM) {
    await env.ORDERS.prepare(RECHECKED).bind(order.id, now).run();
    return { order: { ...order, checked: now }, ok: true };
  }
  const state = answer.orderStatus === 4 ? "refunded" : answer.orderStatus === 3 ? "cancelled" : null;
  if (state === null) return { order, ok: false };
  const { meta } = await env.ORDERS.prepare(UNDONE).bind(order.id, state, answer.orderStatus, now).run();
  if (meta.changes === 1) return { order: { ...order, state, bank_status: answer.orderStatus, checked: now, changed: now }, ok: false };
  return { order: (await read(env, order.id)) ?? order, ok: false };
}

/// Выдать ключ оплаченному заказу `order` на сайте `url`. Возвращает заказ,
/// каким он стал; ключа не вышло — заказ прежний, и его выдаст следующий
/// вопрос.
async function issue(env, order, url, now) {
  const by = keySigner(order, url, env);
  if (by === null) return order;
  const paid = await stillPaid(env, order, now);
  if (!paid.ok) return paid.order;
  order = paid.order;
  const named = await renewedUntil(order, by.cls);
  for (let attempt = 0; attempt < ISSUE_TRIES; attempt += 1) {
    const counted = await env.ORDERS.prepare(KEYS_OF).bind(order.tin, order.plan, by.cls).first();
    const base = [counted?.last ?? null, named].filter((day) => day !== null).sort().at(-1) ?? null;
    const { issued, until } = keyTerm(order.paid, base);
    if (until === null) return order;
    const fields = keyFields({ tin: order.tin, plan: order.plan, issued, until, seats: order.plan === "pro" ? order.seats : null });
    const signature = await signed(by.seed, by.public, signedBytes(fields));
    if (signature === null) {
      console.error(`заказ ${order.id}: ключ не подписан — секрет не той пары или не семя`);
      return order;
    }
    const text = keyText(fields, signature);
    const { meta } = await env.ORDERS.prepare(KEYED)
      .bind(order.id, by.cls, issued, until, text, order.tin, order.plan, counted?.last ?? null)
      .run();
    if (meta.changes === 1) return { ...order, key_by: by.cls, key_issued: issued, key_until: until, license: text };
    const fresh = await read(env, order.id);
    if (fresh === null || fresh.license !== null || fresh.state !== "paid") return fresh ?? order;
    order = fresh;
  }
  return order;
}

// --- Чек за оплату картой: модель под VCR (задача 90; вызов — сессия 3) ---
//
// Чек выписывает VCR (`https://vcr.am/api/v1/sales`, решение человека
// 2026-11-30), за одним trait с запасным путём через ՊԵԿ. Здесь — его
// состояния в заказе и правила по ответу VCR от 01.12 и его OpenAPI
// (`/api/v1/openapi.json`, сверено 2026-12-03):
// - ключ повтора `Idempotency-Key` (UUID) записывается в заказ до вызова
//   (`claimReceipt`) — одним сравнением с прежним состоянием и ключом:
//   разом отправить могли бы возврат покупателя и сверка;
// - повтор с тем же ключом — только когда ответа не было и только
//   `SAME_KEY_MS` после отправки: VCR помнит за ключом любой ответ, кроме
//   500 и ошибки проверки, а повтор отдаёт его (`Idempotent-Replay: true`);
//   но после 500 тот же ключ до 6 минут отвечает 409, а потом запрос
//   «runs again» — и невидимый 500 с сохранённой продажей дал бы с тем же
//   ключом второй чек (ревью сессии 1). Позже — сверить список продаж;
// - 409 без `pending` — запрос с этим ключом ещё идёт или заперт после 500:
//   «unclear», не повторять;
// - 502 с `pending.mayResubmit: true` — ՊԵԿ ничего не зарегистрировал:
//   отправить заново с новым ключом; `false` — только опрос `statusUrl`,
//   иначе два чека на одну оплату;
// - «чек ждёт налоговую» (`tax_wait`), пока `receiptUrl` пустой: продажа
//   у VCR сохранена, а ՊԵԿ её ещё не принял (`srcStatus` `pending`);
// - 409 с `pending` — отказ ՊԵԿ по существу, `needs_decision` — неотправленная
//   продажа, которую VCR сам не пошлёт (позднее досылание у организации
//   выключено), 400, 404 и 422 — ошибка запроса, `MAX_RECEIPT_TRIES`
//   отправок без чека: «stuck» с причиной, решает человек;
// - 500 — «unclear»: продажа могла сохраниться, и до новой отправки — сверить
//   список продаж (сессия 3).
//
// Состояния `receipt`: `none` — не начат, `sending` — ключ записан, ответа
// не видели, `resubmit` — отправить снова с новым ключом, `tax_wait`,
// `unclear`, `issued` — ссылка на чек есть, `stuck`.

/// Отправок одного чека не больше: 401, 403 и 502 без `pending` иначе
/// повторялись бы без конца. Дальше — «stuck» с причиной, а не тишина.
const MAX_RECEIPT_TRIES = 10;
/// Тот же ключ — не позже этого после отправки: 500 запирает ключ на 6 минут,
/// а потом VCR исполняет запрос снова (OpenAPI, `Idempotency-Key`, 2026-12-03).
const SAME_KEY_MS = 5 * 60_000;
/// Причина «stuck» — словами VCR, не длиннее.
const MAX_RECEIPT_ERROR = 300;

/// Что делать с чеком заказа к моменту `now`: `{ act: "send", key }` —
/// отправить продажу с этим ключом (`null` — новым, записать до вызова),
/// `{ act: "poll", sale }` — спросить продажу, `{ act: "list" }` — сверить
/// список продаж, `{ act: "none" }` — ничего.
export function receiptPlan(order, now) {
  if (order.state !== "paid") return { act: "none" };
  switch (order.receipt) {
    case "none":
    case "resubmit":
      return { act: "send", key: null };
    case "sending":
      return now - order.receipt_sent < SAME_KEY_MS ? { act: "send", key: order.receipt_key } : { act: "list" };
    case "tax_wait":
      return { act: "poll", sale: order.sale_id };
    case "unclear":
      return { act: "list" };
    default:
      return { act: "none" };
  }
}

/// Ключ повтора — в заказ до вызова. Новый ключ (`plan.key === null`) — UUID;
/// записывает его только тот, кто застал прежнее состояние, ключ и момент
/// отправки: опоздавший получает `null` и перечитывает заказ, — и двух
/// отправок разом с одним ключом нет тоже. После `MAX_RECEIPT_TRIES`
/// отправок — «stuck» с причиной и `null`. Возвращает ключ для
/// `Idempotency-Key`.
export async function claimReceipt(db, order, now) {
  const plan = receiptPlan(order, now);
  if (plan.act !== "send") return null;
  const same = "WHERE id = ?1 AND state = 'paid' AND receipt = ?4 AND receipt_key IS ?5 AND receipt_sent IS ?6";
  if (order.receipt_tries >= MAX_RECEIPT_TRIES) {
    await db.prepare(`UPDATE orders SET receipt = 'stuck', receipt_error = ?2, changed = ?3 ${same}`)
      .bind(order.id, `${order.receipt_tries} отправок без чека`, now, order.receipt, order.receipt_key, order.receipt_sent)
      .run();
    return null;
  }
  const key = plan.key ?? crypto.randomUUID();
  const { meta } = await db.prepare(`UPDATE orders SET receipt = 'sending', receipt_key = ?2,
      receipt_tries = receipt_tries + 1, receipt_sent = ?3, changed = ?3 ${same}`)
    .bind(order.id, key, now, order.receipt, order.receipt_key, order.receipt_sent).run();
  return meta.changes === 1 ? key : null;
}

function receiptError(status, body) {
  const words = typeof body?.error === "string" ? body.error : "";
  const code = typeof body?.code === "string" ? ` [${body.code}]` : "";
  return `${status}${code} ${words}`.slice(0, MAX_RECEIPT_ERROR);
}

/// Новое состояние чека по ответу VCR: `answer` — `null` (ответа нет: сеть,
/// срок) или `{ status, body }` — код HTTP и JSON ответа на продажу (`POST
/// /api/v1/sales`) или на опрос (`GET /api/v1/sales/{id}`, `poll: true`).
/// Возвращает поля для записи или `null` — ничего не менять.
export function receiptStep(answer, poll = false) {
  if (answer === null) return null;
  const { status, body } = answer;
  const pending = body?.pending;
  const pendingSale = Number.isInteger(pending?.id) ? String(pending.id) : null;
  if (poll) {
    if (status !== 200) return status === 404 ? { receipt: "stuck", receipt_error: receiptError(status, body) } : null;
    switch (body?.srcStatus) {
      case "accepted":
        return typeof body.receiptUrl === "string" && body.receiptUrl.startsWith("https://")
          ? { receipt: "issued", receipt_url: body.receiptUrl }
          : null;
      case "pending":
        return { receipt: "tax_wait" };
      case "rejected":
      case "needs_decision":
        return { receipt: "stuck", receipt_error: `srcStatus ${body.srcStatus}` };
      default:
        return null;
    }
  }
  if (status === 200) {
    const sale = Number.isInteger(body?.saleId) ? String(body.saleId) : null;
    if (sale === null) return null;
    return typeof body.receiptUrl === "string" && body.receiptUrl.startsWith("https://")
      ? { receipt: "issued", sale_id: sale, receipt_url: body.receiptUrl }
      : { receipt: "tax_wait", sale_id: sale };
  }
  if (status === 502) {
    if (pending === undefined) return { receipt: "resubmit" };
    if (pendingSale === null) return null;
    return pending.mayResubmit === true
      ? { receipt: "resubmit", sale_id: pendingSale }
      : { receipt: "tax_wait", sale_id: pendingSale };
  }
  if (status === 409) {
    return pending === undefined
      ? { receipt: "unclear", receipt_error: receiptError(status, body) }
      : { receipt: "stuck", sale_id: pendingSale, receipt_error: receiptError(status, body) };
  }
  if (status === 500) return { receipt: "unclear", receipt_error: receiptError(status, body) };
  if (status === 401 || status === 403) return { receipt: "resubmit", receipt_error: receiptError(status, body) };
  return { receipt: "stuck", receipt_error: receiptError(status, body) };
}

/// Записать ответ VCR — только если чек всё ещё ждёт ответа на этот ключ
/// (продажа) или на эту продажу (опрос). Возвращает, записан ли он.
export async function saveReceipt(db, order, key, answer, now, poll = false) {
  const step = receiptStep(answer, poll);
  if (step === null) return false;
  const { meta } = await db.prepare(`UPDATE orders SET receipt = ?2,
      sale_id = coalesce(?3, sale_id), receipt_url = coalesce(?4, receipt_url),
      receipt_error = coalesce(?5, receipt_error), receipt_checked = ?6, changed = ?6
    WHERE id = ?1 AND receipt = ?7 AND receipt_key IS ?8`)
    .bind(order.id, step.receipt, step.sale_id ?? null, step.receipt_url ?? null, step.receipt_error ?? null, now,
      poll ? "tax_wait" : "sending", key)
    .run();
  return meta.changes === 1;
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (WASM.test(url.pathname) && env.ASSETS) return precompressed(request, env, url);
    if (url.pathname.startsWith("/api/")) return api(request, env, url);
    // Сюда приходят только wasm и `/api/*` (`_routes.json`), но в «advanced
    // mode» функция отвечает за все адреса, а файлы сайта отдаёт `env.ASSETS`
    // (docs Cloudflare, Pages Functions, «Advanced mode», сверено 2026-11-18):
    // не учти хостинг `_routes.json` — сайт отдавался бы файлами, как без
    // функции, а не ответом 404 на каждую страницу.
    if (env.ASSETS) return env.ASSETS.fetch(request);
    return new Response("not found", {
      status: 404,
      headers: { "Content-Type": "text/plain; charset=utf-8", "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff" },
    });
  },

  // Сверка по расписанию — только у Worker `kvartik-orders`: функцию Pages
  // расписание не зовёт.
  async scheduled(controller, env) {
    const done = await reconcile(env, Date.now());
    console.log(`сверка заказов: ${JSON.stringify(done)}`);
  },
};
