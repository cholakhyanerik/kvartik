//! Правила агентов (с 0.0.179; для двоих — с 2026-12-26): CLAUDE.md, AGENTS.md
//! и GEMINI.md, `.claude/`, `.agents/` и доска TASKS.md не разрастаются и не
//! расходятся.
//!
//! Файлы в корне оболочка грузит целиком в каждую сессию, а подробности лежат
//! в `.claude/rules/**/*.md` и грузятся, только когда нужны: Claude Code — по
//! `paths:` файла, который открыли (code.claude.com/docs/en/memory,
//! «Path-specific rules»), Antigravity — показывает `description`, а файл агент
//! открывает сам (antigravity.google/docs/rules, `model_decision`; оба сверены
//! 2026-12-26, вживую — Claude Code 2.1.356 и Antigravity 1.6.4). Ломается всё это
//! молча, без ошибки у обеих:
//! - файл без `paths:` или с BOM перед `---` Claude Code грузит в каждую сессию,
//!   файл без `trigger` Antigravity выбрасывает, а `trigger: glob` в 1.6.4 не
//!   срабатывает никогда;
//! - хвост файла длиннее предела не доходит до агента: 40 000 знаков у Claude
//!   Code в сессии на 200K, 24 000 байт у файла Antigravity в корне, 45 КиБ
//!   и 800 строк у одного её чтения;
//! - три файла в корне — один текст, и правка одного из них, сделанная мимо
//!   hook'а, оставила бы агентам разные правила;
//! - папку правил, которой нет в `.agents/rules.json`, агента без близнеца
//!   в `.agents/agents/` и файл в `.agents/rules/` видит только один из двоих;
//! - переименованный путь в `paths:` не совпадёт больше ни с одним файлом.
//!
//! Тест машинный: читает файлы с диска. Под wasm32 его нет — там нечего
//! читать.
#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Предел корневого файла в строках (rule 17): новое правило — коротко,
/// с причиной, а подробности — в файл своей области `.claude/rules/`.
const MAX_LINES: usize = 400;
/// И в байтах: остаток Antigravity отбрасывает.
const MAX_BYTES: usize = 24_000;
/// Предел файла `.claude/rules/` в знаках (Claude Code, сессия на 200K)
/// и в байтах и строках (одно чтение Antigravity).
const MAX_RULE_CHARS: usize = 40_000;
const MAX_READ_BYTES: usize = 45 * 1024;
const MAX_READ_LINES: usize = 800;

const ROOT_FILES: [&str; 3] = ["CLAUDE.md", "AGENTS.md", "GEMINI.md"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Текст файла проекта с концами строк LF: рабочая копия на Windows бывает
/// и с CRLF (`core.autocrlf`).
fn text(path: &str) -> String {
    fs::read_to_string(root().join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
        .replace("\r\n", "\n")
}

/// Файлы `.md` папки — путями от неё, через `/`; без папки — пусто.
fn md_files(dir: &str) -> Vec<String> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.expect("запись папки читается").path();
            if path.is_dir() {
                walk(&path, base, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
                let rel = path.strip_prefix(base).expect("путь внутри папки");
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let base = root().join(dir);
    let mut out = Vec::new();
    walk(&base, &base, &mut out);
    out.sort();
    out
}

/// Шапка файла правил, одна для обоих агентов.
struct Header {
    paths: Vec<String>,
    description: String,
}

/// Строгий разбор шапки: `---`, `paths:`, строки `  - "…"`, `trigger:
/// model_decision`, `description: "…"`, `---`. `None` — она не такая, и один из
/// агентов прочёл бы её по-своему.
fn header(text: &str) -> Option<Header> {
    let rest = text.strip_prefix("---\npaths:\n")?;
    let (head, _) = rest.split_once("\n---\n")?;
    let (globs, tail) = head.split_once("\ntrigger: model_decision\n")?;
    let paths: Option<Vec<String>> = globs
        .lines()
        .map(|line| {
            let glob = line.strip_prefix("  - \"")?.strip_suffix('"')?;
            (!glob.is_empty()).then(|| glob.to_owned())
        })
        .collect();
    let description = quoted(tail, "description")?;
    (tail.lines().count() == 1).then_some(Header {
        paths: paths.filter(|p| !p.is_empty())?,
        description,
    })
}

/// Значение поля шапки в двойных кавычках. Без них двоеточие с пробелом внутри
/// — ошибка YAML, и строгий разбор выбросил бы файл целиком.
fn quoted(head: &str, field: &str) -> Option<String> {
    let line = head
        .lines()
        .find_map(|l| l.strip_prefix(field)?.strip_prefix(": \""))?;
    let value = line.strip_suffix('"')?;
    (!value.is_empty() && !value.contains('"') && !value.contains('\\')).then(|| value.to_owned())
}

/// Шапка файла агента или skill — всё между первыми `---`.
fn head_of(text: &str) -> &str {
    text.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(head, _)| head)
        .unwrap_or_default()
}

/// Строка без кусков `кода`: в коде `@` — не импорт.
fn without_code(line: &str) -> String {
    line.split('`').step_by(2).collect::<Vec<_>>().join(" ")
}

/// Раздел `## <title>` до следующего `## `.
fn section<'a>(text: &'a str, title: &str) -> &'a str {
    let start = text
        .find(&format!("\n## {title}"))
        .unwrap_or_else(|| panic!("нет раздела «{title}»"));
    let rest = &text[start + 1..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

/// Имена `файл.md` в обратных кавычках.
fn names_in(line: &str) -> impl Iterator<Item = &str> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .filter(|name| name.ends_with(".md") && !name.contains(['/', '*']))
}

#[test]
fn the_root_files_stay_short() {
    let mut wrong = Vec::new();
    for file in ROOT_FILES {
        let text = text(file);
        let (lines, bytes) = (text.lines().count(), text.len());
        if lines > MAX_LINES || bytes > MAX_BYTES {
            wrong.push(format!(
                "{file} — {lines} строк и {bytes} байт, предел {MAX_LINES} и {MAX_BYTES}"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "подробности — в .claude/rules/<область>.md, а в корне — правило и причина в несколько строк: {wrong:#?}"
    );
}

#[test]
fn the_root_files_are_one_text() {
    let first = text(ROOT_FILES[0]);
    let differ: Vec<&str> = ROOT_FILES
        .into_iter()
        .filter(|file| text(file) != first)
        .collect();
    assert!(
        differ.is_empty(),
        "не тот же текст, что в CLAUDE.md: {differ:?} — `node .claude/hooks/after-write.mjs --sync <верный файл>`"
    );
}

/// Номера — общие для всех проектов человека: каждый пункт его списка на
/// своём месте, и у каждого — причина.
#[test]
fn the_nineteen_rules_keep_their_numbers_and_reasons() {
    let text = text("CLAUDE.md");
    let rules = section(&text, "The owner's rules");
    let mut found: Vec<(usize, String)> = Vec::new();
    for line in rules.lines() {
        let number = line
            .split_once(". ")
            .and_then(|(n, _)| n.parse::<usize>().ok());
        match (number, found.last_mut()) {
            (Some(number), _) => found.push((number, line.to_owned())),
            (None, Some((_, body))) => body.push_str(line),
            (None, None) => {}
        }
    }
    let numbers: Vec<usize> = found.iter().map(|(n, _)| *n).collect();
    assert_eq!(numbers, (1..=19).collect::<Vec<_>>());
    let unexplained: Vec<usize> = found
        .iter()
        .filter(|(_, body)| !body.contains("*Why:*"))
        .map(|(n, _)| *n)
        .collect();
    assert!(
        unexplained.is_empty(),
        "правила без причины: {unexplained:?}"
    );
}

#[test]
fn the_root_files_import_nothing() {
    // Импорт `@путь` обе оболочки разворачивают при запуске: он грузился бы
    // в каждую сессию вместе с файлом.
    let mut fence = false;
    let imports: Vec<String> = text("CLAUDE.md")
        .lines()
        .filter(|line| {
            if line.starts_with("```") {
                fence = !fence;
            }
            !fence
        })
        .filter(|line| {
            without_code(line)
                .split_whitespace()
                .any(|word| word.starts_with('@') && word.len() > 1)
        })
        .map(str::to_owned)
        .collect();
    assert!(imports.is_empty(), "импорт в CLAUDE.md: {imports:#?}");
}

#[test]
fn every_rule_file_loads_only_when_needed() {
    let files = md_files(".claude/rules");
    assert!(files.len() > 1, "в .claude/rules/ не нашлось файлов правил");
    let mut wrong = Vec::new();
    for file in &files {
        let bytes =
            fs::read(root().join(".claude/rules").join(file)).expect("файл правил читается");
        if bytes.starts_with(b"\xEF\xBB\xBF") {
            wrong.push(format!("{file}: BOM перед шапкой"));
            continue;
        }
        if bytes.contains(&b'\r') {
            wrong.push(format!("{file}: концы строк CRLF"));
        }
        let size = bytes.len();
        let text = String::from_utf8(bytes).expect("файл правил — UTF-8");
        let (chars, lines) = (text.chars().count(), text.lines().count());
        if chars > MAX_RULE_CHARS || size > MAX_READ_BYTES || lines > MAX_READ_LINES {
            wrong.push(format!(
                "{file}: {chars} знаков, {size} байт, {lines} строк — конец до агента не дойдёт, разрезать"
            ));
        }
        match header(&text) {
            None => wrong.push(format!(
                "{file}: шапка не `paths:` / `  - \"…\"` / `trigger: model_decision` / `description: \"…\"`"
            )),
            Some(head) if !head.description.contains("Read before") => {
                wrong.push(format!("{file}: description не говорит, когда читать"));
            }
            Some(_) => {}
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_rule_file_is_named_in_the_root() {
    let text = text("CLAUDE.md");
    let mut folder = "";
    let mut listed = BTreeSet::new();
    for line in section(&text, "Where the details are").lines() {
        if let Some(item) = line.strip_prefix("- ") {
            folder = item
                .strip_prefix('`')
                .and_then(|rest| rest.split_once('`'))
                .map(|(name, _)| name)
                .filter(|name| name.ends_with('/'))
                .unwrap_or_default();
        }
        listed.extend(names_in(line).map(|name| format!("{folder}{name}")));
    }
    let files: BTreeSet<String> = md_files(".claude/rules").into_iter().collect();
    let missing: Vec<&String> = files.difference(&listed).collect();
    let stale: Vec<&String> = listed.difference(&files).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "раздел «Where the details are»: не названы {missing:#?}, названы, а их нет {stale:#?}"
    );
}

#[test]
fn rule_paths_still_name_real_files() {
    // Начало пути до первой звёздочки или скобки — файл или папка проекта:
    // переименованная папка иначе молча выключила бы правило.
    let mut wrong = Vec::new();
    for file in md_files(".claude/rules") {
        let Some(head) = header(&text(&format!(".claude/rules/{file}"))) else {
            continue;
        };
        for glob in head.paths {
            let literal = glob.split(['*', '{', '[']).next().unwrap_or_default();
            if !literal.is_empty() && !root().join(literal).exists() {
                wrong.push(format!("{file}: «{glob}» — нет `{literal}`"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Antigravity смотрит папку на один уровень вглубь: у каждой папки правил —
/// своя строка указателя. А своих правил и skills в `.agents/` нет: их не увидел
/// бы Claude Code.
#[test]
fn antigravity_reads_the_same_files() {
    let paths = |file: &str| -> BTreeSet<String> {
        text(file)
            .split("\"path\": \"")
            .skip(1)
            .filter_map(|rest| rest.split_once('"'))
            .map(|(path, _)| path.to_owned())
            .collect()
    };
    let folders: BTreeSet<String> = md_files(".claude/rules")
        .iter()
        .map(|file| match file.rsplit_once('/') {
            Some((folder, _)) => format!(".claude/rules/{folder}"),
            None => ".claude/rules".to_owned(),
        })
        .collect();
    assert_eq!(paths(".agents/rules.json"), folders);
    assert_eq!(
        paths(".agents/skills.json"),
        BTreeSet::from([".claude/skills".to_owned()])
    );
    for own in [".agents/rules", ".agents/skills"] {
        assert!(
            !root().join(own).exists(),
            "{own}: это увидит только Antigravity — перенести в .claude/"
        );
    }
    let hooks = text(".agents/hooks.json");
    let settings = text(".claude/settings.json");
    for script in ["guard.mjs", "after-write.mjs", "session.mjs"] {
        assert!(root().join(".claude/hooks").join(script).exists());
        assert!(
            settings.contains(&format!(".claude/hooks/{script}\"")),
            "{script} не включён в .claude/settings.json"
        );
        assert!(
            hooks.contains(&format!("node ../.claude/hooks/{script} agy\"")),
            "{script} не включён в .agents/hooks.json"
        );
    }
}

/// У агента два файла: текст — в `.claude/agents/`, шапка для Antigravity —
/// в `.agents/agents/`. Модель и усилие — сессии (rule 13): своих у агента нет.
#[test]
fn every_agent_has_its_twin_and_the_model_of_the_session() {
    let agents = md_files(".claude/agents");
    assert!(agents.len() > 1, "в .claude/agents/ не нашлось агентов");
    assert_eq!(agents, md_files(".agents/agents"), "агенты без близнеца");
    let root_text = text("CLAUDE.md");
    let mut wrong = Vec::new();
    for file in &agents {
        let name = file.trim_end_matches(".md");
        let (own, twin) = (
            text(&format!(".claude/agents/{file}")),
            text(&format!(".agents/agents/{file}")),
        );
        let (own, twin_head) = (head_of(&own), head_of(&twin));
        for (place, head) in [(".claude", own), (".agents", twin_head)] {
            let fields: Vec<&str> = head.lines().collect();
            if !fields.contains(&format!("name: {name}").as_str()) {
                wrong.push(format!("{place}, {name}: имя не то, что у файла"));
            }
            if !fields.contains(&"model: inherit")
                || fields.iter().any(|line| line.starts_with("effort"))
            {
                wrong.push(format!("{place}, {name}: своя модель или усилие"));
            }
        }
        let description = quoted(own, "description");
        if description.is_none() || description != quoted(twin_head, "description") {
            wrong.push(format!(
                "{name}: description не в кавычках или у близнеца другой"
            ));
        }
        if !twin.contains(&format!("`.claude/agents/{file}`")) {
            wrong.push(format!("{name}: близнец не ведёт к тексту агента"));
        }
        if !root_text.contains(&format!("`{name}`")) {
            wrong.push(format!("{name}: не назван в CLAUDE.md"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_skill_is_read_by_both_agents() {
    let root_text = text("CLAUDE.md");
    let mut wrong = Vec::new();
    let mut found = 0;
    for file in md_files(".claude/skills") {
        let Some(name) = file.strip_suffix("/SKILL.md") else {
            continue;
        };
        found += 1;
        let text = text(&format!(".claude/skills/{file}"));
        let head = head_of(&text);
        if !head.lines().any(|line| line == format!("name: {name}")) {
            wrong.push(format!("{name}: имя не то, что у папки"));
        }
        match quoted(head, "description") {
            Some(description) if description.chars().count() <= 1024 => {}
            _ => wrong.push(format!(
                "{name}: description не в кавычках или длиннее 1 024 знаков"
            )),
        }
        if text.len() > MAX_READ_BYTES || text.lines().count() > MAX_READ_LINES {
            wrong.push(format!("{name}: длиннее одного чтения Antigravity"));
        }
        if !root_text.contains(&format!("`{name}`")) {
            wrong.push(format!("{name}: не назван в CLAUDE.md"));
        }
    }
    assert!(found > 1, "в .claude/skills/ не нашлось skills");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Эпик доски (rule 5): заголовок, столбец, под которым он стоит, и его
/// строки до следующего заголовка.
struct Epic<'a> {
    id: &'a str,
    column: &'a str,
    lines: Vec<&'a str>,
}

/// Эпики доски по порядку.
fn epics(board: &str) -> Vec<Epic<'_>> {
    let mut column = "";
    let mut open = false;
    let mut all: Vec<Epic<'_>> = Vec::new();
    for line in board.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            (column, open) = (name, false);
        } else if let Some(head) = line.strip_prefix("### ") {
            open = true;
            all.push(Epic {
                id: head.split(" · ").next().unwrap_or_default(),
                column,
                lines: Vec::new(),
            });
        } else if let Some(epic) = all.last_mut().filter(|_| open) {
            epic.lines.push(line);
        }
    }
    all
}

/// Что на доске не так. Доска — из эпиков, а не из мелких карточек (решение
/// человека 2026-12-29): у каждого цель, вся работа и признак готовности,
/// номер — без буквы, и чего он ждёт, сказано у ждущих и только у них: эпик,
/// взятый в работу, делается за сессию целиком.
fn faults(board: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    let next = board
        .split_once("Next free number: KV-")
        .and_then(|(_, rest)| rest.split_once('.'))
        .and_then(|(number, _)| number.parse::<u32>().ok())
        .unwrap_or_else(|| {
            wrong.push("нет «Next free number: KV-<номер>.» в шапке".to_owned());
            0
        });
    for line in board.lines().filter(|line| line.contains("- [x]")) {
        wrong.push(format!("сделанное не удалено: {line}"));
    }
    let all = epics(board);
    if all.is_empty() || all.len() > MAX_EPICS {
        wrong.push(format!("эпиков {}, а не 1–{MAX_EPICS}", all.len()));
    }
    if all
        .iter()
        .filter(|epic| epic.column == "In progress")
        .count()
        > 1
    {
        wrong.push("в работе больше одного эпика".to_owned());
    }
    let mut seen = BTreeSet::new();
    for Epic { id, column, lines } in &all {
        match id.strip_prefix("KV-").map(str::parse::<u32>) {
            Some(Ok(number)) if number < next => {}
            _ => wrong.push(format!(
                "{id}: номер — KV-<число> меньше KV-{next}, без буквы"
            )),
        }
        if !seen.insert(id) {
            wrong.push(format!("{id}: номер дважды"));
        }
        let about = lines.first().copied().unwrap_or_default();
        let words: Vec<&str> = about.trim_matches('`').split(" · ").collect();
        let known = [
            "feature", "ux", "chore", "test", "docs", "security", "ops", "bug",
        ];
        let headed = matches!(
            words[..],
            [kind, "P1" | "P2" | "P3", "agent" | "owner", ..] if known.contains(&kind)
        );
        if !headed {
            wrong.push(format!(
                "{id}: под заголовком нет `тип · приоритет · agent или owner · …`"
            ));
        }
        let has = |part: &str| lines.iter().any(|line| line.starts_with(part));
        for part in ["**Goal.** ", "**To do**", "**Done when**"] {
            if !has(part) {
                wrong.push(format!("{id}: нет {part}"));
            }
        }
        if !has("- [ ] ") {
            wrong.push(format!("{id}: в To do нет ни одного дела"));
        }
        if has("**Needs first**") != column.starts_with("Waiting") {
            wrong.push(format!(
                "{id}: «Needs first» — у ждущих и только у них, а столбец — «{column}»"
            ));
        }
    }
    wrong
}

/// Больше — это уже снова мелкие карточки.
const MAX_EPICS: usize = 30;

/// Доска (rule 5): эпики, а не карточки; номер — имя эпика, и он один;
/// сделанное с доски удаляется, а не отмечается; новый номер — из шапки.
#[test]
fn the_board_is_in_order() {
    let wrong = faults(&text("TASKS.md"));
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Проверка доски — на образце: каждая его поломка названа, а сам он верен.
#[test]
fn a_board_of_small_cards_is_refused() {
    let good = "**Next free number: KV-9.**\n\n## In progress\n\n### KV-1 · A\n`feature · P1 · agent · plan 1.0`\n\n\
                **Goal.** Why.\n\n**To do**\n- [ ] work\n\n**Done when**\n- seen\n\n## Waiting for the bank\n\n### KV-2 · B\n\
                `ops · P2 · owner`\n\n**Goal.** Why.\n\n**Needs first**\n- an answer\n\n**To do**\n- [ ] work\n\n\
                **Done when**\n- seen\n\n## Ideas\n\n- **KV-3** · later\n";
    assert_eq!(faults(good), Vec::<String>::new());
    let broken = [
        ("номер с буквой", good.replace("### KV-1 ·", "### KV-1a ·")),
        (
            "номер не из шапки",
            good.replace("### KV-1 ·", "### KV-9 ·"),
        ),
        ("номер дважды", good.replace("### KV-2 ·", "### KV-1 ·")),
        ("нет шапки", good.replace("Next free number", "Next")),
        ("чужой тип", good.replace("`feature ·", "`epic ·")),
        ("карточка с размером", good.replace("P1 · agent", "P1 · XS")),
        ("нет цели", good.replacen("**Goal.** Why.", "Why.", 1)),
        ("нет дел", good.replacen("- [ ] work", "- work", 1)),
        ("нет готовности", good.replacen("**Done when**", "", 1)),
        (
            "сделанное",
            good.replacen("- [ ] work", "- [ ] work\n- [x] done", 1),
        ),
        (
            "ждёт в работе",
            good.replace("## Waiting for the bank\n", ""),
        ),
        (
            "чего ждёт, не сказано",
            good.replace("**Needs first**\n", ""),
        ),
        ("мелкие карточки", {
            let card = &good
                [good.find("### KV-2").expect("второй эпик")..good.find("## Ideas").expect("идеи")];
            let many: String = (10..45)
                .map(|id| card.replace("KV-2", &format!("KV-{id}")))
                .collect();
            good.replace("KV-9.", "KV-99.")
                .replace("## Ideas", &(many + "## Ideas"))
        }),
    ];
    let missed: Vec<&str> = broken
        .iter()
        .filter(|(_, board)| faults(board).is_empty())
        .map(|(why, _)| *why)
        .collect();
    assert!(missed.is_empty(), "доска не названа сломанной: {missed:?}");
}

/// README — короткими списками (rule 17): абзац длиннее четырёх строк — уже
/// не список. И ссылки корневых файлов ведут к настоящим файлам.
#[test]
fn the_root_docs_are_lists_with_working_links() {
    let mut wrong = Vec::new();
    let mut fence = false;
    let mut paragraph = 0;
    for line in text("README.md").lines() {
        if line.starts_with("```") {
            fence = !fence;
        }
        let plain = !fence && !line.is_empty() && !line.starts_with(['-', '|', '#', ' ', '<']);
        paragraph = if plain { paragraph + 1 } else { 0 };
        if paragraph == 5 {
            wrong.push(format!("README.md: абзац длиннее четырёх строк — «{line}»"));
        }
    }
    for file in ["README.md", "TASKS.md", "CLAUDE.md"] {
        for link in text(file).split("](").skip(1) {
            let path = link.split([')', '#']).next().unwrap_or_default();
            if !path.is_empty() && !path.contains("://") && !root().join(path).exists() {
                wrong.push(format!("{file}: ссылка на «{path}», а его нет"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Разбор шапки — на образцах: сломанный разбор пропустил бы любой файл.
#[test]
fn headers_are_read_strictly() {
    let good = "---\npaths:\n  - \"crates/**\"\n  - \"Cargo.toml\"\ntrigger: model_decision\ndescription: \"Read before: x\"\n---\n\n# Текст\n";
    let head = header(good).expect("верная шапка читается");
    assert_eq!(head.paths, ["crates/**", "Cargo.toml"]);
    assert_eq!(head.description, "Read before: x");
    for (bad, why) in [
        ("# Текст без шапки\n".to_owned(), "без шапки"),
        (
            good.replace("  - \"crates/**\"\n  - \"Cargo.toml\"\n", ""),
            "пустой список",
        ),
        (
            good.replace("  - \"crates/**\"", "  - crates/**"),
            "путь без кавычек",
        ),
        (
            good.replace("trigger: model_decision\n", ""),
            "без trigger: Antigravity выбросит",
        ),
        (
            good.replace("model_decision", "glob"),
            "glob в Antigravity 1.6.4 не срабатывает",
        ),
        (
            good.replace("\"Read before: x\"", "Read before: x"),
            "описание без кавычек",
        ),
        (
            good.replace("Read before: x", "Read \"before\""),
            "кавычка в описании",
        ),
        (
            good.replace("description: \"Read before: x\"\n", ""),
            "без описания",
        ),
    ] {
        assert!(header(&bad).is_none(), "{why}");
    }
    assert_eq!(without_code("до `@путь` после"), "до   после");
    assert_eq!(
        names_in("- `process/`: `a.md`, `.claude/rules/*.md`, b.md, `c.md`").collect::<Vec<_>>(),
        ["a.md", "c.md"]
    );
}
