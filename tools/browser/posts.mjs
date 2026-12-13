// Слова роликов из docs/channels/posts.md (разделы 13 и 14): сцены, текст
// поверх и озвучка — один источник для озвучки (`voice.mjs`) и сведения
// (`reel-cut.mjs`). Поправили слова в posts.md — оба берут новые.

import fs from "node:fs";
import path from "node:path";

import { REPO } from "./serve.mjs";

/// Голоса озвучки по языкам (`voice.mjs`, решение человека 2026-12-12):
/// короткое имя — в именах файлов голоса и готовых роликов — и голос Azure.
export const VOICES = {
  ru: [["svetlana", "ru-RU-SvetlanaNeural"], ["dmitry", "ru-RU-DmitryNeural"]],
  hy: [["anahit", "hy-AM-AnahitNeural"], ["hayk", "hy-AM-HaykNeural"]],
};

/// Раздел `posts.md` с номером `n`: текст до следующего `## `.
function section(md, n) {
  const start = md.indexOf(`\n## ${n}. `);
  if (start < 0) throw new Error(`в posts.md нет раздела ${n}`);
  const end = md.indexOf("\n## ", start + 1);
  return md.slice(start, end < 0 ? undefined : end);
}

/// Сцены раздела: ориентир секунд и текст поверх на русском и армянском из
/// таблицы; слова озвучки — из списков «Озвучка по-…», а `cut` — фраза,
/// помеченная «можно убрать» (её режут, когда голос длиннее ролика).
function scenes(sec) {
  const rows = sec.split(/\r?\n/).filter((l) => /^\| \d+–\d+ \|/.test(l)).map((l) => {
    const cells = l.replace(/^\|\s*/, "").replace(/\s*\|\s*$/, "").split(" | ").map((c) => c.trim());
    const [from, to] = cells[0].split("–").map(Number);
    return { from, to, overlay: { ru: cells[2], hy: cells[3] }, voice: {}, cut: {} };
  });
  if (rows.length !== 5) throw new Error(`в таблице раздела ${rows.length} сцен, а не 5`);
  for (const [lang, title] of [["ru", "Озвучка по-русски"], ["hy", "Озвучка по-армянски"]]) {
    const at = sec.indexOf(title);
    if (at < 0) throw new Error(`нет «${title}»`);
    // Заголовок и его список — до первого абзаца, который не пункт списка.
    const block = sec.slice(at).split(/\r?\n\r?\n(?=[^\s-])/)[0].replace(/\s+/g, " ");
    const items = block.split(/ - (?=[\d–]+ с — «)/).slice(1);
    if (items.length !== 5) throw new Error(`«${title}»: фраз ${items.length}, а не 5`);
    items.forEach((item, i) => {
      rows[i].voice[lang] = item.match(/^[\d–]+ с — «([^»]+)»/)[1];
      const cut = item.match(/\(можно убрать: «([^»]+)»/)?.[1];
      if (cut) {
        if (!rows[i].voice[lang].includes(cut)) throw new Error(`«${title}», сцена ${i + 1}: «${cut}» не из её слов`);
        rows[i].cut[lang] = cut;
      }
    });
  }
  return rows;
}

/// Сцены роликов: `ip` — раздел 13, `office` — раздел 14.
export function reels() {
  const md = fs.readFileSync(path.join(REPO, "docs/channels/posts.md"), "utf8");
  return { ip: scenes(section(md, 13)), office: scenes(section(md, 14)) };
}

/// Слова сцены `row` на языке `lang`: целиком или без фразы «можно убрать».
export function said(row, lang, short = false) {
  const text = row.voice[lang];
  const cut = row.cut[lang];
  if (!short || !cut) return text;
  // Фраза уходит с её точкой (русской или армянской «։»), а в конце
  // предложения — и с тем, что её отделяло («:», «—», армянское «՝»):
  // точка тогда — у оставшегося.
  const at = text.indexOf(cut);
  const tail = text.slice(at + cut.length);
  const stop = /^[.։?!]/u.exec(tail)?.[0] ?? "";
  const rest = tail.slice(stop.length).trim();
  let before = text.slice(0, at);
  if (rest === "" || /^\p{Lu}/u.test(rest)) {
    const kept = before.replace(/[\s:,—՝]+$/u, "");
    before = /[.։?!]$/u.test(kept) ? kept : kept + stop;
  }
  return `${before} ${rest}`.replace(/\s{2,}/g, " ").trim();
}

/// Последняя строка таблицы: «Крупно: «…». Мелко: «…»».
export function finale(cell) {
  const big = cell.match(/Крупно: «([^»]+)»/)?.[1];
  const small = cell.match(/Мелко: «([^»]+)»/)?.[1];
  if (!big || !small) throw new Error(`последняя сцена без «Крупно» и «Мелко»: ${cell}`);
  return { big, small: small.split(" · ") };
}
