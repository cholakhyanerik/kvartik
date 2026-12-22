// Учётная запись покупателя вживую на машине (задача 179): собранный сайт
// с накладкой на настоящем `wrangler pages dev` — функция сайта в workerd, база
// D1 со всеми миграциями, cookie сессии у браузера, `ACCOUNTS` = `test`. Письма
// наружу не уходят: их ссылки заглушка пишет в журнал wrangler, и отсюда их
// берёт сценарий (`account.mjs` рядом — тот же, что у проверки сайта). Шлюза
// банка у прогона нет — адрес, которого не бывает, — а заказы он кладёт
// в базу уже оплаченными: наружу не уходит ничего.
//
//   node tools/browser/account-run.mjs --work C:/tmp/k179/account [--langs hy,ru,en] [--widths 360,1280] [--shots <папка>]
//
// Полный путь — на каждом языке и ширине; со `--shots` — ещё и снимки видов
// страницы, а `--wait` — сколько мс ждать вида (короче — для копии
// с поломкой, где проверки краснеют по одной). В CI прогона нет: там те же
// шаги идёт `check.mjs` на функции в Node.
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";
import { parseArgs } from "node:util";
import { spawnSync } from "node:child_process";
import { Browser, Checks, kill, sleep, spawnTree } from "./cdp.mjs";
import { REPO } from "./serve.mjs";
import { KEY, RECEIPT, accountPath, unexpected } from "./account.mjs";
import { lay } from "../deploy/accounts.mjs";

const { values: opt } = parseArgs({
  options: {
    dist: { type: "string", default: "crates/app/dist" },
    work: { type: "string" },
    langs: { type: "string", default: "hy,ru,en" },
    widths: { type: "string", default: "360,1280" },
    port: { type: "string", default: "8830" },
    shots: { type: "string" },
    wait: { type: "string", default: "20000" },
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

fs.rmSync(WORK, { recursive: true, force: true });
fs.mkdirSync(WORK, { recursive: true });
fs.cpSync(DIST, SITE, { recursive: true });
lay(SITE, path.resolve(DIST, "../dist-accounts"));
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
const env = { ...process.env, WRANGLER_SEND_METRICS: "false", CI: "1" };
delete env.CLAUDECODE;
const applied = spawnSync(process.execPath, [WRANGLER, "d1", "migrations", "apply", "ORDERS", "--local"], { cwd: WORK, env, encoding: "utf8" });
if (applied.status !== 0) throw new Error(`миграции: ${applied.stdout}\n${applied.stderr}`);
const log = fs.openSync(LOG, "a");
const child = spawnTree(process.execPath, [WRANGLER, "pages", "dev", "--port", String(PORT)], { cwd: WORK, env, stdio: ["ignore", log, log] });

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
async function letter(kind, to) {
  for (let i = 0; i < 50; i++) {
    const found = [...fs.readFileSync(LOG, "utf8").matchAll(/письмо-заглушка, наружу не ушло: (\w+) \w+ → (\S+) (\S+)/g)]
      .filter(([, own, email]) => own === kind && email === to).at(-1);
    if (found) return found[3];
    await sleep(200);
  }
  return null;
}

let browser;
try {
  for (let i = 0; ; i++) {
    try { if ((await fetch(`${ORIGIN}/account/`)).status === 200) break; } catch {}
    if (i > 150) throw new Error(`wrangler не ответил — журнал ${LOG}`);
    await sleep(400);
  }
  const me = await fetch(`${ORIGIN}/api/account/me`, { headers: { "Sec-Fetch-Site": "same-origin", Origin: ORIGIN } });
  checks.check("wrangler: учётная запись включена, без cookie — «не вошёл»", me.status === 401, `${me.status} ${await me.text()}`);
  const db = database();
  const other = "0".repeat(32);
  db.prepare(`INSERT INTO accounts (id, email, hash, salt, params, lang, privacy, created, confirmed)
    VALUES (?1, 'other@example.com', 'AA==', 'AA==', 'scrypt:16384:8:5:32', 'hy', '2026-11-22', ?2, ?2)`).run(other, Date.now());
  let made = 0;
  const backend = {
    letter,
    confirmed: async (email) => (db.prepare("SELECT confirmed FROM accounts WHERE email = ?1").get(email)?.confirmed ?? null) !== null,
    order: async ({ plan, seats, tin, email }) => {
      const id = crypto.randomBytes(16).toString("hex");
      made += 1;
      const now = Date.now() + made;
      db.prepare(`INSERT INTO orders (id, created, changed, tin, plan, seats, amount, lang, terms, gateway, state, checked, paid,
          receipt, receipt_url, key_by, key_issued, key_until, license)
        VALUES (?1, ?2, ?2, ?3, ?4, ?5, ?6, 'ru', '2026-12-01', 'epg.invalid', 'paid', ?2, ?2, 'issued', ?7, 'test', '2026-12-22', '2027-12-21', ?8)`)
        .run(id, now, tin, plan, seats, plan === "pro" ? seats * 1_200_000 : 2_400_000, RECEIPT, KEY);
      if (email !== undefined) db.prepare("INSERT INTO account_orders (order_id, account, added) VALUES (?1, ?2, ?3)").run(id, other, now);
      return id;
    },
  };
  browser = await Browser.launch({ work: WORK, name: "account", port: PORT + 500 });
  for (const width of opt.widths.split(",").map(Number)) {
    // Предел сайта — 30 попыток каждого вида за десять минут: шести полным
    // путям подряд его мало, а сам он проверен в `test.mjs`.
    db.exec("DELETE FROM attempts");
    await Promise.all(opt.langs.split(",").map(async (lang) => {
      const page = await browser.page({ context: true });
      const shots = opt.shots ? path.join(path.resolve(opt.shots), `${lang}-${width}`) : null;
      await accountPath({ page, checks, origin: ORIGIN, backend, lang, width, tag: " (wrangler)", shots, wait: Number(opt.wait) });
      const errors = unexpected(page);
      checks.check(`${lang} ${width}: без ошибок в консоли, кроме отказов самих адресов`, errors.length === 0, errors.slice(0, 5).join(" | "));
      await page.close();
    }));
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
