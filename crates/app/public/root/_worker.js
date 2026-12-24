// Функция сайта Kvartik — функция Cloudflare Pages на своём домене,
// «advanced mode»: файл `_worker.js` в корне выкладки (docs Cloudflare, Pages
// Functions, «Advanced mode», сверено 2026-11-18). Зовут её только адреса
// wasm программы `/app/*.wasm` (задача 109) и заказов ключей `/api/*`
// (задача 90) — `_routes.json` рядом: остальной сайт Pages отдаёт файлами,
// мимо неё и бесплатно, как раньше. Заголовки `_headers` к её ответам Pages не
// применяет (docs Cloudflare, Pages, «Headers», сверено 2026-11-18) — свои
// она ставит сама. С задачи 179 у неё есть учётная запись покупателя —
// почта, пароль и cookie сессии, — но только у выкладки, где её включила
// настройка `ACCOUNTS` (ниже, «Учётная запись покупателя»); до запуска на
// kvartik.com её нет.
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
// (сессия 2 — ниже, «Ключ лицензии»), и выписывает чек через VCR (сессия 3 —
// ниже, «Чек за оплату картой»). Заказ шлёт форма страницы «Купить», а
// покупателя после шлюза адрес возврата ведёт на страницу заказа его языка
// (`ORDER_PAGES`, номер — во фрагменте адреса): её пишет сборка из таблицы
// строк, а ключ, состояние и ссылку на чек она берёт у `/api/order/<номер>`.
// Без базы и секретов шлюза (`EPG_URL`, `EPG_USER`, `EPG_PASSWORD`) — 503
// «not configured»: их заводит человек (отчёт сессии 1); проверка тела —
// раньше, и неверный заказ — 400 и без них.
//
// Где заказы принимаются (`accepting`, сессия 3): на своём домене — только
// боевым шлюзом, на адресах проверки — только тестовым. Иначе покупатель
// kvartik.com попал бы на тестовую страницу оплаты, а оплата настоящей картой
// на предпросмотре осталась бы без ключа (настоящий ключ — только на своём
// домене). Пока боевого шлюза нет (`LIVE_GATEWAYS` пуст), kvartik.com заказов
// не принимает, и кнопка оплаты на «Купить» остаётся выключенной: её
// включает скрипт страницы, только когда `GET /api/order` ответил `open`.
//
// О покупателе — только ՀՎՀՀ — ключ выдаётся на него (условия, п. 4.1,
// `license::Key`), — на кого чек (ՀՎՀՀ покупателя или «частное лицо»; решение
// человека 2026-12-21), тариф, число мест, сумма, язык страницы оплаты
// и редакция условий, с которой он согласился (предложение агента; решение
// человека 2026-12-03), а кроме них — ответы шлюза, выданный ключ и последний
// день ключа, который покупатель продлевает. Ни имени, ни почты, ни телефона,
// ни IP, ни данных карты — карту вводят на странице шлюза. Неоплаченный заказ
// удаляется через `KEEP_UNPAID_MS` после последнего изменения, оплаченный —
// через `KEEP_PAID_YEARS` лет после конца года оплаты (`keptPaidSince`).

// Хэш пароля учётной записи покупателя (задача 179) — scrypt Node: у Workers
// `node:crypto` есть без флага с датой рантайма от 2026-08-04 (шапка раздела
// «Учётная запись покупателя»), а в Node, где функцию проверяют тесты, — свой.
import { scrypt, timingSafeEqual } from "node:crypto";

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

/// Адреса заказов: `/api/order` — новый заказ (POST) и принимает ли сайт
/// заказы (GET), `/api/order/<номер>` — его состояние, `/api/order/<номер>/back`
/// — возврат покупателя со шлюза (`returnUrl` и `failUrl`: шлюз дописывает
/// к нему `?lang=…&orderId=…`, тест 2026-11-30, — сервер их не читает,
/// а спрашивает шлюз сам) и переход на страницу заказа.
const ORDER = /^\/api\/order(?:\/([0-9a-f]{32})(\/back)?)?$/;
/// Страница заказа своего языка — `release::buy_path` и `order/` (сверяет
/// тест `crates/app/tests/server.rs`). Номер заказа — во фрагменте адреса:
/// ни в журнал запросов, ни в `Referer` он не уходит, а адрес заказа — доступ
/// к его ключу.
const ORDER_PAGES = { hy: "/buy/order/", ru: "/ru/buy/order/", en: "/en/buy/order/" };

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
/// Покупатель — частное лицо: слово столбца `buyer_tin` заказа. Пусто там
/// значит другое — о чеке не спрашивали (`receiptTin`).
const INDIVIDUAL = "individual";
/// Редакция условий лицензии, с которой соглашается покупатель, — та, что на
/// сайте (`docs/legal/terms.*.md`, строка редакции; тот же тест). Страница
/// с прежней — 409: перезагрузить и согласиться с новой.
const TERMS = "2026-12-24";
/// Языки страницы оплаты шлюза — у магазина есть все три (тест 2026-11-30);
/// коды — `i18n::Lang::code`.
const LANGS = ["hy", "ru", "en"];
/// Драм по ISO 4217 — валюта заказа и ответа шлюза.
const DRAM = "051";
/// Тело заказа — сотня байт; остальное — поле ключа, куда вставили не ключ:
/// 200 букв кириллицей — 400 байт, и ответ на них — «renew», а не «too large»
/// (самое длинное тело формы — 510 байт).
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
/// вопрос шлюзу и запись, плюс выбор и два удаления: 3 + 15 × 2 = 33; чеки
/// (`RECEIPT_BATCH`, сессия 3) — выбор, три вопроса о кассе при первом
/// вызове и не больше трёх на чек: 33 + 1 + 3 + 3 × 3 = 46; письмо продавцу
/// (`tellSeller`, задача 180) — не больше одного за сверку: выбор, письмо
/// и отметка, 49; учётные записи — ещё вопрос (`ACCOUNTS_BUSY`), 50. Касса
/// отказала после двух выписанных чеков — 51: лишним окажется этот вопрос,
/// последний, и его сбой ловит `chores`.
const BATCH = 15;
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
/// Предел частоты новых заказов (ревью сессии 1; сессия 3): каждый заказ —
/// вопрос шлюзу паролем магазина и ՀՎՀՀ в базе на 30 дней, а адрес заказа
/// открыт всем — и на `<хэш>.kvartik.pages.dev`, куда правило зоны
/// `kvartik.com` не достаёт. Поэтому предел — в самой функции, в той же
/// инструкции, что пишет заказ (`INSERT`): двое разом его не перешагнут.
/// На один ՀՎՀՀ — не больше `TIN_ORDERS` за `TIN_WINDOW_MS`: покупатель,
/// у которого не прошла карта, пробует снова два-три раза. Всего — не больше
/// `ORDERS` за `WINDOW_MS`: Kvartik продаёт несколько ключей в день, и поток
/// с выдуманными ՀՎՀՀ встанет на 30 заказах, а не на тысячах. Цена — поток
/// остановит и настоящих покупателей на эти минуты: тогда ответ 429 говорит
/// «попробуйте позже», а на kvartik.com к запуску — ещё правило зоны по IP
/// (шаги человеку, этап 3). IP функция не хранит и не считает (о покупателе —
/// только ՀՎՀՀ, решение человека 2026-12-03).
const TIN_ORDERS = 5;
const TIN_WINDOW_MS = 60 * 60_000;
const ORDERS = 30;
const WINDOW_MS = 10 * 60_000;

/// Состояния оплаты. Открытые — ждут ответа шлюза; остальные он не меняет.
/// `new` — записан, `register.do` не ответил; `registered` — у шлюза,
/// покупатель на странице оплаты; `paid` — статус 2, сумма и валюта заказа;
/// `declined` — отказ (6), `expired` — срок страницы (6, −2007),
/// `cancelled` — отмена (3), `refunded` — возврат (4), `failed` — шлюз заказ
/// не завёл; `mismatch` — статус 2 с чужой суммой или номером и `stale` —
/// без окончательного ответа: их смотрит человек, ключ по ним не выдаётся.
const OPEN = ["new", "registered"];
const UNPAID = ["failed", "declined", "cancelled", "expired"];
/// Все состояния оплаты, что видит страница заказа (`shown`): у каждого —
/// свой блок там (`STATES` в `crates/app/site/landing.js`; держит тест
/// `the_order_page_knows_every_state_of_the_server` в `crates/sw/src/landing.rs`).
const STATES = [...OPEN, "paid", ...UNPAID, "refunded", "mismatch", "stale"];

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

/// Принимает ли сайт `url` заказы сейчас (сессия 3): на своём домене (`SITE`)
/// — только боевым шлюзом, на адресах проверки — только тестовым (шапка
/// файла). Без базы и шлюза — нет.
export function accepting(env, url) {
  return configured(env) && (url.hostname === SITE) === LIVE_GATEWAYS.includes(gateway(env));
}

/// Тело запроса или ответа текстом — не длиннее `max` байт, читая не дальше
/// предела: `Content-Length` может не быть (поток частями), и `text()`
/// прочёл бы в память всё, что пришлёт кто угодно (ревью сессии 1) — и тело
/// ответа шлюза или VCR тоже (ревью сессии 3). Длиннее — `null`.
async function capped(request, max) {
  if (Number(request.headers.get("Content-Length") ?? 0) > max) return null;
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

/// ՀՎՀՀ ли это — восемь цифр, и не ՀՎՀՀ подарочного ключа. Восьмая цифра —
/// контрольная (НК, ст. 287, ч. 4), и формула у неё есть, но называет её касса
/// VCR, а не закон, и у новых номеров она не сходится — отказ по ней пришёлся
/// бы и по настоящему покупателю (числа — шапка `model/tin.rs` ядра, где
/// `Tin::parse` смотрит тоже только цифры).
function isTin(value) {
  return typeof value === "string" && /^\d{8}$/.test(value) && value !== NO_TIN;
}

/// На чей ՀՎՀՀ чек заказа — или `null`: частному лицу. Один ответ и чеку
/// (`saleBody`), и странице заказа, и «Моим покупкам» (`shown`): разойтись им
/// нечем. Пусто — заказ сделан до вопроса о чеке (миграция
/// `0005_buyer_tin.sql`): его чек — на ՀՎՀՀ ключа, как тогда, — и повтор
/// отправки тем же ключом повтора несёт то же тело.
export function receiptTin(order) {
  if (order.buyer_tin === INDIVIDUAL) return null;
  return order.buyer_tin ?? order.tin;
}

/// Цена заказа в лумах.
export function price(plan, seats) {
  return plan === "pro" ? seats * PRO_SEAT_PRICE : PRICE;
}

/// Заказ из тела запроса страницы «Купить» — или слово, почему его нет.
/// Тело: `{"tin":"<8 цифр>","buyer_tin":"<8 цифр>"|null,"plan":"standard"|"pro",
/// "seats":<10–100, у «Pro»>,"lang":"hy"|"ru"|"en","terms":"<редакция
/// условий>","renew":"<ключ>"}`; `tin` — на кого ключ, `buyer_tin` — на кого
/// чек: ՀՎՀՀ покупателя — ИП или организации — или `null`, когда покупает
/// частное лицо. Без него заказа нет: чек нельзя выписать наугад, а страница
/// без этого вопроса — прежняя. `renew` — по желанию: действующий ключ того же
/// тарифа на тот же ՀՎՀՀ, который покупатель продлевает (условия, п. 4.1), —
/// его подпись проверяет `create`. Ключ сверх него не нужен: срок сервер
/// считает сам.
export function orderFrom(input) {
  if (typeof input !== "object" || input === null || Array.isArray(input)) return "json";
  const { tin, buyer_tin: buyerTin, plan, seats = null, lang, terms, renew = null } = input;
  if (!isTin(tin)) return "tin";
  if (buyerTin !== null && !isTin(buyerTin)) return "buyer_tin";
  if (plan !== "standard" && plan !== "pro") return "plan";
  const seated = plan === "pro"
    ? Number.isInteger(seats) && seats >= PRO_SEATS && seats <= MAX_SEATS
    : seats === null;
  if (!seated) return "seats";
  if (!LANGS.includes(lang)) return "lang";
  if (terms !== TERMS) return "terms";
  const renewed = renew === null ? null : parseKey(renew);
  if (renew !== null && (renewed === null || renewed.tin !== tin || renewed.plan !== plan)) return "renew";
  return { tin, buyerTin, plan, seats, lang, terms, amount: price(plan, seats), renew: renewed };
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
    const text = await capped(response, MAX_ANSWER);
    if (text === null) return null;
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
// Заказ пишется, только если предел частоты (`TIN_ORDERS`, `ORDERS`) не
// перешагнут: подсчёт и запись — одна инструкция SQLite, двое разом не
// пройдут оба. Предел на ՀՎՀՀ — по ՀՎՀՀ ключа, а не чека: бухгалтер платит
// за клиентов со своим ՀՎՀՀ в каждом чеке.
const INSERT = `INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, renews, buyer_tin, state)
  SELECT ?1, ?2, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'new'
  WHERE (SELECT count(*) FROM orders WHERE tin = ?3 AND created > ?2 - ?12) < ?13
    AND (SELECT count(*) FROM orders WHERE created > ?2 - ?14) < ?15`;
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

/// Что видит страница заказа: состояние, ՀՎՀՀ, тариф и места — «ключ „Pro“ на
/// 25 ИП на ИНН …», — на кого чек (`buyer_tin`: ՀՎՀՀ или `null` — частному
/// лицу; `receiptTin`), — а у оплаченного — ключ, когда он выдан, `test`, если
/// он подписан парой проб (программа его не примет), и ссылка на чек VCR, когда
/// ՊԵԿ его принял (`receipt`; до того — `null`: «чек ждёт налоговую»). Чек
/// «stuck» сам не выпишется — с ним разбирается продавец, и страница говорит
/// это (`receipt_stuck`), а причины отказа не называет: она — продавцу
/// (`tellSeller`). Всё это и так в ключе и чеке, а адрес заказа — доступ к ним
/// (шапка «Ключ лицензии»).
function shown(order) {
  const out = { state: order.state, tin: order.tin, buyer_tin: receiptTin(order), plan: order.plan, seats: order.seats };
  if (order.state === "paid") {
    if (typeof order.license === "string") {
      out.key = order.license;
      if (order.key_by === "test") out.test = true;
    }
    out.receipt = order.receipt === "issued" && typeof order.receipt_url === "string" ? receiptLinks(order.receipt_url) : null;
    if (order.receipt === "stuck") out.receipt_stuck = true;
  }
  return out;
}

/// `GET /api/order` — принимает ли сайт заказы (`accepting`): по нему скрипт
/// страницы «Купить» включает форму и кнопку оплаты. Базы не трогает.
function acceptance(request, env, url) {
  if (request.method !== "GET" && request.method !== "HEAD") {
    return reply(405, { error: "method" }, { Allow: "GET, HEAD, POST" });
  }
  return reply(200, { open: accepting(env, url) });
}

async function create(request, env, url) {
  if (request.method === "GET" || request.method === "HEAD") return acceptance(request, env, url);
  if (request.method !== "POST") return reply(405, { error: "method" }, { Allow: "GET, HEAD, POST" });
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
  if (!accepting(env, url)) return reply(503, { error: "closed" });
  // Продлеваемый ключ — с подписью того, кому верит программа (а у заказа
  // тестового шлюза — и пары проб). Кончился он уже — не отказ: новый ключ
  // просто считается со дня выдачи (`keyTerm`). В заказ — его запись: при
  // выдаче подпись проверяется снова (`renewedUntil`).
  if (order.renew !== null && !(await signedBy(order.renew, trusted(keyClass(gateway(env)))))) {
    return reply(400, { error: "renew" });
  }
  const id = crypto.randomUUID().replaceAll("-", "");
  const now = Date.now();
  // Вошедший покупатель (задача 179) — заказ ложится к его учётной записи той
  // же пачкой, что пишет заказ. Не вошёл, учётная запись закрыта или сессию
  // не прочесть — заказ, как прежде, без неё.
  let owner = null;
  if (accountsOpen(env, url)) {
    try {
      owner = await signedIn(env, request, now);
    } catch (error) {
      console.error(`заказ ${id}: сессия не прочиталась — ${error}`);
    }
  }
  try {
    const insert = env.ORDERS.prepare(INSERT)
      .bind(id, now, order.tin, order.plan, order.seats, order.amount, order.lang, order.terms, gateway(env),
        order.renew === null ? null : keyText(order.renew.fields, order.renew.signature),
        order.buyerTin ?? INDIVIDUAL, TIN_WINDOW_MS, TIN_ORDERS, WINDOW_MS, ORDERS);
    const { meta } = owner === null
      ? await insert.run()
      : (await env.ORDERS.batch([insert, env.ORDERS.prepare(ATTACH).bind(id, owner.id, now)]))[0];
    if (meta.changes !== 1) return reply(429, { error: "busy" }, { "Retry-After": String(WINDOW_MS / 1000) });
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
  // Заказ лёг к учётной записи — так и сказать: страница запомнит, что в этом
  // браузере он только до выхода (`site/account.js`, `BOUGHT`).
  return reply(200, { order: id, pay: pay.href, ...(owner === null ? {} : { signed: true }) });
}

/// Заказ, каким его видит страница: открытый — после вопроса шлюзу (не чаще
/// `CHECK_EVERY_MS`), оплаченный — с ключом (`issue`), а чек (`receipt`) идёт
/// после ответа (`waitUntil`): VCR ждёт ՊԵԿ секунды, а ключ покупателю нужен
/// сразу. `null` — заказа нет.
async function settle(env, id, url, ctx) {
  let order = await read(env, id);
  if (order === null) return null;
  const now = Date.now();
  if (OPEN.includes(order.state) && now - (order.checked ?? 0) >= CHECK_EVERY_MS) {
    order = await check(env, order, now);
  }
  if (order.state === "paid" && order.license === null) order = await issue(env, order, url, now);
  if (order.state === "paid") later(ctx, receipt(env, order, now));
  return order;
}

/// Работа после ответа: с `ctx.waitUntil` рантайм её дождётся (docs
/// Cloudflare, Workers, «Context», сверено 2026-12-03), а сбой — только
/// в журнал: покупатель свой ответ уже получил.
function later(ctx, work) {
  const safe = Promise.resolve(work).catch((error) => console.error(`после ответа: ${error}`));
  if (typeof ctx?.waitUntil === "function") ctx.waitUntil(safe);
  return safe;
}

/// Состояние заказа для страницы (`/api/order/<номер>`) — и переход на неё
/// с возврата покупателя (`/back`): сначала тот же вопрос шлюзу и ключ, потом
/// 303 на страницу заказа его языка с номером во фрагменте. Переходу ошибка
/// базы не мешает: страница спросит заказ сама.
async function look(request, env, id, url, ctx, back) {
  if (request.method !== "GET" && request.method !== "HEAD") return reply(405, { error: "method" }, { Allow: "GET, HEAD" });
  if (back) {
    let order = null;
    try {
      if (configured(env)) order = await settle(env, id, url, ctx);
    } catch (error) {
      console.error(`заказ ${id}: возврат — ${error}`);
    }
    return new Response(null, {
      status: 303,
      headers: {
        Location: `${url.origin}${ORDER_PAGES[order?.lang] ?? ORDER_PAGES.hy}#${id}`,
        "Cache-Control": "no-store",
        "Referrer-Policy": "no-referrer",
        "X-Robots-Tag": "noindex",
        "X-Content-Type-Options": "nosniff",
      },
    });
  }
  if (!configured(env)) return reply(503, { error: "not configured" });
  try {
    const order = await settle(env, id, url, ctx);
    return order === null ? reply(404, { error: "not found" }) : reply(200, shown(order));
  } catch {
    return reply(503, { error: "storage" });
  }
}

async function api(request, env, url, ctx) {
  // Учётная запись (задача 179) — только где она открыта; иначе её адреса —
  // как адрес, которого нет (ниже, `ORDER` их не знает).
  if (url.pathname.startsWith(ACCOUNT_PREFIX) && accountsOpen(env, url)) return account(request, env, url, ctx);
  const match = ORDER.exec(url.pathname);
  if (match === null) return reply(404, { error: "not found" });
  const [, id, back] = match;
  return id === undefined ? create(request, env, url) : look(request, env, id, url, ctx, back !== undefined);
}

/// Сверка зависших заказов — по расписанию (Worker `kvartik-orders`): открытые
/// старше `SETTLE_MS`, давно не спрошенные — первыми, не больше `BATCH`; без
/// окончательного ответа за `STALE_MS` и заказы другого шлюза — `stale`;
/// неоплаченные старше `KEEP_UNPAID_MS` и оплаченные старше `keptPaidSince`
/// — удаляются, первыми и отдельно: сбой сверки не держит срок хранения ՀՎՀՀ;
/// потом — чеки оплаченных, не больше `RECEIPT_BATCH`, письмо продавцу
/// о заказе, которому нужен человек (`tellSeller`, задача 180), и уборка
/// учётных записей покупателей (`accountChores`, задача 179); двум последним
/// шлюз не нужен. Возвращает, сколько спрошено, ушло в `stale`, удалено,
/// записано ответов о чеках, а с базой — и сколько писем ушло продавцу
/// и сколько учётных записей предупреждено, удалено и не подтверждено за срок.
export async function reconcile(env, now) {
  const done = { checked: 0, stale: 0, forgotten: 0, receipts: 0 };
  if (!configured(env)) {
    // Письму продавцу и учётным записям шлюз не нужен — только база.
    if (env.ORDERS) {
      await told(env, now, done);
      await chores(env, now, done);
    }
    return done;
  }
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
        const { meta } = await env.ORDERS.prepare(STALE).bind(order.id, now, order.state).run();
        done.stale += meta.changes;
        if (meta.changes === 1) console.error(`заказ ${order.id}: окончательного ответа банка нет — «stale»: решает человек`);
      } else {
        await check(env, order, now);
        done.checked += 1;
      }
    } catch (error) {
      // Один заказ не держит остальные: его спросит следующая сверка.
      console.error(`заказ ${order.id}: сверка — ${error}`);
    }
  }
  // Чеки оплаченных заказов (сессия 3): покупатель, не открывший страницу
  // заказа, тоже получает чек — деньги списаны. Давно не спрошенные — первыми.
  const desk = {};
  if (typeof env.VCR_KEY === "string" && env.VCR_KEY !== "") {
    const due = await env.ORDERS.prepare(RECEIPTS_DUE).bind(RECEIPT_BATCH).all();
    for (const order of due.results) {
      try {
        if (await receipt(env, order, now, desk)) done.receipts += 1;
      } catch (error) {
        console.error(`заказ ${order.id}: чек — ${error}`);
      }
      // Касса не работает ни для кого — остальные ждут следующей сверки
      // и своих отправок не тратят.
      if (desk.trouble !== undefined) break;
    }
  }
  await told(env, now, done, desk.trouble);
  await chores(env, now, done);
  return done;
}

/// Письмо продавцу в сверке (`tellSeller`, задача 180): его сбой не держит
/// ни заказы, ни чеки, ни учётные записи.
async function told(env, now, done, trouble) {
  try {
    done.told = await tellSeller(env, now, trouble);
  } catch (error) {
    console.error(`сверка: письмо продавцу — ${error}`);
  }
}

/// Уборка учётных записей (задача 179) в сверке — последней: её сбой не
/// держит заказы и чеки. Без учётных записей — один вопрос к базе.
async function chores(env, now, done) {
  try {
    Object.assign(done, await accountChores(env, now));
  } catch (error) {
    console.error(`сверка: учётные записи — ${error}`);
  }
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
// Взять вопрос банку об оплаченном заказе без ключа: отметка «спрашивали»
// (миграция `0007_bank_asks.sql`) и разрешение спросить — одна инструкция, и двое
// разом спрашивают один раз. Отметка — не `checked`: тот значит «банк
// подтвердил», и записанный при отказе выдал бы ключ без подтверждённой оплаты
// следующему же вопросу. Держит она, пока моложе `CHECK_EVERY_MS`, — кроме
// заказа, чей `checked` стал меньше, чем был при вопросе: сама функция его только
// увеличивает, а назад ставит продавец, чтобы банк спросили сразу. Больше прежнего
// — подтвердил банк, и отметки это не снимает: иначе ответ медленнее пяти секунд
// пускал бы вопрос вне очереди (ревью 0.0.308). Взят ли вопрос, говорит строка
// `RETURNING`, как у `CLAIM`: рано — не вернётся ни одной.
const ASK_AGAIN = `INSERT INTO bank_asks (order_id, at, checked)
  SELECT id, ?2, checked FROM orders
    WHERE id = ?1 AND state = 'paid' AND license IS NULL AND coalesce(checked, 0) <= ?2 - ${CHECK_EVERY_MS}
  ON CONFLICT (order_id) DO UPDATE SET at = excluded.at, checked = excluded.checked
    WHERE bank_asks.at <= excluded.at - ${CHECK_EVERY_MS} OR coalesce(excluded.checked, 0) < coalesce(bank_asks.checked, 0)
  RETURNING at`;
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
/// тоже ждёт. Молчит он или не подтвердил — спросить снова можно не раньше чем
/// через `CHECK_EVERY_MS` (`mayAsk`): страницу заказа открывает кто угодно, у
/// кого есть её адрес, и каждый её запрос был бы вопросом банку паролем магазина
/// (ревью 0.0.307; решение человека 2026-12-23). До того ключа нет, а `soon`
/// говорит, что банк этим запросом не спрашивали.
async function stillPaid(env, order, now) {
  if (now - (order.checked ?? 0) < CHECK_EVERY_MS) return { order, ok: true };
  if (order.gateway !== gateway(env)) return { order, ok: false };
  if (!(await mayAsk(env, order, now))) {
    // Спрашивал только что другой запрос: подтвердил ли банк ему, говорит сам
    // заказ (выдан и ключ — его отдаст `issue`: второго она не запишет).
    const fresh = (await read(env, order.id)) ?? order;
    return { order: fresh, ok: fresh.state === "paid" && now - (fresh.checked ?? 0) < CHECK_EVERY_MS, soon: true };
  }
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

/// Можно ли спросить банк об оплаченном заказе `order` — и отметка, что
/// спросили (`ASK_AGAIN`). Не записалась она — спросить: без отметки ключ всё
/// равно выдаст только ответ банка, а сбой не должен оставить оплатившего без
/// него.
async function mayAsk(env, order, now) {
  try {
    return (await env.ORDERS.prepare(ASK_AGAIN).bind(order.id, now).first()) !== null;
  } catch (error) {
    console.error(`заказ ${order.id}: отметка о вопросе банку — ${error}`);
    return true;
  }
}

// Почему ключа нет — отметкой повода «key_held» (миграция `0006_notices.sql`):
// письмо продавцу шлёт сверка, а причину знает только этот вызов. Та же
// причина второй раз не пишется: страница спрашивает заказ каждые секунды.
const KEY_HELD = `INSERT INTO notices (id, order_id, reason, words) VALUES (?1 || ':key_held', ?1, 'key_held', ?2)
  ON CONFLICT (id) DO UPDATE SET words = excluded.words WHERE words IS NOT excluded.words`;

/// Ключа заказу `order` сейчас нет, и причина — `words`. Сбой отметки странице
/// не мешает.
async function keyHeld(env, order, words) {
  try {
    await env.ORDERS.prepare(KEY_HELD).bind(order.id, words).run();
  } catch (error) {
    console.error(`заказ ${order.id}: отметка о ключе — ${error}`);
  }
}

/// Выдать ключ оплаченному заказу `order` на сайте `url`. Возвращает заказ,
/// каким он стал; ключа не вышло — заказ прежний, и его выдаст следующий
/// вопрос, а продавцу через `KEY_LATE_MS` — письмо.
async function issue(env, order, url, now) {
  const by = keySigner(order, url, env);
  if (by === null) {
    // На адресе проверки настоящего ключа и не бывает — это не сбой.
    if (url.hostname === SITE) await keyHeld(env, order, "у сайта нет секрета LICENSE_KEY");
    return order;
  }
  const paid = await stillPaid(env, order, now);
  if (!paid.ok) {
    // Банк этим запросом не спрашивали — причину запишет тот, кто спросил.
    if (paid.order.state === "paid" && !paid.soon) await keyHeld(env, order, "банк не подтвердил оплату ещё раз, когда открывали страницу заказа");
    return paid.order;
  }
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
      await keyHeld(env, order, "сайт не смог подписать ключ: секрет LICENSE_KEY — не той пары или не семя");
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

// --- Чек за оплату картой через VCR (задача 90; модель — сессия 1, вызов — сессия 3) ---
//
// Чек выписывает VCR (`https://vcr.am/api/v1/sales`, решение человека
// 2026-11-30), за одним trait с запасным путём через ՊԵԿ: здесь он — функции
// `receipt` (выдать чек — продажа, опрос, сверка списка) и `receiptPage`
// (ссылка на чек и его PDF); возврат — задача 143. Чек — только кассой того же
// класса, что заказ (`till`): заказ тестового шлюза — только тестовой кассой
// VCR (Sandbox: чеки помечены TEST и в ՊԵԿ не уходят), боевого — только
// боевой (`GET /api/v1/whoami`, `mode`), — иначе оплата тестовой картой стала
// бы настоящим чеком (ревью сессии 1; решение человека 2026-12-03). Ключ API
// кассы — секрет `VCR_KEY`: тестовой — у предпросмотров, боевой — у выкладки
// всем к запуску; кладёт его человек. Без него чека нет, а заказ ждёт.
// Покупателю — ссылка на чек на странице заказа, когда ՊԵԿ его принял;
// почту и телефон покупателя VCR не получает (решение «Բ», 2026-11-30).
//
// Состояния чека в заказе и правила по ответу VCR от 01.12 и его OpenAPI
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
//   список продаж (`listStep`): по комментарию продажи — в нём ключ повтора —
//   найдена — опрос её; нет её и через `LIST_CLEAR_MS` — заново новым ключом.
//
// Состояния `receipt`: `none` — не начат, `sending` — ключ записан, ответа
// не видели, `resubmit` — отправить снова с новым ключом, `tax_wait`,
// `unclear`, `issued` — ссылка на чек есть, `stuck`.

/// Позиция чека: код услуги и её названия — одной этой настройкой (решение
/// человека 2026-12-03). Код — 58.29 «Այլ ծրագրային ապահովման հրատարակման
/// ծառայություններ» (875-Ն; так же — в поиске VCR `searchByClassifier`,
/// 2026-12-03): решение человека 2026-12-21 до ответа Министерства экономики.
/// ՊԵԿ (№ 3-4/77174-2026 от 21.12.2026) кода не назвал и отослал за ним туда;
/// назовёт министерство другой — правка `code` и `version` + 1. С 01.01.2027
/// название и код услуги в каждом чеке обязательны всем (решение
/// правительства 1727-Ն от 26.11.2026, новый п. 16 приложения 3 к 1976-Ն,
/// arlis 234111, сверено 2026-11-30); чек через API без кода и сейчас не
/// выписать. «Pro» — места количеством, по цене за ИП. Название — до 50
/// знаков, армянское обязательно (OpenAPI VCR; держит тест). Сменилась —
/// новая `version`: у VCR предложение с тем же `externalId` и другим
/// содержимым — отказ 409. На кого чек, здесь не решается: это поле заказа
/// (`receiptTin`), а не часть предложения.
export const RECEIPT = {
  version: 1,
  code: "58.29",
  unit: "pc",
  titles: {
    standard: {
      hy: "Kvartik «Ստանդարտ» լիցենզիա, 1 տարի",
      ru: "Лицензия Kvartik «Стандарт», 1 год",
      en: "Kvartik Standard license, 1 year",
    },
    pro: {
      hy: "Kvartik «Pro» լիցենզիա, 1 ԱՁ, 1 տարի",
      ru: "Лицензия Kvartik «Pro», 1 ИП, 1 год",
      en: "Kvartik Pro license, 1 IE, 1 year",
    },
  },
};
/// API VCR — единственный адрес наружу, кроме шлюза банка (решение человека
/// 2026-11-30); тестовая касса — тот же адрес.
const VCR_URL = "https://vcr.am/api/v1/";
/// Сколько ждать VCR: он ждёт ՊԵԿ. Не ответил — ответа не видели, и тот же
/// ключ — позже (`receiptPlan`). Меньше 30 с: столько рантайм ждёт работу
/// после ответа (`waitUntil`).
const VCR_MS = 25_000;
/// Отправка, ответа на которую ещё ждут: страница, спросившая заказ в это
/// время, не шлёт тот же ключ второй раз — VCR ответил бы 409 «ещё идёт».
const IN_FLIGHT_MS = VCR_MS + 15_000;
/// Опрос продажи и сверка списка — не чаще: VCR просит опрашивать раз в
/// несколько секунд, а не в цикле (письмо VCR 2026-12-01), а страница
/// спрашивает заказ каждые несколько секунд.
const RECEIPT_EVERY_MS = 10_000;
/// Продажи с нашим ключом повтора в списке нет и через столько после
/// отправки — её нет: после 500 VCR запирает ключ на 6 минут.
const LIST_CLEAR_MS = 10 * 60_000;
/// Ответ VCR — не больше: страница списка — до 100 продаж по полкилобайта.
const MAX_VCR_ANSWER = 262_144;
/// Чеков за одну сверку по расписанию (`BATCH`).
const RECEIPT_BATCH = 3;
/// Отправить заново — не чаще: ՊԵԿ недоступна минутами (502 с
/// `mayResubmit: true`), ключ кассы мог истечь (401), — и десять отправок
/// (`MAX_RECEIPT_TRIES`) не сгорают за пару минут опросов страницы (ревью
/// сессии 3): `MAX_RECEIPT_TRIES` таких — не меньше десяти минут.
const RESUBMIT_EVERY_MS = 60_000;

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
/// список продаж, `{ act: "none" }` — ничего (и пока отправка в пути,
/// `IN_FLIGHT_MS`).
export function receiptPlan(order, now) {
  if (order.state !== "paid") return { act: "none" };
  switch (order.receipt) {
    case "none":
    case "resubmit":
      return { act: "send", key: null };
    case "sending":
      if (now - order.receipt_sent < IN_FLIGHT_MS) return { act: "none" };
      return now - (order.receipt_first ?? order.receipt_sent) < SAME_KEY_MS
        ? { act: "send", key: order.receipt_key }
        : { act: "list" };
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
/// отправок разом с одним ключом нет тоже. Момент первой отправки этим ключом
/// (`receipt_first`) повтор не сдвигает: окно того же ключа и сверка списка
/// продаж считаются от него — иначе продажа первой отправки, сохранённая
/// при невидимом 500, выпала бы из сверки, и новый ключ дал бы второй чек
/// (ревью сессии 3). Номер продажи прежнего ключа с новым ключом уходит: по
/// нему продавец искал бы не ту продажу (ревью задачи 180). После
/// `MAX_RECEIPT_TRIES` отправок — «stuck» с причиной и `null`, а если ответа
/// последней не видели — сначала сверка списка продаж (`unclear`): VCR мог её
/// принять, и чек, отправленный продавцом заново, стал бы вторым (там же).
/// Возвращает ключ для `Idempotency-Key`.
export async function claimReceipt(db, order, now) {
  const plan = receiptPlan(order, now);
  if (plan.act !== "send") return null;
  const same = "WHERE id = ?1 AND state = 'paid' AND receipt = ?4 AND receipt_key IS ?5 AND receipt_sent IS ?6";
  if (order.receipt_tries >= MAX_RECEIPT_TRIES && plan.key !== null) {
    await db.prepare(`UPDATE orders SET receipt = 'unclear', receipt_checked = ?2, changed = ?3 ${same}`)
      .bind(order.id, null, now, order.receipt, order.receipt_key, order.receipt_sent).run();
    return null;
  }
  if (order.receipt_tries >= MAX_RECEIPT_TRIES) {
    console.error(`заказ ${order.id}: чек — ${order.receipt_tries} отправок без чека, «stuck»: решает человек`);
    await db.prepare(`UPDATE orders SET receipt = 'stuck', receipt_error = ?2, changed = ?3 ${same}`)
      .bind(order.id, `${order.receipt_tries} отправок без чека${order.receipt_error ? `; последняя: ${order.receipt_error}` : ""}`.slice(0, MAX_RECEIPT_ERROR),
        now, order.receipt, order.receipt_key, order.receipt_sent)
      .run();
    return null;
  }
  const key = plan.key ?? crypto.randomUUID();
  const { meta } = await db.prepare(`UPDATE orders SET receipt = 'sending', receipt_key = ?2,
      receipt_tries = receipt_tries + 1, receipt_sent = ?3,
      receipt_first = CASE WHEN receipt_key IS ?2 THEN coalesce(receipt_first, ?3) ELSE ?3 END,
      sale_id = CASE WHEN receipt_key IS ?2 THEN sale_id ELSE NULL END,
      changed = ?3 ${same}`)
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
  if (step.receipt === "stuck") console.error(`заказ ${order.id}: чек — «stuck»: ${step.receipt_error ?? ""}`);
  const { meta } = await db.prepare(`UPDATE orders SET receipt = ?2,
      sale_id = coalesce(?3, sale_id), receipt_url = coalesce(?4, receipt_url),
      receipt_error = coalesce(?5, receipt_error), receipt_checked = ?6, changed = ?6
    WHERE id = ?1 AND receipt = ?7 AND receipt_key IS ?8`)
    .bind(order.id, step.receipt, step.sale_id ?? null, step.receipt_url ?? null, step.receipt_error ?? null, now,
      poll ? "tax_wait" : "sending", key)
    .run();
  return meta.changes === 1;
}

const LISTED = `UPDATE orders SET receipt = ?2,
    sale_id = coalesce(?3, sale_id), receipt_url = coalesce(?4, receipt_url),
    receipt_error = coalesce(?5, receipt_error), receipt_checked = ?6, changed = ?6
  WHERE id = ?1 AND receipt = ?7 AND receipt_key IS ?8 AND receipt_sent IS ?9`;
const TOUCHED = "UPDATE orders SET receipt_checked = ?2 WHERE id = ?1";
const RECEIPTS_DUE = `SELECT * FROM orders WHERE state = 'paid'
    AND receipt IN ('none', 'resubmit', 'sending', 'tax_wait', 'unclear')
  ORDER BY coalesce(receipt_checked, paid) LIMIT ?1`;

/// Вопрос к VCR ключом кассы: `{ status, body }` — код HTTP и JSON ответа —
/// или `null`: ответа нет (сеть, срок, переадресация, не JSON — страница
/// ошибки хостинга VCR): исход неизвестен. Переадресации не следуем: ключ API
/// ушёл бы по чужому адресу.
async function vcr(env, method, path, { body = null, key = null } = {}) {
  const headers = { "X-API-Key": env.VCR_KEY, Accept: "application/json" };
  if (body !== null) headers["Content-Type"] = "application/json";
  if (key !== null) headers["Idempotency-Key"] = key;
  try {
    const response = await fetch(new URL(path, VCR_URL), {
      method,
      headers,
      body: body === null ? undefined : JSON.stringify(body),
      redirect: "manual",
      signal: AbortSignal.timeout(VCR_MS),
    });
    if (response.status < 200 || (response.status >= 300 && response.status < 400)) return null;
    const text = await capped(response, MAX_VCR_ANSWER);
    if (text === null) return null;
    return { status: response.status, body: JSON.parse(text) };
  } catch {
    return null;
  }
}

/// Касса VCR по ключу — режим, кассир и отдел налога с оборота — на время
/// жизни изолята: они не меняются, а у сверки на счету каждый подзапрос.
const tills = new Map();

/// Касса для чека заказа класса `cls` (`keyClass`): `{ mode, cashier,
/// department }` или `null` — ключа нет, VCR не ответил или касса не того
/// режима: боевому заказу — только `production`, тестовому — только
/// `sandbox`. Кассир — место владельца кассы (без имени), а нет его — первый;
/// отдел — с режимом `turnover_tax`: налог с оборота — режим отдела, и он
/// печатается в чеке (OpenAPI VCR, 2026-12-03). Касса не работает ни для
/// одного заказа — ключ не принят (401, 403) или не той кассы, нет кассира или
/// отдела — причина словами в `desk.trouble`: о ней — письмо продавцу
/// (`tellSeller`). Молчание VCR — не она: следующая сверка спросит снова.
export async function till(env, cls, desk = {}) {
  if (typeof env.VCR_KEY !== "string" || env.VCR_KEY === "") return null;
  const wanted = cls === "server" ? "production" : "sandbox";
  let found = tills.get(env.VCR_KEY);
  if (found === undefined) {
    const who = await vcr(env, "GET", "whoami");
    if (refusedKey(who)) desk.trouble = receiptError(who.status, who.body);
    if (who?.status !== 200 || !["production", "sandbox"].includes(who.body?.mode)) return null;
    const people = await vcr(env, "GET", "cashiers");
    const desks = await vcr(env, "GET", "departments");
    const refusal = [people, desks].find(refusedKey);
    if (refusal !== undefined) desk.trouble = receiptError(refusal.status, refusal.body);
    if (people?.status !== 200 || !Array.isArray(people.body) || desks?.status !== 200 || !Array.isArray(desks.body)) return null;
    const cashier = people.body.find((one) => Object.keys(one?.name ?? {}).length === 0) ?? people.body[0];
    const department = desks.body.find((one) => one?.taxRegime === "turnover_tax");
    if (!Number.isInteger(cashier?.internalId) || !Number.isInteger(department?.internalId)) {
      console.error("чек: у кассы VCR нет кассира или отдела налога с оборота");
      desk.trouble = Number.isInteger(cashier?.internalId) ? "у кассы нет отдела с налогом с оборота (turnover_tax)" : "у кассы нет кассира";
      return null;
    }
    found = { mode: who.body.mode, cashier: cashier.internalId, department: department.internalId };
    if (tills.size >= 4) tills.clear();
    tills.set(env.VCR_KEY, found);
  }
  if (found.mode === wanted) return found;
  console.error(`чек: касса VCR — ${found.mode}, а заказу этого шлюза нужна ${wanted}: чека нет`);
  if (cls === "server") desk.trouble = `ключ — кассы ${found.mode}, а настоящим заказам нужна ${wanted}`;
  return null;
}

/// Касса не приняла ключ API: неверный, истёк или отозван (401) — или ей
/// нельзя выписывать чеки: закрыта, не активирована (403; OpenAPI VCR).
function refusedKey(answer) {
  return answer?.status === 401 || answer?.status === 403;
}

/// Ответ VCR о продаже. Ключ кассы не принят — его могли сменить: касса
/// спрашивается заново, и, пока ключ не работает, `till` не даёт отправлять
/// вовсе, не тратя отправок, — а причина — в `desk` (`till`).
function heard(env, answer, desk) {
  if (refusedKey(answer)) {
    tills.delete(env.VCR_KEY);
    desk.trouble = receiptError(answer.status, answer.body);
  }
  return answer;
}

/// Продажа VCR за заказ `order` кассой `register` с ключом повтора `key`:
/// одна позиция (`RECEIPT`) — у «Pro» количеством мест по цене за ИП, —
/// оплата безналичная на всю сумму заказа, покупатель — ՀՎՀՀ чека заказа или
/// частное лицо (`receiptTin`; решение 1976-Ն, приложение 7, п. 2(3): чек ИП
/// или организации несёт её ՀՎՀՀ — arlis 230626, сверено 2026-11-30),
/// без почты и телефона (решение «Բ»). Ключ повтора — в комментарии: по нему
/// сверка списка находит продажу (`listStep`), а номера заказа в чеке нет —
/// страница чека открыта всем, а номер заказа — доступ к ключу. `null` —
/// сумма заказа не сходится с позицией или ՀՎՀՀ чека — не ՀՎՀՀ: его мог
/// вписать в базу продавец, отправляя чек заново (`features/deploy.md`).
export function saleBody(order, register, key) {
  const quantity = order.plan === "pro" ? order.seats : 1;
  const price = order.plan === "pro" ? PRO_SEAT_PRICE : PRICE;
  if (!Number.isInteger(quantity) || quantity * price !== order.amount) return null;
  const tin = receiptTin(order);
  if (tin !== null && !isTin(tin)) return null;
  return {
    cashier: { id: register.cashier },
    items: [{
      offer: {
        title: { type: "localized", content: RECEIPT.titles[order.plan], localizationStrategy: "translation" },
        type: "service",
        classifierCode: RECEIPT.code,
        defaultMeasureUnit: RECEIPT.unit,
        defaultDepartment: { id: register.department },
        externalId: `kvartik-${order.plan}-v${RECEIPT.version}`,
      },
      department: { id: register.department },
      quantity,
      price: price / 100,
      unit: RECEIPT.unit,
    }],
    amount: { nonCash: order.amount / 100 },
    buyer: tin === null ? { type: "individual" } : { type: "business_entity", tin },
    comment: key,
  };
}

/// Что сверка списка продаж (`GET /api/v1/sales` от первой отправки этим
/// ключом, `receipt_first`) меняет в чеке: продажа с нашим ключом
/// в комментарии — её состояние и номер; нет её, список кончился и после
/// последней отправки (`receipt_sent`) прошло `LIST_CLEAR_MS` — отправить
/// заново новым ключом; иначе `null` — ждать.
export function listStep(order, answer, now) {
  if (answer === null || answer.status !== 200 || !Array.isArray(answer.body?.data)) return null;
  const sale = answer.body.data.find((row) => typeof row?.comment === "string" && row.comment === order.receipt_key);
  if (sale !== undefined) {
    if (!Number.isInteger(sale.id)) return null;
    const step = receiptStep({ status: 200, body: sale }, true);
    return step === null ? null : { ...step, sale_id: String(sale.id) };
  }
  if (answer.body.hasMore !== false || now - order.receipt_sent < LIST_CLEAR_MS) return null;
  return { receipt: "resubmit" };
}

/// Один шаг чека заказа `order` (`receiptPlan`): продажа, опрос или сверка
/// списка — кассой его класса (`till`). Возвращает, записан ли ответ. Без
/// ключа VCR, не оплаченному и, кроме отправки, раньше `RECEIPT_EVERY_MS`
/// после прошлого вопроса — ничего. Касса не работает — причина в `desk`
/// (`till`).
export async function receipt(env, order, now, desk = {}) {
  if (order.state !== "paid" || typeof env.VCR_KEY !== "string" || env.VCR_KEY === "") return false;
  const plan = receiptPlan(order, now);
  if (plan.act === "none") return false;
  const pause = plan.act === "send" ? (order.receipt === "resubmit" ? RESUBMIT_EVERY_MS : 0) : RECEIPT_EVERY_MS;
  if (now - (order.receipt_checked ?? 0) < pause) return false;
  const db = env.ORDERS;
  // Чека здесь не выписать (касса не того режима или молчит, сумма не
  // сходится) — заказ всё равно спрошен: в очереди сверки он уходит назад,
  // а не держит её голову (ревью сессии 3).
  const skip = async () => {
    await db.prepare(TOUCHED).bind(order.id, now).run();
    return false;
  };
  const register = await till(env, keyClass(order.gateway), desk);
  if (register === null) return skip();
  if (plan.act === "send") {
    // Тело — до ключа: заказ, чья сумма не сходится с позицией, ключа не тратит.
    if (saleBody(order, register, "") === null) {
      console.error(`заказ ${order.id}: сумма не сходится с позицией чека или ՀՎՀՀ чека — не ՀՎՀՀ: чека нет`);
      return skip();
    }
    const key = await claimReceipt(db, order, now);
    if (key === null) return false;
    const answer = heard(env, await vcr(env, "POST", "sales", { body: saleBody(order, register, key), key }), desk);
    return saveReceipt(db, order, key, answer, Date.now());
  }
  if (plan.act === "poll") {
    const answer = heard(env, await vcr(env, "GET", `sales/${encodeURIComponent(plan.sale)}`), desk);
    if (await saveReceipt(db, order, order.receipt_key, answer, now, true)) return true;
  } else {
    const since = new Date((order.receipt_first ?? order.receipt_sent) - 60_000).toISOString();
    const answer = heard(env, await vcr(env, "GET", `sales?createdGte=${encodeURIComponent(since)}&sortOrder=asc&limit=100`), desk);
    const step = listStep(order, answer, now);
    if (step !== null) {
      const { meta } = await db.prepare(LISTED).bind(order.id, step.receipt, step.sale_id ?? null, step.receipt_url ?? null,
        step.receipt_error ?? null, now, order.receipt, order.receipt_key, order.receipt_sent).run();
      return meta.changes === 1;
    }
  }
  // Ничего не изменилось — но спрашивали: следующий вопрос не раньше срока.
  await db.prepare(TOUCHED).bind(order.id, now).run();
  return false;
}

/// Ссылки на чек для страницы заказа: страница чека VCR и его PDF — та же
/// ссылка с `/pdf` (письмо VCR 2026-12-01: без ключа API и без письма
/// покупателю).
function receiptLinks(url) {
  return { url, pdf: `${url}/pdf` };
}

// --- Учётная запись покупателя (задача 179, сессия 1 — 2026-12-21) ---
//
// Сайт, продающий с электронной ՀԴՄ, даёт покупателю «գնորդի կողմից
// գրանցվելու և իր ծածկագրի և գաղտնաբառի միջոցով մուտք գործելու
// հնարավորություն» (решение 1976-Ն, приложение 8, п. 1(2); ответ ՊԵԿ
// ԿՊ//3-4/17095-2026): вход почтой и паролем — вариант А, решение человека
// 2026-12-21. Учётная запись необязательна: купить ключ можно и без неё, как
// прежде, — и она только для покупок на сайте. Данные программы на сервер не
// уходят: программа `/app/` об учётной записи не знает.
//
// Выключатель (`accountsOpen`): адреса `/api/account/…` работают, только
// когда у выкладки есть настройка `ACCOUNTS`: `on` — и только на своём домене,
// `test` — на любом адресе (предпросмотры, локально). Её ставит человек
// к запуску — секретом Cloudflare, с Workers Paid (хэш пароля стоит ~200 мс
// процессора, а у Workers Free — 10 мс на запрос). Без неё — и на kvartik.com
// до запуска — адреса отвечают так же, как адрес, которого нет
// (`{"error":"not found"}`, 404), cookie не читают и не ставят, а заказы идут,
// как прежде.
//
// - Пароль — scrypt из `node:crypto` (N = 2¹⁴, r = 8, p = 5 — равноценный
//   вариант OWASP Password Storage Cheat Sheet; решение человека 2026-12-21),
//   соль — 16 случайных байт на запись, параметры — в записи: поднимутся —
//   запись со старыми пересчитывается при входе. `node:crypto` у Workers —
//   без флага: дата рантайма с 2026-08-04 включает его сама (docs
//   Cloudflare, «Node.js compatibility», 2026-12-21). Пароль — от 10 знаков
//   и до 256 байт: хэш длинного — тоже работа (Правило 13); знаки — после
//   NFKC (NIST SP 800-63B).
// - Сессия — 32 случайных байта в cookie `__Host-kv_session`: `Secure`,
//   `Path=/`, без `Domain` — её не поставит поддомен (`ai.kvartik.com`), —
//   `HttpOnly` и `SameSite=Lax` (`Strict` не пришлёт её со страницы банка
//   и по ссылке из письма); 30 дней со входа. В базе — только SHA-256
//   токена. Для `SameSite` поддомен — тот же сайт, поэтому каждый адрес
//   учётной записи проверяет `Origin` и `Sec-Fetch-Site` (`sameSite`).
// - Ни один ответ не выдаёт, есть ли почта: регистрация, сброс и «подтвердите
//   снова» отвечают «письмо отправлено» сразу после проверки тела и предела,
//   а работу — хэш, запись, письмо — делают после ответа (`later`): время
//   ответа от почты не зависит. Вход считает хэш и для почты, учётной записи
//   которой нет, и отвечает одним «wrong». Вход — только после подтверждения
//   почты (решение человека 2026-12-22), и у неподтверждённой учётной записи
//   верный пароль неотличим от неверного: тот же код и слово, тот же хэш, та
//   же занятая попытка (`CLAIM`) — счёт неудач она не снимает. Иначе пара
//   «регистрация чужой почтой своим паролем + вход» говорила бы, была ли
//   почта у продавца (так было в 0.0.302). Что почту надо подтвердить,
//   страница говорит при каждом отказе — любому.
// - Неподтверждённая учётная запись удаляется через `UNCONFIRMED_MS` после
//   регистрации, без письма (решение человека 2026-12-22): завести её чужой
//   почтой может кто угодно, а хранить почту человека, который ничего не
//   просил, нельзя.
// - Перебор — до хэша: предел на сайт (`ATTEMPTS` за `ATTEMPT_WINDOW_MS` на
//   вид — вход, регистрация, сброс, пароль; без IP), а попытка пароля по
//   почте занимается одной инструкцией до хэша (`CLAIM`): после `FAILS`
//   подряд — пауза от минуты, растущая до 15, и параллельные запросы её не
//   обходят; счётчик — по SHA-256 почты, и у почты без учётной записи тоже.
//   По IP — правило зоны (шаг человека к запуску, как у заказов).
// - Писем «подтвердите почту» — не больше `CONFIRMS_PER_DAY` за сутки на весь
//   сайт (решение человека 2026-12-23): дальше регистрация и «отправить снова»
//   отказывают до записи и письма, одинаково для любой почты.
// - Письма — одной функцией (`letter`) за одним интерфейсом (`mailer`): сервис
//   отправки — Cloudflare Email Sending (сессия 3; решение человека
//   2026-12-21), и его замена — правка одной функции. Уходят они, только
//   когда у окружения есть оба его секрета (`emailing`); без них — в тестах
//   письмо ложится в список, локально — в журнал, а на выкладке не уходит
//   никуда.
// - Утёкший пароль: зона на бесплатном тарифе отмечает его заголовком
//   `Exposed-Credential-Check` (managed transform «Add Leaked Credentials
//   Checks Header»; 4 — пароль утёк, docs Cloudflare, 2026-12-21) — новый
//   пароль с ним не принимается, а вход отвечает `leaked`.

/// Адреса учётной записи — последняя часть пути после `/api/account/`.
const ACCOUNT_PREFIX = "/api/account/";
/// Значения настройки `ACCOUNTS`: `on` — учётная запись работает только на
/// своём домене (`SITE`), `test` — на любом адресе: у предпросмотров и
/// локально, где база — своя, проверочная. Выкладка всем открыта всем и по
/// адресу `<хэш>.kvartik.pages.dev` — с той же боевой базой и секретами, но
/// без правил зоны kvartik.com (предел по IP, утёкшие пароли), а прежние
/// выкладки там остаются со своим кодом: поэтому `on` пускает только свой
/// домен, как ключи и заказы (`keySigner`, `accepting`; ревью безопасности
/// 0.0.302).
const ACCOUNTS_ON = "on";
const ACCOUNTS_TEST = "test";
/// Cookie сессии: `__Host-` — только `Secure`, `Path=/` и без `Domain`.
const COOKIE = "__Host-kv_session";
/// Токен сессии и ссылок — 32 случайных байта, base64url без `=`.
const TOKEN = /^[A-Za-z0-9_-]{43}$/;
/// Сессия — со входа на столько.
const SESSION_MS = 30 * 24 * 60 * 60_000;
/// Ссылка подтверждения почты — сутки (решение человека 2026-12-21).
const CONFIRM_MS = 24 * 60 * 60_000;
/// Ссылка сброса пароля — час и один раз.
const RESET_MS = 60 * 60_000;
/// Тело запроса учётной записи — почта, пароль и пара полей; запас — на
/// экранирование в JSON.
const MAX_ACCOUNT_BODY = 2048;
/// Почта — не длиннее (RFC 5321, путь — 256 с угловыми скобками).
const MAX_EMAIL = 254;
/// Пароль — от стольких знаков (решение человека 2026-12-21) и не длиннее
/// стольких байт UTF-8.
const MIN_PASSWORD = 10;
const MAX_PASSWORD_BYTES = 256;
/// Параметры хэша пароля: scrypt, N = 2¹⁴, r = 8, p = 5, 32 байта. Памяти —
/// 128 · N · r = 16 МиБ (`maxmem` — с запасом вдвое).
const HASH_PARAMS = "scrypt:16384:8:5:32";
const HASH_MAXMEM = 64 * 1024 * 1024;
/// Соль — 16 байт на запись.
const SALT_BYTES = 16;
/// Соль хэша для почты без учётной записи: хэш считается и тогда, чтобы
/// время ответа не говорило, есть ли такая.
const NO_SALT = "AAAAAAAAAAAAAAAAAAAAAA==";
/// Попыток входа, регистрации и сброса на весь сайт — не больше `ATTEMPTS`
/// каждого вида за `ATTEMPT_WINDOW_MS`, как заказов (`ORDERS`, `WINDOW_MS`):
/// каждая стоит хэша или письма, а сайт маленький.
const ATTEMPTS = 30;
const ATTEMPT_WINDOW_MS = 10 * 60_000;
/// Писем «подтвердите почту» — с регистрации и «отправить снова» — на весь сайт
/// за сутки, не больше (решение человека 2026-12-23): поток выдуманных почт,
/// попыткой в 20 с, — 4 320 писем в сутки: он съел бы дневную квоту сервиса,
/// а с ней — письма покупателям, и испортил бы домену репутацию. Письма
/// продавцу он не остановит: почта, подтверждённая у Cloudflare, в квоту не
/// входит (docs Cloudflare, Email Service, «Limits», 2026-12-23).
///
/// Считаются просьбы, а не письма: просьба, по которой письма нет или оно «у вас
/// уже есть», место занимает тоже. Иначе по тому, когда регистрация закрылась,
/// было бы видно, есть ли у продавца почта, названная последней. Столько же
/// просьб сброса в сутки шлют письмо и неподтверждённой учётной записи
/// (`resetLater`), а подтверждённой — любая.
const CONFIRMS_PER_DAY = 200;
/// После стольких неудачных входов подряд — пауза: первая `PAUSE_MS`, каждая
/// следующая вдвое, но не дольше `MAX_PAUSE_MS`. Неудача старше `FAILS_FORGET_MS`
/// счёт не продолжает.
const FAILS = 5;
const PAUSE_MS = 60_000;
const MAX_PAUSE_MS = 15 * 60_000;
const FAILS_FORGET_MS = 60 * 60_000;
/// Письма учётной записи одного вида: не чаще раза в `LETTER_EVERY_MS` и не
/// больше `LETTERS_PER_DAY` за сутки. У «подтвердите снова» это решение
/// человека 2026-12-21, у остальных видов — тот же предел выбором агента:
/// он бережёт чужой ящик от потока писем, а цена — сброс, запрошенный пять
/// раз чужими руками, до суток не шлёт новых писем (последняя ссылка живёт
/// час).
const LETTER_EVERY_MS = 60_000;
const LETTERS_PER_DAY = 5;
const DAY_MS = 24 * 60 * 60_000;
/// Без входа столько — учётная запись удаляется, а за `WARN_MS` до того —
/// письмо (решение человека 2026-12-21: 3 года, письмо за 30 дней). Три года
/// — с високосным днём.
const KEEP_ACCOUNT_MS = 1096 * DAY_MS;
const WARN_MS = 30 * DAY_MS;
/// Письмо «удалим», которое не ушло, — снова не раньше.
const WARN_AGAIN_MS = 7 * DAY_MS;
/// Письмо «удалим» не принимают из-за самого адреса столько — от первого такого
/// отказа до последнего, — и учётная запись удаляется без него (решение человека
/// 2026-12-24): иначе почта и хэш пароля закрытого ящика лежали бы бессрочно.
const DEAD_MAIL_MS = 90 * DAY_MS;
/// Неподтверждённая учётная запись живёт столько после регистрации (решение
/// человека 2026-12-22): письмо «подтвердите» можно попросить снова в любой
/// из этих дней.
const UNCONFIRMED_MS = 7 * DAY_MS;
/// Учётных записей за одну сверку по расписанию — письмом и удалением.
const ACCOUNT_BATCH = 5;
/// Заказов в списке «Мои покупки» — не больше.
const MAX_LISTED = 100;
/// Редакция политики конфиденциальности, с которой соглашается заводящий
/// учётную запись, — та, что на сайте (`docs/legal/privacy.*.md`; тест
/// `crates/app/tests/server.rs`). Страница с прежней — 409.
const PRIVACY = "2026-12-24";
/// Страница учётной записи своего языка — адрес навсегда (запись 179): на неё
/// ведут ссылки писем, токен — во фрагменте адреса, мимо журнала и `Referer`.
/// Её пишет сборка (`kvartik-sw`, `landing::account`), а на сайт она
/// попадает, только когда у окружения выкладки есть настройка `ACCOUNTS`
/// (`tools/deploy/accounts.mjs`): без неё адрес отвечает страницей 404.
const ACCOUNT_PAGES = { hy: "/account/", ru: "/ru/account/", en: "/en/account/" };
/// Заголовок зоны об утёкших учётных данных: 1 — почта и пароль, 3 — похожая
/// пара, 4 — пароль; 2 (только почта) пароля не касается.
const LEAKED = ["1", "3", "4"];
/// Адреса, на которых письма без сервиса пишутся в журнал: локальный
/// `wrangler pages dev`. На выкладке ссылку из письма в журнал не кладём.
const LOCAL_HOSTS = ["localhost", "127.0.0.1"];

/// Открыта ли учётная запись на адресе `url`: база есть, а настройка
/// `ACCOUNTS` — `on` на своём домене или `test` (`ACCOUNTS_ON`).
export function accountsOpen(env, url) {
  if (!env.ORDERS) return false;
  return env.ACCOUNTS === ACCOUNTS_TEST || (env.ACCOUNTS === ACCOUNTS_ON && url.hostname === SITE);
}

function hex(bytes) {
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function base64(bytes) {
  return btoa(String.fromCharCode(...bytes));
}

function unbase64(text) {
  return Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));
}

/// SHA-256 строки — шестнадцатеричными цифрами.
async function sha256(text) {
  return hex(new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text))));
}

/// Новый токен: 32 случайных байта base64url.
function newToken() {
  return base64(crypto.getRandomValues(new Uint8Array(32))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

const EMAIL = /^[^\s@\p{Cc}<>()[\]\\,;:"]+@[^\s@\p{Cc}<>()[\]\\,;:"]+\.[^\s@\p{Cc}<>()[\]\\,;:"]+$/u;
/// Почта как логин — без пробелов по краям, нижним регистром, NFC — или
/// `null`: не почта или длиннее `MAX_EMAIL`. Знаков, которыми в письме
/// отделяют имя от адреса и адреса друг от друга (`слово<почта>`, запятая), в ней
/// нет: сервис писем мог бы прочесть их так (ревью 0.0.305).
export function emailFrom(value) {
  if (typeof value !== "string") return null;
  const email = value.trim().toLowerCase().normalize("NFC");
  if (email.length > MAX_EMAIL || !EMAIL.test(email)) return null;
  return email;
}

/// Пароль после NFKC — или `null`: не строка, длиннее `MAX_PASSWORD_BYTES`
/// или, у нового пароля (`fresh`), короче `MIN_PASSWORD` знаков.
export function passwordFrom(value, fresh) {
  if (typeof value !== "string" || value.length > MAX_PASSWORD_BYTES) return null;
  const password = value.normalize("NFKC");
  if (new TextEncoder().encode(password).length > MAX_PASSWORD_BYTES || password.length === 0) return null;
  if (fresh && [...password].length < MIN_PASSWORD) return null;
  return password;
}

/// Хэш пароля `password` с солью `salt` (base64) по параметрам `params`.
async function derive(password, salt, params) {
  const [name, n, r, p, length] = params.split(":");
  if (name !== "scrypt") throw new Error(`неизвестный хэш «${name}»`);
  return new Promise((done, fail) => {
    scrypt(password, unbase64(salt), Number(length), { N: Number(n), r: Number(r), p: Number(p), maxmem: HASH_MAXMEM },
      (error, key) => (error ? fail(error) : done(new Uint8Array(key))));
  });
}

/// Хэш нового пароля: соль, хэш и параметры для записи.
export async function hashed(password) {
  const salt = base64(crypto.getRandomValues(new Uint8Array(SALT_BYTES)));
  return { salt, hash: base64(await derive(password, salt, HASH_PARAMS)), params: HASH_PARAMS };
}

/// Тот ли пароль у учётной записи `account` — сравнением за одно время.
/// Без учётной записи хэш считается тоже, а ответ — нет.
export async function matches(account, password) {
  const derived = await derive(password, account?.salt ?? NO_SALT, account?.params ?? HASH_PARAMS);
  if (account === null || account === undefined) return false;
  const stored = unbase64(account.hash);
  if (stored.length !== derived.length) return false;
  return timingSafeEqual(stored, derived);
}

/// Cookie сессии с токеном на `SESSION_MS`, а без токена — снять её.
function sessionCookie(token) {
  const value = token === null ? "; Max-Age=0" : `; Max-Age=${SESSION_MS / 1000}`;
  return `${COOKIE}=${token ?? ""}; Path=/${value}; Secure; HttpOnly; SameSite=Lax`;
}

/// Токен сессии из cookie запроса — или `null`.
function sessionToken(request) {
  for (const part of (request.headers.get("Cookie") ?? "").split(";")) {
    const at = part.indexOf("=");
    if (at > 0 && part.slice(0, at).trim() === COOKIE) {
      const value = part.slice(at + 1).trim();
      return TOKEN.test(value) ? value : null;
    }
  }
  return null;
}

// Сессия есть только у подтверждённой учётной записи (`login`), и условие
// здесь это держит: вошедший — всегда с подтверждённой почтой.
const SIGNED_IN = `SELECT accounts.*, sessions.id AS session FROM sessions
  JOIN accounts ON accounts.id = sessions.account
  WHERE sessions.id = ?1 AND sessions.until > ?2 AND accounts.confirmed IS NOT NULL`;

/// Учётная запись вошедшего — с номером сессии (`session`) — или `null`.
export async function signedIn(env, request, now) {
  const token = sessionToken(request);
  if (token === null) return null;
  return env.ORDERS.prepare(SIGNED_IN).bind(await sha256(token), now).first();
}

/// Тело запроса учётной записи: `{ input }` — объект JSON — или `{ out }` —
/// готовый отказ.
async function accountBody(request) {
  if (Number(request.headers.get("Content-Length") ?? 0) > MAX_ACCOUNT_BODY) return { out: reply(413, { error: "too large" }) };
  const text = await capped(request, MAX_ACCOUNT_BODY);
  if (text === null) return { out: reply(413, { error: "too large" }) };
  try {
    const input = JSON.parse(text);
    if (typeof input === "object" && input !== null && !Array.isArray(input)) return { input };
  } catch {}
  return { out: reply(400, { error: "json" }) };
}

/// Утёк ли пароль запроса — по заголовку зоны.
function leaked(request) {
  return LEAKED.includes(request.headers.get("Exposed-Credential-Check") ?? "");
}

// Попытка входа, регистрации или сброса записывается, только если за окно
// их того же вида меньше предела: подсчёт и запись — одна инструкция.
const ATTEMPT = `INSERT INTO attempts (kind, at) SELECT ?1, ?2
  WHERE (SELECT count(*) FROM attempts WHERE kind = ?1 AND at > ?2 - ?3) < ?4`;

/// Взять попытку вида `kind` из предела сайта: `false` — предел исчерпан.
async function attempt(env, kind, now) {
  const { meta } = await env.ORDERS.prepare(ATTEMPT).bind(kind, now, ATTEMPT_WINDOW_MS, ATTEMPTS).run();
  return meta.changes === 1;
}

function busy() {
  return reply(429, { error: "busy" }, { "Retry-After": String(ATTEMPT_WINDOW_MS / 1000) });
}

// Просьба письма «подтвердите» — регистрация или «отправить снова» — попытка
// вида `register`, но пределов у неё два: за `ATTEMPT_WINDOW_MS` и за сутки.
// Подсчёт обоих и запись — одна инструкция. Попытки этого вида живут сутки
// (`accountChores`).
const SIGNUP = `INSERT INTO attempts (kind, at) SELECT 'register', ?1
  WHERE (SELECT count(*) FROM attempts WHERE kind = 'register' AND at > ?1 - ?2) < ?3
    AND (SELECT count(*) FROM attempts WHERE kind = 'register' AND at > ?1 - ?4) < ?5`;

/// Взять место письма «подтвердите» из обоих пределов сайта: `false` — места нет.
async function signup(env, now) {
  const { meta } = await env.ORDERS.prepare(SIGNUP).bind(now, ATTEMPT_WINDOW_MS, ATTEMPTS, DAY_MS, CONFIRMS_PER_DAY).run();
  return meta.changes === 1;
}

/// Попыток вида `kind` за сутки — у видов, которые столько живут: `register`
/// и `reset`.
async function today(env, kind, now) {
  const { n } = await env.ORDERS.prepare("SELECT count(*) AS n FROM attempts WHERE kind = ?1 AND at > ?2 - ?3").bind(kind, now, DAY_MS).first();
  return n;
}

/// Мест больше нет до завтра: отказ один для любой почты, а продавцу — письмо,
/// одно в сутки (`tellSeller`); отметка о нём — после ответа.
function full(env, ctx, now) {
  later(ctx, env.ORDERS.prepare(SIGNUPS_FULL).bind(now).run());
  return reply(429, { error: "full" }, { "Retry-After": String(DAY_MS / 1000) });
}

// Попытка пароля по почте — до хэша и одной инструкцией: счёт неудач подряд
// растёт заранее (верный пароль его потом снимает; неудача старше
// `FAILS_FORGET_MS` начинает его заново), а с `FAILS`-й попытки вход
// закрывается паузой, вдвое длиннее с каждой следующей, не дольше
// `MAX_PAUSE_MS`. Пока пауза идёт, инструкция не пишет ничего и строки не
// возвращает: параллельные запросы её не обойдут (ревью безопасности 0.0.302
// — прежде пауза читалась до хэша, а неудача писалась после, и 30 запросов
// разом хэшировались все). Выражения SET и условие видят прежнюю строку.
const CLAIM = `INSERT INTO failures (who, count, last, until) VALUES (?1, 1, ?2, CASE WHEN 1 >= ?3 THEN ?2 + ?4 ELSE 0 END)
  ON CONFLICT (who) DO UPDATE SET
    count = CASE WHEN last < ?2 - ?6 THEN 1 ELSE count + 1 END,
    until = CASE WHEN (CASE WHEN last < ?2 - ?6 THEN 1 ELSE count + 1 END) >= ?3
      THEN ?2 + min(?5, ?4 << min((CASE WHEN last < ?2 - ?6 THEN 1 ELSE count + 1 END) - ?3, 20))
      ELSE 0 END,
    last = ?2
  WHERE failures.until <= ?2
  RETURNING until`;

/// Взять попытку пароля по почте с SHA-256 `who`: 0 — взята, иначе — момент,
/// до которого вход закрыт.
async function claim(env, who, now) {
  const taken = await env.ORDERS.prepare(CLAIM).bind(who, now, FAILS, PAUSE_MS, MAX_PAUSE_MS, FAILS_FORGET_MS).first();
  if (taken !== null) return 0;
  const held = await env.ORDERS.prepare("SELECT until FROM failures WHERE who = ?1").bind(who).first();
  return Math.max(held?.until ?? 0, now + 1000);
}

function paused(until, now) {
  return reply(429, { error: "wait" }, { "Retry-After": String(Math.ceil((until - now) / 1000)) });
}

// Письмо учётной записи записывается, только если прошлое того же вида было
// раньше `LETTER_EVERY_MS` и за сутки их меньше `LETTERS_PER_DAY`. Предел —
// у каждого вида свой: пять «подтвердите» за день не закрывают сброс пароля.
const LETTER = `INSERT INTO letters (account, kind, at) SELECT ?1, ?2, ?3
  WHERE NOT EXISTS (SELECT 1 FROM letters WHERE account = ?1 AND kind = ?2 AND at > ?3 - ?4)
    AND (SELECT count(*) FROM letters WHERE account = ?1 AND kind = ?2 AND at > ?3 - ?5) < ?6`;

/// Взять письмо из предела учётной записи: `false` — сейчас нельзя.
async function letterAllowed(env, account, kind, now) {
  const { meta } = await env.ORDERS.prepare(LETTER).bind(account, kind, now, LETTER_EVERY_MS, DAY_MS, LETTERS_PER_DAY).run();
  return meta.changes === 1;
}

/// Виды писем: подтвердить почту, «у вас уже есть учётная запись» (на
/// регистрацию занятой почтой), сбросить пароль, «учётная запись удалена»
/// (ՀՕ-49-Ն, ст. 21, ч. 6), «удалим через 30 дней без входа» и «удалена без
/// входа».
export const LETTERS = ["confirm", "already", "reset", "deleted", "warn", "removed"];

// Слова писем (сессия 3) — строки таблицы ядра `Key::Letter…`, JSON'ом: ядра
// JavaScript не видит, а что слова одни, сверяет тест
// `the_letters_say_the_words_of_the_table` (`crates/sw`, `landing/account.rs`);
// разошлись — он печатает верный текст этой постоянной. `before` — абзацы до
// ссылки, `link` — подпись ссылки, `after` — после неё; `hello` и `auto` —
// первый и последний абзац каждого письма.
const LETTER_WORDS = {
  "hy": {
    "hello": "Բարև ձեզ։",
    "auto": "Այս նամակն ուղարկվել է ավտոմատ կերպով, և դրան պատասխանել հնարավոր չէ։ Վաճառողի կոնտակտները Kvartik-ի կայքի ցանկացած էջի ներքևում են։",
    "confirm": {
      "subject": "Kvartik՝ հաստատեք փոստը",
      "before": [
        "Այս փոստը նշել են Kvartik-ի կայքում՝ գնորդի նոր օգտահաշվի համար։ Մուտք գործելու համար նախ հաստատեք փոստը. բացեք հղումը և սեղմեք «Հաստատել փոստը»։"
      ],
      "link": "Հաստատել փոստը",
      "after": [
        "Հղումը գործում է 24 ժամ և մեկ անգամ։",
        "Գաղտնաբառն այն է, որը տրվել է այս փոստի առաջին գրանցման ժամանակ։ Եթե այն չի ընդունվում կամ առաջինը դուք չեք գրանցվել, մուտքի էջում սեղմեք «Մոռացե՞լ եք գաղտնաբառը» և սահմանեք ձեր գաղտնաբառը։",
        "Եթե օգտահաշիվը դուք չեք ստեղծել, ոչինչ մի արեք. առանց հաստատման այն կջնջվի 7 օրից։"
      ]
    },
    "already": {
      "subject": "Kvartik՝ այս փոստով օգտահաշիվ արդեն կա",
      "before": [
        "Kvartik-ի կայքում փորձել են այս փոստով օգտահաշիվ ստեղծել, բայց այն արդեն կա։ Նորը չի ստեղծվել, և հիմա մուտքագրված գաղտնաբառը չի գործում. մնացել է նախկինը։",
        "Եթե դա դուք էիք, մուտք գործեք նախկին գաղտնաբառով։ Եթե այն չեք հիշում, մուտքի էջում սեղմեք «Մոռացե՞լ եք գաղտնաբառը»։"
      ],
      "link": "Մուտք գործել",
      "after": [
        "Եթե դա դուք չէիք, ոչինչ անել պետք չէ։"
      ]
    },
    "reset": {
      "subject": "Kvartik՝ նոր գաղտնաբառ",
      "before": [
        "Kvartik-ի կայքում խնդրել են փոխել այս փոստով օգտահաշվի գաղտնաբառը։ Բացեք հղումը և սահմանեք նորը։"
      ],
      "link": "Սահմանել նոր գաղտնաբառ",
      "after": [
        "Հղումը գործում է մեկ ժամ և մեկ անգամ։ Գաղտնաբառը փոխելուց հետո բոլոր սարքերում պետք կլինի նորից մուտք գործել։",
        "Եթե դա դուք չեք խնդրել, ոչինչ մի արեք. գաղտնաբառը կմնա նախկինը։"
      ]
    },
    "deleted": {
      "subject": "Kvartik՝ օգտահաշիվը ջնջված է",
      "before": [
        "Kvartik-ի կայքում այս փոստով օգտահաշիվը ջնջել են՝ մուտքագրելով դրա գաղտնաբառը։ Փոստի հասցեն ու գաղտնաբառը ջնջված են կայքից։",
        "Գնված բանալիները շարունակում են աշխատել, իսկ պատվերները մնում են վաճառողի մոտ՝ առանց ձեր փոստի։",
        "Եթե այն դուք չեք ջնջել, գրեք վաճառողին։"
      ]
    },
    "warn": {
      "subject": "Kvartik՝ օգտահաշիվը կջնջվի 30 օրից",
      "before": [
        "Kvartik-ի կայքում այս փոստով օգտահաշիվ գրեթե երեք տարի մուտք չեն գործել։ 30 օրից այն կջնջվի։",
        "Եթե այն պետք է, մուտք գործեք։ Եթե գաղտնաբառը չեք հիշում, մուտքի էջում սեղմեք «Մոռացե՞լ եք գաղտնաբառը», սահմանեք նորը և մուտք գործեք։"
      ],
      "link": "Մուտք գործել",
      "after": [
        "Եթե պետք չէ, ոչինչ մի արեք։ Գնված բանալիներն աշխատում են նաև առանց օգտահաշվի, իսկ պատվերները կմնան վաճառողի մոտ՝ առանց ձեր փոստի։"
      ]
    },
    "removed": {
      "subject": "Kvartik՝ օգտահաշիվը ջնջված է",
      "before": [
        "Kvartik-ի կայքում այս փոստով օգտահաշիվ երեք տարի մուտք չեն գործել, և այն ջնջված է, ինչպես զգուշացրել էինք նամակով։ Փոստի հասցեն ու գաղտնաբառը ջնջված են կայքից։",
        "Գնված բանալիները շարունակում են աշխատել, իսկ պատվերները մնում են վաճառողի մոտ՝ առանց ձեր փոստի։",
        "Եթե օգտահաշիվ նորից պետք լինի, ստեղծեք նորը։"
      ]
    }
  },
  "ru": {
    "hello": "Здравствуйте!",
    "auto": "Это письмо отправлено автоматически, ответить на него нельзя. Контакты продавца — внизу любой страницы сайта Kvartik.",
    "confirm": {
      "subject": "Kvartik: подтвердите почту",
      "before": [
        "Эту почту указали на сайте Kvartik для новой учётной записи покупателя. Чтобы войти, сначала подтвердите почту: откройте ссылку и нажмите «Подтвердить почту»."
      ],
      "link": "Подтвердить почту",
      "after": [
        "Ссылка действует 24 часа и один раз.",
        "Пароль — тот, который задали при первой регистрации этой почты. Если он не подходит или первыми регистрировались не вы, нажмите на странице входа «Забыли пароль?» и задайте свой.",
        "Если учётную запись заводили не вы, ничего не делайте: без подтверждения она удалится через 7 дней."
      ]
    },
    "already": {
      "subject": "Kvartik: учётная запись с этой почтой уже есть",
      "before": [
        "На сайте Kvartik попробовали завести учётную запись с этой почтой, а она уже есть. Новую мы не завели, и пароль, который ввели сейчас, не действует: остался прежний.",
        "Если это были вы, войдите с прежним паролем. Не помните его — нажмите на странице входа «Забыли пароль?»."
      ],
      "link": "Войти",
      "after": [
        "Если это были не вы, делать ничего не нужно."
      ]
    },
    "reset": {
      "subject": "Kvartik: новый пароль",
      "before": [
        "На сайте Kvartik попросили сменить пароль учётной записи с этой почтой. Откройте ссылку и задайте новый."
      ],
      "link": "Задать новый пароль",
      "after": [
        "Ссылка действует час и один раз. После смены пароля на всех устройствах понадобится войти снова.",
        "Если просили не вы, ничего не делайте: пароль останется прежним."
      ]
    },
    "deleted": {
      "subject": "Kvartik: учётная запись удалена",
      "before": [
        "Учётную запись с этой почтой на сайте Kvartik удалили, введя её пароль. Адрес почты и пароль стёрты с сайта.",
        "Купленные ключи работают дальше, а заказы остаются у продавца без вашей почты.",
        "Если удалили её не вы, напишите продавцу."
      ]
    },
    "warn": {
      "subject": "Kvartik: учётная запись удалится через 30 дней",
      "before": [
        "В учётную запись с этой почтой на сайте Kvartik не входили почти три года. Через 30 дней она удалится.",
        "Если она нужна, войдите. Не помните пароль — нажмите на странице входа «Забыли пароль?», задайте новый и войдите."
      ],
      "link": "Войти",
      "after": [
        "Если не нужна, ничего не делайте. Купленные ключи работают и без учётной записи, а заказы останутся у продавца без вашей почты."
      ]
    },
    "removed": {
      "subject": "Kvartik: учётная запись удалена",
      "before": [
        "В учётную запись с этой почтой на сайте Kvartik не входили три года, и она удалена, как мы предупреждали письмом. Адрес почты и пароль стёрты с сайта.",
        "Купленные ключи работают дальше, а заказы остаются у продавца без вашей почты.",
        "Понадобится учётная запись снова — заведите новую."
      ]
    }
  },
  "en": {
    "hello": "Hello!",
    "auto": "This email was sent automatically, and replies to it are not read. The seller’s contacts are at the bottom of every page of the Kvartik site.",
    "confirm": {
      "subject": "Kvartik: confirm your email",
      "before": [
        "This email address was entered on the Kvartik site for a new buyer account. To sign in, first confirm your email: open the link and press “Confirm my email”."
      ],
      "link": "Confirm my email",
      "after": [
        "The link works for 24 hours and only once.",
        "The password is the one set when this email was first registered. If it doesn’t work, or if it wasn’t you who registered first, press “Forgot your password?” on the sign-in page and set your own.",
        "If you didn’t create the account, do nothing: without confirmation it will be deleted in 7 days."
      ]
    },
    "already": {
      "subject": "Kvartik: there is already an account with this email",
      "before": [
        "Someone tried to create an account with this email on the Kvartik site, but there already is one. No new account was created, and the password entered just now does not work: the old one stays.",
        "If it was you, sign in with the old password. If you don’t remember it, press “Forgot your password?” on the sign-in page."
      ],
      "link": "Sign in",
      "after": [
        "If it wasn’t you, there is nothing you need to do."
      ]
    },
    "reset": {
      "subject": "Kvartik: new password",
      "before": [
        "Someone asked to change the password of the account with this email on the Kvartik site. Open the link and set a new one."
      ],
      "link": "Set a new password",
      "after": [
        "The link works for an hour and only once. After the change you will need to sign in again on all your devices.",
        "If it wasn’t you, do nothing: the password will stay the same."
      ]
    },
    "deleted": {
      "subject": "Kvartik: the account has been deleted",
      "before": [
        "The account with this email on the Kvartik site was deleted by someone who entered its password. The email address and the password have been erased from the site.",
        "The keys you bought keep working, and the orders stay with the seller without your email.",
        "If it wasn’t you who deleted it, write to the seller."
      ]
    },
    "warn": {
      "subject": "Kvartik: the account will be deleted in 30 days",
      "before": [
        "Nobody has signed in to the account with this email on the Kvartik site for almost three years. It will be deleted in 30 days.",
        "If you need it, sign in. If you don’t remember the password, press “Forgot your password?” on the sign-in page, set a new one and sign in."
      ],
      "link": "Sign in",
      "after": [
        "If you don’t need it, do nothing. The keys you bought work without an account, and the orders will stay with the seller without your email."
      ]
    },
    "removed": {
      "subject": "Kvartik: the account has been deleted",
      "before": [
        "Nobody signed in to the account with this email on the Kvartik site for three years, and it has been deleted, as we warned you by email. The email address and the password have been erased from the site.",
        "The keys you bought keep working, and the orders stay with the seller without your email.",
        "If you need an account again, create a new one."
      ]
    }
  }
};

function escaped(words) {
  return words.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
}

/// Письмо `{ kind, lang, link }` словами: тема, текст и простой HTML — без
/// картинок, стилей с чужого адреса и слежки, с одной ссылкой — своей; у вида
/// без ссылки её нет. Почты и другого ввода в словах нет: чужая регистрация не
/// вложит в письмо своих слов.
export function letterWords({ kind, lang, link }) {
  const words = LETTER_WORDS[lang] ?? LETTER_WORDS.hy;
  const own = words[kind];
  if ((own.link === undefined) !== (link === null)) throw new Error("ссылка не того письма");
  return laidOut(LETTER_WORDS[lang] ? lang : "hy", own.subject, [words.hello, ...own.before],
    link === null ? null : { words: own.link, href: link }, [...(own.after ?? []), words.auto]);
}

/// Письмо абзацами `before` и `after` со ссылкой `link` (`{ words, href }` или
/// `null`) между ними: тема, текст и HTML одними словами.
function laidOut(lang, subject, before, link, after) {
  const html = (list) => list.map((one) => `<p>${escaped(one)}</p>\n`).join("");
  return {
    subject,
    text: `${[...before, ...(link === null ? [] : [`${link.words}\n${link.href}`]), ...after].join("\n\n")}\n`,
    html: `<!DOCTYPE html>
<html lang="${lang}">
<head><meta charset="utf-8"><title>${escaped(subject)}</title></head>
<body style="font-family:sans-serif;line-height:1.5">
${html(before)}${link === null ? "" : `<p><a href="${escaped(link.href)}">${escaped(link.words)}</a></p>\n`}${html(after)}</body>
</html>
`,
  };
}

// Cloudflare Email Sending (решение человека 2026-12-21) — REST API токеном
// (docs Cloudflare, Email Service, «REST API», «Limits», «Send bindings»,
// сверено 2026-12-22), а не привязкой `send_email`: привязки у Pages Functions
// нет (список — docs Pages, «Bindings»), а письма шлют двое — функция сайта
// и Worker сверки `kvartik-orders` этим же файлом, — и вызов один у обоих,
// и у локального прогона. Секреты — `EMAIL_ACCOUNT` (номер аккаунта
// Cloudflare) и `EMAIL_TOKEN` (право только Email Sending: Edit): нет хоть
// одного — письма не уходят никуда.
const EMAIL_API = "https://api.cloudflare.com/client/v4/accounts/";
/// Отправитель: домен заведён в Email Sending, ящика для ответов нет.
const EMAIL_FROM = { address: "no-reply@kvartik.com", name: "Kvartik" };
/// Сервис молчит дольше — письма нет. Дважды с паузой — короче 30 с, которые
/// функции даются после ответа (docs Workers, «waitUntil»).
const EMAIL_MS = 10_000;
/// Ответ сервиса — номер письма и адреса; больше — не он.
const MAX_EMAIL_ANSWER = 16 * 1024;

/// Отказы сервиса, причина которых — не адрес покупателя: письма не уходят
/// и другим, а страница уже сказала «отправлено», — и продавцу о них письмо
/// (`mailRefused`; решение человека 2026-12-23). Коды — таблицы ошибок сервиса
/// (docs Cloudflare, Email Service, «REST API» и «Limits», сверено
/// 2026-12-23): по коду HTTP, а у 403 — ещё и по коду сервиса. Что код значит —
/// и что сделать. Здесь нет: 400 — адрес в списке отказов (10205) или само
/// письмо, — и 5xx: это сбой сервиса, а не отказ. У 429 код один
/// и у дневной квоты, и у всплеска скорости: который из двух, ответ не говорит,
/// и слова этого не решают.
const MAIL_REFUSALS = {
  401: ["Токен писем Cloudflare не принял: он отозван, истёк или не тот.",
    "Это письмо отправил Worker kvartik-orders, и его токен сейчас работает: проверьте токен у сайта. Выпустите новый с одним правом Email Sending: Edit, положите его секретом EMAIL_TOKEN и сайту (Workers & Pages → kvartik → Production), и Worker'у, а потом выложите сайт через CI («Re-run all jobs»)."],
  403: ["Cloudflare запретил отправку. Код сервиса незнакомый: что он значит — в документации Cloudflare, Email Service → REST API, «Error responses».",
    "Посмотрите в панели Cloudflare домен kvartik.com: Compute → Email Service → Email Sending, — и тариф: Workers & Pages → Plans."],
  10102: ["У токена писем нет права отправлять письма.",
    "Это письмо отправил Worker kvartik-orders, и у его токена право есть: проверьте токен у сайта. Выпустите новый с одним правом Email Sending: Edit, положите его секретом EMAIL_TOKEN и сайту (Workers & Pages → kvartik → Production), и Worker'у, а потом выложите сайт через CI («Re-run all jobs»)."],
  10105: ["Аккаунту Cloudflare сервис писем недоступен.", "Проверьте тариф: Workers & Pages → Plans — нужен Paid."],
  10203: ["Отправка писем выключена у домена или у всего аккаунта Cloudflare.",
    "Включите её: Compute → Email Service → Email Sending → kvartik.com."],
  10204: ["Домен kvartik.com не настроен для отправки писем.",
    "Посмотрите Compute → Email Service → Email Sending → kvartik.com: домен должен быть Enabled, а записи DNS — Configured."],
  10207: ["Cloudflare приостановил отправку писем у всего аккаунта — так бывает, когда ящики возвращают письма или люди на них жалуются.",
    "Посмотрите журнал отправки (Compute → Email Service → Email Sending → Activity log) — кому шли письма и чем кончились, — и напишите в поддержку Cloudflare. Пока отправку не вернут, не уйдёт ничего."],
  10208: ["Тариф Cloudflare пускает письма только на подтверждённые адреса аккаунта: ваш — подтверждён, а покупателям не уходит ни одно.",
    "Подключите Workers Paid: Workers & Pages → Plans → Paid."],
  404: ["Сервис не нашёл аккаунт Cloudflare или домен.",
    "Проверьте секрет EMAIL_ACCOUNT у сайта и у Worker'а kvartik-orders — номер аккаунта, 32 знака, — и что домен kvartik.com есть в Compute → Email Service → Email Sending."],
  409: ["Домен kvartik.com в сервисе писем ещё настраивается.",
    "Дождитесь, пока в Compute → Email Service → Email Sending домен станет Enabled, а записи DNS — Configured."],
  429: ["Сервис ограничил отправку: это или дневная квота аккаунта, или слишком много писем подряд — который из двух случаев, ответ не говорит.",
    "Посмотрите, сколько писем ушло за сутки: Compute → Email Service → Email Sending → Activity log. Единицы — скорее всплеск, делать ничего не нужно. Сотни — похоже на квоту: посмотрите, кому они шли (запрос — в инструкции). Покупателям — попросите квоту поднять: Manage account → Settings → Limits → Request increase. Одному человеку на многие адреса — не поднимайте: закройте его IP, а не помогло — выключите на сайте учётные записи. Как — в инструкции."],
};

/// Настроен ли сервис писем: оба секрета на месте.
function emailing(env) {
  return typeof env.EMAIL_TOKEN === "string" && env.EMAIL_TOKEN !== "" && /^[0-9a-f]{32}$/.test(env.EMAIL_ACCOUNT ?? "");
}

/// Есть ли чем слать письма: сервис или список проверок.
function mailing(env) {
  return Array.isArray(env.OUTBOX) || emailing(env);
}

/// Код сервиса «адрес в списке отказов». Из ответов 400 об адресе говорит он
/// один: 10001, 10200, 10201 и 10202 — это письмо, которое сломали мы (docs
/// Cloudflare, Email Service, «REST API», «Error responses», сверено 2026-12-24).
/// Им же сервис отвечает и на отправителя в списке отказов («or suppressed
/// sender») — отличить нечем, но тогда письма не уходят никому.
const SUPPRESSED = 10205;

/// Отдать письмо сервису: `true` — он его принял и адрес не отверг, `false` —
/// отверг, `null` — сейчас не взял (занят, сбой, не ответил). Код 200 ещё не
/// отправка: адрес, который не принимает почту или стоит в списке отказов,
/// приходит в нём же (`permanent_bounces`, `suppressed_recipients`).
/// В журнал — вид письма и числа ответа: ни почты, ни ссылки, ни токена, и
/// слов сервиса тоже нет — в них бывает адрес. Те же числа — `refused`, когда
/// отказ не из-за адреса (`MAIL_REFUSALS`), а отказ из-за самого адреса —
/// `bounced`: только прямым словом сервиса, и ответ, который говорит об адресе
/// и «принят», и «отвергнут», им не считается.
async function cloudflareEmail(env, letter, refused, bounced) {
  const response = await fetch(`${EMAIL_API}${env.EMAIL_ACCOUNT}/email/sending/send`, {
    method: "POST",
    headers: { Authorization: `Bearer ${env.EMAIL_TOKEN}`, "Content-Type": "application/json" },
    // `Auto-Submitted` (RFC 3834) — чтобы автоответчики не отвечали.
    body: JSON.stringify({ from: EMAIL_FROM, to: letter.to, ...(letter.words ?? letterWords(letter)), headers: { "Auto-Submitted": "auto-generated" } }),
    // Переадресация унесла бы токен и почту по чужому адресу.
    redirect: "manual",
    signal: AbortSignal.timeout(EMAIL_MS),
  });
  const text = await capped(response, MAX_EMAIL_ANSWER);
  let answer = null;
  try {
    answer = JSON.parse(text ?? "");
  } catch {}
  const listed = (name) => (Array.isArray(answer?.result?.[name]) ? answer.result[name].length : 0);
  const heard = response.status === 200 && answer?.success === true;
  const reached = listed("delivered") + listed("queued") > 0;
  const rejected = listed("permanent_bounces") + listed("suppressed_recipients") > 0;
  const taken = heard && reached && !rejected;
  if (!taken) {
    const code = Number(answer?.errors?.[0]?.code);
    console.error(`письмо «${letter.kind}» не отправлено: сервис ответил ${response.status}${code ? `, код ${code}` : ""}`);
    if (Object.hasOwn(MAIL_REFUSALS, response.status)) refused(`${response.status}${code ? ` ${code}` : ""}`);
    if ((heard && rejected && !reached) || (response.status === 400 && code === SUPPRESSED)) bounced();
    if (response.status === 429 || response.status >= 500) return null;
  }
  return taken;
}

/// Отправка писем — одним интерфейсом `{ send(letter, refused, bounced) →
/// Promise }` с `true` (ушло), `false` (отвергнуто) или `null` (сейчас не
/// вышло), а отказ не из-за адреса сервис называет ещё и `refused` — числами
/// ответа, — а из-за самого адреса — `bounced`: сервис
/// отправки — реализация здесь, и только здесь; другой сервис (Resend, Amazon
/// SES) — другая функция и свои слова отказов вместо `cloudflareEmail`
/// и `MAIL_REFUSALS`. Письмо —
/// `{ to, kind, lang, link }`: почта, вид (`LETTERS`), язык и ссылка на
/// страницу учётной записи (у `deleted` и `removed` — `null`), — а у письма
/// продавцу (`tellSeller`) слова готовые — `words`.
export function mailer(env, url) {
  // Тесты: письмо — в список `OUTBOX`. Настройки выкладки — строки, и список
  // там не встанет.
  if (Array.isArray(env.OUTBOX)) {
    return {
      send: async (letter) => {
        // Тест может отказать письму на свой выбор (`refuse`): так сервис
        // писем отвечает на адрес, которому письмо не уходит.
        if (typeof env.OUTBOX.refuse === "function" && env.OUTBOX.refuse(letter)) return false;
        env.OUTBOX.push(letter);
        return true;
      },
    };
  }
  if (emailing(env)) return { send: (letter, refused = () => {}, bounced = () => {}) => cloudflareEmail(env, letter, refused, bounced) };
  // Локально без секретов (`wrangler pages dev`): письмо — в журнал, чтобы
  // пройти путь ссылкой.
  if (url !== null && LOCAL_HOSTS.includes(url.hostname)) {
    return {
      send: async (letter) => {
        console.log(`письмо-заглушка, наружу не ушло: ${letter.kind} ${letter.lang} → ${letter.to}${letter.link ? ` ${letter.link}` : ""}`);
        return true;
      },
    };
  }
  // Выкладка без секретов. Ни почты, ни ссылки — в журнал.
  return {
    send: async (letter) => {
      console.error(`письмо «${letter.kind}» не отправлено: сервис писем не настроен`);
      return false;
    },
  };
}

/// Пауза перед вторым заходом письма, которого больше никто не попросит.
const LETTER_AGAIN_MS = 1000;

/// Отправить письмо — одна функция для всех: ушло ли оно. Сбой — `false`, не
/// исключение; в журнал — только имя ошибки: в её словах бывает кусок ответа
/// с почтой. Письмо без ссылки — «удалена»: почты в базе уже нет, и послать
/// его потом некому, — поэтому сейчас не вышло — ещё один заход (`again`).
/// `now` — момент письма покупателю: отказ сервиса не из-за адреса — повод
/// письма продавцу. Решает последний заход: письмо, которое ушло со второго,
/// поводом не было (ревью 0.0.309). У письма самому продавцу `now` — `null`:
/// отказ ему поводом не считается — иначе письмо звало бы само себя. `bounced`
/// зовётся, когда сервис отказал из-за самого адреса.
async function letter(env, url, now, message, again = message.link === null ? 1 : 0, bounced = () => {}) {
  for (let left = again; ; left -= 1) {
    let sent = null;
    let refusal = null;
    try {
      sent = await mailer(env, url).send(message, (answer) => { refusal = answer; }, bounced);
    } catch (error) {
      console.error(`письмо «${message.kind}» не отправлено: ${error?.name}`);
    }
    if (sent !== null || left === 0) {
      if (refusal !== null && now !== null) await mailRefused(env, now, refusal);
      return sent === true;
    }
    await new Promise((done) => setTimeout(done, LETTER_AGAIN_MS));
  }
}

/// Ссылка письма — страница учётной записи языка `lang`, токен — во
/// фрагменте (`#confirm=…`, `#reset=…`).
function accountLink(url, lang, fragment = "") {
  const origin = url === null ? `https://${SITE}` : url.origin;
  return `${origin}${ACCOUNT_PAGES[lang] ?? ACCOUNT_PAGES.hy}${fragment}`;
}

const TOKEN_INSERT = "INSERT INTO tokens (id, kind, account, created, until) VALUES (?1, ?2, ?3, ?4, ?5)";

/// Новая ссылка вида `kind` для учётной записи `account`: токен — в письмо,
/// его SHA-256 — в базу.
async function newLink(env, account, kind, now, life) {
  const token = newToken();
  await env.ORDERS.prepare(TOKEN_INSERT).bind(await sha256(token), kind, account, now, now + life).run();
  return token;
}

/// SHA-256 токена ссылки из тела — или `null`: не токен.
async function tokenId(token) {
  return typeof token === "string" && TOKEN.test(token) ? sha256(token) : null;
}

/// Учётная запись живой ссылки: подзапрос по SHA-256 токена (`?1`), виду
/// (`?2`) и моменту (`?3`). Ссылка тратится в той же пачке, что делает своё
/// дело (ревью данных 0.0.302): отдельным шагом раньше записи сбой между
/// ними сжёг бы ссылку, не сменив пароль, — а писем всего пять в сутки.
const LINKED = "(SELECT account FROM tokens WHERE id = ?1 AND kind = ?2 AND until > ?3)";
const SPENT = "DELETE FROM tokens WHERE id = ?1 AND kind = ?2 AND until > ?3";

const ACCOUNT_INSERT = `INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created)
  VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) ON CONFLICT (email) DO NOTHING`;
const BY_EMAIL = "SELECT * FROM accounts WHERE email = ?1";

/// `POST /api/account/register` — `{"email","password","lang","privacy"}`.
/// Ответ — «письмо отправлено» и для занятой почты; учётную запись, хэш
/// и письмо функция делает после ответа (`registered`).
async function register(request, env, url, ctx, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const email = emailFrom(input.email);
  if (email === null) return reply(400, { error: "email" });
  const password = passwordFrom(input.password, true);
  if (password === null) return reply(400, { error: "password" });
  if (!LANGS.includes(input.lang)) return reply(400, { error: "lang" });
  if (input.privacy !== PRIVACY) return reply(409, { error: "privacy" });
  if (leaked(request)) return reply(400, { error: "leaked" });
  if (!(await signup(env, now))) return (await today(env, "register", now)) >= CONFIRMS_PER_DAY ? full(env, ctx, now) : busy();
  later(ctx, registered(env, url, { email, password, lang: input.lang }, now));
  return reply(200, { sent: true });
}

/// Регистрация после ответа: новая почта — учётная запись и письмо со ссылкой
/// подтверждения, занятая — письмо «у вас уже есть учётная запись». Занятая,
/// но не подтверждённая — снова ссылка подтверждения: её и обещает страница,
/// а войти без неё нельзя (ревью 0.0.303). Пароль остаётся первым: новый
/// подставил бы и тот, кто заводит учётную запись чужой почтой; не подошёл —
/// «Забыли пароль?».
async function registered(env, url, { email, password, lang }, now) {
  const id = crypto.randomUUID().replaceAll("-", "");
  const { salt, hash, params } = await hashed(password);
  const { meta } = await env.ORDERS.prepare(ACCOUNT_INSERT).bind(id, email, hash, salt, params, lang, PRIVACY, now).run();
  if (meta.changes !== 1) {
    const existing = await env.ORDERS.prepare(BY_EMAIL).bind(email).first();
    if (existing?.confirmed === null) {
      await confirmLater(env, url, email, lang, now);
    } else if (existing !== null && (await letterAllowed(env, existing.id, "already", now))) {
      await letter(env, url, now, { to: email, kind: "already", lang, link: accountLink(url, lang) });
    }
    return;
  }
  const token = await newLink(env, id, "confirm", now, CONFIRM_MS);
  if (await letterAllowed(env, id, "confirm", now)) {
    await letter(env, url, now, { to: email, kind: "confirm", lang, link: accountLink(url, lang, `#confirm=${token}`) });
  }
}

/// `POST /api/account/confirm` — `{"token"}` из ссылки письма: почта
/// подтверждена. Ссылка — на один раз.
async function confirm(request, env, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const id = await tokenId(input.token);
  if (id === null) return reply(400, { error: "token" });
  // Отметка и трата ссылки — одной пачкой: двое разом с одной ссылкой —
  // второй её уже не застанет.
  const [marked] = await env.ORDERS.batch([
    env.ORDERS.prepare(`UPDATE accounts SET confirmed = coalesce(confirmed, ?4) WHERE id = ${LINKED}`).bind(id, "confirm", now, now),
    env.ORDERS.prepare(SPENT).bind(id, "confirm", now),
  ]);
  if (marked.meta.changes !== 1) return reply(400, { error: "token" });
  return reply(200, { confirmed: true });
}

/// `POST /api/account/confirm/again` — `{"email","lang"}`: письмо
/// «подтвердите» снова, без входа — до подтверждения его нет (решение человека
/// 2026-12-22). Ответ — один и тот же для любой почты, и когда предел писем
/// (раз в минуту, пять в сутки) письма не пустил: отказ сказал бы, что такая
/// учётная запись есть. Пределы сайта — общие с регистрацией (`signup`): это те
/// же письма на почту, которую назвал вызывающий, и больше `ATTEMPTS` их за окно
/// (решение человека 2026-12-22 об остаточном риске писем) и `CONFIRMS_PER_DAY`
/// за сутки не становится.
async function confirmAgain(request, env, url, ctx, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const email = emailFrom(input.email);
  if (email === null) return reply(400, { error: "email" });
  if (!LANGS.includes(input.lang)) return reply(400, { error: "lang" });
  if (!(await signup(env, now))) return (await today(env, "register", now)) >= CONFIRMS_PER_DAY ? full(env, ctx, now) : busy();
  later(ctx, confirmLater(env, url, email, input.lang, now));
  return reply(200, { sent: true });
}

/// «Подтвердите снова» после ответа: только неподтверждённой учётной записи
/// и только если предел писем позволяет.
async function confirmLater(env, url, email, lang, now) {
  const account = await env.ORDERS.prepare(BY_EMAIL).bind(email).first();
  if (account === null || account.confirmed !== null || !(await letterAllowed(env, account.id, "confirm", now))) return;
  const token = await newLink(env, account.id, "confirm", now, CONFIRM_MS);
  await letter(env, url, now, { to: email, kind: "confirm", lang, link: accountLink(url, lang, `#confirm=${token}`) });
}

const SEEN = "UPDATE accounts SET seen = ?2, warned = NULL, warn_tried = NULL WHERE id = ?1";
// Новый хэш — только поверх того, что проверяли: сброс или смена пароля,
// успевшие между проверкой и записью, не откатываются (ревью данных 0.0.302).
const REHASHED = "UPDATE accounts SET hash = ?2, salt = ?3, params = ?4 WHERE id = ?1 AND hash = ?5";

/// `POST /api/account/login` — `{"email","password"}`: верный пароль
/// подтверждённой учётной записи — новая сессия в cookie. Предел сайта и пауза
/// по почте — до хэша.
async function login(request, env, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const email = emailFrom(input.email);
  const password = passwordFrom(input.password, false);
  if (email === null || password === null) return reply(401, { error: "wrong" });
  if (!(await attempt(env, "login", now))) return busy();
  const who = await sha256(email);
  const until = await claim(env, who, now);
  if (until > 0) return paused(until, now);
  const account = await env.ORDERS.prepare(BY_EMAIL).bind(email).first();
  // Почта не подтверждена — тот же отказ, что и у неверного пароля, и после
  // того же хэша (решение человека 2026-12-22): счёт неудач остаётся занятым,
  // и ни слово, ни время, ни пауза не говорят, что учётная запись есть.
  if (!(await matches(account, password)) || account.confirmed === null) return reply(401, { error: "wrong" });
  // Сессия, отметка входа и снятый счёт неудач — только поверх того хэша, что
  // проверили: сброс или смена пароля, успевшие за время хэша, сессию старому
  // паролю не дают (ревью 0.0.302). Пересчёт старых параметров — последним:
  // он меняет хэш.
  const token = newToken();
  const ours = "(SELECT hash FROM accounts WHERE id = ?2) = ?3";
  const work = [
    env.ORDERS.prepare(`INSERT INTO sessions (id, account, created, until) SELECT ?1, ?2, ?4, ?5 WHERE ${ours}`)
      .bind(await sha256(token), account.id, account.hash, now, now + SESSION_MS),
    env.ORDERS.prepare(`DELETE FROM failures WHERE who = ?1 AND ${ours}`).bind(who, account.id, account.hash),
    env.ORDERS.prepare(`${SEEN} AND hash = ?3`).bind(account.id, now, account.hash),
  ];
  // Параметры хэша подняли — запись пересчитывается новыми при входе.
  if (account.params !== HASH_PARAMS) {
    const fresh = await hashed(password);
    work.push(env.ORDERS.prepare(REHASHED).bind(account.id, fresh.hash, fresh.salt, fresh.params, account.hash));
  }
  const [session] = await env.ORDERS.batch(work);
  if (session.meta.changes !== 1) return reply(401, { error: "wrong" });
  const body = { signed: true };
  if (leaked(request)) body.leaked = true;
  return reply(200, body, { "Set-Cookie": sessionCookie(token) });
}

/// `POST /api/account/logout` — сессия удалена, cookie снята. Без сессии —
/// тоже 200: выйти можно всегда.
async function logout(request, env) {
  const token = sessionToken(request);
  if (token !== null) await env.ORDERS.prepare("DELETE FROM sessions WHERE id = ?1").bind(await sha256(token)).run();
  return reply(200, { signed: false }, { "Set-Cookie": sessionCookie(null) });
}

/// `GET /api/account/me` — почта вошедшего (она подтверждена: `SIGNED_IN`).
async function me(request, env, now) {
  const account = await signedIn(env, request, now);
  if (account === null) return reply(401, { error: "signed out" });
  return reply(200, { email: account.email });
}

const LISTED_ORDERS = `SELECT orders.* FROM account_orders JOIN orders ON orders.id = account_orders.order_id
  WHERE account_orders.account = ?1 ORDER BY orders.created DESC LIMIT ?2`;

/// `GET /api/account/orders` — заказы учётной записи, новые первыми: номер,
/// момент заказа, сумма в лумах и то же, что видит страница заказа (`shown`:
/// у оплаченного — ключ и ссылки на чек). Шлюз здесь не спрашивается:
/// открытый заказ освежает его страница.
async function listed(request, env, now) {
  const account = await signedIn(env, request, now);
  if (account === null) return reply(401, { error: "signed out" });
  const { results } = await env.ORDERS.prepare(LISTED_ORDERS).bind(account.id, MAX_LISTED).all();
  return reply(200, { orders: results.map((order) => ({ id: order.id, created: order.created, amount: order.amount, ...shown(order) })) });
}

/// Вошедший и верный нынешний пароль `password` — для смены пароля и удаления.
/// `{ account }` или `{ out }` — отказ: не вошёл, пауза, неверный пароль.
async function reauthorized(request, env, password, now) {
  const account = await signedIn(env, request, now);
  if (account === null) return { out: reply(401, { error: "signed out" }) };
  // Предел сайта — и здесь: смена пароля и удаление стоят хэша, а верный
  // пароль счёта неудач не копит (ревью безопасности 0.0.302).
  if (!(await attempt(env, "password", now))) return { out: busy() };
  const who = await sha256(account.email);
  const until = await claim(env, who, now);
  if (until > 0) return { out: paused(until, now) };
  if (password === null || !(await matches(account, password))) return { out: reply(403, { error: "wrong" }) };
  await env.ORDERS.prepare("DELETE FROM failures WHERE who = ?1").bind(who).run();
  return { account };
}

/// `POST /api/account/password` — `{"current","password"}`: новый пароль,
/// а все другие сессии и ссылки сброса — прочь.
async function changePassword(request, env, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const fresh = passwordFrom(input.password, true);
  if (fresh === null) return reply(400, { error: "password" });
  if (leaked(request)) return reply(400, { error: "leaked" });
  const checked = await reauthorized(request, env, passwordFrom(input.current, false), now);
  if (checked.out) return checked.out;
  const { account } = checked;
  const { salt, hash, params } = await hashed(fresh);
  // Пароль пишется, только если за время хэша его не сменили и эта сессия
  // жива (сброс снимает все), а сессии и ссылки сброса снимаются, только если
  // записался он: иначе смена из старой сессии пережила бы сброс, а две разом
  // выкинули бы обе (ревью данных 0.0.302).
  const ours = "(SELECT hash FROM accounts WHERE id = ?1) = ?2";
  const [changed] = await env.ORDERS.batch([
    env.ORDERS.prepare(`${REHASHED} AND EXISTS (SELECT 1 FROM sessions WHERE id = ?6 AND account = ?1 AND until > ?7)`)
      .bind(account.id, hash, salt, params, account.hash, account.session, now),
    env.ORDERS.prepare(`DELETE FROM sessions WHERE account = ?1 AND id != ?3 AND ${ours}`).bind(account.id, hash, account.session),
    env.ORDERS.prepare(`DELETE FROM tokens WHERE account = ?1 AND kind = 'reset' AND ${ours}`).bind(account.id, hash),
  ]);
  if (changed.meta.changes !== 1) return reply(409, { error: "stale" });
  return reply(200, { changed: true });
}

/// `POST /api/account/reset` — `{"email","lang"}`: письмо со ссылкой сброса,
/// если такая учётная запись есть. Ответ — один и тот же, а письмо — после
/// него (`resetLater`).
async function reset(request, env, url, ctx, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const email = emailFrom(input.email);
  if (email === null) return reply(400, { error: "email" });
  if (!LANGS.includes(input.lang)) return reply(400, { error: "lang" });
  if (!(await attempt(env, "reset", now))) return busy();
  later(ctx, resetLater(env, url, email, input.lang, now));
  return reply(200, { sent: true });
}

/// Сброс после ответа: новая ссылка — письмом, если предел писем позволяет,
/// а прежние — прочь, когда оно ушло: сервис писем отказал — ссылка прошлого
/// письма ещё действует (ревью 0.0.305). Подтверждённой учётной записи сброс
/// предела сайта за сутки не знает, а неподтверждённой письмо уходит, только
/// пока просьб сброса за сутки — чьих угодно — не больше `CONFIRMS_PER_DAY`:
/// иначе заведённые на выдуманные почты учётные записи получали бы по пять
/// писем в день сбросом, мимо предела «подтвердите». Страница об этом не узнаёт
/// ничего: ответ прежний, а счёт просьб от почт не зависит.
async function resetLater(env, url, email, lang, now) {
  const account = await env.ORDERS.prepare(BY_EMAIL).bind(email).first();
  if (account === null) return;
  if (account.confirmed === null && (await today(env, "reset", now)) > CONFIRMS_PER_DAY) {
    console.error(`письмо «reset» не отправлено: просьб сброса за сутки больше ${CONFIRMS_PER_DAY}, а почта не подтверждена`);
    return;
  }
  if (!(await letterAllowed(env, account.id, "reset", now))) return;
  const token = await newLink(env, account.id, "reset", now, RESET_MS);
  if (await letter(env, url, now, { to: email, kind: "reset", lang, link: accountLink(url, lang, `#reset=${token}`) })) {
    await env.ORDERS.prepare("DELETE FROM tokens WHERE account = ?1 AND kind = 'reset' AND id != ?2").bind(account.id, await sha256(token)).run();
  }
}

/// `POST /api/account/reset/confirm` — `{"token","password"}`: ссылка сброса
/// (час, один раз) и новый пароль; все сессии — прочь, а почта, раз ссылка из
/// неё открыта, — подтверждена. Сессия этого браузера кончается, чья бы она
/// ни была: страница после сброса говорит «войдите», и заказ, сделанный до
/// входа, не должен лечь в учётную запись, которая осталась здесь от другого
/// (ревью 0.0.303).
async function resetConfirm(request, env, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const password = passwordFrom(input.password, true);
  if (password === null) return reply(400, { error: "password" });
  if (leaked(request)) return reply(400, { error: "leaked" });
  const id = await tokenId(input.token);
  // Хэш — только по живой ссылке: иначе ссылкой наугад жгли бы процессор.
  const owner = id === null ? null : await env.ORDERS.prepare(`SELECT id, email FROM accounts WHERE id = ${LINKED}`)
    .bind(id, "reset", now).first();
  if (owner === null) return reply(400, { error: "token" });
  const { salt, hash, params } = await hashed(password);
  // Пароль, отметка почты и трата ссылки — одной пачкой: пароль пишется,
  // только пока ссылка жива, а сессии, ссылки сброса и счётчик неудач
  // снимаются, только если записался он.
  const ours = "(SELECT hash FROM accounts WHERE id = ?1) = ?2";
  const [changed] = await env.ORDERS.batch([
    env.ORDERS.prepare(`UPDATE accounts SET hash = ?4, salt = ?5, params = ?6, confirmed = coalesce(confirmed, ?3) WHERE id = ${LINKED}`)
      .bind(id, "reset", now, hash, salt, params),
    env.ORDERS.prepare(`DELETE FROM sessions WHERE account = ?1 AND ${ours}`).bind(owner.id, hash),
    env.ORDERS.prepare(`DELETE FROM failures WHERE who = ?3 AND ${ours}`).bind(owner.id, hash, await sha256(owner.email)),
    env.ORDERS.prepare(`DELETE FROM tokens WHERE account = ?1 AND kind = 'reset' AND ${ours}`).bind(owner.id, hash),
  ]);
  if (changed.meta.changes !== 1) return reply(400, { error: "token" });
  const here = sessionToken(request);
  if (here !== null) await env.ORDERS.prepare("DELETE FROM sessions WHERE id = ?1").bind(await sha256(here)).run();
  return reply(200, { changed: true }, { "Set-Cookie": sessionCookie(null) });
}

/// Стереть учётную запись `account` одной пачкой: саму запись с почтой
/// и хэшем, только пока она та, что выбрали (`guard` — условие на её строку
/// с параметрами `binds` с `?2`), а за ней — связи с заказами (заказы
/// остаются у продавца), сессии, токены, письма и счётчик неудач. Внешние
/// ключи D1 уносят потомков и сами; здесь они удаляются, только если запись
/// ушла. Возвращает, стёрта ли она: изменений больше нуля, а не ровно одно —
/// D1 считает в `meta.changes` и строки, снятые каскадом (сессии, связи),
/// а по первичному ключу удаляется не больше одной записи (проверено
/// локально, wrangler 4.149.0, 2026-12-21: родитель с двумя потомками — 3).
async function erase(env, account, guard = "", binds = []) {
  const gone = "NOT EXISTS (SELECT 1 FROM accounts WHERE id = ?1)";
  const [removed] = await env.ORDERS.batch([
    env.ORDERS.prepare(`DELETE FROM accounts WHERE id = ?1${guard}`).bind(account.id, ...binds),
    env.ORDERS.prepare(`DELETE FROM account_orders WHERE account = ?1 AND ${gone}`).bind(account.id),
    env.ORDERS.prepare(`DELETE FROM sessions WHERE account = ?1 AND ${gone}`).bind(account.id),
    env.ORDERS.prepare(`DELETE FROM tokens WHERE account = ?1 AND ${gone}`).bind(account.id),
    env.ORDERS.prepare(`DELETE FROM letters WHERE account = ?1 AND ${gone}`).bind(account.id),
    env.ORDERS.prepare(`DELETE FROM failures WHERE who = ?2 AND ${gone}`).bind(account.id, await sha256(account.email)),
  ]);
  return removed.meta.changes > 0;
}

/// `POST /api/account/delete` — `{"password"}`: учётная запись стёрта сразу,
/// заказы остаются у продавца без связи с ней, cookie снята, а письмо «удалена»
/// (ՀՕ-49-Ն, ст. 21, ч. 6) — после ответа.
async function remove(request, env, url, ctx, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  const checked = await reauthorized(request, env, passwordFrom(input.password, false), now);
  if (checked.out) return checked.out;
  const { account } = checked;
  // Только с тем паролем, что проверили: смена или сброс, успевшие за время
  // хэша, удаление останавливают.
  if (!(await erase(env, account, " AND hash = ?2", [account.hash]))) return reply(409, { error: "stale" });
  later(ctx, letter(env, url, now, { to: account.email, kind: "deleted", lang: account.lang, link: null }));
  return reply(200, { deleted: true }, { "Set-Cookie": sessionCookie(null) });
}

const ATTACH = `INSERT INTO account_orders (order_id, account, added)
  SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM orders WHERE id = ?1)
  ON CONFLICT (order_id) DO NOTHING`;

/// `POST /api/account/attach` — `{"order"}`: заказ, сделанный до входа, —
/// к учётной записи по номеру (номер и есть доступ к ключу). Только
/// с подтверждённой почтой (решение человека 2026-12-21) — другой у вошедшего
/// и не бывает; заказ другой учётной записи — отказ `taken`. По ՀՎՀՀ —
/// никогда: он общедоступен.
async function attach(request, env, now) {
  const { input, out } = await accountBody(request);
  if (out) return out;
  if (typeof input.order !== "string" || !/^[0-9a-f]{32}$/.test(input.order)) return reply(400, { error: "order" });
  const account = await signedIn(env, request, now);
  if (account === null) return reply(401, { error: "signed out" });
  const { meta } = await env.ORDERS.prepare(ATTACH).bind(input.order, account.id, now).run();
  if (meta.changes === 1) return reply(200, { attached: true });
  const owner = await env.ORDERS.prepare("SELECT account FROM account_orders WHERE order_id = ?1").bind(input.order).first();
  if (owner === null) return reply(404, { error: "not found" });
  return owner.account === account.id ? reply(200, { attached: true }) : reply(409, { error: "taken" });
}

/// Адреса учётной записи: путь после `/api/account/` → метод и обработчик.
const ACCOUNT_ROUTES = {
  register: ["POST", (request, env, url, ctx, now) => register(request, env, url, ctx, now)],
  confirm: ["POST", (request, env, url, ctx, now) => confirm(request, env, now)],
  "confirm/again": ["POST", (request, env, url, ctx, now) => confirmAgain(request, env, url, ctx, now)],
  login: ["POST", (request, env, url, ctx, now) => login(request, env, now)],
  logout: ["POST", (request, env) => logout(request, env)],
  me: ["GET", (request, env, url, ctx, now) => me(request, env, now)],
  orders: ["GET", (request, env, url, ctx, now) => listed(request, env, now)],
  password: ["POST", (request, env, url, ctx, now) => changePassword(request, env, now)],
  reset: ["POST", (request, env, url, ctx, now) => reset(request, env, url, ctx, now)],
  "reset/confirm": ["POST", (request, env, url, ctx, now) => resetConfirm(request, env, now)],
  delete: ["POST", (request, env, url, ctx, now) => remove(request, env, url, ctx, now)],
  attach: ["POST", (request, env, url, ctx, now) => attach(request, env, now)],
};

/// Адрес учётной записи (`/api/account/…`) у выкладки, где она открыта.
/// Каждый — только со своей страницы (`sameSite`): для cookie с `SameSite`
/// поддомен — тот же сайт.
async function account(request, env, url, ctx) {
  const name = url.pathname.slice(ACCOUNT_PREFIX.length);
  // Только свои адреса: `constructor` и прочие ключи от `Object` — не они.
  if (!Object.hasOwn(ACCOUNT_ROUTES, name)) return reply(404, { error: "not found" });
  const [method, handle] = ACCOUNT_ROUTES[name];
  if (request.method !== method) return reply(405, { error: "method" }, { Allow: method });
  if (!sameSite(request, url)) return reply(403, { error: "cross-site" });
  try {
    return await handle(request, env, url, ctx, Date.now());
  } catch (error) {
    console.error(`учётная запись: ${url.pathname} — ${error}`);
    return reply(503, { error: "storage" });
  }
}

// Уборка учётных записей по расписанию (`reconcile`). Пока учётных записей
// и попыток нет — один вопрос к базе: на Workers Free у вызова 50
// подзапросов, и сверка заказов их считает (`BATCH`).
const ACCOUNTS_BUSY = `SELECT (EXISTS (SELECT 1 FROM accounts) OR EXISTS (SELECT 1 FROM attempts)
  OR EXISTS (SELECT 1 FROM failures)) AS busy`;
// Письмо, которое не ушло, отправляется снова, но после остальных
// (`warn_tried`): иначе пять адресов, которым оно не уходит, держали бы
// очередь всех (ревью данных 0.0.302), — и не раньше чем через `WARN_AGAIN_MS`:
// сверка идёт каждые пять минут, и закрытый ящик получал бы 288 писем в сутки
// (ревью 0.0.305).
const TO_WARN = `SELECT * FROM accounts WHERE warned IS NULL AND coalesce(seen, created) < ?1
  AND coalesce(warn_tried, 0) <= ?3 ORDER BY coalesce(warn_tried, 0), coalesce(seen, created) LIMIT ?2`;
// Отказ письму «удалим» из-за самого адреса — строкой `letters` вида `bounced`
// (писем такого вида нет, и ничьих пределов она не трогает): своей таблицы ради
// двух моментов не нужно, а учётная запись, удалённая любым путём, уносит их
// с собой. Живут они дольше прочих строк — пока счёт идёт (`BOUNCES_OVER`).
const BOUNCED = "INSERT INTO letters (account, kind, at) SELECT id, 'bounced', ?2 FROM accounts WHERE id = ?1";
// Счёт кончен: письмо приняли — дальше обычный путь — или человек вошёл позже
// отказа — счёт с нуля. Сутки запаса — на вход посреди самой сверки: момент входа
// — начало его запроса, и отказ, записанный этой же сверкой, оказался бы на доли
// секунды позже него и дожил бы до следующих трёх лет (ревью 0.0.310). Лишнего
// запас не снимет: письмо «удалим» идёт только тому, кто не входил почти три года.
const BOUNCES_OVER = `EXISTS (SELECT 1 FROM accounts WHERE accounts.id = letters.account
  AND (warned IS NOT NULL OR seen >= letters.at - ${DAY_MS}))`;
// Сколько почта не принимает писем: от первого такого отказа до последнего,
// а не до сегодня и не с дня, когда письмо должно было уйти: сервис писем мог
// всё это время не работать, и это не вина адреса.
const DEAD_MAIL = "(SELECT max(at) - min(at) FROM letters WHERE letters.account = accounts.id AND kind = 'bounced')";
// Удалить по сроку — всегда только после трёх лет без входа: предупреждённых
// `WARN_MS` назад — или тех, чья почта не принимает писем `DEAD_MAIL_MS`. То же
// условие — и в самом удалении (`erase`): между ними человек мог войти.
const REMOVE_WARNED = "warned IS NOT NULL AND warned <= ?2 AND coalesce(seen, created) < ?3";
const REMOVE_DEAD = `warned IS NULL AND ${DEAD_MAIL} >= ?2 AND coalesce(seen, created) < ?3`;
const TO_REMOVE = `SELECT *, warned IS NULL AS dead FROM accounts
  WHERE (${REMOVE_WARNED}) OR (${REMOVE_DEAD.replace("?2", "?4")}) ORDER BY coalesce(seen, created) LIMIT ?1`;

// Неподтверждённые старше `UNCONFIRMED_MS` — все разом: предел пачки не
// догнал бы потока регистраций, а писем здесь нет. Подтверждение, успевшее
// раньше, — в самом условии. Ссылки и письма уносит внешний ключ, заказов
// и сессий у неподтверждённой нет, а счётчик неудач по её почте истекает сам.
const UNCONFIRMED = "accounts WHERE confirmed IS NULL AND created <= ?1";

/// Уборка учётных записей в момент `now`: истёкшие сессии, ссылки, попытки,
/// письма и неудачи — прочь; неподтверждённые через семь дней после
/// регистрации — тоже, без письма; без входа почти три года — письмо «удалим
/// через 30 дней», а без входа три года и с письмом не позже 30 дней назад —
/// удалить с письмом «удалена». Почта `DEAD_MAIL_MS` не принимает писем — удалить
/// и без них обоих. Писем слать нечем — нет и этих удалений. Возвращает, сколько
/// предупреждено, удалено и не подтверждено за срок.
export async function accountChores(env, now) {
  const done = { warned: 0, removed: 0, unconfirmed: 0 };
  const probe = await env.ORDERS.prepare(ACCOUNTS_BUSY).first();
  if (!probe?.busy) return done;
  // Сколько — вопросом в той же пачке: `meta.changes` у D1 считает и унесённые
  // каскадом ссылки и письма.
  const [late] = await env.ORDERS.batch([
    env.ORDERS.prepare(`SELECT count(*) AS late FROM ${UNCONFIRMED}`).bind(now - UNCONFIRMED_MS),
    env.ORDERS.prepare(`DELETE FROM ${UNCONFIRMED}`).bind(now - UNCONFIRMED_MS),
    env.ORDERS.prepare("DELETE FROM sessions WHERE until <= ?1").bind(now),
    env.ORDERS.prepare("DELETE FROM tokens WHERE until <= ?1").bind(now),
    // Просьбы писем — `register` и `reset` — считаются и за сутки.
    env.ORDERS.prepare("DELETE FROM attempts WHERE at <= CASE WHEN kind IN ('register', 'reset') THEN ?2 ELSE ?1 END")
      .bind(now - ATTEMPT_WINDOW_MS, now - DAY_MS),
    env.ORDERS.prepare(`DELETE FROM letters WHERE at <= ?1 AND (kind != 'bounced' OR ${BOUNCES_OVER})`).bind(now - DAY_MS),
    env.ORDERS.prepare("DELETE FROM failures WHERE last <= ?1 AND until <= ?2").bind(now - FAILS_FORGET_MS, now),
  ]);
  done.unconfirmed = late.results[0].late;
  // Писем слать нечем — нет ни письма, ни отметки, ни удаления по сроку:
  // стёртому письмо «удалена» было бы уже не послать.
  if (!mailing(env)) return done;
  const warn = await env.ORDERS.prepare(TO_WARN).bind(now - (KEEP_ACCOUNT_MS - WARN_MS), ACCOUNT_BATCH, now - WARN_AGAIN_MS).all();
  for (const one of warn.results) {
    // Попытка — до письма: ответ пропал или запись не прошла — следующая
    // сверка его не повторит.
    await env.ORDERS.prepare("UPDATE accounts SET warn_tried = ?2 WHERE id = ?1").bind(one.id, now).run();
    let bounced = false;
    const message = { to: one.email, kind: "warn", lang: one.lang, link: accountLink(null, one.lang) };
    if (await letter(env, null, now, message, 0, () => { bounced = true; })) {
      // Вошёл, пока письмо шло, — отметки нет: иначе через три года его удалили
      // бы сразу, по этому старому письму (ревью 0.0.310).
      done.warned += (await env.ORDERS.prepare("UPDATE accounts SET warned = ?2 WHERE id = ?1 AND warned IS NULL AND coalesce(seen, created) < ?3")
        .bind(one.id, now, now - (KEEP_ACCOUNT_MS - WARN_MS)).run()).meta.changes;
    } else if (bounced) {
      await env.ORDERS.prepare(BOUNCED).bind(one.id, now).run();
    }
  }
  const old = await env.ORDERS.prepare(TO_REMOVE).bind(ACCOUNT_BATCH, now - WARN_MS, now - KEEP_ACCOUNT_MS, DEAD_MAIL_MS).all();
  for (const one of old.results) {
    // Условие выбора — и в самом удалении: вошедший между выбором и удалением
    // (вход снимает `warned`) остаётся (ревью данных 0.0.302).
    const removed = await erase(env, one, ` AND ${one.dead ? REMOVE_DEAD : REMOVE_WARNED}`,
      [one.dead ? DEAD_MAIL_MS : now - WARN_MS, now - KEEP_ACCOUNT_MS]);
    if (!removed) continue;
    done.removed += 1;
    // Почта писем не принимает — и «удалена» ей не шлётся.
    if (one.dead) continue;
    // Письмо не ушло — остальные ждут следующей сверки: сервис может не
    // работать. Отказали из-за самого адреса — он работает, и ждать нечего.
    let bounced = false;
    const message = { to: one.email, kind: "removed", lang: one.lang, link: null };
    if (!(await letter(env, null, now, message, 1, () => { bounced = true; })) && !bounced) break;
  }
  return done;
}

// --- Письма продавцу (задача 180 — 2026-12-23) ---
//
// Заказ, которому нужен человек, сам не дойдёт до конца: оплата не сошлась,
// банк не ответил, ключа или чека нет. Раньше об этом говорила только строка
// журнала, и продавец о ней не знал. Сверка по расписанию шлёт ему письмо —
// тем же сервисом, что письма учётной записи (`mailer`), и только с его
// секретами: нет их — письма нет, остаётся строка в журнале.
//
// Поводы (`NEEDS`): `mismatch` и `stale` — состояния оплаты; `no_key` —
// оплачен, а ключа нет `KEY_LATE_MS` и страницу заказа не открывали;
// `key_held` — открывали, а сервер ключа не выдал (`keyHeld`); `no_receipt` —
// а чека нет `RECEIPT_LATE_MS`; `stuck` — чек, который сервер больше не
// отправляет; `till` — касса не работает ни для кого (`till`); `signups` —
// регистрация закрыта до завтра (`full`); `mail` — сервис писем отказал письму
// покупателя, и не из-за его адреса (`mailRefused`). На заказ
// и повод письмо одно; отметка — таблица `notices` (миграция
// `0006_notices.sql`), и ставит её та же инструкция, что выбирает повод: две
// сверки разом одного письма не пошлют. Чек, отправленный заново рукой и снова
// отвергнутый, — новый повод: отправка позже письма (`since`), — а «чека нет»
// у такого считается от письма о «stuck». Сбой кассы — один повод на всех,
// пока его видят хотя бы раз в `SELLER_PAUSE_MS`, и об отдельных заказах «чека
// нет» тогда не пишется. О закрытой регистрации и об отказах сервиса писем
// письмо — одно в сутки, сколько бы раз ни отказали, и только пока отметке
// меньше суток: вчерашнее — уже не новость.
//
// Что в письме — решение человека 2026-12-23: начало номера заказа, день,
// сумма, повод, слова банка или VCR и что делать. Целого номера (он — доступ
// к ключу), ключа, данных карты и почты покупателя нет, а у отказа сервиса
// писем — только числа его ответа и что они значат. Язык — русский: письмо
// читает только продавец, поэтому слова здесь, а не в таблице строк. Что
// делать по каждому поводу, с запросами к базе, —
// `.claude/rules/features/deploy.md`, «Письма продавцу».

/// Кому — почта продавца (`release::EMAIL`; сверяет тест
/// `crates/app/tests/server.rs`): она же в подвале сайта.
const SELLER_EMAIL = "cholakhyanerik@gmail.com";
/// Оплаченному ключ выдаёт страница заказа сразу; нет его столько — письмо.
const KEY_LATE_MS = 10 * 60_000;
/// Чек обычно приходит за секунды; нет его столько — письмо.
const RECEIPT_LATE_MS = 60 * 60_000;
/// Письмо, которое не ушло, — снова не раньше, а дальше вдвое реже, до восьми
/// часов: сервис мог принять его и не ответить, и каждый час продавцу приходило
/// бы то же (ревью задачи 180). И столько же сбой кассы, о котором не слышно,
/// считается ещё тем же.
const SELLER_PAUSE_MS = 60 * 60_000;
/// Писем продавцу за сутки — не больше: сбой не должен завалить ящик, а об
/// остальных скажет последнее письмо.
const SELLER_LETTERS = 20;
/// Слова VCR в письме — не длиннее и одной строкой.
const MAX_SELLER_WORDS = 300;

// Заказы, которым нужен человек, и касса: `since` — с какого момента повод;
// письмо раньше него — о прошлом разе. `?1` — сейчас. Частей — пять, больше
// D1 в одном `UNION` не берёт (`pitfalls/cloudflare.md`): поводы без заказа —
// касса, закрытая регистрация и отказы сервиса писем — поэтому одной частью.
const NEEDS = `WITH needs (id, order_id, reason, since) AS (
    SELECT id || ':' || state, id, state, changed FROM orders WHERE state IN ('mismatch', 'stale')
    UNION ALL
    SELECT orders.id || ':' || coalesce(held.reason, 'no_key'), orders.id, coalesce(held.reason, 'no_key'), paid
      FROM orders LEFT JOIN notices AS held ON held.id = orders.id || ':key_held'
      WHERE state = 'paid' AND license IS NULL AND paid <= ?1 - ${KEY_LATE_MS}
    UNION ALL
    SELECT id || ':stuck', id, 'stuck', coalesce(receipt_sent, paid) FROM orders WHERE state = 'paid' AND receipt = 'stuck'
    UNION ALL
    SELECT id || ':no_receipt', id, 'no_receipt', late FROM (
        SELECT id, max(paid, coalesce((SELECT sent FROM notices WHERE notices.id = orders.id || ':stuck'), 0)) AS late FROM orders
        WHERE state = 'paid' AND receipt IN ('none', 'resubmit', 'sending', 'tax_wait', 'unclear'))
      WHERE late <= ?1 - ${RECEIPT_LATE_MS}
        AND NOT EXISTS (SELECT 1 FROM notices WHERE id = 'till' AND seen > ?1 - ${SELLER_PAUSE_MS})
    UNION ALL
    SELECT id, NULL, reason, since FROM notices WHERE (id = 'till' AND seen = ?1) OR (id IN ('signups', 'mail') AND since > ?1 - ${DAY_MS})
  )`;
const UNTOLD = `FROM needs LEFT JOIN notices AS had ON had.id = needs.id
  WHERE (had.sent IS NULL OR had.sent < needs.since)`;
// Сколько других писем за сутки — попытками, и тех, об исходе которых сервис не
// сказал: предел — на письма, а не на удачи и не на поводы. Больше шести
// попыток в сутки у повода не бывает (пауза), а старые — не сегодняшние.
const TODAY = `(SELECT coalesce(sum(min(max(tries, 1), 6)), 0) FROM notices WHERE tried > ?1 - ${DAY_MS} AND notices.id != needs.id)`;
// Взять один повод — отметкой попытки: касса — первой, «ключ не забрали» —
// последним (там делать нечего, а предел за сутки общий), потом ни разу не
// пробованные, потом давно не пробованные. Второй заход — не раньше
// `SELLER_PAUSE_MS`, следующие — вдвое реже, а сверх предела за сутки — ни
// одного. Поля заказа для письма — здесь же: у сверки на счету каждый
// подзапрос (`BATCH`).
const TELL = `${NEEDS}
  INSERT INTO notices (id, order_id, reason, since, tried, tries, nth)
  SELECT needs.id, needs.order_id, needs.reason, needs.since, ?1, 1, ${TODAY} + 1 ${UNTOLD}
    AND (had.tried IS NULL OR had.tried <= ?1 - (${SELLER_PAUSE_MS} << min(max(had.tries - 1, 0), 3))) AND ${TODAY} < ${SELLER_LETTERS}
  ORDER BY needs.reason != 'till', needs.reason = 'no_key', coalesce(had.tried, 0), needs.since, needs.id LIMIT 1
  ON CONFLICT (id) DO UPDATE SET since = excluded.since, tried = excluded.tried, nth = excluded.nth, tries = tries + 1
  RETURNING id, reason, words, since, nth, (SELECT json_object('id', id, 'created', created, 'changed', changed, 'amount', amount,
    'gateway', gateway, 'bank_status', bank_status, 'action_code', action_code, 'bank_error', bank_error,
    'receipt', receipt, 'receipt_error', receipt_error, 'sale_id', sale_id) FROM orders WHERE orders.id = notices.order_id) AS about`;
const TOLD = "UPDATE notices SET sent = ?2, tries = 0 WHERE id = ?1";
const TILL_FAILS = `INSERT INTO notices (id, reason, words, since, seen) VALUES ('till', 'till', ?2, ?1, ?1)
  ON CONFLICT (id) DO UPDATE SET since = CASE WHEN seen > ?1 - ${SELLER_PAUSE_MS} THEN since ELSE ?1 END,
    tries = CASE WHEN seen > ?1 - ${SELLER_PAUSE_MS} THEN tries ELSE 0 END, words = excluded.words, seen = ?1`;
// Регистрации отказано: повод новеет, только когда и прошлому, и письму о нём —
// сутки. Сколько бы раз ни отказали за день, запись — одна.
const SIGNUPS_FULL = `INSERT INTO notices (id, reason, since) VALUES ('signups', 'signups', ?1)
  ON CONFLICT (id) DO UPDATE SET since = excluded.since, tries = 0
  WHERE max(notices.since, coalesce(notices.sent, 0)) <= excluded.since - ${DAY_MS}`;
// Отказ сервиса писем письму покупателя (`mailRefused`): повод новеет так же
// (`since`), а числа ответа и момент — последнего отказа (`words`, `seen`):
// починили одно, а отказывают уже другим — запрос инструкции покажет это сразу,
// а не завтра (ревью 0.0.309).
const DAY_OLD = `max(notices.since, coalesce(notices.sent, 0)) <= excluded.since - ${DAY_MS}`;
const MAIL_REFUSED = `INSERT INTO notices (id, reason, words, since, seen) VALUES ('mail', 'mail', ?2, ?1, ?1)
  ON CONFLICT (id) DO UPDATE SET words = excluded.words, seen = excluded.seen,
    since = CASE WHEN ${DAY_OLD} THEN excluded.since ELSE since END, tries = CASE WHEN ${DAY_OLD} THEN 0 ELSE tries END`;

/// Сервис писем отказал письму покупателя не из-за его адреса: отметить повод
/// письма продавцу. `answer` — числа ответа, «403 10208», и только они: ни
/// почты, ни её хэша, ни ссылки в отметке нет. У проверочной базы (`ACCOUNTS` =
/// `test`: предпросмотры и локально) сверки нет, и письма слать некому. Сбой
/// отметки письма не держит.
async function mailRefused(env, now, answer) {
  if (env.ACCOUNTS === ACCOUNTS_TEST) return;
  try {
    await env.ORDERS.prepare(MAIL_REFUSED).bind(now, answer).run();
  } catch (error) {
    console.error(`отказ сервиса писем ${answer} не отмечен: ${error?.name}`);
  }
}

/// Состояние чека словами — почему его ещё нет.
const RECEIPT_WAITS = {
  none: "в VCR его ещё не отправляли",
  resubmit: "VCR его не взял, сверка отправит снова",
  sending: "отправлен, а ответа VCR не видели",
  tax_wait: "продажа у VCR есть, а ՊԵԿ чек ещё не принял",
  unclear: "ответ VCR неясен, сверка ищет продажу в его списке",
};

/// Сколько таких писем будет — у поводов без заказа.
const SELLER_ONCE = {
  till: "О сбое кассы письмо одно, пока он не кончится.",
  signups: "О закрытой регистрации письмо одно в сутки.",
  mail: "Об отказах сервиса писем письмо одно в сутки, а последний отказ покажет запрос в инструкции.",
};

/// Чужие слова — одной строкой, не длиннее предела и без точки в конце: она
/// своя.
function oneLine(words) {
  return String(words).replace(/[\s\p{Cc}]+/gu, " ").slice(0, MAX_SELLER_WORDS).replace(/^ |[. ]+$/g, "");
}

/// Письмо продавцу о поводе `reason`: заказ `order` (у кассы, регистрации
/// и сервиса писем — `null`), `words`
/// — причина, которой нет в заказе, `nth` — какое это письмо за сутки. Тема,
/// текст и HTML — как у `letterWords`.
export function sellerWords({ reason, words = null, nth = 1 }, order) {
  const number = order === null ? null : order.id.slice(0, 8);
  const bank = order === null ? "" : [["orderStatus", order.bank_status], ["actionCode", order.action_code], ["errorCode", order.bank_error]]
    .filter(([, value]) => value !== null).map(([name, value]) => `${name} ${value}`).join(", ");
  const answered = [bank === "" ? "Ответа банка в заказе нет." : `Последний ответ банка: ${bank}.`];
  const vcr = order === null ? [] : [
    ...(order.receipt_error === null ? [] : [`Ответ VCR: ${oneLine(order.receipt_error)}.`]),
    ...(order.sale_id === null ? [] : [`Номер продажи у VCR: ${oneLine(order.sale_id)}.`]),
  ];
  // Числа отказа сервиса писем: код HTTP и, если был, код сервиса.
  const [status, code] = String(words ?? "").split(" ");
  const [subject, happened, codes, act] = {
    mismatch: () => ["оплата не сошлась",
      "Банк ответил об оплате, но не та сумма, валюта или номер заказа. Ключ и чек по этому заказу сервер не выдаст.", answered,
      "Найдите платёж в кабинете банка по дню и сумме. Деньги списаны — верните их письмом в банк или выдайте ключ и чек сами. Не списаны — делать ничего не нужно."],
    stale: () => (order.changed - order.created > STALE_MS
      ? ["банк не дал ответа об оплате",
        "Банк трое суток не даёт окончательного ответа об оплате, и сверка его больше не спрашивает. Ключа и чека нет.", answered,
        "Найдите заказ в кабинете банка. Оплачен — верните его в сверку запросом из инструкции: ключ и чек выдадутся сами. Не оплачен — делать ничего не нужно."]
      : ["банк не дал ответа об оплате",
        `Заказ заведён у другого шлюза (${order.gateway}), и сверка его не спрашивает. Ключа и чека нет.`, answered,
        "Найдите заказ в кабинете того шлюза. Оплачен — выдайте ключ и чек сами: этот сервер о нём уже не спросит. Не оплачен — делать ничего не нужно."]),
    no_key: () => ["оплачен, а ключ не забрали",
      "Оплачен больше 10 минут назад, а ключа нет. Похоже, покупатель не вернулся со страницы банка: ключ выдаётся, когда открывают страницу заказа.", [],
      "Ничего, пока покупатель не напишет. Напишет — сверьте ՀՎՀՀ, день, сумму и последние цифры карты и пришлите ему адрес страницы заказа (запрос — в инструкции): ключ выдастся на ней сам."],
    key_held: () => ["оплачен, а ключа нет", `Оплачен больше 10 минут назад, а ключа нет: ${oneLine(words ?? "причины сервер не записал")}.`, [],
      "Проверьте секрет LICENSE_KEY у сайта и платёж в кабинете банка. Исправите — ключ выдастся сам, когда страницу заказа откроют снова."],
    no_receipt: () => ["чека нет больше часа", `Оплачен больше часа назад, а чека нет: ${RECEIPT_WAITS[order.receipt] ?? order.receipt}.`, vcr,
      "Найдите продажу в кабинете VCR. Сверка пробует сама каждые пять минут, поэтому второй чек руками не выписывайте. Не отправляли вовсе — проверьте секрет VCR_KEY у Worker'а kvartik-orders."],
    stuck: () => ["чек не выписан", "Чек не выписан, и сам он уже не выпишется. На ключ это не влияет, а страница заказа говорит покупателю, что с чеком разберётесь вы.", vcr,
      "Найдите продажу в кабинете VCR по ключу в комментарии (он — в первом запросе инструкции). Чек там есть — впишите ссылку на него в заказ. Продажа ждёт ՊԵԿ — ничего не отправляйте. Отвергнута или её нет — исправьте причину и отправьте чек заново запросом из инструкции, а в кабинете VCR по этой оплате не выписывайте: чеков стало бы два."],
    till: () => ["касса VCR не выписывает чеки", "Касса VCR не работает, и чека ждут все оплаченные заказы. Ключи выдаются как обычно.",
      words === null ? [] : [`Причина: ${oneLine(words)}.`],
      "Проверьте в кабинете VCR ключ кассы (не истёк ли, не отозван ли), кассира и отдел с налогом с оборота, а в Cloudflare — секрет VCR_KEY у Worker'а kvartik-orders и у сайта. Заработает — чеки выпишутся сами, а о тех, что успели застрять, придут свои письма."],
    signups: () => ["регистрация на сайте закрыта до завтра",
      `За сутки на сайте ${CONFIRMS_PER_DAY} раз попросили письмо «подтвердите почту». Это предел: новых учётных записей сайт сегодня не заводит и письма этого больше не шлёт, а страница предлагает прийти завтра. Купить ключ без учётной записи, войти и сменить пароль можно, как всегда.`, [],
      "Посмотрите, кто регистрировался (запрос — в инструкции). Есть заказы — это покупатели, и предел можно поднять. Почты подтверждены, а заказов нет — это может быть один человек со многими адресами: предел не поднимайте. Не подтверждены — выдуманные: удалятся через 7 дней сами, а места освобождаются через сутки. Поток не кончается — найдите в панели Cloudflare его IP и закройте или выключите учётную запись."],
    mail: () => {
      const [means, todo] = MAIL_REFUSALS[code] ?? MAIL_REFUSALS[status];
      return ["сервис писем отказывает покупателям",
        `Cloudflare не взял письмо покупателя: ответ ${status}${code === undefined ? "" : `, код ${code}`}. Адрес покупателя ни при чём, а страница уже сказала «отправлено». Без письма почту не подтвердить и забытый пароль не сменить; купить ключ без учётной записи можно, как всегда.`,
        [`Что это значит. ${means}`],
        `${todo} «Подтвердите почту» и ссылку на новый пароль сервер сам не повторит: покупатель попросит их снова на странице.`];
    },
  }[reason]();
  const about = order === null ? [] : [`Заказ ${number} от ${yerevanDay(order.created).split("-").reverse().join(".")}, ${drams(order.amount)}.`];
  return laidOut("ru", `Kvartik: ${number === null ? "" : `заказ ${number}\u00a0— `}${subject}`, [
    ...about, happened, ...codes, `Что сделать. ${act}`,
    "Подробно и с запросами к базе — в репозитории, .claude/rules/features/deploy.md, «Письма продавцу».",
    ...(nth < SELLER_LETTERS ? []
      : [`Это письмо — последнее за сутки: их не больше ${SELLER_LETTERS}. Остальные заказы, которым нужен человек, покажет первый запрос той же инструкции.`]),
    `${SELLER_ONCE[reason] ?? "Об этом заказе и поводе письмо одно."} Его отправила сверка заказов kvartik.com, отвечать не нужно.`,
  ], null, []);
}

/// Сумма заказа из лумов — «24 000 ֏».
function drams(amount) {
  return `${String(amount / 100).replace(/\B(?=(\d{3})+$)/g, "\u00a0")}\u00a0֏`;
}

/// Одно письмо продавцу за сверку в момент `now`: взять повод (`TELL`),
/// отправить и отметить. `trouble` — почему касса не работает, если это
/// увидела эта сверка. Писем слать нечем — строка журнала, и отметок нет:
/// появятся секреты — письма уйдут. Возвращает, сколько ушло.
export async function tellSeller(env, now, trouble) {
  const db = env.ORDERS;
  if (trouble !== undefined) await db.prepare(TILL_FAILS).bind(now, oneLine(trouble)).run();
  if (!mailing(env)) {
    const { waiting } = await db.prepare(`${NEEDS} SELECT count(*) AS waiting ${UNTOLD}`).bind(now).first();
    if (waiting > 0) console.error(`продавцу: нужен человек — поводов ${waiting}, а писем слать нечем: нет секретов писем`);
    return 0;
  }
  const one = await db.prepare(TELL).bind(now).first();
  if (one === null) return 0;
  const order = one.about === null ? null : JSON.parse(one.about);
  const message = { to: SELLER_EMAIL, kind: `продавцу: ${one.reason}`, lang: "ru", link: null, words: sellerWords(one, order) };
  if (!(await letter(env, null, null, message, 0))) return 0;
  // Чек могли отправить заново уже после начала этой сверки (`since` позже
  // `now`): отметка — не раньше повода, иначе письмо о нём ушло бы второй раз.
  await db.prepare(TOLD).bind(one.id, Math.max(now, one.since ?? 0)).run();
  return 1;
}

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    if (WASM.test(url.pathname) && env.ASSETS) return precompressed(request, env, url);
    if (url.pathname.startsWith("/api/")) return api(request, env, url, ctx);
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
