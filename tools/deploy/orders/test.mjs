// Сервер заказов ключей (задача 90) — функция сайта `_worker.js` в Node,
// без Cloudflare и без банка: база — настоящий SQLite (`node:sqlite`)
// с миграциями `migrations/` под видом D1, шлюз — подмена `fetch` с ответами
// того вида, что давал тестовый шлюз (2026-11-30 и 2026-12-03). Что живая D1
// и живой шлюз отвечают так же, проверяет прогон агента на тестовом шлюзе
// (отчёт сессии 1) и выкладка (`tools/deploy/check.sh`), а здесь — разбор
// заказа, отказы, где заказы принимаются, предел частоты, состояния оплаты,
// возврат покупателя на страницу заказа, сверка по расписанию, сроки
// хранения и чек VCR — касса-подмена с ответами того вида, что давала
// тестовая касса VCR (2026-12-03).
//
//   node tools/deploy/orders/test.mjs [путь к _worker.js]
//
// Шаг проверки собранного сайта (`tools/browser/check.mjs`) зовёт `orders`
// на `_worker.js` сборки; без пути — файл репозитория.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, "../../..");

/// База D1 поверх SQLite: `prepare`, `bind`, `first`, `all`, `run` и `batch`
/// с теми же видами ответа (docs Cloudflare, D1, «Return objects»).
function d1(db) {
  const statement = (sql, args = []) => ({
    bind: (...bound) => statement(sql, bound),
    first: async () => db.prepare(sql).get(...args) ?? null,
    all: async () => ({ success: true, results: db.prepare(sql).all(...args), meta: {} }),
    run: async () => {
      const done = db.prepare(sql).run(...args);
      return { success: true, results: [], meta: { changes: Number(done.changes) } };
    },
  });
  return {
    prepare: (sql) => statement(sql),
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

/// Новая база в памяти со всеми миграциями по порядку имён, как применяет их
/// `wrangler d1 migrations apply`.
async function database() {
  let DatabaseSync;
  try {
    ({ DatabaseSync } = await import("node:sqlite"));
  } catch {
    throw new Error(`в Node ${process.version} нет node:sqlite — нужен 22.13 или новее`);
  }
  const db = new DatabaseSync(":memory:");
  const dir = path.join(HERE, "migrations");
  for (const name of fs.readdirSync(dir).filter((n) => n.endsWith(".sql")).sort()) {
    db.exec(fs.readFileSync(path.join(dir, name), "utf8"));
  }
  return { raw: db, d1: d1(db) };
}

const ORIGIN = "https://kvartik.example";
const EPG = "https://epg.example/payment/rest/";
const VCR = "https://vcr.am/api/v1/";
const TIN = "07654321";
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
  const standard = { tin: TIN, plan: "standard", lang: "hy", terms: TERMS };
  try {
    checks.check("заказы: редакция условий из docs/legal/terms.ru.md прочитана", /^\d{4}-\d\d-\d\d$/.test(TERMS), TERMS);

    // Цена и разбор заказа.
    checks.check("заказы: цена — «Стандарт» 24 000 ֏, «Pro» — 12 000 ֏ за ИП, в лумах",
      site.price("standard", null) === 2_400_000 && site.price("pro", 10) === 12_000_000 && site.price("pro", 100) === 120_000_000);
    const wrongInput = [
      [null, "json"], [[], "json"], [{ ...standard, tin: "7654321" }, "tin"], [{ ...standard, tin: 7654321 }, "tin"],
      [{ ...standard, tin: "00000000" }, "tin"], [{ ...standard, plan: "month" }, "plan"],
      [{ ...standard, seats: 1 }, "seats"], [{ ...standard, plan: "pro" }, "seats"], [{ ...standard, plan: "pro", seats: 9 }, "seats"],
      [{ ...standard, plan: "pro", seats: 101 }, "seats"], [{ ...standard, plan: "pro", seats: 10.5 }, "seats"],
      [{ ...standard, plan: "pro", seats: "10" }, "seats"], [{ ...standard, lang: "am" }, "lang"],
      [{ ...standard, terms: "2026-11-28" }, "terms"],
    ].filter(([input, why]) => site.orderFrom(input) !== why).map(([input, why]) => `${JSON.stringify(input)} — не «${why}»`);
    checks.check("заказы: неверный заказ называется словом", wrongInput.length === 0, wrongInput.join("; "));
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
    // Столбцы — ровно эти: о покупателе только ՀՎՀՀ (решение человека
    // 2026-12-02 — только то, без чего не выдать ключ и чек). Новый столбец —
    // сюда сознательно, а если он о покупателе — в отчёт человеку.
    const columns = raw.prepare("SELECT name FROM pragma_table_info('orders')").all().map((c) => c.name).join();
    checks.check("заказы: в базе — только утверждённые столбцы, о покупателе — только ՀՎՀՀ",
      columns === "id,created,changed,tin,plan,seats,amount,lang,terms,gateway,state,bank_id,bank_status,action_code,"
        + "bank_error,checked,paid,receipt,receipt_key,receipt_tries,receipt_sent,sale_id,receipt_url,receipt_error,"
        + "receipt_checked,renews,key_by,key_issued,key_until,license,receipt_first", columns);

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
    bank.state.down = true;
    const quietBody = await (await get(`/api/order/${quietPaid.id}`)).json();
    bank.state.down = false;
    const askedBefore = bank.state.asked.length;
    const laterBody = await (await get(`/api/order/${quietPaid.id}`)).json();
    const againBody = await (await get(`/api/order/${quietPaid.id}`)).json();
    checks.check("ключ: давно записанную оплату шлюз подтверждает снова — возврат: refunded без ключа, молчит — ждать, подтвердил — ключ",
      undoneBody.state === "refunded" && !("key" in undoneBody) && row(undone.id).state === "refunded"
        && row(undone.id).license === null && quietBody.state === "paid" && !("key" in quietBody)
        && typeof laterBody.key === "string" && againBody.key === laterBody.key && bank.state.asked.length === askedBefore + 1,
      `${JSON.stringify(undoneBody)} ${JSON.stringify(quietBody)} ${JSON.stringify(laterBody)} ${bank.state.asked.length - askedBefore}`);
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
  await orders(checks, process.argv[2] ? path.resolve(process.argv[2]) : undefined);
  const failed = results.filter((ok) => !ok).length;
  console.log(`итог: ${results.length - failed} из ${results.length}`);
  process.exit(failed === 0 ? 0 : 1);
}
