// Сервер заказов ключей (задача 90) — функция сайта `_worker.js` в Node,
// без Cloudflare и без банка: база — настоящий SQLite (`node:sqlite`)
// с миграциями `migrations/` под видом D1, шлюз — подмена `fetch` с ответами
// того вида, что давал тестовый шлюз (2026-11-30 и 2026-12-03). Что живая D1
// и живой шлюз отвечают так же, проверяет прогон агента на тестовом шлюзе
// (отчёт сессии 1) и выкладка (`tools/deploy/check.sh`), а здесь — разбор
// заказа, отказы, состояния оплаты, сверка по расписанию, сроки хранения
// и модель чека VCR.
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
  const state = { asked: [], register: null, status: null, down: false };
  const fetch = async (url, init) => {
    const address = String(url);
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
  const ask = (body, headers = {}, to = env) => worker.fetch(new Request(`${ORIGIN}/api/order`, {
    method: "POST", body: typeof body === "string" ? body : JSON.stringify(body),
    headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN, "Content-Type": "application/json", ...headers },
  }), to);
  const get = (address, to = env) => worker.fetch(new Request(`${ORIGIN}${address}`), to);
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
        + "receipt_checked,renews,key_by,key_issued,key_until,license", columns);

    // Отказы — до базы и до шлюза.
    const asked = bank.state.asked.length;
    const count = rows().length;
    let streamed = 0;
    const refusals = [
      ["GET нового заказа", await get("/api/order"), 405],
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
    const returnedBody = await returned.json();
    const paid = row(first.id);
    const statusAsk = bank.state.asked.at(-1);
    checks.check("заказы: возврат покупателя — сервер спрашивает шлюз по orderId и видит оплату",
      returned.status === 200 && returnedBody.state === "paid" && paid.state === "paid"
        && typeof paid.paid === "number" && paid.bank_status === 2 && bank.state.asked.length === before + 1
        && statusAsk.address === `${EPG}getOrderStatusExtended.do` && statusAsk.params.orderId === first.bank_id
        && statusAsk.params.password === env.EPG_PASSWORD, JSON.stringify(paid));
    const again = bank.state.asked.length;
    const once = await (await get(`/api/order/${first.id}/back`)).json();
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
      const got = await (await get(`/api/order/${order.id}/back`)).json();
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
      get(`/api/order/${racing.id}/back`),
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
    const otherLook = await (await get(`/api/order/${elsewhere.id}/back`)).json();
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
    checks.check("сверка: не больше 20 заказов за раз, и следующая берёт сначала не спрошенные",
      turn.length === 20 && firstAsked === 20 && rest.size === 20 && skipped === 0,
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
      quiet.checked === 20 && rows().every((o) => o.state === "registered"));
    checks.check("сверка: без базы и секретов — ничего, без ошибки",
      JSON.stringify(await site.reconcile({}, T)) === `{"checked":0,"stale":0,"forgotten":0}`);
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
    const oneAnswer = await get(`/api/order/${firstPaid.id}/back`);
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
    checks.check("чек: ответа не было дольше 5 минут — не повтор, а сверка списка продаж: невидимый 500 и тот же ключ дали бы второй чек",
      plan(T + 5 * 60_000).act === "list");
    // Двое разом с тем же ключом — отправляет один.
    const seen = current();
    const [r1, r2] = await Promise.all([site.claimReceipt(db, seen, T + 1000), site.claimReceipt(db, seen, T + 1000)]);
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
    raw.prepare("UPDATE orders SET receipt = 'resubmit', receipt_tries = 10, receipt_error = NULL WHERE id = ?1").run(sale.id);
    const gaveUp = await site.claimReceipt(db, current(), T);
    checks.check("чек: после десяти отправок — не тишина, а «stuck» с причиной",
      gaveUp === null && current().receipt === "stuck" && /10 отправок/.test(current().receipt_error) && plan().act === "none",
      JSON.stringify(current()));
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
