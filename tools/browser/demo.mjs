// Действия в окне программы для сценариев съёмки на demo-данных: снимков
// и ролика лендинга (`media.mjs`, задача 119) и роликов для соцсетей
// (`reels.mjs`, posts.md, разделы 13 и 14). Нажатие — с кружком касания на
// месте нажатия, ввод — по буквам, как у человека: в ролике видно, куда
// нажали и что набрали. Общие, чтобы оба сценария нажимали одинаково.

import { sleep } from "./cdp.mjs";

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
