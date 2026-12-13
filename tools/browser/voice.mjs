// Озвучка роликов для Instagram и TikTok синтетическим голосом (задача 168,
// этап 5; решение человека 2026-12-12: голос роликов разделов 13 и 14
// docs/channels/posts.md — не его, а синтетический). Azure AI Speech, тариф F0:
// по фразе на сцену — WAV 48 кГц моно в папку человека
// (OneDrive, Kvartik-namakner\roliki\golos), не в репозиторий. Сводит голос
// с клипами экрана и текстом поверх `reel-cut.mjs`.
//
//   node tools/browser/voice.mjs [--only ip-ru|ip-hy|office-ru|office-hy]
//        [--out <папка>] [--again] [--no-check]
//   node tools/browser/voice.mjs --try <ru|hy> "<слова>"
//
// Слова — озвучка разделов 13 и 14 `posts.md` (`posts.mjs`: один источник);
// у сцены с фразой «можно убрать» — ещё короткая запись без неё
// (`…-5s.wav`): её берёт сведение, когда целый голос длиннее ролика.
//
// Ключ и регион — только из файла `Kvartik-namakner\azure-speech.txt`
// (строка 1 — ключ, строка 2 — регион): ни в репозиторий, ни в вывод, ни
// в слова ошибки — сценарий печатает только числа и слова озвучки. В запрос
// уходят слова озвучки и ничего о человеке; `User-Agent` — общий.
//
// Голоса — по два на язык (решение человека 2026-12-12): hy-AM-AnahitNeural
// и hy-AM-HaykNeural, а русские — на выбор агента: ru-RU-SvetlanaNeural
// и ru-RU-DmitryNeural (женский и мужской; Svetlana и Dmitry — основные
// русские нейронные голоса Azure, Dariya — третий). Какой пойдёт в ленту,
// выбирает человек, послушав ролики на телефоне.
//
// SSML: темп спокойный (`prosody rate`), тишина в начале и в конце фразы —
// ровно ноль (`mstts:silence`): паузы между сценами ставит сведение, по
// фразе на сцену, и граница сцены в ролике — точная, а не угаданная по
// тишине. Произношение — подсказками `<sub alias>` (`SAY`): «Kvartik»
// звучит «Квартик» и «Կվարտիկ», а «ИП» — «и-пэ»; что ещё правлено и почему
// — у самих подсказок.
//
// Проверка (без `--no-check`): каждую фразу сценарий отдаёт распознаванию
// речи того же Azure AI Speech (короткое аудио, REST) и сверяет услышанное
// со словами posts.md — по словам; у русских — ещё оценка произношения
// каждого слова (Pronunciation Assessment, для hy-AM её нет). Агент голоса
// не слышит: расхождение распознавания — повод поправить слово подсказкой,
// а чисто ли звучит, решает человек на телефоне.
//
// Повтор не тратит запросов: у каждой фразы рядом — отпечаток её SSML
// (`manifest.json`), и записывается заново только изменившаяся (`--again` —
// все). F0 пускает 20 запросов в минуту — между запросами пауза.

import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { sleep } from "./cdp.mjs";
import { VOICES, reels, said } from "./posts.mjs";
import { REPO } from "./serve.mjs";

const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const at = args.indexOf(`--${name}`);
  return at >= 0 ? args[at + 1] : fallback;
};
const LETTERS = path.join(os.homedir(), "OneDrive", "Documents", "Kvartik-namakner");
const KEY_FILE = path.join(LETTERS, "azure-speech.txt");
const OUT = path.resolve(opt("out", path.join(LETTERS, "roliki", "golos")));
if ((OUT + path.sep).toLowerCase().startsWith((path.resolve(REPO) + path.sep).toLowerCase())) {
  throw new Error(`--out: голос — не в репозиторий (${OUT}): на сайт он не идёт`);
}
const ONLY = opt("only", null);
const REELS = ["ip-ru", "ip-hy", "office-ru", "office-hy"].filter((r) => ONLY === null || r === ONLY);
if (REELS.length === 0) throw new Error(`--only: знаю ip-ru, ip-hy, office-ru и office-hy, а не ${ONLY}`);
const AGAIN = args.includes("--again");
const CHECK = !args.includes("--no-check");

const LOCALE = { ru: "ru-RU", hy: "hy-AM" };
/// Темп — голоса по умолчанию: 2,1–2,6 слова в секунду (2026-12-13), около
/// «спокойно» правила постов (2–2,5 слова в секунду, `.claude/rules/process/posts.md`,
/// «Озвучка»). На 6 % медленнее русский голос читал 1,9 слова в секунду, и ни
/// один ролик не вставал в 20 с (проба 2026-12-13).
const RATE = "+0%";

/// Подсказки произношения: что в словах posts.md (целым словом) — как его
/// читать. Только то, что голос читает не так или может прочесть не так.
///
/// Голоса hy-AM глотают «Կ» перед «վ» в начале фразы: «Կվարտիկը…» длится
/// столько же, сколько «Վարտիկը…», и распознавание слышит «Վարտիքը» (оба
/// голоса, 2026-12-13; подсказки «Կըվարտիկ» и «Քվարտիկ» не помогли), а
/// посреди фразы — «կը վարտիկը», то есть «к» звучит. Поэтому в армянской
/// озвучке posts.md Kvartik — не первым словом фразы.
const SAY = {
  ru: [
    // Латиницей посреди русского голос Azure читает по-английски.
    ["Kvartik", "Квартик"],
    // Аббревиатура — по буквам: «и-пэ», а не слогом «ип».
    ["ИП", "и-пэ"],
  ],
  hy: [
    // Окончание через дефис голос читает отдельно, с паузой.
    ["Kvartik-ը", "Կվարտիկը"],
    ["Kvartik-ն", "Կվարտիկն"],
    ["Kvartik", "Կվարտիկ"],
    // «ԱՁ» голос читает по буквам, слитно, и распознавание слышит «ած»
    // («ա-ձե», «աձե», «ա ձը» — «ա ձ» или «ածի»); полные слова — без
    // ошибки и грамматичны после «մի քանի» (2026-12-13).
    ["ԱՁ", "անհատ ձեռնարկատեր"],
  ],
};

/// Ключ и регион из файла человека — без вывода.
function account() {
  if (!fs.existsSync(KEY_FILE)) throw new Error(`нет файла ${KEY_FILE}`);
  const [key = "", region = ""] = fs.readFileSync(KEY_FILE, "utf8").split(/\r?\n/).map((s) => s.trim());
  if (!/^[A-Za-z0-9]{20,}$/.test(key)) throw new Error(`${KEY_FILE}: в строке 1 не ключ`);
  if (!/^[a-z0-9]+$/.test(region)) throw new Error(`${KEY_FILE}: в строке 2 не регион`);
  return { key, region };
}

const xml = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/// Слова фразы в SSML: подсказки — `<sub alias>` целым словом.
function marked(text, lang) {
  let out = "";
  let rest = text;
  const rules = SAY[lang].map(([word, alias]) => ({ word, alias,
    re: new RegExp(`(?<![\\p{L}\\p{N}-])${escapeRe(word)}(?![\\p{L}\\p{N}-])`, "u") }));
  for (;;) {
    let first = null;
    for (const rule of rules) {
      const m = rule.re.exec(rest);
      if (m && (first === null || m.index < first.m.index)) first = { m, rule };
    }
    if (first === null) return out + xml(rest);
    out += xml(rest.slice(0, first.m.index)) + `<sub alias="${xml(first.rule.alias)}">${xml(first.rule.word)}</sub>`;
    rest = rest.slice(first.m.index + first.rule.word.length);
  }
}

/// Лигатуру «և» (U+0587) голоса hy-AM не читают: «մինչև» звучит «մինչ»,
/// «ձևի» — «ձի» (проверено распознаванием 2026-12-13, оба голоса), а «եւ» —
/// тот же звук прежним письмом — читают верно.
const readable = (text, lang) => (lang === "hy" ? text.replaceAll("\u0587", "\u0565\u0582") : text);

function ssml(text, lang, voice) {
  text = readable(text, lang);
  return `<speak version="1.0" xmlns="http://www.w3.org/2001/10/synthesis" xmlns:mstts="https://www.w3.org/2001/mstts" xml:lang="${LOCALE[lang]}">`
    + `<voice name="${voice}"><mstts:silence type="Leading-exact" value="0ms"/><mstts:silence type="Tailing-exact" value="0ms"/>`
    + `<prosody rate="${RATE}">${marked(text, lang)}</prosody></voice></speak>`;
}

/// Запрос к Azure с повтором на 429 и 5xx; между запросами — пауза F0.
let last = 0;
async function call(url, init, what) {
  for (let attempt = 1; ; attempt++) {
    const wait = last + 3200 - Date.now();
    if (wait > 0) await sleep(wait);
    last = Date.now();
    const r = await fetch(url, init);
    if (r.ok) return r;
    const retry = r.status === 429 || r.status >= 500;
    const body = (await r.text()).slice(0, 200).replace(/\s+/g, " ");
    if (!retry || attempt >= 4) throw new Error(`${what}: Azure ответил ${r.status} ${body}`);
    await sleep(Number(r.headers.get("retry-after") ?? 10) * 1000);
  }
}

async function synthesize({ key, region }, body) {
  const r = await call(`https://${region}.tts.speech.microsoft.com/cognitiveservices/v1`, {
    method: "POST",
    headers: { "Ocp-Apim-Subscription-Key": key, "Content-Type": "application/ssml+xml",
      "X-Microsoft-OutputFormat": "riff-48khz-16bit-mono-pcm", "User-Agent": "tts-client" },
    body,
  }, "синтез");
  return Buffer.from(await r.arrayBuffer());
}

function seconds(file) {
  return Number(execFileSync("ffprobe", ["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", file], { encoding: "utf8" }).trim());
}

/// Слова для сравнения: строчные, без знаков, «ё» — «е».
/// Армянские знаки вопроса, восклицания и ударения (՞ ՜ ՛) стоят внутри
/// слова и его не делят, а «և» распознавание пишет и «եւ».
const words = (s) => s.toLowerCase().replaceAll("ё", "е").replace(/[\u055B\u055C\u055E]/gu, "").replaceAll("\u0587", "\u0565\u0582")
  .replace(/[^\p{L}\p{N}\s-]/gu, " ").replace(/-/g, " ").split(/\s+/).filter(Boolean);

/// Расхождение по словам (наибольшая общая подпоследовательность):
/// чего в услышанном нет и что в нём лишнее.
function diff(want, got) {
  const a = words(want), b = words(got);
  const L = Array.from({ length: a.length + 1 }, () => new Array(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i--) for (let j = b.length - 1; j >= 0; j--) {
    L[i][j] = a[i] === b[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  }
  const missing = [], extra = [];
  let i = 0, j = 0;
  while (i < a.length && j < b.length) {
    if (a[i] === b[j]) { i++; j++; } else if (L[i + 1][j] >= L[i][j + 1]) missing.push(a[i++]); else extra.push(b[j++]);
  }
  missing.push(...a.slice(i));
  extra.push(...b.slice(j));
  return { missing, extra, same: L[0][0], total: a.length };
}

/// Распознать фразу: 16 кГц моно, короткое аудио REST. У русских — ещё
/// оценка произношения по словам posts.md с подсказками (что голос должен
/// был сказать).
async function recognize({ key, region }, file, lang, reference) {
  // 0,3 с тишины до и после: распознаватель без неё теряет первый звук
  // фразы, а у голоса тишины по краям нет (`mstts:silence`).
  const pcm = execFileSync("ffmpeg", ["-v", "error", "-i", file, "-af", "adelay=300:all=1,apad=pad_dur=0.3",
    "-ac", "1", "-ar", "16000", "-f", "wav", "-"], { maxBuffer: 64 << 20 });
  const headers = { "Ocp-Apim-Subscription-Key": key, "Content-Type": "audio/wav; codecs=audio/pcm; samplerate=16000",
    "Accept": "application/json", "User-Agent": "stt-client" };
  if (lang === "ru") {
    headers["Pronunciation-Assessment"] = Buffer.from(JSON.stringify({ ReferenceText: reference, GradingSystem: "HundredMark",
      Granularity: "Word", Dimension: "Comprehensive", EnableMiscue: true })).toString("base64");
  }
  const r = await call(`https://${region}.stt.speech.microsoft.com/speech/recognition/conversation/cognitiveservices/v1`
    + `?language=${LOCALE[lang]}&format=detailed`, { method: "POST", headers, body: pcm }, "распознавание");
  const j = await r.json();
  const best = j.NBest?.[0];
  return { status: j.RecognitionStatus, text: best?.Lexical ?? best?.Display ?? j.DisplayText ?? "",
    display: best?.Display ?? j.DisplayText ?? "", confidence: best?.Confidence ?? null,
    accuracy: best?.PronunciationAssessment?.AccuracyScore ?? best?.AccuracyScore ?? null,
    weak: (best?.Words ?? []).filter((w) => {
      const pa = w.PronunciationAssessment ?? w;
      return (pa.ErrorType && pa.ErrorType !== "None") || (pa.AccuracyScore ?? 100) < 80;
    }).map((w) => {
      const pa = w.PronunciationAssessment ?? w;
      return `${w.Word} (${pa.ErrorType ?? "?"}, ${pa.AccuracyScore ?? "?"})`;
    }) };
}

/// То, что голос должен сказать: слова posts.md с подставленными подсказками.
const spoken = (text, lang) => SAY[lang].reduce((s, [word, alias]) =>
  s.replace(new RegExp(`(?<![\\p{L}\\p{N}-])${escapeRe(word)}(?![\\p{L}\\p{N}-])`, "gu"), alias), text);

/// Проба слов (`--try <язык> "<слова>"`): каждый голос языка говорит их,
/// распознавание называет услышанное — подобрать подсказку `SAY`, не трогая
/// записей роликов. Файлы — в `<голос>/try/`.
async function attempt(azure, lang, text) {
  if (!VOICES[lang]) throw new Error(`--try: язык ${lang} — знаю ru и hy`);
  const dir = path.join(OUT, "try");
  fs.mkdirSync(dir, { recursive: true });
  for (const [short, voice] of VOICES[lang]) {
    const file = path.join(dir, `${short}-${crypto.createHash("sha256").update(text).digest("hex").slice(0, 8)}.wav`);
    fs.writeFileSync(file, await synthesize(azure, ssml(text, lang, voice)));
    const heard = await recognize(azure, file, lang, spoken(text, lang));
    const d = diff(spoken(text, lang), heard.text);
    console.log(`${short}: ${seconds(file).toFixed(2)} с · услышано «${heard.display}» · ${d.same}/${d.total}`
      + (d.missing.length ? ` · нет: ${d.missing.join(" ")}` : "") + (d.extra.length ? ` · лишнее: ${d.extra.join(" ")}` : "")
      + (heard.weak.length ? ` · слабые: ${heard.weak.join(", ")}` : ""));
  }
}

const azure = account();
fs.mkdirSync(OUT, { recursive: true });
const tried = args.indexOf("--try");
if (tried >= 0) {
  await attempt(azure, args[tried + 1], args[tried + 2] ?? "");
  process.exit(0);
}
const BY_KIND = reels();
const MANIFEST = path.join(OUT, "manifest.json");
const manifest = fs.existsSync(MANIFEST) ? JSON.parse(fs.readFileSync(MANIFEST, "utf8")) : {};
const report = [];
console.log("голос — в", OUT);
for (const reel of REELS) {
  const [kind, lang] = reel.split("-");
  const rows = BY_KIND[kind];
  for (const [short, voice] of VOICES[lang]) {
    console.log(`${reel} ${short}`);
    let total = 0;
    for (const [k, row] of rows.entries()) {
      const variants = [["", said(row, lang)], ...(row.cut[lang] ? [["s", said(row, lang, true)]] : [])];
      for (const [mark, text] of variants) {
        const name = `${kind}-${lang}-${short}-${k + 1}${mark}.wav`;
        const file = path.join(OUT, name);
        const body = ssml(text, lang, voice);
        const print = crypto.createHash("sha256").update(body).digest("hex");
        if (AGAIN || manifest[name] !== print || !fs.existsSync(file)) {
          fs.writeFileSync(file, await synthesize(azure, body));
          manifest[name] = print;
          fs.writeFileSync(MANIFEST, JSON.stringify(manifest, null, 2));
        }
        const len = seconds(file);
        if (!mark) total += len;
        let line = `  ${name}: ${len.toFixed(2)} с`;
        if (CHECK) {
          const heard = await recognize(azure, file, lang, spoken(text, lang));
          const d = diff(spoken(text, lang), heard.text);
          line += ` · услышано ${d.same}/${d.total} слов`;
          if (heard.accuracy !== null) line += ` · произношение ${heard.accuracy}`;
          if (d.missing.length) line += ` · нет: ${d.missing.join(" ")}`;
          if (d.extra.length) line += ` · лишнее: ${d.extra.join(" ")}`;
          if (heard.weak.length) line += ` · слабые: ${heard.weak.join(", ")}`;
          report.push({ name, text, heard: heard.display, ...d, accuracy: heard.accuracy, weak: heard.weak, status: heard.status });
        }
        console.log(line);
      }
    }
    // Длина голоса ролика без пауз между сценами (их ставит сведение).
    const count = rows.reduce((n, row) => n + words(said(row, lang)).length, 0);
    console.log(`  всего фраз ${total.toFixed(2)} с, ${(count / total).toFixed(2)} слова в секунду`);
  }
}
if (CHECK) fs.writeFileSync(path.join(OUT, "check.json"), JSON.stringify(report, null, 2));
