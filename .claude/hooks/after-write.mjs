// После записи файла — две мелочи, о которых агент не должен помнить сам.
// Зовут скрипт Claude Code после Write и Edit (`.claude/settings.json`)
// и Antigravity после write_file и edit_file (`.agents/hooks.json`, слово
// `agy` в команде); вызов приходит JSON на stdin.
//
// 1. Концы строк LF (задача 66). Репозиторий хранит текст в LF, а bash читает
//    `\r` частью команды: скрипт `.sh` с CRLF падает на первой строке. Write
//    создавал файлы с CRLF (замечено 2026-10-13); Claude Code 2.1.296 пишет LF
//    и при создании, и поверх файла с CRLF (проверено 2026-10-16), и это —
//    страховка на случай, если прежнее поведение вернётся. Только после записи
//    файла целиком: перевод после правки сбил бы следующую правку. Пока в файле
//    нет `\r\n`, скрипт не зовёт даже git. Не трогает файлы, которые git хранит
//    байт в байт (`-text` и `binary` в `.gitattributes` — образцы копий
//    и дизайн), файлы с `eol=crlf` и двоичные (с нулевым байтом).
// 2. Три файла правил — один текст (rule 17, с 2026-12-26). Claude Code читает
//    CLAUDE.md, Antigravity — AGENTS.md и GEMINI.md; правка одного тут же
//    ложится в два других, байт в байт. Только в папке этого проекта: рядом
//    должен лежать сам скрипт, — в чужом проекте такие файлы могут быть разными.
//    Правку командой оболочки hook не видит: её ловят `session.mjs` в начале
//    сессии и тест `crates/app/tests/claude_md.rs`, а сводит
//    `node .claude/hooks/after-write.mjs --sync [файл]` — по названному файлу,
//    а без имени — по самому свежему.

import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const RULES = ["CLAUDE.md", "AGENTS.md", "GEMINI.md"];
const HERE = fileURLToPath(new URL("../..", import.meta.url));

/// Переписать два других файла правил по `name`; имена тех, что отличались.
function copyRules(dir, name) {
  const text = fs.readFileSync(path.join(dir, name));
  return RULES.filter((other) => other !== name).filter((other) => {
    const file = path.join(dir, other);
    if (fs.existsSync(file) && fs.readFileSync(file).equals(text)) return false;
    fs.writeFileSync(file, text);
    return true;
  });
}

if (process.argv[2] === "--sync") {
  const times = RULES.filter((n) => fs.existsSync(path.join(HERE, n)))
    .map((n) => [n, fs.statSync(path.join(HERE, n)).mtimeMs]).sort((a, b) => b[1] - a[1]);
  const name = process.argv[3] ?? times[0][0];
  if (!RULES.includes(name)) throw new Error(`файл правил — один из ${RULES.join(", ")}, а не «${name}»`);
  const changed = copyRules(HERE, name);
  console.log(changed.length ? `${changed.join(" и ")} — по ${name}` : `файлы правил уже одинаковы (${name})`);
  process.exit(0);
}

const agy = process.argv[2] === "agy";
let raw = "";
process.stdin.setEncoding("utf8");
for await (const chunk of process.stdin) raw += chunk;
const input = JSON.parse(raw);
const file = agy ? input.toolCall?.args?.Path : input.tool_input?.file_path ?? input.tool_response?.filePath;
const whole = agy ? input.toolCall?.name === "write_file" : input.tool_name === "Write";
const said = [];

const bytes = file && fs.existsSync(file) ? fs.readFileSync(file) : null;
if (whole && bytes && bytes.indexOf(0) < 0 && bytes.indexOf("\r\n") >= 0) {
  const attrs = spawnSync("git", ["check-attr", "text", "eol", "--", path.basename(file)], {
    cwd: path.dirname(file), encoding: "utf8",
  });
  // Вне репозитория git отвечает ошибкой: правил `.gitattributes` там нет.
  const kept = attrs.status === 0 && /: text: unset$|: eol: crlf$/m.test(attrs.stdout);
  if (!kept) {
    fs.writeFileSync(file, Buffer.from(bytes.toString("latin1").replace(/\r\n/g, "\n"), "latin1"));
    said.push(`hook .claude/hooks/after-write.mjs перевёл концы строк ${file} из CRLF в LF. `
      + "Перед правкой этого файла инструментом Edit прочитайте его заново.");
  }
}

if (bytes && RULES.includes(path.basename(file)) && fs.existsSync(path.join(path.dirname(file), ".claude/hooks/after-write.mjs"))) {
  const changed = copyRules(path.dirname(file), path.basename(file));
  if (changed.length) said.push(`hook .claude/hooks/after-write.mjs записал тот же текст в ${changed.join(" и ")}: это один файл правил.`);
}

if (agy) process.stdout.write("{}");
else if (said.length) {
  process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName: "PostToolUse", additionalContext: said.join("\n") } }));
}
