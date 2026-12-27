//! Замок на выкладку сайта всем (решение человека 2026-12-26): пока наверху
//! TASKS.md стоит заморозка — `> **Freeze…`, — задание выкладки CI
//! останавливается и ничего не выкладывает. Агентов двое, оба отправляют
//! в main без вопроса, и один забытый `[skip ci]` иначе выложил бы сайт
//! посреди проверки банка.
//!
//! Ошибка здесь нашлась бы только на живом сайте: файлы CI читает лишь GitHub.
//! Поэтому тест держит обе половины: где стоит шаг (до первого шага с токеном,
//! только у push в main) и что он делает — исполняя сам
//! `tools/deploy/freeze.mjs`, а не пересказывая его.
//!
//! Тест машинный: читает файлы с диска и зовёт `node`, как CI. Под wasm32 его
//! нет — там нечего читать.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn text(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Файл CI строками без отступов; комментарий — пустой строкой: слово в нём —
/// не команда.
fn commands(path: &str) -> Vec<String> {
    text(path)
        .lines()
        .map(str::trim)
        .map(|line| if line.starts_with('#') { "" } else { line })
        .map(str::to_owned)
        .collect()
}

/// Шаг замка — слово в слово: с другим условием он молчал бы у push в main,
/// а с `continue-on-error` или `|| true` не остановил бы ничего.
const LOCK: [&str; 3] = [
    "- name: Заморозки нет",
    "if: github.event_name == 'push'",
    "run: node tools/deploy/freeze.mjs TASKS.md",
];

/// Замок стоит в `ci.yml` один раз, после checkout задания выкладки, а всё, что
/// видит токен или выкладывает, — в том же задании после него: ни в `env`
/// всего файла, ни в другом задании, ни шагом, который идёт и после отказа.
/// У курсов ЦБ замка нет.
#[test]
fn the_lock_stands_before_everything_that_deploys() {
    let mut wrong = Vec::new();
    let ci = commands(".github/workflows/ci.yml");
    let find = |line: &str| ci.iter().position(|one| one == line);
    let deploy = find("deploy:").expect("задание deploy в ci.yml");
    let checkout = (deploy..ci.len())
        .find(|&at| ci[at].starts_with("- uses: actions/checkout@"))
        .expect("checkout задания выкладки");
    let locks: Vec<usize> = (0..ci.len())
        .filter(|&at| ci[at].contains("freeze.mjs"))
        .collect();
    let &[run] = locks.as_slice() else {
        panic!("замок в ci.yml — {} раз, а ждали один", locks.len());
    };
    let step = run - (LOCK.len() - 1);
    // Шаг — до следующего `- `: ключ, дописанный под `run` после пустой строки
    // или комментария, для YAML — тоже его часть.
    let next = (run + 1..ci.len())
        .find(|&at| ci[at].starts_with("- "))
        .expect("шаг после замка");
    let whole: Vec<&str> = ci[step..next]
        .iter()
        .map(String::as_str)
        .filter(|line| !line.is_empty())
        .collect();
    if whole != LOCK {
        wrong.push(format!("шаг замка другой: {whole:?}"));
    }
    if step < checkout {
        wrong.push("замок — до checkout: доски там ещё нет".to_owned());
    }
    // Задание выкладки кончается следующим заданием: у имени — два пробела.
    let end = text(".github/workflows/ci.yml")
        .lines()
        .enumerate()
        .skip(deploy + 1)
        .find(|(_, line)| {
            line.starts_with("  ") && !line[2..].starts_with([' ', '#']) && line.len() > 2
        })
        .map_or(ci.len(), |(at, _)| at);
    let mut tokens = 0;
    for (at, line) in ci.iter().enumerate() {
        let deploys = line.contains("deploy.sh") || line.contains("wrangler");
        tokens += usize::from(line.contains("secrets."));
        if !(step..end).contains(&at) && (line.contains("secrets.") || deploys) {
            wrong.push(format!("мимо замка, строка {}: {line}", at + 1));
        }
        // Такой шаг идёт и после отказа.
        let stubborn = ["always()", "failure()", "cancelled()"];
        if (step..end).contains(&at) && stubborn.iter().any(|word| line.contains(word)) {
            wrong.push(format!("идёт и после отказа, строка {}: {line}", at + 1));
        }
    }
    if tokens == 0 {
        wrong.push("в ci.yml не нашлось ни одного секрета: тест ищет не то".to_owned());
    }
    if text(".github/workflows/rates.yml").contains("freeze") {
        wrong.push("замок — и у выкладки курсов ЦБ".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Что говорит замок о доске `board`: открыта ли выкладка и его слова.
fn lock(board: Option<&Path>) -> (bool, String) {
    let output = Command::new("node")
        .arg(root().join("tools/deploy/freeze.mjs"))
        .args(board)
        .output()
        .expect("node — тот же, что зовёт CI");
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    (output.status.success(), said)
}

/// Заморозка на доске — отказ, без неё путь открыт, а доска, которую не
/// прочесть, — тоже отказ. И отказ говорит, что случилось.
#[test]
fn the_lock_reads_the_board() {
    const FROZEN: &str = "# Kvartik: board\n\n> **Freeze since 2026-12-24.** The bank is reviewing the site.\n> Only `[skip ci]`.\n\n## To do\n";
    const LIFTED: &str = "# Kvartik: board\n\nText about a freeze.\n\n## To do\n\n- [ ] the line `> **Freeze` above is taken off\n";
    let dir = std::env::temp_dir().join(format!("kvartik-freeze-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("папка проб");
    let mut wrong = Vec::new();
    for (name, board, opens) in [
        ("заморозка", FROZEN.to_owned(), false),
        ("заморозка с CRLF", FROZEN.replace('\n', "\r\n"), false),
        (
            "другое слово",
            FROZEN.replace("Freeze since", "Freezed since"),
            false,
        ),
        ("заморозка снята", LIFTED.to_owned(), true),
        ("снята, CRLF", LIFTED.replace('\n', "\r\n"), true),
        ("пустая доска", " \n".to_owned(), false),
    ] {
        let file = dir.join("TASKS.md");
        fs::write(&file, board).expect("доска пробы");
        let (open, said) = lock(Some(&file));
        if open != opens || said.contains("Сайт всем не выложен") == opens {
            wrong.push(format!("{name}: открыто — {open}, «{said}»"));
        }
    }
    let missing = dir.join("нет такой.md");
    for (name, board) in [
        ("доски нет", Some(missing.as_path())),
        ("вместо доски папка", Some(dir.as_path())),
        ("доску не назвали", None),
    ] {
        let (open, said) = lock(board);
        if open || !said.contains("не читается") {
            wrong.push(format!("{name}: открыто — {open}, «{said}»"));
        }
    }
    fs::remove_dir_all(&dir).expect("папка проб убрана");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Заморозка, записанная иначе — `> **FREEZE`, `> Freeze`, — замка не
/// закрыла бы и сессии о себе не сказала. Поэтому цитата доски со словом
/// «freeze» начинается ровно так, как её ищут.
#[test]
fn a_freeze_on_the_board_is_spelt_for_the_lock() {
    let board = text("TASKS.md").replace("\r\n", "\n");
    for quote in board.split("\n\n").filter(|part| part.starts_with('>')) {
        assert!(
            !quote.to_lowercase().contains("freeze") || quote.starts_with("> **Freeze"),
            "заморозка, которой не увидит замок: {quote}"
        );
    }
}
