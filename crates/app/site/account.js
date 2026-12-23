// Учётная запись покупателя (задача 179, сессия 2) — скрипт страницы
// `/account/`, а на «Купить» и странице заказа — то, что видит вошедший.
// Подключается только на сайте, где учётная запись включена
// (crates/sw/src/landing/account.rs): пока она выключена, страницы сайта
// и их скрипт — те же байт в байт.
//
// Идёт после `landing.js` (оба — `defer`, по порядку разметки) и берёт у него
// `remembered`, `described`, `receiptFor`, `ORDER_ID`, `ORDERS_KEY`
// и `KEPT_ORDERS`: обычные скрипты страницы делят имена верхнего уровня. Свои
// имена — в блоке: одноимённое с `landing.js` остановило бы весь файл.
//
// Слов здесь нет: всё, что видит человек, — в разметке на его языке, а скрипт
// показывает нужный вид (`data-view`), сообщение (`data-said`) и отказ
// (`data-problem` — коды ответов функции сайта) и вставляет текстом почту,
// день, сумму, номер и ключ. Данных программы он не читает и не шлёт.
{
  // Был ли здесь вход: сама сессия — в cookie, которой скрипт не видит
  // (`HttpOnly`). По этой отметке «Купить» и страница заказа спрашивают
  // функцию, только когда вход мог быть, а у остальных запроса нет. Данных
  // в ней нет. Хранить сайту запрещено — спрашиваем всегда.
  const SIGNED = "kvartik.signed";
  const signedHere = () => {
    try {
      return localStorage.getItem(SIGNED) === "1";
    } catch {
      return true;
    }
  };
  // «Заказы этого браузера» (`landing.js`, `remember`) остаются и после
  // выхода, и на чужом компьютере их ключи открыл бы следующий человек (ревью
  // 0.0.303). Поэтому заказы, которые есть в учётной записи, уходят из них
  // вместе со входом — «Выйти» или конец сессии (решение человека
  // 2026-12-22): открытые из «Моих покупок», которых до открытия там не было
  // (`VISITED`, номера), и купленные в этом браузере после входа (`BOUGHT`).
  // Купленные без входа остаются, и добавленные потом к учётной записи — тоже.
  // Учётную запись удалили — в браузере остаются все купленные в нём: другого
  // списка у покупателя уже нет. Поэтому `BOUGHT` живёт и после выхода, а
  // в нём — только первые знаки номеров, те же, что на странице: доступа
  // к ключу они не дают.
  const VISITED = "kvartik.visited";
  const BOUGHT = "kvartik.bought";
  const NOTED = 5 * KEPT_ORDERS;
  const brief = (id) => id.slice(0, 8);
  const noted = (record) => {
    try {
      const list = JSON.parse(localStorage.getItem(record) ?? "[]");
      return Array.isArray(list) ? list.filter((one) => /^[0-9a-f]{8,32}$/.test(one)) : [];
    } catch {
      return [];
    }
  };
  const note = (record, value, on) => {
    try {
      const rest = noted(record).filter((other) => other !== value);
      localStorage.setItem(record, JSON.stringify(on ? [...rest, value].slice(-NOTED) : rest));
    } catch {
      // Хранить запрещено — не запомнился и сам заказ.
    }
  };
  const boughtHere = (id) => noted(BOUGHT).includes(brief(id));
  // Уходит ли заказ вместе со входом.
  const leaves = (id) => noted(VISITED).includes(id) || boughtHere(id);
  // Заказы этого браузера — новым списком. Своей вкладке браузер о записи не
  // говорит, и список «Купить» на этой странице узнаёт о ней отсюда.
  const keep = (list) => {
    localStorage.setItem(ORDERS_KEY, JSON.stringify(list));
    dispatchEvent(new StorageEvent("storage", { key: ORDERS_KEY }));
  };
  // Удаление учётной записи послано, а чем кончилось, неизвестно (сеть
  // пропала): «не вошёл» после него — это она удалена, а не конец сессии.
  const ERASING = "kvartik.erasing";
  const unsure = () => {
    try {
      return localStorage.getItem(ERASING) !== null;
    } catch {
      return false;
    }
  };
  const erasing = (on) => {
    try {
      if (on) localStorage.setItem(ERASING, "1");
      else localStorage.removeItem(ERASING);
    } catch {
      // Хранить запрещено — хранить было нечего.
    }
  };
  // Учётная запись удалена в этом браузере: страница заказа, открытая рядом,
  // не зовёт войти в неё за ключом. Снимает отметку следующий вход.
  const ERASED = "kvartik.erased";
  const erasedHere = () => {
    try {
      return localStorage.getItem(ERASED) !== null;
    } catch {
      return false;
    }
  };
  const mark = (on, erased = unsure()) => {
    try {
      if (on) {
        localStorage.setItem(SIGNED, "1");
        localStorage.removeItem(ERASED);
        erasing(false);
        return;
      }
      if (erased) localStorage.setItem(ERASED, "1");
      const gone = erased ? noted(VISITED).filter((id) => !boughtHere(id)) : null;
      const kept = remembered();
      const left = kept.filter(({ id }) => (erased ? !gone.includes(id) : !leaves(id)));
      if (left.length !== kept.length) keep(left);
      // Отметка — последней: по ней другие вкладки узнают о выходе, и записи
      // к этому часу уже новые.
      for (const record of [VISITED, ERASING, ...(erased ? [BOUGHT] : []), SIGNED]) localStorage.removeItem(record);
    } catch {
      // Не запомнилось — страницы спросят функцию.
    }
  };

  // Вопрос функции сайта: код ответа и его тело; без сети — код 0. Сессию
  // шлёт сам браузер, и ответ нигде не остаётся (`no-store`).
  const call = async (name, body) => {
    try {
      const response = await fetch(`/api/account/${name}`, body === undefined ? { cache: "no-store" } : {
        method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body), cache: "no-store",
      });
      return { status: response.status, answer: await response.json().catch(() => ({})) };
    } catch {
      return { status: 0, answer: {} };
    }
  };
  const refusal = ({ answer }) => (typeof answer?.error === "string" ? answer.error : "other");
  // Отказ `data-problem` с кодом `code` (`|` — несколько кодов), иначе —
  // `other`; `null` — ни одного.
  const problem = (box, code) => {
    const all = [...box.querySelectorAll("[data-problem]")];
    const target = code === null ? null
      : all.find((one) => one.dataset.problem.split("|").includes(code)) ?? all.find((one) => one.dataset.problem === "other");
    for (const one of all) one.hidden = one !== target;
  };

  const account = document.querySelector("article[data-account]");
  if (account) {
    const { lang, group, privacy } = account.dataset;
    const MIN_PASSWORD = Number(account.dataset.min);
    const forms = Object.fromEntries([...account.querySelectorAll("form[data-form]")].map((form) => [form.dataset.form, form]));
    // Токен из ссылки письма: в памяти страницы, а не в адресе.
    let token = null;
    // Страница на другом языке получает ссылку письма с собой.
    const carry = (hash) => {
      for (const other of document.querySelectorAll(".langs a[hreflang]")) other.hash = hash;
    };

    const say = (name) => {
      for (const one of account.querySelectorAll("[data-said]")) one.hidden = one.dataset.said !== name;
    };
    // Вид — один из `data-view`; отказы прежнего гаснут, а пароли в формах не
    // остаются. Сменил вид человек — фокус на заголовок нового: нажатой
    // кнопки на странице уже нет.
    const view = (name, said = null, focus = true) => {
      if (name !== "confirm" && name !== "reset" && token !== null) {
        token = null;
        carry("");
      }
      for (const form of Object.values(forms)) {
        for (const field of form.querySelectorAll("[data-password]")) {
          field.value = "";
          field.type = "password";
        }
        for (const reveal of form.querySelectorAll("[data-reveal]")) reveal.checked = false;
        problem(form, null);
      }
      let open = null;
      for (const one of account.querySelectorAll("[data-view]")) {
        one.hidden = one.dataset.view !== name;
        if (!one.hidden) open = one;
      }
      say(said);
      if (focus) open?.querySelector("h2")?.focus();
    };
    const mail = (address) => {
      for (const slot of account.querySelectorAll("[data-mail]")) slot.textContent = address;
    };
    const list = account.querySelector("[data-purchases]");
    // Ко входу: ни покупок, ни почты прежнего вошедшего на странице нет.
    const out = (said, focus = true, erased = unsure()) => {
      mark(false, erased);
      list.replaceChildren();
      for (const form of Object.values(forms)) form.reset();
      for (const slot of account.querySelectorAll("strong[data-user]")) slot.textContent = "";
      view("out", said, focus);
    };

    // День заказа — по Еревану, в записи языка страницы: так же пишет даты
    // ядро (`i18n::date`).
    const day = (moment) => {
      const options = { timeZone: "Asia/Yerevan", year: "numeric" };
      if (lang === "en") return new Intl.DateTimeFormat("en-US", { ...options, month: "short", day: "numeric" }).format(moment);
      const parts = Object.fromEntries(new Intl.DateTimeFormat("en-GB", { ...options, month: "2-digit", day: "2-digit" })
        .formatToParts(moment).map(({ type, value }) => [type, value]));
      return `${parts.day}.${parts.month}.${parts.year}`;
    };
    // Сумма — в лумах, а цены ключей — целые драмы, не меньше пяти цифр;
    // разделитель разрядов и место знака валюты — из разметки (ядро,
    // `i18n::money`).
    const drams = (lumas) => String(Math.round(lumas / 100)).replace(/\B(?=(\d{3})+$)/g, group);
    const vcr = (address) => {
      try {
        return new URL(address).origin === "https://vcr.am";
      } catch {
        return false;
      }
    };

    // Состояния оплаты функции сайта (`STATES` в `_worker.js`) — плашками
    // `data-state`, теми же, что блоки страницы заказа (`landing.js`).
    const STATES = {
      new: "waiting", registered: "waiting", paid: "paid", failed: "failed", declined: "failed", cancelled: "failed",
      expired: "failed", refunded: "refunded", mismatch: "check", stale: "check",
    };
    const card = (one) => {
      const item = document.getElementById("purchase-card").content.cloneNode(true);
      const at = (name) => item.querySelector(`[data-${name}]`);
      const state = STATES[one.state] ?? "check";
      const link = at("open");
      // Атрибутом, а не `hash`: у ссылки из `<template>` документ без адреса.
      link.setAttribute("href", `${link.getAttribute("href")}#${one.id}`);
      link.replaceChildren(described("purchase", one));
      for (const tag of item.querySelectorAll("[data-state]")) tag.hidden = tag.dataset.state !== state;
      at("number").textContent = one.id.slice(0, 8);
      at("day").textContent = day(one.created);
      at("sum").textContent = drams(one.amount);
      if (state !== "paid") return item;
      const text = typeof one.key === "string" ? one.key : null;
      at("key-there").hidden = text !== null;
      at("has-key").hidden = text === null;
      at("test").hidden = one.test !== true;
      const field = at("key");
      field.textContent = text ?? "";
      const [copied, failed] = [at("copied"), at("copy-failed")];
      at("copy").addEventListener("click", () => {
        const done = (ok) => {
          copied.hidden = !ok;
          failed.hidden = ok;
          if (!ok) getSelection()?.selectAllChildren(field);
        };
        // В самом нажатии, до первого `await`: иначе браузер откажет.
        if (navigator.clipboard?.writeText) navigator.clipboard.writeText(field.textContent).then(() => done(true), () => done(false));
        else done(false);
      });
      receiptFor(item, one.buyer_tin);
      const linked = vcr(one.receipt?.url) && vcr(one.receipt?.pdf);
      const stuck = !linked && one.receipt_stuck === true;
      at("receipt-wait").hidden = linked || stuck;
      at("receipt-stuck").hidden = !stuck;
      at("receipts").hidden = !linked;
      if (linked) {
        at("receipt").href = one.receipt.url;
        at("pdf").href = one.receipt.pdf;
      }
      return item;
    };

    // Заказы этого браузера (`kvartik.orders`), которых в учётной записи нет.
    // Кому функция уже отказала, второй раз не предлагаются.
    const refused = new Set();
    let missing = [];
    // Покупки учётной записи — какими их показала страница.
    let purchases = [];

    // Вошёл ли человек, решает функция: `in`, `out` или `error`.
    const open = async (said, focus) => {
      const [me, orders] = await Promise.all([call("me"), call("orders")]);
      if (me.status === 401 || orders.status === 401) {
        out(said === null && signedHere() ? "ended" : null, focus);
        return "out";
      }
      if (me.status !== 200 || orders.status !== 200 || !Array.isArray(orders.answer.orders)) {
        view("error", null, false);
        return "error";
      }
      mark(true);
      for (const slot of account.querySelectorAll("[data-user]")) {
        if (slot instanceof HTMLInputElement) slot.value = me.answer.email;
        else slot.textContent = me.answer.email;
      }
      const all = orders.answer.orders.filter((one) => ORDER_ID.test(one?.id));
      purchases = all;
      list.replaceChildren(...all.map(card));
      account.querySelector("[data-empty]").hidden = all.length > 0;
      const here = new Set(all.map((one) => one.id));
      missing = remembered().filter((one) => !here.has(one.id) && !refused.has(one.id));
      forms.browser.hidden = missing.length === 0;
      forms.browser.querySelector("[data-count]").textContent = String(missing.length);
      view("in", said, focus);
      return "in";
    };

    // Форма: `act` шлёт её и возвращает код отказа или `null`. Второе нажатие,
    // пока ответа нет, не шлёт ничего.
    const busy = new Set();
    const submits = (name, act) => {
      const form = forms[name];
      const button = form.querySelector('button[type="submit"]');
      form.addEventListener("submit", async (event) => {
        event.preventDefault();
        if (busy.has(form)) return;
        // Отказ соседней формы — о прошлом действии: гаснет и он.
        for (const one of Object.values(forms)) problem(one, null);
        busy.add(form);
        button.disabled = true;
        const code = await act(form.elements);
        busy.delete(form);
        button.disabled = false;
        if (code === null) return;
        problem(form, code);
        // Выключенная кнопка фокус потеряла: вернуть, если его никто не взял.
        if (document.activeElement === document.body) button.focus();
      });
      form.querySelector("[data-reveal]")?.addEventListener("change", (event) => {
        for (const field of form.querySelectorAll("[data-password]")) field.type = event.target.checked ? "text" : "password";
      });
    };
    const address = (fields) => fields.email.value.trim();
    const short = (field) => [...field.value].length < MIN_PASSWORD;

    submits("login", async (fields) => {
      if (!address(fields).includes("@")) return "email";
      const result = await call("login", { email: address(fields), password: fields.password.value });
      if (result.status !== 200) return refusal(result);
      // Вход принят, а сессии нет — браузер не взял cookie: ко входу
      // с отказом, а не молча.
      return (await open(result.answer.leaked === true ? "leaked" : "", true)) === "out" ? "other" : null;
    });
    submits("register", async (fields) => {
      if (!address(fields).includes("@")) return "email";
      if (short(fields.password)) return "password";
      if (!fields.accept.checked) return "accept";
      const email = address(fields);
      const result = await call("register", { email, password: fields.password.value, lang, privacy });
      if (result.status !== 200) return refusal(result);
      mail(email);
      forms.again.elements.email.value = email;
      view("sent");
      return null;
    });
    // «Подтвердите снова» и «Забыли пароль?» — по почте, и ответ — один и тот
    // же для любой: слова — «если такая есть».
    for (const [name, path] of [["again", "confirm/again"], ["forgot", "reset"]]) {
      submits(name, async (fields) => {
        if (!address(fields).includes("@")) return "email";
        const email = address(fields);
        const result = await call(path, { email, lang });
        if (result.status !== 200) return refusal(result);
        mail(email);
        view(name, name);
        return null;
      });
    }
    submits("confirm", async () => {
      const result = await call("confirm", { token });
      if (result.status !== 200) return refusal(result);
      view("out", "confirmed");
      return null;
    });
    submits("reset", async (fields) => {
      if (short(fields.password)) return "password";
      const result = await call("reset/confirm", { token, password: fields.password.value });
      if (result.status !== 200) return refusal(result);
      erasing(false);
      // Сброс закончил все сессии, и сессию этого браузера — тоже.
      out("reset");
      return null;
    });
    // Удаление осталось без ответа — есть ли учётная запись, скажет вопрос
    // о входе: вошёл — есть, 401 — удалена, не ответил и он — неизвестно.
    const settled = async () => {
      if (!unsure()) return null;
      const { status } = await call("me");
      if (status === 200) erasing(false);
      return status;
    };
    // Отказ вошедшему: сессии больше нет — ко входу, иначе — словами формы.
    const inside = (result) => {
      if (result.status !== 401) return refusal(result);
      out("ended");
      return null;
    };
    submits("change", async (fields) => {
      if (short(fields.password)) return "password";
      const result = await call("password", { current: fields.current.value, password: fields.password.value });
      if (result.status !== 200) return inside(result);
      view("in", "changed", false);
      return null;
    });
    submits("delete", async (fields) => {
      const before = unsure();
      erasing(true);
      const result = await call("delete", { password: fields.password.value });
      if (result.status === 401) {
        // Вход кончился раньше этого запроса, если прошлый не пропал в пути.
        if (!before) erasing(false);
        return inside(result);
      }
      if (result.status !== 200) {
        // Функция отказала — учётная запись есть; не ответила — спросить.
        if (result.status !== 0 && result.status < 500) erasing(false);
        if ((await settled()) !== 401) return refusal(result);
      }
      // Купленное здесь и ушедшее с прошлым выходом — снова в «Заказы этого
      // браузера»: «Моих покупок» больше нет.
      const back = purchases.filter(({ id }) => boughtHere(id)).map(({ id, tin, plan, seats }) => ({ id, tin, plan, seats: seats ?? null }));
      const has = new Set(back.map(({ id }) => id));
      try {
        const visited = noted(VISITED);
        keep([...back, ...remembered().filter(({ id }) => !has.has(id) && !visited.includes(id))].slice(0, KEPT_ORDERS));
      } catch {
        // Хранить запрещено — и хранить было нечего.
      }
      out(null, false, true);
      view("deleted");
      return null;
    });
    submits("logout", async () => {
      await settled();
      const result = await call("logout", {});
      if (result.status !== 200) return refusal(result);
      out(null);
      return null;
    });
    submits("browser", async () => {
      let worst = null;
      for (const one of missing) {
        const result = await call("attach", { order: one.id });
        if (result.status === 200) continue;
        if (result.status === 401) return inside(result);
        const code = refusal(result);
        if (code === "taken" || code === "not found") refused.add(one.id);
        worst ??= code;
      }
      // Отказ — словами рядом со списком: сама форма могла уйти.
      const said = worst === null ? "added" : worst === "taken" ? "taken" : worst === "not found" ? "gone" : "other";
      await open(said, false);
      return null;
    });
    // Кнопки между видами невошедшего: набранная почта — с собой.
    for (const button of account.querySelectorAll("[data-to]")) {
      button.addEventListener("click", () => {
        const to = button.dataset.to;
        const typed = button.closest("form")?.elements.email?.value;
        if (typed && forms[to]) forms[to].elements.email.value = typed;
        view(to);
      });
    }

    // Ссылка письма — `#confirm=<токен>` и `#reset=<токен>`. Токен из адреса
    // уходит сразу: ни в истории, ни на снимке экрана его не будет. Сама
    // страница почты не подтверждает: ссылку открывают и проверки почтовых
    // программ.
    const start = async (focus) => {
      const link = /^#(confirm|reset)=(.+)$/.exec(location.hash);
      if (link) {
        carry(location.hash);
        token = link[2];
        history.replaceState(null, "", location.pathname + location.search);
        view(link[1], null, focus);
        return;
      }
      if (token !== null) return;
      view("loading", null, false);
      await open(null, focus);
    };
    addEventListener("hashchange", () => start(true));
    // Возвращённая «Назад» страница — та же, какой ушла (bfcache): вход мог
    // закончиться, а покупки — остаться на экране.
    addEventListener("pageshow", (event) => {
      if (event.persisted) start(false);
    });
    // Вышли в другой вкладке — покупки не остаются и в этой.
    addEventListener("storage", ({ key: record, newValue }) => {
      const signed = !account.querySelector('[data-view="in"]').hidden;
      if (signed && (record === null || (record === SIGNED && newValue === null))) start(false);
    });
    start(false);
  }

  // «Купить» у вошедшего: заказ ляжет в «Мои покупки» — это делает функция
  // сайта по сессии, — и рядом с «Мои заказы» вместо «Войти» — они.
  const buying = document.querySelector("[data-account-buy]");
  if (buying) {
    const signed = (on) => {
      buying.querySelector("[data-out]").hidden = on;
      buying.querySelector("[data-in]").hidden = !on;
      document.querySelector("[data-account-note]").hidden = !on;
    };
    const ask = async () => {
      const { status } = await call("me");
      if (status === 200) mark(true);
      if (status === 401) mark(false);
      signed(status === 200);
    };
    // Заказ лёг к учётной записи (`signed` в ответе функции) — в этом браузере
    // он до конца входа.
    document.getElementById("order").addEventListener("ordered", ({ detail }) => {
      if (detail.signed !== true) return;
      mark(true);
      note(BOUGHT, brief(detail.order), true);
    });
    // Отметки нет, а вход мог остаться: браузер стёр хранилище сайта, а cookie
    // живёт. Куда ляжет заказ, решает она, поэтому тот, кто взялся за форму,
    // узнаёт это до оплаты, — а у остальных вопроса функции нет.
    document.getElementById("order").addEventListener("focusin", ask, { once: true });
    const start = () => (signedHere() ? ask() : signed(false));
    addEventListener("pageshow", (event) => {
      if (event.persisted) start();
    });
    // Вошли или вышли в другой вкладке.
    addEventListener("storage", ({ key }) => {
      if (key === null || key === SIGNED) start();
    });
    start();
  }

  // Страница заказа: заказ, сделанный до входа, — к учётной записи по его
  // номеру (номер и есть доступ к ключу). У заказа, которого нет или который
  // сорвался, блок прячут стили (`account.css`).
  const block = document.querySelector("[data-account-order]");
  if (block) {
    const id = location.hash.slice(1);
    // «Как вернуться к ключу»: заказ учётной записи уходит из браузера вместе
    // с выходом, и «„Купить“ в этом браузере помнит» было бы неправдой, — у него
    // своя строка (`data-keep-account`), соседняя прячется. Купленный без входа
    // помнит и браузер — строка прежняя.
    // А когда неизвестно, где он, — вход кончился раньше, чем функция сказала,
    // чей заказ, или учётная запись удалена, — нет ни той, ни другой: остаются
    // адрес страницы и письмо продавцу.
    const keeps = document.querySelector("[data-keep-account]");
    const kept = (where) => {
      keeps.hidden = where !== "account";
      keeps.previousElementSibling.hidden = where !== "browser";
    };
    const show = (name) => {
      for (const one of block.querySelectorAll("[data-say]")) one.hidden = one.dataset.say !== name;
      problem(block, null);
      block.hidden = false;
      if (name === "in") kept("account");
      else if (name === "add" || !gone) kept("browser");
      else kept((known || boughtHere(id)) && !erasedHere() ? "account" : null);
    };
    // Помнил ли браузер этот заказ до открытия: `landing.js` запомнит его, как
    // только придёт ответ о заказе, — а этот скрипт выполняется раньше.
    const own = remembered().some((one) => one.id === id);
    // Вход кончился, и этот заказ ушёл вместе с ним, а `landing.js` запомнит
    // его с первым ответом о нём: ответ пришёл позже — заказ уходит снова. Так
    // же — купленный здесь вошедшим и открытый после выхода по своему адресу:
    // иначе он вернулся бы в «Заказы этого браузера» (ревью 0.0.306).
    let ours = false;
    let gone = false;
    // Заказ точно в учётной записи: так сказала функция — сейчас или когда его
    // открывали отсюда в прошлый раз.
    let known = false;
    document.querySelector("article[data-order]").addEventListener("remembered", () => {
      try {
        if (gone) keep(remembered().filter((one) => one.id !== id));
      } catch {
        // Хранить запрещено — и запоминать было нечего.
      }
    });
    // Вход кончился — здесь, в другой вкладке или пока страница ждала «Назад»
    // (bfcache). Ушёл ли заказ, говорит сама запись: у удалённой учётной записи
    // купленный здесь остаётся.
    const elsewhere = () => {
      if (ours && !signedHere() && !remembered().some((one) => one.id === id)) gone = true;
    };
    addEventListener("storage", ({ key }) => {
      if (key !== null && key !== SIGNED) return;
      elsewhere();
      ask();
    });
    const ask = async () => {
      if (!ORDER_ID.test(id)) return;
      if (!signedHere()) {
        gone ||= boughtHere(id);
        return show("out");
      }
      known ||= noted(VISITED).includes(id);
      if (!own || known) note(VISITED, id, true);
      ours = leaves(id);
      const { status, answer } = await call("orders");
      const mine = status === 200 && Array.isArray(answer.orders) && answer.orders.some((one) => one?.id === id);
      // Открыт по своему адресу, а не из «Моих покупок», — остаётся в браузере,
      // как и без входа. Функция не ответила или вход кончился — уйдёт: чей он,
      // неизвестно, а до этого открытия его здесь и не было.
      if (!mine && status === 200) {
        note(VISITED, id, false);
        ours = leaves(id);
      }
      if (status === 401) {
        mark(false);
        elsewhere();
        return show("out");
      }
      if (status !== 200 || !Array.isArray(answer.orders)) {
        // Функция молчит, но купленный здесь вошедшим — в учётной записи.
        if (boughtHere(id)) kept("account");
        return;
      }
      known = mine;
      show(mine ? "in" : "add");
    };
    let sending = false;
    block.querySelector("[data-attach]").addEventListener("click", async () => {
      if (sending) return;
      sending = true;
      problem(block, null);
      const result = await call("attach", { order: id });
      sending = false;
      if (result.status === 200) {
        known = true;
        return show("in");
      }
      if (result.status === 401) {
        mark(false);
        elsewhere();
        return show("out");
      }
      problem(block, refusal(result));
    });
    addEventListener("pageshow", (event) => {
      if (!event.persisted) return;
      elsewhere();
      ask();
    });
    ask();
  }
}
