// Лендинг (задача 34): единственный скрипт страниц kvartik.com. Файлом,
// а не в странице: встроенных скриптов CSP не пускает
// (crates/app/public/root/_headers). Сборка кладёт его в корень под именем
// с хэшем (crates/sw/src/landing.rs), и страница без него — та же страница.
//
// До 0.0.34 программа жила в корне сайта, и её адреса — `/#/…`. Сюда
// приходят закладка на её экран и перезагрузка прежней программы, когда
// service worker корня снял себя (crates/app/public/root/sw.js). Раньше их
// вёл в /app/ сам корень переадресацией, а теперь в корне лендинг, и `#/…`
// сервер не видит. Поэтому экран программы — в /app/, с тем же `#/…`
// и строкой запроса, как раньше. `replace`, а не переход: «Назад» не
// вернёт на страницу, которую человек не открывал.
if (location.hash.startsWith("#/")) {
  location.replace(`/app/${location.search}${location.hash}`);
}

// Язык, выбранный переключателем страниц сайта, берёт и программа (0.0.125).
// «Открыть Kvartik» несёт язык страницы строкой запроса (`/app/?lang=ru`), но
// окно его только предлагает при первом запуске, а у того, кто язык
// в программе уже выбирал, сильнее выбранный там: выбрал на лендинге
// English — программа открывалась по-русски. Выбор здесь новее, поэтому
// переключатель оставляет его записью устройства, общей с программой,
// а программа при запуске берёт его и снимает (crates/app/src/ui/lang.rs).
// Только переключатель, а не язык страницы: корень сайта армянский у всех,
// кто набрал kvartik.com, и он сменил бы язык программы тому, кто его не
// выбирал. В самом нажатии: запись `localStorage` синхронна и ложится до
// перехода. Хранить сайту запрещено — программа откроется, как раньше.
for (const link of document.querySelectorAll(".langs a[hreflang]")) {
  link.addEventListener("click", () => {
    try {
      localStorage.setItem("kvartik.site_lang", link.hreflang);
    } catch {
      // Выбор не дойдёт до программы — и только.
    }
  });
}

// Боковое меню (задача 168, этап 4): на телефоне — панель `popover`
// (crates/sw/src/landing.rs, `top`). Открывают и закрывают её ☰, ✕, нажатие
// мимо и Esc — сам браузер, без скрипта; здесь — ещё переход по пункту
// (раздел той же страницы открытая панель закрыла бы собой), свайп влево
// и ширина компьютера, на которой меню — колонка, а не панель.
//
// Safari до 17 — на iPhone iOS 16 и старше — `popover` не знает (MDN
// browser-compat-data, `api.HTMLElement.popover`; сверено 2026-12-13): ☰ там
// панель не открывал (0.0.277). Там её ведёт этот скрипт (0.0.278): ☰
// и ✕ — по своему `popovertarget`, затемнение — свой блок без слов, Esc,
// а открытая — классом `open` (`site/landing.css`). Закрытую с первого кадра
// прячет правило стилей, а атрибут `popover` скрипт снимает: в браузере,
// который знает атрибут, но не свойства (проверка сайта, `check.mjs`), панель
// иначе вёл бы и он. Фокус — как у браузера с `popover`: открыли — на ✕
// (панель в разметке раньше страницы, и Tab от ☰ ушёл бы в страницу мимо
// меню), закрыли — к ☰.
const menu = document.getElementById("menu");
if (menu) {
  const native = typeof menu.hidePopover === "function";
  const burger = document.querySelector('header.bar button[popovertarget="menu"]');
  const scrim = native ? null : document.createElement("div");
  // `:popover-open` в Safari 16 — ошибка разбора селектора, а не `false`.
  const shown = () => (native ? menu.matches(":popover-open") : menu.classList.contains("open"));
  const close = () => {
    if (!shown()) return;
    if (native) {
      menu.hidePopover();
      return;
    }
    const inside = menu.contains(document.activeElement);
    menu.classList.remove("open");
    scrim.hidden = true;
    burger?.setAttribute("aria-expanded", "false");
    if (inside) burger?.focus();
  };
  if (!native) {
    menu.removeAttribute("popover");
    scrim.className = "menu-scrim";
    scrim.hidden = true;
    menu.after(scrim);
    burger?.setAttribute("aria-expanded", "false");
    const open = () => {
      menu.classList.add("open");
      scrim.hidden = false;
      burger?.setAttribute("aria-expanded", "true");
      reveal();
      menu.querySelector(".menu-close")?.focus();
    };
    for (const button of document.querySelectorAll('button[popovertarget="menu"]')) {
      button.addEventListener("click", () => {
        if (button.getAttribute("popovertargetaction") === "hide" || shown()) close();
        else open();
      });
    }
    scrim.addEventListener("click", close);
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape") close();
    });
  }
  menu.addEventListener("click", (event) => {
    if (event.target.closest("a[href]")) close();
  });
  // Свайп — палец ушёл влево дальше, чем вверх или вниз, и не меньше чем на
  // 60 точек: прокрутку панели он не закрывает.
  let start = null;
  menu.addEventListener("touchstart", (event) => {
    const touch = event.touches[0];
    start = { x: touch.clientX, y: touch.clientY };
  }, { passive: true });
  menu.addEventListener("touchend", (event) => {
    const touch = event.changedTouches[0];
    const left = start ? start.x - touch.clientX : 0;
    if (left > 60 && Math.abs(touch.clientY - start.y) < left) close();
    start = null;
  }, { passive: true });
  matchMedia("(min-width: 64rem)").addEventListener("change", (event) => {
    if (event.matches) close();
  });
  // Пункт открытой страницы — в видимой части дерева: дерево листается само,
  // и пункт внизу (политика, условия) был бы за его краем. Колонка видна
  // сразу, панель телефона — когда её открыли.
  const reveal = () => {
    const tree = menu.querySelector(".tree");
    const link = tree?.querySelector("a[aria-current]");
    if (!link) return;
    const box = link.getBoundingClientRect();
    const area = tree.getBoundingClientRect();
    if (box.top < area.top || box.bottom > area.bottom) tree.scrollTop += box.top - area.top - area.height / 3;
  };
  reveal();
  menu.addEventListener("toggle", (event) => {
    if (event.newState === "open") reveal();
  });
}

// Подсветка раздела при прокрутке (стр. 7 дизайна): пункт меню, чей раздел
// этой страницы ближе всех над линией в трети окна, — `aria-current`
// (`location`), а пока виден путь над страницей (её верх) — пункт самой
// страницы (`page`), если он есть: «Месяц бесплатно» на компьютере стоит
// рядом с первым экраном, и его заголовок — сразу над линией. Путь называет
// раздел подписью его пункта. Пункты, разделы и слова — из разметки: здесь
// их нет. Работа — только когда раздел или путь пересекает линию
// (IntersectionObserver), в покое ни таймеров, ни опросов (CLAUDE.md,
// Правило 1). Спрятанный раздел (заказы браузера, пока их нет) не в счёт.
const tree = menu?.querySelector(".tree");
if (tree && "IntersectionObserver" in window) {
  const own = [...tree.querySelectorAll("a[href]")]
    .filter((link) => link.origin === location.origin && link.pathname === location.pathname);
  const page = own.find((link) => !link.hash) ?? null;
  const parts = own.filter((link) => link.hash)
    .map((link) => ({ link, target: document.getElementById(decodeURIComponent(link.hash.slice(1))) }))
    .filter((part) => part.target);
  const crumbs = document.querySelector(".crumbs");
  const crumb = crumbs?.querySelector("[data-section]");
  const bar = document.querySelector("header.bar");
  let shown = page;
  const mark = (link) => {
    if (link === shown) return;
    for (const one of own) one.removeAttribute("aria-current");
    if (link) link.setAttribute("aria-current", link === page ? "page" : "location");
    shown = link;
    if (crumb) {
      const named = link && link !== page;
      crumb.textContent = named ? link.querySelector(".label")?.textContent ?? "" : "";
      crumb.hidden = !named;
    }
  };
  // Верх страницы — путь ещё виден ниже строки телефона (у компьютера её
  // нет: она не `sticky`).
  const atTop = () => {
    if (!crumbs) return false;
    const under = bar && getComputedStyle(bar).position === "sticky" ? bar.getBoundingClientRect().bottom : 0;
    return crumbs.getBoundingClientRect().bottom > under;
  };
  const update = () => {
    const line = innerHeight / 3;
    let active = page;
    let best = -Infinity;
    if (page && atTop()) return mark(page);
    for (const { link, target } of parts) {
      if (target.getClientRects().length === 0) continue;
      const top = target.getBoundingClientRect().top;
      if (top <= line && top > best) {
        best = top;
        active = link;
      }
    }
    mark(active);
  };
  if (parts.length > 0) {
    const watch = new IntersectionObserver(update, { rootMargin: "0px 0px -66% 0px" });
    for (const { target } of parts) watch.observe(target);
    if (crumbs) watch.observe(crumbs);
  }
}

// Подписку `webcal:` на Windows открывает Outlook, а он, по жалобам людей,
// переписывает её в `http://` (задача 75, 2026-11-21): в чужом Wi-Fi ответ
// подменят, и в календаре встанут чужие события от имени Kvartik. Там
// кнопки нет, а адрес `https:` под ней выделяется целиком — им Outlook
// и подписывается. Тот же выбор, что у экрана сроков программы
// (crates/app/src/ui/deadlines.rs, `platform::pwa::windows`).
if (navigator.userAgent.includes("Windows NT")) {
  for (const link of document.querySelectorAll('a[href^="webcal:"]')) {
    (link.closest(".actions") ?? link).hidden = true;
  }
}

// Ролик «новый счёт → выпустить → PDF» (задача 119): в разметке он с
// кнопками и без `autoplay` — без скрипта его включают сами. Здесь он идёт
// сам, без звука и по кругу, пока виден хотя бы наполовину, а ушёл с глаз —
// встаёт: в покое страница не работает (CLAUDE.md, Правило 1). Качать его
// начинает только показ (`preload="none"`). Кто просит у системы меньше
// движения или экономит трафик, остаётся с кнопками и постером: движение
// само, без человека, — то, чего они не хотят (`.claude/rules/features/ui.md`,
// «Движение»). Постер — тоже по мере прокрутки: атрибут `poster` браузер качает
// сразу, где бы ролик ни стоял, и открытый лендинг весил бы на 60 КБ больше.
// Поэтому он в `data-poster`, а ставится, когда ролик ближе 1250 точек к окну,
// — на таком расстоянии Chrome начинает качать ленивую картинку.
const demo = document.querySelector("video[data-demo]");
if (demo && "IntersectionObserver" in window) {
  new IntersectionObserver((entries, watch) => {
    if (entries.some((entry) => entry.isIntersecting)) {
      demo.poster = demo.dataset.poster;
      watch.disconnect();
    }
  }, { rootMargin: "1250px 0px" }).observe(demo);
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches || navigator.connection?.saveData === true;
  let seen = false;
  if (!still) {
    demo.controls = false;
    new IntersectionObserver((entries) => {
      for (const entry of entries) {
        seen = entry.isIntersecting;
        if (seen) demo.play().catch(() => { demo.controls = true; });
        else demo.pause();
      }
    }, { threshold: 0.5 }).observe(demo);
  }
  // Ролик, который браузер скачал, но не смог декодировать (`MediaError` 3),
  // на следующий `<source>` сам не переходит: перебор источников — только
  // при сбое загрузки (HTML, «resource selection algorithm»). Так WebM (VP9
  // 720×1560) стоял на первом кадре и без кнопок в Chrome 158 с видеокартой
  // машины автора, а MP4 (H.264) там играет (проверено вживую 2026-11-25,
  // задача 126). Поэтому — WebM прочь и тот же ролик из MP4, а не вышло и
  // с ним — кнопки, как без скрипта.
  demo.addEventListener("error", () => {
    const webm = demo.querySelector('source[type="video/webm"]');
    if (demo.error?.code === MediaError.MEDIA_ERR_DECODE && webm) {
      webm.remove();
      demo.load();
      if (seen) demo.play().catch(() => { demo.controls = true; });
    } else {
      demo.controls = true;
    }
  });
}

// Калькулятор: форма — в разметке страницы, а считает и пишет ответ wasm
// ядра (crates/calc, `tax::example`) — тот же расчёт, что у программы.
// Здесь ни чисел, ни слов: поля уходят в wasm строкой JSON, а ответ — уже
// словами языка страницы — ложится в разметку только текстом (CLAUDE.md,
// Правило 13). Wasm — около 90 КБ после сжатия, поэтому грузится он при
// первом касании формы, а не у каждого, кто открыл страницу (Правило 1):
// пока человек вводит оборот, он успевает прийти. Клей и wasm просятся
// вместе: клей сам попросил бы wasm только после себя — на круг сети позже.
// Не пришли — слова об этом из разметки, и следующее касание пробует снова.
// Годовые платежи и сравнение с микропредпринимательством — свёртками
// (задача 173, стр. 7): блок `fold` ядра — `<details>` закрытым, со словом
// страницы (`data-show`) у заголовка; раскрытые человеком остаются раскрытыми,
// когда ответ пересчитан. Гражданство — сегментами: у кнопок одно имя,
// и значение поля — выбранной (ничего — пустое, как «Не выбрано» списка).
const calc = document.querySelector("section[data-module]");
if (calc) {
  const fields = [...calc.querySelectorAll("[name]")];
  const names = [...new Set(fields.map((field) => field.name))];
  const result = calc.querySelector(".result");
  const state = (name, shown) => {
    calc.querySelector(`[data-state="${name}"]`).hidden = !shown;
  };
  let module = null;
  let loading = null;

  // Ответ ядра: какие поля показать, ошибки полей и блоки ответа.
  const show = (answer) => {
    for (const [name, needed] of Object.entries(answer.fields)) {
      calc.querySelector(`[data-field="${name}"]`).hidden = !needed;
    }
    for (const field of fields) {
      const text = answer.errors[field.name] ?? "";
      const error = calc.querySelector(`[data-error="${field.name}"]`);
      error.textContent = text;
      error.hidden = !text;
      if (text) field.setAttribute("aria-invalid", "true");
      else field.removeAttribute("aria-invalid");
    }
    const open = [...result.querySelectorAll("details")].map((fold) => fold.open);
    const draw = ({ kind, text, inside = [] }) => {
      if (kind === "fold") {
        const fold = document.createElement("details");
        fold.className = "fold";
        const summary = document.createElement("summary");
        const head = document.createElement("span");
        head.textContent = text;
        const more = document.createElement("span");
        more.className = "more";
        more.textContent = result.dataset.show;
        summary.append(head, more);
        fold.append(summary, ...inside.map(draw));
        return fold;
      }
      const block = document.createElement(kind === "head" ? "h3" : "p");
      block.className = kind;
      block.textContent = text;
      return block;
    };
    result.replaceChildren(...answer.blocks.map(draw));
    result.querySelectorAll("details").forEach((fold, at) => { fold.open = open[at] === true; });
  };

  const value = (name) => {
    const field = calc.querySelector(`[name="${name}"]`);
    return field.type === "radio" ? calc.querySelector(`[name="${name}"]:checked`)?.value ?? "" : field.value;
  };
  const values = () => JSON.stringify(Object.fromEntries(names.map((name) => [name, value(name)])));

  const update = () => {
    if (!module) return;
    const answer = module.calculate(document.documentElement.lang, values());
    if (answer) show(JSON.parse(answer));
  };

  // «Открыть Kvartik» берёт введённое с собой: wasm оставляет его записью
  // на этом устройстве, а программа предложит взять его в профиль. В самом
  // нажатии: запись `localStorage` синхронна и ложится до перехода. Wasm
  // нет — нечего и брать: примера не было.
  for (const link of document.querySelectorAll("a[data-handoff]")) {
    link.addEventListener("click", () => {
      if (module) module.handoff(document.documentElement.lang, values());
    });
  }

  const load = () => {
    if (module || loading) return;
    state("failed", false);
    state("loading", true);
    const wasm = fetch(calc.dataset.wasm);
    // Отказ запроса wasm доходит до `default` ниже; без этого обработчика
    // браузер ещё и назвал бы его необработанным, если клей не пришёл.
    wasm.catch(() => {});
    loading = import(calc.dataset.module)
      .then(async (loaded) => {
        await loaded.default({ module_or_path: wasm });
        module = loaded;
        update();
      })
      .catch(() => state("failed", true))
      .finally(() => {
        state("loading", false);
        loading = null;
      });
  };

  calc.addEventListener("focusin", load);
  calc.addEventListener("pointerdown", load);
  calc.addEventListener("input", update);
  calc.addEventListener("change", update);
}

// Переход между страницами (landing.css, `@view-transition`) — только между
// страницами языков. Браузер начинает его и по ссылке в программу или на
// тексты лицензий, а они переходов не объявляют: Chrome отменяет его уже
// в новой странице и отвергает там обещание `ready`, которого никто не ждёт,
// — ошибка в консоли программы (проверено вживую: Chrome 157, 2026-11-06).
// Поэтому уходящая страница сама снимает переход, когда идёт не на страницу
// языка: тогда у новой его нет вовсе. Куда идёт, говорит `activation`; не
// сказал браузер — переход остаётся. Адреса языков — из переключателя. Пока
// сам этот скрипт (`defer`) не выполнился, снимать переход некому: ссылка
// в программу, нажатая раньше, оставит в её консоли ту же ошибку, а программа
// откроется как обычно (сбой проверки сайта в CI, 2026-11-16; проверка ждёт
// скрипт — `SCRIPTED` в `tools/browser/check.mjs`).
addEventListener("pageswap", (event) => {
  const transition = event.viewTransition;
  if (!transition) return;
  transition.ready.catch(() => {});
  const to = event.activation?.entry?.url;
  const languages = [...document.querySelectorAll(".langs a")].map((link) => link.href);
  if (to && !languages.includes(to.split("#")[0])) transition.skipTransition();
});

// А переход, который движок пропустил уже на этой, новой странице, —
// сменился размер окна (повернули телефон; в CI 0.0.277–0.0.279 — и без
// поворота, причины движок не говорит), — отвергает `ready` («Viewport size
// changed»). Страница показана и так, а без обработчика это ошибка в консоли
// у каждого, чей переход пропущен (0.0.280). Скрипт с `defer`, пришедший из
// кэша, выполняется до первого кадра новой страницы, а переход уже идёт —
// `document.activeViewTransition` (проверено вживую: 20 переходов ru → en из
// 20, Chrome 159, 2026-12-13); встанет позже — возврат из bfcache —
// `pagereveal`. Без этого свойства (браузер постарше) — только `pagereveal`.
document.activeViewTransition?.ready.catch(() => {});
addEventListener("pagereveal", (event) => {
  event.viewTransition?.ready.catch(() => {});
});

// Движение за мышью (задача 86) — то же, что у программы (`ui/motion.rs`):
// кнопка заливается из точки, где навели курсор, главная тянется к нему,
// карточка наклоняется вслед, а кружок у курсора догоняет стрелку. Как это
// выглядит, решает оформление (landing.css): здесь только точка мыши —
// переменными CSS на самом элементе — и место кружка, а без мыши и при
// выключенной в системе анимации стили не рисуют ничего. Палец и перо не в
// счёт: наклон и магнит под пальцем только мешали бы. Работа — только пока
// мышь движется: в покое ни таймеров, ни опросов (CLAUDE.md, Правило 1).
{
  // Над чем кружок растёт и над чем его нет: над полем ввода целятся
  // текстовым курсором.
  const press = "a[href], button, label, select, summary";
  const typing = "input:not([type=checkbox], [type=radio]), textarea";
  // Кружок — только если его включили в настройках программы (задача 88):
  // запись устройства у лендинга и программы общая, а по умолчанию кружка
  // нет. `localStorage` закрыт — кружка тоже нет.
  let circle = false;
  try {
    circle = localStorage.getItem("kvartik.cursor") === "1";
  } catch {
    circle = false;
  }
  const cursor = circle ? document.createElement("div") : null;
  if (cursor) {
    cursor.className = "cursor";
    cursor.setAttribute("aria-hidden", "true");
    document.body.append(cursor);
  }
  const over = (value) => {
    if (!cursor) return;
    if (value === null) delete cursor.dataset.over;
    else cursor.dataset.over = value;
  };

  // Кнопка и карточка под мышью — с местом на странице, взятым при входе:
  // кнопка-магнит сама едет к мыши, и её нынешнее место тянуло бы её
  // дальше.
  let button = null;
  let card = null;
  const place = (element) => {
    const box = element.getBoundingClientRect();
    return { element, left: box.left + scrollX, top: box.top + scrollY, width: box.width, height: box.height };
  };
  // Точка мыши в долях ширины и высоты элемента, от 0 до 1.
  const share = (at, event) => [
    Math.min(Math.max((event.pageX - at.left) / at.width, 0), 1),
    Math.min(Math.max((event.pageY - at.top) / at.height, 0), 1),
  ];
  const write = (element, names, [x, y]) => {
    element.style.setProperty(names[0], x.toFixed(3));
    element.style.setProperty(names[1], y.toFixed(3));
  };
  const POINTER = ["--pointer-x", "--pointer-y"];
  const PULL = ["--pull-x", "--pull-y"];

  document.addEventListener("pointerover", (event) => {
    if (event.pointerType !== "mouse") {
      over(null);
      return;
    }
    const target = event.target;
    over(target.closest(typing) ? "text" : target.closest(press) ? "press" : "");
    const nextButton = target.closest(".button");
    if (nextButton && nextButton !== button?.element) {
      button = place(nextButton);
      write(nextButton, POINTER, share(button, event));
    }
    const nextCard = target.closest("[data-tilt]");
    if (nextCard && nextCard !== card?.element) card = place(nextCard);
  });

  document.addEventListener("pointerout", (event) => {
    if (event.pointerType !== "mouse") return;
    const next = event.relatedTarget;
    // Мышь ушла из окна — кружок прячется до её возвращения.
    if (!next) over(null);
    // Ушла с кнопки — заливка сжимается в точку ухода, кнопка — на место.
    if (button && !button.element.contains(next)) {
      write(button.element, POINTER, share(button, event));
      write(button.element, PULL, [0, 0]);
      button = null;
    }
    // С карточки — она выпрямляется.
    if (card && !card.element.contains(next)) {
      write(card.element, POINTER, [0.5, 0.5]);
      card = null;
    }
  });

  document.addEventListener("pointermove", (event) => {
    if (event.pointerType !== "mouse") return;
    cursor?.style.setProperty("translate", `${event.clientX}px ${event.clientY}px`);
    // Тяга магнита — от −1 до 1: от середины кнопки к мыши.
    if (button) {
      const [x, y] = share(button, event);
      write(button.element, PULL, [x * 2 - 1, y * 2 - 1]);
    }
    if (card) write(card.element, POINTER, share(card, event));
  });
}

// Заказы ключей этого браузера (задача 90, сессия 3; решение человека
// 2026-12-03): почту покупателя сервер не хранит, и вернуться к ключу,
// закрыв страницу, можно по адресу заказа из истории или отсюда — номер,
// ՀՎՀՀ, тариф и места каждого заказа лежат записью сайта `kvartik.orders`
// на устройстве покупателя. Не больше `KEPT_ORDERS`; чужое и испорченное
// пропускается. Хранить сайту запрещено — заказ откроется адресом, как раньше.
const ORDERS_KEY = "kvartik.orders";
const KEPT_ORDERS = 20;
const ORDER_ID = /^[0-9a-f]{32}$/;
const sound = (one) => ORDER_ID.test(one?.id) && /^\d{8}$/.test(one?.tin)
  && (one.plan === "standard" ? one.seats === null : one.plan === "pro" && Number.isInteger(one.seats));
const remembered = () => {
  try {
    const list = JSON.parse(localStorage.getItem(ORDERS_KEY) ?? "[]");
    return Array.isArray(list) ? list.filter(sound).slice(0, KEPT_ORDERS) : [];
  } catch {
    return [];
  }
};
const remember = (one) => {
  if (!sound(one)) return;
  try {
    const list = [one, ...remembered().filter((other) => other.id !== one.id)].slice(0, KEPT_ORDERS);
    localStorage.setItem(ORDERS_KEY, JSON.stringify(list.map(({ id, tin, plan, seats }) => ({ id, tin, plan, seats }))));
  } catch {
    // Не запомнилось — адрес заказа остаётся.
  }
};
// Что за ключ — из шаблона разметки (`<template id="…">` и `…-pro`): слова —
// сборки, здесь только ՀՎՀՀ и места текстом.
const described = (id, one) => {
  const template = document.getElementById(one.plan === "pro" ? `${id}-pro` : id);
  const copy = template.content.cloneNode(true);
  for (const slot of copy.querySelectorAll("[data-tin]")) slot.textContent = one.tin;
  for (const slot of copy.querySelectorAll("[data-seats]")) slot.textContent = String(one.seats);
  return copy;
};
// На кого чек — строкой разметки: ՀՎՀՀ `buyer` или, когда это `null`, частному
// лицу. Не сказано (функция прежней версии ещё отвечает) — ни одной: назвать
// физлицом того, чей чек на ՀՎՀՀ, хуже, чем промолчать.
const receiptFor = (box, buyer) => {
  const whom = buyer === null ? "person" : /^\d{8}$/.test(buyer ?? "") ? "tin" : null;
  for (const line of box.querySelectorAll("[data-receipt-for]")) line.hidden = line.dataset.receiptFor !== whom;
  for (const slot of box.querySelectorAll("[data-receipt-tin]")) slot.textContent = whom === "tin" ? buyer : "";
};

// Оплата картой на «Купить» (задача 90, сессия 3). Форма спрятана, а кнопка
// выключена, пока сайт не принимает заказы: на kvartik.com до проверки сайта
// банком — так (функция сайта отвечает `open: false`), на предпросмотрах —
// тестовым шлюзом. Заказ — ՀՎՀՀ ключа и чека, тариф, места, язык страницы,
// редакция условий и ключ продления — телом POST, а не в адресе; ответ — адрес
// страницы оплаты шлюза, на который страница и уходит. Что не так — абзац
// `data-problem` с кодом ответа (`|` — несколько кодов), иначе — `other`.
// Перед заказом — подтверждение ՀՎՀՀ (задача 147, решение человека
// 2026-12-04): ключ выдаётся на ՀՎՀՀ заказа, а выданный не отозвать, поэтому
// заказ не уходит, пока покупатель не увидел номер крупно и не нажал «верный»,
// — и не ложится в базу и в предел частоты неподтверждённым. Подтверждённый
// номер помнится, пока поле ՀՎՀՀ не тронули: отказ банка или предела не
// спрашивает его второй раз. Слова — в разметке, здесь — только номер текстом.
//
// Похоже на опечатку (решение человека 2026-12-25) — предупреждением под тем
// номером подтверждения, о котором речь: восьмая цифра ՀՎՀՀ контрольная,
// а формулу назвала касса VCR (`crates/core/src/model/tin.rs` — откуда она
// и с чем сверена). Номера на «20» и остаток 10 она не судит. Это только слова:
// обе кнопки работают, заказ уходит тем же телом, и сервер о предупреждении
// не знает — номер, который с формулой не сходится, бывает и настоящим.
// Номер у ключа и чека один — предупреждение одно, под номером ключа: ՀՎՀՀ
// ключа сам встаёт в чек, и одна опечатка говорила бы о себе дважды. «Исправить»
// ведёт к полю с ошибкой: только в чеке — к полю чека, иначе — к полю ключа
// (решение человека 2026-12-26).
//
// На кого чек (решение человека 2026-12-21): `buyer_tin` — ՀՎՀՀ покупателя,
// ИП или организации, или `null` — частному лицу. Есть ՀՎՀՀ у ключа — флажок
// включён, и в поле тот же номер, и меняется он вслед за ним, пока человек не
// решил сам: тронул флажок — флажок его, тронул поле — его и поле, и флажок.
// Подтверждение называет и ՀՎՀՀ чека: в чеке его после оплаты не поменять, —
// поэтому правка любого из двух спрашивает снова.
const order = document.getElementById("order");
if (order) {
  const pay = document.querySelector('button[form="order"]');
  const confirm = order.querySelector("[data-confirm]");
  const { tin: tinField, business, buyer_tin: buyerField } = order.elements;
  const digits = (field) => field.value.replace(/\s/g, "");
  // Восемь цифр, и не восемь нулей: `NO_TIN` — ключ без ՀՎՀՀ (ядро, `license`).
  const TIN = /^(?!0{8})\d{8}$/;
  const mistyped = (tin) => {
    if (tin === null || tin.startsWith("20")) return false;
    const rest = [2, 10, 5, 3, 3, 4, 9].reduce((sum, weight, at) => sum + weight * Number(tin[at]), 0) % 11;
    return rest !== 10 && rest !== Number(tin[7]);
  };
  let boxOwn = false;
  let tinOwn = false;
  const follow = () => {
    const tin = TIN.test(digits(tinField)) ? digits(tinField) : "";
    if (!boxOwn && !tinOwn) business.checked = tin !== "";
    if (!tinOwn) buyerField.value = tin;
    order.querySelector("[data-buyer]").hidden = !business.checked;
  };
  // Подтверждённое — оба номера: о чём спросили, то и подтвердили.
  let asked = null;
  let confirmed = null;
  let toFix = tinField;
  const asking = (on) => {
    confirm.hidden = !on;
    pay.closest("p").hidden = on;
  };
  const edited = () => {
    confirmed = null;
    asking(false);
    follow();
  };
  tinField.addEventListener("input", edited);
  buyerField.addEventListener("input", () => {
    tinOwn = true;
    edited();
  });
  business.addEventListener("change", () => {
    boxOwn = true;
    edited();
  });
  follow();
  confirm.querySelector("[data-confirm-yes]").addEventListener("click", () => {
    confirmed = asked;
    asking(false);
    pay.focus();
    order.requestSubmit();
  });
  confirm.querySelector("[data-confirm-fix]").addEventListener("click", () => {
    asking(false);
    toFix.focus();
    toFix.select();
  });
  const problems = [...order.querySelectorAll("[data-problem]")];
  const say = (code) => {
    const target = code === null ? null
      : problems.find((one) => one.dataset.problem.split("|").includes(code))
        ?? problems.find((one) => one.dataset.problem === "other");
    for (const one of problems) one.hidden = one !== target;
  };
  const plan = () => order.elements.plan.value;
  const seats = order.querySelector("[data-pro]");
  // «К оплате» (задача 173, стр. 8): сумма выбранного тарифа и мест — из
  // разметки (`data-sum`, числа ядра), а что за ключ — шаблоном `sum`, когда
  // в поле ИНН восемь цифр. Слов и чисел здесь нет.
  const toPay = document.querySelector("[data-to-pay]");
  const tally = () => {
    const pro = plan() === "pro";
    const chosen = pro ? order.elements.seats.selectedOptions[0] : order.querySelector('input[name="plan"]:checked');
    toPay.querySelector("[data-to-pay-value]").textContent = chosen?.dataset.sum ?? "";
    const tin = digits(tinField);
    const what = toPay.querySelector("[data-to-pay-what]");
    what.hidden = !/^\d{8}$/.test(tin);
    what.replaceChildren(...(what.hidden ? []
      : [described("sum", { plan: pro ? "pro" : "standard", tin, seats: Number(order.elements.seats.value) })]));
  };
  order.addEventListener("change", () => {
    seats.hidden = plan() !== "pro";
    tally();
  });
  tinField.addEventListener("input", tally);
  // Заказы этого браузера — ссылками на их страницы. Раздел и «Мои заказы»
  // над страницей видны, когда заказы есть или сайт их принимает; пусто —
  // словами разметки (задача 173), а пока оплата картой закрыта, раздела нет:
  // переводом заказ сюда не ложится.
  const mine = document.querySelector(".mine");
  const list = mine.querySelector("ul");
  let open = false;
  const showMine = () => {
    const kept = remembered();
    list.replaceChildren(...kept.map((one) => {
      const item = described("mine", one);
      // Атрибутом, а не `hash`: у ссылки из `<template>` документ без адреса,
      // и `hash` молча не ставится — ссылка вела бы на страницу без заказа.
      const link = item.querySelector("a");
      link.setAttribute("href", `${link.getAttribute("href")}#${one.id}`);
      return item;
    }));
    mine.hidden = kept.length === 0 && !open;
    mine.querySelector("[data-empty]").hidden = kept.length > 0;
    document.querySelector("[data-orders-link]").hidden = mine.hidden;
  };
  showMine();
  // Запись заказов сменилась, пока страница открыта, — в другой вкладке
  // (событие шлёт браузер) или скриптом этой же, — и список её повторяет.
  addEventListener("storage", ({ key }) => {
    if (key === null || key === ORDERS_KEY) showMine();
  });
  fetch("/api/order", { cache: "no-store" })
    .then((answer) => (answer.ok ? answer.json() : null))
    .then((answer) => {
      if (answer?.open !== true) return;
      order.hidden = false;
      pay.disabled = false;
      pay.setAttribute("aria-describedby", "pay-now");
      document.getElementById("pay-soon").hidden = true;
      document.getElementById("pay-now").hidden = false;
      toPay.hidden = false;
      tally();
      open = true;
      showMine();
    })
    .catch(() => {});
  let sending = false;
  order.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (sending) return;
    const tin = digits(tinField);
    if (!/^\d{8}$/.test(tin)) return say("tin");
    // Номер могли вписать и без события ввода (расширение браузера).
    follow();
    const buyer = business.checked ? digits(buyerField) : null;
    if (buyer !== null && !TIN.test(buyer)) return say("buyer_tin");
    const renew = order.elements.renew.value.trim();
    if (renew.length > 200) return say("renew");
    if (!order.elements.accept.checked) return say("accept");
    if (`${tin} ${buyer}` !== confirmed) {
      say(null);
      asked = `${tin} ${buyer}`;
      confirm.querySelector("[data-confirm-tin]").textContent = tin;
      receiptFor(confirm, buyer);
      const typo = { tin: mistyped(tin), buyer_tin: buyer !== tin && mistyped(buyer) };
      for (const line of confirm.querySelectorAll("[data-typo]")) line.hidden = !typo[line.dataset.typo];
      toFix = typo.buyer_tin && !typo.tin ? buyerField : tinField;
      asking(true);
      confirm.querySelector("[data-confirm-yes]").focus();
      // Фокус прокручивает страницу к кнопке, а она внизу плашки: с двумя
      // предупреждениями на телефоне номер ушёл бы под шапку. Помещается
      // плашка в экран — видна вся, нет — остаётся видна кнопка с фокусом.
      confirm.scrollIntoView({ block: "nearest" });
      return;
    }
    const body = { tin, buyer_tin: buyer, plan: plan(), lang: order.dataset.lang, terms: order.dataset.terms };
    if (body.plan === "pro") body.seats = Number(order.elements.seats.value);
    if (renew !== "") body.renew = renew;
    say(null);
    sending = true;
    pay.disabled = true;
    try {
      const response = await fetch("/api/order", {
        method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body), cache: "no-store",
      });
      const answer = await response.json().catch(() => ({}));
      if (response.ok && ORDER_ID.test(answer.order) && typeof answer.pay === "string" && answer.pay.startsWith("https://")) {
        remember({ id: answer.order, tin, plan: body.plan, seats: body.seats ?? null });
        order.dispatchEvent(new CustomEvent("ordered", { detail: answer }));
        location.assign(answer.pay);
        return;
      }
      say(typeof answer.error === "string" ? answer.error : "other");
    } catch {
      say("other");
    }
    sending = false;
    pay.disabled = false;
  });
  // «Назад» со страницы банка: браузер возвращает страницу из bfcache той же,
  // какой она ушла, — заказ отправлен, кнопка выключена, — и скрипт заново не
  // идёт. Без этого заплатить снова можно было бы только после перезагрузки
  // (ревью задачи 147; дефект с 0.0.236). Ушедший заказ — в базе и в
  // «Заказах этого браузера», а новый — новым нажатием.
  // И список заказов у неё — прежний: пока её не было, он мог смениться.
  addEventListener("pageshow", (event) => {
    if (!event.persisted) return;
    showMine();
    if (!sending) return;
    sending = false;
    pay.disabled = false;
  });
}

// Страница заказа после оплаты (задача 90, сессия 3): номер — во фрагменте
// адреса, состояние, ключ и чек — у `/api/order/<номер>`. Пока банк не
// ответил, ключ готовится или чек ждёт налоговую, страница спрашивает снова
// сама — не больше `ASKS` раз и только на виду, — потом стоит: в покое ни
// таймеров, ни вопросов (CLAUDE.md, Правило 1). Чек, с которым разбирается
// продавец (`receipt_stuck`), сам не придёт — и спрашивать нечего. Ключ
// и ссылки — текстом и атрибутом, ссылка на чек — только на страницу VCR.
const page = document.querySelector("article[data-order]");
if (page) {
  const id = location.hash.slice(1);
  const VIEWS = ["loading", "error", "none", "waiting", "failed", "refunded", "check", "paid"];
  // Состояния оплаты функции сайта (`STATES` в `_worker.js`) — блоками.
  const STATES = {
    new: "waiting", registered: "waiting", paid: "paid", failed: "failed", declined: "failed", cancelled: "failed",
    expired: "failed", refunded: "refunded", mismatch: "check", stale: "check",
  };
  const ASKS = 60;
  const show = (name, on) => {
    for (const element of page.querySelectorAll(`[data-show="${name}"]`)) element.hidden = !on;
  };
  const view = (name) => {
    for (const one of VIEWS) show(one, one === name);
  };
  // Язык страницы — с тем же заказом.
  for (const link of document.querySelectorAll(".langs a[hreflang]")) link.hash = location.hash;
  // Другой заказ в той же вкладке — тот же документ, сменился только
  // фрагмент: страница открывается заново, а не показывает прежний заказ.
  addEventListener("hashchange", () => location.reload());
  const field = page.querySelector("[data-key]");
  page.querySelector("[data-copy]").addEventListener("click", () => {
    const done = (ok) => {
      page.querySelector("[data-copied]").hidden = !ok;
      page.querySelector("[data-copy-failed]").hidden = ok;
      if (!ok) getSelection()?.selectAllChildren(field);
    };
    // В самом нажатии, до первого `await`: иначе браузер откажет.
    if (navigator.clipboard?.writeText) navigator.clipboard.writeText(field.textContent).then(() => done(true), () => done(false));
    else done(false);
  });
  const vcr = (address) => {
    try {
      return new URL(address).origin === "https://vcr.am";
    } catch {
      return false;
    }
  };
  let asked = 0;
  let kept = false;
  const ask = async () => {
    if (document.hidden) {
      document.addEventListener("visibilitychange", ask, { once: true });
      return;
    }
    asked += 1;
    let answer = null;
    let status = 0;
    try {
      const response = await fetch(`/api/order/${id}`, { cache: "no-store" });
      status = response.status;
      answer = await response.json();
    } catch {
      // Нет сети или ответ не JSON — ниже, словами.
    }
    if (status === 404) return view("none");
    const name = status === 200 && typeof answer?.state === "string" ? STATES[answer.state] ?? "check" : "error";
    view(name);
    let again = name === "error" || name === "waiting";
    const one = name === "error" ? null : { id, tin: answer.tin, plan: answer.plan, seats: answer.seats ?? null };
    // Один раз: заказ, который за время вопросов убрали из записи в другой
    // вкладке, следующий ответ не вернёт.
    if (one !== null && !kept) {
      kept = true;
      remember(one);
      page.dispatchEvent(new Event("remembered"));
    }
    if (name === "paid") {
      if (sound(one)) page.querySelector("[data-what]").replaceChildren(described("what", one));
      const text = typeof answer.key === "string" ? answer.key : null;
      show("key-wait", text === null);
      show("key", text !== null);
      if (text !== null) field.textContent = text;
      page.querySelector("[data-test]").hidden = answer.test !== true;
      receiptFor(page, answer.buyer_tin);
      const receipt = answer.receipt;
      const linked = vcr(receipt?.url) && vcr(receipt?.pdf);
      const stuck = !linked && answer.receipt_stuck === true;
      show("receipt-wait", !linked && !stuck);
      show("receipt-stuck", stuck);
      show("receipt", linked);
      if (linked) {
        page.querySelector("[data-receipt]").href = receipt.url;
        page.querySelector("[data-pdf]").href = receipt.pdf;
      }
      again = text === null || !(linked || stuck);
    }
    if (again && asked < ASKS) setTimeout(ask, name === "paid" ? 10_000 : 5_000);
  };
  if (ORDER_ID.test(id)) ask();
  else view("none");
}
