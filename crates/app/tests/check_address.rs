//! Строка «это адрес проверки: оплата не настоящая» — у предпросмотров, и
//! никогда у kvartik.com (решение человека 2026-12-24: «ни при каких
//! условиях»). На странице сайта всем она отговорила бы покупателя платить,
//! и ни сборка, ни живая проверка об этом до выкладки не сказали бы.
//!
//! Что строки нет в собранном сайте, проверяет сборка
//! (`crates/sw/src/landing/check_address.rs`), а что она ложится как надо —
//! проверка собранного сайта (`checkAddress` в `tools/browser/check.mjs`).
//! Здесь — третье, чего те не видят: куда её кладёт выкладка. Файлы CI читает
//! только GitHub, и ошибка в них нашлась бы уже на живом сайте.
//!
//! Тест машинный: читает файлы с диска. Под wasm32 его нет — там нечего
//! читать.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::path::Path;

/// Файл репозитория строками без комментариев `#` и без отступов: слово
/// в комментарии — не команда.
fn commands(file: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(file);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        .lines()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// Номера строк, где есть `text`.
fn at(lines: &[String], text: &str) -> Vec<usize> {
    (0..lines.len())
        .filter(|&line| lines[line].contains(text))
        .collect()
}

/// Единственная строка с `text` — или провал в `wrong`.
fn only(lines: &[String], text: &str, wrong: &mut Vec<String>) -> usize {
    let found = at(lines, text);
    if found.len() != 1 {
        wrong.push(format!("«{text}» — {} раз, а ждали один", found.len()));
    }
    found.first().copied().unwrap_or_default()
}

/// CI кладёт строку один раз — в копию сайта для предпросмотра, после накладки
/// учётной записи (та заменяет те же страницы целиком) и до выкладки; сайтом
/// всем уходит `dist`, а не эта копия; выкладка курсов строк не кладёт вовсе.
#[test]
fn the_notice_is_laid_on_the_preview_only() {
    let mut wrong = Vec::new();
    let ci = commands(".github/workflows/ci.yml");
    let copy = only(&ci, "cp -r dist dist-preview", &mut wrong);
    let account = only(
        &ci,
        "accounts.mjs lay preview dist-preview dist-accounts",
        &mut wrong,
    );
    let notice = only(&ci, "check-address.mjs", &mut wrong);
    let preview = only(&ci, "deploy.sh \"$BRANCH\" dist-preview", &mut wrong);
    if ci.get(notice).map(String::as_str)
        != Some("run: node tools/deploy/check-address.mjs lay dist-preview dist-check")
    {
        wrong.push(format!("строку кладут не туда: {:?}", ci.get(notice)));
    }
    if !(copy < account && account < notice && notice < preview) {
        wrong.push(format!(
            "порядок: копия {copy}, накладка {account}, строка {notice}, выкладка {preview}"
        ));
    }
    let everyone = at(&ci, "deploy.sh main ");
    if everyone.is_empty() {
        wrong.push("в ci.yml нет выкладки ветки main".to_owned());
    }
    for line in everyone {
        if ci[line].contains("dist-preview") {
            wrong.push(format!("сайтом всем — предпросмотр: {}", ci[line]));
        }
    }
    let rates = commands(".github/workflows/rates.yml");
    if !at(&rates, "check-address").is_empty() || !at(&rates, "dist-check").is_empty() {
        wrong.push("выкладка курсов кладёт строку адреса проверки".to_owned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Папку со строкой `deploy.sh` ветке `main` не отдаёт — до wrangler: после
/// него она уже у людей. Каждая выкладка сайта всем идёт через этот файл.
/// И примета, по которой он её узнаёт, — та же, что у сборки.
#[test]
fn deploy_refuses_the_notice_on_main() {
    let mut wrong = Vec::new();
    let deploy = commands("tools/deploy/deploy.sh");
    let guard = only(&deploy, "if [ \"$branch\" = main ]; then", &mut wrong);
    let wrangler = only(&deploy, "\"$wrangler\" pages deploy", &mut wrong);
    // Отказ — и когда проверка нашла строку, и когда она не запустилась: ждём
    // её слов, а не кода 0 (ревью безопасности 0.0.311).
    let checked = [
        "said=\"$(node \"$here/check-address.mjs\" none \"$dist\" || true)\"",
        "[ \"$said\" = \"строки адреса проверки нет\" ] || { echo \"сайт всем не выложен: строка адреса проверки\" >&2; exit 1; }",
        "fi",
    ];
    if deploy.get(guard + 1..guard + 4).map(<[String]>::to_vec)
        != Some(checked.map(str::to_owned).to_vec())
    {
        wrong.push(format!(
            "ветка main без проверки: {:?}",
            deploy.get(guard + 1..guard + 4)
        ));
    }
    if guard >= wrangler {
        wrong.push("проверка — после выкладки".to_owned());
    }
    for file in [".github/workflows/ci.yml", ".github/workflows/rates.yml"] {
        for line in commands(file) {
            if line.contains("wrangler pages deploy") {
                wrong.push(format!("{file}: выкладка мимо deploy.sh — {line}"));
            }
        }
    }
    let script = commands("tools/deploy/check-address.mjs");
    let build = commands("crates/sw/src/landing/check_address.rs");
    only(
        &script,
        "export const MARK = \"data-check-address\";",
        &mut wrong,
    );
    only(
        &build,
        "const MARK: &str = \"data-check-address\";",
        &mut wrong,
    );
    only(
        &script,
        "console.log(\"строки адреса проверки нет\");",
        &mut wrong,
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}
