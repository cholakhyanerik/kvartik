// Сведение роликов для Instagram и TikTok (docs/channels/posts.md, разделы 13
// и 14; решения человека 2026-12-12): клипы экрана (`reels.mjs`), голос
// человека, текст поверх и знак Kvartik в конце — в готовый ролик MP4
// 1080×1920 длиной 15–20 с. Ролики — в папку человека
// (OneDrive, Kvartik-namakner\roliki\gotovo), не в репозиторий.
//
//   node tools/browser/reel-cut.mjs [--only ip-ru|ip-hy|office-ru|office-hy]
//        [--draft] [--clips <папка>] [--voices <папка>] [--out <папка>]
//        [--dist crates/app/dist] [--work C:/tmp/k271]
//
// Что откуда. Текст поверх и слова озвучки — из таблиц и списков разделов
// 13 и 14 `posts.md` (один источник: поправили слова там — сведение берёт
// новые). Клипы — `<клипы>/<ролик>-<язык>-<сцена>-….mp4`. Голос —
// `<голоса>/golos-<ролик>-<язык>-<дубль>.m4a`; дублей несколько — берётся
// лучший по числам (длина, перегруз, шум, паузы между фразами), почему —
// в выводе. `--draft` — без голоса: сцены — по ориентиру секунд таблицы,
// звука нет, ролик — в `<work>/draft` (проверить текст поверх и склейку до
// записи голоса).
//
// Голос (решение человека 2026-12-11: «чистит шум и выравнивает уровень,
// режет паузы»): полоса 70 Гц – 13 кГц, подавление шума (`afftdn`, следит за
// шумом сам), фразы — по тишине, паузы внутри сцены — не длиннее 0,35 с,
// между сценами — 0,45 с, уровень — −14 LUFS, пик не выше −1,5 dBTP
// (`loudnorm` в два прохода: столько берут ленты Instagram и TikTok — общее
// знание, не сверено). Музыки нет. Фразы ложатся на сцены по числу слогов
// озвучки сцены и по длине пауз: граница сцены — пауза, а доли сцен —
// как доли слогов (решение человека 2026-12-11: секунды сцен — под голос,
// а не голос под таблицу).
//
// Текст поверх — карточкой окна (`--fill-hero` и `--on-fill-hero`, шрифт
// заголовков, скругление карточки — `tokens.css` и шрифты сборки, Правила 4
// и 14), в безопасной зоне ленты: текст — только в прямоугольнике
// x 120…920, y 270…1248 кадра 1080×1920. Сверху — 14 % Meta и 240 px TikTok,
// снизу — 35 % Meta (подпись и кнопка рекламы) и 660 px TikTok, по бокам —
// 120 px TikTok, справа — колонка кнопок (151 px по замеру AdManage) с запасом;
// числа — по обзорам сторонних сайтов 2026-12-12, официальные страницы
// Meta и TikTok не открывались. Положение каждой строки текста сценарий
// меряет в браузере и не пускает ролик за зону. Фон карточки шире
// текста: у ролика бухгалтерам он закрывает метку срока пробного ключа
// «Pro» на главном (решение человека 2026-12-12).

import { execFileSync, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { Browser, sleep } from "./cdp.mjs";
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
const VOICES = path.resolve(opt("voices", LETTERS));
const OUT = path.resolve(opt("out", DRAFT ? path.join(WORK, "draft") : path.join(CLIPS, "gotovo")));
if ((OUT + path.sep).toLowerCase().startsWith((path.resolve(REPO) + path.sep).toLowerCase())) {
  throw new Error(`--out: ролики — не в репозиторий (${OUT}): на сайт они не идут`);
}
const DIST = path.resolve(REPO, opt("dist", "crates/app/dist"));
const ONLY = opt("only", null);
const REELS = ["ip-ru", "ip-hy", "office-ru", "office-hy"].filter((r) => ONLY === null || r === ONLY);
if (REELS.length === 0) throw new Error(`--only: знаю ip-ru, ip-hy, office-ru и office-hy, а не ${ONLY}`);
const PORT = 8792;
const ORIGIN = `http://127.0.0.1:${PORT}`;
const FPS = 30;

/// Безопасная зона текста в пикселях кадра 1080×1920 (шапка файла).
const SAFE = { left: 120, right: 920, top: 270, bottom: 1248 };
/// Голос начинается через столько секунд после первого кадра, а знак
/// держится после последнего слова — не меньше `TAIL`.
const LEAD = 0.25;
const TAIL = 1.0;
const LONGEST = 20;
const SHORTEST = 15;
/// Знак Kvartik в конце — не короче, секунд.
const END_CARD = 1.8;

// ——— Слова из posts.md ———

/// Раздел `posts.md` с номером `n`: текст до следующего `## `.
function section(md, n) {
  const start = md.indexOf(`\n## ${n}. `);
  if (start < 0) throw new Error(`в posts.md нет раздела ${n}`);
  const end = md.indexOf("\n## ", start + 1);
  return md.slice(start, end < 0 ? undefined : end);
}

/// Сцены раздела: ориентир секунд и текст поверх на русском и армянском
/// из таблицы, слова озвучки — из списков «Озвучка по-…».
function scenes(sec) {
  const rows = sec.split(/\r?\n/).filter((l) => /^\| \d+–\d+ \|/.test(l)).map((l) => {
    const cells = l.replace(/^\|\s*/, "").replace(/\s*\|\s*$/, "").split(" | ").map((c) => c.trim());
    const [from, to] = cells[0].split("–").map(Number);
    return { from, to, overlay: { ru: cells[2], hy: cells[3] } };
  });
  if (rows.length !== 5) throw new Error(`в таблице раздела ${rows.length} сцен, а не 5`);
  for (const [lang, title] of [["ru", "Озвучка по-русски"], ["hy", "Озвучка по-армянски"]]) {
    const at = sec.indexOf(title);
    if (at < 0) throw new Error(`нет «${title}»`);
    // Заголовок и его список — до первого абзаца, который не пункт списка.
    const block = sec.slice(at).split(/\r?\n\r?\n(?=[^\s-])/)[0];
    const said = [...block.replace(/\s+/g, " ").matchAll(/- [\d–]+ с — «([^»]+)»/g)].map((m) => m[1]);
    if (said.length !== 5) throw new Error(`«${title}»: фраз ${said.length}, а не 5`);
    rows.forEach((row, i) => { (row.voice ??= {})[lang] = said[i]; });
  }
  return rows;
}

/// Слоги фразы — по гласным; «ու» — один звук, «և» — слог.
function syllables(text, lang) {
  const t = text.toLowerCase();
  if (lang === "hy") {
    const latin = (t.match(/[aeiouy]/g) ?? []).length;
    return (t.replaceAll("ու", "U").match(/[աեէըիոօUև]/g) ?? []).length + latin;
  }
  return (t.match(/[аеёиоуыэюяaeiouy]/g) ?? []).length;
}

/// Последняя строка таблицы: «Крупно: «…». Мелко: «…»».
function finale(cell) {
  const big = cell.match(/Крупно: «([^»]+)»/)?.[1];
  const small = cell.match(/Мелко: «([^»]+)»/)?.[1];
  if (!big || !small) throw new Error(`последняя сцена без «Крупно» и «Мелко»: ${cell}`);
  return { big, small: small.split(" · ") };
}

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

const AUDIO = [".m4a", ".mp3", ".wav", ".aac", ".ogg", ".opus"];

/// Дубли голоса ролика: `golos-<ролик>-<язык>-<n>.<ext>`.
function takes(reel) {
  return fs.existsSync(VOICES) ? fs.readdirSync(VOICES)
    .filter((f) => f.startsWith(`golos-${reel}-`) && AUDIO.includes(path.extname(f).toLowerCase()))
    .map((f) => path.join(VOICES, f)).sort() : [];
}

function ffmpeg(list) {
  const r = spawnSync("ffmpeg", ["-hide_banner", "-nostats", ...list], { encoding: "utf8", maxBuffer: 64 << 20 });
  if (r.status !== 0) throw new Error(`ffmpeg: ${r.stderr.split("\n").slice(-6).join(" | ")}`);
  return r.stderr;
}

/// Участки речи `[начало, конец]` в секундах — по огибающей громкости окнами
/// 20 мс. Порог — между шумом пауз (10-й процентиль) и речью (95-й) этой же
/// записи, а не числом: у телефона в комнате и у петлички шум разный,
/// а уровень до разбора меняется только линейно (у `loudnorm` по умолчанию
/// он тянет тихое вверх, и шум пауз проходил за речь — тест 2026-12-12).
/// Провалы короче 0,16 с — внутри слова, участки короче 0,08 с — щелчки.
function speech(file) {
  const raw = execFileSync("ffmpeg", ["-v", "error", "-i", file, "-ac", "1", "-ar", "16000", "-f", "f32le", "-"],
    { maxBuffer: 256 << 20 });
  const pcm = new Float32Array(raw.buffer, raw.byteOffset, Math.floor(raw.length / 4));
  const step = 320;
  const level = [];
  for (let i = 0; i + step <= pcm.length; i += step) {
    let sum = 0;
    for (let j = i; j < i + step; j++) sum += pcm[j] * pcm[j];
    level.push(10 * Math.log10(sum / step + 1e-12));
  }
  if (level.length === 0) return [];
  const sorted = level.toSorted((a, b) => a - b);
  const noise = sorted[Math.floor(sorted.length * 0.1)];
  const loud = sorted[Math.floor(sorted.length * 0.95)];
  const threshold = noise + Math.max(6, 0.35 * (loud - noise));
  const frame = step / 16000;
  const runs = [];
  level.forEach((db, i) => {
    if (db < threshold) return;
    const at = i * frame;
    const last = runs.at(-1);
    if (last && at - last[1] < 0.16) last[1] = at + frame;
    else runs.push([at, at + frame]);
  });
  return runs.filter(([s, e]) => e - s >= 0.08);
}

/// Голос до разбора на фразы: моно 48 кГц, полоса 70 Гц – 13 кГц, подавление
/// шума (следит за шумом сам), уровень — линейно, по пику (−3 dBFS).
function cleaned(take, dir) {
  const band = path.join(dir, `${path.parse(take).name}-band.wav`);
  ffmpeg(["-y", "-i", take, "-ac", "1", "-ar", "48000", "-af", "highpass=f=70,lowpass=f=13000,afftdn=nr=12:tn=1", band]);
  const peak = Number(ffmpeg(["-i", band, "-af", "volumedetect", "-f", "null", "-"]).match(/max_volume: (-?[\d.]+) dB/)?.[1] ?? 0);
  const file = path.join(dir, `${path.parse(take).name}-clean.wav`);
  ffmpeg(["-y", "-i", band, "-af", `volume=${(-3 - peak).toFixed(2)}dB`, file]);
  return file;
}

/// Числа дубля: длина речи, пик исходника (перегруз — от −0,3 dBFS), шум
/// в паузах и число фраз.
function measure(take, clean) {
  const stats = ffmpeg(["-i", take, "-af", "astats=metadata=0:reset=0", "-f", "null", "-"]);
  const peak = Number(stats.match(/Peak level dB: (-?[\d.]+|-inf)/)?.[1] ?? -99);
  const parts = speech(clean);
  const spoken = parts.length ? parts.at(-1)[1] - parts[0][0] : 0;
  const floor = Number(stats.match(/Noise floor dB: (-?[\d.]+|-inf)/)?.[1] ?? -99);
  return { take, clean, parts, spoken, peak, floor };
}

/// Лучший дубль: влезает в ролик, без перегруза, с паузами между фразами
/// (их не меньше пяти), с меньшим шумом, ближе к 17 с.
function best(measured) {
  const score = (m) => (m.spoken + LEAD + TAIL <= LONGEST ? 0 : 100) + (m.peak >= -0.3 ? 20 : 0)
    + (m.parts.length >= 5 ? 0 : 10) + Math.max(0, m.floor + 60) / 4 + Math.abs(m.spoken + LEAD + TAIL - 17) / 3;
  return measured.toSorted((a, b) => score(a) - score(b))[0];
}

/// Фразы — на пять сцен: границы — между участками речи, доли сцен —
/// ближе к долям слогов `want`, а граница на длинной паузе — лучше.
function group(parts, want) {
  const total = parts.at(-1)[1] - parts[0][0];
  const sum = want.reduce((a, b) => a + b, 0);
  const p = want.map((w) => w / sum);
  const m = parts.length;
  if (m < 5) return null;
  const gaps = parts.slice(1).map((pt, i) => pt[0] - parts[i][1]);
  const maxGap = Math.max(...gaps, 0.01);
  // cost[k][j] — лучшая цена первых k сцен, кончившихся участком j - 1.
  const cost = Array.from({ length: 6 }, () => new Array(m + 1).fill(Infinity));
  const from = Array.from({ length: 6 }, () => new Array(m + 1).fill(-1));
  cost[0][0] = 0;
  for (let k = 1; k <= 5; k++) {
    for (let j = k; j <= m - (5 - k); j++) {
      for (let i = k - 1; i < j; i++) {
        if (cost[k - 1][i] === Infinity) continue;
        const share = (parts[j - 1][1] - parts[i][0]) / total;
        const bonus = k < 5 ? 0.005 * (gaps[j - 1] / maxGap) : 0;
        const c = cost[k - 1][i] + (share - p[k - 1]) ** 2 - bonus;
        if (c < cost[k][j]) { cost[k][j] = c; from[k][j] = i; }
      }
    }
  }
  const starts = [];
  for (let k = 5, j = m; k > 0; k--) { const i = from[k][j]; starts.unshift(i); j = i; }
  return starts.map((i, k) => parts.slice(i, starts[k + 1] ?? m));
}

/// Голос ролика: фразы по сценам с короткими паузами, уровень −14 LUFS.
/// Возвращает файл и начало каждой сцены в нём.
function voice(reel, syl, dir) {
  const all = takes(reel);
  if (all.length === 0) return null;
  const measured = all.map((take) => measure(take, cleaned(take, dir)));
  for (const m of measured) {
    console.log(`  дубль ${path.basename(m.take)}: речь ${m.spoken.toFixed(1)} с, фраз ${m.parts.length}, пик ${m.peak} dBFS, шум ${m.floor} dB`);
  }
  const pick = best(measured);
  console.log(`  голос — ${path.basename(pick.take)}`);
  const groups = group(pick.parts, syl) ?? (() => {
    // Пауз меньше пяти — сцены по долям слогов от начала речи.
    const [s0, e0] = [pick.parts[0][0], pick.parts.at(-1)[1]];
    const sum = syl.reduce((a, b) => a + b, 0);
    let at = s0;
    return syl.map((w) => { const piece = [[at, at + (e0 - s0) * w / sum]]; at = piece[0][1]; return piece; });
  })();
  // Сборка: участки речи с запасом 60 мс, паузы — урезанные.
  const pad = 0.06;
  const pieces = [];
  const starts = [];
  let t = 0;
  groups.forEach((g, k) => {
    if (k > 0) { pieces.push({ silence: 0.45 }); t += 0.45; }
    starts.push(t);
    g.forEach(([s, e], i) => {
      if (i > 0) { const gap = Math.min(0.35, Math.max(0.12, s - g[i - 1][1])); pieces.push({ silence: gap }); t += gap; }
      const a = Math.max(0, s - pad), b = e + pad;
      pieces.push({ from: a, to: b }); t += b - a;
    });
  });
  // Вход фильтра берётся один раз — участки речи режутся из его копий.
  const spoken = pieces.filter((pc) => !pc.silence).length;
  const chain = [`[0:a]asplit=${spoken}${Array.from({ length: spoken }, (_, i) => `[a${i}]`).join("")}`];
  const labels = [];
  let copy = 0;
  pieces.forEach((pc, i) => {
    if (pc.silence) chain.push(`anullsrc=r=48000:cl=mono,atrim=duration=${pc.silence.toFixed(3)}[p${i}]`);
    else chain.push(`[a${copy++}]atrim=start=${pc.from.toFixed(3)}:end=${pc.to.toFixed(3)},asetpts=PTS-STARTPTS,afade=t=in:d=0.01,afade=t=out:st=${(pc.to - pc.from - 0.012).toFixed(3)}:d=0.012[p${i}]`);
    labels.push(`[p${i}]`);
  });
  chain.push(`${labels.join("")}concat=n=${labels.length}:v=0:a=1[cut]`);
  const cut = path.join(dir, `${reel}-cut.wav`);
  ffmpeg(["-y", "-i", pick.clean, "-filter_complex", chain.join(";"), "-map", "[cut]", "-ar", "48000", "-ac", "1", cut]);
  // Уровень — в два прохода: мерить, потом линейно.
  const first = ffmpeg(["-i", cut, "-af", "loudnorm=I=-14:TP=-1.5:LRA=11:print_format=json", "-f", "null", "-"]);
  const j = JSON.parse(first.slice(first.lastIndexOf("{"), first.lastIndexOf("}") + 1));
  const final = path.join(dir, `${reel}-voice.wav`);
  ffmpeg(["-y", "-i", cut, "-af", `loudnorm=I=-14:TP=-1.5:LRA=11:measured_I=${j.input_i}:measured_TP=${j.input_tp}`
    + `:measured_LRA=${j.input_lra}:measured_thresh=${j.input_thresh}:offset=${j.target_offset}:linear=true`, "-ar", "48000", final]);
  return { file: final, starts, length: duration(final), take: path.basename(pick.take) };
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
.card p { position: relative; z-index: 1; margin: 0; font-family: var(--font-serif);
  font-weight: var(--weight-heading); font-size: 22px; line-height: 1.22; }
body.end { background: var(--surface); }
.end .stack { position: absolute; left: 40px; right: 54px; top: 96px; height: 316px; display: flex;
  flex-direction: column; align-items: center; justify-content: center; gap: 10px; text-align: center; }
.end img { width: 64px; height: 64px; border-radius: 14px; }
.end .brand { margin: 0; font-family: var(--font-display); font-size: 40px; line-height: 1; color: var(--accent-text); }
.end .big { margin: 4px 0 0; font-family: var(--font-serif); font-weight: var(--weight-heading); font-size: 24px;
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

async function build(page, reel, kind, lang, rows, dir) {
  const syl = rows.map((r) => syllables(r.voice[lang], lang));
  const v = DRAFT ? null : voice(reel, syl, dir);
  if (!DRAFT && !v) {
    console.log(`  голоса нет: ${path.join(VOICES, `golos-${reel}-1.m4a`)} — ролик не сведён`);
    return null;
  }
  // Границы сцен на ленте ролика.
  let bounds;
  let total;
  if (v) {
    bounds = [0, ...v.starts.slice(1).map((s) => LEAD + s - 0.12)];
    total = Math.min(LONGEST, Math.max(SHORTEST, LEAD + v.length + TAIL));
    if (LEAD + v.length + TAIL > LONGEST) console.log(`  голос ${v.length.toFixed(1)} с — ролик длиннее ${LONGEST} с; голос не режется`);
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
    const png = path.join(dir, `${reel}-card${k + 1}.png`);
    await render(page, { lang, text }, png);
    cards.push({ png, from: bounds[k] + 0.08, to: k < 4 ? bounds[k + 1] : endAt + 0.3 });
  }
  const end = path.join(dir, `${reel}-end.png`);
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
  const out = path.join(OUT, `kvartik-${reel}.mp4`);
  ffmpeg(["-y", ...inputs, "-filter_complex", chain.join(";"), "-map", "[vout]", "-map", "[aout]",
    "-c:v", "libx264", "-preset", "slow", "-crf", "18", "-profile:v", "high", "-pix_fmt", "yuv420p", "-r", String(FPS),
    "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2", "-t", total.toFixed(3), "-movflags", "+faststart", out]);
  console.log(`  ролик ${out} — ${duration(out).toFixed(2)} с; сцены с ${bounds.map((b) => b.toFixed(2)).join(", ")}, знак с ${endAt.toFixed(2)}`
    + (v ? `; голос ${v.take}` : "; без голоса"));
  // Кадры для глазного прогона: начало, середина каждой сцены, конец.
  const look = path.join(WORK, "look");
  fs.mkdirSync(look, { recursive: true });
  const times = [["0-start", 0.3], ...lengths.map((len, k) => [`${k + 1}-mid`, bounds[k] + len / 2]), ["9-end", total - 0.15]];
  for (const [name, at] of times) {
    ffmpeg(["-y", "-ss", at.toFixed(3), "-i", out, "-frames:v", "1", "-q:v", "3", path.join(look, `${reel}-${name}.jpg`)]);
  }
  if (v) {
    const loud = ffmpeg(["-i", out, "-af", "ebur128=peak=true", "-f", "null", "-"]);
    const i = loud.match(/I:\s+(-?[\d.]+) LUFS/g)?.at(-1);
    const tp = loud.match(/Peak:\s+(-?[\d.]+) dBFS/g)?.at(-1);
    console.log(`  громкость: ${i}; ${tp}`);
  }
  return out;
}

const md = fs.readFileSync(path.join(REPO, "docs/channels/posts.md"), "utf8");
const BY_KIND = { ip: scenes(section(md, 13)), office: scenes(section(md, 14)) };
const server = own(DIST, PORT, { extra: { "/reel/card.html": pageHtml(), "/reel/card.css": CARD_CSS, "/reel/card.js": CARD_JS } });
fs.mkdirSync(WORK, { recursive: true });
const browser = await Browser.launch({ work: WORK, name: "reel-cut", port: 9343 });
try {
  const page = await browser.page({ context: true });
  // Окно карточек — как у клипов: 360×640 точек при масштабе 3, светлая тема
  // (без неё Chrome берёт тему системы, а `tokens.css` знает обе),
  // прозрачный фон вокруг карточки.
  await page.go(`${ORIGIN}/reel/card.html?spec=${encodeURIComponent(JSON.stringify({ lang: "ru", text: "·", n: 0 }))}`);
  await page.send("Emulation.setDeviceMetricsOverride", { width: 360, height: 640, deviceScaleFactor: 3, mobile: true });
  await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "light" }] });
  await page.send("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
  for (const reel of REELS) {
    const [kind, lang] = reel.split("-");
    console.log(reel);
    const dir = path.join(WORK, reel);
    fs.mkdirSync(dir, { recursive: true });
    await build(page, reel, kind, lang, BY_KIND[kind], dir);
  }
  const errors = [...new Set(page.errors)];
  if (errors.length) console.log("ошибки страницы карточек:", errors.slice(0, 5).join(" | "));
  await page.close();
} finally {
  browser.close();
  await server.stop();
}
await sleep(0);
