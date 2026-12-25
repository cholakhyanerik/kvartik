// Собранный сайт — в браузере (задача 60): части wasm, формы, копия и работа
// без сети — на выпускной сборке, как её получат люди. Шаг CI после
// `trunk build --release`; на машине — так же:
//
//   node tools/browser/check.mjs [--dist crates/app/dist] [--work <папка>]
//
// Зачем. Браузерные тесты идут на тестовом wasm, который никто не режет:
// точки разреза там — обычные `async fn` (`crates/app/src/ui/split.rs`).
// Хук сборки проверяет разрез статически (`crates/sw/src/wasm.rs`), но рисует
// ли часть экран, собирает ли копию и приходит ли без сети из кэша service
// worker, видно только здесь. Программа разреза держится за внутренности
// wasm-bindgen (на 0.2.128 она уже ломалась — leptos#4870): после
// обновления сборка прошла бы зелёной, а экраны перестали бы открываться.
//
// Что проверяется, по порядку:
// 0. Функция сайта `_worker.js` — в Node, без браузера: отдаёт wasm программы
//    его копией уровнем brotli 11 (задача 109), а когда нельзя — самим wasm;
//    принимает заказы ключей и сверяет их оплату у шлюза-подмены на базе
//    SQLite с миграциями D1 (задача 90, `tools/deploy/orders/test.mjs`).
// 1. Часть не загрузилась — окно говорит словами и даёт «Отмену», а снятая
//    блокировка открывает экран (`.claude/rules/features/pwa.md`, «Формы и
//    действия по нажатию — частями wasm»). Лендинг (задача 34): страница
//    каждого языка со своим оформлением и ссылкой в программу, без прокрутки
//    вбок на телефоне, калькулятор отвечает числом ядра и прячет ненужные поля,
//    «Открыть Kvartik» берёт введённое с собой и программа предлагает его в
//    профиль, а старый адрес программы `/#/…` ведёт в /app/ на тот же экран.
//    Несколько ИП (задача 38): второй заводится и открывается перезагрузкой, и
//    первый открывается снова. Согласие на сверку ИНН (задача 106): ссылки
//    экрана лицензии — цветом ссылок программы, а не синим браузера (0.0.153).
// 2. С сетью: восстановление образца копии, экраны и их формы, карточка
//    выпущенного документа, PDF, выгрузка с закрытым кварталом, разошедшимся
//    с поданным, новая копия, свои цвета настроек и они же после
//    перезагрузки (задача 88), ИИ-помощник с поставщиком-подменой за
//    настоящим CSP (задача 102) — каждая из десяти частей;
//    и все части `dist/app/split_*.wasm` загружены. Курс ЦБ (задача 43):
//    программа выкладки пишет из образца ответа ЦБ тот же файл курсов, что
//    читает тест ядра, программа берёт его со своего сайта, помнит
//    и подсказывает у поля курса формы книги. «Установить» на
//    главном экране — и без вопроса браузера, и раскладка, которую видно
//    только с настоящим CSS: раздел с отступом под карточкой налога.
// 3. Сервер выключен: программа открывается из кэша service worker, и те же
//    экраны, формы, карточка, PDF и тексты лицензий работают без сети.
// 4. Новая версия (задача 67): на сервере — копия сборки новой версией. Пока
//    открыта форма или начат ввод вне формы, над экраном только слова; всё
//    закрыли — новая сборка включается сама, страница перезагружается,
//    и встаёт окно «Что нового». Так же — при заходе на страницу. Сломанное,
//    это заперло бы программу или стёрло бы начатое у всех, кто получит
//    следующую версию.
// Везде — без плашки сбоя и без ошибок в консоли.
//
// Почему так:
// - Минуты CI считаются (CLAUDE.md, Правило 11): один язык, одна ширина,
//   а не глазной прогон по языкам и ширинам.
// - Сервер — свой (`serve.mjs`): отвечает, как Cloudflare Pages, и сжимает
//   всё при старте, а не при первом запросе.
// - Блокировка части — `Network.setBlockedURLs` в своём контексте браузера
//   и мимо service worker (`Network.setBypassServiceWorker`): он при первом
//   заходе сам скачивает весь сайт и забирает страницу (`clients.claim`
//   в `sw.js`), и часть пришла бы из его кэша мимо блокировки. Загрузчик
//   частей (`wasm_split_cli_support` 0.2.5) пишет отказ заблокированной
//   части в консоль (`console.error` в `wrapAsyncCb`) — это его код,
//   человеку он не мешает, и провалом здесь не считается.
// - «Без сети» — выключенный сервер, а не эмуляция (Правило 2).

import { parseArgs } from "node:util";
import { pathToFileURL } from "node:url";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import zlib from "node:zlib";
import { Browser, Checks, DEVICES, sleep } from "./cdp.mjs";
import { REPO, newVersion, own } from "./serve.mjs";
import { samples, t } from "./strings.mjs";
import { parse as parseCba, render as renderRates } from "../deploy/rates.mjs";
import { changedPages, indexKey, pages as sitemapPages, request as indexNowRequest } from "../deploy/indexnow.mjs";
import { accountSite, accounts, bounces, letters, orders, receipts, refusals, seller, signups } from "../deploy/orders/test.mjs";
import { laid, lay, opened } from "../deploy/accounts.mjs";
import { MARK as CHECK_MARK, lay as layCheck, marked, none as noneChecked } from "../deploy/check-address.mjs";
import { KEY, RECEIPT, accountPath, fullPath, receiptPath, answered, unexpected } from "./account.mjs";

const { values: opt } = parseArgs({
  options: {
    dist: { type: "string", default: "crates/app/dist" },
    work: { type: "string" },
    lang: { type: "string", default: "ru" },
    port: { type: "string", default: "8810" },
    only: { type: "string" },
  },
});
const DIST = path.resolve(REPO, opt.dist);
/// Накладка с учётной записью покупателя (задача 179) — рядом со сборкой.
const DIST_ACCOUNTS = path.resolve(DIST, "../dist-accounts");
/// Строка «это адрес проверки» для предпросмотров — тоже рядом.
const DIST_CHECK = path.resolve(DIST, "../dist-check");
// Своя временная папка (профили Chrome) убирается в конце; названная — нет.
const WORK = opt.work ? path.resolve(opt.work) : fs.mkdtempSync(path.join(os.tmpdir(), "kvartik-check-"));
fs.mkdirSync(WORK, { recursive: true });
const PORT = Number(opt.port);
const ORIGIN = `http://127.0.0.1:${PORT}`;
// Курсы ЦБ (задача 43): файл курсов кладёт на сайт выкладка, а не сборка, —
// сервер проверки отдаёт образец, который читает и тест ядра (`tax::cba`).
const RATES_DIR = path.join(REPO, "crates/core/tests/rates");
const RATES_FILE = fs.readFileSync(path.join(RATES_DIR, "rates.json"), "utf8");
const SERVED = { quality: 5, extra: { "/app/rates.json": RATES_FILE } };
const s = (key) => t(key, opt.lang);
const checks = new Checks();
// Страница «Купить» (задача 35) на языке `lang` — `release::buy_path`,
// а цена и счёт продавца — константы `release.rs`: проверка читает их оттуда
// же, откуда их берёт сборка, а не держит свою копию.
const buyPath = (lang) => (lang === "hy" ? "/buy/" : `/${lang}/buy/`);
// Страница «Отзывы и предложения» (задача 114) — `release::feedback_path`,
// а почта и Telegram продавца — `release::EMAIL` и `TELEGRAM`.
const feedbackPath = (lang) => (lang === "hy" ? "/feedback/" : `/${lang}/feedback/`);
// Страница для бухгалтеров (задача 159) — `landing::accountants_path`.
const accountantsPath = (lang) => (lang === "hy" ? "/accountants/" : `/${lang}/accountants/`);
// Страница о налоге с оборота (задача 118) — `landing::tax_path`.
const taxPath = (lang) => (lang === "hy" ? "/tax/" : `/${lang}/tax/`);
// Руководства (задача 128) — `landing::guide_path`: папка руководства в папке
// страницы языка.
const guidePath = (lang, slug) => `${lang === "hy" ? "/" : `/${lang}/`}${slug}/`;
const RELEASE = fs.readFileSync(path.join(REPO, "crates/core/src/release.rs"), "utf8");
const ACCOUNT = RELEASE.match(/pub const ACCOUNT: &str = "(\d+)";/)?.[1];
const PRICE = RELEASE.match(/pub const PRICE: Money = Money::new\(([\d_]+), Currency::Amd\);/)?.[1]?.replaceAll("_", "");
// Цена «Pro» (задача 103) — вторая карточка той же страницы.
const PRO_PRICE = RELEASE.match(/pub const PRO_PRICE: Money = Money::new\(([\d_]+), Currency::Amd\);/)?.[1]?.replaceAll("_", "");
const EMAIL = RELEASE.match(/pub const EMAIL: &str = "([^"]+)";/)?.[1];
const TELEGRAM = RELEASE.match(/pub const TELEGRAM: &str = "([^"]+)";/)?.[1];
// Телефон продавца (задача 90) — ссылкой `tel:` в подвале каждой страницы.
const PHONE_LINK = RELEASE.match(/pub const PHONE_LINK: &str = "([^"]+)";/)?.[1];
// Мест в «Pro» (задача 173): «К оплате» за 25 мест — цена «Pro» за место × 25.
const PRO_SEATS = RELEASE.match(/pub const PRO_SEATS: u8 = (\d+);/)?.[1];
if (!ACCOUNT || !PRICE || !PRO_PRICE || !EMAIL || !TELEGRAM || !PHONE_LINK || !PRO_SEATS) {
  throw new Error("в crates/core/src/release.rs не нашлись ACCOUNT, PRICE, PRO_PRICE, EMAIL, TELEGRAM, PHONE_LINK и PRO_SEATS");
}

// Рабочий экран: база открыта, разделы прочитаны — под экраном копии встают
// слова о хранении на языке окна (с 0.0.142; так же в skill browser-run).
// С 0.0.20 признаком было поле выбора файла копии, встававшее тогда же, но
// с задачи 91 экран копии рисуется с первого показа, а слова о хранении —
// в главном wasm и в тот же миг, что поле раньше.
const STORED = ["hy", "ru", "en"].map((lang) => t("StorageTitle", lang));
const WORKING = `return [...document.querySelectorAll("#backup h2")].some((h) =>
  ${JSON.stringify(STORED)}.includes(h.textContent)) ? true : null;`;
// Поле выбора файла копии — когда экран копии показан и база открыта.
const BACKUP_FILE = `input[type=file][accept=".json,application/json"]`;
const CONTROLLER = `return navigator.serviceWorker.controller ? navigator.serviceWorker.controller.scriptURL : null;`;
const VISIBLE = (selector) =>
  `return [...document.querySelectorAll(${JSON.stringify(selector)})].some((e) => e.getClientRects().length > 0) || null;`;
const HIDDEN = (selector) =>
  `return [...document.querySelectorAll(${JSON.stringify(selector)})].some((e) => e.getClientRects().length > 0) ? null : true;`;
// Видимый текст внутри раздела экрана: спрятанное `innerText` не отдаёт.
const TEXT_IN = (scope, text) =>
  `return document.querySelector(${JSON.stringify(scope)})?.innerText.includes(${JSON.stringify(text)}) ? true : null;`;
const NO_PANIC = `return document.getElementById("panic") ? null : true;`;

// Стили частей (задача 171): в `<head>` — подмножество `base.css` первого
// кадра, а ссылку на полный `base.css` сборка пишет с меткой
// `release::LATER_STYLES` вместо `stylesheet` (`crates/sw/src/styles.rs`),
// и включает её окно с первым видом из части (`platform::styles`). Класс,
// которого в подмножестве нет, рисуют только части: элемент с ним, вставший
// раньше полного файла, — экран части без своего вида. Сторож (`GUARD`)
// ставится до первого скрипта и копит такие классы в `sessionStorage`
// вкладки — и через перезагрузки.
const LATER = RELEASE.match(/pub const LATER_STYLES: &str = "([^"]+)";/)?.[1];
const APP_PAGE = fs.readFileSync(path.join(DIST, "app/index.html"), "utf8");
const FIRST_CSS = APP_PAGE.match(/href="?\/app\/(base-first-[0-9a-f]+\.css)/)?.[1];
// Полный файл — по имени, а не по метке: ссылку с чужой меткой окно не
// включит, и это должен поймать сторож, а не разбор страницы.
const FULL_CSS = APP_PAGE.match(/href="?\/app\/(base-[0-9a-f]{16}\.css)/)?.[1];
if (!LATER || !FIRST_CSS || !FULL_CSS) {
  throw new Error(`в странице программы нет подмножества base.css или ссылки «${LATER}» на полный (задача 171)`);
}
const classesOf = (file) => new Set([...fs.readFileSync(path.join(DIST, "app", file), "utf8")
  .matchAll(/\.([A-Za-z_-][A-Za-z0-9_-]*)/g)].map((m) => m[1]));
const FIRST_CLASSES = classesOf(FIRST_CSS);
const PART_CLASSES = [...classesOf(FULL_CSS)].filter((c) => !FIRST_CLASSES.has(c));
const GUARD = `(() => {
  const part = new Set(${JSON.stringify(PART_CLASSES)});
  const full = () => [...document.styleSheets].some((s) => s.href?.endsWith(${JSON.stringify(`/app/${FULL_CSS}`)}));
  const note = (el) => {
    const c = [...el.classList].find((c) => part.has(c));
    if (!c) return;
    const seen = JSON.parse(sessionStorage.getItem("check.unstyled") ?? "[]");
    if (!seen.includes(c)) sessionStorage.setItem("check.unstyled", JSON.stringify([...seen, c]));
  };
  new MutationObserver((records) => {
    if (full()) return;
    for (const r of records) {
      if (r.type === "attributes") { if (r.target.nodeType === 1) note(r.target); continue; }
      for (const n of r.addedNodes) if (n.nodeType === 1) { note(n); n.querySelectorAll("[class]").forEach(note); }
    }
  }).observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ["class"] });
})();`;
// Классы частей, вставшие без полного `base.css`, — пусто, если не было.
const UNSTYLED = `return sessionStorage.getItem("check.unstyled") ?? "[]";`;
// Полный `base.css` лёг, а подмножество первого кадра снято.
const FULL_APPLIED = `const sheets = [...document.styleSheets].map((s) => s.href ?? "");
  return sheets.some((h) => h.endsWith(${JSON.stringify(`/app/${FULL_CSS}`)}))
    && !sheets.some((h) => h.endsWith(${JSON.stringify(`/app/${FIRST_CSS}`)})) ? true : null;`;
// Полного `base.css` нет ни в стилях страницы, ни в её запросах.
const FULL_UNTOUCHED = `return document.querySelector(${JSON.stringify(`link[rel="${LATER}"]`)})
  && !performance.getEntriesByType("resource").some((e) => e.name.endsWith(${JSON.stringify(`/app/${FULL_CSS}`)}))
  && [...document.styleSheets].some((s) => s.href?.endsWith(${JSON.stringify(`/app/${FIRST_CSS}`)})) ? true : null;`;
/// Виден ли текст внутри раздела — выражением, для своих условий.
const SHOWN_IN = (scope, text) =>
  `document.querySelector(${JSON.stringify(scope)})?.innerText.includes(${JSON.stringify(text)})`;

async function go(page, hash) {
  await page.eval(`location.hash = ${JSON.stringify(hash)}; return true;`);
  await sleep(300);
}

/// Видимая кнопка раздела `scope` с текстом или `aria-label` `label`.
const BUTTON = (scope, label) => `[...document.querySelectorAll(${JSON.stringify(`${scope} button`)})].find((b) =>
  (b.textContent.trim() === ${JSON.stringify(label)} || b.getAttribute("aria-label") === ${JSON.stringify(label)})
  && b.getClientRects().length > 0)`;

async function press(page, scope, label) {
  const pressed = await page.eval(`const b = ${BUTTON(scope, label)}; if (!b) return null; b.click(); return true;`);
  return pressed === true;
}

/// Кольцо фокуса с клавиатуры на странице сайта: все остановки Tab от начала
/// страницы до последнего элемента — настоящими нажатиями клавиши, а не
/// `focus()`, иначе `:focus-visible` браузер решает по-своему. Возвращает
/// число остановок, из них кнопок и вопросов `<summary>` (`controls`:
/// проверка не должна пройти, не дойдя до них), и те, у которых кольцо не
/// `--focus` 3 px сплошной линией. Без своего правила кнопке и вопросу
/// `<summary>` кольцо рисует браузер (`outline: auto`) цветом системы — на
/// машине автора то rgb(16, 16, 16), то rgb(229, 151, 0), около 2:1 на
/// кремовом фоне (Chrome 158, живой прогон «Купить» 2026-12-05). Цвет
/// `--focus` — вычисленным цветом пробы: у переменной в нём запись `#…`,
/// а у `outline-color` — `rgb(…)`.
///
/// Начало — щелчком в пустой угол шапки: после `blur()` Chrome ведёт Tab
/// от последнего фокуса, и обход начался бы с середины страницы. Конец —
/// на последнем элементе, без Tab за него: такой Tab уводит фокус из
/// вкладки, и headless Chrome его не возвращает — ни щелчком, ни Tab
/// обратно, — а следующие страницы открываются без фокуса
/// (`document.hasFocus()` — `false`), `focus()` поля не шлёт `focusin`,
/// и калькулятор лендинга, который грузится по нему, молчал (Chrome
/// 158.0.8127.108, 2026-12-05).
async function rings(page) {
  await page.send("Page.bringToFront");
  await page.eval(`document.activeElement?.blur(); scrollTo(0, 0); return true;`);
  for (const type of ["mousePressed", "mouseReleased"]) {
    await page.send("Input.dispatchMouseEvent", { type, x: 1, y: 1, button: "left", clickCount: 1 });
  }
  // Последний элемент страницы, который берёт фокус Tab-ом: порядок Tab
  // у сайта — порядок разметки (положительных `tabindex` нет).
  const last = await page.eval(`window.lastStop = [...document.querySelectorAll(
      "a[href], button, input, select, textarea, summary, [tabindex], video[controls], iframe")]
    .filter((e) => e.tabIndex >= 0 && !e.disabled && e.getClientRects().length > 0 && !e.closest("[inert]")).at(-1);
    return window.lastStop ? true : null;`);
  const tab = { key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 };
  const foreign = [];
  let stops = 0;
  let controls = 0;
  let done = false;
  for (let i = 0; i < 300 && last === true && !done; i++) {
    await page.send("Input.dispatchKeyEvent", { type: "keyDown", ...tab });
    await page.send("Input.dispatchKeyEvent", { type: "keyUp", ...tab });
    const at = await page.eval(`const e = document.activeElement;
      if (!e || e === document.body) return "end";
      const probe = document.createElement("i");
      probe.style.color = "var(--focus)";
      document.body.append(probe);
      const focus = getComputedStyle(probe).color;
      probe.remove();
      const s = getComputedStyle(e);
      const ok = e.matches(":focus-visible") && s.outlineStyle === "solid" && s.outlineWidth === "3px" && s.outlineColor === focus;
      const control = e.matches("button, summary") ? "control " : "";
      return (e === window.lastStop ? "last " : "") + control + (ok ? "ok" : e.tagName.toLowerCase() + " «"
        + (e.textContent || e.getAttribute("aria-label") || "").trim().slice(0, 40)
        + "»: " + s.outlineStyle + " " + s.outlineWidth + " " + s.outlineColor);`);
    if (at === "end" || typeof at !== "string") break;
    stops += 1;
    done = at.startsWith("last ");
    const what = at.replace(/^last /, "");
    if (what.startsWith("control ")) controls += 1;
    if (what.replace(/^control /, "") !== "ok") foreign.push(what.replace(/^control /, ""));
  }
  await page.eval(`document.activeElement?.blur(); delete window.lastStop; return true;`);
  return { stops, controls, foreign, ended: done };
}

/// Экран открывает свою форму и закрывает её. Экран и его форма — одна
/// часть (`ui/split.rs`), поэтому кнопка и форма ищутся внутри раздела
/// экрана: на компьютере «Новый счёт» есть ещё и в меню, вне части, и
/// проверка прошла бы без неё. Ширина — телефонная: там своя кнопка
/// нового счёта у экрана, а у меню её нет.
const FORMS = [
  { name: "Счета", hash: "#/documents", scope: "#documents", open: "DocNewInvoice", close: "Back",
    shown: VISIBLE("#documents .wizard-head"), gone: HIDDEN("#documents .wizard-head") },
  { name: "Клиенты", hash: "#/clients", scope: "#clients", open: "ClientAdd", close: "Back",
    shown: VISIBLE("#clients .wizard-head"), gone: HIDDEN("#clients .wizard-head") },
  // Форма книги — элементом, а не заголовком «Новый доход»: так с 0.0.229
  // зовётся и кнопка, которая её открывает (задача 133).
  { name: "Книга", hash: "#/ledger", scope: "#ledger", open: "LedgerAddIncome", close: "Cancel",
    shown: VISIBLE("#ledger form.operation"), gone: HIDDEN("#ledger form.operation") },
  { name: "Профиль", hash: "#/profile", scope: "#profile", open: "ProfileEdit", close: "Cancel",
    shown: VISIBLE("#profile-accounts"), gone: HIDDEN("#profile-accounts") },
];

/// Экраны без формы: их содержимое рисует часть экрана — налог (задача 19),
/// годовые платежи (задача 20), сроки (задача 21), числа для расчёта
/// (задача 24), лицензия (задача 25), «О программе» (задача 31) и настройки
/// (задача 88). «Сверьте расчёт с бухгалтером» части годовых платежей
/// и сроков, слова о полях формы — часть чисел, о ключе и ссылку на
/// страницу «Купить» своего языка (задача 35) — часть лицензии, правила
/// налога и ссылку на отзывы (задача 114) — часть «О программе», а слова о кружке у курсора — часть
/// настроек рисуют всегда, и с профилем, и без него.
const SCREENS = [
  { name: "Налог", hash: "#/tax", shown: TEXT_IN("#tax", s("TaxTurnover")) },
  { name: "Годовые платежи", hash: "#/annual", shown: TEXT_IN("#annual", s("TaxCheck")) },
  { name: "Сроки", hash: "#/deadlines", shown: TEXT_IN("#deadlines", s("DeadlinesShiftRule")) },
  { name: "Числа для расчёта", hash: "#/report", shown: TEXT_IN("#report", s("ReportAbout")) },
  { name: "Лицензия", hash: "#/license", shown: `return document.querySelector('#license a[href="${buyPath(opt.lang)}"]')
      && document.querySelector("#license")?.innerText.includes(${JSON.stringify(s("LicenseGives"))}) ? true : null;` },
  // «О программе» ведёт на «Отзывы и предложения» своего языка (задача 114)
  // новой вкладкой — как на условия.
  { name: "О программе", hash: "#/about", shown: `return document.querySelector('#about a[href="${feedbackPath(opt.lang)}"][target="_blank"]')
      && document.querySelector("#about")?.innerText.includes(${JSON.stringify(s("AboutRules"))}) ? true : null;` },
  { name: "Настройки", hash: "#/settings", shown: TEXT_IN("#settings", s("SettingsCursorHint")) },
  // Другое устройство (задача 110): слова о нём — часть экрана. Камеру здесь
  // не включают: у браузера проверки её нет, и отказ ушёл бы в консоль.
  { name: "Другое устройство", hash: "#/sync", shown: TEXT_IN("#sync", s("SyncAbout")) },
  // На адресе проверки пары у рамки нет, и окно говорит, где помощник;
  // саму рамку проверяет шаг «ИИ-помощник» — под своими адресами.
  { name: "ИИ-помощник", hash: "#/ask", shown: TEXT_IN("#ask", s("AiFrameAlone")) },
];

async function screens(page, when) {
  for (const screen of SCREENS) {
    await go(page, screen.hash);
    checks.check(`${when}: экран «${screen.name}»`, await page.waitFor(screen.shown));
  }
  await licenses(page, when);
}

/// Тексты лицензий (задача 51): блок «О программе» раскрывается файлом,
/// который пишет сборка (`crates/sw/src/licenses.rs`), а приходит файл и без
/// сети — из кэша service worker. В нём — все четыре раздела и крейты Leptos,
/// у которых своего файла лицензии нет.
async function licenses(page, when) {
  await go(page, "#/about");
  const opened = await page.waitFor(`const summary = document.querySelector("#about details.licenses > summary");
    if (!summary || !summary.getClientRects().length) return null;
    if (!summary.parentElement.open) summary.click();
    return true;`);
  const got = opened && await page.waitFor(`const pre = document.querySelector("#about details.licenses[open] pre.licenses-text");
    if (!pre) return null;
    const text = pre.textContent;
    return { parts: ["SIL OPEN FONT LICENSE", "The Rust Standard Library (Rust ", "UNICODE LICENSE V3", "4. Rust crates"]
        .filter((part) => !text.includes(part)),
      leptos: text.includes("leptos 0.") && text.includes("Copyright (c) 2022 Greg Johnston"),
      wide: document.documentElement.scrollWidth > document.documentElement.clientWidth };`);
  checks.check(`${when}: тексты лицензий`, got && got.parts.length === 0 && got.leptos && !got.wide, JSON.stringify(got));
}

/// Тема окна (задача 168) и свои цвета (задача 88) на собранном сайте. Тема —
/// тёмная, основная; «Светлая» в настройках ставит метку `data-theme` на
/// `<html>` и запись устройства, образец фона идёт за ней (экран, показанный
/// однажды, не снимается — найдено глазным прогоном задачи 88), а первый кадр
/// после перезагрузки — уже светлый: копия палитры светлой темы в кэше, как
/// у своих цветов. «Тёмная» снимает метку, запись и копию. Выбранный фон
/// встаёт на страницу сразу — его ставит часть настроек, — а после
/// перезагрузки его ставит главный wasm из записи устройства, ещё до части.
/// «Вернуть цвета программы» снимает его со страницы и с устройства.
///
/// С 0.0.156 (задача 89) свой фон — уже в первом кадре, до wasm: копию
/// палитры окно кладёт в кэш, а service worker вписывает в страницу ссылку
/// на неё и тему её мета-тегу. Первый кадр меряет `firstFrame`: окно ещё не
/// поставило на `<html>` ни одного свойства, а фон уже свой. Ссылку снимает
/// часть настроек, когда загрузились части. Без своих цветов копии нет,
/// и первый кадр — в цветах программы.
async function settings(page) {
  const SURFACE = `getComputedStyle(document.documentElement).getPropertyValue("--surface").trim()`;
  const SWATCH = `return document.querySelector("#settings input[type=color]")?.value === ${SURFACE} ? true : null;`;
  const THEME = (value) => `const radio = document.querySelector('#settings input[name="theme"][value="${value}"]');
    if (!radio || !radio.getClientRects().length) return null;
    if (!radio.checked) radio.click();`;
  await go(page, "#/settings");
  checks.check("настройки: образец фона — фон темы окна", await page.waitFor(SWATCH));
  const dark = await page.eval(`return ${SURFACE};`);
  checks.check("настройки: тема — тёмная, без метки и записи", await page.eval(`
    return document.documentElement.dataset.theme === undefined && localStorage.getItem("kvartik.theme") === null
      && document.querySelector('#settings input[name="theme"][value="dark"]')?.checked ? true : null;`), dark);
  const light = await page.waitFor(`${THEME("light")}
    return document.documentElement.dataset.theme === "light" && localStorage.getItem("kvartik.theme") === "light"
      && ${SURFACE} !== ${JSON.stringify(dark)} ? ${SURFACE} : null;`);
  checks.check("настройки: «Светлая» — метка на странице и запись устройства", light);
  checks.check("настройки: светлая тема — образец фона за ней", await page.waitFor(SWATCH, 3000));
  const lightCopy = await page.waitFor(`const look = await caches.match("look.css", { cacheName: "kvartik.look" });
    return look && look.headers.get("Kvartik-Scheme") === "light" && (await look.text()).includes("--surface:${light};")
      ? look.headers.get("Kvartik-Mark") : null;`);
  checks.check("настройки: копия светлой темы — в кэше", lightCopy);
  const lightFirst = await firstFrame(page);
  const lightBack = await page.eval(`const probe = document.createElement("div");
    probe.style.setProperty("color", ${JSON.stringify(light)}); document.body.append(probe);
    const rgb = getComputedStyle(probe).color; probe.remove(); return rgb;`);
  checks.check("настройки: светлая тема — с первого кадра, до wasm",
    lightFirst && lightFirst.background === lightBack && lightFirst.inline === 0 && lightFirst.link === lightCopy
      && lightFirst.scheme === "light", JSON.stringify({ lightFirst, lightBack }));
  checks.check("настройки: светлая — и после перезагрузки, а ссылку на копию окно сняло",
    (await page.waitFor(WORKING)) && (await page.waitFor(`return document.documentElement.dataset.theme === "light"
      && ${SURFACE} === ${JSON.stringify(light)} && !document.querySelector("link[data-look]") ? true : null;`)));
  await go(page, "#/settings");
  checks.check("настройки: «Тёмная» — метки, записи и копии нет",
    await page.waitFor(`${THEME("dark")}
      return document.documentElement.dataset.theme === undefined && localStorage.getItem("kvartik.theme") === null
        && ${SURFACE} === ${JSON.stringify(dark)} && !(await caches.has("kvartik.look")) ? true : null;`));
  const picked = await page.waitFor(`const field = document.querySelector("#settings input[type=color]");
    if (!field || !field.getClientRects().length) return null;
    field.value = "#0b1d33";
    field.dispatchEvent(new Event("input", { bubbles: true }));
    return ${SURFACE} === "#0b1d33" ? true : null;`);
  checks.check("настройки: свой фон встал на страницу", picked);
  const copied = await page.waitFor(`const look = await caches.match("look.css", { cacheName: "kvartik.look" });
    return look && (await look.text()).includes("--surface:#0b1d33;") ? look.headers.get("Kvartik-Mark") : null;`);
  checks.check("настройки: копия своих цветов — в кэше", copied);
  const first = await firstFrame(page);
  checks.check("настройки: свой фон — с первого кадра, до wasm",
    first && first.background === "rgb(11, 29, 51)" && first.inline === 0 && first.link === copied
      && first.scheme === "dark", JSON.stringify(first));
  checks.check("настройки: свой фон — и после перезагрузки, а ссылку на копию окно сняло",
    (await page.waitFor(WORKING)) && (await page.waitFor(`return ${SURFACE} === "#0b1d33"
      && !document.querySelector("link[data-look]") ? true : null;`)));
  await go(page, "#/settings");
  const reset = await page.waitFor(`return ${BUTTON("#settings", s("ColorsResetAll"))} ? true : null;`);
  checks.check("настройки: «Вернуть цвета программы» есть", reset && await press(page, "#settings", s("ColorsResetAll")));
  checks.check("настройки: цвета программы вернулись", await page.waitFor(`
    return document.documentElement.style.getPropertyValue("--surface") === ""
      && localStorage.getItem("kvartik.colors") === null ? true : null;`));
  checks.check("настройки: копии своих цветов больше нет",
    await page.waitFor(`return (await caches.has("kvartik.look")) ? null : true;`));
  const plain = await firstFrame(page);
  const background = (await page.waitFor(WORKING))
    && await page.eval(`return getComputedStyle(document.documentElement).backgroundColor;`);
  checks.check("настройки: без своих цветов первый кадр — в цветах программы",
    plain && plain.link === null && plain.scheme === "dark" && plain.background === background,
    `${JSON.stringify(plain)}, после запуска — ${background}`);
}

/// ИИ-помощник (задачи 102 и 111) на собранном сайте — рамкой своего
/// происхождения, с настоящими CSP обоих: окно `https://kvartik.com/app/`
/// и рамка `https://ai.kvartik.com/` — подменой протокола DevTools
/// (`Fetch.enable`): их файлы отдают свои серверы проверки из `dist/`
/// и `dist-ai/` с заголовками из своих `_headers`, а в сеть не уходит ничего.
/// Так и пары происхождений — те, что в выкладке: окно знает свою рамку,
/// а рамка — своё окно (`ai::frame`). Service worker у окна здесь нет —
/// `navigator.serviceWorker` снят до первого скрипта, и окно работает, как
/// в браузере без него (`platform::pwa::container`): скрипт service worker
/// браузер берёт мимо перехвата страницы, и встал бы настоящий `sw.js`
/// с настоящего сайта, а с ним и запросы частей туда (2026-11-20).
/// Поставщик — подменой тоже: запрос к четырём адресам перехватывается уже
/// после того, как браузер сверил его с CSP, и получает поток SSE, как от
/// Anthropic. Предварительный запрос CORS (`OPTIONS`) — подменой: Chrome
/// показывает его перехвату (по протоколу DevTools, «Fetch.requestPaused»).
/// Что проверяется: ключ 0.0.158 окно стирает, а рамке не отдаёт, и ключ
/// вписывают в самой рамке; ответ встаёт в рамке со ссылкой цветом программы; запрос несёт
/// ключ, версию API и вопрос; CSP рамки не пускает другой путь поставщика
/// и чужой адрес, а CSP окна — и самого поставщика: дверь из окна закрыта;
/// «Убрать ключ» стирает ключ в рамке, и строка налога это знает; рамка,
/// открытая сама по себе, говорит, где помощник.
const AI_ANSWER = "Срок — до 20 января. Подробнее: https://www.arlis.am/hy/acts/230455";
const DIST_AI = path.resolve(DIST, "../dist-ai");
const SITE = "https://kvartik.com";
const FRAME = "https://ai.kvartik.com";

/// Тело функции — в рамке помощника, в отдельном мире
/// (`Page.createIsolatedWorld`): DOM и хранилище рамки, а переменных её
/// скриптов там не видно. Ошибка — `{ error }`.
async function inFrame(page, code) {
  try {
    const { frameTree } = await page.send("Page.getFrameTree");
    const frame = (frameTree.childFrames ?? []).find((child) => child.frame.url.startsWith(`${FRAME}/`));
    if (!frame) return { error: "нет рамки помощника" };
    const { executionContextId } = await page.send("Page.createIsolatedWorld", { frameId: frame.frame.id, worldName: "check" });
    const r = await page.send("Runtime.evaluate", {
      expression: `(async () => { ${code} })()`, contextId: executionContextId, awaitPromise: true, returnByValue: true,
    });
    if (r.exceptionDetails) return { error: r.exceptionDetails.exception?.description ?? r.exceptionDetails.text };
    return r.result.value;
  } catch (e) { return { error: String(e) }; }
}

async function inFrameWait(page, code, ms = 20000) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    const v = await inFrame(page, code);
    if (v && !v.error) return v;
    await sleep(200);
  }
  return null;
}

/// Ввести текст в поле рамки по подписи.
const FRAME_TYPE = (label, text) => `const el = [...document.querySelectorAll("label")]
  .find((l) => (l.firstChild?.textContent ?? "").trim() === ${JSON.stringify(label)})?.querySelector("input, textarea");
  if (!el) return null;
  el.value = ${JSON.stringify(text)};
  el.dispatchEvent(new Event("input", { bubbles: true }));
  return true;`;

/// Стили частей без service worker (задача 171; задача 170 — его бывает нет
/// во встроенных браузерах приложений): части грузит не `split::preload`,
/// а первый вид из части, и полный `base.css` идёт вместе с ней из сети.
/// Экран первого запуска его не грузит; экраны, формы, карточка и PDF —
/// со стилями. Задержанный файл экран части ждёт «Загрузкой…», а не встаёт
/// голым; не пришедший — слова о сбое с «Отменой», и следующий показ
/// пробует снова.
async function partStyles(browser) {
  const alone = async (run) => {
    const page = await browser.page({ context: true });
    await page.send("Page.addScriptToEvaluateOnNewDocument", { source: "delete Navigator.prototype.serviceWorker;" });
    await page.send("Page.addScriptToEvaluateOnNewDocument", { source: GUARD });
    await page.emulate(360);
    try {
      await run(page);
    } finally {
      await page.send("Fetch.disable").catch(() => {});
      await page.close();
    }
  };
  await alone(async (page) => {
    await page.go(`${ORIGIN}/app/`);
    checks.check("без service worker: экран первого запуска", await page.waitFor(VISIBLE(".welcome")));
    checks.check("без service worker: экран первого запуска — без полного base.css", await page.eval(FULL_UNTOUCHED));
    await page.setLang(opt.lang);
    checks.check("без service worker: рабочий экран", await page.waitFor(WORKING));
    await restore(page);
    await rates(page, "без service worker");
    await forms(page, "без service worker");
    await screens(page, "без service worker");
    await card(page, "без service worker");
    checks.check("без service worker: полный base.css лёг, подмножество снято", await page.waitFor(FULL_APPLIED));
    checks.check("без service worker: ни одного вида из части без полного base.css",
      (await page.eval(UNSTYLED)) === "[]", await page.eval(UNSTYLED));
    checks.check("без service worker: без плашки сбоя", await page.eval(NO_PANIC));
    const errors = [...new Set(page.errors)];
    checks.check("без service worker: без ошибок в консоли", errors.length === 0, errors.slice(0, 8).join(" | "));
  });
  // Задержанный и не пришедший полный файл: экран счетов, открытый первым.
  let hold = "delay";
  const pause = (page) => {
    page.on((msg) => {
      if (msg.method !== "Fetch.requestPaused") return;
      const { requestId } = msg.params;
      if (hold === "fail") page.send("Fetch.failRequest", { requestId, errorReason: "Failed" }).catch(() => {});
      else setTimeout(() => page.send("Fetch.continueRequest", { requestId }).catch(() => {}), hold === "delay" ? 2500 : 0);
    });
    return page.send("Fetch.enable", { patterns: [{ urlPattern: `*/app/${FULL_CSS}`, requestStage: "Request" }] });
  };
  // Экран счетов встал — в нём есть элемент с классом части, а «Загрузки…»
  // нет: кнопки над списком рисует главный wasm, и по ним этого не видно.
  const loading = TEXT_IN("#documents", s("PartLoading"));
  const shown = `const part = new Set(${JSON.stringify(PART_CLASSES)});
    return !${SHOWN_IN("#documents", s("PartLoading"))} && [...document.querySelectorAll("#documents [class]")]
      .some((el) => el.getClientRects().length > 0 && [...el.classList].some((c) => part.has(c))) ? true : null;`;
  await alone(async (page) => {
    await page.go(`${ORIGIN}/app/`);
    await page.eval(`localStorage.setItem("kvartik.lang", ${JSON.stringify(opt.lang)}); return true;`);
    await pause(page);
    await page.fresh(`${ORIGIN}/app/#/documents`);
    checks.check("полный base.css задержан: экран счетов ждёт его «Загрузкой…»", await page.waitFor(loading, 2000));
    checks.check("полный base.css задержан: экран счетов встал, когда он пришёл", await page.waitFor(shown, 15000));
    checks.check("полный base.css задержан: ни одного вида из части без него",
      (await page.eval(UNSTYLED)) === "[]", await page.eval(UNSTYLED));
  });
  await alone(async (page) => {
    await page.go(`${ORIGIN}/app/`);
    await page.eval(`localStorage.setItem("kvartik.lang", ${JSON.stringify(opt.lang)}); return true;`);
    hold = "fail";
    await pause(page);
    await page.fresh(`${ORIGIN}/app/#/documents`);
    checks.check("полный base.css не пришёл: экран счетов говорит о сбое, «Отмена» на месте",
      await page.waitFor(`return ${SHOWN_IN("#documents", s("PartFailed"))} && ${BUTTON("#documents", s("Cancel"))} ? true : null;`));
    checks.check("полный base.css не пришёл: ни одного вида из части без него",
      (await page.eval(UNSTYLED)) === "[]", await page.eval(UNSTYLED));
    hold = "pass";
    await press(page, "#documents", s("Cancel"));
    await page.waitFor(VISIBLE("#home"));
    await go(page, "#/documents");
    checks.check("полный base.css не пришёл: следующий показ экрана счетов пробует снова и встаёт",
      await page.waitFor(shown, 15000));
    checks.check("полный base.css пришёл со второго раза: подмножество снято", await page.waitFor(FULL_APPLIED));
  });
}

async function assistant(browser) {
  if (!fs.existsSync(path.join(DIST_AI, "index.html"))) {
    checks.check("ИИ-помощник: сайт рамки собран", false, `${DIST_AI} — нет index.html`);
    return;
  }
  const frameServer = own(DIST_AI, PORT + 9, { extra: {} });
  // Своя вкладка в своём контексте: хранилище `kvartik.com` — с чистого
  // листа, а первая вкладка браузера остаётся следующим шагам.
  const page = await browser.page({ context: true });
  const misses = [];
  const sse = [
    `event: message_start\ndata: {"type":"message_start","message":{}}\n\n`,
    `event: content_block_delta\ndata: ${JSON.stringify({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: AI_ANSWER } })}\n\n`,
    `event: message_delta\ndata: {"type":"message_delta","delta":{"stop_reason":"end_turn"}}\n\n`,
    `event: message_stop\ndata: {"type":"message_stop"}\n\n`,
  ].join("");
  const seen = [];
  const cors = [
    { name: "Access-Control-Allow-Origin", value: "*" },
    { name: "Access-Control-Allow-Headers", value: "*, authorization, x-api-key" },
    { name: "Access-Control-Allow-Methods", value: "POST" },
  ];
  // Своё — со своих серверов проверки, с их заголовками: тело — уже
  // разжатое, поэтому без `content-encoding` и длины.
  const proxied = async (requestId, request, base) => {
    const url = new URL(request.url);
    const response = await fetch(`${base}${url.pathname}${url.search}`, { method: request.method, redirect: "manual" });
    if (response.status !== 200) misses.push(`${response.status} ${request.url}`);
    const body = Buffer.from(await response.arrayBuffer());
    const responseHeaders = [...response.headers]
      .filter(([name]) => !["content-encoding", "content-length", "transfer-encoding", "connection"].includes(name))
      .map(([name, value]) => ({ name, value }));
    return page.send("Fetch.fulfillRequest", {
      requestId, responseCode: response.status, responseHeaders, body: body.toString("base64"),
    });
  };
  page.on((msg) => {
    if (msg.method !== "Fetch.requestPaused") return;
    const { requestId, request } = msg.params;
    const origin = new URL(request.url).origin;
    let answering;
    if (origin === SITE) answering = proxied(requestId, request, ORIGIN);
    else if (origin === FRAME) answering = proxied(requestId, request, `http://127.0.0.1:${PORT + 9}`);
    else {
      seen.push({ url: request.url, method: request.method, headers: request.headers, body: request.postData ?? "" });
      answering = page.send("Fetch.fulfillRequest", request.method === "OPTIONS"
        ? { requestId, responseCode: 204, responseHeaders: cors }
        : { requestId, responseCode: 200, responseHeaders: [...cors, { name: "Content-Type", value: "text/event-stream" }],
          body: Buffer.from(sse).toString("base64") });
    }
    answering.catch(() => page.send("Fetch.failRequest", { requestId, errorReason: "Failed" }).catch(() => {}));
  });
  await page.send("Fetch.enable", { patterns: [SITE, FRAME, "https://api.anthropic.com", "https://api.openai.com",
    "https://generativelanguage.googleapis.com", "https://api.x.ai"].map((origin) => ({ urlPattern: `${origin}/*`, requestStage: "Request" })) });
  await page.send("Page.addScriptToEvaluateOnNewDocument", { source: "delete Navigator.prototype.serviceWorker;" });
  try {
    await page.emulate(360);
    // Ключ, подключённый в 0.0.158 ещё в окне, и язык окна — записи
    // устройства `kvartik.com`.
    await page.go(`${SITE}/app/`);
    await page.eval(`localStorage.setItem("kvartik.lang", ${JSON.stringify(opt.lang)});
      localStorage.setItem("kvartik.ai", JSON.stringify({ provider: "claude", key: "sk-ant-old-0000", model: "claude-opus-5-5" }));
      return true;`);
    // С `/app/` на `/app/#/ask` — переход внутри документа, без запуска:
    // окно не прочло бы записанное. Поэтому — через пустую страницу.
    await page.fresh(`${SITE}/app/#/ask`);
    checks.check("ИИ-помощник: рамка своего происхождения встала в окне",
      await page.waitFor(`const f = document.querySelector("#ask iframe.ai-frame.ready");
        return f && f.src.startsWith(${JSON.stringify(`${FRAME}/?lang=${opt.lang}`)}) && f.getBoundingClientRect().height > 100 ? true : null;`));
    checks.check("ИИ-помощник: рамка — на языке окна", await inFrameWait(page,
      `return document.documentElement.lang === ${JSON.stringify(opt.lang === "hy" ? "hy" : opt.lang)}
        && document.body.innerText.includes(${JSON.stringify(s("AiAbout"))}) ? true : null;`));
    // Ключ у рамки — только вписанный в ней (с 0.0.161).
    checks.check("ИИ-помощник: ключ 0.0.158 окно стёрло, а рамке не отдало",
      await page.waitFor(`return localStorage.getItem("kvartik.ai") === null ? true : null;`)
      && await inFrameWait(page, `return document.querySelector(".ai-setup input")
        && localStorage.getItem("kvartik.ai") === null ? true : null;`));
    const connected = t("AiConnected", opt.lang).replace("{}", "Claude").replace("{}", "claude-opus-5-5").replace("{}", "abcd");
    checks.check("ИИ-помощник: ключ вписан и сохранён в рамке, а строка налога это знает",
      await inFrame(page, FRAME_TYPE(s("AiKey"), "sk-ant-check-0123abcd")) === true
      && await inFrameWait(page, `const b = [...document.querySelectorAll("button")]
        .find((b) => b.textContent.trim() === ${JSON.stringify(s("AiSave"))});
        if (!b || b.disabled) return null; b.click(); return true;`)
      && await inFrameWait(page, `return document.body.innerText.includes(${JSON.stringify(connected)})
        && JSON.parse(localStorage.getItem("kvartik.ai") ?? "{}").key === "sk-ant-check-0123abcd" ? true : null;`)
      && await page.waitFor(`return localStorage.getItem("kvartik.ai_by") === "claude" ? true : null;`));
    checks.check("ИИ-помощник: вопрос вписан в рамке", await inFrame(page, FRAME_TYPE(s("AiQuestion"), "Когда срок расчёта за IV квартал?")) === true);
    // Кнопку включает привязка поля своей задачей — ждать её, а не паузу.
    checks.check("ИИ-помощник: «Спросить»", await inFrameWait(page, `const b = [...document.querySelectorAll("button")]
      .find((b) => b.textContent.trim() === ${JSON.stringify(s("AiAsk"))});
      if (!b || b.disabled) return null; b.click(); return true;`));
    checks.check("ИИ-помощник: ответ встал в рамке, адрес закона — ссылкой", await inFrameWait(page,
      `return document.body.innerText.includes(${JSON.stringify(AI_ANSWER)})
        && document.querySelector('.ai-a a[href="https://www.arlis.am/hy/acts/230455"][target="_blank"]') ? true : null;`));
    // Ссылка в ответе — цветом ссылок программы, а не синим браузера.
    const tint = await inFrame(page, `const a = document.querySelector(".ai-a a");
      const probe = document.createElement("span");
      probe.style.color = getComputedStyle(document.documentElement).getPropertyValue("--accent-text").trim();
      document.body.append(probe);
      const want = getComputedStyle(probe).color;
      probe.remove();
      return { want, got: a ? getComputedStyle(a).color : null };`);
    checks.check("ИИ-помощник: ссылка в ответе — цветом ссылок программы", tint?.got && tint.got === tint.want, JSON.stringify(tint));
    const posts = seen.filter((r) => r.method === "POST");
    const sent = posts[0];
    const header = (name) => Object.entries(sent?.headers ?? {}).find(([key]) => key.toLowerCase() === name)?.[1];
    checks.check("ИИ-помощник: один вопрос — на адрес Anthropic, с ключом, версией API и вопросом, без куки",
      posts.length === 1 && sent.url === "https://api.anthropic.com/v1/messages" && header("x-api-key") === "sk-ant-check-0123abcd"
        && header("anthropic-version") === "2026-10-21" && header("anthropic-dangerous-direct-browser-access") === "true"
        && !header("cookie") && !header("referer") && JSON.parse(sent.body).messages.at(-1).content === "Когда срок расчёта за IV квартал?",
      JSON.stringify(seen.map((r) => `${r.method} ${r.url}`)));
    // Мимо CSP не уйти: из рамки — на другой путь поставщика и чужой адрес,
    // из окна — и на сам адрес поставщика.
    const tryOut = (urls) => `const blocked = [];
      const listen = (event) => blocked.push(event.blockedURI);
      document.addEventListener("securitypolicyviolation", listen);
      const tries = [];
      for (const url of ${JSON.stringify(urls)}) {
        try { await fetch(url, { method: "POST", body: "x" }); tries.push("ушёл"); } catch { tries.push("не пущен"); }
      }
      await new Promise((r) => setTimeout(r, 200));
      document.removeEventListener("securitypolicyviolation", listen);
      return { tries, blocked };`;
    const fromFrame = await inFrame(page, tryOut(["https://api.anthropic.com/v1/files", "https://kvartik-check.invalid/collect"]));
    checks.check("ИИ-помощник: CSP рамки не пускает другой путь поставщика и чужой адрес",
      fromFrame?.tries?.every((r) => r === "не пущен") && fromFrame.blocked.some((u) => u.startsWith("https://api.anthropic.com/v1/files"))
        && fromFrame.blocked.some((u) => u.startsWith("https://kvartik-check.invalid")) && !seen.some((r) => r.url.includes("/v1/files")),
      JSON.stringify(fromFrame));
    const before = seen.length;
    const fromWindow = await page.eval(tryOut(["https://api.anthropic.com/v1/messages", "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"]));
    checks.check("ИИ-помощник: CSP окна не пускает к поставщикам ИИ — дверь закрыта",
      fromWindow?.tries?.every((r) => r === "не пущен") && fromWindow.blocked.length === 2 && seen.length === before,
      JSON.stringify(fromWindow));
    // Отказы CSP, которые проверка вызвала сама, — не ошибки программы.
    for (let i = page.errors.length - 1; i >= 0; i--) {
      if (/v1\/files|kvartik-check\.invalid|api\.anthropic\.com|generativelanguage/.test(page.errors[i])) page.errors.splice(i, 1);
    }
    checks.check("ИИ-помощник: «Убрать ключ» стирает его в рамке, а строка налога это знает", await inFrameWait(page,
      `const b = [...document.querySelectorAll("button")].find((b) => b.textContent.trim() === ${JSON.stringify(s("AiRemove"))});
      if (!b) return null; b.click(); return true;`)
      && await inFrameWait(page, `return localStorage.getItem("kvartik.ai") === null && document.querySelector(".ai-setup input") ? true : null;`)
      && await page.waitFor(`return localStorage.getItem("kvartik.ai_by") === null ? true : null;`));
    checks.check("ИИ-помощник: свои файлы окна и рамки под подменой отданы", misses.length === 0, misses.join("; "));
    checks.check("ИИ-помощник: без ошибок в консоли", page.errors.length === 0, page.errors.join("; "));
    // Рамка сама по себе — не в окне программы — говорит, где помощник.
    await page.go(`${FRAME}/?lang=${opt.lang}`);
    checks.check("ИИ-помощник: рамка, открытая сама, говорит, где помощник",
      await page.waitFor(TEXT_IN("main", s("AiFrameAlone"))) && await page.eval(`return document.querySelector(".ai-setup") ? null : true;`));
  } finally {
    await page.send("Fetch.disable").catch(() => {});
    await page.close?.();
    frameServer.stop();
  }
}

/// Первый кадр после перезагрузки (задача 89) — в `DOMContentLoaded`, когда
/// wasm ещё не встал: фон `<html>`, сколько свойств окно уже поставило ему
/// (0 — ни одного), отметка ссылки на копию своих цветов и тема мета-тега.
/// Стили в `<head>` держат первую отрисовку, а модуль клея — и
/// `DOMContentLoaded`: фон здесь — тот, что в первом кадре. Скрипт ставит
/// протокол DevTools, и CSP страницы его не касается.
async function firstFrame(page) {
  const { identifier } = await page.send("Page.addScriptToEvaluateOnNewDocument", {
    source: `addEventListener("DOMContentLoaded", () => {
      const html = document.documentElement;
      window.firstFrame = { background: getComputedStyle(html).backgroundColor, inline: html.style.length,
        link: document.querySelector("link[data-look]")?.dataset.look ?? null,
        scheme: document.querySelector('meta[name="color-scheme"]')?.content ?? null };
    }, { once: true });`,
  });
  await page.reload();
  const got = await page.waitFor(`return window.firstFrame ?? null;`);
  await page.send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
  return got;
}

/// Главный экран: кнопка «Установить» есть всегда, пока программа не
/// установлена (задача 55), — и без вопроса браузера: Chrome в CI может его
/// и не прислать, а Firefox и Safari не присылают никогда. Раздел
/// «Установка» — блоком с отступом, как карточки над ним, а не кнопкой
/// вплотную к соседнему блоку (найдено глазным прогоном задачи 20). Отступ
/// блоков — `--space-4`, 16 точек. Вне iPhone, iPad и Mac раздел — ниже
/// карточки налога (с 0.0.114): сверху он отодвигал её на телефоне. Кнопку
/// проверка не нажимает: пришёл настоящий вопрос — она открыла бы окно
/// установки Chrome.
async function home(page) {
  await go(page, "#/");
  // Первый кадр до запуска wasm (с 0.0.117): знак — в самой странице, а
  // запущенное окно его снимает, иначе он остался бы над программой.
  const boot = await page.eval(`const html = await (await fetch("/app/", { cache: "no-store" })).text();
    return { served: /class="?boot"?[\\s>]/.test(html), left: document.querySelector(".boot") !== null };`);
  checks.check("программа: первый кадр — в странице, окно его сняло",
    boot?.served === true && boot.left === false, JSON.stringify(boot));
  const place = await page.waitFor(`const button = ${BUTTON("#home", s("InstallButton"))};
    const card = [...document.querySelectorAll("#home .hero-card")].find((c) => c.getClientRects().length > 0);
    const section = button && button.closest("section.install");
    if (!section || !card) return null;
    let above = section.previousElementSibling;
    while (above && above.getClientRects().length === 0) above = above.previousElementSibling;
    if (!above) return null;
    const top = section.getBoundingClientRect().top;
    return { below: card.getBoundingClientRect().bottom <= top, gap: top - above.getBoundingClientRect().bottom };`);
  checks.check("главная: «Установить» без вопроса браузера — блоком с отступом под карточкой налога",
    place !== null && place.below && place.gap >= 12,
    place === null ? "нет раздела «Установка», карточки налога или блока над разделом"
      : `${place.below ? "ниже" : "выше"} карточки налога, зазор ${place.gap} точек`);
}

async function forms(page, when) {
  for (const f of FORMS) {
    await go(page, f.hash);
    const screen = await page.waitFor(`return ${BUTTON(f.scope, s(f.open))} ? true : null;`);
    if (!checks.check(`${when}: экран «${f.name}»`, screen)) continue;
    await press(page, f.scope, s(f.open));
    checks.check(`${when}: форма экрана «${f.name}» открылась`, await page.waitFor(f.shown));
    await press(page, f.scope, s(f.close));
    checks.check(`${when}: форма экрана «${f.name}» закрылась`, await page.waitFor(f.gone));
  }
}

/// Карточка выпущенного документа и его PDF: шрифты документа — с сайта или
/// из кэша service worker.
async function card(page, when) {
  await go(page, "#/documents");
  const href = await page.waitFor(`const a = [...document.querySelectorAll('#documents a.entry[href^="#/documents/"]')]
    .find((a) => a.getClientRects().length > 0); return a ? a.getAttribute("href") : null;`);
  if (!checks.check(`${when}: в списке есть выпущенный документ`, href)) return;
  await go(page, href);
  const pdf = await page.waitFor(`return ${BUTTON("#documents", s("DocPdf"))} ? true : null;`);
  if (!checks.check(`${when}: карточка документа`, pdf)) return;
  await press(page, "#documents", s("DocPdf"));
  checks.check(`${when}: PDF собран`, await page.waitFor(TEXT_IN("#documents", s("PdfDownload")), 30000));
}

/// Карточка документа закрывается на телефоне (найдено 2026-11-08): экран
/// открывается с начала, и строка документа может оказаться за краем окна —
/// тогда заголовок карточки в неё не перетекает, а растворяется: его
/// снимок, летящий к строке, ушёл бы за край. Высота окна — такая, чтобы
/// низ окна пришёлся на середину последней строки списка. А в строку на
/// виду (первую) заголовок перетекает по-прежнему. И на верхнюю строку
/// телефона (задача 168; до неё — на вкладки внизу) посреди перехода не
/// ложится ничего (`overMenu`).
async function cardClose(page) {
  const media = (motion) => page.send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-color-scheme", value: "light" }, { name: "prefers-reduced-motion", value: motion }],
  });
  await go(page, "#/documents");
  const rows = await page.waitFor(`const rows = [...document.querySelectorAll('#documents a.entry[href^="#/documents/"]')]
      .filter((a) => a.getClientRects().length > 0);
    if (rows.length < 2) return null;
    const last = rows.at(-1).getBoundingClientRect();
    return { first: rows[0].getAttribute("href"), last: rows.at(-1).getAttribute("href"),
      height: Math.round(last.top + scrollY + last.height / 2) };`);
  // Ответ — объект строк для следующих шагов, а «да» — что он пришёл: объект
  // `Checks` успехом не считает (ошибка скрипта страницы — тоже объект).
  if (!checks.check("с сетью: в списке документов две строки — для карточки на телефоне",
    typeof rows?.last === "string", rows?.error ?? "")) return;
  await page.send("Emulation.setDeviceMetricsOverride", { ...DEVICES[360], height: rows.height });
  await media("no-preference");
  await go(page, rows.last);
  await sleep(900);
  const low = await page.eval(`${freeze("#/documents", 300)}
    const bar = document.querySelector(".app > .topbar").getBoundingClientRect();
    return {
      flown: window.__frozen.some((a) => a.effect?.pseudoElement === "::view-transition-group(doc)"),
      clip: { x: 0, y: 0, width: Math.floor(bar.width), height: Math.floor(bar.bottom) - 2, scale: 1 },
    };`);
  if (!low?.clip) {
    checks.check("движение, телефон: карточка закрылась переходом", false, low?.error ?? "");
  } else {
    checks.check("движение, телефон: карточка закрылась, строка за краем окна — заголовок в неё не перетекает",
      low.flown === false, JSON.stringify(low.flown));
    const menu = await overMenu(page, low.clip);
    checks.check("движение, телефон: карточка закрылась — на верхней строке посреди перехода ничего не лежит",
      menu.ok, menu.detail);
  }
  await go(page, rows.first);
  await sleep(900);
  const seen = await page.eval(`${freeze("#/documents", 300)}
    return window.__frozen.some((a) => a.effect?.pseudoElement === "::view-transition-group(doc)");`);
  await page.eval(THAW);
  checks.check("движение, телефон: карточка закрылась, строка на виду — заголовок перетекает в неё", seen === true,
    JSON.stringify(seen));
  await page.emulate(360);
}

/// Выгрузка для бухгалтера (задача 30) — под списком книги, из её части:
/// ссылка получает файл по адресу `blob:` в самом нажатии, XLSX — пакет ZIP
/// («PK»), CSV — с BOM UTF-8. Браузерные тесты частей не видят, а файл
/// собирает код части книги.
/// Файл, который окно сделало ссылкой `blob:`, — самим `Blob`: `fetch` по
/// такому адресу CSP сайта не пускает (`connect-src` — свой сайт и адреса
/// ИИ-помощника), а свой сервер проверки с задачи 102 ставит CSP, как сайт.
/// Подмена `URL.createObjectURL` запоминает каждый `Blob` по его адресу —
/// ставится до нажатия, в той же странице; окно зовёт `URL.createObjectURL`
/// в самом нажатии.
const KEEP_BLOBS = `if (!window.__kvartikBlobs) {
    window.__kvartikBlobs = new Map();
    const made = URL.createObjectURL.bind(URL);
    URL.createObjectURL = (blob) => { const url = made(blob); window.__kvartikBlobs.set(url, blob); return url; };
  }`;
const BLOB_BYTES = (href) => `new Uint8Array(await window.__kvartikBlobs.get(${href}).arrayBuffer())`;

/// Открыть меню «Выгрузка» над книгой («Kvartik Night», задача 168, этап 3):
/// выгрузка — в нём, а не под списком.
const OPEN_EXPORT = `const b = document.querySelector("#ledger .ledger-head .menu-button");
  if (b && b.getAttribute("aria-expanded") !== "true") b.click(); return Boolean(b);`;

async function exported(page, when) {
  await go(page, "#/ledger");
  await page.waitFor(VISIBLE("#ledger .ledger-head"));
  await page.eval(OPEN_EXPORT);
  const shown = await page.waitFor(VISIBLE("#ledger section.export"));
  if (!checks.check(`${when}: выгрузка в меню «Выгрузка» над книгой`, shown)) return;
  for (const [key, head, extension] of [["ExportXlsx", "504b0304", ".xlsx"], ["ExportCsvDocuments", "efbbbf", ".csv"]]) {
    const file = await page.eval(`${KEEP_BLOBS}
      const a = [...document.querySelectorAll("#ledger section.export a")]
        .find((a) => a.textContent.trim() === ${JSON.stringify(s(key))} && a.getClientRects().length > 0);
      if (!a) return { error: "нет ссылки" };
      a.click();
      if (!a.href.startsWith("blob:")) return { error: "адрес не blob: " + a.href };
      if (!window.__kvartikBlobs.has(a.href)) return { error: "Blob ссылки не пойман: " + a.href };
      const bytes = ${BLOB_BYTES("a.href")};
      return { name: a.getAttribute("download"), size: bytes.length,
        head: [...bytes.subarray(0, 4)].map((b) => b.toString(16).padStart(2, "0")).join("") };`);
    checks.check(`${when}: файл «${s(key)}»`,
      file?.head?.startsWith(head) && file.name.endsWith(extension) && file.size > 100, JSON.stringify(file));
  }
  checks.check(`${when}: выгрузка без слов о сбое`, await page.eval(`return document.querySelector("#ledger section.export [role=alert]") ? null : true;`));
  // Адрес прежнего файла снимается: нажата соседняя ссылка — у XLSX его нет,
  // выбран год — нет ни у одной, а имя файла — года (ревью задачи 30). Ссылки
  // файлов — в `.actions`: над ними бывает ссылка на экран налога (задача 83).
  const links = `[...document.querySelectorAll("#ledger section.export .actions a")]`;
  checks.check(`${when}: соседняя ссылка сняла адрес прежнего файла`,
    await page.eval(`return ${links}[0].href.startsWith("blob:") ? null : true;`));
  const year = await page.eval(`[...document.querySelectorAll("#ledger section.export .seg button")][1].click();
    await new Promise((r) => setTimeout(r, 300));
    const all = ${links};
    return { blobs: all.filter((a) => a.href.startsWith("blob:")).length, name: all[0].getAttribute("download") };`);
  checks.check(`${when}: выбран год — адресов прежних файлов нет, имя года`,
    year?.blobs === 0 && /^kvartik-\d{4}\.xlsx$/.test(year?.name ?? ""), JSON.stringify(year));
  await page.eval(`[...document.querySelectorAll("#ledger section.export .seg button")][0].click(); return true;`);
  await drifted(page, when);
}

/// В образце III квартал 2026 закрыт, а книгу поправили после закрытия
/// (задача 83): выгрузка за 2026 год говорит о нём до нажатия, а XLSX несёт
/// лист закрытых кварталов с его сверкой. Книга открыта на сегодняшнем
/// квартале — к 2026 году ведёт «Предыдущий квартал», и проверка не устареет
/// с календарём. Слова и лист рисует код части книги. Что образец обязан для
/// этого держать — в шапке `crates/core/tests/backups/samples.rs`: провал
/// здесь после нового образца — сначала туда.
async function drifted(page, when) {
  const name = `[...document.querySelectorAll("#ledger .quarter-name")].find((e) => e.getClientRects().length > 0)?.textContent ?? ""`;
  for (let i = 0; i < 40 && !(await page.eval(`return ${name};`)).endsWith("2026"); i++) {
    await press(page, "#ledger", s("LedgerPrevQuarter"));
    await sleep(100);
  }
  const seg = `[...document.querySelectorAll("#ledger section.export .seg button")]`;
  await page.eval(OPEN_EXPORT);
  await page.eval(`${seg}[1].click(); return true;`);
  const words = s("ExportDrift").split("{}")[1].slice(0, 40);
  checks.check(`${when}: выгрузка за 2026 год говорит о разошедшемся закрытом квартале`,
    await page.waitFor(`return [...document.querySelectorAll("#ledger section.export p[role=alert]")]
      .some((p) => p.textContent.includes(${JSON.stringify(words)})) ? true : null;`), words);
  const sheet = await page.eval(`${KEEP_BLOBS}
    const a = [...document.querySelectorAll("#ledger section.export a")]
      .find((a) => a.textContent.trim() === ${JSON.stringify(s("ExportXlsx"))} && a.getClientRects().length > 0);
    if (!a) return { error: "нет ссылки" };
    a.click();
    if (!window.__kvartikBlobs.has(a.href)) return { error: "Blob ссылки не пойман: " + a.href };
    const text = new TextDecoder().decode(${BLOB_BYTES("a.href")});
    return { sheet: text.includes(${JSON.stringify(s("ExportClosingsSheet"))}),
      drift: text.includes(${JSON.stringify(s("ExportClosingDrift"))}) };`);
  checks.check(`${when}: в XLSX лист закрытых кварталов, сверка — «${s("ExportClosingDrift")}»`,
    sheet?.sheet && sheet?.drift, JSON.stringify(sheet));
  await page.eval(`${seg}[0].click(); return true;`);
}

/// Часть не загрузилась — слова и «Отмена»; снятая блокировка — экран.
async function blocked(browser) {
  const page = await browser.page({ context: true });
  try {
    await page.send("Network.enable");
    await page.send("Network.setBypassServiceWorker", { bypass: true });
    await page.send("Network.setBlockedURLs", { urls: ["*split_book_part-*"] });
    await page.emulate(360);
    await page.go(`${ORIGIN}/app/`);
    await page.setLang(opt.lang);
    checks.check("блокировка: рабочий экран", await page.waitFor(WORKING));
    await go(page, "#/ledger");
    const failed = await page.waitFor(`return ${BUTTON("#ledger", s("Cancel"))} && document.querySelector("#ledger")
      .innerText.includes(${JSON.stringify(s("PartFailed"))}) ? true : null;`);
    checks.check("блокировка: слова о части и «Отмена»", failed);
    await page.send("Network.setBlockedURLs", { urls: [] });
    await press(page, "#ledger", s("Cancel"));
    checks.check("блокировка: «Отмена» — на главный экран",
      await page.waitFor(`return ["", "#/"].includes(location.hash) ? true : null;`));
    await go(page, "#/ledger");
    checks.check("блокировка снята: книга открылась",
      await page.waitFor(`return ${BUTTON("#ledger", s("LedgerAddIncome"))} ? true : null;`));
    checks.check("блокировка: без плашки сбоя", await page.eval(NO_PANIC));
    const errors = [...new Set(page.errors)].filter((e) => !/split_book_part|Failed to fetch/.test(e));
    checks.check("блокировка: других ошибок в консоли нет", errors.length === 0, errors.slice(0, 8).join(" | "));
  } finally {
    await page.close();
  }
}

/// Ссылка словами — цветом ссылок программы, а не браузера (0.0.153): ссылка
/// на политику в согласии на сверку ИНН (задача 106, согласия больше нет)
/// вышла синей — у ссылки без своего класса цвет ставил браузер. Теперь на
/// том же месте — письмо о пробном ключе (задача 113): оно встаёт, когда
/// ключа нет и не было, а в письме — ИНН профиля, — поэтому в своём контексте
/// браузера: в основной вкладке потом восстанавливается образец копии другого
/// ИП. Проверяется ссылка «Вопросы — в Telegram» и каждая видимая ссылка
/// экрана лицензии.
async function trialKeyLinks(browser) {
  const page = await browser.page({ context: true });
  try {
    await page.emulate(360);
    await page.go(`${ORIGIN}/app/`);
    await page.setLang(opt.lang);
    checks.check("пробный ключ: рабочий экран", await page.waitFor(WORKING));
    await go(page, "#/profile");
    await page.waitFor(`return ${BUTTON("#profile", s("ProfileFill"))} ? true : null;`);
    await press(page, "#profile", s("ProfileFill"));
    const typed = await page.waitFor(`const field = (label) => [...document.querySelectorAll("#profile form.profile label")]
        .find((l) => l.getClientRects().length > 0 && (l.firstChild?.textContent ?? "").trim() === label)?.querySelector("input");
      const name = field(${JSON.stringify(s("ProfileNameRu"))});
      const tin = field(${JSON.stringify(s("ProfileTin"))});
      if (!name || !tin) return null;
      for (const [input, value] of [[name, "ИП Проба"], [tin, "12345678"]]) {
        input.value = value;
        input.dispatchEvent(new Event("input", { bubbles: true }));
      }
      return true;`);
    checks.check("пробный ключ: в профиле — имя и ИНН", typed && (await press(page, "#profile", s("ProfileSave")))
      && (await page.waitFor(TEXT_IN("#profile", s("ProfileSaved")))));
    await go(page, "#/license");
    const links = await page.waitFor(`const policy = document.querySelector("#license .trial-key a.link");
      const mail = document.querySelector("#license .trial-key a.button:not(.link)");
      if (!policy || !mail) return null;
      const hex = getComputedStyle(document.documentElement).getPropertyValue("--accent-text").trim();
      const want = "rgb(" + [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)).join(", ") + ")";
      const seen = [...document.querySelectorAll("#license a")].filter((a) => a.getClientRects().length > 0);
      return { want, policy: getComputedStyle(policy).color, mail: mail.getAttribute("href"),
        browser: seen.filter((a) => ["rgb(0, 0, 238)", "rgb(85, 26, 139)"].includes(getComputedStyle(a).color))
          .map((a) => a.textContent.trim()) };`);
    checks.check("пробный ключ: ссылка на Telegram — цветом ссылок программы, а не браузера",
      links && links.policy === links.want, JSON.stringify(links));
    checks.check("пробный ключ: письмо продавцу с ИНН профиля",
      links && links.mail.startsWith("mailto:") && links.mail.includes("12345678"), links?.mail);
    checks.check("пробный ключ: на экране лицензии нет ссылок цвета браузера",
      links && links.browser.length === 0, JSON.stringify(links?.browser));
    checks.check("пробный ключ: без плашки сбоя", await page.eval(NO_PANIC));
  } finally {
    await page.close();
  }
}

/// Подписка на общий календарь (задача 75): на Windows кнопки `webcal:` нет
/// ни у лендинга, ни у экрана сроков — её открыл бы Outlook, а он, по
/// жалобам людей, берёт её по `http`, — а адрес `https:` и «Скопировать
/// адрес» на месте; на Mac кнопка остаётся. Строка браузера — своя у каждого
/// случая: проверка бежит и на Windows, и в CI на Linux.
const AGENTS = {
  Windows: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36",
  Mac: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36",
};

async function calendarScheme(browser) {
  for (const [system, userAgent] of Object.entries(AGENTS)) {
    const page = await browser.page({ context: true });
    const shown = system !== "Windows";
    try {
      await page.send("Emulation.setUserAgentOverride", { userAgent });
      await page.emulate(360);
      await page.go(`${ORIGIN}/ru/`);
      const site = await page.waitFor(`if (!(${SCRIPTED})) return null;
        const link = document.querySelector('a[href^="webcal:"]');
        const address = document.querySelector('section[aria-labelledby="calendar"] .address')?.textContent ?? "";
        return link && { seen: link.getClientRects().length > 0, address };`);
      checks.check(`календарь, ${system}: на лендинге кнопка webcal ${shown ? "есть" : "спрятана"}, адрес https на месте`,
        site && site.seen === shown && site.address.startsWith("https://"), JSON.stringify(site));
      // Руководство сроков (задача 128) — та же подписка: на Windows кнопки
      // нет и там, а адрес https под ней.
      await page.go(`${ORIGIN}${guidePath("ru", "deadlines")}`);
      const guide = await page.waitFor(`if (!(${SCRIPTED})) return null;
        const links = [...document.querySelectorAll('article.guide a[href^="webcal:"]')];
        const address = document.querySelector("article.guide .address")?.textContent ?? "";
        return links.length === 1 && { seen: links[0].getClientRects().length > 0, address };`);
      checks.check(`календарь, ${system}: в руководстве сроков кнопка webcal ${shown ? "есть" : "спрятана"}, адрес https на месте`,
        guide && guide.seen === shown && guide.address.startsWith("https://"), JSON.stringify(guide));
      await page.go(`${ORIGIN}/app/`);
      await page.setLang(opt.lang);
      checks.check(`календарь, ${system}: рабочий экран`, await page.waitFor(WORKING));
      await go(page, "#/deadlines");
      const app = await page.waitFor(`const section = document.querySelector("#deadlines section.calendar");
        const copy = section && [...section.querySelectorAll("button")]
          .find((b) => b.textContent.trim() === ${JSON.stringify(s("CalendarCopy"))});
        if (!copy || copy.getClientRects().length === 0) return null;
        return { webcal: section.querySelectorAll('a[href^="webcal:"]').length,
          address: section.querySelector(".calendar-address")?.textContent ?? "" };`);
      checks.check(`календарь, ${system}: на экране сроков кнопка webcal ${shown ? "есть" : "убрана"}, «Скопировать адрес» и адрес — на месте`,
        app && app.webcal === (shown ? 1 : 0) && app.address === `${ORIGIN}/calendar/${opt.lang}.ics`, JSON.stringify(app));
      checks.check(`календарь, ${system}: без плашки сбоя`, await page.eval(NO_PANIC));
    } finally {
      await page.close();
    }
  }
}

/// Лендинг (задача 34): страницы языков — готовым HTML с оформлением окна,
/// ссылка в программу и старые адреса программы `/#/…` (до 0.0.34 она жила
/// в корне) — в /app/ с тем же экраном. В своём контексте браузера: service
/// worker, которого поставит переход в программу, не должен править
/// вкладкой следующих шагов.
// Скрипт лендинга подключён с `defer`: пока он не выполнился, переход между
// страницами в программу никто не снимает, и Chrome отменяет его уже в ней —
// ошибкой в её консоли (`site/landing.js`), а поля калькулятора ещё не
// слушают ввода. Шаг, который нажимает на странице лендинга, ждёт, пока он
// выполнится: `complete` — после отложенных скриптов (по спецификации HTML).
// Без этого проверка однажды нажала ссылку в программу раньше и покраснела
// (CI, Chrome 157 без видеокарты, 2026-11-16).
const SCRIPTED = `document.readyState === "complete"`;

/// Телефон повернули посреди перехода между страницами языков (0.0.280).
/// Размер окна сменился — движок пропускает переход и отвергает его `ready`
/// («Viewport size changed»); страница показана и так, но без обработчика
/// это ошибка в консоли у каждого, чей переход пропущен. Уходящая страница
/// ловит её в `pageswap` с 0.0.155, а новая — только с 0.0.280
/// (`site/landing.js`): в CI 0.0.277–0.0.279 переход ru → en пропускался
/// и без поворота (причины движок не говорит), и шаг «лендинг: без ошибок
/// в консоли» краснел. Здесь — окно поворачивается, как только уходящая
/// страница отдала переход (`pageswap`): снимок — прежнего размера, а новая
/// страница встаёт уже повёрнутой.
///
/// Проверяет шаг только заходы, где переход дошёл до новой страницы, когда
/// её скрипт уже стоял (`pagereveal` с переходом, а скрипт сайта свой
/// `pagereveal` уже слушает, — следит за этим `WATCH` до скриптов страницы):
/// только такой отказ скрипт сайта поймать может. Поворот отменяет переход
/// и до показа — `pagereveal` без перехода (отмена «opt-in disabled»
/// обещания странице не отдаёт): на машине автора в 35–50 % заходов, в CI
/// без видеокарты — в 21 из 24 (2026-12-14), — а иногда показ приходит
/// раньше скрипта с `defer` (первый кадр до конца разбора) и отказ — до
/// него: прогон 0.0.282 — 1 из 160 заходов, и до 0.0.283 шаг из шести
/// заходов краснел без вины страницы примерно в каждом седьмом прогоне
/// (`pitfalls/css.md`). Такие заходы идут в подробности, а не в провал.
/// На копии сайта без ловушек отказа ошибка была в 7 проверенных заходах
/// из 8 (2026-12-14), поэтому заходы идут, пока проверенных не наберётся
/// три (поломку не заметят все три — около 0,2 %), не больше 40, а провал —
/// ошибка в проверенном заходе или ни одного проверенного (в CI, где
/// проверенный — один заход из восьми, — около 0,5 % прогонов).
async function turnedMidway(browser) {
  const WATCH = `(() => {
    const add = EventTarget.prototype.addEventListener;
    let scripted = false;
    EventTarget.prototype.addEventListener = function (type, ...rest) {
      if (this === window && type === "pagereveal") scripted = true;
      return add.call(this, type, ...rest);
    };
    add.call(window, "pageswap", (e) => console.debug("поворот: уход " + location.pathname + (e.viewTransition ? " с переходом" : " без перехода")));
    add.call(window, "pagereveal", (e) => console.debug("поворот: показ " + location.pathname
      + (e.viewTransition ? " с переходом" : " без перехода") + (scripted ? ", скрипт стоит" : ", скрипта ещё нет")));
  })();`;
  const CHECKED = "поворот: показ /en/ с переходом, скрипт стоит";
  const results = [];
  for (let i = 0; i < 40 && results.filter((r) => r.checked).length < 3; i++) {
    const page = await browser.page({ context: true });
    try {
      await page.send("Page.addScriptToEvaluateOnNewDocument", { source: WATCH });
      let turned = null;
      let shown = null;
      page.on((msg) => {
        if (msg.method !== "Runtime.consoleAPICalled") return;
        const said = msg.params.args?.[0]?.value;
        if (typeof said === "string" && said.startsWith("поворот: показ /en/") && shown === null) shown = said;
        if (!turned && said === "поворот: уход /ru/ с переходом") {
          turned = page.send("Emulation.setDeviceMetricsOverride", { width: 780, height: 360, deviceScaleFactor: 2, mobile: true });
        }
      });
      await page.emulate(360);
      await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "no-preference" }] });
      await page.go(`${ORIGIN}/ru/`);
      await page.waitFor(`return ${SCRIPTED} ? true : null;`);
      await page.eval(`document.querySelector('.langs a[hreflang="en"]').click(); return true;`);
      await page.waitFor(`return location.pathname === "/en/" && ${SCRIPTED} ? true : null;`);
      await turned;
      await sleep(800);
      results.push({ turned: turned !== null, shown, checked: shown === CHECKED, errors: page.errors.slice(0, 1) });
    } finally {
      await page.close();
    }
  }
  const checked = results.filter((r) => r.checked);
  checks.check("лендинг: телефон повернули посреди перехода ru → en — переход дошёл до страницы со скриптом, в консоли без ошибок",
    checked.length > 0 && checked.every((r) => r.turned && r.errors.length === 0)
      ? `${checked.length} из ${results.length} заходов` : results);
}

/// Меню телефона без `popover` (0.0.278). Его нет в Safari до 17 — на iPhone
/// это iOS 16 и старше (MDN browser-compat-data, `api.HTMLElement.popover`:
/// Safari 17; сверено 2026-12-13): там ☰ панель не открывал, а закрытую
/// браузер не прятал (0.0.277). Панель там открывает и закрывает скрипт
/// сайта — ☰, ✕, затемнением, Esc и переходом по пункту, — а прячет закрытую
/// с первого кадра правило `@supports not selector(:popover-open)`
/// (`site/landing.js`, `site/landing.css`). Здесь — Chrome без свойств
/// `popover` у элементов с первого скрипта страницы: скрипт сайта видит то
/// же, что в Safari 16, и снимает атрибут `popover`, чтобы панель не вёл
/// и сам браузер. Правило первого кадра Chrome не применит (`:popover-open`
/// он знает) — его наличие сверяется по CSSOM.
async function withoutPopover(browser) {
  const page = await browser.page({ context: true });
  try {
    await page.send("Page.addScriptToEvaluateOnNewDocument", {
      source: `for (const name of ["popover", "showPopover", "hidePopover", "togglePopover"]) delete HTMLElement.prototype[name];`,
    });
    await page.emulate(360);
    await page.go(`${ORIGIN}/ru/`);
    await page.waitFor(`return ${SCRIPTED} ? true : null;`);
    const STATE = `const menu = document.getElementById("menu"), box = menu.getBoundingClientRect();
      const burger = document.querySelector('header.bar button[popovertarget="menu"]');
      const scrim = document.querySelector(".menu-scrim");
      const shown = menu.getClientRects().length > 0;
      const state = { shown, popover: menu.hasAttribute("popover"), box: [box.left, box.width, box.height],
        expanded: burger?.getAttribute("aria-expanded"), focus: document.activeElement?.className ?? null,
        scrim: scrim ? !scrim.hidden : null };`;
    checks.check("лендинг без popover: закрытая панель спрятана, атрибута popover нет", await page.eval(`${STATE}
      const rules = (list) => [...list].some((r) => (String(r.conditionText).includes("not selector(:popover-open)")
        && [...r.cssRules].some((s) => s.selectorText === ".menu" && s.style.display === "none")) || (r.cssRules && rules(r.cssRules)));
      const first = [...document.styleSheets].some((sheet) => rules(sheet.cssRules));
      return !("showPopover" in menu) && !state.popover && !shown && state.expanded === "false" && state.scrim === false && first
        ? true : { ...state, first };`));
    const OPEN = `document.querySelector('header.bar button[popovertarget="menu"]').click(); return true;`;
    await page.eval(OPEN);
    // Панель — слева во всю высоту, не шире 300 точек, поверх страницы
    // (в её середине — она, а не текст под ней), группа «Главная» раскрыта,
    // фокус — на ✕: панель в разметке раньше страницы, и Tab от ☰ ушёл бы
    // в страницу, мимо меню.
    checks.check("лендинг без popover: ☰ открывает панель слева поверх страницы, фокус на ✕", await page.waitFor(`${STATE}
      const faq = menu.querySelector('.tree a[href="/ru/#faq"]');
      return shown && box.left === 0 && box.width <= 300.5 && box.height >= innerHeight - 1
        && document.elementFromPoint(150, 300)?.closest("#menu") === menu && state.scrim
        && document.activeElement === menu.querySelector(".menu-close") && state.expanded === "true"
        && faq?.getClientRects().length > 0 && faq.closest("details").open ? true : null;`) ?? await page.eval(`${STATE} return state;`));
    const CLOSES = {
      "✕": `document.querySelector("#menu .menu-close").click(); return true;`,
      "затемнение": null,
      "Esc": null,
      "переход по пункту": `document.querySelector('#menu .tree a[href="/ru/#faq"]').click(); return true;`,
    };
    for (const [how, script] of Object.entries(CLOSES)) {
      if (how !== "✕") {
        await page.eval(OPEN);
        await page.waitFor(`return document.getElementById("menu").getClientRects().length > 0 ? true : null;`);
      }
      await page.send("Page.bringToFront");
      if (how === "затемнение") {
        for (const type of ["mousePressed", "mouseReleased"]) {
          await page.send("Input.dispatchMouseEvent", { type, x: 340, y: 400, button: "left", clickCount: 1 });
        }
      } else if (how === "Esc") {
        for (const type of ["keyDown", "keyUp"]) {
          await page.send("Input.dispatchKeyEvent", { type, key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 });
        }
      } else {
        await page.eval(script);
      }
      // Закрыли ✕ или Esc — фокус возвращается к ☰ (так делает и браузер
      // у `popover`); пункт ведёт к своему разделу. Нажатие мимо уводит фокус
      // со ✕ ещё до закрытия, и возвращать его некуда — у `popover` так же.
      const after = { "переход по пункту": `location.hash === "#faq"`, "затемнение": "true" }[how] ?? `document.activeElement === burger`;
      checks.check(`лендинг без popover: панель закрывает ${how}`, await page.waitFor(`${STATE}
        return !shown && !state.scrim && state.expanded === "false" && ${after} ? true : null;`)
        ?? await page.eval(`${STATE} return { ...state, hash: location.hash };`));
    }
    // Открытая панель на ширине компьютера закрывается, и меню — колонкой.
    await page.eval(`window.scrollTo(0, 0); return true;`);
    await page.eval(OPEN);
    await page.waitFor(`return document.getElementById("menu").getClientRects().length > 0 ? true : null;`);
    await page.emulate(1280);
    checks.check("лендинг без popover: на 1280 меню — колонкой, панель закрыта", await page.waitFor(`${STATE}
      return !menu.classList.contains("open") && !state.scrim && box.left === 0 && box.width > 250
        && Math.abs(box.height - innerHeight) < 1 ? true : null;`) ?? await page.eval(`${STATE} return { ...state, open: menu.className };`));
    checks.check("лендинг без popover: без ошибок в консоли", page.errors.length === 0 ? true : { errors: page.errors });
  } finally {
    await page.close();
  }
}

/// Слова коробки перевода «Купить», которые встали в две строки, — выражением
/// для страницы: сколько слов всего, какие порвались, едет ли страница вбок
/// и открыта ли форма оплаты.
const BROKEN_WORDS = `
  const walk = document.createTreeWalker(document.querySelector(".transfer"), NodeFilter.SHOW_TEXT);
  const broken = [];
  let words = 0;
  while (walk.nextNode()) {
    for (const word of walk.currentNode.data.matchAll(/\\S+/g)) {
      const range = document.createRange();
      range.setStart(walk.currentNode, word.index);
      range.setEnd(walk.currentNode, word.index + word[0].length);
      words += 1;
      if (new Set([...range.getClientRects()].map((r) => Math.round(r.top))).size !== 1) broken.push(word[0]);
    }
  }
  const d = document.documentElement;
  return { words, broken, scroll: d.scrollWidth > d.clientWidth, form: !document.getElementById("order").hidden };`;

/// Оплата картой (задача 90, сессия 3). Без базы и шлюза функция сайта
/// заказов не принимает — форма спрятана, кнопка выключена (выше). Здесь
/// её ответы подменяет перехват протокола DevTools (`Fetch.enable`):
/// сайт принимает заказы — форма видна и шлёт ՀՎՀՀ, тариф, места, язык,
/// редакцию условий и ключ продления, а ответ ведёт на страницу оплаты
/// шлюза; отказ — словами своего кода; страница заказа — ключ, чек и
/// «чек ждёт налоговую», а заказ помнит «Купить» этого браузера.
async function cardPayment(page) {
  let api = null;
  const posted = [];
  page.on((msg) => {
    if (msg.method !== "Fetch.requestPaused" || api === null) return;
    const { requestId, request } = msg.params;
    if (request.method === "POST") posted.push(request.postData ?? "");
    const { status, body, type = "application/json" } = api(new URL(request.url), request);
    page.send("Fetch.fulfillRequest", {
      requestId, responseCode: status, body: Buffer.from(body).toString("base64"),
      responseHeaders: [{ name: "Content-Type", value: type }, { name: "Cache-Control", value: "no-store" }],
    }).catch(() => {});
  });
  await page.send("Fetch.enable", { patterns: [`${ORIGIN}/api/*`, "https://epg.invalid/*"]
    .map((urlPattern) => ({ urlPattern, requestStage: "Request" })) });
  const ID = "0123456789abcdef0123456789abcdef";
  const KEY_TEXT = "AEADW-TESTK-EYKEY";
  let refuse = null;
  api = (url, request) => {
    if (url.origin === "https://epg.invalid") return { status: 200, body: "<!doctype html><title>EPG</title>", type: "text/html" };
    if (url.pathname === "/api/order" && request.method === "GET") return { status: 200, body: `{"open":true}` };
    if (url.pathname === "/api/order") {
      return refuse ?? { status: 200, body: JSON.stringify({ order: ID, pay: "https://epg.invalid/payment_ru.html?mdOrder=x" }) };
    }
    return { status: 404, body: `{"error":"not found"}` };
  };
  await page.go(`${ORIGIN}/ru/buy/`);
  checks.check("«Купить» /ru/buy/: сайт принимает заказы — форма видна, кнопка включена, слова о картах сменились", await page.waitFor(`
    const form = document.getElementById("order");
    return form && !form.hidden && !document.querySelector('button[form="order"]').disabled
      && document.getElementById("pay-soon").hidden && !document.getElementById("pay-now").hidden
      && document.querySelector("[data-pro]").hidden ? true : null;`));
  // «К оплате» (задача 173, стр. 8): с формой — цена «Стандарта» ядра,
  // а что за ключ — только когда в поле ИНН восемь цифр; заказы этого
  // браузера — «Мои заказы» над страницей и пустой список словами.
  checks.check("«Купить» /ru/buy/: «К оплате» — цена «Стандарта» ядра, «Мои заказы», пустые заказы словами", await page.waitFor(`
    const box = document.querySelector("[data-to-pay]");
    const mine = document.getElementById("orders");
    const empty = mine?.querySelector("[data-empty]");
    return box && !box.hidden && box.querySelector("[data-to-pay-value]").textContent.replace(/\\D/g, "") === "${PRICE}"
      && box.querySelector("[data-to-pay-what]").hidden
      && !mine.hidden && !empty.hidden && empty.textContent === ${JSON.stringify(t("BuyMineEmpty", "ru"))}
      && !document.querySelector("[data-orders-link]").hidden ? true : null;`));
  checks.check("«Купить» /ru/buy/: форма — без прокрутки вбок на 360, «Pro» показывает выбор мест", await page.eval(`
    document.querySelector('input[name="plan"][value="pro"]').click();
    const d = document.documentElement;
    return d.scrollWidth <= d.clientWidth && !document.querySelector("[data-pro]").hidden ? true : null;`));
  // На кого чек (решение человека 2026-12-21): есть у ключа ՀՎՀՀ — флажок
  // включён, и поле идёт за ним; поправил человек сам — остаётся его.
  const whom = `const form = document.getElementById("order");
    const { tin, business, buyer_tin: buyer } = form.elements;
    const type = (field, value) => { field.value = value; field.dispatchEvent(new Event("input", { bubbles: true })); };
    const now = () => [business.checked, !form.querySelector("[data-buyer]").hidden, buyer.value].join();`;
  const followed = await page.eval(`${whom}
    const seen = [now()];
    for (const value of ["0765432", "07654321", "0765432", "00000000", "07654322"]) { type(tin, value); seen.push(now()); }
    type(buyer, "01234567"); type(tin, "07654321"); seen.push(now());
    type(tin, "0765"); seen.push(now());
    business.click(); seen.push(now());
    type(tin, "07654321"); seen.push(now());
    business.click(); seen.push(now());
    return seen;`);
  checks.check("«Купить» /ru/buy/: на кого чек — без ИНН ключа флажок снят и поле пустое, с ним — включён с тем же номером, а поправленное человеком остаётся",
    Array.isArray(followed) && followed.join(" | ") === ["false,false,", "false,false,", "true,true,07654321", "false,false,", "false,false,",
      "true,true,07654322", "true,true,01234567", "true,true,01234567", "false,false,01234567", "false,false,01234567", "true,true,01234567"].join(" | "),
    JSON.stringify(followed));
  await page.go("about:blank");
  await page.go(`${ORIGIN}/ru/buy/`);
  await page.waitFor(`return document.getElementById("order")?.hidden === false ? true : null;`);
  const freed = await page.eval(`${whom}
    type(tin, "07654321"); business.click();
    const off = now();
    type(tin, "07654322");
    const still = now();
    business.click();
    return [off, still, now()].join(" | ");`);
  checks.check("«Купить» /ru/buy/: снятый человеком флажок ИНН ключа не включает, а включённый снова — с нынешним номером",
    typeof freed === "string" && freed === "false,false,07654321 | false,false,07654322 | true,true,07654322", JSON.stringify(freed));
  await page.go("about:blank");
  await page.go(`${ORIGIN}/ru/buy/`);
  await page.waitFor(`const form = document.getElementById("order");
    if (form?.hidden !== false) return null;
    document.querySelector('input[name="plan"][value="pro"]').click(); return true;`);
  // Без согласия и с неверным ՀՎՀՀ — слова, и запроса нет.
  checks.check("«Купить» /ru/buy/: неверный ՀՎՀՀ и нет согласия — слова, а заказ не уходит", await page.eval(`
    const form = document.getElementById("order");
    const shown = () => [...form.querySelectorAll("[data-problem]")].filter((p) => !p.hidden).map((p) => p.textContent);
    form.elements.tin.value = "1234";
    document.querySelector('button[form="order"]').click();
    const tin = shown();
    form.elements.tin.value = "07654321";
    document.querySelector('button[form="order"]').click();
    const accept = shown();
    return tin.join() === ${JSON.stringify(t("BuyProblemTin", "ru"))} && accept.join() === ${JSON.stringify(t("BuyProblemAccept", "ru"))}
      ? true : { tin, accept };`) === true && posted.length === 0);
  checks.check("«Купить» /ru/buy/: неверный ИНН чека — слова о нём, а заказ не уходит", await page.eval(`
    const form = document.getElementById("order");
    const shown = () => [...form.querySelectorAll("[data-problem]")].filter((p) => !p.hidden).map((p) => p.textContent).join();
    const said = [];
    for (const value of ["123", "", "00000000"]) {
      form.elements.buyer_tin.value = value;
      form.elements.buyer_tin.dispatchEvent(new Event("input", { bubbles: true }));
      document.querySelector('button[form="order"]').click();
      said.push(shown());
    }
    form.elements.buyer_tin.value = "07654321";
    return said.every((words) => words === ${JSON.stringify(t("BuyProblemBuyerTin", "ru"))}) ? true : { said };`) === true && posted.length === 0);
  refuse = { status: 429, body: `{"error":"busy"}` };
  await page.eval(`const form = document.getElementById("order");
    form.elements.accept.checked = true; form.elements.seats.value = "25";
    form.elements.renew.value = "  AAAA-BBBB  "; document.querySelector('button[form="order"]').click(); return true;`);
  // Подтверждение ՀՎՀՀ перед заказом (задача 147): номер крупно, кнопка
  // оплаты спрятана, фокус — на «верный», а заказ не ушёл; «Исправить» —
  // к полю; правка номера спрашивает снова, а отказ функции — нет.
  // И на кого чек — второй строкой: `buyer` — ՀՎՀՀ или `null`, частному лицу.
  const asked = (tin, buyer = tin) => {
    const words = buyer === null ? t("OrderReceiptPerson", "ru") : t("OrderReceiptTin", "ru").replace("{}", buyer);
    return `const box = document.querySelector("#order [data-confirm]");
      const whom = [...box.querySelectorAll("[data-receipt-for]")].filter((p) => !p.hidden).map((p) => p.textContent).join();
      return !box.hidden && box.querySelector("[data-confirm-tin]").textContent === "${tin}" && whom === ${JSON.stringify(words)}
        && document.querySelector('button[form="order"]').closest("p").hidden
        && document.activeElement === box.querySelector("[data-confirm-yes]")
        && document.documentElement.scrollWidth <= document.documentElement.clientWidth ? true : null;`;
  };
  checks.check("«Купить» /ru/buy/: перед заказом — ИНН крупно и вопрос, заказ не ушёл",
    await page.waitFor(asked("07654321")) === true && posted.length === 0, posted.join(" | "));
  // Кольцо фокуса и у «ИНН верный», «Исправить ИНН» и пяти вопросов —
  // `--focus`, как у ссылок и полей (живой прогон 2026-12-05).
  const buyRing = await rings(page);
  checks.check("«Купить» /ru/buy/: каждая остановка Tab, и «ИНН верный» с «Исправить», — кольцо --focus",
    buyRing.ended && buyRing.controls >= 7 && buyRing.foreign.length === 0 && posted.length === 0 ? true : buyRing);
  await page.eval(`document.querySelector("#order [data-confirm-fix]").click(); return true;`);
  checks.check("«Купить» /ru/buy/: «Исправить ИНН» — к полю, без вопроса и заказа", await page.eval(`
    return document.querySelector("#order [data-confirm]").hidden
      && document.activeElement === document.getElementById("order").elements.tin
      && !document.querySelector('button[form="order"]').closest("p").hidden ? true : null;`) === true && posted.length === 0);
  await page.eval(`document.querySelector('button[form="order"]').click(); return true;`);
  await page.waitFor(asked("07654321"));
  await page.eval(`document.querySelector("#order [data-confirm-yes]").click(); return true;`);
  checks.check("«Купить» /ru/buy/: отказ функции — словами своего кода, кнопка снова нажимается", await page.waitFor(`
    const shown = [...document.querySelectorAll("#order [data-problem]")].filter((p) => !p.hidden).map((p) => p.textContent);
    return shown.join() === ${JSON.stringify(t("BuyProblemBusy", "ru"))} && !document.querySelector('button[form="order"]').disabled
      && document.querySelector("#order [data-confirm]").hidden ? true : null;`));
  await page.eval(`const buyer = document.getElementById("order").elements.buyer_tin;
    buyer.value = "01234567"; buyer.dispatchEvent(new Event("input", { bubbles: true }));
    document.querySelector('button[form="order"]').click(); return true;`);
  checks.check("«Купить» /ru/buy/: после подтверждения поправили только ИНН чека — вопрос снова, с ним",
    await page.waitFor(asked("07654321", "01234567")) === true && posted.length === 1, posted.join(" | "));
  await page.eval(`const tin = document.getElementById("order").elements.tin;
    tin.value = "07654322"; tin.dispatchEvent(new Event("input", { bubbles: true }));
    document.querySelector('button[form="order"]').click(); return true;`);
  checks.check("«Купить» /ru/buy/: ИНН поправили после подтверждения — вопрос снова, с новым номером",
    await page.waitFor(asked("07654322", "01234567")) === true && posted.length === 1, posted.join(" | "));
  await page.eval(`const tin = document.getElementById("order").elements.tin;
    tin.value = "07654321"; tin.dispatchEvent(new Event("input", { bubbles: true }));
    document.querySelector('button[form="order"]').click(); return true;`);
  await page.waitFor(asked("07654321", "01234567"));
  checks.check("«Купить» /ru/buy/: «К оплате» — сумма ядра за 25 мест «Pro» и ИНН заказа", await page.eval(`
    const box = document.querySelector("[data-to-pay]");
    const what = box.querySelector("[data-to-pay-what]");
    const sum = box.querySelector("[data-to-pay-value]").textContent;
    return sum.replace(/\\D/g, "") === "${(Number(PRO_PRICE) / Number(PRO_SEATS)) * 25}" && !what.hidden && what.textContent.includes("07654321")
      ? true : { sum, what: what.textContent };`));
  refuse = null;
  await page.eval(`document.querySelector("#order [data-confirm-yes]").click(); return true;`);
  checks.check("«Купить» /ru/buy/: заказ ушёл телом — ՀՎՀՀ ключа и чека, «Pro» на 25, язык, редакция условий, ключ продления — и страница ушла на шлюз",
    await page.waitFor(`return location.origin === "https://epg.invalid" ? true : null;`) === true
      && (() => {
        const sent = posted.map((text) => JSON.parse(text));
        const last = sent.at(-1);
        return sent.length === 2 && last.tin === "07654321" && last.buyer_tin === "01234567" && last.plan === "pro" && last.seats === 25 && last.lang === "ru"
          && /^\d{4}-\d\d-\d\d$/.test(last.terms) && last.renew === "AAAA-BBBB";
      })(), posted.join(" | "));
  // «Назад» со страницы банка: браузер возвращает «Купить» из bfcache —
  // той же, какой она ушла, с выключенной кнопкой, — и кнопка оплаты
  // снова нажимается (`pageshow` с `persisted`; до 0.0.242 — только
  // после перезагрузки). Без bfcache страница грузится заново, и шаг —
  // о том же.
  await page.eval(`history.back(); return true;`);
  checks.check("«Купить» /ru/buy/: «Назад» со страницы банка — кнопка оплаты снова нажимается", await page.waitFor(`
    return location.pathname === "/ru/buy/" && !document.getElementById("order").hidden
      && !document.querySelector('button[form="order"]').disabled
      && !document.querySelector('button[form="order"]').closest("p").hidden ? true : null;`));
  // Снятый флажок — частное лицо: так и спросить, и в заказе `null`.
  await page.go("about:blank");
  await page.go(`${ORIGIN}/ru/buy/`);
  await page.waitFor(`const form = document.getElementById("order");
    if (form?.hidden !== false) return null;
    form.elements.tin.value = "07654321"; form.elements.tin.dispatchEvent(new Event("input", { bubbles: true }));
    form.elements.business.click(); form.elements.accept.checked = true;
    document.querySelector('button[form="order"]').click(); return true;`);
  const personAsked = await page.waitFor(asked("07654321", null));
  await page.eval(`document.querySelector("#order [data-confirm-yes]").click(); return true;`);
  checks.check("«Купить» /ru/buy/: флажок снят — «Чек — физлицу» до оплаты, и в заказе ИНН чека нет",
    personAsked === true && await page.waitFor(`return location.origin === "https://epg.invalid" ? true : null;`) === true
      && posted.length === 3 && JSON.parse(posted.at(-1)).buyer_tin === null && JSON.parse(posted.at(-1)).tin === "07654321", posted.at(-1));
  await mistypedTins(page, posted);
  // Коробка перевода рядом с открытой формой узкая (дефект 0.0.305): ни
  // номер счёта, ни слово не рвётся — у каждого слова одна строка. И без
  // формы (kvartik.com до запуска оплаты картой) — тоже: на телефоне, на
  // планшете в два столбца и рядом с меню на 1024 (дефект 0.0.306).
  const paying = api;
  for (const open of [true, false]) {
    api = open ? paying : (url, request) => (url.pathname === "/api/order" && request.method === "GET"
      ? { status: 200, body: `{"open":false}` } : { status: 404, body: `{"error":"not found"}` });
    // Заказы этого браузера показывают свой раздел и без формы — а у нового
    // покупателя их нет, и коробка перевода стоит рядом с картой.
    if (!open) await page.eval(`localStorage.removeItem("kvartik.orders"); return true;`);
    for (const lang of ["hy", "ru", "en"]) {
      const at = lang === "hy" ? "/buy/" : `/${lang}/buy/`;
      for (const width of open ? [360, 1280] : [360, 640, 768, 1024, 1280]) {
        await page.emulate(width);
        await page.go(`${ORIGIN}${at}`);
        await page.waitFor(`return document.getElementById("order")?.hidden === ${!open} && document.readyState === "complete" ? true : null;`);
        await page.eval(`await document.fonts.ready; return true;`);
        const broken = await page.eval(BROKEN_WORDS);
        checks.check(`«Купить» ${at} на ${width} с ${open ? "открытой" : "закрытой"} оплатой: в коробке перевода ни номер счёта, ни слово не рвутся`,
          broken?.words > 10 && broken.broken.length === 0 && !broken.scroll && broken.form === open, JSON.stringify(broken));
      }
    }
  }
  api = paying;
  await page.emulate(360);
  // Страница заказа: оплачен, ключ тестовый, чек ещё ждёт налоговую.
  let receipt = null;
  let buyer = "01234567";
  const whomLine = `[...document.querySelectorAll("[data-order] [data-receipt-for]")].filter((p) => p.getClientRects().length > 0).map((p) => p.textContent).join()`;
  api = (url) => (url.pathname === `/api/order/${ID}`
    ? { status: 200, body: JSON.stringify({ state: "paid", tin: "07654321", buyer_tin: buyer, plan: "pro", seats: 25, key: KEY_TEXT, test: true, receipt }) }
    : { status: 404, body: `{"error":"not found"}` });
  await page.go(`${ORIGIN}/ru/buy/order/#${ID}`);
  checks.check("страница заказа: ключ, «Pro» на 25 ИП и ИНН, тестовый ключ назван, чек ждёт налоговую", await page.waitFor(`
    const at = (name) => document.querySelector('[data-show="' + name + '"]');
    return !at("paid").hidden && at("loading").hidden && !at("key").hidden && at("key-wait").hidden
      && document.querySelector("[data-key]").textContent === ${JSON.stringify(KEY_TEXT)}
      && document.querySelector("[data-what]").textContent.includes("25") && document.querySelector("[data-what]").textContent.includes("07654321")
      && !document.querySelector("[data-test]").hidden && !at("receipt-wait").hidden && at("receipt").hidden
      && document.documentElement.scrollWidth <= document.documentElement.clientWidth ? true : null;`));
  checks.check("страница заказа: чек — на другой ИНН, назван его номер",
    await page.eval(`return ${whomLine};`) === t("OrderReceiptTin", "ru").replace("{}", "01234567"), await page.eval(`return ${whomLine};`));
  const orderRing = await rings(page);
  checks.check("страница заказа: каждая остановка Tab, и «Скопировать ключ», — кольцо --focus",
    orderRing.ended && orderRing.controls >= 1 && orderRing.foreign.length === 0 ? true : orderRing);
  receipt = { url: "https://vcr.am/r/1/s", pdf: "https://vcr.am/r/1/s/pdf" };
  buyer = null;
  await page.reload();
  checks.check("страница заказа: чек принят — ссылки на чек и его PDF на VCR", await page.waitFor(`
    const at = (name) => document.querySelector('[data-show="' + name + '"]');
    return !at("receipt").hidden && at("receipt-wait").hidden
      && document.querySelector("[data-receipt]").href === "https://vcr.am/r/1/s"
      && document.querySelector("[data-pdf]").href === "https://vcr.am/r/1/s/pdf" ? true : null;`));
  const person = await page.eval(`return ${whomLine};`);
  await stuckReceipt(page, (body) => {
    const plain = api;
    api = (url) => (url.pathname === `/api/order/${ID}`
      ? { status: 200, body: JSON.stringify({ state: "paid", tin: "07654321", buyer_tin: "01234567", plan: "standard", seats: null, key: KEY_TEXT, receipt: null, ...body }) }
      : { status: 404, body: `{"error":"not found"}` });
    return () => { api = plain; };
  }, ID, KEY_TEXT);
  // Функция прежней версии о чеке не скажет — и страница не говорит ничего.
  buyer = undefined;
  await page.reload();
  await page.waitFor(`return document.querySelector('[data-show="receipt"]').getClientRects().length > 0 ? true : null;`);
  checks.check("страница заказа: частному лицу — «Чек — физлицу», а не сказано — ни слова",
    person === t("OrderReceiptPerson", "ru") && await page.eval(`return ${whomLine};`) === "", `${person} | ${await page.eval(`return ${whomLine};`)}`);
  await page.go(`${ORIGIN}/ru/buy/order/#${"f".repeat(32)}`);
  checks.check("страница заказа: неизвестный заказ — «такого нет»", await page.waitFor(`
    return !document.querySelector('[data-show="none"]').hidden ? true : null;`));
  api = (url) => (url.pathname === "/api/order" ? { status: 200, body: `{"open":false}` } : { status: 404, body: "{}" });
  await page.go(`${ORIGIN}/ru/buy/`);
  checks.check("«Купить» /ru/buy/: этот браузер помнит заказ — ссылкой на его страницу; приёма нет — форма спрятана", await page.waitFor(`
    const link = document.querySelector(".mine:not([hidden]) a");
    return link?.pathname === "/ru/buy/order/" && link.hash === "#${ID}" && link.textContent.includes("07654321")
      && document.getElementById("order").hidden && document.querySelector('button[form="order"]').disabled ? true : null;`));
  api = null;
  await page.send("Fetch.disable");
  await page.eval(`localStorage.removeItem("kvartik.orders"); return true;`);
}

/// Похоже на опечатку в ՀՎՀՀ (решение человека 2026-12-25): в подтверждении
/// перед оплатой — предупреждение под тем номером, у которого последняя цифра
/// не сходится с остальными. Номера выдуманные: `98765430` и `12345678`
/// с формулой сходятся. Номер у ключа и чека один — предупреждение одно, под
/// номером ключа (решение человека 2026-12-26), и диктор читает его один раз.
/// Предупреждение ничего не запрещает и никуда не уходит: пока оно стоит,
/// страница не шлёт ни запроса и не пишет ничего в браузер, «верный» отправляет
/// заказ тем же телом, а «Исправить» ведёт к полю с ошибкой: только в чеке —
/// к полю чека, иначе — к полю ключа. Сервер
/// такой номер принимает — это держит `tools/deploy/orders/test.mjs`: его
/// номер по умолчанию с формулой не сходится.
async function mistypedTins(page, posted) {
  const KEY = "98765430";
  const RECEIPT = "12345678";
  const open = async (lang) => {
    await page.go("about:blank");
    await page.go(`${ORIGIN}${lang === "hy" ? "" : `/${lang}`}/buy/`);
    await page.waitFor(`return document.getElementById("order")?.hidden === false ? true : null;`);
  };
  // Номера — как их вписал бы человек, «Оплатить картой» — и видимые
  // предупреждения подтверждения: под каким номером и какими словами. Без
  // `buyer` чек не трогают: его номер — какой стоит в поле.
  const ask = (tin, buyer) => page.eval(`const form = document.getElementById("order");
    const type = (field, value) => { field.value = value; field.dispatchEvent(new Event("input", { bubbles: true })); };
    type(form.elements.tin, "${tin}");
    if (${buyer !== undefined} && form.elements.business.checked !== ${buyer !== null}) form.elements.business.click();
    if (${typeof buyer === "string"}) type(form.elements.buyer_tin, "${buyer}");
    form.elements.accept.checked = true;
    document.querySelector('button[form="order"]').click();
    const box = form.querySelector("[data-confirm]");
    if (box.hidden) return { error: "подтверждения нет" };
    const seen = [...box.querySelectorAll(".warning")].filter((p) => p.getClientRects().length > 0);
    // Чей номер — по месту: предупреждение ниже своего номера и выше следующего.
    const top = (at) => box.querySelector(at).getBoundingClientRect().top;
    const [key, receipt] = [top("[data-confirm-tin]"), top("[data-receipt-for]:not([hidden])")];
    return seen.map((p) => {
      const at = p.getBoundingClientRect().top;
      return \`\${at > receipt ? "чек" : at > key ? "ключ" : "?"}: \${p.textContent}\`;
    });`);
  const KEY_WORDS = (lang) => `ключ: ${t("BuyTypoTin", lang)}`;
  const RECEIPT_WORDS = (lang) => `чек: ${t("BuyTypoBuyerTin", lang)}`;
  const stored = () => page.eval(`return JSON.stringify([Object.entries(localStorage), Object.entries(sessionStorage), document.cookie]);`);
  await open("ru");
  // С пустого хранилища: у прежних шагов «Купить» номера тоже с несошедшейся
  // цифрой, и след предупреждения, оставленный ими, был бы уже и в снимке.
  await page.eval(`localStorage.clear(); sessionStorage.clear(); return true;`);
  const before = await stored();
  for (const [what, tin, buyer, expected] of [
    // Первым, на нетронутой странице: номер ключа сам встаёт в чек.
    ["один номер на ключ и чек, с опечаткой — предупреждение одно, под номером ключа", "98765439", undefined, [KEY_WORDS("ru")]],
    ["номер ключа исправили, и чек пошёл за ним — предупреждений нет", KEY, undefined, []],
    ["тот же номер с опечаткой вписан в чек руками — предупреждение тоже одно", "98765439", "98765439", [KEY_WORDS("ru")]],
    ["оба номера верные — предупреждений нет", KEY, RECEIPT, []],
    ["опечатка в одной цифре — предупреждение", "98765530", RECEIPT, [KEY_WORDS("ru")]],
    ["опечатка в последней цифре — предупреждение", "98765431", RECEIPT, [KEY_WORDS("ru")]],
    ["две соседние цифры местами — предупреждение", "89765430", RECEIPT, [KEY_WORDS("ru")]],
    ["номер на 20 формула не судит — предупреждения нет", "20000001", "20000001", []],
    ["остаток 10 формула не судит — предупреждения нет", "77777777", "77777777", []],
    ["ошибка только в ИНН ключа — предупреждение только о нём", "98765439", RECEIPT, [KEY_WORDS("ru")]],
    ["ошибка только в ИНН чека — предупреждение только о нём", KEY, "12345687", [RECEIPT_WORDS("ru")]],
    ["ошибка в обоих — два предупреждения, каждое под своим номером", "98765439", "12345687", [KEY_WORDS("ru"), RECEIPT_WORDS("ru")]],
    ["чек частному лицу — предупреждение только об ИНН ключа", "98765439", null, [KEY_WORDS("ru")]],
    ["номера исправили — предупреждения ушли", KEY, RECEIPT, []],
  ]) {
    const seen = await ask(tin, buyer);
    checks.check(`«Купить» /ru/buy/: ${what}`, Array.isArray(seen) && seen.join(" | ") === expected.join(" | "), JSON.stringify(seen));
  }
  // «Исправить ИНН» — к полю с ошибкой: номер в нём выделен весь, а само поле —
  // на виду, не под шапкой. Плашка при этом спрятана.
  const fix = () => page.eval(`const box = document.querySelector("#order [data-confirm]");
    box.querySelector("[data-confirm-fix]").click();
    const field = document.activeElement;
    const r = field.getBoundingClientRect();
    const seen = [r.top + 2, r.bottom - 2].every((y) => document.elementFromPoint(r.left + r.width / 2, y) === field);
    return [field.name, field.value?.slice(field.selectionStart, field.selectionEnd), box.hidden && seen].join(" ");`);
  for (const [what, tin, buyer, expected] of [
    ["ошибка только в чеке — к полю чека", KEY, "12345687", "buyer_tin 12345687 true"],
    ["ошибка только в ключе — к полю ключа", "98765439", RECEIPT, "tin 98765439 true"],
    ["номера разные, оба с ошибкой — к полю ключа", "98765439", "12345687", "tin 98765439 true"],
    ["номер один, с ошибкой — к полю ключа", "98765439", "98765439", "tin 98765439 true"],
    ["чек частному лицу, ошибка в ключе — к полю ключа", "98765439", null, "tin 98765439 true"],
    ["ошибок нет — к полю ключа", KEY, RECEIPT, `tin ${KEY} true`],
  ]) {
    await ask(tin, buyer);
    const at = await fix();
    checks.check(`«Купить» /ru/buy/: «Исправить ИНН»: ${what}, номер выделен`, at === expected, at);
  }
  // Номер чека вписан руками, тот же, что у ключа, и оба с опечаткой: ключ
  // исправили — в чеке остался прежний, и речь теперь о нём.
  await ask("98765439", "98765439");
  const [first, left] = [await fix(), await ask(KEY)];
  const then = await fix();
  checks.check("«Купить» /ru/buy/: номер чека вписан руками, ключ исправили — предупреждение осталось под чеком, и «Исправить» — к его полю",
    first === "tin 98765439 true" && Array.isArray(left) && left.join(" | ") === RECEIPT_WORDS("ru") && then === "buyer_tin 98765439 true",
    JSON.stringify({ first, left, then }));
  // Предупреждение стоит, а страница молчит: ни одного запроса — никуда, — ни
  // записи в браузере. И «Исправить», и «верный» работают, как без него.
  const sent = posted.length;
  const requests = [];
  await page.send("Network.enable");
  page.on((msg) => { if (msg.method === "Network.requestWillBeSent") requests.push(msg.params.request.url); });
  await open("ru");
  // Заставка страницы — картинки, шрифты и `/api/order` — до сюда уже пришла.
  await page.waitFor(`return document.readyState === "complete" ? true : null;`);
  await page.eval(`await document.fonts.ready; return true;`);
  requests.length = 0;
  await ask("98765439", "12345687");
  const after = await stored();
  const fixed = await page.eval(`document.querySelector("#order [data-confirm-fix]").click();
    return document.activeElement === document.getElementById("order").elements.tin;`);
  await ask("98765439", "12345687");
  checks.check("«Купить» /ru/buy/: с предупреждением страница не шлёт ни запроса и ничего не пишет, «Исправить ИНН» — к полю",
    fixed === true && before === after && requests.length === 0 && posted.length === sent, JSON.stringify({ fixed, before, after, requests }));
  await page.eval(`document.querySelector("#order [data-confirm-yes]").click(); return true;`);
  checks.check("«Купить» /ru/buy/: с двумя предупреждениями «ИНН верный» отправляет заказ тем же телом — и страница уходит на шлюз",
    await page.waitFor(`return location.origin === "https://epg.invalid" ? true : null;`) === true && posted.length === sent + 1
      && (() => {
        const body = JSON.parse(posted.at(-1));
        return body.tin === "98765439" && body.buyer_tin === "12345687"
          && Object.keys(body).sort().join() === "buyer_tin,lang,plan,terms,tin";
      })(), posted.at(-1));
  // Клавиатура и диктор: фокус — на «верный», и описание этой кнопки называет
  // оба номера и оба предупреждения, а без опечатки о ней не говорит.
  await page.send("Network.disable");
  await page.send("Accessibility.enable");
  const spoken = async () => {
    const { result } = await page.send("Runtime.evaluate", { expression: "document.activeElement" });
    const { nodes } = await page.send("Accessibility.getPartialAXTree", { objectId: result.objectId, fetchRelatives: false });
    return nodes[0]?.description?.value ?? "";
  };
  for (const lang of ["hy", "ru", "en"]) {
    for (const width of [360, 1280]) {
      await page.emulate(width);
      await open(lang);
      const at = `«Купить» ${lang === "hy" ? "" : `/${lang}`}/buy/ на ${width}`;
      const clean = await ask(KEY, RECEIPT);
      const quiet = await spoken();
      const both = await ask("98765439", "12345687");
      const loud = await spoken();
      checks.check(`${at}: два предупреждения словами своего языка, ничего не вылезает`,
        Array.isArray(clean) && clean.length === 0 && Array.isArray(both) && both.join(" | ") === [KEY_WORDS(lang), RECEIPT_WORDS(lang)].join(" | ")
          && await page.eval(`const d = document.documentElement;
            const box = document.querySelector("#order [data-confirm]");
            const edge = box.getBoundingClientRect();
            return d.scrollWidth <= d.clientWidth && [...box.querySelectorAll("p, button")].filter((e) => e.getClientRects().length > 0)
              .every((e) => { const r = e.getBoundingClientRect(); return r.left >= edge.left && r.right <= edge.right && e.scrollWidth <= e.clientWidth + 1; });`) === true,
        JSON.stringify({ clean, both }));
      // Фокус стоит на кнопке внизу плашки, а номера и предупреждения выше:
      // плашка помещается в экран, и под шапку не уходит ничего.
      const hidden = await page.eval(`const box = document.querySelector("#order [data-confirm]");
        return ["[data-confirm-tin]", '[data-typo="tin"]', "[data-receipt-tin]", '[data-typo="buyer_tin"]', "[data-confirm-yes]", "[data-confirm-fix]"].filter((one) => {
          const element = box.querySelector(one);
          const r = element.getBoundingClientRect();
          return ![r.top + 2, r.bottom - 2].every((y) => element.contains(document.elementFromPoint(r.left + r.width / 2, y)));
        });`);
      checks.check(`${at}: с двумя предупреждениями номера, слова и кнопки — на виду, не под шапкой`,
        Array.isArray(hidden) && hidden.length === 0, JSON.stringify(hidden));
      const words = [t("BuyTypoTin", lang), t("BuyTypoBuyerTin", lang)];
      // Один номер на ключ и чек: одно предупреждение — и глазами, и диктором.
      const once = await ask("98765439", "98765439");
      const single = await spoken();
      checks.check(`${at}: один номер с опечаткой — одно предупреждение, под номером ключа, и диктор читает его один раз`,
        Array.isArray(once) && once.join(" | ") === KEY_WORDS(lang) && single.split(t("BuyTypoTin", lang)).length === 2
          && !single.includes(t("BuyTypoBuyerTin", lang)), JSON.stringify({ once, single }));
      // Слово с дефисом — «ՀՎՀՀ-ի» — не рвётся посреди: у каждого слова
      // строки о чеке один ряд (дефект 0.0.311, на 360 по-армянски).
      const torn = await page.eval(`const line = document.querySelector('#order [data-confirm] [data-receipt-for="tin"]');
        const range = document.createRange();
        const walk = document.createTreeWalker(line, NodeFilter.SHOW_TEXT);
        const out = [];
        for (let node; (node = walk.nextNode());) for (const word of node.data.matchAll(/\\S+/g)) {
          range.setStart(node, word.index); range.setEnd(node, word.index + word[0].length);
          if (new Set([...range.getClientRects()].map((r) => Math.round(r.top))).size > 1) out.push(word[0]);
        }
        return line.getClientRects().length > 0 ? out : ["строки о чеке нет"];`);
      checks.check(`${at}: слова строки о чеке не рвутся`, torn.length === 0, torn.join(" | "));
      checks.check(`${at}: диктор читает предупреждения с кнопкой, на которой фокус, а без опечатки — нет`,
        words.every((one) => loud.includes(one) && !quiet.includes(one)) && loud.includes("98765439") && loud.includes("12345687")
          && quiet.includes(KEY) && quiet.includes(RECEIPT), JSON.stringify({ quiet, loud }));
    }
  }
  await page.send("Accessibility.disable");
  // С клавиатуры: «верный», Tab — «Исправить ИНН», Enter — к полю номера.
  const key = (name, code) => ["rawKeyDown", ...(name === "Enter" ? ["char"] : []), "keyUp"].reduce((done, type) => done.then(() =>
    page.send("Input.dispatchKeyEvent", { type, key: name, code: name, windowsVirtualKeyCode: code, ...(type === "char" ? { text: "\r" } : {}) })), Promise.resolve());
  await page.send("Page.bringToFront");
  await ask("98765439", "12345687");
  await key("Tab", 9);
  const second = await page.eval(`return document.activeElement.hasAttribute("data-confirm-fix");`);
  await key("Enter", 13);
  checks.check("«Купить» /en/buy/: с предупреждениями обе кнопки — с клавиатуры: Tab — «Исправить», Enter — к полю",
    second === true && await page.waitFor(`return document.activeElement === document.getElementById("order").elements.tin
      && document.querySelector("#order [data-confirm]").hidden ? true : null;`) === true, String(second));
  await page.emulate(360);
}

/// Чек, который сам не выпишется (`receipt_stuck`, задача 180): страница
/// заказа говорит не «чек ждёт налоговую», а что с чеком разберётся продавец,
/// ссылка появится здесь же, и даёт его почту, — на трёх языках, на телефоне
/// и компьютере. Ключ на виду, причины отказа нет, и страница больше не
/// спрашивает сама: ждать нечего. `answer` ставит ответ функции о заказе.
async function stuckReceipt(page, answer, id, key) {
  const { identifier } = await page.send("Page.addScriptToEvaluateOnNewDocument", { source: `
    window.__timers = [];
    const plain = window.setTimeout;
    window.setTimeout = (act, ms, ...rest) => { window.__timers.push(ms); return plain(act, ms, ...rest); };` });
  const seen = `
    const at = (name) => document.querySelector('[data-show="' + name + '"]');
    const shown = (one) => one.getClientRects().length > 0;
    if (!shown(at("paid"))) return null;
    const d = document.documentElement;
    return { stuck: shown(at("receipt-stuck")), wait: shown(at("receipt-wait")), link: shown(at("receipt")),
      words: at("receipt-stuck").textContent, mail: at("receipt-stuck").querySelector("a")?.getAttribute("href"),
      key: shown(document.querySelector("[data-key]")) && document.querySelector("[data-key]").textContent,
      again: window.__timers.filter((ms) => ms >= 5000).length, scroll: d.scrollWidth > d.clientWidth, text: document.querySelector("main").textContent };`;
  const EMAIL = /const SELLER_EMAIL = "([^"]+)"/.exec(fs.readFileSync(path.join(DIST, "_worker.js"), "utf8"))[1];
  try {
    for (const lang of ["hy", "ru", "en"]) {
      const at = `${lang === "hy" ? "" : `/${lang}`}/buy/order/`;
      const words = t("OrderReceiptStuck", lang).replace("{}", EMAIL);
      for (const width of [360, 1280]) {
        await page.emulate(width);
        const undo = answer({ receipt_stuck: true, receipt_error: "409 SRC 31" });
        await page.go("about:blank");
        await page.go(`${ORIGIN}${at}#${id}`);
        const got = await page.waitFor(seen);
        undo();
        checks.check(`страница заказа ${at} на ${width}: чек не выписан — «${t("OrderReceiptStuck", lang).split(":")[0].split(".")[0]}…», почта продавца и ключ, без причины и без новых вопросов`,
          got?.stuck === true && !got.wait && !got.link && got.words === words && got.mail === `mailto:${EMAIL}` && got.key === key
            && got.again === 0 && !got.scroll && !/409|SRC 31/.test(got.text), JSON.stringify({ ...got, text: undefined }));
      }
      // Чек ещё ждёт налоговую — слова прежние, и страница спросит снова.
      const undo = answer({});
      await page.go("about:blank");
      await page.go(`${ORIGIN}${at}#${id}`);
      const waits = await page.waitFor(seen);
      undo();
      checks.check(`страница заказа ${at}: чек ждёт налоговую — слова прежние, о продавце нет, и страница спросит снова`,
        waits?.wait === true && !waits.stuck && waits.again === 1 && waits.text.includes(t("OrderReceiptWait", lang)), JSON.stringify({ ...waits, text: undefined }));
    }
  } finally {
    await page.send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
    await page.emulate(360);
  }
}

async function landing(browser) {
  const page = await browser.page({ context: true });
  // Отказы CSP — с первого байта страницы (задача 118): у страниц языков
  // блок данных JSON-LD в разметке, и CSP без `'unsafe-inline'` его не
  // касается, только пока это блок данных, а не скрипт. Скрипт ставит
  // протокол DevTools, и CSP страницы его не касается.
  // Переходы между страницами (задача 155): с чем уходит страница (`pageswap`
  // — есть ли переход, куда и как, по `activation`) и с чем встаёт новая
  // (`pagereveal`), и в какой странице отвергнуто обещание, которого никто не
  // ждал. Плавающее «ViewTransition opt-in disabled» — переход, который
  // уходящая страница не сняла, а новая не объявляет; к исключению проверка
  // пишет три последних события до него: адрес вкладки, который к нему пишет
  // `cdp.mjs`, может быть уже адресом следующей страницы. Слушатели только
  // читают: снимает переход скрипт лендинга (`landing.js`, `pageswap`).
  await page.send("Page.addScriptToEvaluateOnNewDocument", {
    source: `window.cspRefused = [];
      document.addEventListener("securitypolicyviolation", (e) => cspRefused.push(e.violatedDirective + " " + e.blockedURI), true);
      addEventListener("pageswap", (e) => console.debug("переход: pageswap " + JSON.stringify({ from: location.href,
        transition: !!e.viewTransition, to: e.activation?.entry?.url ?? null, type: e.activation?.navigationType ?? null,
        state: document.readyState })));
      addEventListener("pagereveal", (e) => console.debug("переход: pagereveal " + JSON.stringify({ at: location.href,
        transition: !!e.viewTransition, state: document.readyState })));
      addEventListener("unhandledrejection", (e) => console.debug("переход: отказ без обработчика " + JSON.stringify({
        at: location.href, reason: String(e.reason), state: document.readyState, visibility: document.visibilityState })));`,
  });
  const passages = [];
  const before = [];
  page.on((msg) => {
    if (msg.method === "Runtime.consoleAPICalled" && page.logs.at(-1)?.startsWith("переход: ")) passages.push(page.logs.at(-1));
    if (msg.method === "Runtime.exceptionThrown") before.push(`до исключения: ${passages.slice(-3).join(" → ") || "переходов не было"}`);
  });
  try {
    await page.emulate(360);
    for (const [lang, at] of [["hy", "/"], ["ru", "/ru/"], ["en", "/en/"]]) {
      await page.go(`${ORIGIN}${at}`);
      checks.check(`лендинг ${at}: страница своего языка`, await page.waitFor(`return document.documentElement.lang
        === ${JSON.stringify(lang)} && document.querySelector("h1")?.textContent
        === ${JSON.stringify(t("WelcomeHeadline", lang))} ? true : null;`));
      // Оформление пришло: заголовок — шрифтом окна, кнопка — пилюлей.
      checks.check(`лендинг ${at}: оформление и ссылка в программу`, await page.waitFor(`
        const button = document.querySelector('a.button[href="/app/?lang=${lang}"]');
        return button && getComputedStyle(document.querySelector("h1")).fontFamily.includes("Kvartik Sans")
          && getComputedStyle(button).borderTopLeftRadius !== "0px" ? true : null;`));
      // С `clientWidth`, а не `innerWidth`: у страницы шире экрана телефон
      // растит `innerWidth` вместе с ней, и прежняя проверка (с 0.0.82)
      // прокрутки вбок не видела (Chrome 157, 2026-11-09).
      checks.check(`лендинг ${at}: без прокрутки вбок на 360`, await page.eval(`const d = document.documentElement;
        return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth ? true : null;`));
      // Меню (задача 134; боковое — «Kvartik Night», задача 168, этап 4,
      // стр. 10): на 360 строка телефона — ☰, знак и «Открыть Kvartik»,
      // целиком в ширине окна и ничем не закрыта, а меню в панели ведёт на
      // разделы, которые на странице есть, — «Обзор» и одиннадцать якорей.
      // Прокрутили до подвала — строка стоит наверху, кнопка видна
      // (`elementFromPoint`: раздел ниже не лёг поверх).
      await page.waitFor(`return ${SCRIPTED} ? true : null;`);
      const BAR = `const bar = document.querySelector("header.bar");
        const open = bar?.querySelector('a.button[href="/app/?lang=${lang}"][data-handoff]');
        const burger = bar?.querySelector('button[popovertarget="menu"]');
        const links = [...document.querySelectorAll('#menu .tree a[href^="${at}#"]')];
        const r = bar?.getBoundingClientRect(), o = open?.getBoundingClientRect(), m = burger?.getBoundingClientRect();
        const width = document.documentElement.clientWidth;
        const fits = !!(r && o && m && r.left >= 0 && r.right <= width + 0.5 && o.left >= r.left && o.right <= r.right + 0.5
          && o.width > 0 && m.width >= 44 && m.height >= 44);
        const targets = links.length === 11 && links.every((a) => document.getElementById(new URL(a.href).hash.slice(1)))
          && document.querySelector('#menu .tree a[href="${at}"]');
        const seen = () => o && document.elementFromPoint(o.left + o.width / 2, o.top + o.height / 2)?.closest("a") === open;`;
      checks.check(`лендинг ${at}: строка телефона — ☰ и «Открыть Kvartik», меню ведёт на разделы, на 360`, await page.eval(`${BAR}
        return targets && fits && seen() ? true : { links: links.length, targets, bar: r && [r.left, r.right], open: o && [o.left, o.right],
          burger: m && [m.width, m.height] };`));
      await page.eval(`window.scrollTo(0, document.documentElement.scrollHeight); return true;`);
      checks.check(`лендинг ${at}: у подвала строка телефона наверху и «Открыть Kvartik» видна`, await page.waitFor(`${BAR}
        return fits && Math.abs(r.top) < 1 && o.bottom <= innerHeight && seen() ? true : null;`) ?? await page.eval(`${BAR}
        return { bar: r && [r.top, r.bottom], open: o && [o.top, o.bottom], seen: seen() };`));
      // ☰ открывает панель меню слева (не шире 300 точек), с раскрытой
      // группой «Главная»; «Вопросы» в ней — к вопросам: панель закрылась,
      // а заголовок встал под строкой телефона, а не за ней
      // (`scroll-padding-top`). Переход — с верха страницы: раздел ниже окна
      // ещё «выплывает», и до 0.0.277 его заголовок вставал под строку
      // (снизу, как шла прежняя проверка, этого не видно).
      await page.eval(`window.scrollTo(0, 0); return true;`);
      await page.eval(`document.querySelector('header.bar button[popovertarget="menu"]').click(); return true;`);
      checks.check(`лендинг ${at}: ☰ открывает панель меню с группой «Главная»`, await page.waitFor(`
        const menu = document.getElementById("menu"), box = menu.getBoundingClientRect();
        const faq = menu.querySelector('.tree a[href="${at}#faq"]');
        return menu.matches(":popover-open") && box.left === 0 && box.width <= 300.5 && box.height >= innerHeight - 1
          && faq?.getClientRects().length > 0 && faq.closest("details").open ? true : null;`));
      await page.eval(`document.querySelector('#menu .tree a[href="${at}#faq"]').click(); return true;`);
      checks.check(`лендинг ${at}: «Вопросы» в меню — к вопросам, панель закрыта, заголовок не под строкой`, await page.waitFor(`
        const bar = document.querySelector("header.bar").getBoundingClientRect();
        const h = document.getElementById("faq").getBoundingClientRect();
        return location.hash === "#faq" && !document.getElementById("menu").matches(":popover-open")
          && h.top >= bar.bottom - 0.5 && h.top < innerHeight / 2 ? true : null;`)
        ?? await page.eval(`return { hash: location.hash, bar: document.querySelector("header.bar").getBoundingClientRect().bottom,
          faq: document.getElementById("faq").getBoundingClientRect().top,
          open: document.getElementById("menu").matches(":popover-open") };`));
      // Закрыть панель (стр. 10) — ✕, нажатием на затемнение, Esc и свайпом
      // влево; каждый раз — заново открытую ☰.
      if (lang === "ru") {
        const CLOSES = {
          "✕": `document.querySelector('#menu button[popovertargetaction="hide"]').click(); return true;`,
          "затемнение": null,
          "Esc": null,
          "свайп влево": `const menu = document.getElementById("menu");
            const at = (x) => [new Touch({ identifier: 1, target: menu, clientX: x, clientY: 300 })];
            menu.dispatchEvent(new TouchEvent("touchstart", { touches: at(250), changedTouches: at(250), bubbles: true }));
            menu.dispatchEvent(new TouchEvent("touchend", { touches: [], changedTouches: at(120), bubbles: true }));
            return true;`,
        };
        for (const [how, script] of Object.entries(CLOSES)) {
          await page.eval(`document.querySelector('header.bar button[popovertarget="menu"]').click(); return true;`);
          await page.waitFor(`return document.getElementById("menu").matches(":popover-open") ? true : null;`);
          if (how === "затемнение") {
            await page.send("Page.bringToFront");
            for (const type of ["mousePressed", "mouseReleased"]) {
              await page.send("Input.dispatchMouseEvent", { type, x: 340, y: 400, button: "left", clickCount: 1 });
            }
          } else if (how === "Esc") {
            await page.send("Page.bringToFront");
            for (const type of ["keyDown", "keyUp"]) {
              await page.send("Input.dispatchKeyEvent", { type, key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 });
            }
          } else {
            await page.eval(script);
          }
          checks.check(`лендинг ${at}: панель меню закрывает ${how}`, await page.waitFor(`
            return document.getElementById("menu").matches(":popover-open") ? null : true;`));
        }
      }
      // Вопросы в описании для поисковиков — те же, что видны, семь
      // (`landing::described`, `FAQPage`).
      checks.check(`лендинг ${at}: вопросы в JSON-LD — видимые вопросы страницы`, await page.eval(`
        const blocks = document.querySelectorAll('script[type="application/ld+json"]');
        const faq = blocks.length === 1 ? JSON.parse(blocks[0].textContent)["@graph"].find((n) => n["@type"] === "FAQPage") : null;
        const visible = [...document.querySelectorAll('section[aria-labelledby="faq"] details > summary')].map((s) => s.textContent);
        const named = faq?.mainEntity?.map((q) => q.name) ?? [];
        return visible.length === 7 && named.join("|") === visible.join("|") ? true : { visible, named };`));
      // Где ваши данные (задача 134): три карточки по порядку — на 360
      // столбцом, одна под другой, и стрелка между ними (`::before`).
      const FLOW = `const steps = [...document.querySelectorAll("section.data ol.flow > li")].map((li) => li.getBoundingClientRect());
        const arrows = [...document.querySelectorAll("section.data ol.flow > li + li")]
          .map((li) => getComputedStyle(li, "::before")).filter((s) => s.content !== "none" && parseFloat(s.width) > 0).length;
        const ok = steps.length === 3 && arrows === 2`;
      checks.check(`лендинг ${at}: «Где ваши данные» на 360 — столбцом, со стрелками`, await page.eval(`${FLOW}
        && steps[1].top > steps[0].bottom && steps[2].top > steps[1].bottom;
        return ok ? true : { steps: steps.length, arrows };`));
      // Кольцо фокуса с клавиатуры — `--focus` у всего, что берёт фокус:
      // ссылок, полей калькулятора, кнопок и вопросов `<summary>` (живой
      // прогон «Купить» 2026-12-05). Язык на кольцо не влияет — один обход.
      if (lang === "ru") {
        const ring = await rings(page);
        checks.check(`лендинг ${at}: каждая остановка Tab — кольцо --focus`, ring.ended && ring.stops > 20 && ring.controls >= 7 && ring.foreign.length === 0 ? true : ring);
      }
      await page.eval(`window.scrollTo(0, 0); return true;`);
      // Ключи (задачи 35 и 127): «Стандарт» и «Pro» — у каждой цена ядра
      // и «Купить» своего языка, у «Pro» — прямо к его карточке там; на 360
      // одна под другой, и ни цена, ни слова не шире карточки. Рядом — ниже,
      // на 1280.
      const PLANS = `const cards = [...document.querySelectorAll("main > .plans > section.card.plan")];
        const prices = cards.map((c) => c.querySelector(".price")?.textContent.replace(/\\D/g, ""));
        const links = cards.map((c) => c.querySelector("a.button")?.getAttribute("href"));
        const [a, b] = cards.map((c) => c.getBoundingClientRect());
        // Строки карточки — внутри её краёв, и ни одна не шире себя. Не
        // \`scrollWidth\` самой карточки: блик \`[data-tilt]::after\` под её
        // \`overflow: hidden\` вдвое шире её, и он был бы «вбок» всегда.
        const fits = cards.every((c) => { const box = c.getBoundingClientRect();
          return [...c.children].every((e) => { const r = e.getBoundingClientRect();
            return r.left >= box.left - 0.5 && r.right <= box.right + 0.5 && e.scrollWidth <= e.clientWidth; }); });
        const ok = cards.length === 2 && document.querySelectorAll("section.plan").length === 2 && fits
          && prices.join() === ${JSON.stringify(`${PRICE},${PRO_PRICE}`)}
          && links.join() === ${JSON.stringify(`${buyPath(lang)},${buyPath(lang)}#plan-pro`)}`;
      checks.check(`лендинг ${at}: «Стандарт» и «Pro» с ценами ядра ведут на «Купить», на 360 — одна под другой`,
        await page.eval(`${PLANS} && b.top >= a.bottom;
          return ok ? true : { cards: cards.length, prices, links, fits, first: a?.bottom, second: b?.top };`));
      await page.emulate(1280);
      checks.check(`лендинг ${at}: на 1280 «Стандарт» и «Pro» рядом, одной высоты`,
        await page.eval(`${PLANS} && Math.abs(a.top - b.top) < 1 && b.left >= a.right && Math.abs(a.height - b.height) < 1;
          return ok ? true : { cards: cards.length, prices, links, fits, first: a && [a.left, a.top, a.right, a.height],
            second: b && [b.left, b.top, b.right, b.height] };`));
      // На 1280 (стр. 6 и 7) меню — колонкой слева во всю высоту окна, без
      // ☰ и строки телефона: группа «Главная» раскрыта, её пункты — в ширине
      // дерева (оно листается само: все адреса в 800 точек не встают), «Обзор»
      // виден, «Открыть Kvartik» внизу меню видна всегда; над страницей —
      // путь и «Купить».
      // Пролистали к ценам — их пункт подсвечен сам, и путь называет его.
      // Страница — заново, как у человека за компьютером: шаги на 360
      // подсветили «Вопросы», и дерево панели листалось к ним (`reveal`
      // в landing.js), а без мыши (CI) пункты в 44 точки, и «Обзор» уходил
      // за край дерева (сбой CI 0.0.277).
      await page.go(`${ORIGIN}${at}`);
      await page.waitFor(`return ${SCRIPTED} ? true : null;`);
      checks.check(`лендинг ${at}: на 1280 меню — колонкой слева, «Главная» раскрыта, «Открыть Kvartik» внизу`, await page.waitFor(`
        const menu = document.getElementById("menu"), box = menu.getBoundingClientRect();
        const groups = menu.querySelectorAll(".tree details[open]");
        const tree = menu.querySelector(".tree").getBoundingClientRect();
        const links = [...(groups[0]?.querySelectorAll("a") ?? [])];
        const open = menu.querySelector('.menu-foot a.button[href="/app/?lang=${lang}"][data-handoff]')?.getBoundingClientRect();
        const burger = document.querySelector('header.bar button[popovertarget="menu"]');
        const buy = document.querySelector('header.bar a.buy[href="${buyPath(lang)}"]');
        const ok = box.left === 0 && box.width > 250 && Math.abs(box.height - innerHeight) < 1 && burger.getClientRects().length === 0
          && groups.length === 1 && links.length === 12 && links[0].getAttribute("href") === "${at}"
          && links.every((a) => { const x = a.getBoundingClientRect(); return x.width > 0 && x.left >= tree.left - 0.5 && x.right <= tree.right + 0.5; })
          && links[0].getBoundingClientRect().top >= tree.top && links[0].getBoundingClientRect().bottom <= tree.bottom
          && menu.querySelector(".tree").scrollWidth <= menu.querySelector(".tree").clientWidth
          && open && open.bottom <= innerHeight && open.top > 0 && buy?.getClientRects().length > 0
          && document.querySelector(".crumbs a")?.getAttribute("href") === "${at}";
        return ok ? true : null;`) ?? await page.eval(`const menu = document.getElementById("menu");
        return { menu: [menu.getBoundingClientRect().width, menu.getBoundingClientRect().height],
          links: [...(menu.querySelector(".tree details[open]")?.querySelectorAll("a") ?? [])].map((a) => Math.round(a.getBoundingClientRect().bottom)) };`));
      // «Калькулятор» с верха страницы — заголовок в окне, не за его краем
      // (раздел ещё «выплывает», `scroll-padding-top` — с его сдвигом).
      await page.eval(`window.scrollTo(0, 0); document.querySelector('#menu .tree a[href="${at}#calc"]').click(); return true;`);
      checks.check(`лендинг ${at}: на 1280 «Калькулятор» из меню с верха страницы — заголовок в окне`, await page.waitFor(`
        const top = document.getElementById("calc").getBoundingClientRect().top;
        return location.hash === "#calc" && top >= 0 && top < innerHeight / 2 ? true : null;`)
        ?? await page.eval(`return { hash: location.hash, top: document.getElementById("calc").getBoundingClientRect().top };`));
      await page.eval(`document.getElementById("price").scrollIntoView(); return true;`);
      checks.check(`лендинг ${at}: на 1280 пункт «Цены» подсвечен прокруткой, путь называет его`, await page.waitFor(`
        const link = document.querySelector('#menu .tree a[href="${at}#price"]');
        const crumb = document.querySelector(".crumbs [data-section]");
        return link?.getAttribute("aria-current") === "location" && document.querySelectorAll("#menu .tree a[aria-current]").length === 1
          && !crumb.hidden && crumb.textContent === link.textContent ? true : null;`));
      await page.eval(`window.scrollTo(0, 0); return true;`);
      checks.check(`лендинг ${at}: на 1280 наверху снова подсвечен «Обзор»`, await page.waitFor(`
        return document.querySelector('#menu .tree a[href="${at}"]')?.getAttribute("aria-current") === "page"
          && document.querySelector(".crumbs [data-section]").hidden ? true : null;`));
      checks.check(`лендинг ${at}: «Где ваши данные» на 1280 — в ряд`, await page.eval(`${FLOW}
        && Math.abs(steps[0].top - steps[1].top) < 1 && Math.abs(steps[1].top - steps[2].top) < 1
        && steps[1].left > steps[0].right && steps[2].left > steps[1].right;
        return ok ? true : { steps: steps.map((s) => [s.left, s.top, s.right]), arrows };`));
      await page.emulate(360);
      // Описание программы для поисковиков (задача 118): блок JSON-LD
      // разбирается, цена ключа — та же, что на карточке, и ни одного
      // отказа CSP на странице.
      checks.check(`лендинг ${at}: описание для поисковиков с ценой ключа, отказов CSP нет`, await page.eval(`
        const blocks = document.querySelectorAll('script[type="application/ld+json"]');
        const app = blocks.length === 1 ? JSON.parse(blocks[0].textContent)["@graph"][0] : null;
        return app?.["@type"] === "SoftwareApplication" && app.offers[0].price === ${JSON.stringify(PRICE)}
          && app.url === "https://kvartik.com${at}" && window.cspRefused.length === 0
          ? true : { blocks: blocks.length, refused: window.cspRefused };`));
      // Как это выглядит (задача 119): долистали — первый снимок и постер
      // пришли картинками своего размера, а ролик пошёл сам, без кнопок,
      // и CSP пустил и их (`img-src`, `media-src` — `default-src 'self'`).
      await page.eval(`document.querySelector("section.look").scrollIntoView(); return true;`);
      checks.check(`лендинг ${at}: снимки пришли, ролик идёт сам`, await page.waitFor(`
        const shot = document.querySelector("section.look .shots img");
        const video = document.querySelector("section.look video[data-demo]");
        const ok = shot.complete && shot.naturalWidth === 720 && !video.controls && !video.paused
          && video.readyState >= 2 && video.videoWidth === 720 && window.cspRefused.length === 0;
        return ok ? true : null;`, 20000) ?? await page.eval(`const v = document.querySelector("section.look video[data-demo]");
        return { controls: v.controls, paused: v.paused, ready: v.readyState, width: v.videoWidth, error: v.error?.code,
          refused: window.cspRefused };`));
    }
    // Кто просит меньше движения, остаётся с постером и кнопками: сам ролик
    // не идёт (`.claude/rules/features/ui.md`, «Движение»).
    await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
    await page.go(`${ORIGIN}/ru/`);
    await page.waitFor(`return ${SCRIPTED} ? true : null;`);
    await page.eval(`document.querySelector("section.look").scrollIntoView(); return true;`);
    await sleep(1500);
    checks.check("лендинг: при «меньше движения» ролик с кнопками и стоит", await page.eval(`
      const video = document.querySelector("section.look video[data-demo]");
      return video.controls && video.paused && video.poster.includes("/kvartik-site-") ? true : null;`));
    await page.send("Emulation.setEmulatedMedia", { features: [] });
    // Страница «Купить» (задачи 35 и 103): своего языка, с ценами
    // «Стандарта» и «Pro», счётом продавца и письмом со словами согласия, без
    // прокрутки вбок на 360.
    for (const lang of ["hy", "ru", "en"]) {
      const at = buyPath(lang);
      await page.go(`${ORIGIN}${at}`);
      checks.check(`«Купить» ${at}: свой язык, цены «Стандарта» и «Pro», счёт и письмо`, await page.waitFor(`return document.documentElement.lang
        === ${JSON.stringify(lang)} && document.querySelector("article.buy h1")?.textContent === ${JSON.stringify(t("BuyTitle", lang))}
        && [...document.querySelectorAll("article.buy .price")].map((p) => p.textContent.replace(/\\D/g, "")).join()
          === ${JSON.stringify(`${PRICE},${PRO_PRICE}`)}
        && [...document.querySelectorAll("article.buy .requisites .copy")].some((e) => e.textContent === ${JSON.stringify(ACCOUNT)})
        && decodeURIComponent(document.querySelector('article.buy a.button[href^="mailto:"]')?.href ?? "")
          .includes(${JSON.stringify(t("BuyAccept", lang))})
        && getComputedStyle(document.querySelector("h1")).fontFamily.includes("Kvartik Sans") ? true : null;`));
      checks.check(`«Купить» ${at}: без прокрутки вбок на 360`, await page.eval(`const d = document.documentElement;
        return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth ? true : null;`));
      // Кнопка «Pro» лендинга (задача 127) ведёт к карточке, которая здесь есть.
      checks.check(`«Купить» ${at}: якорь карточки «Pro» для лендинга`, await page.eval(`return document
        .querySelector('article.buy section.plan h2#plan-pro') ? true : null;`));
      // Оплата картой (задача 90): кнопка на месте и выключена, пока банк не
      // включил оплату; три логотипа пришли (файлы корня с хэшем, CSP их
      // пускает) и стоят на белой плашке одной высоты; телефон продавца —
      // в подвале.
      checks.check(`«Купить» ${at}: оплата картой — выключенная кнопка, три логотипа, телефон в подвале`, await page.waitFor(`
        const pay = document.querySelector("article.buy section.pay");
        const marks = [...(pay?.querySelectorAll(".marks img") ?? [])];
        const heights = new Set(marks.map((img) => img.getBoundingClientRect().height));
        // Сама кнопка оплаты, а не первая в разделе: в форме перед ней —
        // спрятанное подтверждение ՀՎՀՀ со своими кнопками (задача 147).
        const button = pay?.querySelector('button[form="order"]');
        return button?.disabled === true
          && button.querySelector(".label")?.textContent === ${JSON.stringify(t("BuyCard", lang))}
          && marks.length === 3 && marks.every((img) => img.complete && img.naturalWidth > 0)
          && heights.size === 1
          && document.querySelector('footer a.phone[href="${PHONE_LINK}"]') ? true : null;`));
      // Как получают ключ при оплате картой и что он цифровой — на виду и при
      // выключенной кнопке, а логотипы ArCa, Visa и Mastercard — в подвале
      // каждой страницы, пришедшими и с названием (0.0.287, письмо IDBank
      // 2026-12-14, решение человека 2026-12-15).
      checks.check(`«Купить» ${at}: фраза о ключе на виду при выключенной кнопке, логотипы в подвале`, await page.waitFor(`
        const now = document.getElementById("pay-now");
        const footer = [...document.querySelectorAll("footer .marks img")];
        return now && !now.hidden && now.getClientRects().length > 0
          && now.textContent === ${JSON.stringify(t("BuyCardNow", lang))}
          && footer.length === 3 && footer.every((img) => img.complete && img.naturalWidth > 0)
          && footer.map((img) => img.alt).join() === "ArCa,Visa,Mastercard" ? true : null;`));
      // «Возврат» ведёт к разделу о возврате в условиях своего языка: якорь
      // там есть, и страница открывается на нём.
      const refund = await page.eval(`return document.querySelector("article.buy section.pay a[href*='#p']")?.getAttribute("href") ?? null;`);
      await page.go(`${ORIGIN}${refund}`);
      checks.check(`«Купить» ${at}: «Возврат» — к разделу условий о возврате`, await page.waitFor(`
        const target = document.getElementById(location.hash.slice(1));
        return location.pathname === ${JSON.stringify(lang === "hy" ? "/terms/" : `/${lang}/terms/`)}
          && target?.tagName === "H2" && /^6\\. / .test(target.textContent) ? true : null;`));
      await page.go(`${ORIGIN}${at}`);
      // «Вопросы» (задача 93) — пять, раскрываются без скрипта (`<details>`),
      // и раскрытые все разом не растягивают страницу вбок.
      checks.check(`«Купить» ${at}: пять вопросов раскрываются, и без прокрутки вбок`, await page.eval(`
        const all = [...document.querySelectorAll("article.buy .faq details")];
        if (all.length !== 5 || all.some((d) => d.open)) return null;
        all[0].querySelector("summary").click();
        if (!all[0].open) return null;
        for (const d of all) d.open = true;
        const e = document.documentElement;
        return e.scrollWidth <= e.clientWidth
          && document.querySelector("article.buy .faq")?.innerText.includes(${JSON.stringify(t("LicenseDevicesData", lang))}) ? true : null;`));
    }
    // Оплата картой — своей функцией: её зовёт и `--only card`.
    await cardPayment(page);
    // Кто подготовил страницу о налоге и руководство (задача 158): сразу под
    // ответом — строка словами `LandingAuthorByline` ссылкой на блок «Кто
    // делает Kvartik» страницы своего языка, с целью касания не ниже пальца,
    // а `author` JSON-LD страницы — то же имя и та же ссылка. Что якорь
    // `#author` на страницах языков есть, — шаг после руководств.
    // У руководств (задача 173) между заголовком и ответом — метки шагов
    // и «Коротко»: ответ — сразу за «Коротко», а «Коротко» — за заголовком
    // или метками; у страницы о налоге — сразу за заголовком, как прежде.
    const ANSWER = `document.querySelector("article.guide") ? "h1 + p.short + p.answer, h1 + p.tags + p.short + p.answer" : "h1 + p.answer"`;
    const byline = async (at, lang) => {
      const home = lang === "hy" ? "/" : `/${lang}/`;
      const got = await page.eval(`
        const a = [...document.querySelectorAll(${ANSWER})].map((answer) => answer.nextElementSibling)
          .find((next) => next?.matches("p.byline"))?.querySelector(":scope > a");
        const blocks = document.querySelectorAll('script[type="application/ld+json"]');
        const author = blocks.length === 1 ? JSON.parse(blocks[0].textContent)["@graph"]?.[0]?.author : null;
        return a?.getAttribute("href") === "${home}#author" && a.textContent === ${JSON.stringify(t("LandingAuthorByline", lang))}
          && author?.["@type"] === "Person" && author.url === "https://kvartik.com${home}#author"
          && a.textContent.includes(author.name) && a.getBoundingClientRect().height >= 44
          ? true : { href: a?.getAttribute("href"), text: a?.textContent, author, height: a?.getBoundingClientRect().height };`);
      checks.check(`${at}: под ответом — кто подготовил, ссылкой на ${home}#author`, got);
    };
    // Страница о налоге (задачи 118 и 126): своего языка, с оформлением окна;
    // сразу под заголовком — ответ с процентами и днём срока, под ним — кто
    // подготовил (задача 158) и оглавление по якорям разделов; ставки всех строк налога — строками
    // таблицы, у каждой — источник на arlis.am; сроки — у каждого источник
    // на arlis.am (сроков без записи правил нет: `deadlines::sources`);
    // пример калькулятора с суммой; описание для поисковиков — один блок
    // JSON-LD со страницей и днём изменения. На 360 строки таблицы —
    // карточками, ничего не уходит вбок (армянские источники длинные), и
    // отказов CSP нет; лендинг ведёт на неё.
    for (const lang of ["hy", "ru", "en"]) {
      const at = taxPath(lang);
      await page.go(`${ORIGIN}${at}`);
      const arlis = 'a[href^="https://www.arlis.am/"][lang="hy"]';
      // «Да» — только `true`: что не так, идёт третьим аргументом. Объект
      // во втором `Checks` счёл бы успехом (`!!ok`), и шаг не краснел бы
      // никогда (прогон на поломанной копии dist/, задача 126).
      const verdict = (name, got, detail) => checks.check(name, got === true, got === true ? "" : JSON.stringify(detail ?? got));
      const page_ok = await page.waitFor(`
        const article = document.querySelector("article.tax");
        const answer = article?.querySelector("h1 + p.answer");
        const rows = [...(article?.querySelectorAll("table.rates > tbody > tr") ?? [])];
        const terms = [...(article?.querySelectorAll("ul.deadlines > li") ?? [])];
        const toc = [...(article?.querySelectorAll("p.answer + p.byline + nav.contents a") ?? [])].map((a) => a.getAttribute("href"));
        const ok = document.documentElement.lang === ${JSON.stringify(lang)}
          && article.querySelector("h1")?.textContent === ${JSON.stringify(t("TaxPageTitle", lang))}
          && /\\d+([.,]\\d+)?\\s?%/.test(answer?.textContent ?? "") && /\\d{4}/.test(answer?.textContent ?? "")
          && toc.join() === "#rates,#deadlines,#example,#currency" && toc.every((id) => article.querySelector(id)?.tagName === "H2")
          && rows.length >= 10 && rows.every((tr) => tr.querySelector('th[scope="row"]') && tr.querySelector(${JSON.stringify(`td.source ${arlis}`)}))
          && terms.length >= 4 && terms.every((li) => li.querySelector(${JSON.stringify(`.source ${arlis}`)}))
          && /\\d/.test(article.querySelector(".result .sum")?.textContent ?? "")
          && getComputedStyle(document.querySelector("h1")).fontFamily.includes("Kvartik Sans")
          && window.cspRefused.length === 0;
        return ok ? true : null;`);
      verdict(`о налоге ${at}: свой язык, ответ, ставки таблицей и сроки с источниками, пример`, page_ok,
        page_ok === true ? null : await page.eval(`const a = document.querySelector("article.tax");
        return { answer: a?.querySelector("h1 + p.answer")?.textContent?.slice(0, 80), rows: a?.querySelectorAll("table.rates > tbody > tr").length,
          terms: a?.querySelectorAll("ul.deadlines > li").length,
          unsourced: [...(a?.querySelectorAll("ul.deadlines > li") ?? [])].filter((li) => !li.querySelector(${JSON.stringify(`.source ${arlis}`)})).length,
          refused: window.cspRefused };`));
      await byline(`о налоге ${at}`, lang);
      verdict(`о налоге ${at}: описание для поисковиков — страница с днём изменения`, await page.eval(`
        const blocks = document.querySelectorAll('script[type="application/ld+json"]');
        const graph = blocks.length === 1 ? JSON.parse(blocks[0].textContent)["@graph"] : [];
        return graph[0]?.["@type"] === "WebPage" && graph[0].url === "https://kvartik.com${at}"
          && /^\\d{4}-\\d{2}-\\d{2}$/.test(graph[0].dateModified ?? "") && graph[1]?.["@type"] === "BreadcrumbList"
          && document.querySelector('meta[property="og:url"]')?.content === "https://kvartik.com${at}"
          ? true : { blocks: blocks.length, graph };`));
      // На 360 строка таблицы — карточкой: ячейки одна под другой, с подписью
      // столбца над значением, и ни таблица, ни страница не шире экрана.
      verdict(`о налоге ${at}: на 360 ставки карточками, без прокрутки вбок`, await page.eval(`const d = document.documentElement;
        const table = document.querySelector("article.tax table.rates");
        const cell = table?.querySelector("tbody td");
        const card = getComputedStyle(table.querySelector("tbody tr"));
        return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth && table.scrollWidth <= table.clientWidth
          && getComputedStyle(cell).display === "block"
          && !["none", "normal", ""].includes(getComputedStyle(cell, "::before").content)
          && card.borderRadius !== "0px" ? true : { width: d.clientWidth, scroll: d.scrollWidth, table: table?.scrollWidth,
          cell: cell && getComputedStyle(cell).display, label: cell && getComputedStyle(cell, "::before").content };`));
      // Под сроками — все сроки года по месяцам (задача 128) и как подать
      // расчёт самому (задача 156).
      verdict(`о налоге ${at}: ведёт на сроки года, медстраховку и руководство подачи`, await page.eval(`
        const all = document.querySelector('article.tax a.button[href="${guidePath(lang, "deadlines")}"]');
        const health = document.querySelector('article.tax ul.deadlines a[href="${guidePath(lang, "health-insurance")}"]');
        const file = document.querySelector('article.tax a.button[href="${guidePath(lang, "file-turnover")}"]');
        return all && health && file ? true : { all: !!all, health: !!health, file: !!file };`));
      await page.go(`${ORIGIN}${lang === "hy" ? "/" : `/${lang}/`}`);
      checks.check(`лендинг ${lang}: карточка ведёт на страницу о налоге`, await page.waitFor(`return document
        .querySelector('section.card a.button[href="${at}"]') && document.querySelector('footer a[href="${at}"]') ? true : null;`));
      checks.check(`лендинг ${lang}: подвал ведёт на пять руководств, карточка — на руководство подачи`, await page.eval(`return document
        .querySelector('footer a[href="${guidePath(lang, "deadlines")}"]')
        && document.querySelector('footer a[href="${guidePath(lang, "health-insurance")}"]')
        && document.querySelector('footer a[href="${guidePath(lang, "file-turnover")}"]')
        && document.querySelector('footer a[href="${guidePath(lang, "pay-turnover")}"]')
        && document.querySelector('footer a[href="${guidePath(lang, "settlement-document")}"]')
        && document.querySelector('section.card a.button[href="${guidePath(lang, "file-turnover")}"]') ? true : null;`));
    }
    // Руководства (задача 128): своего языка, заголовок с годом по шаблону
    // строки, ответ сверху с числами, у каждой строки таблицы сроков и у
    // каждого раздела медстраховки с числами — источник на arlis.am; одно
    // описание для поисковиков со страницей и днём изменения и превью; на
    // 360 ничего не уходит вбок, а строки таблицы — карточками; отказов CSP
    // нет. «Да» — только `true` (`verdict` выше).
    const verdict = (name, got, detail) => checks.check(name, got === true, got === true ? "" : JSON.stringify(detail ?? got));
    const titled = (template) => new RegExp(`^${template.replace(/[.*+?^$()|[\]\\/]/g, "\\$&").replace("{}", "\\d{4}")}$`);
    // Руководство подачи (задача 156) — без года в заголовке и ответе: в
    // ответе — форма 286, а снимки кабинета и программы — отдельным шагом.
    // Руководство уплаты (задача 163) — тоже без года: в ответе — номер
    // единого счёта, источники на arlis.am — у трёх шагов с правилом
    // (срок, ИНН и долги, день уплаты), а шаги кабинета и банка стоят на
    // снимках. Руководство расчётного документа (задача 162) — тоже без года:
    // в ответе — «հաշիվ վավերագիր», источники — у пяти шагов с правилом.
    for (const [slug, title] of [["deadlines", "GuideDeadlinesTitle"], ["health-insurance", "GuideHealthTitle"],
      ["file-turnover", "GuideFileTitle"], ["pay-turnover", "GuidePayTitle"], ["settlement-document", "GuideSettleTitle"]]) {
      for (const lang of ["hy", "ru", "en"]) {
        const at = guidePath(lang, slug);
        await page.go(`${ORIGIN}${at}`);
        const arlis = 'a[href^="https://www.arlis.am/"][lang="hy"]';
        const content = await page.waitFor(`
          const article = document.querySelector("article.guide");
          const h1 = article?.querySelector("h1")?.textContent ?? "";
          const answer = article?.querySelector("h1 + p.short + p.answer, h1 + p.tags + p.short + p.answer")?.textContent ?? "";
          const rows = [...(article?.querySelectorAll("table.terms > tbody > tr:not(.month)") ?? [])];
          const sections = [...(article?.querySelectorAll("h2[id]") ?? [])];
          const sourced = sections.filter((h2) => {
            let node = h2.nextElementSibling;
            while (node && node.tagName !== "H2") {
              if (node.querySelector(${JSON.stringify(`.source ${arlis}`)})) return true;
              node = node.nextElementSibling;
            }
            return false;
          });
          const ok = document.documentElement.lang === ${JSON.stringify(lang)}
            && ${titled(t(title, lang))}.test(h1) && document.title === h1
            && (${JSON.stringify(slug)} === "file-turnover" ? answer.includes("286")
              : ${JSON.stringify(slug)} === "pay-turnover" ? answer.includes("900008000490")
              : ${JSON.stringify(slug)} === "settlement-document" ? answer.includes("հաշիվ վավերագիր") : /\\d{4}/.test(answer))
            && (${JSON.stringify(slug)} === "deadlines"
              ? rows.length >= 12 && rows.every((tr) => tr.querySelector(${JSON.stringify(`td.source ${arlis}`)}))
              : sections.length >= 4 && sourced.length >= (${JSON.stringify(slug)} === "pay-turnover" ? 3 : 4))
            && getComputedStyle(document.querySelector("h1")).fontFamily.includes("Kvartik Sans")
            && window.cspRefused.length === 0;
          return ok ? true : null;`);
        verdict(`руководство ${at}: свой язык, заголовок с годом, ответ и источники на arlis.am`, content,
          content === true ? null : await page.eval(`const a = document.querySelector("article.guide");
          return { h1: a?.querySelector("h1")?.textContent,
            answer: a?.querySelector("h1 + p.short + p.answer, h1 + p.tags + p.short + p.answer")?.textContent?.slice(0, 80),
            rows: a?.querySelectorAll("table.terms > tbody > tr:not(.month)").length,
            unsourced: [...(a?.querySelectorAll("table.terms > tbody > tr:not(.month)") ?? [])]
              .filter((tr) => !tr.querySelector(${JSON.stringify(`td.source ${arlis}`)})).length,
            sections: a?.querySelectorAll("h2[id]").length, refused: window.cspRefused };`));
        await byline(`руководство ${at}`, lang);
        verdict(`руководство ${at}: описание для поисковиков — страница с днём изменения, превью`, await page.eval(`
          const blocks = document.querySelectorAll('script[type="application/ld+json"]');
          const graph = blocks.length === 1 ? JSON.parse(blocks[0].textContent)["@graph"] : [];
          return graph[0]?.["@type"] === "WebPage" && graph[0].url === "https://kvartik.com${at}"
            && graph[0].name === document.querySelector("h1")?.textContent
            && /^\\d{4}-\\d{2}-\\d{2}$/.test(graph[0].dateModified ?? "") && graph[1]?.["@type"] === "BreadcrumbList"
            && graph[1].itemListElement?.[1]?.item === "https://kvartik.com${at}"
            && document.querySelector('meta[property="og:url"]')?.content === "https://kvartik.com${at}"
            ? true : { blocks: blocks.length, graph };`));
        verdict(`руководство ${at}: на 360 без прокрутки вбок`, await page.eval(`const d = document.documentElement;
          const table = document.querySelector("article.guide table.terms");
          const cell = table?.querySelector("tbody tr:not(.month) td");
          const cards = !table || getComputedStyle(cell).display === "block";
          return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth && (!table || table.scrollWidth <= table.clientWidth) && cards
            ? true : { width: d.clientWidth, scroll: d.scrollWidth, table: table?.scrollWidth, cell: cell && getComputedStyle(cell).display };`));
        // Снимки руководств подачи, уплаты и расчётного документа: каждый файл
        // отдаётся картинкой WebP — ленивые снимки браузер не качает, пока до
        // них не долистали. У подачи — 8 снимков (7 кабинета на двух ширинах
        // и экран программы), у уплаты — 7 (кабинет и банк на двух ширинах),
        // у расчётного документа — 1 (карточка в программе; снимки системы
        // ՊԵԿ — после первой настоящей загрузки, задача 162).
        if (slug === "file-turnover" || slug === "pay-turnover" || slug === "settlement-document") {
          const [figuresWant, urlsWant] = { "file-turnover": [8, 15], "pay-turnover": [7, 14], "settlement-document": [1, 1] }[slug];
          verdict(`руководство ${at}: снимки на месте и подписаны`, await page.eval(`
            const figures = [...document.querySelectorAll("article.guide figure")];
            const urls = [...new Set(figures.flatMap((f) => [...f.querySelectorAll("img")].flatMap((img) =>
              [img.getAttribute("src"), ...(img.getAttribute("srcset") ?? "").split(",").map((s) => s.trim().split(" ")[0])])
              .filter(Boolean)))];
            const bad = [];
            for (const url of urls) {
              const r = await fetch(url);
              if (!r.ok || r.headers.get("content-type") !== "image/webp") bad.push(url + " " + r.status);
            }
            const captioned = figures.every((f) => f.querySelector("img[alt]")?.alt && f.querySelector("figcaption")?.textContent);
            return figures.length === ${figuresWant} && urls.length === ${urlsWant} && bad.length === 0 && captioned
              ? true : { figures: figures.length, urls: urls.length, bad, captioned };`));
        }
      }
    }
    // Строки автора двенадцати страниц ведут на `#author` страницы языка
    // (задача 158): переход по строке руководства подачи открывает блок «Кто
    // делает Kvartik», и его заголовок — в окне.
    for (const lang of ["hy", "ru", "en"]) {
      const home = lang === "hy" ? "/" : `/${lang}/`;
      await page.go(`${ORIGIN}${guidePath(lang, "file-turnover")}`);
      await page.waitFor(`return document.readyState === "complete" ? true : null;`);
      await page.eval(`document.querySelector("p.byline > a").click(); return true;`);
      checks.check(`строка автора ${guidePath(lang, "file-turnover")}: ведёт на блок «Кто делает Kvartik» ${home}`, await page.waitFor(`
        const h2 = document.getElementById("author");
        const top = h2?.getBoundingClientRect().top;
        return location.pathname === ${JSON.stringify(home)} && location.hash === "#author" && h2?.tagName === "H2"
          && h2.textContent === ${JSON.stringify(t("LandingAuthorTitle", lang))} && top >= 0 && top < innerHeight ? true : null;`));
    }
    // «Отзывы и предложения» (задача 114): своего языка, с письмом продавцу,
    // в котором первая строка — версия программы и где её найти, и Telegram
    // продавца, без прокрутки вбок на 360.
    for (const lang of ["hy", "ru", "en"]) {
      const at = feedbackPath(lang);
      await page.go(`${ORIGIN}${at}`);
      checks.check(`отзывы ${at}: свой язык, письмо продавцу с версией и Telegram`, await page.waitFor(`return document.documentElement.lang
        === ${JSON.stringify(lang)} && document.querySelector("article.feedback h1")?.textContent === ${JSON.stringify(t("FeedbackTitle", lang))}
        && decodeURIComponent(document.querySelector('article.feedback a.button[href^="mailto:${EMAIL}?subject="]')?.href ?? "")
          .includes(${JSON.stringify(t("FeedbackMailSubject", lang))})
        && decodeURIComponent(document.querySelector('article.feedback a.button[href^="mailto:"]')?.href ?? "")
          .includes(${JSON.stringify(t("AboutTitle", lang))})
        && document.querySelector('article.feedback a.button[href="${TELEGRAM}"]')
        && document.querySelector('article.feedback .hint a[href="mailto:${EMAIL}"]')
        && getComputedStyle(document.querySelector("h1")).fontFamily.includes("Kvartik Sans") ? true : null;`));
      checks.check(`отзывы ${at}: без прокрутки вбок на 360`, await page.eval(`const d = document.documentElement;
        return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth ? true : null;`));
    }
    // «Месяц бесплатно» (задача 159): на странице языка под первым экраном —
    // блок для ИП с письмом пробного ключа («откуда узнали» и слова
    // согласия) и карточка для бухгалтеров со ссылкой на их страницу; сама
    // страница бухгалтеров — своего языка, что даёт «Pro» карточками, письмо
    // о пробном «Pro» у первого экрана и у месяца, «Купить» у карточки «Pro»,
    // без прокрутки вбок на 360; руководство подачи ведёт на блок главной.
    for (const lang of ["hy", "ru", "en"]) {
      const home = lang === "hy" ? "/" : `/${lang}/`;
      const mailHas = (selector, keys) => `(() => { const mail = decodeURIComponent(document.querySelector(${JSON.stringify(selector)})?.href ?? "");
        return mail.startsWith("mailto:${EMAIL}?subject=") && ${JSON.stringify(keys.map((key) => t(key, lang)))}.every((words) => mail.includes(words)); })()`;
      await page.go(`${ORIGIN}${home}`);
      checks.check(`лендинг ${home}: «Месяц бесплатно» под первым экраном — письмо и бухгалтеры`, await page.waitFor(`const hero = document.querySelector("main > .hero");
        const offers = document.querySelector("main > .offers");
        return hero && offers && hero.nextElementSibling === offers
        && offers.querySelector("h2#free")?.textContent === ${JSON.stringify(t("LandingFreeTitle", lang))}
        && ${mailHas("#free ~ .actions a.button", ["TrialMailSource", "BuyAccept"])}
        && offers.querySelector('h2#accountants ~ .actions a.button[href="${accountantsPath(lang)}"]') ? true : null;`));
      const at = accountantsPath(lang);
      await page.go(`${ORIGIN}${at}`);
      checks.check(`бухгалтерам ${at}: свой язык, что даёт «Pro», письмо о пробном «Pro» и «Купить»`, await page.waitFor(`return document.documentElement.lang
        === ${JSON.stringify(lang)} && document.querySelector("main > .hero h1")?.textContent.includes(${JSON.stringify(t("PlanPro", lang))})
        && document.querySelectorAll("main .cards li h3").length === 4
        && [...document.querySelectorAll('main a.button[href^="mailto:"]')].length === 2
        && ${mailHas('main > .hero a.button[href^="mailto:"]', ["TrialMailSource", "BuyAccept"])}
        && ${mailHas('#free ~ .actions a.button[href^="mailto:"]', ["TrialMailSource", "BuyAccept"])}
        && document.querySelector('section.plan a.button[href="${buyPath(lang)}#plan-pro"]')
        && document.querySelector('meta[name="description"]')?.content.length <= 160
        && getComputedStyle(document.querySelector("h1")).fontFamily.includes("Kvartik Sans") ? true : null;`));
      checks.check(`бухгалтерам ${at}: без прокрутки вбок на 360`, await page.eval(`const d = document.documentElement;
        return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth ? true : null;`));
      const filing = `${home}file-turnover/`;
      await page.go(`${ORIGIN}${filing}`);
      checks.check(`руководство ${filing}: строка «Месяц бесплатно» ведёт на блок главной`, await page.waitFor(`return document
        .querySelector('p.free a[href="${home}#free"]')?.textContent === ${JSON.stringify(t("GuideFileFree", lang))} ? true : null;`));
    }
    // Юридические тексты (задача 32): у каждого языка — свои условия
    // и политика, страницами из утверждённых файлов docs/legal/*.md, с тем же
    // оформлением, а подвал страницы языка ведёт к ним.
    for (const doc of ["terms", "privacy"]) {
      for (const [lang, home] of [["hy", "/"], ["ru", "/ru/"], ["en", "/en/"]]) {
        const at = `${home}${doc}/`;
        const source = fs.readFileSync(path.join(REPO, "docs/legal", `${doc}.${lang}.md`), "utf8");
        const title = source.split(/\r?\n/)[0].replace(/^# /, "");
        await page.go(`${ORIGIN}${at}`);
        checks.check(`текст ${at}: свой язык и название из файла`, await page.waitFor(`return document.documentElement.lang
          === ${JSON.stringify(lang)} && document.querySelector("article.legal h1")?.textContent === ${JSON.stringify(title)}
          && document.querySelectorAll("article.legal h2").length >= 5
          && getComputedStyle(document.querySelector("h1")).fontFamily.includes("Kvartik Sans") ? true : null;`));
        // Как у страниц языков: с `clientWidth` (418 против 360 у политики,
        // которой это не было видно, — глазной прогон задачи 32).
        checks.check(`текст ${at}: без прокрутки вбок на 360`, await page.eval(`const d = document.documentElement;
          return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth ? true : null;`));
      }
    }
    // Прежние редакции (задача 93; условия, п. 11) — по своему адресу на
    // каждом языке, текстом из своего файла, со словами, что она прежняя,
    // и ссылкой на действующую, а поисковикам — `noindex`; действующая ведёт
    // на каждую. Какие есть — по файлам docs/legal: у условий одна точно есть.
    const editions = fs.readdirSync(path.join(REPO, "docs/legal"))
      .map((name) => name.match(/^(terms|privacy)\.(\d{4}-\d{2}-\d{2})\.(hy|ru|en)\.md$/)).filter(Boolean);
    checks.check("прежние редакции: файлы трёх языков, у условий — есть",
      editions.some((m) => m[1] === "terms") && editions.length % 3 === 0);
    for (const [name, doc, day, lang] of editions) {
      const home = lang === "hy" ? "/" : `/${lang}/`;
      const at = `${home}${doc}/${day}/`;
      const title = fs.readFileSync(path.join(REPO, "docs/legal", name), "utf8").split(/\r?\n/)[0].replace(/^# /, "");
      await page.go(`${ORIGIN}${at}`);
      checks.check(`прежняя редакция ${at}: свой язык, название, «прежняя» и ссылка на действующую`, await page.waitFor(`return document
        .documentElement.lang === ${JSON.stringify(lang)} && document.querySelector("article.legal h1")?.textContent === ${JSON.stringify(title)}
        && document.querySelector('article.legal .edition-note a[href="${home}${doc}/"]')
        && document.querySelector('meta[name="robots"][content="noindex"]') ? true : null;`));
      checks.check(`прежняя редакция ${at}: без прокрутки вбок на 360`, await page.eval(`const d = document.documentElement;
        return d.clientWidth === 360 && d.scrollWidth <= d.clientWidth ? true : null;`));
      await page.go(`${ORIGIN}${home}${doc}/`);
      checks.check(`текст ${home}${doc}/: ведёт на прежнюю редакцию ${day}`, await page.waitFor(`return document
        .querySelector('article.legal .editions a[href="${at}"]') && !document.querySelector('meta[name="robots"]') ? true : null;`));
    }
    await page.go(`${ORIGIN}/ru/`);
    await page.waitFor(`return document.querySelector('footer a[href="/ru/terms/"]') && ${SCRIPTED} ? true : null;`);
    await page.eval(`document.querySelector('footer a[href="/ru/terms/"]').click(); return true;`);
    checks.check("лендинг: подвал ведёт к условиям своего языка", await page.waitFor(`return location.pathname
      === "/ru/terms/" && document.querySelector("article.legal") && ${SCRIPTED} ? true : null;`));
    // Условия зовут страницу «Купить» по имени (п. 2), и с их страницы до
    // неё — ссылка подвала.
    await page.eval(`document.querySelector('footer a[href="/ru/buy/"]').click(); return true;`);
    checks.check("условия: подвал ведёт на «Купить» своего языка", await page.waitFor(`return location.pathname
      === "/ru/buy/" && document.querySelector("article.buy") ? true : null;`));
    // И к отзывам (задача 114) — ссылкой подвала каждой страницы.
    await page.eval(`document.querySelector('footer a[href="/ru/feedback/"]').click(); return true;`);
    checks.check("«Купить»: подвал ведёт на отзывы своего языка", await page.waitFor(`return location.pathname
      === "/ru/feedback/" && document.querySelector("article.feedback") ? true : null;`));
    // И к бухгалтерам (задача 159) — тоже ссылкой подвала.
    await page.eval(`document.querySelector('footer a[href="/ru/accountants/"]').click(); return true;`);
    checks.check("отзывы: подвал ведёт к бухгалтерам своего языка", await page.waitFor(`return location.pathname
      === "/ru/accountants/" && document.querySelector("main > .hero h1") ? true : null;`));
    // Калькулятор (задача 34, этап 2): wasm ядра грузится при первом касании
    // формы и отвечает словами страницы. IT 1 000 000 ֏ — 1 % (НК, ст. 258,
    // ч. 1, строка 8): 10 000 ֏; поля, нужные не всегда, не видны, пока ответ
    // их не попросит, — расходы встают у строки с вычетом.
    // Гражданство — сегментами (задача 173): значение — нажатием сегмента.
    const field = (name, value) => `const f = document.querySelector('section[data-module] [name="${name}"]');
      if (f.type === "radio") {
        const one = document.querySelector('section[data-module] [name="${name}"][value=' + ${JSON.stringify(JSON.stringify(value))} + ']');
        one.focus(); one.click(); return true;
      }
      f.focus(); f.value = ${JSON.stringify(value)};
      f.dispatchEvent(new Event(f.tagName === "SELECT" ? "change" : "input", { bubbles: true })); return true;`;
    const shown = (name) => `return document.querySelector('[data-field="${name}"]').getClientRects().length > 0;`;
    await page.go(`${ORIGIN}/ru/`);
    await page.waitFor(`return document.querySelector("section[data-module]") && ${SCRIPTED} ? true : null;`);
    await page.eval(field("turnover", "1 000 000"));
    checks.check("калькулятор: IT 1 000 000 ֏ — налог 10 000 ֏", await page.waitFor(`const s = document
      .querySelector("section[data-module] .result .sum"); return s && s.textContent.replace(/\\D/g, "") === "10000" ? true : null;`));
    // Годовые платежи — свёрткой «Показать» (задача 173, стр. 7): закрыта,
    // открывается нажатием и остаётся открытой, когда ответ пересчитан.
    checks.check("калькулятор: годовые платежи — свёрткой «Показать», раскрытая остаётся после пересчёта", await (async () => {
      const opened = await page.eval(`const fold = document.querySelector("section[data-module] .result details.fold");
        if (!fold || fold.open || fold.querySelector(".more")?.textContent !== ${JSON.stringify(t("CalcShow", "ru"))}) return { open: fold?.open };
        fold.querySelector("summary").click(); return fold.open ? true : { open: false };`);
      if (opened !== true) return opened;
      await page.eval(field("turnover", "1 200 000"));
      return await page.waitFor(`const s = document.querySelector("section[data-module] .result .sum");
        return s?.textContent.replace(/\\D/g, "") === "12000" && document.querySelector("section[data-module] .result details.fold")?.open ? true : null;`);
    })());
    checks.check("калькулятор: расходов, пенсии и резидентства не видно",
      !(await page.eval(shown("expenses"))) && !(await page.eval(shown("pension"))) && !(await page.eval(shown("resident"))));
    await page.eval(field("kind", "other"));
    checks.check("калькулятор: у прочей деятельности — поле расходов", await page.waitFor(`return document
      .querySelector('[data-field="expenses"]').getClientRects().length ? true : null;`));
    // «Открыть Kvartik» берёт введённое с собой (задача 34, этап 3): wasm
    // калькулятора оставляет его записью сайта, а программа после экрана
    // первого запуска предлагает взять его в профиль карточкой. Язык окна
    // выбирает браузер, поэтому «Продолжить» — на любом из трёх.
    await page.eval(field("kind", "trade"));
    await page.eval(field("birth", "1985"));
    await page.eval(field("residency", "citizen"));
    await page.waitFor(`return document.querySelector("section[data-module] .result .sum") ? true : null;`);
    await page.eval(`document.querySelector("section[data-module] a[data-handoff]").click(); return true;`);
    checks.check("калькулятор: «Открыть Kvartik» оставил программе введённое", await page.waitFor(`
      if (location.pathname !== "/app/") return null;
      const handed = JSON.parse(localStorage.getItem("kvartik.calc") ?? "null");
      return handed?.kind === "trade" && handed.birth_year === 1985 && handed.residency === "citizen" ? true : null;`));
    // Язык страницы лендинга (/ru/) приходит в программу строкой запроса
    // (полный прогон 2026-11-10, п. 11): экран первого запуска — по-русски,
    // а запомнит язык человек — «Продолжить», не раньше.
    checks.check("программа: первый запуск на языке страницы лендинга, ещё не запомненном", await page.waitFor(`
      return location.search === "?lang=ru" && document.documentElement.lang === "ru"
        && localStorage.getItem("kvartik.lang") === null
        && [...document.querySelectorAll(".welcome button")].some((b) => b.textContent.trim()
          === ${JSON.stringify(t("WelcomeContinue", "ru"))}) ? true : null;`));
    const proceed = JSON.stringify(["hy", "ru", "en"].map((lang) => t("WelcomeContinue", lang)));
    await page.waitFor(`const b = [...document.querySelectorAll(".welcome button")].find((b) =>
      ${proceed}.includes(b.textContent.trim())); if (!b) return null; b.click(); return true;`);
    checks.check("программа: «Продолжить» запомнило язык страницы лендинга",
      await page.waitFor(`return localStorage.getItem("kvartik.lang") === "ru" ? true : null;`));
    checks.check("программа: предлагает взять введённое в калькуляторе", await page.waitFor(`
      const card = document.querySelector("#home .handoff");
      return card && card.getClientRects().length > 0 && card.innerText.includes("1985") ? true : null;`));
    // Язык, выбранный переключателем страниц сайта, берёт и программа
    // (0.0.125): она уже помнит русский, а на лендинге выбрали English —
    // «Open Kvartik» открывает её по-английски, и выбор запомнен. Язык
    // страницы без переключателя выбранного не меняет: с армянского корня
    // программа — по-прежнему на English.
    await page.go(`${ORIGIN}/ru/`);
    await page.waitFor(`return document.querySelector('.langs a[hreflang="en"]') && ${SCRIPTED} ? true : null;`);
    // Переход на страницу другого языка (задача 155): новая страница
    // принимает его, только если её стили уже действуют в первом кадре.
    // На сайте они `immutable` (`_headers`) и берутся из кэша, а сервер
    // проверки до задачи 155 отдавал их `no-cache`: браузер качал их заново,
    // Chromium решал без них, и в консоли /en/ вставало «ViewTransition
    // opt-in disabled» — то раз на несколько прогонов, то чаще. Кэш стилей
    // сервера проверки — тот же, что у Pages.
    const sheet = await page.eval(`return document.querySelector('link[rel="stylesheet"][href^="/kvartik-site-"]')
      ?.getAttribute("href") ?? null;`);
    const sheetRule = fs.readFileSync(path.join(DIST, "_headers"), "utf8")
      .match(/^\/kvartik-site-\*\r?\n\s+Cache-Control: (.+?)\s*$/m)?.[1];
    const sheetCache = typeof sheet === "string" ? (await fetch(`${ORIGIN}${sheet}`)).headers.get("cache-control") : null;
    checks.check("лендинг: стили — с кэшем своего правила _headers, как на сайте", !!sheetRule && sheetCache === sheetRule,
      `сервер: ${sheetCache}, _headers: ${sheetRule}`);
    await page.eval(`document.querySelector('.langs a[hreflang="en"]').click(); return true;`);
    await page.waitFor(`return location.pathname === "/en/" && document.querySelector('a.button[href="/app/?lang=en"]')
      && ${SCRIPTED} ? true : null;`);
    await page.eval(`document.querySelector('a.button[href="/app/?lang=en"]').click(); return true;`);
    checks.check("программа: язык, выбранный на лендинге, сильнее выбранного в ней раньше", await page.waitFor(`
      return location.pathname === "/app/" && document.querySelector(".app") && document.documentElement.lang === "en"
        && localStorage.getItem("kvartik.lang") === "en" && localStorage.getItem("kvartik.site_lang") === null ? true : null;`));
    await page.go(`${ORIGIN}/`);
    await page.waitFor(`return document.querySelector('a.button[href="/app/?lang=hy"]') && ${SCRIPTED} ? true : null;`);
    await page.eval(`document.querySelector('a.button[href="/app/?lang=hy"]').click(); return true;`);
    const opened = await page.waitFor(`return location.pathname === "/app/" && document.querySelector(".app")
      ? document.documentElement.lang : null;`);
    checks.check("программа: язык страницы лендинга без переключателя выбранного в ней не меняет", opened === "en",
      `окно на ${opened}`);
    await page.go(`${ORIGIN}/#/documents`);
    checks.check("лендинг: старый адрес программы /#/… — в /app/ на тот же экран",
      await page.waitFor(`return location.pathname === "/app/" && location.hash === "#/documents" ? true : null;`));
    // Отказы `/api/order` — сетью и ждём: у сервера проверки без базы
    // и шлюза функция заказов не принимает, а отказ 429 и неизвестный заказ
    // (404) шаг «Купить» подменяет сам (задача 90, сессия 3); Chrome пишет
    // каждый 4xx `fetch` в консоль.
    const errors = [...new Set(page.errors)]
      .filter((e) => !/^network: .*\(http:\/\/127\.0\.0\.1:\d+\/api\/order(\/[0-9a-f]{32})?\)$/.test(e));
    checks.check("лендинг: без ошибок в консоли", errors.length === 0, [...errors.slice(0, 8), ...before].join(" | "));
  } finally {
    await page.close();
  }
}

/// Несколько ИП (задача 38): «Добавить ИП» на экране «ИП в программе»
/// заводит второго и открывает его перезагрузкой страницы — вкладка помнит
/// его базу, а над экранами его имя; «Открыть» у первого возвращает к нему.
/// Экран — из части книги, и переход — настоящая перезагрузка, которой
/// браузерные тесты не делают. В своём контексте браузера: метка конторы
/// и вторая база не должны попасть в следующие шаги.
async function office(browser) {
  const page = await browser.page({ context: true });
  try {
    await page.emulate(360);
    await page.go(`${ORIGIN}/app/`);
    await page.setLang(opt.lang);
    checks.check("ИП: рабочий экран", await page.waitFor(WORKING));
    await go(page, "#/office");
    checks.check("ИП: «Добавить ИП» нажата", await page.waitFor(`const b = ${BUTTON("#office", s("OfficeAdd"))};
      if (!b) return null; b.click(); return true;`));
    checks.check("ИП: открыт новый — вкладка помнит его базу, над экраном его имя", await page.waitFor(`
      const bar = document.querySelector(".office-bar");
      return (sessionStorage.getItem("kvartik.base") ?? "").startsWith("kvartik-ip-") && bar
        && bar.getClientRects().length > 0 && bar.innerText.includes(${JSON.stringify(s("OfficeNameless"))}) ? true : null;`, 30000));
    // Перезагрузка оставила экран списка — новый ИП пустой, с первыми шагами
    // на главном.
    await go(page, "#/");
    checks.check("ИП: новый — пустой, с первыми шагами", await page.waitFor(VISIBLE("#home .first-steps"), 30000));
    await go(page, "#/office");
    checks.check("ИП: «Открыть» у первого нажата", await page.waitFor(`const b = ${BUTTON("#office", s("OfficeOpen"))};
      if (!b) return null; b.click(); return true;`));
    checks.check("ИП: открыт первый — вкладка помнит его базу", await page.waitFor(`
      return sessionStorage.getItem("kvartik.base") === "kvartik" && document.querySelector(".office-bar") ? true : null;`, 30000));
    checks.check("ИП: без плашки сбоя", await page.eval(NO_PANIC));
    const errors = [...new Set(page.errors)];
    checks.check("ИП: без ошибок в консоли", errors.length === 0, errors.slice(0, 8).join(" | "));
  } finally {
    await page.close();
  }
}

/// Начать переход экрана на `hash` и заморозить его на `at` мс: снимки
/// и въезд экрана стоят, а переходы цвета под мышью доведены до конца — их
/// ведёт мышь машины, а не переход. Тело функции `page.eval`; отпускает
/// `THAW`.
const freeze = (hash, at = 150) => `
  location.hash = ${JSON.stringify(hash)};
  const moving = () => document.getAnimations().some((a) => String(a.effect?.pseudoElement ?? "").startsWith("::view-transition"));
  for (let i = 0; i < 300 && !moving(); i++) await new Promise((r) => requestAnimationFrame(r));
  if (!moving()) return { error: "перехода нет" };
  const running = document.getAnimations().filter((a) => a.playState === "running" && a.timeline === document.timeline);
  for (const a of running) if (a instanceof CSSTransition) a.finish(); else { a.pause(); a.currentTime = ${at}; }
  window.__frozen = running;
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));`;
const THAW = `for (const a of window.__frozen ?? []) a.finish(); window.__frozen = null; return true;`;

/// Верхняя строка телефона посреди замороженного перехода (`freeze`, задача
/// 168; до неё — вкладки внизу): ложится ли на неё что-нибудь из перехода —
/// снимок прежнего экрана, заголовка карточки — и тот же ли пункт меню
/// открыт, что после. Кадр сравнивается побайтно с тем же кадром, где слой
/// перехода (`::view-transition`) прозрачен: разница — только то, что кладёт
/// сам переход. Не с кадром после перехода: без видеокарты, как в CI, Chrome
/// растрирует то же меню в другом состоянии страницы чуть иначе. При закрытой
/// карточке кадры разошлись в CI (Chrome 156), хотя на меню не лежало ничего,
/// а у Chrome 157 с `--disable-gpu` — на 33 точки сглаживания края значка
/// (2026-11-08); кадры одного состояния совпадают. Пункт — по разметке.
/// Отпускает переход (`THAW`).
async function overMenu(page, clip) {
  const shot = async () => (await page.send("Page.captureScreenshot", { format: "png", clip })).data;
  const TAB = `return document.querySelector('.app > .nav a[aria-current="page"]')?.getAttribute("href") ?? "";`;
  const during = await shot();
  const tab = await page.eval(TAB);
  await page.eval(`const sheet = new CSSStyleSheet();
    sheet.replaceSync("::view-transition { opacity: 0 !important; }");
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    window.__bare = sheet;
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    return true;`);
  const bare = await shot();
  await page.eval(`document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== window.__bare);
    window.__bare = null; ${THAW}`);
  await sleep(300);
  const after = await page.eval(TAB);
  return {
    ok: during === bare && tab === after,
    detail: `${during === bare ? "" : "на меню лежит переход; "}вкладка ${tab}, после — ${after}`,
  };
}

/// Движение (задача 86), на компьютере — ширина 1280, мышь. Переход экрана
/// снимает только прежний экран: новый живой, и нажатие посреди перехода
/// попадает в него, а не в снимок страницы (`elementFromPoint`, как
/// браузер ищет цель нажатия), а подсветка открытой вкладки едет к новой
/// сдвигом, не снимком. Под мышью кнопка получает точку входа,
/// а кружок у курсора встаёт над ней — виден он, только если у системы есть
/// мышь. На телефоне меню вкладок — внизу, поверх экрана, и посреди перехода
/// на него не ложится ничего, а открыта та же вкладка, что после него. У
/// того, кто выключил анимацию в системе, — ни перехода, ни одной анимации,
/// ни кружка. У лендинга — переход между страницами языков в стилях
/// и кружок под мышью.
/// В своём контексте браузера: эмуляция медиа не должна попасть в
/// следующие шаги.
async function motion(browser) {
  const page = await browser.page({ context: true });
  const media = (motion) => page.send("Emulation.setEmulatedMedia", {
    features: [{ name: "prefers-color-scheme", value: "light" }, { name: "prefers-reduced-motion", value: motion }],
  });
  const mouse = (x, y) => page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  const TRANSITION = `return document.getAnimations().some((a) =>
    String(a.effect?.pseudoElement ?? "").startsWith("::view-transition")) ? true : null;`;
  // Середина видимой кнопки раздела, и мышь — туда.
  const hover = async (scope) => {
    const at = await page.eval(`const b = [...document.querySelectorAll(${JSON.stringify(`${scope} :is(button, .button)`)})]
      .find((b) => b.getClientRects().length > 0 && !b.disabled);
    if (!b) return null; b.scrollIntoView({ block: "center" }); const r = b.getBoundingClientRect();
    b.dataset.hovered = ""; return { x: r.x + r.width / 2, y: r.y + r.height / 2 };`);
    if (at) {
      await mouse(at.x - 40, at.y);
      await mouse(at.x, at.y);
      await sleep(100);
    }
    return at;
  };
  try {
    await page.emulate(1280);
    await media("no-preference");
    await page.go(`${ORIGIN}/app/`);
    await page.setLang(opt.lang);
    checks.check("движение: рабочий экран", await page.waitFor(WORKING));
    // Кружок у курсора — только когда его включили в настройках (задача 88):
    // по умолчанию у страницы нет метки `data-cursor`, и стили его не рисуют
    // и с мышью. Дальше он включён — запись устройства, как её пишет
    // переключатель, — и у лендинга тоже.
    checks.check("движение: кружка у курсора нет, пока его не включили", await page.eval(`
      return !document.documentElement.hasAttribute("data-cursor")
        && getComputedStyle(document.querySelector(".cursor")).display === "none" ? true : null;`));
    await page.eval(`localStorage.setItem("kvartik.cursor", "1"); return true;`);
    await page.reload();
    checks.check("движение: рабочий экран с кружком у курсора", (await page.waitFor(WORKING))
      && (await page.waitFor(`return document.documentElement.hasAttribute("data-cursor") ? true : null;`)));
    await page.eval(`location.hash = "#/clients"; return true;`);
    checks.check("движение: экран сменился переходом", await page.waitFor(TRANSITION, 3000));
    checks.check("движение: посреди перехода нажатие — новому экрану, а не снимку", await page.eval(`
      const h = document.querySelector("#clients h1"); if (!h || !h.getClientRects().length) return null;
      const r = h.getBoundingClientRect();
      return document.getElementById("clients").contains(document.elementFromPoint(r.x + 8, r.y + r.height / 2)) || null;`));
    await sleep(700);
    checks.check("движение: под мышью у кнопки — точка входа", Boolean(await hover("#clients")) && await page.waitFor(`
      const b = document.querySelector("[data-hovered]");
      return b && b.style.getPropertyValue("--pointer-x") !== "" ? true : null;`, 3000));
    // Виден ли кружок, решает мышь системы (`hover: hover` и `pointer:
    // fine`), а не события: у headless Chrome на Linux в CI мыши нет —
    // и кружка нет, как у телефона. Эмулировать эти признаки протокол
    // DevTools не умеет (`Emulation.setEmulatedMedia`, Chrome 157,
    // 2026-11-06), поэтому проверяется то, что верно для этой машины.
    const pointing = await page.eval(`return matchMedia("(hover: hover) and (pointer: fine)").matches;`);
    // Тень «перелистывания» подписи — только под мышью и до возвращения
    // подписи (0.0.177): в покое у подписи в три строки она вставала внутри
    // кнопки второй надписью. Стили наведения — только с мышью системы.
    const shadow = `const l = document.querySelector("[data-hovered] .label");
      if (!l) return null; const s = getComputedStyle(l).textShadow;
      return s === "none" || s.startsWith("rgba(0, 0, 0, 0)") ? "нет" : "есть";`;
    checks.check(`движение: тень подписи под мышью ${pointing ? "есть" : "нет: мыши нет"}`,
      await page.waitFor(`const v = (() => { ${shadow} })(); return v === ${JSON.stringify(pointing ? "есть" : "нет")} ? true : null;`, 3000));
    await mouse(2, 2);
    await sleep(900);
    const rest = await page.eval(`return (() => { ${shadow} })();`);
    checks.check("движение: в покое у подписи тени нет", rest === "нет", JSON.stringify(rest));
    await hover("#clients");
    checks.check(`движение: кружок у курсора — над кнопкой, ${pointing ? "виден: мышь есть" : "не виден: мыши нет"}`,
      await page.waitFor(`const c = document.querySelector(".cursor");
      return c && c.dataset.over === "press" && getComputedStyle(c).display === ${JSON.stringify(pointing ? "block" : "none")}
        ? true : null;`, 3000));

    // Боковое меню переход не снимает — только прежний экран (и документ):
    // снятый пункт переезжал бы вместе с подписью, а снятое меню не
    // нажималось бы (как было с вкладками, 2026-11-08). Открытый пункт
    // меняет заливку на месте (задача 168). Смотреть — в первых кадрах
    // перехода.
    const pill = await page.eval(`location.hash = "#/ledger";
      const moving = () => document.getAnimations().some((a) => String(a.effect?.pseudoElement ?? "").startsWith("::view-transition"));
      for (let i = 0; i < 300 && !moving(); i++) await new Promise((r) => requestAnimationFrame(r));
      const all = document.getAnimations();
      return {
        moving: moving(),
        current: document.querySelector('.app > .nav a[aria-current="page"]')?.getAttribute("href") ?? "",
        snapped: [...new Set(all.map((a) => String(a.effect?.pseudoElement ?? ""))
          .filter((p) => p.startsWith("::view-transition") && !/\\((screen|doc)\\)$/.test(p)))],
      };`);
    checks.check("движение: меню переход не снимает, открытый пункт — новый экран",
      pill?.moving && pill.current === "#/ledger" && pill.snapped?.length === 0, JSON.stringify(pill));
    await sleep(700);

    // Телефон (найдено на телефоне 2026-11-07, с вкладками внизу): посреди
    // перехода на верхнюю строку не ложится ничего (`overMenu`), и ☰ с «+»
    // нажимаются. Снимок прежнего экрана браузер рисует над страницей, а
    // экран прокручен: необрезанный, он лёг бы на строку тем, что ушло под
    // неё (задача 168). «Новый счёт» у счетов закреплён у окна, а экран
    // въезжает сдвигом: пока экран не встал, кнопки нет, а не стоит она не
    // на месте. Экран счетов — сначала показать: он частью wasm.
    await mouse(5, 5);
    await page.emulate(360);
    await media("no-preference");
    await page.eval(`location.hash = "#/documents"; return true;`);
    await page.waitFor(`return document.querySelector("#documents .fab") ? true : null;`);
    // Прокручивается экран настроек: он длиннее окна телефона и в пустой
    // базе, а книга с этапа 3 задачи 168 — нет (выгрузка ушла в меню).
    await page.eval(`location.hash = "#/settings"; return true;`);
    await page.waitFor(VISIBLE("#settings .color-pick"));
    await sleep(900);
    const scrolled = await page.eval(`scrollTo(0, 240); await new Promise((r) => requestAnimationFrame(r)); return scrollY;`);
    const middle = await page.eval(`${freeze("#/clients")}
      const bar = document.querySelector(".app > .topbar").getBoundingClientRect();
      return {
        missed: [...document.querySelectorAll(".app > .topbar button")].filter((b) => {
          const r = b.getBoundingClientRect();
          return !b.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
        }).map((b) => b.className),
        clip: { x: 0, y: 0, width: Math.floor(bar.width), height: Math.floor(bar.bottom) - 2, scale: 1 },
      };`);
    if (!middle?.clip) {
      checks.check("движение, телефон: экран сменился переходом", false, middle?.error ?? "");
    } else {
      const menu = await overMenu(page, middle.clip);
      checks.check(`движение, телефон: посреди перехода с прокрученного экрана (${scrolled}) на верхней строке ничего не лежит`,
        menu.ok && scrolled > 0, menu.detail);
      checks.check("движение, телефон: посреди перехода ☰ и «+» нажимаются", middle.missed.length === 0,
        middle.missed.join(", "));
    }
    const FAB = `const b = document.querySelector("#documents .fab"); const r = b.getBoundingClientRect();
      return { shown: getComputedStyle(b).visibility !== "hidden", at: Math.round(r.left) + "," + Math.round(r.top) };`;
    const entering = await page.eval(`${freeze("#/documents")} ${FAB}`);
    await page.eval(THAW);
    await sleep(1300);
    const settled = await page.eval(FAB);
    checks.check("движение, телефон: «Новый счёт», пока экран въезжает, — не на чужом месте",
      Boolean(entering?.at) && (!entering.shown || entering.at === settled?.at),
      `посреди ${entering?.at ?? entering?.error}, потом ${settled?.at}`);
    await page.emulate(1280);

    await media("reduce");
    await mouse(5, 5);
    await sleep(700);
    await page.eval(`location.hash = "#/"; return true;`);
    await sleep(150);
    checks.check("без движения: экран сменился без перехода",
      (await page.waitFor(VISIBLE("#home"), 3000)) && !(await page.eval(TRANSITION)));
    await hover("#home");
    checks.check("без движения: ни одной анимации и кружка нет", await page.eval(`
      return document.getAnimations().length === 0
        && getComputedStyle(document.querySelector(".cursor")).display === "none" ? true : null;`),
      await page.eval(`return document.getAnimations().map((a) => a.animationName ?? a.transitionProperty ?? a.constructor.name).join(", ");`));

    await media("no-preference");
    await page.go(`${ORIGIN}/ru/`);
    checks.check("движение: у лендинга — переход между страницами", await page.waitFor(`
      const rules = (list) => [...list].some((r) => r.constructor.name === "CSSViewTransitionRule"
        || (r.cssRules && rules(r.cssRules)));
      return [...document.styleSheets].some((sheet) => rules(sheet.cssRules)) ? true : null;`));
    await hover(".hero");
    checks.check("движение: у лендинга кружок — над кнопкой", await page.waitFor(`const c = document.querySelector(".cursor");
      const b = document.querySelector("[data-hovered]");
      return c?.dataset.over === "press" && b?.style.getPropertyValue("--pointer-x") !== "" ? true : null;`, 3000));
    // Выключили в программе — у лендинга кружка нет.
    await page.eval(`localStorage.removeItem("kvartik.cursor"); return true;`);
    await page.reload();
    checks.check("движение: у лендинга кружка нет, пока его не включили в программе", await page.waitFor(`
      return document.querySelector(".hero") && !document.querySelector(".cursor") ? true : null;`));
    checks.check("движение: без плашки сбоя", await page.eval(NO_PANIC));
    const errors = [...new Set(page.errors)];
    checks.check("движение: без ошибок в консоли", errors.length === 0, errors.slice(0, 8).join(" | "));
  } finally {
    await page.close();
  }
}

/// Курс ЦБ (задача 43): программа берёт файл курсов со своего сайта
/// и помнит его на устройстве, а форма дохода в долларах с днём услуги
/// в понедельник 16 ноября 2026 года подсказывает курс, опубликованный
/// в пятницу 13-го, — 360,54 ֏ из образца выкладки; «Подставить» пишет его
/// в поле. Браузерные тесты кладут курсы сами и запроса к сайту не видят.
/// С service worker и без него (задача 170: курсы не ждут его) — не больше
/// одного запроса на открытие, а возвращение к окну в тот же час нового не
/// шлёт. Без него — ровно один на этой странице: на первой, с экраном
/// первого запуска, курсы ждали его закрытия, а с service worker они могли
/// прийти ещё до выбора языка, на прежней странице.
async function rates(page, when) {
  await go(page, "#/ledger");
  await page.waitFor(`return ${BUTTON("#ledger", s("LedgerAddIncome"))} ? true : null;`);
  await press(page, "#ledger", s("LedgerAddIncome"));
  await page.waitFor(TEXT_IN("#ledger", s("OpNewIncome")));
  const set = await page.eval(`
    const label = (text) => [...document.querySelectorAll("#ledger label")]
      .find((l) => l.firstChild?.textContent?.trim() === text && l.getClientRects().length > 0);
    const currency = label(${JSON.stringify(s("DocCurrency"))})?.querySelector("select");
    const day = label(${JSON.stringify(s("DocServiceDate"))})?.querySelector("input");
    if (!currency || !day) return null;
    currency.value = "USD"; currency.dispatchEvent(new Event("change", { bubbles: true }));
    day.value = "2026-11-16"; day.dispatchEvent(new Event("input", { bubbles: true }));
    return true;`);
  checks.check(`${when}: курс ЦБ — форма дохода в долларах`, set === true);
  const [date, rate] = opt.lang === "en" ? ["Nov 13, 2026", "360.54"] : ["13.11.2026", "360,54"];
  checks.check(`${when}: курс ЦБ — подсказка — курс, опубликованный 13 ноября, с сайта`,
    await page.waitFor(`const text = document.querySelector("#ledger")?.innerText ?? "";
      return text.includes(${JSON.stringify(date)}) && text.includes(${JSON.stringify(rate)}) ? true : null;`));
  await press(page, "#ledger", s("CbaRateUse"));
  checks.check(`${when}: курс ЦБ — «Подставить» пишет курс в поле`,
    await page.waitFor(`return [...document.querySelectorAll("#ledger label input")]
      .some((input) => input.value === ${JSON.stringify(rate)}) ? true : null;`));
  checks.check(`${when}: курс ЦБ — файл курсов запомнен на устройстве`,
    (await page.eval(`return localStorage.getItem("kvartik.rates");`)) === RATES_FILE);
  const asked = `return performance.getEntriesByType("resource").filter((e) => e.name.endsWith("/app/rates.json")).length;`;
  const once = await page.eval(asked);
  checks.check(`${when}: курс ЦБ — не больше одного запроса на открытие`,
    when === "с сетью" ? once <= 1 : once === 1, once);
  // Вернулись к окну в тот же час — нового запроса нет. Ждать здесь нечего,
  // кроме его отсутствия, поэтому — пауза, а не ожидание состояния.
  await page.eval(`document.dispatchEvent(new Event("visibilitychange")); return true;`);
  await sleep(1500);
  checks.check(`${when}: курс ЦБ — возвращение к окну в тот же час не спрашивает снова`,
    (await page.eval(asked)) === once, await page.eval(asked));
  await press(page, "#ledger", s("Cancel"));
  checks.check("курс ЦБ: форма закрылась", await page.waitFor(HIDDEN("#ledger form.operation")));
}

/// Курс ЦБ, пока service worker ставится и так и не встал (замечание
/// человека 2026-12-15: встроенный браузер, курс пришёл только после
/// перезагрузки). Регистрация не кончается ничем — ни «правит страницей»,
/// ни «не встанет»: курсы приходят с экраном книги или счетов, чьи части
/// и так идут с сайта, — без перезагрузки. Экран первого запуска закрыт
/// кнопкой на той же странице, а не перезагрузкой, как у шага «без service
/// worker», и база пустая: человек из ролика заводит ИП с нуля.
async function ratesWhileInstalling(browser) {
  const page = await browser.page({ context: true });
  await page.send("Page.addScriptToEvaluateOnNewDocument", {
    source: "ServiceWorkerContainer.prototype.register = function () { return new Promise(() => {}); };",
  });
  await page.emulate(360);
  try {
    await page.go(`${ORIGIN}/app/`);
    checks.check("service worker не встал: экран первого запуска", await page.waitFor(VISIBLE(".welcome")));
    await page.eval(`document.querySelector('label.lang-option[lang="${opt.lang}"] input')?.click(); return true;`);
    await page.waitFor(`return [...document.querySelectorAll(".welcome button")].some((b) =>
      b.textContent.trim() === ${JSON.stringify(s("WelcomeContinue"))} && b.getClientRects().length > 0) ? true : null;`);
    await page.click(s("WelcomeContinue"));
    checks.check("service worker не встал: экран первого запуска закрыт кнопкой",
      await page.waitFor(`return document.querySelector(".welcome") ? null : true;`));
    await rates(page, "service worker не встал");
    checks.check("service worker не встал: без плашки сбоя", await page.eval(NO_PANIC));
  } finally {
    await page.close();
  }
}

/// Восстановить последний образец копии: в нём есть выпущенные документы.
/// Пароль образца станет паролем копий устройства.
async function restore(page) {
  const sample = samples().at(-1);
  await go(page, "#/backup");
  checks.check("копия: экран копии нарисован", await page.waitFor(`return document.querySelector(${JSON.stringify(BACKUP_FILE)}) ? true : null;`));
  await page.setFiles(BACKUP_FILE, [sample.file]);
  const submit = `[...document.querySelectorAll("form.backup button[type=submit]")].find((b) =>
    b.textContent.trim() === ${JSON.stringify(s("BackupRestore"))} && b.getClientRects().length > 0)`;
  checks.check("копия: образец открыт, спрошен пароль", await page.waitFor(`return ${submit} ? true : null;`));
  await page.eval(`const b = ${submit}; const input = b.form.querySelector("input[type=password]");
    input.value = ${JSON.stringify(sample.password)}; input.dispatchEvent(new Event("input", { bubbles: true }));
    b.click(); return true;`);
  const done = s("BackupRestored").split("{}")[0];
  checks.check(`копия: образец ${path.basename(path.dirname(sample.file))} восстановлен`,
    await page.waitFor(`return [...document.querySelectorAll("p[role=status]")].some((p) =>
      p.textContent.startsWith(${JSON.stringify(done)})) ? true : null;`, 60000));
  return sample;
}

/// «Поделиться → Kvartik» на Android (задача 124, часть D): поделённое
/// приходит запросом POST на адрес цели манифеста, и принимает его service
/// worker — кладёт в свой кэш и отвечает переходом 303 на экран с меткой.
/// Поделиться headless-браузер не умеет, поэтому запрос — свой, тем же телом,
/// что шлёт Android (multipart), и с ответом без перехода (`manual`).
async function shareTarget(page) {
  const manifest = await page.eval(`return fetch("manifest.webmanifest").then((r) => r.json()).then((m) => m.share_target);`);
  checks.check("поделиться: цель в манифесте — POST multipart на свой адрес, файлы — только .json",
    manifest?.action === "share" && manifest?.method === "POST" && manifest?.enctype === "multipart/form-data"
      && JSON.stringify(manifest?.params?.files?.[0]?.accept) === JSON.stringify([".json", "application/json"]),
    JSON.stringify(manifest));
  // Части копии делятся разом (с 0.0.199): обе — по номерам, а не только первая.
  const file = await page.eval(`const form = new FormData();
    form.append("backup", new File(["{\\"проба\\":1}"], "kvartik-проба-1of2.json", { type: "application/json" }));
    form.append("backup", new File(["{\\"проба\\":2}"], "kvartik-проба-2of2.json", { type: "application/json" }));
    const answer = await fetch("share", { method: "POST", body: form, redirect: "manual" });
    const read = async (key) => {
      const hit = await caches.match(key, { cacheName: "kvartik.share" });
      return hit ? await hit.text() : null;
    };
    return { type: answer.type, bodies: [await read("shared-file-1"), await read("shared-file-2")],
      names: [await read("shared-name-1"), await read("shared-name-2")] };`);
  checks.check("поделиться: обе части копии легли в кэш поделённого, ответ — переход",
    file?.type === "opaqueredirect" && JSON.stringify(file?.bodies) === JSON.stringify(['{"проба":1}', '{"проба":2}'])
      && JSON.stringify(file?.names) === JSON.stringify(["kvartik-проба-1of2.json", "kvartik-проба-2of2.json"]), JSON.stringify(file));
  // Кэш не стёрт: незабранные части прошлого раза service worker убирает сам.
  const text = await page.eval(`const form = new FormData();
    form.append("text", "Kvartik — мой код: KVARTIKпроба");
    const answer = await fetch("share", { method: "POST", body: form, redirect: "manual" });
    const body = await caches.match("shared-text", { cacheName: "kvartik.share" });
    const file = await caches.match("shared-file-1", { cacheName: "kvartik.share" });
    return { type: answer.type, body: body ? await body.text() : null, file: !!file };`);
  checks.check("поделиться: текст кода лёг в кэш поделённого, прежние части убраны, ответ — переход",
    text?.type === "opaqueredirect" && text?.body === "Kvartik — мой код: KVARTIKпроба" && text?.file === false, JSON.stringify(text));
  await page.eval(`await caches.delete("kvartik.share"); return true;`);
}

/// Новая копия: пароль — во все видимые поля формы копии (новый пароль
/// с повтором или пароль устройства).
async function backup(page, password) {
  await go(page, "#/backup");
  await page.waitFor(`return ${BUTTON("#backup", s("BackupMake"))} ? true : null;`);
  const made = await page.eval(`const form = ${BUTTON("#backup", s("BackupMake"))}?.form;
    if (!form) return { error: "нет формы копии" };
    for (const input of form.querySelectorAll("input[type=password]")) {
      input.value = ${JSON.stringify(password)}; input.dispatchEvent(new Event("input", { bubbles: true }));
    }
    form.requestSubmit(); return true;`);
  checks.check("копия: форма отправлена", made === true, made?.error);
  checks.check("копия: файл готов", await page.waitFor(VISIBLE(`a[download$=".json"]`), 30000));
}

const NO_DIALOG = `return document.querySelector("[role=dialog]") ? null : true;`;

/// Вписать текст в поле, как человек: со своим событием `input`.
const TYPE = (selector, text) => `const input = document.querySelector(${JSON.stringify(selector)});
  if (!input) return null;
  input.value = ${JSON.stringify(text)}; input.dispatchEvent(new Event("input", { bubbles: true })); return true;`;

/// Что держит новую версию, кроме форм: начатый ввод вне формы.
const FIELDS = [
  { name: "ключ лицензии", hash: "#/license", field: "#license textarea" },
  { name: "пароль копии", hash: "#/backup", field: "#backup form.backup input[type=password]" },
];

/// Всё, что держит новую версию, — одним списком: начать и закончить.
const HOLDS = [
  ...FORMS.map((f) => ({
    name: `форма экрана «${f.name}»`,
    start: async (page) => {
      await go(page, f.hash);
      await page.waitFor(`return ${BUTTON(f.scope, s(f.open))} ? true : null;`);
      await press(page, f.scope, s(f.open));
      return page.waitFor(f.shown);
    },
    finish: async (page) => {
      await go(page, f.hash);
      await press(page, f.scope, s(f.close));
      return page.waitFor(f.gone);
    },
  })),
  ...FIELDS.map((f) => ({
    name: f.name,
    start: async (page) => {
      await go(page, f.hash);
      return page.waitFor(TYPE(f.field, "начато"));
    },
    finish: async (page) => {
      await go(page, f.hash);
      return page.waitFor(TYPE(f.field, ""));
    },
  })),
  // Готовый файл копии: держит, пока открыт её экран.
  {
    name: "файл копии на её экране",
    start: async (page, password) => {
      await backup(page, password);
      return true;
    },
    finish: async (page) => {
      await go(page, "#/");
      return true;
    },
  },
];

/// Версия, о которой человек знает, — на устройстве. Копия сборки — тот же
/// wasm с теми же числами (`newVersion`), поэтому после её включения окно
/// «Что нового» встанет, только если устройство помнит версию старше.
const SEEN = (version) => `localStorage.setItem("kvartik.seen_version", ${JSON.stringify(version)}); return true;`;

/// Заработала сборка `next`: прежний кэш удалён, стоит окно «Что нового»
/// с заметкой работающей версии, а не той, что в заметках копии сверху.
/// Программа под окном неактивна, «Понятно» его закрывает, и перезагрузка его
/// больше не показывает. Включение здесь доказывает кэш, а не метка на
/// странице: при заходе на страницу она могла бы встать уже на новую сборку.
/// Ждётся именно кэш новой сборки: до того, как браузер нашёл её, единственный
/// кэш — прежний. Кэш копии своих цветов (`kvartik.look`, задача 89) — не
/// сборки, и новая версия его не трогает.
async function switched(page, next, running, when) {
  const name = `kvartik-${next.build}`;
  const cache = await page.waitFor(`const n = (await caches.keys()).filter((c) => c.startsWith("kvartik-"));
    return n.length === 1 && n[0] === ${JSON.stringify(name)} ? n[0] : null;`, 30000);
  checks.check(`новая версия: ${when} — новая сборка, прежний кэш удалён`, cache === name, cache);
  const dialog = await page.waitFor(`const d = document.querySelector("[role=dialog]");
    return d && d.innerText.includes(${JSON.stringify(s("UpdateWhatsNew"))}) ? d.innerText : null;`, 10000);
  checks.check(`новая версия: ${when} — окно «Что нового» с заметкой ${running}`,
    dialog?.includes(running) && !dialog.includes(next.version), dialog);
  checks.check("новая версия: программа под окном неактивна",
    await page.eval(`return document.querySelector(".app").inert ? true : null;`));
  checks.check("новая версия: «Понятно» в окне", await press(page, "[role=dialog]", s("UpdateGotIt")));
  checks.check("новая версия: «Понятно» закрыло окно, программа работает",
    (await page.waitFor(NO_DIALOG)) && (await page.waitFor(WORKING))
      && (await page.eval(`return document.querySelector(".app").inert ? null : true;`)));
  await page.fresh(`${ORIGIN}/app/#/`);
  await page.waitFor(WORKING);
  await sleep(300);
  checks.check("новая версия: после перезагрузки окна больше нет", await page.eval(NO_DIALOG));
}

/// Новая версия — на той же странице: сервер отдаёт копию сборки новой
/// версией (`newVersion`), а проверку новой версии окно делает и само, при
/// возвращении к нему (`platform/pwa.rs`) — здесь её зовёт проверка, пока
/// что-то начато. Новую версию держит каждая форма и поле сами: они
/// открываются по очереди, и следующее — раньше, чем закончено прежнее, — так
/// в каждый миг начато одно, и страница стоит. То, что версию не держит, —
/// перезагрузка, а метка `__old` на странице её выдаёт. Потом — заход на
/// страницу: браузер находит новую версию сам, и она включается без форм.
/// И последнее: версию, которую на устройстве уже пробовали включить, окно
/// второй раз не включает — иначе сборка, которая не заработала, перезагружала
/// бы страницу без конца, и открыть программу было бы нельзя.
async function update(page, password) {
  const running = JSON.parse(fs.readFileSync(path.join(DIST, "app/notes.json"), "utf8")).notes[0].version;
  const next = newVersion(DIST, path.join(WORK, "v2"));
  const later = newVersion(next.dir, path.join(WORK, "v3"));
  const marked = newVersion(later.dir, path.join(WORK, "v3m"));
  const refused = newVersion(marked.dir, path.join(WORK, "v4"));
  let srv = own(next.dir, PORT, SERVED);
  const NOTICE = TEXT_IN("main", s("UpdateAfterForm"));
  try {
    page.errors.length = 0;
    await page.eval(SEEN("0.0.1"));
    await page.eval(`window.__old = 1; return true;`);
    let open = null;
    for (const hold of HOLDS) {
      checks.check(`новая версия: начато — ${hold.name}`, await hold.start(page, password));
      if (open) {
        checks.check(`новая версия: закончено — ${open.name}`, await open.finish(page));
      } else {
        await page.eval(`navigator.serviceWorker.getRegistration().then((r) => r.update()); return true;`);
      }
      const waiting = await page.waitFor(NOTICE, open ? 5000 : 30000);
      await sleep(300);
      checks.check(`новая версия: начато одно — ${hold.name}; над экраном слова, страница стоит`,
        waiting && (await page.eval(`return window.__old === 1 ? true : null;`)) && (await page.eval(NO_DIALOG)));
      open = hold;
    }
    await open.finish(page);
    checks.check("новая версия: всё закрыли — страница перезагрузилась сама",
      await page.waitFor(`return window.__old === undefined && document.readyState === "complete" ? true : null;`, 30000));
    await switched(page, next, running, "всё закрыли");

    // Заход на страницу: новую версию находит сам браузер, форм нет.
    // Страница открывается прежней сборкой — её отдаёт прежний service
    // worker, — а новую окно включает уже после захода и перезагружает
    // страницу (`location.reload()`, `platform/pwa.rs`). Прежний кэш новый
    // удаляет при активации, раньше перезагрузки: ждать надо перезагрузки,
    // а не нового кэша, иначе «Понятно» нажимается в окне страницы, которая
    // уже уходит (CI, 2026-11-09: окно встало снова через 0,2 с).
    await srv.stop();
    srv = own(later.dir, PORT, SERVED);
    await page.eval(SEEN("0.0.1"));
    await page.fresh(`${ORIGIN}/app/#/`);
    checks.check("новая версия: зашли на страницу — страница перезагрузилась сама",
      await page.waitFor(`return performance.getEntriesByType("navigation")[0]?.type === "reload"
        && document.readyState === "complete" ? true : null;`, 30000));
    await switched(page, later, running, "зашли на страницу");

    // Метка поделённого в адресе (ревью 0.0.199): окно его ещё не забрало,
    // и версия ждёт, хотя форм нет, — перезагрузка оставила бы поделённые
    // файлы в памяти ушедшей страницы. Метка — на главном экране: забирают её
    // только экраны копии и «Другого устройства». Метку сняли — та же версия
    // включается, как только окно решает снова: здесь — закрыли форму. Заход
    // на страницу для этого не годится: ждущую версию браузер тогда включает
    // сам, до окна.
    await srv.stop();
    srv = own(marked.dir, PORT, SERVED);
    await page.eval(`history.replaceState(null, "", "?share=text#/"); window.__old = 1; return true;`);
    await page.eval(`navigator.serviceWorker.getRegistration().then((r) => r.update()); return true;`);
    const held = await page.waitFor(`const r = await navigator.serviceWorker.getRegistration();
      return r.waiting ? true : null;`, 30000);
    await sleep(1500);
    checks.check("новая версия: поделённое не забрано — ждёт, страница не перезагрузилась",
      held && (await page.eval(`return window.__old === 1 && location.search === "?share=text" ? true : null;`)));
    await page.eval(`history.replaceState(null, "", location.pathname + location.hash); return true;`);
    await page.eval(SEEN("0.0.1"));
    const hold = HOLDS[0];
    checks.check(`новая версия: метки нет — начато ${hold.name}`, await hold.start(page, password));
    await hold.finish(page);
    checks.check("новая версия: метки нет — закрыли, страница перезагрузилась сама",
      await page.waitFor(`return window.__old === undefined && document.readyState === "complete" ? true : null;`, 30000));
    await switched(page, marked, running, "метки нет");

    // Попытка включить эту версию уже была: она ждёт, а страница стоит.
    await srv.stop();
    srv = own(refused.dir, PORT, SERVED);
    await page.eval(`localStorage.setItem("kvartik.update_tried", ${JSON.stringify(refused.version)});
      window.__old = 1; return true;`);
    await page.eval(`navigator.serviceWorker.getRegistration().then((r) => r.update()); return true;`);
    const waiting = await page.waitFor(`const r = await navigator.serviceWorker.getRegistration();
      return r.waiting ? true : null;`, 30000);
    await sleep(1500);
    checks.check("новая версия: уже пробовали — ждёт, страница не перезагрузилась",
      waiting && (await page.eval(`return window.__old === 1 ? true : null;`)));

    checks.check("новая версия: без плашки сбоя", await page.eval(NO_PANIC));
    const errors = [...new Set(page.errors)];
    checks.check("новая версия: без ошибок в консоли", errors.length === 0, errors.slice(0, 8).join(" | "));
  } finally {
    await srv.stop();
  }
}

/// Первые шаги нового человека: карточка приходит частью профиля, ведёт
/// в короткую форму той же части, а «Отмена» возвращает на главный экран.
async function firstSteps(page) {
  checks.check("первые шаги: карточка из части", await page.waitFor(VISIBLE("#home .first-steps")));
  checks.check("первые шаги: кнопка шага", await press(page, "#home", s("StepsFillRequisites")));
  checks.check("первые шаги: короткая форма", await page.waitFor(TEXT_IN("#profile", s("ProfileBriefAbout"))));
  checks.check("первые шаги: «Отмена» в форме", await press(page, "#profile", s("Cancel")));
  checks.check("первые шаги: снова на главном экране", await page.waitFor(VISIBLE("#home .first-steps")));
}

// Функция сайта `_worker.js` сборки — здесь же, в Node. Её зовут адреса wasm
// программы (задача 109) и заказов ключей `/api/*` (задача 90), а дошёл до неё
// другой адрес — она отдаёт его файлом (`env.ASSETS`), а не своим 404:
// страница сайта не сломается. Сервера пробного периода нет (задача 113):
// `/api/trial`, который ещё спросит прежняя версия из кэша, — 404, и прежняя
// версия считает срок по устройству, как без сети. Заказы — состояния оплаты,
// сверка по расписанию, модель чека — проверяет `tools/deploy/orders/test.mjs`
// на той же функции сборки. Копией `.mjs`: модуль ли файл `.js` без
// `package.json`, Node решает по своей версии.
async function siteFunction() {
  const copy = path.join(WORK, "site-worker.mjs");
  fs.copyFileSync(path.join(DIST, "_worker.js"), copy);
  const worker = (await import(pathToFileURL(copy).href)).default;
  checks.check("функция сайта: её зовут только адреса /app/*.wasm и /api/*",
    fs.readFileSync(path.join(DIST, "_routes.json"), "utf8").trim()
      === `{"version":1,"include":["/app/*.wasm","/api/*"],"exclude":[]}`);
  const origin = "https://kvartik.example";
  const assets = { fetch: async (request) => new Response(`файл ${new URL(request.url).pathname}`, { status: 404 }) };
  const page = await worker.fetch(new Request(`${origin}/app/`), { ASSETS: assets });
  checks.check("функция сайта: не wasm и не /api — файлом сайта", (await page.text()) === "файл /app/");
  const trial = await worker.fetch(new Request(`${origin}/api/trial`, {
    method: "POST", body: `{"tin":"07654321","consent":"2026-11-18"}`,
  }), { ASSETS: assets });
  const text = await trial.text();
  checks.check("функция сайта: вопрос о пробном периоде прежней версии — 404, а не день пробного периода",
    trial.status === 404 && text === `{"error":"not found"}`, `${trial.status} ${text}`);
  await orders(checks, path.join(DIST, "_worker.js"));
  await receipts(checks, path.join(DIST, "_worker.js"));
  // Учётная запись покупателя (задача 179) — на той же функции сборки.
  await accounts(checks, path.join(DIST, "_worker.js"));
  await letters(checks, path.join(DIST, "_worker.js"));
  // Писем «подтвердите почту» — не больше двухсот за сутки на весь сайт.
  await signups(checks, path.join(DIST, "_worker.js"));
  // Письма продавцу о заказах, которым нужен человек (задача 180).
  await seller(checks, path.join(DIST, "_worker.js"));
  // И отказы сервиса писем письмам покупателей: продавцу — одно письмо в сутки.
  await refusals(checks, path.join(DIST, "_worker.js"));
  // А почта, которая писем не принимает, — удаление учётной записи без письма.
  await bounces(checks, path.join(DIST, "_worker.js"));
}

// Заранее сжатый wasm (задача 109) — та же функция сайта в Node, с хранилищем
// файлов-подменой поверх `dist/`: на адрес wasm она отдаёт тело его копии
// уровнем 11 как есть — `Content-Encoding: br` и `encodeBody: "manual"`,
// иначе рантайм Cloudflare сжал бы его второй раз, — с заголовками копии,
// а без brotli, диапазоном, без копии и при сбое хранилища — сам wasm. Что
// Cloudflare доносит копию до браузера байт в байт, проверяет выкладка
// (`tools/deploy/check.sh`), а здесь — что копия есть у каждого wasm,
// разжимается в него и сжата уровнем 11, а не уровнем хостинга.
async function precompressedWasm() {
  const worker = (await import(pathToFileURL(path.join(WORK, "site-worker.mjs")).href)).default;
  const app = path.join(DIST, "app");
  const wasm = fs.readdirSync(app).filter((n) => n.endsWith(".wasm")).sort();
  const missing = wasm.filter((n) => !fs.existsSync(path.join(app, `${n}.br`)));
  checks.check("заранее сжатый wasm: у каждого wasm программы — копия .br", wasm.length > 0 && missing.length === 0,
    missing.join(", "));
  const wrong = wasm.filter((n) => !missing.includes(n)
    && !zlib.brotliDecompressSync(fs.readFileSync(path.join(app, `${n}.br`))).equals(fs.readFileSync(path.join(app, n))));
  checks.check("заранее сжатый wasm: копия разжимается в тот же wasm", wrong.length === 0, wrong.join(", "));
  const main = wasm.find((n) => /^kvartik-app-\w+_bg\.wasm$/.test(n));
  if (!main || missing.includes(main)) return;
  const raw = fs.readFileSync(path.join(app, main));
  const packed = fs.readFileSync(path.join(app, `${main}.br`));
  const level = (q) => zlib.brotliCompressSync(raw, { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: q } }).length;
  // Кодер сборки — не `zlib`, байты у него свои: запас — 2 %.
  const [eleven, hosting] = [level(11), level(4)];
  checks.check("заранее сжатый wasm: главный — уровнем 11, а не уровнем хостинга",
    packed.length <= eleven * 1.02, `${packed.length} Б; zlib уровнем 11 — ${eleven}, уровнем хостинга — ${hosting}`);
  const rules = fs.readFileSync(path.join(DIST, "_headers"), "utf8").replaceAll("\r", "");
  checks.check("заранее сжатый wasm: у копии в _headers — год без сверки, как у wasm",
    /^\/app\/\*\.wasm\.br\n {2}Cache-Control: public, max-age=31536000, immutable$/m.test(rules));
  // Хранилище-подмена — как Pages: файл `dist/`, ETag по содержимому и 304 на
  // свой ETag, заголовки — от `_headers`.
  const state = { broken: false, encoded: false, asked: [] };
  const assets = {
    fetch: async (request) => {
      const file = new URL(request.url).pathname;
      state.asked.push(file);
      if (state.broken && file.endsWith(".br")) throw new Error("хранилище не ответило");
      const full = path.join(DIST, file);
      if (!fs.existsSync(full)) return new Response("нет", { status: 404 });
      const bytes = fs.readFileSync(full);
      const headers = {
        ETag: `"${crypto.createHash("sha1").update(bytes).digest("hex")}"`,
        "Content-Type": file.endsWith(".br") ? "application/octet-stream" : "application/wasm",
        "Cache-Control": "public, max-age=31536000, immutable",
        "X-Content-Type-Options": "nosniff",
        ...(state.encoded && file.endsWith(".br") ? { "Content-Encoding": "gzip" } : {}),
      };
      if (request.headers.get("If-None-Match") === headers.ETag) return new Response(null, { status: 304, headers });
      return new Response(request.method === "HEAD" ? null : bytes, { headers });
    },
  };
  const origin = "https://kvartik.example";
  const ask = async (file, headers = {}, method = "GET") => {
    state.asked.length = 0;
    const response = await worker.fetch(new Request(`${origin}/app/${file}`, { method, headers }), { ASSETS: assets });
    const body = method === "HEAD" ? null : Buffer.from(await response.arrayBuffer());
    return { response, body, init: response.init ?? {}, asked: [...state.asked] };
  };
  // `encodeBody` — свойство ответа Workers, Node его не знает: ответ функции
  // запоминает, с чем его создали.
  const Native = globalThis.Response;
  globalThis.Response = class extends Native {
    constructor(body, init) {
      super(body, init);
      this.init = init;
    }
  };
  try {
    const browser = { "Accept-Encoding": "gzip, deflate, br, zstd" };
    const first = await ask(main, browser);
    const h = first.response.headers;
    checks.check("заранее сжатый wasm: на адрес wasm — копия как есть, br, тип wasm, заголовки копии",
      first.response.status === 200 && first.body.equals(packed) && h.get("Content-Encoding") === "br"
        && first.init.encodeBody === "manual" && h.get("Content-Type") === "application/wasm"
        && h.get("Vary") === "Accept-Encoding" && h.get("Cache-Control") === "public, max-age=31536000, immutable"
        && h.get("X-Content-Type-Options") === "nosniff" && Boolean(h.get("ETag")),
      `${first.response.status} ${first.body.length} Б, ${JSON.stringify(Object.fromEntries(h))}, ${JSON.stringify(first.init.encodeBody)}`);
    const again = await ask(main, { ...browser, "If-None-Match": h.get("ETag") });
    checks.check("заранее сжатый wasm: сверка по ETag — 304, тело не качается второй раз",
      again.response.status === 304 && again.body.length === 0 && !again.response.headers.has("Content-Encoding"),
      `${again.response.status} ${again.body.length} Б`);
    const head = await ask(main, browser, "HEAD");
    checks.check("заранее сжатый wasm: HEAD — заголовки копии без тела",
      head.response.status === 200 && head.response.headers.get("Content-Encoding") === "br"
        && head.asked.join() === `/app/${main}.br`, `${head.response.status} ${head.asked.join()}`);
    const asIs = [
      ["без brotli", await ask(main, { "Accept-Encoding": "gzip, deflate" })],
      ["brotli с q=0", await ask(main, { "Accept-Encoding": "br;q=0, gzip" })],
      ["диапазон байтов", await ask(main, { ...browser, Range: "bytes=0-99" })],
      ["POST", await ask(main, browser, "POST")],
    ];
    state.broken = true;
    asIs.push(["хранилище не ответило о копии", await ask(main, browser)]);
    state.broken = false;
    state.encoded = true;
    asIs.push(["копию сжал хостинг", await ask(main, browser)]);
    state.encoded = false;
    const plain = asIs.filter(([, got]) => !(got.response.status === 200 && got.body.equals(raw)
      && !got.response.headers.has("Content-Encoding") && got.asked.at(-1) === `/app/${main}`))
      .map(([name, got]) => `${name}: ${got.response.status} ${got.body.length} Б, ${got.asked.join(" ")}`);
    checks.check("заранее сжатый wasm: когда копия не годится — сам wasm файлом", plain.length === 0, plain.join("; "));
    const nothing = await ask("kvartik-nothing-0000000000000000_bg.wasm", browser);
    checks.check("заранее сжатый wasm: нет ни копии, ни wasm — ответ хранилища (404)", nothing.response.status === 404,
      `${nothing.response.status}`);
  } finally {
    globalThis.Response = Native;
  }
}

/// IndexNow (задача 118): файл ключа лежит в корне сборки и отдаётся текстом
/// с самим ключом; сверка, которой выкладка ищет изменившиеся страницы,
/// у сайта этой же сборки не находит ни одной — иначе каждая выкладка
/// называла бы поисковикам все страницы, — а изменённую и новую находит;
/// запрос — все адреса одного сайта с ключом и его адресом на сайте.
async function indexNow() {
  const key = indexKey(DIST);
  const response = await fetch(`${ORIGIN}/${key}.txt`);
  const type = response.headers.get("content-type") ?? "";
  checks.check("IndexNow: файл ключа отдаётся текстом с ключом",
    response.status === 200 && (await response.text()) === key && type.startsWith("text/plain"), `${response.status} ${type}`);
  const all = sitemapPages(DIST);
  const same = await changedPages(DIST, ORIGIN);
  checks.check("IndexNow: у сайта этой же сборки изменившихся страниц нет", same.length === 0, same.join(" "));
  // Копия карты и страниц, где одна страница другая, а одной нет на сайте.
  const copy = fs.mkdtempSync(path.join(WORK, "indexnow-"));
  fs.copyFileSync(path.join(DIST, "sitemap.xml"), path.join(copy, "sitemap.xml"));
  for (const loc of all) {
    const rel = `${new URL(loc).pathname.slice(1)}index.html`;
    fs.mkdirSync(path.dirname(path.join(copy, rel)), { recursive: true });
    fs.copyFileSync(path.join(DIST, rel), path.join(copy, rel));
  }
  fs.appendFileSync(path.join(copy, "ru/index.html"), "<!-- другая -->");
  fs.appendFileSync(path.join(copy, "sitemap.xml"), "<url><loc>https://kvartik.com/no-such-page/</loc></url>");
  fs.mkdirSync(path.join(copy, "no-such-page"));
  fs.writeFileSync(path.join(copy, "no-such-page/index.html"), "<!doctype html>");
  const changed = await changedPages(copy, ORIGIN);
  checks.check("IndexNow: изменённая и новая страницы найдены, остальные — нет",
    changed.join(" ") === "https://kvartik.com/ru/ https://kvartik.com/no-such-page/", changed.join(" "));
  fs.rmSync(copy, { recursive: true, force: true });
  const body = indexNowRequest(DIST, all);
  checks.check("IndexNow: запрос — все страницы карты одного сайта с ключом и его адресом",
    body.host === "kvartik.com" && body.key === key && body.keyLocation === `https://kvartik.com/${key}.txt`
      && body.urlList.length === all.length && all.length >= 15, JSON.stringify(body).slice(0, 300));
}

/// Страница на неизвестный адрес (0.0.302): у каждого языка своя — Pages
/// и свой сервер проверки отдают ближайший `404.html` вверх по папкам, с кодом
/// 404, — с меню, подвалом продавца (решение 1976-Ն, приложение 8, п. 2:
/// название, ՀՎՀՀ, адрес, телефон и почта — на всём сайте), логотипами карт
/// и кнопками на главную своего языка и в программу. Сама не уводит: адрес
/// остаётся тем, что набрали. На 360 и 1280 — без прокрутки вбок.
async function missingPages(browser) {
  const page = await browser.page({ context: true });
  try {
    for (const [lang, at, home] of [["hy", "/no-such-page/", "/"], ["ru", "/ru/no-such-page/", "/ru/"],
      ["en", "/en/a/b/no-such-page", "/en/"], ["hy", "/app/no-such-page", "/"],
      // Учётная запись покупателя выключена — её страниц нет, как любых
      // других (слово человека 2026-12-22, задача 179).
      ["hy", "/account/", "/"], ["ru", "/ru/account/", "/ru/"], ["en", "/en/account/", "/en/"]]) {
      const response = await fetch(`${ORIGIN}${at}`);
      checks.check(`404 ${at}: код 404 и без кэша`, response.status === 404
        && /no-cache|no-store/.test(response.headers.get("cache-control") ?? ""),
        `${response.status} ${response.headers.get("cache-control")}`);
      const seller = t("Seller", lang).split("{}").map((part) => part.trim()).filter((part) => part.length > 1);
      for (const width of [360, 1280]) {
        await page.emulate(width);
        await page.go(`${ORIGIN}${at}`);
        checks.check(`404 ${at} на ${width}: «${t("NotFoundTitle", lang)}», подвал с продавцом, кнопки, без прокрутки вбок`,
          await page.waitFor(`const d = document.documentElement;
            const footer = document.querySelector("footer");
            const text = footer?.textContent.replace(/\s+/g, " ") ?? "";
            const home = document.querySelector('main a.button[href="${home}"]');
            const open = document.querySelector('main a.button[href="/app/?lang=${lang}"]');
            const ready = ${SCRIPTED} && d.lang === ${JSON.stringify(lang)}
              && document.querySelector("h1")?.textContent === ${JSON.stringify(t("NotFoundTitle", lang))};
            if (!ready) return null;
            const ok = location.pathname === ${JSON.stringify(at)}
              && ${JSON.stringify(seller)}.every((part) => text.includes(part.replace(/\s+/g, " ")))
              && text.includes(${JSON.stringify(t("SellerAddress", lang))}.replace(/\s+/g, " "))
              && footer.querySelector("a.phone[href^='tel:']") && footer.querySelector("a[href^='mailto:']")
              && footer.querySelectorAll(".marks img").length === 3 && home && open
              && d.clientWidth === ${width} && d.scrollWidth <= d.clientWidth;
            return ok ? true : { at: location.pathname, width: d.clientWidth, scroll: d.scrollWidth, home: !!home, open: !!open,
              footer: text.slice(0, 200) };`));
      }
    }
    const errors = [...new Set(page.errors)].filter((e) => !/^network: .*\(http:\/\/127\.0\.0\.1:\d+\/.*(no-such-page|account)\/?\)$/.test(e));
    checks.check("404: без ошибок в консоли, кроме самого 404", errors.length === 0, errors.slice(0, 5).join(" | "));
  } finally {
    await page.close();
  }
}

/// Учётная запись покупателя (задача 179, сессия 2). Включает её одна
/// настройка Cloudflare, `ACCOUNTS`, и страницы с нею кладёт на сайт выкладка
/// (`tools/deploy/accounts.mjs`). Поэтому — оба сайта:
///
/// - выключена — сборка как есть: ни в одном файле сайта нет ни адреса
///   `/account/`, ни её пункта меню, ни «Войти», а «Купить» и страница заказа
///   к адресам учётной записи не обращаются (что `/account/` — страница 404, —
///   шаг «404»);
/// - включена — та же сборка с накладкой, на своём порту: полный путь
///   покупателя на трёх языках (`account.mjs`), а на `/api/…` отвечает функция
///   этой сборки на базе в памяти.
async function buyerAccount(browser) {
  // Что говорит Cloudflare о настройке: есть — включена, другой вид ответа —
  // остановка, а не догадка.
  const project = (vars) => ({ success: true, result: { deployment_configs: { production: { env_vars: vars }, preview: {} } } });
  const refused = (act) => {
    try { act(); } catch (error) { return error.message; }
    return null;
  };
  const cases = [
    ["секрет у выкладки всем", () => opened(project({ ACCOUNTS: { type: "secret_text", value: "" } }), "production"), true],
    ["у предпросмотров его нет", () => opened(project({ ACCOUNTS: { type: "secret_text", value: "" } }), "preview"), false],
    ["настроек нет вовсе", () => opened(project(null), "production"), false],
    ["другие секреты", () => opened(project({ LICENSE_KEY: { type: "secret_text", value: "" } }), "production"), false],
    ["снятый секрет", () => opened(project({ ACCOUNTS: null }), "production"), false],
    ["переменная on", () => opened(project({ ACCOUNTS: { type: "plain_text", value: "on" } }), "production"), true],
    ["переменная off", () => opened(project({ ACCOUNTS: { type: "plain_text", value: "off" } }), "production"), false],
  ].filter(([, act, want]) => act() !== want).map(([name]) => name);
  const stopped = [
    () => opened({ success: false, errors: [{ code: 10000 }] }, "production"),
    () => opened({ success: true, result: {} }, "production"),
    () => opened(project({ ACCOUNTS: { type: "other" } }), "production"),
  ].filter((act) => refused(act) === null).length;
  checks.check("учётная запись: включена, только когда у окружения есть ACCOUNTS, а непонятный ответ Cloudflare останавливает выкладку",
    cases.length === 0 && stopped === 0, `${cases.join(", ")}; не остановили ${stopped}`);

  const walk = (dir, prefix = "") => fs.readdirSync(path.join(dir, prefix), { withFileTypes: true }).flatMap((e) => {
    const rel = prefix ? `${prefix}/${e.name}` : e.name;
    return e.isDirectory() ? walk(dir, rel) : [rel];
  });
  const text = (rel) => /\.(html|js|css|xml|txt|webmanifest)$/.test(rel) && rel !== "_worker.js";
  const signs = ["/account/", "data-account", "api/account", "kvartik.signed",
    ...["hy", "ru", "en"].flatMap((lang) => [`>${t("AccountSignIn", lang)}<`, `>${t("AccountMenu", lang)}<`, t("AccountTitle", lang)])];
  const found = walk(DIST).filter(text).flatMap((rel) => {
    const body = fs.readFileSync(path.join(DIST, rel), "utf8");
    return signs.filter((sign) => body.includes(sign)).map((sign) => `${rel}: ${sign}`);
  });
  checks.check("учётная запись выключена: в файлах сайта и программы о ней нет ничего", found.length === 0 && !laid(DIST), found.slice(0, 5).join("; "));

  const on = path.join(WORK, "dist-on");
  fs.cpSync(DIST, on, { recursive: true });
  const count = lay(on, DIST_ACCOUNTS);
  const sw = (dir) => fs.readFileSync(path.join(dir, "app/sw.js"), "utf8");
  checks.check("учётная запись включена: накладка легла, программа /app/ и карта сайта — те же",
    laid(on) && count > 40 && sw(on) === sw(DIST)
      && fs.readFileSync(path.join(on, "sitemap.xml"), "utf8") === fs.readFileSync(path.join(DIST, "sitemap.xml"), "utf8")
      && walk(path.join(DIST_ACCOUNTS)).every((rel) => !rel.startsWith("app/")), `файлов ${count}`);
  checks.check("учётная запись: накладка второй раз и накладка другой сборки — отказ",
    refused(() => lay(on, DIST_ACCOUNTS)) !== null && refused(() => {
      const strange = path.join(WORK, "dist-strange");
      fs.cpSync(DIST_ACCOUNTS, strange, { recursive: true });
      fs.mkdirSync(path.join(strange, "no-such"), { recursive: true });
      fs.writeFileSync(path.join(strange, "no-such/index.html"), "");
      lay(DIST, strange);
    }) !== null && !laid(DIST));

  const site = await accountSite(path.join(DIST, "_worker.js"));
  const srv = own(on, PORT + 7, SERVED);
  const origin = `http://127.0.0.1:${PORT + 7}`;
  const backend = { ...site, order: (one) => site.order(one, { key: KEY, receipt: RECEIPT }) };
  const tabs = [];
  const tab = async (origins) => {
    const page = await browser.page({ context: true });
    tabs.push(page);
    return { page, asked: await answered(page, origins, site.visitor()) };
  };
  try {
    // Выключена: «Купить» и страница заказа с открытыми заказами — ни одного
    // вопроса об учётной записи.
    const paid = await backend.order({ plan: "standard", seats: null, tin: "07654321", paid: true });
    const off = await tab([ORIGIN]);
    await off.page.emulate(360);
    await off.page.go(`${ORIGIN}/ru/buy/`);
    const bought = await off.page.waitFor(`return !document.getElementById("order").hidden ? true : null;`);
    await off.page.go(`${ORIGIN}/ru/buy/order/#${paid}`);
    const ordered = await off.page.waitFor(`return !document.querySelector('[data-show="paid"]').hidden
      && !document.querySelector('[data-show="key"]').hidden ? true : null;`);
    checks.check("учётная запись выключена: «Купить» и страница заказа работают и о ней не спрашивают",
      bought === true && ordered === true && off.asked.length >= 2 && !off.asked.some((one) => one.includes("/account")), off.asked.join(", "));

    // Включена: полный путь — на трёх языках разом, каждый в своём контексте
    // браузера и со своей сессией.
    const langs = await Promise.all(["hy", "ru", "en"].map(async (lang) => {
      const { page } = await tab([origin]);
      await accountPath({ page, checks, origin, backend, lang });
      return page;
    }));
    // На кого чек: три покупки вошедшего до кассы и обратно — в форме, в чеке,
    // на странице заказа и в «Моих покупках» одно и то же. И четвёртая, чек
    // которой отвергла налоговая: слова покупателю, одно письмо продавцу и чек
    // после запроса из инструкции (задача 180) — на каждом языке.
    for (const lang of ["ru", "hy", "en"]) {
      const { page: buyer } = await tab([origin]);
      await receiptPath({ page: buyer, checks, origin, backend, lang });
    }
    // Предел писем «подтвердите почту» за сутки — один на сайт, поэтому после
    // остальных: слова отказа на трёх языках, на телефоне и на компьютере.
    const { page: late } = await tab([origin]);
    for (const lang of ["ru", "hy", "en"]) {
      for (const width of [360, 1280]) await fullPath({ page: late, checks, origin, backend, lang, width });
    }
    // Компьютер: вход и новая учётная запись рядом, без прокрутки вбок,
    // и кольцо фокуса на каждой остановке Tab.
    const [, page] = langs;
    await page.emulate(1280);
    await page.go(`${origin}/ru/account/`);
    checks.check("учётная запись на 1280: вход и новая учётная запись рядом, без прокрутки вбок", await page.waitFor(`
      const d = document.documentElement;
      const [login, fresh] = [...document.querySelectorAll('[data-view="out"] .box')].map((b) => b.getBoundingClientRect());
      return login && login.width > 0 && login.top === fresh.top && login.right < fresh.left
        && innerWidth === 1280 && d.scrollWidth <= d.clientWidth ? true : null;`));
    const ring = await rings(page);
    checks.check("учётная запись: каждая остановка Tab на странице входа — кольцо --focus",
      ring.ended && ring.controls >= 3 && ring.foreign.length === 0 ? true : ring);
    const errors = tabs.flatMap(unexpected);
    checks.check("учётная запись: без ошибок в консоли, кроме отказов самих адресов", errors.length === 0, errors.slice(0, 5).join(" | "));
  } finally {
    for (const page of tabs) await page.close();
    await srv.stop();
    await site.close();
  }
}

/// Значки корня сайта (задача 176): Яндекс ищет значок файлом в корне,
/// а Google — по ссылке страницы. С 0.0.300 страницы ссылаются на копии под
/// именами с `-2` (заказ человека 2026-12-20: поисковики держали старый
/// значок по прежним адресам), а прежние адреса остаются. Каждый — с кодом
/// 200, своим типом и байтами сборки, а копия — те же байты, что прежний
/// файл. В `<head>` каждой страницы сайта — HTML вне `/app/`, и у `404.html`
/// на неизвестный адрес — обе ссылки на новые имена, а у страниц сайта ещё
/// значки в 192 точки и iPhone; прежних адресов в `<head>` нет. Страница
/// программы `/app/` — значки в 192 точки и iPhone по новым именам, а её
/// service worker кладёт их в кэш.
async function siteIcons() {
  const served = [
    ["favicon.ico", "image/x-icon"], ["favicon.svg", "image/svg+xml"],
    ["favicon-2.ico", "image/x-icon", "favicon.ico"], ["favicon-2.svg", "image/svg+xml", "favicon.svg"],
    ["icon-192-2.png", "image/png", "app/icons/icon-192.png"],
    ["apple-touch-icon-2.png", "image/png", "app/icons/apple-touch-icon.png"],
    ["app/icons/icon-192.png", "image/png"], ["app/icons/apple-touch-icon.png", "image/png"],
  ];
  for (const [name, type, same] of served) {
    const response = await fetch(`${ORIGIN}/${name}`);
    const got = response.headers.get("content-type") ?? "";
    const bytes = Buffer.from(await response.arrayBuffer());
    const built = fs.readFileSync(path.join(DIST, name));
    const copy = !same || built.equals(fs.readFileSync(path.join(DIST, same)));
    checks.check(`значок корня: /${name} — 200, ${type}, байты сборки${same ? `, те же, что /${same}` : ""}`,
      response.status === 200 && got === type && bytes.equals(built) && copy,
      `${response.status} ${got} ${bytes.length} Б${copy ? "" : `, не копия /${same}`}`);
  }
  const app = await (await fetch(`${ORIGIN}/app/`)).text();
  // Выпускная сборка сжимает разметку: кавычки у атрибутов уходят.
  const appLinks = [/\bhref="?\/icon-192-2\.png"?[\s>]/, /\bhref="?\/apple-touch-icon-2\.png"?[\s>]/];
  const appHead = app.split("</head>")[0];
  checks.check("значок корня: страница /app/ ссылается на /icon-192-2.png и /apple-touch-icon-2.png, а не на прежние",
    appLinks.every((link) => link.test(appHead)) && !/icons\/(icon-192|apple-touch-icon)\.png/.test(appHead),
    appHead.match(/<link[^>]*icon[^>]*>/g)?.join(" "));
  const sw = fs.readFileSync(path.join(DIST, "app/sw.js"), "utf8");
  const listed = sw.match(/const FILES = \[([^\]]*)\]/)?.[1] ?? "";
  checks.check("значок корня: service worker программы кладёт в кэш /icon-192-2.png и /apple-touch-icon-2.png и прежние icons/",
    ['"/icon-192-2.png"', '"/apple-touch-icon-2.png"', '"icons/icon-192.png"', '"icons/apple-touch-icon.png"']
      .every((name) => listed.includes(name)), listed.slice(0, 300));
  const links = ['<link rel="icon" href="/favicon-2.ico" sizes="32x32" />',
    '<link rel="icon" href="/favicon-2.svg" type="image/svg+xml" />'];
  const siteLinks = ['<link rel="icon" href="/icon-192-2.png" sizes="192x192" type="image/png" />',
    '<link rel="apple-touch-icon" href="/apple-touch-icon-2.png" />'];
  const old = ['href="/favicon.ico"', 'href="/favicon.svg"', "icons/icon-192.png", "icons/apple-touch-icon.png"];
  const pages = [];
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, e.name);
      if (e.isDirectory()) { if (full !== path.join(DIST, "app")) walk(full); }
      else if (e.name.endsWith(".html")) pages.push(path.relative(DIST, full).replaceAll("\\", "/"));
    }
  };
  walk(DIST);
  const without = [];
  for (const rel of pages) {
    const url = rel === "404.html" ? "/no-such-page/" : `/${rel.replace(/index\.html$/, "")}`;
    const head = (await (await fetch(`${ORIGIN}${url}`)).text()).split("</head>")[0];
    const needed = rel === "404.html" ? links : [...links, ...siteLinks];
    if (!needed.every((link) => head.includes(link)) || old.some((name) => head.includes(name))) without.push(url);
  }
  checks.check(`значок корня: ссылки на новые имена и ни одной на прежние в <head> каждой страницы сайта (${pages.length})`,
    pages.length >= 30 && without.length === 0, without.join(" "));
}

/// Строка «это адрес проверки: оплата не настоящая» (решение человека
/// 2026-12-24) — на «Купить» и странице заказа предпросмотра, и только там.
/// Кладёт её выкладка (`tools/deploy/check-address.mjs`), поэтому — оба сайта:
///
/// - сайт всем — сборка как есть: ни приметы, ни слов строки ни в одном файле
///   сайта и накладки учётной записи, а папку со строкой `deploy.sh` ветке
///   `main` не отдаёт (`none`);
/// - предпросмотр — та же сборка со строкой, на своём порту: на трёх языках,
///   360 и 1280, строка видна первой, а остальное на странице — байт в байт
///   прежнее: форма, кнопка и порядок оплаты банку не меняются.
async function checkAddress(browser) {
  const refused = (act) => {
    try { act(); } catch (error) { return error.message; }
    return null;
  };
  const walk = (dir, prefix = "") => fs.readdirSync(path.join(dir, prefix), { withFileTypes: true }).flatMap((e) => {
    const rel = prefix ? `${prefix}/${e.name}` : e.name;
    return e.isDirectory() ? walk(dir, rel) : [rel];
  });
  // Чистая копия: у названной папки `--work` прежняя могла остаться.
  const copy = (from, to) => {
    fs.rmSync(to, { recursive: true, force: true });
    fs.cpSync(from, to, { recursive: true });
  };
  const LANGS = ["hy", "ru", "en"];
  const signs = [CHECK_MARK, ...LANGS.map((lang) => t("CheckAddressNotice", lang))];
  const read = (dir) => walk(dir).filter((rel) => /\.(html|js|css|xml|txt|json|webmanifest)$/.test(rel));
  const found = [DIST, DIST_ACCOUNTS].flatMap((dir) => read(dir).flatMap((rel) => {
    const body = fs.readFileSync(path.join(dir, rel), "utf8");
    return signs.filter((sign) => body.includes(sign)).map((sign) => `${path.basename(dir)}/${rel}: ${sign}`);
  }));
  checks.check("адрес проверки: в собранном сайте и накладке учётной записи строки нет ни одним словом, и сайтом всем он проходит",
    found.length === 0 && read(DIST).length > 80 && refused(() => noneChecked(DIST)) === null, found.slice(0, 5).join("; "));

  // Предпросмотр: чистый и с накладкой учётной записи — как их складывает CI.
  const wanted = LANGS.flatMap((lang) => [buyPath(lang), `${buyPath(lang)}order/`]).map((url) => `${url.slice(1)}index.html`);
  const plain = path.join(WORK, "dist-preview");
  const both = path.join(WORK, "dist-preview-accounts");
  const bad = [];
  for (const dir of [plain, both]) {
    copy(DIST, dir);
    if (dir === both) lay(dir, DIST_ACCOUNTS);
    const before = new Map(walk(dir).map((rel) => [rel, fs.readFileSync(path.join(dir, rel))]));
    layCheck(dir, DIST_CHECK);
    if (marked(dir).sort().join() !== [...wanted].sort().join()) bad.push(`${path.basename(dir)}: ${marked(dir).join()}`);
    for (const [rel, bytes] of before) {
      const now = fs.readFileSync(path.join(dir, rel));
      const rest = wanted.includes(rel)
        ? Buffer.from(now.toString("utf8").split("\n").filter((line) => !line.includes(CHECK_MARK)).join("\n")) : now;
      if (!rest.equals(bytes)) bad.push(`${path.basename(dir)}/${rel} изменился`);
    }
    if (walk(dir).length !== before.size) bad.push(`${path.basename(dir)}: файлов стало ${walk(dir).length}, а было ${before.size}`);
    if (refused(() => noneChecked(dir)) === null) bad.push(`${path.basename(dir)}: такая папка прошла бы сайтом всем`);
    if (refused(() => layCheck(dir, DIST_CHECK)) === null) bad.push(`${path.basename(dir)}: строка легла второй раз`);
  }
  checks.check("адрес проверки: строка — на «Купить» и странице заказа трёх языков, всё остальное байт в байт, а сайтом всем такая папка не проходит",
    bad.length === 0, bad.slice(0, 5).join("; "));
  // Последний заслон перед kvartik.com — самой командой, как её зовёт
  // `deploy.sh`: слова «нет» говорит только папка без строки.
  const asked = [DIST, plain].map((dir) => {
    const { status, stdout } = spawnSync(process.execPath, [path.join(REPO, "tools/deploy/check-address.mjs"), "none", dir], { encoding: "utf8" });
    return `${status} ${stdout.trim()}`;
  });
  checks.check("адрес проверки: команда none пускает сайтом всем собранную папку и не пускает предпросмотр",
    asked.join(" | ") === "0 строки адреса проверки нет | 1 ", asked.join(" | "));
  // Подменённый файл строк: путь мимо шести страниц — отказ, и файл не тронут.
  const forged = path.join(WORK, "dist-forged");
  fs.mkdirSync(forged, { recursive: true });
  const target = path.join(WORK, "outside.sh");
  fs.writeFileSync(target, "set -e\n");
  const notices = JSON.parse(fs.readFileSync(path.join(DIST_CHECK, "address.json"), "utf8"));
  notices[5] = { page: "../outside.sh", after: "set -e\n", html: `true # ${CHECK_MARK}\n` };
  fs.writeFileSync(path.join(forged, "address.json"), JSON.stringify(notices));
  const fresh = path.join(WORK, "dist-fresh");
  copy(DIST, fresh);
  checks.check("адрес проверки: файл строк с чужим путём — отказ, за папку сайта ничего не пишется",
    refused(() => layCheck(fresh, forged)) !== null && fs.readFileSync(target, "utf8") === "set -e\n" && marked(fresh).length === 0);
  // Другая сборка: место строки на одной странице сменилось — отказ до первой
  // записи, а не предпросмотр с половиной строк.
  const other = path.join(WORK, "dist-other");
  copy(DIST, other);
  const last = path.join(other, "en/buy/order/index.html");
  fs.writeFileSync(last, fs.readFileSync(last, "utf8").replace("data-order>", "data-other>"));
  checks.check("адрес проверки: строки другой сборки — отказ, и ни одна страница не тронута",
    refused(() => layCheck(other, DIST_CHECK)) !== null && marked(other).length === 0);

  const srv = own(plain, PORT + 11, SERVED);
  const origin = `http://127.0.0.1:${PORT + 11}`;
  const page = await browser.page({ context: true });
  const posted = [];
  page.on((msg) => {
    if (msg.method !== "Fetch.requestPaused") return;
    const { requestId, request } = msg.params;
    const url = new URL(request.url);
    if (request.method === "POST") posted.push(JSON.parse(request.postData ?? "{}"));
    const [type, body] = url.origin !== origin ? ["text/html", "<!doctype html><title>EPG</title>"]
      : ["application/json", request.method === "POST"
        ? JSON.stringify({ order: "0123456789abcdef0123456789abcdef", pay: "https://epg.invalid/pay" }) : `{"open":true}`];
    page.send("Fetch.fulfillRequest", { requestId, responseCode: 200, body: Buffer.from(body).toString("base64"),
      responseHeaders: [{ name: "Content-Type", value: type }, { name: "Cache-Control", value: "no-store" }] }).catch(() => {});
  });
  try {
    await page.send("Fetch.enable", { patterns: [`${origin}/api/*`, "https://epg.invalid/*"]
      .map((urlPattern) => ({ urlPattern, requestStage: "Request" })) });
    for (const lang of LANGS) {
      for (const width of [360, 1280]) {
        await page.emulate(width);
        for (const url of [buyPath(lang), `${buyPath(lang)}order/`]) {
          await page.go("about:blank");
          await page.go(`${origin}${url}`);
          const seen = await page.waitFor(`const line = document.querySelector("article [${CHECK_MARK}]");
            const form = document.getElementById("order");
            if (!line || (form && form.hidden)) return null;
            const box = line.getBoundingClientRect();
            const d = document.documentElement;
            const title = document.querySelector("article h1").getBoundingClientRect();
            const ok = line.textContent === ${JSON.stringify(t("CheckAddressNotice", lang))}
              && line === line.parentElement.firstElementChild && box.height > 0 && box.bottom + 8 <= title.top && box.bottom < innerHeight
              && box.left >= 0 && box.right <= d.clientWidth && d.scrollWidth <= d.clientWidth;
            return ok ? true : { text: line.textContent, top: box.top, right: box.right, width: d.clientWidth, scroll: d.scrollWidth };`);
          checks.check(`адрес проверки ${url} на ${width}: строка первой, целиком на экране и отдельно от заголовка, без прокрутки вбок`, seen === true, JSON.stringify(seen));
        }
      }
      // Порядок оплаты прежний: ИНН, согласие, подтверждение — и страница банка.
      await page.go("about:blank");
      await page.go(`${origin}${buyPath(lang)}`);
      await page.waitFor(`return document.getElementById("order")?.hidden === false ? true : null;`);
      const asked = await page.eval(`const form = document.getElementById("order");
        form.elements.tin.value = "07654321"; form.elements.tin.dispatchEvent(new Event("input", { bubbles: true }));
        form.elements.accept.checked = true; form.requestSubmit();
        return !form.querySelector("[data-confirm]").hidden && form.querySelector("[data-confirm-tin]").textContent;`);
      const before = posted.length;
      await page.eval(`document.querySelector("[data-confirm-yes]").click(); return true;`);
      const paid = await page.waitFor(`return location.origin === "https://epg.invalid" ? true : null;`);
      checks.check(`адрес проверки ${buyPath(lang)}: форма, подтверждение и переход к банку — прежние`,
        asked === "07654321" && paid === true && posted.length === before + 1 && posted.at(-1).tin === "07654321" && posted.at(-1).lang === lang,
        JSON.stringify({ asked, paid, posted: posted.slice(before) }));
    }
    const errors = [...new Set(page.errors)];
    checks.check("адрес проверки: без ошибок в консоли", errors.length === 0, errors.slice(0, 5).join(" | "));
  } finally {
    await page.close();
    await srv.stop();
  }
}

/// Одни шаги, без полного прогона: `--only card` — «Купить» с открытой
/// оплатой и страница заказа, `--only account` — учётная запись покупателя,
/// `--only address` — строка адреса проверки у предпросмотров.
/// Для работы над этими страницами и для поломок (CLAUDE.md, Правило 2):
/// прогоны с разными `--port` и `--work` идут рядом. CI и конец задачи —
/// только полный прогон.
const ONLY = {
  card: async (browser) => {
    const page = await browser.page({ context: true });
    await page.emulate(360);
    await cardPayment(page);
    const errors = [...new Set(page.errors)].filter((e) => !/^network: .*\/api\//.test(e));
    checks.check("«Купить» с открытой оплатой: без ошибок в консоли", errors.length === 0, errors.slice(0, 5).join(" | "));
  },
  account: buyerAccount,
  address: checkAddress,
};

async function some(name) {
  if (!Object.hasOwn(ONLY, name)) throw new Error(`--only: ${Object.keys(ONLY).join(" или ")}`);
  const srv = own(DIST, PORT, SERVED);
  const browser = await Browser.launch({ work: WORK, name: "check", port: PORT + 500 });
  try {
    await ONLY[name](browser);
  } finally {
    browser.close();
    await srv.stop();
  }
}

async function main() {
  const parts = fs.readdirSync(path.join(DIST, "app")).filter((n) => /^split_\w+-\w+\.wasm$/.test(n));
  checks.check("в сборке есть части wasm", parts.length > 0, parts.join(", "));
  await siteFunction();
  await precompressedWasm();
  // Программа выкладки пишет из ответа ЦБ тот самый файл, который читают
  // тест ядра и программа: разойдись они — курсы на сайте окно отвергло бы.
  checks.check("курсы ЦБ: rates.mjs пишет из образца ответа ЦБ файл, который читает тест ядра",
    renderRates(parseCba(fs.readFileSync(path.join(RATES_DIR, "cba.xml"), "utf8"))) === RATES_FILE);
  checks.check("курсы ЦБ: в сборке файла курсов нет — его кладёт выкладка",
    !fs.existsSync(path.join(DIST, "app/rates.json")));
  let srv = own(DIST, PORT, SERVED);
  const browser = await Browser.launch({ work: WORK, name: "check", port: 9340 });
  try {
    await blocked(browser);
    await trialKeyLinks(browser);
    await landing(browser);
    await missingPages(browser);
    await buyerAccount(browser);
    await checkAddress(browser);
    await withoutPopover(browser);
    await turnedMidway(browser);
    await indexNow();
    await siteIcons();
    await calendarScheme(browser);
    await office(browser);
    await motion(browser);
    await assistant(browser);
    await partStyles(browser);
    await ratesWhileInstalling(browser);

    const page = await browser.page();
    await page.send("Page.addScriptToEvaluateOnNewDocument", { source: GUARD });
    await page.emulate(360);
    await page.go(`${ORIGIN}/app/`);
    checks.check("первый заход: экран первого запуска — без полного base.css",
      (await page.waitFor(VISIBLE(".welcome"))) && (await page.eval(FULL_UNTOUCHED)));
    await page.setLang(opt.lang);
    checks.check("с сетью: рабочий экран", await page.waitFor(WORKING));
    checks.check("первый запуск: версия запомнена, окна «Что нового» нет",
      (await page.eval(`return localStorage.getItem("kvartik.seen_version");`)) && (await page.eval(NO_DIALOG)));
    await firstSteps(page);
    const sample = await restore(page);
    checks.check("с сетью: страницей правит service worker", (await page.waitFor(CONTROLLER)) === `${ORIGIN}/app/sw.js`);
    await shareTarget(page);
    await home(page);
    await rates(page, "с сетью");
    await go(page, "#/");
    checks.check("первые шаги: у копии с документами карточки нет", await page.waitFor(HIDDEN("#home .first-steps")));
    await forms(page, "с сетью");
    await screens(page, "с сетью");
    await settings(page);
    await card(page, "с сетью");
    await cardClose(page);
    await exported(page, "с сетью");
    await backup(page, sample.password);
    const loaded = await page.eval(`return performance.getEntriesByType("resource").map((e) => e.name);`);
    const missing = parts.filter((p) => !loaded.some((u) => u.endsWith(`/app/${p}`)));
    checks.check("с сетью: все части загружены", missing.length === 0, missing.join(", "));
    checks.check("с сетью: полный base.css лёг, подмножество снято", await page.eval(FULL_APPLIED));
    checks.check("с сетью: ни одного вида из части без полного base.css",
      (await page.eval(UNSTYLED)) === "[]", await page.eval(UNSTYLED));
    checks.check("с сетью: без плашки сбоя", await page.eval(NO_PANIC));
    const errors = [...new Set(page.errors)];
    checks.check("с сетью: без ошибок в консоли", errors.length === 0, errors.slice(0, 8).join(" | "));

    await srv.stop();
    srv = null;
    page.errors.length = 0;
    await page.fresh(`${ORIGIN}/app/#/`);
    checks.check("без сети: рабочий экран из кэша",
      (await page.waitFor(WORKING)) && (await page.eval(CONTROLLER)) === `${ORIGIN}/app/sw.js`);
    // Значки страницы программы лежат в корне сайта (с 0.0.300) — и без сети
    // их отдаёт service worker из кэша, как файлы программы.
    const icons = await page.eval(`const got = await Promise.all(["/icon-192-2.png", "/apple-touch-icon-2.png"]
      .map(async (u) => { const r = await fetch(u); return r.status + " " + (r.headers.get("content-type") || ""); }));
      return got.join(", ");`);
    checks.check("без сети: значки страницы программы из кэша — /icon-192-2.png и /apple-touch-icon-2.png",
      icons === "200 image/png, 200 image/png", icons);
    await forms(page, "без сети");
    await screens(page, "без сети");
    await card(page, "без сети");
    await exported(page, "без сети");
    checks.check("без сети: полный base.css лёг из кэша, подмножество снято", await page.waitFor(FULL_APPLIED));
    checks.check("без сети: ни одного вида из части без полного base.css",
      (await page.eval(UNSTYLED)) === "[]", await page.eval(UNSTYLED));
    checks.check("без сети: без плашки сбоя", await page.eval(NO_PANIC));
    const offline = [...new Set(page.errors)];
    checks.check("без сети: без ошибок в консоли", offline.length === 0, offline.slice(0, 8).join(" | "));

    await update(page, sample.password);
  } finally {
    browser.close();
    if (srv) await srv.stop();
  }
}

try {
  await (opt.only ? some(opt.only) : main());
} catch (e) {
  checks.check("проверка дошла до конца", false, e.stack);
}
checks.summary();
if (!opt.work) fs.rmSync(WORK, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
process.exit(checks.failed ? 1 : 0);
