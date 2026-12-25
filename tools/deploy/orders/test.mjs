// Сервер заказов ключей (задача 90) — функция сайта `_worker.js` в Node,
// без Cloudflare и без банка: база — настоящий SQLite (`node:sqlite`)
// с миграциями `migrations/` под видом D1, шлюз — подмена `fetch` с ответами
// того вида, что давал тестовый шлюз (2026-11-30 и 2026-12-03). Что живая D1
// и живой шлюз отвечают так же, проверяет прогон агента на тестовом шлюзе
// (отчёт сессии 1) и выкладка (`tools/deploy/check.sh`), а здесь — разбор
// заказа, отказы, где заказы принимаются, предел частоты, состояния оплаты,
// возврат покупателя на страницу заказа, сверка по расписанию, сроки
// хранения и чек VCR — касса-подмена с ответами того вида, что давала
// тестовая касса VCR (2026-12-03). И учётная запись покупателя (задача 179,
// `accounts`): выключатель, регистрация, подтверждение почты, вход, выход,
// пределы и пауза, заказы учётной записи, смена и сброс пароля, удаление
// и уборка по расписанию — с настоящим хэшем и письмами-заглушками. И сами
// письма (`letters`): слова каждого вида на трёх языках, запрос сервису писем,
// его отказы и молчание, без секретов — ни одного запроса. И на кого чек
// (`receipts`, задача 90): покупка с ՀՎՀՀ чека, с другим и частным лицом от
// заказа до продажи в кассе, страницы заказа и «Моих покупок», и миграция
// на базе, где заказы уже есть. И письма продавцу о заказах, которым нужен
// человек (`seller`, задача 180): поводы, повтор, предел, сбой кассы, и запросы
// инструкции человеку из `.claude/rules/features/deploy.md`. И предел писем
// «подтвердите почту» за сутки (`signups`, задача 179): двухсотое уходит,
// двести первой просьбе — отказ, а сбросу пароля он не мешает. И отказы сервиса
// писем письмам покупателей (`refusals`, задача 180): продавцу — одно письмо
// в сутки, а отказ из-за адреса и отказ ему самому поводом не считаются.
//
//   node tools/deploy/orders/test.mjs [путь к _worker.js]
//
// Шаг проверки собранного сайта (`tools/browser/check.mjs`) зовёт `orders`
// на `_worker.js` сборки; без пути — файл репозитория.

import { createHash, scryptSync } from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, "../../..");

/// База D1 поверх SQLite: `prepare`, `bind`, `first`, `all`, `run` и `batch`
/// с теми же видами ответа (docs Cloudflare, D1, «Return objects»). Число
/// изменений — как у D1, вместе со строками, снятыми каскадом внешнего ключа
/// (`total_changes()` до и после): SQLite в `changes` их не считает, а D1
/// считает (проверено локально, wrangler 4.149.0, 2026-12-21, задача 179), —
/// иначе проверка «ровно одно изменение» проходила бы здесь и ломалась на
/// сайте. И частей в `UNION` — не больше пяти: D1 отказывает словами «too many
/// terms in compound SELECT» (там же, 2026-12-23, задача 180), а SQLite берёт
/// пятьсот.
const COMPOUND = 5;
function d1(db) {
  const total = () => Number(db.prepare("SELECT total_changes() AS n").get().n);
  const taken = (sql) => {
    if ((sql.match(/\bUNION\b/g) ?? []).length >= COMPOUND) throw new Error("D1_ERROR: too many terms in compound SELECT: SQLITE_ERROR");
    return sql;
  };
  const statement = (sql, args = []) => ({
    bind: (...bound) => statement(sql, bound),
    first: async () => db.prepare(sql).get(...args) ?? null,
    all: async () => ({ success: true, results: db.prepare(sql).all(...args), meta: {} }),
    run: async () => {
      const before = total();
      // Строки `SELECT` и `RETURNING` D1 отдаёт и у `run`, и в пачке (docs
      // Cloudflare, D1, «Return objects», 2026-12-22).
      const results = db.prepare(sql).all(...args);
      return { success: true, results, meta: { changes: total() - before } };
    },
  });
  return {
    prepare: (sql) => statement(taken(sql)),
    batch: async (list) => {
      db.exec("BEGIN");
      try {
        const out = [];
        for (const one of list) out.push(await one.run());
        db.exec("COMMIT");
        return out;
      } catch (error) {
        db.exec("ROLLBACK");
        throw error;
      }
    },
  };
}

const MIGRATIONS = path.join(HERE, "migrations");
/// Имена миграций по порядку, как применяет их `wrangler d1 migrations apply`.
const migrations = () => fs.readdirSync(MIGRATIONS).filter((name) => name.endsWith(".sql")).sort();
const migrate = (db, names) => {
  for (const name of names) db.exec(fs.readFileSync(path.join(MIGRATIONS, name), "utf8"));
};

/// Новая база в памяти с миграциями `names` — по умолчанию со всеми.
export async function database(names = migrations()) {
  let DatabaseSync;
  try {
    ({ DatabaseSync } = await import("node:sqlite"));
  } catch {
    throw new Error(`в Node ${process.version} нет node:sqlite — нужен 22.13 или новее`);
  }
  const db = new DatabaseSync(":memory:");
  // Внешние ключи D1 соблюдает в каждом запросе (docs Cloudflare, D1,
  // «Define foreign keys», 2026-12-21), а SQLite — только с этой настройкой.
  db.exec("PRAGMA foreign_keys = ON");
  migrate(db, names);
  return { raw: db, d1: d1(db) };
}

const ORIGIN = "https://kvartik.example";
const EPG = "https://epg.example/payment/rest/";
const VCR = "https://vcr.am/api/v1/";
/// Сервис писем (задача 179, сессия 3). Настоящего письма не шлёт ни одна
/// проверка: секретов у них нет, а `fetch` на этот адрес — подмена (`letters`)
/// или ошибка.
const MAIL = "https://api.cloudflare.com/";
const TIN = "07654321";
/// ՀՎՀՀ другого покупателя: бухгалтер платит за чужой ИП.
const FIRM = "01234567";
// Редакция условий — из строки редакции русского текста: та же, что сверяет
// с `_worker.js` тест `crates/app/tests/server.rs`.
const TERMS = (() => {
  const text = fs.readFileSync(path.join(REPO, "docs/legal/terms.ru.md"), "utf8");
  const [, day, month, year] = /\*\*Редакция от (\d\d)\.(\d\d)\.(\d{4})\*\*/.exec(text) ?? [];
  return `${year}-${month}-${day}`;
})();

/// Шлюз-подмена: ответы по методу — функцией от параметров запроса; каждый
/// запрос запоминается.
function gateway() {
  const state = { asked: [], register: null, status: null, down: false, vcr: null, sold: [] };
  const fetch = async (url, init) => {
    const address = String(url);
    if (address.startsWith(VCR)) {
      const call = {
        address, method: init?.method ?? "GET", path: address.slice(VCR.length), redirect: init?.redirect,
        key: init?.headers?.["X-API-Key"], idempotency: init?.headers?.["Idempotency-Key"] ?? null,
        body: typeof init?.body === "string" ? JSON.parse(init.body) : null,
      };
      state.sold.push(call);
      if (state.down) throw new TypeError("fetch failed");
      const answer = await state.vcr?.(call);
      if (answer === undefined) return new Response("нет такого метода", { status: 404 });
      // Тело переадресации — JSON: её не должно спасать то, что пустое тело
      // не разобралось.
      if (answer?.redirect === true) {
        return new Response("{}", { status: 302, headers: { Location: "https://evil.example/", "Content-Type": "application/json" } });
      }
      if (typeof answer.text === "string") return new Response(answer.text, { status: answer.status });
      return new Response(JSON.stringify(answer.body), { status: answer.status, headers: { "Content-Type": "application/json" } });
    }
    const params = Object.fromEntries(new URLSearchParams(init?.body?.toString() ?? ""));
    state.asked.push({ address, method: init?.method, type: typeof init?.body, redirect: init?.redirect, params });
    if (state.down) throw new TypeError("fetch failed");
    const method = address.slice(EPG.length);
    const answer = await (method === "register.do" ? state.register?.(params) : state.status?.(params));
    if (answer === undefined) return new Response("нет такого метода", { status: 404 });
    if (answer?.redirect === true) return new Response(null, { status: 307, headers: { Location: "https://evil.example/" } });
    return new Response(typeof answer === "string" ? answer : JSON.stringify(answer), {
      headers: { "Content-Type": method === "register.do" ? "application/json" : "text/plain;charset=UTF-8" },
    });
  };
  return { state, fetch };
}

/// Касса VCR-подмена: тестовая, с кассиром и отделом налога с оборота, чек
/// каждой продажи принят сразу.
function desk() {
  let sale = 9000;
  return (call) => {
    if (call.path === "whoami") return { status: 200, body: { mode: "sandbox" } };
    if (call.path === "cashiers") return { status: 200, body: [{ internalId: 1, name: {} }] };
    if (call.path === "departments") return { status: 200, body: [{ internalId: 3, taxRegime: "turnover_tax" }] };
    if (call.path !== "sales" || call.method !== "POST") return undefined;
    sale += 1;
    return { status: 200, body: { saleId: sale, receiptUrl: `https://vcr.am/r/${sale}/s` } };
  };
}

/// Ответ статуса того вида, что у тестового шлюза (2026-12-03).
function status(order, orderStatus, extra = {}) {
  return {
    errorCode: "0", errorMessage: "Success", orderNumber: order.id, orderStatus,
    actionCode: orderStatus === 2 ? 0 : -100, amount: order.amount, currency: "051",
    attributes: [{ name: "mdOrder", value: order.bank_id ?? "55040f52-353f-4af1-8e85-5f6a13bf7c0c" }],
    paymentAmountInfo: { paymentState: orderStatus === 2 ? "DEPOSITED" : "CREATED" },
    ...extra,
  };
}

export async function orders(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  // Копией `.mjs`: модуль ли файл `.js` без `package.json`, Node решает по
  // своей версии.
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-orders-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const worker = site.default;
  const { raw, d1: db } = await database();
  const bank = gateway();
  const env = { ORDERS: db, EPG_URL: EPG, EPG_USER: "test-user", EPG_PASSWORD: "не-настоящий-пароль" };
  const row = (id) => raw.prepare("SELECT * FROM orders WHERE id = ?1").get(id);
  const rows = () => raw.prepare("SELECT * FROM orders ORDER BY created").all();
  const native = globalThis.fetch;
  globalThis.fetch = bank.fetch;
  // Предел частоты новых заказов считает последние минуты: прежние заказы
  // проверок — на два часа в прошлое перед каждым новым, кроме проверок
  // самого предела (`aging = false`).
  let aging = true;
  const age = () => raw.exec("UPDATE orders SET created = created - 7200000");
  const ask = (body, headers = {}, to = env) => (aging && age(), worker.fetch(new Request(`${ORIGIN}/api/order`, {
    method: "POST", body: typeof body === "string" ? body : JSON.stringify(body),
    headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json", ...headers },
  }), to));
  // Работа после ответа (`ctx.waitUntil`) — в список: проверка ждёт её сама.
  const after = [];
  const ctx = { waitUntil: (promise) => after.push(promise) };
  const settled = async () => { while (after.length > 0) await after.shift(); };
  const get = (address, to = env) => worker.fetch(new Request(`${ORIGIN}${address}`), to, ctx);
  const standard = { tin: TIN, buyer_tin: TIN, plan: "standard", lang: "hy", terms: TERMS };
  // Часы функции стоят, пока идёт `work`, а `at(мс)` ставит их на столько позже
  // начала: пять секунд проходят ровно и без ожидания.
  const frozen = async (work) => {
    const clock = Date.now;
    const start = clock();
    const at = (ms) => { Date.now = () => start + ms; };
    at(0);
    try { return await work(at); } finally { Date.now = clock; }
  };
  try {
    checks.check("заказы: редакция условий из docs/legal/terms.ru.md прочитана", /^\d{4}-\d\d-\d\d$/.test(TERMS), TERMS);

    // Цена и разбор заказа.
    checks.check("заказы: цена — «Стандарт» 24 000 ֏, «Pro» — 12 000 ֏ за ИП, в лумах",
      site.price("standard", null) === 2_400_000 && site.price("pro", 10) === 12_000_000 && site.price("pro", 100) === 120_000_000);
    const wrongInput = [
      [null, "json"], [[], "json"], [{ ...standard, tin: "7654321" }, "tin"], [{ ...standard, tin: 7654321 }, "tin"],
      [{ ...standard, tin: "00000000" }, "tin"], [{ ...standard, plan: "month" }, "plan"],
      [{ ...standard, buyer_tin: "7654321" }, "buyer_tin"], [{ ...standard, buyer_tin: 7654321 }, "buyer_tin"],
      [{ ...standard, buyer_tin: "0765432a" }, "buyer_tin"], [{ ...standard, buyer_tin: "00000000" }, "buyer_tin"],
      [{ ...standard, buyer_tin: "" }, "buyer_tin"], [{ ...standard, buyer_tin: "individual" }, "buyer_tin"],
      [{ ...standard, buyer_tin: undefined }, "buyer_tin"], [{ ...standard, buyer_tin: `${TIN}\n` }, "buyer_tin"],
      [{ ...standard, seats: 1 }, "seats"], [{ ...standard, plan: "pro" }, "seats"], [{ ...standard, plan: "pro", seats: 9 }, "seats"],
      [{ ...standard, plan: "pro", seats: 101 }, "seats"], [{ ...standard, plan: "pro", seats: 10.5 }, "seats"],
      [{ ...standard, plan: "pro", seats: "10" }, "seats"], [{ ...standard, lang: "am" }, "lang"],
      [{ ...standard, terms: "2026-11-28" }, "terms"],
    ].filter(([input, why]) => site.orderFrom(input) !== why).map(([input, why]) => `${JSON.stringify(input)} — не «${why}»`);
    checks.check("заказы: неверный заказ называется словом", wrongInput.length === 0, wrongInput.join("; "));
    // О похожей на опечатку последней цифре говорит только страница «Купить»
    // (решение человека 2026-12-25): сервер такой заказ принимает, как любой, —
    // номер, который с формулой не сходится, бывает и настоящим.
    const mistyped = site.orderFrom({ ...standard, tin: "98765439", buyer_tin: "12345687" });
    checks.check("заказы: номера с несошедшейся последней цифрой сервер принимает и ничего о них не помнит",
      mistyped?.tin === "98765439" && mistyped.buyerTin === "12345687"
        && Object.keys(mistyped).join() === Object.keys(site.orderFrom(standard)).join(), JSON.stringify(mistyped));
    const pro = site.orderFrom({ ...standard, plan: "pro", seats: 25, lang: "en" });
    checks.check("заказы: «Pro» на 25 ИП — 300 000 ֏",
      pro.plan === "pro" && pro.seats === 25 && pro.amount === 30_000_000 && pro.lang === "en", JSON.stringify(pro));

    // Новый заказ.
    bank.state.register = (params) => ({
      errorCode: 0, orderId: "3b9f6c1e-0d6a-4c41-9a51-7b1f6d2a8e10",
      formUrl: `https://epg.example/epg/merchants/kvartik_com/payment_${params.language}.html?mdOrder=3b9f6c1e-0d6a-4c41-9a51-7b1f6d2a8e10`,
    });
    const created = await ask(standard);
    const answer = await created.json();
    const first = row(answer.order);
    const sent = bank.state.asked.at(-1);
    checks.check("заказы: новый — 200, номер и адрес страницы оплаты шлюза",
      created.status === 200 && /^[0-9a-f]{32}$/.test(answer.order) && answer.pay.startsWith("https://epg.example/epg/merchants/"),
      `${created.status} ${JSON.stringify(answer)}`);
    checks.check("заказы: ответ — мимо кэша и со своими заголовками",
      created.headers.get("Cache-Control") === "no-store" && created.headers.get("X-Content-Type-Options") === "nosniff"
        && created.headers.get("Content-Type") === "application/json; charset=utf-8"
        && created.headers.get("Content-Security-Policy") === "default-src 'none'; frame-ancestors 'none'");
    const back = `${ORIGIN}/api/order/${answer.order}/back`;
    checks.check("заказы: register.do — POST формой без переадресаций, пароль в теле, сумма в лумах, драмы, возврат на свой адрес, без pageView",
      sent.address === `${EPG}register.do` && sent.method === "POST" && sent.type === "object" && sent.redirect === "manual"
        && sent.params.userName === env.EPG_USER && sent.params.password === env.EPG_PASSWORD
        && sent.params.orderNumber === answer.order && sent.params.amount === "2400000" && sent.params.currency === "051"
        && sent.params.returnUrl === back && sent.params.failUrl === back && sent.params.language === "hy"
        && sent.params.sessionTimeoutSecs === "1200" && !("pageView" in sent.params)
        && sent.params.description.length <= 600 && !sent.params.description.includes(TIN),
      JSON.stringify({ ...sent, params: { ...sent.params, password: "…" } }));
    checks.check("заказы: в базе — заведённым, с orderId и адресом шлюза, ՀՎՀՀ, тарифом, суммой и редакцией условий",
      first?.state === "registered" && first.bank_id === "3b9f6c1e-0d6a-4c41-9a51-7b1f6d2a8e10" && first.tin === TIN
        && first.plan === "standard" && first.seats === null && first.amount === 2_400_000 && first.terms === TERMS
        && first.lang === "hy" && first.gateway === "epg.example" && first.receipt === "none" && first.paid === null,
      JSON.stringify(first));
    // Столбцы — ровно эти: о покупателе только ՀՎՀՀ — ключа и чека (решения
    // человека 2026-12-02 — только то, без чего не выдать ключ и чек, —
    // и 2026-12-21 о чеке). Новый столбец — сюда сознательно, а если он
    // о покупателе — в отчёт человеку.
    const columns = raw.prepare("SELECT name FROM pragma_table_info('orders')").all().map((c) => c.name).join();
    checks.check("заказы: в базе — только утверждённые столбцы, о покупателе — только ՀՎՀՀ",
      columns === "id,created,changed,tin,plan,seats,amount,lang,terms,gateway,state,bank_id,bank_status,action_code,"
        + "bank_error,checked,paid,receipt,receipt_key,receipt_tries,receipt_sent,sale_id,receipt_url,receipt_error,"
        + "receipt_checked,renews,key_by,key_issued,key_until,license,receipt_first,buyer_tin", columns);

    // Отказы — до базы и до шлюза.
    const asked = bank.state.asked.length;
    const count = rows().length;
    let streamed = 0;
    const refusals = [
      ["PUT нового заказа", await worker.fetch(new Request(`${ORIGIN}/api/order`, { method: "PUT" }), env), 405],
      ["чужая страница", await ask(standard, { "Sec-Fetch-Site": "cross-site", Origin: "https://example.com" }), 403],
      ["чужой Origin", await ask(standard, { Origin: "https://example.com" }), 403],
      ["большое тело", await ask({ ...standard, x: "x".repeat(600) }), 413],
      ["большое тело потоком, без Content-Length", await worker.fetch(new Request(`${ORIGIN}/api/order`, {
        method: "POST", duplex: "half", headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN },
        body: new ReadableStream({
          pull(controller) {
            streamed += 256;
            if (streamed > 1_000_000) controller.close();
            else controller.enqueue(new TextEncoder().encode(" ".repeat(256)));
          },
        }),
      }), env), 413],
      ["не JSON", await ask(`tin=${TIN}`), 400],
      ["пустой заказ", await ask({}), 400],
      ["ИНН подарочного ключа", await ask({ ...standard, tin: "00000000" }), 400],
      ["прежняя редакция условий", await ask({ ...standard, terms: "2026-11-28" }), 409],
      ["без ответа, на кого чек", await ask({ ...standard, buyer_tin: undefined }), 400],
      ["ИНН чека не из восьми цифр", await ask({ ...standard, buyer_tin: "123" }), 400],
      // Самое длинное тело формы — ещё не «too large»: ответ о поле ключа.
      ["200 букв вместо ключа", await ask({ ...standard, plan: "pro", seats: 100, renew: "я".repeat(200) }), 400],
      ["без базы", await ask(standard, {}, { ...env, ORDERS: undefined }), 503],
      ["без пароля шлюза", await ask(standard, {}, { ...env, EPG_PASSWORD: undefined }), 503],
      ["шлюз не https", await ask(standard, {}, { ...env, EPG_URL: "http://epg.example/payment/rest/" }), 503],
      ["неверный заказ и без базы — 400, а не 503", await ask({}, {}, {}), 400],
      ["другой адрес /api", await get("/api/other"), 404],
      ["прежний /api/trial", await worker.fetch(new Request(`${ORIGIN}/api/trial`, { method: "POST", body: "{}" }), env), 404],
      ["номер не из 32 цифр", await get("/api/order/123"), 404],
      ["неизвестный заказ", await get(`/api/order/${"0".repeat(32)}`), 404],
      ["POST состояния", await worker.fetch(new Request(`${back}`, { method: "POST" }), env), 405],
    ];
    const wrong = refusals.filter(([, got, code]) => got.status !== code).map(([name, got, code]) => `${name}: ${got.status}, а ждали ${code}`);
    checks.check("заказы: отказы", wrong.length === 0, wrong.join("; "));
    checks.check("заказы: большое тело читается не дальше предела", streamed > 512 && streamed < 4096, `${streamed} Б`);
    checks.check("заказы: отказ не пишет в базу и не зовёт шлюз",
      rows().length === count && bank.state.asked.length === asked, `${rows().length - count} записей, ${bank.state.asked.length - asked} вопросов`);
    const trial = refusals.find(([name]) => name === "прежний /api/trial")[1];
    checks.check("заказы: прежний /api/trial — 404 словом, а не днём пробного периода",
      (await trial.text()) === `{"error":"not found"}`);

    // Шлюз отказал, не ответил или прислал не https.
    bank.state.register = () => ({ errorCode: "5", errorMessage: "Access denied" });
    const refused = await ask(standard);
    const refusedRow = rows().at(-1);
    checks.check("заказы: шлюз отказал — 502, заказ «failed» с его кодом",
      refused.status === 502 && refusedRow.state === "failed" && refusedRow.bank_error === 5, `${refused.status} ${JSON.stringify(refusedRow)}`);
    bank.state.down = true;
    const silent = await ask(standard);
    const silentRow = rows().at(-1);
    bank.state.down = false;
    checks.check("заказы: шлюз не ответил — 503, заказ ждёт сверки «new»",
      silent.status === 503 && silentRow.state === "new" && silentRow.bank_id === null, `${silent.status} ${JSON.stringify(silentRow)}`);
    // Пока шёл register.do, заказ записала другая сторона (сбой часов, ручная
    // правка): заведённым его не записать — и адреса оплаты покупатель не
    // получает, иначе оплатил бы заказ, который сервер считает другим.
    bank.state.register = (params) => {
      raw.prepare("UPDATE orders SET state = 'failed' WHERE id = ?1").run(params.orderNumber);
      return { errorCode: 0, orderId: "6d1f0e2a-3b4c-4d5e-8f90-a1b2c3d4e5f6", formUrl: "https://epg.example/pay" };
    };
    const overtaken = await ask(standard);
    checks.check("заказы: заказ не записался заведённым — адреса оплаты нет, 503",
      overtaken.status === 503 && !(await overtaken.text()).includes("epg.example"), `${overtaken.status}`);
    bank.state.register = () => ({ errorCode: 0, orderId: "8c3e2f8a-1b2c-4d5e-8f90-a1b2c3d4e5f6", formUrl: "http://epg.example/pay" });
    const plain = await ask(standard);
    checks.check("заказы: адрес оплаты не https — 502, покупатель его не получает",
      plain.status === 502 && !(await plain.text()).includes("http://"), `${plain.status}`);

    // Возврат покупателя: оплачен.
    bank.state.status = (params) => status({ ...first, bank_id: params.orderId }, 2);
    const before = bank.state.asked.length;
    const returned = await get(`/api/order/${first.id}/back?lang=hy&orderId=${first.bank_id}`);
    const returnedBody = await (await get(`/api/order/${first.id}`)).json();
    const paid = row(first.id);
    const statusAsk = bank.state.asked.at(-1);
    checks.check("заказы: возврат покупателя — переход 303 на страницу заказа его языка, номер — во фрагменте, мимо кэша и без Referer",
      returned.status === 303 && returned.headers.get("Location") === `${ORIGIN}/buy/order/#${first.id}`
        && returned.headers.get("Cache-Control") === "no-store" && returned.headers.get("Referrer-Policy") === "no-referrer",
      `${returned.status} ${returned.headers.get("Location")}`);
    checks.check("заказы: возврат покупателя — сервер спрашивает шлюз по orderId и видит оплату",
      returnedBody.state === "paid" && paid.state === "paid"
        && typeof paid.paid === "number" && paid.bank_status === 2 && bank.state.asked.length === before + 1
        && statusAsk.address === `${EPG}getOrderStatusExtended.do` && statusAsk.params.orderId === first.bank_id
        && statusAsk.params.password === env.EPG_PASSWORD, JSON.stringify(paid));
    const again = bank.state.asked.length;
    const once = await (await get(`/api/order/${first.id}`)).json();
    checks.check("заказы: оплаченный — шлюз больше не спрашивается, момент оплаты прежний, ключ тот же",
      once.state === "paid" && once.key === returnedBody.key && bank.state.asked.length === again && row(first.id).paid === paid.paid,
      JSON.stringify(once));

    // Оплата не та, отказ, срок, отмена.
    const fresh = async () => {
      bank.state.register = () => ({
        errorCode: 0, orderId: crypto.randomUUID(), formUrl: "https://epg.example/epg/merchants/kvartik_com/payment_hy.html",
      });
      const { order } = await (await ask(standard)).json();
      return row(order);
    };
    const outcomes = [
      ["статус 2 с чужой суммой — mismatch", (o) => status(o, 2, { amount: 100 }), "mismatch"],
      ["статус 2 в долларах — mismatch", (o) => status(o, 2, { currency: "840" }), "mismatch"],
      ["статус 2 чужого номера — mismatch", (o) => status(o, 2, { orderNumber: "f".repeat(32) }), "mismatch"],
      ["отказ — declined", (o) => status(o, 6, { actionCode: 341018 }), "declined"],
      ["срок страницы — expired", (o) => status(o, 6, { actionCode: -2007 }), "expired"],
      ["отмена — cancelled", (o) => status(o, 3), "cancelled"],
      ["не оплачен — ждёт", (o) => status(o, 0), "registered"],
      ["одобрен в одну стадию (1) — ждёт статуса 2", (o) => status(o, 1), "registered"],
      ["ошибка шлюза — ждёт", () => ({ errorCode: "7", errorMessage: "System error" }), "registered"],
      ["не JSON — ждёт", () => "<html>", "registered"],
      ["пустой ответ без кода — ждёт, а не mismatch", () => ({}), "registered"],
      ["статус 2 без номера заказа — ждёт", (o) => ({ ...status(o, 2), orderNumber: undefined }), "registered"],
      ["переадресация — ждёт", () => ({ redirect: true }), "registered"],
    ];
    const mixed = [];
    for (const [name, answerFor, expected] of outcomes) {
      const order = await fresh();
      bank.state.status = () => answerFor(order);
      const got = await (await get(`/api/order/${order.id}`)).json();
      if (got.state !== expected || row(order.id).state !== expected) mixed.push(`${name}: ${got.state}`);
    }
    checks.check("заказы: состояние по ответу шлюза", mixed.length === 0, mixed.join("; "));

    // Состояние для страницы — не чаще раза в пять секунд.
    const waiting = await fresh();
    bank.state.status = () => status(waiting, 0);
    const n = bank.state.asked.length;
    await get(`/api/order/${waiting.id}`);
    await get(`/api/order/${waiting.id}`);
    await get(`/api/order/${waiting.id}/back`);
    await get(`/api/order/${waiting.id}/back`);
    checks.check("заказы: вопрос о состоянии и возврат подряд — шлюз спрошен один раз: адресом возврата его не забить",
      bank.state.asked.length === n + 1, `${bank.state.asked.length - n}`);

    // Возврат и сверка разом: шлюз отвечает обоим, только когда спросили оба,
    // — оба прочли заказ открытым. Записывает первая, вторая перечитывает.
    raw.exec("DELETE FROM orders WHERE state IN ('new', 'registered')");
    const racing = await fresh();
    let open;
    const both = new Promise((resolve) => { open = resolve; });
    let racers = 0;
    bank.state.status = async () => {
      racers += 1;
      if (racers === 2) open();
      await both;
      return status(racing, 2);
    };
    const saves = [];
    const prepare = db.prepare;
    db.prepare = (sql) => {
      const statement = prepare(sql);
      if (!sql.startsWith("UPDATE orders SET\n    state")) return statement;
      return { bind: (...args) => ({ run: async () => { const done = await statement.bind(...args).run(); saves.push(done.meta.changes); return done; } }) };
    };
    const [one, two] = await Promise.all([
      get(`/api/order/${racing.id}`),
      site.reconcile(env, Date.now() + 3 * 60_000),
    ]);
    db.prepare = prepare;
    checks.check("заказы: возврат и сверка разом — записала одна, оба видят «paid»",
      racers === 2 && saves.join() === "1,0" && (await one.json()).state === "paid" && two.checked === 1
        && row(racing.id).state === "paid", `${racers} ${saves.join()} ${JSON.stringify(row(racing.id))}`);

    // Сверка по расписанию.
    raw.exec("DELETE FROM orders");
    bank.state.asked.length = 0;
    const T = Date.parse("2026-12-03T10:00:00Z");
    const put = (id, fields) => {
      const o = { created: T - 10 * 60_000, changed: T - 10 * 60_000, tin: TIN, plan: "standard", seats: null, amount: 2_400_000,
        lang: "hy", terms: TERMS, gateway: "epg.example", state: "registered", bank_id: null, checked: null, ...fields, id };
      raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, state, bank_id, checked)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)`)
        .run(id, o.created, o.changed, o.tin, o.plan, o.seats, o.amount, o.lang, o.terms, o.gateway, o.state, o.bank_id, o.checked);
      return o;
    };
    const lost = put("a".repeat(32), { state: "new" });
    const known = put("b".repeat(32), { state: "new" });
    const away = put("c".repeat(32), { bank_id: "11111111-2222-4333-8444-555555555555" });
    const young = put("d".repeat(32), { state: "new", created: T - 30_000, changed: T - 30_000 });
    const old = put("e".repeat(32), { bank_id: "22222222-2222-4333-8444-555555555555", created: T - 4 * 24 * 3600_000 });
    put("f".repeat(32), { state: "declined", changed: T - 31 * 24 * 3600_000, created: T - 31 * 24 * 3600_000 });
    put("1".repeat(32), { state: "expired", changed: T - 29 * 24 * 3600_000, created: T - 29 * 24 * 3600_000 });
    put("2".repeat(32), { state: "paid", changed: T - 400 * 24 * 3600_000, created: T - 400 * 24 * 3600_000 });
    put("3".repeat(32), { state: "mismatch", changed: T - 400 * 24 * 3600_000, created: T - 400 * 24 * 3600_000 });
    const elsewhere = put("4".repeat(32), { bank_id: "44444444-2222-4333-8444-555555555555", gateway: "testepg.arca.am" });
    bank.state.status = (params) => {
      if (params.orderNumber === lost.id) return { errorCode: "1", errorMessage: "Order not found" };
      if (params.orderNumber === known.id) return status({ ...known, bank_id: "33333333-2222-4333-8444-555555555555" }, 0);
      if (params.orderId === away.bank_id) return status(away, 2);
      return { errorCode: "6", errorMessage: "Order not found" };
    };
    const done = await site.reconcile(env, T);
    const after = Object.fromEntries(rows().map((o) => [o.id[0], o]));
    const askedFor = bank.state.asked.map((a) => a.params.orderNumber ?? a.params.orderId);
    checks.check("сверка: не вернувшийся покупатель — оплачен",
      after.c?.state === "paid" && typeof after.c.paid === "number", JSON.stringify(after.c));
    checks.check("сверка: заказ без ответа register.do, которого нет у шлюза, — failed; который есть — заведён с его orderId",
      after.a?.state === "failed" && after.a.bank_error === 1 && after.b?.state === "registered"
        && after.b.bank_id === "33333333-2222-4333-8444-555555555555", `${JSON.stringify(after.a)} ${JSON.stringify(after.b)}`);
    checks.check("сверка: заказ моложе двух минут не трогается — register.do ещё может идти",
      after.d?.state === "new" && after.d.checked === null && !askedFor.includes(young.id), JSON.stringify(after.d));
    checks.check("сверка: без окончательного ответа трое суток — stale, и шлюз не спрашивается",
      after.e?.state === "stale" && !askedFor.includes(old.bank_id), JSON.stringify(after.e));
    checks.check("сверка: неоплаченный старше 30 дней удалён, моложе — нет; оплаченный и mismatch — хранятся",
      !after.f && after["1"]?.state === "expired" && after["2"]?.state === "paid" && after["3"]?.state === "mismatch",
      Object.keys(after).join());
    checks.check("сверка: заказ другого шлюза — stale, и этот шлюз о нём не спрашивается",
      after["4"]?.state === "stale" && !askedFor.includes(elsewhere.bank_id), JSON.stringify(after["4"]));
    checks.check("сверка: что сделано — числами", done.checked === 3 && done.stale === 2 && done.forgotten === 1, JSON.stringify(done));
    // Заказ другого шлюза — и на вопрос страницы шлюз не спрашивается.
    raw.prepare("UPDATE orders SET state = 'registered', checked = NULL WHERE id = ?1").run(elsewhere.id);
    const beforeLook = bank.state.asked.length;
    const otherLook = await (await get(`/api/order/${elsewhere.id}`)).json();
    checks.check("заказы: заказ другого шлюза на возврат — без вопроса этому шлюзу",
      otherLook.state === "registered" && bank.state.asked.length === beforeLook, JSON.stringify(otherLook));
    raw.exec("DELETE FROM orders");
    for (let i = 0; i < 25; i++) put(i.toString(16).padStart(32, "0"), { bank_id: crypto.randomUUID() });
    bank.state.asked.length = 0;
    bank.state.status = () => ({ errorCode: "7", errorMessage: "System error" });
    await site.reconcile(env, T);
    const turn = rows().filter((o) => o.checked === T).map((o) => o.id);
    const firstAsked = bank.state.asked.length;
    await site.reconcile(env, T + 1);
    const rest = new Set(rows().filter((o) => o.checked === T + 1).map((o) => o.id));
    const skipped = rows().filter((o) => !turn.includes(o.id) && !rest.has(o.id)).length;
    checks.check("сверка: не больше 15 заказов за раз, и следующая берёт сначала не спрошенные",
      turn.length === 15 && firstAsked === 15 && rest.size === 15 && skipped === 0,
      `${turn.length} ${firstAsked} ${rest.size} ${skipped}`);
    // Поток новых заказов не держит спрошенный однажды: его очередь — по
    // моменту вопроса, а не после всех ни разу не спрошенных.
    raw.exec("DELETE FROM orders");
    const askedOnce = put("a".repeat(32), { bank_id: crypto.randomUUID(), created: T - 60 * 60_000, checked: T - 50 * 60_000 });
    for (let i = 0; i < 25; i++) put(i.toString(16).padStart(32, "0"), { bank_id: crypto.randomUUID(), created: T - 5 * 60_000 });
    bank.state.asked.length = 0;
    // Подзапросы одной сверки: вопросы шлюзу и запросы к базе — на Workers
    // Free их не больше 50 на вызов.
    let queries = 0;
    const counted = db.prepare;
    db.prepare = (sql) => { queries += 1; return counted(sql); };
    await site.reconcile(env, T);
    db.prepare = counted;
    checks.check("сверка: спрошенный однажды не ждёт за потоком новых заказов", row(askedOnce.id).checked === T,
      JSON.stringify(row(askedOnce.id)));
    checks.check("сверка: подзапросов на вызов — не больше 50 (Workers Free)",
      queries + bank.state.asked.length <= 50, `${queries} к базе и ${bank.state.asked.length} к шлюзу`);
    // Удаление неоплаченных не ждёт сверки и не падает вместе с ней.
    raw.exec("DELETE FROM orders");
    put("f".repeat(32), { state: "declined", changed: T - 31 * 24 * 3600_000, created: T - 31 * 24 * 3600_000 });
    const broken = db.prepare;
    db.prepare = (sql) => { if (sql.includes("ORDER BY")) throw new Error("D1 упала"); return broken(sql); };
    let fell = false;
    await site.reconcile(env, T).catch(() => { fell = true; });
    db.prepare = broken;
    checks.check("сверка: неоплаченный старше 30 дней удаляется, даже когда выбор заказов к сверке упал",
      rows().length === 0 && fell, `${rows().length} ${fell}`);
    raw.exec("DELETE FROM orders");
    for (let i = 0; i < 25; i++) put(i.toString(16).padStart(32, "0"), { bank_id: crypto.randomUUID() });
    bank.state.down = true;
    const quiet = await site.reconcile(env, T + 2);
    bank.state.down = false;
    checks.check("сверка: шлюз не отвечает — заказы ждут, сверка не падает",
      quiet.checked === 15 && rows().every((o) => o.state === "registered"));
    checks.check("сверка: без базы и секретов — ничего, без ошибки",
      JSON.stringify(await site.reconcile({}, T)) === `{"checked":0,"stale":0,"forgotten":0,"receipts":0}`);
    let logged = "";
    const log = console.log;
    console.log = (line) => { logged += line; };
    try {
      await worker.scheduled({ cron: "*/5 * * * *", scheduledTime: T }, {}, { waitUntil() {} });
    } finally {
      console.log = log;
    }
    checks.check("сверка: обработчик расписания зовёт её", logged.includes("сверка заказов"), logged);

    // Ключ лицензии (сессия 2): запись — как у ядра, выдача — только по
    // оплате, срок — как `kvartik-keygen issue --renew`, настоящий ключ —
    // только боевым шлюзом на своём сайте.
    raw.exec("DELETE FROM orders");
    const SEED = "07".repeat(32);
    const samples = JSON.parse(fs.readFileSync(path.join(HERE, "keys.json"), "utf8"));
    const sampleMiss = [];
    for (const sample of samples.keys) {
      const fields = site.keyFields(sample);
      const signature = await site.signed(SEED, samples.public, site.signedBytes(fields));
      const text = signature === null ? null : site.keyText(fields, signature);
      if (text !== sample.text) sampleMiss.push(`${sample.tin}: записал ${text}`);
      const parsed = site.parseKey(sample.text.toLowerCase().replaceAll("-", " "));
      if (parsed?.tin !== sample.tin || parsed.plan !== sample.plan || parsed.issued !== sample.issued
        || parsed.until !== sample.until || parsed.seats !== sample.seats) {
        sampleMiss.push(`${sample.tin}: прочёл ${JSON.stringify(parsed)}`);
      } else if (!(await site.signedBy(parsed, [samples.public]))) {
        sampleMiss.push(`${sample.tin}: подпись не сошлась`);
      }
    }
    checks.check("ключ: сервер пишет ключ, как ядро, — образцы keys.json байт в байт — и читает их обратно",
      sampleMiss.length === 0 && samples.keys.length >= 4, sampleMiss.join("; "));
    const dayMiss = [
      ...samples.renewal.map(([from, want]) => ["продление", from, want, site.renewalLast(from)]),
      ...samples.first.map(([from, want]) => ["выдача", from, want, site.termLast(from)]),
    ].filter(([, , want, got]) => got !== want).map(([what, from, want, got]) => `${what} ${from}: ${got}, а не ${want}`);
    checks.check("ключ: срок — дни ядра: продление и год со дня выдачи", dayMiss.length === 0, dayMiss.join("; "));
    const sampleFields = site.keyFields(samples.keys[0]);
    const sampleSignature = await site.signed(SEED, samples.public, site.signedBytes(sampleFields));
    const notKeys = [
      "", "AEAAB", null, 42, "Я".repeat(10), "A".repeat(300), `${samples.keys[0].text}A`,
      site.keyText(Uint8Array.from([3, ...sampleFields.slice(1)]), sampleSignature),
      site.keyText(site.keyFields({ ...samples.keys[0], issued: "2027-10-31", until: "2026-10-27" }), sampleSignature),
      site.keyText(site.keyFields({ ...samples.keys[0], seats: 5 }), sampleSignature),
    ].filter((text) => site.parseKey(text) !== null);
    checks.check("ключ: не ключ, ключ новее, срок раньше выпуска и «Стандарт» с местами — не ключ", notKeys.length === 0,
      notKeys.map(String).join("; "));
    checks.check("ключ: семя не той пары и не семя — подписи нет",
      (await site.signed("09".repeat(32), samples.public, site.signedBytes(sampleFields))) === null
        && (await site.signed("не семя", samples.public, site.signedBytes(sampleFields))) === null);

    // Выдача: оплачен в 21:30 UTC — в Ереване уже следующий день.
    const paidAt = Date.parse("2026-12-03T21:30:00Z");
    // Шлюз подтверждает оплату каждого заказа: выдача заказу, о котором его
    // давно не спрашивали, спрашивает снова (`stillPaid`).
    const paidStatus = (params) => {
      const o = raw.prepare("SELECT * FROM orders WHERE bank_id = ?1 OR id = ?2").get(params.orderId ?? "", params.orderNumber ?? "");
      return o ? status(o, 2) : { errorCode: "6", errorMessage: "Order not found" };
    };
    bank.state.status = paidStatus;
    const renewSample = samples.keys.find((sample) => sample.tin === "00054321");
    const signedText = async (fields) => {
      const bytes = site.keyFields(fields);
      return site.keyText(bytes, await site.signed(SEED, samples.public, site.signedBytes(bytes)));
    };
    const keyed = (id, fields = {}) => {
      put(id, { state: "paid", bank_id: crypto.randomUUID(), ...fields });
      raw.prepare("UPDATE orders SET paid = ?2, renews = ?3 WHERE id = ?1").run(id, fields.paid ?? paidAt, fields.renews ?? null);
      return row(id);
    };
    const keyOf = async (answer) => site.parseKey((await answer.json()).key ?? "");
    const firstPaid = keyed("a".repeat(32));
    const oneAnswer = await get(`/api/order/${firstPaid.id}`);
    const oneBody = await oneAnswer.clone().json();
    const oneKey = await keyOf(oneAnswer);
    checks.check("ключ: оплаченному — ключ пары проб с пометкой test: выдан в день оплаты по Еревану, срок — год",
      oneBody.state === "paid" && oneBody.test === true && oneKey?.tin === TIN && oneKey.plan === "standard"
        && oneKey.seats === null && oneKey.issued === "2026-12-04" && oneKey.until === "2027-12-03"
        && (await site.signedBy(oneKey, [samples.public])), JSON.stringify(oneBody));
    checks.check("ключ: ответ с ключом — мимо кэша, без Referer и не для поиска",
      oneAnswer.headers.get("Cache-Control") === "no-store" && oneAnswer.headers.get("Referrer-Policy") === "no-referrer"
        && oneAnswer.headers.get("X-Robots-Tag") === "noindex");
    checks.check("ключ: в заказе — чьей подписью, дни и запись ключа",
      row(firstPaid.id).key_by === "test" && row(firstPaid.id).key_issued === "2026-12-04" && row(firstPaid.id).key_until === "2027-12-03"
        && row(firstPaid.id).license === oneBody.key, JSON.stringify(row(firstPaid.id)));
    const second = keyed("b".repeat(32), { paid: paidAt + 3600_000 });
    const secondKey = await keyOf(await get(`/api/order/${second.id}`));
    checks.check("ключ: второй на тот же ՀՎՀՀ и тариф, пока первый идёт, — со дня после него, как --renew",
      secondKey?.until === "2028-12-03" && secondKey.issued === "2026-12-04", JSON.stringify(secondKey));
    const proPaid = keyed("c".repeat(32), { plan: "pro", seats: 25, amount: 30_000_000 });
    const proKey = await keyOf(await get(`/api/order/${proPaid.id}`));
    checks.check("ключ: «Pro» — версии 2 с местами заказа, и «Стандарт» того же ՀՎՀՀ его не продлевает",
      proKey?.plan === "pro" && proKey.seats === 25 && proKey.until === "2027-12-03", JSON.stringify(proKey));
    const named = keyed("d".repeat(32), { tin: "00054321", renews: renewSample.text });
    const lapsed = keyed("e".repeat(32), {
      tin: "00000002",
      renews: await signedText({ tin: "00000002", plan: "standard", issued: "2025-07-01", until: "2026-06-30", seats: null }),
    });
    const namedKey = await keyOf(await get(`/api/order/${named.id}`));
    const lapsedKey = await keyOf(await get(`/api/order/${lapsed.id}`));
    checks.check("ключ: названный в заказе ключ идёт в день оплаты — продление от него; кончился — год со дня выдачи",
      namedKey?.until === "2028-10-31" && lapsedKey?.until === "2027-12-03", `${namedKey?.until} ${lapsedKey?.until}`);
    put("f".repeat(32), { state: "registered", bank_id: crypto.randomUUID(), checked: Date.now() });
    put("0".repeat(32), { state: "mismatch", bank_id: crypto.randomUUID() });
    // Возврат денег после выдачи человек отмечает в базе сам: ключ остаётся
    // в заказе (список выданного), но адрес заказа его больше не показывает.
    put("9".repeat(32), { state: "refunded", bank_id: crypto.randomUUID() });
    raw.prepare("UPDATE orders SET license = ?2, key_by = 'test' WHERE id = ?1").run("9".repeat(32), oneBody.key);
    const unpaidBody = await (await get(`/api/order/${"f".repeat(32)}`)).json();
    const mismatchBody = await (await get(`/api/order/${"0".repeat(32)}`)).json();
    const refundedBody = await (await get(`/api/order/${"9".repeat(32)}`)).json();
    // Возврат после оплаты, которую сервер записал, а ключа ещё не выдал: при
    // выдаче шлюз спрашивается снова.
    const undone = keyed("1".repeat(32), { tin: "00000006" });
    bank.state.status = (params) => (params.orderId === undone.bank_id ? status(undone, 4) : paidStatus(params));
    const undoneBody = await (await get(`/api/order/${undone.id}`)).json();
    bank.state.status = paidStatus;
    const quietPaid = keyed("2".repeat(32), { tin: "00000006" });
    // Между «молчит» и «подтвердил» — пять секунд (решение человека 2026-12-23):
    // раньше банк не спрашивают, и ключа нет, хоть он уже и ответил бы.
    const { soonBody, askedSoon, quietBody, askedBefore, laterBody, againBody } = await frozen(async (at) => {
      bank.state.down = true;
      const quietBody = await (await get(`/api/order/${quietPaid.id}`)).json();
      bank.state.down = false;
      const askedBefore = bank.state.asked.length;
      at(4_999);
      const soonBody = await (await get(`/api/order/${quietPaid.id}`)).json();
      const askedSoon = bank.state.asked.length - askedBefore;
      at(5_000);
      const laterBody = await (await get(`/api/order/${quietPaid.id}`)).json();
      const againBody = await (await get(`/api/order/${quietPaid.id}`)).json();
      return { soonBody, askedSoon, quietBody, askedBefore, laterBody, againBody };
    });
    checks.check("ключ: давно записанную оплату шлюз подтверждает снова — возврат: refunded без ключа, молчит — ждать, подтвердил — ключ",
      undoneBody.state === "refunded" && !("key" in undoneBody) && row(undone.id).state === "refunded"
        && row(undone.id).license === null && quietBody.state === "paid" && !("key" in quietBody)
        && soonBody.state === "paid" && !("key" in soonBody) && askedSoon === 0
        && typeof laterBody.key === "string" && againBody.key === laterBody.key && bank.state.asked.length === askedBefore + 1,
      `${JSON.stringify(undoneBody)} ${JSON.stringify(quietBody)} ${JSON.stringify(laterBody)} ${bank.state.asked.length - askedBefore}`);
    // Молчащий банк (решение человека 2026-12-23): что бы он ни ответил, кроме
    // подтверждения, страница спрашивает его не чаще раза в пять секунд,
    // и ключа до подтверждения нет; возврат покупателя — тот же вопрос.
    const unsure = [
      ["молчит", null],
      ["ошибка шлюза", () => ({ errorCode: "7", errorMessage: "System error" })],
      ["не JSON", () => "<html>"],
      ["переадресация", () => ({ redirect: true })],
      ["о чужом заказе", (o) => status(o, 2, { orderNumber: "f".repeat(32) })],
      ["ещё не оплачен", (o) => status(o, 0)],
      ["одобрен, но не списан", (o) => status(o, 1)],
      ["не та сумма", (o) => status(o, 2, { amount: 100 })],
    ];
    const often = [];
    for (const [i, [name, answerFor]] of unsure.entries()) {
      const order = keyed(`a${i}`.repeat(16), { tin: `0000010${i}` });
      await frozen(async (at) => {
        const before = bank.state.asked.length;
        const seen = [];
        bank.state.down = answerFor === null;
        bank.state.status = () => answerFor(order);
        for (const [ms, address] of [[0, ""], [1, ""], [1_000, "/back"], [2_500, ""], [4_999, ""], [5_000, ""], [5_001, "/back"], [9_999, ""], [10_000, ""]]) {
          at(ms);
          const answer = await get(`/api/order/${order.id}${address}`);
          if (address === "" && "key" in (await answer.json())) often.push(`${name}: ключ на ${ms} мс`);
          seen.push(bank.state.asked.length - before);
        }
        if (seen.join() !== "1,1,1,1,1,2,2,2,3") often.push(`${name}: вопросов ${seen.join()}`);
        if (row(order.id).checked !== null || row(order.id).license !== null) often.push(`${name}: в заказе ${JSON.stringify(row(order.id))}`);
        bank.state.down = false;
        bank.state.status = paidStatus;
        at(15_000);
        const confirmed = await (await get(`/api/order/${order.id}`)).json();
        if (typeof confirmed.key !== "string" || bank.state.asked.length - before !== 4) often.push(`${name}: подтвердил — ${JSON.stringify(confirmed)}`);
      });
    }
    bank.state.down = false;
    bank.state.status = paidStatus;
    checks.check("ключ: банк молчит или не подтверждает — страница и возврат спрашивают его не чаще раза в пять секунд, и ключа нет; подтвердил — ключ",
      often.length === 0 && unsure.length === 8, often.join("; "));

    // Два запроса разом: банк спрошен один раз. Пока он думает, второй ответ —
    // без ключа и без вопроса; подтвердил — ключ один и тот же.
    const twice = [];
    for (const [i, [name, confirms]] of [["подтверждает", true], ["молчит", false]].entries()) {
      const order = keyed(`b${i}`.repeat(16), { tin: `0000011${i}` });
      const before = bank.state.asked.length;
      let answerNow;
      const thinking = new Promise((resolve) => { answerNow = resolve; });
      bank.state.status = async (params) => { await thinking; return confirms ? paidStatus(params) : "<html>"; };
      const first = get(`/api/order/${order.id}`);
      const second = await (await get(`/api/order/${order.id}`)).json();
      answerNow();
      const firstBody = await (await first).json();
      bank.state.status = confirms ? paidStatus : () => "<html>";
      const [third, fourth] = await Promise.all([get(`/api/order/${order.id}`), get(`/api/order/${order.id}/back`)]);
      const thirdBody = await third.json();
      const asked = bank.state.asked.length - before;
      // Не спрашивавший причины продавцу не пишет: её знает тот, кто спросил.
      const held = raw.prepare("SELECT count(*) AS n FROM notices WHERE order_id = ?1").get(order.id).n;
      if (held !== (confirms ? 0 : 1)) twice.push(`${name}: отметок продавцу ${held}`);
      if (asked !== 1 || "key" in second || fourth.status !== 303
        || (confirms ? typeof firstBody.key !== "string" || thirdBody.key !== firstBody.key : "key" in firstBody || "key" in thirdBody)) {
        twice.push(`${name}: вопросов ${asked}, ${JSON.stringify([firstBody, second, thirdBody])}`);
      }
    }
    // Опоздавший прочёл заказ до подтверждения, а дошёл до вопроса после: банк
    // второй раз не спрашивается, а ключ — тот, что уже выдан.
    bank.state.status = paidStatus;
    const slow = keyed("b7".repeat(16), { tin: "00000117" });
    const slowBefore = bank.state.asked.length;
    const slowPrepare = db.prepare;
    let ahead = null;
    db.prepare = (sql) => {
      const statement = slowPrepare(sql);
      if (sql !== "SELECT * FROM orders WHERE id = ?1") return statement;
      return { bind: (...args) => ({ first: async () => {
        const stale = await statement.bind(...args).first();
        db.prepare = slowPrepare;
        ahead = await (await get(`/api/order/${slow.id}`)).json();
        return stale;
      } }) };
    };
    const slowBody = await (await get(`/api/order/${slow.id}`)).json();
    db.prepare = slowPrepare;
    if (bank.state.asked.length - slowBefore !== 1 || typeof ahead?.key !== "string" || slowBody.key !== ahead.key) {
      twice.push(`опоздавший: вопросов ${bank.state.asked.length - slowBefore}, ${JSON.stringify([ahead, slowBody])}`);
    }
    // Так же, но подтвердивший ключа ещё не записал: опоздавший выдаёт сам —
    // подтверждению меньше пяти секунд.
    const between = keyed("b8".repeat(16), { tin: "00000118" });
    db.prepare = (sql) => {
      const statement = slowPrepare(sql);
      if (sql !== "SELECT * FROM orders WHERE id = ?1") return statement;
      return { bind: (...args) => ({ first: async () => {
        const stale = await statement.bind(...args).first();
        db.prepare = slowPrepare;
        raw.prepare("UPDATE orders SET checked = ?2 WHERE id = ?1").run(between.id, Date.now());
        return stale;
      } }) };
    };
    const betweenBefore = bank.state.asked.length;
    const betweenBody = await (await get(`/api/order/${between.id}`)).json();
    db.prepare = slowPrepare;
    if (bank.state.asked.length !== betweenBefore || typeof betweenBody.key !== "string") {
      twice.push(`между подтверждением и ключом: вопросов ${bank.state.asked.length - betweenBefore}, ${JSON.stringify(betweenBody)}`);
    }
    // Банк отвечает дольше пяти секунд. Первый подтверждён, а ключа ещё не
    // записал; второй спросил через пять секунд и ждёт; третий через секунду
    // после него вопроса вне очереди не получает.
    const crawl = keyed("b9".repeat(16), { tin: "00000119" });
    await frozen(async (at) => {
      const before = bank.state.asked.length;
      const answers = [];
      // На лишний, третий вопрос — ответ сразу: проверка краснеет, а не висит.
      bank.state.status = (params) => (answers.length === 2 ? paidStatus(params)
        : new Promise((resolve) => answers.push(() => resolve(paidStatus(params)))));
      let write;
      const writing = new Promise((resolve) => { write = resolve; });
      db.prepare = (sql) => {
        const statement = slowPrepare(sql);
        if (!sql.startsWith("SELECT max(key_until) AS last")) return statement;
        return { bind: (...args) => ({ first: async () => { await writing; return statement.bind(...args).first(); } }) };
      };
      const until = async (done) => { for (let i = 0; i < 200 && !done(); i += 1) await new Promise((resolve) => setImmediate(resolve)); };
      const one = get(`/api/order/${crawl.id}`);
      await until(() => answers.length === 1);
      at(5_000);
      const two = get(`/api/order/${crawl.id}`);
      await until(() => answers.length === 2);
      answers[0]();
      await until(() => row(crawl.id).checked !== null);
      at(6_000);
      // Ответ третьего или лишний вопрос банку — что раньше: с вопросом он ждал
      // бы записи ключа, которую держит эта проверка.
      let answered = false;
      const late = get(`/api/order/${crawl.id}`).then((response) => { answered = true; return response; });
      await until(() => answered || bank.state.asked.length - before > 2);
      const asked = bank.state.asked.length - before;
      answers[1]();
      write();
      const [oneBody, twoBody, three] = await Promise.all([one, two, late].map(async (one) => (await one).json()));
      db.prepare = slowPrepare;
      bank.state.status = paidStatus;
      if (asked !== 2 || "key" in three || typeof oneBody.key !== "string" || twoBody.key !== oneBody.key) {
        twice.push(`банк отвечает шесть секунд: вопросов ${asked}, ${JSON.stringify([oneBody, twoBody, three])}`);
      }
    });
    checks.check("ключ: два запроса разом — один вопрос банку: второй ждёт без ключа, а опоздавший получает уже выданный",
      twice.length === 0, twice.join("; "));

    // Отметка «спрашивали» — своя таблица: заказов миграция не меняет, о
    // покупателе в ней ничего, с заказом она и уходит. Нет её вовсе —
    // оплативший без ключа не остаётся, а без ответа банка ключа нет и тогда.
    {
      const names = migrations().filter((name) => !name.startsWith("0007_"));
      const bare = await database(names);
      const now = Date.now();
      const add = bare.raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, state, bank_id, paid)
        VALUES (?1, ?2, ?2, '00000120', 'standard', NULL, 2400000, 'hy', ?3, 'epg.example', 'paid', ?4, ?2)`);
      for (const letter of ["c", "d"]) add.run(letter.repeat(32), now - 3600_000, TERMS, crypto.randomUUID());
      const own = { ...env, ORDERS: bare.d1 };
      const journal = [];
      const logs = console.error;
      console.error = (line) => journal.push(String(line));
      bank.state.status = (params) => {
        const o = bare.raw.prepare("SELECT * FROM orders WHERE bank_id = ?1").get(params.orderId ?? "");
        return o && !bank.state.quiet ? status(o, 2) : "<html>";
      };
      bank.state.quiet = true;
      const untold = await (await get(`/api/order/${"c".repeat(32)}`, own)).json();
      bank.state.quiet = false;
      const told = await (await get(`/api/order/${"c".repeat(32)}`, own)).json();
      console.error = logs;
      const before = JSON.stringify(bare.raw.prepare("SELECT * FROM orders ORDER BY id").all());
      migrate(bare.raw, migrations().filter((name) => name.startsWith("0007_")));
      const same = JSON.stringify(bare.raw.prepare("SELECT * FROM orders ORDER BY id").all()) === before;
      const columns = bare.raw.prepare("SELECT name FROM pragma_table_info('bank_asks')").all().map((c) => c.name).join();
      await get(`/api/order/${"d".repeat(32)}`, own);
      const marked = bare.raw.prepare("SELECT order_id, checked FROM bank_asks").all();
      bare.raw.prepare("DELETE FROM orders WHERE id = ?1").run("d".repeat(32));
      const left = bare.raw.prepare("SELECT count(*) AS n FROM bank_asks").get().n;
      bare.raw.close();
      bank.state.status = paidStatus;
      checks.check("ключ: отметка «спрашивали» — своей таблицей: заказов миграция не меняет, с заказом отметка уходит; нет таблицы — ключ всё равно только по ответу банка",
        !("key" in untold) && typeof told.key === "string" && journal.some((line) => line.includes("отметка о вопросе банку")) && same
          && columns === "order_id,at,checked" && marked.length === 1 && marked[0].order_id === "d".repeat(32) && marked[0].checked === null && left === 0,
        `${JSON.stringify([untold, told])} ${same} ${columns} ${JSON.stringify(marked)} ${left}`);
    }
    checks.check("ключ: неоплаченному и mismatch — ключа нет, а возвращённому — не показывается",
      !("key" in unpaidBody) && !("key" in mismatchBody) && !("key" in refundedBody) && row("0".repeat(32)).license === null,
      `${JSON.stringify(unpaidBody)} ${JSON.stringify(mismatchBody)} ${JSON.stringify(refundedBody)}`);

    // Двое на один ՀՎՀՀ разом: оба сосчитали ключи, прежде чем кто-то
    // записал, — записывает первый, второй считает заново и продлевает.
    const racer1 = keyed("5".repeat(32), { tin: "00000004" });
    const racer2 = keyed("6".repeat(32), { tin: "00000004", paid: paidAt + 1000 });
    let countedKeys = 0;
    let bothCounted;
    const gate = new Promise((resolve) => { bothCounted = resolve; });
    const plainPrepare = db.prepare;
    db.prepare = (sql) => {
      const statement = plainPrepare(sql);
      if (sql.startsWith("SELECT max(key_until) AS last")) {
        return { bind: (...args) => ({ first: async () => {
          const out = await statement.bind(...args).first();
          countedKeys += 1;
          if (countedKeys === 2) bothCounted();
          return out;
        } }) };
      }
      if (sql.startsWith("UPDATE orders SET key_by")) {
        return { bind: (...args) => ({ run: async () => { await gate; return statement.bind(...args).run(); } }) };
      }
      return statement;
    };
    const raced = await Promise.all([get(`/api/order/${racer1.id}`), get(`/api/order/${racer2.id}`)].map(async (answer) => keyOf(await answer)));
    db.prepare = plainPrepare;
    const racedUntil = raced.map((key) => key?.until).sort().join();
    checks.check("ключ: два заказа на один ՀՎՀՀ разом — два года подряд, а не один дважды",
      racedUntil === "2027-12-03,2028-12-03" && countedKeys >= 3, `${racedUntil}, сосчитано ${countedKeys}`);
    // Между подсчётом и записью сверка удалила старый ключ, а другой заказ
    // выдал новый: число ключей то же, последний день — нет.
    const ancient = keyed("31".repeat(16), { tin: "00000005", paid: Date.parse("2020-01-10T10:00:00Z") });
    await get(`/api/order/${ancient.id}`);
    const target = keyed("32".repeat(16), { tin: "00000005" });
    let swapped = false;
    const casPrepare = db.prepare;
    db.prepare = (sql) => {
      const statement = casPrepare(sql);
      if (!sql.startsWith("UPDATE orders SET key_by") || swapped) return statement;
      return { bind: (...args) => ({ run: async () => {
        swapped = true;
        raw.prepare("DELETE FROM orders WHERE id = ?1").run(ancient.id);
        raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, state, paid,
            key_by, key_issued, key_until, license)
          VALUES (?1, 1, 1, '00000005', 'standard', NULL, 2400000, 'hy', ?2, 'epg.example', 'paid', 1,
            'test', '2027-05-06', '2028-05-05', 'X')`).run("33".repeat(16), TERMS);
        return statement.bind(...args).run();
      } }) };
    };
    const targetKey = await keyOf(await get(`/api/order/${target.id}`));
    db.prepare = casPrepare;
    checks.check("ключ: старый ключ удалён и новый выдан между подсчётом и записью — продление от нового, а не по прежнему числу",
      swapped && targetKey?.until === "2029-05-05", JSON.stringify(targetKey));

    // Заказ с ключом для продления.
    bank.state.register = () => ({ errorCode: 0, orderId: crypto.randomUUID(), formUrl: "https://epg.example/epg/pay" });
    const withRenew = await ask({ ...standard, tin: "00054321", renew: renewSample.text });
    const withRenewBody = await withRenew.json();
    checks.check("заказ: с ключом для продления — 200, в заказе — его запись: подпись проверится и при выдаче",
      withRenew.status === 200 && row(withRenewBody.order)?.renews === renewSample.text, `${withRenew.status} ${JSON.stringify(withRenewBody)}`);
    const otherSeed = "09".repeat(32);
    const otherKey = await crypto.subtle.importKey("pkcs8", Buffer.from(`302e020100300506032b657004220420${otherSeed}`, "hex"),
      { name: "Ed25519" }, false, ["sign"]);
    const forgedFields = site.keyFields(renewSample);
    const forged = site.keyText(forgedFields,
      new Uint8Array(await crypto.subtle.sign({ name: "Ed25519" }, otherKey, site.signedBytes(forgedFields))));
    const rowsBefore = rows().length;
    const renewRefused = [];
    for (const [name, body] of [
      ["ключ на другой ՀՎՀՀ", { ...standard, renew: renewSample.text }],
      ["ключ другого тарифа", { ...standard, tin: "00054321", plan: "pro", seats: 10, renew: renewSample.text }],
      ["не ключ", { ...standard, tin: "00054321", renew: "не ключ" }],
      ["чужая подпись", { ...standard, tin: "00054321", renew: forged }],
    ]) {
      const answer = await ask(body);
      const text = await answer.text();
      if (answer.status !== 400 || text !== `{"error":"renew"}`) renewRefused.push(`${name}: ${answer.status} ${text}`);
    }
    checks.check("заказ: ключ для продления на другой ՀՎՀՀ, другого тарифа, не ключ и с чужой подписью — 400 «renew», без записи",
      renewRefused.length === 0 && rows().length === rowsBefore, renewRefused.join("; "));

    // Боевой шлюз — тот же файл с боевыми постоянными: шлюз заказа боевой,
    // открытый ключ сервера известен, сайт — свой.
    const serverSeed = "08".repeat(32);
    const serverPrivate = await crypto.subtle.importKey("pkcs8",
      Buffer.from(`302e020100300506032b657004220420${serverSeed}`, "hex"), { name: "Ed25519" }, true, ["sign"]);
    const serverPublic = Buffer.from((await crypto.subtle.exportKey("jwk", serverPrivate)).x, "base64url").toString("hex");
    let liveText = fs.readFileSync(copy, "utf8");
    // Открытый ключ сервера — настоящий (с 0.0.235) или `null`: подмена —
    // ключом пары 08…08, закрытый которой у теста есть.
    for (const [from, to] of [
      [/const LIVE_GATEWAYS = \[\];/g, `const LIVE_GATEWAYS = ["epg.example"];`],
      [/const SERVER_PUBLIC = (?:null|"[0-9a-f]{64}");/g, `const SERVER_PUBLIC = "${serverPublic}";`],
      [/const SITE = "kvartik\.com";/g, `const SITE = "kvartik.example";`],
    ]) {
      if ((liveText.match(from) ?? []).length !== 1) throw new Error(`в _worker.js нет «${from.source}» ровно один раз`);
      liveText = liveText.replace(from, to);
    }
    const liveFile = path.join(work, "live.mjs");
    fs.writeFileSync(liveFile, liveText);
    const live = (await import(pathToFileURL(liveFile).href)).default;
    const liveGet = (address, to, origin = ORIGIN) => live.fetch(new Request(`${origin}${address}`), to);
    const liveEnv = { ...env, LICENSE_KEY: `${serverSeed.toUpperCase()}\n` };
    const before3 = keyed("7".repeat(32), { tin: "00000003" });
    await get(`/api/order/${before3.id}`);
    const real = keyed("8".repeat(32), { tin: "00000003", paid: paidAt + 1000 });
    const errors = [];
    const logError = console.error;
    console.error = (line) => { errors.push(String(line)); };
    const noSecret = await (await liveGet(`/api/order/${real.id}`, env)).json();
    const preview = await (await liveGet(`/api/order/${real.id}`, liveEnv, "https://3f2a.kvartik.pages.dev")).json();
    const wrongPair = await (await liveGet(`/api/order/${real.id}`, { ...env, LICENSE_KEY: SEED })).json();
    console.error = logError;
    checks.check("ключ: настоящий — не без секрета, не на предпросмотре и не семенем другой пары: заказ ждёт",
      noSecret.state === "paid" && !("key" in noSecret) && !("key" in preview) && !("key" in wrongPair)
        && row(real.id).license === null && errors.some((line) => line.includes("не той пары")),
      `${JSON.stringify(noSecret)} ${JSON.stringify(preview)} ${JSON.stringify(wrongPair)}`);
    const realAnswer = await (await liveGet(`/api/order/${real.id}`, liveEnv)).json();
    const realKey = site.parseKey(realAnswer.key ?? "");
    checks.check("ключ: по боевому шлюзу на своём сайте — ключом сервера, без пометки test; ключ пары проб того же ՀՎՀՀ его не продлевает",
      realKey !== null && !("test" in realAnswer) && (await site.signedBy(realKey, [serverPublic]))
        && !(await site.signedBy(realKey, [samples.public])) && realKey.until === "2027-12-03" && row(real.id).key_by === "server",
      JSON.stringify(realAnswer));
    // Шлюз заказа стал боевым между заказом и выдачей: ключ пары проб,
    // принятый при заказе, основой настоящего ключа не станет.
    const switched = keyed("ab".repeat(16), { tin: "00054321", renews: renewSample.text, paid: paidAt + 2000 });
    const switchErrors = [];
    console.error = (line) => { switchErrors.push(String(line)); };
    const switchedBody = await (await liveGet(`/api/order/${switched.id}`, liveEnv)).json();
    console.error = logError;
    const switchedKey = site.parseKey(switchedBody.key ?? "");
    checks.check("ключ: шлюз заказа стал боевым после заказа — ключ пары проб, названный тогда, настоящий ключ не продлевает",
      switchedKey?.until === "2027-12-03" && row(switched.id).key_by === "server"
        && switchErrors.some((line) => line.includes("ключ продления")), JSON.stringify(switchedBody));
    const liveRenew = await live.fetch(new Request(`${ORIGIN}/api/order`, {
      method: "POST", body: JSON.stringify({ ...standard, tin: "00054321", renew: renewSample.text }),
      headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json" },
    }), env);
    checks.check("заказ боевого шлюза: ключ пары проб для продления — 400 «renew»: программа ему не верит",
      liveRenew.status === 400 && (await liveRenew.text()) === `{"error":"renew"}`);
    const liveOpen = await (await liveGet("/api/order", env)).json();
    const previewOpen = await (await liveGet("/api/order", env, "https://3f2a.kvartik.pages.dev")).json();
    checks.check("приём: боевой шлюз — на своём домене да, на адресе проверки нет: там настоящая оплата осталась бы без ключа",
      liveOpen.open === true && previewOpen.open === false, `${JSON.stringify(liveOpen)} ${JSON.stringify(previewOpen)}`);

    // Срок хранения оплаченных — пять лет после конца года оплаты по Еревану.
    raw.exec("DELETE FROM orders");
    const lastOf2026 = put("1".repeat(32), { state: "paid" });
    raw.prepare("UPDATE orders SET paid = ?2 WHERE id = ?1").run(lastOf2026.id, Date.parse("2026-12-31T19:59:00Z"));
    const firstOf2027 = put("2".repeat(32), { state: "paid" });
    raw.prepare("UPDATE orders SET paid = ?2 WHERE id = ?1").run(firstOf2027.id, Date.parse("2026-12-31T20:00:00Z"));
    put("3".repeat(32), { state: "mismatch", created: Date.parse("2026-06-01T00:00:00Z") });
    put("4".repeat(32), { state: "refunded", created: Date.parse("2026-06-01T00:00:00Z") });
    const kept = await site.reconcile(env, Date.parse("2031-12-31T19:59:00Z"));
    const keptRows = rows().length;
    const dropped = await site.reconcile(env, Date.parse("2031-12-31T20:00:00Z"));
    const left = rows().map((o) => o.id[0]).join();
    checks.check("сверка: оплаченный хранится пять лет после конца года оплаты по Еревану — и mismatch с refunded так же",
      kept.forgotten === 0 && keptRows === 4 && dropped.forgotten === 3 && left === "2", `${JSON.stringify(kept)} ${JSON.stringify(dropped)} ${left}`);
    checks.check("сверка: с какого момента хранятся оплаченные — 1 января по Еревану пять лет назад",
      site.keptPaidSince(Date.parse("2032-06-01T00:00:00Z")) === Date.parse("2026-12-31T20:00:00Z"));

    // Чек VCR: модель (вызов — сессия 3).
    raw.exec("DELETE FROM orders");
    const sale = put("9".repeat(32), { state: "paid", bank_id: crypto.randomUUID() });
    const current = () => row(sale.id);
    const plan = (now = T) => site.receiptPlan(current(), now);
    const paidPlan = plan();
    checks.check("чек: неоплаченному — ничего, оплаченному — отправить с новым ключом",
      site.receiptPlan({ ...current(), state: "registered" }, T).act === "none" && paidPlan.act === "send" && paidPlan.key === null);
    const key = await site.claimReceipt(db, current(), T);
    checks.check("чек: ключ повтора записан в заказ до вызова",
      /^[0-9a-f-]{36}$/.test(key) && current().receipt_key === key && current().receipt === "sending" && current().receipt_tries === 1
        && current().receipt_sent === T,
      JSON.stringify(current()));
    const late = await site.claimReceipt(db, { ...current(), receipt: "none", receipt_key: null }, T);
    checks.check("чек: опоздавший ключа не пишет — второй отправки нет", late === null && current().receipt_key === key);
    const unseen = await site.saveReceipt(db, current(), key, null, T);
    const same = plan(T + 60_000);
    checks.check("чек: ответа не было — повтор с тем же ключом, пока не прошло 5 минут", !unseen && same.act === "send" && same.key === key);
    checks.check("чек: пока отправка в пути (40 с) — ничего: тот же ключ разом VCR назвал бы «ещё идёт»",
      plan(T + 30_000).act === "none");
    checks.check("чек: ответа не было дольше 5 минут — не повтор, а сверка списка продаж: невидимый 500 и тот же ключ дали бы второй чек",
      plan(T + 5 * 60_000).act === "list");
    // Двое разом с тем же ключом — отправляет один.
    const seen = current();
    const [r1, r2] = await Promise.all([site.claimReceipt(db, seen, T + 60_000), site.claimReceipt(db, seen, T + 60_000)]);
    checks.check("чек: двое разом с тем же ключом — отправляет один", [r1, r2].filter((k) => k === key).length === 1
      && current().receipt_tries === 2, `${r1} ${r2} ${current().receipt_tries}`);
    const busy = await site.saveReceipt(db, current(), key, { status: 409, body: { error: "still processing" } }, T);
    checks.check("чек: 409 без pending — не повторять, а сверить список: «unclear»",
      busy && current().receipt === "unclear" && plan().act === "list", JSON.stringify(current()));
    raw.prepare("UPDATE orders SET receipt = 'sending' WHERE id = ?1").run(sale.id);
    await site.saveReceipt(db, current(), key, {
      status: 502, body: { error: "SRC unavailable", pending: { type: "sale", id: 5122, statusUrl: "/api/v1/sales/5122", mayResubmit: true } },
    }, T);
    const anew = plan();
    checks.check("чек: 502 с mayResubmit: true — отправить заново, новым ключом",
      current().receipt === "resubmit" && anew.act === "send" && anew.key === null, JSON.stringify(current()));
    const key2 = await site.claimReceipt(db, current(), T);
    checks.check("чек: новый ключ — другой", key2 !== null && key2 !== key && current().receipt_key === key2);
    await site.saveReceipt(db, current(), key2, {
      status: 502, body: { error: "SRC unavailable", pending: { type: "sale", id: 5123, statusUrl: "/api/v1/sales/5123", mayResubmit: false } },
    }, T);
    const wait = plan();
    checks.check("чек: 502 с mayResubmit: false — только опрос статуса, «чек ждёт налоговую»",
      current().receipt === "tax_wait" && current().sale_id === "5123" && wait.act === "poll" && wait.sale === "5123",
      JSON.stringify(current()));
    const stale = await site.saveReceipt(db, current(), key, { status: 200, body: { saleId: 1, receiptUrl: "https://vcr.am/r/1/x" } }, T);
    checks.check("чек: ответ на прежний ключ не записывается", !stale && current().receipt === "tax_wait");
    await site.saveReceipt(db, current(), key2, { status: 200, body: { id: 5123, srcStatus: "pending", receiptUrl: null } }, T, true);
    checks.check("чек: ՊԵԿ ещё не принял — ждёт налоговую, ссылки нет",
      current().receipt === "tax_wait" && current().receipt_url === null);
    await site.saveReceipt(db, current(), key2, {
      status: 200, body: { id: 5123, srcStatus: "accepted", receiptUrl: "https://vcr.am/r/52469009/EEvKo8e" },
    }, T, true);
    checks.check("чек: принят — ссылка на чек, больше ничего не делать",
      current().receipt === "issued" && current().receipt_url === "https://vcr.am/r/52469009/EEvKo8e" && plan().act === "none",
      JSON.stringify(current()));
    const steps = [
      ["200 со ссылкой — issued", { status: 200, body: { saleId: 7, receiptUrl: "https://vcr.am/r/7/x" } }, false, "issued"],
      ["200 без ссылки — tax_wait", { status: 200, body: { saleId: 7, receiptUrl: "" } }, false, "tax_wait"],
      ["409 с pending — отказ ՊԵԿ, stuck", { status: 409, body: { error: "SRC 42", pending: { id: 8, mayResubmit: false } } }, false, "stuck"],
      ["500 — unclear: сверить список", { status: 500, body: { error: "Internal" } }, false, "unclear"],
      ["401 — ключ API: заново новым ключом", { status: 401, body: { error: "Invalid API key" } }, false, "resubmit"],
      ["400 — ошибка запроса, stuck", { status: 400, body: { error: "validation" } }, false, "stuck"],
      ["422 — тот ключ с другим телом, stuck", { status: 422, body: { error: "key reused" } }, false, "stuck"],
      ["502 без pending — ничего не сохранено, заново", { status: 502, body: { error: "CBA rate" } }, false, "resubmit"],
      ["опрос: rejected — stuck", { status: 200, body: { srcStatus: "rejected" } }, true, "stuck"],
      ["опрос: needs_decision — stuck", { status: 200, body: { srcStatus: "needs_decision" } }, true, "stuck"],
      ["опрос: 404 — stuck", { status: 404, body: { error: "not found" } }, true, "stuck"],
    ].filter(([, answer, poll, expected]) => site.receiptStep(answer, poll)?.receipt !== expected)
      .map(([name, answer, poll]) => `${name}: ${JSON.stringify(site.receiptStep(answer, poll))}`);
    checks.check("чек: состояние по ответу VCR", steps.length === 0, steps.join("; "));
    checks.check("чек: 500 — до новой отправки сверить список продаж",
      site.receiptPlan({ ...current(), receipt: "unclear" }).act === "list");
    checks.check("чек: 409 без pending — unclear", site.receiptStep({ status: 409, body: { error: "busy" } })?.receipt === "unclear");
    raw.prepare("UPDATE orders SET receipt = 'resubmit', receipt_tries = 10, receipt_error = '401 Invalid API key' WHERE id = ?1").run(sale.id);
    const quietStuck = console.error;
    console.error = () => {};
    const gaveUp = await site.claimReceipt(db, current(), T);
    console.error = quietStuck;
    checks.check("чек: после десяти отправок — не тишина, а «stuck» с причиной, и слова VCR последней остаются",
      gaveUp === null && current().receipt === "stuck" && /10 отправок/.test(current().receipt_error)
        && current().receipt_error.includes("401 Invalid API key") && plan().act === "none",
      JSON.stringify(current()));

    {
    // Где заказы принимаются (сессия 3): на адресах проверки — тестовым
    // шлюзом, на своём домене — только боевым.
    raw.exec("DELETE FROM orders");
    const at = (host) => new URL(`https://${host}/api/order`);
    checks.check("приём: адрес проверки с тестовым шлюзом — да, kvartik.com с тестовым — нет, без базы и шлюза — нет",
      site.accepting(env, at("3f2a.kvartik.pages.dev")) && !site.accepting(env, at("kvartik.com"))
        && !site.accepting({}, at("3f2a.kvartik.pages.dev")));
    const openHere = await get("/api/order");
    const openBody = await openHere.json();
    const onSite = await (await worker.fetch(new Request("https://kvartik.com/api/order"), env)).json();
    const sitePost = await worker.fetch(new Request("https://kvartik.com/api/order", {
      method: "POST", body: JSON.stringify(standard),
      headers: { "Sec-Fetch-Site": "same-origin", Origin: "https://kvartik.com", "Content-Type": "application/json" },
    }), env);
    const sitePostText = await sitePost.text();
    checks.check("приём: GET /api/order — open здесь и не open на kvartik.com, мимо кэша; заказ на kvartik.com с тестовым шлюзом — 503 «closed» без записи и шлюза",
      openBody.open === true && onSite.open === false && openHere.headers.get("Cache-Control") === "no-store"
        && sitePost.status === 503 && sitePostText === `{"error":"closed"}` && rows().length === 0,
      `${JSON.stringify(openBody)} ${JSON.stringify(onSite)} ${sitePost.status} ${sitePostText}`);

    // Предел частоты новых заказов: на один ՀՎՀՀ — пять за час, всего —
    // тридцать за десять минут; отказ — 429 до шлюза.
    aging = false;
    bank.state.register = () => ({ errorCode: 0, orderId: crypto.randomUUID(), formUrl: "https://epg.example/epg/pay" });
    const burst = [];
    for (let i = 0; i < 6; i++) burst.push(await ask(standard));
    const tooMany = burst.at(-1);
    const tooManyText = await tooMany.text();
    const askedTin = bank.state.asked.length;
    const otherTin = await ask({ ...standard, tin: "00000011" });
    checks.check("предел: шестой заказ на один ՀՎՀՀ за час — 429 «busy» с Retry-After, без записи; другой ՀՎՀՀ — можно",
      burst.slice(0, 5).every((answer) => answer.status === 200) && tooMany.status === 429 && tooManyText === `{"error":"busy"}`
        && tooMany.headers.get("Retry-After") === "600" && rows().filter((o) => o.tin === TIN).length === 5
        && otherTin.status === 200 && bank.state.asked.length === askedTin + 1,
      `${burst.map((a) => a.status).join()} ${tooManyText} ${otherTin.status}`);
    raw.exec("DELETE FROM orders");
    const recent = Date.now() - 60_000;
    for (let i = 0; i < 30; i++) {
      raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, state)
        VALUES (?1, ?2, ?2, ?3, 'standard', NULL, 2400000, 'hy', ?4, 'epg.example', 'failed')`)
        .run(i.toString(16).padStart(32, "0"), recent, String(10_000_000 + i).slice(-8), TERMS);
    }
    const flooded = await ask({ ...standard, tin: "00000012" });
    raw.exec(`UPDATE orders SET created = ${Date.now() - 11 * 60_000}`);
    const calm = await ask({ ...standard, tin: "00000012" });
    checks.check("предел: тридцать заказов за десять минут — тридцать первый 429; минуты прошли — снова можно",
      flooded.status === 429 && calm.status === 200, `${flooded.status} ${calm.status}`);
    aging = true;

    // Возврат покупателя ведёт на страницу заказа его языка; неизвестный
    // заказ и сбой базы — тоже на страницу: она скажет сама.
    raw.exec("DELETE FROM orders");
    const english = put("e".repeat(32), { lang: "en", bank_id: crypto.randomUUID() });
    bank.state.status = () => status(english, 0);
    const enBack = await get(`/api/order/${english.id}/back`);
    const unknownBack = await get(`/api/order/${"0".repeat(32)}/back`);
    const brokenBack = await get(`/api/order/${english.id}/back`, { ...env, ORDERS: undefined });
    checks.check("возврат: английский заказ — /en/buy/order/, неизвестный и без базы — армянская страница, номер — во фрагменте",
      enBack.status === 303 && enBack.headers.get("Location") === `${ORIGIN}/en/buy/order/#${english.id}`
        && unknownBack.headers.get("Location") === `${ORIGIN}/buy/order/#${"0".repeat(32)}`
        && brokenBack.status === 303 && brokenBack.headers.get("Location") === `${ORIGIN}/buy/order/#${english.id}`,
      `${enBack.headers.get("Location")} ${unknownBack.headers.get("Location")} ${brokenBack.status}`);

    // Чек VCR (сессия 3): касса-подмена с ответами вида тестовой кассы
    // (2026-12-03): кассир 1 без имени, отдел налога с оборота — 3.
    raw.exec("DELETE FROM orders");
    bank.state.status = paidStatus;
    let nextSale = 5000;
    const issuedSale = () => {
      nextSale += 1;
      return { status: 200, body: { urlId: `u${nextSale}`, saleId: nextSale, crn: "10000001", srcReceiptId: nextSale,
        fiscal: "TEST", receiptUrl: `https://vcr.am/r/${nextSale}/s3cr3t`, notices: [] } };
    };
    const vcrState = { sale: issuedSale, poll: null, list: null };
    bank.state.vcr = (call) => {
      if (call.path === "whoami") {
        return { status: 200, body: { vcrId: 148, crn: "10000001", mode: call.key.startsWith("prod") ? "production" : "sandbox",
          tradingPlatformName: "IE (Sandbox)", businessEntity: { tin: "07654321", name: "IE" } } };
      }
      if (call.path === "cashiers") return { status: 200, body: [{ deskId: "vJ4In4RaOIXM05AnvpH6vn", internalId: 1, name: {} }] };
      if (call.path === "departments") {
        return { status: 200, body: [1, 2, 3, 4].map((id) => ({ internalId: id, externalId: null,
          taxRegime: ["vat", "vat_exempt", "turnover_tax", "micro_enterprise"][id - 1], title: {} })) };
      }
      if (call.path === "sales" && call.method === "POST") return vcrState.sale(call);
      if (/^sales\/\d+$/.test(call.path)) return vcrState.poll?.(call);
      if (call.path.startsWith("sales?")) return vcrState.list?.(call);
      return undefined;
    };
    const vcrEnv = { ...env, VCR_KEY: "sandbox-key-1" };
    bank.state.sold.length = 0;
    const sold = keyed("a".repeat(32));
    const beforeSale = await (await get(`/api/order/${sold.id}`, vcrEnv)).json();
    await settled();
    const sale = bank.state.sold.find((call) => call.path === "sales");
    const body = sale?.body;
    const item = body?.items?.[0];
    checks.check("чек: оплаченному — продажа в VCR после ответа страницы: кассир, отдел налога с оборота, позиция «временно», безнал на всю сумму, ՀՎՀՀ покупателя",
      beforeSale.receipt === null && body?.cashier?.id === 1 && item?.department?.id === 3 && item.offer.defaultDepartment.id === 3
        && item.offer.type === "service" && item.offer.classifierCode === "58.29" && item.offer.externalId === "kvartik-standard-v1"
        && item.offer.title.type === "localized" && item.offer.title.content.hy === site.RECEIPT.titles.standard.hy
        && item.quantity === 1 && item.price === 24000 && item.unit === "pc" && body.amount.nonCash === 24000
        && JSON.stringify(body.buyer) === `{"type":"business_entity","tin":"${TIN}"}`,
      JSON.stringify(body));
    checks.check("чек: ключ повтора — заголовком и в комментарии, ключ API — заголовком, без переадресаций; ни почты, ни телефона покупателя",
      typeof sale?.idempotency === "string" && sale.idempotency === body.comment && row(sold.id).receipt_key === sale.idempotency
        && sale.key === "sandbox-key-1" && bank.state.sold.every((call) => call.redirect === "manual")
        && !/email|phone|receipt/.test(JSON.stringify(body.buyer)), JSON.stringify(sale));
    const afterSale = await (await get(`/api/order/${sold.id}`, vcrEnv)).json();
    checks.check("чек: принят — страница заказа получает ссылку на чек и его PDF",
      row(sold.id).receipt === "issued" && afterSale.receipt?.url === "https://vcr.am/r/5001/s3cr3t"
        && afterSale.receipt.pdf === "https://vcr.am/r/5001/s3cr3t/pdf" && afterSale.tin === TIN && afterSale.plan === "standard",
      JSON.stringify(afterSale));
    const proSold = keyed("b".repeat(32), { plan: "pro", seats: 25, amount: 30_000_000 });
    const tillCalls = bank.state.sold.filter((call) => !call.path.startsWith("sales")).length;
    await get(`/api/order/${proSold.id}`, vcrEnv);
    await settled();
    const proBody = bank.state.sold.filter((call) => call.path === "sales").at(-1)?.body;
    checks.check("чек: «Pro» на 25 ИП — места количеством по цене за ИП, позиция «Pro»; касса VCR не спрашивается второй раз",
      proBody?.items[0].quantity === 25 && proBody.items[0].price === 12000 && proBody.amount.nonCash === 300000
        && proBody.items[0].offer.externalId === "kvartik-pro-v1"
        && bank.state.sold.filter((call) => !call.path.startsWith("sales")).length === tillCalls, JSON.stringify(proBody));
    // Тестовый заказ и боевая касса — чека нет.
    const prodSold = keyed("c".repeat(32));
    const errorsBefore = [];
    const logged2 = console.error;
    console.error = (line) => { errorsBefore.push(String(line)); };
    await get(`/api/order/${prodSold.id}`, { ...env, VCR_KEY: "prod-key-1" });
    await settled();
    console.error = logged2;
    checks.check("чек: заказ тестового шлюза боевой кассой — не выписывается, и это в журнале",
      row(prodSold.id).receipt === "none" && typeof row(prodSold.id).receipt_checked === "number"
        && !bank.state.sold.some((call) => call.path === "sales" && call.key === "prod-key-1")
        && errorsBefore.some((line) => line.includes("sandbox")), `${row(prodSold.id).receipt} ${errorsBefore.join(" | ")}`);
    // ՊԵԿ не ответил: продажа сохранена, слать снова нельзя — опрос.
    vcrState.sale = () => ({ status: 502, body: { error: "SRC unavailable",
      pending: { type: "sale", id: 6001, statusUrl: "/api/v1/sales/6001", mayResubmit: false } } });
    let polls = 0;
    vcrState.poll = () => {
      polls += 1;
      return polls === 1
        ? { status: 200, body: { id: 6001, srcStatus: "pending", receiptUrl: null } }
        : { status: 200, body: { id: 6001, srcStatus: "accepted", receiptUrl: "https://vcr.am/r/6001/x" } };
    };
    const waiting2 = keyed("d".repeat(32));
    await get(`/api/order/${waiting2.id}`, vcrEnv);
    await settled();
    const waitBody = await (await get(`/api/order/${waiting2.id}`, vcrEnv)).json();
    await settled();
    const firstPolls = polls;
    raw.prepare("UPDATE orders SET receipt_checked = receipt_checked - 11000 WHERE id = ?1").run(waiting2.id);
    await get(`/api/order/${waiting2.id}`, vcrEnv);
    await settled();
    const stillWaiting = row(waiting2.id).receipt;
    raw.prepare("UPDATE orders SET receipt_checked = receipt_checked - 11000 WHERE id = ?1").run(waiting2.id);
    await get(`/api/order/${waiting2.id}`, vcrEnv);
    await settled();
    const waitedBody = await (await get(`/api/order/${waiting2.id}`, vcrEnv)).json();
    checks.check("чек: 502 без права слать снова — «чек ждёт налоговую» (ссылки нет), опрос не чаще раза в 10 с, принят — ссылка",
      waitBody.receipt === null && firstPolls === 0 && stillWaiting === "tax_wait" && polls === 2
        && waitedBody.receipt?.url === "https://vcr.am/r/6001/x" && row(waiting2.id).sale_id === "6001",
      `${JSON.stringify(waitBody)} ${firstPolls} ${stillWaiting} ${polls} ${JSON.stringify(waitedBody)}`);
    // Ответа не было вовсе — отправка в пути: страница тот же ключ не шлёт.
    vcrState.sale = () => ({ text: "<html>504</html>", status: 504 });
    const lost = keyed("e".repeat(32));
    await get(`/api/order/${lost.id}`, vcrEnv);
    await settled();
    const lostRow = row(lost.id);
    const salesBefore = bank.state.sold.filter((call) => call.path === "sales").length;
    await get(`/api/order/${lost.id}`, vcrEnv);
    await settled();
    checks.check("чек: VCR ответил не JSON — ответа не видели: «sending», и страница сразу второй раз не шлёт",
      lostRow.receipt === "sending" && bank.state.sold.filter((call) => call.path === "sales").length === salesBefore,
      JSON.stringify(lostRow));
    // Сверка списка: продажа с нашим ключом нашлась — её состояние; не
    // нашлась и прошло 10 минут — заново новым ключом.
    raw.prepare("UPDATE orders SET receipt = 'unclear', receipt_checked = NULL WHERE id = ?1").run(lost.id);
    let listAsked = "";
    vcrState.list = (call) => {
      listAsked = call.path;
      return { status: 200, body: { data: [
        { id: 7001, comment: "чужой", srcStatus: "accepted", receiptUrl: "https://vcr.am/r/7001/a" },
        { id: 7002, comment: lostRow.receipt_key, srcStatus: "pending", receiptUrl: null },
      ], hasMore: false, nextCursor: null } };
    };
    await get(`/api/order/${lost.id}`, vcrEnv);
    await settled();
    const listed = row(lost.id);
    const since = new URL(`${VCR}${listAsked}`).searchParams.get("createdGte");
    checks.check("чек: сверка списка от момента отправки находит продажу по ключу повтора в комментарии — ждёт налоговую с её номером",
      listed.receipt === "tax_wait" && listed.sale_id === "7002" && Date.parse(since) === lostRow.receipt_sent - 60_000
        && /sortOrder=asc/.test(listAsked), `${JSON.stringify(listed)} ${listAsked}`);
    const missing = keyed("f".repeat(32));
    raw.prepare("UPDATE orders SET receipt = 'unclear', receipt_key = 'k-1', receipt_sent = ?2, receipt_tries = 1 WHERE id = ?1")
      .run(missing.id, Date.now() - 3 * 60_000);
    vcrState.list = () => ({ status: 200, body: { data: [], hasMore: false, nextCursor: null } });
    await get(`/api/order/${missing.id}`, vcrEnv);
    await settled();
    const young = row(missing.id).receipt;
    const listsBefore = bank.state.sold.filter((call) => call.path.startsWith("sales?")).length;
    await get(`/api/order/${missing.id}`, vcrEnv);
    await settled();
    checks.check("чек: сверка списка ничего не нашла — следующая не раньше чем через 10 с",
      bank.state.sold.filter((call) => call.path.startsWith("sales?")).length === listsBefore
        && typeof row(missing.id).receipt_checked === "number");
    raw.prepare("UPDATE orders SET receipt_sent = ?2, receipt_checked = NULL WHERE id = ?1").run(missing.id, Date.now() - 11 * 60_000);
    await get(`/api/order/${missing.id}`, vcrEnv);
    await settled();
    checks.check("чек: продажи с ключом нет — ждать; нет и через 10 минут — заново новым ключом",
      young === "unclear" && row(missing.id).receipt === "resubmit", `${young} ${row(missing.id).receipt}`);
    // Переадресация VCR — не ответ: ключ API по чужому адресу не уходит.
    vcrState.sale = () => ({ redirect: true });
    const moved = keyed("1".repeat(32));
    await get(`/api/order/${moved.id}`, vcrEnv);
    await settled();
    checks.check("чек: переадресация VCR — ответа нет, заказ ждёт; по адресу переадресации запроса нет",
      row(moved.id).receipt === "sending" && !bank.state.sold.some((call) => call.address.includes("evil")));
    // Без ключа VCR — чека нет, и VCR не спрашивается.
    const noKey = keyed("2".repeat(32));
    const soldBefore = bank.state.sold.length;
    await get(`/api/order/${noKey.id}`);
    await settled();
    checks.check("чек: без ключа VCR — VCR не спрашивается, чек ждёт", row(noKey.id).receipt === "none" && bank.state.sold.length === soldBefore);
    // Названия позиции — те, что пускает VCR.
    const pattern = /^[\p{L}\p{Nd}\p{P}\p{S}\p{Zs}]+$/u;
    const titleMiss = Object.entries(site.RECEIPT.titles).flatMap(([name, titles]) => Object.entries(titles)
      .filter(([, text]) => [...text].length > 50 || !pattern.test(text)).map(([lang, text]) => `${name}.${lang}: ${text}`));
    checks.check("чек: названия позиции — у обоих тарифов на трёх языках, до 50 знаков, знаками, которые пускает VCR",
      titleMiss.length === 0 && ["standard", "pro"].every((name) => ["hy", "ru", "en"].every((lang) => site.RECEIPT.titles[name]?.[lang])),
      titleMiss.join("; "));

    // Ревью сессии 3. Повтор тем же ключом не сдвигает момент первой
    // отправки: окно того же ключа и сверка списка — от неё.
    const again = keyed("3".repeat(32));
    const first = Date.now() - 2 * 60_000;
    raw.prepare("UPDATE orders SET receipt = 'sending', receipt_key = 'k-again', receipt_sent = ?2, receipt_first = ?2, receipt_tries = 1 WHERE id = ?1")
      .run(again.id, first);
    const retried = await site.claimReceipt(db, row(again.id), first + 60_000);
    const afterRetry = row(again.id);
    checks.check("чек: повтор тем же ключом — первая отправка прежняя, последняя — новая; окно того же ключа — от первой",
      retried === "k-again" && afterRetry.receipt_first === first && afterRetry.receipt_sent === first + 60_000
        && site.receiptPlan(afterRetry, first + 4 * 60_000).act === "send" && site.receiptPlan(afterRetry, first + 5 * 60_000 + 1).act === "list",
      JSON.stringify(afterRetry));
    raw.prepare("UPDATE orders SET receipt = 'unclear', receipt_checked = NULL WHERE id = ?1").run(again.id);
    let windowFrom = null;
    vcrState.list = (call) => {
      windowFrom = Date.parse(new URL(`${VCR}${call.path}`).searchParams.get("createdGte"));
      return { status: 200, body: { data: [], hasMore: false, nextCursor: null } };
    };
    await get(`/api/order/${again.id}`, vcrEnv);
    await settled();
    checks.check("чек: сверка списка после повтора тем же ключом — от первой отправки, и продажа первой не выпадает",
      windowFrom === first - 60_000 && row(again.id).receipt === "unclear", `${windowFrom} ${first}`);
    // Новый ключ — новая первая отправка.
    raw.prepare("UPDATE orders SET receipt = 'resubmit', receipt_checked = NULL WHERE id = ?1").run(again.id);
    const newKey = await site.claimReceipt(db, row(again.id), first + 20 * 60_000);
    checks.check("чек: новый ключ — и первая отправка новая",
      newKey !== "k-again" && row(again.id).receipt_first === first + 20 * 60_000, JSON.stringify(row(again.id)));

    // 401: касса спрашивается заново, и пока ключ не работает, отправок нет;
    // «заново» — не чаще раза в минуту.
    const denied = keyed("4".repeat(32));
    const deniedEnv = { ...env, VCR_KEY: "sandbox-key-401" };
    let keyWorks = true;
    const plainVcr = bank.state.vcr;
    bank.state.vcr = (call) => {
      if (call.key === "sandbox-key-401" && !keyWorks) return { status: 401, body: { error: "Invalid API key" } };
      return plainVcr(call);
    };
    vcrState.sale = (call) => (call.key === "sandbox-key-401" && !keyWorks ? { status: 401, body: { error: "Invalid API key" } } : issuedSale());
    await site.till(deniedEnv, "test");
    keyWorks = false;
    await get(`/api/order/${denied.id}`, deniedEnv);
    await settled();
    const deniedRow = row(denied.id);
    const posts = () => bank.state.sold.filter((call) => call.path === "sales" && call.key === "sandbox-key-401").length;
    const postsBefore = posts();
    raw.prepare("UPDATE orders SET receipt_checked = 0 WHERE id = ?1").run(denied.id);
    await get(`/api/order/${denied.id}`, deniedEnv);
    await settled();
    checks.check("чек: 401 — «заново», касса спрашивается снова, и с неработающим ключом отправок больше нет",
      deniedRow.receipt === "resubmit" && deniedRow.receipt_tries === 1 && posts() === postsBefore && row(denied.id).receipt_tries === 1,
      `${JSON.stringify(deniedRow)} ${posts()} ${postsBefore}`);
    keyWorks = true;
    raw.prepare("UPDATE orders SET receipt_checked = ?2 WHERE id = ?1").run(denied.id, Date.now() - 30_000);
    await get(`/api/order/${denied.id}`, deniedEnv);
    await settled();
    const tooSoon = row(denied.id).receipt;
    raw.prepare("UPDATE orders SET receipt_checked = ?2 WHERE id = ?1").run(denied.id, Date.now() - 61_000);
    await get(`/api/order/${denied.id}`, deniedEnv);
    await settled();
    checks.check("чек: «заново» — не чаще раза в минуту; ключ снова работает — чек",
      tooSoon === "resubmit" && row(denied.id).receipt === "issued" && row(denied.id).receipt_tries === 2, `${tooSoon} ${JSON.stringify(row(denied.id))}`);
    bank.state.vcr = plainVcr;
    vcrState.sale = issuedSale;
    // Ответ VCR больше предела — не ответ: читается не дальше предела.
    vcrState.sale = () => ({ text: JSON.stringify({ saleId: 1, receiptUrl: "https://vcr.am/r/1/x", pad: "x".repeat(300_000) }), status: 200 });
    const huge = keyed("5".repeat(32));
    await get(`/api/order/${huge.id}`, vcrEnv);
    await settled();
    checks.check("чек: ответ VCR больше 256 КБ — ответа нет, заказ ждёт", row(huge.id).receipt === "sending", JSON.stringify(row(huge.id)));
    vcrState.sale = issuedSale;

    // Сверка по расписанию выписывает чеки и тем, кто страницу не открыл, —
    // и укладывается в 50 подзапросов Workers Free вместе с заказами.
    raw.exec("DELETE FROM orders");
    vcrState.sale = issuedSale;
    for (let i = 0; i < 20; i++) put(`7${i.toString(16).padStart(31, "0")}`, { bank_id: crypto.randomUUID() });
    for (let i = 0; i < 5; i++) {
      put(`8${i.toString(16).padStart(31, "0")}`, { state: "paid", bank_id: crypto.randomUUID() });
      raw.prepare("UPDATE orders SET paid = ?2 WHERE id = ?1").run(`8${i.toString(16).padStart(31, "0")}`, T - 60_000 * (i + 1));
    }
    bank.state.status = () => ({ errorCode: "7", errorMessage: "System error" });
    bank.state.asked.length = 0;
    bank.state.sold.length = 0;
    let budget = 0;
    const plainDb = db.prepare;
    db.prepare = (sql) => { budget += 1; return plainDb(sql); };
    const cron = await site.reconcile({ ...env, VCR_KEY: "sandbox-key-2" }, T);
    db.prepare = plainDb;
    checks.check("сверка: чеки оплаченных — не больше трёх за раз, давно оплаченные первыми",
      cron.receipts === 3 && rows().filter((o) => o.receipt === "issued").map((o) => o.id.at(-1)).sort().join() === "2,3,4",
      `${JSON.stringify(cron)} ${rows().filter((o) => o.receipt === "issued").map((o) => o.id).join()}`);
    checks.check("сверка: с чеками и новой кассой — не больше 50 подзапросов",
      budget + bank.state.asked.length + bank.state.sold.length <= 50,
      `${budget} к базе, ${bank.state.asked.length} к шлюзу, ${bank.state.sold.length} к VCR`);
    // Заказ, которому чека здесь не выписать (сумма не сходится с позицией),
    // уходит в конец очереди сверки и не держит чеки остальных.
    raw.exec("DELETE FROM orders");
    for (let i = 0; i < 3; i++) {
      const id = `9${i.toString(16).padStart(31, "0")}`;
      put(id, { state: "paid", bank_id: crypto.randomUUID(), amount: 1 });
      raw.prepare("UPDATE orders SET paid = ?2 WHERE id = ?1").run(id, T - 3_600_000 - i);
    }
    put("a".repeat(32), { state: "paid", bank_id: crypto.randomUUID() });
    raw.prepare("UPDATE orders SET paid = ?2 WHERE id = ?1").run("a".repeat(32), T - 60_000);
    const quietErr = console.error;
    console.error = () => {};
    await site.reconcile({ ...env, VCR_KEY: "sandbox-key-2" }, T);
    await site.reconcile({ ...env, VCR_KEY: "sandbox-key-2" }, T + 1000);
    console.error = quietErr;
    checks.check("сверка: три заказа без чека здесь не держат очередь — следующая сверка выписывает чек четвёртому",
      row("a".repeat(32)).receipt === "issued", JSON.stringify(row("a".repeat(32))));
    }
  } finally {
    globalThis.fetch = native;
    raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// --- Учётная запись покупателя (задача 179, сессия 1) ---
//
// Та же функция сайта и та же схема базы, но своя база: заказы выше её не
// касаются. Хэш — настоящий scrypt Node с параметрами функции (~0,2 с на
// пароль): ослаблять его ради скорости проверки значило бы проверять не то,
// что уходит на сайт. Письма — в список `OUTBOX` (заглушка функции), наружу
// не уходит ничего.

/// Токен из ссылки письма: `…#confirm=<токен>` или `…#reset=<токен>`.
function linkToken(letter, kind) {
  const match = new RegExp(`#${kind}=([A-Za-z0-9_-]{43})$`).exec(letter?.link ?? "");
  return match?.[1] ?? null;
}

/// Токен сессии из `Set-Cookie` ответа — или `null`.
function sessionOf(response) {
  const cookie = response.headers.get("Set-Cookie") ?? "";
  return /^__Host-kv_session=([A-Za-z0-9_-]{43});/.exec(cookie)?.[1] ?? null;
}

/// Сервер учётной записи для собранных страниц (`tools/browser/account.mjs`):
/// функция сайта `workerFile` на базе в памяти, со шлюзом-подменой и письмами
/// в списке. `visitor()` — новый посетитель: функция «запрос страницы → ответ
/// сайта» со своей сессией; cookie держит эта сторона, как держал бы браузер:
/// протокол DevTools, которым подменяются ответы, её не хранит. `close()`
/// возвращает `fetch` и убирает копию функции.
export async function accountSite(workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-account-site-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const worker = site.default;
  const { raw, d1: db } = await database();
  const bank = gateway();
  bank.state.register = () => ({ errorCode: 0, orderId: crypto.randomUUID(), formUrl: "https://epg.example/pay" });
  const outbox = [];
  const env = {
    ORDERS: db, EPG_URL: EPG, EPG_USER: "test-user", EPG_PASSWORD: "не-настоящий-пароль", ACCOUNTS: "test", OUTBOX: outbox,
    VCR_KEY: "sandbox-key-site",
  };
  // Оплаченные через шлюз-подмену заказы: касса-подмена выписывает им чек.
  const paidOrders = new Set();
  bank.state.status = (params) => {
    const order = raw.prepare("SELECT * FROM orders WHERE bank_id = ?1").get(params.orderId ?? "");
    return order && paidOrders.has(order.id) ? status(order, 2) : undefined;
  };
  // Чеки заказов `refused` налоговая отвергает (задача 180).
  const refused = new Set();
  const register = desk();
  bank.state.vcr = (call) => {
    const order = call.method === "POST" ? raw.prepare("SELECT id FROM orders WHERE receipt_key = ?1").get(call.body?.comment ?? "") : undefined;
    return order !== undefined && refused.has(order.id)
      ? { status: 409, body: { error: "SRC 31: buyer TIN not found", pending: { type: "sale", id: 6100, mayResubmit: false } } } : register(call);
  };
  const native = globalThis.fetch;
  globalThis.fetch = (url, init) => {
    if (String(url).startsWith(MAIL)) throw new Error("проверка послала бы настоящее письмо");
    return [EPG, VCR].some((own) => String(url).startsWith(own)) ? bank.fetch(url, init) : native(url, init);
  };
  // Работа после ответа — у всех посетителей общая, а ждут её они порознь:
  // забери один из списка работу другого, тот счёл бы свою сделанной и читал
  // бы письмо до отправки (CI 0.0.303, 2026-12-22: языки идут разом). Поэтому
  // работа уходит из списка, только когда закончилась, и ждут всю.
  const after = new Set();
  const ctx = {
    waitUntil: (promise) => {
      after.add(promise);
      promise.finally(() => after.delete(promise));
    },
  };
  const settled = async () => { while (after.size > 0) await Promise.all(after); };
  const visitor = () => {
    let session = null;
    return async (request) => {
      const headers = new Headers(request.headers);
      if (session !== null) headers.set("Cookie", `__Host-kv_session=${session}`);
      const response = await worker.fetch(new Request(request, { headers }), env, ctx);
      if (response.headers.has("Set-Cookie")) session = sessionOf(response);
      return response;
    };
  };
  const other = "other-account";
  raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
    VALUES (?1, 'other@example.com', 'AA==', 'AA==', 'scrypt:16384:8:5:32', 'hy', '2026-11-22', ?2, ?2)`).run(other, Date.now());
  let made = 0;
  return {
    visitor,
    letter: async (kind, to) => {
      await settled();
      return outbox.filter((one) => one.kind === kind && one.to === to).at(-1)?.link ?? null;
    },
    confirmed: async (email) => {
      await settled();
      return (raw.prepare("SELECT confirmed FROM accounts WHERE email = ?1").get(email)?.confirmed ?? null) !== null;
    },
    order: async ({ plan, seats, tin, buyer = tin, paid, email }, { key, receipt }) => {
      // Прежние заказы — на два часа в прошлое: предел частоты считает
      // последние минуты, а проверке он не нужен.
      raw.exec("UPDATE orders SET created = created - 7200000");
      const response = await worker.fetch(new Request(`${ORIGIN}/api/order`, {
        method: "POST",
        body: JSON.stringify({ tin, buyer_tin: buyer, plan, lang: "ru", terms: TERMS, ...(seats === null ? {} : { seats }) }),
        headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json" },
      }), env, ctx);
      const { order } = await response.json();
      const now = Date.now();
      made += 1;
      raw.prepare("UPDATE orders SET created = ?2 WHERE id = ?1").run(order, now + made);
      if (paid) {
        raw.prepare(`UPDATE orders SET state = 'paid', paid = ?2, checked = ?2, license = ?3, key_by = 'test', key_issued = '2026-12-22',
          key_until = '2027-12-21', receipt = 'issued', receipt_url = ?4 WHERE id = ?1`).run(order, now, key, receipt);
      }
      if (email !== undefined) raw.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, ?2, ?3)").run(order, other, now);
      return order;
    },
    /// Покупатель заплатил на странице банка: шлюз ответит «оплачен».
    pay: async (id) => { paidOrders.add(id); },
    /// Покупатель продажи, что ушла в кассу за заказ `id`, — или `null`: ещё не
    /// ушла. По ключу повтора: он в заказе и в комментарии продажи.
    buyer: async (id) => {
      await settled();
      const { receipt_key: key } = raw.prepare("SELECT receipt_key FROM orders WHERE id = ?1").get(id);
      return bank.state.sold.find((call) => call.path === "sales" && call.body.comment === key)?.body.buyer ?? null;
    },
    /// Касса отвергает чек заказа `id`.
    refuse: (id) => { refused.add(id); },
    /// Письма продавцу о заказе `id` — после часа сверок по расписанию.
    told: async (id) => {
      await settled();
      const now = Date.now();
      for (let i = 0; i <= 12; i += 1) await site.reconcile(env, now + i * 5 * 60_000);
      return outbox.filter((one) => one.words?.subject.includes(id.slice(0, 8))).map((one) => one.words);
    },
    /// Продавец исправил причину и отправил чек заново — запросом инструкции.
    resend: async (id) => {
      refused.delete(id);
      raw.exec(manual("Чек заново на другой ՀՎՀՀ").replaceAll("01234567", id.slice(0, 8)).replace("ՀՎՀՀ' AS", `${FIRM}' AS`));
      await site.reconcile(env, Date.now());
    },
    /// Сессии учётной записи кончились — как по сроку или смене пароля
    /// на другом устройстве. И предел попыток — заново: полный путь на трёх
    /// языках разом входит чаще, чем он пускает, а сам он проверен ниже.
    expire: async (email) => {
      await settled();
      raw.prepare("DELETE FROM sessions WHERE account = (SELECT id FROM accounts WHERE email = ?1)").run(email);
      raw.exec("DELETE FROM attempts");
    },
    /// Писем «подтвердите почту» за сутки больше нет, а `email` — подтверждённая
    /// учётная запись: письмо сброса ей уходит и тогда.
    full: async (email) => {
      await settled();
      const now = Date.now();
      raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
        VALUES (?1, ?2, 'AA==', 'AA==', 'scrypt:16384:8:5:32', 'hy', '2026-11-22', ?3, ?3)`).run(crypto.randomUUID().replaceAll("-", ""), email, now);
      const ask = raw.prepare("INSERT INTO attempts (kind, at) VALUES ('register', ?1)");
      for (let i = 0; i < 200; i += 1) ask.run(now - 3600_000);
    },
    /// И снова есть, а этой учётной записи больше нет.
    reopen: async (email) => {
      await settled();
      raw.prepare("DELETE FROM accounts WHERE email = ?1").run(email);
      raw.exec("DELETE FROM attempts");
    },
    close: async () => {
      await settled();
      globalThis.fetch = native;
      raw.close();
      fs.rmSync(work, { recursive: true, force: true });
    },
  };
}

/// На кого чек (задача 90, решение человека 2026-12-21): ՀՎՀՀ покупателя-ИП
/// или организации обязан быть в чеке (решение 1976-Ն, приложение 7, п. 2(3)),
/// а частному лицу ՀՎՀՀ не приписывают. Полный путь — заказ, оплата шлюзом,
/// продажа в кассе, страница заказа и «Мои покупки», — и все говорят одно.
export async function receipts(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-receipts-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const worker = site.default;
  // Заполненная база: заказы — до миграции `buyer_tin`, учётная запись есть.
  const added = migrations().findIndex((name) => name.startsWith("0005_"));
  const { raw, d1: db } = await database(migrations().slice(0, added));
  const bank = gateway();
  bank.state.register = () => ({ errorCode: 0, orderId: crypto.randomUUID(), formUrl: "https://epg.example/pay" });
  bank.state.status = (params) => {
    const order = raw.prepare("SELECT * FROM orders WHERE bank_id = ?1").get(params.orderId ?? "");
    return order ? status(order, 2) : undefined;
  };
  bank.state.vcr = desk();
  const env = {
    ORDERS: db, EPG_URL: EPG, EPG_USER: "test-user", EPG_PASSWORD: "не-настоящий-пароль", ACCOUNTS: "test", OUTBOX: [],
    VCR_KEY: "sandbox-key-receipts",
  };
  const native = globalThis.fetch;
  globalThis.fetch = bank.fetch;
  const after = [];
  const ctx = { waitUntil: (promise) => after.push(promise) };
  const settled = async () => { while (after.length > 0) await after.shift(); };
  const token = "s".repeat(43);
  const headers = { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json", Cookie: `__Host-kv_session=${token}` };
  const get = async (address) => (await worker.fetch(new Request(`${ORIGIN}${address}`, { headers }), env, ctx)).json();
  const row = (id) => raw.prepare("SELECT * FROM orders WHERE id = ?1").get(id);
  const sold = (id) => bank.state.sold.find((call) => call.path === "sales" && call.body.comment === row(id).receipt_key)?.body;
  const same = (left, right) => JSON.stringify(left) === JSON.stringify(right);
  try {
    const now = Date.now();
    raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
      VALUES ('buyer', 'buyer@example.com', 'AA==', 'AA==', 'scrypt:16384:8:5:32', 'hy', '2026-11-22', ?1, ?1)`).run(now);
    raw.prepare("INSERT INTO sessions (id, account, created, until) VALUES (?1, 'buyer', ?2, ?3)")
      .run(createHash("sha256").update(token).digest("hex"), now, now + 3600_000);
    // Прежние заказы: чек одного уже выписан, другого — отправлен без ответа,
    // третьего — ещё не начат, четвёртый не оплачен.
    const old = [["a", "paid", "issued"], ["b", "paid", "sending"], ["c", "paid", "none"], ["d", "registered", "none"]];
    for (const [letter, state, receipt] of old) {
      const id = letter.repeat(32);
      raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, state, bank_id, checked, paid, receipt,
          receipt_key, receipt_sent, receipt_first, receipt_tries, receipt_url)
        VALUES (?1, ?2, ?2, ?3, 'standard', NULL, 2400000, 'ru', ?4, 'epg.example', ?5, ?6, ?2, ?7, ?8, ?9, ?10, ?10, 1, ?11)`)
        .run(id, now - 7200_000, TIN, TERMS, state, crypto.randomUUID(), state === "paid" ? now - 60_000 : null, receipt,
          receipt === "sending" ? "key-before" : null, receipt === "none" ? null : now - 60_000,
          receipt === "issued" ? "https://vcr.am/r/1/s" : null);
      raw.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, 'buyer', ?2)").run(id, now);
    }
    const before = raw.prepare("SELECT * FROM orders ORDER BY id").all();
    migrate(raw, migrations().slice(added));
    const migrated = raw.prepare("SELECT * FROM orders ORDER BY id").all();
    checks.check("миграция ՀՎՀՀ чека: на заполненной базе — один новый столбец, пустой, а прежние записи и их связи те же",
      added === 4 && before.length === 4
        && same(migrated.map(({ buyer_tin: buyer, ...rest }) => [buyer, rest]), before.map((one) => [null, one]))
        && Object.keys(migrated[0]).length === Object.keys(before[0]).length + 1
        && raw.prepare("SELECT count(*) AS n FROM account_orders").get().n === 4, JSON.stringify(migrated[0]));
    // «sending» тем же ключом повтора — и то же тело: чек прежнего заказа, где
    // о покупателе не спрашивали, — на ՀՎՀՀ ключа.
    const ages = [];
    for (const letter of ["a", "b", "c", "d"]) {
      const id = letter.repeat(32);
      const page = await get(`/api/order/${id}`);
      await settled();
      const buyer = sold(id)?.buyer ?? null;
      if (page.buyer_tin !== TIN || (letter !== "a" && !same(buyer, { type: "business_entity", tin: TIN }))) {
        ages.push(`${letter}: страница ${page.buyer_tin}, чек ${JSON.stringify(buyer)}`);
      }
    }
    checks.check("заказ до миграции: чек — на ՀՎՀՀ ключа, как прежде, и страница называет его, а не «физлицо»",
      ages.length === 0 && row("b".repeat(32)).receipt_key === "key-before", ages.join("; "));

    // Три покупки: чек на ՀՎՀՀ ключа, на другой ՀՎՀՀ и частному лицу.
    const cases = [
      ["ՀՎՀՀ ключа", { buyer_tin: TIN }, TIN, { type: "business_entity", tin: TIN }],
      ["другой ՀՎՀՀ", { buyer_tin: FIRM }, FIRM, { type: "business_entity", tin: FIRM }],
      ["частное лицо", { buyer_tin: null }, null, { type: "individual" }],
      ["«Pro», другой ՀՎՀՀ", { buyer_tin: FIRM, plan: "pro", seats: 12 }, FIRM, { type: "business_entity", tin: FIRM }],
    ];
    const wrong = [];
    for (const [name, fields, tin, buyer] of cases) {
      raw.exec("UPDATE orders SET created = created - 7200000");
      const response = await worker.fetch(new Request(`${ORIGIN}/api/order`, {
        method: "POST", headers, body: JSON.stringify({ tin: TIN, plan: "standard", lang: "ru", terms: TERMS, ...fields }),
      }), env, ctx);
      const { order: id } = await response.json();
      const first = await get(`/api/order/${id}`);
      await settled();
      const page = await get(`/api/order/${id}`);
      const mine = (await get("/api/account/orders")).orders.find((one) => one.id === id);
      const sale = sold(id);
      const ok = response.status === 200 && first.state === "paid" && site.parseKey(first.key)?.tin === TIN
        && [first, page, mine].every((one) => one?.buyer_tin === tin && one.tin === TIN)
        && same(sale?.buyer, buyer) && sale.items[0].offer.externalId === `kvartik-${fields.plan ?? "standard"}-v1`
        && typeof page.receipt?.url === "string" && row(id).buyer_tin === (tin ?? "individual");
      if (!ok) wrong.push(`${name}: ${response.status}, страница ${JSON.stringify(page)}, покупки ${JSON.stringify(mine)}, чек ${JSON.stringify(sale?.buyer)}, база ${row(id).buyer_tin}`);
    }
    checks.check("на кого чек: ՀՎՀՀ ключа, другой ՀՎՀՀ и частное лицо — продажа в кассе, страница заказа и «Мои покупки» говорят одно, а ключ — на ՀՎՀՀ ключа",
      wrong.length === 0 && cases.length === 4, wrong.join("; "));
    checks.check("на кого чек: позиция чека — прежней версии, покупателя в настройке позиции нет",
      site.RECEIPT.version === 1 && site.RECEIPT.code === "58.29" && !("buyerTin" in site.RECEIPT), JSON.stringify(site.RECEIPT));

    // Предел — по ՀՎՀՀ ключа: бухгалтер платит за шестерых подряд, а шестой
    // заказ на один ключ не спасут шесть разных ՀՎՀՀ чека.
    raw.exec("DELETE FROM orders");
    const order = async (tin, buyer) => (await worker.fetch(new Request(`${ORIGIN}/api/order`, {
      method: "POST", headers, body: JSON.stringify({ tin, buyer_tin: buyer, plan: "standard", lang: "ru", terms: TERMS }),
    }), env, ctx)).status;
    const clients = [];
    for (let i = 1; i <= 6; i++) clients.push(await order(`0000002${i}`, FIRM));
    const oneKey = [];
    for (let i = 1; i <= 6; i++) oneKey.push(await order(TIN, `0000003${i}`));
    checks.check("предел частоты — по ՀՎՀՀ ключа, а не чека: шесть клиентов одного плательщика — можно, шестой заказ на один ключ — 429",
      clients.join() === "200,200,200,200,200,200" && oneKey.join() === "200,200,200,200,200,429", `${clients.join()} ${oneKey.join()}`);
  } finally {
    globalThis.fetch = native;
    raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

export async function accounts(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-accounts-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const worker = site.default;
  const { raw, d1: db } = await database();
  const bank = gateway();
  const outbox = [];
  const env = {
    ORDERS: db, EPG_URL: EPG, EPG_USER: "test-user", EPG_PASSWORD: "не-настоящий-пароль", ACCOUNTS: "test", OUTBOX: outbox,
  };
  const native = globalThis.fetch;
  globalThis.fetch = bank.fetch;
  const after = [];
  const ctx = { waitUntil: (promise) => after.push(promise) };
  const settled = async () => { while (after.length > 0) await after.shift(); };
  const PRIVACY = (() => {
    const text = fs.readFileSync(path.join(REPO, "docs/legal/privacy.ru.md"), "utf8");
    const [, day, month, year] = /^\*\*Редакция от (\d\d)\.(\d\d)\.(\d{4})\.\*\*$/m.exec(text) ?? [];
    return `${year}-${month}-${day}`;
  })();
  /// Запрос к адресу учётной записи со своей страницы; `cookie` — токен сессии.
  const call = (name, { method = "POST", body = {}, cookie = null, headers = {}, to = env, origin = ORIGIN } = {}) => {
    const init = {
      method,
      headers: {
        "Sec-Fetch-Site": "same-origin", Origin: origin, "Content-Type": "application/json",
        ...(cookie === null ? {} : { Cookie: `theme=dark; __Host-kv_session=${cookie}` }), ...headers,
      },
    };
    if (method !== "GET" && method !== "HEAD") init.body = typeof body === "string" ? body : JSON.stringify(body);
    return worker.fetch(new Request(`${origin}/api/account/${name}`, init), to, ctx);
  };
  const json = async (response) => ({ status: response.status, body: await response.text(), cookie: response.headers.get("Set-Cookie") });
  const one = (sql, ...args) => raw.prepare(sql).get(...args);
  const all = (sql, ...args) => raw.prepare(sql).all(...args);
  const count = (table) => one(`SELECT count(*) AS n FROM ${table}`).n;
  const tables = ["accounts", "sessions", "tokens", "letters", "attempts", "failures", "account_orders"];
  const empty = () => tables.every((table) => count(table) === 0);
  const letters = (kind, to) => outbox.filter((letter) => letter.kind === kind && (to === undefined || letter.to === to));
  /// Письма учётной записи — на минуту в прошлое: следующее можно сразу.
  const olderLetters = () => raw.exec("UPDATE letters SET at = at - 61000");
  const strong = "верный-пароль-1";
  const register = async (email, password = strong, lang = "ru") => {
    const answer = await json(await call("register", { body: { email, password, lang, privacy: PRIVACY } }));
    await settled();
    return answer;
  };
  const signIn = async (email, password = strong) => {
    const response = await call("login", { body: { email, password } });
    return { status: response.status, body: await response.text(), token: sessionOf(response), cookie: response.headers.get("Set-Cookie") };
  };
  /// Почта подтверждена ссылкой последнего письма «confirm».
  const confirmed = async (email) => {
    const token = linkToken(letters("confirm", email).at(-1), "confirm");
    return (await call("confirm", { body: { token } })).status === 200;
  };
  try {
    checks.check("учётная запись: редакция политики из docs/legal/privacy.ru.md прочитана", /^\d{4}-\d\d-\d\d$/.test(PRIVACY), PRIVACY);
    // Сколько стоит один хэш на этой машине: время ответов сравнивается с ним.
    // Лучший из трёх: первый на занятой машине бывал вдвое дольше следующих,
    // и сравнение краснело без причины (2026-12-22).
    let hashMs = Infinity;
    for (let i = 0; i < 3; i++) {
      const hashStart = performance.now();
      await site.hashed(strong);
      hashMs = Math.min(hashMs, performance.now() - hashStart);
    }
    checks.check("учётная запись: хэш пароля — scrypt N=2^14, r=8, p=5, соль 16 байт — заметная работа",
      hashMs > 20, `${hashMs.toFixed(0)} мс`);

    // Выключатель: без настройки `ACCOUNTS` = `on` — и на kvartik.com до
    // запуска — адреса учётной записи отвечают, как адрес, которого нет,
    // cookie не ставят, в базу не пишут и писем не шлют. Заказы — как прежде.
    const missing = await json(await worker.fetch(new Request(`${ORIGIN}/api/kvartik-no-such`), env, ctx));
    const names = ["register", "confirm", "confirm/again", "login", "logout", "me", "orders", "password", "reset",
      "reset/confirm", "delete", "attach", "constructor", "", "me/x"];
    const closedEnvs = [
      ["без настройки", { ...env, ACCOUNTS: undefined }],
      ["off", { ...env, ACCOUNTS: "off" }],
      ["true", { ...env, ACCOUNTS: "true" }],
      ["ON", { ...env, ACCOUNTS: "ON" }],
      // `on` — только на своём домене: у выкладки всем на `<хэш>.kvartik.pages.dev`
      // та же боевая база, а правил зоны нет.
      ["on на адресе выкладки", { ...env, ACCOUNTS: "on" }],
      ["без базы", { ...env, ORDERS: undefined }],
    ];
    const shown = [];
    for (const [label, closed] of closedEnvs) {
      for (const name of names) {
        for (const method of ["GET", "POST"]) {
          const got = await json(await call(name, { method, to: closed, cookie: "a".repeat(43), body: { email: "x@example.com", password: strong, lang: "ru", privacy: PRIVACY } }));
          if (got.status !== 404 || got.body !== missing.body || got.cookie !== null) shown.push(`${label} ${method} ${name}: ${got.status} ${got.body} ${got.cookie}`);
        }
      }
    }
    const onSite = await json(await worker.fetch(new Request("https://kvartik.com/api/account/me", {
      headers: { "Sec-Fetch-Site": "same-origin", Origin: "https://kvartik.com" },
    }), { ...env, ACCOUNTS: undefined }, ctx));
    const ownSite = await json(await worker.fetch(new Request("https://kvartik.com/api/account/me", {
      headers: { "Sec-Fetch-Site": "same-origin", Origin: "https://kvartik.com" },
    }), { ...env, ACCOUNTS: "on" }, ctx));
    const hashSite = await json(await worker.fetch(new Request("https://3f2a.kvartik.pages.dev/api/account/me", {
      headers: { "Sec-Fetch-Site": "same-origin", Origin: "https://3f2a.kvartik.pages.dev" },
    }), { ...env, ACCOUNTS: "on" }, ctx));
    checks.check("учётная запись: «on» — только на kvartik.com: там она отвечает, а на адресе выкладки <хэш>.kvartik.pages.dev — как адрес, которого нет",
      ownSite.status === 401 && ownSite.body === `{"error":"signed out"}` && hashSite.status === 404 && hashSite.body === missing.body,
      `${ownSite.status} ${ownSite.body} | ${hashSite.status} ${hashSite.body}`);
    await settled();
    checks.check("учётная запись: выключена — все её адреса отвечают, как адрес, которого нет (404, то же тело, без cookie)",
      shown.length === 0 && missing.status === 404 && onSite.status === 404 && onSite.body === missing.body,
      `${shown.slice(0, 5).join("; ")} | ${missing.status} ${missing.body} | kvartik.com ${onSite.status} ${onSite.body}`);
    checks.check("учётная запись: выключена — ни строки в базе и ни письма", empty() && outbox.length === 0,
      `${tables.map((table) => `${table} ${count(table)}`).join(", ")}; писем ${outbox.length}`);
    checks.check("учётная запись: /api/account без пути — 404 и у открытой",
      (await worker.fetch(new Request(`${ORIGIN}/api/account`), env, ctx)).status === 404
        && (await call("constructor", { method: "GET" })).status === 404 && (await call("", { method: "GET" })).status === 404);

    // Регистрация.
    const firstEmail = "  Buyer.One@Example.COM ";
    const before = after.length;
    const registered = await json(await call("register", { body: { email: firstEmail, password: strong, lang: "ru", privacy: PRIVACY } }));
    const pendingAtAnswer = after.length > before && count("accounts") === 0;
    await settled();
    const account = one("SELECT * FROM accounts");
    checks.check("учётная запись: регистрация — «письмо отправлено», а хэш, запись и письмо — после ответа",
      registered.status === 200 && registered.body === `{"sent":true}` && pendingAtAnswer && registered.cookie === null,
      `${registered.status} ${registered.body} ${pendingAtAnswer}`);
    checks.check("учётная запись: почта — без пробелов, нижним регистром; хэш — не пароль, соль 16 байт, параметры в записи",
      account?.email === "buyer.one@example.com" && account.hash !== strong && !account.hash.includes(strong)
        && Buffer.from(account.salt, "base64").length === 16 && Buffer.from(account.hash, "base64").length === 32
        && account.params === "scrypt:16384:8:5:32" && account.lang === "ru" && account.privacy === PRIVACY
        && account.confirmed === null && account.seen === null, JSON.stringify(account));
    const columns = all("SELECT name FROM pragma_table_info('accounts')").map((c) => c.name).join();
    checks.check("учётная запись: в базе — только утверждённые столбцы, ни IP, ни User-Agent",
      columns === "id,email,hash,salt,params,lang,privacy,created,confirmed,seen,warned,warn_tried", columns);
    const confirmLetter = letters("confirm").at(-1);
    const confirmToken = linkToken(confirmLetter, "confirm");
    const storedToken = one("SELECT * FROM tokens WHERE kind = 'confirm'");
    checks.check("учётная запись: письмо подтверждения — на почту, со ссылкой на страницу своего языка, токен — во фрагменте",
      outbox.length === 1 && confirmLetter.to === "buyer.one@example.com" && confirmLetter.lang === "ru"
        && confirmLetter.link.startsWith(`${ORIGIN}/ru/account/#confirm=`) && confirmToken !== null, JSON.stringify(outbox));
    checks.check("учётная запись: в базе — SHA-256 токена ссылки, а не он сам; ссылка — на сутки",
      storedToken?.id === createHash("sha256").update(confirmToken).digest("hex") && storedToken.id !== confirmToken
        && storedToken.until - storedToken.created === 24 * 3600_000, JSON.stringify(storedToken));

    // Занятая, но не подтверждённая почта — тот же ответ, без второй записи,
    // и снова ссылка подтверждения: её обещает страница, а без неё не войти
    // (ревью 0.0.303). Пароль — первый: его не подменит и чужая регистрация.
    // Предел писем — общий с «подтвердите снова».
    olderLetters();
    const unconfirmedAgain = await register("buyer.one@example.com", "другой-пароль-2", "en");
    await register("buyer.one@example.com", "другой-пароль-2", "en");
    const anew = letters("confirm").at(-1);
    checks.check("учётная запись: регистрация занятой, но не подтверждённой почтой — тот же ответ, пароль прежний, снова ссылка подтверждения, не чаще раза в минуту",
      unconfirmedAgain.status === registered.status && unconfirmedAgain.body === registered.body && count("accounts") === 1
        && one("SELECT hash FROM accounts").hash === account.hash && letters("already").length === 0 && letters("confirm").length === 2
        && anew.link.startsWith(`${ORIGIN}/en/account/#confirm=`) && linkToken(anew, "confirm") !== confirmToken
        && one("SELECT count(*) AS n FROM tokens WHERE id = ?1 AND kind = 'confirm'", createHash("sha256").update(linkToken(anew, "confirm")).digest("hex")).n === 1,
      `${unconfirmedAgain.status} ${unconfirmedAgain.body}; «already» ${letters("already").length}, «confirm» ${letters("confirm").length}`);
    // Дальше — как после первой регистрации: лишние ссылка и письмо убраны.
    raw.prepare("DELETE FROM tokens WHERE id != ?1").run(storedToken.id);
    raw.exec("DELETE FROM letters WHERE rowid NOT IN (SELECT min(rowid) FROM letters)");
    outbox.length = 1;

    // Занятая и подтверждённая — тот же ответ, без второй записи, письмо «уже
    // есть».
    raw.prepare("UPDATE accounts SET confirmed = ?1").run(Date.now());
    const again = await register("buyer.one@example.com", "другой-пароль-2", "en");
    checks.check("учётная запись: регистрация занятой почтой — тот же ответ, учётная запись прежняя, письмо «у вас уже есть»",
      again.status === registered.status && again.body === registered.body && count("accounts") === 1
        && one("SELECT hash FROM accounts").hash === account.hash && letters("already").length === 1,
      `${again.status} ${again.body}; писем «already» ${letters("already").length}`);
    await register("buyer.one@example.com", "другой-пароль-2", "en");
    const alreadyInMinute = letters("already").length;
    olderLetters();
    await register("buyer.one@example.com", "другой-пароль-2", "en");
    checks.check("учётная запись: письмо «у вас уже есть» — на языке страницы и не чаще раза в минуту",
      alreadyInMinute === 1 && letters("already").length === 2 && letters("already")[0].lang === "en"
        && letters("already")[0].link === `${ORIGIN}/en/account/`, `${alreadyInMinute} ${JSON.stringify(letters("already"))}`);
    raw.exec("UPDATE accounts SET confirmed = NULL");

    // Отказы регистрации — до базы.
    const attemptsBefore = count("attempts");
    const body = (extra) => ({ email: "new@example.com", password: strong, lang: "hy", privacy: PRIVACY, ...extra });
    const registerRefusals = [
      ["9 знаков", { body: body({ password: "123456789" }) }, 400, "password"],
      ["пароль длиннее 256 байт", { body: body({ password: "ա".repeat(129) }) }, 400, "password"],
      ["не строка", { body: body({ password: 1234567890 }) }, 400, "password"],
      ["не почта", { body: body({ email: "buyer.example.com" }) }, 400, "email"],
      ["почта длиннее 254", { body: body({ email: `${"a".repeat(250)}@example.com` }) }, 400, "email"],
      ["почта с переводом строки", { body: body({ email: "a@b.c\nBcc: x@y.z" }) }, 400, "email"],
      ["почта с именем впереди", { body: body({ email: "слово<victim@example.com>" }) }, 400, "email"],
      ["две почты через запятую", { body: body({ email: "a,victim@example.com" }) }, 400, "email"],
      ["язык", { body: body({ lang: "am" }) }, 400, "lang"],
      ["прежняя редакция политики", { body: body({ privacy: "2026-11-21" }) }, 409, "privacy"],
      ["утёкший пароль (4)", { body: body(), headers: { "Exposed-Credential-Check": "4" } }, 400, "leaked"],
      ["утёкшая пара (1)", { body: body(), headers: { "Exposed-Credential-Check": "1" } }, 400, "leaked"],
      ["чужая страница", { body: body(), headers: { "Sec-Fetch-Site": "cross-site" } }, 403, "cross-site"],
      ["поддомен", { body: body(), headers: { "Sec-Fetch-Site": "same-site", Origin: "https://ai.kvartik.example" } }, 403, "cross-site"],
      ["GET", { method: "GET" }, 405, "method"],
      ["не JSON", { body: "email=a@b.c" }, 400, "json"],
      ["массив", { body: "[]" }, 400, "json"],
      ["большое тело", { body: body({ pad: "x".repeat(3000) }) }, 413, "too large"],
    ];
    const wrongRegister = [];
    for (const [label, options, code, error] of registerRefusals) {
      const got = await json(await call("register", options));
      if (got.status !== code || JSON.parse(got.body).error !== error) wrongRegister.push(`${label}: ${got.status} ${got.body}`);
    }
    await settled();
    checks.check("учётная запись: регистрация — отказы словом, до предела и базы", wrongRegister.length === 0
      && count("attempts") === attemptsBefore && count("accounts") === 1, wrongRegister.join("; "));
    const exactly10 = await register("ten@example.com", "1234567890", "hy");
    const onlyName = await json(await call("register", {
      body: { email: "name-leak@example.com", password: strong, lang: "hy", privacy: PRIVACY }, headers: { "Exposed-Credential-Check": "2" },
    }));
    await settled();
    checks.check("учётная запись: пароль ровно из 10 знаков принимается; утёкшая только почта (2) — не отказ",
      exactly10.status === 200 && onlyName.status === 200 && one("SELECT 1 AS y FROM accounts WHERE email = 'ten@example.com'")?.y === 1,
      `${exactly10.status} ${onlyName.status}`);
    raw.exec("DELETE FROM accounts WHERE email IN ('ten@example.com', 'name-leak@example.com')");

    // Вход до подтверждения почты — неотличим от неверного пароля (решение
    // человека 2026-12-22): тот же код, слово и заголовки, те же вопросы
    // к базе в том же порядке, тот же хэш, тот же счёт неудач.
    const failuresOf = (email) => one("SELECT count, until FROM failures WHERE who = ?1", createHash("sha256").update(email).digest("hex"));
    const plainPrepare = db.prepare;
    const watched = async (email, password) => {
      const times = [];
      let seen = null;
      for (let i = 0; i < 3; i++) {
        raw.exec("DELETE FROM failures");
        const asked = [];
        db.prepare = (sql) => { asked.push(sql); return plainPrepare(sql); };
        const start = performance.now();
        const response = await call("login", { body: { email, password } });
        times.push(performance.now() - start);
        db.prepare = plainPrepare;
        seen = JSON.stringify([response.status, await response.text(), [...response.headers].sort(), asked,
          failuresOf(email.trim().toLowerCase())]);
      }
      return { seen, ms: Math.min(...times) };
    };
    const early = await watched("BUYER.ONE@example.com ", strong);
    const earlyWrong = await watched("buyer.one@example.com", "не-тот-пароль");
    const earlyNobody = await watched("nobody@example.com", strong);
    checks.check("учётная запись: вход до подтверждения почты — как неверный пароль и как почта без учётной записи: код, слово, заголовки, вопросы к базе, счёт неудач",
      early.seen === earlyWrong.seen && early.seen === earlyNobody.seen && early.seen.startsWith(`[401,"{\\"error\\":\\"wrong\\"}"`)
        && early.seen.endsWith(`{"count":1,"until":0}]`) && !early.seen.toLowerCase().includes("set-cookie")
        && count("sessions") === 0 && one("SELECT seen FROM accounts").seen === null,
      `${early.seen}\n${earlyWrong.seen}\n${earlyNobody.seen}`);
    checks.check("учётная запись: вход до подтверждения почты — за то же время: хэш один и у верного пароля, и у неверного",
      early.ms > hashMs * 0.5 && Math.abs(early.ms - earlyWrong.ms) < hashMs * 0.7,
      `верный ${early.ms.toFixed(0)} мс, неверный ${earlyWrong.ms.toFixed(0)} мс, без записи ${earlyNobody.ms.toFixed(0)} мс, хэш ${hashMs.toFixed(0)} мс`);
    raw.exec("DELETE FROM failures");
    const earlyFive = [];
    for (let i = 0; i < 6; i++) earlyFive.push((await signIn("buyer.one@example.com")).status);
    checks.check("учётная запись: до подтверждения и верный пароль копит неудачи — после пяти пауза, как у неверного",
      earlyFive.join() === "401,401,401,401,401,429", earlyFive.join());
    raw.exec("DELETE FROM failures; DELETE FROM attempts");

    // Сессии у неподтверждённой нет, а появись она в базе — она не вход: ни
    // «кто я», ни заказ к учётной записи, ни прежний заказ по номеру.
    bank.state.register = () => ({
      errorCode: 0, orderId: crypto.randomUUID(), formUrl: "https://epg.example/epg/merchants/kvartik_com/payment_hy.html",
    });
    const orderBody = { tin: TIN, buyer_tin: TIN, plan: "standard", lang: "hy", terms: TERMS };
    const orderRequest = (cookieToken) => worker.fetch(new Request(`${ORIGIN}/api/order`, {
      method: "POST", body: JSON.stringify(orderBody),
      headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json",
        ...(cookieToken ? { Cookie: `__Host-kv_session=${cookieToken}` } : {}) },
    }), env, ctx);
    const forged = "f".repeat(43);
    raw.prepare("INSERT INTO sessions (id, account, created, until) VALUES (?1, ?2, ?3, ?4)")
      .run(createHash("sha256").update(forged).digest("hex"), account.id, Date.now(), Date.now() + 3600_000);
    const anonymous = await (await orderRequest(null)).json();
    const forgedOrder = await (await orderRequest(forged)).json();
    const unconfirmedMe = await json(await call("me", { method: "GET", cookie: forged }));
    const unconfirmedAttach = await json(await call("attach", { cookie: forged, body: { order: anonymous.order } }));
    checks.check("учётная запись: прежний заказ по номеру — только с подтверждённой почтой: сессия неподтверждённой — не вход",
      unconfirmedMe.status === 401 && unconfirmedAttach.status === 401 && unconfirmedAttach.body === `{"error":"signed out"}`
        && typeof forgedOrder.order === "string" && count("account_orders") === 0,
      `${unconfirmedMe.status} ${unconfirmedAttach.body} ${count("account_orders")}`);
    raw.exec("DELETE FROM sessions");
    raw.prepare("DELETE FROM orders WHERE id = ?1").run(forgedOrder.order);

    // «Подтвердите» снова — без входа, по почте: один ответ для любой почты,
    // а письмо — только неподтверждённой и в пределе её писем.
    const again1 = (email, lang = "en") => call("confirm/again", { body: { email, lang } });
    olderLetters();
    const lettersBefore = outbox.length;
    const firstAgain = await json(await again1("Buyer.One@Example.com "));
    const afterAnswer = after.length > 0 && outbox.length === lettersBefore;
    await settled();
    const againLetter = letters("confirm", "buyer.one@example.com").at(-1);
    const tooSoon = await json(await again1("buyer.one@example.com"));
    const unknownAgain = await json(await again1("nobody@example.com"));
    await settled();
    checks.check("учётная запись: «подтвердите» снова — без входа, по почте: письмо на языке страницы, после ответа",
      firstAgain.status === 200 && firstAgain.body === `{"sent":true}` && firstAgain.cookie === null && afterAnswer
        && letters("confirm", "buyer.one@example.com").length === 2 && againLetter.lang === "en"
        && againLetter.link.startsWith(`${ORIGIN}/en/account/#confirm=`) && linkToken(againLetter, "confirm") !== confirmToken,
      `${firstAgain.status} ${firstAgain.body} ${afterAnswer} ${JSON.stringify(againLetter)}`);
    checks.check("учётная запись: «подтвердите» снова — тот же ответ и раньше минуты, и чужой почте; письма при этом нет",
      [tooSoon, unknownAgain].every((got) => got.status === firstAgain.status && got.body === firstAgain.body && got.cookie === null)
        && letters("confirm").filter((one) => one.to !== "ten@example.com" && one.to !== "name-leak@example.com").length === 2
        && letters("confirm", "nobody@example.com").length === 0,
      `${JSON.stringify(tooSoon)} ${JSON.stringify(unknownAgain)}`);
    for (let i = 0; i < 4; i++) {
      olderLetters();
      await again1("buyer.one@example.com");
      await settled();
    }
    olderLetters();
    const sixth = await json(await again1("buyer.one@example.com"));
    await settled();
    const confirmLetters = one("SELECT count(*) AS n FROM letters WHERE kind = 'confirm' AND account = ?1", account.id).n;
    checks.check("учётная запись: писем «подтвердите» — не больше пяти в сутки, а ответ тот же",
      sixth.status === 200 && sixth.body === firstAgain.body && confirmLetters === 5 && letters("confirm", "buyer.one@example.com").length === 5,
      `${sixth.status}; писем за сутки ${confirmLetters}`);
    const wrongAgain = [];
    for (const [label, options, code, error] of [
      ["не почта", { body: { email: "buyer.example.com", lang: "ru" } }, 400, "email"],
      ["без языка", { body: { email: "buyer.one@example.com" } }, 400, "lang"],
      ["поддомен", { body: { email: "buyer.one@example.com", lang: "ru" }, headers: { "Sec-Fetch-Site": "same-site", Origin: "https://ai.kvartik.example" } }, 403, "cross-site"],
      ["GET", { method: "GET" }, 405, "method"],
    ]) {
      const got = await json(await call("confirm/again", options));
      if (got.status !== code || JSON.parse(got.body).error !== error) wrongAgain.push(`${label}: ${got.status} ${got.body}`);
    }
    // Предел сайта — общий с регистрацией: писем по чужой просьбе — 30 за
    // 10 минут на обе.
    raw.exec("DELETE FROM attempts");
    const crowd = raw.prepare("INSERT INTO attempts (kind, at) VALUES ('register', ?1)");
    for (let i = 0; i < 29; i++) crowd.run(Date.now());
    const lastAllowed = await json(await again1("nobody@example.com"));
    const againBusy = await json(await again1("nobody@example.com"));
    const registerBusy = await json(await call("register", { body: { email: "crowd@example.com", password: strong, lang: "ru", privacy: PRIVACY } }));
    await settled();
    raw.exec("DELETE FROM attempts");
    checks.check("учётная запись: «подтвердите» снова — отказы словом, а предел сайта один с регистрацией: 30 за 10 минут на обе",
      wrongAgain.length === 0 && lastAllowed.status === 200 && againBusy.status === 429 && againBusy.body === `{"error":"busy"}`
        && registerBusy.status === 429 && one("SELECT count(*) AS n FROM accounts WHERE email = 'crowd@example.com'").n === 0,
      `${wrongAgain.join("; ")} ${lastAllowed.status} ${againBusy.status} ${registerBusy.status}`);
    const firstToken = confirmToken;
    const ok = await json(await call("confirm", { body: { token: firstToken } }));
    const twice = await json(await call("confirm", { body: { token: firstToken } }));

    // Вход подтверждённой, сессия и cookie.
    const first = await signIn("BUYER.ONE@example.com ");
    const cookie = first.cookie ?? "";
    checks.check("учётная запись: ссылка подтверждения — почта подтверждена, и вход открыт; второй раз та же ссылка — отказ",
      ok.status === 200 && ok.body === `{"confirmed":true}` && ok.cookie === null && twice.status === 400 && twice.body === `{"error":"token"}`
        && first.status === 200 && first.token !== null, `${ok.body} ${twice.body} ${first.status} ${first.body}`);
    checks.check("учётная запись: вход после подтверждения; почта — без учёта регистра",
      first.status === 200 && first.body === `{"signed":true}` && first.token !== null, `${first.status} ${first.body}`);
    checks.check("учётная запись: cookie — __Host-, Secure, HttpOnly, SameSite=Lax, Path=/, 30 дней, без Domain",
      /^__Host-kv_session=[A-Za-z0-9_-]{43}; /.test(cookie) && cookie.includes("; Path=/;") && cookie.includes("; Secure")
        && cookie.includes("; HttpOnly") && cookie.includes("; SameSite=Lax") && cookie.includes(`; Max-Age=${30 * 24 * 3600}`)
        && !/domain/i.test(cookie), cookie);
    const session = one("SELECT * FROM sessions");
    checks.check("учётная запись: в базе — SHA-256 токена сессии, а не он сам; последний вход записан",
      session?.id === createHash("sha256").update(first.token).digest("hex") && session.until - session.created === 30 * 24 * 3600_000
        && one("SELECT seen FROM accounts").seen === session.created, JSON.stringify(session));
    const meBefore = await json(await call("me", { method: "GET", cookie: first.token }));
    checks.check("учётная запись: «кто я» — почта вошедшего",
      meBefore.status === 200 && meBefore.body === `{"email":"buyer.one@example.com"}`, meBefore.body);
    const strangers = [
      ["без cookie", await call("me", { method: "GET" })],
      ["чужой токен", await call("me", { method: "GET", cookie: "b".repeat(43) })],
      ["токен не той формы", await call("me", { method: "GET", cookie: "short-token" })],
      ["с поддомена", await call("me", { method: "GET", cookie: first.token, headers: { "Sec-Fetch-Site": "same-site", Origin: "https://ai.kvartik.example" } })],
    ];
    const wrongStrangers = [];
    for (const [label, response] of strangers) {
      const got = await json(response);
      if (got.status !== (label === "с поддомена" ? 403 : 401)) wrongStrangers.push(`${label}: ${got.status} ${got.body}`);
    }
    checks.check("учётная запись: без своей сессии и с поддомена — «кто я» не отвечает", wrongStrangers.length === 0, wrongStrangers.join("; "));
    raw.exec("DELETE FROM letters WHERE kind = 'confirm'");
    const confirmLettersBefore = letters("confirm").length;
    const confirmedAgain = await json(await again1("buyer.one@example.com"));
    await settled();
    raw.exec("UPDATE tokens SET until = 0 WHERE kind = 'confirm'");
    const expiredConfirm = await json(await call("confirm", { body: { token: linkToken(letters("confirm", "buyer.one@example.com").at(-1), "confirm") } }));
    const garbage = await json(await call("confirm", { body: { token: "не-токен" } }));
    checks.check("учётная запись: подтверждённой — «подтвердите» не шлётся, а ответ тот же; истёкшая и не та ссылка — отказ",
      confirmedAgain.status === 200 && confirmedAgain.body === firstAgain.body && letters("confirm").length === confirmLettersBefore
        && expiredConfirm.status === 400 && garbage.status === 400,
      `${confirmedAgain.status} ${confirmedAgain.body} ${letters("confirm").length - confirmLettersBefore} ${expiredConfirm.status} ${garbage.status}`);

    // Заказы учётной записи.
    const mine = await (await orderRequest(first.token)).json();
    checks.check("учётная запись: ответ на заказ говорит «к учётной записи» (`signed`) только вошедшему — по нему браузер забудет заказ с выходом",
      mine.signed === true && Object.keys(mine).join() === "order,pay,signed" && Object.keys(anonymous).join() === "order,pay" && !("signed" in forgedOrder),
      JSON.stringify([mine, anonymous, forgedOrder]));
    const attached = await json(await call("attach", { cookie: first.token, body: { order: anonymous.order } }));
    const attachedTwice = await json(await call("attach", { cookie: first.token, body: { order: anonymous.order } }));
    const list = JSON.parse((await json(await call("orders", { method: "GET", cookie: first.token }))).body);
    checks.check("учётная запись: заказ вошедшего — к его учётной записи сам; прежний — по номеру, и повтор не ошибка",
      typeof mine.order === "string" && attached.status === 200 && attachedTwice.status === 200
        && list.orders?.length === 2 && list.orders.every((order) => typeof order.created === "number" && order.amount === 2_400_000
          && order.state === "registered" && order.tin === TIN) && list.orders.map((order) => order.id).sort().join() === [mine.order, anonymous.order].sort().join(),
      JSON.stringify(list));
    checks.check("учётная запись: заказ без cookie — без учётной записи, и таблица заказов прежняя",
      one("SELECT count(*) AS n FROM orders").n === 2 && one("SELECT account FROM account_orders WHERE order_id = ?1", anonymous.order).account === account.id,
      JSON.stringify(all("SELECT * FROM account_orders")));
    // Оплаченный заказ в списке — с ключом, как на странице заказа.
    raw.prepare("UPDATE orders SET state = 'paid', paid = ?2, license = 'KEY-TEXT', key_by = 'test' WHERE id = ?1").run(mine.order, Date.now());
    const paidList = JSON.parse((await json(await call("orders", { method: "GET", cookie: first.token }))).body);
    const paidOne = paidList.orders.find((order) => order.id === mine.order);
    checks.check("учётная запись: в «Моих покупках» у оплаченного — ключ и место чека, как на странице заказа",
      paidOne?.state === "paid" && paidOne.key === "KEY-TEXT" && paidOne.test === true && paidOne.receipt === null, JSON.stringify(paidOne));

    // Вторая учётная запись: чужой заказ — отказ; нет заказа — 404.
    await register("second@example.com", "второй-пароль-2", "hy");
    const secondConfirmed = await confirmed("second@example.com");
    const second = await signIn("second@example.com", "второй-пароль-2");
    const taken = await json(await call("attach", { cookie: second.token, body: { order: anonymous.order } }));
    const nothing = await json(await call("attach", { cookie: second.token, body: { order: "0".repeat(32) } }));
    const badNumber = await json(await call("attach", { cookie: second.token, body: { order: "../../etc" } }));
    const secondList = JSON.parse((await json(await call("orders", { method: "GET", cookie: second.token }))).body);
    checks.check("учётная запись: заказ другой учётной записи — отказ «taken»; нет такого — 404; не номер — 400",
      secondConfirmed && taken.status === 409 && taken.body === `{"error":"taken"}` && nothing.status === 404
        && badNumber.status === 400 && secondList.orders.length === 0
        && one("SELECT account FROM account_orders WHERE order_id = ?1", anonymous.order).account === account.id,
      `${taken.status} ${taken.body} ${nothing.status} ${badNumber.status} ${JSON.stringify(secondList)}`);

    // Неверный пароль, нет почты, пауза, предел сайта.
    const wrongPassword = await signIn("buyer.one@example.com", "не-тот-пароль");
    const noAccount = await signIn("nobody@example.com", strong);
    checks.check("учётная запись: неверный пароль и неизвестная почта — один ответ, без cookie",
      wrongPassword.status === 401 && noAccount.status === 401 && wrongPassword.body === noAccount.body
        && wrongPassword.body === `{"error":"wrong"}` && wrongPassword.cookie === null && noAccount.cookie === null,
      `${wrongPassword.status} ${wrongPassword.body} | ${noAccount.status} ${noAccount.body}`);
    // Время: хэш считается и для почты без учётной записи.
    const timed = async (email) => {
      const start = performance.now();
      await signIn(email, "не-тот-пароль");
      return performance.now() - start;
    };
    raw.exec("DELETE FROM failures");
    const known = [await timed("buyer.one@example.com"), await timed("buyer.one@example.com")];
    const unknown = [await timed("nobody@example.com"), await timed("nobody@example.com")];
    raw.exec("DELETE FROM failures");
    checks.check("учётная запись: неизвестная почта отвечает не быстрее известной — хэш считается и для неё",
      Math.min(...unknown) > hashMs * 0.5 && Math.min(...known) > hashMs * 0.5,
      `известная ${known.map((ms) => ms.toFixed(0)).join("/")} мс, неизвестная ${unknown.map((ms) => ms.toFixed(0)).join("/")} мс, хэш ${hashMs.toFixed(0)} мс`);
    const fiveFails = [];
    for (let i = 0; i < 5; i++) fiveFails.push((await signIn("buyer.one@example.com", `не-тот-${i}-пароль`)).status);
    const lockStart = performance.now();
    const locked = await signIn("buyer.one@example.com");
    const lockMs = performance.now() - lockStart;
    const lockedAnswer = await call("login", { body: { email: "buyer.one@example.com", password: strong } });
    checks.check("учётная запись: после пяти неудач подряд — пауза минута и с верным паролем, а хэш не считается",
      fiveFails.join() === "401,401,401,401,401" && locked.status === 429 && locked.body === `{"error":"wait"}`
        && lockedAnswer.headers.get("Retry-After") === "60" && lockMs < hashMs * 0.5 && locked.token === null,
      `${fiveFails.join()} → ${locked.status} ${locked.body}, Retry-After ${lockedAnswer.headers.get("Retry-After")}, ${lockMs.toFixed(0)} мс`);
    for (let i = 0; i < 5; i++) await signIn("nobody@example.com", `не-тот-${i}-пароль`);
    const lockedNobody = await signIn("nobody@example.com", strong);
    checks.check("учётная запись: пауза — и у почты без учётной записи: по паузе не узнать, есть ли такая",
      lockedNobody.status === 429 && lockedNobody.body === locked.body, `${lockedNobody.status} ${lockedNobody.body}`);
    // Десять разом на одну почту: хэшируются пять, остальные — пауза до хэша.
    const burst = await Promise.all(Array.from({ length: 10 }, (_, i) => signIn("burst@example.com", `не-тот-${i}-пароль`)));
    const burstCodes = burst.map((one) => one.status).sort().join();
    checks.check("учётная запись: десять входов разом на одну почту — паролей проверено пять, остальным пауза",
      burstCodes === "401,401,401,401,401,429,429,429,429,429", burstCodes);
    // Попытки входа этих проверок — не в счёт следующим: предел сайта — 30.
    raw.exec("DELETE FROM attempts");
    const who = createHash("sha256").update("buyer.one@example.com").digest("hex");
    raw.prepare("UPDATE failures SET until = ?2, last = ?2 WHERE who = ?1").run(who, Date.now() - 1);
    const sixthFail = await signIn("buyer.one@example.com", "снова-не-тот");
    const grown = one("SELECT * FROM failures WHERE who = ?1", who);
    raw.prepare("UPDATE failures SET count = 12, until = 0 WHERE who = ?1").run(who);
    await signIn("buyer.one@example.com", "снова-не-тот");
    const capped = one("SELECT * FROM failures WHERE who = ?1", who);
    checks.check("учётная запись: пауза растёт вдвое с каждой неудачей и не дольше 15 минут; в базе — SHA-256 почты",
      sixthFail.status === 401 && grown.count === 6 && grown.until - grown.last === 120_000
        && capped.until - capped.last === 15 * 60_000 && all("SELECT who FROM failures").every((row) => /^[0-9a-f]{64}$/.test(row.who)),
      `${JSON.stringify(grown)} ${JSON.stringify(capped)}`);
    raw.prepare("UPDATE failures SET until = 0, last = ?2 WHERE who = ?1").run(who, Date.now() - 2 * 3600_000);
    await signIn("buyer.one@example.com", "снова-не-тот");
    const forgotten = one("SELECT * FROM failures WHERE who = ?1", who);
    const afterPause = await signIn("buyer.one@example.com");
    checks.check("учётная запись: неудача через час — счёт заново; верный пароль после паузы — вход и счётчик снят",
      forgotten.count === 1 && forgotten.until === 0 && afterPause.status === 200 && one("SELECT count(*) AS n FROM failures WHERE who = ?1", who).n === 0,
      `${JSON.stringify(forgotten)} ${afterPause.status}`);
    raw.exec("DELETE FROM failures");
    // Предел сайта — до хэша и по виду.
    const fill = raw.prepare("INSERT INTO attempts (kind, at) VALUES (?1, ?2)");
    raw.exec("DELETE FROM attempts");
    for (let i = 0; i < 30; i++) fill.run("login", Date.now());
    const crowdStart = performance.now();
    const crowded = await json(await call("login", { body: { email: "buyer.one@example.com", password: strong } }));
    const crowdMs = performance.now() - crowdStart;
    const registerWhileCrowded = await register("third@example.com", "третий-пароль-3");
    checks.check("учётная запись: 30 входов за 10 минут на сайт — 429 до хэша, без счёта неудач; регистрация — своим пределом",
      crowded.status === 429 && crowded.body === `{"error":"busy"}` && crowdMs < hashMs * 0.5 && count("failures") === 0
        && registerWhileCrowded.status === 200, `${crowded.status} ${crowded.body} ${crowdMs.toFixed(0)} мс; регистрация ${registerWhileCrowded.status}`);
    raw.exec("DELETE FROM attempts");

    // Выход.
    const loggedOut = await json(await call("logout", { cookie: first.token }));
    const meGone = await json(await call("me", { method: "GET", cookie: first.token }));
    checks.check("учётная запись: выход — сессия удалена, cookie снята",
      loggedOut.status === 200 && /^__Host-kv_session=; Path=\/; Max-Age=0; Secure; HttpOnly; SameSite=Lax$/.test(loggedOut.cookie ?? "")
        && meGone.status === 401 && meGone.body === `{"error":"signed out"}`
        && one("SELECT count(*) AS n FROM sessions WHERE id = ?1", createHash("sha256").update(first.token).digest("hex")).n === 0,
      `${loggedOut.cookie} ${meGone.status} ${meGone.body}`);

    // Сброс пароля: тот же ответ для чужой почты; ссылка — час и один раз;
    // все сессии — прочь.
    const keep = await signIn("buyer.one@example.com");
    const keepToo = await signIn("buyer.one@example.com");
    olderLetters();
    const resetKnown = await json(await call("reset", { body: { email: "Buyer.One@example.com", lang: "en" } }));
    const resetUnknown = await json(await call("reset", { body: { email: "nobody@example.com", lang: "en" } }));
    await settled();
    const resetLetter = letters("reset").at(-1);
    const resetToken = linkToken(resetLetter, "reset");
    const resetRow = one("SELECT * FROM tokens WHERE kind = 'reset'");
    checks.check("учётная запись: сброс — один ответ для любой почты, письмо — только хозяину, ссылка на час",
      resetKnown.status === 200 && resetUnknown.status === 200 && resetKnown.body === resetUnknown.body && resetKnown.body === `{"sent":true}`
        && letters("reset").length === 1 && resetLetter.to === "buyer.one@example.com" && resetLetter.link.startsWith(`${ORIGIN}/en/account/#reset=`)
        && resetRow.until - resetRow.created === 3600_000, `${resetKnown.body} ${resetUnknown.body} ${JSON.stringify(letters("reset"))}`);
    // Сбой базы на записи не сжигает ссылку: трата — в той же пачке.
    const plainBatch = db.batch;
    const fellError = console.error;
    db.batch = async () => { throw new Error("D1 упала"); };
    console.error = () => {};
    const resetFell = await json(await call("reset/confirm", { body: { token: resetToken, password: "новый-пароль-3" } }));
    db.batch = plainBatch;
    console.error = fellError;
    checks.check("учётная запись: сбой базы при сбросе — ответ 503, а ссылка сброса цела",
      resetFell.status === 503 && one("SELECT count(*) AS n FROM tokens WHERE kind = 'reset'").n === 1, `${resetFell.status} ${resetFell.body}`);
    const shortReset = await json(await call("reset/confirm", { body: { token: resetToken, password: "short" } }));
    const leakedReset = await json(await call("reset/confirm", { body: { token: resetToken, password: "новый-пароль-3" }, headers: { "Exposed-Credential-Check": "4" } }));
    // В браузере, где открыли ссылку, осталась сессия другого человека: сброс
    // кончает и её — страница говорит «войдите», и заказ до входа не должен
    // лечь в чужую учётную запись (ревью 0.0.303).
    const strangerToken = "s".repeat(43);
    raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
      SELECT 'stranger', 'stranger@example.com', hash, salt, params, lang, privacy, created, ?1 FROM accounts WHERE id = ?2`).run(Date.now(), account.id);
    raw.prepare("INSERT INTO sessions (id, account, created, until) VALUES (?1, 'stranger', ?2, ?3)")
      .run(createHash("sha256").update(strangerToken).digest("hex"), Date.now(), Date.now() + 3600_000);
    const strangerBefore = (await call("me", { method: "GET", cookie: strangerToken })).status;
    const resetDone = await json(await call("reset/confirm", { body: { token: resetToken, password: "новый-пароль-3" }, cookie: strangerToken }));
    checks.check("учётная запись: сброс кончает и сессию этого браузера, чья бы она ни была, — cookie снята",
      strangerBefore === 200 && (await call("me", { method: "GET", cookie: strangerToken })).status === 401
        && /^__Host-kv_session=; Path=\/; Max-Age=0; Secure; HttpOnly; SameSite=Lax$/.test(resetDone.cookie ?? "")
        && one("SELECT count(*) AS n FROM accounts WHERE id = 'stranger'").n === 1, `${strangerBefore} ${resetDone.cookie}`);
    raw.exec("DELETE FROM accounts WHERE id = 'stranger'");
    const resetTwice = await json(await call("reset/confirm", { body: { token: resetToken, password: "новый-пароль-4" } }));
    const sessionsAfterReset = one("SELECT count(*) AS n FROM sessions WHERE account = ?1", account.id).n;
    const oldPassword = await signIn("buyer.one@example.com");
    const newPassword = await signIn("buyer.one@example.com", "новый-пароль-3");
    checks.check("учётная запись: сброс по ссылке — новый пароль, все сессии — выход, ссылка — один раз; короткий и утёкший — отказ до ссылки",
      shortReset.status === 400 && leakedReset.body === `{"error":"leaked"}` && resetDone.status === 200 && resetDone.body === `{"changed":true}`
        && resetTwice.status === 400 && resetTwice.body === `{"error":"token"}` && sessionsAfterReset === 0
        && (await call("me", { method: "GET", cookie: keep.token })).status === 401 && oldPassword.status === 401 && newPassword.status === 200,
      `${shortReset.status} ${leakedReset.body} ${resetDone.body} ${resetTwice.body} ${sessionsAfterReset} ${oldPassword.status} ${newPassword.status}`);
    // Новая ссылка сброса снимает прежнюю; истёкшая — отказ.
    olderLetters();
    await call("reset", { body: { email: "buyer.one@example.com", lang: "ru" } });
    await settled();
    olderLetters();
    await call("reset", { body: { email: "buyer.one@example.com", lang: "ru" } });
    await settled();
    const [olderReset, newerReset] = letters("reset").slice(-2).map((one) => linkToken(one, "reset"));
    const olderTaken = await json(await call("reset/confirm", { body: { token: olderReset, password: "новый-пароль-5" } }));
    raw.exec("UPDATE tokens SET until = 0 WHERE kind = 'reset'");
    const expiredReset = await json(await call("reset/confirm", { body: { token: newerReset, password: "новый-пароль-5" } }));
    checks.check("учётная запись: новая ссылка сброса снимает прежнюю; истёкшая — отказ, пароль прежний",
      olderTaken.status === 400 && expiredReset.status === 400 && (await signIn("buyer.one@example.com", "новый-пароль-3")).status === 200,
      `${olderTaken.status} ${expiredReset.status}`);
    raw.exec("DELETE FROM tokens WHERE kind = 'reset'");

    // Смена пароля: все другие сессии — выход, эта — остаётся.
    const here = await signIn("buyer.one@example.com", "новый-пароль-3");
    const elsewhere = await signIn("buyer.one@example.com", "новый-пароль-3");
    const wrongCurrent = await json(await call("password", { cookie: here.token, body: { current: "не-тот-пароль", password: "сменённый-пароль-6" } }));
    const shortNew = await json(await call("password", { cookie: here.token, body: { current: "новый-пароль-3", password: "коротко" } }));
    const signedOutChange = await json(await call("password", { body: { current: "новый-пароль-3", password: "сменённый-пароль-6" } }));
    raw.exec("DELETE FROM failures");
    // Пока считался хэш, пароль сбросили: смена не пишется поверх сброса.
    const racedBatch = db.batch;
    db.batch = async (list) => {
      db.batch = racedBatch;
      raw.prepare("UPDATE accounts SET hash = 'сброшено' WHERE id = ?1").run(account.id);
      return racedBatch(list);
    };
    const savedHash = one("SELECT hash FROM accounts WHERE id = ?1", account.id).hash;
    const raced = await json(await call("password", { cookie: here.token, body: { current: "новый-пароль-3", password: "сменённый-пароль-6" } }));
    const racedHash = one("SELECT hash FROM accounts WHERE id = ?1", account.id).hash;
    raw.prepare("UPDATE accounts SET hash = ?2 WHERE id = ?1").run(account.id, savedHash);
    checks.check("учётная запись: смена пароля после сброса, успевшего за время хэша, — 409 «stale», пароль — от сброса, сессии целы",
      raced.status === 409 && raced.body === `{"error":"stale"}` && racedHash === "сброшено"
        && (await call("me", { method: "GET", cookie: elsewhere.token })).status === 200, `${raced.status} ${raced.body} ${racedHash}`);
    raw.exec("DELETE FROM failures");
    const changed = await json(await call("password", { cookie: here.token, body: { current: "новый-пароль-3", password: "сменённый-пароль-6" } }));
    checks.check("учётная запись: смена пароля — нынешний неверный 403, новый короткий 400, без входа 401; верный — 200",
      wrongCurrent.status === 403 && wrongCurrent.body === `{"error":"wrong"}` && shortNew.status === 400 && signedOutChange.status === 401
        && changed.status === 200 && changed.body === `{"changed":true}`,
      `${wrongCurrent.status} ${shortNew.status} ${signedOutChange.status} ${changed.status} ${changed.body}`);
    checks.check("учётная запись: после смены пароля другие сессии — выход, эта — работает; старый пароль не входит",
      (await call("me", { method: "GET", cookie: elsewhere.token })).status === 401 && (await call("me", { method: "GET", cookie: here.token })).status === 200
        && (await signIn("buyer.one@example.com", "новый-пароль-3")).status === 401 && (await signIn("buyer.one@example.com", "сменённый-пароль-6")).status === 200);

    // Смена пароля и удаление — тоже из предела сайта, до хэша.
    raw.exec("DELETE FROM attempts");
    const fillPassword = raw.prepare("INSERT INTO attempts (kind, at) VALUES ('password', ?1)");
    for (let i = 0; i < 30; i++) fillPassword.run(Date.now());
    const crowdedChange = performance.now();
    const passwordBusy = await json(await call("password", { cookie: here.token, body: { current: "сменённый-пароль-6", password: "ещё-пароль-7" } }));
    const passwordBusyMs = performance.now() - crowdedChange;
    const deleteBusy = await json(await call("delete", { cookie: here.token, body: { password: "сменённый-пароль-6" } }));
    raw.exec("DELETE FROM attempts");
    checks.check("учётная запись: смена пароля и удаление — 30 за 10 минут на сайт, дальше 429 до хэша",
      passwordBusy.status === 429 && passwordBusy.body === `{"error":"busy"}` && deleteBusy.status === 429 && passwordBusyMs < hashMs * 0.5
        && one("SELECT count(*) AS n FROM accounts WHERE id = ?1", account.id).n === 1,
      `${passwordBusy.status} ${passwordBusy.body} ${deleteBusy.status} ${passwordBusyMs.toFixed(0)} мс`);
    // Вход прежним паролем, пока считался хэш, проиграл сбросу — сессии нет.
    const loginBatch = db.batch;
    db.batch = async (list) => {
      db.batch = loginBatch;
      raw.prepare("UPDATE accounts SET hash = 'сброшено-во-время-входа' WHERE id = ?1").run(account.id);
      return loginBatch(list);
    };
    const keptForLogin = one("SELECT hash FROM accounts WHERE id = ?1", account.id).hash;
    const sessionsBeforeRace = one("SELECT count(*) AS n FROM sessions WHERE account = ?1", account.id).n;
    const racedLogin = await signIn("buyer.one@example.com", "сменённый-пароль-6");
    const sessionsAfterRace = one("SELECT count(*) AS n FROM sessions WHERE account = ?1", account.id).n;
    raw.prepare("UPDATE accounts SET hash = ?2 WHERE id = ?1").run(account.id, keptForLogin);
    raw.exec("DELETE FROM failures");
    checks.check("учётная запись: вход прежним паролем, а сброс успел за время хэша — 401 и сессии нет",
      racedLogin.status === 401 && racedLogin.token === null && sessionsAfterRace === sessionsBeforeRace,
      `${racedLogin.status} ${racedLogin.body} ${sessionsBeforeRace} → ${sessionsAfterRace}`);

    // Пересчёт старых параметров хэша при входе.
    const weak = { salt: Buffer.alloc(16, 7).toString("base64") };
    weak.hash = scryptSync("сменённый-пароль-6", Buffer.from(weak.salt, "base64"), 32, { N: 1024, r: 8, p: 1 }).toString("base64");
    raw.prepare("UPDATE accounts SET hash = ?2, salt = ?3, params = 'scrypt:1024:8:1:32' WHERE id = ?1").run(account.id, weak.hash, weak.salt);
    const upgraded = await signIn("buyer.one@example.com", "сменённый-пароль-6");
    const afterUpgrade = one("SELECT * FROM accounts WHERE id = ?1", account.id);
    checks.check("учётная запись: запись со старыми параметрами хэша — вход и пересчёт новыми",
      upgraded.status === 200 && afterUpgrade.params === "scrypt:16384:8:5:32" && afterUpgrade.salt !== weak.salt
        && (await signIn("buyer.one@example.com", "сменённый-пароль-6")).status === 200, JSON.stringify(afterUpgrade));

    // Сверка по расписанию: письмо за 30 дней, удаление через три года без
    // входа — и только после письма.
    const T = Date.now();
    const DAY = 24 * 3600_000;
    raw.prepare("UPDATE accounts SET seen = ?1, warned = NULL WHERE email = 'second@example.com'").run(T - (1096 - 30) * DAY - 1);
    // Без сервиса писем функция пишет в журнал, что письмо не ушло: здесь
    // это ожидаемо, и в выводе проверки строке не место.
    const quietError = console.error;
    console.error = () => {};
    const quiet = await site.reconcile({ ORDERS: db }, T).finally(() => { console.error = quietError; });
    const unwarned = one("SELECT warned FROM accounts WHERE email = 'second@example.com'").warned;
    const warnedRun = await site.reconcile(env, T);
    const warnedAt = one("SELECT warned FROM accounts WHERE email = 'second@example.com'").warned;
    const warnLetter = letters("warn", "second@example.com").at(-1);
    const notYet = await site.reconcile(env, T + DAY);
    // Три года без входа, а письмо пришло меньше 30 дней назад — ещё рано.
    raw.prepare("UPDATE accounts SET seen = ?1, warned = ?2 WHERE email = 'second@example.com'").run(T - 1096 * DAY - 1, T - 29 * DAY);
    const tooEarly = await site.reconcile(env, T);
    const keptEarly = one("SELECT count(*) AS n FROM accounts WHERE email = 'second@example.com'").n;
    checks.check("сверка: три года без входа, но письмо было меньше 30 дней назад — учётная запись ещё не удалена",
      tooEarly.removed === 0 && keptEarly === 1, `${JSON.stringify(tooEarly)} ${keptEarly}`);
    raw.prepare("UPDATE accounts SET seen = ?1, warned = ?2 WHERE email = 'second@example.com'").run(T - 1096 * DAY - 1, T - 30 * DAY);
    const secondId = one("SELECT id FROM accounts WHERE email = 'second@example.com'").id;
    raw.prepare("UPDATE account_orders SET account = ?2 WHERE order_id = ?1").run(mine.order, secondId);
    // Вошёл между выбором и удалением — учётная запись остаётся.
    const choreBatch = db.batch;
    db.batch = async (list) => {
      if (list.length === 6) {
        db.batch = choreBatch;
        raw.prepare("UPDATE accounts SET seen = ?2, warned = NULL WHERE id = ?1").run(secondId, T);
      }
      return choreBatch(list);
    };
    const racedRun = await site.reconcile(env, T);
    db.batch = choreBatch;
    checks.check("сверка: вошедший между выбором и удалением — учётная запись остаётся, письма «удалена» нет",
      racedRun.removed === 0 && one("SELECT count(*) AS n FROM accounts WHERE id = ?1", secondId).n === 1
        && letters("removed", "second@example.com").length === 0, JSON.stringify(racedRun));
    raw.prepare("UPDATE accounts SET seen = ?1, warned = ?2 WHERE id = ?3").run(T - 1096 * DAY - 1, T - 30 * DAY, secondId);
    const removedRun = await site.reconcile(env, T);
    checks.check("сверка: без сервиса писем — ни письма, ни отметки, ни удаления",
      quiet.warned === 0 && quiet.removed === 0 && unwarned === null, `${JSON.stringify(quiet)} ${unwarned}`);
    checks.check("сверка: без входа почти три года — письмо «удалим через 30 дней» на языке учётной записи; вход его снимает",
      warnedRun.warned === 1 && warnedAt === T && warnLetter?.lang === "hy" && warnLetter.link === `https://kvartik.com/account/`
        && notYet.removed === 0, `${JSON.stringify(warnedRun)} ${warnedAt} ${JSON.stringify(warnLetter)} ${JSON.stringify(notYet)}`);
    checks.check("сверка: без входа три года и 30 дней после письма — удалена с письмом; её заказ остаётся у продавца",
      removedRun.removed === 1 && one("SELECT count(*) AS n FROM accounts WHERE id = ?1", secondId).n === 0
        && one("SELECT count(*) AS n FROM orders WHERE id = ?1", mine.order).n === 1
        && one("SELECT count(*) AS n FROM account_orders WHERE account = ?1", secondId).n === 0
        && letters("removed", "second@example.com").length === 1, JSON.stringify(removedRun));
    raw.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, ?2, ?3)").run(mine.order, account.id, T);
    // Письмо, которое не уходит, не держит очередь: шесть учётных записей
    // без входа, а пяти самым старым письмо не уходит никогда.
    const quietRows = [];
    for (let i = 0; i < 6; i++) {
      const id = `q${i}`.padEnd(32, "0");
      raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, seen, confirmed)
        VALUES (?1, ?2, 'h', 's', 'scrypt:16384:8:5:32', 'ru', ?3, ?4, ?4, ?4)`).run(id, `quiet${i}@example.com`, PRIVACY, T - 1070 * DAY - i);
      quietRows.push(id);
    }
    outbox.refuse = (letter) => /^quiet[1-5]@/.test(letter.to);
    const quietError2 = console.error;
    console.error = () => {};
    await site.reconcile(env, T);
    await site.reconcile(env, T + 60_000);
    console.error = quietError2;
    outbox.refuse = undefined;
    checks.check("сверка: письмо «удалим», которое не уходит, не держит очередь — шестая учётная запись своё получила",
      letters("warn", "quiet0@example.com").length === 1 && one("SELECT warned FROM accounts WHERE id = ?1", quietRows[0]).warned === T + 60_000
        && all("SELECT warn_tried FROM accounts WHERE email LIKE 'quiet%' AND email != 'quiet0@example.com'").every((row) => row.warn_tried !== null),
      JSON.stringify(all("SELECT email, warned, warn_tried FROM accounts WHERE email LIKE 'quiet%'")));
    raw.exec("DELETE FROM accounts WHERE email LIKE 'quiet%'");
    raw.prepare("UPDATE accounts SET seen = ?2, warned = ?2 WHERE id = ?1").run(account.id, T - 10 * DAY);
    await signIn("buyer.one@example.com", "сменённый-пароль-6");
    checks.check("сверка: вход снимает письмо о удалении", one("SELECT warned FROM accounts WHERE id = ?1", account.id).warned === null);
    // Неподтверждённая — через семь дней после регистрации, без письма
    // (решение человека 2026-12-22): все разом, сколько бы их ни было, и без
    // сервиса писем тоже; подтверждённая и более свежая остаются.
    raw.exec("DELETE FROM accounts WHERE email = 'third@example.com'");
    await register("late@example.com", "поздний-пароль-1", "hy");
    const lateToken = linkToken(letters("confirm", "late@example.com").at(-1), "confirm");
    const lateId = one("SELECT id FROM accounts WHERE email = 'late@example.com'").id;
    const lateRow = raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
      VALUES (?1, ?2, 'h', 's', 'scrypt:16384:8:5:32', 'ru', ?3, ?4, ?5)`);
    for (let i = 0; i < 7; i++) lateRow.run(`u${i}`.padEnd(32, "0"), `unconfirmed${i}@example.com`, PRIVACY, T - 8 * DAY - i, null);
    lateRow.run("fresh".padEnd(32, "0"), "fresh@example.com", PRIVACY, T - 7 * DAY + 1, null);
    lateRow.run("kept".padEnd(32, "0"), "kept@example.com", PRIVACY, T - 30 * DAY, T - 30 * DAY);
    raw.prepare("UPDATE accounts SET created = ?2 WHERE id = ?1").run(lateId, T - 7 * DAY);
    raw.prepare("UPDATE tokens SET until = ?2 WHERE account = ?1").run(lateId, T + DAY);
    const outboxBefore = outbox.length;
    const lateRun = await site.reconcile({ ORDERS: db }, T);
    const left = all("SELECT email FROM accounts WHERE email LIKE '%@example.com' AND id != ?1 ORDER BY email", account.id).map((row) => row.email).join();
    checks.check("сверка: неподтверждённая учётная запись удаляется через семь дней после регистрации, без письма; подтверждённая и свежая остаются",
      lateRun.unconfirmed === 8 && lateRun.removed === 0 && lateRun.warned === 0 && left === "fresh@example.com,kept@example.com"
        && outbox.length === outboxBefore && one("SELECT count(*) AS n FROM tokens WHERE account = ?1", lateId).n === 0
        && one("SELECT count(*) AS n FROM letters WHERE account = ?1", lateId).n === 0,
      `${JSON.stringify(lateRun)}; остались ${left}; писем ${outbox.length - outboxBefore}`);
    const lateConfirm = await json(await call("confirm", { body: { token: lateToken } }));
    const lateAgain = await register("late@example.com", "поздний-пароль-2", "hy");
    checks.check("учётная запись: после удаления неподтверждённой её ссылка — отказ, а той же почтой можно завести новую",
      lateConfirm.status === 400 && lateConfirm.body === `{"error":"token"}` && lateAgain.status === 200
        && one("SELECT count(*) AS n FROM accounts WHERE email = 'late@example.com'").n === 1, `${lateConfirm.status} ${lateAgain.status}`);
    // Ссылка сброса подтверждает почту: письмо открыл её хозяин.
    await call("reset", { body: { email: "late@example.com", lang: "ru" } });
    await settled();
    const lateReset = await json(await call("reset/confirm", {
      body: { token: linkToken(letters("reset", "late@example.com").at(-1), "reset"), password: "поздний-пароль-3" },
    }));
    const lateIn = await signIn("late@example.com", "поздний-пароль-3");
    checks.check("учётная запись: ссылка сброса подтверждает почту — новым паролем вход открыт",
      lateReset.status === 200 && lateIn.status === 200 && lateIn.token !== null, `${lateReset.status} ${lateReset.body} ${lateIn.status}`);
    raw.exec("DELETE FROM accounts WHERE email IN ('late@example.com', 'fresh@example.com', 'kept@example.com')");
    // Уборка просроченного.
    raw.prepare("INSERT INTO attempts (kind, at) VALUES ('login', ?1)").run(T - 11 * 60_000);
    raw.prepare("INSERT INTO failures (who, count, last, until) VALUES ('ff', 2, ?1, 0)").run(T - 2 * 3600_000);
    raw.prepare("INSERT INTO sessions (id, account, created, until) VALUES ('old', ?1, ?2, ?3)").run(account.id, T - 40 * DAY, T - 10 * DAY);
    raw.prepare("INSERT INTO letters (account, kind, at) VALUES (?1, 'reset', ?2)").run(account.id, T - 2 * DAY);
    await site.reconcile(env, T);
    checks.check("сверка: истёкшие сессии, попытки, неудачи и письма — прочь",
      one("SELECT count(*) AS n FROM sessions WHERE id = 'old'").n === 0 && one("SELECT count(*) AS n FROM attempts WHERE at < ?1", T - 10 * 60_000).n === 0
        && one("SELECT count(*) AS n FROM failures WHERE who = 'ff'").n === 0 && one("SELECT count(*) AS n FROM letters WHERE at < ?1", T - DAY).n === 0);

    // Удаление учётной записи.
    const doomed = await signIn("buyer.one@example.com", "сменённый-пароль-6");
    const wrongDelete = await json(await call("delete", { cookie: doomed.token, body: { password: "не-тот-пароль" } }));
    raw.exec("DELETE FROM failures");
    const ordersBefore = one("SELECT count(*) AS n FROM orders").n;
    // Пароль сменили, пока считался хэш, — удаление не идёт.
    const deleteBatch = db.batch;
    db.batch = async (list) => {
      db.batch = deleteBatch;
      raw.prepare("UPDATE accounts SET hash = 'сменён' WHERE id = ?1").run(account.id);
      return deleteBatch(list);
    };
    const keptHash = one("SELECT hash FROM accounts WHERE id = ?1", account.id).hash;
    const staleDelete = await json(await call("delete", { cookie: doomed.token, body: { password: "сменённый-пароль-6" } }));
    const survived = one("SELECT count(*) AS n FROM accounts WHERE id = ?1", account.id).n;
    raw.prepare("UPDATE accounts SET hash = ?2 WHERE id = ?1").run(account.id, keptHash);
    raw.exec("DELETE FROM failures");
    checks.check("учётная запись: пароль сменили, пока считался хэш удаления, — 409 «stale», учётная запись цела",
      staleDelete.status === 409 && survived === 1 && letters("deleted").length === 0, `${staleDelete.status} ${staleDelete.body} ${survived}`);
    const deleted = await json(await call("delete", { cookie: doomed.token, body: { password: "сменённый-пароль-6" } }));
    await settled();
    const dump = tables.map((table) => JSON.stringify(all(`SELECT * FROM ${table}`))).join("");
    checks.check("учётная запись: удаление — только с верным паролем, cookie снята",
      wrongDelete.status === 403 && deleted.status === 200 && deleted.body === `{"deleted":true}`
        && /Max-Age=0/.test(deleted.cookie ?? ""), `${wrongDelete.status} ${deleted.status} ${deleted.cookie}`);
    checks.check("учётная запись: удалена — почта и хэш стёрты сразу, сессий, ссылок, писем и связей нет; заказы — у продавца",
      one("SELECT count(*) AS n FROM accounts WHERE id = ?1", account.id).n === 0 && !dump.includes("buyer.one@example.com")
        && !dump.includes(account.id) && one("SELECT count(*) AS n FROM orders").n === ordersBefore
        && (await call("me", { method: "GET", cookie: doomed.token })).status === 401, dump.slice(0, 300));
    checks.check("учётная запись: удалена — письмо «удалена» на её почту и её языке",
      letters("deleted", "buyer.one@example.com").length === 1 && letters("deleted")[0].lang === "ru" && letters("deleted")[0].link === null,
      JSON.stringify(letters("deleted")));
    const reborn = await register("buyer.one@example.com", strong);
    checks.check("учётная запись: после удаления той же почтой можно завести новую",
      reborn.status === 200 && one("SELECT count(*) AS n FROM accounts WHERE email = 'buyer.one@example.com'").n === 1);

    // Полный путь одним ходом: регистрация → вход до подтверждения (отказ) →
    // подтверждение → вход → «Мои покупки» → заказ по номеру → выход → сброс →
    // смена → удаление.
    raw.exec("DELETE FROM attempts");
    const route = [];
    const step = (name, okay) => route.push(`${okay ? "+" : "−"}${name}`);
    const email = "path@example.com";
    step("регистрация", (await register(email, "путь-пароль-1", "en")).status === 200);
    step("вход до подтверждения — отказ", (await signIn(email, "путь-пароль-1")).status === 401);
    step("подтверждение", await confirmed(email));
    const pathIn = await signIn(email, "путь-пароль-1");
    step("вход", pathIn.status === 200 && pathIn.body === `{"signed":true}`);
    const pathOrders = async () => JSON.parse((await json(await call("orders", { method: "GET", cookie: pathIn.token }))).body).orders;
    step("«Мои покупки» пусты", (await pathOrders())?.length === 0);
    const bought = (await (await orderRequest(null)).json()).order;
    step("заказ по номеру", (await call("attach", { cookie: pathIn.token, body: { order: bought } })).status === 200
      && (await pathOrders()).map((order) => order.id).join() === bought);
    step("выход", (await call("logout", { cookie: pathIn.token })).status === 200 && (await call("me", { method: "GET", cookie: pathIn.token })).status === 401);
    olderLetters();
    await call("reset", { body: { email, lang: "en" } });
    await settled();
    step("сброс", (await call("reset/confirm", { body: { token: linkToken(letters("reset", email).at(-1), "reset"), password: "путь-пароль-2" } })).status === 200);
    const pathAgain = await signIn(email, "путь-пароль-2");
    step("смена", (await call("password", { cookie: pathAgain.token, body: { current: "путь-пароль-2", password: "путь-пароль-3" } })).status === 200
      && (await signIn(email, "путь-пароль-3")).status === 200);
    step("удаление", (await call("delete", { cookie: pathAgain.token, body: { password: "путь-пароль-3" } })).status === 200
      && one("SELECT count(*) AS n FROM accounts WHERE email = ?1", email).n === 0);
    step("заказ — у продавца", one("SELECT count(*) AS n FROM orders WHERE id = ?1", bought).n === 1);
    checks.check("учётная запись: полный путь — регистрация → подтверждение → вход → «Мои покупки» → заказ по номеру → выход → сброс → смена → удаление",
      route.every((one) => one.startsWith("+")), route.join(" "));

    // Выключатель и с данными в базе: настройку сняли — адреса снова как
    // адрес, которого нет, и живая сессия не читается.
    await confirmed("buyer.one@example.com");
    const live = await signIn("buyer.one@example.com");
    const closedMe = await json(await call("me", { method: "GET", cookie: live.token, to: { ...env, ACCOUNTS: undefined } }));
    const closedOrder = await (await worker.fetch(new Request(`${ORIGIN}/api/order`, {
      method: "POST", body: JSON.stringify(orderBody),
      headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json", Cookie: `__Host-kv_session=${live.token}` },
    }), { ...env, ACCOUNTS: undefined }, ctx)).json();
    checks.check("учётная запись: выключили с учётными записями в базе — адреса как адрес, которого нет, а заказ с cookie — без учётной записи",
      live.token !== null && closedMe.status === 404 && closedMe.body === missing.body && typeof closedOrder.order === "string"
        && one("SELECT count(*) AS n FROM account_orders WHERE order_id = ?1", closedOrder.order).n === 0,
      `${closedMe.status} ${closedMe.body} ${JSON.stringify(closedOrder)}`);
    checks.check("учётная запись: сервису писем не ушло ни одного запроса", !bank.state.asked.some((one) => one.address.startsWith(MAIL)));
  } finally {
    globalThis.fetch = native;
    raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// --- Письма учётной записи (задача 179, сессия 3) ---
//
// Слова — у `letterWords`, отправка — у `mailer` функции сайта с секретами
// `EMAIL_ACCOUNT` и `EMAIL_TOKEN`. Сервис — подмена `fetch` с ответами того
// вида, что описывает Cloudflare (docs Email Service, «REST API»,
// 2026-12-22): настоящих писем отсюда не уходит. Отказ на чужой токен —
// `{"result":null,"success":false,"errors":[{"code":10000,…}]}`, 401 — сверен
// с живым API 2026-12-22.

/// Ответ сервиса писем: кому доставлено, отказано и что в очереди.
function mailed(result = {}, { status = 200, success = true, code = null } = {}) {
  return new Response(JSON.stringify({
    success, errors: code === null ? [] : [{ code, message: `email.sending.error.${code}` }], messages: [],
    result: result === null ? null : {
      message_id: "<id@kvartik.com>", delivered: [], permanent_bounces: [], queued: [], suppressed_recipients: [], ...result,
    },
  }), { status, headers: { "Content-Type": "application/json" } });
}

export async function letters(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-letters-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const { raw, d1: db } = await database();
  const ACCOUNT = "0123456789abcdef0123456789abcdef";
  const TOKEN = "not-a-real-token";
  const secrets = { EMAIL_ACCOUNT: ACCOUNT, EMAIL_TOKEN: TOKEN };
  const env = { ORDERS: db, ACCOUNTS: "test", ...secrets };
  const url = new URL(`${ORIGIN}/api/account/register`);
  const asked = [];
  // Ответ сервиса на следующий запрос — функцией от него.
  let answer = null;
  const taken = ({ body }) => mailed({ delivered: [body.to] });
  const native = globalThis.fetch;
  globalThis.fetch = async (address, init) => {
    const one = { address: String(address), init, body: JSON.parse(init.body) };
    asked.push(one);
    return (answer ?? taken)(one);
  };
  // Журнал функции: в нём не должно быть ни почты, ни ссылки, ни токена.
  const journal = [];
  const said = { log: console.log, error: console.error };
  const quiet = async (work) => {
    console.log = (...words) => journal.push(words.join(" "));
    console.error = console.log;
    try {
      return await work();
    } finally {
      Object.assign(console, said);
    }
  };
  const { t } = await import(pathToFileURL(path.join(REPO, "tools/browser/strings.mjs")).href);
  const PATHS = { hy: "/account/", ru: "/ru/account/", en: "/en/account/" };
  const LETTERLESS = ["deleted", "removed"];
  const secret = "S".repeat(43);
  const linkOf = (kind, lang) => (LETTERLESS.includes(kind) ? null
    : `https://kvartik.com${PATHS[lang]}${["confirm", "reset"].includes(kind) ? `#${kind}=${secret}` : ""}`);
  const TO = "buyer.letters@example.com";
  const every = site.LETTERS.flatMap((kind) => ["hy", "ru", "en"].map((lang) => ({ to: TO, kind, lang, link: linkOf(kind, lang) })));
  try {
    // Слова: каждый вид на каждом языке. Провалы — все разом.
    const wrong = [];
    const LETTER = { hy: /[\u0531-\u0587]/, ru: /[а-яё]/i, en: /[a-z]/i };
    for (const letter of every) {
      const name = `${letter.kind} ${letter.lang}`;
      const { subject, text, html } = site.letterWords(letter);
      const need = (what, ok) => { if (!ok) wrong.push(`${name}: ${what}`); };
      const links = (words) => words.match(/https?:\/\/[^\s"<]+/g) ?? [];
      const own = letter.link === null ? "" : letter.link;
      need("тема", subject.startsWith("Kvartik") && subject.length <= 78);
      need("в тексте не одна своя ссылка", links(text).join() === own);
      need("в HTML не одна своя ссылка", links(html).join() === own && (html.match(/<a /g) ?? []).length === (own ? 1 : 0));
      need("картинка, скрипт или чужой файл", !/<(img|script|link|iframe|video|object|svg)\b|\bsrc=|url\(|@import/i.test(html));
      need("подстановка не заполнена", !`${subject}${text}${html}`.includes("{}") && !text.includes("undefined"));
      need("язык HTML", html.startsWith("<!DOCTYPE html>") && html.includes(`<html lang="${letter.lang}">`));
      const words = text.replace(own, "").replaceAll("Kvartik", "");
      need("слова не на своём языке", LETTER[letter.lang].test(words)
        && Object.entries(LETTER).every(([lang, sign]) => lang === letter.lang || !sign.test(words)));
      // Текст и HTML говорят одно и то же, абзац в абзац.
      const plain = html.slice(html.indexOf("<body")).replace(/<a href="([^"]+)">([^<]+)<\/a>/, "$2\n$1").replace(/<\/p>\n/g, "\n\n")
        .replace(/<[^>]+>/g, "").replaceAll("&quot;", '"').replaceAll("&amp;", "&").trim();
      need("текст и HTML — разные слова", plain === text.trim());
      need("почта в словах", !text.includes("@") && !html.includes("@"));
      if (["confirm", "already", "warn"].includes(letter.kind)) need("нет слов о «Забыли пароль?»", text.includes(t("AccountForgot", letter.lang)));
    }
    checks.check("письма: шесть видов на трёх языках — тема, текст и HTML одними словами, ровно одна своя ссылка (у «удалена» — ни одной), без картинок, скриптов и почты; в «подтвердите», «уже есть» и «удалим» — «Забыли пароль?»",
      wrong.length === 0 && every.length === 18, wrong.join("; "));

    const thrown = (words) => { try { site.letterWords(words); return false; } catch { return true; } };
    checks.check("письма: письмо со ссылкой без неё и «удалена» со ссылкой не собираются, а знаки разметки в ссылке — текстом",
      thrown({ kind: "confirm", lang: "ru", link: null }) && thrown({ kind: "deleted", lang: "ru", link: "https://kvartik.com/" })
        && !site.letterWords({ kind: "reset", lang: "ru", link: 'https://kvartik.com/"><b>' }).html.includes('"><b>'));

    // Запрос сервису: каждое письмо — одним запросом, своими словами.
    const badCalls = [];
    for (const letter of every) {
      asked.length = 0;
      const sent = await quiet(() => site.mailer(env, url).send(letter));
      const [one] = asked;
      const words = site.letterWords(letter);
      if (sent !== true || asked.length !== 1 || one.address !== `${MAIL}client/v4/accounts/${ACCOUNT}/email/sending/send`
        || one.init.method !== "POST" || one.init.headers.Authorization !== `Bearer ${TOKEN}` || one.init.redirect !== "manual"
        || !(one.init.signal instanceof AbortSignal) || one.body.to !== TO || one.body.from.address !== "no-reply@kvartik.com"
        || one.body.subject !== words.subject || one.body.text !== words.text || one.body.html !== words.html
        || one.body.headers["Auto-Submitted"] !== "auto-generated"
        || Object.keys(one.body).sort().join() !== "from,headers,html,subject,text,to") badCalls.push(`${letter.kind} ${letter.lang}`);
    }
    checks.check("письма: каждое — одним запросом сервису: адрес, токен в заголовке, отправитель no-reply@kvartik.com, текст и HTML, без переадресаций",
      badCalls.length === 0, badCalls.join(", "));
    checks.check("письма: ушедшее письмо в журнал не пишется", journal.length === 0, journal.join(" | "));

    // Отказы: ни один не «ушло», и в журнале — только вид и числа.
    const confirmLetter = every.find((one) => one.kind === "confirm" && one.lang === "ru");
    const refusals = [
      ["400", () => mailed(null, { status: 400, success: false, code: 10202 }), false],
      ["401", () => mailed(null, { status: 401, success: false, code: 10101 }), false],
      ["403, адрес не подтверждён", () => mailed(null, { status: 403, success: false, code: 10208 }), false],
      ["429", () => mailed(null, { status: 429, success: false, code: 10004 }), null],
      ["500", () => mailed(null, { status: 500, success: false, code: 10002 }), null],
      ["500, а тело — об успехе", () => mailed({ delivered: [TO] }, { status: 500 }), null],
      ["503 страницей с почтой", () => new Response(`<html>${TO} ${confirmLetter.link}</html>`, { status: 503 }), null],
      ["200, адрес отвергнут", () => mailed({ permanent_bounces: [TO] }), false],
      ["200, адрес в списке отказов", () => mailed({ suppressed_recipients: [TO] }), false],
      ["200, адрес и принят, и отвергнут", () => mailed({ delivered: [TO], permanent_bounces: [TO] }), false],
      ["200, адрес и принят, и в списке отказов", () => mailed({ delivered: [TO], suppressed_recipients: [TO] }), false],
      ["200 без адресов", () => mailed(), false],
      ["200, а success — нет", () => mailed({ delivered: [TO] }, { success: false }), false],
      ["200 не JSON", () => new Response(`письмо ${TO}`, { status: 200 }), false],
      ["200 длиннее предела", () => new Response(JSON.stringify({ success: true, result: { delivered: [TO] }, pad: "x".repeat(20_000) }), { status: 200 }), false],
      ["переадресация", () => new Response(null, { status: 307, headers: { Location: "https://evil.example/" } }), false],
    ];
    const missed = [];
    for (const [name, reply, expected] of refusals) {
      asked.length = 0;
      answer = reply;
      const sent = await quiet(() => site.mailer(env, url).send(confirmLetter));
      if (sent !== expected || asked.length !== 1) missed.push(`${name}: ${sent}`);
    }
    answer = () => mailed({ queued: [TO] });
    if ((await quiet(() => site.mailer(env, url).send(confirmLetter))) !== true) missed.push("в очереди — ушло");
    checks.check("письма: отказ сервиса — и кодом, и адресу в ответе 200, и не тем телом — не «ушло»; занят или сбой — «сейчас не вышло»; в очереди — ушло",
      missed.length === 0, missed.join("; "));
    checks.check("письма: каждый отказ — строкой журнала с видом письма и числом ответа",
      journal.length === refusals.length && journal.every((line) => /^письмо «confirm» не отправлено: сервис ответил \d{3}(, код \d+)?$/.test(line)),
      journal.join(" | "));

    // Полный путь с сервисом писем: регистрация → подтверждение → вход →
    // сброс → смена → удаление, ссылки — из писем, что получил сервис.
    const after = [];
    const ctx = { waitUntil: (promise) => after.push(promise) };
    const settled = async () => { while (after.length > 0) await after.shift(); };
    const PRIVACY = /const PRIVACY = "([\d-]+)"/.exec(fs.readFileSync(workerFile, "utf8"))[1];
    const call = async (name, body, cookie = null, to = env, origin = ORIGIN) => {
      const response = await site.default.fetch(new Request(`${origin}/api/account/${name}`, {
        method: "POST", body: JSON.stringify(body),
        headers: { "Sec-Fetch-Site": "same-origin", Origin: origin, "Content-Type": "application/json",
          ...(cookie === null ? {} : { Cookie: `__Host-kv_session=${cookie}` }) },
      }), to, ctx);
      const got = { status: response.status, body: await response.text(), token: sessionOf(response) };
      await settled();
      return got;
    };
    const register = (email, to = env, origin = ORIGIN) => call("register", { email, password: "письма-пароль-1", lang: "ru", privacy: PRIVACY }, null, to, origin);
    const tokenIn = (kind) => new RegExp(`#${kind}=([A-Za-z0-9_-]{43})\\s`).exec(asked.at(-1)?.body.text ?? "")?.[1] ?? null;
    answer = null;
    asked.length = 0;
    journal.length = 0;
    const path_ = await quiet(async () => {
      const steps = [];
      const step = (name, ok) => { if (!ok) steps.push(name); };
      const first = await register(TO);
      step("регистрация", first.status === 200 && first.body === `{"sent":true}` && asked.length === 1 && asked[0].body.to === TO);
      step("подтверждение", (await call("confirm", { token: tokenIn("confirm") })).status === 200);
      step("занятая почта — «уже есть»", (await register(TO)).body === first.body && asked.length === 2
        && asked[1].body.subject === site.letterWords({ kind: "already", lang: "ru", link: "x" }).subject);
      const inside = await call("login", { email: TO, password: "письма-пароль-1" });
      step("вход", inside.status === 200 && inside.token !== null);
      await call("reset", { email: TO, lang: "en" });
      step("сброс — письмо", asked.length === 3 && asked[2].body.text.includes(`${ORIGIN}/en/account/#reset=`));
      step("сброс", (await call("reset/confirm", { token: tokenIn("reset"), password: "письма-пароль-2" })).status === 200);
      const again = await call("login", { email: TO, password: "письма-пароль-2" });
      step("смена", (await call("password", { current: "письма-пароль-2", password: "письма-пароль-3" }, again.token)).status === 200);
      // Сервис занят — «удалена» уходит со второго раза: почты в базе уже нет.
      let busy = true;
      answer = (one) => {
        if (!busy) return taken(one);
        busy = false;
        return mailed(null, { status: 503, success: false, code: 10100 });
      };
      const gone = await call("delete", { password: "письма-пароль-3" }, again.token);
      step("удаление — письмо со второго раза", gone.status === 200 && asked.length === 5 && asked[4].body.to === TO
        && asked[4].body.subject === site.letterWords({ kind: "deleted", lang: "ru", link: null }).subject);
      return steps;
    });
    checks.check("письма: полный путь с сервисом — регистрация → подтверждение → «уже есть» → вход → сброс → смена → удаление, ссылки — из писем",
      path_.length === 0, `${path_.join(", ")}; запросов ${asked.length}`);

    // Сервис отказал, занят, пропал или молчит: ответ страницы тот же,
    // учётная запись есть, и «отправить снова» шлёт письмо.
    const down = [];
    const timeout = AbortSignal.timeout;
    const waits = [];
    const troubles = [
      ["отказал", () => mailed(null, { status: 403, success: false, code: 10208 }), 1],
      ["занят", () => mailed(null, { status: 429, success: false, code: 10004 }), 1],
      ["пропал", () => { throw new TypeError(`fetch failed: ${TO}`); }, 1],
      ["молчит", ({ init }) => new Promise((_, fail) => init.signal.addEventListener("abort", () => fail(init.signal.reason))), 1],
    ];
    // Таймер `AbortSignal.timeout` Node процесс не держит, а ждать больше нечего.
    const alive = setInterval(() => {}, 1000);
    AbortSignal.timeout = (ms) => { waits.push(ms); return timeout.call(AbortSignal, 50); };
    for (const [index, [name, reply, times]] of troubles.entries()) {
      const email = `trouble${index}@example.com`;
      asked.length = 0;
      answer = reply;
      const got = await quiet(() => register(email));
      const kept = raw.prepare("SELECT confirmed FROM accounts WHERE email = ?1").get(email);
      if (got.status !== 200 || got.body !== `{"sent":true}` || kept?.confirmed !== null || asked.length !== times) {
        down.push(`${name}: ${got.status} ${got.body} ${JSON.stringify(kept)} запросов ${asked.length}`);
      }
      raw.exec("UPDATE letters SET at = at - 61000");
      answer = null;
      const again = await quiet(() => call("confirm/again", { email, lang: "hy" }));
      if (again.body !== `{"sent":true}` || asked.at(-1).body.to !== email || tokenIn("confirm") === null) down.push(`${name}: снова — ${again.body}`);
    }
    AbortSignal.timeout = timeout;
    clearInterval(alive);
    // Сброс, на котором сервис отказал: ссылка прошлого письма ещё действует,
    // а ушло новое — действует только его ссылка.
    const RESET = "trouble0@example.com";
    raw.prepare("UPDATE accounts SET confirmed = ?2 WHERE email = ?1").run(RESET, Date.now());
    answer = null;
    await quiet(() => call("reset", { email: RESET, lang: "ru" }));
    const older = tokenIn("reset");
    raw.exec("UPDATE letters SET at = at - 61000");
    answer = () => mailed(null, { status: 503, success: false, code: 10100 });
    await quiet(() => call("reset", { email: RESET, lang: "ru" }));
    const alone = await quiet(() => call("reset/confirm", { token: older, password: "письма-пароль-4" }));
    answer = null;
    raw.exec("UPDATE letters SET at = at - 61000");
    await quiet(() => call("reset", { email: RESET, lang: "ru" }));
    const former = tokenIn("reset");
    raw.exec("UPDATE letters SET at = at - 61000");
    await quiet(() => call("reset", { email: RESET, lang: "ru" }));
    const late = await quiet(() => call("reset/confirm", { token: former, password: "письма-пароль-5" }));
    const last = await quiet(() => call("reset/confirm", { token: tokenIn("reset"), password: "письма-пароль-5" }));
    checks.check("письма: сброс, на котором сервис отказал, ссылки прошлого письма не гасит, а ушедший — гасит",
      older !== null && alone.status === 200 && late.status === 400 && last.status === 200, `${alone.status} ${late.status} ${last.status}`);
    checks.check("письма: сервис отказал, занят, пропал или молчит — страница отвечает то же, учётная запись есть, «отправить снова» шлёт письмо",
      down.length === 0 && waits.length > 0 && waits.every((ms) => ms > 0 && ms <= 14_000), `${down.join("; ")} ждать ${waits.join()} мс`);

    // Сверка по расписанию — Worker `kvartik-orders`: письма «удалим»
    // и «удалена» — тем же сервисом, секреты — его собственные.
    const DAY = 24 * 3600_000;
    const T = Date.now();
    const cron = { ORDERS: db, ...secrets };
    raw.exec("DELETE FROM accounts");
    const row = raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, seen, confirmed, warned)
      VALUES (?1, ?2, 'h', 's', 'scrypt:16384:8:5:32', ?3, ?4, ?5, ?5, ?5, ?6)`);
    row.run("w".repeat(32), "warn@example.com", "hy", PRIVACY, T - 1070 * DAY, null);
    asked.length = 0;
    // Попытка записана до письма: ответ пропал бы — письмо не повторится.
    let triedBefore = null;
    answer = () => {
      triedBefore = raw.prepare("SELECT warn_tried FROM accounts WHERE email = 'warn@example.com'").get().warn_tried;
      return mailed({ suppressed_recipients: ["warn@example.com"] });
    };
    const refusedRun = await quiet(() => site.reconcile(cron, T));
    const unwarned = raw.prepare("SELECT warned FROM accounts WHERE email = 'warn@example.com'").get().warned;
    // Сверка идёт каждые пять минут, а неушедшее письмо — раз в семь дней.
    await quiet(() => site.reconcile(cron, T + 5 * 60_000));
    await quiet(() => site.reconcile(cron, T + 7 * DAY - 1));
    checks.check("письма: «удалим», которое не ушло, сверка повторяет через семь дней, а не каждые пять минут; попытка записана до письма",
      asked.length === 1 && triedBefore === T, `запросов ${asked.length}, ${triedBefore}`);
    answer = null;
    const warnedRun = await quiet(() => site.reconcile(cron, T + 7 * DAY));
    const warnBody = asked.at(-1).body;
    raw.exec("DELETE FROM accounts");
    row.run("r".repeat(32), "removed@example.com", "en", PRIVACY, T - 1100 * DAY, T - 31 * DAY);
    const removedRun = await quiet(() => site.reconcile(cron, T));
    const removedBody = asked.at(-1).body;
    checks.check("письма: сверка kvartik-orders шлёт «удалим через 30 дней» и «удалена» на языке учётной записи; сервис отверг адрес — отметки нет, и учётная запись не удалится",
      refusedRun.warned === 0 && unwarned === null && warnedRun.warned === 1 && warnBody.to === "warn@example.com"
        && warnBody.text.includes("https://kvartik.com/account/") && warnBody.html.includes('<html lang="hy">')
        && removedRun.removed === 1 && removedBody.to === "removed@example.com" && removedBody.html.includes('<html lang="en">')
        && !removedBody.text.includes("http"),
      `${JSON.stringify([refusedRun, unwarned, warnedRun, removedRun])} ${warnBody.to} ${removedBody.to}`);

    // «Удалена», которую сервис отверг, второй раз не шлётся: это не сбой, —
    // а остальные ждут следующей сверки: стёртому письма уже не послать.
    raw.exec("DELETE FROM accounts");
    row.run("r".repeat(32), "removed@example.com", "en", PRIVACY, T - 1100 * DAY, T - 31 * DAY);
    row.run("s".repeat(32), "waiting@example.com", "en", PRIVACY, T - 1099 * DAY, T - 31 * DAY);
    const deaf = await quiet(() => site.reconcile({ ORDERS: db }, T));
    checks.check("письма: писем слать нечем — предупреждённая учётная запись по сроку не удаляется",
      deaf.removed === 0 && raw.prepare("SELECT count(*) AS n FROM accounts").get().n === 2, JSON.stringify(deaf));
    asked.length = 0;
    answer = () => mailed(null, { status: 403, success: false, code: 10208 });
    const rejectedRun = await quiet(() => site.reconcile(cron, T));
    answer = null;
    checks.check("письма: «удалена», которую сервис отверг, — один запрос, без второго захода, а остальные ждут следующей сверки",
      rejectedRun.removed === 1 && asked.length === 1 && raw.prepare("SELECT count(*) AS n FROM accounts WHERE email = 'waiting@example.com'").get().n === 1,
      `${JSON.stringify(rejectedRun)} запросов ${asked.length}`);

    // Без секретов — и с одним из двух, и с пустым — не уходит ничего.
    const bare = [];
    for (const [name, own] of [
      ["без обоих", {}], ["без токена", { EMAIL_ACCOUNT: ACCOUNT }], ["без аккаунта", { EMAIL_TOKEN: TOKEN }],
      ["токен пуст", { ...secrets, EMAIL_TOKEN: "" }], ["аккаунт — не номер", { ...secrets, EMAIL_ACCOUNT: `${ACCOUNT}/../x` }],
    ]) {
      asked.length = 0;
      raw.exec("DELETE FROM accounts; DELETE FROM attempts");
      const got = await quiet(() => register("bare@example.com", { ORDERS: db, ACCOUNTS: "on", ...own }, "https://kvartik.com"));
      row.run("w".repeat(32), "warn@example.com", "hy", PRIVACY, T - 1070 * DAY, null);
      const run = await quiet(() => site.reconcile({ ORDERS: db, ...own }, T));
      if (asked.length !== 0 || got.body !== `{"sent":true}` || run.warned !== 0) bare.push(`${name}: запросов ${asked.length}, ${got.body}, ${run.warned}`);
    }
    checks.check("письма: без секретов EMAIL_ACCOUNT и EMAIL_TOKEN — и без одного — наружу не уходит ничего, а страница отвечает то же",
      bare.length === 0, bare.join("; "));

    // Список писем проверок сильнее секретов: окажись они у проверки, письмо
    // всё равно останется в нём.
    asked.length = 0;
    const outbox = [];
    await quiet(() => site.mailer({ ...secrets, OUTBOX: outbox }, url).send(confirmLetter));
    checks.check("письма: у проверки со списком писем и с секретами наружу не уходит ничего", asked.length === 0 && outbox.length === 1);

    // Всё, что функция написала в журнал за эти проверки.
    const leaks = journal.filter((line) => /@|#confirm|#reset|https?:/.test(line) || line.includes(TOKEN) || line.includes(ACCOUNT));
    checks.check("письма: ни почты, ни ссылки, ни токена — в журнале ни строкой", journal.length > 0 && leaks.length === 0, leaks.slice(0, 3).join(" | "));
  } finally {
    globalThis.fetch = native;
    raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// --- Предел писем «подтвердите почту» за сутки (задача 179) ---

/// Регистрация и «отправить снова» — вместе не больше 200 просьб за сутки на
/// весь сайт (решение человека 2026-12-23): дальше — отказ до записи и письма,
/// одинаковый для любой почты, — а сброс пароля, вход и удаление работают, и
/// продавцу об этом — одно письмо в сутки. Часы — свои: сутки проходят без
/// ожидания. Двести просьб — попытками в базе, а не двумястами хэшами: каждую
/// из них функция пишет одной и той же строкой.
export async function signups(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-signups-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const PRIVACY = /const PRIVACY = "([\d-]+)"/.exec(fs.readFileSync(workerFile, "utf8"))[1];
  const SELLER = /const SELLER_EMAIL = "([^"]+)"/.exec(fs.readFileSync(workerFile, "utf8"))[1];
  const [MIN, HOUR, DAY] = [60_000, 3600_000, 24 * 3600_000];
  const native = globalThis.fetch;
  globalThis.fetch = async (address) => { throw new Error(`проверка пошла в сеть: ${address}`); };
  const clock = Date.now;
  const T = clock();
  let now = T;
  Date.now = () => now;
  const bases = [];
  /// Своя база и ящик на каждую проверку.
  const place = async () => {
    const { raw, d1: db } = await database();
    bases.push(raw);
    const outbox = [];
    const env = { ORDERS: db, ACCOUNTS: "test", OUTBOX: outbox };
    const after = [];
    const ctx = { waitUntil: (promise) => after.push(promise) };
    const settled = async () => { while (after.length > 0) await after.shift(); };
    const asked = [];
    const prepare = db.prepare;
    db.prepare = (sql) => { asked.push(sql); return prepare(sql); };
    const call = async (name, body, cookie = null) => {
      asked.length = 0;
      const response = await site.default.fetch(new Request(`${ORIGIN}/api/account/${name}`, {
        method: "POST", body: JSON.stringify(body),
        headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json",
          ...(cookie === null ? {} : { Cookie: `__Host-kv_session=${cookie}` }) },
      }), env, ctx);
      const got = { status: response.status, body: await response.text(), token: sessionOf(response), after: response.headers.get("Retry-After") };
      await settled();
      // Что видит вызывающий, и что функция спросила у базы.
      return { ...got, seen: JSON.stringify([got.status, got.body, [...response.headers].sort(), asked]) };
    };
    const at = {
      raw, env, outbox, call,
      one: (sql, ...args) => raw.prepare(sql).get(...args),
      register: (email) => call("register", { email, password: "предел-пароль-1", lang: "ru", privacy: PRIVACY }),
      again: (email) => call("confirm/again", { email, lang: "ru" }),
      reset: (email) => call("reset", { email, lang: "ru" }),
      confirm: (email) => call("confirm", { token: linkToken(at.letters("confirm", email).at(-1), "confirm") }),
      letters: (kind, to) => outbox.filter((one) => one.kind === kind && (to === undefined || one.to === to)),
      /// `count` просьб вида `kind`, все — `ago` назад.
      fill: (kind, count, ago) => {
        const add = raw.prepare("INSERT INTO attempts (kind, at) VALUES (?1, ?2)");
        for (let i = 0; i < count; i += 1) add.run(kind, now - ago);
      },
      told: () => outbox.filter((one) => one.to === SELLER && one.words !== undefined).map((one) => one.words),
      run: () => site.reconcile(env, now),
    };
    return at;
  };
  try {
    const at = await place();
    // Двое до предела: почта одного подтверждена, другого — ещё нет.
    await at.register("known@example.com");
    const confirmed = (await at.confirm("known@example.com")).status;
    await at.register("waiting@example.com");
    now += 2 * MIN;
    at.fill("register", 197, HOUR);
    await at.run();
    const quiet = at.told().length;
    const last = await at.register("last@example.com");
    await at.run();
    checks.check("предел писем: двухсотое «подтвердите» за сутки уходит, и продавцу писать ещё не о чем",
      confirmed === 200 && last.status === 200 && last.body === `{"sent":true}` && at.letters("confirm", "last@example.com").length === 1
        && at.one("SELECT count(*) AS n FROM attempts WHERE kind = 'register'").n === 200 && quiet === 0 && at.told().length === 0,
      `${last.status} ${last.body} ${at.one("SELECT count(*) AS n FROM attempts").n} ${at.told().length}`);

    now += 11 * MIN;
    const before = [at.outbox.length, at.one("SELECT count(*) AS n FROM accounts").n, at.one("SELECT count(*) AS n FROM tokens").n].join();
    const refused = [];
    for (const email of ["new@example.com", "waiting@example.com", "known@example.com", "last@example.com"]) {
      refused.push([`регистрация ${email}`, await at.register(email)], [`снова ${email}`, await at.again(email)]);
    }
    const [, sample] = refused[0];
    const strange = refused.filter(([, got]) => got.status !== 429 || got.body !== `{"error":"full"}` || got.after !== "86400" || got.seen !== sample.seen);
    checks.check("предел писем: двести первая просьба — отказ «full» до записи и письма: у новой почты, неподтверждённой и подтверждённой, у регистрации и «отправить снова» — один и тот же, и вопросы к базе одни",
      strange.length === 0 && refused.length === 8
        && before === [at.outbox.length, at.one("SELECT count(*) AS n FROM accounts").n, at.one("SELECT count(*) AS n FROM tokens").n].join(),
      `${strange.map(([name, got]) => `${name}: ${got.seen}`).join("; ")} ${before} → ${at.outbox.length}`);
    // Ошибка в самой просьбе по-прежнему называется своим словом.
    const short = await at.call("register", { email: "new@example.com", password: "коротко", lang: "ru", privacy: PRIVACY });

    // Предел — на письма «подтвердите», а не на учётные записи: сброс, вход,
    // смена и удаление подтверждённой, и сброс неподтверждённой — как были.
    const steps = [];
    const step = (name, ok) => { if (!ok) steps.push(name); };
    step("пароль короче — «password»", short.status === 400 && short.body === `{"error":"password"}`);
    step("сброс", (await at.reset("known@example.com")).status === 200 && at.letters("reset", "known@example.com").length === 1);
    step("новый пароль", (await at.call("reset/confirm", { token: linkToken(at.letters("reset", "known@example.com").at(-1), "reset"), password: "предел-пароль-2" })).status === 200);
    step("сброс неподтверждённой", (await at.reset("waiting@example.com")).status === 200 && at.letters("reset", "waiting@example.com").length === 1);
    const inside = await at.call("login", { email: "known@example.com", password: "предел-пароль-2" });
    step("вход", inside.status === 200 && inside.token !== null);
    step("смена пароля", (await at.call("password", { current: "предел-пароль-2", password: "предел-пароль-3" }, inside.token)).status === 200);
    step("удаление с письмом", (await at.call("delete", { password: "предел-пароль-3" }, inside.token)).status === 200 && at.letters("deleted", "known@example.com").length === 1);
    step("подтвердить почту прежней ссылкой", (await at.confirm("last@example.com")).status === 200);
    step("регистрация всё ещё закрыта", (await at.register("new@example.com")).body === `{"error":"full"}`);
    checks.check("предел писем: регистрация закрыта, а сброс пароля, вход, смена, удаление с письмом и ссылка прежнего письма работают",
      steps.length === 0, steps.join(", "));

    // Сутки — скользящие, и сверка просьб раньше срока не забывает: место
    // появляется ровно через сутки после первых просьб.
    at.raw.exec("INSERT INTO attempts (kind, at) VALUES ('login', 0)");
    now = T + 2 * MIN - HOUR + DAY - 1;
    await at.run();
    const early = await at.register("new@example.com");
    const kept = at.one("SELECT count(*) AS n FROM attempts WHERE kind = 'register'").n;
    const logins = at.one("SELECT count(*) AS n FROM attempts WHERE kind = 'login'").n;
    now += 1;
    await at.run();
    const left = at.one("SELECT count(*) AS n FROM attempts WHERE kind = 'register'").n;
    const open = await at.register("new@example.com");
    checks.check("предел писем: место появляется через сутки после первых просьб, а до того их не забывает и сверка; попытки входа она убирает, как прежде",
      early.body === `{"error":"full"}` && kept === 200 && logins === 0 && left === 3 && open.status === 200 && at.letters("confirm", "new@example.com").length === 1,
      `${early.body} ${kept} ${logins} ${left} ${open.status}`);

    // Предел за десять минут — прежний и со своим словом; кончились оба —
    // страница говорит «завтра», а не «через десять минут».
    const crowd = await place();
    crowd.fill("register", 30, MIN);
    const busy = await crowd.register("crowd@example.com");
    crowd.fill("register", 170, HOUR);
    const both = await crowd.again("crowd@example.com");
    // Последнее место — одно и для двоих разом.
    const race = await place();
    race.fill("register", 199, HOUR);
    const raced = (await Promise.all([race.register("a@example.com"), race.register("b@example.com")])).map((got) => got.status).sort().join();
    checks.check("предел писем: тридцать за десять минут — прежний «busy»; кончились оба предела — «full»; последнее место из двух просьб разом берёт одна",
      busy.status === 429 && busy.body === `{"error":"busy"}` && busy.after === "600" && both.body === `{"error":"full"}` && raced === "200,429"
        && race.one("SELECT count(*) AS n FROM accounts").n === 1, `${busy.body} ${both.body} ${raced}`);

    // Сбросом предел не обойти: учётные записи на выдуманные почты уже есть,
    // и по пять писем в день каждой слал бы он.
    const flood = await place();
    for (const email of ["first@example.com", "second@example.com", "real@example.com"]) await flood.register(email);
    await flood.confirm("real@example.com");
    flood.fill("reset", 199, HOUR);
    // Сверка прежних просьб не забывает: они считаются за сутки.
    await flood.run();
    const allowed = await flood.reset("first@example.com");
    const silent = await flood.reset("second@example.com");
    const unknown = await flood.reset("nobody@example.com");
    const real = await flood.reset("real@example.com");
    checks.check("предел писем: просьб сброса за сутки больше двухсот — письмо только подтверждённой учётной записи, а ответ у всех один",
      flood.letters("reset", "first@example.com").length === 1 && flood.letters("reset", "second@example.com").length === 0
        && flood.letters("reset", "real@example.com").length === 1
        && [allowed, silent, unknown, real].every((got) => got.status === 200 && got.body === `{"sent":true}` && got.after === null),
      `${flood.letters("reset").map((one) => one.to).join()} ${[allowed, silent, unknown, real].map((got) => got.body).join()}`);

    // Продавцу — одно письмо в сутки, сколько бы раз ни отказали: сверка
    // каждые пять минут, отказ — каждый час.
    now = T;
    const shop = await place();
    const hours = async (from, to, refuse = true) => {
      for (now = from; now < to; now += 5 * MIN) {
        if (refuse && (now - from) % HOUR === 0) {
          shop.raw.exec("DELETE FROM attempts");
          shop.fill("register", 200, HOUR);
          await shop.register("new@example.com");
        }
        await shop.run();
      }
    };
    await hours(T, T + DAY);
    const day = shop.told().length;
    const [letter] = shop.told();
    await hours(T + DAY, T + 2 * DAY);
    const next = shop.told().length;
    // Отказов больше нет — и писем тоже.
    await hours(T + 2 * DAY, T + 4 * DAY, false);
    const calm = shop.told().length;
    checks.check("предел писем: продавцу — одно письмо в сутки, со словами, что закрыто, что работает и что делать; нет отказов — нет и писем",
      day === 1 && next === 2 && calm === 2 && letter.subject === "Kvartik: регистрация на сайте закрыта до завтра"
        && ["200 раз", "без учётной записи", "Что сделать. ", "одно в сутки", "«Письма продавцу»"].every((words) => letter.text.includes(words))
        && !/@|undefined|null|http/.test(`${letter.subject}${letter.text}${letter.html}`), `${day} ${next} ${calm} ${JSON.stringify(letter)}`);

    // Письмо не уходит — повтор реже и реже, а через сутки шлётся уже ничего:
    // регистрация давно открыта.
    now = T;
    const deaf = await place();
    const tries = [];
    deaf.outbox.refuse = (one) => { if (one.to === SELLER) tries.push(Math.round((now - T) / HOUR)); return one.to === SELLER; };
    deaf.fill("register", 200, HOUR);
    await deaf.register("new@example.com");
    for (; now < T + 3 * DAY; now += 5 * MIN) await deaf.run();
    // Наутро сервис ожил, а регистрация закрыта снова: письмо — сразу, а не через
    // восемь часов вчерашней паузы. Ушло оно на три часа позже отказа — и
    // следующее не раньше чем через сутки после него, а не после отказа.
    now = T;
    const late = await place();
    const sent = [];
    let works = false;
    late.outbox.refuse = (one) => {
      if (one.to === SELLER && works) sent.push(Math.round((now - T) / HOUR));
      return one.to === SELLER && !works;
    };
    for (; now < T + 80 * HOUR; now += 30 * MIN) {
      works = now >= T + 27 * HOUR && now < T + 80 * HOUR;
      if (now >= T + 24 * HOUR || now === T) {
        late.raw.exec("DELETE FROM attempts");
        late.fill("register", 200, HOUR);
        await late.register("new@example.com");
      }
      await late.run();
    }
    // И без сервиса писем сверка идёт, а повод виден в журнале.
    now = T;
    const mute = await place();
    mute.fill("register", 200, HOUR);
    await mute.register("new@example.com");
    const said = [];
    const logs = console.error;
    console.error = (line) => said.push(String(line));
    const bare = await site.reconcile({ ORDERS: mute.env.ORDERS }, now);
    console.error = logs;
    checks.check("предел писем: письмо продавцу не уходит — повтор через 1, 2, 4 и 8 часов, а через сутки — ни одного; без секретов — строка журнала",
      tries.join() === "0,1,3,7,15,23" && bare.told === 0 && said.length === 1 && said[0].includes("поводов 1"), `${tries.join()} ${said.join(" | ")}`);
    checks.check("предел писем: новый день — письмо продавцу без вчерашней паузы, а следующее — не раньше чем через сутки после ушедшего",
      sent.join() === "27,51,75", sent.join());

    // Запрос инструкции: кто регистрировался за сутки — доменами, без почт.
    const query = await place();
    now = clock();
    for (const email of ["a@mail.example", "b@mail.example", "c@shop.example", "d@shop.example"]) await query.register(email);
    for (const email of ["c@shop.example", "d@shop.example"]) await query.confirm(email);
    // У одного из подтверждённых — два заказа: считается учётная запись.
    for (const id of ["1".repeat(32), "2".repeat(32)]) {
      query.raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, amount, lang, terms, gateway, state)
        VALUES (?1, ?2, ?2, '${TIN}', 'standard', 2400000, 'ru', '${TERMS}', 'epg.example', 'paid')`).run(id, now);
      query.raw.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, (SELECT id FROM accounts WHERE email = 'c@shop.example'), ?2)").run(id, now);
    }
    query.raw.prepare("UPDATE accounts SET created = ?1 WHERE email = 'b@mail.example'").run(now - 2 * DAY);
    const listed = query.raw.prepare(manual("Регистрации за сутки")).all();
    checks.check("инструкция человеку (deploy.md): «Регистрации за сутки» — сколько учётных записей с каждого домена, сколько подтверждено и сколько с заказом, без почт",
      JSON.stringify(listed.map((one) => ({ ...one })).sort((a, b) => a.domain.localeCompare(b.domain)))
        === JSON.stringify([{ domain: "mail.example", accounts: 1, confirmed: 0, with_orders: 0 }, { domain: "shop.example", accounts: 2, confirmed: 2, with_orders: 1 }]),
      JSON.stringify(listed));
  } finally {
    Date.now = clock;
    globalThis.fetch = native;
    for (const raw of bases) raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// --- Письма продавцу о заказах, которым нужен человек (задача 180) ---

/// Запрос инструкции человеку из `.claude/rules/features/deploy.md` — блок SQL
/// с заголовком `-- <name>`: проверка исполняет ровно то, что вставит человек.
function manual(name) {
  const text = fs.readFileSync(path.join(REPO, ".claude/rules/features/deploy.md"), "utf8").replaceAll("\r\n", "\n");
  const found = [...text.matchAll(/```sql\n([\s\S]*?)```/g)].map(([, sql]) => sql).filter((sql) => sql.trim().startsWith(`-- ${name}\n`));
  if (found.length !== 1) throw new Error(`в deploy.md запросов «${name}»: ${found.length}`);
  return found[0];
}

/// Письма продавцу (`tellSeller`): каждый повод — ровно одно, обычная покупка
/// — ни одного; повтор неушедшего, предел за сутки, сбой кассы — одним
/// письмом, без секретов — ни письма, ни отметки, и ни одного сбоя сверки.
/// Время — параметром сверки: сутки проходят без ожидания. Письма — в список
/// (`OUTBOX`), а запрос сервису — подменой `fetch`.
export async function seller(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-seller-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  // Боевой класс: шлюз заказа боевой, сайт свой, ключ сервера — пары 08…08.
  const seed = "08".repeat(32);
  const pair = await crypto.subtle.importKey("pkcs8", Buffer.from(`302e020100300506032b657004220420${seed}`, "hex"), { name: "Ed25519" }, true, ["sign"]);
  const known = Buffer.from((await crypto.subtle.exportKey("jwk", pair)).x, "base64url").toString("hex");
  let text = fs.readFileSync(copy, "utf8");
  for (const [from, to] of [[/const LIVE_GATEWAYS = \[[^\]]*\];/g, `const LIVE_GATEWAYS = ["epg.example"];`],
    [/const SERVER_PUBLIC = (?:null|"[0-9a-f]{64}");/g, `const SERVER_PUBLIC = "${known}";`],
    [/const SITE = "kvartik\.com";/g, `const SITE = "kvartik.example";`]]) {
    if ((text.match(from) ?? []).length !== 1) throw new Error(`в _worker.js нет «${from.source}» ровно один раз`);
    text = text.replace(from, to);
  }
  fs.writeFileSync(path.join(work, "live.mjs"), text);
  const live = await import(pathToFileURL(path.join(work, "live.mjs")).href);
  const SELLER = /const SELLER_EMAIL = "([^"]+)"/.exec(text)[1];

  const native = globalThis.fetch;
  const said = { log: console.log, error: console.error };
  const journal = [];
  const MIN = 60_000;
  const HOUR = 60 * MIN;
  const DAY = 24 * HOUR;
  const T = Date.now();
  const bases = [];
  let keys = 0;
  /// Своя база, банк, касса и ящик на каждую проверку: отметки соседних
  /// не мешают. `module` — функция сайта, `key` — ключ кассы.
  const place = async ({ module = site, names } = {}) => {
    const { raw, d1: db } = await database(names);
    bases.push(raw);
    const bank = gateway();
    // Касса помнится функцией по ключу: у каждой проверки ключ свой.
    keys += 1;
    const outbox = [];
    const env = { ORDERS: db, EPG_URL: EPG, EPG_USER: "test-user", EPG_PASSWORD: "не-настоящий-пароль", VCR_KEY: `sandbox-seller-${keys}`,
      LICENSE_KEY: seed, OUTBOX: outbox };
    const register = desk();
    bank.state.vcr = register;
    bank.state.register = () => ({ errorCode: 0, orderId: crypto.randomUUID(), formUrl: "https://epg.example/pay" });
    bank.state.status = (params) => {
      const order = raw.prepare("SELECT * FROM orders WHERE bank_id = ?1").get(params.orderId ?? "");
      return order ? status(order, 2) : undefined;
    };
    const quiet = async (act) => {
      globalThis.fetch = bank.fetch;
      console.log = (...words) => journal.push(words.join(" "));
      console.error = console.log;
      try { return await act(); } finally { Object.assign(console, said); globalThis.fetch = native; }
    };
    const after = [];
    const ctx = { waitUntil: (promise) => after.push(promise) };
    const at = {
      raw, db, env, bank, outbox, register,
      row: (id) => raw.prepare("SELECT * FROM orders WHERE id = ?1").get(id),
      put: (id, fields = {}) => {
        const o = { created: T - HOUR, changed: T - HOUR, plan: "standard", seats: null, amount: 2_400_000, state: "paid", bank_id: crypto.randomUUID(),
          paid: T - HOUR, checked: T - HOUR, license: "AEADW-ТОТ-САМЫЙ-КЛЮЧ", receipt: "issued", receipt_url: "https://vcr.am/r/1/s",
          receipt_error: null, receipt_sent: null, sale_id: null, bank_status: 2, action_code: 0, gateway: "epg.example", buyer_tin: FIRM, ...fields };
        const columns = Object.keys(o);
        raw.prepare(`INSERT INTO orders (id, tin, lang, terms, ${columns.join(", ")}) VALUES (?, '${TIN}', 'ru', '${TERMS}', ${columns.map(() => "?").join(", ")})`)
          .run(id, ...columns.map((name) => o[name]));
        return id;
      },
      run: (now) => quiet(() => module.reconcile(env, now)),
      page: async (address, init) => {
        const answer = await quiet(() => module.default.fetch(new Request(`${ORIGIN}${address}`, init), env, ctx));
        await quiet(async () => { while (after.length > 0) await after.shift(); });
        return answer;
      },
      subjects: () => outbox.map((one) => one.words.subject),
    };
    return at;
  };
  /// Сверка каждые пять минут от `from` до `to`.
  const every5 = async (at, from, to) => { for (let now = from; now <= to; now += 5 * MIN) await at.run(now); };
  const id = (letter) => `0${letter}234567`.padEnd(32, letter);
  try {
    // Обычная покупка: заказ, банк, ключ, чек — и сутки сверок без письма.
    {
      const at = await place();
      const made = await at.page("/api/order", { method: "POST", body: JSON.stringify({ tin: TIN, buyer_tin: FIRM, plan: "standard", lang: "ru", terms: TERMS }),
        headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json" } });
      const { order } = await made.json();
      await at.page(`/api/order/${order}/back`);
      const page = await (await at.page(`/api/order/${order}`)).json();
      await every5(at, T, T + 3 * HOUR);
      await at.run(T + 2 * DAY);
      checks.check("письма продавцу: обычная покупка — ключ и чек на месте, и ни одного письма и отметки",
        typeof page.key === "string" && typeof page.receipt?.url === "string" && !("receipt_stuck" in page) && at.outbox.length === 0
          && at.raw.prepare("SELECT count(*) AS n FROM notices").get().n === 0, `${JSON.stringify(page)} ${at.subjects().join(" | ")}`);
    }

    // Каждый повод — ровно одно письмо, в срок и со своими словами. Рядом
    // стоят здоровые заказы: о них — ни слова.
    const KEY_TEXT = "AEADW-ТОТ-САМЫЙ-КЛЮЧ";
    const reasons = [
      ["mismatch", { state: "mismatch", license: null, paid: null, receipt: "none", receipt_url: null }, "оплата не сошлась", ["orderStatus 2", "actionCode 0"]],
      ["stale", { state: "stale", license: null, paid: null, receipt: "none", receipt_url: null, created: T - 4 * DAY, bank_status: 1, action_code: -100 },
        "банк не дал ответа об оплате", ["трое суток", "orderStatus 1", "actionCode -100", "верните его в сверку"]],
      ["stale другого шлюза", { state: "stale", license: null, paid: null, receipt: "none", receipt_url: null, gateway: "old.example", bank_status: null, action_code: null },
        "банк не дал ответа об оплате", ["другого шлюза (old.example)", "Ответа банка в заказе нет", "выдайте ключ и чек сами"]],
      ["no_key", { license: null, paid: T - 10 * MIN }, "оплачен, а ключ не забрали", ["не вернулся со страницы банка"]],
      ["no_receipt", { receipt: "tax_wait", receipt_url: null, paid: T - 60 * MIN, sale_id: "5122" },
        "чека нет больше часа", ["ՊԵԿ чек ещё не принял", "Номер продажи у VCR: 5122"]],
      ["stuck", { receipt: "stuck", receipt_url: null, receipt_error: "409 [src_409] Buyer <b>TIN</b>\n01234567 not found.", sale_id: "5123", receipt_sent: T - 30 * MIN },
        "чек не выписан", ["Ответ VCR: 409 [src_409] Buyer <b>TIN</b> 01234567 not found.", "Номер продажи у VCR: 5123"]],
    ];
    const wrong = [];
    for (const [name, fields, subject, words] of reasons) {
      const at = await place();
      // Опрос продажи, которую ՊԵԿ ещё не принял.
      at.bank.state.vcr = (call) => (/^sales\/\d+$/.test(call.path) ? { status: 200, body: { srcStatus: "pending", receiptUrl: null } } : at.register(call));
      const order = at.put(id("a"), fields);
      at.put(id("b"));
      at.put(id("c"), { state: "declined", license: null, paid: null, receipt: "none", receipt_url: null, changed: T });
      at.put(id("d"), { state: "refunded", license: null, receipt: "none", receipt_url: null });
      // За мгновение до срока письма нет.
      const early = fields.paid !== undefined && fields.paid !== null ? (await at.run(T - 1), at.outbox.length) : 0;
      const before = JSON.stringify(at.row(order));
      const done = await at.run(T);
      const first = at.outbox.length;
      await every5(at, T + 5 * MIN, T + 3 * HOUR);
      for (let day = 1; day <= 5; day += 1) await at.run(T + day * DAY);
      const [letter] = at.outbox;
      const parts = letter === undefined ? [] : Object.values(letter.words);
      const all = parts.join("\n");
      const miss = [
        [`писем ${at.outbox.length}, а до срока ${early}, первой сверкой ${first}`, at.outbox.length === 1 && early === 0 && first === 1 && done.told === 1],
        ["кому", letter?.to === SELLER && letter.lang === "ru" && letter.link === null],
        ["тема", letter?.words.subject === `Kvartik: заказ 0a234567\u00a0— ${subject}`],
        ["день и сумма", letter?.words.text.includes("Заказ 0a234567 от ") && /от \d\d\.\d\d\.\d{4}, 24\u00a0000\u00a0֏\./.test(letter.words.text)],
        ["слова", words.every((one) => letter?.words.text.includes(one))],
        ["что делать", letter?.words.text.includes("Что сделать. ") && letter.words.text.includes(".claude/rules/features/deploy.md, «Письма продавцу»")],
        ["лишнее", ![order, order.slice(0, 9), KEY_TEXT, at.row(order).bank_id, "@", "http", "undefined", "null"].some((secret) => all.includes(secret))],
        ["разметка в чужих словах", !letter?.words.html.includes("<b>")],
        ["заказ сменился", name === "no_receipt" || JSON.stringify(at.row(order)) === before],
      ].filter(([, ok]) => !ok).map(([what]) => what);
      if (miss.length > 0) wrong.push(`${name}: ${miss.join("; ")} — ${at.subjects().join(" | ")}`);
    }
    checks.check("письма продавцу: mismatch, stale, ключа нет 10 минут, чека нет час и «stuck» — ровно по одному за пять суток сверок; начало номера, день, сумма, ответ банка или VCR, что делать — и ни целого номера, ни ключа, ни почты",
      wrong.length === 0 && reasons.length === 6, wrong.join("; "));

    // Два повода одного заказа — два письма, по одному за сверку.
    {
      const at = await place();
      at.put(id("a"), { license: null, receipt: "stuck", receipt_url: null });
      const counts = [];
      for (const now of [T, T + 5 * MIN, T + 10 * MIN, T + 5 * HOUR]) { await at.run(now); counts.push(at.outbox.length); }
      checks.check("письма продавцу: у заказа два повода — два письма, «ключ не забрали» — вторым, и за одну сверку — не больше одного",
        counts.join() === "1,2,2,2" && new Set(at.subjects()).size === 2 && at.subjects()[0].endsWith("чек не выписан"), `${counts.join()} ${at.subjects().join(" | ")}`);
    }

    // Почему ключа нет, говорит сама выдача: нет секрета, чужая пара, банк
    // молчит, — и второй раз ту же причину не пишет.
    {
      const held = [];
      for (const [name, secret, words, silent] of [
        ["нет секрета", undefined, "нет секрета LICENSE_KEY", false],
        ["чужая пара", "07".repeat(32), "не той пары", false],
        ["банк молчит", seed, "банк не подтвердил оплату ещё раз", true],
      ]) {
        const at = await place({ module: live });
        at.env.LICENSE_KEY = secret;
        const order = at.put(id("a"), { license: null, paid: T - 9 * MIN });
        at.bank.state.down = silent;
        for (let i = 0; i < 3; i += 1) await at.page(`/api/order/${order}`);
        at.bank.state.down = false;
        await at.run(T);
        const none = at.outbox.length;
        await at.run(T + MIN);
        await at.run(T + 6 * MIN);
        if (none !== 0 || at.outbox.length !== 1 || !at.outbox[0].words.text.includes(words)) held.push(`${name}: ${none} ${at.outbox.map((one) => one.words.text.slice(0, 300)).join(" | ")}`);
        // Исправили — страница выдаёт ключ, и письма больше нет.
        at.env.LICENSE_KEY = seed;
        at.raw.exec("UPDATE orders SET checked = 0");
        const fixed = await (await at.page(`/api/order/${order}`)).json();
        await at.run(T + 2 * HOUR);
        if (typeof fixed.key !== "string" || at.outbox.length !== 1) held.push(`${name}: после починки ${JSON.stringify(fixed)} ${at.outbox.length}`);
        // Исправилось раньше десяти минут — письма нет вовсе.
        at.raw.exec("UPDATE notices SET sent = NULL, tried = NULL");
        await at.run(T + 3 * HOUR);
        if (at.outbox.length !== 1) held.push(`${name}: ключ выдан, а письмо ушло`);
      }
      checks.check("письма продавцу: почему ключа нет — нет секрета, не та пара, банк молчит — сказано словами; исправили — ключ выдан, второго письма нет",
        held.length === 0, held.join("; "));
      // А на адресе проверки настоящего ключа и не бывает: это не сбой.
      const preview = await place({ module: live });
      preview.env.LICENSE_KEY = undefined;
      const order = preview.put(id("a"), { license: null, paid: T - MIN });
      globalThis.fetch = preview.bank.fetch;
      await live.default.fetch(new Request(`https://3f2a.kvartik.pages.dev/api/order/${order}`), preview.env, { waitUntil() {} });
      globalThis.fetch = native;
      checks.check("письма продавцу: на адресе проверки ключа и не бывает — причиной это не записано",
        preview.raw.prepare("SELECT count(*) AS n FROM notices").get().n === 0);
    }

    // «Не забрали», а потом открыли — и сервер ключа не выдал: это другой
    // повод, и о нём — своё письмо.
    {
      const at = await place({ module: live });
      at.env.LICENSE_KEY = undefined;
      const order = at.put(id("a"), { license: null });
      await at.run(T);
      await at.page(`/api/order/${order}`);
      await every5(at, T + 5 * MIN, T + 3 * HOUR);
      checks.check("письма продавцу: «ключ не забрали», а потом сервер его не выдал — второе письмо, с причиной",
        at.outbox.length === 2 && at.subjects()[0].endsWith("ключ не забрали") && at.outbox[1].words.text.includes("нет секрета LICENSE_KEY"), at.subjects().join(" | "));
    }

    // Не ушло: заказ и чеки идут своим чередом, повтор — через час, ушло —
    // больше не шлётся.
    {
      const at = await place();
      at.put(id("a"), { receipt: "stuck", receipt_url: null });
      const waiting = at.put(id("b"), { receipt: "none", receipt_url: null, paid: T - MIN });
      let tries = 0;
      let works = false;
      at.outbox.refuse = () => { tries += 1; return !works; };
      const done = await at.run(T);
      const kept = [done.told, done.receipts, at.row(waiting).receipt, tries];
      await every5(at, T + 5 * MIN, T + 59 * MIN);
      const hour = tries;
      await at.run(T + 60 * MIN);
      const again = tries;
      works = true;
      await every5(at, T + 65 * MIN, T + 4 * HOUR);
      checks.check("письма продавцу: не ушло — сверка и чек соседнего заказа идут, повтор не чаще раза в час, а ушедшее больше не шлётся",
        kept.join() === "0,1,issued,1" && hour === 1 && again === 2 && tries === 3 && at.outbox.length === 1, `${kept.join()} ${hour} ${again} ${tries} ${at.outbox.length}`);
    }

    // Сервис писем не берёт их сутки: попытки — через час, а дальше вдвое
    // реже, до восьми часов, и в пределе за сутки — не больше двадцати поводов.
    {
      const at = await place();
      const tries = [];
      at.put(id("a"), { receipt: "stuck", receipt_url: null });
      let now = T;
      at.outbox.refuse = () => { tries.push(Math.round((now - T) / HOUR)); return true; };
      for (; now < T + 32 * HOUR; now += 5 * MIN) await at.run(now);
      const many = await place();
      for (let i = 0; i < 25; i += 1) many.put(`${i.toString(16).padStart(8, "0")}${"e".repeat(24)}`, { receipt: "stuck", receipt_url: null });
      let asked = 0;
      many.outbox.refuse = () => { asked += 1; return true; };
      await every5(many, T, T + 20 * HOUR);
      // Касса не чинится сутками, письмо о ней не уходит, а потом новый сбой:
      // о нём — без прежней паузы в восемь часов.
      const till = await place();
      const held = [];
      till.put(id("a"), { receipt: "none", receipt_url: null, paid: T - MIN });
      till.outbox.refuse = () => { held.push(1); return true; };
      till.bank.state.vcr = () => ({ status: 401, body: { error: "Invalid API key" } });
      await every5(till, T, T + 8 * HOUR);
      const first = held.length;
      till.raw.exec("UPDATE notices SET seen = seen - 7200000");
      await every5(till, T + 8 * HOUR + 5 * MIN, T + 9 * HOUR);
      checks.check("письма продавцу: сервис не берёт — попытки через 1, 2, 4 и 8 часов, и неудачные считаются в предел за сутки, а новый сбой кассы прежней паузы не ждёт",
        tries.join() === "0,1,3,7,15,23,31" && asked <= 25 && first === 4 && held.length === 5, `${tries.join()} ${asked} ${first} ${held.length}`);
    }

    // Общий предел: двадцать пять чеков разом — двадцать писем за сутки,
    // двадцатое говорит, что последнее; остальные — на следующие сутки.
    {
      const at = await place();
      for (let i = 0; i < 25; i += 1) at.put(`${i.toString(16).padStart(8, "0")}${"e".repeat(24)}`, { receipt: "stuck", receipt_url: null, receipt_sent: T - HOUR + i });
      await every5(at, T, T + 5 * HOUR);
      const day = at.outbox.length;
      const last = at.outbox.map((one) => one.words.text.includes("последнее за сутки: их не больше 20"));
      await at.run(T + 23 * HOUR);
      const still = at.outbox.length;
      await every5(at, T + DAY + 5 * MIN, T + DAY + 8 * HOUR);
      checks.check("письма продавцу: предел — двадцать за сутки, и двадцатое говорит, что оно последнее; остальные приходят на следующие, и каждый заказ — один раз",
        day === 20 && last.indexOf(true) === 19 && last.filter(Boolean).length === 1 && still === 20 && at.outbox.length === 25
          && new Set(at.subjects()).size === 25, `${day} ${last.indexOf(true)} ${still} ${at.outbox.length}`);
    }

    // Касса: одно письмо на сбой, а не на заказ, — и на каждый вид сбоя.
    {
      const refused = (status) => () => ({ status, body: { error: "Invalid API key", code: "bad_key" } });
      const only = (path, answer) => (at) => (call) => (call.path === path ? answer : at.register(call));
      const kinds = [
        ["ключ не принят, 401", site, () => refused(401), "401 [bad_key] Invalid API key"],
        ["касса закрыта, 403", site, () => refused(403), "403 [bad_key] Invalid API key"],
        ["кассиров не даёт", site, only("cashiers", { status: 403, body: { error: "closed" } }), "403 closed"],
        ["нет кассира", site, only("cashiers", { status: 200, body: [] }), "у кассы нет кассира"],
        ["нет отдела", site, only("departments", { status: 200, body: [{ internalId: 1, taxRegime: "vat" }] }), "у кассы нет отдела с налогом с оборота (turnover_tax)"],
        ["касса не та", live, (at) => at.register, "ключ — кассы sandbox, а настоящим заказам нужна production"],
        ["продажу не берёт", site, (at) => (call) => (call.method === "POST" ? refused(403)() : at.register(call)), "403 [bad_key] Invalid API key"],
      ];
      const miss = [];
      for (const [name, module, broken, words] of kinds) {
        const at = await place({ module });
        const orders = [];
        for (const letter of "abcdef") orders.push(at.put(id(letter), { receipt: "none", receipt_url: null, paid: T - 30 * MIN }));
        at.bank.state.vcr = broken(at);
        const done = await at.run(T);
        const first = at.outbox.length;
        // Касса отказала одному — остальные своих отправок не тратят.
        const posts = at.bank.state.sold.filter((call) => call.method === "POST").length;
        if (posts > 1) miss.push(`${name}: отправок за сверку ${posts}`);
        await every5(at, T + 5 * MIN, T + 2 * HOUR);
        const letter = at.outbox[0]?.words;
        const own = at.subjects().filter((one) => one === "Kvartik: касса VCR не выписывает чеки").length;
        const rest = at.subjects().filter((one) => one.includes("чека нет больше часа")).length;
        // Продажи, которых касса не берёт десять раз, — уже «stuck»: это
        // заказы, которые руками, и о каждом — своё письмо.
        const stuck = orders.filter((order) => at.row(order).receipt === "stuck").length;
        if (first !== 1 || done.told !== 1 || own !== 1 || rest !== 0 || at.outbox.length !== 1 + at.subjects().filter((one) => one.includes("чек не выписан")).length
          || !letter?.text.includes(`Причина: ${words}.`) || letter.text.includes("Заказ 0") || (name !== "продажу не берёт" && (stuck !== 0 || at.outbox.length !== 1))) {
          miss.push(`${name}: ${first} ${own} ${rest} ${stuck} ${at.subjects().join(" | ")} ${letter?.text.slice(0, 260)}`);
        }
        if (name !== "ключ не принят, 401") continue;
        // Починили — чеки выписались сами; новый сбой на другой день — новое.
        at.bank.state.vcr = at.register;
        at.raw.exec("UPDATE orders SET receipt_checked = NULL");
        await every5(at, T + 2 * HOUR + 5 * MIN, T + 3 * HOUR + 30 * MIN);
        const issued = orders.filter((order) => at.row(order).receipt === "issued").length;
        const quietAfter = at.outbox.length;
        at.env.VCR_KEY = "sandbox-seller-new";
        at.bank.state.vcr = broken(at);
        at.put(id("9"), { receipt: "none", receipt_url: null, paid: T + DAY - MIN });
        await every5(at, T + DAY, T + DAY + HOUR);
        if (issued !== 6 || quietAfter !== 1 || at.outbox.length !== 2 || at.subjects()[1] !== at.subjects()[0]) {
          miss.push(`после починки: чеков ${issued}, писем ${quietAfter}, после нового сбоя ${at.outbox.length} ${at.subjects().join(" | ")}`);
        }
      }
      checks.check("письма продавцу: касса не принимает ключ, закрыта, без кассира или отдела, не та — одно письмо на сбой при шести ждущих заказах, без «чека нет» о каждом; заработала — чеки выписались, новый сбой — новое письмо",
        miss.length === 0 && kinds.length === 7, miss.join("; "));
      // О кассе — раньше, чем о заказах; а не ушло письмо и касса уже
      // работает — шлётся о заказах, а о ней нет.
      const order = [];
      for (const refuse of [false, true]) {
        const at = await place();
        for (const letter of "abc") at.put(id(letter), { receipt: "stuck", receipt_url: null });
        at.put(id("d"), { receipt: "none", receipt_url: null, paid: T - MIN });
        at.bank.state.vcr = refused(401);
        if (refuse) at.outbox.refuse = () => true;
        await at.run(T);
        delete at.outbox.refuse;
        at.bank.state.vcr = at.register;
        await every5(at, T + 5 * MIN, T + 5 * HOUR);
        order.push(at.subjects().map((one) => (one.includes("касса") ? "касса" : "чек")).join());
      }
      checks.check("письма продавцу: о кассе — раньше заказов; не ушло, а касса уже работает — о ней не шлётся",
        order.join(" | ") === "касса,чек,чек,чек | чек,чек,чек", order.join(" | "));
      // Ключ истёк, а ждут только продажи, которые касса уже взяла: она
      // отвечает 401 на опрос и на список — это тоже сбой кассы.
      const polled = [];
      for (const [name, fields] of [["опрос", { receipt: "tax_wait", sale_id: "6200" }], ["список", { receipt: "unclear", receipt_key: "k-1" }]]) {
        const at = await place();
        const sent = { receipt_url: null, receipt_sent: T - 20 * MIN, paid: T - 20 * MIN, ...fields };
        at.put(id("a"), sent);
        at.bank.state.vcr = (call) => (/^sales(\/|\?)/.test(call.path) ? { status: 200, body: { srcStatus: "pending", data: [], hasMore: true } } : at.register(call));
        await at.run(T - 5 * MIN);
        at.bank.state.vcr = refused(401);
        await every5(at, T, T + 3 * HOUR);
        if (at.subjects().join() !== "Kvartik: касса VCR не выписывает чеки") polled.push(`${name}: ${at.subjects().join(" | ")}`);
      }
      checks.check("письма продавцу: ключ кассы истёк, а ждут только взятые ею продажи — письмо о кассе, а не о каждом чеке",
        polled.length === 0, polled.join("; "));
      // VCR просто молчит — это не сбой кассы, а чек без ответа: через час
      // о каждом заказе.
      const silent = await place();
      silent.put(id("a"), { receipt: "none", receipt_url: null, paid: T });
      silent.bank.state.vcr = () => undefined;
      await every5(silent, T, T + 55 * MIN);
      const early = silent.outbox.length;
      await every5(silent, T + HOUR, T + 3 * HOUR);
      checks.check("письма продавцу: VCR молчит — письма о кассе нет, а о заказе — одно, через час",
        early === 0 && silent.subjects().join() === "Kvartik: заказ 0a234567\u00a0— чека нет больше часа", `${early} ${silent.subjects().join(" | ")}`);
    }

    // Без секретов писем: ни запроса, ни отметки, строка журнала без номера,
    // а сверка и чеки — как были. Появились секреты — письмо уходит сервисом.
    {
      const at = await place();
      const { OUTBOX, ...bare } = at.env;
      const order = at.put(id("a"), { receipt: "stuck", receipt_url: null });
      const waiting = at.put(id("b"), { receipt: "none", receipt_url: null, paid: T - MIN });
      at.env = bare;
      const asked = [];
      let busy = false;
      const call = at.bank.fetch;
      at.bank.fetch = async (address, init) => {
        if (!String(address).startsWith(MAIL)) return call(address, init);
        asked.push({ address: String(address), init, body: JSON.parse(init.body) });
        return busy ? mailed(null, { status: 503, success: false, code: 10100 }) : mailed({ delivered: [SELLER] });
      };
      const quiet = async (env, now) => {
        globalThis.fetch = at.bank.fetch;
        console.log = (...words) => journal.push(words.join(" "));
        console.error = console.log;
        try { return await site.reconcile(env, now); } finally { Object.assign(console, said); globalThis.fetch = native; }
      };
      const from = journal.length;
      const done = await quiet(bare, T);
      const line = journal.slice(from).filter((one) => one.startsWith("продавцу: "));
      const marks = at.raw.prepare("SELECT count(*) AS n FROM notices").get().n;
      const secrets = { ...bare, EMAIL_ACCOUNT: "0123456789abcdef0123456789abcdef", EMAIL_TOKEN: "not-a-real-token" };
      const none = asked.length;
      const told = await quiet(secrets, T + 5 * MIN);
      await quiet(secrets, T + 2 * HOUR);
      const [one] = asked;
      const sent = asked.length;
      // Сервис занят — один запрос за сверку, без второго захода: повтор есть
      // у самой сверки, через час.
      busy = true;
      at.put(id("c"), { receipt: "stuck", receipt_url: null });
      await quiet(secrets, T + 3 * HOUR);
      checks.check("письма продавцу: сервис писем занят — один запрос за сверку", asked.length === sent + 1, `${asked.length - sent}`);
      checks.check("письма продавцу: без секретов писем — ни запроса, ни отметки, строка журнала без номера заказа, а чек соседнего выписан; с секретами — одно письмо тем же сервисом",
        done.told === 0 && done.receipts === 1 && at.row(waiting).receipt === "issued" && marks === 0 && none === 0
          && line.length === 1 && line[0].includes("поводов 1") && !line[0].includes(order.slice(0, 8))
          && told.told === 1 && sent === 1 && one.address.endsWith("/email/sending/send") && one.body.to === SELLER
          && one.body.from.address === "no-reply@kvartik.com" && one.body.subject.includes("заказ 0a234567") && one.init.redirect === "manual"
          && Object.keys(one.body).sort().join() === "from,headers,html,subject,text,to",
        `${JSON.stringify(done)} ${marks} ${none} ${line.join(" | ")} ${JSON.stringify(told)} ${sent}`);
    }

    // Две сверки разом — одно письмо: повод берёт одна.
    {
      const at = await place();
      at.put(id("a"), { receipt: "stuck", receipt_url: null });
      globalThis.fetch = at.bank.fetch;
      const both = await Promise.all([site.reconcile(at.env, T), site.reconcile(at.env, T + 1)]);
      globalThis.fetch = native;
      checks.check("письма продавцу: две сверки разом — одно письмо",
        at.outbox.length === 1 && both.map((one) => one.told).sort().join() === "0,1", `${at.outbox.length} ${JSON.stringify(both)}`);
    }

    // Отметок нет вовсе (миграция не легла) или база отметок упала — сверка,
    // чеки и страница заказа работают.
    {
      const at = await place({ names: migrations().filter((name) => !name.startsWith("0006_")) });
      const order = at.put(id("a"), { receipt: "none", receipt_url: null, paid: T - MIN });
      const keyless = at.put(id("b"), { license: null, paid: T - 2 * HOUR });
      const done = await at.run(T);
      at.bank.state.down = true;
      const page = await at.page(`/api/order/${keyless}`);
      checks.check("письма продавцу: таблицы отметок нет — сверка, чек и страница заказа без ключа работают, письма нет",
        done.receipts === 1 && at.row(order).receipt === "issued" && !("told" in done) && at.outbox.length === 0 && page.status === 200,
        `${JSON.stringify(done)} ${page.status}`);
    }

    // Миграция: прежние заказы — те же, а удалённый по сроку заказ уносит
    // свои отметки.
    {
      const at = await place({ names: migrations().filter((name) => !name.startsWith("0006_")) });
      for (const letter of "abc") at.put(id(letter), { receipt: letter === "a" ? "stuck" : "issued" });
      const before = JSON.stringify(at.raw.prepare("SELECT * FROM orders ORDER BY id").all());
      migrate(at.raw, migrations().filter((name) => name.startsWith("0006_")));
      const same = JSON.stringify(at.raw.prepare("SELECT * FROM orders ORDER BY id").all()) === before;
      await at.run(T);
      const marked = at.raw.prepare("SELECT order_id, reason FROM notices").all();
      at.raw.prepare("DELETE FROM orders WHERE id = ?1").run(id("a"));
      checks.check("письма продавцу: миграция прежних заказов не меняет, а отметка уходит вместе с заказом",
        same && marked.length === 1 && marked[0].order_id === id("a") && marked[0].reason === "stuck"
          && at.raw.prepare("SELECT count(*) AS n FROM notices").get().n === 0, `${same} ${JSON.stringify(marked)}`);
    }

    // Десять отправок, и ответа последней не видели: сначала сверка списка —
    // VCR мог её принять, и чек, отправленный продавцом заново, стал бы вторым.
    {
      const miss = [];
      for (const [name, accepted] of [["принята", true], ["её нет", false]]) {
        const at = await place();
        const order = at.put(id("a"), { receipt: "resubmit", receipt_url: null, paid: T - 20 * MIN, sale_id: "7000" });
        at.raw.prepare("UPDATE orders SET receipt_tries = 9 WHERE id = ?1").run(order);
        let key = null;
        at.bank.state.vcr = (call) => {
          if (call.method === "POST") { key = call.idempotency; return { status: 504, text: "<html>504</html>" }; }
          if (call.path.startsWith("sales?")) {
            return { status: 200, body: { data: accepted ? [{ id: 7001, comment: key, srcStatus: "accepted", receiptUrl: "https://vcr.am/r/7001/s" }] : [], hasMore: false } };
          }
          return at.register(call);
        };
        await at.run(T);
        const sending = at.row(order);
        await at.run(T + MIN);
        const after = at.row(order).receipt;
        await every5(at, T + 5 * MIN, T + 3 * HOUR);
        const last = at.row(order);
        const posts = at.bank.state.sold.filter((call) => call.method === "POST").length;
        if (sending.receipt !== "sending" || sending.sale_id !== null || after !== "unclear" || posts !== 1
          || (accepted ? last.receipt !== "issued" || at.outbox.length !== 0 : last.receipt !== "stuck" || at.outbox.length !== 1)) {
          miss.push(`${name}: ${sending.receipt} ${sending.sale_id} ${after} ${last.receipt} отправок ${posts}, писем ${at.outbox.length}`);
        }
      }
      checks.check("чек: десятая отправка без ответа — сначала сверка списка, а «stuck» — только когда продажи там нет; номер прежней продажи с новым ключом уходит",
        miss.length === 0, miss.join("; "));
      const at = await place();
      const order = at.put(id("a"), { receipt: "none", receipt_url: null, paid: T - MIN, buyer_tin: "ՀՎՀՀ" });
      await at.run(T);
      checks.check("чек: ՀՎՀՀ чека в базе — не ՀՎՀՀ: продажа не уходит, отправка не тратится",
        at.bank.state.sold.every((call) => call.method !== "POST") && at.row(order).receipt_tries === 0, JSON.stringify(at.row(order)));
    }

    // Инструкция человеку: запросы из `deploy.md` — те, что исполняет он.
    {
      const miss = [];
      const need = (what, ok) => { if (!ok) miss.push(what); };
      const own = (sql, order) => sql.replaceAll("01234567", order.slice(0, 8));
      const at = await place();
      const other = at.put(id("b"), { receipt: "stuck", receipt_url: null });
      const list = at.put(id("a"), { state: "mismatch", license: null, receipt: "none", receipt_url: null });
      at.put(id("c"));
      const listed = at.raw.prepare(manual("Заказы, которым нужен человек")).all();
      need(`список: ${JSON.stringify(listed)}`, listed.map((one) => one.number).sort().join() === "0a234567,0b234567" && listed.every((one) => one.amount === 24000));
      const page = at.raw.prepare(own(manual("Адрес страницы заказа"), other)).all();
      need(`адрес: ${JSON.stringify(page)}`, page.length === 1 && page[0].page === `https://kvartik.com/ru/buy/order/#${other}`);
      at.raw.exec(own(manual("Деньги вернули"), list));
      need("деньги вернули", at.row(list).state === "refunded" && at.row(other).state === "paid");
      // Чек заново: на другой ՀՎՀՀ, частному лицу и тот же самый — и каждый
      // раз одна новая продажа с новым ключом повтора.
      for (const [name, query, change, buyer] of [
        ["другой ՀՎՀՀ", "Чек заново на другой ՀՎՀՀ", (sql) => sql.replace("ՀՎՀՀ' AS", `${TIN}' AS`), { type: "business_entity", tin: TIN }],
        ["частному лицу", "Чек заново на другой ՀՎՀՀ", (sql) => sql.replace("ՀՎՀՀ' AS", "individual' AS"), { type: "individual" }],
        ["тот же", "Чек заново тому же", (sql) => sql, { type: "business_entity", tin: FIRM }],
      ]) {
        const one = await place();
        const rejected = () => ({ status: 409, body: { error: "SRC 31: buyer TIN not found", pending: { type: "sale", id: 6100, mayResubmit: false } } });
        one.bank.state.vcr = (call) => (call.method === "POST" ? rejected() : one.register(call));
        const order = one.put(id("a"), { receipt: "none", receipt_url: null, paid: T - MIN });
        await one.run(T);
        const stuck = one.row(order);
        await every5(one, T + 5 * MIN, T + HOUR);
        const sales = () => one.bank.state.sold.filter((call) => call.method === "POST");
        const alone = sales().length;
        const letters = one.outbox.length;
        const answer = await (await one.page(`/api/order/${order}`)).json();
        need(`${name}: «stuck» ${stuck.receipt} продаж ${alone} писем ${letters}`, stuck.receipt === "stuck" && alone === 1 && letters === 1);
        need(`${name}: страница ${JSON.stringify(answer)}`, answer.receipt === null && answer.receipt_stuck === true && typeof answer.key === "string"
          && !/SRC|409|6100/.test(JSON.stringify(answer)));
        // Снова отказ — снова письмо; потом чек.
        one.raw.exec(own(change(manual(query)), order));
        await one.run(T + 2 * HOUR);
        await every5(one, T + 2 * HOUR + 5 * MIN, T + 4 * HOUR);
        need(`${name}: отвергнут снова — продаж ${sales().length}, писем ${one.outbox.length}`, sales().length === 2 && one.outbox.length === 2);
        one.bank.state.vcr = one.register;
        one.raw.exec(own(change(manual(query)), order));
        await every5(one, T + 5 * HOUR, T + 7 * HOUR);
        const listed = at.raw.prepare(manual("Заказы, которым нужен человек")).all()[0];
        need(`список называет ключ повтора и на кого чек: ${JSON.stringify(listed)}`, "receipt_key" in listed && listed.receipt_for === FIRM);
        const last = sales().at(-1);
        const after = await (await one.page(`/api/order/${order}`)).json();
        need(`${name}: чек ${JSON.stringify(last?.body.buyer)}, продаж ${sales().length}, писем ${one.outbox.length}, страница ${JSON.stringify(after)}`,
          sales().length === 3 && JSON.stringify(last.body.buyer) === JSON.stringify(buyer) && one.outbox.length === 2
            && new Set(sales().map((call) => call.idempotency)).size === 3 && one.row(order).license === stuck.license
            && typeof after.receipt?.url === "string" && !("receipt_stuck" in after) && after.buyer_tin === (buyer.tin ?? null));
      }
      // Заглушку не заменили — запрос не меняет ничего.
      const still = JSON.stringify(at.row(other));
      for (const name of ["Чек уже есть: вписать ссылку", "Чек заново на другой ՀՎՀՀ"]) at.raw.exec(own(manual(name), other));
      for (const name of ["Чек заново тому же", "Вернуть заказ в сверку", "Деньги вернули"]) at.raw.exec(manual(name));
      need("незаменённая заглушка меняет заказ", JSON.stringify(at.row(other)) === still);
      at.raw.exec(own(manual("Чек уже есть: вписать ссылку"), other).replace("vcr.am/r/…", "vcr.am/r/7/s"));
      const linked = await (await at.page(`/api/order/${other}`)).json();
      need(`ссылка: ${JSON.stringify(linked.receipt)}`, linked.receipt?.url === "https://vcr.am/r/7/s" && !("receipt_stuck" in linked));
      const old = at.put(id("d"), { state: "stale", license: null, paid: null, receipt: "none", receipt_url: null, created: T - 4 * DAY });
      at.raw.exec(own(manual("Вернуть заказ в сверку"), old));
      const back = await (await at.page(`/api/order/${old}`)).json();
      need(`в сверку: ${JSON.stringify(back)}`, back.state === "paid" && typeof back.key === "string" && at.row(old).receipt === "issued");
      checks.check("инструкция человеку (deploy.md): список, адрес страницы, чек заново — на другой ՀՎՀՀ, частному лицу и прежнему, — вписать ссылку, вернуть в сверку и «деньги вернули» делают, что обещано; чек заново — одна новая продажа, а снова отвергнутый — новое письмо",
        miss.length === 0, miss.join("; "));
    }

    // Деньги за оплаченный заказ вернули: запросы раздела «Чек возврата».
    {
      const miss = [];
      const need = (what, ok) => { if (!ok) miss.push(what); };
      const own = (sql, what) => sql.replaceAll("01234567", what);
      const find = manual("Заказ для возврата");
      const back = manual("Деньги за оплаченный заказ вернули");
      const NEXT = new Date(T + 700 * DAY).toISOString().slice(0, 10);
      const keyed = { key_by: "test", key_issued: "2026-12-04", key_until: NEXT };
      const at = await place();
      const first = at.put(id("a"), { ...keyed, sale_id: "7001", receipt_key: "ключ-повтора" });
      const other = at.put(id("b"), { ...keyed, plan: "pro", seats: 12, amount: 14_400_000 });
      const found = at.raw.prepare(own(find, first.slice(0, 8))).all();
      need(`найти по номеру: ${JSON.stringify(found)}`, found.length === 1 && found[0].number === first.slice(0, 8) && found[0].amount === 24000
        && found[0].state === "paid" && found[0].has_key === 1 && found[0].key_until === NEXT && found[0].receipt === "issued" && found[0].sale_id === "7001"
        && found[0].receipt_key === "ключ-повтора" && found[0].receipt_url === "https://vcr.am/r/1/s");
      for (const tin of [TIN, FIRM]) need(`найти по ՀՎՀՀ ${tin}`, at.raw.prepare(own(find, tin)).all().length === 2);
      const still = JSON.stringify([at.row(first), at.row(other)]);
      at.raw.exec(back);
      need("незаменённая заглушка меняет заказ", JSON.stringify([at.row(first), at.row(other)]) === still);
      at.raw.exec(own(back, first.slice(0, 8)));
      const gone = at.row(first);
      need(`отметка: ${gone.state} ${gone.key_until}`, gone.state === "refunded" && gone.key_until === null && typeof gone.license === "string"
        && gone.receipt === "issued" && gone.sale_id === "7001" && at.row(other).state === "paid" && at.row(other).key_until === NEXT);
      const page = await (await at.page(`/api/order/${first}`)).json();
      need(`страница: ${JSON.stringify(page)}`, page.state === "refunded" && !("key" in page) && !("receipt" in page));
      // Следующая покупка на тот же ՀՎՀՀ — год со дня оплаты, а не после
      // возвращённого.
      const later = at.put(id("c"), { license: null, paid: T - MIN, checked: T - MIN });
      await at.page(`/api/order/${later}`);
      need(`новый ключ до ${at.row(later).key_until}`, typeof at.row(later).license === "string" && at.row(later).key_until < NEXT);
      // Ключа ещё нет, а деньги просят назад: отмеченному страница ключа не
      // выдаст, хотя банк до письма отвечает «оплачен», — а чек у него есть,
      // и возврат по нему выписать можно.
      const held = await place();
      const waiting = held.put(id("a"), { license: null, checked: null, sale_id: "7002" });
      held.raw.exec(own(back, waiting.slice(0, 8)));
      const closed = await (await held.page(`/api/order/${waiting}`)).json();
      const seen = held.raw.prepare(own(find, waiting.slice(0, 8))).all()[0];
      need(`без ключа: ${JSON.stringify(closed)} ${JSON.stringify(seen)}`, closed.state === "refunded" && held.row(waiting).license === null
        && seen.has_key === 0 && seen.receipt === "issued" && seen.sale_id === "7002");
      // Возврат без чека: сверка его больше не выпишет и письма не пошлёт,
      // а исход чека неизвестен — заказ прежний.
      for (const receipt of ["none", "resubmit", "stuck"]) {
        const one = await place();
        const order = one.put(id("a"), { receipt, receipt_url: null, paid: T - 2 * HOUR });
        one.raw.exec(own(back, order.slice(0, 8)));
        await every5(one, T, T + 3 * HOUR);
        await one.run(T + 40 * DAY);
        need(`${receipt}: ${one.row(order)?.state}, продаж ${one.bank.state.sold.length}, писем ${one.outbox.length}`,
          one.row(order)?.state === "refunded" && one.bank.state.sold.every((call) => call.method !== "POST") && one.outbox.length === 0);
      }
      for (const receipt of ["sending", "tax_wait", "unclear"]) {
        const one = await place();
        const order = one.put(id("a"), { receipt, receipt_url: null });
        one.raw.exec(own(back, order.slice(0, 8)));
        need(`${receipt}: отмечен, пока исход чека неизвестен`, one.row(order).state === "paid");
      }
      checks.check("инструкция человеку (deploy.md): «Чек возврата» — заказ находится по номеру и по ՀՎՀՀ, отметка возврата снимает ключ и чек со страницы, новых чеков и писем нет, следующий ключ — не от возвращённого года, а заказ с неизвестным исходом чека не меняется",
        miss.length === 0, miss.join("; "));
    }

    // Чек, отправленный заново рукой, ՊԵԿ не берёт: письмо «чека нет» — через
    // час после письма о «stuck», а не с первой же сверкой, — и одно.
    {
      const at = await place();
      const order = at.put(id("a"), { receipt: "stuck", receipt_url: null, paid: T - 5 * HOUR, receipt_sent: T - 4 * HOUR });
      at.bank.state.vcr = (call) => (call.method === "POST" ? { status: 502, body: { error: "SRC", pending: { id: 6300, mayResubmit: false } } }
        : call.path === "sales/6300" ? { status: 200, body: { srcStatus: "pending" } } : at.register(call));
      await at.run(T);
      at.raw.exec(manual("Чек заново тому же").replaceAll("01234567", order.slice(0, 8)));
      await every5(at, T + 5 * MIN, T + 55 * MIN);
      const soon = at.outbox.length;
      await every5(at, T + HOUR, T + 5 * HOUR);
      checks.check("письма продавцу: чек, отправленный заново рукой, ждёт ՊԵԿ — «чека нет» одним письмом и через час, а не сразу",
        soon === 1 && at.outbox.length === 2 && at.subjects()[1].endsWith("чека нет больше часа"), `${soon} ${at.subjects().join(" | ")}`);
    }

    // Бюджет Workers Free: сверка с пятнадцатью заказами, тремя чеками новой
    // кассой и письмом — не больше 50 подзапросов.
    {
      const at = await place();
      for (let i = 0; i < 20; i += 1) {
        at.put(`7${i.toString(16).padStart(31, "0")}`, { state: "registered", license: null, paid: null, receipt: "none", receipt_url: null, checked: null });
      }
      for (let i = 0; i < 5; i += 1) at.put(`8${i.toString(16).padStart(31, "0")}`, { receipt: "none", receipt_url: null, paid: T - MIN });
      at.put(id("a"), { receipt: "stuck", receipt_url: null });
      at.bank.state.status = () => ({ errorCode: "7", errorMessage: "System error" });
      let queries = 0;
      const plain = at.db.prepare;
      at.env.ORDERS = { ...at.db, prepare: (sql) => { queries += 1; return plain(sql); } };
      const done = await at.run(T);
      const used = queries + at.bank.state.asked.length + at.bank.state.sold.length + at.outbox.length;
      checks.check("письма продавцу: сверка под завязку с письмом — не больше 50 подзапросов",
        done.checked === 15 && done.receipts === 3 && done.told === 1 && used <= 50, `${JSON.stringify(done)} ${used}`);
    }

    const leaks = journal.filter((line) => line.includes("@") || line.includes("not-a-real-token") || /AEADW/.test(line));
    checks.check("письма продавцу: ни почты, ни ключа, ни токена — в журнале ни строкой", journal.length > 0 && leaks.length === 0, leaks.slice(0, 3).join(" | "));
  } finally {
    Object.assign(console, said);
    globalThis.fetch = native;
    for (const raw of bases) raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// --- Сервис писем отказывает покупателям (задача 180, решение человека 2026-12-23) ---

/// Отказ письму покупателя не из-за его адреса — 429, 401, 403, 404 и 409
/// (docs Cloudflare, Email Service, «REST API», сверено 2026-12-23) — повод
/// письма продавцу (`mail`): одно в сутки, с числами ответа, что они значат и
/// что сделать, — а почты покупателя, её хэша, ссылки и токена нет ни в письме,
/// ни в базе, ни в журнале. Отказ из-за адреса и сбой сервиса поводом не
/// считаются, отказ письму самому продавцу — тоже. Сайт — свой домен
/// с `ACCOUNTS` = `on`: у проверочной базы сверки нет. Часы — свои; сервис
/// писем — подмена `fetch`: настоящих писем отсюда не уходит.
export async function refusals(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-refusals-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const source = fs.readFileSync(workerFile, "utf8");
  const PRIVACY = /const PRIVACY = "([\d-]+)"/.exec(source)[1];
  const SELLER = /const SELLER_EMAIL = "([^"]+)"/.exec(source)[1];
  const OWN = "https://kvartik.com";
  const secrets = { EMAIL_ACCOUNT: "0123456789abcdef0123456789abcdef", EMAIL_TOKEN: "not-a-real-token" };
  const SUBJECT = "Kvartik: сервис писем отказывает покупателям";
  const PASSWORD = "отказы-пароль-1";
  const [MIN, HOUR, DAY] = [60_000, 3600_000, 24 * 3600_000];
  const native = globalThis.fetch;
  const clock = Date.now;
  const T = clock();
  let now = T;
  Date.now = () => now;
  const said = { log: console.log, error: console.error };
  const journal = [];
  const bases = [];
  const refuse = (status, code) => () => mailed(null, { status, success: false, code });
  const taken = (one) => mailed({ delivered: [one.body.to] });
  // Хэш пароля — один на все учётные записи проверок: он и стоит времени.
  const { salt, hash, params } = await site.hashed(PASSWORD);
  /// Своя база на каждую проверку. `buyers` и `shop` — ответ сервиса письму
  /// покупателя и продавцу: функцией от запроса.
  const place = async (names) => {
    const { raw, d1: db } = await database(names);
    bases.push(raw);
    const at = { raw, db, buyers: taken, shop: taken, sent: [], env: { ORDERS: db, ACCOUNTS: "on", ...secrets }, cron: { ORDERS: db, ...secrets } };
    const fetch = async (address, init) => {
      if (!String(address).startsWith(MAIL)) throw new Error(`проверка пошла в сеть: ${address}`);
      const one = { init, body: JSON.parse(init.body), at: now };
      at.sent.push(one);
      return (one.body.to === SELLER ? at.shop : at.buyers)(one);
    };
    const quiet = async (act) => {
      globalThis.fetch = fetch;
      console.log = (...words) => journal.push(words.join(" "));
      console.error = console.log;
      try { return await act(); } finally { Object.assign(console, said); globalThis.fetch = native; }
    };
    const after = [];
    const ctx = { waitUntil: (promise) => after.push(promise) };
    at.call = (name, body, { cookie = null, env = at.env } = {}) => quiet(async () => {
      const response = await site.default.fetch(new Request(`${OWN}/api/account/${name}`, {
        method: "POST", body: JSON.stringify(body),
        headers: { "Sec-Fetch-Site": "same-origin", Origin: OWN, "Content-Type": "application/json", ...(cookie === null ? {} : { Cookie: `__Host-kv_session=${cookie}` }) },
      }), env, ctx);
      const got = { status: response.status, body: await response.text(), token: sessionOf(response) };
      while (after.length > 0) await after.shift();
      return got;
    });
    at.register = (email, options) => at.call("register", { email, password: PASSWORD, lang: "ru", privacy: PRIVACY }, options);
    at.run = (env = at.cron) => quiet(() => site.reconcile(env, now));
    at.told = () => at.sent.filter((one) => one.body.to === SELLER);
    at.marks = () => raw.prepare("SELECT * FROM notices WHERE id = 'mail'").all();
    /// Учётная запись, заведённая раньше, — с подтверждённой почтой или без.
    at.known = (email, confirmed = true) => raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
      VALUES (?1, ?2, ?3, ?4, ?5, 'ru', ?6, ?7, ?8)`).run(crypto.randomUUID().replaceAll("-", ""), email, hash, salt, params, PRIVACY, now, confirmed ? now : null);
    at.reset = (email, options) => at.call("reset", { email, lang: "ru" }, options);
    /// Просьба сброса мимо пределов частоты: прошлые забыты.
    at.pester = (email) => {
      raw.exec("DELETE FROM attempts; DELETE FROM letters");
      return at.reset(email);
    };
    /// Через сколько часов шли письма продавцу — и те, что сервис не взял.
    at.hours = () => at.told().map((one) => (one.at - T) / HOUR).join();
    return at;
  };
  try {
    // Каждый код таблицы сервиса — со своими словами; незнакомый код 403
    // и ответ без кода — тоже письмо.
    const codes = [
      [429, 10004, ["дневная квота", "слишком много писем подряд", "ответ не говорит", "Request increase", "Одному человеку на многие адреса — не поднимайте: закройте его IP", "Как — в инструкции"]],
      [401, 10101, ["Токен писем Cloudflare не принял", "EMAIL_TOKEN", "Re-run all jobs"]],
      [401, 10103, ["Токен писем Cloudflare не принял"]],
      [401, 10000, ["Токен писем Cloudflare не принял"]],
      [403, 10102, ["нет права отправлять письма", "EMAIL_TOKEN"]],
      [403, 10105, ["недоступен", "Plans"]],
      [403, 10203, ["Отправка писем выключена"]],
      [403, 10204, ["не настроен для отправки", "Configured"]],
      [403, 10207, ["приостановил отправку", "в поддержку Cloudflare"]],
      [403, 10208, ["только на подтверждённые адреса", "Workers Paid"]],
      [403, 10999, ["Код сервиса незнакомый", "Error responses"]],
      [403, null, ["Код сервиса незнакомый"]],
      [404, 10000, ["не нашёл аккаунт", "EMAIL_ACCOUNT"]],
      [409, 10206, ["ещё настраивается"]],
    ];
    const missed = [];
    const meanings = new Map();
    for (const [status, code, words] of codes) {
      now = T;
      const at = await place();
      at.buyers = refuse(status, code);
      at.known("buyer.refused@example.com");
      const page = await at.reset("buyer.refused@example.com");
      const early = at.told().length;
      now += 5 * MIN;
      const done = await at.run();
      for (let i = 0; i < 6; i += 1) { now += HOUR; await at.run(); }
      const told = at.told();
      const { subject, text, html } = told[0]?.body ?? { subject: "", text: "", html: "" };
      const numbers = `ответ ${status}${code === null ? "" : `, код ${code}`}.`;
      meanings.set(`${status} ${code}`, /Что это значит\. ([^\n]+)/.exec(text)?.[1]);
      const miss = [
        [`страница ${page.status} ${page.body}`, page.status === 200 && page.body === `{"sent":true}`],
        [`писем ${told.length}, до сверки ${early}`, told.length === 1 && early === 0 && done.told === 1],
        ["тема", subject === SUBJECT],
        ["числа ответа", text.includes(numbers) && html.includes(numbers)],
        ["что значит и что сделать", words.every((one) => text.includes(one)) && text.includes("Что сделать. ") && text.includes("«Письма продавцу»") && text.includes("одно в сутки")],
        ["лишнее", !/undefined|null|NaN|http|@/.test(`${subject}${text}`)],
      ].filter(([, ok]) => !ok).map(([what]) => what);
      if (miss.length > 0) missed.push(`${status} ${code}: ${miss.join("; ")} — ${text.slice(0, 400)}`);
    }
    checks.check("сервис писем отказывает: 429, 401, 403, 404 и 409 письму покупателя — одно письмо продавцу, с числами ответа, что они значат и что сделать; страница отвечает то же, что всегда",
      missed.length === 0 && codes.length === 14, missed.join(" | "));
    const own = ["429 10004", "401 10101", "403 10102", "403 10105", "403 10203", "403 10204", "403 10207", "403 10208", "403 null", "404 10000", "409 10206"].map((one) => meanings.get(one));
    checks.check("сервис писем отказывает: у каждого кода свой смысл, а у 429 письмо не говорит, что кончилась квота, — ответ этого не доказывает",
      new Set(own).size === own.length && own.every((one) => typeof one === "string")
        && !/квота (кончилась|исчерпана|выбрана)|кончилась квота/.test(meanings.get("429 10004") ?? "квота кончилась"), JSON.stringify([...meanings]));

    // Отказ из-за адреса — 400, список отказов, «почты не принимает» — и сбой
    // сервиса: ни письма, ни отметки.
    now = T;
    const calm = await place();
    const quietly = [
      ["400, адрес в списке отказов", refuse(400, 10205)], ["400, письмо не разобрано", refuse(400, 10202)],
      ["200, адрес почты не принимает", (one) => mailed({ permanent_bounces: [one.body.to] })],
      ["200, адрес в списке отказов", (one) => mailed({ suppressed_recipients: [one.body.to] })],
      ["200 без адресов", () => mailed()], ["200, а success — нет", (one) => mailed({ delivered: [one.body.to] }, { success: false, code: 10208 })],
      ["500", refuse(500, 10002)], ["503", refuse(503, 10100)], ["переадресация", () => new Response(null, { status: 307, headers: { Location: "https://evil.example/" } })],
      ["сеть пропала", () => { throw new TypeError("fetch failed"); }],
    ];
    const loud = [];
    for (const [index, [name, reply]] of quietly.entries()) {
      calm.buyers = reply;
      calm.known(`address${index}@example.com`);
      await calm.reset(`address${index}@example.com`);
      now += 5 * MIN;
      await calm.run();
      if (calm.marks().length > 0 || calm.told().length > 0) loud.push(name);
    }
    checks.check("сервис писем отказывает: из-за самого адреса (400, список отказов, «почты не принимает») и сбой сервиса — ни письма продавцу, ни отметки",
      loud.length === 0 && calm.sent.length === quietly.length, `${loud.join(", ")} ${calm.sent.length}`);

    // Каждое письмо покупателю, а не только «подтвердите».
    const silent = [];
    const each = async (name, act) => {
      now = T;
      const at = await place();
      at.known("known@example.com");
      at.buyers = refuse(403, 10208);
      await act(at);
      if (at.marks().length !== 1 || at.marks()[0].words !== "403 10208") silent.push(`${name}: ${JSON.stringify(at.marks())}`);
    };
    const stale = (at, seen, warned) => at.raw.prepare("UPDATE accounts SET seen = ?1, warned = ?2").run(now - seen * DAY, warned === null ? null : now - warned * DAY);
    await each("подтвердите", (at) => at.register("new@example.com"));
    await each("подтвердите снова", async (at) => {
      at.raw.exec("UPDATE accounts SET confirmed = NULL");
      await at.call("confirm/again", { email: "known@example.com", lang: "ru" });
    });
    await each("занятая, но не подтверждённая", async (at) => {
      at.raw.exec("UPDATE accounts SET confirmed = NULL");
      await at.register("known@example.com");
    });
    await each("уже есть", (at) => at.register("known@example.com"));
    await each("сброс", (at) => at.reset("known@example.com"));
    await each("удалена", async (at) => {
      const { token } = await at.call("login", { email: "known@example.com", password: PASSWORD });
      const gone = await at.call("delete", { password: PASSWORD }, { cookie: token });
      if (gone.status !== 200) silent.push(`удаление ${gone.status}`);
    });
    await each("удалим через 30 дней", (at) => { stale(at, 1070, null); return at.run(); });
    await each("удалена без входа", (at) => { stale(at, 1100, 31); return at.run(); });
    checks.check("сервис писем отказывает: повод даёт каждое письмо покупателю — «подтвердите», «снова», «уже есть», сброс, «удалена», «удалим» и «удалена без входа»",
      silent.length === 0, silent.join("; "));

    // «Удалена» — с двумя заходами, и решает последний: ушла со второго или
    // отвергнута из-за адреса — повода нет, и место на сутки не занято.
    const twice = [];
    for (const [name, second, words] of [["ушла", taken, ""], ["403", refuse(403, 10207), "403 10207"], ["400, адрес", refuse(400, 10205), ""]]) {
      now = T;
      const at = await place();
      at.known("known@example.com");
      const { token } = await at.call("login", { email: "known@example.com", password: PASSWORD });
      at.buyers = (one) => (at.sent.length === 1 ? refuse(429, 10004)() : second(one));
      await at.call("delete", { password: PASSWORD }, { cookie: token });
      const marked = at.marks().map((one) => one.words).join();
      if (at.sent.length !== 2 || marked !== words) twice.push(`429, потом ${name}: заходов ${at.sent.length}, отметка «${marked}»`);
    }
    checks.check("сервис писем отказывает: у «удалена» с двумя заходами решает последний — ушла со второго или отвергнута из-за адреса — повода нет",
      twice.length === 0, twice.join("; "));

    // Одно письмо в сутки, сколько бы раз и чем бы ни отказали: сверка каждые
    // полчаса, отказ — каждый час, и коды разные.
    now = T;
    const shop = await place();
    shop.known("new@example.com");
    const hours = async (from, to, refused = true) => {
      for (now = from; now < to; now += 30 * MIN) {
        if (refused && (now - from) % HOUR === 0) {
          shop.buyers = refuse(...((now - from) % (2 * HOUR) === 0 ? [429, 10004] : [403, 10207]));
          await shop.pester("new@example.com");
        }
        await shop.run();
      }
    };
    await hours(T, T + DAY);
    const day = shop.told().length;
    const first = shop.told()[0]?.body.text ?? "";
    await hours(T + DAY, T + 2 * DAY);
    const next = shop.told().length;
    await hours(T + 2 * DAY, T + 4 * DAY, false);
    const rest = shop.told().length;
    checks.check("сервис писем отказывает: одно письмо в сутки, сколько бы раз и чем бы ни отказали; на другой день — новое; не отказывает — и писем нет",
      day === 1 && next === 2 && rest === 2 && first.includes("ответ 429, код 10004") && shop.marks().length === 1
        && shop.sent.filter((one) => one.body.to !== SELLER).length === 48, `${day} ${next} ${rest} ${shop.sent.length}`);

    // Сутки — от письма, а не от отказа: письмо ушло не сразу — и следующее
    // не раньше чем через сутки после него.
    now = T;
    const late = await place();
    late.known("known@example.com");
    late.buyers = refuse(429, 10004);
    late.shop = (one) => (now < T + HOUR ? refuse(503, 10100)() : taken(one));
    for (; now < T + 30 * HOUR; now += 30 * MIN) {
      if ((now - T) % HOUR === 0) await late.pester("known@example.com");
      await late.run();
    }
    checks.check("сервис писем отказывает: письмо продавцу ушло не с первого раза — следующее не раньше чем через сутки после него",
      late.hours() === "0,1,25", late.hours());

    // Второго письма за сутки нет, но отказ другим кодом виден запросом
    // инструкции сразу: чинить надо уже другое, а починенное больше не новеет.
    now = T;
    const fixed = await place();
    fixed.known("known@example.com");
    const asked = manual("Отказы сервиса писем");
    const at = (moment) => new Date(moment + 4 * HOUR).toISOString().slice(0, 16).replace("T", " ");
    const steps = [];
    for (const [after, reply] of [[0, refuse(401, 10101)], [3 * HOUR, refuse(403, 10102)], [5 * HOUR, taken]]) {
      now = T + after;
      fixed.buyers = reply;
      await fixed.pester("known@example.com");
      now += 5 * MIN;
      await fixed.run();
      steps.push(fixed.raw.prepare(asked).all().map((one) => Object.values(one).join(" ")).join());
    }
    checks.check("инструкция человеку (deploy.md): «Отказы сервиса писем» — последний отказ и его время, а письмо за сутки одно; починили — время больше не меняется",
      steps.join("; ") === [`401 10101 ${at(T)} ${at(T)} 1`, `403 10102 ${at(T + 3 * HOUR)} ${at(T)} 1`, `403 10102 ${at(T + 3 * HOUR)} ${at(T)} 1`].join("; ")
        && fixed.told().length === 1, `${steps.join("; ")} ${fixed.told().length}`);

    // Кому шли письма: один человек со многими адресами и покупатели — разными
    // строками, и ни одной почты в ответе. Покупатель — у кого заказ оплачен:
    // неоплаченный заведёт кто угодно (ревью 0.0.309).
    now = clock();
    const quota = await place();
    const mails = (email, times, bought = null, confirmed = true) => {
      quota.known(email, confirmed);
      const { id } = quota.raw.prepare("SELECT id FROM accounts WHERE email = ?1").get(email);
      for (let i = 0; i < times; i += 1) quota.raw.prepare("INSERT INTO letters (account, kind, at) VALUES (?1, 'reset', ?2)").run(id, now - i * MIN);
      if (bought === null) return;
      const order = crypto.randomUUID().replaceAll("-", "");
      quota.raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, amount, lang, terms, gateway, state)
        VALUES (?1, ?2, ?2, '${TIN}', 'standard', 2400000, 'ru', '${TERMS}', 'epg.example', ?3)`).run(order, now, bought);
      quota.raw.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, ?2, ?3)").run(order, id, now);
    };
    for (let i = 1; i <= 6; i += 1) mails(`one+${i}@crowd.example`, 5, "registered");
    mails("one@crowd.example", 1);
    for (const [name, bought, confirmed] of [["ani", "paid", true], ["bob", "paid", true], ["eva", null, false]]) mails(`${name}@buyers.example`, 1, bought, confirmed);
    quota.raw.prepare("UPDATE letters SET at = ?1 WHERE rowid = 1").run(now - 2 * DAY);
    const spent = quota.raw.prepare(manual("Письма за сутки")).all().map((one) => Object.values(one).join(" ")).join("; ");
    const came = quota.raw.prepare(manual("Регистрации за сутки")).all().map((one) => Object.values(one).join(" ")).join("; ");
    checks.check("инструкция человеку (deploy.md): «Письма за сутки» отличает одного человека со многими адресами от покупателей, неоплаченный заказ покупателем не делает — и в «Регистрациях за сутки», — а почт не называет",
      spent === "crowd.example 30 7 7 1 0; buyers.example 3 3 2 3 2" && came === "crowd.example 7 7 0; buyers.example 3 2 2", `${spent} | ${came}`);

    // Отказ письму самому продавцу поводом не считается: ни о заказе, ни об
    // отказах — иначе письмо звало бы само себя.
    now = T;
    const deaf = await place();
    deaf.shop = refuse(403, 10207);
    deaf.raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, amount, lang, terms, gateway, state, paid, license, receipt)
      VALUES ('${"a".repeat(32)}', ?1, ?1, '${TIN}', 'standard', 2400000, 'ru', '${TERMS}', 'epg.example', 'paid', ?1, 'AEADW', 'stuck')`).run(T - HOUR);
    for (; now < T + 2 * HOUR; now += 5 * MIN) await deaf.run();
    const alone = deaf.raw.prepare("SELECT id FROM notices").all().map((one) => one.id).join();
    // Отказывают покупателям — каждый час, — и продавцу письмо не уходит тоже:
    // токен не работает. Повторы всё реже, повод от них не новеет, а через сутки —
    // ни одного. Новый отказ на четвёртые сутки начинает счёт заново.
    now = T;
    const dead = await place();
    dead.buyers = refuse(401, 10101);
    dead.shop = refuse(401, 10101);
    dead.known("buyer.dead@example.com");
    for (; now < T + 3 * DAY; now += 30 * MIN) {
      if (now < T + DAY && (now - T) % HOUR === 0) await dead.pester("buyer.dead@example.com");
      await dead.run();
    }
    const since = dead.marks()[0]?.since;
    await dead.pester("buyer.dead@example.com");
    for (; now < T + 5 * DAY; now += 30 * MIN) await dead.run();
    checks.check("сервис писем отказывает: отказ письму самому продавцу — не повод: о заказе он второго письма не зовёт, а повод от повторов не новеет",
      alone === `${"a".repeat(32)}:stuck` && deaf.told().length === 2 && dead.hours() === "0,1,3,7,15,23,72,73,75,79,87,95" && since === T, `${alone} ${deaf.told().length} ${dead.hours()}`);
    // Письма нет, а повод виден запросом инструкции — и строкой журнала.
    const listed = dead.raw.prepare(manual("Отказы сервиса писем")).all();
    const line = journal.filter((one) => one === "письмо «продавцу: mail» не отправлено: сервис ответил 401, код 10101").length;
    checks.check("инструкция человеку (deploy.md): токен не работает, и письма нет — «Отказы сервиса писем» показывает числа ответа, а журнал — строку",
      listed.length === 1 && listed[0].answer === "401 10101" && listed[0].told === 0 && listed[0].first === at(T + 3 * DAY) && line === 12, `${JSON.stringify(listed)} ${line}`);

    // Двое разом — один повод, и две сверки разом — одно письмо. А отметка
    // ложится до конца работы после ответа: рантайм ждёт только её обещание.
    now = T;
    const pair = await place();
    pair.buyers = refuse(429, 10004);
    const plain = pair.db.prepare;
    const slow = (sql) => {
      const statement = plain(sql);
      if (!sql.includes("'mail', 'mail'")) return statement;
      return { bind: (...args) => ({ run: async () => { await new Promise((done) => setTimeout(done, 30)); return statement.bind(...args).run(); } }) };
    };
    pair.env.ORDERS = { ...pair.db, prepare: slow };
    for (const email of ["one@example.com", "two@example.com", "three@example.com"]) pair.known(email);
    await pair.reset("one@example.com");
    const marked = pair.marks().length;
    await Promise.all([pair.reset("two@example.com"), pair.reset("three@example.com")]);
    now += 5 * MIN;
    const both = await Promise.all([pair.run(), pair.run()]);
    checks.check("сервис писем отказывает: отметка ложится, пока работа после ответа идёт; двое разом — один повод, две сверки разом — одно письмо",
      marked === 1 && pair.marks().length === 1 && pair.told().length === 1 && both.map((one) => one.told).sort().join() === "0,1", `${marked} ${pair.told().length} ${JSON.stringify(both)}`);

    // Отметить не вышло — страница, ссылка прошлого письма и сверка целы.
    now = T;
    const bare = await place(migrations().filter((name) => !name.startsWith("0006_")));
    bare.known("known@example.com");
    await bare.reset("known@example.com");
    const link = /#reset=([A-Za-z0-9_-]{43})/.exec(bare.sent.at(-1).body.text)[1];
    now += 2 * MIN;
    bare.buyers = refuse(429, 10004);
    const again = await bare.reset("known@example.com");
    const works = await bare.call("reset/confirm", { token: link, password: "отказы-пароль-2" });
    checks.check("сервис писем отказывает: отметить не вышло — страница отвечает то же, ссылка прошлого письма действует, в журнале — строка",
      again.status === 200 && again.body === `{"sent":true}` && works.status === 200
        && journal.some((one) => /^отказ сервиса писем 429 10004 не отмечен: \w+$/.test(one)), `${again.status} ${works.status} ${journal.slice(-3).join(" | ")}`);

    // У проверочной базы сверки нет: отметка там копилась бы ни для кого.
    now = T;
    const preview = await place();
    preview.buyers = refuse(403, 10208);
    preview.known("preview@example.com");
    const seen = await preview.reset("preview@example.com", { env: { ...preview.env, ACCOUNTS: "test" } });
    checks.check("сервис писем отказывает: на предпросмотре и локально (ACCOUNTS = test) отметки нет", seen.status === 200 && preview.sent.length === 1 && preview.marks().length === 0);

    // Ни почты покупателя, ни её хэша, ни ссылки, ни токена — ни в письме
    // продавцу, ни в отметках, ни в журнале.
    const everywhere = bases.map((raw) => {
      try { return JSON.stringify(raw.prepare("SELECT * FROM notices").all()); } catch { return ""; }
    }).join("");
    const letters = [shop, deaf, dead, pair].flatMap((at) => at.told()).map((one) => JSON.stringify(one.body).replaceAll(SELLER, "").replaceAll("no-reply@kvartik.com", "")).join("");
    const emails = ["buyer.refused@example.com", "buyer.dead@example.com", "known@example.com", "new@example.com", "one@example.com", "two@example.com", "three@example.com"];
    const secret = [...emails, ...emails.map((one) => createHash("sha256").update(one).digest("hex")), "#confirm", "#reset", secrets.EMAIL_TOKEN, secrets.EMAIL_ACCOUNT, "example.com"];
    const leaks = [["письмо", letters], ["база", everywhere], ["журнал", journal.join("\n")]]
      .flatMap(([where, text]) => secret.filter((one) => text.includes(one)).map((one) => `${where}: ${one}`));
    checks.check("сервис писем отказывает: ни почты покупателя, ни её хэша, ни ссылки, ни токена — ни в письме продавцу, ни в базе отметок, ни в журнале",
      leaks.length === 0 && letters.length > 0 && everywhere.includes("403 10208") && journal.length > 0, leaks.slice(0, 5).join("; "));
  } finally {
    Date.now = clock;
    Object.assign(console, said);
    globalThis.fetch = native;
    for (const raw of bases) raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// --- Почта, которая не принимает писем: удаление без письма (задача 179, решение человека 2026-12-24) ---

/// Письмо «удалим через 30 дней» не принимают из-за самого адреса 90 дней — от
/// первого такого отказа до последнего, — и учётная запись, в которую три года
/// не входили, удаляется без писем. Сбой сервиса, отказы не из-за адреса, письмо,
/// сломанное нами, и ненастроенная почта в счёт не идут: из-за нашей поломки не
/// удаляется никто. Дни — параметром сверки, сервис писем — подменой `fetch`:
/// настоящих писем отсюда не уходит.
export async function bounces(checks, workerFile = path.join(REPO, "crates/app/public/root/_worker.js")) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-bounces-"));
  const copy = path.join(work, "worker.mjs");
  fs.copyFileSync(workerFile, copy);
  const site = await import(pathToFileURL(copy).href);
  const PRIVACY = /const PRIVACY = "([\d-]+)"/.exec(fs.readFileSync(workerFile, "utf8"))[1];
  const secrets = { EMAIL_ACCOUNT: "0123456789abcdef0123456789abcdef", EMAIL_TOKEN: "not-a-real-token" };
  const OWN = "https://kvartik.com";
  const PASSWORD = "адрес-пароль-1";
  const DAY = 24 * 3600_000;
  const native = globalThis.fetch;
  const clock = Date.now;
  const T = clock();
  let now = T;
  Date.now = () => now;
  const said = { log: console.log, error: console.error };
  const journal = [];
  const bases = [];
  const refuse = (status, code) => () => mailed(null, { status, success: false, code });
  const taken = (one) => mailed({ delivered: [one.body.to] });
  // Отказы из-за самого адреса — все, какими их называет сервис.
  const ADDRESS = [
    ["400, адрес в списке отказов", refuse(400, 10205)],
    ["200, почты не принимает", (one) => mailed({ permanent_bounces: [one.body.to] })],
    ["200, адрес в списке отказов", (one) => mailed({ suppressed_recipients: [one.body.to] })],
  ];
  const dead = ADDRESS[0][1];
  const { salt, hash, params } = await site.hashed(PASSWORD);
  const place = async () => {
    const { raw, d1: db } = await database();
    bases.push(raw);
    // `answer` — ответ сервиса писем: функцией от запроса.
    const at = { raw, db, answer: taken, sent: [], cron: { ORDERS: db, ...secrets } };
    const fetch = async (address, init) => {
      if (!String(address).startsWith(MAIL)) throw new Error(`проверка пошла в сеть: ${address}`);
      const one = { body: JSON.parse(init.body), day: (now - T) / DAY };
      at.sent.push(one);
      return at.answer(one);
    };
    const quiet = async (act) => {
      globalThis.fetch = fetch;
      console.log = (...words) => journal.push(words.join(" "));
      console.error = console.log;
      try { return await act(); } finally { Object.assign(console, said); globalThis.fetch = native; }
    };
    /// Учётная запись с подтверждённой почтой, в которую `idle` дней не входили;
    /// `warned` — сколько дней назад приняли письмо «удалим», `refused` — сколько
    /// дней назад сервис отказывал ему из-за адреса.
    at.put = (email, { idle = 1067, warned = null, refused = [] } = {}) => {
      const id = crypto.randomUUID().replaceAll("-", "");
      const seen = T - idle * DAY;
      raw.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed, seen, warned)
        VALUES (?1, ?2, ?3, ?4, ?5, 'ru', ?6, ?7, ?7, ?7, ?8)`).run(id, email, hash, salt, params, PRIVACY, seen, warned === null ? null : T - warned * DAY);
      for (const ago of refused) raw.prepare("INSERT INTO letters (account, kind, at) VALUES (?1, 'bounced', ?2)").run(id, T - ago * DAY);
      return id;
    };
    at.has = (id) => raw.prepare("SELECT count(*) AS n FROM accounts WHERE id = ?1").get(id).n === 1;
    at.rows = (id) => raw.prepare("SELECT count(*) AS n FROM letters WHERE account = ?1 AND kind = 'bounced'").get(id).n;
    at.run = (day, env = at.cron) => { now = T + day * DAY; return quiet(() => site.reconcile(env, now)); };
    /// Сверка раз в день с дня `from` по `to`: день, когда учётной записи не стало,
    /// или `null`. `answer` — ответ сервиса по дню.
    at.days = async (id, from, to, answer = null) => {
      for (let day = from; day <= to; day += 1) {
        if (answer !== null) at.answer = answer(day);
        await at.run(day);
        if (!at.has(id)) return day;
      }
      return null;
    };
    at.subjects = (email) => at.sent.filter((one) => one.body.to === email).map((one) => one.body.subject);
    at.login = (email) => quiet(async () => (await site.default.fetch(new Request(`${OWN}/api/account/login`, {
      method: "POST", body: JSON.stringify({ email, password: PASSWORD }),
      headers: { "Sec-Fetch-Site": "same-origin", Origin: OWN, "Content-Type": "application/json" },
    }), { ORDERS: db, ACCOUNTS: "on", ...secrets }, { waitUntil: () => {} })).status);
    return at;
  };
  const subject = (kind) => site.letterWords({ kind, lang: "ru", link: kind === "warn" ? `${OWN}/ru/account/` : null }).subject;
  const [WARN, REMOVED] = [subject("warn"), subject("removed")];
  try {
    // Каждый отказ из-за адреса: письмо пробуют раз в неделю, и на девяносто
    // первый день — первая попытка, до которой от первого отказа девяносто, —
    // учётной записи нет, а заказ — у продавца.
    const wrong = [];
    for (const [name, reply] of ADDRESS) {
      const at = await place();
      const id = at.put("gone@example.com");
      const order = "0".repeat(31) + "1";
      at.raw.prepare(`INSERT INTO orders (id, created, changed, tin, plan, amount, lang, terms, gateway, state)
        VALUES (?1, ?2, ?2, '${TIN}', 'standard', 2400000, 'ru', '${TERMS}', 'epg.example', 'paid')`).run(order, T);
      at.raw.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, ?2, ?3)").run(order, id, T);
      at.raw.prepare("INSERT INTO tokens (id, kind, account, created, until) VALUES ('t', 'reset', ?1, ?2, ?3)").run(id, T, T + 400 * DAY);
      at.answer = reply;
      const day = await at.days(id, 0, 120);
      await at.run(day ?? 121);
      const left = ["sessions", "tokens", "letters", "account_orders"].map((table) => at.raw.prepare(`SELECT count(*) AS n FROM ${table}`).get().n).join();
      const kept = at.raw.prepare("SELECT count(*) AS n FROM orders WHERE id = ?1").get(order).n;
      const asked = at.subjects("gone@example.com");
      if (day !== 91 || left !== "0,0,0,0" || kept !== 1) wrong.push(`${name}: день ${day}, осталось ${left}, заказ ${kept}`);
      if (asked.length !== 14 || asked.some((one) => one !== WARN)) wrong.push(`${name}: писем ${asked.length}, ${[...new Set(asked)].join(" | ")}`);
      if (at.raw.prepare("SELECT count(*) AS n FROM notices").get().n !== 0) wrong.push(`${name}: письмо продавцу`);
    }
    checks.check("почта не принимает писем: «удалим» 90 дней не берут из-за самого адреса (400 «в списке отказов», «почты не принимает», список отказов) — учётная запись удалена без письма «удалена», со ссылками и отметками, а заказ остаётся у продавца",
      wrong.length === 0, wrong.join("; "));

    // Не из-за адреса — в счёт не идёт, сколько бы ни длилось.
    const lost = [];
    const ours = [
      ...[10001, 10200, 10201, 10202, null].map((code) => [`400 ${code}`, refuse(400, code)]),
      ...[[401, 10101], [403, 10102], [403, 10207], [403, 10208], [404, 10000], [409, 10206], [429, 10004], [500, 10002], [503, 10100]]
        .map(([status, code]) => [`${status} ${code}`, refuse(status, code)]),
      ["500, а тело — об адресе", (one) => mailed({ permanent_bounces: [one.body.to] }, { status: 500 })],
      ["200, а success — нет", (one) => mailed({ permanent_bounces: [one.body.to] }, { success: false })],
      ["200 без адресов", () => mailed()],
      ["200, адрес и принят, и отвергнут", (one) => mailed({ delivered: [one.body.to], permanent_bounces: [one.body.to] })],
      ["200, адрес и в очереди, и в списке отказов", (one) => mailed({ queued: [one.body.to], suppressed_recipients: [one.body.to] })],
      ["200 не JSON", () => new Response("permanent_bounces", { status: 200 })],
      ["сеть пропала", () => { throw new TypeError("fetch failed"); }],
    ];
    for (const [name, reply] of ours) {
      const at = await place();
      const id = at.put("alive@example.com");
      at.answer = reply;
      for (let day = 0; day <= 210; day += 7) await at.run(day);
      if (!at.has(id) || at.rows(id) !== 0 || at.sent.length !== 31) lost.push(`${name}: есть ${at.has(id)}, отметок ${at.rows(id)}, писем ${at.sent.length}`);
    }
    const bare = await place();
    const unset = bare.put("alive@example.com", { idle: 1300, refused: [100, 93, 5] });
    bare.answer = dead;
    for (let day = 0; day <= 210; day += 7) await bare.run(day, { ORDERS: bare.db });
    if (!bare.has(unset) || bare.sent.length !== 0) lost.push(`почта не настроена: есть ${bare.has(unset)}, писем ${bare.sent.length}`);
    checks.check("почта не принимает писем: сбой сервиса, молчание, 401, 403, 404, 409, 429, письмо, сломанное нами (400 без кода адреса), неясный ответ и ненастроенная почта — не отказ адреса: семь месяцев — и учётная запись цела",
      lost.length === 0, lost.join("; "));

    // Девяносто дней — между отказами адреса: ни дни сбоя до первого, ни дни
    // после последнего не считаются, а сбой посередине счёта не рвёт.
    const later = await place();
    const laterId = later.put("later@example.com");
    const laterDay = await later.days(laterId, 0, 230, (day) => (day < 105 ? refuse(503, 10100) : dead));
    const once = await place();
    const onceId = once.put("once@example.com");
    const onceDay = await once.days(onceId, 0, 230, (day) => (day === 0 || day >= 126 ? dead : day < 60 ? refuse(500, 10002) : refuse(403, 10207)));
    checks.check("почта не принимает писем: 90 дней — от первого отказа адреса до последнего, а не с дня, когда письмо должно было уйти, и не до сегодня: сто дней сбоя до него и после него не считаются",
      laterDay === 196 && onceDay === 126, `${laterDay} ${onceDay}`);

    // Вошёл — счёт с нуля: через три года отказы прежних дней не в счёт.
    const back = await place();
    const backId = back.put("back@example.com");
    back.answer = dead;
    const before = await back.days(backId, 0, 84);
    now = T + 85 * DAY;
    const entered = await back.login("back@example.com");
    const quiet = await back.days(backId, 86, 90);
    const forgot = back.rows(backId);
    const again = await back.days(backId, 85 + 1060, 85 + 1200);
    checks.check("почта не принимает писем: человек вошёл — счёт с нуля: прежние отказы забыты, и удаляют только через три года и ещё 90 дней отказов",
      before === null && entered === 200 && quiet === null && forgot === 0 && again === 85 + 1067 + 91, `${before} ${entered} ${quiet} ${forgot} ${again}`);

    // Письмо приняли — обычный путь: 30 дней и письмо «удалена».
    const took = await place();
    const tookId = took.put("took@example.com");
    const tookDay = await took.days(tookId, 0, 160, (day) => (day < 91 ? dead : taken));
    const fine = took.subjects("took@example.com");
    const tidy = await place();
    const tidyId = tidy.put("tidy@example.com", { idle: 1200, refused: [98, 7] });
    await tidy.run(0);
    const stays = tidy.has(tidyId);
    await tidy.run(2);
    checks.check("почта не принимает писем: письмо «удалим» приняли — обычный путь: удаление через 30 дней, с письмом «удалена», и прежние отказы забыты",
      tookDay === 121 && fine.filter((one) => one === REMOVED).length === 1 && stays && tidy.has(tidyId) && tidy.rows(tidyId) === 0,
      `${tookDay} ${fine.at(-1)} ${stays} ${tidy.has(tidyId)} ${tidy.rows(tidyId)}`);

    // Раньше трёх лет без входа — никогда, сколько бы ни отказывали.
    const early = await place();
    const earlyId = early.put("early@example.com", { idle: 1090, refused: [100, 93, 6] });
    early.answer = dead;
    const earlyDay = await early.days(earlyId, 0, 30);
    checks.check("почта не принимает писем: раньше трёх лет без входа учётная запись не удаляется, сколько бы ни отказывали", earlyDay === 7, `${earlyDay}`);

    // Такая учётная запись не держит остальных: в той же сверке удалены и те,
    // кому письмо «удалена» уходит; и отказ адреса самому этому письму — тоже.
    const line = await place();
    line.put("dead@example.com", { idle: 1400, refused: [98, 7] });
    line.put("closed@example.com", { idle: 1300, warned: 31 });
    for (const name of ["one", "two"]) line.put(`${name}@example.com`, { idle: 1200, warned: 31 });
    line.answer = (one) => (/^(dead|closed)@/.test(one.body.to) ? dead() : taken(one));
    const lined = await line.run(0);
    const told = line.sent.filter((one) => one.body.subject === REMOVED).map((one) => one.body.to).join();
    checks.check("почта не принимает писем: такая учётная запись не держит остальных — в той же сверке удалены все, письма «удалена» ушли тем, у кого почта работает, а на закрытую его не шлют",
      lined.removed === 4 && line.raw.prepare("SELECT count(*) AS n FROM accounts").get().n === 0 && told === "closed@example.com,one@example.com,two@example.com",
      `${JSON.stringify(lined)} ${told}`);

    // Вошёл между выбором и удалением — учётная запись остаётся.
    const raced = await place();
    const racedId = raced.put("raced@example.com", { idle: 1200, refused: [98, 7] });
    raced.answer = dead;
    const batch = raced.db.batch;
    raced.db.batch = async (list) => {
      if (list.length === 6) raced.raw.prepare("UPDATE accounts SET seen = ?2, warned = NULL WHERE id = ?1").run(racedId, now);
      return batch(list);
    };
    const racedRun = await raced.run(0);
    checks.check("почта не принимает писем: вошедший между выбором и удалением — учётная запись остаётся", racedRun.removed === 0 && raced.has(racedId), JSON.stringify(racedRun));

    // Вошёл, пока письмо «удалим» шло: ни отказ, ни отметка «предупреждён» до
    // следующих трёх лет не доживают — иначе удалили бы сразу, без письма.
    const during = [];
    for (const [name, reply] of [["отвергли", dead], ["приняли", taken]]) {
      const at = await place();
      const id = at.put("during@example.com");
      at.answer = (one) => {
        at.raw.prepare("UPDATE accounts SET seen = ?2, warned = NULL, warn_tried = NULL WHERE id = ?1").run(id, now - 300);
        return reply(one);
      };
      await at.run(0);
      const warned = at.raw.prepare("SELECT warned FROM accounts WHERE id = ?1").get(id).warned;
      at.answer = dead;
      await at.run(2);
      const rows = at.rows(id);
      const day = await at.days(id, 1066, 1240);
      // Вход — за доли секунды до сверки, поэтому первое новое письмо — на 1066-й день.
      if (warned !== null || rows !== 0 || day !== 1066 + 91) during.push(`${name}: отметка ${warned}, отказов ${rows}, удалена на день ${day}`);
    }
    checks.check("сверка: человек вошёл, пока письмо «удалим» шло, — принято оно или отвергнуто, счёт с нуля: удаляют только через три года и по новым письмам",
      during.length === 0, during.join("; "));

    const leaks = journal.filter((line) => line.includes("@") || line.includes(secrets.EMAIL_TOKEN) || line.includes(secrets.EMAIL_ACCOUNT));
    checks.check("почта не принимает писем: ни почты, ни токена — в журнале ни строкой", journal.length > 0 && leaks.length === 0, leaks.slice(0, 3).join(" | "));
  } finally {
    Date.now = clock;
    Object.assign(console, said);
    globalThis.fetch = native;
    for (const raw of bases) raw.close();
    fs.rmSync(work, { recursive: true, force: true });
  }
}

// Сам по себе: `node tools/deploy/orders/test.mjs [путь к _worker.js]`.
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const results = [];
  const checks = {
    check(name, ok, detail = "") {
      const passed = ok !== null && typeof ok === "object" ? false : !!ok;
      results.push(passed);
      console.log(`${passed ? "OK  " : "FAIL"} ${name}${!passed && detail ? ` — ${detail}` : ""}`);
      return passed;
    },
  };
  const file = process.argv[2] ? path.resolve(process.argv[2]) : undefined;
  await orders(checks, file);
  await receipts(checks, file);
  await accounts(checks, file);
  await letters(checks, file);
  await signups(checks, file);
  await seller(checks, file);
  await refusals(checks, file);
  await bounces(checks, file);
  const failed = results.filter((ok) => !ok).length;
  console.log(`итог: ${results.length - failed} из ${results.length}`);
  process.exit(failed === 0 ? 0 : 1);
}
