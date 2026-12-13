// Действия в окне программы для сценариев съёмки на demo-данных: снимков
// и ролика лендинга (`media.mjs`, задача 119) и роликов для соцсетей
// (`reels.mjs`, posts.md, разделы 13 и 14). Нажатие — с кружком касания на
// месте нажатия, ввод — по буквам, как у человека: в ролике видно, куда
// нажали и что набрали. Общие, чтобы оба сценария нажимали одинаково.

import { sleep } from "./cdp.mjs";
import { t } from "./strings.mjs";

/// Подмена часов страницы: `new Date()` и `Date.now()` — со сдвигом к `at`
/// (мс UTC), а время идёт дальше. Съёмка — на своём дне, а не на дне запуска
/// (решение человека 2026-12-13): снимки и ролики показывают живой квартал,
/// а один и тот же день — одни и те же кадры, когда бы их ни пересняли.
/// Ставится до загрузки документа — действует со следующей загрузки.
const fakeClock = (at) => `(() => {
  const D = Date, shift = ${at} - D.now();
  function F(...a) {
    if (!new.target) return new D(D.now() + shift).toString();
    return a.length ? new D(...a) : new D(D.now() + shift);
  }
  F.prototype = D.prototype;
  Object.setPrototypeOf(F, D);
  F.now = () => D.now() + shift;
  globalThis.Date = F;
})();`;

/// Часы страницы `page` — `at` (мс UTC) со следующей загрузки, `null` —
/// настоящие. Отметка последней копии — по тем же часам: иначе главный
/// экран просил бы сделать копию или говорил о копии из будущего.
export async function clock(page, at) {
  if (page.clock) {
    await page.send("Page.removeScriptToEvaluateOnNewDocument", { identifier: page.clock });
    page.clock = null;
  }
  if (at !== null) {
    ({ identifier: page.clock } = await page.send("Page.addScriptToEvaluateOnNewDocument", { source: fakeClock(at) }));
  }
  await page.eval(`localStorage.setItem("kvartik.last_backup", String(${at === null ? "Date.now()" : at - 3_600_000})); return true;`);
}

/// День часов страницы — `ГГГГ-ММ-ДД` по UTC (проверка, что подмена встала).
export const pageDay = (page) => page.eval("return new Date().toISOString().slice(0, 10);");

/// Слова окна о прошедшем сроке и неоплаченном в срок — шаблоны ключей
/// строк ядра целиком (`{}` — любое): «Срок прошёл», «Просрочен на 3 дня»,
/// «просрочено: 2». Целиком, а не вхождением: в пояснении сводки конторы
/// (`OfficeSummaryOrder`) «срок прошёл» — слова о порядке строк, а не статус.
const LATE = ["HomeOverdue", "StatusOverdue", "StatusOverdueFor", "SettleLate", "RemindOverdue", "TaxDueOverdue"];
const lateWords = (lang) => LATE.map((key) => t(key, lang).replace(/\s+/gu, " ")
  .replace(/[.*+?^$()|[\]\\]/g, (c) => `\\${c}`).replaceAll("{}", ".+"));

/// Живой квартал (решение человека 2026-12-13, ответ на вопрос 2 отчёта
/// 0.0.277): в видимой части окна нет слов о прошедшем сроке
/// и просроченном счёте — иначе ошибка со словами `what` и найденным.
/// Видимое — элемент на экране и не спрятанный (`checkVisibility`): меню
/// «Статус» списка документов со словом «Просроченные» закрыто.
export async function alive(page, lang, what) {
  const found = await page.eval(`const late = ${JSON.stringify(lateWords(lang))}.map((w) => new RegExp("^" + w + "$", "u"));
    const seen = [];
    for (const el of document.body.querySelectorAll("*")) {
      const text = el.textContent.replace(/\\s+/g, " ").trim();
      if (!text || text.length > 80 || !late.some((re) => re.test(text))) continue;
      const r = el.getBoundingClientRect();
      if (r.bottom <= 0 || r.top >= innerHeight || !el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
      seen.push(text);
    }
    return seen;`);
  if (!Array.isArray(found)) throw new Error(`${what}: проверка живого квартала не прошла — ${JSON.stringify(found)}`);
  if (found.length > 0) throw new Error(`${what}: в кадре прошедший срок — ${[...new Set(found)].join(" | ")}`);
}

/// Дождаться, что `code` вернёт не `null`, — или ошибка со словами `what`.
export async function must(page, code, what, ms = 20000) {
  const v = await page.waitFor(code, ms);
  if (!v) throw new Error(`не дождались: ${what}`);
  return v;
}

/// Кружок касания на месте элемента `el` и нажатие на него через 380 мс:
/// код страницы, который ставит переменная `el`. Кружок рисует страница
/// (CSSOM, как точка мыши окна, CLAUDE.md, Правило 6), в программе его нет.
const TOUCH = `el.scrollIntoView({ block: "nearest" });
    const r = el.getBoundingClientRect();
    const dot = document.createElement("div");
    for (const [k, v] of Object.entries({ position: "fixed", left: (r.x + r.width / 2 - 24) + "px",
      top: (r.y + r.height / 2 - 24) + "px", width: "48px", height: "48px", "border-radius": "50%",
      background: "var(--accent)", opacity: "0.4", "pointer-events": "none", "z-index": "2147483647" })) dot.style.setProperty(k, v);
    document.body.append(dot);
    setTimeout(() => { dot.remove(); el.click(); }, 380);
    return true;`;

/// Нажать видимое по тексту (или по `aria-label`) — с кружком касания.
export async function tap(page, text, { contains = false } = {}) {
  const r = await page.eval(`const want = ${JSON.stringify(text)};
    const el = [...document.querySelectorAll("button, a, [role=button], summary")].find((e) =>
      (${contains ? "e.textContent.includes(want)" : "e.textContent.trim() === want"} || e.getAttribute("aria-label") === want)
      && e.getClientRects().length > 0);
    if (!el) return { error: "нет видимой кнопки «" + want + "»" };
    ${TOUCH}`);
  if (r !== true) throw new Error(r?.error ?? `не нажалось «${text}»`);
  await sleep(450);
}

/// Нажать элемент, который находит выражение страницы `find` (`what` —
/// для слов ошибки), — с кружком касания.
export async function tapFound(page, find, what) {
  const r = await page.eval(`const el = ${find};
    if (!el || el.getClientRects().length === 0) return { error: "нет видимого: ${what}" };
    ${TOUCH}`);
  if (r !== true) throw new Error(r?.error ?? `не нажалось: ${what}`);
  await sleep(450);
}

/// Ввести по буквам в поле с подписью `label` — как набирает человек.
export async function typeSlowly(page, label, text, ms = 55) {
  const field = `[...document.querySelectorAll("label")].filter((l) => l.getClientRects().length > 0)
    .find((l) => (l.firstChild?.textContent ?? "").trim() === ${JSON.stringify(label)})?.querySelector("input, textarea")`;
  const r = await page.eval(`const el = ${field}; if (!el) return { error: "нет поля" };
    el.scrollIntoView({ block: "center" }); el.focus(); el.value = ""; el.dispatchEvent(new Event("input", { bubbles: true })); return true;`);
  if (r !== true) throw new Error(`«${label}»: ${r?.error}`);
  await sleep(300);
  for (let i = 1; i <= text.length; i++) {
    await page.eval(`const el = ${field}; el.value = ${JSON.stringify(text)}.slice(0, ${i});
      el.dispatchEvent(new Event("input", { bubbles: true })); return true;`);
    await sleep(ms);
  }
  await page.eval(`const el = ${field}; el.dispatchEvent(new Event("change", { bubbles: true })); el.blur(); return true;`);
}

/// Перейти на экран по адресу `#/…` и, если задано, дождаться `ready`.
export async function go(page, hash, ready) {
  await page.eval(`location.hash = ${JSON.stringify(hash)}; return true;`);
  if (ready) await must(page, ready, hash);
  await sleep(500);
}

/// Код страницы: виден ли на экране текст `text` (в заголовках, абзацах,
/// пунктах и строчных элементах).
export const hasText = (text) => `return document.querySelector("main") && [...document.querySelectorAll("h1, h2, h3, p, li, span, strong")]
  .some((e) => e.getClientRects().length > 0 && e.textContent.includes(${JSON.stringify(text)})) ? true : null;`;
