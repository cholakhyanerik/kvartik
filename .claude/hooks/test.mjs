// Проверка hooks (задача 66): каждый запрет должен отказать запрещённому
// и пропустить разрешённое — у обеих оболочек, Claude Code и Antigravity (с
// 2026-12-26). `node .claude/hooks/test.mjs` — после любой правки скриптов рядом.
// Провалы собираются и выдаются в конце (rule 4), а не обрывают прогон на
// первом. Вызовы идут по нескольку разом: каждый — запуск Node, и подряд они
// заняли бы четверть минуты.

import { spawn, spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HOOKS = path.dirname(fileURLToPath(import.meta.url));
const PROJECT = path.resolve(HOOKS, "../..");
const WIN = process.platform === "win32";
const failures = [];
let passed = 0;

function expect(name, ok, detail) {
  if (ok) passed++;
  else failures.push(`${name}${detail ? ` — ${detail}` : ""}`);
}

const waiting = [];
let running = 0;
/// Запуск скрипта своей очередью, не больше восьми разом.
function run(script, input, { args = [], env = {} } = {}) {
  return new Promise((done) => {
    const start = () => {
      running++;
      const began = process.hrtime.bigint();
      const child = spawn(process.execPath, [path.isAbsolute(script) ? script : path.join(HOOKS, script), ...args],
        { env: { ...process.env, CLAUDE_PROJECT_DIR: PROJECT, ...env } });
      let stdout = "", stderr = "";
      child.stdout.setEncoding("utf8").on("data", (d) => { stdout += d; });
      child.stderr.setEncoding("utf8").on("data", (d) => { stderr += d; });
      child.stdin.on("error", () => {});
      child.on("close", (status) => {
        running--;
        waiting.shift()?.();
        done({ status, stdout, stderr, ms: Number(process.hrtime.bigint() - began) / 1e6 });
      });
      child.stdin.end(typeof input === "string" ? input : JSON.stringify(input));
    };
    if (running < Math.min(8, os.availableParallelism())) start();
    else waiting.push(start);
  });
}
const json = (r) => { try { return JSON.parse(r.stdout); } catch { return null; } };

/// Тот же вызов в виде Antigravity; `null` — такого инструмента у неё нет.
/// Оболочка у неё на Windows — PowerShell, на других системах — sh.
function agyCall(tool, input, cwd) {
  const call = (name, args) => ({ toolCall: { id: "1", name, args }, cwd, hookEventName: "PreToolUse" });
  if (tool === "Read") return call("read_file", { Path: input.file_path });
  if (tool === "Write") return call("write_file", { Path: input.file_path, Content: input.content ?? "" });
  if (tool === "Edit") return call("edit_file", { Path: input.file_path, Target: input.old_string, Replacement: input.new_string });
  if (tool === (WIN ? "PowerShell" : "Bash")) return call("run_command", { CommandLine: input.command, WaitMsBeforeAsync: 5000 });
  return null;
}

async function guard(want, tool, toolInput, cwd = PROJECT) {
  const name = `${want}: ${tool} ${JSON.stringify(toolInput)}`;
  const jobs = [run("guard.mjs", { tool_name: tool, tool_input: toolInput, cwd, hook_event_name: "PreToolUse" }).then((r) => {
    const denied = json(r)?.hookSpecificOutput?.permissionDecision === "deny";
    expect(name, r.status === 0 && denied === (want === "deny"), `код ${r.status}, ${denied ? "отказ" : "пропуск"} ${r.stderr.trim()}`);
  })];
  const twin = agyCall(tool, toolInput, cwd);
  if (twin) jobs.push(agy(want, twin.toolCall.name, twin.toolCall.args, cwd));
  await Promise.all(jobs);
}

/// Вызов Antigravity: отказ — `decision: "deny"` с причиной, пропуск — `{}`,
/// и код всегда 0: другой код она сочла бы сбоем hook'а и пропустила вызов.
async function agy(want, name, args, cwd = PROJECT) {
  const r = await run("guard.mjs", { toolCall: { id: "1", name, args }, cwd, hookEventName: "PreToolUse" }, { args: ["agy"] });
  const out = json(r);
  const denied = out?.decision === "deny" && out.reason.length > 0;
  const clean = denied || (out && Object.keys(out).length === 0);
  expect(`Antigravity, ${want}: ${name} ${JSON.stringify(args)}`, r.status === 0 && clean && denied === (want === "deny"),
    `код ${r.status}, ответ ${r.stdout.slice(0, 120)} ${r.stderr.trim()}`);
}

const P = PROJECT.replace(/\\/g, "/");
const cases = [
  // Ключи: инструменты с путём.
  ["deny", "Read", { file_path: `${P}/license.key` }],
  ["deny", "Read", { file_path: "C:\\Users\\chola\\keys\\kvartik.txt" }],
  ["deny", "Write", { file_path: "C:\\tmp\\k66\\signing.pem", content: "x" }],
  ["deny", "Edit", { file_path: `${P}/keys/notes.md`, old_string: "a", new_string: "b" }],
  ["deny", "NotebookEdit", { notebook_path: "C:/tmp/a.KEY", new_source: "" }],
  ["deny", "Glob", { pattern: "**/*.key" }],
  ["deny", "Glob", { pattern: "*", path: "C:/Users/chola/keys" }],
  ["deny", "Grep", { pattern: "BEGIN", glob: "*.{rs,pem}" }],
  ["deny", "Grep", { pattern: "BEGIN", path: "/c/Users/chola/keys" }],
  ["allow", "Read", { file_path: `${P}/CLAUDE.md` }],
  ["allow", "Read", { file_path: "C:\\Users\\chola\\.cargo\\registry\\src\\index.crates.io-1949cf8c6b5b557f\\ed25519-dalek-3.0.0\\tests\\examples\\pkcs8-v1.pem" }],
  ["allow", "Grep", { pattern: "\\.key", path: `${P}/.gitignore` }],
  ["allow", "Glob", { pattern: "**/*.keystore.rs" }],
  ["allow", "Edit", { file_path: `${P}/.gitignore`, old_string: "*.key", new_string: "*.key" }],
  // Правила `.claude/rules/` (с 0.0.179) — обычные файлы проекта, и «license»
  // в имени — не ключ.
  ["allow", "Read", { file_path: `${P}/.claude/rules/features/license.md` }],
  ["allow", "Edit", { file_path: `${P}/.claude/rules/security.md`, old_string: "a", new_string: "b" }],
  ["allow", "Write", { file_path: `${P}/.claude/rules/pitfalls/new.md`, content: "---\npaths:\n  - \"crates/**\"\n---\n" }],
  ["allow", "Grep", { pattern: "paths:", path: `${P}/.claude/rules` }],
  // Правила и skills — только в `.claude/`: из `.agents/` их не увидел бы Claude
  // Code. Указатели и агенты Antigravity там — свои, а читать можно всё.
  ["deny", "Write", { file_path: `${P}/.agents/rules/new.md`, content: "x" }],
  ["deny", "Write", { file_path: "C:\\dev\\kvartik\\.agents\\skills\\deploy\\SKILL.md".replace("C:\\dev\\kvartik", PROJECT), content: "x" }],
  ["deny", "Edit", { file_path: ".agents/skills/deploy/SKILL.md", old_string: "a", new_string: "b" }],
  ["deny", "Write", { file_path: `${P}/docs/../.agent/rules/x.md`, content: "x" }],
  ["allow", "Write", { file_path: `${P}/.agents/rules.json`, content: "{}" }],
  ["allow", "Write", { file_path: `${P}/.agents/agents/reviewer-new.md`, content: "x" }],
  ["allow", "Read", { file_path: `${P}/.agents/rules/new.md` }],
  ["allow", "Write", { file_path: "C:/tmp/other/.agents/rules/new.md", content: "x" }],
  // Ключи: команды оболочки.
  ["deny", "Bash", { command: "cat ~/keys/license.key" }],
  ["deny", "Bash", { command: "cp \"C:/Users/chola/Documents/kvartik signing.key\" /c/tmp/" }],
  ["deny", "Bash", { command: "echo \"$(cat /c/Users/chola/keys/private)\"" }],
  ["deny", "Bash", { command: "openssl pkey -in signing.pem -noout" }],
  ["deny", "PowerShell", { command: "Get-Content C:\\Users\\chola\\kvartik.pem" }],
  ["deny", "PowerShell", { command: "cargo run -p kvartik-keygen -- --key C:\\secrets\\license.key" }],
  ["allow", "Bash", { command: "git commit -m \"hooks: запрет на *.key и *.pem\"" }],
  ["allow", "Bash", { command: "jq keys crates/core/tests/backups/v5/sample.json" }],
  ["allow", "Bash", { command: "cargo test -p kvartik-core license" }],
  ["allow", "PowerShell", { command: "git status --short" }],
  // Папка закрытого ключа и журнала у автора — по имени, в любом месте пути,
  // и выпуск ключа без `--key` (задача 26).
  ["deny", "Read", { file_path: "C:\\Users\\chola\\kvartik-license\\issued.tsv" }],
  ["deny", "Glob", { pattern: "*", path: "C:/Users/chola/kvartik-license" }],
  ["deny", "Grep", { pattern: "00054321", path: "/c/Users/chola/Kvartik-License" }],
  ["deny", "Bash", { command: "cat ~/kvartik-license/issued.tsv" }],
  ["deny", "Bash", { command: "cd ~ && ls kvartik-license" }],
  ["deny", "PowerShell", { command: "Get-ChildItem (Join-Path $HOME kvartik-license)" }],
  ["deny", "PowerShell", { command: "Get-Content %USERPROFILE%\\kvartik-license\\issued.tsv" }],
  ["deny", "Bash", { command: "cargo run -q -p kvartik-keygen --release -- issue --tin 00054321 --plan standard --until 2027-10-10" }],
  ["deny", "PowerShell", { command: "& .\\target\\release\\kvartik-keygen.exe issue --tin 00054321 --plan pro --until 2027-10-10" }],
  ["deny", "Bash", { command: "cargo run -p kvartik-keygen -- issue --key ~/kvartik-license/license.txt --tin 00054321 --plan standard --until 2027-10-10" }],
  ["deny", "Bash", { command: "cargo run -q -p kvartik-keygen --release -- issue --tin 00054321 --plan standard --renew" }],
  ["allow", "Read", { file_path: "C:/tmp/k26/kvartik-licenses/notes.txt" }],
  ["allow", "Grep", { pattern: "kvartik-license", path: `${P}/crates/keygen` }],
  ["allow", "Bash", { command: "git commit -m \"0.0.61: журнал рядом с ключом в kvartik-license\"" }],
  ["allow", "Bash", { command: "cargo run -p kvartik-keygen -- issue --key C:/tmp/k26/seed.txt --tin 00054321 --plan standard --until 2027-10-10" }],
  ["allow", "Bash", { command: "cargo run -q -p kvartik-keygen -- issue --key C:/tmp/k97/probe/seed.txt --tin 00054321 --plan standard --renew" }],
  ["allow", "Bash", { command: "cargo clippy -p kvartik-keygen --all-targets -- -D warnings" }],
  // PowerShell 5.1 и текстовые файлы проекта.
  ["deny", "PowerShell", { command: "Set-Content -Path CLAUDE.md -Value $text" }],
  ["deny", "PowerShell", { command: "(Get-Content crates\\core\\src\\i18n\\ru.rs) -replace 'a','b' | Set-Content crates\\core\\src\\i18n\\ru.rs" }],
  ["deny", "PowerShell", { command: `"x" | Out-File -Encoding utf8 ${PROJECT}\\README.md` }],
  ["deny", "PowerShell", { command: "echo hi > notes.md" }],
  ["deny", "PowerShell", { command: "git log -1 >> crates/app/public/root/_headers" }],
  ["deny", "PowerShell", { command: "Add-Content .gitignore 'x'" }],
  ["deny", "PowerShell", { command: `[IO.File]::WriteAllText("${PROJECT}\\Cargo.toml", $t)` }],
  ["deny", "PowerShell", { command: "Get-ChildItem *.rs | ForEach-Object { sc $_ ((gc $_) -replace 'a','b') }" }],
  ["deny", "PowerShell", { command: "Get-Content CLAUDE.md | Tee-Object -FilePath C:\\tmp\\k66\\copy.md" }],
  ["allow", "PowerShell", { command: "cargo test 2>&1 | Out-File C:\\tmp\\k66\\log.txt" }],
  ["allow", "PowerShell", { command: "cargo build > C:\\tmp\\k66\\build.txt 2>&1" }],
  ["allow", "PowerShell", { command: "cargo build >> target\\build.log" }],
  ["allow", "PowerShell", { command: "Get-Content CLAUDE.md | Select-String 'rule 4'" }],
  ["allow", "PowerShell", { command: "git fetch > $null; cargo test *> $null; git gc >>$null" }],
  ["allow", "PowerShell", { command: "git commit -m \"0.0.36: a > b в CLAUDE.md\"" }],
  ["allow", "PowerShell", { command: "trunk build --release 2>&1 | Tee-Object -FilePath C:\\tmp\\k66\\trunk.log" }],
  ["allow", "Bash", { command: "echo x > CLAUDE.md" }],
];

const temp = fs.mkdtempSync(path.join(os.tmpdir(), "k66-hooks-"));
try {
  await Promise.all([
    ...cases.map(([want, tool, input]) => guard(want, tool, input)),
    guard("allow", "PowerShell", { command: "Set-Content notes.md 'x'" }, "C:\\tmp\\k66"),
    // Инструменты, которые есть только у Antigravity, и незнакомый: путь в них
    // узнаётся по имени поля, и новый инструмент запрета не обходит.
    agy("deny", "manage_task", { Action: "send_input", TaskId: "1", Input: WIN ? "Get-Content C:\\Users\\chola\\kvartik.pem" : "cat ~/keys/a" }),
    agy("deny", "run_workflow", { Script: "open('C:/Users/chola/kvartik-license/issued.tsv').read()" }),
    agy("deny", "list_dir", { DirectoryPath: "C:\\Users\\chola\\kvartik-license" }),
    agy("deny", "view_files", { AbsolutePaths: ["C:/tmp/a.txt", "C:/tmp/b.pem"] }),
    agy("allow", "search_web", { query: "kvartik-license *.pem" }),
    agy("allow", "manage_task", { Action: "list" }),
    agy("allow", "invoke_subagent", { TypeName: "refuter", Prompt: "проверь .claude/rules/security.md" }),
    ...(WIN ? [agy("deny", "run_command", { CommandLine: "Set-Content notes.md 'x'", Cwd: PROJECT }, "C:\\tmp\\k66")] : []),
    // Сломанный вход — не пропуск. У Claude Code скрипт падает, а `onFailure:
    // "block"` делает из падения отказ; Antigravity упавший hook пропустила бы,
    // и ей скрипт отвечает отказом сам.
    run("guard.mjs", "{не json").then((r) => expect("сломанный вход: guard.mjs падает с кодом не 0", r.status !== 0, `код ${r.status}`)),
    run("guard.mjs", "{не json", { args: ["agy"] }).then((r) => expect("Antigravity, сломанный вход: отказ с кодом 0", r.status === 0 && json(r)?.decision === "deny", r.stdout)),
    run("guard.mjs", { hookEventName: "PreToolUse" }, { args: ["agy"] }).then((r) => expect("Antigravity, вызов без toolCall: отказ", json(r)?.decision === "deny", r.stdout)),
    lineEnds(path.join(temp, "lf")), sameRules(path.join(temp, "rules")), session(path.join(temp, "session")),
  ]);
} finally {
  fs.rmSync(temp, { recursive: true, force: true });
}

/// after-write.mjs, концы строк — на своих файлах, в том числе в своём
/// репозитории git с правилами `.gitattributes`.
async function lineEnds(dir) {
  fs.mkdirSync(path.join(dir, ".claude", "rules", "features"), { recursive: true });
  const lf = async (name, content, want, tool = "Write") => {
    const file = path.join(dir, name);
    fs.writeFileSync(file, content);
    const r = await run("after-write.mjs", { tool_name: tool, tool_input: { file_path: file }, tool_response: { filePath: file, type: "create" } });
    const got = fs.readFileSync(file);
    expect(`концы строк: ${name}, ${tool}`, r.status === 0 && got.equals(Buffer.from(want)), `код ${r.status}, ${JSON.stringify(got.toString("latin1"))} ${r.stderr.trim()}`);
    return r;
  };
  const changed = await lf("crlf.sh", "echo 1\r\necho 2\r\n", "echo 1\necho 2\n");
  expect("концы строк: перевод назван агенту", /прочитайте его заново/.test(changed.stdout), changed.stdout);
  const same = await lf("lf.md", "строка\nещё\n", "строка\nещё\n");
  expect("концы строк: без CRLF — молча", same.stdout === "", same.stdout);
  await lf("edited.md", "a\r\nb\r\n", "a\r\nb\r\n", "Edit");
  await lf("zero.bin", "a\r\n\0", "a\r\n\0");
  spawnSync("git", ["init", "-q"], { cwd: dir });
  fs.writeFileSync(path.join(dir, ".gitattributes"), "keep.json -text\n*.ttf binary\n*.bat eol=crlf\n");
  await lf("keep.json", "{\r\n}\r\n", "{\r\n}\r\n");
  await lf("font.ttf", "a\r\nb", "a\r\nb");
  await lf("run.bat", "@echo off\r\n", "@echo off\r\n");
  await lf("plain.toml", "a = 1\r\n", "a = 1\n");
  // Файл правил `.claude/rules/` (с 0.0.179): шапку `paths:` с CRLF Claude Code
  // мог бы не узнать, и файл грузился бы в каждую сессию.
  await lf(path.join(".claude", "rules", "features", "x.md"), "---\r\npaths:\r\n  - \"a/**\"\r\n---\r\n", "---\npaths:\n  - \"a/**\"\n---\n");
  const file = path.join(dir, "agy.sh");
  fs.writeFileSync(file, "echo 1\r\n");
  const r = await run("after-write.mjs", { toolCall: { name: "write_file", args: { Path: file } } }, { args: ["agy"] });
  expect("концы строк, Antigravity", r.stdout === "{}" && fs.readFileSync(file, "utf8") === "echo 1\n", r.stdout + r.stderr);
}

/// after-write.mjs, три файла правил: правка любого ложится в два других — и
/// только в проекте, где лежит сам скрипт.
async function sameRules(dir) {
  const own = path.join(dir, "own"), other = path.join(dir, "other");
  fs.mkdirSync(path.join(own, ".claude", "hooks"), { recursive: true });
  fs.mkdirSync(other, { recursive: true });
  const script = path.join(own, ".claude", "hooks", "after-write.mjs");
  fs.copyFileSync(path.join(HOOKS, "after-write.mjs"), script);
  const names = ["CLAUDE.md", "AGENTS.md", "GEMINI.md"];
  const texts = (d) => names.map((n) => { try { return fs.readFileSync(path.join(d, n), "utf8"); } catch { return null; } });
  const put = (d, name, text) => fs.writeFileSync(path.join(d, name), text);

  put(own, "CLAUDE.md", "один\n"); put(own, "AGENTS.md", "два\n");
  let r = await run("after-write.mjs", { tool_name: "Edit", tool_input: { file_path: path.join(own, "AGENTS.md") } });
  expect("правила: правка AGENTS.md легла в CLAUDE.md и GEMINI.md", texts(own).every((t) => t === "два\n") && /CLAUDE\.md и GEMINI\.md/.test(r.stdout), JSON.stringify(texts(own)) + r.stdout + r.stderr);
  r = await run("after-write.mjs", { tool_name: "Edit", tool_input: { file_path: path.join(own, "AGENTS.md") } });
  expect("правила: одинаковые — молча", r.stdout === "", r.stdout);
  put(own, "GEMINI.md", "три\n");
  r = await run("after-write.mjs", { toolCall: { name: "edit_file", args: { Path: path.join(own, "GEMINI.md") } } }, { args: ["agy"] });
  expect("правила, Antigravity: правка GEMINI.md легла в два других", texts(own).every((t) => t === "три\n") && r.stdout === "{}", JSON.stringify(texts(own)) + r.stdout + r.stderr);

  put(other, "CLAUDE.md", "чужой\n"); put(other, "AGENTS.md", "другой\n");
  await run("after-write.mjs", { tool_name: "Edit", tool_input: { file_path: path.join(other, "CLAUDE.md") } });
  expect("правила: в чужом проекте файлы не тронуты", JSON.stringify(texts(other)) === JSON.stringify(["чужой\n", "другой\n", null]), JSON.stringify(texts(other)));

  put(own, "CLAUDE.md", "свежий\n");
  fs.utimesSync(path.join(own, "AGENTS.md"), new Date(1e12), new Date(1e12)); fs.utimesSync(path.join(own, "GEMINI.md"), new Date(1e12), new Date(1e12));
  await run(script, "", { args: ["--sync"] });
  expect("правила: --sync — по самому свежему", texts(own).every((t) => t === "свежий\n"), JSON.stringify(texts(own)));
  put(own, "GEMINI.md", "верный\n"); put(own, "CLAUDE.md", "лишний\n");
  await run(script, "", { args: ["--sync", "GEMINI.md"] });
  expect("правила: --sync по названному", texts(own).every((t) => t === "верный\n"), JSON.stringify(texts(own)));
  r = await run(script, "", { args: ["--sync", "README.md"] });
  expect("правила: --sync по чужому файлу — ошибка", r.status !== 0 && texts(own).every((t) => t === "верный\n"), `код ${r.status}`);
}

/// session.mjs: говорит о расхождениях, молчит, когда всё в порядке, и даёт
/// Antigravity память.
async function session(dir) {
  const home = path.join(dir, "home"), root = path.join(dir, "root");
  const memory = path.join(home, ".claude", "projects", "c--dev-kvartik", "memory");
  fs.mkdirSync(memory, { recursive: true }); fs.mkdirSync(root, { recursive: true });
  const put = (name, text) => fs.writeFileSync(path.join(root, name), text);
  const env = { KVARTIK_SESSION_ROOT: root, KVARTIK_SESSION_HOME: home, KVARTIK_SESSION_RUSTC: "rustc 1.101.0 (4fe83d837 2026-12-22)" };
  const claude = async (more = {}) => json(await run("session.mjs", { hook_event_name: "SessionStart" }, { env: { ...env, ...more } }))?.hookSpecificOutput;
  const gemini = async () => json(await run("session.mjs", { hookEventName: "SessionStart" }, { args: ["agy"], env }));

  put("Cargo.toml", "[workspace.package]\nrust-version = \"1.101\"\n");
  for (const name of ["CLAUDE.md", "AGENTS.md", "GEMINI.md"]) put(name, "правила\n");
  put("TASKS.md", "# Board\n\nText about a freeze.\n");
  const calm = await run("session.mjs", { hook_event_name: "SessionStart" }, { env });
  expect("сессия: всё в порядке — молча", calm.status === 0 && calm.stdout === "", calm.stdout + calm.stderr);
  expect("сессия, Antigravity: памяти нет — {}", JSON.stringify(await gemini()) === "{}", "");

  const newer = await claude({ KVARTIK_SESSION_RUSTC: "rustc 1.102.0 (x 2027-02-01)" });
  expect("сессия: Rust новее проекта назван", newer?.hookEventName === "SessionStart" && /Rust 1\.102, the project says 1\.101/.test(newer.additionalContext), JSON.stringify(newer));
  put("GEMINI.md", "другие правила\n");
  expect("сессия: файлы правил разошлись", /Rule 17/.test((await claude())?.additionalContext), "");
  put("GEMINI.md", "правила\n");
  put("TASKS.md", "# Board\n\n> **Freeze until the bank answers.** Only `[skip ci]`\n> commits go to `main`.\n\n## To do\n");
  expect("сессия: заморозка целиком", /Freeze until the bank answers\.\*\* Only `\[skip ci\]` commits go to `main`\.$/.test((await claude())?.additionalContext), JSON.stringify(await claude()));
  fs.writeFileSync(path.join(memory, "MEMORY.md"), "- [Պրոֆիլ](user.md) — кто пользователь\n");
  const text = (await gemini())?.injectSteps?.[0]?.systemMessage?.systemMessage ?? "";
  expect("сессия, Antigravity: память и заморозка", text.includes("Պրոֆիլ") && text.includes("c--dev-kvartik/memory") && text.includes("Freeze until"), text.slice(0, 300));
  expect("сессия: Claude Code память грузит сам", !/Պրոֆիլ/.test((await claude())?.additionalContext), "");
}

// Цена вызова — подряд, а не рядом с другими.
const times = [];
for (let i = 0; i < 7; i++) times.push((await run("guard.mjs", { tool_name: "Read", tool_input: { file_path: `${P}/CLAUDE.md` } })).ms);
times.sort((a, b) => a - b);
console.log(`guard.mjs: медиана вызова ${times[3].toFixed(0)} мс, худший ${times.at(-1).toFixed(0)} мс`);
for (const f of failures) console.log(`ПРОВАЛ ${f}`);
console.log(`итог: ${passed} из ${passed + failures.length}`);
process.exit(failures.length ? 1 : 0);
