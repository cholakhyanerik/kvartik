// Начало сессии — что агент должен знать до первого шага (с 2026-12-26). Зовут
// скрипт Claude Code (`.claude/settings.json`, SessionStart) и Antigravity
// (`.agents/hooks.json`, слово `agy` в команде). Говорит только о том, что не
// так, и обоим — о заморозке выпусков:
// - Rust в системе не тот, что в проекте (rule 1);
// - файлы правил CLAUDE.md, AGENTS.md и GEMINI.md разошлись (rule 17);
// - наверху TASKS.md стоит заморозка — строка «> **Freeze**…» (rule 8): забытая,
//   она стоила бы выкладки всем пользователям.
//
// И память — одна на двоих. Claude Code грузит её сам, а Antigravity своей
// памяти между разговорами не держит (её документация, /learn, 2026-12-26):
// ей указатель `MEMORY.md` кладёт этот скрипт. Лежит память вне репозитория,
// в папке Claude Code: в ней личное, а репозиторий публичный.
//
// Зависимости проверяет skill `start-task`, а не этот скрипт: `cargo outdated`
// ходит в сеть полминуты, и столько ждала бы каждая сессия (rule 3).

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const agy = process.argv[2] === "agy";
// Корень и домашняя папка — параметрами только у проверок (`test.mjs`).
const ROOT = process.env.KVARTIK_SESSION_ROOT ?? fileURLToPath(new URL("../..", import.meta.url));
const HOME = process.env.KVARTIK_SESSION_HOME ?? os.homedir();
const read = (name) => { try { return fs.readFileSync(path.join(ROOT, name), "utf8"); } catch { return null; } };
const said = [];

const want = /^rust-version\s*=\s*"(\d+\.\d+)/m.exec(read("Cargo.toml") ?? "")?.[1];
const have = /^rustc (\d+\.\d+)/.exec(process.env.KVARTIK_SESSION_RUSTC
  ?? spawnSync("rustc", ["--version"], { encoding: "utf8", timeout: 5000 }).stdout ?? "")?.[1];
if (want && have && want !== have) {
  said.push(`Rule 1: the system has Rust ${have}, the project says ${want} (rust-version in Cargo.toml). `
    + "Raise it with the next version and adapt the code (skill update-deps).");
}

const rules = ["CLAUDE.md", "AGENTS.md", "GEMINI.md"].map((name) => [name, read(name)]);
if (rules.some(([, text]) => text !== rules[0][1])) {
  said.push("Rule 17: CLAUDE.md, AGENTS.md and GEMINI.md differ, but they are one text. Look at `git diff` of the three, "
    + "then `node .claude/hooks/after-write.mjs --sync <the right one>`.");
}

const freeze = /^> \*\*Freeze\b[^\n]*(?:\n>[^\n]*)*/m.exec(read("TASKS.md") ?? "")?.[0];
if (freeze) said.push(`Rule 8, from TASKS.md: ${freeze.replace(/^> ?/gm, "").replace(/\s*\n\s*/g, " ")}`);

if (agy) {
  // Папку памяти Claude Code называет по пути проекта: всё, кроме букв и цифр,
  // — дефисом. У рабочей копии (git worktree) путь другой, память — та же.
  const dirs = [ROOT.replace(/[\\/]+$/, "").replace(/[^A-Za-z0-9]/g, "-"), "c--dev-kvartik"]
    .map((name) => path.join(HOME, ".claude/projects", name, "memory"));
  const dir = dirs.find((d) => fs.existsSync(path.join(d, "MEMORY.md")));
  if (dir) {
    said.push(`The memory shared with Claude Code is ${dir.replaceAll("\\", "/")}. Its index, MEMORY.md, is below; open the notes that `
      + "fit the task. A new fact is a file there (one fact, header name, description, metadata: type) and a line in MEMORY.md; "
      + "nothing of it goes into the repository. Notes are background, true when they were written: check a file or a flag "
      + `they name before relying on it.\n\n${fs.readFileSync(path.join(dir, "MEMORY.md"), "utf8").trim()}`);
  }
}

const text = said.join("\n\n");
if (agy) process.stdout.write(JSON.stringify(text ? { injectSteps: [{ systemMessage: { systemMessage: text } }] } : {}));
else if (text) process.stdout.write(JSON.stringify({ hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: text } }));
