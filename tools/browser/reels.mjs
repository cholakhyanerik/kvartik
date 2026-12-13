// Ролики для Instagram и TikTok (docs/channels/posts.md, разделы 13 и 14;
// решения человека 2026-12-11): запись экрана Kvartik по сценам на
// demo-данных — клипами MP4 1080×1920 (окно телефона 360×640 точек при
// масштабе 3) без звука. Каждый клип — с запасом по времени до и после
// нажатия: секунды сцен подгоняются под настоящую запись голоса человека
// (общая длина 15–20 с), а не голос под таблицу. Клипы — в папку человека
// (OneDrive, Kvartik-namakner\roliki): на сайт они не идут, и в репозитории
// их нет; сведение с голосом и текстом поверх — отдельно.
//
//   node tools/browser/reels.mjs [--dist crates/app/dist] [--work C:/tmp/k270]
//        [--out <папка>] [--langs ru,hy] [--only ip|office] [--rates <адрес>]
//
// Две версии каждого ролика — русская и армянская: данные одни и те же,
// меняются язык окна и язык Chrome. Данные — пример: ИП с учебными ИНН
// 12345678, 23456789… и клиенты лендинга («Example Studio Ltd», «Օրինակ» ՍՊԸ,
// ООО «Пример») — ни одного настоящего лица и номера (Правило 2, «Образец
// назван образцом»; Правило 11). Записи кладутся прямо в базы программы, как
// у `media.mjs`; контора — тоже: первый ИП заводит её ключом «Pro» на экране
// лицензии, как человек, а записи остальных ИП ложатся в её базу по образцу
// той, что написало окно, и каждую новую базу открывает само окно.
//
// Часы — всегда подменённые (`demo.mjs`, `clock`): ролик снимается на своих
// днях, а не на дне запуска, и показывает живой квартал — без «Срок прошёл»
// и «просрочено» (решение человека 2026-12-13); это сценарий проверяет перед
// каждым клипом и после него (`alive`). Ролик ИП — «расчёт до 20 января»:
// карточка «Как закрыть квартал» есть только у кончившегося квартала
// (`tax::steps`), поэтому сцены с ней, с числами, главным экраном и сводкой
// конторы идут 2 января 2027 года (`FAKE_NOW`). Не позже: пробный ключ «Pro»
// конторы — до 09.01.2027, а за `license::SOON_DAYS` (7) дней до конца окно
// говорит о нём окном поверх программы, а уведомлению в кадре не место.
// Сцены с курсом ЦБ — 11 декабря 2026 года (`RATE_NOW`): подсказка берёт курс
// для дня услуги из файла курсов сайта (`tax::cba`), курса будущего дня там
// нет, а выдумывать курс ЦБ нельзя; курс 10 декабря — уже настоящий, и кадр
// тот же, когда бы его ни пересняли. Ключи вводятся тоже на подменённых
// часах: на настоящих срок пробного «Pro» однажды кончится.
//
// Ключи — только из файлов вне репозитория; в вывод и в кадр они не попадают:
// их вводят до начала записи. «Стандарт» на 12345678 — тот же файл, что
// у `media.mjs --key`; «Pro» без ИНН на 10 мест — `kvartik-demo-pro-key.txt`
// (выпустил человек 2026-12-11, последний день 2027-01-09: дни съёмки — до
// него).

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { Browser, sleep } from "./cdp.mjs";
import { alive, clock, go, hasText, must, pageDay, tap, tapFound, typeSlowly } from "./demo.mjs";
import { DEPLOYED, REPO, own } from "./serve.mjs";
import { t } from "./strings.mjs";

const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 ? args[at + 1] : fallback;
};
/// Папка писем продавца — там ключи и клипы, вне репозитория.
const LETTERS = path.join(os.homedir(), "OneDrive", "Documents", "Kvartik-namakner");
const DIST = path.resolve(REPO, opt("dist", "crates/app/dist"));
const WORK = opt("work", "C:/tmp/k270");
const OUT = path.resolve(opt("out", path.join(LETTERS, "roliki")));
if ((OUT + path.sep).toLowerCase().startsWith((path.resolve(REPO) + path.sep).toLowerCase())) {
  throw new Error(`--out: клипы роликов — не в репозиторий (${OUT}): на сайт они не идут`);
}
const LANGS = opt("langs", "ru,hy").split(",");
const ONLY = opt("only", null);
if (ONLY !== null && !["ip", "office"].includes(ONLY)) throw new Error(`--only: знаю ip и office, а не ${ONLY}`);
const RATES = opt("rates", "https://kvartik.com/app/rates.json");
const PORT = 8791;
const ORIGIN = `http://127.0.0.1:${PORT}`;
const FORMAT = 26;
const VERSION = fs.readFileSync(path.join(REPO, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m)[1];

/// Часы страницы для сцен «до 20 января»: суббота, 2 января 2027 года,
/// 11:40 в Ереване (UTC+4). Почему этот день — шапка файла.
const FAKE_NOW = Date.UTC(2027, 0, 2, 7, 40);
/// Часы сцен с курсом ЦБ: пятница, 11 декабря 2026 года, 11:40 в Ереване.
const RATE_NOW = Date.UTC(2026, 11, 11, 7, 40);
/// Последний день пробного ключа «Pro» конторы: дни съёмки — не позже.
const PRO_LAST = "2027-01-09";
for (const at of [FAKE_NOW, RATE_NOW]) {
  if (new Date(at).toISOString().slice(0, 10) > PRO_LAST) throw new Error(`день съёмки позже срока ключа «Pro» ${PRO_LAST}`);
}

/// Ключ из файла `name` в папке писем; в вывод — только путь.
function demoKey(name) {
  const file = path.join(LETTERS, name);
  if (!fs.existsSync(file)) throw new Error(`нет файла ключа ${file}`);
  const text = fs.readFileSync(file, "utf8").trim();
  // Запись ключа — base32 группами через дефис (`license::Key::text`).
  if (!/^[A-Z2-7]+(-[A-Z2-7]+)*$/.test(text)) throw new Error(`в ${file} не запись ключа`);
  console.log("ключ — из", file);
  return text;
}

// ——— Данные ———

/// Идентификатор записи `n` ИП номер `k` — UUID v4 своей серии.
const id = (k, n) => `d3a0c0de-27${k}0-4000-8000-${String(n).padStart(12, "0")}`;
const AT = Date.UTC(2026, 11, 1, 8, 0, 0);
let tick = 0;
const meta = (k, n) => ({ id: id(k, n), modified: AT + (tick++) * 60_000, deleted: null });

/// Клиенты — те же, что у снимков лендинга (`media.mjs`), номер записи —
/// свой у каждого ИП.
const CLIENTS = {
  en: { n: 2, data: { name: "Example Studio Ltd", country: "GB", address: "1 Example Road\nLondon EC1A 1AA", tin: null, tax_id: "GB000000000", currency: "USD", lang: "en", payment_days: 14 } },
  hy: { n: 3, data: { name: "«Օրինակ» ՍՊԸ", country: "AM", address: "ք. Երևան, Օրինակի փ. 10", tin: "87654321", tax_id: "", currency: "AMD", lang: "hy", payment_days: 10 } },
  ru: { n: 4, data: { name: "ООО «Пример»", country: "RU", address: "г. Москва, ул. Примерная, д. 1", tin: null, tax_id: "ИНН 0000000000", currency: "USD", lang: "ru", payment_days: 14 } },
};

const item = (text, price, quantity = 1000) => ({ text, quantity_e3: quantity, price });
/// Счёт (`kind` по умолчанию) или акт: клиент, день выписки и услуги, срок
/// оплаты, строки и оплата; каждый — с отметкой расчётного документа ՊԵԿ.
const doc = (seq, client, day, due, items, { kind = "invoice", paid = null, signed = null } = {}) =>
  ({ kind, seq, client, day, due, items, paid, signed });

/// ИП demo-данных. Первый — ИП снимков лендинга; остальные — для сводки
/// конторы. Имена — от слов «пример», «образец», «проба» (Օրինակ, Նմուշ,
/// Փորձ), ИНН — учебные, счета — нулевые: ни одного настоящего.
const IES = [
  { k: 1, name: { hy: "ԱՁ Անի Օրինակյան", ru: "ИП Ани Оринакян", en: "IE Ani Orinakyan" }, mail: "ani", tin: "12345678",
    birth: 1990, registered: "2025-02-03", applied: "2025-02-05", docs: [
      doc(1, "en", "2026-10-30", "2026-11-13", [item("Web app development, October 2026", 260_000), item("Code review", 4_000, 6_000)], { paid: "2026-11-10" }),
      doc(1, "hy", "2026-11-16", null, [item("Կայքի տեխնիկական սպասարկում, նոյեմբեր", 150_000)], { kind: "act", signed: "2026-11-18" }),
      doc(2, "ru", "2026-11-20", "2026-12-04", [item("Разработка мобильного приложения, ноябрь 2026", 180_000)], { paid: "2026-12-02" }),
      doc(3, "en", "2026-11-30", "2026-12-14", [item("Web app development, November 2026", 260_000)], { paid: "2026-12-09" }),
      doc(4, "en", "2026-12-10", "2026-12-24", [item("Web app development, December sprint", 130_000)], { paid: "2026-12-10" }),
    ] },
  { k: 2, name: { hy: "ԱՁ Դավիթ Նմուշյան", ru: "ИП Давит Нмушян", en: "IE Davit Nmushyan" }, mail: "davit", tin: "23456789",
    birth: 1987, registered: "2024-06-10", applied: "2024-06-14", docs: [
      doc(1, "en", "2026-10-15", "2026-10-29", [item("Backend development, October 2026", 150_000)], { paid: "2026-10-22" }),
      doc(2, "en", "2026-11-16", "2026-11-30", [item("Backend development, November 2026", 150_000)], { paid: "2026-11-24" }),
      doc(3, "en", "2026-12-08", "2026-12-22", [item("Backend development, December 2026", 150_000)], { paid: "2026-12-10" }),
    ] },
  { k: 3, name: { hy: "ԱՁ Մարիամ Փորձյան", ru: "ИП Мариам Пордзян", en: "IE Mariam Pordzyan" }, mail: "mariam", tin: "34567890",
    birth: 1993, registered: "2025-09-01", applied: "2025-09-05", docs: [
      doc(1, "hy", "2026-10-20", null, [item("Դիզայնի ծառայություններ, հոկտեմբեր", 350_000)], { kind: "act", signed: "2026-10-22" }),
      doc(2, "hy", "2026-11-20", null, [item("Դիզայնի ծառայություններ, նոյեմբեր", 350_000)], { kind: "act", signed: "2026-11-23" }),
      doc(1, "ru", "2026-12-04", "2026-12-18", [item("Дизайн интерфейса, декабрь 2026", 90_000)], { paid: "2026-12-09" }),
    ] },
  { k: 4, name: { hy: "ԱՁ Արամ Օրինակյան", ru: "ИП Арам Оринакян", en: "IE Aram Orinakyan" }, mail: "aram", tin: "45678901",
    birth: 1985, registered: "2023-03-15", applied: "2023-03-20", docs: [
      doc(1, "en", "2026-10-30", "2026-11-13", [item("Mobile development, October 2026", 320_000)], { paid: "2026-11-06" }),
      doc(2, "en", "2026-11-30", "2026-12-14", [item("Mobile development, November 2026", 320_000)], { paid: "2026-12-07" }),
    ] },
  { k: 5, name: { hy: "ԱՁ Լիլիթ Նմուշյան", ru: "ИП Лилит Нмушян", en: "IE Lilit Nmushyan" }, mail: "lilit", tin: "56789012",
    birth: 1995, registered: "2026-04-07", applied: "2026-04-10", docs: [
      doc(1, "hy", "2026-11-25", null, [item("Թարգմանության ծառայություններ, նոյեմբեր", 220_000)], { kind: "act", signed: "2026-11-27" }),
      doc(1, "en", "2026-12-09", "2026-12-23", [item("Translation services, December 2026", 70_000)], { paid: "2026-12-10" }),
    ] },
];

/// Реквизиты ИП `ie` — как в профиле и в выпущенных документах.
function seller(ie) {
  const { k } = ie;
  const account = (last) => `160000000000${k}00${last}`;
  return {
    name: ie.name,
    tin: ie.tin,
    registration: `290.000000${k}`,
    address: { hy: `ք. Երևան, Օրինակի փ. ${k}`, ru: `г. Ереван, ул. Примерная ${k}`, en: `${k} Example St\nYerevan 0001, Armenia` },
    phone: "+374 10 000000",
    email: `${ie.mail}@example.com`,
    accounts: [
      { currency: "AMD", number: account(0), bank: "«Օրինակ բանկ» ՓԲԸ", bank_latin: "Example Bank CJSC", swift: null, correspondent: "" },
      { currency: "USD", number: account(1), bank: "«Օրինակ բանկ» ՓԲԸ", bank_latin: "Example Bank CJSC", swift: "EXMPAM22", correspondent: "" },
    ],
  };
}

let usd = [];
/// Курс доллара для дня услуги — опубликованный в последний день публикации
/// до него (НК 16(2)(1) с 2026-07-01: предыдущий рабочий день).
function rate(service) {
  const found = usd.filter(([day]) => day < service).at(-1);
  if (!found) throw new Error(`в курсах ЦБ нет дня до ${service}`);
  return { currency: "USD", per_unit_e4: found[1], date: found[0], source: "manual" };
}

/// Записи базы ИП `ie`: профиль, его клиенты и выпущенные документы.
function book(ie) {
  tick = 0;
  const { k } = ie;
  const me = seller(ie);
  const out = [{ kind: "profile", record: { meta: meta(k, 1), data: {
    ...me, activities: ["62.01.0"], kinds: {}, regime: "turnover", micro: [],
    person: { birth_year: ie.birth, pension_joined: null, pension_applied: null, residency: "citizen", resident: true,
      registered: ie.registered, turnover_applied: ie.applied, stops: [] },
  } } }];
  for (const lang of new Set(ie.docs.map((d) => d.client))) {
    const c = CLIENTS[lang];
    out.push({ kind: "client", record: { meta: meta(k, c.n), data: c.data } });
  }
  ie.docs.forEach((d, i) => {
    const c = CLIENTS[d.client];
    const dollars = c.data.currency === "USD";
    const total = d.items.reduce((sum, it) => sum + Math.round(it.price * it.quantity_e3 / 1000), 0);
    out.push({ kind: "document", record: {
      meta: meta(k, 10 + i),
      data: {
        kind: d.kind, client: id(k, c.n), lang: c.data.lang, currency: c.data.currency, date: d.day, service_date: d.day,
        due: d.due, items: d.items, basis: null, recurring: null, rate: dollars ? rate(d.day) : null, activity: null, income_kind: null,
      },
      issued: { number: { year: 2026, seq: d.seq }, seller: me, buyer: c.data, logo: null },
      annulled: null,
      signed: d.signed,
      settlement: { day: d.day, number: `Ա ${String(k * 1000 + 10 + i).padStart(10, "0")}` },
      payments: d.paid ? [{ date: d.paid, amount: total }] : [],
    } });
  });
  return out.map(({ kind, record }) =>
    ({ key: [kind, record.meta.id], value: JSON.stringify({ format_version: FORMAT, record }) }));
}

// ——— Окно ———

const STORED = ["hy", "ru", "en"].map((lang) => t("StorageTitle", lang));
const READY = `return [...document.querySelectorAll("#backup h2")].some((h) => ${JSON.stringify(STORED)}.includes(h.textContent)) ? true : null;`;

/// Часы страницы — `at` (мс UTC) с перезагрузки: рабочий экран и день
/// подмены, иначе ошибка.
async function at(page, ms) {
  await clock(page, ms);
  await page.reload();
  await must(page, READY, "рабочий экран", 60000);
  const day = await pageDay(page);
  if (day !== new Date(ms).toISOString().slice(0, 10)) throw new Error(`часы страницы — ${day}`);
}

/// Окно телефона для ролика: 360×640 точек при масштабе 3 — кадр 1080×1920,
/// касания, тема — основная, тёмная (запись темы устройства не задана, а
/// тема системы окну не указ), движение окна включено (ролик показывает, как
/// оно выглядит).
async function phone(page) {
  await page.send("Emulation.setDeviceMetricsOverride", { width: 360, height: 640, deviceScaleFactor: 3, mobile: true });
  await page.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
  await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "no-preference" }] });
  // «Скопировать» пишет в буфер только из вкладки в фокусе и с разрешением.
  await page.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await page.browser.send("Browser.grantPermissions", { origin: ORIGIN, browserContextId: page.contextId,
    permissions: ["clipboardReadWrite", "clipboardSanitizedWrite"] });
}

/// Программа на языке `lang` в своём контексте браузера, ещё без данных,
/// на часах `ms`.
async function open(browser, lang, ms) {
  const page = await browser.page({ context: true });
  page.lang = lang;
  await page.go(`${ORIGIN}/app/`);
  await page.eval(`localStorage.setItem("kvartik.lang", ${JSON.stringify(lang)});
    localStorage.setItem("kvartik.last_backup", String(Date.now()));
    localStorage.setItem("kvartik.seen_version", ${JSON.stringify(VERSION)});
    return true;`);
  await page.send("Emulation.setLocaleOverride", { locale: LOCALE[lang] });
  await phone(page);
  await at(page, ms);
  frames(page);
  return page;
}

/// Положить записи `rows` в базу `base` одной транзакцией — базу заводит
/// окно, сюда она приходит готовой.
async function put(page, base, rows) {
  const done = await page.eval(`const rows = ${JSON.stringify(rows)};
    if (!(await indexedDB.databases()).some((d) => d.name === ${JSON.stringify(base)})) return { error: "нет базы ${base}" };
    const db = await new Promise((ok, no) => { const r = indexedDB.open(${JSON.stringify(base)}); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
    await new Promise((ok, no) => {
      const tx = db.transaction("records", "readwrite", { durability: "strict" });
      for (const row of rows) tx.objectStore("records").put(row.value, row.key);
      tx.oncomplete = ok; tx.onerror = () => no(tx.error);
    });
    db.close(); return rows.length;`);
  if (done !== rows.length) throw new Error(`записи не легли в ${base}: ${JSON.stringify(done)}`);
}

/// Ввести ключ на экране лицензии, как человек (`media.mjs`, `enterKey`):
/// до начала записи — ключа в кадре нет. `done` — ключ слов окна о принятом
/// ключе: у «Стандарта» — `LicenseEntered`, у «Pro» — `LicenseProEntered`
/// (до первого места подстановки).
async function enterKey(page, lang, key, done = "LicenseEntered") {
  await go(page, "#/license");
  const label = t("LicenseKey", lang);
  await must(page, `return [...document.querySelectorAll("label")].some((l) => l.getClientRects().length > 0
    && (l.firstChild?.textContent ?? "").trim() === ${JSON.stringify(label)} && l.querySelector("textarea")) ? true : null;`,
  "поле ключа", 30000);
  await page.type(label, key);
  await page.click(t("LicenseEnter", lang));
  await must(page, hasText(t(done, lang).split("{}")[0]), "ключ введён", 20000);
}

/// Контора из ИП `IES`: первый — в базе `kvartik` с ключом «Pro», который
/// заводит контору; записи остальных — по образцу записи первого, которую
/// написало окно, а их базы окно открывает само (`kvartik.base` вкладки).
async function office(page, lang, pro) {
  await put(page, "kvartik", book(IES[0]));
  await page.reload();
  await must(page, READY, "рабочий экран первого ИП", 60000);
  await enterKey(page, lang, pro, "LicenseProEntered");
  const first = await must(page, `if (localStorage.getItem("kvartik.office") === null) return null;
    if (!(await indexedDB.databases()).some((d) => d.name === "kvartik-office")) return null;
    const db = await new Promise((ok, no) => { const r = indexedDB.open("kvartik-office"); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
    const rows = await new Promise((ok, no) => {
      const store = db.transaction("records").objectStore("records");
      const keys = store.getAllKeys(), values = store.getAll();
      values.onsuccess = () => ok(keys.result.map((key, i) => ({ key, value: values.result[i] })));
      values.onerror = () => no(values.error);
    });
    db.close();
    return rows.find((row) => row.key[0] === "ip") ?? null;`, "контора с первым ИП", 30000);
  const template = JSON.parse(first.value);
  const rows = IES.slice(1).map((ie, i) => {
    const ipId = id(ie.k, 900);
    const record = { ...template.record,
      meta: { id: ipId, modified: FAKE_NOW - 3_600_000 + i * 1000, deleted: null },
      base: `kvartik-ip-${ipId}`, profile: id(ie.k, 1), name: ie.name, tin: ie.tin,
      added: template.record.added, added_at: FAKE_NOW - 3_600_000 + (i + 1) * 60_000 };
    return { key: ["ip", ipId], value: JSON.stringify({ format_version: template.format_version, record }) };
  });
  await put(page, "kvartik-office", rows);
  for (const ie of IES.slice(1)) {
    const base = `kvartik-ip-${id(ie.k, 900)}`;
    await page.eval(`sessionStorage.setItem("kvartik.base", ${JSON.stringify(base)}); return true;`);
    await page.reload();
    await must(page, `return (await indexedDB.databases()).some((d) => d.name === ${JSON.stringify(base)}) ? true : null;`, `база ${base}`, 30000);
    await must(page, READY, `рабочий экран ${base}`, 60000);
    await put(page, base, book(ie));
  }
  await page.eval(`sessionStorage.setItem("kvartik.base", "kvartik"); return true;`);
  await page.reload();
  await must(page, READY, "рабочий экран конторы", 60000);
}

// ——— Запись ———

/// Слушатель кадров screencast у страницы: кадры идут в открытый клип.
function frames(page) {
  page.sink = null;
  page.on((msg) => {
    if (msg.method !== "Page.screencastFrame") return;
    const { data, metadata, sessionId } = msg.params;
    page.send("Page.screencastFrameAck", { sessionId }).catch(() => {});
    if (!page.sink) return;
    const file = path.join(page.sink.dir, `${String(page.sink.list.length).padStart(5, "0")}.jpg`);
    fs.writeFileSync(file, Buffer.from(data, "base64"));
    page.sink.list.push({ file, at: metadata.timestamp });
  });
}

/// Клип `name`: `lead` мс неподвижного кадра, действие `act`, ещё `tail` мс.
/// Кадры — `Page.startScreencast` по их времени (как ролик лендинга): каждый
/// держится до следующего, последний — до конца записи.
async function clip(page, name, act, { lead = 1500, tail = 3500 } = {}) {
  const dir = path.join(WORK, "frames", name);
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  await page.send("Page.bringToFront");
  await alive(page, page.lang, `клип ${name}`);
  page.sink = { dir, list: [] };
  await page.send("Page.startScreencast", { format: "jpeg", quality: 95, maxWidth: 1080, maxHeight: 1920, everyNthFrame: 1 });
  await sleep(lead);
  await act();
  await sleep(tail);
  await alive(page, page.lang, `клип ${name}, конец`);
  const end = Date.now() / 1000;
  const list = page.sink.list;
  page.sink = null;
  await page.send("Page.stopScreencast");
  if (list.length === 0) throw new Error(`клип ${name}: ни одного кадра`);
  encode(name, list, dir, end);
}

/// Кадры клипа — в MP4 H.264 30 кадров в секунду без звука, качеством для
/// сведения, а первый и последний кадр — в `<work>/look/` для глазного
/// прогона.
function encode(name, list, dir, end) {
  const lines = [];
  list.forEach((f, i) => {
    const next = list[i + 1]?.at ?? Math.max(end, f.at + 0.5);
    lines.push(`file '${f.file.replaceAll("\\", "/")}'`, `duration ${Math.max(0.001, next - f.at).toFixed(4)}`);
  });
  lines.push(`file '${list.at(-1).file.replaceAll("\\", "/")}'`);
  const concat = path.join(dir, "list.txt");
  fs.writeFileSync(concat, lines.join("\n"));
  fs.mkdirSync(OUT, { recursive: true });
  const mp4 = path.join(OUT, `${name}.mp4`);
  execFileSync("ffmpeg", ["-y", "-hide_banner", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", concat,
    "-vf", "scale=1080:1920:flags=lanczos,fps=30,format=yuv420p", "-an", "-c:v", "libx264", "-preset", "slow", "-crf", "16",
    "-profile:v", "high", "-movflags", "+faststart", mp4]);
  const look = path.join(WORK, "look");
  fs.mkdirSync(look, { recursive: true });
  fs.copyFileSync(list[0].file, path.join(look, `${name}-a.jpg`));
  fs.copyFileSync(list.at(-1).file, path.join(look, `${name}-z.jpg`));
  const seconds = (end - list[0].at).toFixed(1);
  console.log(`  клип ${name}.mp4 — ${seconds} с, кадров ${list.length}, ${fs.statSync(mp4).size} Б`);
}

/// Прокрутить окно, чтобы `selector` стал у верха, — до записи, без движения.
async function placeTop(page, selector) {
  const r = await page.eval(`await document.fonts.ready;
    const el = [...document.querySelectorAll(${JSON.stringify(selector)})].find((e) => e.getClientRects().length > 0);
    if (!el) return { error: "нет видимого ${selector}" };
    window.scrollTo({ top: el.getBoundingClientRect().top + window.scrollY - 12, behavior: "instant" }); return true;`);
  if (r !== true) throw new Error(r?.error ?? JSON.stringify(r));
  await sleep(700);
}

const scrollBy = (page, top) => page.eval(`window.scrollBy({ top: ${top}, behavior: "smooth" }); return true;`);

/// Новый счёт клиенту в долларах до подсказки курса ЦБ и «Подставить»:
/// клиент, строка и цена — по буквам, «Дальше», нажатие «Подставить».
/// Без «Подставить» (курса нет в файле) — ошибка: сцена о нём.
async function rateScene(page, lang, name, line) {
  await go(page, "#/documents");
  await sleep(1200);
  await clip(page, name, async () => {
    await tap(page, t("DocNewInvoice", lang));
    await sleep(1300);
    await tap(page, CLIENTS.en.data.name, { contains: true });
    await sleep(1100);
    await typeSlowly(page, t("ItemText", lang), line.text, 70);
    await sleep(500);
    await typeSlowly(page, t("ItemPrice", lang), line.price, 150);
    await sleep(1200);
    await tap(page, t("DocNextReview", lang));
    const use = t("CbaRateUse", lang);
    await must(page, `return [...document.querySelectorAll("button")].some((b) => b.textContent.trim() === ${JSON.stringify(use)} && b.getClientRects().length > 0) ? true : null;`,
      "«Подставить» у курса ЦБ", 15000);
    await page.eval(`const b = [...document.querySelectorAll("button")].find((b) => b.textContent.trim() === ${JSON.stringify(use)} && b.getClientRects().length > 0);
      b.scrollIntoView({ behavior: "smooth", block: "center" }); return true;`);
    await sleep(1800);
    await tap(page, use);
  }, { lead: 1200, tail: 4000 });
}

/// Что набирает счёт сцены с курсом: счёт британскому клиенту — по-английски.
const LINES = {
  ru: { text: "Mobile app improvements, December", price: "900" },
  hy: { text: "UI design review, December", price: "650" },
};

/// Ролик ИП (posts.md, раздел 13): сцены 2 января — шаги закрытия, числа,
/// прокрутка к «Скопировать всё», главный, — потом 11 декабря — счёт
/// с курсом ЦБ. Номер в имени клипа — номер сцены в таблице раздела.
async function ipReel(browser, lang, standard) {
  const page = await open(browser, lang, FAKE_NOW);
  await put(page, "kvartik", book(IES[0]));
  await page.reload();
  await must(page, READY, "рабочий экран с данными", 60000);
  await enterKey(page, lang, standard);
  const reel = (n, what) => `ip-${lang}-${n}-${what}`;

  await go(page, "#/tax", hasText(t("TaxStepsTitle", lang)));
  await sleep(1200);
  await placeTop(page, "section.quarter-steps");
  await clip(page, reel(4, "steps"), () => scrollBy(page, 260), { lead: 2000, tail: 3500 });

  await go(page, "#/report", hasText(t("ReportRows", lang)));
  await sleep(1200);
  await placeTop(page, "section.report-section");
  // «Скопировать» у налога первой строки дохода — графа «Налог [Գ]».
  const tax = t("ReportColTax", lang);
  await clip(page, reel(1, "numbers"), () => tapFound(page,
    `[...document.querySelectorAll("li.report-field button.round")].find((b) => (b.getAttribute("aria-label") ?? "").endsWith(${JSON.stringify(tax)}))`,
    "«Скопировать» у налога строки"), { lead: 1500, tail: 3500 });

  await page.eval(`window.scrollTo({ top: 0, behavior: "instant" }); return true;`);
  await sleep(800);
  const all = t("ReportCopyAll", lang);
  await clip(page, reel(2, "form"), () => page.eval(`const b = [...document.querySelectorAll("button")].find((b) => b.textContent.trim() === ${JSON.stringify(all)});
    b.scrollIntoView({ behavior: "smooth", block: "center" }); return true;`), { lead: 1200, tail: 4000 });

  await go(page, "#/", READY);
  await sleep(1500);
  await page.eval(`window.scrollTo({ top: 0, behavior: "instant" }); return true;`);
  await clip(page, reel(5, "home"), () => sleep(0), { lead: 2500, tail: 3000 });

  await at(page, RATE_NOW);
  await rateScene(page, lang, reel(3, "rate"), LINES[lang]);
  return page;
}

/// Ролик бухгалтерам (posts.md, раздел 14): сводка конторы, «Открыть» ИП
/// и его главный, его числа со «Скопировать всё», копия — 2 января, потом
/// 11 декабря — счёт с курсом ЦБ у того же ИП.
async function officeReel(browser, lang, pro) {
  const page = await open(browser, lang, FAKE_NOW);
  await office(page, lang, pro);
  const reel = (n, what) => `office-${lang}-${n}-${what}`;

  await go(page, "#/office", `return document.querySelectorAll("ul.office-summary > li").length === ${IES.length}
    && ![...document.querySelectorAll("ul.office-summary .entry-meta")].some((e) => e.textContent === ${JSON.stringify(t("OfficeSummaryFailed", lang))}) ? true : null;`);
  await sleep(1500);
  await placeTop(page, "ul.office-summary");
  await page.eval(`window.scrollBy({ top: -90, behavior: "instant" }); return true;`);
  await sleep(500);
  await clip(page, reel(1, "summary"), () => scrollBy(page, 320), { lead: 2000, tail: 3500 });

  // «Открыть» у второго ИП — в списке над сводкой; ИП открывается
  // перезагрузкой страницы, поэтому его главный — своим клипом.
  await page.eval(`window.scrollTo({ top: 0, behavior: "instant" }); return true;`);
  await sleep(800);
  const second = IES[1].name[lang];
  const openLabel = t("OfficeOpen", lang);
  await clip(page, reel("2a", "open"), () => tapFound(page,
    `[...document.querySelectorAll("li")].find((li) => li.textContent.includes(${JSON.stringify(second)}) && li.querySelector(".office-actions"))
      ?.querySelector(".office-actions button, .office-actions a")`, `«${openLabel}» у ${second}`), { lead: 1500, tail: 1200 });
  await must(page, READY, "рабочий экран второго ИП", 60000);
  await must(page, `return document.querySelector("p.office-bar")?.textContent.includes(${JSON.stringify(second)}) ? true : null;`, "открыт второй ИП", 30000);
  // Перезагрузка оставляет экран конторы — главный открытого ИП своим адресом.
  // Метка срока пробного «Pro» («Лицензия: ещё 8 дней») — на высоте карточки
  // текста поверх (y 90… точек, `reel-cut.mjs`), которая её закрывает
  // (решение человека 2026-12-12): в «Kvartik Night» над датой — строка
  // открытого ИП, и с верха страницы метка ниже карточки.
  await go(page, "#/", READY);
  await sleep(1500);
  const placed = await page.eval(`const chip = [...document.querySelectorAll("a.chip")].find((c) => c.getClientRects().length > 0);
    if (!chip) return { error: "нет метки срока ключа" };
    window.scrollTo({ top: chip.getBoundingClientRect().top + window.scrollY - 100, behavior: "instant" }); return true;`);
  if (placed !== true) throw new Error(placed?.error ?? JSON.stringify(placed));
  await clip(page, reel("2b", "home"), () => sleep(0), { lead: 2500, tail: 2500 });

  await go(page, "#/report", hasText(t("ReportRows", lang)));
  await sleep(1200);
  await page.eval(`window.scrollTo({ top: 0, behavior: "instant" }); return true;`);
  await sleep(500);
  await clip(page, reel("3a", "numbers"), () => tap(page, t("ReportCopyAll", lang)), { lead: 1500, tail: 3500 });

  await go(page, "#/backup");
  await sleep(1500);
  await page.eval(`window.scrollTo({ top: 0, behavior: "instant" }); return true;`);
  await clip(page, reel("3b", "backup"), () => scrollBy(page, 200), { lead: 2000, tail: 3000 });

  await at(page, RATE_NOW);
  await rateScene(page, lang, reel(4, "rate"), LINES[lang]);
  return page;
}

const LOCALE = { hy: "hy-AM", ru: "ru-RU", en: "en-US" };
const standard = ONLY !== "office" ? demoKey("kvartik-demo-key.txt") : null;
const pro = ONLY !== "ip" ? demoKey("kvartik-demo-pro-key.txt") : null;
const rates = Buffer.from(await (await fetch(RATES)).arrayBuffer());
usd = JSON.parse(rates).currencies.USD;
const server = own(DIST, PORT, { extra: { ...DEPLOYED, "/app/rates.json": rates } });
console.log("клипы — в", OUT);
try {
  for (const lang of LANGS) {
    for (const kind of ["ip", "office"].filter((k) => ONLY === null || ONLY === k)) {
      console.log(`${kind} ${lang}`);
      // Язык Chrome — языком окна: поля даты он пишет по своему языку; масштаб 3 —
      // чтобы screencast отдавал кадры в пикселях устройства, 1080×1920.
      process.env.CHROME_ARGS = `--lang=${LOCALE[lang]} --force-device-scale-factor=3`;
      const browser = await Browser.launch({ work: WORK, name: `reels-${kind}-${lang}`, port: 9341 });
      try {
        const page = kind === "ip" ? await ipReel(browser, lang, standard) : await officeReel(browser, lang, pro);
        const errors = [...new Set(page.errors)];
        if (errors.length) console.log("  ошибки страницы:", errors.slice(0, 5).join(" | "));
        await page.close();
      } finally {
        browser.close();
      }
    }
  }
} finally {
  await server.stop();
}
