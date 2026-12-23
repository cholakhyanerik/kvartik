// Картинки канала YouTube @Kvartik-App (docs/channels/plan.ru.md, «Решения»;
// решение человека 2026-12-23): картинка профиля 800×800 и баннер 2560×1440 —
// страница → PNG в Chrome. Цвета — `tokens.css` («Kvartik Night», тёмная тема),
// шрифт — свои Noto Sans и Noto Sans Armenian, знак — те же четыре квадрата,
// что у `tools/icons.py`, светится правый верхний. Слова — из таблицы строк
// сайта (`WelcomeHeadline`, `LandingKicker`), а не литералом: сменится заголовок
// сайта — пересобрать. Картинки — в папку человека вне репозитория: на сайт
// они не идут, а на YouTube их ставит он сам.
//
//   node tools/browser/youtube.mjs [--out <папка>] [--work C:/tmp/k309]
//
// Правила YouTube (справка «Manage your channel branding», числа — человек,
// 2026-12-23): профиль — до 15 МБ, показывают кругом, около 98×98 точек,
// а у комментариев мельче; баннер — 16:9, до 6 МБ, и на телефоне и компьютере
// видна только середина: безопасная зона — 1235×338 при 2048×1152, то есть
// 1544×422 по центру при 2560×1440. Весь текст и знак — внутри неё, с запасом
// (`PAD`), а за ней — спокойный фон: на телевизоре картинка видна целиком. Теней,
// рамок и обводок по краю нет.
//
// Что сценарий проверяет сам и иначе останавливается: размеры и вес файлов;
// каждая буква — своим шрифтом (`CSS.getPlatformFontsForNode`: знак, которого
// в шрифте нет, Chrome молча взял бы из системного); чернила текста и знака —
// по пикселям, на том же баннере без фона, — внутри безопасной зоны с запасом;
// главная строка на телефоне не мельче `PHONE_MIN` точек; знак профиля — внутри
// круга. Остальное — глазами, на листе проверки: баннер, обрезанный как на
// телефоне, компьютере и телевизоре, и профиль кругом на 98, 48 и 32 точках.

import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";

import { Browser } from "./cdp.mjs";
import { REPO } from "./serve.mjs";
import { t } from "./strings.mjs";

const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 ? args[at + 1] : fallback;
};
const OUT = path.resolve(opt("out", path.join(os.homedir(), "OneDrive", "Documents", "Kvartik-namakner", "youtube")));
if ((OUT + path.sep).toLowerCase().startsWith((path.resolve(REPO) + path.sep).toLowerCase())) {
  throw new Error(`--out: картинки канала — не в репозиторий (${OUT}): на сайт они не идут`);
}
const WORK = opt("work", "C:/tmp/k309");
const PORT = 8793;
const ORIGIN = `http://127.0.0.1:${PORT}`;

/// Профиль: сторона, знак (два квадрата и зазор) и зазор — доли стороны. Доля
/// зазора в знаке — как у значка вкладки (`tools/icons.py`: 0,72 и 0,10): на
/// 32 точках тоньше он слипается.
const AVATAR = 800;
const MARK = 0.56;
const GAP = 0.08;
/// Баннер и его безопасная зона: 1235×338 при 2048×1152.
const [WIDTH, HEIGHT] = [2560, 1440];
const SAFE = { width: Math.floor((1235 * WIDTH) / 2048), height: Math.floor((338 * HEIGHT) / 1152) };
/// Запас внутри безопасной зоны.
const PAD = 36;
/// Ширина телефона, на которую ложится безопасная зона, и кегль главной
/// строки там — не меньше: мельче на ходу не прочесть.
const PHONE = 360;
const PHONE_MIN = 16;

const NAME = "Kvartik";
const SITE = "kvartik.com";
/// Главная строка сайта на языке — и для кого программа, без страны: она
/// в конце метки, за точкой.
const headline = (lang) => t("WelcomeHeadline", lang);
const audience = (lang) => t("LandingKicker", lang).split(" · ")[0];
for (const words of [headline("hy"), headline("ru"), audience("hy")]) {
  if (/бета|тест|скоро|акци|\d|֏/i.test(words)) throw new Error(`слова не для канала: ${words}`);
}

const escaped = (words) => words.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
/// Знак: четыре квадрата, правый верхний светится.
const mark = `<span class="mark"><i></i><i class="lit"></i><i></i><i></i></span>`;

/// Фон баннера: спокойная сетка тех же квадратов — четверти, из которых сложен
/// знак, — чуть светлее фона, и у текста она гаснет. Светлее прочих — каждый
/// раз правый верхний своей четвёрки, и не каждой: узор один и тот же при
/// каждой сборке.
const CELL = 160;
function pattern() {
  const cells = [];
  for (let row = 0; row * CELL < HEIGHT; row += 1) {
    for (let col = 0; col * CELL < WIDTH; col += 1) {
      const quarter = [Math.floor(row / 2), Math.floor(col / 2)];
      const corner = row % 2 === 0 && col % 2 === 1;
      const lit = corner && (quarter[0] * 3 + quarter[1] * 5) % 4 === 1;
      cells.push(`<i${lit ? ` class="lit"` : corner ? ` class="up"` : ""} style="left:${col * CELL}px;top:${row * CELL}px"></i>`);
    }
  }
  return `<div class="pattern">${cells.join("")}</div>`;
}

const STYLE = `
* { box-sizing: border-box; margin: 0; }
html, body { background: var(--surface); color: var(--text); font-family: var(--font-sans); overflow: hidden; }
.mark { display: inline-grid; grid-template-columns: 1fr 1fr; flex: none; }
.mark i { background: var(--logo-dim); border-radius: 22%; }
.mark i.lit { background: var(--logo-lit); }
.avatar { width: ${AVATAR}px; height: ${AVATAR}px; display: grid; place-items: center; }
.avatar .mark { width: ${AVATAR * MARK}px; height: ${AVATAR * MARK}px; gap: ${AVATAR * GAP}px; }
.banner { position: relative; width: ${WIDTH}px; height: ${HEIGHT}px; }
.pattern { position: absolute; inset: 0; mask-image: radial-gradient(ellipse 1240px 560px at center, transparent 58%, black 100%); }
.pattern i { position: absolute; width: ${CELL - 24}px; height: ${CELL - 24}px; margin: 12px; border-radius: 22%; background: var(--surface-raised); }
.pattern i.up { background: var(--surface-overlay); }
.pattern i.lit { background: var(--logo-dim); }
.bare .pattern { display: none; }
.safe { position: absolute; left: ${(WIDTH - SAFE.width) / 2}px; top: ${(HEIGHT - SAFE.height) / 2}px; width: ${SAFE.width}px; height: ${SAFE.height}px;
  padding: ${PAD}px; display: flex; align-items: center; justify-content: center; gap: 72px; }
.brand { display: flex; flex-direction: column; align-items: center; gap: 22px; }
.brand .mark { width: 208px; height: 208px; gap: 30px; }
.name { font-weight: 600; font-size: 60px; line-height: 1.15; }
.words { display: flex; flex-direction: column; align-items: flex-start; }
.stack { display: grid; width: max-content; }
.top { display: flex; align-items: center; gap: 28px; margin-bottom: 26px; }
.top .mark { width: 92px; height: 92px; gap: 13px; }
.top .name { font-size: 66px; }
.top .site { font-size: 54px; margin-left: auto; }
.main { font-weight: 600; line-height: 1.2; white-space: nowrap; }
.second { color: var(--accent-text); }
.for { color: var(--text-muted); font-size: 42px; line-height: 1.35; white-space: nowrap; }
.site { color: var(--accent-text); font-weight: 600; font-size: 46px; line-height: 1.35; white-space: nowrap; }
`;

/// Строка баннера: класс, слова, кегль и отступ сверху.
const line = ([kind, words, size, space = 0]) =>
  `<span class="${kind}" lang="${/[\u0531-\u0587]/.test(words) ? "hy" : "ru"}" data-words style="${size ? `font-size:${size}px;` : ""}margin-top:${space}px">${escaped(words)}</span>`;
const named = `<span class="name" data-words>${NAME}</span>`;
const banner = (inside) => `<div class="banner">${pattern()}<div class="safe">${inside}</div></div>`;
/// Один язык: слева — знак и имя, справа — слова.
const beside = (rows) => banner(`<div class="brand">${mark}${named}</div><div class="words">${rows.map(line).join("")}</div>`);
/// Два языка: знак, имя и адрес — строкой сверху, а вся ширина — заголовкам:
/// рядом со знаком они вышли бы мельче.
const above = (rows) => banner(`<div class="stack"><div class="top">${mark}${named}<span class="site" data-words>${SITE}</span></div>${rows.map(line).join("")}</div>`);

/// Главная строка по-армянски — двумя: разрыв — после «՝», где пауза и в речи.
const [first, rest] = headline("hy").split(/(?<=՝) /);
const PAGES = {
  avatar: { file: "kvartik-youtube-profil-800.png", size: [AVATAR, AVATAR], limit: 15, body: `<div class="avatar">${mark}</div>` },
  "banner-hy": {
    file: "kvartik-youtube-banner-hy-2560x1440.png", size: [WIDTH, HEIGHT], limit: 6,
    body: beside([["main", first, 98], ["main", rest, 98], ["for", audience("hy"), 0, 14], ["site", SITE]]),
  },
  "banner-hy-ru": {
    file: "kvartik-youtube-banner-hy-ru-2560x1440.png", size: [WIDTH, HEIGHT], limit: 6,
    body: above([["main", headline("hy"), 82], ["main second", headline("ru"), 82, 4]]),
  },
};
const html = (body, style = STYLE, kind = "") => `<!DOCTYPE html><html lang="hy"><head><meta charset="utf-8">
<link rel="stylesheet" href="/tokens.css"><link rel="stylesheet" href="/fonts.css"><style>${style}</style></head><body class="${kind}">${body}</body></html>`;

/// Лист проверки: баннеры так, как их покажут телефон, компьютер и телевизор,
/// и профиль кругом. Безопасная зона — пунктиром.
function sheet() {
  const strip = (file, width, scale, title, zone = true) => {
    const [w, h] = [width * scale, SAFE.height * scale];
    return `<figure><figcaption>${title}</figcaption><div class="crop" style="width:${w}px;height:${h}px">
<img src="/out/${file}" style="width:${WIDTH * scale}px;left:${-((WIDTH - width) / 2) * scale}px;top:${-((HEIGHT - SAFE.height) / 2) * scale}px">
${zone ? `<b style="left:${((width - SAFE.width) / 2) * scale}px;top:0;width:${SAFE.width * scale}px;height:${h}px"></b>` : ""}</div></figure>`;
  };
  const tv = (file, scale) => `<figure><figcaption>Телевизор: картинка целиком, пунктир — безопасная зона ${SAFE.width}×${SAFE.height}</figcaption>
<div class="crop" style="width:${WIDTH * scale}px;height:${HEIGHT * scale}px"><img src="/out/${file}" style="width:${WIDTH * scale}px;left:0;top:0">
<b style="left:${((WIDTH - SAFE.width) / 2) * scale}px;top:${((HEIGHT - SAFE.height) / 2) * scale}px;width:${SAFE.width * scale}px;height:${SAFE.height * scale}px"></b></div></figure>`;
  const round = (size, zoom) => `<figure class="round"><img src="/out/${PAGES.avatar.file}" style="width:${size * zoom}px;height:${size * zoom}px${zoom > 1 ? ";image-rendering:auto" : ""}"><figcaption>${size}${zoom > 1 ? ` ×${zoom}` : ""}</figcaption></figure>`;
  const banners = [["Баннер 1: по-армянски", PAGES["banner-hy"].file], ["Баннер 2: по-армянски и по-русски", PAGES["banner-hy-ru"].file]]
    .map(([title, file]) => `<section><h2>${title}</h2>
${strip(file, SAFE.width, PHONE / SAFE.width, `Телефон, ${PHONE} точек, как есть`, false)}
${strip(file, SAFE.width, 0.75, "Телефон, крупнее: видна только безопасная зона")}
${strip(file, WIDTH, 0.52, "Компьютер: полоса во всю ширину, пунктир — безопасная зона")}
${tv(file, 0.42)}</section>`).join("");
  return `<main><h1>Kvartik · YouTube · лист проверки</h1>
<section><h2>Профиль: кругом, как показывает YouTube</h2><div class="rounds">${[98, 48, 32].map((size) => round(size, 1)).join("")}${[98, 48, 32].map((size) => round(size, 3)).join("")}</div></section>
${banners}</main>`;
}
const SHEET_STYLE = `
* { box-sizing: border-box; margin: 0; }
body { background: var(--fill-paper, white); color: var(--on-fill-paper, black); font-family: var(--font-sans); width: 1440px; }
main { padding: 40px; display: grid; gap: 36px; }
h1 { font-size: 28px; } h2 { font-size: 22px; margin-bottom: 14px; }
figure { margin: 0 0 20px; } figcaption { font-size: 15px; margin-bottom: 6px; }
.crop { position: relative; overflow: hidden; } .crop img { position: absolute; max-width: none; }
.crop b { position: absolute; border: 2px dashed var(--chart-2); }
.rounds { display: flex; align-items: flex-end; gap: 36px; } .round { display: grid; justify-items: center; gap: 8px; margin: 0; }
.round img { border-radius: 50%; }
`;

const TYPES = { ".css": "text/css", ".ttf": "font/ttf", ".png": "image/png" };
const server = http.createServer((request, response) => {
  const url = new URL(request.url, ORIGIN);
  const send = (type, body) => { response.writeHead(200, { "Content-Type": type, "Cache-Control": "no-store" }); response.end(body); };
  if (url.pathname === "/page") {
    const name = url.searchParams.get("name");
    return send("text/html; charset=utf-8", name === "sheet" ? html(sheet(), SHEET_STYLE) : html(PAGES[name].body, STYLE, url.searchParams.has("bare") ? "bare" : ""));
  }
  const file = url.pathname.startsWith("/out/") ? path.join(OUT, path.basename(url.pathname))
    : url.pathname.startsWith("/fonts/") ? path.join(REPO, "crates/app/public/fonts", path.basename(url.pathname))
      : path.join(REPO, "crates/app/style", path.basename(url.pathname));
  if (!fs.existsSync(file)) { response.writeHead(404); return response.end(); }
  return send(TYPES[path.extname(file)] ?? "application/octet-stream", fs.readFileSync(file));
}).listen(PORT, "127.0.0.1");

const wrong = [];
const need = (what, ok) => { console.log(`${ok ? "OK  " : "FAIL"} ${what}`); if (!ok) wrong.push(what); };
fs.mkdirSync(OUT, { recursive: true });
const browser = await Browser.launch({ work: WORK, name: "youtube", port: 9393 });
try {
  const page = await browser.page();
  const open = async (query, width, height) => {
    await page.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    await page.go(`${ORIGIN}/page?${query}`);
    const ready = await page.waitFor(`await document.fonts.ready; await Promise.all([...document.images].map((one) => one.decode())); return document.readyState === "complete";`);
    if (!ready) throw new Error(`страница не открылась: ${query}`);
  };
  const png = async (width, height) => Buffer.from((await page.send("Page.captureScreenshot", {
    format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width, height, scale: 1 },
  })).data, "base64");
  /// Границы всего, что не фон, — по пикселям страницы без узора.
  const ink = async (width, height) => {
    const shot = (await png(width, height)).toString("base64");
    return page.eval(`const image = new Image(); image.src = "data:image/png;base64,${shot}"; await image.decode();
      const canvas = new OffscreenCanvas(${width}, ${height}); const context = canvas.getContext("2d"); context.drawImage(image, 0, 0);
      const { data } = context.getImageData(0, 0, ${width}, ${height}); let [left, top, right, bottom] = [${width}, ${height}, 0, 0]; let far = 0;
      for (let y = 0; y < ${height}; y += 1) for (let x = 0; x < ${width}; x += 1) { const at = (y * ${width} + x) * 4;
        if (Math.abs(data[at] - data[0]) + Math.abs(data[at + 1] - data[1]) + Math.abs(data[at + 2] - data[2]) > 6) {
          left = Math.min(left, x); right = Math.max(right, x + 1); top = Math.min(top, y); bottom = Math.max(bottom, y + 1);
          far = Math.max(far, Math.hypot(x + 0.5 - ${width / 2}, y + 0.5 - ${height / 2})); } }
      return { left, top, right, bottom, far };`);
  };
  await page.send("DOM.enable");
  await page.send("CSS.enable");
  for (const [name, { file, size: [width, height], limit }] of Object.entries(PAGES)) {
    // Чернила — на странице без узора: сам узор — фон.
    await open(`name=${name}&bare`, width, height);
    const box = await ink(width, height);
    if (name === "avatar") {
      need(`${file}: знак внутри круга, до края — ${((1 - box.far / (width / 2)) * 100).toFixed(1)} % радиуса`, box.far < (width / 2) * 0.85);
    } else {
      const zone = { left: (WIDTH - SAFE.width) / 2 + PAD, top: (HEIGHT - SAFE.height) / 2 + PAD };
      need(`${file}: текст и знак ${box.right - box.left}×${box.bottom - box.top} (x ${box.left}–${box.right}, y ${box.top}–${box.bottom}) — внутри безопасной зоны ${SAFE.width}×${SAFE.height} с запасом ${PAD}`,
        box.left >= zone.left && box.top >= zone.top && box.right <= WIDTH - zone.left && box.bottom <= HEIGHT - zone.top);
      const main = await page.eval(`return Math.min(...[...document.querySelectorAll(".main")].map((one) => parseFloat(getComputedStyle(one).fontSize)));`);
      need(`${file}: главная строка на телефоне — ${((main * PHONE) / SAFE.width).toFixed(1)} точки`, (main * PHONE) / SAFE.width >= PHONE_MIN);
      const { root } = await page.send("DOM.getDocument", { depth: 0 });
      const { nodeIds } = await page.send("DOM.querySelectorAll", { nodeId: root.nodeId, selector: "[data-words]" });
      const fonts = new Set();
      for (const nodeId of nodeIds) {
        for (const font of (await page.send("CSS.getPlatformFontsForNode", { nodeId })).fonts) fonts.add(`${font.familyName}${font.isCustomFont ? "" : " (системный)"}`);
      }
      need(`${file}: буквы — своим шрифтом: ${[...fonts].join(", ")}`, fonts.size > 0 && [...fonts].every((one) => /^Noto Sans/.test(one) && !one.includes("системный")));
    }
    await open(`name=${name}`, width, height);
    const bytes = await png(width, height);
    fs.writeFileSync(path.join(OUT, file), bytes);
    const [w, h] = [bytes.readUInt32BE(16), bytes.readUInt32BE(20)];
    need(`${file}: ${w}×${h}, ${(bytes.length / 1024).toFixed(0)} КБ — не больше ${limit} МБ`, w === width && h === height && bytes.length <= limit * 1024 * 1024);
  }
  await open("name=sheet", 1440, 1000);
  const tall = await page.eval("return document.documentElement.scrollHeight;");
  fs.writeFileSync(path.join(OUT, "kvartik-youtube-list-proverki.png"), await png(1440, tall));
  console.log(`лист проверки: ${path.join(OUT, "kvartik-youtube-list-proverki.png")}`);
} finally {
  browser.close();
  server.close();
}
if (wrong.length > 0) {
  console.error(`не прошло: ${wrong.length}`);
  process.exit(1);
}
process.exit(0);
