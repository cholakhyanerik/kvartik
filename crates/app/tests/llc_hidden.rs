//! ՍՊԸ пока не видно (задача 148, решение человека 2026-12-07): ООО в Kvartik
//! вводится по этапам, а пока не сделан последний — запуск, этап 6, —
//! пользователи ООО не видят: ни выбора формы в окне, ни слов на сайте,
//! ни заметок «Что нового». Ядро уже знает форму профиля (`LegalForm`,
//! с 0.0.258), и ՍՊԸ в нём пишут тесты, а окно — нет.
//!
//! Держится это так (с этапа 5а, 0.0.263): окно умеет ՍՊԸ — форму профиля
//! с директором и вопросом о связи, свои слова экранов, — но вариант ՍՊԸ
//! называет только выбор формы нового профиля (`crates/app/src/ui/legal_form.rs`),
//! а он открыт лишь браузерным тестам: `LLC_OPEN` — `cfg!(test)`, и в сборке
//! для людей выбора нет. Остальной код окна спрашивает
//! `LegalForm::is_company`, а не вариант, а форму прежнего профиля берёт
//! из него как есть (`ProfileData::keep_unshown`). Тогда ни одно нажатие не
//! сделает профиль ՍՊԸ. Сайт, калькулятор и рамка помощника форм не называют
//! вовсе, слова формы ՍՊԸ (`Key::LlcName`) не зовёт никто, а заметки «Что
//! нового» не называют ООО ни на одном языке.
//!
//! Этап 6 откроет выбор всем и уберёт этот тест — вместе со строкой в записи
//! задачи 148. Формат данных поднят в этой же версии (32): версии с 0.0.258
//! знают `llc`, но не умеют с ним работать, и копию с ՍՊԸ называют новее
//! себя (шапка `format::FORMAT_VERSION`).
//!
//! Тест машинный: читает файлы с диска. Под wasm32 его нет — там нечего
//! читать.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Папки кода, который исполняется у пользователя: окно, сайт, калькулятор
/// лендинга, рамка помощника и программа сборки, которая пишет сайт.
const SOURCES: [&str; 6] = [
    "crates/app/src",
    "crates/app/site",
    "crates/app/public",
    "crates/sw/src",
    "crates/calc/src",
    "crates/ai/src",
];

/// Файлы кода папки `dir` — без тестов: браузерный тест вправе положить
/// профиль ՍՊԸ в базу, как его положит копия, сделанная на этапе запуска.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("папка кода читается") {
        let path = entry.expect("запись папки читается").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "tests" && name != "media" {
                sources(&path, out);
            }
        } else if name != "tests.rs"
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("rs" | "js" | "html" | "json")
            )
        {
            out.push(path);
        }
    }
}

/// Файл выбора формы — единственный в окне, где ՍՊԸ названо вариантом.
const CHOICE: &str = "crates/app/src/ui/legal_form.rs";

/// Строка, которой выбор открыт только браузерным тестам.
const GATE: &str = "pub(super) const LLC_OPEN: bool = cfg!(test);";

/// Зовёт ли строка слова формы ՍՊԸ (`Key::LlcName`) — ключ целиком, а не
/// начало другого ключа (`Key::LlcNameHy` — подпись поля названия).
fn names_the_form(line: &str) -> bool {
    line.match_indices("Key::LlcName").any(|(at, found)| {
        !line[at + found.len()..].starts_with(|sign: char| sign.is_alphanumeric() || sign == '_')
    })
}

/// Окно и сайт не называют иной формы, чем ԱՁ, кроме выбора формы за
/// `LLC_OPEN`, не зовут слов формы ՍՊԸ и не пишут форму строкой данных.
#[test]
fn the_window_and_the_site_know_only_the_ie() {
    let mut files = Vec::new();
    for dir in SOURCES {
        sources(&root().join(dir), &mut files);
    }
    assert!(
        files.iter().any(|path| path.ends_with("profile.rs")),
        "форма профиля окна не найдена: {files:?}"
    );
    let choice = fs::read_to_string(root().join(CHOICE)).expect("файл выбора формы читается");
    assert!(
        choice.lines().any(|line| line.trim() == GATE),
        "выбор формы открыт не только тестам: в {CHOICE} нет «{GATE}»"
    );
    let mut wrong = Vec::new();
    for path in &files {
        let text = fs::read_to_string(path).expect("файл кода читается");
        let shown = path.strip_prefix(root()).unwrap_or(path).display();
        let gated = path.ends_with(CHOICE);
        for (number, line) in text.lines().enumerate() {
            let other_form = line.match_indices("LegalForm::").any(|(at, found)| {
                let rest = &line[at + found.len()..];
                !rest.starts_with("Ie") && !rest.starts_with("is_company")
            });
            if (other_form && !gated) || names_the_form(line) || line.contains("\"llc\"") {
                wrong.push(format!("{shown}:{}: {}", number + 1, line.trim()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "ՍՊԸ видно до запуска (задача 148, этап 6): {wrong:#?}"
    );
}

/// Файл экрана зарплаты — единственный в окне, который её показывает.
const PAYROLL: &str = "crates/app/src/ui/payroll.rs";

/// Строка, которой зарплата открыта только браузерным тестам.
const PAYROLL_GATE: &str = "pub(super) const PAYROLL_OPEN: bool = cfg!(test);";

/// Файлы окна, которым можно называть зарплату, и строки, которыми каждый
/// закрывает свои входы (пусто — входа нет: чтение записей, срок и его
/// сумма, которые встают, только когда работники уже есть, а их ссылки на
/// экран идут адресом — его закрывает `route.rs`). В файле экрана — строка
/// на экране налога и содержимое экрана, `page` (ревью безопасности 0.0.264:
/// любой вход изнутри части книги проходит через него).
const PAYROLL_FILES: [(&str, &[&str]); 7] = [
    (PAYROLL, &["PAYROLL_OPEN.then(|| {", "if PAYROLL_OPEN {"]),
    // Адрес `#/payroll` — главный экран, пока зарплата закрыта.
    (
        "crates/app/src/ui/route.rs",
        &[".filter(|screen| PAYROLL_OPEN || *screen != Screen::Payroll)"],
    ),
    // Раздел экрана — только когда открыта.
    (
        "crates/app/src/ui/mod.rs",
        &["{PAYROLL_OPEN.then(|| view! {"],
    ),
    // Работники и зарплаты читаются рядом со снимками: их сроки — в общем
    // списке; содержимое экрана — `payroll::page`, пустое, пока закрыта.
    ("crates/app/src/ui/tax.rs", &[]),
    // Срок месячного расчёта ведёт на экран зарплаты и называет удержанное.
    ("crates/app/src/ui/deadlines.rs", &[]),
    // Сводка конторы читает работников ради ближайшего срока.
    ("crates/app/src/ui/office.rs", &[]),
    // Пункт «Зарплата» бокового меню (задача 168) — только когда открыта.
    ("crates/app/src/ui/nav.rs", &["if PAYROLL_OPEN {"]),
];

/// Зарплата работника (задача 148, этапы 4–5б) людям пока не видна:
/// показывать её решено после ответа ՊԵԿ о медстраховке и новой редакции
/// политики конфиденциальности (решение человека 2026-12-08, п. 5). С этапа 5б
/// (0.0.264) окно её умеет — экран `ui/payroll.rs`, — но открыт он только
/// браузерным тестам: `PAYROLL_OPEN` — `cfg!(test)`. Держится это так: в файле
/// экрана — эта строка и закрытая ею строка на экране налога; адрес
/// и раздел окна закрыты той же постоянной; называть записи работника
/// и зарплаты (`model::payroll`), расчёт удержаний (`tax::payroll`) и экран
/// (`Screen::Payroll`, `Part::Payroll`) могут только файлы списка
/// [`PAYROLL_FILES`] — новый вход в зарплату правит этот список, — а сайт,
/// калькулятор и рамка помощника не называют их вовсе. Этап 6 (или ответ
/// ՊԵԿ раньше — решает человек) откроет зарплату и поправит этот тест.
#[test]
fn payroll_is_open_only_to_tests() {
    let mut wrong = Vec::new();
    for (file, gates) in PAYROLL_FILES {
        let text = fs::read_to_string(root().join(file)).expect("файл окна читается");
        if file == PAYROLL && !text.lines().any(|line| line.trim() == PAYROLL_GATE) {
            wrong.push(format!("в {file} нет «{PAYROLL_GATE}»"));
        }
        for gate in gates {
            if !text.lines().any(|line| line.trim() == *gate) {
                wrong.push(format!("в {file} вход не закрыт: нет «{gate}»"));
            }
        }
    }
    let mut files = Vec::new();
    for dir in SOURCES {
        sources(&root().join(dir), &mut files);
    }
    for path in &files {
        let text = fs::read_to_string(path).expect("файл кода читается");
        let shown = path
            .strip_prefix(root())
            .unwrap_or(path)
            .display()
            .to_string();
        let shown = shown.replace('\\', "/");
        if PAYROLL_FILES.iter().any(|(file, _)| shown == *file) {
            continue;
        }
        for (number, line) in text.lines().enumerate() {
            let named = [
                "payroll::",
                "Employee",
                "Salary",
                "Withholding",
                "Screen::Payroll",
                "Part::Payroll",
                "PAYROLL_OPEN",
            ]
            .iter()
            .any(|name| line.contains(name));
            if named {
                wrong.push(format!("{shown}:{}: {}", number + 1, line.trim()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "зарплату видно до решения человека (задача 148, этап 5б): {wrong:#?}"
    );
}

/// Заметки «Что нового» — их читает человек в окне — не называют ООО ни на
/// одном языке, пока его нельзя выбрать.
#[test]
fn the_notes_do_not_name_the_llc() {
    let notes = fs::read_to_string(root().join("crates/app/public/notes.json"))
        .expect("notes.json читается");
    let named: Vec<&str> = [
        "ՍՊԸ",
        "սահմանափակ պատասխանատվությամբ",
        "ООО",
        "ограниченной ответственностью",
        "LLC",
        "limited liability",
    ]
    .into_iter()
    .filter(|word| notes.contains(word))
    .collect();
    assert!(named.is_empty(), "заметки называют ООО: {named:?}");
}
