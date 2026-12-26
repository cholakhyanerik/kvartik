// Запреты, которые держит оболочка агента, а не его память (задача 66). Скрипт
// один на двоих — Claude Code и Gemini в Antigravity (с 2026-12-26):
// - Claude Code зовёт его перед каждым вызовом Read, Edit, Write, NotebookEdit,
//   Grep, Glob, Bash и PowerShell (`.claude/settings.json`), у главного агента
//   и у субагентов, и передаёт вызов JSON на stdin (`tool_name`, `tool_input`).
//   Отказ — ответ JSON с `permissionDecision: "deny"`: вызов не исполняется,
//   а причину видит агент. Скрипт, который упал или не запустился, — тоже
//   отказ (`onFailure: "block"` в настройках): сломанный запрет не должен
//   превращаться в разрешение. Формат — по документации Claude Code
//   (code.claude.com/docs/en/hooks, сверено 2026-10-16, Claude Code 2.1.296).
// - Antigravity зовёт `guard.mjs agy` перед каждым инструментом
//   (`.agents/hooks.json`): вызов — в `toolCall` (`name`, `args`), отказ —
//   `{"decision": "deny", "reason": …}` с кодом 0. Упавший hook она пропускает
//   (antigravity.google/docs/hooks, сверено 2026-12-26 на 1.6.4), поэтому свою
//   ошибку скрипт здесь ловит сам и отвечает отказом.
//
// Четыре запрета:
// 1. Ключи. Пути `*.key`, `*.pem` и папки `keys/` и `kvartik-license/` — те
//    же шаблоны, что в `.gitignore`. Закрытый ключ лицензий агент не читает,
//    не создаёт и не передаёт в команды (CLAUDE.md, rules 9 and 12).
//    В `kvartik-license` домашнего каталога автора ключ и лежит, рядом
//    с журналом выданных ключей (задача 26, `SECRET_DIRS`).
// 2. `kvartik-keygen issue` без `--key`. Закрытый ключ программа берёт из
//    `kvartik-license` сама, и пути в команде нет, а подписанный им ключ —
//    настоящая лицензия. Ключи выпускает человек; с `--key` путь в команде
//    есть, и его проверяет первый запрет.
// 3. Текст через PowerShell 5.1. `Set-Content`, `Add-Content`, `Out-File`,
//    `Tee-Object`, `[IO.File]::Write…` и перенаправление `>`/`>>` рядом
//    с текстовым файлом проекта. PowerShell 5.1 читает файл без BOM как CP1252
//    и пишет его обратно с BOM: армянский и кириллица становятся кракозябрами
//    (CLAUDE.md, rule 4). Оболочка Antigravity на Windows — тоже он.
// 4. Правила и skills в `.agents/`. Живут они один раз, в `.claude/`, и оба
//    агента берут их оттуда: файл в `.agents/rules` или `.agents/skills` второй
//    агент не увидел бы (CLAUDE.md, «Two agents, one setup»).
//
// Скрипт идёт на каждый вызов инструмента, поэтому он без зависимостей и не
// зовёт других программ: только разбор строк (rule 3). Проверки —
// `node .claude/hooks/test.mjs`.

import path from "node:path";
import { fileURLToPath } from "node:url";

const AGY = process.argv[2] === "agy";
const HERE = fileURLToPath(new URL("../..", import.meta.url));
const PROJECT = norm((AGY ? null : process.env.CLAUDE_PROJECT_DIR) ?? HERE);

// Папки, всё в которых — ключ, где бы они ни лежали. По имени, а не полным
// путём: `~/kvartik-license`, `$HOME\kvartik-license`, `cd ~; cat
// kvartik-license/…` и `Join-Path $HOME kvartik-license` — одна папка, а
// полный путь поймал бы только первый. Имя редкое, и отказ — даже голому
// слову, в отличие от `keys` (`jq keys`).
const SECRET_DIRS = ["kvartik-license"];

// Исходники крейтов из реестра читать можно и нужно (rule 2), а в них
// лежат тестовые `*.pem` и `*.key` чужих библиотек — это не наш ключ.
const READABLE = /\/\.cargo\/registry\/src\//;

// Текстовые файлы проекта: всё, что лежит в репозитории не двоичным.
const TEXT_EXT = new Set(["rs", "toml", "md", "json", "css", "html", "js", "mjs", "cjs", "ts", "py", "sh",
  "ps1", "yml", "yaml", "txt", "lock", "webmanifest", "svg", "csv", "xml", "ics"]);
const TEXT_NAMES = new Set(["_headers", "_redirects", ".gitignore", ".gitattributes"]);
// Сборка и чужое: файл туда пишет кто угодно, исходников там нет.
const BUILT = new Set(["target", "dist", "node_modules", ".git"]);

const WRITERS = /(^|[\s|;&({])(set-content|add-content|out-file|tee-object|sc|ac|tee)(?=$|[\s|;&)}])|\[(system\.)?io\.file\]::(write|append)all(text|lines|bytes)/i;
// `>`/`>>`, но не `2>&1` и не `> $null`. Ищется в команде без строк
// в кавычках: `"a > b"` — не перенаправление.
const REDIRECT = /(?<![>&])>>?(?![>&])\s*(?!\$null\b)\S/;

function norm(p) {
  let s = String(p).replace(/\\/g, "/");
  const bash = /^\/([a-z])(\/.*)?$/i.exec(s); // Git Bash: /c/dev → c:/dev
  if (bash) s = `${bash[1]}:${bash[2] ?? "/"}`;
  return s.replace(/\/+$/, "").toLowerCase();
}

function secret(p) {
  const s = norm(p);
  if (s.split("/").some((seg) => SECRET_DIRS.includes(seg))) return true;
  const base = s.slice(s.lastIndexOf("/") + 1);
  if (/\.(key|pem)$/.test(base) || /\.\{[^}]*\b(key|pem)\b/.test(base)) return true;
  // Голое слово «keys» (`jq keys`) — не путь: папка — только со слэшем.
  return s.includes("/") && /(^|\/)keys(\/|$)/.test(s);
}

// Папки, где Antigravity искала бы правила и skills сама. Файлы-указатели
// рядом (`.agents/rules.json`, `.agents/skills.json`) — можно.
function apart(p, cwd) {
  const w = String(p).replace(/\\/g, "/");
  const abs = /^([a-z]:)?\//i.test(w) ? w : path.posix.join(norm(cwd || PROJECT), w);
  const s = norm(path.posix.normalize(abs));
  return s.startsWith(`${PROJECT}/`) && /^[._]agents?\/(rules|skills)(\/|$)/.test(s.slice(PROJECT.length + 1));
}

// Слова команды оболочки: кавычки снимаются, разделители — пробелы
// и `| ; & < > ( )` и обратная кавычка, у PowerShell ещё `, { }` (у bash
// это часть шаблона `*.{key,pem}`). Обратная косая черта — буквой: в
// PowerShell и в путях Windows это разделитель папок, а не экранирование.
// Слово из кавычек с пробелами внутри — это текст (сообщение коммита,
// `echo`), и путь в нём ищется только по словам со слэшем — или это весь
// путь целиком, когда он и начинается как путь (`"C:/Мои документы/a.key"`).
function words(cmd, tool) {
  const seps = tool === "PowerShell" ? "|;&<>()`,{}" : "|;&<>()`";
  const out = [];
  let cur = "", quoted = false, spaced = false, q = null;
  const push = () => { if (cur || quoted) out.push({ text: cur, spaced }); cur = ""; quoted = false; spaced = false; };
  for (let i = 0; i < cmd.length; i++) {
    const c = cmd[i];
    if (q) {
      if (c === q) q = null;
      else if (c === "\\" && q === '"' && cmd[i + 1] === '"') cur += cmd[++i];
      else { if (/\s/.test(c)) spaced = true; cur += c; }
    } else if (c === "'" || c === '"') { q = c; quoted = true; }
    else if (/\s/.test(c) || seps.includes(c)) push();
    else cur += c;
  }
  push();
  return out.flatMap((w) => w.spaced
    ? [...(/^([a-z]:[\\/]|~[\\/]|\.{0,2}[\\/])[^\n]*$/i.test(w.text) ? [w.text] : []),
       ...w.text.split(/[\s|;&<>()`$]+/).filter((s) => /[\\/]/.test(s))]
    : [w.text]);
}

function unquoted(cmd) {
  return cmd.replace(/'[^']*'|"(?:[^"\\]|\\.)*"/g, '""');
}

function inProject(word, cwd) {
  if (!word || /^[-$@]|:\/\/|^\d+$/.test(word)) return null;
  const w = word.replace(/\\/g, "/");
  const abs = /^([a-z]:\/|\/[a-z]\/)/i.test(w) ? w : path.posix.join(norm(cwd ?? PROJECT), w);
  const s = norm(abs);
  if (s !== PROJECT && !s.startsWith(PROJECT + "/")) return null;
  const rel = s.slice(PROJECT.length + 1);
  if (rel.split("/").some((seg) => BUILT.has(seg))) return null;
  const base = rel.slice(rel.lastIndexOf("/") + 1);
  const ext = base.includes(".") ? base.slice(base.lastIndexOf(".") + 1) : "";
  return TEXT_NAMES.has(base) || TEXT_EXT.has(ext) ? word : null;
}

// Вызов Antigravity — в виде вызова Claude Code: проверки ниже одни на двоих.
// Имена инструментов и полей — по её документации (hooks, «Supported tools»,
// 2026-12-26). У незнакомого инструмента путём считается каждая строка из поля,
// в имени которого есть «path», «file», «dir», «folder», «uri», «glob» или
// «pattern»: новый инструмент не должен обойти запрет только потому, что нов.
function translated(input) {
  const { name, args = {} } = input.toolCall;
  const cwd = args.Cwd || input.cwd || PROJECT;
  const shell = process.platform === "win32" ? "PowerShell" : "Bash";
  if (name === "run_command") return { tool_name: shell, tool_input: { command: args.CommandLine }, cwd };
  if (name === "manage_task") return { tool_name: shell, tool_input: { command: args.Input }, cwd };
  if (name === "run_workflow") return { tool_name: "Bash", tool_input: { command: `${args.ScriptPath ?? ""}\n${args.Script ?? ""}` }, cwd };
  const own = { read_file: "Read", write_file: "Write", edit_file: "Edit" }[name];
  if (own) return { tool_name: own, tool_input: { file_path: args.Path }, cwd };
  const paths = Object.entries(args).flatMap(([k, v]) => /path|file|dir|folder|uri|glob|pattern/i.test(k) ? [v].flat() : []);
  return { tool_name: name, tool_input: { paths }, cwd };
}

function check(input) {
  const tool = input.tool_name;
  const args = input.tool_input ?? {};
  const shell = tool === "Bash" || tool === "PowerShell";
  const paths = shell ? words(String(args.command ?? ""), tool)
    : [args.file_path, args.notebook_path, args.path, args.pattern && tool === "Glob" ? args.pattern : null, args.glob,
      ...(args.paths ?? [])].filter((p) => typeof p === "string" && p);
  const readOnly = tool === "Read" || tool === "Grep" || tool === "Glob";
  const key = paths.find((p) => secret(p) && !(readOnly && READABLE.test(norm(p))));
  if (key) {
    return `Отказ hook'а .claude/hooks/guard.mjs: «${key}» похоже на путь к ключу (*.key, *.pem, keys/, kvartik-license/). `
      + "Закрытый ключ лицензий агент не читает, не создаёт и не передаёт в команды (CLAUDE.md, rules 9 and 12). "
      + "Если это не ключ, а слово в тексте, сделайте то же другим путём: строку ищите инструментом поиска "
      + "(в Claude Code — Grep: его образец путём не считается), текст пишите инструментом записи файла, а не командой; "
      + "сообщение коммита — файлом: git commit -F <файл вне проекта>. Если нужен именно такой путь — скажите человеку.";
  }
  if (shell && paths.some((w) => /(^|[\\/])kvartik-keygen(\.exe)?$/i.test(w)) && paths.includes("issue")
    && !paths.includes("--key")) {
    return "Отказ hook'а .claude/hooks/guard.mjs: kvartik-keygen issue без --key подписывает ключ закрытым ключом автора "
      + "из папки kvartik-license домашнего каталога — это настоящая лицензия. Ключи выпускает человек в своём терминале "
      + "(CLAUDE.md, rules 9 and 12). Проверить программу — cargo test -p kvartik-keygen или issue --key с ключом проб "
      + "во временной папке задачи.";
  }
  if (tool === "Write" || tool === "Edit" || tool === "NotebookEdit") {
    const lost = paths.find((p) => apart(p, input.cwd));
    if (lost) {
      return `Отказ hook'а .claude/hooks/guard.mjs: «${lost}» — правила и skills живут один раз, в .claude/rules/ `
        + "и .claude/skills/. Оттуда их берут и Claude Code, и Antigravity (.agents/rules.json, .agents/skills.json), "
        + "а файл в .agents/ второй агент не увидит (CLAUDE.md, «Two agents, one setup»). Запишите то же самое в .claude/.";
    }
  }
  if (tool === "PowerShell") {
    const cmd = String(args.command ?? "");
    const bare = unquoted(cmd);
    if (WRITERS.test(bare) || REDIRECT.test(bare)) {
      const file = words(cmd, tool).map((w) => inProject(w, input.cwd)).find(Boolean);
      if (file) {
        return `Отказ hook'а .claude/hooks/guard.mjs: команда PowerShell пишет текст (Set-Content, Add-Content, Out-File, `
          + `Tee-Object, [IO.File]::Write…, > или >>) рядом с файлом проекта «${file}». PowerShell 5.1 читает файл без BOM `
          + "как CP1252 и пишет его обратно с BOM — армянский и кириллица становятся кракозябрами (CLAUDE.md, rule 4). "
          + "Правьте файлы инструментами правки и записи, массовую замену делайте Python с явным encoding=\"utf-8\" по байтам, "
          + "а вывод команды пишите в файл вне проекта (C:\\tmp\\k<номер задачи>\\…) или в target/.";
      }
    }
  }
  return null;
}

let raw = "";
process.stdin.setEncoding("utf8");
for await (const chunk of process.stdin) raw += chunk;
if (AGY) {
  let reason;
  try {
    reason = check(translated(JSON.parse(raw)));
  } catch (error) {
    reason = `Отказ hook'а .claude/hooks/guard.mjs: он не смог проверить вызов (${error.message}), а сломанный запрет — не `
      + "разрешение. Проверка — node .claude/hooks/test.mjs; починить его может человек: git checkout -- .claude/hooks/guard.mjs.";
  }
  process.stdout.write(JSON.stringify(reason ? { decision: "deny", reason } : {}));
} else {
  const reason = check(JSON.parse(raw));
  if (reason) {
    process.stdout.write(JSON.stringify({
      hookSpecificOutput: { hookEventName: "PreToolUse", permissionDecision: "deny", permissionDecisionReason: reason },
    }));
  }
}
