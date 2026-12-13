// Сведение роликов для Instagram и TikTok (docs/channels/posts.md, разделы 13
// и 14; решения человека 2026-12-12): клипы экрана (`reels.mjs`), голос
// (`voice.mjs`), текст поверх и знак Kvartik в конце — в готовый ролик MP4
// 1080×1920 длиной 15–20 с, по ролику на каждый голос своего языка: четыре
// ролика на два голоса — восемь файлов `kvartik-<ролик>-<язык>-<голос>.mp4`.
// Ролики — в папку человека (OneDrive, Kvartik-namakner\roliki\gotovo), не
// в репозиторий; какой голос пойдёт в ленту, выбирает человек.
//
//   node tools/browser/reel-cut.mjs [--only ip-ru|ip-hy|office-ru|office-hy]
//        [--voice svetlana|dmitry|anahit|hayk] [--draft] [--clips <папка>]
//        [--voices <папка>] [--out <папка>] [--dist crates/app/dist]
//        [--work C:/tmp/k271]
//
// Что откуда. Текст поверх и слова озвучки — из таблиц и списков разделов
// 13 и 14 `posts.md` (`posts.mjs`: один источник). Клипы —
// `<клипы>/<ролик>-<язык>-<сцена>-….mp4`. Голос — синтетический (решение
// человека 2026-12-12, задача 168): по фразе на сцену
// `<голоса>/<ролик>-<язык>-<голос>-<сцена>[s].wav` (`voice.mjs`; `s` — без
// фразы «можно убрать»). `--draft` — без голоса: сцены — по ориентиру секунд
// таблицы, звука нет, ролик — в `<work>/draft` (проверить текст поверх
// и склейку до озвучки).
//
// Голос: фразы подряд, между сценами — пауза `PAUSE`, уровень — −14 LUFS,
// пик не выше −1,5 dBTP (`loudnorm` в два прохода: столько берут ленты
// Instagram и TikTok — общее знание, не сверено). Музыки нет. Не встаёт
// ролик в 20 с целыми фразами — сцены с фразой «можно убрать» идут
// короткими (posts.md, раздел 13, «Секунды»). Сцена начинается с её фразой:
// граница — чуть раньше первого слова, по длине фраз, а не угадана по тишине,
// как у записи голоса человека до этапа 5 задачи 168.
//
// Текст поверх — карточкой окна (`--fill-hero` и `--on-fill-hero`, шрифт
// и скругление карточки — `tokens.css` и шрифты сборки, Правила 4 и 14),
// в безопасной зоне ленты: текст — только в прямоугольнике x 120…920,
// y 270…1248 кадра 1080×1920. Сверху — 14 % Meta и 240 px TikTok, снизу —
// 35 % Meta (подпись и кнопка рекламы) и 660 px TikTok, по бокам — 120 px
// TikTok, справа — колонка кнопок (151 px по замеру AdManage) с запасом;
// числа — по обзорам сторонних сайтов 2026-12-12, официальные страницы Meta
// и TikTok не открывались. Положение каждой строки текста сценарий меряет
// в браузере и не пускает ролик за зону.

import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { Browser, sleep } from "./cdp.mjs";
import { VOICES, finale, reels } from "./posts.mjs";
import { REPO, own } from "./serve.mjs";

const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 ? args[at + 1] : fallback;
};
const LETTERS = path.join(os.homedir(), "OneDrive", "Documents", "Kvartik-namakner");
const DRAFT = args.includes("--draft");
const WORK = path.resolve(opt("work", "C:/tmp/k271"));
const CLIPS = path.resolve(opt("clips", path.join(LETTERS, "roliki")));
const VOICE_DIR = path.resolve(opt("voices", path.join(CLIPS, "golos")));
const OUT = path.resolve(opt("out", DRAFT ? path.join(WORK, "draft") : path.join(CLIPS, "gotovo")));
if ((OUT + path.sep).toLowerCase().startsWith((path.resolve(REPO) + path.sep).toLowerCase())) {
  throw new Error(`--out: ролики — не в репозиторий (${OUT}): на сайт они не идут`);
}
const DIST = path.resolve(REPO, opt("dist", "crates/app/dist"));
const ONLY = opt("only", null);
const REELS = ["ip-ru", "ip-hy", "office-ru", "office-hy"].filter((r) => ONLY === null || r === ONLY);
if (REELS.length === 0) throw new Error(`--only: знаю ip-ru, ip-hy, office-ru и office-hy, а не ${ONLY}`);
const ONE_VOICE = opt("voice", null);
const PORT = 8792;
const ORIGIN = `http://127.0.0.1:${PORT}`;
const FPS = 30;

/// Безопасная зона текста в пикселях кадра 1080×1920 (шапка файла).
const SAFE = { left: 120, right: 920, top: 270, bottom: 1248 };
/// Голос начинается через столько секунд после первого кадра, а знак
/// держится после последнего слова — не меньше `TAIL`.
const LEAD = 0.25;
const TAIL = 0.8;
/// Пауза между фразами сцен, секунд: у фраз голоса тишины по краям нет.
const PAUSE = 0.35;
const LONGEST = 20;
const SHORTEST = 15;
/// Знак Kvartik в конце — не короче, секунд.
const END_CARD = 1.8;

// ——— Клипы сцен ———

/// Из каких клипов сцена и где в них главное: `moment` — секунда действия
/// в клипе (отрицательная — от конца), `at` — на какой доле сцены оно
/// встаёт; `start` — откуда брать неподвижный клип; `share` — доля сцены
/// у клипа, если их несколько. Числа — из `reels.mjs`: нажатие — через
/// `lead` после начала записи и ещё 0,38 с кружка касания.
const SHOTS = {
  ip: [
    [{ clip: "1-numbers", moment: 1.9, at: 0.3 }],
    [{ clip: "2-form", moment: 1.3, at: 0.2 }],
    [{ clip: "3-rate", moment: -4.1, at: 0.45 }],
    [{ clip: "4-steps", moment: 2.0, at: 0.3 }],
    [{ clip: "5-home", start: 0.5 }],
  ],
  office: [
    [{ clip: "1-summary", start: 0.3 }],
    [{ clip: "1-summary", moment: 2.0, at: 0.1, share: 0.35 },
      { clip: "2a-open", moment: 1.9, at: 0.45, share: 0.25 },
      { clip: "2b-home", start: 0.5, share: 0.4 }],
    [{ clip: "3a-numbers", moment: 1.9, at: 0.4, share: 0.55 },
      { clip: "3b-backup", start: 0.8, share: 0.45 }],
    [{ clip: "4-rate", moment: -4.1, at: 0.45 }],
    [{ clip: "1-summary", start: 0.3 }],
  ],
};

function clipFile(kind, lang, name) {
  const file = path.join(CLIPS, `${kind}-${lang}-${name}.mp4`);
  if (!fs.existsSync(file)) throw new Error(`нет клипа ${file} — запишите его reels.mjs`);
  return file;
}

function duration(file) {
  const out = execFileSync("ffprobe", ["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", file], { encoding: "utf8" });
  return Number(out.trim());
}

// ——— Голос ———

function ffmpeg(list) {
  const r = spawnSync("ffmpeg", ["-hide_banner", "-nostats", ...list], { encoding: "utf8", maxBuffer: 64 << 20 });
  if (r.status !== 0) throw new Error(`ffmpeg: ${r.stderr.split("\n").slice(-6).join(" | ")}`);
  return r.stderr;
}

/// Голос ролика голосом `short`: фразы сцен подряд с паузой `PAUSE`,
/// уровень −14 LUFS. Целые фразы — если ролик с ними не длиннее `LONGEST`,
/// иначе сцены с фразой «можно убрать» — короткие. Возвращает файл, начало
/// каждой сцены в нём и сколько сцен короткие; нет фраз — `null`.
function voice(kind, lang, short, rows, dir) {
  const phrase = (k, mark) => path.join(VOICE_DIR, `${kind}-${lang}-${short}-${k + 1}${mark}.wav`);
  const full = rows.map((_, k) => phrase(k, ""));
  if (!full.every((f) => fs.existsSync(f))) return null;
  const length = (list) => list.reduce((sum, f) => sum + duration(f), 0) + PAUSE * (list.length - 1);
  let pick = full;
  if (LEAD + length(full) + TAIL > LONGEST) {
    pick = rows.map((row, k) => (row.cut[lang] && fs.existsSync(phrase(k, "s")) ? phrase(k, "s") : full[k]));
  }
  const starts = [];
  let t = 0;
  const inputs = [];
  const chain = [];
  const labels = [];
  pick.forEach((file, k) => {
    if (k > 0) {
      chain.push(`anullsrc=r=48000:cl=mono,atrim=duration=${PAUSE.toFixed(3)}[p${k}]`);
      labels.push(`[p${k}]`);
      t += PAUSE;
    }
    starts.push(t);
    inputs.push("-i", file);
    chain.push(`[${k}:a]aresample=48000,aformat=channel_layouts=mono,asetpts=PTS-STARTPTS[v${k}]`);
    labels.push(`[v${k}]`);
    t += duration(file);
  });
  chain.push(`${labels.join("")}concat=n=${labels.length}:v=0:a=1[cut]`);
  const cut = path.join(dir, `${kind}-${lang}-${short}-cut.wav`);
  ffmpeg(["-y", ...inputs, "-filter_complex", chain.join(";"), "-map", "[cut]", "-ar", "48000", "-ac", "1", cut]);
  // Уровень — в два прохода: мерить, потом линейно.
  const first = ffmpeg(["-i", cut, "-af", "loudnorm=I=-14:TP=-1.5:LRA=11:print_format=json", "-f", "null", "-"]);
  const j = JSON.parse(first.slice(first.lastIndexOf("{"), first.lastIndexOf("}") + 1));
  const final = path.join(dir, `${kind}-${lang}-${short}-voice.wav`);
  ffmpeg(["-y", "-i", cut, "-af", `loudnorm=I=-14:TP=-1.5:LRA=11:measured_I=${j.input_i}:measured_TP=${j.input_tp}`
    + `:measured_LRA=${j.input_lra}:measured_thresh=${j.input_thresh}:offset=${j.target_offset}:linear=true`, "-ar", "48000", final]);
  return { file: final, starts, length: duration(final), shortened: pick.filter((f, k) => f !== full[k]).length };
}

// ——— Карточки текста поверх ———

const CARD_CSS = `html, body { margin: 0; }
body { width: 360px; height: 640px; position: relative; overflow: hidden; background: transparent;
  font-family: var(--font-sans); color: var(--text); -webkit-font-smoothing: antialiased; }
.card { position: absolute; left: 16px; right: 16px; top: 90px; min-height: 82px; box-sizing: border-box;
  padding: 14px 40px 14px 28px; border-radius: var(--radius-xl); background: var(--fill-hero);
  color: var(--on-fill-hero); overflow: hidden; display: flex; align-items: center; }
.card::after { content: ""; position: absolute; right: -44px; top: -44px; width: 104px; height: 104px;
  border-radius: 50%; background: var(--decor-hero); }
.card p { position: relative; z-index: 1; margin: 0; font-weight: var(--weight-strong); font-size: 22px; line-height: 1.22; }
body.end { background: var(--surface); }
.end .stack { position: absolute; left: 40px; right: 54px; top: 96px; height: 316px; display: flex;
  flex-direction: column; align-items: center; justify-content: center; gap: 10px; text-align: center; }
.end img { width: 64px; height: 64px; border-radius: 14px; }
.end .brand { margin: 0; font-weight: var(--weight-strong); font-size: 40px; line-height: 1; color: var(--accent-text); }
.end .big { margin: 4px 0 0; font-weight: var(--weight-strong); font-size: 24px;
  line-height: 1.2; color: var(--text); }
.end .small { margin: 4px 0 0; padding: 0; list-style: none; font-size: 13px; line-height: 1.4; color: var(--text-muted); }
`;

// Слова — только текстом (`textContent`): страница — та же, что у сайта,
// с его CSP, и разметки из слов не собирает.
const CARD_JS = `const spec = JSON.parse(new URLSearchParams(location.search).get("spec"));
document.documentElement.lang = spec.lang;
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
if (spec.end) {
  document.body.className = "end";
  const stack = el("div", "stack");
  const img = el("img"); img.src = "/app/icons/icon-512.png"; img.alt = "";
  stack.append(img, el("p", "brand", "Kvartik"), el("p", "big", spec.big));
  const list = el("ul", "small");
  for (const line of spec.small) list.append(el("li", "", line));
  stack.append(list);
  document.body.append(stack);
} else {
  const card = el("div", "card");
  card.append(el("p", "", spec.text));
  document.body.append(card);
}
Promise.all([document.fonts.ready, ...[...document.images].map((i) => i.decode().catch(() => {}))]).then(() => {
  const range = document.createRange();
  const boxes = [];
  for (const p of document.querySelectorAll("p, li")) {
    range.selectNodeContents(p);
    for (const r of range.getClientRects()) boxes.push([r.left, r.top, r.right, r.bottom]);
  }
  window.boxes = boxes;
  document.body.dataset.ready = String(spec.n);
});
`;

function pageHtml() {
  const css = (prefix) => fs.readdirSync(path.join(DIST, "app")).find((f) => f.startsWith(prefix) && f.endsWith(".css"));
  const tokens = css("tokens-"), fonts = css("fonts-");
  if (!tokens || !fonts) throw new Error(`в ${DIST}\\app нет tokens-*.css или fonts-*.css — соберите сайт (trunk build --release)`);
  // Без `viewport` окно телефона раскладывает страницу на 980 точек.
  return `<!DOCTYPE html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<link rel="icon" href="/app/icons/icon-32.png">
<link rel="stylesheet" href="/app/${tokens}"><link rel="stylesheet" href="/app/${fonts}"><link rel="stylesheet" href="/reel/card.css">
<script src="/reel/card.js" defer></script></head><body></body></html>`;
}

/// Картинка 1080×1920 с карточкой (`spec.text`) или знаком в конце
/// (`spec.end`): прозрачная вокруг карточки, знак — на фоне программы.
/// Строки текста — в безопасной зоне, иначе ошибка.
let drawn = 0;
async function render(page, spec, file) {
  // Переход — в пределах своего сайта: окно и тема, заданные один раз
  // (`card`), сохраняются; номер отличает новую карточку от прежней.
  const n = ++drawn;
  await page.go(`${ORIGIN}/reel/card.html?spec=${encodeURIComponent(JSON.stringify({ ...spec, n }))}`);
  const ok = await page.waitFor(`return document.body?.dataset.ready === ${JSON.stringify(String(n))} ? true : null;`, 20000);
  if (!ok) throw new Error(`карточка не нарисовалась: ${JSON.stringify(spec)}`);
  const boxes = await page.eval("return window.boxes;");
  for (const [l, t, r, b] of boxes) {
    const [L, T, R, B] = [l * 3, t * 3, r * 3, b * 3];
    if (L < SAFE.left - 1 || R > SAFE.right + 1 || T < SAFE.top - 1 || B > SAFE.bottom + 1) {
      throw new Error(`текст «${spec.text ?? spec.big}» выходит из безопасной зоны: ${[L, T, R, B].map(Math.round).join(", ")}`);
    }
  }
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  fs.writeFileSync(file, Buffer.from(data, "base64"));
  return boxes.length;
}

// ——— Ролик ———

/// Сцена из клипов: куски с началом и длиной — по `SHOTS`.
function pieces(kind, lang, k, length) {
  const shots = SHOTS[kind][k];
  return shots.map((s) => {
    const file = clipFile(kind, lang, s.clip);
    const len = duration(file);
    const d = length * (s.share ?? 1);
    let start;
    if (s.start !== undefined) start = s.start;
    else {
      const moment = s.moment < 0 ? len + s.moment : s.moment;
      start = moment - s.at * d;
    }
    start = Math.max(0, Math.min(start, Math.max(0, len - 0.4)));
    return { file, start, d, len };
  });
}

/// Ролик `reel` голосом `short` (`null` — черновик без голоса).
async function build(page, reel, kind, lang, short, rows, dir) {
  const v = short === null ? null : voice(kind, lang, short, rows, dir);
  if (short !== null && !v) {
    console.log(`  голоса нет: ${path.join(VOICE_DIR, `${kind}-${lang}-${short}-1.wav`)} — запишите его voice.mjs; ролик не сведён`);
    return null;
  }
  const name = short === null ? reel : `${reel}-${short}`;
  // Границы сцен на ленте ролика.
  let bounds;
  let total;
  if (v) {
    bounds = [0, ...v.starts.slice(1).map((s) => LEAD + s - 0.12)];
    total = Math.min(LONGEST, Math.max(SHORTEST, LEAD + v.length + TAIL));
    if (LEAD + v.length + TAIL > LONGEST) console.log(`  голос ${v.length.toFixed(1)} с — ролик длиннее ${LONGEST} с и с короткими фразами`);
    total = Math.max(total, LEAD + v.length + 0.5);
  } else {
    bounds = rows.map((r) => r.from);
    total = rows.at(-1).to;
  }
  const lengths = bounds.map((b, k) => (bounds[k + 1] ?? total) - b);
  // Знак — во второй половине последней сцены, не короче END_CARD.
  const endAt = Math.min(total - END_CARD, bounds[4] + lengths[4] * 0.45);
  // Картинки.
  const cards = [];
  for (let k = 0; k < 5; k++) {
    const text = k < 4 ? rows[k].overlay[lang] : finale(rows[4].overlay[lang]).big;
    const png = path.join(dir, `${name}-card${k + 1}.png`);
    await render(page, { lang, text }, png);
    cards.push({ png, from: bounds[k] + 0.08, to: k < 4 ? bounds[k + 1] : endAt + 0.3 });
  }
  const end = path.join(dir, `${name}-end.png`);
  await render(page, { lang, end: true, ...finale(rows[4].overlay[lang]) }, end);
  // Видео: куски сцен подряд, поверх — карточки и знак.
  const inputs = [];
  const chain = [];
  const parts = [];
  // Номер входа — по числу `-i`: у картинок перед ним ещё `-loop` и длина.
  let index = 0;
  lengths.forEach((len, k) => {
    for (const pc of pieces(kind, lang, k, len)) {
      const i = index++;
      inputs.push("-i", pc.file);
      const have = Math.max(0.04, Math.min(pc.d, pc.len - pc.start));
      chain.push(`[${i}:v]trim=start=${pc.start.toFixed(3)}:duration=${have.toFixed(3)},setpts=PTS-STARTPTS,fps=${FPS},`
        + `tpad=stop_mode=clone:stop_duration=${(pc.d - have + 0.1).toFixed(3)},trim=duration=${pc.d.toFixed(3)},setpts=PTS-STARTPTS,`
        + `scale=1080:1920,setsar=1,format=yuv420p[s${i}]`);
      parts.push(`[s${i}]`);
    }
  });
  chain.push(`${parts.join("")}concat=n=${parts.length}:v=1:a=0[base0]`);
  let last = "base0";
  for (const c of cards) {
    inputs.push("-loop", "1", "-framerate", String(FPS), "-t", total.toFixed(3), "-i", c.png);
    chain.push(`[${index}:v]format=rgba,fade=t=in:st=${c.from.toFixed(3)}:d=0.2:alpha=1,`
      + `fade=t=out:st=${(c.to - 0.15).toFixed(3)}:d=0.15:alpha=1[c${index}]`);
    chain.push(`[${last}][c${index}]overlay=0:0:enable='between(t,${c.from.toFixed(3)},${c.to.toFixed(3)})'[o${index}]`);
    last = `o${index}`;
    index++;
  }
  inputs.push("-loop", "1", "-framerate", String(FPS), "-t", total.toFixed(3), "-i", end);
  chain.push(`[${index}:v]format=rgba,fade=t=in:st=${endAt.toFixed(3)}:d=0.35:alpha=1[e]`);
  chain.push(`[${last}][e]overlay=0:0:enable='gte(t,${endAt.toFixed(3)})',format=yuv420p[vout]`);
  index++;
  // Звук: голос через LEAD, тишина до конца; без голоса — тишина.
  if (v) {
    inputs.push("-i", v.file);
    chain.push(`[${index}:a]adelay=${Math.round(LEAD * 1000)}:all=1,apad=whole_dur=${total.toFixed(3)},atrim=duration=${total.toFixed(3)}[aout]`);
  } else {
    chain.push(`anullsrc=r=48000:cl=stereo,atrim=duration=${total.toFixed(3)}[aout]`);
  }
  fs.mkdirSync(OUT, { recursive: true });
  const out = path.join(OUT, `kvartik-${name}.mp4`);
  ffmpeg(["-y", ...inputs, "-filter_complex", chain.join(";"), "-map", "[vout]", "-map", "[aout]",
    "-c:v", "libx264", "-preset", "slow", "-crf", "18", "-profile:v", "high", "-pix_fmt", "yuv420p", "-r", String(FPS),
    "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2", "-t", total.toFixed(3), "-movflags", "+faststart", out]);
  console.log(`  ролик ${out} — ${duration(out).toFixed(2)} с; сцены с ${bounds.map((b) => b.toFixed(2)).join(", ")}, знак с ${endAt.toFixed(2)}`
    + (v ? `; голос ${short}${v.shortened ? `, коротких сцен ${v.shortened}` : ""}` : "; без голоса"));
  // Кадры для глазного прогона: начало, середина каждой сцены, конец.
  const look = path.join(WORK, "look");
  fs.mkdirSync(look, { recursive: true });
  const times = [["0-start", 0.3], ...lengths.map((len, k) => [`${k + 1}-mid`, bounds[k] + len / 2]), ["9-end", total - 0.15]];
  for (const [what, at] of times) {
    ffmpeg(["-y", "-ss", at.toFixed(3), "-i", out, "-frames:v", "1", "-q:v", "3", path.join(look, `${name}-${what}.jpg`)]);
  }
  if (v) {
    const loud = ffmpeg(["-i", out, "-af", "ebur128=peak=true", "-f", "null", "-"]);
    const i = loud.match(/I:\s+(-?[\d.]+) LUFS/g)?.at(-1);
    const tp = loud.match(/Peak:\s+(-?[\d.]+) dBFS/g)?.at(-1);
    console.log(`  громкость: ${i}; ${tp}`);
  }
  return out;
}

const BY_KIND = reels();
const server = own(DIST, PORT, { extra: { "/reel/card.html": pageHtml(), "/reel/card.css": CARD_CSS, "/reel/card.js": CARD_JS } });
fs.mkdirSync(WORK, { recursive: true });
const browser = await Browser.launch({ work: WORK, name: "reel-cut", port: 9343 });
try {
  const page = await browser.page({ context: true });
  // Окно карточек — как у клипов: 360×640 точек при масштабе 3, тема —
  // основная, тёмная (`:root` `tokens.css`: метки темы у страницы карточек
  // нет), прозрачный фон вокруг карточки.
  await page.go(`${ORIGIN}/reel/card.html?spec=${encodeURIComponent(JSON.stringify({ lang: "ru", text: "·", n: 0 }))}`);
  await page.send("Emulation.setDeviceMetricsOverride", { width: 360, height: 640, deviceScaleFactor: 3, mobile: true });
  await page.send("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
  for (const reel of REELS) {
    const [kind, lang] = reel.split("-");
    console.log(reel);
    const dir = path.join(WORK, reel);
    fs.mkdirSync(dir, { recursive: true });
    const voices = DRAFT ? [null] : VOICES[lang].map(([short]) => short).filter((short) => ONE_VOICE === null || short === ONE_VOICE);
    for (const short of voices) await build(page, reel, kind, lang, short, BY_KIND[kind], dir);
  }
  const errors = [...new Set(page.errors)];
  if (errors.length) console.log("ошибки страницы карточек:", errors.slice(0, 5).join(" | "));
  await page.close();
} finally {
  browser.close();
  await server.stop();
}
await sleep(0);
