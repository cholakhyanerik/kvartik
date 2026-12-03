//! Сервер заказов ключей (задача 90): числа функции сайта
//! (`public/root/_worker.js`) — числа ядра. Цену заказа считает сервер,
//! а не страница: второго расчёта цены нет, но JavaScript ядра не видит,
//! и копия цены, мест, ИНН подарочного ключа и языков в нём разошлась бы
//! с ядром молча — покупатель заплатил бы не ту сумму, что на «Купить».
//! Редакция условий, с которой соглашается покупатель, — та, что на сайте
//! (строка редакции `docs/legal/terms.*.md`). И адреса функции: её зовут
//! только wasm программы и заказы (`_routes.json`).
//!
//! Поведение сервера — состояния оплаты, сверку, модель чека — проверяет
//! Node (`tools/deploy/orders/test.mjs`, шаг проверки собранного сайта).
//!
//! Тест машинный: читает файлы с диска. Под wasm32 его нет — там нечего
//! читать.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::PathBuf;

use kvartik_core::i18n::Lang;
use kvartik_core::license::{MAX_SEATS, NO_TIN};
use kvartik_core::model::money::Currency;
use kvartik_core::release::{PRICE, PRO_PRICE, PRO_SEATS};

fn root(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("public/root")
        .join(file);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{} не читается: {error}", path.display()))
}

/// Значение постоянной `const NAME = …;` из `_worker.js` — текстом.
fn constant<'a>(worker: &'a str, name: &str) -> &'a str {
    let start = format!("\nconst {name} = ");
    let at = worker
        .find(&start)
        .unwrap_or_else(|| panic!("в _worker.js нет постоянной {name}"));
    let rest = &worker[at + start.len()..];
    let end = rest
        .find(";\n")
        .unwrap_or_else(|| panic!("постоянная {name} без «;»"));
    &rest[..end]
}

/// Число постоянной: `2_400_000` — 2 400 000.
fn number(worker: &str, name: &str) -> i64 {
    constant(worker, name)
        .replace('_', "")
        .parse()
        .unwrap_or_else(|error| panic!("{name} — не число: {error}"))
}

/// Строка постоянной без кавычек.
fn text<'a>(worker: &'a str, name: &str) -> &'a str {
    constant(worker, name)
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or_else(|| panic!("{name} — не строка в двойных кавычках"))
}

/// Лумы — сотые драма; цены ядра — в драмах, младшей единице AMD.
fn lumas(drams: i64) -> i64 {
    assert_eq!(
        Currency::Amd.minor_digits(),
        0,
        "младшая единица AMD — драм"
    );
    drams * 100
}

#[test]
fn the_server_prices_are_the_core_prices() {
    let worker = root("_worker.js");
    assert_eq!(PRICE.currency(), Currency::Amd);
    assert_eq!(PRO_PRICE.currency(), Currency::Amd);
    let mut failures = Vec::new();
    let mut expect = |name: &str, want: i64| {
        let got = number(&worker, name);
        if got != want {
            failures.push(format!("{name} = {got}, а в ядре — {want}"));
        }
    };
    expect("PRICE", lumas(PRICE.minor()));
    expect(
        "PRO_SEAT_PRICE",
        lumas(PRO_PRICE.minor() / i64::from(PRO_SEATS)),
    );
    expect("PRO_SEATS", i64::from(PRO_SEATS));
    expect("MAX_SEATS", i64::from(MAX_SEATS));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_server_refuses_the_gift_tin_and_knows_the_window_languages() {
    let worker = root("_worker.js");
    assert_eq!(text(&worker, "NO_TIN"), NO_TIN);
    let codes: Vec<String> = Lang::ALL
        .iter()
        .map(|lang| format!("\"{}\"", lang.code()))
        .collect();
    assert_eq!(
        constant(&worker, "LANGS"),
        format!("[{}]", codes.join(", "))
    );
}

#[test]
fn the_server_takes_the_terms_edition_of_the_site() {
    let worker = root("_worker.js");
    let terms = text(&worker, "TERMS");
    let (year, rest) = terms.split_once('-').expect("TERMS — ГГГГ-ММ-ДД");
    let (month, day) = rest.split_once('-').expect("TERMS — ГГГГ-ММ-ДД");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let month_name = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ][month.parse::<usize>().expect("месяц — число") - 1];
    let mut failures = Vec::new();
    // Строка редакции на странице сайта — первый абзац жирным (её разбирает
    // программа сборки, `crates/sw/src/legal.rs`), у каждого языка — своей
    // записью дня.
    let lines = [
        ("hy", format!("**Խմբագրություն՝ {day}.{month}.{year}")),
        ("ru", format!("**Редакция от {day}.{month}.{year}")),
        (
            "en",
            format!(
                "**Edition of {month_name} {}, {year}",
                day.trim_start_matches('0')
            ),
        ),
    ];
    for (code, want) in lines {
        let path = repo.join(format!("docs/legal/terms.{code}.md"));
        let page = fs::read_to_string(&path).expect("условия читаются");
        let edition = page.lines().find(|line| line.starts_with("**"));
        if !edition.is_some_and(|line| line.starts_with(&want)) {
            failures.push(format!(
                "terms.{code}.md: строка редакции {edition:?}, а ждали «{want}…»"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_function_serves_only_the_wasm_and_the_orders() {
    assert_eq!(
        root("_routes.json").trim(),
        r#"{"version":1,"include":["/app/*.wasm","/api/*"],"exclude":[]}"#
    );
}
