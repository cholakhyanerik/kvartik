// Учётная запись покупателя вживую на машине (задача 179): собранный сайт
// с накладкой на настоящем `wrangler pages dev` — функция сайта в workerd, база
// D1 со всеми миграциями, cookie сессии у браузера, `ACCOUNTS` = `test`. Письма
// без `--letters` наружу не уходят: их ссылки заглушка пишет в журнал wrangler,
// и отсюда их берёт сценарий (`account.mjs` рядом — тот же, что у проверки сайта). Шлюза
// банка у прогона нет — адрес, которого не бывает, — а заказы он кладёт
// в базу уже оплаченными: наружу не уходит ничего.
//
//   node tools/browser/account-run.mjs --work C:/tmp/k179/account [--langs hy,ru,en] [--widths 360,1280] [--shots <папка>]
//
// Полный путь — на каждом языке и ширине; со `--shots` — ещё и снимки видов
// страницы, а `--wait` — сколько мс ждать вида (короче — для копии
// с поломкой, где проверки краснеют по одной). В CI прогона нет: там те же
// шаги идёт `check.mjs` на функции в Node.
//
// Настоящие письма — только рукой, со слова человека: `--letters <файл>` вне
// репозитория, строка 1 — токен Email Sending, строка 2 — адрес, подтверждённый
// у Cloudflare (на Workers Free письма идут только на такие), строка 3, если
// токен не видит своего аккаунта, — его номер. Токен с одним правом Email
// Sending его не видит (вживую 2026-12-23: `/accounts` — 200 и пустой список),
// и вместо третьей строки годится переменная `CLOUDFLARE_ACCOUNT_ID` (номер
// называет `wrangler whoami`). Ни токена, ни адреса прогон не печатает. Путь идёт по языкам по очереди на одной ширине — по три письма на
// язык, — ссылку письма сценарий ждёт файлом `<работа>/<вид>-<язык>.link`
// (её кладёт тот, кто читает ящик), а `--other` шлёт ещё три вида, которых
// в пути нет, на каждом языке и семь писем продавцу — о заказах, которым нужен
// человек (задача 180), и о закрытой на сутки регистрации, — настоящей
// сверкой повода и отметки на базе в памяти: всего 25 писем. `--skip-path` — без пути, только `--other`:
// прогон частями, чтобы сбой в середине не стоил всех писем заново.
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";
import { parseArgs } from "node:util";
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { Browser, Checks, kill, sleep, spawnTree } from "./cdp.mjs";
import { REPO } from "./serve.mjs";
import { BANK, KEY, RECEIPT, accountPath, answered, fullPath, unexpected } from "./account.mjs";
import { lay } from "../deploy/accounts.mjs";
import { database as memory } from "../deploy/orders/test.mjs";

const { values: opt } = parseArgs({
  options: {
    dist: { type: "string", default: "crates/app/dist" },
    work: { type: "string" },
    langs: { type: "string", default: "hy,ru,en" },
    widths: { type: "string", default: "360,1280" },
    port: { type: "string", default: "8830" },
    shots: { type: "string" },
    wait: { type: "string", default: "20000" },
    letters: { type: "string" },
    other: { type: "boolean", default: false },
    "skip-path": { type: "boolean", default: false },
  },
});
if (!opt.work) throw new Error("нужна --work: короткая папка вне рабочей копии");
const WORK = path.resolve(opt.work);
const DIST = path.resolve(REPO, opt.dist);
const SITE = path.join(WORK, "site");
const WRANGLER = path.join(REPO, "tools/deploy/node_modules/wrangler/bin/wrangler.js");
const PORT = Number(opt.port);
// `localhost`, а не 127.0.0.1: письма-заглушки функция пишет в журнал на обоих,
// а cookie с `Secure` и `__Host-` браузер берёт у своего адреса машины.
const ORIGIN = `http://localhost:${PORT}`;
const LOG = path.join(WORK, "wrangler.log");
const checks = new Checks();
const LANGS = opt.langs.split(",");

/// Секреты сервиса писем и адрес из файла `--letters` — или `null`. Номер
/// аккаунта называет сам токен.
async function realLetters() {
  if (!opt.letters) return null;
  const file = path.resolve(opt.letters);
  if (!path.relative(REPO, file).startsWith("..") && !path.isAbsolute(path.relative(REPO, file))) throw new Error("файл с токеном — вне репозитория");
  const [token, to, own] = fs.readFileSync(file, "utf8").split(/\r?\n/).map((line) => line.trim());
  if (!token || !/^[^\s@]+@[^\s@]+$/.test(to ?? "")) throw new Error("в файле нужны токен и адрес — первой и второй строкой");
  let account = own || process.env.CLOUDFLARE_ACCOUNT_ID || null;
  if (account === null) {
    const response = await fetch("https://api.cloudflare.com/client/v4/accounts", { headers: { Authorization: `Bearer ${token}` } });
    const answer = await response.json().catch(() => null);
    if (answer?.success !== true) throw new Error(`Cloudflare токена не принял: ${response.status}, код ${answer?.errors?.[0]?.code}`);
    if (answer.result.length !== 1) throw new Error(`токен видит аккаунтов: ${answer.result.length} — номер нужен третьей строкой файла или в CLOUDFLARE_ACCOUNT_ID`);
    account = answer.result[0].id;
  }
  if (!/^[0-9a-f]{32}$/.test(account)) throw new Error("номер аккаунта — 32 шестнадцатеричных знака");
  return { to, secrets: { EMAIL_ACCOUNT: account, EMAIL_TOKEN: token } };
}
const real = await realLetters();
if (real !== null && opt.widths.includes(",")) throw new Error("с настоящими письмами — одна ширина: --widths 360");

fs.rmSync(WORK, { recursive: true, force: true });
fs.mkdirSync(WORK, { recursive: true });
fs.cpSync(DIST, SITE, { recursive: true });
lay(SITE, path.resolve(DIST, "../dist-accounts"));
/// Адрес сайта — им и ведут ссылки настоящих писем, а не `localhost`: ящик
/// судит о письме и по ссылке, и письма прогона должны быть теми же, что пошлёт
/// сайт. Открывает её сценарий на своём адресе: токен тот же.
const LIVE = "https://kvartik.com";
if (real !== null) {
  const file = path.join(SITE, "_worker.js");
  const code = fs.readFileSync(file, "utf8");
  const from = "url === null ? `https://${SITE}` : url.origin";
  if (code.split(from).length !== 2) throw new Error("в _worker.js не нашлось места адреса ссылок");
  fs.writeFileSync(file, code.replace(from, () => JSON.stringify(LIVE)));
}
// Дата рантайма — та же, что у выкладки: `node:crypto` без флага.
const settings = fs.readFileSync(path.join(REPO, "tools/deploy/wrangler.toml"), "utf8");
const day = /^compatibility_date = "([\d-]+)"/m.exec(settings)[1];
fs.cpSync(path.join(REPO, "tools/deploy/orders/migrations"), path.join(WORK, "migrations"), { recursive: true });
fs.writeFileSync(path.join(WORK, "wrangler.toml"), `name = "kvartik-account-run"
pages_build_output_dir = "site"
compatibility_date = "${day}"

[vars]
ACCOUNTS = "test"
EPG_URL = "https://epg.invalid/payment/rest/"
EPG_USER = "account-run"
EPG_PASSWORD = "account-run"

[[d1_databases]]
binding = "ORDERS"
database_name = "orders"
database_id = "00000000-0000-0000-0000-000000000000"
migrations_dir = "migrations"
`);
let child = null;
// Секреты писем — файлом wrangler для локального запуска; убирается в конце.
const VARS = path.join(WORK, ".dev.vars");
if (real !== null) {
  if (opt.shots) throw new Error("со снимками — без настоящих писем: на них почта человека");
  // Чем бы прогон ни кончился — прервали, упал, — ни токена, ни базы с почтой
  // человека на диске не остаётся, и wrangler с токеном не живёт дальше.
  process.on("exit", () => {
    if (child !== null) kill(child.pid);
    fs.rmSync(VARS, { force: true });
    fs.rmSync(path.join(WORK, ".wrangler"), { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
  });
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => process.exit(130));
}
if (real !== null) fs.writeFileSync(VARS, Object.entries(real.secrets).map(([name, value]) => `${name}="${value}"\n`).join(""));
const env = { ...process.env, WRANGLER_SEND_METRICS: "false", CI: "1" };
delete env.CLAUDECODE;
const applied = spawnSync(process.execPath, [WRANGLER, "d1", "migrations", "apply", "ORDERS", "--local"], { cwd: WORK, env, encoding: "utf8" });
if (applied.status !== 0) throw new Error(`миграции: ${applied.stdout}\n${applied.stderr}`);
const log = fs.openSync(LOG, "a");
child = spawnTree(process.execPath, [WRANGLER, "pages", "dev", "--port", String(PORT)], { cwd: WORK, env, stdio: ["ignore", log, log] });

/// База рантайма — файлом SQLite: им сценарий заводит заказы и читает, что
/// записала функция.
function database() {
  const dir = path.join(WORK, ".wrangler/state/v3/d1/miniflare-D1DatabaseObject");
  const file = fs.readdirSync(dir).find((name) => /^[0-9a-f]{64}\.sqlite$/.test(name));
  const db = new DatabaseSync(path.join(dir, file));
  db.exec("PRAGMA busy_timeout = 5000");
  return db;
}

/// Ссылка последнего письма-заглушки из журнала — она ложится после ответа.
async function letter(kind, to, lang) {
  if (real !== null) {
    const file = path.join(WORK, `${kind}-${lang}.link`);
    console.log(`жду ссылку письма «${kind}» (${lang}) — строкой в ${file}`);
    for (let i = 0; i < 1200; i++) {
      if (fs.existsSync(file)) {
        // Ящик читают минуты, а путь дальше просит «подтвердите» снова: предел
        // «раз в минуту» считается отсюда, как у заглушки, — иначе ушло бы ещё
        // письмо сверх трёх.
        db.prepare("UPDATE letters SET at = ?1").run(Date.now());
        const link = fs.readFileSync(file, "utf8").trim();
        return link.startsWith(`${LIVE}/`) ? ORIGIN + link.slice(LIVE.length) : link;
      }
      const failed = /письмо «\w+» не отправлено.*/.exec(fs.readFileSync(LOG, "utf8"));
      if (failed) throw new Error(failed[0]);
      await sleep(1000);
    }
    return null;
  }
  return stubbed(kind, to, 50);
}

/// Ссылка письма-заглушки вида `kind` на `to` из журнала — или `null`: за
/// `tries` взглядов через 0,2 с его там нет.
async function stubbed(kind, to, tries) {
  for (let i = 0; i < tries; i++) {
    const found = [...fs.readFileSync(LOG, "utf8").matchAll(/письмо-заглушка, наружу не ушло: (\w+) \w+ → (\S+) (\S+)/g)]
      .filter(([, own, email]) => own === kind && email === to).at(-1);
    if (found) return found[3];
    await sleep(200);
  }
  return null;
}

let browser;
let db;
try {
  for (let i = 0; ; i++) {
    try { if ((await fetch(`${ORIGIN}/account/`)).status === 200) break; } catch {}
    if (i > 150) throw new Error(`wrangler не ответил — журнал ${LOG}`);
    await sleep(400);
  }
  const me = await fetch(`${ORIGIN}/api/account/me`, { headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN } });
  checks.check("wrangler: учётная запись включена, без cookie — «не вошёл»", me.status === 401, `${me.status} ${await me.text()}`);
  db = database();
  const other = "0".repeat(32);
  db.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
    VALUES (?1, 'other@example.com', 'AA==', 'AA==', 'scrypt:16384:8:5:32', 'hy', '2026-11-22', ?2, ?2)`).run(other, Date.now());
  let made = 0;
  const backend = {
    letter,
    confirmed: async (email) => (db.prepare("SELECT confirmed FROM accounts WHERE email = ?1").get(email)?.confirmed ?? null) !== null,
    expire: async (email) => {
      db.prepare("DELETE FROM sessions WHERE account = (SELECT id FROM accounts WHERE email = ?1)").run(email);
      db.exec("DELETE FROM attempts");
    },
    full: async (email) => {
      const now = Date.now();
      db.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
        VALUES (?1, ?2, 'AA==', 'AA==', 'scrypt:16384:8:5:32', 'hy', '2026-11-22', ?3, ?3)`).run(crypto.randomBytes(16).toString("hex"), email, now);
      const ask = db.prepare("INSERT INTO attempts (kind, at) VALUES ('register', ?1)");
      db.exec("BEGIN");
      for (let i = 0; i < 200; i += 1) ask.run(now - 3600_000);
      db.exec("COMMIT");
    },
    reopen: async (email) => {
      db.prepare("DELETE FROM accounts WHERE email = ?1").run(email);
      db.exec("DELETE FROM attempts");
    },
    order: async ({ plan, seats, tin, buyer = tin, email, own }) => {
      const id = crypto.randomBytes(16).toString("hex");
      made += 1;
      const now = Date.now() + made;
      db.prepare(`INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, state, checked, paid,
          receipt, receipt_url, key_by, key_issued, key_until, license, buyer_tin)
        VALUES (?1, ?2, ?2, ?3, ?4, ?5, ?6, 'ru', '2026-12-01', 'epg.invalid', 'paid', ?2, ?2, 'issued', ?7, 'test', '2026-12-22', '2027-12-21', ?8, ?9)`)
        .run(id, now, tin, plan, seats, plan === "pro" ? seats * 1_200_000 : 2_400_000, RECEIPT, KEY, buyer ?? "individual");
      const link = db.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, ?2, ?3)");
      if (email !== undefined) link.run(id, other, now);
      if (own !== undefined) link.run(id, db.prepare("SELECT id FROM accounts WHERE email = ?1").get(own).id, now);
      return id;
    },
  };
  browser = await Browser.launch({ work: WORK, name: "account", port: PORT + 500 });
  for (const width of opt["skip-path"] ? [] : opt.widths.split(",").map(Number)) {
    // Предел сайта — 30 попыток каждого вида за десять минут: шести полным
    // путям подряд его мало, а сам он проверен в `test.mjs`.
    db.exec("DELETE FROM attempts");
    const walk = async (lang) => {
      const email = real === null ? `buyer-${lang}-${width}@example.com` : real.to;
      const page = await browser.page({ context: true });
      const shots = opt.shots ? path.join(path.resolve(opt.shots), `${lang}-${width}`) : null;
      // Заказ с «Купить»: шлюза здесь нет, и ответ на него — отсюда, заказом
      // вошедшего, какой записала бы функция (настоящий её ответ — в `check.mjs`
      // и `test.mjs`); остальное идёт к wrangler.
      await answered(page, [ORIGIN], async (request) => {
        if (request.method !== "POST" || new URL(request.url).pathname !== "/api/order") return null;
        const { tin, buyer_tin: buyer } = await request.json();
        const id = await backend.order({ plan: "standard", seats: null, tin, buyer, own: email });
        return Response.json({ order: id, pay: `${BANK}/pay`, signed: true });
      });
      const own = { ...backend, letter: (kind, to) => letter(kind, to, lang) };
      await accountPath({ page, checks, origin: ORIGIN, backend: own, lang, width, tag: " (wrangler)", shots, wait: Number(opt.wait), email });
      const errors = unexpected(page);
      checks.check(`${lang} ${width}: без ошибок в консоли, кроме отказов самих адресов`, errors.length === 0, errors.slice(0, 5).join(" | "));
      await page.close();
    };
    // Настоящие письма — на один адрес: языки по очереди.
    if (real === null) await Promise.all(LANGS.map(walk));
    else for (const lang of LANGS) await walk(lang);
    // Предел писем за сутки — один на сайт: после путей, по одному языку. С
    // настоящими письмами его не закрывают: сброс слал бы письмо сверх счёта.
    for (const lang of real === null ? LANGS : []) {
      const page = await browser.page({ context: true });
      const shots = opt.shots ? path.join(path.resolve(opt.shots), `${lang}-${width}`) : null;
      await fullPath({ page, checks, origin: ORIGIN, backend: { ...backend, letter: (kind, to) => stubbed(kind, to, 15) }, lang, width, tag: " (wrangler)", shots, wait: Number(opt.wait) });
      await page.close();
    }
  }
  if (real !== null && opt.other) {
    fs.copyFileSync(path.join(SITE, "_worker.js"), path.join(WORK, "worker.mjs"));
    const { mailer, tellSeller } = await import(pathToFileURL(path.join(WORK, "worker.mjs")).href);
    for (const lang of LANGS) {
      for (const kind of ["already", "warn", "removed"]) {
        const link = kind === "removed" ? null : `https://kvartik.com${{ hy: "", ru: "/ru", en: "/en" }[lang]}/account/`;
        const sent = await mailer(real.secrets, null).send({ to: real.to, kind, lang, link });
        checks.check(`письмо «${kind}» (${lang}) сервис принял`, sent === true, String(sent));
      }
    }
    // Письма продавцу уходят на его адрес из функции — тот же, что
    // подтверждён для прогона, иначе письмо ушло бы кому не просили.
    const seller = /const SELLER_EMAIL = "([^"]+)"/.exec(fs.readFileSync(path.join(WORK, "worker.mjs"), "utf8"))[1];
    if (seller !== real.to.toLowerCase()) throw new Error("адрес продавца в функции — не адрес прогона");
    const { raw, d1 } = await memory();
    const now = Date.now();
    const minutes = (count) => now - count * 60_000;
    for (const [at, fields] of [
      { state: "mismatch", bank_status: 2, action_code: 0 },
      { state: "stale", created: minutes(4 * 24 * 60), changed: now, bank_status: 1, action_code: -100 },
      { state: "paid", paid: minutes(11) },
      { state: "paid", paid: minutes(61), license: KEY, receipt: "tax_wait", sale_id: "5122" },
      { state: "paid", paid: minutes(61), license: KEY, receipt: "stuck", receipt_error: "409 SRC 31: buyer TIN not found", sale_id: "5123" },
    ].entries()) {
      const order = { created: minutes(70), changed: minutes(61), tin: "07654321", plan: "standard", amount: 2_400_000, lang: "ru", terms: "2026-12-01",
        gateway: "epg.invalid", receipt: "issued", ...fields, id: `${at + 1}0abcdef`.padEnd(32, "0") };
      const names = Object.keys(order);
      raw.prepare(`INSERT INTO orders (${names.join(", ")}) VALUES (${names.map(() => "?").join(", ")})`).run(...Object.values(order));
    }
    // Касса — последней: пока её сбой виден, о заказах без чека не пишется.
    for (const trouble of [undefined, undefined, undefined, undefined, undefined, "401 Invalid API key"]) {
      checks.check("письмо продавцу сервис принял", (await tellSeller({ ORDERS: d1, ...real.secrets }, now, trouble)) === 1);
    }
    // Регистрация закрыта до завтра — отметкой, какую ставит отказ.
    raw.prepare("INSERT INTO notices (id, reason, since) VALUES ('signups', 'signups', ?)").run(now);
    checks.check("письмо продавцу о закрытой регистрации сервис принял", (await tellSeller({ ORDERS: d1, ...real.secrets }, now)) === 1);
    const told = raw.prepare("SELECT reason FROM notices WHERE sent IS NOT NULL ORDER BY reason").all().map((one) => one.reason).join();
    checks.check("письма продавцу: семь поводов — по одному письму, восьмого нет",
      told === "mismatch,no_key,no_receipt,signups,stale,stuck,till" && (await tellSeller({ ORDERS: d1, ...real.secrets }, now)) === 0, told);
    raw.close();
  }
  const left = db.prepare("SELECT (SELECT count(*) FROM accounts) AS accounts, (SELECT count(*) FROM sessions) AS sessions").get();
  checks.check("после удалений в базе — только чужая учётная запись, сессий нет", left.accounts === 1 && left.sessions === 0, JSON.stringify(left));
  db.close();
} catch (error) {
  checks.check("прогон дошёл до конца", false, error.stack);
} finally {
  browser?.close();
  kill(child.pid);
}
checks.summary();
process.exit(checks.failed ? 1 : 0);
