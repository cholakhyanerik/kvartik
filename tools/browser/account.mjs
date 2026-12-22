// Учётная запись покупателя на собранном сайте (задача 179, сессия 2) —
// полный путь в браузере: регистрация → вход до подтверждения (как неверный
// пароль) → подтверждение по ссылке письма → вход → «Мои покупки» → заказы
// этого браузера → заказ по номеру со страницы заказа → «Купить» вошедшего →
// выход → сброс пароля → смена → удаление. На каждом шаге — свой вид, слова
// языка страницы и ни точки прокрутки вбок.
//
// Сценарий один, а сервер — любой (`backend`): проверка сайта (`check.mjs`)
// отвечает на `/api/…` функцией этой же сборки в Node (`accountSite`
// в `tools/deploy/orders/test.mjs`) — подменой ответов через протокол
// DevTools, а прогон на машине — настоящим `wrangler pages dev` с базой
// (`account-run.mjs` рядом). Что нужно от сервера кроме ответов:
//
// - `letter(kind, email)` — ссылка последнего письма вида `kind` на `email`
//   или `null`: письма наружу не уходят, заглушка кладёт их в список или
//   в журнал;
// - `order({ plan, seats, tin, paid, email })` — заказ в базе, номер; `email`
//   — чей он, `paid` — оплачен, с ключом и чеком;
// - `confirmed(email)` — подтверждена ли почта;
// - `expire(email)` — сессии учётной записи кончились.
import { t } from "./strings.mjs";

const PASSWORD = "длинный пароль 1";
const NEW_PASSWORD = "другой пароль 22";
const LAST_PASSWORD = "третий пароль 333";
export const KEY = "AEADW-TESTK-EYKEY";
export const RECEIPT = "https://vcr.am/r/1/s";
const TIN = "07654321";
/// Страница оплаты шлюза-подмены: на неё уходит «Купить» после заказа.
export const BANK = "https://epg.example";

const fill = (text, values) => values.reduce((out, value) => out.replace("{}", value), text);
const root = (lang) => (lang === "hy" ? "/" : `/${lang}/`);

/// Вкладка `page` получает ответы на `/api/…` адресов `origins` от `answer`
/// (`Request` → `Response`; `null` — пусть идёт в сеть), а не из сети,
/// а страница банка (`BANK`) — пустая. Возвращает список запросов.
export async function answered(page, origins, answer) {
  const asked = [];
  page.on((msg) => {
    if (msg.method !== "Fetch.requestPaused") return;
    const { requestId, request } = msg.params;
    const url = new URL(request.url);
    if (url.origin === BANK) {
      page.send("Fetch.fulfillRequest", {
        requestId, responseCode: 200, body: Buffer.from("<!doctype html><title>EPG</title>").toString("base64"),
        responseHeaders: [{ name: "Content-Type", value: "text/html" }],
      }).catch(() => {});
      return;
    }
    asked.push(`${request.method} ${url.pathname}`);
    (async () => {
      const response = await answer(new Request(request.url, {
        method: request.method, headers: { ...request.headers, "Sec-Fetch-Site": "same-origin", Origin: url.origin },
        body: request.method === "GET" ? undefined : request.postData ?? "",
      }));
      if (response === null) return page.send("Fetch.continueRequest", { requestId });
      await page.send("Fetch.fulfillRequest", {
        requestId, responseCode: response.status, body: Buffer.from(await response.arrayBuffer()).toString("base64"),
        responseHeaders: [{ name: "Content-Type", value: "application/json" }, { name: "Cache-Control", value: "no-store" }],
      });
    })().catch(() => page.send("Fetch.failRequest", { requestId, errorReason: "Failed" }).catch(() => {}));
  });
  await page.send("Fetch.enable", {
    patterns: [...origins.map((origin) => `${origin}/api/*`), `${BANK}/*`].map((urlPattern) => ({ urlPattern, requestStage: "Request" })),
  });
  return asked;
}

/// Ошибки консоли вкладки, кроме отказов самих адресов: 401 невошедшему
/// и 404 пропавшего заказа браузер пишет в консоль сам.
export function unexpected(page) {
  return [...new Set(page.errors)].filter((e) => !/^network: .*\/api\/(account\/[a-z/]+|order\/f{32})\)$/.test(e));
}

export async function accountPath({ page, checks, origin, backend, lang, width = 360, tag = "", shots = null, wait = 20_000,
  email = `buyer-${lang}-${width}@example.com` }) {
  const w = (key, ...values) => fill(t(key, lang), values);
  const at = `${root(lang)}account/`;
  const say = (step) => `учётная запись ${at} на ${width}${tag}: ${step}`;
  const check = (step, ok, detail) => checks.check(say(step), ok, detail);
  const j = JSON.stringify;
  // Открыт ровно вид `view`, страница не шире окна, а `also` — ещё условие.
  const SEEN = `const a = document.querySelector("article[data-account]");
    const d = document.documentElement;
    const shown = (e) => e !== null && e !== undefined && e.getClientRects().length > 0;
    const views = [...a.querySelectorAll("[data-view]")].filter((v) => !v.hidden).map((v) => v.dataset.view).join();
    const said = [...a.querySelectorAll("[data-said]")].filter(shown).map((v) => v.dataset.said).join();
    const refused = [...a.querySelectorAll("[data-problem]")].filter(shown).map((v) => v.textContent.replace(/\\s+/g, " ").trim()).join(" | ");`;
  const seen = async (step, view, also = "true") => {
    const code = (fail) => `${SEEN}
      const ok = views === ${j(view)} && d.lang === ${j(lang)} && innerWidth === ${width} && d.scrollWidth <= d.clientWidth && (${also});
      return ok ? true : ${fail};`;
    const got = await page.waitFor(code("null"), wait);
    check(step, got ?? await page.eval(code(`{ views, said, refused, width: d.clientWidth, scroll: d.scrollWidth, at: location.href }`)));
    return got === true;
  };
  const send = (form, values = {}) => page.eval(`const form = document.querySelector('form[data-form="${form}"]');
    for (const [name, value] of Object.entries(${j(values)})) {
      const field = form.elements[name];
      if (typeof value === "boolean") field.checked = value; else field.value = value;
    }
    form.querySelector('button[type="submit"]').click(); return true;`);
  const to = (view) => page.eval(`[...document.querySelectorAll('[data-to="${view}"]')]
    .find((b) => b.getClientRects().length > 0).click(); return true;`);
  const open = async (url) => {
    await page.go("about:blank");
    await page.go(url);
  };
  // Отказ страницы читается с обычными пробелами: неразрывные — туда же.
  const plain = (words) => words.replace(/\s+/g, " ");
  const problem = (words) => `refused === ${j(plain(words))}`;

  // Снимок вида — для глазного прогона (`account-run.mjs --shots`).
  const shot = async (name) => {
    if (shots !== null) await page.shot(`${shots}/${name}.png`);
  };

  await page.emulate(width);
  // Снимок — всей страницы без прокрутки: блок, который выплывает по ней, и
  // подвал были бы на нём пустыми.
  if (shots !== null) await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await open(`${origin}${at}`);
  await page.eval(`localStorage.clear(); return true;`);
  await open(`${origin}${at}`);

  // Невошедший: вход и новая учётная запись, пункт меню открыт, без «вход
  // закончился».
  await seen("вход и новая учётная запись, пункт меню — «Войти» — открыт", "out",
    `said === "" && refused === "" && document.querySelector("h1").textContent === ${j(w("AccountTitle"))}
      && document.querySelector('nav.menu a[aria-current="page"]')?.textContent.trim() === ${j(w("AccountSignIn"))}
      && a.querySelectorAll("form[data-form=login], form[data-form=register]").length === 2`);
  await shot("1-out");
  await send("login", { email, password: PASSWORD });
  const wrong = [w("AccountWrong"), w("AccountLetterAgain")];
  // Кнопка в отказе — без пробела от слов: текст узлов сложен подряд.
  const wrongText = problem(wrong.join(""));
  await seen("почты нет — «почта или пароль неверны» с подсказкой подтвердить почту", "out", wrongText);
  await shot("2-wrong");

  // Регистрация: свои проверки страницы — без запроса, потом письмо.
  await send("register", { email, password: "короткий", accept: true });
  await seen("пароль короче 10 знаков — словами", "out", problem(w("AccountPasswordShort", "10", "128")));
  await send("register", { email, password: PASSWORD, accept: false });
  await seen("без согласия с политикой — словами", "out", problem(w("AccountConsentMissing")));
  await page.eval(`document.querySelector('form[data-form="register"] [data-reveal]').click(); return true;`);
  check("«Показать пароль» показывает и прячет", await page.eval(`
    const form = document.querySelector('form[data-form="register"]');
    const first = form.elements.password.type;
    form.querySelector("[data-reveal]").click();
    return first === "text" && form.elements.password.type === "password" ? true : { first };`));
  await send("register", { email, password: PASSWORD, accept: true });
  await seen("регистрация — «письмо отправлено» на почту, пароля на странице не осталось", "sent",
    `shown(a.querySelector('[data-view="sent"] [data-mail]')) && a.querySelector('[data-view="sent"] [data-mail]').textContent === ${j(email)}
      && [...a.querySelectorAll("[data-password]")].every((f) => f.value === "" && f.type === "password")
      && document.activeElement === a.querySelector('[data-view="sent"] h2')`);
  await shot("3-sent");
  const link = await backend.letter("confirm", email);
  check("письмо — со ссылкой на страницу своего языка", (link ?? "").startsWith(`${origin}${at}#confirm=`), link?.replace(/=.*/, "=…"));

  // Вход до подтверждения — во всём как неверный пароль.
  await to("out");
  await send("login", { email, password: PASSWORD });
  await seen("вход до подтверждения — те же слова, что у неверного пароля", "out", wrongText);
  await to("again");
  await seen("«отправить письмо снова» — без входа, почта уже вписана", "again",
    `a.querySelector('form[data-form="again"]').elements.email.value === ${j(email)} && said === ""`);
  await send("again");
  await seen("«отправить снова» — «если ждёт подтверждения, письмо отправлено»", "again", `said === "again"`);
  await shot("4-again");

  // Ссылка письма: сама ничего не подтверждает, токена в адресе не остаётся.
  await open(link);
  await seen("ссылка письма — вопрос, а не подтверждение; токен из адреса ушёл, а языку страницы достался", "confirm",
    `location.hash === "" && [...document.querySelectorAll(".langs a[hreflang]")].every((l) => l.hash.startsWith("#confirm="))`);
  check("открытая ссылка почты не подтвердила", (await backend.confirmed(email)) === false);
  await shot("5-confirm");
  await send("confirm");
  await seen("почта подтверждена — ко входу", "out",
    `said === "confirmed" && [...document.querySelectorAll(".langs a[hreflang]")].every((l) => l.hash === "")`);
  check("почта подтверждена в базе", (await backend.confirmed(email)) === true);
  await open(link);
  await seen("та же ссылка второй раз — снова вопрос", "confirm");
  await send("confirm");
  await seen("потраченная ссылка — словами, с «отправить снова» и «ко входу»", "confirm",
    `refused.startsWith(${j(plain(w("AccountConfirmDead", "24")))}) && refused.includes(${j(w("AccountLetterAgain"))})`);
  await shot("6-dead");

  // Вход.
  await to("out");
  await send("login", { email, password: PASSWORD });
  await seen("вход — «Мои покупки», пусто словами, почта вошедшего", "in",
    `shown(a.querySelector("[data-empty]")) && a.querySelector(".who [data-user]").textContent === ${j(email)} && said === ""
      && a.querySelector('form[data-form="browser"]').hidden`);
  await shot("7-empty");

  // Заказы этого браузера: свой — добавляется, чужой и пропавший — словами.
  const mine = await backend.order({ plan: "pro", seats: 25, tin: TIN, paid: true });
  const foreign = await backend.order({ plan: "standard", seats: null, tin: TIN, paid: true, email: "other@example.com" });
  await page.eval(`localStorage.setItem("kvartik.orders", ${j(JSON.stringify([
    { id: mine, tin: TIN, plan: "pro", seats: 25 },
    { id: foreign, tin: TIN, plan: "standard", seats: null },
    { id: "f".repeat(32), tin: TIN, plan: "standard", seats: null },
  ]))}); return true;`);
  await page.reload();
  await seen("вошёл и после перезагрузки; заказы браузера, которых нет в учётной записи, — числом", "in",
    `shown(a.querySelector("[data-count]")) && a.querySelector("[data-count]").textContent === "3"`);
  await shot("8-browser");
  await send("browser");
  await seen("«Добавить заказы этого браузера» — свой лёг, заказ другой учётной записи — словами, и больше не предлагаются", "in",
    `said === "taken" && a.querySelectorAll(".purchase").length === 1 && a.querySelector('form[data-form="browser"]').hidden`);
  const price = lang === "en" ? "AMD 300,000" : "300 000 ֏";
  check("покупка — ключ, тариф, места, сумма, день, состояние, начало номера и чек", await page.eval(`
    const text = (e) => (e?.textContent ?? "").replace(/\\s+/g, " ").trim();
    const card = document.querySelector(".purchase");
    const shown = (e) => e !== null && e.getClientRects().length > 0;
    const link = card.querySelector("[data-open]");
    const state = [...card.querySelectorAll("[data-state]")].filter(shown).map(text).join();
    const line = text(card.querySelector(".hint"));
    const ok = link.getAttribute("href") === ${j(`${root(lang)}buy/order/#${mine}`)} && text(link).includes("25") && text(link).includes(${j(TIN)})
      && state === ${j(w("AccountStatePaid"))} && line.includes(${j(mine.slice(0, 8))}) && !line.includes(${j(mine.slice(0, 9))})
      && line.endsWith(${j(price)}) && ${lang === "en" ? "/[A-Z][a-z]{2} \\d{1,2}, \\d{4}/" : "/\\d\\d\\.\\d\\d\\.\\d{4}/"}.test(line)
      && text(card.querySelector("[data-key]")) === ${j(KEY)} && shown(card.querySelector("[data-copy]"))
      && card.querySelector("[data-receipt]").href === ${j(RECEIPT)} && card.querySelector("[data-pdf]").href === ${j(`${RECEIPT}/pdf`)}
      && !shown(card.querySelector("[data-receipt-wait]")) && !shown(card.querySelector("[data-key-there]"));
    return ok ? true : { state, line, link: text(link), key: text(card.querySelector("[data-key]")) };`));
  await shot("9-purchases");

  // Страница заказа: заказ вошедшего, ещё не добавленный и чужой.
  const later = await backend.order({ plan: "standard", seats: null, tin: TIN, paid: true });
  const order = (id) => `${origin}${root(lang)}buy/order/#${id}`;
  const BLOCK = `const box = document.querySelector("[data-account-order]");
    const paid = !document.querySelector('[data-show="paid"]').hidden;
    const says = [...box.querySelectorAll("[data-say]")].filter((s) => !s.hidden).map((s) => s.dataset.say).join();
    const refused = [...box.querySelectorAll("[data-problem]")].filter((s) => !s.hidden).map((s) => s.textContent).join();
    const d = document.documentElement;`;
  const block = async (step, view, refused = "") => {
    const code = (fail) => `${BLOCK} return paid && box.getClientRects().length > 0 && says === ${j(view)} && refused === ${j(refused)}
      && d.scrollWidth <= d.clientWidth ? true : ${fail};`;
    check(step, (await page.waitFor(code("null"), wait)) ?? await page.eval(code("{ paid, says, refused, shown: box.getClientRects().length, scroll: d.scrollWidth }")));
  };
  await open(order(mine));
  await block("страница заказа из учётной записи — «в «Моих покупках»»", "in");
  await open(order(later));
  await block("страница другого своего заказа — «Добавить к учётной записи»", "add");
  await shot("10-order-add");
  await page.eval(`document.querySelector("[data-attach]").click(); return true;`);
  await block("добавлен по номеру — «в «Моих покупках»»", "in");
  await shot("10b-order-in");
  await open(order(foreign));
  await block("заказ другой учётной записи — кнопка", "add");
  await page.eval(`document.querySelector("[data-attach]").click(); return true;`);
  await block("и отказ словами", "add", w("AccountTaken"));
  await shot("11-order-taken");
  await open(order("f".repeat(32)));
  check("заказа нет — блока учётной записи на странице нет", await page.waitFor(`
    return !document.querySelector('[data-show="none"]').hidden
      && document.querySelector("[data-account-order]").getClientRects().length === 0 ? true : null;`, wait));

  // «Купить» вошедшего.
  const buying = async (step, signed) => {
    const code = (fail) => `const box = document.querySelector("[data-account-buy]");
      const shown = [...box.querySelectorAll("a")].filter((l) => l.getClientRects().length > 0);
      const note = !document.querySelector("[data-account-note]").hidden;
      const d = document.documentElement;
      return shown.length === 1 && shown[0].textContent.trim() === ${j(w(signed ? "AccountPurchases" : "AccountSignIn"))}
        && shown[0].getAttribute("href") === ${j(at)} && note === ${signed} && d.scrollWidth <= d.clientWidth
        ? true : ${fail};`;
    check(step, (await page.waitFor(code("null"), wait)) ?? await page.eval(code("{ shown: shown.map((l) => l.textContent), note, scroll: d.scrollWidth }")));
  };
  await open(`${origin}${root(lang)}buy/`);
  await buying("«Купить» вошедшего — «Мои покупки» и слова, что заказ ляжет туда", true);
  await shot("12-buy-in");

  // Покупка, открытая из «Моих покупок», до выхода лежит в «Заказах этого
  // браузера», как любой открытый заказ, а купленная здесь — лежала и так.
  const kept = () => page.eval(`return JSON.parse(localStorage.getItem("kvartik.orders") ?? "[]").map((one) => one.id).join();`);
  await page.eval(`localStorage.setItem("kvartik.orders", ${j(JSON.stringify([{ id: mine, tin: TIN, plan: "pro", seats: 25 }]))}); return true;`);
  await open(order(later));
  await block("покупка, открытая из «Моих покупок»", "in");
  check("она легла в заказы этого браузера", (await kept()) === `${later},${mine}`, await kept());

  // Отметку входа браузер стёр, а cookie жива: взялся за форму — узнал.
  await page.eval(`localStorage.removeItem("kvartik.signed"); return true;`);
  await open(`${origin}${root(lang)}buy/`);
  await buying("«Купить» без отметки входа — «Войти»", false);
  await page.eval(`document.getElementById("order").dispatchEvent(new FocusEvent("focusin", { bubbles: true })); return true;`);
  await buying("взялись за форму — «заказ ляжет в «Мои покупки»», как решит сервер", true);

  // Выход.
  await open(`${origin}${at}`);
  await seen("«Мои покупки» — уже два заказа, новый первым", "in", `a.querySelectorAll(".purchase").length === 2
    && a.querySelector(".purchase [data-number]").textContent === ${j(later.slice(0, 8))}`);
  await send("logout");
  await seen("выход — вход и новая учётная запись, покупок на странице нет", "out",
    `said === "" && a.querySelectorAll(".purchase").length === 0 && localStorage.getItem("kvartik.signed") === null
      && [...a.querySelectorAll("[data-user]")].every((slot) => (slot.value ?? slot.textContent) === "")
      && [...a.querySelectorAll("input[name=email]")].every((field) => field.value === "")`);
  check("после выхода в браузере — только заказ, купленный здесь, а открытый из «Моих покупок» ушёл",
    (await kept()) === mine && (await page.eval(`return localStorage.getItem("kvartik.visited");`)) === null, await kept());
  await open(`${origin}${root(lang)}buy/`);
  await buying("«Купить» после выхода — «Войти», без слов о заказе", false);
  await shot("13-buy-out");
  await open(order(mine));
  await block("страница заказа невошедшего — «Войти» и зачем", "out");
  await shot("14-order-out");

  // Сброс пароля.
  await open(`${origin}${at}`);
  await seen("вход снова", "out");
  await page.eval(`document.querySelector('form[data-form="login"]').elements.email.value = ${j(email)}; return true;`);
  await to("forgot");
  await seen("«Забыли пароль?» — почта уже вписана", "forgot",
    `a.querySelector('form[data-form="forgot"]').elements.email.value === ${j(email)}`);
  await send("forgot");
  await seen("ссылка сброса — «если такая есть, письмо отправлено»", "forgot", `said === "forgot"`);
  await shot("15-forgot");
  const resetLink = await backend.letter("reset", email);
  await open(resetLink);
  await seen("ссылка сброса — новый пароль, токена в адресе нет", "reset", `location.hash === ""`);
  await send("reset", { password: "короткий" });
  await seen("короткий новый пароль — словами", "reset", problem(w("AccountPasswordShort", "10", "128")));
  await shot("16-reset");
  await send("reset", { password: NEW_PASSWORD });
  await seen("пароль сменён — ко входу", "out", `said === "reset"`);
  await open(resetLink);
  await seen("та же ссылка сброса — снова форма", "reset");
  await send("reset", { password: LAST_PASSWORD });
  await seen("потраченная ссылка сброса — словами", "reset", `refused.startsWith(${j(plain(w("AccountResetDead")))})`);
  await open(`${origin}${at}`);
  await seen("после сброса — вход", "out");
  await send("login", { email, password: PASSWORD });
  await seen("прежний пароль после сброса не подходит", "out", wrongText);
  await send("login", { email, password: NEW_PASSWORD });
  await seen("новый — подходит, покупки на месте", "in", `a.querySelectorAll(".purchase").length === 2`);
  // Вышли в другой вкладке: сессии нет, отметки тоже, а сюда пришло событие.
  await page.eval(`await fetch("/api/account/logout", { method: "POST", headers: { "Content-Type": "application/json" }, body: "{}" });
    localStorage.removeItem("kvartik.signed");
    dispatchEvent(new StorageEvent("storage", { key: "kvartik.signed", oldValue: "1", newValue: null })); return true;`);
  await seen("вышли в другой вкладке — покупок нет и в этой", "out", `a.querySelectorAll(".purchase").length === 0`);
  await send("login", { email, password: NEW_PASSWORD });
  await seen("и вход снова", "in", `a.querySelectorAll(".purchase").length === 2`);

  // Заказы этого браузера и конец входа (решение человека 2026-12-22): «mine»
  // куплен без входа и добавлен потом — он остаётся всегда; купленный после
  // входа и открытый из «Моих покупок» уходят и с «Выйти», и когда сессия
  // кончилась сама. Заказ — настоящей формой «Купить» до страницы банка.
  let bought = 0;
  const buys = async () => {
    bought += 1;
    const tin = String(10_000_000 + bought * 10 + ["hy", "ru", "en"].indexOf(lang));
    await open(`${origin}${root(lang)}buy/`);
    await page.waitFor(`return !document.getElementById("order").hidden && !document.querySelector("[data-account-buy] [data-in]").hidden ? true : null;`, wait);
    await page.eval(`const form = document.getElementById("order");
      form.elements.tin.value = ${j(tin)};
      form.elements.tin.dispatchEvent(new Event("input", { bubbles: true }));
      form.elements.accept.checked = true;
      form.requestSubmit(); return true;`);
    await page.waitFor(`return !document.querySelector("[data-confirm]").hidden ? true : null;`, wait);
    await page.eval(`document.querySelector("[data-confirm-yes]").click(); return true;`);
    const left = await page.waitFor(`return location.origin === ${j(BANK)} ? true : null;`, wait);
    await open(`${origin}${root(lang)}buy/`);
    const id = (await kept()).split(",")[0];
    check(`покупка ${bought} после входа — до страницы банка, заказ — в заказах этого браузера`, left === true && /^[0-9a-f]{32}$/.test(id) && id !== mine, await kept());
    return id;
  };
  // Что лежит в записи и что показывает «Купить» — одно и то же, без
  // перезагрузки; `signed` — вошедший ли на ней.
  const listed = async (step, ids, signed) => {
    const code = (fail) => `const links = [...document.querySelectorAll(".mine li a")].map((a) => a.hash.slice(1)).join();
      const stored = JSON.parse(localStorage.getItem("kvartik.orders") ?? "[]").map((one) => one.id).join();
      const inside = !document.querySelector("[data-account-buy] [data-in]").hidden;
      const empty = !document.querySelector(".mine [data-empty]").hidden;
      return links === ${j(ids.join())} && stored === links && inside === ${signed} && empty === ${ids.length === 0} ? true : ${fail};`;
    check(step, (await page.waitFor(code("null"), wait)) ?? await page.eval(code("{ links, stored, inside, empty }")));
  };
  const enter = async () => {
    await open(`${origin}${at}`);
    await seen(`вход ${bought} раз для заказов браузера`, "out");
    await send("login", { email, password: NEW_PASSWORD });
    await seen(`вошёл ${bought}`, "in");
  };
  const first = await buys();
  await open(order(later));
  await block("покупка с другого устройства, открытая из «Моих покупок», — снова в браузере", "in");
  await open(`${origin}${root(lang)}buy/`);
  await listed("вошедший видит все три: открытый, купленный после входа и купленный без входа", [later, first, mine], true);
  await open(`${origin}${at}`);
  await seen("купленный после входа — в «Моих покупках»", "in", `a.querySelectorAll(".purchase").length === 3`);
  await send("logout");
  await seen("«Выйти» после покупки", "out");
  await open(`${origin}${root(lang)}buy/`);
  await listed("после «Выйти» — только купленный без входа", [mine], false);
  await shot("13b-buy-kept");
  await enter();
  const second = await buys();
  await backend.expire(email);
  await open(`${origin}${root(lang)}buy/`);
  await listed("сессия кончилась — на «Купить» остался только купленный без входа, без перезагрузки", [mine], false);
  await enter();
  const third = await buys();
  await backend.expire(email);
  await open(order(third));
  check("сессия кончилась — страница купленного после входа заказа открывается, а в браузере его больше нет", await page.waitFor(`
    const box = document.querySelector("[data-account-order]");
    const shown = [...document.querySelectorAll('[data-show="waiting"], [data-show="paid"]')].some((one) => !one.hidden);
    const says = [...box.querySelectorAll("[data-say]")].filter((s) => !s.hidden).map((s) => s.dataset.say).join();
    const stored = JSON.parse(localStorage.getItem("kvartik.orders") ?? "[]").map((one) => one.id).join();
    return shown && says === "out" && stored === ${j(mine)} ? true : null;`, wait) === true, await kept());
  // Открытый из «Моих покупок», а сессия кончилась до открытия или после.
  await enter();
  await open(order(later));
  await block("покупка открыта вошедшим", "in");
  await backend.expire(email);
  await open(order(later));
  await block("та же страница, когда сессия кончилась", "out");
  check("открытого из «Моих покупок» в браузере больше нет", (await kept()) === mine, await kept());
  // Вышли в другой вкладке, пока страница заказа ждала свой первый ответ:
  // он приходит позже и запоминает заказ, а тот уже ушёл.
  await enter();
  await open(order(later));
  await block("страница заказа, а вкладка рядом выходит", "in");
  const elsewhere = (left) => page.eval(`await fetch("/api/account/logout", { method: "POST", headers: { "Content-Type": "application/json" }, body: "{}" });
    localStorage.setItem("kvartik.orders", JSON.stringify(${j(left)}));
    localStorage.removeItem("kvartik.visited"); localStorage.removeItem("kvartik.signed");
    dispatchEvent(new StorageEvent("storage", { key: "kvartik.signed", oldValue: "1", newValue: null }));
    const late = { id: ${j(later)}, tin: ${j(TIN)}, plan: "standard", seats: null };
    remember(late);
    document.querySelector("article[data-order]").dispatchEvent(new Event("remembered"));
    return JSON.parse(localStorage.getItem("kvartik.orders")).map((one) => one.id).join();`);
  const own = { id: mine, tin: TIN, plan: "pro", seats: 25 };
  const after = await elsewhere([own]);
  check("вышли в другой вкладке — запоздавший ответ заказа в браузер не возвращает", after === mine, after);
  // Удаление послано, а ответа нет. Учётная запись на месте — «Выйти» уносит
  // купленное после входа, как всегда; её уже нет — купленное здесь остаётся.
  await enter();
  const fourth = await buys();
  const deaf = (...paths) => page.eval(`window.real ??= window.fetch;
    window.fetch = (url, init) => (${j(paths)}.some((path) => String(url).endsWith(path)) ? Promise.reject(new TypeError("нет сети")) : window.real(url, init));
    return true;`);
  const unsure = () => page.eval(`return localStorage.getItem("kvartik.erasing") === "1";`);
  await open(`${origin}${at}`);
  await seen("удаление без ответа: вошёл", "in");
  await deaf("/delete");
  await send("delete", { password: NEW_PASSWORD });
  await seen("удаление без ответа — отказ словами, страница та же", "in", problem(w("AccountOther")));
  check("вход жив — учётная запись есть, и удаление забыто", (await unsure()) === false);
  await deaf("/delete", "/me");
  await send("delete", { password: NEW_PASSWORD });
  await seen("и второй раз без сети", "in", problem(w("AccountOther")));
  check("нет и ответа о входе — удаление помнится", (await unsure()) === true);
  await deaf();
  await send("logout");
  await seen("«Выйти» после удаления без ответа", "out");
  check("учётная запись была на месте — купленное после входа ушло", (await kept()) === mine && (await unsure()) === false, await kept());
  await enter();
  await deaf("/delete");
  await backend.expire(email);
  await send("delete", { password: NEW_PASSWORD });
  await seen("удалена, а ответ пропал — «удалена» словами", "deleted");
  const all = [fourth, third, second, first, mine];
  check("и купленное здесь вернулось в заказы браузера", (await kept()) === all.join(), await kept());
  // Учётная запись этого прогона на самом деле есть: вошли снова, а записи
  // браузера — как до удаления.
  const restore = async () => {
    await enter();
    const list = all.map((id) => (id === mine ? own : { id, tin: TIN, plan: "standard", seats: null }));
    await page.eval(`localStorage.setItem("kvartik.bought", ${j(JSON.stringify(all.slice(0, 4).map((id) => id.slice(0, 8))))});
      localStorage.setItem("kvartik.orders", ${j(JSON.stringify(list))}); return true;`);
  };
  await restore();
  await page.eval(`localStorage.setItem("kvartik.erasing", "1"); return true;`);
  await backend.expire(email);
  await open(order(fourth));
  check("удалена, а узнала об этом страница купленного здесь заказа — он в браузере остаётся", await page.waitFor(`
    const box = document.querySelector("[data-account-order]");
    const shown = [...document.querySelectorAll('[data-show="waiting"], [data-show="paid"]')].some((one) => !one.hidden);
    const says = [...box.querySelectorAll("[data-say]")].filter((s) => !s.hidden).map((s) => s.dataset.say).join();
    const stored = JSON.parse(localStorage.getItem("kvartik.orders") ?? "[]").map((one) => one.id);
    return shown && says === "out" && stored.includes(${j(fourth)}) && stored.length === 5 ? true : null;`, wait) === true, await kept());
  await page.eval(`document.querySelector("article[data-order]").dispatchEvent(new Event("remembered")); return true;`);
  check("и ответ о заказе, пришедший позже, его не убирает", (await kept()).split(",").includes(fourth), await kept());
  await restore();
  await page.eval(`localStorage.setItem("kvartik.erasing", "1"); return true;`);
  await backend.expire(email);
  await open(`${origin}${at}`);
  await seen("удалена, а узнала об этом страница учётной записи", "out");
  check("купленное здесь в браузере осталось", (await kept()).split(",").length === 5 && (await unsure()) === false, await kept());
  await restore();
  await open(order(later));
  await block("перед удалением: открыт заказ с другого устройства", "in");
  await open(`${origin}${at}`);
  await seen("перед удалением — вошёл", "in");

  // Смена пароля и удаление.
  await send("change", { current: PASSWORD, password: LAST_PASSWORD });
  await seen("смена с неверным нынешним паролем — словами", "in", problem(w("AccountPasswordWrong")));
  await send("change", { current: NEW_PASSWORD, password: LAST_PASSWORD });
  await seen("пароль сменён, вход остался", "in", `said === "changed" && refused === ""`);
  await shot("17-changed");
  await send("delete", { password: NEW_PASSWORD });
  await seen("удаление прежним паролем — отказ словами", "in", problem(w("AccountPasswordWrong")));
  await send("delete", { password: LAST_PASSWORD });
  await seen("удалена — словами, покупок на странице нет", "deleted",
    `a.querySelectorAll(".purchase").length === 0 && localStorage.getItem("kvartik.signed") === null`);
  await shot("18-deleted");
  await open(`${origin}${root(lang)}buy/`);
  await listed("после удаления учётной записи в браузере — всё, что куплено в нём, и ушедшее с прошлым выходом тоже; открытого с другого устройства нет",
    [fourth, third, second, first, mine], false);
  check("после удаления — ни отметки входа, ни его заказов",
    await page.eval(`return ["kvartik.signed", "kvartik.visited", "kvartik.bought", "kvartik.erasing"].every((name) => localStorage.getItem(name) === null);`));
  await open(`${origin}${at}`);
  await seen("после удаления — вход, без «вход закончился»", "out", `said === ""`);
  await send("login", { email, password: LAST_PASSWORD });
  await seen("вход удалённой — как у любой неизвестной почты", "out", wrongText);
  check("заказ удалённой учётной записи у продавца остался — его страница открывает ключ", await (async () => {
    await open(order(mine));
    return page.waitFor(`return !document.querySelector('[data-show="paid"]').hidden
      && document.querySelector("article[data-order] [data-key]").textContent === ${j(KEY)} ? true : null;`, wait);
  })());
}
